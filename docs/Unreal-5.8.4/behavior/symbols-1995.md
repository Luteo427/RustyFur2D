# Записи 1994001–1995000

[По модулям](README.md) · [Предыдущий том](symbols-1994.md) · [Следующий том](symbols-1996.md)

<a id="sym-1994001"></a>

## base::RandomBitGenerator::~RandomBitGenerator

Source/ThirdParty/WebRTC/5414/Include/base/rand_util.h, строка 93 · prototype

```
base::RandomBitGenerator::~RandomBitGenerator()
```

Явное объявление · строки 93–93

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1994002"></a>

## base::NonAllocatingRandomBitGenerator::min

Source/ThirdParty/WebRTC/5414/Include/base/rand_util.h, строка 100 · function

```
result_type base::NonAllocatingRandomBitGenerator::min()
```

AST · строки 100–100

```
100 Возвращает 0
```

<a id="sym-1994003"></a>

## base::NonAllocatingRandomBitGenerator::max

Source/ThirdParty/WebRTC/5414/Include/base/rand_util.h, строка 101 · function

```
result_type base::NonAllocatingRandomBitGenerator::max()
```

AST · строки 101–101

```
101 Возвращает UINT64_MAX
```

<a id="sym-1994004"></a>

## base::NonAllocatingRandomBitGenerator::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/rand_util.h, строка 102 · function

```
result_type base::NonAllocatingRandomBitGenerator::operator ()() const
```

AST · строки 102–107

```
103 Объявляет — uint64_t result;
104 Вызывает RAND_get_system_entropy_for_custom_prng(reinterpret_cast<uint8_t*>(&result), sizeof(result))
106 Возвращает result
```

<a id="sym-1994005"></a>

## base::NonAllocatingRandomBitGenerator::NonAllocatingRandomBitGenerator

Source/ThirdParty/WebRTC/5414/Include/base/rand_util.h, строка 109 · prototype

```
base::NonAllocatingRandomBitGenerator::NonAllocatingRandomBitGenerator()
```

Явное объявление · строки 109–109

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1994006"></a>

## base::NonAllocatingRandomBitGenerator::~NonAllocatingRandomBitGenerator

Source/ThirdParty/WebRTC/5414/Include/base/rand_util.h, строка 110 · prototype

```
base::NonAllocatingRandomBitGenerator::~NonAllocatingRandomBitGenerator()
```

Явное объявление · строки 110–110

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1994007"></a>

## base::RandomShuffle

Source/ThirdParty/WebRTC/5414/Include/base/rand_util.h, строка 116 · function

```
void base::RandomShuffle(Itr first,Itr last)
```

AST · строки 116–118

```
117 Вызывает std::shuffle(first, last, RandomBitGenerator())
```

<a id="sym-1994008"></a>

## base::GetUrandomFD

Source/ThirdParty/WebRTC/5414/Include/base/rand_util.h, строка 121 · prototype

```
BASE_EXPORT int base::GetUrandomFD()
```

Реализация для этой записи пока не установлена.

<a id="sym-1994009"></a>

## base::InsecureRandomGenerator::ReseedForTesting

Source/ThirdParty/WebRTC/5414/Include/base/rand_util.h, строка 155 · prototype

```
void base::InsecureRandomGenerator::ReseedForTesting(uint64_t seed)
```

Комментарий исходника

```
Never use outside testing, not enough entropy.
```

<a id="sym-1994010"></a>

## base::InsecureRandomGenerator::RandUint32

Source/ThirdParty/WebRTC/5414/Include/base/rand_util.h, строка 157 · prototype

```
uint32_t base::InsecureRandomGenerator::RandUint32()
```

Реализация для этой записи пока не установлена.

<a id="sym-1994011"></a>

## base::InsecureRandomGenerator::RandUint64

Source/ThirdParty/WebRTC/5414/Include/base/rand_util.h, строка 158 · prototype

```
uint64_t base::InsecureRandomGenerator::RandUint64()
```

Реализация для этой записи пока не установлена.

<a id="sym-1994012"></a>

## base::InsecureRandomGenerator::RandDouble

Source/ThirdParty/WebRTC/5414/Include/base/rand_util.h, строка 160 · prototype

```
double base::InsecureRandomGenerator::RandDouble()
```

Комментарий исходника

```
In [0, 1).
```

<a id="sym-1994013"></a>

## base::InsecureRandomGenerator::InsecureRandomGenerator

Source/ThirdParty/WebRTC/5414/Include/base/rand_util.h, строка 163 · prototype

```
base::InsecureRandomGenerator::InsecureRandomGenerator()
```

Вхождение вызова · строки 163–163

```
163 В теле другой функции вызывается InsecureRandomGenerator(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1994014"></a>

## base::InsecureRandomGenerator::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/rand_util.h, строка 174 · prototype

```
base::InsecureRandomGenerator::FRIEND_TEST_ALL_PREFIXES(RandUtilTest,InsecureRandomGeneratorProducesBothValuesOfAllBits)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1994015"></a>

## base::InsecureRandomGenerator::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/rand_util.h, строка 176 · prototype

```
base::InsecureRandomGenerator::FRIEND_TEST_ALL_PREFIXES(RandUtilTest,InsecureRandomGeneratorChiSquared)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1994016"></a>

## base::InsecureRandomGenerator::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/rand_util.h, строка 177 · prototype

```
base::InsecureRandomGenerator::FRIEND_TEST_ALL_PREFIXES(RandUtilTest,InsecureRandomGeneratorRandDouble)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1994017"></a>

## base::InsecureRandomGenerator::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/rand_util.h, строка 178 · prototype

```
base::InsecureRandomGenerator::FRIEND_TEST_ALL_PREFIXES(RandUtilPerfTest,InsecureRandomRandUint64)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1994018"></a>

## base::MetricsSubSampler::MetricsSubSampler

Source/ThirdParty/WebRTC/5414/Include/base/rand_util.h, строка 183 · prototype

```
base::MetricsSubSampler::MetricsSubSampler()
```

Вхождение вызова · строки 183–183

```
183 В теле другой функции вызывается MetricsSubSampler(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1994019"></a>

## base::MetricsSubSampler::ShouldSample

Source/ThirdParty/WebRTC/5414/Include/base/rand_util.h, строка 184 · prototype

```
bool base::MetricsSubSampler::ShouldSample(double probability)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994020"></a>

## base::internal::ProjectedUnaryPredicate

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 30 · function

```
auto base::internal::ProjectedUnaryPredicate(Pred & pred,Proj & proj)
```

AST · строки 30–35

```
31 Возвращает [&pred, &proj](auto&& arg) -> bool { return base::invoke(pred, base::invoke(proj, std::forward<decltype(arg)>(arg))); }
```

<a id="sym-1994021"></a>

## base::internal::ProjectedUnaryPredicate::__anon6566375b0102

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 31 · function

```
bool base::internal::ProjectedUnaryPredicate::__anon6566375b0102(auto&& arg)
```

Лямбда AST · строки 31–34

```
31 Захват лямбды — [&pred, &proj]
32 Возвращает base::invoke(pred, base::invoke(proj, std::forward<decltype(arg)>(arg)))
```

<a id="sym-1994022"></a>

## base::internal::BinaryPredicateProjector::BinaryPredicateProjector

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 61 · function

```
base::internal::BinaryPredicateProjector::BinaryPredicateProjector(Pred & pred,Proj1 & proj1,Proj2 & proj2)
```

AST · строки 61–62

```
62 Инициализирует — : pred_(pred), proj1_(proj1), proj2_(proj2)
62 Пустое тело функции.
```

<a id="sym-1994023"></a>

## base::internal::BinaryPredicateProjector::GetProjs

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 71 · function

```
std::pair<Proj1 &,Proj2 &> base::internal::BinaryPredicateProjector::GetProjs(priority_tag<3>) const
```

AST · строки 71–73

```
72 Возвращает {proj1_, proj2_}
```

<a id="sym-1994024"></a>

## base::internal::BinaryPredicateProjector::GetProjs

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 80 · function

```
std::pair<Proj2 &,Proj1 &> base::internal::BinaryPredicateProjector::GetProjs(priority_tag<2>) const
```

AST · строки 80–82

```
81 Возвращает {proj2_, proj1_}
```

<a id="sym-1994025"></a>

## base::internal::BinaryPredicateProjector::GetProjs

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 89 · function

```
std::pair<Proj1 &,Proj1 &> base::internal::BinaryPredicateProjector::GetProjs(priority_tag<1>) const
```

AST · строки 89–91

```
90 Возвращает {proj1_, proj1_}
```

<a id="sym-1994026"></a>

## base::internal::BinaryPredicateProjector::GetProjs

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 98 · function

```
std::pair<Proj2 &,Proj2 &> base::internal::BinaryPredicateProjector::GetProjs(priority_tag<0>) const
```

AST · строки 98–100

```
99 Возвращает {proj2_, proj2_}
```

<a id="sym-1994027"></a>

## base::internal::BinaryPredicateProjector::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 104 · function

```
bool base::internal::BinaryPredicateProjector::operator ()(T && lhs,U && rhs) const
```

AST · строки 104–108

```
105 Объявляет — auto projs = GetProjs<T, U>(priority_tag<3>());
106 Возвращает base::invoke(pred_, base::invoke(projs.first, std::forward<T>(lhs)), base::invoke(projs.second, std::forward<U>(rhs)))
```

<a id="sym-1994028"></a>

## base::internal::ProjectedBinaryPredicate

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 119 · function

```
auto base::internal::ProjectedBinaryPredicate(Pred & pred,Proj1 & proj1,Proj2 & proj2)
```

AST · строки 119–123

```
122 Возвращает BinaryPredicateProjector<Pred, Proj1, Proj2>(pred, proj1, proj2)
```

<a id="sym-1994029"></a>

## base::internal::PermutedProjectedBinaryPredicate

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 126 · function

```
auto base::internal::PermutedProjectedBinaryPredicate(Pred & pred,Proj1 & proj1,Proj2 & proj2)
```

AST · строки 126–130

```
129 Возвращает BinaryPredicateProjector<Pred, Proj1, Proj2, true>(pred, proj1, proj2)
```

<a id="sym-1994030"></a>

## base::ranges::in_fun_result::operator in_fun_result<I2,F2>

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 167 · function

```
>>  base::ranges::in_fun_result::operator in_fun_result<I2,F2>() const
```

Границы Ctags · строки 167–169

```
168 Возвращает {in, fun}
```

<a id="sym-1994031"></a>

## base::ranges::in_fun_result::operator in_fun_result<I2,F2>

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 175 · function

```
>>  base::ranges::in_fun_result::operator in_fun_result<I2,F2>()
```

Границы Ctags · строки 175–177

```
176 Возвращает {std::move(in), std::move(fun)}
```

<a id="sym-1994032"></a>

## base::ranges::all_of

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 201 · function

```
bool base::ranges::all_of(InputIterator first,InputIterator last,Pred pred,Proj proj={})
```

AST · строки 201–211

```
205 Цикл — for (; first != last; ++first)
206   Если (!base::invoke(pred, base::invoke(proj, *first)))
207     Возвращает false
210 Возвращает true
```

<a id="sym-1994033"></a>

## base::ranges::all_of

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 226 · function

```
bool base::ranges::all_of(Range && range,Pred pred,Proj proj={})
```

AST · строки 226–229

```
227 Возвращает ranges::all_of(ranges::begin(range), ranges::end(range), std::move(pred), std::move(proj))
```

<a id="sym-1994034"></a>

## base::ranges::any_of

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 247 · function

```
bool base::ranges::any_of(InputIterator first,InputIterator last,Pred pred,Proj proj={})
```

AST · строки 247–257

```
251 Цикл — for (; first != last; ++first)
252   Если (base::invoke(pred, base::invoke(proj, *first)))
253     Возвращает true
256 Возвращает false
```

<a id="sym-1994035"></a>

## base::ranges::any_of

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 272 · function

```
bool base::ranges::any_of(Range && range,Pred pred,Proj proj={})
```

AST · строки 272–275

```
273 Возвращает ranges::any_of(ranges::begin(range), ranges::end(range), std::move(pred), std::move(proj))
```

<a id="sym-1994036"></a>

## base::ranges::none_of

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 293 · function

```
bool base::ranges::none_of(InputIterator first,InputIterator last,Pred pred,Proj proj={})
```

AST · строки 293–303

```
297 Цикл — for (; first != last; ++first)
298   Если (base::invoke(pred, base::invoke(proj, *first)))
299     Возвращает false
302 Возвращает true
```

<a id="sym-1994037"></a>

## base::ranges::none_of

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 318 · function

```
bool base::ranges::none_of(Range && range,Pred pred,Proj proj={})
```

AST · строки 318–321

```
319 Возвращает ranges::none_of(ranges::begin(range), ranges::end(range), std::move(pred), std::move(proj))
```

<a id="sym-1994038"></a>

## base::ranges::for_each

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 344 · function

```
auto base::ranges::for_each(InputIterator first,InputIterator last,Fun f,Proj proj={})
```

AST · строки 344–351

```
348 Цикл — for (; first != last; ++first)
349   Вызывает base::invoke(f, base::invoke(proj, *first))
350 Возвращает for_each_result<InputIterator, Fun>{first, std::move(f)}
```

<a id="sym-1994039"></a>

## base::ranges::for_each

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 368 · function

```
auto base::ranges::for_each(Range && range,Fun f,Proj proj={})
```

AST · строки 368–371

```
369 Возвращает ranges::for_each(ranges::begin(range), ranges::end(range), std::move(f), std::move(proj))
```

<a id="sym-1994040"></a>

## base::ranges::for_each_n

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 392 · function

```
auto base::ranges::for_each_n(InputIterator first,Size n,Fun f,Proj proj={})
```

AST · строки 392–400

```
393 Цикл с условием — while (n > 0)
394   Вызывает base::invoke(f, base::invoke(proj, *first))
395   Операция — ++first
396   Операция — --n
399 Возвращает for_each_n_result<InputIterator, Fun>{first, std::move(f)}
```

<a id="sym-1994041"></a>

## base::ranges::find

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 418 · function

```
auto base::ranges::find(InputIterator first,InputIterator last,const T & value,Proj proj={})
```

AST · строки 418–428

```
422 Цикл — for (; first != last; ++first)
423   Если (base::invoke(proj, *first) == value)
424     Выходит из ближайшего цикла или switch — break;
427 Возвращает first
```

<a id="sym-1994042"></a>

## base::ranges::find

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 443 · function

```
auto base::ranges::find(Range && range,const T & value,Proj proj={})
```

AST · строки 443–446

```
444 Возвращает ranges::find(ranges::begin(range), ranges::end(range), value, std::move(proj))
```

<a id="sym-1994043"></a>

## base::ranges::find_if

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 461 · function

```
auto base::ranges::find_if(InputIterator first,InputIterator last,Pred pred,Proj proj={})
```

AST · строки 461–467

```
465 Возвращает std::find_if(first, last, internal::ProjectedUnaryPredicate(pred, proj))
```

<a id="sym-1994044"></a>

## base::ranges::find_if

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 482 · function

```
auto base::ranges::find_if(Range && range,Pred pred,Proj proj={})
```

AST · строки 482–485

```
483 Возвращает ranges::find_if(ranges::begin(range), ranges::end(range), std::move(pred), std::move(proj))
```

<a id="sym-1994045"></a>

## base::ranges::find_if_not

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 500 · function

```
auto base::ranges::find_if_not(InputIterator first,InputIterator last,Pred pred,Proj proj={})
```

AST · строки 500–506

```
504 Возвращает std::find_if_not(first, last, internal::ProjectedUnaryPredicate(pred, proj))
```

<a id="sym-1994046"></a>

## base::ranges::find_if_not

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 521 · function

```
auto base::ranges::find_if_not(Range && range,Pred pred,Proj proj={})
```

AST · строки 521–524

```
522 Возвращает ranges::find_if_not(ranges::begin(range), ranges::end(range), std::move(pred), std::move(proj))
```

<a id="sym-1994047"></a>

## base::ranges::find_end

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 558 · function

```
auto base::ranges::find_end(ForwardIterator1 first1,ForwardIterator1 last1,ForwardIterator2 first2,ForwardIterator2 last2,Pred pred={},Proj1 proj1={},Proj2 proj2={})
```

AST · строки 558–567

```
565 Возвращает std::find_end(first1, last1, first2, last2, internal::ProjectedBinaryPredicate(pred, proj1, proj2))
```

<a id="sym-1994048"></a>

## base::ranges::find_end

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 597 · function

```
auto base::ranges::find_end(Range1 && range1,Range2 && range2,Pred pred={},Proj1 proj1={},Proj2 proj2={})
```

AST · строки 597–605

```
602 Возвращает ranges::find_end(ranges::begin(range1), ranges::end(range1), ranges::begin(range2), ranges::end(range2), std::move(pred), std::move(proj1), std::move(proj2))
```

<a id="sym-1994049"></a>

## base::ranges::find_first_of

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 633 · function

```
auto base::ranges::find_first_of(ForwardIterator1 first1,ForwardIterator1 last1,ForwardIterator2 first2,ForwardIterator2 last2,Pred pred={},Proj1 proj1={},Proj2 proj2={})
```

AST · строки 633–643

```
640 Возвращает std::find_first_of( first1, last1, first2, last2, internal::ProjectedBinaryPredicate(pred, proj1, proj2))
```

<a id="sym-1994050"></a>

## base::ranges::find_first_of

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 668 · function

```
auto base::ranges::find_first_of(Range1 && range1,Range2 && range2,Pred pred={},Proj1 proj1={},Proj2 proj2={})
```

AST · строки 668–676

```
673 Возвращает ranges::find_first_of( ranges::begin(range1), ranges::end(range1), ranges::begin(range2), ranges::end(range2), std::move(pred), std::move(proj1), std::move(proj2))
```

<a id="sym-1994051"></a>

## base::ranges::adjacent_find

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 696 · function

```
auto base::ranges::adjacent_find(ForwardIterator first,ForwardIterator last,Pred pred={},Proj proj={})
```

AST · строки 696–717

```
706 Если (first == last)
707   Возвращает last
709 Цикл — for (ForwardIterator next = first; ++next != last; ++first)
710   Если (base::invoke(pred, base::invoke(proj, *first), base::invoke(proj, *next)))
712     Возвращает first
716 Возвращает last
```

<a id="sym-1994052"></a>

## base::ranges::adjacent_find

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 735 · function

```
auto base::ranges::adjacent_find(Range && range,Pred pred={},Proj proj={})
```

AST · строки 735–738

```
736 Возвращает ranges::adjacent_find(ranges::begin(range), ranges::end(range), std::move(pred), std::move(proj))
```

<a id="sym-1994053"></a>

## base::ranges::count

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 756 · function

```
auto base::ranges::count(InputIterator first,InputIterator last,const T & value,Proj proj={})
```

AST · строки 756–765

```
762 Возвращает std::count_if(first, last, [&proj, &value](auto&& lhs) { return base::invoke(proj, std::forward<decltype(lhs)>(lhs)) == value; })
```

<a id="sym-1994054"></a>

## base::ranges::count::__anon6566375b0202

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 762 · function

```
base::ranges::count::__anon6566375b0202(auto&& lhs)
```

Лямбда AST · строки 762–764

```
762 Захват лямбды — [&proj, &value]
763 Возвращает base::invoke(proj, std::forward<decltype(lhs)>(lhs)) == value
```

<a id="sym-1994055"></a>

## base::ranges::count

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 780 · function

```
auto base::ranges::count(Range && range,const T & value,Proj proj={})
```

AST · строки 780–783

```
781 Возвращает ranges::count(ranges::begin(range), ranges::end(range), value, std::move(proj))
```

<a id="sym-1994056"></a>

## base::ranges::count_if

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 798 · function

```
auto base::ranges::count_if(InputIterator first,InputIterator last,Pred pred,Proj proj={})
```

AST · строки 798–804

```
802 Возвращает std::count_if(first, last, internal::ProjectedUnaryPredicate(pred, proj))
```

<a id="sym-1994057"></a>

## base::ranges::count_if

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 819 · function

```
auto base::ranges::count_if(Range && range,Pred pred,Proj proj={})
```

AST · строки 819–822

```
820 Возвращает ranges::count_if(ranges::begin(range), ranges::end(range), std::move(pred), std::move(proj))
```

<a id="sym-1994058"></a>

## base::ranges::mismatch

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 849 · function

```
auto base::ranges::mismatch(ForwardIterator1 first1,ForwardIterator1 last1,ForwardIterator2 first2,ForwardIterator2 last2,Pred pred={},Proj1 proj1={},Proj2 proj2={})
```

AST · строки 849–858

```
856 Возвращает std::mismatch(first1, last1, first2, last2, internal::ProjectedBinaryPredicate(pred, proj1, proj2))
```

<a id="sym-1994059"></a>

## base::ranges::mismatch

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 883 · function

```
auto base::ranges::mismatch(Range1 && range1,Range2 && range2,Pred pred={},Proj1 proj1={},Proj2 proj2={})
```

AST · строки 883–891

```
888 Возвращает ranges::mismatch(ranges::begin(range1), ranges::end(range1), ranges::begin(range2), ranges::end(range2), std::move(pred), std::move(proj1), std::move(proj2))
```

<a id="sym-1994060"></a>

## base::ranges::equal

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 920 · function

```
bool base::ranges::equal(ForwardIterator1 first1,ForwardIterator1 last1,ForwardIterator2 first2,ForwardIterator2 last2,Pred pred={},Proj1 proj1={},Proj2 proj2={})
```

AST · строки 920–940

```
927 Если (base::is_constant_evaluated())
928   Цикл — for (; first1 != last1 && first2 != last2; ++first1, ++first2)
929     Если (!base::invoke(pred, base::invoke(proj1, *first1), base::invoke(proj2, *first2)))
931       Возвращает false
935   Возвращает first1 == last1 && first2 == last2
938 Возвращает std::equal(first1, last1, first2, last2, internal::ProjectedBinaryPredicate(pred, proj1, proj2))
```

<a id="sym-1994061"></a>

## base::ranges::equal

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 968 · function

```
bool base::ranges::equal(Range1 && range1,Range2 && range2,Pred pred={},Proj1 proj1={},Proj2 proj2={})
```

AST · строки 968–976

```
973 Возвращает ranges::equal(ranges::begin(range1), ranges::end(range1), ranges::begin(range2), ranges::end(range2), std::move(pred), std::move(proj1), std::move(proj2))
```

<a id="sym-1994062"></a>

## base::ranges::is_permutation

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 1007 · function

```
bool base::ranges::is_permutation(ForwardIterator1 first1,ForwardIterator1 last1,ForwardIterator2 first2,ForwardIterator2 last2,Pred pred={},Proj1 proj1={},Proj2 proj2={})
```

AST · строки 1007–1019

```
1016 Возвращает std::is_permutation( first1, last1, first2, last2, internal::PermutedProjectedBinaryPredicate(pred, proj1, proj2))
```

<a id="sym-1994063"></a>

## base::ranges::is_permutation

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 1046 · function

```
bool base::ranges::is_permutation(Range1 && range1,Range2 && range2,Pred pred={},Proj1 proj1={},Proj2 proj2={})
```

AST · строки 1046–1054

```
1051 Возвращает ranges::is_permutation( ranges::begin(range1), ranges::end(range1), ranges::begin(range2), ranges::end(range2), std::move(pred), std::move(proj1), std::move(proj2))
```

<a id="sym-1994064"></a>

## base::ranges::search

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 1082 · function

```
auto base::ranges::search(ForwardIterator1 first1,ForwardIterator1 last1,ForwardIterator2 first2,ForwardIterator2 last2,Pred pred={},Proj1 proj1={},Proj2 proj2={})
```

AST · строки 1082–1091

```
1089 Возвращает std::search(first1, last1, first2, last2, internal::ProjectedBinaryPredicate(pred, proj1, proj2))
```

<a id="sym-1994065"></a>

## base::ranges::search

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 1116 · function

```
auto base::ranges::search(Range1 && range1,Range2 && range2,Pred pred={},Proj1 proj1={},Proj2 proj2={})
```

AST · строки 1116–1124

```
1121 Возвращает ranges::search(ranges::begin(range1), ranges::end(range1), ranges::begin(range2), ranges::end(range2), std::move(pred), std::move(proj1), std::move(proj2))
```

<a id="sym-1994066"></a>

## base::ranges::search_n

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 1146 · function

```
auto base::ranges::search_n(ForwardIterator first,ForwardIterator last,Size count,const T & value,Pred pred={},Proj proj={})
```

AST · строки 1146–1158

```
1154 Объявляет — identity value_proj;
1155 Возвращает std::search_n( first, last, count, value, internal::ProjectedBinaryPredicate(pred, proj, value_proj))
```

<a id="sym-1994067"></a>

## base::ranges::search_n

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 1180 · function

```
auto base::ranges::search_n(Range && range,Size count,const T & value,Pred pred={},Proj proj={})
```

AST · строки 1180–1187

```
1185 Возвращает ranges::search_n(ranges::begin(range), ranges::end(range), count, value, std::move(pred), std::move(proj))
```

<a id="sym-1994068"></a>

## base::ranges::copy

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 1212 · function

```
auto base::ranges::copy(InputIterator first,InputIterator last,OutputIterator result)
```

Возвращает результат std::copy с аргументами first, last, result. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1212–1216

```
1215 Возвращает std::copy(first, last, result)
```

<a id="sym-1994069"></a>

## base::ranges::copy

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 1236 · function

```
auto base::ranges::copy(Range && range,OutputIterator result)
```

AST · строки 1236–1238

```
1237 Возвращает ranges::copy(ranges::begin(range), ranges::end(range), result)
```

<a id="sym-1994070"></a>

## base::ranges::copy_n

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 1257 · function

```
auto base::ranges::copy_n(InputIterator first,Size n,OutputIterator result)
```

Возвращает результат std::copy_n с аргументами first, n, result. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1257–1259

```
1258 Возвращает std::copy_n(first, n, result)
```

<a id="sym-1994071"></a>

## base::ranges::copy_if

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 1285 · function

```
auto base::ranges::copy_if(InputIterator first,InputIterator last,OutputIterator result,Pred pred,Proj proj={})
```

AST · строки 1285–1292

```
1290 Возвращает std::copy_if(first, last, result, internal::ProjectedUnaryPredicate(pred, proj))
```

<a id="sym-1994072"></a>

## base::ranges::copy_if

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 1316 · function

```
auto base::ranges::copy_if(Range && range,OutputIterator result,Pred pred,Proj proj={})
```

AST · строки 1316–1322

```
1320 Возвращает ranges::copy_if(ranges::begin(range), ranges::end(range), result, std::move(pred), std::move(proj))
```

<a id="sym-1994073"></a>

## base::ranges::copy_backward

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 1341 · function

```
auto base::ranges::copy_backward(BidirectionalIterator1 first,BidirectionalIterator1 last,BidirectionalIterator2 result)
```

Возвращает результат std::copy_backward с аргументами first, last, result. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1341–1345

```
1344 Возвращает std::copy_backward(first, last, result)
```

<a id="sym-1994074"></a>

## base::ranges::copy_backward

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 1364 · function

```
auto base::ranges::copy_backward(Range && range,BidirectionalIterator result)
```

AST · строки 1364–1367

```
1365 Возвращает ranges::copy_backward(ranges::begin(range), ranges::end(range), result)
```

<a id="sym-1994075"></a>

## base::ranges::move

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 1391 · function

```
auto base::ranges::move(InputIterator first,InputIterator last,OutputIterator result)
```

Возвращает результат std::move с аргументами first, last, result. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1391–1395

```
1394 Возвращает std::move(first, last, result)
```

<a id="sym-1994076"></a>

## base::ranges::move

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 1416 · function

```
auto base::ranges::move(Range && range,OutputIterator result)
```

AST · строки 1416–1418

```
1417 Возвращает ranges::move(ranges::begin(range), ranges::end(range), result)
```

<a id="sym-1994077"></a>

## base::ranges::move_backward

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 1439 · function

```
auto base::ranges::move_backward(BidirectionalIterator1 first,BidirectionalIterator1 last,BidirectionalIterator2 result)
```

Возвращает результат std::move_backward с аргументами first, last, result. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1439–1443

```
1442 Возвращает std::move_backward(first, last, result)
```

<a id="sym-1994078"></a>

## base::ranges::move_backward

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 1464 · function

```
auto base::ranges::move_backward(Range && range,BidirectionalIterator result)
```

AST · строки 1464–1467

```
1465 Возвращает ranges::move_backward(ranges::begin(range), ranges::end(range), result)
```

<a id="sym-1994079"></a>

## base::ranges::swap_ranges

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 1489 · function

```
auto base::ranges::swap_ranges(ForwardIterator1 first1,ForwardIterator1 last1,ForwardIterator2 first2,ForwardIterator2 last2)
```

AST · строки 1489–1498

```
1495 Записывает в last1 значение std::next(first1, std::min(std::distance(first1, last1), std::distance(first2, last2)))
1497 Возвращает std::swap_ranges(first1, last1, first2)
```

<a id="sym-1994080"></a>

## base::ranges::swap_ranges

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 1517 · function

```
auto base::ranges::swap_ranges(Range1 && range1,Range2 && range2)
```

AST · строки 1517–1520

```
1518 Возвращает ranges::swap_ranges(ranges::begin(range1), ranges::end(range1), ranges::begin(range2), ranges::end(range2))
```

<a id="sym-1994081"></a>

## base::ranges::transform

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 1549 · function

```
auto base::ranges::transform(InputIterator first1,InputIterator last1,OutputIterator result,UnaryOperation op,Proj proj={})
```

AST · строки 1549–1558

```
1554 Возвращает std::transform(first1, last1, result, [&op, &proj](auto&& arg) { return base::invoke(op, base::invoke(proj, std::forward<decltype(arg)>(arg))); })
```

<a id="sym-1994082"></a>

## base::ranges::transform::__anon6566375b0302

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 1554 · function

```
base::ranges::transform::__anon6566375b0302(auto&& arg)
```

Лямбда AST · строки 1554–1557

```
1554 Захват лямбды — [&op, &proj]
1555 Возвращает base::invoke(op, base::invoke(proj, std::forward<decltype(arg)>(arg)))
```

<a id="sym-1994083"></a>

## base::ranges::transform

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 1585 · function

```
auto base::ranges::transform(Range && range,OutputIterator result,UnaryOperation op,Proj proj={})
```

AST · строки 1585–1591

```
1589 Возвращает ranges::transform(ranges::begin(range), ranges::end(range), result, std::move(op), std::move(proj))
```

<a id="sym-1994084"></a>

## base::ranges::transform

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 1624 · function

```
auto base::ranges::transform(ForwardIterator1 first1,ForwardIterator1 last1,ForwardIterator2 first2,ForwardIterator2 last2,OutputIterator result,BinaryOperation binary_op,Proj1 proj1={},Proj2 proj2={})
```

AST · строки 1624–1643

```
1634 Записывает в last1 значение std::next(first1, std::min(std::distance(first1, last1), std::distance(first2, last2)))
1636 Возвращает std::transform( first1, last1, first2, result, [&binary_op, &proj1, &proj2](auto&& lhs, auto&& rhs) { return base::invoke( binary_op, base::invoke(proj1, std::forward<decltype(lhs)>(lhs)), base::invoke(proj2, std::forward<decltype(rhs)>(rhs))); })
```

<a id="sym-1994085"></a>

## base::ranges::transform::__anon6566375b0402

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 1638 · function

```
base::ranges::transform::__anon6566375b0402(auto&& lhs, auto&& rhs)
```

Лямбда AST · строки 1638–1642

```
1638 Захват лямбды — [&binary_op, &proj1, &proj2]
1639 Возвращает base::invoke( binary_op, base::invoke(proj1, std::forward<decltype(lhs)>(lhs)), base::invoke(proj2, std::forward<decltype(rhs)>(rhs)))
```

<a id="sym-1994086"></a>

## base::ranges::transform

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 1676 · function

```
auto base::ranges::transform(Range1 && range1,Range2 && range2,OutputIterator result,BinaryOperation binary_op,Proj1 proj1={},Proj2 proj2={})
```

AST · строки 1676–1686

```
1682 Возвращает ranges::transform(ranges::begin(range1), ranges::end(range1), ranges::begin(range2), ranges::end(range2), result, std::move(binary_op), std::move(proj1), std::move(proj2))
```

<a id="sym-1994087"></a>

## base::ranges::replace

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 1708 · function

```
auto base::ranges::replace(ForwardIterator first,ForwardIterator last,const T & old_value,const T & new_value,Proj proj={})
```

AST · строки 1708–1723

```
1715 Вызывает std::replace_if( first, last, [&proj, &old_value](auto&& lhs) { return base::invoke(proj, std::forward<decltype(lhs)>(lhs)) == old_value; }, new_value)
1722 Возвращает last
```

<a id="sym-1994088"></a>

## base::ranges::replace::__anon6566375b0502

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 1717 · function

```
base::ranges::replace::__anon6566375b0502(auto&& lhs)
```

Лямбда AST · строки 1717–1720

```
1717 Захват лямбды — [&proj, &old_value]
1718 Возвращает base::invoke(proj, std::forward<decltype(lhs)>(lhs)) == old_value
```

<a id="sym-1994089"></a>

## base::ranges::replace

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 1742 · function

```
auto base::ranges::replace(Range && range,const T & old_value,const T & new_value,Proj proj={})
```

AST · строки 1742–1748

```
1746 Возвращает ranges::replace(ranges::begin(range), ranges::end(range), old_value, new_value, std::move(proj))
```

<a id="sym-1994090"></a>

## base::ranges::replace_if

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 1768 · function

```
auto base::ranges::replace_if(ForwardIterator first,ForwardIterator last,Predicate pred,const T & new_value,Proj proj={})
```

AST · строки 1768–1776

```
1773 Вызывает std::replace_if(first, last, internal::ProjectedUnaryPredicate(pred, proj), new_value)
1775 Возвращает last
```

<a id="sym-1994091"></a>

## base::ranges::replace_if

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 1796 · function

```
auto base::ranges::replace_if(Range && range,Predicate pred,const T & new_value,Proj proj={})
```

AST · строки 1796–1802

```
1800 Возвращает ranges::replace_if(ranges::begin(range), ranges::end(range), std::move(pred), new_value, std::move(proj))
```

<a id="sym-1994092"></a>

## base::ranges::replace_copy

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 1828 · function

```
auto base::ranges::replace_copy(InputIterator first,InputIterator last,OutputIterator result,const T & old_value,const T & new_value,Proj proj={})
```

AST · строки 1828–1844

```
1836 Вызывает std::replace_copy_if( first, last, result, [&proj, &old_value](auto&& lhs) { return base::invoke(proj, std::forward<decltype(lhs)>(lhs)) == old_value; }, new_value)
1843 Возвращает last
```

<a id="sym-1994093"></a>

## base::ranges::replace_copy::__anon6566375b0602

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 1838 · function

```
base::ranges::replace_copy::__anon6566375b0602(auto&& lhs)
```

Лямбда AST · строки 1838–1841

```
1838 Захват лямбды — [&proj, &old_value]
1839 Возвращает base::invoke(proj, std::forward<decltype(lhs)>(lhs)) == old_value
```

<a id="sym-1994094"></a>

## base::ranges::replace_copy

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 1871 · function

```
auto base::ranges::replace_copy(Range && range,OutputIterator result,const T & old_value,const T & new_value,Proj proj={})
```

AST · строки 1871–1878

```
1876 Возвращает ranges::replace_copy(ranges::begin(range), ranges::end(range), result, old_value, new_value, std::move(proj))
```

<a id="sym-1994095"></a>

## base::ranges::replace_copy_if

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 1905 · function

```
auto base::ranges::replace_copy_if(InputIterator first,InputIterator last,OutputIterator result,Predicate pred,const T & new_value,Proj proj={})
```

AST · строки 1905–1914

```
1911 Возвращает std::replace_copy_if(first, last, result, internal::ProjectedUnaryPredicate(pred, proj), new_value)
```

<a id="sym-1994096"></a>

## base::ranges::replace_copy_if

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 1942 · function

```
auto base::ranges::replace_copy_if(Range && range,OutputIterator result,Predicate pred,const T & new_value,Proj proj={})
```

AST · строки 1942–1949

```
1947 Возвращает ranges::replace_copy_if(ranges::begin(range), ranges::end(range), result, pred, new_value, std::move(proj))
```

<a id="sym-1994097"></a>

## base::ranges::fill

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 1969 · function

```
auto base::ranges::fill(OutputIterator first,OutputIterator last,const T & value)
```

AST · строки 1969–1972

```
1970 Вызывает std::fill(first, last, value)
1971 Возвращает last
```

<a id="sym-1994098"></a>

## base::ranges::fill

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 1988 · function

```
auto base::ranges::fill(Range && range,const T & value)
```

AST · строки 1988–1990

```
1989 Возвращает ranges::fill(ranges::begin(range), ranges::end(range), value)
```

<a id="sym-1994099"></a>

## base::ranges::fill_n

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 2008 · function

```
auto base::ranges::fill_n(OutputIterator first,Size n,const T & value)
```

Возвращает результат std::fill_n с аргументами first, n, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2008–2010

```
2009 Возвращает std::fill_n(first, n, value)
```

<a id="sym-1994100"></a>

## base::ranges::generate

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 2028 · function

```
auto base::ranges::generate(OutputIterator first,OutputIterator last,Generator gen)
```

AST · строки 2028–2033

```
2031 Вызывает std::generate(first, last, std::move(gen))
2032 Возвращает last
```

<a id="sym-1994101"></a>

## base::ranges::generate

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 2048 · function

```
auto base::ranges::generate(Range && range,Generator gen)
```

AST · строки 2048–2051

```
2049 Возвращает ranges::generate(ranges::begin(range), ranges::end(range), std::move(gen))
```

<a id="sym-1994102"></a>

## base::ranges::generate_n

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 2069 · function

```
auto base::ranges::generate_n(OutputIterator first,Size n,Generator gen)
```

AST · строки 2069–2071

```
2070 Возвращает std::generate_n(first, n, std::move(gen))
```

<a id="sym-1994103"></a>

## base::ranges::remove

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 2093 · function

```
auto base::ranges::remove(ForwardIterator first,ForwardIterator last,const T & value,Proj proj={})
```

AST · строки 2093–2102

```
2099 Возвращает std::remove_if(first, last, [&proj, &value](auto&& lhs) { return base::invoke(proj, std::forward<decltype(lhs)>(lhs)) == value; })
```

<a id="sym-1994104"></a>

## base::ranges::remove::__anon6566375b0702

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 2099 · function

```
base::ranges::remove::__anon6566375b0702(auto&& lhs)
```

Лямбда AST · строки 2099–2101

```
2099 Захват лямбды — [&proj, &value]
2100 Возвращает base::invoke(proj, std::forward<decltype(lhs)>(lhs)) == value
```

<a id="sym-1994105"></a>

## base::ranges::remove

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 2121 · function

```
auto base::ranges::remove(Range && range,const T & value,Proj proj={})
```

AST · строки 2121–2124

```
2122 Возвращает ranges::remove(ranges::begin(range), ranges::end(range), value, std::move(proj))
```

<a id="sym-1994106"></a>

## base::ranges::remove_if

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 2143 · function

```
auto base::ranges::remove_if(ForwardIterator first,ForwardIterator last,Predicate pred,Proj proj={})
```

AST · строки 2143–2149

```
2147 Возвращает std::remove_if(first, last, internal::ProjectedUnaryPredicate(pred, proj))
```

<a id="sym-1994107"></a>

## base::ranges::remove_if

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 2167 · function

```
auto base::ranges::remove_if(Range && range,Predicate pred,Proj proj={})
```

AST · строки 2167–2170

```
2168 Возвращает ranges::remove_if(ranges::begin(range), ranges::end(range), std::move(pred), std::move(proj))
```

<a id="sym-1994108"></a>

## base::ranges::remove_copy

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 2199 · function

```
auto base::ranges::remove_copy(InputIterator first,InputIterator last,OutputIterator result,const T & value,Proj proj={})
```

AST · строки 2199–2209

```
2206 Возвращает std::remove_copy_if(first, last, result, [&proj, &value](auto&& lhs) { return base::invoke(proj, std::forward<decltype(lhs)>(lhs)) == value; })
```

<a id="sym-1994109"></a>

## base::ranges::remove_copy::__anon6566375b0802

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 2206 · function

```
base::ranges::remove_copy::__anon6566375b0802(auto&& lhs)
```

Лямбда AST · строки 2206–2208

```
2206 Захват лямбды — [&proj, &value]
2207 Возвращает base::invoke(proj, std::forward<decltype(lhs)>(lhs)) == value
```

<a id="sym-1994110"></a>

## base::ranges::remove_copy

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 2237 · function

```
auto base::ranges::remove_copy(Range && range,OutputIterator result,const T & value,Proj proj={})
```

AST · строки 2237–2243

```
2241 Возвращает ranges::remove_copy(ranges::begin(range), ranges::end(range), result, value, std::move(proj))
```

<a id="sym-1994111"></a>

## base::ranges::remove_copy_if

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 2272 · function

```
auto base::ranges::remove_copy_if(InputIterator first,InputIterator last,OutputIterator result,Pred pred,Proj proj={})
```

AST · строки 2272–2279

```
2277 Возвращает std::remove_copy_if(first, last, result, internal::ProjectedUnaryPredicate(pred, proj))
```

<a id="sym-1994112"></a>

## base::ranges::remove_copy_if

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 2307 · function

```
auto base::ranges::remove_copy_if(Range && range,OutputIterator result,Pred pred,Proj proj={})
```

AST · строки 2307–2313

```
2311 Возвращает ranges::remove_copy_if(ranges::begin(range), ranges::end(range), result, std::move(pred), std::move(proj))
```

<a id="sym-1994113"></a>

## base::ranges::unique

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 2338 · function

```
auto base::ranges::unique(ForwardIterator first,ForwardIterator last,Comp comp={},Proj proj={})
```

AST · строки 2338–2344

```
2342 Возвращает std::unique(first, last, internal::ProjectedBinaryPredicate(comp, proj, proj))
```

<a id="sym-1994114"></a>

## base::ranges::unique

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 2366 · function

```
auto base::ranges::unique(Range && range,Comp comp={},Proj proj={})
```

AST · строки 2366–2369

```
2367 Возвращает ranges::unique(ranges::begin(range), ranges::end(range), std::move(comp), std::move(proj))
```

<a id="sym-1994115"></a>

## base::ranges::unique_copy

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 2394 · function

```
auto base::ranges::unique_copy(ForwardIterator first,ForwardIterator last,OutputIterator result,Comp comp={},Proj proj={})
```

AST · строки 2394–2401

```
2399 Возвращает std::unique_copy(first, last, result, internal::ProjectedBinaryPredicate(comp, proj, proj))
```

<a id="sym-1994116"></a>

## base::ranges::unique_copy

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 2425 · function

```
auto base::ranges::unique_copy(Range && range,OutputIterator result,Comp comp={},Proj proj={})
```

AST · строки 2425–2431

```
2429 Возвращает ranges::unique_copy(ranges::begin(range), ranges::end(range), result, std::move(comp), std::move(proj))
```

<a id="sym-1994117"></a>

## base::ranges::reverse

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 2446 · function

```
auto base::ranges::reverse(BidirectionalIterator first,BidirectionalIterator last)
```

AST · строки 2446–2450

```
2448 Вызывает std::reverse(first, last)
2449 Возвращает last
```

<a id="sym-1994118"></a>

## base::ranges::reverse

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 2462 · function

```
auto base::ranges::reverse(Range && range)
```

AST · строки 2462–2464

```
2463 Возвращает ranges::reverse(ranges::begin(range), ranges::end(range))
```

<a id="sym-1994119"></a>

## base::ranges::reverse_copy

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 2484 · function

```
auto base::ranges::reverse_copy(BidirectionalIterator first,BidirectionalIterator last,OutputIterator result)
```

Возвращает результат std::reverse_copy с аргументами first, last, result. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2484–2488

```
2487 Возвращает std::reverse_copy(first, last, result)
```

<a id="sym-1994120"></a>

## base::ranges::reverse_copy

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 2508 · function

```
auto base::ranges::reverse_copy(Range && range,OutputIterator result)
```

AST · строки 2508–2510

```
2509 Возвращает ranges::reverse_copy(ranges::begin(range), ranges::end(range), result)
```

<a id="sym-1994121"></a>

## base::ranges::rotate

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 2528 · function

```
auto base::ranges::rotate(ForwardIterator first,ForwardIterator middle,ForwardIterator last)
```

Возвращает результат std::rotate с аргументами first, middle, last. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2528–2532

```
2531 Возвращает std::rotate(first, middle, last)
```

<a id="sym-1994122"></a>

## base::ranges::rotate

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 2547 · function

```
auto base::ranges::rotate(Range && range,iterator_t<Range> middle)
```

AST · строки 2547–2549

```
2548 Возвращает ranges::rotate(ranges::begin(range), middle, ranges::end(range))
```

<a id="sym-1994123"></a>

## base::ranges::rotate_copy

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 2569 · function

```
auto base::ranges::rotate_copy(ForwardIterator first,ForwardIterator middle,ForwardIterator last,OutputIterator result)
```

Возвращает результат std::rotate_copy с аргументами first, middle, last, result. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2569–2574

```
2573 Возвращает std::rotate_copy(first, middle, last, result)
```

<a id="sym-1994124"></a>

## base::ranges::rotate_copy

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 2594 · function

```
auto base::ranges::rotate_copy(Range && range,iterator_t<Range> middle,OutputIterator result)
```

AST · строки 2594–2599

```
2597 Возвращает ranges::rotate_copy(ranges::begin(range), middle, ranges::end(range), result)
```

<a id="sym-1994125"></a>

## base::ranges::shuffle

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 2628 · function

```
auto base::ranges::shuffle(RandomAccessIterator first,RandomAccessIterator last,UniformRandomBitGenerator && g)
```

AST · строки 2628–2633

```
2631 Вызывает std::shuffle(first, last, std::forward<UniformRandomBitGenerator>(g))
2632 Возвращает last
```

<a id="sym-1994126"></a>

## base::ranges::shuffle

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 2653 · function

```
auto base::ranges::shuffle(Range && range,UniformRandomBitGenerator && g)
```

AST · строки 2653–2656

```
2654 Возвращает ranges::shuffle(ranges::begin(range), ranges::end(range), std::forward<UniformRandomBitGenerator>(g))
```

<a id="sym-1994127"></a>

## base::ranges::sort

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 2683 · function

```
auto base::ranges::sort(RandomAccessIterator first,RandomAccessIterator last,Comp comp={},Proj proj={})
```

AST · строки 2683–2689

```
2687 Вызывает std::sort(first, last, internal::ProjectedBinaryPredicate(comp, proj, proj))
2688 Возвращает last
```

<a id="sym-1994128"></a>

## base::ranges::sort

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 2706 · function

```
auto base::ranges::sort(Range && range,Comp comp={},Proj proj={})
```

AST · строки 2706–2709

```
2707 Возвращает ranges::sort(ranges::begin(range), ranges::end(range), std::move(comp), std::move(proj))
```

<a id="sym-1994129"></a>

## base::ranges::stable_sort

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 2733 · function

```
auto base::ranges::stable_sort(RandomAccessIterator first,RandomAccessIterator last,Comp comp={},Proj proj={})
```

AST · строки 2733–2740

```
2737 Вызывает std::stable_sort(first, last, internal::ProjectedBinaryPredicate(comp, proj, proj))
2739 Возвращает last
```

<a id="sym-1994130"></a>

## base::ranges::stable_sort

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 2760 · function

```
auto base::ranges::stable_sort(Range && range,Comp comp={},Proj proj={})
```

AST · строки 2760–2763

```
2761 Возвращает ranges::stable_sort(ranges::begin(range), ranges::end(range), std::move(comp), std::move(proj))
```

<a id="sym-1994131"></a>

## base::ranges::partial_sort

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 2788 · function

```
auto base::ranges::partial_sort(RandomAccessIterator first,RandomAccessIterator middle,RandomAccessIterator last,Comp comp={},Proj proj={})
```

AST · строки 2788–2796

```
2793 Вызывает std::partial_sort(first, middle, last, internal::ProjectedBinaryPredicate(comp, proj, proj))
2795 Возвращает last
```

<a id="sym-1994132"></a>

## base::ranges::partial_sort

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 2819 · function

```
auto base::ranges::partial_sort(Range && range,iterator_t<Range> middle,Comp comp={},Proj proj={})
```

AST · строки 2819–2825

```
2823 Возвращает ranges::partial_sort(ranges::begin(range), middle, ranges::end(range), std::move(comp), std::move(proj))
```

<a id="sym-1994133"></a>

## base::ranges::partial_sort_copy

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 2862 · function

```
auto base::ranges::partial_sort_copy(InputIterator first,InputIterator last,RandomAccessIterator result_first,RandomAccessIterator result_last,Comp comp={},Proj1 proj1={},Proj2 proj2={})
```

AST · строки 2862–2874

```
2871 Возвращает std::partial_sort_copy( first, last, result_first, result_last, internal::PermutedProjectedBinaryPredicate(comp, proj1, proj2))
```

<a id="sym-1994134"></a>

## base::ranges::partial_sort_copy

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 2908 · function

```
auto base::ranges::partial_sort_copy(Range1 && range,Range2 && result_range,Comp comp={},Proj1 proj1={},Proj2 proj2={})
```

AST · строки 2908–2917

```
2913 Возвращает ranges::partial_sort_copy(ranges::begin(range), ranges::end(range), ranges::begin(result_range), ranges::end(result_range), std::move(comp), std::move(proj1), std::move(proj2))
```

<a id="sym-1994135"></a>

## base::ranges::is_sorted_until

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 2935 · function

```
auto base::ranges::is_sorted_until(ForwardIterator first,ForwardIterator last,Comp comp={},Proj proj={})
```

AST · строки 2935–2956

```
2945 Если (first == last)
2946   Возвращает last
2948 Цикл — for (ForwardIterator next = first; ++next != last; ++first)
2949   Если (base::invoke(comp, base::invoke(proj, *next), base::invoke(proj, *first)))
2951     Возвращает next
2955 Возвращает last
```

<a id="sym-1994136"></a>

## base::ranges::is_sorted_until

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 2971 · function

```
auto base::ranges::is_sorted_until(Range && range,Comp comp={},Proj proj={})
```

AST · строки 2971–2974

```
2972 Возвращает ranges::is_sorted_until(ranges::begin(range), ranges::end(range), std::move(comp), std::move(proj))
```

<a id="sym-1994137"></a>

## base::ranges::is_sorted

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 2989 · function

```
auto base::ranges::is_sorted(ForwardIterator first,ForwardIterator last,Comp comp={},Proj proj={})
```

AST · строки 2989–2995

```
2993 Возвращает ranges::is_sorted_until(first, last, std::move(comp), std::move(proj)) == last
```

<a id="sym-1994138"></a>

## base::ranges::is_sorted

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 3009 · function

```
auto base::ranges::is_sorted(Range && range,Comp comp={},Proj proj={})
```

AST · строки 3009–3012

```
3010 Возвращает ranges::is_sorted(ranges::begin(range), ranges::end(range), std::move(comp), std::move(proj))
```

<a id="sym-1994139"></a>

## base::ranges::nth_element

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 3038 · function

```
auto base::ranges::nth_element(RandomAccessIterator first,RandomAccessIterator nth,RandomAccessIterator last,Comp comp={},Proj proj={})
```

AST · строки 3038–3046

```
3043 Вызывает std::nth_element(first, nth, last, internal::ProjectedBinaryPredicate(comp, proj, proj))
3045 Возвращает last
```

<a id="sym-1994140"></a>

## base::ranges::nth_element

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 3070 · function

```
auto base::ranges::nth_element(Range && range,iterator_t<Range> nth,Comp comp={},Proj proj={})
```

AST · строки 3070–3076

```
3074 Возвращает ranges::nth_element(ranges::begin(range), nth, ranges::end(range), std::move(comp), std::move(proj))
```

<a id="sym-1994141"></a>

## base::ranges::lower_bound

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 3099 · function

```
auto base::ranges::lower_bound(ForwardIterator first,ForwardIterator last,const T & value,Comp comp={},Proj proj={})
```

AST · строки 3099–3110

```
3106 Объявляет — identity value_proj;
3107 Возвращает std::lower_bound( first, last, value, internal::ProjectedBinaryPredicate(comp, proj, value_proj))
```

<a id="sym-1994142"></a>

## base::ranges::lower_bound

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 3127 · function

```
auto base::ranges::lower_bound(Range && range,const T & value,Comp comp={},Proj proj={})
```

AST · строки 3127–3133

```
3131 Возвращает ranges::lower_bound(ranges::begin(range), ranges::end(range), value, std::move(comp), std::move(proj))
```

<a id="sym-1994143"></a>

## base::ranges::upper_bound

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 3153 · function

```
auto base::ranges::upper_bound(ForwardIterator first,ForwardIterator last,const T & value,Comp comp={},Proj proj={})
```

AST · строки 3153–3164

```
3160 Объявляет — identity value_proj;
3161 Возвращает std::upper_bound( first, last, value, internal::ProjectedBinaryPredicate(comp, value_proj, proj))
```

<a id="sym-1994144"></a>

## base::ranges::upper_bound

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 3181 · function

```
auto base::ranges::upper_bound(Range && range,const T & value,Comp comp={},Proj proj={})
```

AST · строки 3181–3187

```
3185 Возвращает ranges::upper_bound(ranges::begin(range), ranges::end(range), value, std::move(comp), std::move(proj))
```

<a id="sym-1994145"></a>

## base::ranges::equal_range

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 3208 · function

```
auto base::ranges::equal_range(ForwardIterator first,ForwardIterator last,const T & value,Comp comp={},Proj proj={})
```

AST · строки 3208–3218

```
3216 Возвращает std::make_pair(ranges::lower_bound(first, last, value, comp, proj), ranges::upper_bound(first, last, value, comp, proj))
```

<a id="sym-1994146"></a>

## base::ranges::equal_range

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 3236 · function

```
auto base::ranges::equal_range(Range && range,const T & value,Comp comp={},Proj proj={})
```

AST · строки 3236–3242

```
3240 Возвращает ranges::equal_range(ranges::begin(range), ranges::end(range), value, std::move(comp), std::move(proj))
```

<a id="sym-1994147"></a>

## base::ranges::binary_search

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 3263 · function

```
auto base::ranges::binary_search(ForwardIterator first,ForwardIterator last,const T & value,Comp comp={},Proj proj={})
```

AST · строки 3263–3271

```
3268 Записывает в first значение ranges::lower_bound(first, last, value, comp, proj)
3269 Возвращает first != last && !base::invoke(comp, value, base::invoke(proj, *first))
```

<a id="sym-1994148"></a>

## base::ranges::binary_search

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 3289 · function

```
auto base::ranges::binary_search(Range && range,const T & value,Comp comp={},Proj proj={})
```

AST · строки 3289–3295

```
3293 Возвращает ranges::binary_search(ranges::begin(range), ranges::end(range), value, std::move(comp), std::move(proj))
```

<a id="sym-1994149"></a>

## base::ranges::is_partitioned

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 3311 · function

```
auto base::ranges::is_partitioned(ForwardIterator first,ForwardIterator last,Pred pred,Proj proj={})
```

AST · строки 3311–3317

```
3315 Возвращает std::is_partitioned(first, last, internal::ProjectedUnaryPredicate(pred, proj))
```

<a id="sym-1994150"></a>

## base::ranges::is_partitioned

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 3329 · function

```
auto base::ranges::is_partitioned(Range && range,Pred pred,Proj proj={})
```

AST · строки 3329–3332

```
3330 Возвращает ranges::is_partitioned(ranges::begin(range), ranges::end(range), std::move(pred), std::move(proj))
```

<a id="sym-1994151"></a>

## base::ranges::partition

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 3353 · function

```
auto base::ranges::partition(ForwardIterator first,ForwardIterator last,Pred pred,Proj proj={})
```

AST · строки 3353–3359

```
3357 Возвращает std::partition(first, last, internal::ProjectedUnaryPredicate(pred, proj))
```

<a id="sym-1994152"></a>

## base::ranges::partition

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 3380 · function

```
auto base::ranges::partition(Range && range,Pred pred,Proj proj={})
```

AST · строки 3380–3383

```
3381 Возвращает ranges::partition(ranges::begin(range), ranges::end(range), std::move(pred), std::move(proj))
```

<a id="sym-1994153"></a>

## base::ranges::stable_partition

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 3405 · function

```
auto base::ranges::stable_partition(BidirectionalIterator first,BidirectionalIterator last,Pred pred,Proj proj={})
```

AST · строки 3405–3411

```
3409 Возвращает std::stable_partition(first, last, internal::ProjectedUnaryPredicate(pred, proj))
```

<a id="sym-1994154"></a>

## base::ranges::stable_partition

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 3433 · function

```
auto base::ranges::stable_partition(Range && range,Pred pred,Proj proj={})
```

AST · строки 3433–3436

```
3434 Возвращает ranges::stable_partition(ranges::begin(range), ranges::end(range), std::move(pred), std::move(proj))
```

<a id="sym-1994155"></a>

## base::ranges::partition_copy

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 3463 · function

```
auto base::ranges::partition_copy(InputIterator first,InputIterator last,OutputIterator1 out_true,OutputIterator2 out_false,Pred pred,Proj proj={})
```

AST · строки 3463–3471

```
3469 Возвращает std::partition_copy(first, last, out_true, out_false, internal::ProjectedUnaryPredicate(pred, proj))
```

<a id="sym-1994156"></a>

## base::ranges::partition_copy

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 3499 · function

```
auto base::ranges::partition_copy(Range && range,OutputIterator1 out_true,OutputIterator2 out_false,Pred pred,Proj proj={})
```

AST · строки 3499–3507

```
3504 Возвращает ranges::partition_copy(ranges::begin(range), ranges::end(range), out_true, out_false, std::move(pred), std::move(proj))
```

<a id="sym-1994157"></a>

## base::ranges::partition_point

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 3524 · function

```
auto base::ranges::partition_point(ForwardIterator first,ForwardIterator last,Pred pred,Proj proj={})
```

AST · строки 3524–3530

```
3528 Возвращает std::partition_point(first, last, internal::ProjectedUnaryPredicate(pred, proj))
```

<a id="sym-1994158"></a>

## base::ranges::partition_point

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 3548 · function

```
auto base::ranges::partition_point(Range && range,Pred pred,Proj proj={})
```

AST · строки 3548–3551

```
3549 Возвращает ranges::partition_point(ranges::begin(range), ranges::end(range), std::move(pred), std::move(proj))
```

<a id="sym-1994159"></a>

## base::ranges::merge

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 3592 · function

```
auto base::ranges::merge(InputIterator1 first1,InputIterator1 last1,InputIterator2 first2,InputIterator2 last2,OutputIterator result,Comp comp={},Proj1 proj1={},Proj2 proj2={})
```

AST · строки 3592–3605

```
3602 Возвращает std::merge( first1, last1, first2, last2, result, internal::PermutedProjectedBinaryPredicate(comp, proj1, proj2))
```

<a id="sym-1994160"></a>

## base::ranges::merge

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 3642 · function

```
auto base::ranges::merge(Range1 && range1,Range2 && range2,OutputIterator result,Comp comp={},Proj1 proj1={},Proj2 proj2={})
```

AST · строки 3642–3651

```
3648 Возвращает ranges::merge(ranges::begin(range1), ranges::end(range1), ranges::begin(range2), ranges::end(range2), result, std::move(comp), std::move(proj1), std::move(proj2))
```

<a id="sym-1994161"></a>

## base::ranges::inplace_merge

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 3674 · function

```
auto base::ranges::inplace_merge(BidirectionalIterator first,BidirectionalIterator middle,BidirectionalIterator last,Comp comp={},Proj proj={})
```

AST · строки 3674–3682

```
3679 Вызывает std::inplace_merge(first, middle, last, internal::ProjectedBinaryPredicate(comp, proj, proj))
3681 Возвращает last
```

<a id="sym-1994162"></a>

## base::ranges::inplace_merge

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 3704 · function

```
auto base::ranges::inplace_merge(Range && range,iterator_t<Range> middle,Comp comp={},Proj proj={})
```

AST · строки 3704–3710

```
3708 Возвращает ranges::inplace_merge(ranges::begin(range), middle, ranges::end(range), std::move(comp), std::move(proj))
```

<a id="sym-1994163"></a>

## base::ranges::includes

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 3741 · function

```
auto base::ranges::includes(InputIterator1 first1,InputIterator1 last1,InputIterator2 first2,InputIterator2 last2,Comp comp={},Proj1 proj1={},Proj2 proj2={})
```

AST · строки 3741–3755

```
3748 Вызывает DCHECK(ranges::is_sorted(first1, last1, comp, proj1))
3749 Вызывает DCHECK(ranges::is_sorted(first2, last2, comp, proj2))
3752 Возвращает std::includes( first1, last1, first2, last2, internal::PermutedProjectedBinaryPredicate(comp, proj1, proj2))
```

<a id="sym-1994164"></a>

## base::ranges::includes

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 3779 · function

```
auto base::ranges::includes(Range1 && range1,Range2 && range2,Comp comp={},Proj1 proj1={},Proj2 proj2={})
```

AST · строки 3779–3787

```
3784 Возвращает ranges::includes(ranges::begin(range1), ranges::end(range1), ranges::begin(range2), ranges::end(range2), std::move(comp), std::move(proj1), std::move(proj2))
```

<a id="sym-1994165"></a>

## base::ranges::set_union

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 3826 · function

```
auto base::ranges::set_union(InputIterator1 first1,InputIterator1 last1,InputIterator2 first2,InputIterator2 last2,OutputIterator result,Comp comp={},Proj1 proj1={},Proj2 proj2={})
```

AST · строки 3826–3839

```
3836 Возвращает std::set_union( first1, last1, first2, last2, result, internal::PermutedProjectedBinaryPredicate(comp, proj1, proj2))
```

<a id="sym-1994166"></a>

## base::ranges::set_union

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 3875 · function

```
auto base::ranges::set_union(Range1 && range1,Range2 && range2,OutputIterator result,Comp comp={},Proj1 proj1={},Proj2 proj2={})
```

AST · строки 3875–3884

```
3881 Возвращает ranges::set_union(ranges::begin(range1), ranges::end(range1), ranges::begin(range2), ranges::end(range2), result, std::move(comp), std::move(proj1), std::move(proj2))
```

<a id="sym-1994167"></a>

## base::ranges::set_intersection

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 3923 · function

```
auto base::ranges::set_intersection(InputIterator1 first1,InputIterator1 last1,InputIterator2 first2,InputIterator2 last2,OutputIterator result,Comp comp={},Proj1 proj1={},Proj2 proj2={})
```

AST · строки 3923–3936

```
3933 Возвращает std::set_intersection( first1, last1, first2, last2, result, internal::PermutedProjectedBinaryPredicate(comp, proj1, proj2))
```

<a id="sym-1994168"></a>

## base::ranges::set_intersection

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 3972 · function

```
auto base::ranges::set_intersection(Range1 && range1,Range2 && range2,OutputIterator result,Comp comp={},Proj1 proj1={},Proj2 proj2={})
```

AST · строки 3972–3982

```
3978 Возвращает ranges::set_intersection(ranges::begin(range1), ranges::end(range1), ranges::begin(range2), ranges::end(range2), result, std::move(comp), std::move(proj1), std::move(proj2))
```

<a id="sym-1994169"></a>

## base::ranges::set_difference

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 4022 · function

```
auto base::ranges::set_difference(InputIterator1 first1,InputIterator1 last1,InputIterator2 first2,InputIterator2 last2,OutputIterator result,Comp comp={},Proj1 proj1={},Proj2 proj2={})
```

AST · строки 4022–4035

```
4032 Возвращает std::set_difference( first1, last1, first2, last2, result, internal::PermutedProjectedBinaryPredicate(comp, proj1, proj2))
```

<a id="sym-1994170"></a>

## base::ranges::set_difference

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 4072 · function

```
auto base::ranges::set_difference(Range1 && range1,Range2 && range2,OutputIterator result,Comp comp={},Proj1 proj1={},Proj2 proj2={})
```

AST · строки 4072–4082

```
4078 Возвращает ranges::set_difference(ranges::begin(range1), ranges::end(range1), ranges::begin(range2), ranges::end(range2), result, std::move(comp), std::move(proj1), std::move(proj2))
```

<a id="sym-1994171"></a>

## base::ranges::set_symmetric_difference

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 4126 · function

```
auto base::ranges::set_symmetric_difference(InputIterator1 first1,InputIterator1 last1,InputIterator2 first2,InputIterator2 last2,OutputIterator result,Comp comp={},Proj1 proj1={},Proj2 proj2={})
```

AST · строки 4126–4140

```
4137 Возвращает std::set_symmetric_difference( first1, last1, first2, last2, result, internal::PermutedProjectedBinaryPredicate(comp, proj1, proj2))
```

<a id="sym-1994172"></a>

## base::ranges::set_symmetric_difference

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 4179 · function

```
auto base::ranges::set_symmetric_difference(Range1 && range1,Range2 && range2,OutputIterator result,Comp comp={},Proj1 proj1={},Proj2 proj2={})
```

AST · строки 4179–4189

```
4185 Возвращает ranges::set_symmetric_difference( ranges::begin(range1), ranges::end(range1), ranges::begin(range2), ranges::end(range2), result, std::move(comp), std::move(proj1), std::move(proj2))
```

<a id="sym-1994173"></a>

## base::ranges::push_heap

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 4216 · function

```
auto base::ranges::push_heap(RandomAccessIterator first,RandomAccessIterator last,Comp comp={},Proj proj={})
```

AST · строки 4216–4223

```
4220 Вызывает std::push_heap(first, last, internal::ProjectedBinaryPredicate(comp, proj, proj))
4222 Возвращает last
```

<a id="sym-1994174"></a>

## base::ranges::push_heap

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 4244 · function

```
auto base::ranges::push_heap(Range && range,Comp comp={},Proj proj={})
```

AST · строки 4244–4247

```
4245 Возвращает ranges::push_heap(ranges::begin(range), ranges::end(range), std::move(comp), std::move(proj))
```

<a id="sym-1994175"></a>

## base::ranges::pop_heap

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 4272 · function

```
auto base::ranges::pop_heap(RandomAccessIterator first,RandomAccessIterator last,Comp comp={},Proj proj={})
```

AST · строки 4272–4279

```
4276 Вызывает std::pop_heap(first, last, internal::ProjectedBinaryPredicate(comp, proj, proj))
4278 Возвращает last
```

<a id="sym-1994176"></a>

## base::ranges::pop_heap

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 4301 · function

```
auto base::ranges::pop_heap(Range && range,Comp comp={},Proj proj={})
```

AST · строки 4301–4304

```
4302 Возвращает ranges::pop_heap(ranges::begin(range), ranges::end(range), std::move(comp), std::move(proj))
```

<a id="sym-1994177"></a>

## base::ranges::make_heap

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 4325 · function

```
auto base::ranges::make_heap(RandomAccessIterator first,RandomAccessIterator last,Comp comp={},Proj proj={})
```

AST · строки 4325–4332

```
4329 Вызывает std::make_heap(first, last, internal::ProjectedBinaryPredicate(comp, proj, proj))
4331 Возвращает last
```

<a id="sym-1994178"></a>

## base::ranges::make_heap

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 4349 · function

```
auto base::ranges::make_heap(Range && range,Comp comp={},Proj proj={})
```

AST · строки 4349–4352

```
4350 Возвращает ranges::make_heap(ranges::begin(range), ranges::end(range), std::move(comp), std::move(proj))
```

<a id="sym-1994179"></a>

## base::ranges::sort_heap

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 4376 · function

```
auto base::ranges::sort_heap(RandomAccessIterator first,RandomAccessIterator last,Comp comp={},Proj proj={})
```

AST · строки 4376–4383

```
4380 Вызывает std::sort_heap(first, last, internal::ProjectedBinaryPredicate(comp, proj, proj))
4382 Возвращает last
```

<a id="sym-1994180"></a>

## base::ranges::sort_heap

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 4403 · function

```
auto base::ranges::sort_heap(Range && range,Comp comp={},Proj proj={})
```

AST · строки 4403–4406

```
4404 Возвращает ranges::sort_heap(ranges::begin(range), ranges::end(range), std::move(comp), std::move(proj))
```

<a id="sym-1994181"></a>

## base::ranges::is_heap

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 4424 · function

```
auto base::ranges::is_heap(RandomAccessIterator first,RandomAccessIterator last,Comp comp={},Proj proj={})
```

AST · строки 4424–4430

```
4428 Возвращает std::is_heap(first, last, internal::ProjectedBinaryPredicate(comp, proj, proj))
```

<a id="sym-1994182"></a>

## base::ranges::is_heap

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 4444 · function

```
auto base::ranges::is_heap(Range && range,Comp comp={},Proj proj={})
```

AST · строки 4444–4447

```
4445 Возвращает ranges::is_heap(ranges::begin(range), ranges::end(range), std::move(comp), std::move(proj))
```

<a id="sym-1994183"></a>

## base::ranges::is_heap_until

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 4462 · function

```
auto base::ranges::is_heap_until(RandomAccessIterator first,RandomAccessIterator last,Comp comp={},Proj proj={})
```

AST · строки 4462–4468

```
4466 Возвращает std::is_heap_until( first, last, internal::ProjectedBinaryPredicate(comp, proj, proj))
```

<a id="sym-1994184"></a>

## base::ranges::is_heap_until

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 4483 · function

```
auto base::ranges::is_heap_until(Range && range,Comp comp={},Proj proj={})
```

AST · строки 4483–4486

```
4484 Возвращает ranges::is_heap_until(ranges::begin(range), ranges::end(range), std::move(comp), std::move(proj))
```

<a id="sym-1994185"></a>

## base::ranges::min

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 4499 · function

```
const T & base::ranges::min(const T & a,const T & b,Comp comp={},Proj proj={})
```

Границы Ctags · строки 4499–4502

```
4500 Возвращает base::invoke(comp, base::invoke(proj, b), base::invoke(proj, a)) ? b : a
```

<a id="sym-1994186"></a>

## base::ranges::min

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 4514 · function

```
T base::ranges::min(std::initializer_list<T> ilist,Comp comp={},Proj proj={})
```

AST · строки 4514–4520

```
4517 Возвращает *std::min_element( ilist.begin(), ilist.end(), internal::ProjectedBinaryPredicate(comp, proj, proj))
```

<a id="sym-1994187"></a>

## base::ranges::min

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 4535 · function

```
auto base::ranges::min(Range && range,Comp comp={},Proj proj={})
```

AST · строки 4535–4539

```
4536 Возвращает *std::min_element( ranges::begin(range), ranges::end(range), internal::ProjectedBinaryPredicate(comp, proj, proj))
```

<a id="sym-1994188"></a>

## base::ranges::max

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 4549 · function

```
const T & base::ranges::max(const T & a,const T & b,Comp comp={},Proj proj={})
```

Границы Ctags · строки 4549–4552

```
4550 Возвращает base::invoke(comp, base::invoke(proj, a), base::invoke(proj, b)) ? b : a
```

<a id="sym-1994189"></a>

## base::ranges::max

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 4564 · function

```
T base::ranges::max(std::initializer_list<T> ilist,Comp comp={},Proj proj={})
```

AST · строки 4564–4570

```
4567 Возвращает *std::max_element( ilist.begin(), ilist.end(), internal::ProjectedBinaryPredicate(comp, proj, proj))
```

<a id="sym-1994190"></a>

## base::ranges::max

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 4585 · function

```
auto base::ranges::max(Range && range,Comp comp={},Proj proj={})
```

AST · строки 4585–4589

```
4586 Возвращает *std::max_element( ranges::begin(range), ranges::end(range), internal::ProjectedBinaryPredicate(comp, proj, proj))
```

<a id="sym-1994191"></a>

## base::ranges::minmax

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 4598 · function

```
auto base::ranges::minmax(const T & a,const T & b,Comp comp={},Proj proj={})
```

AST · строки 4598–4601

```
4599 Возвращает std::minmax(a, b, internal::ProjectedBinaryPredicate(comp, proj, proj))
```

<a id="sym-1994192"></a>

## base::ranges::minmax

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 4615 · function

```
auto base::ranges::minmax(std::initializer_list<T> ilist,Comp comp={},Proj proj={})
```

AST · строки 4615–4622

```
4618 Объявляет — auto it = std::minmax_element(ranges::begin(ilist), ranges::end(ilist), internal::ProjectedBinaryPredicate(comp, proj, proj));
4621 Возвращает std::pair<T, T>{*it.first, *it.second}
```

<a id="sym-1994193"></a>

## base::ranges::minmax

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 4638 · function

```
auto base::ranges::minmax(Range && range,Comp comp={},Proj proj={})
```

AST · строки 4638–4644

```
4639 Операция — using T = range_value_t<Range>;
4640 Объявляет — auto it = std::minmax_element(ranges::begin(range), ranges::end(range), internal::ProjectedBinaryPredicate(comp, proj, proj));
4643 Возвращает std::pair<T, T>{*it.first, *it.second}
```

<a id="sym-1994194"></a>

## base::ranges::min_element

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 4662 · function

```
auto base::ranges::min_element(ForwardIterator first,ForwardIterator last,Comp comp={},Proj proj={})
```

AST · строки 4662–4668

```
4666 Возвращает std::min_element(first, last, internal::ProjectedBinaryPredicate(comp, proj, proj))
```

<a id="sym-1994195"></a>

## base::ranges::min_element

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 4685 · function

```
auto base::ranges::min_element(Range && range,Comp comp={},Proj proj={})
```

AST · строки 4685–4688

```
4686 Возвращает ranges::min_element(ranges::begin(range), ranges::end(range), std::move(comp), std::move(proj))
```

<a id="sym-1994196"></a>

## base::ranges::max_element

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 4706 · function

```
auto base::ranges::max_element(ForwardIterator first,ForwardIterator last,Comp comp={},Proj proj={})
```

AST · строки 4706–4712

```
4710 Возвращает std::max_element(first, last, internal::ProjectedBinaryPredicate(comp, proj, proj))
```

<a id="sym-1994197"></a>

## base::ranges::max_element

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 4729 · function

```
auto base::ranges::max_element(Range && range,Comp comp={},Proj proj={})
```

AST · строки 4729–4732

```
4730 Возвращает ranges::max_element(ranges::begin(range), ranges::end(range), std::move(comp), std::move(proj))
```

<a id="sym-1994198"></a>

## base::ranges::minmax_element

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 4752 · function

```
auto base::ranges::minmax_element(ForwardIterator first,ForwardIterator last,Comp comp={},Proj proj={})
```

AST · строки 4752–4758

```
4756 Возвращает std::minmax_element( first, last, internal::ProjectedBinaryPredicate(comp, proj, proj))
```

<a id="sym-1994199"></a>

## base::ranges::minmax_element

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 4777 · function

```
auto base::ranges::minmax_element(Range && range,Comp comp={},Proj proj={})
```

AST · строки 4777–4780

```
4778 Возвращает ranges::minmax_element(ranges::begin(range), ranges::end(range), std::move(comp), std::move(proj))
```

<a id="sym-1994200"></a>

## base::ranges::clamp

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 4797 · function

```
const T & base::ranges::clamp(const T & v,const T & lo,const T & hi,Comp comp={},Proj proj={})
```

Границы Ctags · строки 4797–4807

```
4802 Объявляет — auto&& projected_v = base::invoke(proj, v);
4803 Если (base::invoke(comp, projected_v, base::invoke(proj, lo)))
4804   Возвращает lo
4806 Возвращает base::invoke(comp, base::invoke(proj, hi), projected_v) ? hi : v
```

<a id="sym-1994201"></a>

## base::ranges::lexicographical_compare

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 4842 · function

```
bool base::ranges::lexicographical_compare(ForwardIterator1 first1,ForwardIterator1 last1,ForwardIterator2 first2,ForwardIterator2 last2,Comp comp={},Proj1 proj1={},Proj2 proj2={})
```

AST · строки 4842–4861

```
4849 Цикл — for (; first1 != last1 && first2 != last2; ++first1, ++first2)
4850   Объявляет — auto&& projected_first1 = base::invoke(proj1, *first1);
4851   Объявляет — auto&& projected_first2 = base::invoke(proj2, *first2);
4852   Если (base::invoke(comp, projected_first1, projected_first2))
4853     Возвращает true
4854   Если (base::invoke(comp, projected_first2, projected_first1))
4855     Возвращает false
4860 Возвращает first2 != last2
```

<a id="sym-1994202"></a>

## base::ranges::lexicographical_compare

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 4892 · function

```
bool base::ranges::lexicographical_compare(Range1 && range1,Range2 && range2,Comp comp={},Proj1 proj1={},Proj2 proj2={})
```

AST · строки 4892–4900

```
4897 Возвращает ranges::lexicographical_compare( ranges::begin(range1), ranges::end(range1), ranges::begin(range2), ranges::end(range2), std::move(comp), std::move(proj1), std::move(proj2))
```

<a id="sym-1994203"></a>

## base::ranges::next_permutation

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 4924 · function

```
auto base::ranges::next_permutation(BidirectionalIterator first,BidirectionalIterator last,Comp comp={},Proj proj={})
```

AST · строки 4924–4930

```
4928 Возвращает std::next_permutation( first, last, internal::ProjectedBinaryPredicate(comp, proj, proj))
```

<a id="sym-1994204"></a>

## base::ranges::next_permutation

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 4951 · function

```
auto base::ranges::next_permutation(Range && range,Comp comp={},Proj proj={})
```

AST · строки 4951–4954

```
4952 Возвращает ranges::next_permutation(ranges::begin(range), ranges::end(range), std::move(comp), std::move(proj))
```

<a id="sym-1994205"></a>

## base::ranges::prev_permutation

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 4975 · function

```
auto base::ranges::prev_permutation(BidirectionalIterator first,BidirectionalIterator last,Comp comp={},Proj proj={})
```

AST · строки 4975–4981

```
4979 Возвращает std::prev_permutation( first, last, internal::ProjectedBinaryPredicate(comp, proj, proj))
```

<a id="sym-1994206"></a>

## base::ranges::prev_permutation

Source/ThirdParty/WebRTC/5414/Include/base/ranges/algorithm.h, строка 5002 · function

```
auto base::ranges::prev_permutation(Range && range,Comp comp={},Proj proj={})
```

AST · строки 5002–5005

```
5003 Возвращает ranges::prev_permutation(ranges::begin(range), ranges::end(range), std::move(comp), std::move(proj))
```

<a id="sym-1994207"></a>

## base::internal::begin

Source/ThirdParty/WebRTC/5414/Include/base/ranges/ranges.h, строка 21 · function

```
T * base::internal::begin(T (& array)[N],priority_tag<2>)
```

AST · строки 21–23

```
22 Возвращает array
```

<a id="sym-1994208"></a>

## base::internal::begin

Source/ThirdParty/WebRTC/5414/Include/base/ranges/ranges.h, строка 29 · function

```
T * base::internal::begin(std::array<T,N> & array,priority_tag<2> tag)
```

AST · строки 29–31

```
30 Возвращает const_cast<T*>(begin(const_cast<const std::array<T, N>&>(array), tag))
```

<a id="sym-1994209"></a>

## base::internal::begin

Source/ThirdParty/WebRTC/5414/Include/base/ranges/ranges.h, строка 36 · function

```
const T * base::internal::begin(const std::array<T,N> & array,priority_tag<2>)
```

AST · строки 36–38

```
37 Возвращает N != 0 ? &array[0] : nullptr
```

<a id="sym-1994210"></a>

## base::internal::begin

Source/ThirdParty/WebRTC/5414/Include/base/ranges/ranges.h, строка 42 · function

```
decltype(std::forward<Range> (range).begin ()) base::internal::begin(Range && range,priority_tag<1>)
```

AST · строки 42–45

```
44 Возвращает std::forward<Range>(range).begin()
```

<a id="sym-1994211"></a>

## base::internal::begin

Source/ThirdParty/WebRTC/5414/Include/base/ranges/ranges.h, строка 49 · function

```
decltype(begin (std::forward<Range> (range))) base::internal::begin(Range && range,priority_tag<0>)
```

AST · строки 49–52

```
51 Возвращает begin(std::forward<Range>(range))
```

<a id="sym-1994212"></a>

## base::internal::end

Source/ThirdParty/WebRTC/5414/Include/base/ranges/ranges.h, строка 56 · function

```
T * base::internal::end(T (& array)[N],priority_tag<2>)
```

AST · строки 56–58

```
57 Возвращает array + N
```

<a id="sym-1994213"></a>

## base::internal::end

Source/ThirdParty/WebRTC/5414/Include/base/ranges/ranges.h, строка 64 · function

```
T * base::internal::end(std::array<T,N> & array,priority_tag<2> tag)
```

AST · строки 64–66

```
65 Возвращает const_cast<T*>(end(const_cast<const std::array<T, N>&>(array), tag))
```

<a id="sym-1994214"></a>

## base::internal::end

Source/ThirdParty/WebRTC/5414/Include/base/ranges/ranges.h, строка 71 · function

```
const T * base::internal::end(const std::array<T,N> & array,priority_tag<2>)
```

AST · строки 71–73

```
72 Возвращает N != 0 ? (&array[0]) + N : nullptr
```

<a id="sym-1994215"></a>

## base::internal::end

Source/ThirdParty/WebRTC/5414/Include/base/ranges/ranges.h, строка 77 · function

```
decltype(std::forward<Range> (range).end ()) base::internal::end(Range && range,priority_tag<1>)
```

AST · строки 77–80

```
79 Возвращает std::forward<Range>(range).end()
```

<a id="sym-1994216"></a>

## base::internal::end

Source/ThirdParty/WebRTC/5414/Include/base/ranges/ranges.h, строка 84 · function

```
decltype(end (std::forward<Range> (range))) base::internal::end(Range && range,priority_tag<0>)
```

AST · строки 84–87

```
86 Возвращает end(std::forward<Range>(range))
```

<a id="sym-1994217"></a>

## base::ranges::begin

Source/ThirdParty/WebRTC/5414/Include/base/ranges/ranges.h, строка 102 · function

```
auto base::ranges::begin(Range && range)
```

AST · строки 102–107

```
105 Возвращает internal::begin(std::forward<Range>(range), internal::priority_tag<2>())
```

<a id="sym-1994218"></a>

## base::ranges::end

Source/ThirdParty/WebRTC/5414/Include/base/ranges/ranges.h, строка 118 · function

```
auto base::ranges::end(Range && range)
```

AST · строки 118–122

```
121 Возвращает internal::end(std::forward<Range>(range), internal::priority_tag<2>())
```

<a id="sym-1994219"></a>

## base::rs_glue::ValueSetNoneKey

Source/ThirdParty/WebRTC/5414/Include/base/rs_glue/values_glue.h, строка 28 · prototype

```
BASE_EXPORT void base::rs_glue::ValueSetNoneKey(base::Value & v,rust::Str key)
```

Комментарий исходника

```
Function purposes explained in mod.rs in the same directory.
```

<a id="sym-1994220"></a>

## base::rs_glue::ValueSetBoolKey

Source/ThirdParty/WebRTC/5414/Include/base/rs_glue/values_glue.h, строка 29 · prototype

```
BASE_EXPORT void base::rs_glue::ValueSetBoolKey(base::Value & v,rust::Str key,bool value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994221"></a>

## base::rs_glue::ValueSetIntegerKey

Source/ThirdParty/WebRTC/5414/Include/base/rs_glue/values_glue.h, строка 30 · prototype

```
BASE_EXPORT void base::rs_glue::ValueSetIntegerKey(base::Value & v,rust::Str key,int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994222"></a>

## base::rs_glue::ValueSetDoubleKey

Source/ThirdParty/WebRTC/5414/Include/base/rs_glue/values_glue.h, строка 31 · prototype

```
BASE_EXPORT void base::rs_glue::ValueSetDoubleKey(base::Value & v,rust::Str key,double value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994223"></a>

## base::rs_glue::ValueSetStringKey

Source/ThirdParty/WebRTC/5414/Include/base/rs_glue/values_glue.h, строка 32 · prototype

```
BASE_EXPORT void base::rs_glue::ValueSetStringKey(base::Value & v,rust::Str key,rust::Str value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994224"></a>

## base::rs_glue::ValueSetDictKey

Source/ThirdParty/WebRTC/5414/Include/base/rs_glue/values_glue.h, строка 35 · prototype

```
BASE_EXPORT base::Value & base::rs_glue::ValueSetDictKey(base::Value & v,rust::Str key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994225"></a>

## base::rs_glue::ValueSetListKey

Source/ThirdParty/WebRTC/5414/Include/base/rs_glue/values_glue.h, строка 36 · prototype

```
BASE_EXPORT base::Value & base::rs_glue::ValueSetListKey(base::Value & v,rust::Str key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994226"></a>

## base::rs_glue::ValueAppendNone

Source/ThirdParty/WebRTC/5414/Include/base/rs_glue/values_glue.h, строка 37 · prototype

```
BASE_EXPORT void base::rs_glue::ValueAppendNone(base::Value & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994227"></a>

## base::rs_glue::ValueAppendString

Source/ThirdParty/WebRTC/5414/Include/base/rs_glue/values_glue.h, строка 38 · prototype

```
BASE_EXPORT void base::rs_glue::ValueAppendString(base::Value & v,rust::Str value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994228"></a>

## base::rs_glue::ValueAppendDict

Source/ThirdParty/WebRTC/5414/Include/base/rs_glue/values_glue.h, строка 39 · prototype

```
BASE_EXPORT base::Value & base::rs_glue::ValueAppendDict(base::Value & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994229"></a>

## base::rs_glue::ValueAppendList

Source/ThirdParty/WebRTC/5414/Include/base/rs_glue/values_glue.h, строка 40 · prototype

```
BASE_EXPORT base::Value & base::rs_glue::ValueAppendList(base::Value & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994230"></a>

## base::rs_glue::ValueReserveSize

Source/ThirdParty/WebRTC/5414/Include/base/rs_glue/values_glue.h, строка 41 · prototype

```
BASE_EXPORT void base::rs_glue::ValueReserveSize(base::Value & v,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994231"></a>

## base::rs_glue::NewValueSlotForTesting

Source/ThirdParty/WebRTC/5414/Include/base/rs_glue/values_glue.h, строка 42 · prototype

```
BASE_EXPORT std::unique_ptr<ValueSlot> base::rs_glue::NewValueSlotForTesting()
```

Реализация для этой записи пока не установлена.

<a id="sym-1994232"></a>

## base::rs_glue::DumpValueSlot

Source/ThirdParty/WebRTC/5414/Include/base/rs_glue/values_glue.h, строка 43 · prototype

```
BASE_EXPORT rust::String base::rs_glue::DumpValueSlot(const ValueSlot & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994233"></a>

## base::rs_glue::ConstructNoneValue

Source/ThirdParty/WebRTC/5414/Include/base/rs_glue/values_glue.h, строка 44 · prototype

```
BASE_EXPORT void base::rs_glue::ConstructNoneValue(ValueSlot & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994234"></a>

## base::rs_glue::ConstructBoolValue

Source/ThirdParty/WebRTC/5414/Include/base/rs_glue/values_glue.h, строка 45 · prototype

```
BASE_EXPORT void base::rs_glue::ConstructBoolValue(ValueSlot & v,bool value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994235"></a>

## base::rs_glue::ConstructIntegerValue

Source/ThirdParty/WebRTC/5414/Include/base/rs_glue/values_glue.h, строка 46 · prototype

```
BASE_EXPORT void base::rs_glue::ConstructIntegerValue(ValueSlot & v,int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994236"></a>

## base::rs_glue::ConstructDoubleValue

Source/ThirdParty/WebRTC/5414/Include/base/rs_glue/values_glue.h, строка 47 · prototype

```
BASE_EXPORT void base::rs_glue::ConstructDoubleValue(ValueSlot & v,double value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994237"></a>

## base::rs_glue::ConstructStringValue

Source/ThirdParty/WebRTC/5414/Include/base/rs_glue/values_glue.h, строка 48 · prototype

```
BASE_EXPORT void base::rs_glue::ConstructStringValue(ValueSlot & v,rust::Str value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994238"></a>

## base::rs_glue::ConstructDictValue

Source/ThirdParty/WebRTC/5414/Include/base/rs_glue/values_glue.h, строка 49 · prototype

```
BASE_EXPORT base::Value & base::rs_glue::ConstructDictValue(ValueSlot & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994239"></a>

## base::rs_glue::ConstructListValue

Source/ThirdParty/WebRTC/5414/Include/base/rs_glue/values_glue.h, строка 50 · prototype

```
BASE_EXPORT base::Value & base::rs_glue::ConstructListValue(ValueSlot & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994240"></a>

## base::RunLoop::RunLoop

Source/ThirdParty/WebRTC/5414/Include/base/run_loop.h, строка 79 · prototype

```
base::RunLoop::RunLoop(Type type=Type::kDefault)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994241"></a>

## base::RunLoop::RunLoop

Source/ThirdParty/WebRTC/5414/Include/base/run_loop.h, строка 80 · prototype

```
base::RunLoop::RunLoop(const RunLoop &)
```

Явное объявление · строки 80–80

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1994242"></a>

## base::RunLoop::operator =

Source/ThirdParty/WebRTC/5414/Include/base/run_loop.h, строка 81 · prototype

```
RunLoop & base::RunLoop::operator =(const RunLoop &)
```

Явное объявление · строки 81–81

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1994243"></a>

## base::RunLoop::~RunLoop

Source/ThirdParty/WebRTC/5414/Include/base/run_loop.h, строка 82 · prototype

```
base::RunLoop::~RunLoop()
```

Реализация для этой записи пока не установлена.

<a id="sym-1994244"></a>

## base::RunLoop::Run

Source/ThirdParty/WebRTC/5414/Include/base/run_loop.h, строка 86 · prototype

```
void base::RunLoop::Run(const Location & location=Location::Current ())
```

Комментарий исходника

```
Run the current RunLoop::Delegate. This blocks until Quit is called
(directly or by running the RunLoop::QuitClosure).
```

<a id="sym-1994245"></a>

## base::RunLoop::RunUntilIdle

Source/ThirdParty/WebRTC/5414/Include/base/run_loop.h, строка 98 · prototype

```
void base::RunLoop::RunUntilIdle()
```

Комментарий исходника

```
Run the current RunLoop::Delegate until it doesn't find any tasks or
messages in its queue (it goes idle).
WARNING #1: This may run long (flakily timeout) and even never return! Do
not use this when repeating tasks such as animated web pages
are present.
WARNING #2: This may return too early! For example, if used to run until an
incoming event has occurred but that event depends on a task in
a different queue -- e.g. another TaskRunner or a system event.
Per the warnings above, this tends to lead to flaky tests; prefer
QuitClosure()+Run() when at all possible.
```

<a id="sym-1994246"></a>

## base::RunLoop::running

Source/ThirdParty/WebRTC/5414/Include/base/run_loop.h, строка 100 · function

```
bool base::RunLoop::running() const
```

AST · строки 100–103

```
101 Вызывает DCHECK_CALLED_ON_VALID_SEQUENCE(sequence_checker_)
102 Возвращает running_
```

<a id="sym-1994247"></a>

## base::RunLoop::Quit

Source/ThirdParty/WebRTC/5414/Include/base/run_loop.h, строка 121 · prototype

```
void base::RunLoop::Quit()
```

Комментарий исходника

```
Quit() transitions this RunLoop to a state where no more tasks will be
allowed to run at the run-loop-level of this RunLoop. If invoked from the
owning thread, the effect is immediate; otherwise it is thread-safe but
asynchronous. When the transition takes effect, the underlying message loop
quits this run-loop-level if it is topmost (otherwise the desire to quit
this level is saved until run-levels nested above it are quit).

QuitWhenIdle() results in this RunLoop returning true from
ShouldQuitWhenIdle() at this run-level (the delegate decides when "idle" is
reached). This is also thread-safe.

There can be other nested RunLoops servicing the same task queue. As
mentioned above, quitting one RunLoop has no bearing on the others. Hence,
you may never assume that a call to Quit() will terminate the underlying
message loop. If a nested RunLoop continues running, the target may NEVER
terminate.
```

<a id="sym-1994248"></a>

## base::RunLoop::QuitWhenIdle

Source/ThirdParty/WebRTC/5414/Include/base/run_loop.h, строка 122 · prototype

```
void base::RunLoop::QuitWhenIdle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1994249"></a>

## base::RunLoop::QuitClosure

Source/ThirdParty/WebRTC/5414/Include/base/run_loop.h, строка 147 · prototype

```
RepeatingClosure base::RunLoop::QuitClosure()
```

Комментарий исходника

```
Returns a RepeatingClosure that safely calls Quit() or QuitWhenIdle() (has
no effect if the RunLoop instance is gone).

The closures must be obtained from the thread owning the RunLoop but may
then be invoked from any thread.

Returned closures may be safely:
* Passed to other threads.
* Run() from other threads, though this will quit the RunLoop
asynchronously.
* Run() after the RunLoop has stopped or been destroyed, in which case
they are a no-op).
* Run() before RunLoop::Run(), in which case RunLoop::Run() returns
immediately."

Example:
RunLoop run_loop;
DoFooAsyncAndNotify(run_loop.QuitClosure());
run_loop.Run();

Note that Quit() itself is thread-safe and may be invoked directly if you
have access to the RunLoop reference from another thread (e.g. from a
capturing lambda or test observer).
```

<a id="sym-1994250"></a>

## base::RunLoop::QuitWhenIdleClosure

Source/ThirdParty/WebRTC/5414/Include/base/run_loop.h, строка 148 · prototype

```
RepeatingClosure base::RunLoop::QuitWhenIdleClosure()
```

Реализация для этой записи пока не установлена.

<a id="sym-1994251"></a>

## base::RunLoop::AnyQuitCalled

Source/ThirdParty/WebRTC/5414/Include/base/run_loop.h, строка 151 · prototype

```
bool base::RunLoop::AnyQuitCalled()
```

Комментарий исходника

```
Returns true if Quit() or QuitWhenIdle() was called.
```

<a id="sym-1994252"></a>

## base::RunLoop::IsRunningOnCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/run_loop.h, строка 155 · prototype

```
bool base::RunLoop::IsRunningOnCurrentThread()
```

Комментарий исходника

```
Returns true if there is an active RunLoop on this thread.
Safe to call before RegisterDelegateForCurrentThread().
```

<a id="sym-1994253"></a>

## base::RunLoop::IsNestedOnCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/run_loop.h, строка 160 · prototype

```
bool base::RunLoop::IsNestedOnCurrentThread()
```

Комментарий исходника

```
Returns true if there is an active RunLoop on this thread and it's nested
within another active RunLoop.
Safe to call before RegisterDelegateForCurrentThread().
```

<a id="sym-1994254"></a>

## base::RunLoop::NestingObserver::OnBeginNestedRunLoop

Source/ThirdParty/WebRTC/5414/Include/base/run_loop.h, строка 166 · prototype

```
void base::RunLoop::NestingObserver::OnBeginNestedRunLoop()
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1994255"></a>

## base::RunLoop::NestingObserver::OnExitNestedRunLoop

Source/ThirdParty/WebRTC/5414/Include/base/run_loop.h, строка 168 · function

```
void base::RunLoop::NestingObserver::OnExitNestedRunLoop()
```

AST · строки 168–168

```
168 Пустое тело функции.
```

<a id="sym-1994256"></a>

## base::RunLoop::NestingObserver::~NestingObserver

Source/ThirdParty/WebRTC/5414/Include/base/run_loop.h, строка 171 · prototype

```
base::RunLoop::NestingObserver::~NestingObserver()
```

Явное объявление · строки 171–171

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1994257"></a>

## base::RunLoop::AddNestingObserverOnCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/run_loop.h, строка 174 · prototype

```
void base::RunLoop::AddNestingObserverOnCurrentThread(NestingObserver * observer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994258"></a>

## base::RunLoop::RemoveNestingObserverOnCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/run_loop.h, строка 175 · prototype

```
void base::RunLoop::RemoveNestingObserverOnCurrentThread(NestingObserver * observer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994259"></a>

## base::RunLoop::Delegate::Delegate

Source/ThirdParty/WebRTC/5414/Include/base/run_loop.h, строка 185 · prototype

```
base::RunLoop::Delegate::Delegate()
```

Вхождение вызова · строки 185–185

```
185 В теле другой функции вызывается Delegate(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1994260"></a>

## base::RunLoop::Delegate::Delegate

Source/ThirdParty/WebRTC/5414/Include/base/run_loop.h, строка 186 · prototype

```
base::RunLoop::Delegate::Delegate(const Delegate &)
```

Явное объявление · строки 186–186

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1994261"></a>

## base::RunLoop::Delegate::operator =

Source/ThirdParty/WebRTC/5414/Include/base/run_loop.h, строка 187 · prototype

```
Delegate & base::RunLoop::Delegate::operator =(const Delegate &)
```

Явное объявление · строки 187–187

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1994262"></a>

## base::RunLoop::Delegate::~Delegate

Source/ThirdParty/WebRTC/5414/Include/base/run_loop.h, строка 188 · prototype

```
base::RunLoop::Delegate::~Delegate()
```

Реализация для этой записи пока не установлена.

<a id="sym-1994263"></a>

## base::RunLoop::Delegate::Run

Source/ThirdParty/WebRTC/5414/Include/base/run_loop.h, строка 203 · prototype

```
void base::RunLoop::Delegate::Run(bool application_tasks_allowed,TimeDelta timeout)
```

Явное объявление · строки 203–203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1994264"></a>

## base::RunLoop::Delegate::Quit

Source/ThirdParty/WebRTC/5414/Include/base/run_loop.h, строка 204 · prototype

```
void base::RunLoop::Delegate::Quit()
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1994265"></a>

## base::RunLoop::Delegate::EnsureWorkScheduled

Source/ThirdParty/WebRTC/5414/Include/base/run_loop.h, строка 213 · prototype

```
void base::RunLoop::Delegate::EnsureWorkScheduled()
```

Явное объявление · строки 213–213

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1994266"></a>

## base::RunLoop::Delegate::ShouldQuitWhenIdle

Source/ThirdParty/WebRTC/5414/Include/base/run_loop.h, строка 219 · prototype

```
bool base::RunLoop::Delegate::ShouldQuitWhenIdle()
```

Комментарий исходника

```
Returns the result of this Delegate's |should_quit_when_idle_callback_|.
"protected" so it can be invoked only by the Delegate itself. The
Delegate is expected to quit Run() if this returns true.
```

<a id="sym-1994267"></a>

## base::RunLoop::Delegate::THREAD_CHECKER

Source/ThirdParty/WebRTC/5414/Include/base/run_loop.h, строка 245 · prototype

```
base::RunLoop::Delegate::THREAD_CHECKER(bound_thread_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1873)

Комментарий исходника

```
Thread-affine per its use of TLS.
```

<a id="sym-1994268"></a>

## base::RunLoop::RegisterDelegateForCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/run_loop.h, строка 251 · prototype

```
void base::RunLoop::RegisterDelegateForCurrentThread(Delegate * delegate)
```

Комментарий исходника

```
Registers |delegate| on the current thread. Must be called once and only
once per thread before using RunLoop methods on it. |delegate| is from then
on forever bound to that thread (including its destruction).
```

<a id="sym-1994269"></a>

## base::RunLoop::QuitCurrentDeprecated

Source/ThirdParty/WebRTC/5414/Include/base/run_loop.h, строка 259 · prototype

```
void base::RunLoop::QuitCurrentDeprecated()
```

Комментарий исходника

```
Quits the active RunLoop (when idle) -- there must be one. These were
introduced as prefered temporary replacements to the long deprecated
MessageLoop::Quit(WhenIdle)(Closure) methods. Callers should properly plumb
a reference to the appropriate RunLoop instance (or its QuitClosure)
instead of using these in order to link Run()/Quit() to a single RunLoop
instance and increase readability.
```

<a id="sym-1994270"></a>

## base::RunLoop::QuitCurrentWhenIdleDeprecated

Source/ThirdParty/WebRTC/5414/Include/base/run_loop.h, строка 260 · prototype

```
void base::RunLoop::QuitCurrentWhenIdleDeprecated()
```

Реализация для этой записи пока не установлена.

<a id="sym-1994271"></a>

## base::RunLoop::QuitCurrentWhenIdleClosureDeprecated

Source/ThirdParty/WebRTC/5414/Include/base/run_loop.h, строка 261 · prototype

```
RepeatingClosure base::RunLoop::QuitCurrentWhenIdleClosureDeprecated()
```

Реализация для этой записи пока не установлена.

<a id="sym-1994272"></a>

## base::RunLoop::RunLoopTimeout::RunLoopTimeout

Source/ThirdParty/WebRTC/5414/Include/base/run_loop.h, строка 266 · prototype

```
base::RunLoop::RunLoopTimeout::RunLoopTimeout()
```

Вхождение вызова · строки 266–266

```
266 В теле другой функции вызывается RunLoopTimeout(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1994273"></a>

## base::RunLoop::RunLoopTimeout::~RunLoopTimeout

Source/ThirdParty/WebRTC/5414/Include/base/run_loop.h, строка 267 · prototype

```
base::RunLoop::RunLoopTimeout::~RunLoopTimeout()
```

Реализация для этой записи пока не установлена.

<a id="sym-1994274"></a>

## base::RunLoop::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/run_loop.h, строка 273 · prototype

```
base::RunLoop::FRIEND_TEST_ALL_PREFIXES(SingleThreadTaskExecutorTypedTest,RunLoopQuitOrderAfter)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1994275"></a>

## base::RunLoop::SetTimeoutForCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/run_loop.h, строка 292 · prototype

```
void base::RunLoop::SetTimeoutForCurrentThread(const RunLoopTimeout * timeout)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994276"></a>

## base::RunLoop::GetTimeoutForCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/run_loop.h, строка 293 · prototype

```
const RunLoopTimeout * base::RunLoop::GetTimeoutForCurrentThread()
```

Реализация для этой записи пока не установлена.

<a id="sym-1994277"></a>

## base::RunLoop::BeforeRun

Source/ThirdParty/WebRTC/5414/Include/base/run_loop.h, строка 296 · prototype

```
bool base::RunLoop::BeforeRun()
```

Комментарий исходника

```
Return false to abort the Run.
```

<a id="sym-1994278"></a>

## base::RunLoop::AfterRun

Source/ThirdParty/WebRTC/5414/Include/base/run_loop.h, строка 297 · prototype

```
void base::RunLoop::AfterRun()
```

Реализация для этой записи пока не установлена.

<a id="sym-1994279"></a>

## base::RunLoop::SEQUENCE_CHECKER

Source/ThirdParty/WebRTC/5414/Include/base/run_loop.h, строка 331 · prototype

```
base::RunLoop::SEQUENCE_CHECKER(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1776)

Комментарий исходника

```
RunLoop is not thread-safe. Its state/methods, unless marked as such, may
not be accessed from any other sequence than the thread it was constructed
on. Exception: RunLoop can be safely accessed from one other sequence (or
single parallel task) during Run() -- e.g. to Quit() without having to
plumb ThreatTaskRunnerHandle::Get() throughout a test to repost QuitClosure
to origin thread.
```

<a id="sym-1994280"></a>

## base::ScopedDisallowRunningRunLoop::ScopedDisallowRunningRunLoop

Source/ThirdParty/WebRTC/5414/Include/base/run_loop.h, строка 349 · prototype

```
base::ScopedDisallowRunningRunLoop::ScopedDisallowRunningRunLoop()
```

Вхождение вызова · строки 349–349

```
349 В теле другой функции вызывается ScopedDisallowRunningRunLoop(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1994281"></a>

## base::ScopedDisallowRunningRunLoop::ScopedDisallowRunningRunLoop

Source/ThirdParty/WebRTC/5414/Include/base/run_loop.h, строка 350 · prototype

```
base::ScopedDisallowRunningRunLoop::ScopedDisallowRunningRunLoop(const ScopedDisallowRunningRunLoop &)
```

Явное объявление · строки 350–350

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1994282"></a>

## base::ScopedDisallowRunningRunLoop::operator =

Source/ThirdParty/WebRTC/5414/Include/base/run_loop.h, строка 351 · prototype

```
ScopedDisallowRunningRunLoop & base::ScopedDisallowRunningRunLoop::operator =(const ScopedDisallowRunningRunLoop &)
```

Явное объявление · строки 351–351

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1994283"></a>

## base::ScopedDisallowRunningRunLoop::~ScopedDisallowRunningRunLoop

Source/ThirdParty/WebRTC/5414/Include/base/run_loop.h, строка 353 · prototype

```
base::ScopedDisallowRunningRunLoop::~ScopedDisallowRunningRunLoop()
```

Реализация для этой записи пока не установлена.

<a id="sym-1994284"></a>

## base::LockFreeAddressHashSet::LockFreeAddressHashSet

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/lock_free_address_hash_set.h, строка 46 · prototype

```
base::LockFreeAddressHashSet::LockFreeAddressHashSet(size_t buckets_count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994285"></a>

## base::LockFreeAddressHashSet::~LockFreeAddressHashSet

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/lock_free_address_hash_set.h, строка 47 · prototype

```
base::LockFreeAddressHashSet::~LockFreeAddressHashSet()
```

Реализация для этой записи пока не установлена.

<a id="sym-1994286"></a>

## base::LockFreeAddressHashSet::Contains

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/lock_free_address_hash_set.h, строка 51 · prototype

```
ALWAYS_INLINE bool base::LockFreeAddressHashSet::Contains(void * key) const
```

[Разбор связанной реализации](symbols-1995.md#sym-1994297)

Комментарий исходника

```
Checks if the |key| is in the set. Can be executed concurrently with
|Insert|, |Remove|, and |Contains| operations.
```

<a id="sym-1994287"></a>

## base::LockFreeAddressHashSet::Remove

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/lock_free_address_hash_set.h, строка 56 · prototype

```
ALWAYS_INLINE void base::LockFreeAddressHashSet::Remove(void * key)
```

[Разбор связанной реализации](symbols-1995.md#sym-1994298)

Комментарий исходника

```
Removes the |key| from the set. The key must be present in the set before
the invocation.
Concurrent execution of |Insert|, |Remove|, or |Copy| is not supported.
```

<a id="sym-1994288"></a>

## base::LockFreeAddressHashSet::Insert

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/lock_free_address_hash_set.h, строка 61 · prototype

```
void base::LockFreeAddressHashSet::Insert(void * key)
```

Комментарий исходника

```
Inserts the |key| into the set. The key must not be present in the set
before the invocation.
Concurrent execution of |Insert|, |Remove|, or |Copy| is not supported.
```

<a id="sym-1994289"></a>

## base::LockFreeAddressHashSet::Copy

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/lock_free_address_hash_set.h, строка 66 · prototype

```
void base::LockFreeAddressHashSet::Copy(const LockFreeAddressHashSet & other)
```

Комментарий исходника

```
Copies contents of |other| set into the current set. The current set
must be empty before the call.
Concurrent execution of |Insert|, |Remove|, or |Copy| is not supported.
```

<a id="sym-1994290"></a>

## base::LockFreeAddressHashSet::buckets_count

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/lock_free_address_hash_set.h, строка 68 · function

```
size_t base::LockFreeAddressHashSet::buckets_count() const
```

Возвращает результат buckets_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–68

```
68 Возвращает buckets_.size()
```

<a id="sym-1994291"></a>

## base::LockFreeAddressHashSet::size

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/lock_free_address_hash_set.h, строка 69 · function

```
size_t base::LockFreeAddressHashSet::size() const
```

AST · строки 69–69

```
69 Возвращает size_
```

<a id="sym-1994292"></a>

## base::LockFreeAddressHashSet::load_factor

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/lock_free_address_hash_set.h, строка 72 · function

```
float base::LockFreeAddressHashSet::load_factor() const
```

AST · строки 72–72

```
72 Возвращает 1.f * size() / buckets_.size()
```

<a id="sym-1994293"></a>

## base::LockFreeAddressHashSet::Node::Node

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/lock_free_address_hash_set.h, строка 78 · prototype

```
ALWAYS_INLINE base::LockFreeAddressHashSet::Node::Node(void * key,Node * next)
```

[Разбор связанной реализации](symbols-1995.md#sym-1994296)

<a id="sym-1994294"></a>

## base::LockFreeAddressHashSet::Hash

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/lock_free_address_hash_set.h, строка 83 · prototype

```
ALWAYS_INLINE uint32_t base::LockFreeAddressHashSet::Hash(void * key)
```

[Разбор связанной реализации](symbols-1995.md#sym-1994300)

<a id="sym-1994295"></a>

## base::LockFreeAddressHashSet::FindNode

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/lock_free_address_hash_set.h, строка 84 · prototype

```
ALWAYS_INLINE Node * base::LockFreeAddressHashSet::FindNode(void * key) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 97](symbols-1995.md#sym-1994297)

<a id="sym-1994296"></a>

## base::LockFreeAddressHashSet::Node::Node

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/lock_free_address_hash_set.h, строка 91 · function

```
ALWAYS_INLINE base::LockFreeAddressHashSet::Node::Node(void * key,Node * next)
```

Передаёт управление this->key.store с аргументами key, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 91–94

```
93 Вызывает this->key.store(key, std::memory_order_relaxed)
```

<a id="sym-1994297"></a>

## base::LockFreeAddressHashSet::Contains

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/lock_free_address_hash_set.h, строка 96 · function

```
ALWAYS_INLINE bool base::LockFreeAddressHashSet::Contains(void * key) const
```

AST · строки 96–98

```
97 Возвращает FindNode(key) != nullptr
```

<a id="sym-1994298"></a>

## base::LockFreeAddressHashSet::Remove

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/lock_free_address_hash_set.h, строка 100 · function

```
ALWAYS_INLINE void base::LockFreeAddressHashSet::Remove(void * key)
```

AST · строки 100–108

```
101 Объявляет — Node* node = FindNode(key);
102 Вызывает DCHECK_NE(node, nullptr)
106 Вызывает node->key.store(nullptr, std::memory_order_relaxed)
107 Операция — --size_
```

<a id="sym-1994299"></a>

## base::LockFreeAddressHashSet::FindNode

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/lock_free_address_hash_set.h, строка 110 · function

```
ALWAYS_INLINE LockFreeAddressHashSet::Node * base::LockFreeAddressHashSet::FindNode(void * key) const
```

AST · строки 110–125

```
112 Вызывает DCHECK_NE(key, nullptr)
113 Объявляет — const std::atomic<Node*>& bucket = buckets_[Hash(key) & bucket_mask_];
119 Цикл — for (Node* node = bucket.load(std::memory_order_acquire); node != nullptr; node = node->next)
121   Если (node->key.load(std::memory_order_relaxed) == key)
122     Возвращает node
124 Возвращает nullptr
```

<a id="sym-1994300"></a>

## base::LockFreeAddressHashSet::Hash

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/lock_free_address_hash_set.h, строка 128 · function

```
ALWAYS_INLINE uint32_t base::LockFreeAddressHashSet::Hash(void * key)
```

AST · строки 128–133

```
130 Объявляет — constexpr uintptr_t random_bits = static_cast<uintptr_t>(0x4bfdb9df5a6f243b);
131 Объявляет — uint64_t k = reinterpret_cast<uintptr_t>(key);
132 Возвращает static_cast<uint32_t>((k * random_bits) >> 32)
```

<a id="sym-1994301"></a>

## base::PoissonAllocationSampler::SamplesObserver::~SamplesObserver

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/poisson_allocation_sampler.h, строка 47 · prototype

```
base::PoissonAllocationSampler::SamplesObserver::~SamplesObserver()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1994302"></a>

## base::PoissonAllocationSampler::SamplesObserver::SampleAdded

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/poisson_allocation_sampler.h, строка 48 · prototype

```
void base::PoissonAllocationSampler::SamplesObserver::SampleAdded(void * address,size_t size,size_t total,AllocatorType type,const char * context)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1994303"></a>

## base::PoissonAllocationSampler::SamplesObserver::SampleRemoved

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/poisson_allocation_sampler.h, строка 53 · prototype

```
void base::PoissonAllocationSampler::SamplesObserver::SampleRemoved(void * address)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1994304"></a>

## base::PoissonAllocationSampler::ScopedMuteThreadSamples::ScopedMuteThreadSamples

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/poisson_allocation_sampler.h, строка 63 · prototype

```
base::PoissonAllocationSampler::ScopedMuteThreadSamples::ScopedMuteThreadSamples()
```

Вхождение вызова · строки 63–63

```
63 В теле другой функции вызывается ScopedMuteThreadSamples(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1994305"></a>

## base::PoissonAllocationSampler::ScopedMuteThreadSamples::~ScopedMuteThreadSamples

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/poisson_allocation_sampler.h, строка 64 · prototype

```
base::PoissonAllocationSampler::ScopedMuteThreadSamples::~ScopedMuteThreadSamples()
```

Реализация для этой записи пока не установлена.

<a id="sym-1994306"></a>

## base::PoissonAllocationSampler::ScopedMuteThreadSamples::ScopedMuteThreadSamples

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/poisson_allocation_sampler.h, строка 66 · prototype

```
base::PoissonAllocationSampler::ScopedMuteThreadSamples::ScopedMuteThreadSamples(const ScopedMuteThreadSamples &)
```

Явное объявление · строки 66–66

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1994307"></a>

## base::PoissonAllocationSampler::ScopedMuteThreadSamples::operator =

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/poisson_allocation_sampler.h, строка 67 · prototype

```
ScopedMuteThreadSamples & base::PoissonAllocationSampler::ScopedMuteThreadSamples::operator =(const ScopedMuteThreadSamples &)
```

Явное объявление · строки 67–67

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1994308"></a>

## base::PoissonAllocationSampler::ScopedMuteThreadSamples::IsMuted

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/poisson_allocation_sampler.h, строка 69 · prototype

```
bool base::PoissonAllocationSampler::ScopedMuteThreadSamples::IsMuted()
```

Реализация для этой записи пока не установлена.

<a id="sym-1994309"></a>

## base::PoissonAllocationSampler::ScopedSuppressRandomnessForTesting::ScopedSuppressRandomnessForTesting

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/poisson_allocation_sampler.h, строка 76 · prototype

```
base::PoissonAllocationSampler::ScopedSuppressRandomnessForTesting::ScopedSuppressRandomnessForTesting()
```

Вхождение вызова · строки 76–76

```
76 В теле другой функции вызывается ScopedSuppressRandomnessForTesting(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1994310"></a>

## base::PoissonAllocationSampler::ScopedSuppressRandomnessForTesting::~ScopedSuppressRandomnessForTesting

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/poisson_allocation_sampler.h, строка 77 · prototype

```
base::PoissonAllocationSampler::ScopedSuppressRandomnessForTesting::~ScopedSuppressRandomnessForTesting()
```

Реализация для этой записи пока не установлена.

<a id="sym-1994311"></a>

## base::PoissonAllocationSampler::ScopedSuppressRandomnessForTesting::ScopedSuppressRandomnessForTesting

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/poisson_allocation_sampler.h, строка 79 · prototype

```
base::PoissonAllocationSampler::ScopedSuppressRandomnessForTesting::ScopedSuppressRandomnessForTesting(const ScopedSuppressRandomnessForTesting &)
```

Явное объявление · строки 79–79

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1994312"></a>

## base::PoissonAllocationSampler::ScopedSuppressRandomnessForTesting::operator =

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/poisson_allocation_sampler.h, строка 81 · prototype

```
ScopedSuppressRandomnessForTesting & base::PoissonAllocationSampler::ScopedSuppressRandomnessForTesting::operator =(const ScopedSuppressRandomnessForTesting &)
```

Явное объявление · строки 81–81

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1994313"></a>

## base::PoissonAllocationSampler::ScopedSuppressRandomnessForTesting::IsSuppressed

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/poisson_allocation_sampler.h, строка 84 · prototype

```
bool base::PoissonAllocationSampler::ScopedSuppressRandomnessForTesting::IsSuppressed()
```

Реализация для этой записи пока не установлена.

<a id="sym-1994314"></a>

## base::PoissonAllocationSampler::Init

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/poisson_allocation_sampler.h, строка 89 · prototype

```
void base::PoissonAllocationSampler::Init()
```

Комментарий исходника

```
Must be called early during the process initialization. It creates and
reserves a TLS slot.
```

<a id="sym-1994315"></a>

## base::PoissonAllocationSampler::SetHooksInstallCallback

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/poisson_allocation_sampler.h, строка 99 · prototype

```
void base::PoissonAllocationSampler::SetHooksInstallCallback(void (* hooks_install_callback)())
```

Комментарий исходника

```
This is an entry point for plugging in an external allocator.
Profiler will invoke the provided callback upon initialization.
The callback should install hooks onto the corresponding memory allocator
and make them invoke PoissonAllocationSampler::RecordAlloc and
PoissonAllocationSampler::RecordFree upon corresponding allocation events.

If the method is called after profiler is initialized, the callback
is invoked right away.
```

<a id="sym-1994316"></a>

## base::PoissonAllocationSampler::AddSamplesObserver

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/poisson_allocation_sampler.h, строка 101 · prototype

```
void base::PoissonAllocationSampler::AddSamplesObserver(SamplesObserver *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994317"></a>

## base::PoissonAllocationSampler::RemoveSamplesObserver

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/poisson_allocation_sampler.h, строка 109 · prototype

```
void base::PoissonAllocationSampler::RemoveSamplesObserver(SamplesObserver *)
```

Комментарий исходника

```
Note: After an observer is removed it is still possible to receive
a notification to that observer. This is not a problem currently as
the only client of this interface is the base::SamplingHeapProfiler,
which is a singleton.
If there's a need for this functionality in the future, one might
want to put observers notification loop under a reader-writer lock.
```

<a id="sym-1994318"></a>

## base::PoissonAllocationSampler::SetSamplingInterval

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/poisson_allocation_sampler.h, строка 113 · prototype

```
void base::PoissonAllocationSampler::SetSamplingInterval(size_t sampling_interval_bytes)
```

Комментарий исходника

```
Sets the mean number of bytes that will be allocated before taking a
sample.
```

<a id="sym-1994319"></a>

## base::PoissonAllocationSampler::SamplingInterval

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/poisson_allocation_sampler.h, строка 116 · prototype

```
size_t base::PoissonAllocationSampler::SamplingInterval() const
```

Комментарий исходника

```
Returns the current mean sampling interval, in bytes.
```

<a id="sym-1994320"></a>

## base::PoissonAllocationSampler::RecordAlloc

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/poisson_allocation_sampler.h, строка 118 · prototype

```
void base::PoissonAllocationSampler::RecordAlloc(void * address,size_t,AllocatorType,const char * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994321"></a>

## base::PoissonAllocationSampler::RecordFree

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/poisson_allocation_sampler.h, строка 122 · prototype

```
ALWAYS_INLINE void base::PoissonAllocationSampler::RecordFree(void * address)
```

[Разбор связанной реализации](symbols-1995.md#sym-1994341)

<a id="sym-1994322"></a>

## base::PoissonAllocationSampler::Get

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/poisson_allocation_sampler.h, строка 124 · prototype

```
PoissonAllocationSampler * base::PoissonAllocationSampler::Get()
```

Реализация для этой записи пока не установлена.

<a id="sym-1994323"></a>

## base::PoissonAllocationSampler::PoissonAllocationSampler

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/poisson_allocation_sampler.h, строка 126 · prototype

```
base::PoissonAllocationSampler::PoissonAllocationSampler(const PoissonAllocationSampler &)
```

Явное объявление · строки 126–126

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1994324"></a>

## base::PoissonAllocationSampler::operator =

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/poisson_allocation_sampler.h, строка 127 · prototype

```
PoissonAllocationSampler & base::PoissonAllocationSampler::operator =(const PoissonAllocationSampler &)
```

Явное объявление · строки 127–127

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1994325"></a>

## base::PoissonAllocationSampler::AreHookedSamplesMuted

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/poisson_allocation_sampler.h, строка 132 · prototype

```
bool base::PoissonAllocationSampler::AreHookedSamplesMuted()
```

Комментарий исходника

```
Returns true if a ScopedMuteHookedSamplesForTesting exists. Only friends
can create a ScopedMuteHookedSamplesForTesting but anyone can check the
status of this. This can be read from any thread.
```

<a id="sym-1994326"></a>

## base::PoissonAllocationSampler::ScopedMuteHookedSamplesForTesting::ScopedMuteHookedSamplesForTesting

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/poisson_allocation_sampler.h, строка 149 · prototype

```
base::PoissonAllocationSampler::ScopedMuteHookedSamplesForTesting::ScopedMuteHookedSamplesForTesting()
```

Вхождение вызова · строки 149–149

```
149 В теле другой функции вызывается ScopedMuteHookedSamplesForTesting(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1994327"></a>

## base::PoissonAllocationSampler::ScopedMuteHookedSamplesForTesting::~ScopedMuteHookedSamplesForTesting

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/poisson_allocation_sampler.h, строка 150 · prototype

```
base::PoissonAllocationSampler::ScopedMuteHookedSamplesForTesting::~ScopedMuteHookedSamplesForTesting()
```

Реализация для этой записи пока не установлена.

<a id="sym-1994328"></a>

## base::PoissonAllocationSampler::ScopedMuteHookedSamplesForTesting::ScopedMuteHookedSamplesForTesting

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/poisson_allocation_sampler.h, строка 152 · prototype

```
base::PoissonAllocationSampler::ScopedMuteHookedSamplesForTesting::ScopedMuteHookedSamplesForTesting(const ScopedMuteHookedSamplesForTesting &)
```

Явное объявление · строки 152–152

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1994329"></a>

## base::PoissonAllocationSampler::ScopedMuteHookedSamplesForTesting::operator =

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/poisson_allocation_sampler.h, строка 154 · prototype

```
ScopedMuteHookedSamplesForTesting & base::PoissonAllocationSampler::ScopedMuteHookedSamplesForTesting::operator =(const ScopedMuteHookedSamplesForTesting &)
```

Явное объявление · строки 154–154

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1994330"></a>

## base::PoissonAllocationSampler::PoissonAllocationSampler

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/poisson_allocation_sampler.h, строка 161 · prototype

```
base::PoissonAllocationSampler::PoissonAllocationSampler()
```

Реализация для этой записи пока не установлена.

<a id="sym-1994331"></a>

## base::PoissonAllocationSampler::~PoissonAllocationSampler

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/poisson_allocation_sampler.h, строка 162 · prototype

```
base::PoissonAllocationSampler::~PoissonAllocationSampler()
```

Явное объявление · строки 162–162

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1994332"></a>

## base::PoissonAllocationSampler::InstallAllocatorHooksOnce

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/poisson_allocation_sampler.h, строка 167 · prototype

```
void base::PoissonAllocationSampler::InstallAllocatorHooksOnce()
```

Комментарий исходника

```
Installs allocator hooks if they weren't already installed. This is not
static to ensure that allocator hooks can't be installed unless the
PoissonAllocationSampler singleton exists.
```

<a id="sym-1994333"></a>

## base::PoissonAllocationSampler::GetNextSampleInterval

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/poisson_allocation_sampler.h, строка 169 · prototype

```
size_t base::PoissonAllocationSampler::GetNextSampleInterval(size_t base_interval)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994334"></a>

## base::PoissonAllocationSampler::sampled_addresses_set

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/poisson_allocation_sampler.h, строка 173 · prototype

```
LockFreeAddressHashSet & base::PoissonAllocationSampler::sampled_addresses_set()
```

Комментарий исходника

```
Return the set of sampled addresses. This is only valid to call after
Init().
```

<a id="sym-1994335"></a>

## base::PoissonAllocationSampler::DoRecordAlloc

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/poisson_allocation_sampler.h, строка 175 · prototype

```
void base::PoissonAllocationSampler::DoRecordAlloc(intptr_t accumulated_bytes,size_t size,void * address,AllocatorType type,const char * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994336"></a>

## base::PoissonAllocationSampler::DoRecordFree

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/poisson_allocation_sampler.h, строка 180 · prototype

```
void base::PoissonAllocationSampler::DoRecordFree(void * address)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994337"></a>

## base::PoissonAllocationSampler::BalanceAddressesHashSet

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/poisson_allocation_sampler.h, строка 182 · prototype

```
void base::PoissonAllocationSampler::BalanceAddressesHashSet()
```

Реализация для этой записи пока не установлена.

<a id="sym-1994338"></a>

## base::PoissonAllocationSampler::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/poisson_allocation_sampler.h, строка 190 · prototype

```
std::vector<SamplesObserver * > observers_ base::PoissonAllocationSampler::GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-609)

Комментарий исходника

```
The |observers_| list is guarded by |mutex_|, however a copy of it
is made before invoking the observers (to avoid performing expensive
operations under the lock) as such the SamplesObservers themselves need
to be thread-safe and support being invoked racily after
RemoveSamplesObserver().
```

<a id="sym-1994339"></a>

## base::PoissonAllocationSampler::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/poisson_allocation_sampler.h, строка 197 · prototype

```
base::PoissonAllocationSampler::FRIEND_TEST_ALL_PREFIXES(PoissonAllocationSamplerTest,MuteHooksWithoutInit)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1994340"></a>

## base::PoissonAllocationSampler::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/poisson_allocation_sampler.h, строка 198 · prototype

```
base::PoissonAllocationSampler::FRIEND_TEST_ALL_PREFIXES(SamplingHeapProfilerTest,HookedAllocatorMuted)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1994341"></a>

## base::PoissonAllocationSampler::RecordFree

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/poisson_allocation_sampler.h, строка 202 · function

```
ALWAYS_INLINE void base::PoissonAllocationSampler::RecordFree(void * address)
```

AST · строки 202–207

```
203 Если (UNLIKELY(address == nullptr))
204   Завершает вызов без значения
205 Если (UNLIKELY(sampled_addresses_set().Contains(address)))
206   Вызывает instance_->DoRecordFree(address)
```

<a id="sym-1994342"></a>

## base::SamplingHeapProfiler::Sample::Sample

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/sampling_heap_profiler.h, строка 36 · prototype

```
base::SamplingHeapProfiler::Sample::Sample(const Sample &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994343"></a>

## base::SamplingHeapProfiler::Sample::~Sample

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/sampling_heap_profiler.h, строка 37 · prototype

```
base::SamplingHeapProfiler::Sample::~Sample()
```

Реализация для этой записи пока не установлена.

<a id="sym-1994344"></a>

## base::SamplingHeapProfiler::Sample::Sample

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/sampling_heap_profiler.h, строка 53 · prototype

```
base::SamplingHeapProfiler::Sample::Sample(size_t size,size_t total,uint32_t ordinal)
```

Комментарий исходника

```
Public for testing.
```

<a id="sym-1994345"></a>

## base::SamplingHeapProfiler::Start

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/sampling_heap_profiler.h, строка 76 · prototype

```
uint32_t base::SamplingHeapProfiler::Start()
```

Комментарий исходника

```
Starts collecting allocation samples. Returns the current profile_id.
This value can then be passed to |GetSamples| to retrieve only samples
recorded since the corresponding |Start| invocation.
```

<a id="sym-1994346"></a>

## base::SamplingHeapProfiler::Stop

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/sampling_heap_profiler.h, строка 79 · prototype

```
void base::SamplingHeapProfiler::Stop()
```

Комментарий исходника

```
Stops recording allocation samples.
```

<a id="sym-1994347"></a>

## base::SamplingHeapProfiler::SetSamplingInterval

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/sampling_heap_profiler.h, строка 82 · prototype

```
void base::SamplingHeapProfiler::SetSamplingInterval(size_t sampling_interval_bytes)
```

Комментарий исходника

```
Sets sampling interval in bytes.
```

<a id="sym-1994348"></a>

## base::SamplingHeapProfiler::SetRecordThreadNames

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/sampling_heap_profiler.h, строка 85 · prototype

```
void base::SamplingHeapProfiler::SetRecordThreadNames(bool value)
```

Комментарий исходника

```
Enables recording thread name that made the sampled allocation.
```

<a id="sym-1994349"></a>

## base::SamplingHeapProfiler::CachedThreadName

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/sampling_heap_profiler.h, строка 88 · prototype

```
const char * base::SamplingHeapProfiler::CachedThreadName()
```

Комментарий исходника

```
Returns the current thread name.
```

<a id="sym-1994350"></a>

## base::SamplingHeapProfiler::GetSamples

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/sampling_heap_profiler.h, строка 95 · prototype

```
std::vector<Sample> base::SamplingHeapProfiler::GetSamples(uint32_t profile_id)
```

Комментарий исходника

```
Returns current samples recorded for the profile session.
If |profile_id| is set to the value returned by the |Start| method,
it returns only the samples recorded after the corresponding |Start|
invocation. To retrieve all the collected samples |profile_id| must be
set to 0.
```

<a id="sym-1994351"></a>

## base::SamplingHeapProfiler::GetStrings

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/sampling_heap_profiler.h, строка 98 · prototype

```
std::vector<const char * > base::SamplingHeapProfiler::GetStrings()
```

Комментарий исходника

```
List of strings used in the profile call stacks.
```

<a id="sym-1994352"></a>

## base::SamplingHeapProfiler::CaptureStackTrace

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/sampling_heap_profiler.h, строка 103 · prototype

```
void ** base::SamplingHeapProfiler::CaptureStackTrace(void ** frames,size_t max_entries,size_t * count)
```

Комментарий исходника

```
Captures up to |max_entries| stack frames using the buffer pointed by
|frames|. Puts the number of captured frames into the |count| output
parameters. Returns the pointer to the topmost frame.
```

<a id="sym-1994353"></a>

## base::SamplingHeapProfiler::Init

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/sampling_heap_profiler.h, строка 105 · prototype

```
void base::SamplingHeapProfiler::Init()
```

Реализация для этой записи пока не установлена.

<a id="sym-1994354"></a>

## base::SamplingHeapProfiler::Get

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/sampling_heap_profiler.h, строка 106 · prototype

```
SamplingHeapProfiler * base::SamplingHeapProfiler::Get()
```

Реализация для этой записи пока не установлена.

<a id="sym-1994355"></a>

## base::SamplingHeapProfiler::SamplingHeapProfiler

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/sampling_heap_profiler.h, строка 108 · prototype

```
base::SamplingHeapProfiler::SamplingHeapProfiler(const SamplingHeapProfiler &)
```

Явное объявление · строки 108–108

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1994356"></a>

## base::SamplingHeapProfiler::operator =

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/sampling_heap_profiler.h, строка 109 · prototype

```
SamplingHeapProfiler & base::SamplingHeapProfiler::operator =(const SamplingHeapProfiler &)
```

Явное объявление · строки 109–109

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1994357"></a>

## base::SamplingHeapProfiler::OnThreadNameChanged

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/sampling_heap_profiler.h, строка 112 · prototype

```
void base::SamplingHeapProfiler::OnThreadNameChanged(const char * name)
```

Комментарий исходника

```
ThreadIdNameManager::Observer implementation:
```

<a id="sym-1994358"></a>

## base::SamplingHeapProfiler::SamplingHeapProfiler

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/sampling_heap_profiler.h, строка 115 · prototype

```
base::SamplingHeapProfiler::SamplingHeapProfiler()
```

Реализация для этой записи пока не установлена.

<a id="sym-1994359"></a>

## base::SamplingHeapProfiler::SampleAdded

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/sampling_heap_profiler.h, строка 119 · prototype

```
void base::SamplingHeapProfiler::SampleAdded(void * address,size_t size,size_t total,PoissonAllocationSampler::AllocatorType type,const char * context)
```

Комментарий исходника

```
PoissonAllocationSampler::SamplesObserver
```

<a id="sym-1994360"></a>

## base::SamplingHeapProfiler::SampleRemoved

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/sampling_heap_profiler.h, строка 124 · prototype

```
void base::SamplingHeapProfiler::SampleRemoved(void * address)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994361"></a>

## base::SamplingHeapProfiler::CaptureNativeStack

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/sampling_heap_profiler.h, строка 126 · prototype

```
void base::SamplingHeapProfiler::CaptureNativeStack(const char * context,Sample * sample)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994362"></a>

## base::SamplingHeapProfiler::RecordString

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/sampling_heap_profiler.h, строка 127 · prototype

```
const char * base::SamplingHeapProfiler::RecordString(const char * string)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994363"></a>

## base::SamplingHeapProfiler::ClearSamplesForTesting

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/sampling_heap_profiler.h, строка 133 · prototype

```
void base::SamplingHeapProfiler::ClearSamplesForTesting()
```

Комментарий исходника

```
Delete all samples recorded, to ensure the profiler is in a consistent
state at the beginning of a test. This should only be called within the
scope of a PoissonAllocationSampler::ScopedMuteHookedSamplesForTesting so
that new hooked samples don't arrive while it's running.
```

<a id="sym-1994364"></a>

## base::SamplingHeapProfiler::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/sampling_heap_profiler.h, строка 139 · prototype

```
std::unordered_map<void *,Sample> samples_ base::SamplingHeapProfiler::GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-609)

Комментарий исходника

```
Samples of the currently live allocations.
```

<a id="sym-1994365"></a>

## base::SamplingHeapProfiler::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/sampling_heap_profiler/sampling_heap_profiler.h, строка 142 · prototype

```
std::unordered_set<const char * > strings_ base::SamplingHeapProfiler::GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-609)

Комментарий исходника

```
Contains pointers to static sample context strings that are never deleted.
```

<a id="sym-1994366"></a>

## base::ScopedAddFeatureFlags::ScopedAddFeatureFlags

Source/ThirdParty/WebRTC/5414/Include/base/scoped_add_feature_flags.h, строка 26 · prototype

```
base::ScopedAddFeatureFlags::ScopedAddFeatureFlags(CommandLine * command_line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994367"></a>

## base::ScopedAddFeatureFlags::ScopedAddFeatureFlags

Source/ThirdParty/WebRTC/5414/Include/base/scoped_add_feature_flags.h, строка 28 · prototype

```
base::ScopedAddFeatureFlags::ScopedAddFeatureFlags(const ScopedAddFeatureFlags &)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1994368"></a>

## base::ScopedAddFeatureFlags::operator =

Source/ThirdParty/WebRTC/5414/Include/base/scoped_add_feature_flags.h, строка 29 · prototype

```
ScopedAddFeatureFlags & base::ScopedAddFeatureFlags::operator =(const ScopedAddFeatureFlags &)
```

Явное объявление · строки 29–29

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1994369"></a>

## base::ScopedAddFeatureFlags::~ScopedAddFeatureFlags

Source/ThirdParty/WebRTC/5414/Include/base/scoped_add_feature_flags.h, строка 31 · prototype

```
base::ScopedAddFeatureFlags::~ScopedAddFeatureFlags()
```

Реализация для этой записи пока не установлена.

<a id="sym-1994370"></a>

## base::ScopedAddFeatureFlags::EnableIfNotSet

Source/ThirdParty/WebRTC/5414/Include/base/scoped_add_feature_flags.h, строка 34 · prototype

```
void base::ScopedAddFeatureFlags::EnableIfNotSet(const Feature & feature)
```

Комментарий исходника

```
Any existing (user set) enable/disable takes precedence.
```

<a id="sym-1994371"></a>

## base::ScopedAddFeatureFlags::DisableIfNotSet

Source/ThirdParty/WebRTC/5414/Include/base/scoped_add_feature_flags.h, строка 35 · prototype

```
void base::ScopedAddFeatureFlags::DisableIfNotSet(const Feature & feature)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994372"></a>

## base::ScopedAddFeatureFlags::EnableIfNotSetWithParameter

Source/ThirdParty/WebRTC/5414/Include/base/scoped_add_feature_flags.h, строка 36 · prototype

```
void base::ScopedAddFeatureFlags::EnableIfNotSetWithParameter(const Feature & feature,StringPiece name,StringPiece value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994373"></a>

## base::ScopedAddFeatureFlags::IsEnabled

Source/ThirdParty/WebRTC/5414/Include/base/scoped_add_feature_flags.h, строка 41 · prototype

```
bool base::ScopedAddFeatureFlags::IsEnabled(const Feature & feature)
```

Комментарий исходника

```
Check if the feature is enabled from command line or functions above
```

<a id="sym-1994374"></a>

## base::ScopedAddFeatureFlags::IsEnabledWithParameter

Source/ThirdParty/WebRTC/5414/Include/base/scoped_add_feature_flags.h, строка 46 · prototype

```
bool base::ScopedAddFeatureFlags::IsEnabledWithParameter(const Feature & feature,StringPiece parameter_name,StringPiece parameter_value)
```

Комментарий исходника

```
Check if the feature with the given parameter name and value is enabled
from command line or functions above. An empty parameter name means that we
are checking if the feature is enabled without any parameter.
```

<a id="sym-1994375"></a>

## base::ScopedAddFeatureFlags::AddFeatureIfNotSet

Source/ThirdParty/WebRTC/5414/Include/base/scoped_add_feature_flags.h, строка 51 · prototype

```
void base::ScopedAddFeatureFlags::AddFeatureIfNotSet(const Feature & feature,StringPiece suffix,bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994376"></a>

## base::ScopedClearLastErrorBase::ScopedClearLastErrorBase

Source/ThirdParty/WebRTC/5414/Include/base/scoped_clear_last_error.h, строка 24 · function

```
base::ScopedClearLastErrorBase::ScopedClearLastErrorBase()
```

AST · строки 24–24

```
24 Инициализирует — : last_errno_(errno)
24 Записывает в errno значение 0
```

<a id="sym-1994377"></a>

## base::ScopedClearLastErrorBase::ScopedClearLastErrorBase

Source/ThirdParty/WebRTC/5414/Include/base/scoped_clear_last_error.h, строка 25 · prototype

```
base::ScopedClearLastErrorBase::ScopedClearLastErrorBase(const ScopedClearLastErrorBase &)
```

Явное объявление · строки 25–25

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1994378"></a>

## base::ScopedClearLastErrorBase::operator =

Source/ThirdParty/WebRTC/5414/Include/base/scoped_clear_last_error.h, строка 26 · prototype

```
ScopedClearLastErrorBase & base::ScopedClearLastErrorBase::operator =(const ScopedClearLastErrorBase &)
```

Явное объявление · строки 26–26

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1994379"></a>

## base::ScopedClearLastErrorBase::~ScopedClearLastErrorBase

Source/ThirdParty/WebRTC/5414/Include/base/scoped_clear_last_error.h, строка 27 · function

```
base::ScopedClearLastErrorBase::~ScopedClearLastErrorBase()
```

Выполняет присваивание errno из last_errno_. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 27–27

```
27 Записывает в errno значение last_errno_
```

<a id="sym-1994380"></a>

## base::ScopedClearLastError::ScopedClearLastError

Source/ThirdParty/WebRTC/5414/Include/base/scoped_clear_last_error.h, строка 38 · prototype

```
base::ScopedClearLastError::ScopedClearLastError()
```

Вхождение вызова · строки 38–38

```
38 В теле другой функции вызывается ScopedClearLastError(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1994381"></a>

## base::ScopedClearLastError::ScopedClearLastError

Source/ThirdParty/WebRTC/5414/Include/base/scoped_clear_last_error.h, строка 39 · prototype

```
base::ScopedClearLastError::ScopedClearLastError(const ScopedClearLastError &)
```

Явное объявление · строки 39–39

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1994382"></a>

## base::ScopedClearLastError::operator =

Source/ThirdParty/WebRTC/5414/Include/base/scoped_clear_last_error.h, строка 40 · prototype

```
ScopedClearLastError & base::ScopedClearLastError::operator =(const ScopedClearLastError &)
```

Явное объявление · строки 40–40

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1994383"></a>

## base::ScopedClearLastError::~ScopedClearLastError

Source/ThirdParty/WebRTC/5414/Include/base/scoped_clear_last_error.h, строка 41 · prototype

```
base::ScopedClearLastError::~ScopedClearLastError()
```

Реализация для этой записи пока не установлена.

<a id="sym-1994384"></a>

## base::ScopedEnvironmentVariableOverride::ScopedEnvironmentVariableOverride

Source/ThirdParty/WebRTC/5414/Include/base/scoped_environment_variable_override.h, строка 21 · prototype

```
base::ScopedEnvironmentVariableOverride::ScopedEnvironmentVariableOverride(const std::string & variable_name,const std::string & value)
```

Вхождение вызова · строки 21–22

```
21 В теле другой функции вызывается ScopedEnvironmentVariableOverride(const std::string& variable_name, const std::string& value). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1994385"></a>

## base::ScopedEnvironmentVariableOverride::ScopedEnvironmentVariableOverride

Source/ThirdParty/WebRTC/5414/Include/base/scoped_environment_variable_override.h, строка 24 · prototype

```
base::ScopedEnvironmentVariableOverride::ScopedEnvironmentVariableOverride(const std::string & variable_name)
```

Комментарий исходника

```
Unset the variable.
```

<a id="sym-1994386"></a>

## base::ScopedEnvironmentVariableOverride::ScopedEnvironmentVariableOverride

Source/ThirdParty/WebRTC/5414/Include/base/scoped_environment_variable_override.h, строка 25 · prototype

```
base::ScopedEnvironmentVariableOverride::ScopedEnvironmentVariableOverride(ScopedEnvironmentVariableOverride &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994387"></a>

## base::ScopedEnvironmentVariableOverride::operator =

Source/ThirdParty/WebRTC/5414/Include/base/scoped_environment_variable_override.h, строка 26 · prototype

```
ScopedEnvironmentVariableOverride & base::ScopedEnvironmentVariableOverride::operator =(ScopedEnvironmentVariableOverride &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994388"></a>

## base::ScopedEnvironmentVariableOverride::~ScopedEnvironmentVariableOverride

Source/ThirdParty/WebRTC/5414/Include/base/scoped_environment_variable_override.h, строка 28 · prototype

```
base::ScopedEnvironmentVariableOverride::~ScopedEnvironmentVariableOverride()
```

Реализация для этой записи пока не установлена.

<a id="sym-1994389"></a>

## base::ScopedEnvironmentVariableOverride::GetEnv

Source/ThirdParty/WebRTC/5414/Include/base/scoped_environment_variable_override.h, строка 30 · function

```
base::Environment * base::ScopedEnvironmentVariableOverride::GetEnv()
```

Возвращает результат environment_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает environment_.get()
```

<a id="sym-1994390"></a>

## base::ScopedEnvironmentVariableOverride::IsOverridden

Source/ThirdParty/WebRTC/5414/Include/base/scoped_environment_variable_override.h, строка 31 · function

```
bool base::ScopedEnvironmentVariableOverride::IsOverridden()
```

AST · строки 31–31

```
31 Возвращает overridden_
```

<a id="sym-1994391"></a>

## base::ScopedEnvironmentVariableOverride::WasSet

Source/ThirdParty/WebRTC/5414/Include/base/scoped_environment_variable_override.h, строка 32 · function

```
bool base::ScopedEnvironmentVariableOverride::WasSet()
```

AST · строки 32–32

```
32 Возвращает was_set_
```

<a id="sym-1994392"></a>

## base::ScopedEnvironmentVariableOverride::ScopedEnvironmentVariableOverride

Source/ThirdParty/WebRTC/5414/Include/base/scoped_environment_variable_override.h, строка 35 · prototype

```
base::ScopedEnvironmentVariableOverride::ScopedEnvironmentVariableOverride(const std::string & variable_name,const std::string & value,bool unset_var)
```

Вхождение вызова · строки 35–37

```
35 В теле другой функции вызывается ScopedEnvironmentVariableOverride(const std::string& variable_name, const std::string& value, bool unset_var). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1994393"></a>

## base::ScopedGeneric::Data::Data

Source/ThirdParty/WebRTC/5414/Include/base/scoped_generic.h, строка 92 · function

```
base::ScopedGeneric::Data::Data(const T & in)
```

AST · строки 92–92

```
92 Инициализирует — : generic(in)
92 Пустое тело функции.
```

<a id="sym-1994394"></a>

## base::ScopedGeneric::Data::Data

Source/ThirdParty/WebRTC/5414/Include/base/scoped_generic.h, строка 93 · function

```
base::ScopedGeneric::Data::Data(const T & in,const Traits & other)
```

AST · строки 93–93

```
93 Инициализирует — : Traits(other), generic(in)
93 Пустое тело функции.
```

<a id="sym-1994395"></a>

## base::ScopedGeneric::ScopedGeneric

Source/ThirdParty/WebRTC/5414/Include/base/scoped_generic.h, строка 101 · function

```
base::ScopedGeneric::ScopedGeneric()
```

AST · строки 101–101

```
101 Инициализирует — : data_(traits_type::InvalidValue())
101 Пустое тело функции.
```

<a id="sym-1994396"></a>

## base::ScopedGeneric::ScopedGeneric

Source/ThirdParty/WebRTC/5414/Include/base/scoped_generic.h, строка 105 · function

```
base::ScopedGeneric::ScopedGeneric(const element_type & value)
```

AST · строки 105–107

```
105 Инициализирует — : data_(value)
106 Вызывает TrackAcquire(data_.generic)
```

<a id="sym-1994397"></a>

## base::ScopedGeneric::ScopedGeneric

Source/ThirdParty/WebRTC/5414/Include/base/scoped_generic.h, строка 110 · function

```
base::ScopedGeneric::ScopedGeneric(const element_type & value,const traits_type & traits)
```

AST · строки 110–113

```
111 Инициализирует — : data_(value, traits)
112 Вызывает TrackAcquire(data_.generic)
```

<a id="sym-1994398"></a>

## base::ScopedGeneric::ScopedGeneric

Source/ThirdParty/WebRTC/5414/Include/base/scoped_generic.h, строка 116 · function

```
base::ScopedGeneric::ScopedGeneric(ScopedGeneric<T,Traits> && rvalue)
```

AST · строки 116–119

```
117 Инициализирует — : data_(rvalue.release(), rvalue.get_traits())
118 Вызывает TrackAcquire(data_.generic)
```

<a id="sym-1994399"></a>

## base::ScopedGeneric::ScopedGeneric

Source/ThirdParty/WebRTC/5414/Include/base/scoped_generic.h, строка 120 · prototype

```
base::ScopedGeneric::ScopedGeneric(const ScopedGeneric &)
```

Явное объявление · строки 120–120

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1994400"></a>

## base::ScopedGeneric::operator =

Source/ThirdParty/WebRTC/5414/Include/base/scoped_generic.h, строка 121 · prototype

```
ScopedGeneric & base::ScopedGeneric::operator =(const ScopedGeneric &)
```

Явное объявление · строки 121–121

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1994401"></a>

## base::ScopedGeneric::~ScopedGeneric

Source/ThirdParty/WebRTC/5414/Include/base/scoped_generic.h, строка 123 · function

```
base::ScopedGeneric::~ScopedGeneric()
```

AST · строки 123–126

```
124 Вызывает CHECK(!receiving_)
125 Вызывает FreeIfNecessary()
```

<a id="sym-1994402"></a>

## base::ScopedGeneric::operator =

Source/ThirdParty/WebRTC/5414/Include/base/scoped_generic.h, строка 129 · function

```
ScopedGeneric & base::ScopedGeneric::operator =(ScopedGeneric<T,Traits> && rvalue)
```

Границы Ctags · строки 129–132

```
130 Вызывает reset(rvalue.release())
131 Возвращает *this
```

<a id="sym-1994403"></a>

## base::ScopedGeneric::reset

Source/ThirdParty/WebRTC/5414/Include/base/scoped_generic.h, строка 137 · function

```
void base::ScopedGeneric::reset(const element_type & value=traits_type::InvalidValue ())
```

AST · строки 137–143

```
138 Если (data_.generic != traits_type::InvalidValue() && data_.generic == value)
139   Вызывает abort()
140 Вызывает FreeIfNecessary()
141 Записывает в data_.generic значение value
142 Вызывает TrackAcquire(value)
```

<a id="sym-1994404"></a>

## base::ScopedGeneric::release

Source/ThirdParty/WebRTC/5414/Include/base/scoped_generic.h, строка 148 · function

```
element_type base::ScopedGeneric::release()
```

AST · строки 148–153

```
149 Объявляет — element_type old_generic = data_.generic;
150 Записывает в data_.generic значение traits_type::InvalidValue()
151 Вызывает TrackRelease(old_generic)
152 Возвращает old_generic
```

<a id="sym-1994405"></a>

## base::ScopedGeneric::Receiver::Receiver

Source/ThirdParty/WebRTC/5414/Include/base/scoped_generic.h, строка 193 · function

```
base::ScopedGeneric::Receiver::Receiver(ScopedGeneric & parent)
```

AST · строки 193–198

```
193 Инициализирует — : scoped_generic_(&parent)
196 Вызывает CHECK(!scoped_generic_->receiving_)
197 Записывает в scoped_generic_->receiving_ значение true
```

<a id="sym-1994406"></a>

## base::ScopedGeneric::Receiver::Receiver

Source/ThirdParty/WebRTC/5414/Include/base/scoped_generic.h, строка 199 · prototype

```
base::ScopedGeneric::Receiver::Receiver(const Receiver &)
```

Явное объявление · строки 199–199

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1994407"></a>

## base::ScopedGeneric::Receiver::operator =

Source/ThirdParty/WebRTC/5414/Include/base/scoped_generic.h, строка 200 · prototype

```
Receiver & base::ScopedGeneric::Receiver::operator =(const Receiver &)
```

Явное объявление · строки 200–200

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1994408"></a>

## base::ScopedGeneric::Receiver::Receiver

Source/ThirdParty/WebRTC/5414/Include/base/scoped_generic.h, строка 201 · function

```
base::ScopedGeneric::Receiver::Receiver(Receiver && move)
```

AST · строки 201–206

```
202 Вызывает CHECK(!used_)
203 Вызывает CHECK(!move.used_)
204 Записывает в scoped_generic_ значение move.scoped_generic_
205 Записывает в move.scoped_generic_ значение nullptr
```

<a id="sym-1994409"></a>

## base::ScopedGeneric::Receiver::operator =

Source/ThirdParty/WebRTC/5414/Include/base/scoped_generic.h, строка 208 · function

```
Receiver & base::ScopedGeneric::Receiver::operator =(Receiver && move)
```

Границы Ctags · строки 208–213

```
209 Вызывает CHECK(!used_)
210 Вызывает CHECK(!move.used_)
211 Записывает в scoped_generic_ значение move.scoped_generic_
212 Записывает в move.scoped_generic_ значение nullptr
```

<a id="sym-1994410"></a>

## base::ScopedGeneric::Receiver::~Receiver

Source/ThirdParty/WebRTC/5414/Include/base/scoped_generic.h, строка 214 · function

```
base::ScopedGeneric::Receiver::~Receiver()
```

AST · строки 214–220

```
215 Если (scoped_generic_)
216   Вызывает CHECK(scoped_generic_->receiving_)
217   Вызывает scoped_generic_->reset(value_)
218   Записывает в scoped_generic_->receiving_ значение false
```

<a id="sym-1994411"></a>

## base::ScopedGeneric::Receiver::get

Source/ThirdParty/WebRTC/5414/Include/base/scoped_generic.h, строка 227 · function

```
T * base::ScopedGeneric::Receiver::get()
```

AST · строки 227–230

```
228 Записывает в used_ значение true
229 Возвращает &value_
```

<a id="sym-1994412"></a>

## base::ScopedGeneric::get

Source/ThirdParty/WebRTC/5414/Include/base/scoped_generic.h, строка 238 · function

```
const element_type & base::ScopedGeneric::get() const
```

Границы Ctags · строки 238–238

```
238 Возвращает data_.generic
```

<a id="sym-1994413"></a>

## base::ScopedGeneric::is_valid

Source/ThirdParty/WebRTC/5414/Include/base/scoped_generic.h, строка 242 · function

```
bool base::ScopedGeneric::is_valid() const
```

AST · строки 242–242

```
242 Возвращает data_.generic != traits_type::InvalidValue()
```

<a id="sym-1994414"></a>

## base::ScopedGeneric::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/scoped_generic.h, строка 244 · function

```
bool base::ScopedGeneric::operator ==(const element_type & value) const
```

Результат определяет оператор == для левого операнда data_.generic и правого операнда value.

AST · строки 244–246

```
245 Возвращает data_.generic == value
```

<a id="sym-1994415"></a>

## base::ScopedGeneric::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/scoped_generic.h, строка 247 · function

```
bool base::ScopedGeneric::operator !=(const element_type & value) const
```

Результат определяет оператор != для левого операнда data_.generic и правого операнда value.

AST · строки 247–249

```
248 Возвращает data_.generic != value
```

<a id="sym-1994416"></a>

## base::ScopedGeneric::get_traits

Source/ThirdParty/WebRTC/5414/Include/base/scoped_generic.h, строка 251 · function

```
Traits & base::ScopedGeneric::get_traits()
```

Границы Ctags · строки 251–251

```
251 Возвращает data_
```

<a id="sym-1994417"></a>

## base::ScopedGeneric::get_traits

Source/ThirdParty/WebRTC/5414/Include/base/scoped_generic.h, строка 252 · function

```
const Traits & base::ScopedGeneric::get_traits() const
```

Границы Ctags · строки 252–252

```
252 Возвращает data_
```

<a id="sym-1994418"></a>

## base::ScopedGeneric::FreeIfNecessary

Source/ThirdParty/WebRTC/5414/Include/base/scoped_generic.h, строка 255 · function

```
void base::ScopedGeneric::FreeIfNecessary()
```

AST · строки 255–261

```
256 Если (data_.generic != traits_type::InvalidValue())
257   Вызывает TrackRelease(data_.generic)
258   Вызывает data_.Free(data_.generic)
259   Записывает в data_.generic значение traits_type::InvalidValue()
```

<a id="sym-1994419"></a>

## base::ScopedGeneric::TrackAcquire

Source/ThirdParty/WebRTC/5414/Include/base/scoped_generic.h, строка 267 · function

```
std::enable_if_t<std::is_base_of<ScopedGenericOwnershipTracking,Traits>::value,Void> base::ScopedGeneric::TrackAcquire(const T & value)
```

AST · строки 267–271

```
268 Если (value != traits_type::InvalidValue())
269   Вызывает data_.Acquire(static_cast<const ScopedGeneric&>(*this), value)
```

<a id="sym-1994420"></a>

## base::ScopedGeneric::TrackAcquire

Source/ThirdParty/WebRTC/5414/Include/base/scoped_generic.h, строка 277 · function

```
std::enable_if_t<!std::is_base_of<ScopedGenericOwnershipTracking,Traits>::value,Void> base::ScopedGeneric::TrackAcquire(const T & value)
```

AST · строки 277–277

```
277 Пустое тело функции.
```

<a id="sym-1994421"></a>

## base::ScopedGeneric::TrackRelease

Source/ThirdParty/WebRTC/5414/Include/base/scoped_generic.h, строка 283 · function

```
std::enable_if_t<std::is_base_of<ScopedGenericOwnershipTracking,Traits>::value,Void> base::ScopedGeneric::TrackRelease(const T & value)
```

AST · строки 283–287

```
284 Если (value != traits_type::InvalidValue())
285   Вызывает data_.Release(static_cast<const ScopedGeneric&>(*this), value)
```

<a id="sym-1994422"></a>

## base::ScopedGeneric::TrackRelease

Source/ThirdParty/WebRTC/5414/Include/base/scoped_generic.h, строка 293 · function

```
std::enable_if_t<!std::is_base_of<ScopedGenericOwnershipTracking,Traits>::value,Void> base::ScopedGeneric::TrackRelease(const T & value)
```

AST · строки 293–293

```
293 Пустое тело функции.
```

<a id="sym-1994423"></a>

## base::ScopedGeneric::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/scoped_generic.h, строка 298 · prototype

```
bool base::ScopedGeneric::operator ==(const ScopedGeneric<T2,Traits2> & p2) const
```

Комментарий исходника

```
Forbid comparison. If U != T, it totally doesn't make sense, and if U ==
T, it still doesn't make sense because you should never have the same
object owned by two different ScopedGenerics.
```

<a id="sym-1994424"></a>

## base::ScopedGeneric::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/scoped_generic.h, строка 300 · prototype

```
bool base::ScopedGeneric::operator !=(const ScopedGeneric<T2,Traits2> & p2) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1994425"></a>

## base::swap

Source/ThirdParty/WebRTC/5414/Include/base/scoped_generic.h, строка 308 · function

```
void base::swap(const ScopedGeneric<T,Traits> & a,const ScopedGeneric<T,Traits> & b)
```

Передаёт управление a.swap с аргументами b. Сам вызов записан как отдельная инструкция.

AST · строки 308–311

```
310 Вызывает a.swap(b)
```

<a id="sym-1994426"></a>

## base::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/scoped_generic.h, строка 314 · function

```
bool base::operator ==(const T & value,const ScopedGeneric<T,Traits> & scoped)
```

AST · строки 314–316

```
315 Возвращает value == scoped.get()
```

<a id="sym-1994427"></a>

## base::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/scoped_generic.h, строка 319 · function

```
bool base::operator !=(const T & value,const ScopedGeneric<T,Traits> & scoped)
```

AST · строки 319–321

```
320 Возвращает value != scoped.get()
```

<a id="sym-1994428"></a>

## base::ScopedMultiSourceObservation::ScopedMultiSourceObservation

Source/ThirdParty/WebRTC/5414/Include/base/scoped_multi_source_observation.h, строка 55 · function

```
base::ScopedMultiSourceObservation::ScopedMultiSourceObservation(Observer * observer)
```

AST · строки 55–56

```
56 Инициализирует — : observer_(observer)
56 Пустое тело функции.
```

<a id="sym-1994429"></a>

## base::ScopedMultiSourceObservation::ScopedMultiSourceObservation

Source/ThirdParty/WebRTC/5414/Include/base/scoped_multi_source_observation.h, строка 57 · prototype

```
base::ScopedMultiSourceObservation::ScopedMultiSourceObservation(const ScopedMultiSourceObservation &)
```

Явное объявление · строки 57–57

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1994430"></a>

## base::ScopedMultiSourceObservation::operator =

Source/ThirdParty/WebRTC/5414/Include/base/scoped_multi_source_observation.h, строка 58 · prototype

```
ScopedMultiSourceObservation & base::ScopedMultiSourceObservation::operator =(const ScopedMultiSourceObservation &)
```

Явное объявление · строки 58–58

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1994431"></a>

## base::ScopedMultiSourceObservation::~ScopedMultiSourceObservation

Source/ThirdParty/WebRTC/5414/Include/base/scoped_multi_source_observation.h, строка 60 · function

```
base::ScopedMultiSourceObservation::~ScopedMultiSourceObservation()
```

Передаёт управление RemoveAllObservations без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 60–60

```
60 Вызывает RemoveAllObservations()
```

<a id="sym-1994432"></a>

## base::ScopedMultiSourceObservation::AddObservation

Source/ThirdParty/WebRTC/5414/Include/base/scoped_multi_source_observation.h, строка 63 · function

```
void base::ScopedMultiSourceObservation::AddObservation(Source * source)
```

AST с фрагментами · строки 63–66

```
64 Вызывает sources_.push_back(source)
65 Вызывает (source->*AddObsFn)(observer_)
```

<a id="sym-1994433"></a>

## base::ScopedMultiSourceObservation::RemoveObservation

Source/ThirdParty/WebRTC/5414/Include/base/scoped_multi_source_observation.h, строка 69 · function

```
void base::ScopedMultiSourceObservation::RemoveObservation(Source * source)
```

AST с фрагментами · строки 69–74

```
70 Объявляет — auto it = base::ranges::find(sources_, source);
71 Вызывает DCHECK(it != sources_.end())
72 Вызывает sources_.erase(it)
73 Вызывает (source->*RemoveObsFn)(observer_)
```

<a id="sym-1994434"></a>

## base::ScopedMultiSourceObservation::RemoveAllObservations

Source/ThirdParty/WebRTC/5414/Include/base/scoped_multi_source_observation.h, строка 78 · function

```
void base::ScopedMultiSourceObservation::RemoveAllObservations()
```

AST с фрагментами · строки 78–82

```
79 Перебор — for (Source* source : sources_)
80   Вызывает (source->*RemoveObsFn)(observer_)
81 Вызывает sources_.clear()
```

<a id="sym-1994435"></a>

## base::ScopedMultiSourceObservation::IsObservingAnySource

Source/ThirdParty/WebRTC/5414/Include/base/scoped_multi_source_observation.h, строка 85 · function

```
bool base::ScopedMultiSourceObservation::IsObservingAnySource() const
```

AST · строки 85–85

```
85 Возвращает !sources_.empty()
```

<a id="sym-1994436"></a>

## base::ScopedMultiSourceObservation::IsObservingSource

Source/ThirdParty/WebRTC/5414/Include/base/scoped_multi_source_observation.h, строка 88 · function

```
bool base::ScopedMultiSourceObservation::IsObservingSource(Source * source) const
```

AST · строки 88–91

```
89 Вызывает DCHECK(source)
90 Возвращает base::Contains(sources_, source)
```

<a id="sym-1994437"></a>

## base::ScopedMultiSourceObservation::GetSourcesCount

Source/ThirdParty/WebRTC/5414/Include/base/scoped_multi_source_observation.h, строка 94 · function

```
size_t base::ScopedMultiSourceObservation::GetSourcesCount() const
```

Возвращает результат sources_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–94

```
94 Возвращает sources_.size()
```

<a id="sym-1994438"></a>

## base::NativeLibraryTraits::InvalidValue

Source/ThirdParty/WebRTC/5414/Include/base/scoped_native_library.h, строка 20 · function

```
NativeLibrary base::NativeLibraryTraits::InvalidValue()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 20–20

```
20 Возвращает nullptr
```

<a id="sym-1994439"></a>

## base::NativeLibraryTraits::Free

Source/ThirdParty/WebRTC/5414/Include/base/scoped_native_library.h, строка 23 · prototype

```
void base::NativeLibraryTraits::Free(NativeLibrary library)
```

Комментарий исходника

```
This free function will not be called if library == InvalidValue()!
```

<a id="sym-1994440"></a>

## base::ScopedNativeLibrary::ScopedNativeLibrary

Source/ThirdParty/WebRTC/5414/Include/base/scoped_native_library.h, строка 33 · prototype

```
base::ScopedNativeLibrary::ScopedNativeLibrary()
```

Комментарий исходника

```
Initializes with a NULL library.
```

<a id="sym-1994441"></a>

## base::ScopedNativeLibrary::ScopedNativeLibrary

Source/ThirdParty/WebRTC/5414/Include/base/scoped_native_library.h, строка 36 · prototype

```
base::ScopedNativeLibrary::ScopedNativeLibrary(NativeLibrary library)
```

Комментарий исходника

```
Takes ownership of the given library handle.
```

<a id="sym-1994442"></a>

## base::ScopedNativeLibrary::ScopedNativeLibrary

Source/ThirdParty/WebRTC/5414/Include/base/scoped_native_library.h, строка 39 · prototype

```
base::ScopedNativeLibrary::ScopedNativeLibrary(const FilePath & library_path)
```

Комментарий исходника

```
Opens the given library and manages its lifetime.
```

<a id="sym-1994443"></a>

## base::ScopedNativeLibrary::ScopedNativeLibrary

Source/ThirdParty/WebRTC/5414/Include/base/scoped_native_library.h, строка 42 · prototype

```
base::ScopedNativeLibrary::ScopedNativeLibrary(ScopedNativeLibrary && scoped_library)
```

Комментарий исходника

```
Move constructor. Takes ownership of handle stored in |scoped_library|
```

<a id="sym-1994444"></a>

## base::ScopedNativeLibrary::operator =

Source/ThirdParty/WebRTC/5414/Include/base/scoped_native_library.h, строка 46 · prototype

```
ScopedNativeLibrary & base::ScopedNativeLibrary::operator =(ScopedNativeLibrary && scoped_library)
```

Явное объявление · строки 46–46

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1994445"></a>

## base::ScopedNativeLibrary::ScopedNativeLibrary

Source/ThirdParty/WebRTC/5414/Include/base/scoped_native_library.h, строка 49 · prototype

```
base::ScopedNativeLibrary::ScopedNativeLibrary(const ScopedNativeLibrary &)
```

Явное объявление · строки 49–49

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1994446"></a>

## base::ScopedNativeLibrary::operator =

Source/ThirdParty/WebRTC/5414/Include/base/scoped_native_library.h, строка 50 · prototype

```
ScopedNativeLibrary & base::ScopedNativeLibrary::operator =(const ScopedNativeLibrary &)
```

Явное объявление · строки 50–50

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1994447"></a>

## base::ScopedNativeLibrary::GetFunctionPointer

Source/ThirdParty/WebRTC/5414/Include/base/scoped_native_library.h, строка 54 · prototype

```
void * base::ScopedNativeLibrary::GetFunctionPointer(const char * function_name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1994448"></a>

## base::ScopedNativeLibrary::GetError

Source/ThirdParty/WebRTC/5414/Include/base/scoped_native_library.h, строка 56 · prototype

```
const NativeLibraryLoadError * base::ScopedNativeLibrary::GetError() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1994449"></a>

## base::ScopedObservation::ScopedObservation

Source/ThirdParty/WebRTC/5414/Include/base/scoped_observation.h, строка 67 · function

```
base::ScopedObservation::ScopedObservation(Observer * observer)
```

AST · строки 67–67

```
67 Инициализирует — : observer_(observer)
67 Пустое тело функции.
```

<a id="sym-1994450"></a>

## base::ScopedObservation::ScopedObservation

Source/ThirdParty/WebRTC/5414/Include/base/scoped_observation.h, строка 68 · prototype

```
base::ScopedObservation::ScopedObservation(const ScopedObservation &)
```

Явное объявление · строки 68–68

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1994451"></a>

## base::ScopedObservation::operator =

Source/ThirdParty/WebRTC/5414/Include/base/scoped_observation.h, строка 69 · prototype

```
ScopedObservation & base::ScopedObservation::operator =(const ScopedObservation &)
```

Явное объявление · строки 69–69

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1994452"></a>

## base::ScopedObservation::~ScopedObservation

Source/ThirdParty/WebRTC/5414/Include/base/scoped_observation.h, строка 70 · function

```
base::ScopedObservation::~ScopedObservation()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 70–70

```
70 Вызывает Reset()
```

<a id="sym-1994453"></a>

## base::ScopedObservation::Observe

Source/ThirdParty/WebRTC/5414/Include/base/scoped_observation.h, строка 74 · function

```
void base::ScopedObservation::Observe(Source * source)
```

AST с фрагментами · строки 74–80

```
77 Вызывает CHECK_EQ(source_, nullptr)
78 Записывает в source_ значение source
79 Вызывает (source_.get()->*AddObsFn)(observer_)
```

<a id="sym-1994454"></a>

## base::ScopedObservation::Reset

Source/ThirdParty/WebRTC/5414/Include/base/scoped_observation.h, строка 84 · function

```
void base::ScopedObservation::Reset()
```

AST с фрагментами · строки 84–89

```
85 Если (source_)
86   Вызывает (source_.get()->*RemoveObsFn)(observer_)
87   Записывает в source_ значение nullptr
```

<a id="sym-1994455"></a>

## base::ScopedObservation::IsObserving

Source/ThirdParty/WebRTC/5414/Include/base/scoped_observation.h, строка 92 · function

```
bool base::ScopedObservation::IsObserving() const
```

Результат определяет оператор != для левого операнда source_ и правого операнда nullptr.

AST · строки 92–92

```
92 Возвращает source_ != nullptr
```

<a id="sym-1994456"></a>

## base::ScopedObservation::IsObservingSource

Source/ThirdParty/WebRTC/5414/Include/base/scoped_observation.h, строка 95 · function

```
bool base::ScopedObservation::IsObservingSource(Source * source) const
```

AST · строки 95–98

```
96 Вызывает DCHECK(source)
97 Возвращает source_ == source
```

<a id="sym-1994457"></a>

## base::SequenceCheckerDoNothing::EnableStackLogging

Source/ThirdParty/WebRTC/5414/Include/base/sequence_checker.h, строка 101 · function

```
void base::SequenceCheckerDoNothing::EnableStackLogging()
```

AST · строки 101–101

```
101 Пустое тело функции.
```

<a id="sym-1994458"></a>

## base::SequenceCheckerDoNothing::SequenceCheckerDoNothing

Source/ThirdParty/WebRTC/5414/Include/base/sequence_checker.h, строка 103 · prototype

```
base::SequenceCheckerDoNothing::SequenceCheckerDoNothing()
```

Явное объявление · строки 103–103

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1994459"></a>

## base::SequenceCheckerDoNothing::SequenceCheckerDoNothing

Source/ThirdParty/WebRTC/5414/Include/base/sequence_checker.h, строка 107 · prototype

```
base::SequenceCheckerDoNothing::SequenceCheckerDoNothing(SequenceCheckerDoNothing && other)
```

Явное объявление · строки 107–107

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1994460"></a>

## base::SequenceCheckerDoNothing::operator =

Source/ThirdParty/WebRTC/5414/Include/base/sequence_checker.h, строка 108 · prototype

```
SequenceCheckerDoNothing & base::SequenceCheckerDoNothing::operator =(SequenceCheckerDoNothing && other)
```

Явное объявление · строки 108–108

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1994461"></a>

## base::SequenceCheckerDoNothing::SequenceCheckerDoNothing

Source/ThirdParty/WebRTC/5414/Include/base/sequence_checker.h, строка 110 · prototype

```
base::SequenceCheckerDoNothing::SequenceCheckerDoNothing(const SequenceCheckerDoNothing &)
```

Явное объявление · строки 110–110

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1994462"></a>

## base::SequenceCheckerDoNothing::operator =

Source/ThirdParty/WebRTC/5414/Include/base/sequence_checker.h, строка 111 · prototype

```
SequenceCheckerDoNothing & base::SequenceCheckerDoNothing::operator =(const SequenceCheckerDoNothing &)
```

Явное объявление · строки 111–111

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1994463"></a>

## base::SequenceCheckerDoNothing::CalledOnValidSequence

Source/ThirdParty/WebRTC/5414/Include/base/sequence_checker.h, строка 113 · function

```
bool base::SequenceCheckerDoNothing::CalledOnValidSequence(void * =nullptr) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 113–115

```
114 Возвращает true
```

<a id="sym-1994464"></a>

## base::SequenceCheckerDoNothing::DetachFromSequence

Source/ThirdParty/WebRTC/5414/Include/base/sequence_checker.h, строка 116 · function

```
void base::SequenceCheckerDoNothing::DetachFromSequence()
```

AST · строки 116–116

```
116 Пустое тело функции.
```

<a id="sym-1994465"></a>

## base::ScopedValidateSequenceChecker::EXCLUSIVE_LOCK_FUNCTION

Source/ThirdParty/WebRTC/5414/Include/base/sequence_checker.h, строка 129 · prototype

```
const SequenceChecker & checker base::ScopedValidateSequenceChecker::EXCLUSIVE_LOCK_FUNCTION(checker)
```

[Одноимённые определения макроса](macros.md#macro-528)

<a id="sym-1994466"></a>

## base::ScopedValidateSequenceChecker::UNLOCK_FUNCTION

Source/ThirdParty/WebRTC/5414/Include/base/sequence_checker.h, строка 130 · prototype

```
~ScopedValidateSequenceChecker () base::ScopedValidateSequenceChecker::UNLOCK_FUNCTION()
```

[Одноимённые определения макроса](macros.md#macro-2003)

<a id="sym-1994467"></a>

## base::SequenceCheckerImpl::EnableStackLogging

Source/ThirdParty/WebRTC/5414/Include/base/sequence_checker_impl.h, строка 30 · prototype

```
void base::SequenceCheckerImpl::EnableStackLogging()
```

Реализация для этой записи пока не установлена.

<a id="sym-1994468"></a>

## base::SequenceCheckerImpl::SequenceCheckerImpl

Source/ThirdParty/WebRTC/5414/Include/base/sequence_checker_impl.h, строка 32 · prototype

```
base::SequenceCheckerImpl::SequenceCheckerImpl()
```

Вхождение вызова · строки 32–32

```
32 В теле другой функции вызывается SequenceCheckerImpl(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1994469"></a>

## base::SequenceCheckerImpl::SequenceCheckerImpl

Source/ThirdParty/WebRTC/5414/Include/base/sequence_checker_impl.h, строка 40 · prototype

```
base::SequenceCheckerImpl::SequenceCheckerImpl(SequenceCheckerImpl && other)
```

Комментарий исходника

```
Allow move construct/assign. This must be called on |other|'s associated
sequence and assignment can only be made into a SequenceCheckerImpl which
is detached or already associated with the current sequence. This isn't
thread-safe (|this| and |other| shouldn't be in use while this move is
performed). If the assignment was legal, the resulting SequenceCheckerImpl
will be bound to the current sequence and |other| will be detached.
```

<a id="sym-1994470"></a>

## base::SequenceCheckerImpl::operator =

Source/ThirdParty/WebRTC/5414/Include/base/sequence_checker_impl.h, строка 41 · prototype

```
SequenceCheckerImpl & base::SequenceCheckerImpl::operator =(SequenceCheckerImpl && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994471"></a>

## base::SequenceCheckerImpl::SequenceCheckerImpl

Source/ThirdParty/WebRTC/5414/Include/base/sequence_checker_impl.h, строка 42 · prototype

```
base::SequenceCheckerImpl::SequenceCheckerImpl(const SequenceCheckerImpl &)
```

Явное объявление · строки 42–42

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1994472"></a>

## base::SequenceCheckerImpl::operator =

Source/ThirdParty/WebRTC/5414/Include/base/sequence_checker_impl.h, строка 43 · prototype

```
SequenceCheckerImpl & base::SequenceCheckerImpl::operator =(const SequenceCheckerImpl &)
```

Явное объявление · строки 43–43

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1994473"></a>

## base::SequenceCheckerImpl::~SequenceCheckerImpl

Source/ThirdParty/WebRTC/5414/Include/base/sequence_checker_impl.h, строка 44 · prototype

```
base::SequenceCheckerImpl::~SequenceCheckerImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1994474"></a>

## base::SequenceCheckerImpl::CalledOnValidSequence

Source/ThirdParty/WebRTC/5414/Include/base/sequence_checker_impl.h, строка 53 · prototype

```
bool base::SequenceCheckerImpl::CalledOnValidSequence(std::unique_ptr<debug::StackTrace> * out_bound_at=nullptr) const
```

Комментарий исходника

```
Returns true if called in sequence with previous calls to this method and
the constructor.
On returning false, if logging is enabled with EnableStackLogging() and
`out_bound_at` is not null, this method allocates a StackTrace and returns
it in the out-parameter, storing inside it the stack from where the failing
SequenceChecker was bound to its sequence. Otherwise, out_bound_at is left
untouched.
```

<a id="sym-1994475"></a>

## base::SequenceCheckerImpl::DetachFromSequence

Source/ThirdParty/WebRTC/5414/Include/base/sequence_checker_impl.h, строка 58 · prototype

```
void base::SequenceCheckerImpl::DetachFromSequence()
```

Комментарий исходника

```
Unbinds the checker from the currently associated sequence. The checker
will be re-bound on the next call to CalledOnValidSequence().
```

<a id="sym-1994476"></a>

## base::SequenceCheckerImpl::HasThreadLocalStorageBeenDestroyed

Source/ThirdParty/WebRTC/5414/Include/base/sequence_checker_impl.h, строка 65 · prototype

```
bool base::SequenceCheckerImpl::HasThreadLocalStorageBeenDestroyed()
```

Комментарий исходника

```
Calls straight to ThreadLocalStorage::HasBeenDestroyed(). Exposed purely
for 'friend' to work.
```

<a id="sym-1994477"></a>

## base::SequenceCheckerImpl::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/sequence_checker_impl.h, строка 68 · prototype

```
std::unique_ptr<Core> core_ base::SequenceCheckerImpl::GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1994478"></a>

## base::SequenceToken::SequenceToken

Source/ThirdParty/WebRTC/5414/Include/base/sequence_token.h, строка 17 · prototype

```
base::SequenceToken::SequenceToken()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1994479"></a>

## base::SequenceToken::SequenceToken

Source/ThirdParty/WebRTC/5414/Include/base/sequence_token.h, строка 20 · prototype

```
base::SequenceToken::SequenceToken(const SequenceToken & other)
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1994480"></a>

## base::SequenceToken::operator =

Source/ThirdParty/WebRTC/5414/Include/base/sequence_token.h, строка 21 · prototype

```
SequenceToken & base::SequenceToken::operator =(const SequenceToken & other)
```

Явное объявление · строки 21–21

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1994481"></a>

## base::SequenceToken::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/sequence_token.h, строка 25 · prototype

```
bool base::SequenceToken::operator ==(const SequenceToken & other) const
```

Комментарий исходника

```
An invalid SequenceToken is not equal to any other SequenceToken, including
other invalid SequenceTokens.
```

<a id="sym-1994482"></a>

## base::SequenceToken::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/sequence_token.h, строка 26 · prototype

```
bool base::SequenceToken::operator !=(const SequenceToken & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1994483"></a>

## base::SequenceToken::IsValid

Source/ThirdParty/WebRTC/5414/Include/base/sequence_token.h, строка 29 · prototype

```
bool base::SequenceToken::IsValid() const
```

Комментарий исходника

```
Returns true if this is a valid SequenceToken.
```

<a id="sym-1994484"></a>

## base::SequenceToken::ToInternalValue

Source/ThirdParty/WebRTC/5414/Include/base/sequence_token.h, строка 33 · prototype

```
int base::SequenceToken::ToInternalValue() const
```

Комментарий исходника

```
Returns the integer uniquely representing this SequenceToken. This method
should only be used for tracing and debugging.
```

<a id="sym-1994485"></a>

## base::SequenceToken::Create

Source/ThirdParty/WebRTC/5414/Include/base/sequence_token.h, строка 37 · prototype

```
SequenceToken base::SequenceToken::Create()
```

Комментарий исходника

```
Returns a valid SequenceToken which isn't equal to any previously returned
SequenceToken.
```

<a id="sym-1994486"></a>

## base::SequenceToken::GetForCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/sequence_token.h, строка 42 · prototype

```
SequenceToken base::SequenceToken::GetForCurrentThread()
```

Комментарий исходника

```
Returns the SequenceToken associated with the task running on the current
thread, as determined by the active ScopedSetSequenceTokenForCurrentThread
if any.
```

<a id="sym-1994487"></a>

## base::SequenceToken::SequenceToken

Source/ThirdParty/WebRTC/5414/Include/base/sequence_token.h, строка 45 · function

```
base::SequenceToken::SequenceToken(int token)
```

AST · строки 45–45

```
45 Инициализирует — : token_(token)
45 Пустое тело функции.
```

<a id="sym-1994488"></a>

## base::TaskToken::TaskToken

Source/ThirdParty/WebRTC/5414/Include/base/sequence_token.h, строка 60 · prototype

```
base::TaskToken::TaskToken()
```

Явное объявление · строки 60–60

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1994489"></a>

## base::TaskToken::TaskToken

Source/ThirdParty/WebRTC/5414/Include/base/sequence_token.h, строка 63 · prototype

```
base::TaskToken::TaskToken(const TaskToken & other)
```

Явное объявление · строки 63–63

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1994490"></a>

## base::TaskToken::operator =

Source/ThirdParty/WebRTC/5414/Include/base/sequence_token.h, строка 64 · prototype

```
TaskToken & base::TaskToken::operator =(const TaskToken & other)
```

Явное объявление · строки 64–64

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1994491"></a>

## base::TaskToken::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/sequence_token.h, строка 68 · prototype

```
bool base::TaskToken::operator ==(const TaskToken & other) const
```

Комментарий исходника

```
An invalid TaskToken is not equal to any other TaskToken, including
other invalid TaskTokens.
```

<a id="sym-1994492"></a>

## base::TaskToken::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/sequence_token.h, строка 69 · prototype

```
bool base::TaskToken::operator !=(const TaskToken & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1994493"></a>

## base::TaskToken::IsValid

Source/ThirdParty/WebRTC/5414/Include/base/sequence_token.h, строка 72 · prototype

```
bool base::TaskToken::IsValid() const
```

Комментарий исходника

```
Returns true if this is a valid TaskToken.
```

<a id="sym-1994494"></a>

## base::TaskToken::GetForCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/sequence_token.h, строка 78 · prototype

```
TaskToken base::TaskToken::GetForCurrentThread()
```

Комментарий исходника

```
In the scope of a ScopedSetSequenceTokenForCurrentThread, returns a valid
TaskToken which isn't equal to any TaskToken returned in the scope of a
different ScopedSetSequenceTokenForCurrentThread. Otherwise, returns an
invalid TaskToken.
```

<a id="sym-1994495"></a>

## base::TaskToken::TaskToken

Source/ThirdParty/WebRTC/5414/Include/base/sequence_token.h, строка 83 · function

```
base::TaskToken::TaskToken(int token)
```

AST · строки 83–83

```
83 Инициализирует — : token_(token)
83 Пустое тело функции.
```

<a id="sym-1994496"></a>

## base::TaskToken::Create

Source/ThirdParty/WebRTC/5414/Include/base/sequence_token.h, строка 88 · prototype

```
TaskToken base::TaskToken::Create()
```

Комментарий исходника

```
Returns a valid TaskToken which isn't equal to any previously returned
TaskToken. This is private as it only meant to be instantiated by
ScopedSetSequenceTokenForCurrentThread.
```

<a id="sym-1994497"></a>

## base::ScopedSetSequenceTokenForCurrentThread::ScopedSetSequenceTokenForCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/sequence_token.h, строка 102 · prototype

```
base::ScopedSetSequenceTokenForCurrentThread::ScopedSetSequenceTokenForCurrentThread(const SequenceToken & sequence_token)
```

Комментарий исходника

```
Throughout the lifetime of the constructed object,
SequenceToken::GetForCurrentThread() will return |sequence_token| and
TaskToken::GetForCurrentThread() will return a TaskToken which is not equal
to any TaskToken returned in the scope of another
ScopedSetSequenceTokenForCurrentThread.
```

<a id="sym-1994498"></a>

## base::ScopedSetSequenceTokenForCurrentThread::ScopedSetSequenceTokenForCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/sequence_token.h, строка 104 · prototype

```
base::ScopedSetSequenceTokenForCurrentThread::ScopedSetSequenceTokenForCurrentThread(const ScopedSetSequenceTokenForCurrentThread &)
```

Явное объявление · строки 104–104

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1994499"></a>

## base::ScopedSetSequenceTokenForCurrentThread::operator =

Source/ThirdParty/WebRTC/5414/Include/base/sequence_token.h, строка 106 · prototype

```
ScopedSetSequenceTokenForCurrentThread & base::ScopedSetSequenceTokenForCurrentThread::operator =(const ScopedSetSequenceTokenForCurrentThread &)
```

Явное объявление · строки 106–106

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1994500"></a>

## base::ScopedSetSequenceTokenForCurrentThread::~ScopedSetSequenceTokenForCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/sequence_token.h, строка 108 · prototype

```
base::ScopedSetSequenceTokenForCurrentThread::~ScopedSetSequenceTokenForCurrentThread()
```

Реализация для этой записи пока не установлена.

<a id="sym-1994501"></a>

## base::ResetStackCanaryIfPossible

Source/ThirdParty/WebRTC/5414/Include/base/stack_canary_linux.h, строка 21 · prototype

```
void BASE_EXPORT base::ResetStackCanaryIfPossible()
```

Комментарий исходника

```
This resets the reference stack canary to a new random value, which is
useful when forking so multiple processes don't have the same canary (which
makes it easy to brute force). All functions called from here on out will
use the new stack canary. However, functions that are on the call stack at
the time of calling this function are now unsafe to return from unless they
have the no_stack_protector attribute.

On ARM we require the process to be single-threaded, as this function needs
to edit a read-only page containing the canary.
```

<a id="sym-1994502"></a>

## base::SetStackSmashingEmitsDebugMessage

Source/ThirdParty/WebRTC/5414/Include/base/stack_canary_linux.h, строка 28 · prototype

```
void BASE_EXPORT base::SetStackSmashingEmitsDebugMessage()
```

Комментарий исходника

```
After this is called, any canary mismatch is considered to be due to a
change in the reference canary (see ResetStackCanaryIfPossible()) rather
than a stack corruption. Instead of immediately crashing, emit a useful
debug message that explains how to avoid the crash.
Has no effect is non-debug builds.
```

<a id="sym-1994503"></a>

## base::StateTransitions::StateTransition::StateTransition

Source/ThirdParty/WebRTC/5414/Include/base/state_transitions.h, строка 64 · function

```
base::StateTransitions::StateTransition::StateTransition(State source,std::vector<State> destinations)
```

AST · строки 64–65

```
65 Инициализирует — : source(std::move(source)), destinations(std::move(destinations))
65 Пустое тело функции.
```

<a id="sym-1994504"></a>

## base::StateTransitions::StateTransitions

Source/ThirdParty/WebRTC/5414/Include/base/state_transitions.h, строка 71 · function

```
base::StateTransitions::StateTransitions(std::vector<StateTransition> state_transitions)
```

AST · строки 71–72

```
72 Инициализирует — : state_transitions(std::move(state_transitions))
72 Пустое тело функции.
```

<a id="sym-1994505"></a>

## base::StateTransitions::GetValidTransitions

Source/ThirdParty/WebRTC/5414/Include/base/state_transitions.h, строка 75 · function

```
const std::vector<State> & base::StateTransitions::GetValidTransitions(const State & source) const
```

Границы Ctags · строки 75–82

```
76 Перебор — for (const StateTransition& state_transition : state_transitions)
77   Если (state_transition.source == source)
78     Возвращает state_transition.destinations
80 Объявляет — static const base::NoDestructor<std::vector<State>> no_transitions;
81 Возвращает *no_transitions
```

<a id="sym-1994506"></a>

## base::StateTransitions::IsTransitionValid

Source/ThirdParty/WebRTC/5414/Include/base/state_transitions.h, строка 85 · function

```
bool base::StateTransitions::IsTransitionValid(const State & source,const State & destination) const
```

AST · строки 85–87

```
86 Возвращает base::Contains(GetValidTransitions(source), destination)
```

<a id="sym-1994507"></a>

## base::GetUnderlyingContainer

Source/ThirdParty/WebRTC/5414/Include/base/stl_util.h, строка 32 · function

```
const typename A::container_type & base::GetUnderlyingContainer(const A & adapter)
```

Границы Ctags с фрагментами · строки 32–37

```
33 Операция — struct ExposedAdapter : A { using A::c; }
36 Возвращает adapter.*&ExposedAdapter::c
```

<a id="sym-1994508"></a>

## base::STLClearObject

Source/ThirdParty/WebRTC/5414/Include/base/stl_util.h, строка 43 · function

```
void base::STLClearObject(T * obj)
```

AST · строки 43–49

```
44 Объявляет — T tmp;
45 Вызывает tmp.swap(*obj)
48 Вызывает obj->reserve(0)
```

<a id="sym-1994509"></a>

## base::ConstCastIterator

Source/ThirdParty/WebRTC/5414/Include/base/stl_util.h, строка 58 · function

```
auto base::ConstCastIterator(Container & c,ConstIter it)
```

Возвращает результат c.erase с аргументами it, it. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–60

```
59 Возвращает c.erase(it, it)
```

<a id="sym-1994510"></a>

## base::ConstCastIterator

Source/ThirdParty/WebRTC/5414/Include/base/stl_util.h, строка 64 · function

```
auto base::ConstCastIterator(std::forward_list<T,Allocator> & c,typename std::forward_list<T,Allocator>::const_iterator it)
```

AST · строки 64–78

```
73 Ветка препроцессора — #if defined(__GLIBCXX__)
74   Возвращает c.insert_after(it, {})
75   Ветка препроцессора — #else
76     Возвращает c.erase_after(it, it)
```

<a id="sym-1994511"></a>

## base::ConstCastIterator

Source/ThirdParty/WebRTC/5414/Include/base/stl_util.h, строка 86 · function

```
auto base::ConstCastIterator(Container & c,ConstIter it)
```

AST · строки 86–90

```
87 Объявляет — using std::begin;
88 Объявляет — using std::cbegin;
89 Возвращает begin(c) + (it - cbegin(c))
```

<a id="sym-1994512"></a>

## base::STLSetDifference

Source/ThirdParty/WebRTC/5414/Include/base/stl_util.h, строка 94 · function

```
ResultType base::STLSetDifference(const Arg1 & a1,const Arg2 & a2)
```

AST · строки 94–102

```
95 Вызывает DCHECK(ranges::is_sorted(a1))
96 Вызывает DCHECK(ranges::is_sorted(a2))
97 Объявляет — ResultType difference;
98 Вызывает std::set_difference(a1.begin(), a1.end(), a2.begin(), a2.end(), std::inserter(difference, difference.end()))
101 Возвращает difference
```

<a id="sym-1994513"></a>

## base::STLSetUnion

Source/ThirdParty/WebRTC/5414/Include/base/stl_util.h, строка 106 · function

```
ResultType base::STLSetUnion(const Arg1 & a1,const Arg2 & a2)
```

AST · строки 106–114

```
107 Вызывает DCHECK(ranges::is_sorted(a1))
108 Вызывает DCHECK(ranges::is_sorted(a2))
109 Объявляет — ResultType result;
110 Вызывает std::set_union(a1.begin(), a1.end(), a2.begin(), a2.end(), std::inserter(result, result.end()))
113 Возвращает result
```

<a id="sym-1994514"></a>

## base::STLSetIntersection

Source/ThirdParty/WebRTC/5414/Include/base/stl_util.h, строка 119 · function

```
ResultType base::STLSetIntersection(const Arg1 & a1,const Arg2 & a2)
```

AST · строки 119–127

```
120 Вызывает DCHECK(ranges::is_sorted(a1))
121 Вызывает DCHECK(ranges::is_sorted(a2))
122 Объявляет — ResultType result;
123 Вызывает std::set_intersection(a1.begin(), a1.end(), a2.begin(), a2.end(), std::inserter(result, result.end()))
126 Возвращает result
```

<a id="sym-1994515"></a>

## base::IsNotIn::IsNotIn

Source/ThirdParty/WebRTC/5414/Include/base/stl_util.h, строка 138 · function

```
base::IsNotIn::IsNotIn(const Collection & collection)
```

AST · строки 138–139

```
139 Инициализирует — : i_(collection.begin()), end_(collection.end())
139 Пустое тело функции.
```

<a id="sym-1994516"></a>

## base::IsNotIn::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/stl_util.h, строка 141 · function

```
bool base::IsNotIn::operator ()(const typename Collection::value_type & x)
```

AST · строки 141–151

```
142 Цикл с условием — while (i_ != end_ && *i_ < x)
143   Операция — ++i_
144 Если (i_ == end_)
145   Возвращает true
146 Если (*i_ == x)
147   Операция — ++i_
148   Возвращает false
150 Возвращает true
```

<a id="sym-1994517"></a>

## base::StringPieceToStringView

Source/ThirdParty/WebRTC/5414/Include/base/strings/abseil_string_conversions.h, строка 18 · function

```
absl::string_view base::StringPieceToStringView(StringPiece piece)
```

AST · строки 18–20

```
19 Возвращает {piece.data(), piece.size()}
```

<a id="sym-1994518"></a>

## base::StringViewToStringPiece

Source/ThirdParty/WebRTC/5414/Include/base/strings/abseil_string_conversions.h, строка 23 · function

```
StringPiece base::StringViewToStringPiece(absl::string_view view)
```

AST · строки 23–25

```
24 Возвращает {view.data(), view.size()}
```

<a id="sym-1994519"></a>

## base::StringPiecesToStringViews

Source/ThirdParty/WebRTC/5414/Include/base/strings/abseil_string_conversions.h, строка 28 · prototype

```
BASE_EXPORT std::vector<absl::string_view> base::StringPiecesToStringViews(span<const StringPiece> pieces)
```

Комментарий исходника

```
Converts `pieces` to string views, pointing to the same piece of memory.
```

<a id="sym-1994520"></a>

## base::StringViewsToStringPieces

Source/ThirdParty/WebRTC/5414/Include/base/strings/abseil_string_conversions.h, строка 32 · prototype

```
BASE_EXPORT std::vector<StringPiece> base::StringViewsToStringPieces(span<const absl::string_view> views)
```

Комментарий исходника

```
Converts `views` to string pieces, pointing to the same piece of memory.
```

<a id="sym-1994521"></a>

## base::StringToUint128

Source/ThirdParty/WebRTC/5414/Include/base/strings/abseil_string_number_conversions.h, строка 16 · prototype

```
BASE_EXPORT bool base::StringToUint128(StringPiece input,absl::uint128 * output)
```

Комментарий исходника

```
Best effort conversion, see `base::StringToInt()` for restrictions.
Will only successfully parse values that will fit into `output`.
```

<a id="sym-1994522"></a>

## base::HexStringToUInt128

Source/ThirdParty/WebRTC/5414/Include/base/strings/abseil_string_number_conversions.h, строка 21 · prototype

```
BASE_EXPORT bool base::HexStringToUInt128(StringPiece input,absl::uint128 * output)
```

Комментарий исходника

```
Best effort conversion, see `base::StringToInt()` for restrictions.
Will only successfully parse hex values that will fit into `output`.
The string is not required to start with 0x.
```

<a id="sym-1994523"></a>

## base::EscapeAllExceptUnreserved

Source/ThirdParty/WebRTC/5414/Include/base/strings/escape.h, строка 23 · prototype

```
BASE_EXPORT std::string base::EscapeAllExceptUnreserved(StringPiece text)
```

Комментарий исходника

```
Escapes all characters except unreserved characters. Unreserved characters,
as defined in RFC 3986, include alphanumerics and -._~
```

<a id="sym-1994524"></a>

## base::EscapeQueryParamValue

Source/ThirdParty/WebRTC/5414/Include/base/strings/escape.h, строка 29 · prototype

```
BASE_EXPORT std::string base::EscapeQueryParamValue(StringPiece text,bool use_plus)
```

Комментарий исходника

```
Escapes characters in text suitable for use as a query parameter value.
We %XX everything except alphanumerics and -_.!~*'()
Spaces change to "+" unless you pass usePlus=false.
This is basically the same as encodeURIComponent in javascript.
```

<a id="sym-1994525"></a>

## base::EscapePath

Source/ThirdParty/WebRTC/5414/Include/base/strings/escape.h, строка 33 · prototype

```
BASE_EXPORT std::string base::EscapePath(StringPiece path)
```

Комментарий исходника

```
Escapes a partial or complete file/pathname.  This includes:
non-printable, non-7bit, and (including space)  "#%:<>?[\]^`{|}
```

<a id="sym-1994526"></a>

## base::EscapeNSURLPrecursor

Source/ThirdParty/WebRTC/5414/Include/base/strings/escape.h, строка 38 · prototype

```
BASE_EXPORT std::string base::EscapeNSURLPrecursor(StringPiece precursor)
```

Комментарий исходника

```
Escapes characters as per expectations of NSURL. This includes:
non-printable, non-7bit, and (including space)  "#%<>[\]^`{|}
```

<a id="sym-1994527"></a>

## base::EscapeUrlEncodedData

Source/ThirdParty/WebRTC/5414/Include/base/strings/escape.h, строка 45 · prototype

```
BASE_EXPORT std::string base::EscapeUrlEncodedData(StringPiece path,bool use_plus)
```

Комментарий исходника

```
Escapes application/x-www-form-urlencoded content.  This includes:
non-printable, non-7bit, and (including space)  ?>=<;+'&%$#"![\]^`{|}
Space is escaped as + (if use_plus is true) and other special characters
as %XX (hex).
```

<a id="sym-1994528"></a>

## base::EscapeNonASCIIAndPercent

Source/ThirdParty/WebRTC/5414/Include/base/strings/escape.h, строка 48 · prototype

```
BASE_EXPORT std::string base::EscapeNonASCIIAndPercent(StringPiece input)
```

Комментарий исходника

```
Escapes all non-ASCII input, as well as escaping % to %25.
```

<a id="sym-1994529"></a>

## base::EscapeNonASCII

Source/ThirdParty/WebRTC/5414/Include/base/strings/escape.h, строка 53 · prototype

```
BASE_EXPORT std::string base::EscapeNonASCII(StringPiece input)
```

Комментарий исходника

```
Escapes all non-ASCII input. Note this function leaves % unescaped, which
means the unescaping the resulting string will not give back the original
input.
```

<a id="sym-1994530"></a>

## base::EscapeExternalHandlerValue

Source/ThirdParty/WebRTC/5414/Include/base/strings/escape.h, строка 59 · prototype

```
BASE_EXPORT std::string base::EscapeExternalHandlerValue(StringPiece text)
```

Комментарий исходника

```
Escapes characters in text suitable for use as an external protocol handler
command.
We %XX everything except alphanumerics and -_.!~*'() and the restricted
characters (;/?:@&=+$,#[]) and a valid percent escape sequence (%XX).
```

<a id="sym-1994531"></a>

## base::AppendEscapedCharForHTML

Source/ThirdParty/WebRTC/5414/Include/base/strings/escape.h, строка 63 · prototype

```
BASE_EXPORT void base::AppendEscapedCharForHTML(char c,std::string * output)
```

Комментарий исходника

```
Appends the given character to the output string, escaping the character if
the character would be interpreted as an HTML delimiter.
```

<a id="sym-1994532"></a>

## base::EscapeForHTML

Source/ThirdParty/WebRTC/5414/Include/base/strings/escape.h, строка 66 · prototype

```
BASE_EXPORT std::string base::EscapeForHTML(StringPiece text)
```

Комментарий исходника

```
Escapes chars that might cause this text to be interpreted as HTML tags.
```

<a id="sym-1994533"></a>

## base::EscapeForHTML

Source/ThirdParty/WebRTC/5414/Include/base/strings/escape.h, строка 67 · prototype

```
BASE_EXPORT std::u16string base::EscapeForHTML(StringPiece16 text)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994534"></a>

## base::UnescapeURLComponent

Source/ThirdParty/WebRTC/5414/Include/base/strings/escape.h, строка 124 · prototype

```
BASE_EXPORT std::string base::UnescapeURLComponent(StringPiece escaped_text,UnescapeRule::Type rules)
```

Комментарий исходника

```
Unescapes |escaped_text| and returns the result.
Unescaping consists of looking for the exact pattern "%XX", where each X is
a hex digit, and converting to the character with the numerical value of
those digits. Thus "i%20=%203%3b" unescapes to "i = 3;", if the
"UnescapeRule::SPACES" used.

This method does not ensure that the output is a valid string using any
character encoding. However, it does leave escaped certain byte sequences
that would be dangerous to display to the user, because if interpreted as
UTF-8, they could be used to mislead the user. Callers that want to
unconditionally unescape everything for uses other than displaying data to
the user should use UnescapeBinaryURLComponent().
```

<a id="sym-1994535"></a>

## base::UnescapeAndDecodeUTF8URLComponentWithAdjustments

Source/ThirdParty/WebRTC/5414/Include/base/strings/escape.h, строка 133 · prototype

```
BASE_EXPORT std::u16string base::UnescapeAndDecodeUTF8URLComponentWithAdjustments(StringPiece text,UnescapeRule::Type rules,OffsetAdjuster::Adjustments * adjustments)
```

Комментарий исходника

```
Unescapes the given substring as a URL, and then tries to interpret the
result as being encoded as UTF-8. If the result is convertible into UTF-8, it
will be returned as converted. If it is not, the original escaped string will
be converted into a std::u16string and returned.  |adjustments| provides
information on how the original string was adjusted to get the string
returned.
```

<a id="sym-1994536"></a>

## base::UnescapeBinaryURLComponent

Source/ThirdParty/WebRTC/5414/Include/base/strings/escape.h, строка 144 · prototype

```
BASE_EXPORT std::string base::UnescapeBinaryURLComponent(StringPiece escaped_text,UnescapeRule::Type rules=UnescapeRule::NORMAL)
```

Комментарий исходника

```
Unescapes a component of a URL for use as binary data. Unlike
UnescapeURLComponent, leaves nothing unescaped, including nulls, invalid
characters, characters that are unsafe to display, etc. This should *not*
be used when displaying the decoded data to the user.

Only the NORMAL and REPLACE_PLUS_WITH_SPACE rules are allowed.
```

<a id="sym-1994537"></a>

## base::UnescapeBinaryURLComponentSafe

Source/ThirdParty/WebRTC/5414/Include/base/strings/escape.h, строка 155 · prototype

```
BASE_EXPORT bool base::UnescapeBinaryURLComponentSafe(StringPiece escaped_text,bool fail_on_path_separators,std::string * unescaped_text)
```

Комментарий исходника

```
Variant of UnescapeBinaryURLComponent().  Writes output to |unescaped_text|.
Returns true on success, returns false and clears |unescaped_text| on
failure. Fails on characters escaped that are unsafe to unescape in some
contexts, which are defined as characters "\0" through "\x1F" (Which includes
CRLF but not space), and optionally path separators. Path separators include
both forward and backward slashes on all platforms. Does not fail if any of
those characters appear unescaped in the input string.
```

<a id="sym-1994538"></a>

## base::ContainsEncodedBytes

Source/ThirdParty/WebRTC/5414/Include/base/strings/escape.h, строка 165 · prototype

```
BASE_EXPORT bool base::ContainsEncodedBytes(StringPiece escaped_text,const std::set<unsigned char> & bytes)
```

Комментарий исходника

```
Returns true if |escaped_text| contains any element of |bytes| in
percent-encoded form.

For example, if |bytes| is {'%', '/'}, returns true if |escaped_text|
contains "%25" or "%2F", but not if it just contains bare '%' or '/'
characters.
```

<a id="sym-1994539"></a>

## base::UnescapeForHTML

Source/ThirdParty/WebRTC/5414/Include/base/strings/escape.h, строка 170 · prototype

```
BASE_EXPORT std::u16string base::UnescapeForHTML(StringPiece16 text)
```

Комментарий исходника

```
Unescapes the following ampersand character codes from |text|:
&lt; &gt; &amp; &quot; &#39;
```

<a id="sym-1994540"></a>

## base::Latin1OrUTF16ToUTF16

Source/ThirdParty/WebRTC/5414/Include/base/strings/latin1_string_conversions.h, строка 28 · prototype

```
BASE_EXPORT std::u16string base::Latin1OrUTF16ToUTF16(size_t length,const Latin1Char * latin1,const char16_t * utf16)
```

Комментарий исходника

```
This somewhat odd function is designed to help us convert from Blink Strings
to std::u16string. A Blink string is either backed by an array of Latin-1
characters or an array of UTF-16 characters. This function is called by
WebString::operator std::u16string() to convert one or the other character
array to std::u16string. This function is defined here rather than in
WebString.h to avoid binary bloat in all the callers of the conversion
operator.
```

<a id="sym-1994541"></a>

## base::MatchPattern

Source/ThirdParty/WebRTC/5414/Include/base/strings/pattern.h, строка 18 · prototype

```
BASE_EXPORT bool base::MatchPattern(StringPiece string,StringPiece pattern)
```

Комментарий исходника

```
Returns true if the |string| passed in matches the |pattern|. The pattern
string can contain wildcards like * and ?.

The backslash character (\) is an escape character for * and ?.
? matches 0 or 1 character, while * matches 0 or more characters.
```

<a id="sym-1994542"></a>

## base::MatchPattern

Source/ThirdParty/WebRTC/5414/Include/base/strings/pattern.h, строка 19 · prototype

```
BASE_EXPORT bool base::MatchPattern(StringPiece16 string,StringPiece16 pattern)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994543"></a>

## base::strings::internal::Arg::Arg

Source/ThirdParty/WebRTC/5414/Include/base/strings/safe_sprintf.h, строка 141 · function

```
base::strings::internal::Arg::Arg(signed char c)
```

AST · строки 141–144

```
141 Инициализирует — : type(INT)
142 Записывает в integer.i значение c
143 Записывает в integer.width значение sizeof(char)
```

<a id="sym-1994544"></a>

## base::strings::internal::Arg::Arg

Source/ThirdParty/WebRTC/5414/Include/base/strings/safe_sprintf.h, строка 145 · function

```
base::strings::internal::Arg::Arg(unsigned char c)
```

AST · строки 145–148

```
145 Инициализирует — : type(UINT)
146 Записывает в integer.i значение c
147 Записывает в integer.width значение sizeof(char)
```

<a id="sym-1994545"></a>

## base::strings::internal::Arg::Arg

Source/ThirdParty/WebRTC/5414/Include/base/strings/safe_sprintf.h, строка 149 · function

```
base::strings::internal::Arg::Arg(signed short j)
```

AST · строки 149–152

```
149 Инициализирует — : type(INT)
150 Записывает в integer.i значение j
151 Записывает в integer.width значение sizeof(short)
```

<a id="sym-1994546"></a>

## base::strings::internal::Arg::Arg

Source/ThirdParty/WebRTC/5414/Include/base/strings/safe_sprintf.h, строка 153 · function

```
base::strings::internal::Arg::Arg(unsigned short j)
```

AST · строки 153–156

```
153 Инициализирует — : type(UINT)
154 Записывает в integer.i значение j
155 Записывает в integer.width значение sizeof(short)
```

<a id="sym-1994547"></a>

## base::strings::internal::Arg::Arg

Source/ThirdParty/WebRTC/5414/Include/base/strings/safe_sprintf.h, строка 157 · function

```
base::strings::internal::Arg::Arg(signed int j)
```

AST · строки 157–160

```
157 Инициализирует — : type(INT)
158 Записывает в integer.i значение j
159 Записывает в integer.width значение sizeof(int)
```

<a id="sym-1994548"></a>

## base::strings::internal::Arg::Arg

Source/ThirdParty/WebRTC/5414/Include/base/strings/safe_sprintf.h, строка 161 · function

```
base::strings::internal::Arg::Arg(unsigned int j)
```

AST · строки 161–164

```
161 Инициализирует — : type(UINT)
162 Записывает в integer.i значение j
163 Записывает в integer.width значение sizeof(int)
```

<a id="sym-1994549"></a>

## base::strings::internal::Arg::Arg

Source/ThirdParty/WebRTC/5414/Include/base/strings/safe_sprintf.h, строка 165 · function

```
base::strings::internal::Arg::Arg(signed long j)
```

AST · строки 165–168

```
165 Инициализирует — : type(INT)
166 Записывает в integer.i значение j
167 Записывает в integer.width значение sizeof(long)
```

<a id="sym-1994550"></a>

## base::strings::internal::Arg::Arg

Source/ThirdParty/WebRTC/5414/Include/base/strings/safe_sprintf.h, строка 169 · function

```
base::strings::internal::Arg::Arg(unsigned long j)
```

AST · строки 169–172

```
169 Инициализирует — : type(UINT)
170 Записывает в integer.i значение static_cast<int64_t>(j)
171 Записывает в integer.width значение sizeof(long)
```

<a id="sym-1994551"></a>

## base::strings::internal::Arg::Arg

Source/ThirdParty/WebRTC/5414/Include/base/strings/safe_sprintf.h, строка 173 · function

```
base::strings::internal::Arg::Arg(signed long long j)
```

AST · строки 173–176

```
173 Инициализирует — : type(INT)
174 Записывает в integer.i значение j
175 Записывает в integer.width значение sizeof(long long)
```

<a id="sym-1994552"></a>

## base::strings::internal::Arg::Arg

Source/ThirdParty/WebRTC/5414/Include/base/strings/safe_sprintf.h, строка 177 · function

```
base::strings::internal::Arg::Arg(unsigned long long j)
```

AST · строки 177–180

```
177 Инициализирует — : type(UINT)
178 Записывает в integer.i значение static_cast<int64_t>(j)
179 Записывает в integer.width значение sizeof(long long)
```

<a id="sym-1994553"></a>

## base::strings::internal::Arg::Arg

Source/ThirdParty/WebRTC/5414/Include/base/strings/safe_sprintf.h, строка 183 · function

```
base::strings::internal::Arg::Arg(const char * s)
```

AST · строки 183–183

```
183 Инициализирует — : str(s), type(STRING)
183 Пустое тело функции.
```

<a id="sym-1994554"></a>

## base::strings::internal::Arg::Arg

Source/ThirdParty/WebRTC/5414/Include/base/strings/safe_sprintf.h, строка 184 · function

```
base::strings::internal::Arg::Arg(char * s)
```

AST · строки 184–184

```
184 Инициализирует — : str(s), type(STRING)
184 Пустое тело функции.
```

<a id="sym-1994555"></a>

## base::strings::internal::Arg::Arg

Source/ThirdParty/WebRTC/5414/Include/base/strings/safe_sprintf.h, строка 187 · function

```
base::strings::internal::Arg::Arg(T * p)
```

AST · строки 187–187

```
187 Инициализирует — : ptr((void*)p), type(POINTER)
187 Пустое тело функции.
```

<a id="sym-1994556"></a>

## base::strings::internal::SafeSNPrintf

Source/ThirdParty/WebRTC/5414/Include/base/strings/safe_sprintf.h, строка 207 · prototype

```
BASE_EXPORT ssize_t base::strings::internal::SafeSNPrintf(char * buf,size_t sz,const char * fmt,const Arg * args,size_t max_args)
```

Комментарий исходника

```
This is the internal function that performs the actual formatting of
an snprintf()-style format string.
```

<a id="sym-1994557"></a>

## base::strings::internal::SetSafeSPrintfSSizeMaxForTest

Source/ThirdParty/WebRTC/5414/Include/base/strings/safe_sprintf.h, строка 214 · prototype

```
BASE_EXPORT void base::strings::internal::SetSafeSPrintfSSizeMaxForTest(size_t max)
```

Комментарий исходника

```
In debug builds, allow unit tests to artificially lower the kSSizeMax
constant that is used as a hard upper-bound for all buffers. In normal
use, this constant should always be std::numeric_limits<ssize_t>::max().
```

<a id="sym-1994558"></a>

## base::strings::internal::GetSafeSPrintfSSizeMaxForTest

Source/ThirdParty/WebRTC/5414/Include/base/strings/safe_sprintf.h, строка 215 · prototype

```
BASE_EXPORT size_t base::strings::internal::GetSafeSPrintfSSizeMaxForTest()
```

Реализация для этой записи пока не установлена.

<a id="sym-1994559"></a>

## base::strings::SafeSNPrintf

Source/ThirdParty/WebRTC/5414/Include/base/strings/safe_sprintf.h, строка 221 · function

```
ssize_t base::strings::SafeSNPrintf(char * buf,size_t N,const char * fmt,Args...args)
```

AST · строки 221–226

```
224 Объявляет — const internal::Arg arg_array[] = { args... };
225 Возвращает internal::SafeSNPrintf(buf, N, fmt, arg_array, sizeof...(args))
```

<a id="sym-1994560"></a>

## base::strings::SafeSPrintf

Source/ThirdParty/WebRTC/5414/Include/base/strings/safe_sprintf.h, строка 229 · function

```
ssize_t base::strings::SafeSPrintf(char (& buf)[N],const char * fmt,Args...args)
```

AST · строки 229–234

```
232 Объявляет — const internal::Arg arg_array[] = { args... };
233 Возвращает internal::SafeSNPrintf(buf, N, fmt, arg_array, sizeof...(args))
```

<a id="sym-1994561"></a>

## base::strings::SafeSNPrintf

Source/ThirdParty/WebRTC/5414/Include/base/strings/safe_sprintf.h, строка 237 · prototype

```
BASE_EXPORT ssize_t base::strings::SafeSNPrintf(char * buf,size_t N,const char * fmt)
```

Комментарий исходника

```
Fast-path when we don't actually need to substitute any arguments.
```

<a id="sym-1994562"></a>

## base::strings::SafeSPrintf

Source/ThirdParty/WebRTC/5414/Include/base/strings/safe_sprintf.h, строка 239 · function

```
ssize_t base::strings::SafeSPrintf(char (& buf)[N],const char * fmt)
```

Возвращает результат SafeSNPrintf с аргументами buf, N, fmt. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–241

```
240 Возвращает SafeSNPrintf(buf, N, fmt)
```

<a id="sym-1994563"></a>

## base::StrCat

Source/ThirdParty/WebRTC/5414/Include/base/strings/strcat.h, строка 61 · prototype

```
BASE_EXPORT std::string base::StrCat(span<const StringPiece> pieces)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994564"></a>

## base::StrCat

Source/ThirdParty/WebRTC/5414/Include/base/strings/strcat.h, строка 62 · prototype

```
BASE_EXPORT std::u16string base::StrCat(span<const StringPiece16> pieces)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994565"></a>

## base::StrCat

Source/ThirdParty/WebRTC/5414/Include/base/strings/strcat.h, строка 64 · prototype

```
BASE_EXPORT std::string base::StrCat(span<const std::string> pieces)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994566"></a>

## base::StrCat

Source/ThirdParty/WebRTC/5414/Include/base/strings/strcat.h, строка 65 · prototype

```
BASE_EXPORT std::u16string base::StrCat(span<const std::u16string> pieces)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994567"></a>

## base::StrCat

Source/ThirdParty/WebRTC/5414/Include/base/strings/strcat.h, строка 69 · function

```
std::string base::StrCat(std::initializer_list<StringPiece> pieces)
```

AST · строки 69–71

```
70 Возвращает StrCat(make_span(pieces))
```

<a id="sym-1994568"></a>

## base::StrCat

Source/ThirdParty/WebRTC/5414/Include/base/strings/strcat.h, строка 73 · function

```
std::u16string base::StrCat(std::initializer_list<StringPiece16> pieces)
```

AST · строки 73–75

```
74 Возвращает StrCat(make_span(pieces))
```

<a id="sym-1994569"></a>

## base::StrAppend

Source/ThirdParty/WebRTC/5414/Include/base/strings/strcat.h, строка 85 · prototype

```
BASE_EXPORT void base::StrAppend(std::string * dest,span<const StringPiece> pieces)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994570"></a>

## base::StrAppend

Source/ThirdParty/WebRTC/5414/Include/base/strings/strcat.h, строка 86 · prototype

```
BASE_EXPORT void base::StrAppend(std::u16string * dest,span<const StringPiece16> pieces)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994571"></a>

## base::StrAppend

Source/ThirdParty/WebRTC/5414/Include/base/strings/strcat.h, строка 88 · prototype

```
BASE_EXPORT void base::StrAppend(std::string * dest,span<const std::string> pieces)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994572"></a>

## base::StrAppend

Source/ThirdParty/WebRTC/5414/Include/base/strings/strcat.h, строка 89 · prototype

```
BASE_EXPORT void base::StrAppend(std::u16string * dest,span<const std::u16string> pieces)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994573"></a>

## base::StrAppend

Source/ThirdParty/WebRTC/5414/Include/base/strings/strcat.h, строка 93 · function

```
void base::StrAppend(std::string * dest,std::initializer_list<StringPiece> pieces)
```

AST · строки 93–96

```
95 Вызывает StrAppend(dest, make_span(pieces))
```

<a id="sym-1994574"></a>

## base::StrAppend

Source/ThirdParty/WebRTC/5414/Include/base/strings/strcat.h, строка 98 · function

```
void base::StrAppend(std::u16string * dest,std::initializer_list<StringPiece16> pieces)
```

AST · строки 98–101

```
100 Вызывает StrAppend(dest, make_span(pieces))
```

<a id="sym-1994575"></a>

## base::internal::Resize

Source/ThirdParty/WebRTC/5414/Include/base/strings/strcat_internal.h, строка 23 · function

```
decltype(str.__resize_default_init (total_size)) base::internal::Resize(std::basic_string<CharT> & str,size_t total_size,priority_tag<1>)
```

Передаёт управление str.__resize_default_init с аргументами total_size. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает str.__resize_default_init(total_size)
```

<a id="sym-1994576"></a>

## base::internal::Resize

Source/ThirdParty/WebRTC/5414/Include/base/strings/strcat_internal.h, строка 31 · function

```
void base::internal::Resize(std::basic_string<CharT> & str,size_t total_size,priority_tag<0>)
```

Передаёт управление str.resize с аргументами total_size. Сам вызов записан как отдельная инструкция.

AST · строки 31–33

```
32 Вызывает str.resize(total_size)
```

<a id="sym-1994577"></a>

## base::internal::StrAppendT

Source/ThirdParty/WebRTC/5414/Include/base/strings/strcat_internal.h, строка 44 · function

```
void base::internal::StrAppendT(std::basic_string<CharT> & dest,span<const StringT> pieces)
```

AST · строки 44–63

```
45 Объявляет — const size_t initial_size = dest.size();
46 Объявляет — size_t total_size = initial_size;
47 Перебор — for (const auto& cur : pieces)
48   Обновляет total_size операцией += с cur.size()
57 Вызывает Resize(dest, total_size, priority_tag<1>())
58 Объявляет — CharT* dest_char = &dest[initial_size];
59 Перебор — for (const auto& cur : pieces)
60   Вызывает std::char_traits<CharT>::copy(dest_char, cur.data(), cur.size())
61   Обновляет dest_char операцией += с cur.size()
```

<a id="sym-1994578"></a>

## base::internal::StrCatT

Source/ThirdParty/WebRTC/5414/Include/base/strings/strcat_internal.h, строка 66 · function

```
auto base::internal::StrCatT(span<const StringT> pieces)
```

AST · строки 66–70

```
67 Объявляет — std::basic_string<typename StringT::value_type> result;
68 Вызывает StrAppendT(result, pieces)
69 Возвращает result
```

<a id="sym-1994579"></a>

## base::StrAppend

Source/ThirdParty/WebRTC/5414/Include/base/strings/strcat_win.h, строка 19 · prototype

```
BASE_EXPORT void base::StrAppend(std::wstring * dest,span<const WStringPiece> pieces)
```

Комментарий исходника

```
The following section contains overloads of the cross-platform APIs for
std::wstring and base::WStringPiece.
```

<a id="sym-1994580"></a>

## base::StrAppend

Source/ThirdParty/WebRTC/5414/Include/base/strings/strcat_win.h, строка 20 · prototype

```
BASE_EXPORT void base::StrAppend(std::wstring * dest,span<const std::wstring> pieces)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994581"></a>

## base::StrAppend

Source/ThirdParty/WebRTC/5414/Include/base/strings/strcat_win.h, строка 22 · function

```
void base::StrAppend(std::wstring * dest,std::initializer_list<WStringPiece> pieces)
```

AST · строки 22–25

```
24 Вызывает StrAppend(dest, make_span(pieces))
```

<a id="sym-1994582"></a>

## base::StrCat

Source/ThirdParty/WebRTC/5414/Include/base/strings/strcat_win.h, строка 27 · prototype

```
BASE_EXPORT std::wstring base::StrCat(span<const WStringPiece> pieces)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994583"></a>

## base::StrCat

Source/ThirdParty/WebRTC/5414/Include/base/strings/strcat_win.h, строка 28 · prototype

```
BASE_EXPORT std::wstring base::StrCat(span<const std::wstring> pieces)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994584"></a>

## base::StrCat

Source/ThirdParty/WebRTC/5414/Include/base/strings/strcat_win.h, строка 30 · function

```
std::wstring base::StrCat(std::initializer_list<WStringPiece> pieces)
```

AST · строки 30–32

```
31 Возвращает StrCat(make_span(pieces))
```

<a id="sym-1994585"></a>

## base::NumberToString

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions.h, строка 40 · prototype

```
BASE_EXPORT std::string base::NumberToString(int value)
```

Употребления имени в той же области · [строка 43](symbols-2001.md#sym-2000257)

Комментарий исходника

```
Ignores locale! see warning above.
```

<a id="sym-1994586"></a>

## base::NumberToString16

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions.h, строка 41 · prototype

```
BASE_EXPORT std::u16string base::NumberToString16(int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994587"></a>

## base::NumberToString

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions.h, строка 42 · prototype

```
BASE_EXPORT std::string base::NumberToString(unsigned int value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 43](symbols-2001.md#sym-2000257)

<a id="sym-1994588"></a>

## base::NumberToString16

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions.h, строка 43 · prototype

```
BASE_EXPORT std::u16string base::NumberToString16(unsigned int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994589"></a>

## base::NumberToString

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions.h, строка 44 · prototype

```
BASE_EXPORT std::string base::NumberToString(long value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 43](symbols-2001.md#sym-2000257)

<a id="sym-1994590"></a>

## base::NumberToString16

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions.h, строка 45 · prototype

```
BASE_EXPORT std::u16string base::NumberToString16(long value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994591"></a>

## base::NumberToString

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions.h, строка 46 · prototype

```
BASE_EXPORT std::string base::NumberToString(unsigned long value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 43](symbols-2001.md#sym-2000257)

<a id="sym-1994592"></a>

## base::NumberToString16

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions.h, строка 47 · prototype

```
BASE_EXPORT std::u16string base::NumberToString16(unsigned long value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994593"></a>

## base::NumberToString

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions.h, строка 48 · prototype

```
BASE_EXPORT std::string base::NumberToString(long long value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 43](symbols-2001.md#sym-2000257)

<a id="sym-1994594"></a>

## base::NumberToString16

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions.h, строка 49 · prototype

```
BASE_EXPORT std::u16string base::NumberToString16(long long value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994595"></a>

## base::NumberToString

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions.h, строка 50 · prototype

```
BASE_EXPORT std::string base::NumberToString(unsigned long long value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 43](symbols-2001.md#sym-2000257)

<a id="sym-1994596"></a>

## base::NumberToString16

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions.h, строка 51 · prototype

```
BASE_EXPORT std::u16string base::NumberToString16(unsigned long long value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994597"></a>

## base::NumberToString

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions.h, строка 52 · prototype

```
BASE_EXPORT std::string base::NumberToString(double value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 43](symbols-2001.md#sym-2000257)

<a id="sym-1994598"></a>

## base::NumberToString16

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions.h, строка 53 · prototype

```
BASE_EXPORT std::u16string base::NumberToString16(double value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994599"></a>

## base::StringToInt

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions.h, строка 73 · prototype

```
BASE_EXPORT bool base::StringToInt(StringPiece input,int * output)
```

Комментарий исходника

```
Perform a best-effort conversion of the input string to a numeric type,
setting |*output| to the result of the conversion.  Returns true for
"perfect" conversions; returns false in the following cases:
- Overflow. |*output| will be set to the maximum value supported
by the data type.
- Underflow. |*output| will be set to the minimum value supported
by the data type.
- Trailing characters in the string after parsing the number.  |*output|
will be set to the value of the number that was parsed.
- Leading whitespace in the string before parsing the number. |*output| will
be set to the value of the number that was parsed.
- No characters parseable as a number at the beginning of the string.
|*output| will be set to 0.
- Empty string.  |*output| will be set to 0.
WARNING: Will write to |output| even when returning false.
Read the comments above carefully.
```

<a id="sym-1994600"></a>

## base::StringToInt

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions.h, строка 74 · prototype

```
BASE_EXPORT bool base::StringToInt(StringPiece16 input,int * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994601"></a>

## base::StringToUint

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions.h, строка 76 · prototype

```
BASE_EXPORT bool base::StringToUint(StringPiece input,unsigned * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994602"></a>

## base::StringToUint

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions.h, строка 77 · prototype

```
BASE_EXPORT bool base::StringToUint(StringPiece16 input,unsigned * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994603"></a>

## base::StringToInt64

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions.h, строка 79 · prototype

```
BASE_EXPORT bool base::StringToInt64(StringPiece input,int64_t * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994604"></a>

## base::StringToInt64

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions.h, строка 80 · prototype

```
BASE_EXPORT bool base::StringToInt64(StringPiece16 input,int64_t * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994605"></a>

## base::StringToUint64

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions.h, строка 82 · prototype

```
BASE_EXPORT bool base::StringToUint64(StringPiece input,uint64_t * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994606"></a>

## base::StringToUint64

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions.h, строка 83 · prototype

```
BASE_EXPORT bool base::StringToUint64(StringPiece16 input,uint64_t * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994607"></a>

## base::StringToSizeT

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions.h, строка 85 · prototype

```
BASE_EXPORT bool base::StringToSizeT(StringPiece input,size_t * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994608"></a>

## base::StringToSizeT

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions.h, строка 86 · prototype

```
BASE_EXPORT bool base::StringToSizeT(StringPiece16 input,size_t * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994609"></a>

## base::StringToDouble

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions.h, строка 96 · prototype

```
BASE_EXPORT bool base::StringToDouble(StringPiece input,double * output)
```

Комментарий исходника

```
For floating-point conversions, only conversions of input strings in decimal
form are defined to work.  Behavior with strings representing floating-point
numbers in hexadecimal, and strings representing non-finite values (such as
NaN and inf) is undefined.  Otherwise, these behave the same as the integral
variants.  This expects the input string to NOT be specific to the locale.
If your input is locale specific, use ICU to read the number.
WARNING: Will write to |output| even when returning false.
Read the comments here and above StringToInt() carefully.
```

<a id="sym-1994610"></a>

## base::StringToDouble

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions.h, строка 97 · prototype

```
BASE_EXPORT bool base::StringToDouble(StringPiece16 input,double * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994611"></a>

## base::HexEncode

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions.h, строка 107 · prototype

```
BASE_EXPORT std::string base::HexEncode(const void * bytes,size_t size)
```

Комментарий исходника

```
Returns a hex string representation of a binary buffer. The returned hex
string will be in upper case. This function does not check if |size| is
within reasonable limits since it's written with trusted data in mind.  If
you suspect that the data you want to format might be large, the absolute
max size for |size| should be is
std::numeric_limits<size_t>::max() / 2
```

<a id="sym-1994612"></a>

## base::HexEncode

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions.h, строка 108 · prototype

```
BASE_EXPORT std::string base::HexEncode(base::span<const uint8_t> bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994613"></a>

## base::HexStringToInt

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions.h, строка 113 · prototype

```
BASE_EXPORT bool base::HexStringToInt(StringPiece input,int * output)
```

Комментарий исходника

```
Best effort conversion, see StringToInt above for restrictions.
Will only successful parse hex values that will fit into |output|, i.e.
-0x80000000 < |input| < 0x7FFFFFFF.
```

<a id="sym-1994614"></a>

## base::HexStringToUInt

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions.h, строка 119 · prototype

```
BASE_EXPORT bool base::HexStringToUInt(StringPiece input,uint32_t * output)
```

Комментарий исходника

```
Best effort conversion, see StringToInt above for restrictions.
Will only successful parse hex values that will fit into |output|, i.e.
0x00000000 < |input| < 0xFFFFFFFF.
The string is not required to start with 0x.
```

<a id="sym-1994615"></a>

## base::HexStringToInt64

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions.h, строка 124 · prototype

```
BASE_EXPORT bool base::HexStringToInt64(StringPiece input,int64_t * output)
```

Комментарий исходника

```
Best effort conversion, see StringToInt above for restrictions.
Will only successful parse hex values that will fit into |output|, i.e.
-0x8000000000000000 < |input| < 0x7FFFFFFFFFFFFFFF.
```

<a id="sym-1994616"></a>

## base::HexStringToUInt64

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions.h, строка 130 · prototype

```
BASE_EXPORT bool base::HexStringToUInt64(StringPiece input,uint64_t * output)
```

Комментарий исходника

```
Best effort conversion, see StringToInt above for restrictions.
Will only successful parse hex values that will fit into |output|, i.e.
0x0000000000000000 < |input| < 0xFFFFFFFFFFFFFFFF.
The string is not required to start with 0x.
```

<a id="sym-1994617"></a>

## base::HexStringToBytes

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions.h, строка 136 · prototype

```
BASE_EXPORT bool base::HexStringToBytes(StringPiece input,std::vector<uint8_t> * output)
```

Комментарий исходника

```
Similar to the previous functions, except that output is a vector of bytes.
|*output| will contain as many bytes as were successfully parsed prior to the
error.  There is no overflow, but input.size() must be evenly divisible by 2.
Leading 0x or +/- are not allowed.
```

<a id="sym-1994618"></a>

## base::HexStringToString

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions.h, строка 140 · prototype

```
BASE_EXPORT bool base::HexStringToString(StringPiece input,std::string * output)
```

Комментарий исходника

```
Same as HexStringToBytes, but for an std::string.
```

<a id="sym-1994619"></a>

## base::HexStringToSpan

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions.h, строка 148 · prototype

```
BASE_EXPORT bool base::HexStringToSpan(StringPiece input,base::span<uint8_t> output)
```

Комментарий исходника

```
Decodes the hex string |input| into a presized |output|. The output buffer
must be sized exactly to |input.size() / 2| or decoding will fail and no
bytes will be written to |output|. Decoding an empty input is also
considered a failure. When decoding fails due to encountering invalid input
characters, |output| will have been filled with the decoded bytes up until
the failure.
```

<a id="sym-1994620"></a>

## base::internal::IntToStringT

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions_internal.h, строка 27 · function

```
STR base::internal::IntToStringT(INT value)
```

AST · строки 27–57

```
30 Объявляет — const size_t kOutputBufSize = 3 * sizeof(INT) + std::numeric_limits<INT>::is_signed;
35 Операция — using CHR = typename STR::value_type;
36 Объявляет — CHR outbuf[kOutputBufSize];
40 Объявляет — std::make_unsigned_t<INT> res = CheckedNumeric<INT>(value).UnsignedAbs().ValueOrDie();
43 Объявляет — CHR* end = outbuf + kOutputBufSize;
44 Объявляет — CHR* i = end;
45 Тело цикла — do
46   Операция — --i
47   Вызывает DCHECK(i != outbuf)
48   Записывает в *i значение static_cast<CHR>((res % 10) + '0')
49   Обновляет res операцией /= с 10
45 Условие продолжения — (res != 0)
51 Если (IsValueNegative(value))
52   Операция — --i
53   Вызывает DCHECK(i != outbuf)
54   Записывает в *i значение static_cast<CHR>('-')
56 Возвращает STR(i, end)
```

<a id="sym-1994621"></a>

## base::internal::CharToDigit

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions_internal.h, строка 61 · function

```
absl::optional<uint8_t> base::internal::CharToDigit(CHAR c)
```

AST · строки 61–73

```
62 Операция — static_assert(1 <= BASE && BASE <= 36, "BASE needs to be in [1, 36]");
63 Если (c >= '0' && c < '0' + std::min(BASE, 10))
64   Возвращает static_cast<uint8_t>(c - '0')
66 Если (c >= 'a' && c < 'a' + BASE - 10)
67   Возвращает static_cast<uint8_t>(c - 'a' + 10)
69 Если (c >= 'A' && c < 'A' + BASE - 10)
70   Возвращает static_cast<uint8_t>(c - 'A' + 10)
72 Возвращает absl::nullopt
```

<a id="sym-1994622"></a>

## base::internal::WhitespaceHelper::Invoke

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions_internal.h, строка 85 · function

```
bool base::internal::WhitespaceHelper::Invoke(char c)
```

AST · строки 85–87

```
86 Возвращает 0 != isspace(static_cast<unsigned char>(c))
```

<a id="sym-1994623"></a>

## base::internal::WhitespaceHelper::Invoke

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions_internal.h, строка 93 · function

```
bool base::internal::WhitespaceHelper::Invoke(char16_t c)
```

AST · строки 93–93

```
93 Возвращает 0 != iswspace(c)
```

<a id="sym-1994624"></a>

## base::internal::LocalIsWhitespace

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions_internal.h, строка 97 · function

```
bool base::internal::LocalIsWhitespace(CHAR c)
```

AST · строки 97–99

```
98 Возвращает WhitespaceHelper<CHAR>::Invoke(c)
```

<a id="sym-1994625"></a>

## base::internal::StringToNumberParser::Base::Invoke

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions_internal.h, строка 121 · function

```
Result base::internal::StringToNumberParser::Base::Invoke(Iter begin,Iter end)
```

AST · строки 121–153

```
122 Объявляет — Number value = 0;
124 Если (begin == end)
125   Возвращает {value, false}
130 Если (kBase == 16 && end - begin > 2 && *begin == '0' && (*(begin + 1) == 'x' || *(begin + 1) == 'X'))
132   Обновляет begin операцией += с 2
135 Цикл — for (Iter current = begin; current != end; ++current)
136   Объявляет — absl::optional<uint8_t> new_digit = CharToDigit<kBase>(*current);
138   Если (!new_digit)
139     Возвращает {value, false}
142   Если (current != begin)
143     Объявляет — Result result = Sign::CheckBounds(value, *new_digit);
144     Если (!result.valid)
145       Возвращает result
147     Обновляет value операцией *= с kBase
150   Записывает в value значение Sign::Increment(value, *new_digit)
152 Возвращает {value, true}
```

<a id="sym-1994626"></a>

## base::internal::StringToNumberParser::Positive::CheckBounds

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions_internal.h, строка 158 · function

```
Result base::internal::StringToNumberParser::Positive::CheckBounds(Number value,uint8_t new_digit)
```

AST · строки 158–165

```
159 Если (value > static_cast<Number>(kMax / kBase) || (value == static_cast<Number>(kMax / kBase) && new_digit > kMax % kBase))
162   Возвращает {kMax, false}
164 Возвращает {value, true}
```

<a id="sym-1994627"></a>

## base::internal::StringToNumberParser::Positive::Increment

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions_internal.h, строка 166 · function

```
Number base::internal::StringToNumberParser::Positive::Increment(Number lhs,uint8_t rhs)
```

AST · строки 166–166

```
166 Возвращает lhs + rhs
```

<a id="sym-1994628"></a>

## base::internal::StringToNumberParser::Negative::CheckBounds

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions_internal.h, строка 171 · function

```
Result base::internal::StringToNumberParser::Negative::CheckBounds(Number value,uint8_t new_digit)
```

AST · строки 171–177

```
172 Если (value < kMin / kBase || (value == kMin / kBase && new_digit > 0 - kMin % kBase))
174   Возвращает {kMin, false}
176 Возвращает {value, true}
```

<a id="sym-1994629"></a>

## base::internal::StringToNumberParser::Negative::Increment

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions_internal.h, строка 178 · function

```
Number base::internal::StringToNumberParser::Negative::Increment(Number lhs,uint8_t rhs)
```

AST · строки 178–178

```
178 Возвращает lhs - rhs
```

<a id="sym-1994630"></a>

## base::internal::StringToNumber

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions_internal.h, строка 183 · function

```
auto base::internal::StringToNumber(BasicStringPiece<CharT> input)
```

AST · строки 183–213

```
184 Операция — using Parser = StringToNumberParser<Number, kBase>;
185 Операция — using Result = typename Parser::Result;
187 Объявляет — bool has_leading_whitespace = false;
188 Объявляет — auto begin = input.begin();
189 Объявляет — auto end = input.end();
191 Цикл с условием — while (begin != end && LocalIsWhitespace(*begin))
192   Записывает в has_leading_whitespace значение true
193   Операция — ++begin
196 Если (begin != end && *begin == '-')
197   Если (!std::numeric_limits<Number>::is_signed)
198     Возвращает Result{0, false}
201   Объявляет — Result result = Parser::Negative::Invoke(begin + 1, end);
202   Обновляет result.valid операцией &= с !has_leading_whitespace
203   Возвращает result
206 Если (begin != end && *begin == '+')
207   Операция — ++begin
210 Объявляет — Result result = Parser::Positive::Invoke(begin, end);
211 Обновляет result.valid операцией &= с !has_leading_whitespace
212 Возвращает result
```

<a id="sym-1994631"></a>

## base::internal::StringToIntImpl

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions_internal.h, строка 216 · function

```
bool base::internal::StringToIntImpl(T input,VALUE & output)
```

AST · строки 216–220

```
217 Объявляет — auto result = StringToNumber<VALUE, 10, CharT>(input);
218 Записывает в output значение result.value
219 Возвращает result.valid
```

<a id="sym-1994632"></a>

## base::internal::HexStringToIntImpl

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions_internal.h, строка 223 · function

```
bool base::internal::HexStringToIntImpl(T input,VALUE & output)
```

AST · строки 223–227

```
224 Объявляет — auto result = StringToNumber<VALUE, 16, CharT>(input);
225 Записывает в output значение result.value
226 Возвращает result.valid
```

<a id="sym-1994633"></a>

## base::internal::GetDoubleToStringConverter

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions_internal.h, строка 230 · function

```
const double_conversion::DoubleToStringConverter * base::internal::GetDoubleToStringConverter()
```

AST · строки 230–235

```
231 Объявляет — static double_conversion::DoubleToStringConverter converter( double_conversion::DoubleToStringConverter::EMIT_POSITIVE_EXPONENT_SIGN, nullptr, nullptr, 'e', -6, 12, 0, 0);
234 Возвращает &converter
```

<a id="sym-1994634"></a>

## base::internal::ToString

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions_internal.h, строка 241 · function

```
StringT base::internal::ToString(const typename StringT::value_type * data,size_t size)
```

Возвращает результат StringT с аргументами data, size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 241–243

```
242 Возвращает StringT(data, size)
```

<a id="sym-1994635"></a>

## base::internal::ToString

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions_internal.h, строка 246 · function

```
StringT base::internal::ToString(const CharT * data,size_t size)
```

Возвращает результат StringT с аргументами data, data + size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 246–248

```
247 Возвращает StringT(data, data + size)
```

<a id="sym-1994636"></a>

## base::internal::DoubleToStringT

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions_internal.h, строка 251 · function

```
StringT base::internal::DoubleToStringT(double value)
```

AST · строки 251–256

```
252 Объявляет — char buffer[32];
253 Объявляет — double_conversion::StringBuilder builder(buffer, sizeof(buffer));
254 Вызывает GetDoubleToStringConverter()->ToShortest(value, &builder)
255 Возвращает ToString<StringT>(buffer, static_cast<size_t>(builder.position()))
```

<a id="sym-1994637"></a>

## base::internal::StringToDoubleImpl

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions_internal.h, строка 259 · function

```
bool base::internal::StringToDoubleImpl(STRING input,const CHAR * data,double & output)
```

AST · строки 259–279

```
260 Объявляет — static double_conversion::StringToDoubleConverter converter( double_conversion::StringToDoubleConverter::ALLOW_LEADING_SPACES | double_conversion::StringToDoubleConverter::ALLOW_TRAILING_JUNK, 0.0, 0, nullptr, nullptr);
265 Объявляет — int processed_characters_count;
266 Записывает в output значение converter.StringToDouble(data, checked_cast<int>(input.size()), &processed_characters_count)
276 Возвращает !input.empty() && output != HUGE_VAL && output != -HUGE_VAL && static_cast<size_t>(processed_characters_count) == input.size() && !IsWhitespace(input[0])
```

<a id="sym-1994638"></a>

## base::internal::HexStringToByteContainer

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions_internal.h, строка 282 · function

```
bool base::internal::HexStringToByteContainer(StringPiece input,OutIter output)
```

AST · строки 282–297

```
283 Объявляет — size_t count = input.size();
284 Если (count == 0 || (count % 2) != 0)
285   Возвращает false
286 Цикл — for (uintptr_t i = 0; i < count / 2; ++i)
288   Объявляет — absl::optional<uint8_t> msb = CharToDigit<16>(input[i * 2]);
290   Объявляет — absl::optional<uint8_t> lsb = CharToDigit<16>(input[i * 2 + 1]);
291   Если (!msb || !lsb)
292     Возвращает false
294   Записывает в *(output++) значение static_cast<Char>((*msb << 4) | *lsb)
296 Возвращает true
```

<a id="sym-1994639"></a>

## base::NumberToWString

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions_win.h, строка 15 · prototype

```
BASE_EXPORT std::wstring base::NumberToWString(int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994640"></a>

## base::NumberToWString

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions_win.h, строка 16 · prototype

```
BASE_EXPORT std::wstring base::NumberToWString(unsigned int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994641"></a>

## base::NumberToWString

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions_win.h, строка 17 · prototype

```
BASE_EXPORT std::wstring base::NumberToWString(long value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994642"></a>

## base::NumberToWString

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions_win.h, строка 18 · prototype

```
BASE_EXPORT std::wstring base::NumberToWString(unsigned long value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994643"></a>

## base::NumberToWString

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions_win.h, строка 19 · prototype

```
BASE_EXPORT std::wstring base::NumberToWString(long long value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994644"></a>

## base::NumberToWString

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions_win.h, строка 20 · prototype

```
BASE_EXPORT std::wstring base::NumberToWString(unsigned long long value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994645"></a>

## base::NumberToWString

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions_win.h, строка 21 · prototype

```
BASE_EXPORT std::wstring base::NumberToWString(double value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994646"></a>

## base::StringToInt

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions_win.h, строка 25 · prototype

```
BASE_EXPORT bool base::StringToInt(WStringPiece input,int * output)
```

Комментарий исходника

```
The following section contains overloads of the cross-platform APIs for
std::wstring and base::WStringPiece.
```

<a id="sym-1994647"></a>

## base::StringToUint

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions_win.h, строка 26 · prototype

```
BASE_EXPORT bool base::StringToUint(WStringPiece input,unsigned * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994648"></a>

## base::StringToInt64

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions_win.h, строка 27 · prototype

```
BASE_EXPORT bool base::StringToInt64(WStringPiece input,int64_t * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994649"></a>

## base::StringToUint64

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions_win.h, строка 28 · prototype

```
BASE_EXPORT bool base::StringToUint64(WStringPiece input,uint64_t * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994650"></a>

## base::StringToSizeT

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions_win.h, строка 29 · prototype

```
BASE_EXPORT bool base::StringToSizeT(WStringPiece input,size_t * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994651"></a>

## base::StringToDouble

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_number_conversions_win.h, строка 30 · prototype

```
BASE_EXPORT bool base::StringToDouble(WStringPiece input,double * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994652"></a>

## base::internal::find

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 53 · prototype

```
BASE_EXPORT size_t base::internal::find(StringPiece self,StringPiece s,size_t pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994653"></a>

## base::internal::find

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 54 · prototype

```
BASE_EXPORT size_t base::internal::find(StringPiece16 self,StringPiece16 s,size_t pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994654"></a>

## base::internal::rfind

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 56 · prototype

```
BASE_EXPORT size_t base::internal::rfind(StringPiece self,StringPiece s,size_t pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994655"></a>

## base::internal::rfind

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 57 · prototype

```
BASE_EXPORT size_t base::internal::rfind(StringPiece16 self,StringPiece16 s,size_t pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994656"></a>

## base::internal::find_first_of

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 59 · prototype

```
BASE_EXPORT size_t base::internal::find_first_of(StringPiece self,StringPiece s,size_t pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994657"></a>

## base::internal::find_first_of

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 60 · prototype

```
BASE_EXPORT size_t base::internal::find_first_of(StringPiece16 self,StringPiece16 s,size_t pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994658"></a>

## base::internal::find_first_not_of

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 64 · prototype

```
BASE_EXPORT size_t base::internal::find_first_not_of(StringPiece self,StringPiece s,size_t pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994659"></a>

## base::internal::find_first_not_of

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 67 · prototype

```
BASE_EXPORT size_t base::internal::find_first_not_of(StringPiece16 self,StringPiece16 s,size_t pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994660"></a>

## base::internal::find_last_of

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 71 · prototype

```
BASE_EXPORT size_t base::internal::find_last_of(StringPiece self,StringPiece s,size_t pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994661"></a>

## base::internal::find_last_of

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 72 · prototype

```
BASE_EXPORT size_t base::internal::find_last_of(StringPiece16 self,StringPiece16 s,size_t pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994662"></a>

## base::internal::find_last_not_of

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 76 · prototype

```
BASE_EXPORT size_t base::internal::find_last_not_of(StringPiece self,StringPiece s,size_t pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994663"></a>

## base::internal::find_last_not_of

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 79 · prototype

```
BASE_EXPORT size_t base::internal::find_last_not_of(StringPiece16 self,StringPiece16 s,size_t pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994664"></a>

## base::internal::find

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 83 · prototype

```
BASE_EXPORT size_t base::internal::find(WStringPiece self,WStringPiece s,size_t pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994665"></a>

## base::internal::rfind

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 84 · prototype

```
BASE_EXPORT size_t base::internal::rfind(WStringPiece self,WStringPiece s,size_t pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994666"></a>

## base::internal::find_first_of

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 85 · prototype

```
BASE_EXPORT size_t base::internal::find_first_of(WStringPiece self,WStringPiece s,size_t pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994667"></a>

## base::internal::find_first_not_of

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 86 · prototype

```
BASE_EXPORT size_t base::internal::find_first_not_of(WStringPiece self,WStringPiece s,size_t pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994668"></a>

## base::internal::find_last_of

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 89 · prototype

```
BASE_EXPORT size_t base::internal::find_last_of(WStringPiece self,WStringPiece s,size_t pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994669"></a>

## base::internal::find_last_not_of

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 90 · prototype

```
BASE_EXPORT size_t base::internal::find_last_not_of(WStringPiece self,WStringPiece s,size_t pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994670"></a>

## base::BasicStringPiece::BasicStringPiece

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 116 · function

```
base::BasicStringPiece::BasicStringPiece()
```

AST · строки 116–116

```
116 Инициализирует — : ptr_(nullptr), length_(0)
116 Пустое тело функции.
```

<a id="sym-1994671"></a>

## base::BasicStringPiece::BasicStringPiece

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 117 · prototype

```
base::BasicStringPiece::BasicStringPiece(const BasicStringPiece & other)
```

Явное объявление · строки 117–117

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1994672"></a>

## base::BasicStringPiece::operator =

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 118 · prototype

```
BasicStringPiece & base::BasicStringPiece::operator =(const BasicStringPiece & view)
```

Явное объявление · строки 118–118

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1994673"></a>

## base::BasicStringPiece::BasicStringPiece

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 120 · function

```
base::BasicStringPiece::BasicStringPiece(const CharT * s,size_type count)
```

AST · строки 120–121

```
121 Инициализирует — : ptr_(s), length_(count)
121 Пустое тело функции.
```

<a id="sym-1994674"></a>

## base::BasicStringPiece::BasicStringPiece

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 122 · function

```
base::BasicStringPiece::BasicStringPiece(const CharT * s)
```

AST · строки 122–126

```
123 Инициализирует — : ptr_(s), length_(s ? traits_type::length(s) : 0)
125 Вызывает CHECK(s)
```

<a id="sym-1994675"></a>

## base::BasicStringPiece::BasicStringPiece

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 133 · function

```
base::BasicStringPiece::BasicStringPiece(T)
```

AST · строки 133–137

```
134 Операция — static_assert(sizeof(T) == 0, // Always false. "StringPiece does not support construction from nullptr, use " "the default constructor instead.");
```

<a id="sym-1994676"></a>

## base::BasicStringPiece::BasicStringPiece

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 143 · function

```
base::BasicStringPiece::BasicStringPiece(const std::basic_string<CharT> & str)
```

AST · строки 143–144

```
144 Инициализирует — : ptr_(str.data()), length_(str.size())
144 Пустое тело функции.
```

<a id="sym-1994677"></a>

## base::BasicStringPiece::operator std::basic_string<CharT>

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 145 · function

```
base::BasicStringPiece::operator std::basic_string<CharT>() const
```

Границы Ctags · строки 145–147

```
146 Возвращает std::basic_string<CharT>(data(), size())
```

<a id="sym-1994678"></a>

## base::BasicStringPiece::begin

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 149 · function

```
const_iterator base::BasicStringPiece::begin() const
```

AST · строки 149–149

```
149 Возвращает ptr_
```

<a id="sym-1994679"></a>

## base::BasicStringPiece::cbegin

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 150 · function

```
const_iterator base::BasicStringPiece::cbegin() const
```

AST · строки 150–150

```
150 Возвращает ptr_
```

<a id="sym-1994680"></a>

## base::BasicStringPiece::end

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 151 · function

```
const_iterator base::BasicStringPiece::end() const
```

AST · строки 151–151

```
151 Возвращает ptr_ + length_
```

<a id="sym-1994681"></a>

## base::BasicStringPiece::cend

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 152 · function

```
const_iterator base::BasicStringPiece::cend() const
```

AST · строки 152–152

```
152 Возвращает ptr_ + length_
```

<a id="sym-1994682"></a>

## base::BasicStringPiece::rbegin

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 153 · function

```
const_reverse_iterator base::BasicStringPiece::rbegin() const
```

Возвращает результат const_reverse_iterator с аргументами ptr_ + length_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–155

```
154 Возвращает const_reverse_iterator(ptr_ + length_)
```

<a id="sym-1994683"></a>

## base::BasicStringPiece::crbegin

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 156 · function

```
const_reverse_iterator base::BasicStringPiece::crbegin() const
```

Возвращает результат const_reverse_iterator с аргументами ptr_ + length_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–158

```
157 Возвращает const_reverse_iterator(ptr_ + length_)
```

<a id="sym-1994684"></a>

## base::BasicStringPiece::rend

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 159 · function

```
const_reverse_iterator base::BasicStringPiece::rend() const
```

Возвращает результат const_reverse_iterator с аргументами ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–161

```
160 Возвращает const_reverse_iterator(ptr_)
```

<a id="sym-1994685"></a>

## base::BasicStringPiece::crend

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 162 · function

```
const_reverse_iterator base::BasicStringPiece::crend() const
```

Возвращает результат const_reverse_iterator с аргументами ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–164

```
163 Возвращает const_reverse_iterator(ptr_)
```

<a id="sym-1994686"></a>

## base::BasicStringPiece::operator []

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 166 · function

```
const_reference base::BasicStringPiece::operator [](size_type pos) const
```

Возвращает результат at с аргументами pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–169

```
168 Возвращает at(pos)
```

<a id="sym-1994687"></a>

## base::BasicStringPiece::at

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 170 · function

```
const_reference base::BasicStringPiece::at(size_type pos) const
```

AST · строки 170–173

```
171 Вызывает CHECK_LT(pos, size())
172 Возвращает data()[pos]
```

<a id="sym-1994688"></a>

## base::BasicStringPiece::front

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 175 · function

```
const_reference base::BasicStringPiece::front() const
```

AST · строки 175–175

```
175 Возвращает operator[](0)
```

<a id="sym-1994689"></a>

## base::BasicStringPiece::back

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 177 · function

```
const_reference base::BasicStringPiece::back() const
```

AST · строки 177–177

```
177 Возвращает operator[](size() - 1)
```

<a id="sym-1994690"></a>

## base::BasicStringPiece::data

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 179 · function

```
const_pointer base::BasicStringPiece::data() const
```

AST · строки 179–179

```
179 Возвращает ptr_
```

<a id="sym-1994691"></a>

## base::BasicStringPiece::size

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 181 · function

```
size_type base::BasicStringPiece::size() const
```

AST · строки 181–181

```
181 Возвращает length_
```

<a id="sym-1994692"></a>

## base::BasicStringPiece::length

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 182 · function

```
size_type base::BasicStringPiece::length() const
```

AST · строки 182–182

```
182 Возвращает length_
```

<a id="sym-1994693"></a>

## base::BasicStringPiece::max_size

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 184 · function

```
size_type base::BasicStringPiece::max_size() const
```

AST · строки 184–186

```
185 Возвращает std::numeric_limits<size_type>::max() / sizeof(CharT)
```

<a id="sym-1994694"></a>

## base::BasicStringPiece::empty

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 188 · function

```
bool base::BasicStringPiece::empty() const
```

AST · строки 188–188

```
188 Возвращает size() == 0
```

<a id="sym-1994695"></a>

## base::BasicStringPiece::remove_prefix

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 190 · function

```
void base::BasicStringPiece::remove_prefix(size_type n)
```

AST · строки 190–195

```
192 Вызывает CHECK_LE(n, size())
193 Обновляет ptr_ операцией += с n
194 Обновляет length_ операцией -= с n
```

<a id="sym-1994696"></a>

## base::BasicStringPiece::remove_suffix

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 197 · function

```
void base::BasicStringPiece::remove_suffix(size_type n)
```

AST · строки 197–201

```
199 Вызывает CHECK_LE(n, size())
200 Обновляет length_ операцией -= с n
```

<a id="sym-1994697"></a>

## base::BasicStringPiece::swap

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 203 · function

```
void base::BasicStringPiece::swap(BasicStringPiece & v)
```

AST · строки 203–211

```
205 Объявляет — const const_pointer ptr = ptr_;
206 Записывает в ptr_ значение v.ptr_
207 Записывает в v.ptr_ значение ptr
208 Объявляет — const size_type length = length_;
209 Записывает в length_ значение v.length_
210 Записывает в v.length_ значение length
```

<a id="sym-1994698"></a>

## base::BasicStringPiece::copy

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 213 · function

```
size_type base::BasicStringPiece::copy(CharT * dest,size_type count,size_type pos=0) const
```

AST · строки 213–220

```
216 Вызывает CHECK_LE(pos, size())
217 Объявляет — const size_type rcount = std::min(count, size() - pos);
218 Вызывает traits_type::copy(dest, data() + pos, rcount)
219 Возвращает rcount
```

<a id="sym-1994699"></a>

## base::BasicStringPiece::substr

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 222 · function

```
BasicStringPiece base::BasicStringPiece::substr(size_type pos=0,size_type count=npos) const
```

AST · строки 222–227

```
224 Вызывает CHECK_LE(pos, size())
225 Объявляет — const size_type rcount = std::min(count, size() - pos);
226 Возвращает {data() + pos, rcount}
```

<a id="sym-1994700"></a>

## base::BasicStringPiece::compare

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 229 · function

```
int base::BasicStringPiece::compare(BasicStringPiece v) const
```

AST · строки 229–237

```
230 Объявляет — const size_type rlen = std::min(size(), v.size());
231 Объявляет — const int result = traits_type::compare(data(), v.data(), rlen);
232 Если (result != 0)
233   Возвращает result
234 Если (size() == v.size())
235   Возвращает 0
236 Возвращает size() < v.size() ? -1 : 1
```

<a id="sym-1994701"></a>

## base::BasicStringPiece::compare

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 238 · function

```
int base::BasicStringPiece::compare(size_type pos1,size_type count1,BasicStringPiece v) const
```

AST · строки 238–242

```
241 Возвращает substr(pos1, count1).compare(v)
```

<a id="sym-1994702"></a>

## base::BasicStringPiece::compare

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 243 · function

```
int base::BasicStringPiece::compare(size_type pos1,size_type count1,BasicStringPiece v,size_type pos2,size_type count2) const
```

AST · строки 243–249

```
248 Возвращает substr(pos1, count1).compare(v.substr(pos2, count2))
```

<a id="sym-1994703"></a>

## base::BasicStringPiece::compare

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 250 · function

```
int base::BasicStringPiece::compare(const CharT * s) const
```

AST · строки 250–252

```
251 Возвращает compare(BasicStringPiece(s))
```

<a id="sym-1994704"></a>

## base::BasicStringPiece::compare

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 253 · function

```
int base::BasicStringPiece::compare(size_type pos1,size_type count1,const CharT * s) const
```

AST · строки 253–257

```
256 Возвращает substr(pos1, count1).compare(BasicStringPiece(s))
```

<a id="sym-1994705"></a>

## base::BasicStringPiece::compare

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 258 · function

```
int base::BasicStringPiece::compare(size_type pos1,size_type count1,const CharT * s,size_type count2) const
```

AST · строки 258–263

```
262 Возвращает substr(pos1, count1).compare(BasicStringPiece(s, count2))
```

<a id="sym-1994706"></a>

## base::BasicStringPiece::find

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 265 · function

```
size_type base::BasicStringPiece::find(BasicStringPiece v,size_type pos=0) const
```

AST · строки 265–278

```
267 Если (is_constant_evaluated())
268   Если (v.size() > size())
269     Возвращает npos
270   Цикл — for (size_type p = pos; p <= size() - v.size(); ++p)
271     Если (!compare(p, v.size(), v))
272       Возвращает p
274   Возвращает npos
277 Возвращает internal::find(*this, v, pos)
```

<a id="sym-1994707"></a>

## base::BasicStringPiece::find

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 279 · function

```
size_type base::BasicStringPiece::find(CharT ch,size_type pos=0) const
```

AST · строки 279–286

```
280 Если (pos >= size())
281   Возвращает npos
283 Объявляет — const const_pointer result = traits_type::find(data() + pos, size() - pos, ch);
285 Возвращает result ? static_cast<size_type>(result - data()) : npos
```

<a id="sym-1994708"></a>

## base::BasicStringPiece::find

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 287 · function

```
size_type base::BasicStringPiece::find(const CharT * s,size_type pos,size_type count) const
```

AST · строки 287–291

```
290 Возвращает find(BasicStringPiece(s, count), pos)
```

<a id="sym-1994709"></a>

## base::BasicStringPiece::find

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 292 · function

```
size_type base::BasicStringPiece::find(const CharT * s,size_type pos=0) const
```

AST · строки 292–294

```
293 Возвращает find(BasicStringPiece(s), pos)
```

<a id="sym-1994710"></a>

## base::BasicStringPiece::rfind

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 296 · function

```
size_type base::BasicStringPiece::rfind(BasicStringPiece v,size_type pos=npos) const
```

AST · строки 296–311

```
298 Если (is_constant_evaluated())
299   Если (v.size() > size())
300     Возвращает npos
301   Цикл — for (size_type p = std::min(size() - v.size(), pos);; --p)
302     Если (!compare(p, v.size(), v))
303       Возвращает p
304     Если (!p)
305       Выходит из ближайшего цикла или switch — break;
307   Возвращает npos
310 Возвращает internal::rfind(*this, v, pos)
```

<a id="sym-1994711"></a>

## base::BasicStringPiece::rfind

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 312 · function

```
size_type base::BasicStringPiece::rfind(CharT c,size_type pos=npos) const
```

AST · строки 312–324

```
313 Если (empty())
314   Возвращает npos
316 Цикл — for (size_t i = std::min(pos, size() - 1);; --i)
317   Если (data()[i] == c)
318     Возвращает i
320   Если (i == 0)
321     Выходит из ближайшего цикла или switch — break;
323 Возвращает npos
```

<a id="sym-1994712"></a>

## base::BasicStringPiece::rfind

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 325 · function

```
size_type base::BasicStringPiece::rfind(const CharT * s,size_type pos,size_type count) const
```

AST · строки 325–329

```
328 Возвращает rfind(BasicStringPiece(s, count), pos)
```

<a id="sym-1994713"></a>

## base::BasicStringPiece::rfind

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 330 · function

```
size_type base::BasicStringPiece::rfind(const CharT * s,size_type pos=npos) const
```

AST · строки 330–332

```
331 Возвращает rfind(BasicStringPiece(s), pos)
```

<a id="sym-1994714"></a>

## base::BasicStringPiece::find_first_of

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 334 · function

```
size_type base::BasicStringPiece::find_first_of(BasicStringPiece v,size_type pos=0) const
```

AST · строки 334–347

```
336 Если (is_constant_evaluated())
337   Если (empty() || v.empty())
338     Возвращает npos
339   Цикл — for (size_type p = pos; p < size(); ++p)
340     Если (v.find(data()[p]) != npos)
341       Возвращает p
343   Возвращает npos
346 Возвращает internal::find_first_of(*this, v, pos)
```

<a id="sym-1994715"></a>

## base::BasicStringPiece::find_first_of

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 348 · function

```
size_type base::BasicStringPiece::find_first_of(CharT c,size_type pos=0) const
```

Возвращает результат find с аргументами c, pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 348–350

```
349 Возвращает find(c, pos)
```

<a id="sym-1994716"></a>

## base::BasicStringPiece::find_first_of

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 351 · function

```
size_type base::BasicStringPiece::find_first_of(const CharT * s,size_type pos,size_type count) const
```

AST · строки 351–355

```
354 Возвращает find_first_of(BasicStringPiece(s, count), pos)
```

<a id="sym-1994717"></a>

## base::BasicStringPiece::find_first_of

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 356 · function

```
size_type base::BasicStringPiece::find_first_of(const CharT * s,size_type pos=0) const
```

AST · строки 356–358

```
357 Возвращает find_first_of(BasicStringPiece(s), pos)
```

<a id="sym-1994718"></a>

## base::BasicStringPiece::find_last_of

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 360 · function

```
size_type base::BasicStringPiece::find_last_of(BasicStringPiece v,size_type pos=npos) const
```

AST · строки 360–375

```
362 Если (is_constant_evaluated())
363   Если (empty() || v.empty())
364     Возвращает npos
365   Цикл — for (size_type p = std::min(pos, size() - 1);; --p)
366     Если (v.find(data()[p]) != npos)
367       Возвращает p
368     Если (!p)
369       Выходит из ближайшего цикла или switch — break;
371   Возвращает npos
374 Возвращает internal::find_last_of(*this, v, pos)
```

<a id="sym-1994719"></a>

## base::BasicStringPiece::find_last_of

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 376 · function

```
size_type base::BasicStringPiece::find_last_of(CharT c,size_type pos=npos) const
```

Возвращает результат rfind с аргументами c, pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 376–379

```
378 Возвращает rfind(c, pos)
```

<a id="sym-1994720"></a>

## base::BasicStringPiece::find_last_of

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 380 · function

```
size_type base::BasicStringPiece::find_last_of(const CharT * s,size_type pos,size_type count) const
```

AST · строки 380–384

```
383 Возвращает find_last_of(BasicStringPiece(s, count), pos)
```

<a id="sym-1994721"></a>

## base::BasicStringPiece::find_last_of

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 385 · function

```
size_type base::BasicStringPiece::find_last_of(const CharT * s,size_type pos=npos) const
```

AST · строки 385–387

```
386 Возвращает find_last_of(BasicStringPiece(s), pos)
```

<a id="sym-1994722"></a>

## base::BasicStringPiece::find_first_not_of

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 389 · function

```
size_type base::BasicStringPiece::find_first_not_of(BasicStringPiece v,size_type pos=0) const
```

AST · строки 389–402

```
391 Если (is_constant_evaluated())
392   Если (empty())
393     Возвращает npos
394   Цикл — for (size_type p = pos; p < size(); ++p)
395     Если (v.find(data()[p]) == npos)
396       Возвращает p
398   Возвращает npos
401 Возвращает internal::find_first_not_of(*this, v, pos)
```

<a id="sym-1994723"></a>

## base::BasicStringPiece::find_first_not_of

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 403 · function

```
size_type base::BasicStringPiece::find_first_not_of(CharT c,size_type pos=0) const
```

AST · строки 403–413

```
405 Если (empty())
406   Возвращает npos
408 Цикл — for (; pos < size(); ++pos)
409   Если (data()[pos] != c)
410     Возвращает pos
412 Возвращает npos
```

<a id="sym-1994724"></a>

## base::BasicStringPiece::find_first_not_of

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 414 · function

```
size_type base::BasicStringPiece::find_first_not_of(const CharT * s,size_type pos,size_type count) const
```

AST · строки 414–418

```
417 Возвращает find_first_not_of(BasicStringPiece(s, count), pos)
```

<a id="sym-1994725"></a>

## base::BasicStringPiece::find_first_not_of

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 419 · function

```
size_type base::BasicStringPiece::find_first_not_of(const CharT * s,size_type pos=0) const
```

AST · строки 419–422

```
421 Возвращает find_first_not_of(BasicStringPiece(s), pos)
```

<a id="sym-1994726"></a>

## base::BasicStringPiece::find_last_not_of

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 424 · function

```
size_type base::BasicStringPiece::find_last_not_of(BasicStringPiece v,size_type pos=npos) const
```

AST · строки 424–439

```
426 Если (is_constant_evaluated())
427   Если (empty())
428     Возвращает npos
429   Цикл — for (size_type p = std::min(pos, size() - 1);; --p)
430     Если (v.find(data()[p]) == npos)
431       Возвращает p
432     Если (!p)
433       Выходит из ближайшего цикла или switch — break;
435   Возвращает npos
438 Возвращает internal::find_last_not_of(*this, v, pos)
```

<a id="sym-1994727"></a>

## base::BasicStringPiece::find_last_not_of

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 440 · function

```
size_type base::BasicStringPiece::find_last_not_of(CharT c,size_type pos=npos) const
```

AST · строки 440–452

```
442 Если (empty())
443   Возвращает npos
445 Цикл — for (size_t i = std::min(pos, size() - 1);; --i)
446   Если (data()[i] != c)
447     Возвращает i
448   Если (i == 0)
449     Выходит из ближайшего цикла или switch — break;
451 Возвращает npos
```

<a id="sym-1994728"></a>

## base::BasicStringPiece::find_last_not_of

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 453 · function

```
size_type base::BasicStringPiece::find_last_not_of(const CharT * s,size_type pos,size_type count) const
```

AST · строки 453–457

```
456 Возвращает find_last_not_of(BasicStringPiece(s, count), pos)
```

<a id="sym-1994729"></a>

## base::BasicStringPiece::find_last_not_of

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 458 · function

```
size_type base::BasicStringPiece::find_last_not_of(const CharT * s,size_type pos=npos) const
```

AST · строки 458–461

```
460 Возвращает find_last_not_of(BasicStringPiece(s), pos)
```

<a id="sym-1994730"></a>

## base::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 482 · function

```
bool base::operator ==(BasicStringPiece<CharT,Traits> lhs,BasicStringPiece<CharT,Traits> rhs)
```

AST · строки 482–485

```
484 Возвращает lhs.size() == rhs.size() && lhs.compare(rhs) == 0
```

<a id="sym-1994731"></a>

## base::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 493 · function

```
bool base::operator ==(BasicStringPiece<CharT,Traits> lhs,std::common_type_t<BasicStringPiece<CharT,Traits>> rhs)
```

AST · строки 493–497

```
496 Возвращает lhs.size() == rhs.size() && lhs.compare(rhs) == 0
```

<a id="sym-1994732"></a>

## base::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 499 · function

```
bool base::operator ==(std::common_type_t<BasicStringPiece<CharT,Traits>> lhs,BasicStringPiece<CharT,Traits> rhs)
```

AST · строки 499–503

```
502 Возвращает lhs.size() == rhs.size() && lhs.compare(rhs) == 0
```

<a id="sym-1994733"></a>

## base::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 506 · function

```
bool base::operator !=(BasicStringPiece<CharT,Traits> lhs,BasicStringPiece<CharT,Traits> rhs)
```

AST · строки 506–509

```
508 Возвращает !(lhs == rhs)
```

<a id="sym-1994734"></a>

## base::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 511 · function

```
bool base::operator !=(BasicStringPiece<CharT,Traits> lhs,std::common_type_t<BasicStringPiece<CharT,Traits>> rhs)
```

AST · строки 511–515

```
514 Возвращает !(lhs == rhs)
```

<a id="sym-1994735"></a>

## base::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 517 · function

```
bool base::operator !=(std::common_type_t<BasicStringPiece<CharT,Traits>> lhs,BasicStringPiece<CharT,Traits> rhs)
```

AST · строки 517–521

```
520 Возвращает !(lhs == rhs)
```

<a id="sym-1994736"></a>

## base::operator <

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 524 · function

```
bool base::operator <(BasicStringPiece<CharT,Traits> lhs,BasicStringPiece<CharT,Traits> rhs)
```

AST · строки 524–527

```
526 Возвращает lhs.compare(rhs) < 0
```

<a id="sym-1994737"></a>

## base::operator <

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 529 · function

```
bool base::operator <(BasicStringPiece<CharT,Traits> lhs,std::common_type_t<BasicStringPiece<CharT,Traits>> rhs)
```

AST · строки 529–533

```
532 Возвращает lhs.compare(rhs) < 0
```

<a id="sym-1994738"></a>

## base::operator <

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 536 · function

```
bool base::operator <(std::common_type_t<BasicStringPiece<CharT,Traits>> lhs,BasicStringPiece<CharT,Traits> rhs)
```

AST · строки 536–540

```
539 Возвращает lhs.compare(rhs) < 0
```

<a id="sym-1994739"></a>

## base::operator >

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 543 · function

```
bool base::operator >(BasicStringPiece<CharT,Traits> lhs,BasicStringPiece<CharT,Traits> rhs)
```

Результат определяет оператор < для левого операнда rhs и правого операнда lhs.

AST · строки 543–546

```
545 Возвращает rhs < lhs
```

<a id="sym-1994740"></a>

## base::operator >

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 548 · function

```
bool base::operator >(BasicStringPiece<CharT,Traits> lhs,std::common_type_t<BasicStringPiece<CharT,Traits>> rhs)
```

Результат определяет оператор < для левого операнда rhs и правого операнда lhs.

AST · строки 548–552

```
551 Возвращает rhs < lhs
```

<a id="sym-1994741"></a>

## base::operator >

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 554 · function

```
bool base::operator >(std::common_type_t<BasicStringPiece<CharT,Traits>> lhs,BasicStringPiece<CharT,Traits> rhs)
```

Результат определяет оператор < для левого операнда rhs и правого операнда lhs.

AST · строки 554–558

```
557 Возвращает rhs < lhs
```

<a id="sym-1994742"></a>

## base::operator <=

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 561 · function

```
bool base::operator <=(BasicStringPiece<CharT,Traits> lhs,BasicStringPiece<CharT,Traits> rhs)
```

AST · строки 561–564

```
563 Возвращает !(rhs < lhs)
```

<a id="sym-1994743"></a>

## base::operator <=

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 566 · function

```
bool base::operator <=(BasicStringPiece<CharT,Traits> lhs,std::common_type_t<BasicStringPiece<CharT,Traits>> rhs)
```

AST · строки 566–570

```
569 Возвращает !(rhs < lhs)
```

<a id="sym-1994744"></a>

## base::operator <=

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 572 · function

```
bool base::operator <=(std::common_type_t<BasicStringPiece<CharT,Traits>> lhs,BasicStringPiece<CharT,Traits> rhs)
```

AST · строки 572–576

```
575 Возвращает !(rhs < lhs)
```

<a id="sym-1994745"></a>

## base::operator >=

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 579 · function

```
bool base::operator >=(BasicStringPiece<CharT,Traits> lhs,BasicStringPiece<CharT,Traits> rhs)
```

AST · строки 579–582

```
581 Возвращает !(lhs < rhs)
```

<a id="sym-1994746"></a>

## base::operator >=

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 584 · function

```
bool base::operator >=(BasicStringPiece<CharT,Traits> lhs,std::common_type_t<BasicStringPiece<CharT,Traits>> rhs)
```

AST · строки 584–588

```
587 Возвращает !(lhs < rhs)
```

<a id="sym-1994747"></a>

## base::operator >=

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 590 · function

```
bool base::operator >=(std::common_type_t<BasicStringPiece<CharT,Traits>> lhs,BasicStringPiece<CharT,Traits> rhs)
```

AST · строки 590–594

```
593 Возвращает !(lhs < rhs)
```

<a id="sym-1994748"></a>

## base::operator <<

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 596 · prototype

```
BASE_EXPORT std::ostream & base::operator <<(std::ostream & o,StringPiece piece)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994749"></a>

## base::operator <<

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 599 · prototype

```
BASE_EXPORT std::ostream & base::operator <<(std::ostream & o,StringPiece16 piece)
```

Комментарий исходника

```
Not in the STL: convenience functions to output non-UTF-8 strings to an
8-bit-width stream.
```

<a id="sym-1994750"></a>

## base::operator <<

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 600 · prototype

```
BASE_EXPORT std::ostream & base::operator <<(std::ostream & o,WStringPiece piece)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994751"></a>

## base::StringPieceHashImpl::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece.h, строка 611 · function

```
size_t base::StringPieceHashImpl::operator ()(StringPieceType sp) const
```

AST · строки 611–616

```
612 Объявляет — size_t result = 0;
613 Перебор — for (auto c : sp)
614   Записывает в result значение (result * 131) + static_cast<size_t>(c)
615 Возвращает result
```

<a id="sym-1994752"></a>

## base::StringPieceToRustStrUTF8

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece_rust.h, строка 19 · function

```
rust::Str base::StringPieceToRustStrUTF8(StringPiece string_piece)
```

AST · строки 19–21

```
20 Возвращает rust::Str(string_piece.data(), string_piece.size())
```

<a id="sym-1994753"></a>

## base::StringPieceToRustSlice

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece_rust.h, строка 24 · function

```
rust::Slice<const uint8_t> base::StringPieceToRustSlice(StringPiece string_piece)
```

AST · строки 24–29

```
26 Возвращает rust::Slice<const uint8_t>( reinterpret_cast<const uint8_t*>(string_piece.data()), string_piece.length() * sizeof(StringPiece::value_type))
```

<a id="sym-1994754"></a>

## base::RustStrToStringPiece

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_piece_rust.h, строка 32 · function

```
StringPiece base::RustStrToStringPiece(rust::Str str)
```

AST · строки 32–34

```
33 Возвращает StringPiece(str.data(), str.size())
```

<a id="sym-1994755"></a>

## base::SplitString

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_split.h, строка 48 · prototype

```
BASE_EXPORT std::vector<std::string> base::SplitString(StringPiece input,StringPiece separators,WhitespaceHandling whitespace,SplitResult result_type)
```

Комментарий исходника

```
Split the given string on ANY of the given separators, returning copies of
the result.

Note this is inverse of JoinString() defined in string_util.h.

To split on either commas or semicolons, keeping all whitespace:

std::vector<std::string> tokens = base::SplitString(
input, ",;", base::KEEP_WHITESPACE, base::SPLIT_WANT_ALL);
```

<a id="sym-1994756"></a>

## base::SplitString

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_split.h, строка 53 · prototype

```
BASE_EXPORT std::vector<std::u16string> base::SplitString(StringPiece16 input,StringPiece16 separators,WhitespaceHandling whitespace,SplitResult result_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994757"></a>

## base::SplitStringPiece

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_split.h, строка 73 · prototype

```
BASE_EXPORT std::vector<StringPiece> base::SplitStringPiece(StringPiece input,StringPiece separators,WhitespaceHandling whitespace,SplitResult result_type)
```

Комментарий исходника

```
Like SplitString above except it returns a vector of StringPieces which
reference the original buffer without copying. Although you have to be
careful to keep the original string unmodified, this provides an efficient
way to iterate through tokens in a string.

Note this is inverse of JoinString() defined in string_util.h.

To iterate through all whitespace-separated tokens in an input string:

for (const auto& cur :
base::SplitStringPiece(input, base::kWhitespaceASCII,
base::KEEP_WHITESPACE,
base::SPLIT_WANT_NONEMPTY)) {
...
```

<a id="sym-1994758"></a>

## base::SplitStringPiece

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_split.h, строка 78 · prototype

```
BASE_EXPORT std::vector<StringPiece16> base::SplitStringPiece(StringPiece16 input,StringPiece16 separators,WhitespaceHandling whitespace,SplitResult result_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994759"></a>

## base::SplitStringIntoKeyValuePairs

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_split.h, строка 90 · prototype

```
BASE_EXPORT bool base::SplitStringIntoKeyValuePairs(StringPiece input,char key_value_delimiter,char key_value_pair_delimiter,StringPairs * key_value_pairs)
```

Комментарий исходника

```
Splits |line| into key value pairs according to the given delimiters and
removes whitespace leading each key and trailing each value. Returns true
only if each pair has a non-empty key and value. |key_value_pairs| will
include ("","") pairs for entries without |key_value_delimiter|.
```

<a id="sym-1994760"></a>

## base::SplitStringIntoKeyValuePairsUsingSubstr

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_split.h, строка 97 · prototype

```
BASE_EXPORT bool base::SplitStringIntoKeyValuePairsUsingSubstr(StringPiece input,char key_value_delimiter,StringPiece key_value_pair_delimiter,StringPairs * key_value_pairs)
```

Комментарий исходника

```
Similar to SplitStringIntoKeyValuePairs, but use a substring
|key_value_pair_delimiter| instead of a single char.
```

<a id="sym-1994761"></a>

## base::SplitStringUsingSubstr

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_split.h, строка 105 · prototype

```
BASE_EXPORT std::vector<std::u16string> base::SplitStringUsingSubstr(StringPiece16 input,StringPiece16 delimiter,WhitespaceHandling whitespace,SplitResult result_type)
```

Комментарий исходника

```
Similar to SplitString, but use a substring delimiter instead of a list of
characters that are all possible delimiters.
```

<a id="sym-1994762"></a>

## base::SplitStringUsingSubstr

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_split.h, строка 110 · prototype

```
BASE_EXPORT std::vector<std::string> base::SplitStringUsingSubstr(StringPiece input,StringPiece delimiter,WhitespaceHandling whitespace,SplitResult result_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994763"></a>

## base::SplitStringPieceUsingSubstr

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_split.h, строка 129 · prototype

```
BASE_EXPORT std::vector<StringPiece16> base::SplitStringPieceUsingSubstr(StringPiece16 input,StringPiece16 delimiter,WhitespaceHandling whitespace,SplitResult result_type)
```

Комментарий исходника

```
Like SplitStringUsingSubstr above except it returns a vector of StringPieces
which reference the original buffer without copying. Although you have to be
careful to keep the original string unmodified, this provides an efficient
way to iterate through tokens in a string.

To iterate through all newline-separated tokens in an input string:

for (const auto& cur :
base::SplitStringUsingSubstr(input, "\r\n",
base::KEEP_WHITESPACE,
base::SPLIT_WANT_NONEMPTY)) {
...
```

<a id="sym-1994764"></a>

## base::SplitStringPieceUsingSubstr

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_split.h, строка 133 · prototype

```
BASE_EXPORT std::vector<StringPiece> base::SplitStringPieceUsingSubstr(StringPiece input,StringPiece delimiter,WhitespaceHandling whitespace,SplitResult result_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994765"></a>

## base::internal::WhitespaceForType

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_split_internal.h, строка 19 · prototype

```
BasicStringPiece<CharT> base::internal::WhitespaceForType()
```

Комментарий исходника

```
Returns either the ASCII or UTF-16 whitespace.
```

<a id="sym-1994766"></a>

## base::internal::WhitespaceForType

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_split_internal.h, строка 22 · function

```
StringPiece16 base::internal::WhitespaceForType()
```

AST · строки 22–24

```
23 Возвращает kWhitespaceUTF16
```

<a id="sym-1994767"></a>

## base::internal::WhitespaceForType

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_split_internal.h, строка 26 · function

```
StringPiece base::internal::WhitespaceForType()
```

AST · строки 26–28

```
27 Возвращает kWhitespaceASCII
```

<a id="sym-1994768"></a>

## base::internal::SplitStringT

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_split_internal.h, строка 35 · function

```
std::vector<OutputStringType> base::internal::SplitStringT(T str,T delimiter,WhitespaceHandling whitespace,SplitResult result_type)
```

AST · строки 35–63

```
39 Объявляет — std::vector<OutputStringType> result;
40 Если (str.empty())
41   Возвращает result
43 Объявляет — size_t start = 0;
44 Цикл с условием — while (start != std::basic_string<CharT>::npos)
45   Объявляет — size_t end = str.find_first_of(delimiter, start);
47   Объявляет — BasicStringPiece<CharT> piece;
48   Если (end == std::basic_string<CharT>::npos)
49     Записывает в piece значение str.substr(start)
50     Записывает в start значение std::basic_string<CharT>::npos
51   Иначе
52     Записывает в piece значение str.substr(start, end - start)
53     Записывает в start значение end + 1
56   Если (whitespace == TRIM_WHITESPACE)
57     Записывает в piece значение TrimString(piece, WhitespaceForType<CharT>(), TRIM_ALL)
59   Если (result_type == SPLIT_WANT_ALL || !piece.empty())
60     Вызывает result.emplace_back(piece)
62 Возвращает result
```

<a id="sym-1994769"></a>

## base::internal::SplitStringUsingSubstrT

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_split_internal.h, строка 68 · function

```
std::vector<OutputStringType> base::internal::SplitStringUsingSubstrT(T input,T delimiter,WhitespaceHandling whitespace,SplitResult result_type)
```

AST · строки 68–97

```
73 Операция — using Piece = BasicStringPiece<CharT>;
74 Операция — using size_type = typename Piece::size_type;
76 Объявляет — std::vector<OutputStringType> result;
77 Если (delimiter.size() == 0)
78   Вызывает result.emplace_back(input)
79   Возвращает result
82 Цикл — for (size_type begin_index = 0, end_index = 0; end_index != Piece::npos; begin_index = end_index + delimiter.size())
84   Записывает в end_index значение input.find(delimiter, begin_index)
85   Объявляет — Piece term = end_index == Piece::npos ? input.substr(begin_index) : input.substr(begin_index, end_index - begin_index);
89   Если (whitespace == TRIM_WHITESPACE)
90     Записывает в term значение TrimString(term, WhitespaceForType<CharT>(), TRIM_ALL)
92   Если (result_type == SPLIT_WANT_ALL || !term.empty())
93     Вызывает result.emplace_back(term)
96 Возвращает result
```

<a id="sym-1994770"></a>

## base::SplitString

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_split_win.h, строка 19 · prototype

```
BASE_EXPORT std::vector<std::wstring> base::SplitString(WStringPiece input,WStringPiece separators,WhitespaceHandling whitespace,SplitResult result_type)
```

Комментарий исходника

```
The following section contains overloads of the cross-platform APIs for
std::wstring and base::WStringPiece.
```

<a id="sym-1994771"></a>

## base::SplitStringPiece

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_split_win.h, строка 25 · prototype

```
BASE_EXPORT std::vector<WStringPiece> base::SplitStringPiece(WStringPiece input,WStringPiece separators,WhitespaceHandling whitespace,SplitResult result_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994772"></a>

## base::SplitStringUsingSubstr

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_split_win.h, строка 31 · prototype

```
BASE_EXPORT std::vector<std::wstring> base::SplitStringUsingSubstr(WStringPiece input,WStringPiece delimiter,WhitespaceHandling whitespace,SplitResult result_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994773"></a>

## base::SplitStringPieceUsingSubstr

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_split_win.h, строка 37 · prototype

```
BASE_EXPORT std::vector<WStringPiece> base::SplitStringPieceUsingSubstr(WStringPiece input,WStringPiece delimiter,WhitespaceHandling whitespace,SplitResult result_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994774"></a>

## base::StringTokenizerT::StringTokenizerT

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_tokenizer.h, строка 139 · function

```
base::StringTokenizerT::StringTokenizerT(const str & string,const str & delims,WhitespacePolicy whitespace_policy=WhitespacePolicy::kIncludeInTokens)
```

AST · строки 139–144

```
143 Вызывает Init(string.begin(), string.end(), delims, whitespace_policy)
```

<a id="sym-1994775"></a>

## base::StringTokenizerT::StringTokenizerT

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_tokenizer.h, строка 148 · prototype

```
base::StringTokenizerT::StringTokenizerT(str &&,const str & delims)
```

Явное объявление · строки 148–148

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1994776"></a>

## base::StringTokenizerT::StringTokenizerT

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_tokenizer.h, строка 150 · function

```
base::StringTokenizerT::StringTokenizerT(const_iterator string_begin,const_iterator string_end,const str & delims,WhitespacePolicy whitespace_policy=WhitespacePolicy::kIncludeInTokens)
```

Передаёт управление Init с аргументами string_begin, string_end, delims, whitespace_policy. Сам вызов записан как отдельная инструкция.

AST · строки 150–156

```
155 Вызывает Init(string_begin, string_end, delims, whitespace_policy)
```

<a id="sym-1994777"></a>

## base::StringTokenizerT::set_options

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_tokenizer.h, строка 159 · function

```
void base::StringTokenizerT::set_options(int options)
```

Выполняет присваивание options_ из options. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 159–159

```
159 Записывает в options_ значение options
```

<a id="sym-1994778"></a>

## base::StringTokenizerT::set_quote_chars

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_tokenizer.h, строка 166 · function

```
void base::StringTokenizerT::set_quote_chars(const str & quotes)
```

Выполняет присваивание quotes_ из quotes. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 166–166

```
166 Записывает в quotes_ значение quotes
```

<a id="sym-1994779"></a>

## base::StringTokenizerT::GetNext

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_tokenizer.h, строка 171 · function

```
bool base::StringTokenizerT::GetNext()
```

AST · строки 171–176

```
172 Если (quotes_.empty() && options_ == 0)
173   Возвращает QuickGetNext()
174 Иначе
175   Возвращает FullGetNext()
```

<a id="sym-1994780"></a>

## base::StringTokenizerT::Reset

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_tokenizer.h, строка 179 · function

```
void base::StringTokenizerT::Reset()
```

Выполняет присваивание token_end_ из start_pos_. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 179–181

```
180 Записывает в token_end_ значение start_pos_
```

<a id="sym-1994781"></a>

## base::StringTokenizerT::token_is_delim

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_tokenizer.h, строка 187 · function

```
bool base::StringTokenizerT::token_is_delim() const
```

AST · строки 187–187

```
187 Возвращает token_is_delim_
```

<a id="sym-1994782"></a>

## base::StringTokenizerT::token_begin

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_tokenizer.h, строка 191 · function

```
const_iterator base::StringTokenizerT::token_begin() const
```

AST · строки 191–191

```
191 Возвращает token_begin_
```

<a id="sym-1994783"></a>

## base::StringTokenizerT::token_end

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_tokenizer.h, строка 192 · function

```
const_iterator base::StringTokenizerT::token_end() const
```

AST · строки 192–192

```
192 Возвращает token_end_
```

<a id="sym-1994784"></a>

## base::StringTokenizerT::token

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_tokenizer.h, строка 193 · function

```
str base::StringTokenizerT::token() const
```

Возвращает результат str с аргументами token_begin_, token_end_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–193

```
193 Возвращает str(token_begin_, token_end_)
```

<a id="sym-1994785"></a>

## base::StringTokenizerT::token_piece

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_tokenizer.h, строка 194 · function

```
BasicStringPiece<char_type> base::StringTokenizerT::token_piece() const
```

AST · строки 194–196

```
195 Возвращает MakeBasicStringPiece<char_type>(token_begin_, token_end_)
```

<a id="sym-1994786"></a>

## base::StringTokenizerT::Init

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_tokenizer.h, строка 199 · function

```
void base::StringTokenizerT::Init(const_iterator string_begin,const_iterator string_end,const str & delims,WhitespacePolicy whitespace_policy)
```

AST · строки 199–211

```
203 Записывает в start_pos_ значение string_begin
204 Записывает в token_begin_ значение string_begin
205 Записывает в token_end_ значение string_begin
206 Записывает в end_ значение string_end
207 Записывает в delims_ значение delims
208 Записывает в options_ значение 0
209 Записывает в token_is_delim_ значение true
210 Записывает в whitespace_policy_ значение whitespace_policy
```

<a id="sym-1994787"></a>

## base::StringTokenizerT::ShouldSkip

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_tokenizer.h, строка 213 · function

```
bool base::StringTokenizerT::ShouldSkip(char_type c) const
```

AST · строки 213–216

```
214 Возвращает whitespace_policy_ == WhitespacePolicy::kSkipOver && IsAsciiWhitespace(c)
```

<a id="sym-1994788"></a>

## base::StringTokenizerT::SkipWhitespace

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_tokenizer.h, строка 220 · function

```
void base::StringTokenizerT::SkipWhitespace()
```

AST · строки 220–223

```
221 Цикл с условием — while (token_end_ != end_ && ShouldSkip(*token_end_))
222   Операция — ++token_end_
```

<a id="sym-1994789"></a>

## base::StringTokenizerT::QuickGetNext

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_tokenizer.h, строка 228 · function

```
bool base::StringTokenizerT::QuickGetNext()
```

AST · строки 228–248

```
229 Записывает в token_is_delim_ значение false
230 Цикл — for (;;)
231   Записывает в token_begin_ значение token_end_
232   Если (token_end_ == end_)
233     Записывает в token_is_delim_ значение true
234     Возвращает false
236   Операция — ++token_end_
237   Если (delims_.find(*token_begin_) == str::npos && !ShouldSkip(*token_begin_))
239     Выходит из ближайшего цикла или switch — break;
243 Цикл с условием — while (token_end_ != end_ && delims_.find(*token_end_) == str::npos && !ShouldSkip(*token_end_))
245   Операция — ++token_end_
247 Возвращает true
```

<a id="sym-1994790"></a>

## base::StringTokenizerT::FullGetNext

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_tokenizer.h, строка 251 · function

```
bool base::StringTokenizerT::FullGetNext()
```

AST · строки 251–309

```
252 Объявляет — AdvanceState state;
254 Вызывает SkipWhitespace()
255 Цикл — for (;;)
256   Если (token_is_delim_)
268     Записывает в token_is_delim_ значение false
269     Записывает в token_begin_ значение token_end_
272     Цикл с условием — while (token_end_ != end_ && AdvanceOne(&state, *token_end_))
273       Операция — ++token_end_
277     Если (token_begin_ != token_end_ || (options_ & RETURN_EMPTY_TOKENS))
278       Возвращает true
281   Вызывает DCHECK(!token_is_delim_)
296   Записывает в token_is_delim_ значение true
297   Записывает в token_begin_ значение token_end_
299   Если (token_end_ == end_)
300     Возвращает false
303   Операция — ++token_end_
304   Если (options_ & RETURN_DELIMS)
305     Возвращает true
308 Возвращает false
```

<a id="sym-1994791"></a>

## base::StringTokenizerT::IsDelim

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_tokenizer.h, строка 311 · function

```
bool base::StringTokenizerT::IsDelim(char_type c) const
```

AST · строки 311–311

```
311 Возвращает delims_.find(c) != str::npos
```

<a id="sym-1994792"></a>

## base::StringTokenizerT::IsQuote

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_tokenizer.h, строка 313 · function

```
bool base::StringTokenizerT::IsQuote(char_type c) const
```

AST · строки 313–313

```
313 Возвращает quotes_.find(c) != str::npos
```

<a id="sym-1994793"></a>

## base::StringTokenizerT::AdvanceState::AdvanceState

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_tokenizer.h, строка 319 · function

```
base::StringTokenizerT::AdvanceState::AdvanceState()
```

AST · строки 319–319

```
319 Инициализирует — : in_quote(false), in_escape(false), quote_char('\0')
319 Пустое тело функции.
```

<a id="sym-1994794"></a>

## base::StringTokenizerT::AdvanceOne

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_tokenizer.h, строка 324 · function

```
bool base::StringTokenizerT::AdvanceOne(AdvanceState * state,char_type c)
```

AST · строки 324–339

```
325 Если (state->in_quote)
326   Если (state->in_escape)
327     Записывает в state->in_escape значение false
328   Иначе
328     Если (c == '\\')
329       Записывает в state->in_escape значение true
330     Иначе
330       Если (c == state->quote_char)
331         Записывает в state->in_quote значение false
333 Иначе
334   Если (IsDelim(c) || ShouldSkip(c))
335     Возвращает false
336   Записывает в state->in_quote значение IsQuote(state->quote_char = c)
338 Возвращает true
```

<a id="sym-1994795"></a>

## base::vsnprintf

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 40 · prototype

```
int base::vsnprintf(char * buffer,size_t size,const char * format,va_list arguments)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1995.md#sym-1994904) · [вариант 2](symbols-1995.md#sym-1994907)

Комментарий исходника

```
Wrapper for vsnprintf that always null-terminates and always returns the
number of characters that would be in an untruncated formatted
string, even when truncation occurs.
```

<a id="sym-1994796"></a>

## base::snprintf

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 47 · prototype

```
int base::snprintf(char * buffer,size_t size,const char * format,...)
```

[Разбор связанной реализации](symbols-1995.md#sym-1994797)

Комментарий исходника

```
We separate the declaration from the implementation of this inline
function just so the PRINTF_FORMAT works.
```

<a id="sym-1994797"></a>

## base::snprintf

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 49 · function

```
int base::snprintf(char * buffer,size_t size,const char * format,...)
```

AST · строки 49–55

```
50 Объявляет — va_list arguments;
51 Вызывает va_start(arguments, format)
52 Объявляет — int result = vsnprintf(buffer, size, format, arguments);
53 Вызывает va_end(arguments)
54 Возвращает result
```

<a id="sym-1994798"></a>

## base::strlcpy

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 63 · prototype

```
BASE_EXPORT size_t base::strlcpy(char * dst,const char * src,size_t dst_size)
```

Комментарий исходника

```
BSD-style safe and consistent string copy functions.
Copies |src| to |dst|, where |dst_size| is the total allocated size of |dst|.
Copies at most |dst_size|-1 characters, and always NULL terminates |dst|, as
long as |dst_size| is not 0.  Returns the length of |src| in characters.
If the return value is >= dst_size, then the output was truncated.
NOTE: All sizes are in number of characters, NOT in bytes.
```

<a id="sym-1994799"></a>

## base::wcslcpy

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 64 · prototype

```
BASE_EXPORT size_t base::wcslcpy(wchar_t * dst,const wchar_t * src,size_t dst_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994800"></a>

## base::IsWprintfFormatPortable

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 87 · prototype

```
BASE_EXPORT bool base::IsWprintfFormatPortable(const wchar_t * format)
```

Комментарий исходника

```
Scan a wprintf format string to determine whether it's portable across a
variety of systems.  This function only checks that the conversion
specifiers used by the format string are supported and have the same meaning
on a variety of systems.  It doesn't check for other errors that might occur
within a format string.

Nonportable conversion specifiers for wprintf are:
- 's' and 'c' without an 'l' length modifier.  %s and %c operate on char
data on all systems except Windows, which treat them as wchar_t data.
Use %ls and %lc for wchar_t data instead.
- 'S' and 'C', which operate on wchar_t data on all systems except Windows,
which treat them as char data.  Use %ls and %lc for wchar_t data
instead.
- 'F', which is not identified by Windows wprintf documentation.
- 'D', 'O', and 'U', which are deprecated and not available on all systems.
Use %ld, %lo, and %lu instead.

Note that there is no portable conversion specifier for char data when
working with wprintf.

This function is intended to be called from base::vswprintf.
```

<a id="sym-1994801"></a>

## base::MakeBasicStringPiece

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 92 · function

```
BasicStringPiece<CharT> base::MakeBasicStringPiece(Iter begin,Iter end)
```

AST · строки 92–95

```
93 Вызывает DCHECK_GE(end - begin, 0)
94 Возвращает {base::to_address(begin), static_cast<size_t>(end - begin)}
```

<a id="sym-1994802"></a>

## base::MakeStringPiece

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 100 · function

```
StringPiece base::MakeStringPiece(Iter begin,Iter end)
```

AST · строки 100–102

```
101 Возвращает MakeBasicStringPiece<char>(begin, end)
```

<a id="sym-1994803"></a>

## base::MakeStringPiece16

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 105 · function

```
StringPiece16 base::MakeStringPiece16(Iter begin,Iter end)
```

AST · строки 105–107

```
106 Возвращает MakeBasicStringPiece<char16_t>(begin, end)
```

<a id="sym-1994804"></a>

## base::MakeWStringPiece

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 110 · function

```
WStringPiece base::MakeWStringPiece(Iter begin,Iter end)
```

AST · строки 110–112

```
111 Возвращает MakeBasicStringPiece<wchar_t>(begin, end)
```

<a id="sym-1994805"></a>

## base::StreamableToString

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 116 · function

```
std::string base::StreamableToString(const Streamable &...values)
```

AST · строки 116–120

```
117 Объявляет — std::ostringstream ss;
118 Операция — (ss << ... << values)
119 Возвращает ss.str()
```

<a id="sym-1994806"></a>

## base::ToLowerASCII

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 126 · function

```
CharT base::ToLowerASCII(CharT c)
```

Возвращает результат internal::ToLowerASCII с аргументами c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–128

```
127 Возвращает internal::ToLowerASCII(c)
```

<a id="sym-1994807"></a>

## base::ToLowerASCII

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 139 · prototype

```
BASE_EXPORT std::string base::ToLowerASCII(StringPiece str)
```

Комментарий исходника

```
Converts the given string to it's ASCII-lowercase equivalent.
```

<a id="sym-1994808"></a>

## base::ToLowerASCII

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 140 · prototype

```
BASE_EXPORT std::u16string base::ToLowerASCII(StringPiece16 str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994809"></a>

## base::ToUpperASCII

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 143 · prototype

```
BASE_EXPORT std::string base::ToUpperASCII(StringPiece str)
```

Комментарий исходника

```
Converts the given string to it's ASCII-uppercase equivalent.
```

<a id="sym-1994810"></a>

## base::ToUpperASCII

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 144 · prototype

```
BASE_EXPORT std::u16string base::ToUpperASCII(StringPiece16 str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994811"></a>

## base::CaseInsensitiveCompareASCII::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 156 · function

```
bool base::CaseInsensitiveCompareASCII::operator ()(Char x,Char y) const
```

AST · строки 156–158

```
157 Возвращает ToLowerASCII(x) == ToLowerASCII(y)
```

<a id="sym-1994812"></a>

## base::CompareCaseInsensitiveASCII

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 168 · function

```
BASE_EXPORT int base::CompareCaseInsensitiveASCII(StringPiece a,StringPiece b)
```

Возвращает результат internal::CompareCaseInsensitiveASCIIT с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–171

```
170 Возвращает internal::CompareCaseInsensitiveASCIIT(a, b)
```

<a id="sym-1994813"></a>

## base::CompareCaseInsensitiveASCII

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 172 · function

```
BASE_EXPORT int base::CompareCaseInsensitiveASCII(StringPiece16 a,StringPiece16 b)
```

Возвращает результат internal::CompareCaseInsensitiveASCIIT с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–175

```
174 Возвращает internal::CompareCaseInsensitiveASCIIT(a, b)
```

<a id="sym-1994814"></a>

## base::EqualsCaseInsensitiveASCII

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 180 · function

```
bool base::EqualsCaseInsensitiveASCII(StringPiece a,StringPiece b)
```

Возвращает результат internal::EqualsCaseInsensitiveASCIIT с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–182

```
181 Возвращает internal::EqualsCaseInsensitiveASCIIT(a, b)
```

<a id="sym-1994815"></a>

## base::EqualsCaseInsensitiveASCII

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 183 · function

```
bool base::EqualsCaseInsensitiveASCII(StringPiece16 a,StringPiece16 b)
```

Возвращает результат internal::EqualsCaseInsensitiveASCIIT с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–185

```
184 Возвращает internal::EqualsCaseInsensitiveASCIIT(a, b)
```

<a id="sym-1994816"></a>

## base::EqualsCaseInsensitiveASCII

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 186 · function

```
bool base::EqualsCaseInsensitiveASCII(StringPiece16 a,StringPiece b)
```

Возвращает результат internal::EqualsCaseInsensitiveASCIIT с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–188

```
187 Возвращает internal::EqualsCaseInsensitiveASCIIT(a, b)
```

<a id="sym-1994817"></a>

## base::EqualsCaseInsensitiveASCII

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 189 · function

```
bool base::EqualsCaseInsensitiveASCII(StringPiece a,StringPiece16 b)
```

Возвращает результат internal::EqualsCaseInsensitiveASCIIT с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–191

```
190 Возвращает internal::EqualsCaseInsensitiveASCIIT(a, b)
```

<a id="sym-1994818"></a>

## base::EmptyString

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 206 · prototype

```
BASE_EXPORT const std::string & base::EmptyString()
```

Комментарий исходника

```
These threadsafe functions return references to globally unique empty
strings.

It is likely faster to construct a new empty string object (just a few
instructions to set the length to 0) than to get the empty string instance
returned by these functions (which requires threadsafe static access).

Therefore, DO NOT USE THESE AS A GENERAL-PURPOSE SUBSTITUTE FOR DEFAULT
CONSTRUCTORS. There is only one case where you should use these: functions
which need to return a string by reference (e.g. as a class member
accessor), and don't have an empty string to use (e.g. in an error case).
These should not be used as initializers, function arguments, or return
values for functions which return by value or outparam.
```

<a id="sym-1994819"></a>

## base::EmptyString16

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 207 · prototype

```
BASE_EXPORT const std::u16string & base::EmptyString16()
```

Реализация для этой записи пока не установлена.

<a id="sym-1994820"></a>

## base::RemoveChars

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 225 · prototype

```
BASE_EXPORT bool base::RemoveChars(StringPiece16 input,StringPiece16 remove_chars,std::u16string * output)
```

Комментарий исходника

```
Removes characters in |remove_chars| from anywhere in |input|.  Returns true
if any characters were removed.  |remove_chars| must be null-terminated.
NOTE: Safe to use the same variable for both |input| and |output|.
```

<a id="sym-1994821"></a>

## base::RemoveChars

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 228 · prototype

```
BASE_EXPORT bool base::RemoveChars(StringPiece input,StringPiece remove_chars,std::string * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994822"></a>

## base::ReplaceChars

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 237 · prototype

```
BASE_EXPORT bool base::ReplaceChars(StringPiece16 input,StringPiece16 replace_chars,StringPiece16 replace_with,std::u16string * output)
```

Комментарий исходника

```
Replaces characters in |replace_chars| from anywhere in |input| with
|replace_with|.  Each character in |replace_chars| will be replaced with
the |replace_with| string.  Returns true if any characters were replaced.
|replace_chars| must be null-terminated.
NOTE: Safe to use the same variable for both |input| and |output|.
```

<a id="sym-1994823"></a>

## base::ReplaceChars

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 241 · prototype

```
BASE_EXPORT bool base::ReplaceChars(StringPiece input,StringPiece replace_chars,StringPiece replace_with,std::string * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994824"></a>

## base::TrimString

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 259 · prototype

```
BASE_EXPORT bool base::TrimString(StringPiece16 input,StringPiece16 trim_chars,std::u16string * output)
```

Комментарий исходника

```
Removes characters in |trim_chars| from the beginning and end of |input|.
The 8-bit version only works on 8-bit characters, not UTF-8. Returns true if
any characters were removed.

It is safe to use the same variable for both |input| and |output| (this is
the normal usage to trim in-place).
```

<a id="sym-1994825"></a>

## base::TrimString

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 262 · prototype

```
BASE_EXPORT bool base::TrimString(StringPiece input,StringPiece trim_chars,std::string * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994826"></a>

## base::TrimString

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 268 · prototype

```
BASE_EXPORT StringPiece16 base::TrimString(StringPiece16 input,StringPiece16 trim_chars,TrimPositions positions)
```

Комментарий исходника

```
StringPiece versions of the above. The returned pieces refer to the original
buffer.
```

<a id="sym-1994827"></a>

## base::TrimString

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 271 · prototype

```
BASE_EXPORT StringPiece base::TrimString(StringPiece input,StringPiece trim_chars,TrimPositions positions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994828"></a>

## base::TruncateUTF8ToByteSize

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 277 · prototype

```
BASE_EXPORT void base::TruncateUTF8ToByteSize(const std::string & input,const size_t byte_size,std::string * output)
```

Комментарий исходника

```
Truncates a string to the nearest UTF-8 character that will leave
the string less than or equal to the specified byte size.
```

<a id="sym-1994829"></a>

## base::TrimWhitespace

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 288 · prototype

```
BASE_EXPORT TrimPositions base::TrimWhitespace(StringPiece16 input,TrimPositions positions,std::u16string * output)
```

Комментарий исходника

```
Trims any whitespace from either end of the input string.

The StringPiece versions return a substring referencing the input buffer.
The ASCII versions look only for ASCII whitespace.

The std::string versions return where whitespace was found.
NOTE: Safe to use the same variable for both input and output.
```

<a id="sym-1994830"></a>

## base::TrimWhitespace

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 291 · prototype

```
BASE_EXPORT StringPiece16 base::TrimWhitespace(StringPiece16 input,TrimPositions positions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994831"></a>

## base::TrimWhitespaceASCII

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 293 · prototype

```
BASE_EXPORT TrimPositions base::TrimWhitespaceASCII(StringPiece input,TrimPositions positions,std::string * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994832"></a>

## base::TrimWhitespaceASCII

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 296 · prototype

```
BASE_EXPORT StringPiece base::TrimWhitespaceASCII(StringPiece input,TrimPositions positions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994833"></a>

## base::CollapseWhitespace

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 307 · prototype

```
BASE_EXPORT std::u16string base::CollapseWhitespace(StringPiece16 text,bool trim_sequences_with_line_breaks)
```

Комментарий исходника

```
Searches for CR or LF characters.  Removes all contiguous whitespace
strings that contain them.  This is useful when trying to deal with text
copied from terminals.
Returns |text|, with the following three transformations:
(1) Leading and trailing whitespace is trimmed.
(2) If |trim_sequences_with_line_breaks| is true, any other whitespace
sequences containing a CR or LF are trimmed.
(3) All other whitespace sequences are converted to single spaces.
```

<a id="sym-1994834"></a>

## base::CollapseWhitespaceASCII

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 310 · prototype

```
BASE_EXPORT std::string base::CollapseWhitespaceASCII(StringPiece text,bool trim_sequences_with_line_breaks)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994835"></a>

## base::ContainsOnlyChars

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 316 · prototype

```
BASE_EXPORT bool base::ContainsOnlyChars(StringPiece input,StringPiece characters)
```

Комментарий исходника

```
Returns true if |input| is empty or contains only characters found in
|characters|.
```

<a id="sym-1994836"></a>

## base::ContainsOnlyChars

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 317 · prototype

```
BASE_EXPORT bool base::ContainsOnlyChars(StringPiece16 input,StringPiece16 characters)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994837"></a>

## base::IsStringUTF8

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 325 · prototype

```
BASE_EXPORT bool base::IsStringUTF8(StringPiece str)
```

Комментарий исходника

```
Returns true if |str| is structurally valid UTF-8 and also doesn't
contain any non-character code point (e.g. U+10FFFE). Prohibiting
non-characters increases the likelihood of detecting non-UTF-8 in
real-world text, for callers which do not need to accept
non-characters in strings.
```

<a id="sym-1994838"></a>

## base::IsStringUTF8AllowingNoncharacters

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 329 · prototype

```
BASE_EXPORT bool base::IsStringUTF8AllowingNoncharacters(StringPiece str)
```

Комментарий исходника

```
Returns true if |str| contains valid UTF-8, allowing non-character
code points.
```

<a id="sym-1994839"></a>

## base::IsStringASCII

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 337 · prototype

```
BASE_EXPORT bool base::IsStringASCII(StringPiece str)
```

Комментарий исходника

```
Returns true if |str| contains only valid ASCII character values.
Note 1: IsStringASCII executes in time determined solely by the
length of the string, not by its contents, so it is robust against
timing attacks for all strings of equal length.
Note 2: IsStringASCII assumes the input is likely all ASCII, and
does not leave early if it is not the case.
```

<a id="sym-1994840"></a>

## base::IsStringASCII

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 338 · prototype

```
BASE_EXPORT bool base::IsStringASCII(StringPiece16 str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994841"></a>

## base::IsStringASCII

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 341 · prototype

```
BASE_EXPORT bool base::IsStringASCII(WStringPiece str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994842"></a>

## base::EqualsASCII

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 347 · prototype

```
BASE_EXPORT bool base::EqualsASCII(StringPiece16 str,StringPiece ascii)
```

Комментарий исходника

```
Performs a case-sensitive string compare of the given 16-bit string against
the given 8-bit ASCII string (typically a constant). The behavior is
undefined if the |ascii| string is not ASCII.
```

<a id="sym-1994843"></a>

## base::StartsWith

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 362 · prototype

```
BASE_EXPORT bool base::StartsWith(StringPiece str,StringPiece search_for,CompareCase case_sensitivity=CompareCase::SENSITIVE)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994844"></a>

## base::StartsWith

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 366 · prototype

```
BASE_EXPORT bool base::StartsWith(StringPiece16 str,StringPiece16 search_for,CompareCase case_sensitivity=CompareCase::SENSITIVE)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994845"></a>

## base::EndsWith

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 370 · prototype

```
BASE_EXPORT bool base::EndsWith(StringPiece str,StringPiece search_for,CompareCase case_sensitivity=CompareCase::SENSITIVE)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994846"></a>

## base::EndsWith

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 374 · prototype

```
BASE_EXPORT bool base::EndsWith(StringPiece16 str,StringPiece16 search_for,CompareCase case_sensitivity=CompareCase::SENSITIVE)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994847"></a>

## base::IsAsciiWhitespace

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 382 · function

```
bool base::IsAsciiWhitespace(Char c)
```

AST · строки 382–389

```
384 Цикл — for (const char* cur = kWhitespaceASCII; *cur; ++cur)
385   Если (*cur == c)
386     Возвращает true
388 Возвращает false
```

<a id="sym-1994848"></a>

## base::IsAsciiAlpha

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 391 · function

```
bool base::IsAsciiAlpha(Char c)
```

AST · строки 391–393

```
392 Возвращает (c >= 'A' && c <= 'Z') || (c >= 'a' && c <= 'z')
```

<a id="sym-1994849"></a>

## base::IsAsciiUpper

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 395 · function

```
bool base::IsAsciiUpper(Char c)
```

AST · строки 395–397

```
396 Возвращает c >= 'A' && c <= 'Z'
```

<a id="sym-1994850"></a>

## base::IsAsciiLower

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 399 · function

```
bool base::IsAsciiLower(Char c)
```

AST · строки 399–401

```
400 Возвращает c >= 'a' && c <= 'z'
```

<a id="sym-1994851"></a>

## base::IsAsciiDigit

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 403 · function

```
bool base::IsAsciiDigit(Char c)
```

AST · строки 403–405

```
404 Возвращает c >= '0' && c <= '9'
```

<a id="sym-1994852"></a>

## base::IsAsciiAlphaNumeric

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 407 · function

```
bool base::IsAsciiAlphaNumeric(Char c)
```

AST · строки 407–409

```
408 Возвращает IsAsciiAlpha(c) || IsAsciiDigit(c)
```

<a id="sym-1994853"></a>

## base::IsAsciiPrintable

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 411 · function

```
bool base::IsAsciiPrintable(Char c)
```

AST · строки 411–413

```
412 Возвращает c >= ' ' && c <= '~'
```

<a id="sym-1994854"></a>

## base::IsHexDigit

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 416 · function

```
bool base::IsHexDigit(Char c)
```

AST · строки 416–420

```
417 Возвращает (c >= '0' && c <= '9') || (c >= 'A' && c <= 'F') || (c >= 'a' && c <= 'f')
```

<a id="sym-1994855"></a>

## base::HexDigitToInt

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 427 · prototype

```
BASE_EXPORT char base::HexDigitToInt(char c)
```

Комментарий исходника

```
Returns the integer corresponding to the given hex character. For example:
'4' -> 4
'a' -> 10
'B' -> 11
Assumes the input is a valid hex character.
```

<a id="sym-1994856"></a>

## base::HexDigitToInt

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 428 · function

```
char base::HexDigitToInt(char16_t c)
```

AST · строки 428–431

```
429 Вызывает DCHECK(IsHexDigit(c))
430 Возвращает HexDigitToInt(static_cast<char>(c))
```

<a id="sym-1994857"></a>

## base::IsUnicodeWhitespace

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 439 · function

```
bool base::IsUnicodeWhitespace(Char c)
```

AST · строки 439–447

```
441 Цикл — for (const auto* cur = kWhitespaceWide; *cur; ++cur)
442   Если (static_cast<typename std::make_unsigned_t<wchar_t>>(*cur) == static_cast<typename std::make_unsigned_t<Char>>(c))
444     Возвращает true
446 Возвращает false
```

<a id="sym-1994858"></a>

## base::IsWhitespace

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 453 · function

```
bool base::IsWhitespace(Char c)
```

AST · строки 453–459

```
454 Если (sizeof(Char) > 1)
455   Возвращает IsUnicodeWhitespace(c)
456 Иначе
457   Возвращает IsAsciiWhitespace(c)
```

<a id="sym-1994859"></a>

## base::FormatBytesUnlocalized

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 465 · prototype

```
BASE_EXPORT std::u16string base::FormatBytesUnlocalized(int64_t bytes)
```

Комментарий исходника

```
Return a byte string in human-readable format with a unit suffix. Not
appropriate for use in any UI; use of FormatBytes and friends in ui/base is
highly recommended instead. TODO(avi): Figure out how to get callers to use
FormatBytes instead; remove this.
```

<a id="sym-1994860"></a>

## base::ReplaceFirstSubstringAfterOffset

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 469 · prototype

```
BASE_EXPORT void base::ReplaceFirstSubstringAfterOffset(std::u16string * str,size_t start_offset,StringPiece16 find_this,StringPiece16 replace_with)
```

Комментарий исходника

```
Starting at |start_offset| (usually 0), replace the first instance of
|find_this| with |replace_with|.
```

<a id="sym-1994861"></a>

## base::ReplaceFirstSubstringAfterOffset

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 473 · prototype

```
BASE_EXPORT void base::ReplaceFirstSubstringAfterOffset(std::string * str,size_t start_offset,StringPiece find_this,StringPiece replace_with)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994862"></a>

## base::ReplaceSubstringsAfterOffset

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 485 · prototype

```
BASE_EXPORT void base::ReplaceSubstringsAfterOffset(std::u16string * str,size_t start_offset,StringPiece16 find_this,StringPiece16 replace_with)
```

Комментарий исходника

```
Starting at |start_offset| (usually 0), look through |str| and replace all
instances of |find_this| with |replace_with|.

This does entire substrings; use std::replace in <algorithm> for single
characters, for example:
std::replace(str.begin(), str.end(), 'a', 'b');
```

<a id="sym-1994863"></a>

## base::ReplaceSubstringsAfterOffset

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 489 · prototype

```
BASE_EXPORT void base::ReplaceSubstringsAfterOffset(std::string * str,size_t start_offset,StringPiece find_this,StringPiece replace_with)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994864"></a>

## base::WriteInto

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 511 · prototype

```
BASE_EXPORT char * base::WriteInto(std::string * str,size_t length_with_null)
```

Комментарий исходника

```
Reserves enough memory in |str| to accommodate |length_with_null| characters,
sets the size of |str| to |length_with_null - 1| characters, and returns a
pointer to the underlying contiguous array of characters.  This is typically
used when calling a function that writes results into a character array, but
the caller wants the data to be managed by a string-like object.  It is
convenient in that is can be used inline in the call, and fast in that it
avoids copying the results of the call from a char* into a string.

Internally, this takes linear time because the resize() call 0-fills the
underlying array for potentially all
(|length_with_null - 1| * sizeof(string_type::value_type)) bytes.  Ideally we
could avoid this aspect of the resize() call, as we expect the caller to
immediately write over this memory, but there is no other way to set the size
of the string, and not doing that will mean people who access |str| rather
than str.c_str() will get back a string of whatever size |str| had on entry
to this function (probably 0).
```

<a id="sym-1994865"></a>

## base::WriteInto

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 512 · prototype

```
BASE_EXPORT char16_t * base::WriteInto(std::u16string * str,size_t length_with_null)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994866"></a>

## base::JoinString

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 527 · prototype

```
BASE_EXPORT std::string base::JoinString(span<const std::string> parts,StringPiece separator)
```

Комментарий исходника

```
Joins a list of strings into a single string, inserting |separator| (which
may be empty) in between all elements.

Note this is inverse of SplitString()/SplitStringPiece() defined in
string_split.h.

If possible, callers should build a vector of StringPieces and use the
StringPiece variant, so that they do not create unnecessary copies of
strings. For example, instead of using SplitString, modifying the vector,
then using JoinString, use SplitStringPiece followed by JoinString so that no
copies of those strings are created until the final join operation.

Use StrCat (in base/strings/strcat.h) if you don't need a separator.
```

<a id="sym-1994867"></a>

## base::JoinString

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 529 · prototype

```
BASE_EXPORT std::u16string base::JoinString(span<const std::u16string> parts,StringPiece16 separator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994868"></a>

## base::JoinString

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 531 · prototype

```
BASE_EXPORT std::string base::JoinString(span<const StringPiece> parts,StringPiece separator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994869"></a>

## base::JoinString

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 533 · prototype

```
BASE_EXPORT std::u16string base::JoinString(span<const StringPiece16> parts,StringPiece16 separator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994870"></a>

## base::JoinString

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 538 · prototype

```
BASE_EXPORT std::string base::JoinString(std::initializer_list<StringPiece> parts,StringPiece separator)
```

Комментарий исходника

```
Explicit initializer_list overloads are required to break ambiguity when used
with a literal initializer list (otherwise the compiler would not be able to
decide between the string and StringPiece overloads).
```

<a id="sym-1994871"></a>

## base::JoinString

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 540 · prototype

```
BASE_EXPORT std::u16string base::JoinString(std::initializer_list<StringPiece16> parts,StringPiece16 separator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994872"></a>

## base::ReplaceStringPlaceholders

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 548 · prototype

```
BASE_EXPORT std::u16string base::ReplaceStringPlaceholders(StringPiece16 format_string,const std::vector<std::u16string> & subst,std::vector<size_t> * offsets)
```

Комментарий исходника

```
Replace $1-$2-$3..$9 in the format string with values from |subst|.
Additionally, any number of consecutive '$' characters is replaced by that
number less one. Eg $$->$, $$$->$$, etc. The offsets parameter here can be
NULL. This only allows you to use up to nine replacements.
```

<a id="sym-1994873"></a>

## base::ReplaceStringPlaceholders

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 553 · prototype

```
BASE_EXPORT std::string base::ReplaceStringPlaceholders(StringPiece format_string,const std::vector<std::string> & subst,std::vector<size_t> * offsets)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994874"></a>

## base::ReplaceStringPlaceholders

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util.h, строка 559 · prototype

```
BASE_EXPORT std::u16string base::ReplaceStringPlaceholders(const std::u16string & format_string,const std::u16string & a,size_t * offset)
```

Комментарий исходника

```
Single-string shortcut for ReplaceStringHolders. |offset| may be NULL.
```

<a id="sym-1994875"></a>

## base::internal::ReplacementOffset::ReplacementOffset

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_impl_helpers.h, строка 23 · function

```
base::internal::ReplacementOffset::ReplacementOffset(uintptr_t parameter,size_t offset)
```

AST · строки 23–24

```
24 Инициализирует — : parameter(parameter), offset(offset)
24 Пустое тело функции.
```

<a id="sym-1994876"></a>

## base::internal::CompareParameter

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_impl_helpers.h, строка 33 · function

```
bool base::internal::CompareParameter(const ReplacementOffset & elem1,const ReplacementOffset & elem2)
```

Результат определяет оператор < для левого операнда elem1.parameter и правого операнда elem2.parameter.

AST · строки 33–36

```
35 Возвращает elem1.parameter < elem2.parameter
```

<a id="sym-1994877"></a>

## base::internal::IsMachineWordAligned

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_impl_helpers.h, строка 42 · function

```
bool base::internal::IsMachineWordAligned(const void * pointer)
```

AST · строки 42–44

```
43 Возвращает !(reinterpret_cast<MachineWord>(pointer) & (sizeof(MachineWord) - 1))
```

<a id="sym-1994878"></a>

## base::internal::ToLowerASCIIImpl

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_impl_helpers.h, строка 47 · function

```
std::basic_string<CharT> base::internal::ToLowerASCIIImpl(T str)
```

AST · строки 47–53

```
48 Объявляет — std::basic_string<CharT> ret;
49 Вызывает ret.reserve(str.size())
50 Цикл — for (size_t i = 0; i < str.size(); i++)
51   Вызывает ret.push_back(ToLowerASCII(str[i]))
52 Возвращает ret
```

<a id="sym-1994879"></a>

## base::internal::ToUpperASCIIImpl

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_impl_helpers.h, строка 56 · function

```
std::basic_string<CharT> base::internal::ToUpperASCIIImpl(T str)
```

AST · строки 56–62

```
57 Объявляет — std::basic_string<CharT> ret;
58 Вызывает ret.reserve(str.size())
59 Цикл — for (size_t i = 0; i < str.size(); i++)
60   Вызывает ret.push_back(ToUpperASCII(str[i]))
61 Возвращает ret
```

<a id="sym-1994880"></a>

## base::internal::TrimStringT

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_impl_helpers.h, строка 65 · function

```
TrimPositions base::internal::TrimStringT(T input,T trim_chars,TrimPositions positions,std::basic_string<CharT> * output)
```

AST · строки 65–98

```
73 Объявляет — const size_t last_char = input.length() - 1;
74 Объявляет — const size_t first_good_char = (positions & TRIM_LEADING) ? input.find_first_not_of(trim_chars) : 0;
76 Объявляет — const size_t last_good_char = (positions & TRIM_TRAILING) ? input.find_last_not_of(trim_chars) : last_char;
83 Если (input.empty() || first_good_char == std::basic_string<CharT>::npos || last_good_char == std::basic_string<CharT>::npos)
85   Объявляет — bool input_was_empty = input.empty();
86   Вызывает output->clear()
87   Возвращает input_was_empty ? TRIM_NONE : positions
91 Вызывает output->assign(input.data() + first_good_char, last_good_char - first_good_char + 1)
95 Возвращает static_cast<TrimPositions>( (first_good_char == 0 ? TRIM_NONE : TRIM_LEADING) | (last_good_char == last_char ? TRIM_NONE : TRIM_TRAILING))
```

<a id="sym-1994881"></a>

## base::internal::TrimStringPieceT

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_impl_helpers.h, строка 101 · function

```
T base::internal::TrimStringPieceT(T input,T trim_chars,TrimPositions positions)
```

AST · строки 101–108

```
102 Объявляет — size_t begin = (positions & TRIM_LEADING) ? input.find_first_not_of(trim_chars) : 0;
104 Объявляет — size_t end = (positions & TRIM_TRAILING) ? input.find_last_not_of(trim_chars) + 1 : input.size();
107 Возвращает input.substr(std::min(begin, input.size()), end - begin)
```

<a id="sym-1994882"></a>

## base::internal::CollapseWhitespaceT

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_impl_helpers.h, строка 111 · function

```
std::basic_string<CharT> base::internal::CollapseWhitespaceT(T text,bool trim_sequences_with_line_breaks)
```

AST · строки 111–151

```
114 Объявляет — std::basic_string<CharT> result;
115 Вызывает result.resize(text.size())
119 Объявляет — bool in_whitespace = true;
120 Объявляет — bool already_trimmed = true;
122 Объявляет — size_t chars_written = 0;
123 Перебор — for (auto c : text)
124   Если (IsWhitespace(c))
125     Если (!in_whitespace)
127       Записывает в in_whitespace значение true
128       Записывает в result[chars_written++] значение L' '
130     Если (trim_sequences_with_line_breaks && !already_trimmed && ((c == '\n') || (c == '\r')))
133       Записывает в already_trimmed значение true
134       Операция — --chars_written
136   Иначе
138     Записывает в in_whitespace значение false
139     Записывает в already_trimmed значение false
140     Записывает в result[chars_written++] значение c
144 Если (in_whitespace && !already_trimmed)
146   Операция — --chars_written
149 Вызывает result.resize(chars_written)
150 Возвращает result
```

<a id="sym-1994883"></a>

## base::internal::DoIsStringASCII

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_impl_helpers.h, строка 154 · function

```
bool base::internal::DoIsStringASCII(const Char * characters,size_t length)
```

AST · строки 154–200

```
157 Объявляет — constexpr MachineWord NonASCIIMasks[] = { 0, MachineWord(0x8080808080808080ULL), MachineWord(0xFF80FF80FF80FF80ULL), 0, MachineWord(0xFFFFFF80FFFFFF80ULL), };
162 Если (!length)
163   Возвращает true
164 Объявляет — constexpr MachineWord non_ascii_bit_mask = NonASCIIMasks[sizeof(Char)];
165 Операция — static_assert(non_ascii_bit_mask, "Error: Invalid Mask");
166 Объявляет — MachineWord all_char_bits = 0;
167 Объявляет — const Char* end = characters + length;
170 Цикл с условием — while (!IsMachineWordAligned(characters) && characters < end)
171   Обновляет all_char_bits операцией |= с static_cast<MachineWord>(*characters++)
172 Если (all_char_bits & non_ascii_bit_mask)
173   Возвращает false
176 Объявляет — constexpr size_t chars_per_word = sizeof(MachineWord) / sizeof(Char);
177 Объявляет — constexpr int batch_count = 16;
178 Цикл с условием — while (characters <= end - batch_count * chars_per_word)
179   Записывает в all_char_bits значение 0
180   Цикл — for (int i = 0; i < batch_count; ++i)
181     Обновляет all_char_bits операцией |= с *(reinterpret_cast<const MachineWord*>(characters))
182     Обновляет characters операцией += с chars_per_word
184   Если (all_char_bits & non_ascii_bit_mask)
185     Возвращает false
189 Записывает в all_char_bits значение 0
190 Цикл с условием — while (characters <= end - chars_per_word)
191   Обновляет all_char_bits операцией |= с *(reinterpret_cast<const MachineWord*>(characters))
192   Обновляет characters операцией += с chars_per_word
196 Цикл с условием — while (characters < end)
197   Обновляет all_char_bits операцией |= с static_cast<MachineWord>(*characters++)
199 Возвращает !(all_char_bits & non_ascii_bit_mask)
```

<a id="sym-1994884"></a>

## base::internal::DoIsStringUTF8

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_impl_helpers.h, строка 203 · function

```
bool base::internal::DoIsStringUTF8(StringPiece str)
```

AST · строки 203–215

```
204 Объявляет — const uint8_t* src = reinterpret_cast<const uint8_t*>(str.data());
205 Объявляет — size_t src_len = str.length();
206 Объявляет — size_t char_index = 0;
208 Цикл с условием — while (char_index < src_len)
209   Объявляет — base_icu::UChar32 code_point;
210   Вызывает CBU8_NEXT(src, char_index, src_len, code_point)
211   Если (!Validator(code_point))
212     Возвращает false
214 Возвращает true
```

<a id="sym-1994885"></a>

## base::internal::StartsWithT

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_impl_helpers.h, строка 218 · function

```
bool base::internal::StartsWithT(T str,T search_for,CompareCase case_sensitivity)
```

AST · строки 218–236

```
219 Если (search_for.size() > str.size())
220   Возвращает false
222 Объявляет — BasicStringPiece<CharT> source = str.substr(0, search_for.size());
224 Выбор ветви — switch (case_sensitivity)
225   Ветка CompareCase::SENSITIVE
226     Возвращает source == search_for
228   Ветка CompareCase::INSENSITIVE_ASCII
229     Возвращает std::equal(search_for.begin(), search_for.end(), source.begin(), CaseInsensitiveCompareASCII<CharT>())
232   Ветка default
233     Вызывает NOTREACHED()
234     Возвращает false
```

<a id="sym-1994886"></a>

## base::internal::EndsWithT

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_impl_helpers.h, строка 239 · function

```
bool base::internal::EndsWithT(T str,T search_for,CompareCase case_sensitivity)
```

AST · строки 239–258

```
240 Если (search_for.size() > str.size())
241   Возвращает false
243 Объявляет — BasicStringPiece<CharT> source = str.substr(str.size() - search_for.size(), search_for.size());
246 Выбор ветви — switch (case_sensitivity)
247   Ветка CompareCase::SENSITIVE
248     Возвращает source == search_for
250   Ветка CompareCase::INSENSITIVE_ASCII
251     Возвращает std::equal(source.begin(), source.end(), search_for.begin(), CaseInsensitiveCompareASCII<CharT>())
254   Ветка default
255     Вызывает NOTREACHED()
256     Возвращает false
```

<a id="sym-1994887"></a>

## base::internal::SubstringMatcher::Find

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_impl_helpers.h, строка 265 · function

```
size_t base::internal::SubstringMatcher::Find(const std::basic_string<CharT> & input,size_t pos)
```

AST · строки 265–267

```
266 Возвращает input.find(find_this.data(), pos, find_this.length())
```

<a id="sym-1994888"></a>

## base::internal::SubstringMatcher::MatchSize

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_impl_helpers.h, строка 268 · function

```
size_t base::internal::SubstringMatcher::MatchSize()
```

Возвращает результат find_this.length без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 268–268

```
268 Возвращает find_this.length()
```

<a id="sym-1994889"></a>

## base::internal::MakeSubstringMatcher

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_impl_helpers.h, строка 273 · function

```
auto base::internal::MakeSubstringMatcher(T find_this)
```

AST · строки 273–275

```
274 Возвращает SubstringMatcher<CharT>{find_this}
```

<a id="sym-1994890"></a>

## base::internal::CharacterMatcher::Find

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_impl_helpers.h, строка 282 · function

```
size_t base::internal::CharacterMatcher::Find(const std::basic_string<CharT> & input,size_t pos)
```

AST · строки 282–285

```
283 Возвращает input.find_first_of(find_any_of_these.data(), pos, find_any_of_these.length())
```

<a id="sym-1994891"></a>

## base::internal::CharacterMatcher::MatchSize

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_impl_helpers.h, строка 286 · function

```
size_t base::internal::CharacterMatcher::MatchSize()
```

AST · строки 286–286

```
286 Возвращает 1
```

<a id="sym-1994892"></a>

## base::internal::MakeCharacterMatcher

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_impl_helpers.h, строка 291 · function

```
auto base::internal::MakeCharacterMatcher(T find_any_of_these)
```

AST · строки 291–293

```
292 Возвращает CharacterMatcher<CharT>{find_any_of_these}
```

<a id="sym-1994893"></a>

## base::internal::DoReplaceMatchesAfterOffset

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_impl_helpers.h, строка 303 · function

```
bool base::internal::DoReplaceMatchesAfterOffset(std::basic_string<CharT> * str,size_t initial_offset,Matcher matcher,T replace_with,ReplaceType replace_type)
```

AST · строки 303–444

```
308 Операция — using CharTraits = std::char_traits<CharT>;
310 Объявляет — const size_t find_length = matcher.MatchSize();
311 Если (!find_length)
312   Возвращает false
315 Объявляет — size_t first_match = matcher.Find(*str, initial_offset);
316 Если (first_match == std::basic_string<CharT>::npos)
317   Возвращает false
321 Объявляет — const size_t replace_length = replace_with.length();
322 Если (replace_type == ReplaceType::REPLACE_FIRST)
323   Вызывает str->replace(first_match, find_length, replace_with.data(), replace_length)
324   Возвращает true
329 Если (find_length == replace_length)
330   Объявляет — auto* buffer = &((*str)[0]);
331   Цикл — for (size_t offset = first_match; offset != std::basic_string<CharT>::npos; offset = matcher.Find(*str, offset + replace_length))
333     Вызывает CharTraits::copy(buffer + offset, replace_with.data(), replace_length)
335   Возвращает true
354 Объявляет — size_t str_length = str->length();
355 Объявляет — size_t expansion = 0;
356 Если (replace_length > find_length)
359   Объявляет — const size_t expansion_per_match = (replace_length - find_length);
360   Объявляет — size_t num_matches = 0;
361   Цикл — for (size_t match = first_match; match != std::basic_string<CharT>::npos; match = matcher.Find(*str, match + find_length))
363     Обновляет expansion операцией += с expansion_per_match
364     Операция — ++num_matches
366   Объявляет — const size_t final_length = str_length + expansion;
368   Если (str->capacity() < final_length)
371     Объявляет — std::basic_string<CharT> src(str->get_allocator());
372     Вызывает str->swap(src)
373     Вызывает str->reserve(final_length)
375     Объявляет — size_t pos = 0;
376     Цикл — for (size_t match = first_match;; match = matcher.Find(src, pos))
377       Вызывает str->append(src, pos, match - pos)
378       Вызывает str->append(replace_with.data(), replace_length)
379       Записывает в pos значение match + find_length
383       Если (!--num_matches)
384         Выходит из ближайшего цикла или switch — break;
388     Вызывает str->append(src, pos, str_length - pos)
389     Возвращает true
395   Объявляет — size_t shift_src = first_match + find_length;
396   Объявляет — size_t shift_dst = shift_src + expansion;
400   Если (shift_dst > str_length)
401     Вызывает str->resize(shift_dst)
403   Вызывает str->replace(shift_dst, str_length - shift_src, *str, shift_src, str_length - shift_src)
405   Записывает в str_length значение final_length
418 Объявляет — auto* buffer = &((*str)[0]);
419 Объявляет — size_t write_offset = first_match;
420 Объявляет — size_t read_offset = first_match + expansion;
421 Тело цикла — do
422   Если (replace_length)
423     Вызывает CharTraits::copy(buffer + write_offset, replace_with.data(), replace_length)
425     Обновляет write_offset операцией += с replace_length
427   Обновляет read_offset операцией += с find_length
431   Объявляет — size_t match = std::min(matcher.Find(*str, read_offset), str_length);
433   Объявляет — size_t length = match - read_offset;
434   Если (length)
435     Вызывает CharTraits::move(buffer + write_offset, buffer + read_offset, length)
436     Обновляет write_offset операцией += с length
437     Обновляет read_offset операцией += с length
421 Условие продолжения — (read_offset < str_length)
442 Вызывает str->resize(write_offset)
443 Возвращает true
```

<a id="sym-1994894"></a>

## base::internal::ReplaceCharsT

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_impl_helpers.h, строка 447 · function

```
bool base::internal::ReplaceCharsT(T input,T find_any_of_these,T replace_with,std::basic_string<CharT> * output)
```

AST · строки 447–459

```
453 Если (input.data() != output->data() || input.size() != output->size())
454   Вызывает output->assign(input.data(), input.size())
456 Возвращает DoReplaceMatchesAfterOffset(output, 0, MakeCharacterMatcher(find_any_of_these), replace_with, ReplaceType::REPLACE_ALL)
```

<a id="sym-1994895"></a>

## base::internal::WriteIntoT

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_impl_helpers.h, строка 462 · function

```
string_type::value_type * base::internal::WriteIntoT(string_type * str,size_t length_with_null)
```

AST · строки 462–468

```
464 Вызывает DCHECK_GE(length_with_null, 1u)
465 Вызывает str->reserve(length_with_null)
466 Вызывает str->resize(length_with_null - 1)
467 Возвращает &((*str)[0])
```

<a id="sym-1994896"></a>

## base::internal::JoinStringT

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_impl_helpers.h, строка 477 · function

```
std::basic_string<CharT> base::internal::JoinStringT(list_type parts,T sep)
```

AST · строки 477–503

```
478 Если (std::empty(parts))
479   Возвращает std::basic_string<CharT>()
483 Объявляет — size_t total_size = (parts.size() - 1) * sep.size();
484 Перебор — for (const auto& part : parts)
485   Обновляет total_size операцией += с part.size()
486 Объявляет — std::basic_string<CharT> result;
487 Вызывает result.reserve(total_size)
489 Объявляет — auto iter = parts.begin();
490 Вызывает DCHECK(iter != parts.end())
491 Вызывает result.append(iter->data(), iter->size())
492 Операция — ++iter
494 Цикл — for (; iter != parts.end(); ++iter)
495   Вызывает result.append(sep.data(), sep.size())
496   Вызывает result.append(iter->data(), iter->size())
500 Вызывает DCHECK_EQ(total_size, result.size())
502 Возвращает result
```

<a id="sym-1994897"></a>

## base::internal::DoReplaceStringPlaceholders

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_impl_helpers.h, строка 506 · function

```
std::basic_string<CharT> base::internal::DoReplaceStringPlaceholders(T format_string,const std::vector<std::basic_string<CharT>> & subst,std::vector<size_t> * offsets)
```

AST · строки 506–557

```
510 Объявляет — size_t substitutions = subst.size();
511 Вызывает DCHECK_LT(substitutions, 11U)
513 Объявляет — size_t sub_length = 0;
514 Перебор — for (const auto& cur : subst)
515   Обновляет sub_length операцией += с cur.length()
517 Объявляет — std::basic_string<CharT> formatted;
518 Вызывает formatted.reserve(format_string.length() + sub_length)
520 Объявляет — std::vector<ReplacementOffset> r_offsets;
521 Цикл — for (auto i = format_string.begin(); i != format_string.end(); ++i)
522   Если ('$' == *i)
523     Если (i + 1 != format_string.end())
524       Операция — ++i
525       Если ('$' == *i)
526         Цикл с условием — while (i != format_string.end() && '$' == *i)
527           Вызывает formatted.push_back('$')
528           Операция — ++i
530         Операция — --i
531       Иначе
532         Если (*i < '1' || *i > '9')
533           Операция — DLOG(ERROR) << "Invalid placeholder: $" << std::basic_string<CharT>(1, *i)
535           Переходит к следующей итерации — continue;
537         Объявляет — size_t index = static_cast<size_t>(*i - '1');
538         Если (offsets)
539           Объявляет — ReplacementOffset r_offset(index, formatted.size());
540           Вызывает r_offsets.insert( ranges::upper_bound(r_offsets, r_offset, &CompareParameter), r_offset)
544         Если (index < substitutions)
545           Вызывает formatted.append(subst.at(index))
548   Иначе
549     Вызывает formatted.push_back(*i)
552 Если (offsets)
553   Перебор — for (const auto& cur : r_offsets)
554     Вызывает offsets->push_back(cur.offset)
556 Возвращает formatted
```

<a id="sym-1994898"></a>

## base::internal::lcpyT

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_impl_helpers.h, строка 564 · function

```
size_t base::internal::lcpyT(CHAR * dst,const CHAR * src,size_t dst_size)
```

AST · строки 564–578

```
565 Цикл — for (size_t i = 0; i < dst_size; ++i)
566   Если ((dst[i] = src[i]) == 0)
567     Возвращает i
571 Если (dst_size != 0)
572   Записывает в dst[dst_size - 1] значение 0
575 Цикл с условием — while (src[dst_size])
576   Операция — ++dst_size
577 Возвращает dst_size
```

<a id="sym-1994899"></a>

## base::internal::ToLowerASCII

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_internal.h, строка 17 · function

```
CharT base::internal::ToLowerASCII(CharT c)
```

AST · строки 17–19

```
18 Возвращает (c >= 'A' && c <= 'Z') ? (c + ('a' - 'A')) : c
```

<a id="sym-1994900"></a>

## base::internal::CompareCaseInsensitiveASCIIT

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_internal.h, строка 22 · function

```
int base::internal::CompareCaseInsensitiveASCIIT(T a,T b)
```

AST · строки 22–45

```
26 Объявляет — size_t i = 0;
27 Цикл с условием — while (i < a.length() && i < b.length())
28   Объявляет — CharT lower_a = ToLowerASCII(a[i]);
29   Объявляет — CharT lower_b = ToLowerASCII(b[i]);
30   Если (lower_a < lower_b)
31     Возвращает -1
32   Если (lower_a > lower_b)
33     Возвращает 1
34   Операция — i++
39 Если (a.length() == b.length())
40   Возвращает 0
42 Если (a.length() < b.length())
43   Возвращает -1
44 Возвращает 1
```

<a id="sym-1994901"></a>

## base::internal::EqualsCaseInsensitiveASCIIT

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_internal.h, строка 48 · function

```
bool base::internal::EqualsCaseInsensitiveASCIIT(BasicStringPiece<CharT> a,BasicStringPiece<CharU> b)
```

AST · строки 48–53

```
50 Возвращает ranges::equal(a, b, [](auto lhs, auto rhs) { return ToLowerASCII(lhs) == ToLowerASCII(rhs); })
```

<a id="sym-1994902"></a>

## base::internal::EqualsCaseInsensitiveASCIIT::__anon980fac0e0102

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_internal.h, строка 50 · function

```
base::internal::EqualsCaseInsensitiveASCIIT::__anon980fac0e0102(auto lhs, auto rhs)
```

Лямбда AST · строки 50–52

```
50 Захват лямбды — []
51 Возвращает ToLowerASCII(lhs) == ToLowerASCII(rhs)
```

<a id="sym-1994903"></a>

## base::strdup

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_posix.h, строка 21 · function

```
char * base::strdup(const char * str)
```

AST · строки 21–23

```
22 Возвращает ::strdup(str)
```

<a id="sym-1994904"></a>

## base::vsnprintf

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_posix.h, строка 25 · function

```
int base::vsnprintf(char * buffer,size_t size,const char * format,va_list arguments)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BASE_STRINGS_STRING_UTIL_POSIX_H_
```

AST · строки 25–28

```
27 Возвращает ::vsnprintf(buffer, size, format, arguments)
```

<a id="sym-1994905"></a>

## base::vswprintf

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_posix.h, строка 30 · function

```
int base::vswprintf(wchar_t * buffer,size_t size,const wchar_t * format,va_list arguments)
```

AST · строки 30–34

```
32 Вызывает DCHECK(IsWprintfFormatPortable(format))
33 Возвращает ::vswprintf(buffer, size, format, arguments)
```

<a id="sym-1994906"></a>

## base::strdup

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_win.h, строка 26 · function

```
char * base::strdup(const char * str)
```

Возвращает результат _strdup с аргументами str. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–28

```
27 Возвращает _strdup(str)
```

<a id="sym-1994907"></a>

## base::vsnprintf

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_win.h, строка 30 · function

```
int base::vsnprintf(char * buffer,size_t size,const char * format,va_list arguments)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BASE_STRINGS_STRING_UTIL_WIN_H_
```

AST · строки 30–36

```
32 Объявляет — int length = vsnprintf_s(buffer, size, size - 1, format, arguments);
33 Если (length < 0)
34   Возвращает _vscprintf(format, arguments)
35 Возвращает length
```

<a id="sym-1994908"></a>

## base::vswprintf

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_win.h, строка 38 · function

```
int base::vswprintf(wchar_t * buffer,size_t size,const wchar_t * format,va_list arguments)
```

AST · строки 38–46

```
40 Вызывает DCHECK(IsWprintfFormatPortable(format))
42 Объявляет — int length = _vsnwprintf_s(buffer, size, size - 1, format, arguments);
43 Если (length < 0)
44   Возвращает _vscwprintf(format, arguments)
45 Возвращает length
```

<a id="sym-1994909"></a>

## base::as_writable_wcstr

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_win.h, строка 58 · function

```
wchar_t * base::as_writable_wcstr(char16_t * str)
```

AST · строки 58–60

```
59 Возвращает reinterpret_cast<wchar_t*>(str)
```

<a id="sym-1994910"></a>

## base::as_writable_wcstr

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_win.h, строка 62 · function

```
wchar_t * base::as_writable_wcstr(std::u16string & str)
```

AST · строки 62–64

```
63 Возвращает reinterpret_cast<wchar_t*>(data(str))
```

<a id="sym-1994911"></a>

## base::as_wcstr

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_win.h, строка 66 · function

```
const wchar_t * base::as_wcstr(const char16_t * str)
```

AST · строки 66–68

```
67 Возвращает reinterpret_cast<const wchar_t*>(str)
```

<a id="sym-1994912"></a>

## base::as_wcstr

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_win.h, строка 70 · function

```
const wchar_t * base::as_wcstr(StringPiece16 str)
```

AST · строки 70–72

```
71 Возвращает reinterpret_cast<const wchar_t*>(str.data())
```

<a id="sym-1994913"></a>

## base::as_writable_u16cstr

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_win.h, строка 76 · function

```
char16_t * base::as_writable_u16cstr(wchar_t * str)
```

AST · строки 76–78

```
77 Возвращает reinterpret_cast<char16_t*>(str)
```

<a id="sym-1994914"></a>

## base::as_writable_u16cstr

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_win.h, строка 80 · function

```
char16_t * base::as_writable_u16cstr(std::wstring & str)
```

AST · строки 80–82

```
81 Возвращает reinterpret_cast<char16_t*>(data(str))
```

<a id="sym-1994915"></a>

## base::as_u16cstr

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_win.h, строка 84 · function

```
const char16_t * base::as_u16cstr(const wchar_t * str)
```

AST · строки 84–86

```
85 Возвращает reinterpret_cast<const char16_t*>(str)
```

<a id="sym-1994916"></a>

## base::as_u16cstr

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_win.h, строка 88 · function

```
const char16_t * base::as_u16cstr(WStringPiece str)
```

AST · строки 88–90

```
89 Возвращает reinterpret_cast<const char16_t*>(str.data())
```

<a id="sym-1994917"></a>

## base::AsWStringPiece

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_win.h, строка 94 · function

```
WStringPiece base::AsWStringPiece(StringPiece16 str)
```

AST · строки 94–96

```
95 Возвращает WStringPiece(as_wcstr(str.data()), str.size())
```

<a id="sym-1994918"></a>

## base::AsStringPiece16

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_win.h, строка 98 · function

```
StringPiece16 base::AsStringPiece16(WStringPiece str)
```

AST · строки 98–100

```
99 Возвращает StringPiece16(as_u16cstr(str.data()), str.size())
```

<a id="sym-1994919"></a>

## base::AsWString

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_win.h, строка 102 · function

```
std::wstring base::AsWString(StringPiece16 str)
```

AST · строки 102–104

```
103 Возвращает std::wstring(as_wcstr(str.data()), str.size())
```

<a id="sym-1994920"></a>

## base::AsString16

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_win.h, строка 106 · function

```
std::u16string base::AsString16(WStringPiece str)
```

AST · строки 106–108

```
107 Возвращает std::u16string(as_u16cstr(str.data()), str.size())
```

<a id="sym-1994921"></a>

## base::IsStringASCII

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_win.h, строка 112 · prototype

```
BASE_EXPORT bool base::IsStringASCII(WStringPiece str)
```

Комментарий исходника

```
The following section contains overloads of the cross-platform APIs for
std::wstring and base::WStringPiece.
```

<a id="sym-1994922"></a>

## base::ToLowerASCII

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_win.h, строка 114 · prototype

```
BASE_EXPORT std::wstring base::ToLowerASCII(WStringPiece str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994923"></a>

## base::ToUpperASCII

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_win.h, строка 116 · prototype

```
BASE_EXPORT std::wstring base::ToUpperASCII(WStringPiece str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994924"></a>

## base::CompareCaseInsensitiveASCII

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_win.h, строка 118 · prototype

```
BASE_EXPORT int base::CompareCaseInsensitiveASCII(WStringPiece a,WStringPiece b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994925"></a>

## base::EqualsCaseInsensitiveASCII

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_win.h, строка 120 · function

```
bool base::EqualsCaseInsensitiveASCII(WStringPiece a,WStringPiece b)
```

Возвращает результат internal::EqualsCaseInsensitiveASCIIT с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–122

```
121 Возвращает internal::EqualsCaseInsensitiveASCIIT(a, b)
```

<a id="sym-1994926"></a>

## base::EqualsCaseInsensitiveASCII

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_win.h, строка 123 · function

```
bool base::EqualsCaseInsensitiveASCII(WStringPiece a,StringPiece b)
```

Возвращает результат internal::EqualsCaseInsensitiveASCIIT с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–125

```
124 Возвращает internal::EqualsCaseInsensitiveASCIIT(a, b)
```

<a id="sym-1994927"></a>

## base::EqualsCaseInsensitiveASCII

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_win.h, строка 126 · function

```
bool base::EqualsCaseInsensitiveASCII(StringPiece a,WStringPiece b)
```

Возвращает результат internal::EqualsCaseInsensitiveASCIIT с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–128

```
127 Возвращает internal::EqualsCaseInsensitiveASCIIT(a, b)
```

<a id="sym-1994928"></a>

## base::RemoveChars

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_win.h, строка 130 · prototype

```
BASE_EXPORT bool base::RemoveChars(WStringPiece input,WStringPiece remove_chars,std::wstring * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994929"></a>

## base::ReplaceChars

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_win.h, строка 134 · prototype

```
BASE_EXPORT bool base::ReplaceChars(WStringPiece input,WStringPiece replace_chars,WStringPiece replace_with,std::wstring * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994930"></a>

## base::TrimString

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_win.h, строка 139 · prototype

```
BASE_EXPORT bool base::TrimString(WStringPiece input,WStringPiece trim_chars,std::wstring * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994931"></a>

## base::TrimString

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_win.h, строка 143 · prototype

```
BASE_EXPORT WStringPiece base::TrimString(WStringPiece input,WStringPiece trim_chars,TrimPositions positions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994932"></a>

## base::TrimWhitespace

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_win.h, строка 147 · prototype

```
BASE_EXPORT TrimPositions base::TrimWhitespace(WStringPiece input,TrimPositions positions,std::wstring * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994933"></a>

## base::TrimWhitespace

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_win.h, строка 151 · prototype

```
BASE_EXPORT WStringPiece base::TrimWhitespace(WStringPiece input,TrimPositions positions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994934"></a>

## base::CollapseWhitespace

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_win.h, строка 154 · prototype

```
BASE_EXPORT std::wstring base::CollapseWhitespace(WStringPiece text,bool trim_sequences_with_line_breaks)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994935"></a>

## base::ContainsOnlyChars

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_win.h, строка 158 · prototype

```
BASE_EXPORT bool base::ContainsOnlyChars(WStringPiece input,WStringPiece characters)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994936"></a>

## base::EqualsASCII

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_win.h, строка 160 · prototype

```
BASE_EXPORT bool base::EqualsASCII(StringPiece16 str,StringPiece ascii)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994937"></a>

## base::StartsWith

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_win.h, строка 162 · prototype

```
BASE_EXPORT bool base::StartsWith(WStringPiece str,WStringPiece search_for,CompareCase case_sensitivity=CompareCase::SENSITIVE)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994938"></a>

## base::EndsWith

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_win.h, строка 167 · prototype

```
BASE_EXPORT bool base::EndsWith(WStringPiece str,WStringPiece search_for,CompareCase case_sensitivity=CompareCase::SENSITIVE)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994939"></a>

## base::ReplaceFirstSubstringAfterOffset

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_win.h, строка 172 · prototype

```
BASE_EXPORT void base::ReplaceFirstSubstringAfterOffset(std::wstring * str,size_t start_offset,WStringPiece find_this,WStringPiece replace_with)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994940"></a>

## base::ReplaceSubstringsAfterOffset

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_win.h, строка 177 · prototype

```
BASE_EXPORT void base::ReplaceSubstringsAfterOffset(std::wstring * str,size_t start_offset,WStringPiece find_this,WStringPiece replace_with)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994941"></a>

## base::WriteInto

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_win.h, строка 182 · prototype

```
BASE_EXPORT wchar_t * base::WriteInto(std::wstring * str,size_t length_with_null)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994942"></a>

## base::JoinString

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_win.h, строка 184 · prototype

```
BASE_EXPORT std::wstring base::JoinString(span<const std::wstring> parts,WStringPiece separator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994943"></a>

## base::JoinString

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_win.h, строка 187 · prototype

```
BASE_EXPORT std::wstring base::JoinString(span<const WStringPiece> parts,WStringPiece separator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994944"></a>

## base::JoinString

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_win.h, строка 190 · prototype

```
BASE_EXPORT std::wstring base::JoinString(std::initializer_list<WStringPiece> parts,WStringPiece separator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994945"></a>

## base::ReplaceStringPlaceholders

Source/ThirdParty/WebRTC/5414/Include/base/strings/string_util_win.h, строка 193 · prototype

```
BASE_EXPORT std::wstring base::ReplaceStringPlaceholders(WStringPiece format_string,const std::vector<std::wstring> & subst,std::vector<size_t> * offsets)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994946"></a>

## base::StringPrintf

Source/ThirdParty/WebRTC/5414/Include/base/strings/stringprintf.h, строка 19 · prototype

```
BASE_EXPORT std::string base::StringPrintf(const char * format,...)
```

Комментарий исходника

```
Return a C++ string given printf-like input.
```

<a id="sym-1994947"></a>

## base::StringPrintf

Source/ThirdParty/WebRTC/5414/Include/base/strings/stringprintf.h, строка 26 · prototype

```
BASE_EXPORT std::wstring base::StringPrintf(const wchar_t * format,...)
```

Комментарий исходника

```
Note: Unfortunately compile time checking of the format string for UTF-16
strings is not supported by any compiler, thus these functions should be used
carefully and sparingly. Also applies to SStringPrintf and StringAppendV
below.
```

<a id="sym-1994948"></a>

## base::StringPrintf

Source/ThirdParty/WebRTC/5414/Include/base/strings/stringprintf.h, строка 28 · prototype

```
BASE_EXPORT std::u16string base::StringPrintf(const char16_t * format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994949"></a>

## base::StringPrintV

Source/ThirdParty/WebRTC/5414/Include/base/strings/stringprintf.h, строка 33 · prototype

```
BASE_EXPORT std::string base::StringPrintV(const char * format,va_list ap)
```

Комментарий исходника

```
Return a C++ string given vprintf-like input.
```

<a id="sym-1994950"></a>

## base::SStringPrintf

Source/ThirdParty/WebRTC/5414/Include/base/strings/stringprintf.h, строка 38 · prototype

```
BASE_EXPORT const std::string & base::SStringPrintf(std::string * dst,const char * format,...)
```

Комментарий исходника

```
Store result into a supplied string and return it.
```

<a id="sym-1994951"></a>

## base::SStringPrintf

Source/ThirdParty/WebRTC/5414/Include/base/strings/stringprintf.h, строка 42 · prototype

```
BASE_EXPORT const std::wstring & base::SStringPrintf(std::wstring * dst,const wchar_t * format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994952"></a>

## base::SStringPrintf

Source/ThirdParty/WebRTC/5414/Include/base/strings/stringprintf.h, строка 45 · prototype

```
BASE_EXPORT const std::u16string & base::SStringPrintf(std::u16string * dst,const char16_t * format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994953"></a>

## base::StringAppendF

Source/ThirdParty/WebRTC/5414/Include/base/strings/stringprintf.h, строка 51 · prototype

```
BASE_EXPORT void base::StringAppendF(std::string * dst,const char * format,...)
```

Комментарий исходника

```
Append result to a supplied string.
```

<a id="sym-1994954"></a>

## base::StringAppendF

Source/ThirdParty/WebRTC/5414/Include/base/strings/stringprintf.h, строка 54 · prototype

```
BASE_EXPORT void base::StringAppendF(std::wstring * dst,const wchar_t * format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994955"></a>

## base::StringAppendF

Source/ThirdParty/WebRTC/5414/Include/base/strings/stringprintf.h, строка 56 · prototype

```
BASE_EXPORT void base::StringAppendF(std::u16string * dst,const char16_t * format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994956"></a>

## base::StringAppendV

Source/ThirdParty/WebRTC/5414/Include/base/strings/stringprintf.h, строка 62 · prototype

```
BASE_EXPORT void base::StringAppendV(std::string * dst,const char * format,va_list ap)
```

Комментарий исходника

```
Lower-level routine that takes a va_list and appends to a specified
string.  All other routines are just convenience wrappers around it.
```

<a id="sym-1994957"></a>

## base::StringAppendV

Source/ThirdParty/WebRTC/5414/Include/base/strings/stringprintf.h, строка 65 · prototype

```
BASE_EXPORT void base::StringAppendV(std::wstring * dst,const wchar_t * format,va_list ap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994958"></a>

## base::StringAppendV

Source/ThirdParty/WebRTC/5414/Include/base/strings/stringprintf.h, строка 68 · prototype

```
BASE_EXPORT void base::StringAppendV(std::u16string * dst,const char16_t * format,va_list ap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994959"></a>

## base::SysWideToUTF8

Source/ThirdParty/WebRTC/5414/Include/base/strings/sys_string_conversions.h, строка 34 · prototype

```
BASE_EXPORT std::string base::SysWideToUTF8(const std::wstring & wide)
```

Комментарий исходника

```
Converts between wide and UTF-8 representations of a string. On error, the
result is system-dependent.
```

<a id="sym-1994960"></a>

## base::SysUTF8ToWide

Source/ThirdParty/WebRTC/5414/Include/base/strings/sys_string_conversions.h, строка 35 · prototype

```
BASE_EXPORT std::wstring base::SysUTF8ToWide(StringPiece utf8)
```

Комментарий исходника

```
Converts between wide and UTF-8 representations of a string. On error, the
result is system-dependent.
```

<a id="sym-1994961"></a>

## base::SysWideToNativeMB

Source/ThirdParty/WebRTC/5414/Include/base/strings/sys_string_conversions.h, строка 40 · prototype

```
BASE_EXPORT std::string base::SysWideToNativeMB(const std::wstring & wide)
```

Комментарий исходника

```
Converts between wide and the system multi-byte representations of a string.
DANGER: This will lose information and can change (on Windows, this can
change between reboots).
```

<a id="sym-1994962"></a>

## base::SysNativeMBToWide

Source/ThirdParty/WebRTC/5414/Include/base/strings/sys_string_conversions.h, строка 42 · prototype

```
BASE_EXPORT std::wstring base::SysNativeMBToWide(StringPiece native_mb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994963"></a>

## base::SysMultiByteToWide

Source/ThirdParty/WebRTC/5414/Include/base/strings/sys_string_conversions.h, строка 51 · prototype

```
BASE_EXPORT std::wstring base::SysMultiByteToWide(StringPiece mb,uint32_t code_page)
```

Комментарий исходника

```
Converts between 8-bit and wide strings, using the given code page. The
code page identifier is one accepted by the Windows function
MultiByteToWideChar().
```

<a id="sym-1994964"></a>

## base::SysWideToMultiByte

Source/ThirdParty/WebRTC/5414/Include/base/strings/sys_string_conversions.h, строка 53 · prototype

```
BASE_EXPORT std::string base::SysWideToMultiByte(const std::wstring & wide,uint32_t code_page)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994965"></a>

## base::SysUTF8ToCFStringRef

Source/ThirdParty/WebRTC/5414/Include/base/strings/sys_string_conversions.h, строка 66 · prototype

```
BASE_EXPORT ScopedCFTypeRef<CFStringRef> base::SysUTF8ToCFStringRef(StringPiece utf8)
```

Комментарий исходника

```
Converts a string to a CFStringRef. Returns null on failure.
```

<a id="sym-1994966"></a>

## base::SysUTF16ToCFStringRef

Source/ThirdParty/WebRTC/5414/Include/base/strings/sys_string_conversions.h, строка 68 · prototype

```
BASE_EXPORT ScopedCFTypeRef<CFStringRef> base::SysUTF16ToCFStringRef(StringPiece16 utf16)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994967"></a>

## base::SysCFStringRefToUTF8

Source/ThirdParty/WebRTC/5414/Include/base/strings/sys_string_conversions.h, строка 73 · prototype

```
BASE_EXPORT std::string base::SysCFStringRefToUTF8(CFStringRef ref)
```

Комментарий исходника

```
Converts a CFStringRef to a string. Returns an empty string on failure. It is
not valid to call these with a null `ref`.
```

<a id="sym-1994968"></a>

## base::SysCFStringRefToUTF16

Source/ThirdParty/WebRTC/5414/Include/base/strings/sys_string_conversions.h, строка 74 · prototype

```
BASE_EXPORT std::u16string base::SysCFStringRefToUTF16(CFStringRef ref)
```

Комментарий исходника

```
Converts a CFStringRef to a string. Returns an empty string on failure. It is
not valid to call these with a null `ref`.
```

<a id="sym-1994969"></a>

## base::SysUTF8ToNSString

Source/ThirdParty/WebRTC/5414/Include/base/strings/sys_string_conversions.h, строка 79 · prototype

```
BASE_EXPORT NSString * base::SysUTF8ToNSString(StringPiece utf8)
```

Комментарий исходника

```
Converts a string to an autoreleased NSString. Returns nil on failure.
```

<a id="sym-1994970"></a>

## base::SysUTF16ToNSString

Source/ThirdParty/WebRTC/5414/Include/base/strings/sys_string_conversions.h, строка 80 · prototype

```
BASE_EXPORT NSString * base::SysUTF16ToNSString(StringPiece16 utf16)
```

Комментарий исходника

```
Converts a string to an autoreleased NSString. Returns nil on failure.
```

<a id="sym-1994971"></a>

## base::SysNSStringToUTF8

Source/ThirdParty/WebRTC/5414/Include/base/strings/sys_string_conversions.h, строка 84 · prototype

```
BASE_EXPORT std::string base::SysNSStringToUTF8(NSString * ref)
```

Комментарий исходника

```
Converts an NSString to a string. Returns an empty string on failure or if
`ref` is nil.
```

<a id="sym-1994972"></a>

## base::SysNSStringToUTF16

Source/ThirdParty/WebRTC/5414/Include/base/strings/sys_string_conversions.h, строка 85 · prototype

```
BASE_EXPORT std::u16string base::SysNSStringToUTF16(NSString * ref)
```

Комментарий исходника

```
Converts an NSString to a string. Returns an empty string on failure or if
`ref` is nil.
```

<a id="sym-1994973"></a>

## base::OffsetAdjuster::Adjustment::Adjustment

Source/ThirdParty/WebRTC/5414/Include/base/strings/utf_offset_string_conversions.h, строка 25 · prototype

```
base::OffsetAdjuster::Adjustment::Adjustment(size_t original_offset,size_t original_length,size_t output_length)
```

Вхождение вызова · строки 25–27

```
25 В теле другой функции вызывается Adjustment(size_t original_offset, size_t original_length, size_t output_length). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1994974"></a>

## base::OffsetAdjuster::AdjustOffsets

Source/ThirdParty/WebRTC/5414/Include/base/strings/utf_offset_string_conversions.h, строка 46 · prototype

```
void base::OffsetAdjuster::AdjustOffsets(const Adjustments & adjustments,std::vector<size_t> * offsets_for_adjustment,size_t limit=std::u16string::npos)
```

Комментарий исходника

```
Adjusts all offsets in |offsets_for_adjustment| to reflect the adjustments
recorded in |adjustments|.  Adjusted offsets greater than |limit| will be
set to std::u16string::npos.

Offsets represents insertion/selection points between characters: if |src|
is "abcd", then 0 is before 'a', 2 is between 'b' and 'c', and 4 is at the
end of the string.  Valid input offsets range from 0 to |src_len|.  On
exit, each offset will have been modified to point at the same logical
position in the output string.  If an offset cannot be successfully
adjusted (e.g., because it points into the middle of a multibyte sequence),
it will be set to std::u16string::npos.
```

<a id="sym-1994975"></a>

## base::OffsetAdjuster::AdjustOffset

Source/ThirdParty/WebRTC/5414/Include/base/strings/utf_offset_string_conversions.h, строка 52 · prototype

```
void base::OffsetAdjuster::AdjustOffset(const Adjustments & adjustments,size_t * offset,size_t limit=std::u16string::npos)
```

Комментарий исходника

```
Adjusts the single |offset| to reflect the adjustments recorded in
|adjustments|.
```

<a id="sym-1994976"></a>

## base::OffsetAdjuster::UnadjustOffsets

Source/ThirdParty/WebRTC/5414/Include/base/strings/utf_offset_string_conversions.h, строка 63 · prototype

```
void base::OffsetAdjuster::UnadjustOffsets(const Adjustments & adjustments,std::vector<size_t> * offsets_for_unadjustment)
```

Комментарий исходника

```
Adjusts all offsets in |offsets_for_unadjustment| to reflect the reverse
of the adjustments recorded in |adjustments|.  In other words, the offsets
provided represent offsets into an adjusted string and the caller wants
to know the offsets they correspond to in the original string.  If an
offset cannot be successfully unadjusted (e.g., because it points into
the middle of a multibyte sequence), it will be set to
std::u16string::npos.
```

<a id="sym-1994977"></a>

## base::OffsetAdjuster::UnadjustOffset

Source/ThirdParty/WebRTC/5414/Include/base/strings/utf_offset_string_conversions.h, строка 68 · prototype

```
void base::OffsetAdjuster::UnadjustOffset(const Adjustments & adjustments,size_t * offset)
```

Комментарий исходника

```
Adjusts the single |offset| to reflect the reverse of the adjustments
recorded in |adjustments|.
```

<a id="sym-1994978"></a>

## base::OffsetAdjuster::MergeSequentialAdjustments

Source/ThirdParty/WebRTC/5414/Include/base/strings/utf_offset_string_conversions.h, строка 86 · prototype

```
void base::OffsetAdjuster::MergeSequentialAdjustments(const Adjustments & first_adjustments,Adjustments * adjustments_on_adjusted_string)
```

Комментарий исходника

```
Combines two sequential sets of adjustments, storing the combined revised
adjustments in |adjustments_on_adjusted_string|.  That is, suppose a
string was altered in some way, with the alterations recorded as
adjustments in |first_adjustments|.  Then suppose the resulting string is
further altered, with the alterations recorded as adjustments scored in
|adjustments_on_adjusted_string|, with the offsets recorded in these
adjustments being with respect to the intermediate string.  This function
combines the two sets of adjustments into one, storing the result in
|adjustments_on_adjusted_string|, whose offsets are correct with respect
to the original string.

Assumes both parameters are sorted by increasing offset.

WARNING: Only supports |first_adjustments| that involve collapsing ranges
of text, not expanding ranges.
```

<a id="sym-1994979"></a>

## base::UTF8ToUTF16WithAdjustments

Source/ThirdParty/WebRTC/5414/Include/base/strings/utf_offset_string_conversions.h, строка 94 · prototype

```
BASE_EXPORT bool base::UTF8ToUTF16WithAdjustments(const char * src,size_t src_len,std::u16string * output,base::OffsetAdjuster::Adjustments * adjustments)
```

Комментарий исходника

```
Like the conversions in utf_string_conversions.h, but also fills in an
|adjustments| parameter that reflects the alterations done to the string.
It may be NULL.
```

<a id="sym-1994980"></a>

## base::UTF8ToUTF16WithAdjustments

Source/ThirdParty/WebRTC/5414/Include/base/strings/utf_offset_string_conversions.h, строка 99 · prototype

```
BASE_EXPORT std::u16string base::UTF8ToUTF16WithAdjustments(const base::StringPiece & utf8,base::OffsetAdjuster::Adjustments * adjustments)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994981"></a>

## base::UTF8ToUTF16AndAdjustOffsets

Source/ThirdParty/WebRTC/5414/Include/base/strings/utf_offset_string_conversions.h, строка 106 · prototype

```
BASE_EXPORT std::u16string base::UTF8ToUTF16AndAdjustOffsets(const base::StringPiece & utf8,std::vector<size_t> * offsets_for_adjustment)
```

Комментарий исходника

```
As above, but instead internally examines the adjustments and applies them
to |offsets_for_adjustment|.  Input offsets greater than the length of the
input string will be set to std::u16string::npos.  See comments by
AdjustOffsets().
```

<a id="sym-1994982"></a>

## base::UTF16ToUTF8AndAdjustOffsets

Source/ThirdParty/WebRTC/5414/Include/base/strings/utf_offset_string_conversions.h, строка 109 · prototype

```
BASE_EXPORT std::string base::UTF16ToUTF8AndAdjustOffsets(const base::StringPiece16 & utf16,std::vector<size_t> * offsets_for_adjustment)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994983"></a>

## base::IsValidCodepoint

Source/ThirdParty/WebRTC/5414/Include/base/strings/utf_string_conversion_utils.h, строка 22 · function

```
bool base::IsValidCodepoint(base_icu::UChar32 code_point)
```

AST · строки 22–30

```
28 Возвращает (code_point >= 0 && code_point < 0xD800) || (code_point >= 0xE000 && code_point <= 0x10FFFF)
```

<a id="sym-1994984"></a>

## base::IsValidCharacter

Source/ThirdParty/WebRTC/5414/Include/base/strings/utf_string_conversion_utils.h, строка 32 · function

```
bool base::IsValidCharacter(base_icu::UChar32 code_point)
```

AST · строки 32–40

```
36 Возвращает (code_point >= 0 && code_point < 0xD800) || (code_point >= 0xE000 && code_point < 0xFDD0) || (code_point > 0xFDEF && code_point <= 0x10FFFF && (code_point & 0xFFFE) != 0xFFFE)
```

<a id="sym-1994985"></a>

## base::ReadUnicodeCharacter

Source/ThirdParty/WebRTC/5414/Include/base/strings/utf_string_conversion_utils.h, строка 51 · prototype

```
BASE_EXPORT bool base::ReadUnicodeCharacter(const char * src,size_t src_len,size_t * char_index,base_icu::UChar32 * code_point_out)
```

Комментарий исходника

```
Reads a UTF-8 stream, placing the next code point into the given output
|*code_point|. |src| represents the entire string to read, and |*char_index|
is the character offset within the string to start reading at. |*char_index|
will be updated to index the last character read, such that incrementing it
(as in a for loop) will take the reader to the next character.

Returns true on success. On false, |*code_point| will be invalid.
```

<a id="sym-1994986"></a>

## base::ReadUnicodeCharacter

Source/ThirdParty/WebRTC/5414/Include/base/strings/utf_string_conversion_utils.h, строка 57 · prototype

```
BASE_EXPORT bool base::ReadUnicodeCharacter(const char16_t * src,size_t src_len,size_t * char_index,base_icu::UChar32 * code_point)
```

Комментарий исходника

```
Reads a UTF-16 character. The usage is the same as the 8-bit version above.
```

<a id="sym-1994987"></a>

## base::ReadUnicodeCharacter

Source/ThirdParty/WebRTC/5414/Include/base/strings/utf_string_conversion_utils.h, строка 64 · prototype

```
BASE_EXPORT bool base::ReadUnicodeCharacter(const wchar_t * src,size_t src_len,size_t * char_index,base_icu::UChar32 * code_point)
```

Комментарий исходника

```
Reads UTF-32 character. The usage is the same as the 8-bit version above.
```

<a id="sym-1994988"></a>

## base::WriteUnicodeCharacter

Source/ThirdParty/WebRTC/5414/Include/base/strings/utf_string_conversion_utils.h, строка 74 · prototype

```
BASE_EXPORT size_t base::WriteUnicodeCharacter(base_icu::UChar32 code_point,std::string * output)
```

Комментарий исходника

```
Appends a UTF-8 character to the given 8-bit string.  Returns the number of
bytes written.
```

<a id="sym-1994989"></a>

## base::WriteUnicodeCharacter

Source/ThirdParty/WebRTC/5414/Include/base/strings/utf_string_conversion_utils.h, строка 79 · prototype

```
BASE_EXPORT size_t base::WriteUnicodeCharacter(base_icu::UChar32 code_point,std::u16string * output)
```

Комментарий исходника

```
Appends the given code point as a UTF-16 character to the given 16-bit
string.  Returns the number of 16-bit values written.
```

<a id="sym-1994990"></a>

## base::WriteUnicodeCharacter

Source/ThirdParty/WebRTC/5414/Include/base/strings/utf_string_conversion_utils.h, строка 85 · function

```
size_t base::WriteUnicodeCharacter(base_icu::UChar32 code_point,std::wstring * output)
```

AST · строки 85–90

```
88 Вызывает output->push_back(static_cast<wchar_t>(code_point))
89 Возвращает 1
```

<a id="sym-1994991"></a>

## base::PrepareForUTF8Output

Source/ThirdParty/WebRTC/5414/Include/base/strings/utf_string_conversion_utils.h, строка 100 · prototype

```
void base::PrepareForUTF8Output(const CHAR * src,size_t src_len,std::string * output)
```

Комментарий исходника

```
Guesses the length of the output in UTF-8 in bytes, clears that output
string, and reserves that amount of space.  We assume that the input
character types are unsigned, which will be true for UTF-16 and -32 on our
systems.
```

<a id="sym-1994992"></a>

## base::PrepareForUTF16Or32Output

Source/ThirdParty/WebRTC/5414/Include/base/strings/utf_string_conversion_utils.h, строка 105 · prototype

```
void base::PrepareForUTF16Or32Output(const char * src,size_t src_len,STRING * output)
```

Комментарий исходника

```
Prepares an output buffer (containing either UTF-16 or -32 data) given some
UTF-8 input that will be converted to it.  See PrepareForUTF8Output().
```

<a id="sym-1994993"></a>

## base::WideToUTF8

Source/ThirdParty/WebRTC/5414/Include/base/strings/utf_string_conversions.h, строка 24 · prototype

```
BASE_EXPORT bool base::WideToUTF8(const wchar_t * src,size_t src_len,std::string * output)
```

Комментарий исходника

```
These convert between UTF-8, -16, and -32 strings. They are potentially slow,
so avoid unnecessary conversions. The low-level versions return a boolean
indicating whether the conversion was 100% valid. In this case, it will still
do the best it can and put the result in the output buffer. The versions that
return strings ignore this error and just return the best conversion
possible.
```

<a id="sym-1994994"></a>

## base::WideToUTF8

Source/ThirdParty/WebRTC/5414/Include/base/strings/utf_string_conversions.h, строка 26 · prototype

```
BASE_EXPORT std::string base::WideToUTF8(WStringPiece wide)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994995"></a>

## base::UTF8ToWide

Source/ThirdParty/WebRTC/5414/Include/base/strings/utf_string_conversions.h, строка 27 · prototype

```
BASE_EXPORT bool base::UTF8ToWide(const char * src,size_t src_len,std::wstring * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994996"></a>

## base::UTF8ToWide

Source/ThirdParty/WebRTC/5414/Include/base/strings/utf_string_conversions.h, строка 29 · prototype

```
BASE_EXPORT std::wstring base::UTF8ToWide(StringPiece utf8)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994997"></a>

## base::WideToUTF16

Source/ThirdParty/WebRTC/5414/Include/base/strings/utf_string_conversions.h, строка 31 · prototype

```
BASE_EXPORT bool base::WideToUTF16(const wchar_t * src,size_t src_len,std::u16string * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994998"></a>

## base::WideToUTF16

Source/ThirdParty/WebRTC/5414/Include/base/strings/utf_string_conversions.h, строка 34 · prototype

```
BASE_EXPORT std::u16string base::WideToUTF16(WStringPiece wide)
```

Реализация для этой записи пока не установлена.

<a id="sym-1994999"></a>

## base::UTF16ToWide

Source/ThirdParty/WebRTC/5414/Include/base/strings/utf_string_conversions.h, строка 35 · prototype

```
BASE_EXPORT bool base::UTF16ToWide(const char16_t * src,size_t src_len,std::wstring * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1995000"></a>

## base::UTF16ToWide

Source/ThirdParty/WebRTC/5414/Include/base/strings/utf_string_conversions.h, строка 38 · prototype

```
BASE_EXPORT std::wstring base::UTF16ToWide(StringPiece16 utf16)
```

Реализация для этой записи пока не установлена.

