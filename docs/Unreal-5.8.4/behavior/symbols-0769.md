# Записи 768001–769000

[По модулям](README.md) · [Предыдущий том](symbols-0768.md) · [Следующий том](symbols-0770.md)

<a id="sym-768001"></a>

## Vdf_VectorSubrangeAccessor::IsBoxed

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorSubrangeAccessor.h, строка 70 · function

```
bool Vdf_VectorSubrangeAccessor::IsBoxed() const
```

AST · строки 70–72

```
71 Возвращает _boxedRanges
```

<a id="sym-768002"></a>

## Vdf_VectorSubrangeAccessor::GetBoxedRanges

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorSubrangeAccessor.h, строка 79 · function

```
const Vdf_BoxedRanges & Vdf_VectorSubrangeAccessor::GetBoxedRanges() const
```

Границы Ctags · строки 79–81

```
80 Возвращает *_boxedRanges
```

<a id="sym-768003"></a>

## Vdf_WeightSlotArray::Vdf_WeightSlotArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/weightedIterator.h, строка 48 · prototype

```
Vdf_WeightSlotArray::Vdf_WeightSlotArray(const Vdf_WeightSlotArray &)
```

Явное объявление · строки 48–48

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-768004"></a>

## Vdf_WeightSlotArray::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/weightedIterator.h, строка 49 · prototype

```
Vdf_WeightSlotArray & Vdf_WeightSlotArray::operator =(const Vdf_WeightSlotArray &)
```

Явное объявление · строки 49–49

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-768005"></a>

## Vdf_WeightSlotArray::Vdf_WeightSlotArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/weightedIterator.h, строка 60 · function

```
Vdf_WeightSlotArray::Vdf_WeightSlotArray()
```

AST · строки 60–63

```
61 Инициализирует — : _begin(nullptr) , _end(nullptr)
63 Пустое тело функции.
```

<a id="sym-768006"></a>

## Vdf_WeightSlotArray::~Vdf_WeightSlotArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/weightedIterator.h, строка 67 · function

```
Vdf_WeightSlotArray::~Vdf_WeightSlotArray()
```

AST · строки 67–71

```
68 Если (_begin != _local)
69   Операция — delete[] _begin
```

<a id="sym-768007"></a>

## Vdf_WeightSlotArray::Allocate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/weightedIterator.h, строка 79 · function

```
void Vdf_WeightSlotArray::Allocate(uint32_t numInputs)
```

AST · строки 79–88

```
80 Если (!TF_VERIFY(!_begin && !_end))
81   Завершает вызов без значения
84 Записывает в _begin значение numInputs > NUM_LOCAL_STORAGE ? new value_type[numInputs] : _local
87 Записывает в _end значение _begin + numInputs
```

<a id="sym-768008"></a>

## Vdf_WeightSlotArray::size

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/weightedIterator.h, строка 92 · function

```
size_t Vdf_WeightSlotArray::size() const
```

AST · строки 92–94

```
93 Возвращает _end - _begin
```

<a id="sym-768009"></a>

## Vdf_WeightSlotArray::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/weightedIterator.h, строка 98 · function

```
iterator Vdf_WeightSlotArray::begin()
```

AST · строки 98–100

```
99 Возвращает _begin
```

<a id="sym-768010"></a>

## Vdf_WeightSlotArray::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/weightedIterator.h, строка 104 · function

```
iterator Vdf_WeightSlotArray::end()
```

AST · строки 104–106

```
105 Возвращает _end
```

<a id="sym-768011"></a>

## Vdf_WeightSlotArray::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/weightedIterator.h, строка 110 · function

```
const_iterator Vdf_WeightSlotArray::begin() const
```

AST · строки 110–112

```
111 Возвращает _begin
```

<a id="sym-768012"></a>

## Vdf_WeightSlotArray::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/weightedIterator.h, строка 116 · function

```
const_iterator Vdf_WeightSlotArray::end() const
```

AST · строки 116–118

```
117 Возвращает _end
```

<a id="sym-768013"></a>

## Vdf_WeightSlotArray::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/weightedIterator.h, строка 122 · function

```
reference Vdf_WeightSlotArray::operator [](size_t slot)
```

Возвращает результат индексирования _begin значением slot. Проверка допустимости индекса внутри оператора [] зависит от типа _begin.

AST · строки 122–124

```
123 Возвращает _begin[slot]
```

<a id="sym-768014"></a>

## Vdf_WeightSlotArray::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/weightedIterator.h, строка 128 · function

```
const_reference Vdf_WeightSlotArray::operator [](size_t slot) const
```

Возвращает результат индексирования _begin значением slot. Проверка допустимости индекса внутри оператора [] зависит от типа _begin.

AST · строки 128–130

```
129 Возвращает _begin[slot]
```

<a id="sym-768015"></a>

## Vdf_WeightSlotArray::AdvanceToNextExplicitIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/weightedIterator.h, строка 135 · prototype

```
int Vdf_WeightSlotArray::AdvanceToNextExplicitIndex(int index)
```

[Разбор связанной реализации](symbols-0769.md#sym-768041)

Комментарий исходника

```
Returns the next index that has a weight at or after \p index.
Updates the currentIndex.
```

<a id="sym-768016"></a>

## VdfWeightedIterator::VdfWeightedIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/weightedIterator.h, строка 170 · function

```
VdfWeightedIterator::VdfWeightedIterator(const VdfContext & context,const TfToken & weightName,Args &&...args)
```

AST · строки 170–177

```
173 Инициализирует — : _iterator(context, std::forward<Args>(args)...)
175 Объявляет — const TfToken *weightNamePtr = &weightName;
176 Вызывает _Init(context, weightNamePtr, weightNamePtr + 1)
```

<a id="sym-768017"></a>

## VdfWeightedIterator::VdfWeightedIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/weightedIterator.h, строка 183 · function

```
VdfWeightedIterator::VdfWeightedIterator(const VdfContext & context,std::initializer_list<TfToken> weightNames,Args &&...args)
```

AST · строки 183–189

```
186 Инициализирует — : _iterator(context, std::forward<Args>(args)...)
188 Вызывает _Init(context, weightNames.begin(), weightNames.end())
```

<a id="sym-768018"></a>

## VdfWeightedIterator::VdfWeightedIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/weightedIterator.h, строка 194 · function

```
VdfWeightedIterator::VdfWeightedIterator(const VdfContext & context,const std::vector<TfToken> & weightNames,Args &&...args)
```

AST · строки 194–202

```
197 Инициализирует — : _iterator(context, std::forward<Args>(args)...)
199 Объявляет — const TfToken *weightNamesBegin = weightNames.data();
200 Объявляет — const TfToken *weightNamesEnd = weightNamesBegin + weightNames.size();
201 Вызывает _Init(context, weightNamesBegin, weightNamesEnd)
```

<a id="sym-768019"></a>

## VdfWeightedIterator::~VdfWeightedIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/weightedIterator.h, строка 206 · prototype

```
VdfWeightedIterator::~VdfWeightedIterator()
```

Явное объявление · строки 206–206

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-768020"></a>

## VdfWeightedIterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/weightedIterator.h, строка 210 · prototype

```
VdfWeightedIterator & VdfWeightedIterator::operator ++()
```

Комментарий исходника

```
Increment operator to point to the next element.
```

<a id="sym-768021"></a>

## VdfWeightedIterator::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/weightedIterator.h, строка 214 · function

```
reference VdfWeightedIterator::operator *() const
```

AST с фрагментами · строки 214–216

```
215 Возвращает _iterator.operator*()
```

<a id="sym-768022"></a>

## VdfWeightedIterator::IsAtEnd

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/weightedIterator.h, строка 220 · function

```
bool VdfWeightedIterator::IsAtEnd() const
```

Возвращает результат _iterator.IsAtEnd без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 220–222

```
221 Возвращает _iterator.IsAtEnd()
```

<a id="sym-768023"></a>

## VdfWeightedIterator::GetCurrentIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/weightedIterator.h, строка 228 · function

```
int VdfWeightedIterator::GetCurrentIndex() const
```

Возвращает результат Vdf_GetIteratorIndex с аргументами _iterator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–230

```
229 Возвращает Vdf_GetIteratorIndex(_iterator)
```

<a id="sym-768024"></a>

## VdfWeightedIterator::AdvanceToEnd

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/weightedIterator.h, строка 234 · function

```
void VdfWeightedIterator::AdvanceToEnd()
```

Передаёт управление _iterator.AdvanceToEnd без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 234–236

```
235 Вызывает _iterator.AdvanceToEnd()
```

<a id="sym-768025"></a>

## VdfWeightedIterator::GetWeight

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/weightedIterator.h, строка 242 · function

```
double VdfWeightedIterator::GetWeight(size_t slot=0,double defWeight=0.0) const
```

AST · строки 242–245

```
243 Вызывает _GetExplicitWeight(slot, &defWeight)
244 Возвращает defWeight
```

<a id="sym-768026"></a>

## VdfWeightedIterator::HasExplicitWeight

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/weightedIterator.h, строка 250 · function

```
bool VdfWeightedIterator::HasExplicitWeight(size_t slot) const
```

AST · строки 250–253

```
251 Объявляет — double ret;
252 Возвращает _GetExplicitWeight(slot, &ret)
```

<a id="sym-768027"></a>

## VdfWeightedIterator::GetExplicitWeight

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/weightedIterator.h, строка 259 · prototype

```
std::pair<bool,double> VdfWeightedIterator::GetExplicitWeight(size_t slot=0,double defWeight=0.0) const
```

[Разбор связанной реализации](symbols-0769.md#sym-768042)

Комментарий исходника

```
Returns a pair (bool, double) indicating whether there is a weight
explicitly present at the given \p slot and giving the weight or the
given default weight as fallback.
```

<a id="sym-768028"></a>

## VdfWeightedIterator::GetNumSlots

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/weightedIterator.h, строка 264 · function

```
size_t VdfWeightedIterator::GetNumSlots() const
```

Возвращает результат _slots.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 264–266

```
265 Возвращает _slots.size()
```

<a id="sym-768029"></a>

## VdfWeightedIterator::GetNumExplicitWeights

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/weightedIterator.h, строка 270 · function

```
size_t VdfWeightedIterator::GetNumExplicitWeights(size_t slot=0) const
```

AST · строки 270–273

```
271 Возвращает (slot < _slots.size()) ? _slots[slot].weights->GetSize() : 0
```

<a id="sym-768030"></a>

## VdfWeightedIterator::VdfWeightedIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/weightedIterator.h, строка 278 · prototype

```
VdfWeightedIterator::VdfWeightedIterator(const VdfWeightedIterator &)
```

Явное объявление · строки 278–278

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-768031"></a>

## VdfWeightedIterator::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/weightedIterator.h, строка 279 · prototype

```
VdfWeightedIterator & VdfWeightedIterator::operator =(const VdfWeightedIterator &)
```

Явное объявление · строки 279–279

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-768032"></a>

## Vdf_GetIteratorIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/weightedIterator.h, строка 282 · function

```
int Vdf_GetIteratorIndex(const VdfWeightedIterator & it)
```

Возвращает результат Vdf_GetIteratorIndex с аргументами it._iterator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 282–284

```
283 Возвращает Vdf_GetIteratorIndex(it._iterator)
```

<a id="sym-768033"></a>

## VdfWeightedIterator::_Init

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/weightedIterator.h, строка 287 · prototype

```
void VdfWeightedIterator::_Init(const VdfContext & context,const TfToken * begin,const TfToken * end)
```

[Разбор связанной реализации](symbols-0769.md#sym-768037)

Комментарий исходника

```
Two constructors above call this shared code upon construction
```

<a id="sym-768034"></a>

## VdfWeightedIterator::_AddWeightsInput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/weightedIterator.h, строка 294 · prototype

```
void VdfWeightedIterator::_AddWeightsInput(Vdf_WeightSlot * slot,const VdfInput * weightInput,const VdfContext & context)
```

[Разбор связанной реализации](symbols-0769.md#sym-768038)

Комментарий исходника

```
Extracts weighted data from weightInput and adds it to our vector
of weight vectors.
```

<a id="sym-768035"></a>

## VdfWeightedIterator::_GetExplicitWeight

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/weightedIterator.h, строка 301 · prototype

```
bool VdfWeightedIterator::_GetExplicitWeight(size_t slot,double * ret) const
```

[Разбор связанной реализации](symbols-0769.md#sym-768043)

Комментарий исходника

```
Returns true and the weigth in *ret if the weight is explicity set for
this slot, otherwise, it returns false.
```

<a id="sym-768036"></a>

## VdfWeightedIterator::_AdvanceIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/weightedIterator.h, строка 311 · prototype

```
void VdfWeightedIterator::_AdvanceIterator()
```

[Разбор связанной реализации](symbols-0769.md#sym-768040)

Комментарий исходника

```
Implements the template parameter specified behavior

The affects mask iterator is advanced to the next explicit weight
only if the template parameter is SkipElementsWithNoWeights.
The currentIndex is always updated.

Advances the current _iterator to the first index where we have
both a weight explicity set and an element set in the mask.
```

<a id="sym-768037"></a>

## VdfWeightedIterator::_Init

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/weightedIterator.h, строка 324 · function

```
void VdfWeightedIterator::_Init(const VdfContext & context,const TfToken * begin,const TfToken * end)
```

AST · строки 324–366

```
330 Если (_iterator.IsAtEnd())
331   Завершает вызов без значения
335 Объявляет — const std::ptrdiff_t numInputs = std::distance(begin, end);
338 Если (numInputs > 0)
339   Вызывает _slots.Allocate(numInputs)
343 Объявляет — Vdf_WeightSlot *slot = _slots.begin();
344 Объявляет — const VdfNode &node = _GetNode(context);
345 Цикл — for (const TfToken *it = begin; it != end; ++it, ++slot)
346   Объявляет — const VdfInput *input = node.GetInput(*it);
347   Если (!input)
348     Вызывает TF_CODING_ERROR( "Can't find input '%s' on node %s", it->GetText(), node.GetDebugName().c_str())
353   Вызывает _AddWeightsInput(slot, input, context)
357 Если (numInputs == 0)
358   Вызывает TF_CODING_ERROR("Weighted Iterator instantiated with no weights.")
359   Завершает вызов без значения
365 Вызывает _AdvanceIterator()
```

<a id="sym-768038"></a>

## VdfWeightedIterator::_AddWeightsInput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/weightedIterator.h, строка 370 · function

```
void VdfWeightedIterator::_AddWeightsInput(Vdf_WeightSlot * slot,const VdfInput * weightInput,const VdfContext & context)
```

AST · строки 370–405

```
376 Если (weightInput && weightInput->GetNumConnections() == 1)
377   Объявляет — const VdfConnection &connection = (*weightInput)[0];
378   Объявляет — const VdfVector &out = _GetRequiredInputValue( context, connection, connection.GetMask());
382   Если (ARCH_LIKELY(out.GetSize() == 1))
387     Записывает в slot->weights значение &out.GetReadAccessor<VdfIndexedWeights>()[0]
388     Записывает в slot->currentIndex значение 0
389     Завершает вызов без значения
392   Вызывает TF_CODING_ERROR("Weight input must have exactly one element (got %zu)", out.GetSize())
396 Иначе
396   Если (weightInput && weightInput->GetNumConnections() > 1)
398     Вызывает TF_CODING_ERROR("Weight connector must have at most one input (got %zu)", weightInput->GetNumConnections())
403 Записывает в slot->weights значение nullptr
404 Записывает в slot->currentIndex значение 0
```

<a id="sym-768039"></a>

## VdfWeightedIterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/weightedIterator.h, строка 409 · function

```
VdfWeightedIterator<IteratorType> & VdfWeightedIterator::operator ++()
```

AST с фрагментами · строки 409–425

```
421 Вызывает _iterator.operator++()
422 Вызывает _AdvanceIterator()
424 Возвращает *this
```

<a id="sym-768040"></a>

## VdfWeightedIterator::_AdvanceIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/weightedIterator.h, строка 429 · function

```
void VdfWeightedIterator::_AdvanceIterator()
```

AST · строки 429–471

```
431 Цикл с условием — while (!_iterator.IsAtEnd())
434   Объявляет — const int currentIndex = Vdf_GetIteratorIndex(_iterator);
435   Объявляет — const int nextExplicitIndex = _slots.AdvanceToNextExplicitIndex(currentIndex);
439   Если (nextExplicitIndex == std::numeric_limits<int>::max())
441     Вызывает _iterator.AdvanceToEnd()
442     Выходит из ближайшего цикла или switch — break;
444   Иначе
444     Если (nextExplicitIndex != currentIndex)
448       Цикл с условием — while (!_iterator.IsAtEnd() && Vdf_GetIteratorIndex(_iterator) < nextExplicitIndex)
450         Операция — ++_iterator
453       Если (_iterator.IsAtEnd() || Vdf_GetIteratorIndex(_iterator) == nextExplicitIndex)
458         Выходит из ближайшего цикла или switch — break;
465     Иначе
468       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-768041"></a>

## Vdf_WeightSlotArray::AdvanceToNextExplicitIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/weightedIterator.h, строка 474 · function

```
int Vdf_WeightSlotArray::AdvanceToNextExplicitIndex(int index)
```

AST · строки 474–504

```
477 Объявляет — int nextExplicitIndex = std::numeric_limits<int>::max();
480 Перебор — for (Vdf_WeightSlot &p : *this)
481   Объявляет — const VdfIndexedWeights *w = p.weights;
484   Если (ARCH_UNLIKELY(!w || p.currentIndex >= w->GetSize()))
485     Переходит к следующей итерации — continue;
488   Вызывает TF_DEV_AXIOM(w)
492   Записывает в p.currentIndex значение w->GetFirstDataIndex(index, p.currentIndex)
493   Если (p.currentIndex < w->GetSize())
496     Объявляет — int wIndexVal = w->GetIndex(p.currentIndex);
497     Если (wIndexVal < nextExplicitIndex)
498       Записывает в nextExplicitIndex значение wIndexVal
503 Возвращает nextExplicitIndex
```

<a id="sym-768042"></a>

## VdfWeightedIterator::GetExplicitWeight

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/weightedIterator.h, строка 508 · function

```
std::pair<bool,double> VdfWeightedIterator::GetExplicitWeight(size_t slot,double defWeight) const
```

AST · строки 508–513

```
511 Объявляет — bool hasExplicitWeight = _GetExplicitWeight(slot, &defWeight);
512 Возвращает std::pair<bool, double>(hasExplicitWeight, defWeight)
```

<a id="sym-768043"></a>

## VdfWeightedIterator::_GetExplicitWeight

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/weightedIterator.h, строка 517 · function

```
bool VdfWeightedIterator::_GetExplicitWeight(size_t slot,double * ret) const
```

AST · строки 517–533

```
520 Вызывает TF_DEV_AXIOM(ret)
522 Если (slot < _slots.size())
523   Объявляет — const Vdf_WeightSlot &p = _slots[slot];
524   Если (p.weights && p.currentIndex < p.weights->GetSize() && p.weights->GetIndex(p.currentIndex) == Vdf_GetIteratorIndex(_iterator))
528     Записывает в *ret значение p.weights->GetData(p.currentIndex)
529     Возвращает true
532 Возвращает false
```

<a id="sym-768044"></a>

## PXR_BOOST_NAMESPACE::python::arg_from_python::arg_from_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/arg_from_python.hpp, строка 31 · prototype

```
PXR_BOOST_NAMESPACE::python::arg_from_python::arg_from_python(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-768045"></a>

## PXR_BOOST_NAMESPACE::python::arg_from_python::arg_from_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/arg_from_python.hpp, строка 40 · function

```
PXR_BOOST_NAMESPACE::python::arg_from_python::arg_from_python(PyObject * p)
```

AST · строки 40–40

```
40 Инициализирует — : m_source(p)
40 Пустое тело функции.
```

<a id="sym-768046"></a>

## PXR_BOOST_NAMESPACE::python::arg_from_python::convertible

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/arg_from_python.hpp, строка 41 · function

```
bool PXR_BOOST_NAMESPACE::python::arg_from_python::convertible() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 41–41

```
41 Возвращает true
```

<a id="sym-768047"></a>

## PXR_BOOST_NAMESPACE::python::arg_from_python::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/arg_from_python.hpp, строка 42 · function

```
PyObject * PXR_BOOST_NAMESPACE::python::arg_from_python::operator ()() const
```

AST · строки 42–42

```
42 Возвращает m_source
```

<a id="sym-768048"></a>

## PXR_BOOST_NAMESPACE::python::arg_from_python::arg_from_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/arg_from_python.hpp, строка 52 · function

```
PXR_BOOST_NAMESPACE::python::arg_from_python::arg_from_python(PyObject * p)
```

AST · строки 52–52

```
52 Инициализирует — : m_source(p)
52 Пустое тело функции.
```

<a id="sym-768049"></a>

## PXR_BOOST_NAMESPACE::python::arg_from_python::convertible

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/arg_from_python.hpp, строка 53 · function

```
bool PXR_BOOST_NAMESPACE::python::arg_from_python::convertible() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 53–53

```
53 Возвращает true
```

<a id="sym-768050"></a>

## PXR_BOOST_NAMESPACE::python::arg_from_python::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/arg_from_python.hpp, строка 54 · function

```
PyObject * const & PXR_BOOST_NAMESPACE::python::arg_from_python::operator ()() const
```

Границы Ctags · строки 54–54

```
54 Возвращает m_source
```

<a id="sym-768051"></a>

## PXR_BOOST_NAMESPACE::python::arg_from_python::arg_from_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/arg_from_python.hpp, строка 63 · function

```
PXR_BOOST_NAMESPACE::python::arg_from_python::arg_from_python(PyObject * source)
```

AST · строки 63–66

```
64 Инициализирует — : base(source)
65 Пустое тело функции.
```

<a id="sym-768052"></a>

## PXR_BOOST_NAMESPACE::python::detail::keywords_base::range

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/args.hpp, строка 42 · function

```
keyword_range PXR_BOOST_NAMESPACE::python::detail::keywords_base::range() const
```

Возвращает результат keyword_range с аргументами elements, elements + nkeywords. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает keyword_range(elements, elements + nkeywords)
```

<a id="sym-768053"></a>

## PXR_BOOST_NAMESPACE::python::detail::keywords_base::operator ,

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/args.hpp, строка 50 · prototype

```
keywords<nkeywords+1> PXR_BOOST_NAMESPACE::python::detail::keywords_base::operator ,(python::arg const & k) const
```

[Разбор связанной реализации](symbols-0769.md#sym-768060)

<a id="sym-768054"></a>

## PXR_BOOST_NAMESPACE::python::detail::keywords_base::operator ,

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/args.hpp, строка 53 · prototype

```
keywords<nkeywords+1> PXR_BOOST_NAMESPACE::python::detail::keywords_base::operator ,(char const * name) const
```

[Разбор связанной реализации](symbols-0769.md#sym-768061)

<a id="sym-768055"></a>

## PXR_BOOST_NAMESPACE::python::detail::keywords_base::set_elements

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/args.hpp, строка 56 · function

```
void PXR_BOOST_NAMESPACE::python::detail::keywords_base::set_elements(Name...name)
```

AST · строки 56–62

```
58 Операция — static_assert(sizeof...(Name) == nkeywords, "Must supply all keywords");
60 Объявляет — size_t i = 0;
61 Операция — ([this, &i](char const* n) { elements[i++].name = n; }(name), ...)
```

<a id="sym-768056"></a>

## PXR_BOOST_NAMESPACE::python::detail::keywords_base::set_elements::__anonf1a03d1a0102

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/args.hpp, строка 61 · function

```
PXR_BOOST_NAMESPACE::python::detail::keywords_base::set_elements::__anonf1a03d1a0102(char const* n)
```

Лямбда AST · строки 61–61

```
61 Захват лямбды — [this, &i]
61 Записывает в elements[i++].name значение n
```

<a id="sym-768057"></a>

## PXR_BOOST_NAMESPACE::python::detail::keywords::keywords

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/args.hpp, строка 73 · function

```
PXR_BOOST_NAMESPACE::python::detail::keywords::keywords(char const * name)
```

AST · строки 73–76

```
75 Записывает в elements[0].name значение name
```

<a id="sym-768058"></a>

## PXR_BOOST_NAMESPACE::python::detail::keywords::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/args.hpp, строка 79 · function

```
python::arg & PXR_BOOST_NAMESPACE::python::detail::keywords::operator =(T const & value)
```

Границы Ctags · строки 79–84

```
81 Объявляет — object z(value);
82 Записывает в elements[0].default_value значение handle<>(python::borrowed(object(value).ptr()))
83 Возвращает *this
```

<a id="sym-768059"></a>

## PXR_BOOST_NAMESPACE::python::detail::keywords::operator detail::keyword const&

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/args.hpp, строка 86 · function

```
PXR_BOOST_NAMESPACE::python::detail::keywords::operator detail::keyword const&() const
```

Возвращает результат индексирования elements значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа elements.

Границы Ctags · строки 86–89

```
88 Возвращает elements[0]
```

<a id="sym-768060"></a>

## PXR_BOOST_NAMESPACE::python::detail::keywords_base::operator ,

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/args.hpp, строка 95 · function

```
keywords<nkeywords+1> PXR_BOOST_NAMESPACE::python::detail::keywords_base::operator ,(python::arg const & k) const
```

AST · строки 95–102

```
97 Объявляет — keywords<nkeywords> const& l = *static_cast<keywords<nkeywords> const*>(this);
98 Объявляет — python::detail::keywords<nkeywords+1> res;
99 Вызывает std::copy(l.elements, l.elements+nkeywords, res.elements)
100 Записывает в res.elements[nkeywords] значение k.elements[0]
101 Возвращает res
```

<a id="sym-768061"></a>

## PXR_BOOST_NAMESPACE::python::detail::keywords_base::operator ,

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/args.hpp, строка 107 · function

```
keywords<nkeywords+1> PXR_BOOST_NAMESPACE::python::detail::keywords_base::operator ,(char const * name) const
```

AST с фрагментами · строки 107–110

```
109 Возвращает this->operator,(python::arg(name))
```

<a id="sym-768062"></a>

## PXR_BOOST_NAMESPACE::python::args

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/args.hpp, строка 136 · function

```
detail::keywords<1> PXR_BOOST_NAMESPACE::python::args(char const * name)
```

AST · строки 136–139

```
138 Возвращает detail::keywords<1>(name)
```

<a id="sym-768063"></a>

## PXR_BOOST_NAMESPACE::python::args

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/args.hpp, строка 142 · function

```
detail::keywords<sizeof...(Name)> PXR_BOOST_NAMESPACE::python::args(Name...name)
```

AST · строки 142–151

```
144 Операция — static_assert( (std::is_convertible_v<Name, char const*> && ...), "Arguments must be char const*");
148 Объявляет — detail::keywords<sizeof...(Name)> result;
149 Вызывает result.set_elements(name...)
150 Возвращает result
```

<a id="sym-768064"></a>

## PXR_BOOST_NAMESPACE::python::detail::keyword::keyword

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/args_fwd.hpp, строка 28 · function

```
PXR_BOOST_NAMESPACE::python::detail::keyword::keyword(char const * name_=0)
```

AST · строки 28–30

```
29 Инициализирует — : name(name_)
30 Пустое тело функции.
```

<a id="sym-768065"></a>

## PXR_BOOST_NAMESPACE::python::detail::keywords::range

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/args_fwd.hpp, строка 44 · function

```
keyword_range PXR_BOOST_NAMESPACE::python::detail::keywords::range()
```

Возвращает результат keyword_range без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает keyword_range()
```

<a id="sym-768066"></a>

## PXR_BOOST_NAMESPACE::python::back_reference::back_reference

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/back_reference.hpp, строка 32 · prototype

```
PXR_BOOST_NAMESPACE::python::back_reference::back_reference(PyObject *,T)
```

[Разбор связанной реализации](symbols-0769.md#sym-768069)

<a id="sym-768067"></a>

## PXR_BOOST_NAMESPACE::python::back_reference::source

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/back_reference.hpp, строка 33 · prototype

```
source_t const & PXR_BOOST_NAMESPACE::python::back_reference::source() const
```

Реализация для этой записи пока не установлена.

<a id="sym-768068"></a>

## PXR_BOOST_NAMESPACE::python::back_reference::get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/back_reference.hpp, строка 34 · prototype

```
T PXR_BOOST_NAMESPACE::python::back_reference::get() const
```

[Разбор связанной реализации](symbols-0769.md#sym-768071)

<a id="sym-768069"></a>

## PXR_BOOST_NAMESPACE::python::back_reference::back_reference

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/back_reference.hpp, строка 59 · function

```
PXR_BOOST_NAMESPACE::python::back_reference::back_reference(PyObject * p,T x)
```

AST · строки 59–63

```
60 Инициализирует — : m_source(detail::borrowed_reference(p)) , m_value(x)
62 Пустое тело функции.
```

<a id="sym-768070"></a>

## PXR_BOOST_NAMESPACE::python::back_reference::source

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/back_reference.hpp, строка 66 · function

```
back_reference<T>::source_t const & PXR_BOOST_NAMESPACE::python::back_reference::source() const
```

Границы Ctags · строки 66–69

```
68 Возвращает m_source
```

<a id="sym-768071"></a>

## PXR_BOOST_NAMESPACE::python::back_reference::get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/back_reference.hpp, строка 72 · function

```
T PXR_BOOST_NAMESPACE::python::back_reference::get() const
```

AST · строки 72–75

```
74 Возвращает m_value
```

<a id="sym-768072"></a>

## PXR_BOOST_NAMESPACE::python::borrowed

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/borrowed.hpp, строка 22 · function

```
python::detail::borrowed<T> * PXR_BOOST_NAMESPACE::python::borrowed(T * p)
```

AST · строки 22–25

```
24 Возвращает (detail::borrowed<T>*)p
```

<a id="sym-768073"></a>

## PXR_BOOST_NAMESPACE::python::call

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/call.hpp, строка 28 · function

```
detail::returnable<R>::type PXR_BOOST_NAMESPACE::python::call(PyObject * callable,A const &...a)
```

AST · строки 28–46

```
30 Объявляет — PyObject* const result = PyObject_CallFunctionObjArgs( callable , converter::arg_to_python<A>(a).get()... , NULL );
44 Объявляет — converter::return_from_python<R> converter;
45 Возвращает converter(result)
```

<a id="sym-768074"></a>

## PXR_BOOST_NAMESPACE::python::call_method

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/call_method.hpp, строка 27 · function

```
detail::returnable<R>::type PXR_BOOST_NAMESPACE::python::call_method(PyObject * self,char const * name,A const &...a)
```

AST · строки 27–45

```
29 Объявляет — PyObject* const result = PyObject_CallMethodObjArgs( self , handle<>(PyUnicode_FromString(name)).get() , converter::arg_to_python<A>(a).get()... , NULL);
43 Объявляет — converter::return_from_python<R> converter;
44 Возвращает converter(result)
```

<a id="sym-768075"></a>

## PXR_BOOST_NAMESPACE::python::detail::upcast_impl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/cast.hpp, строка 27 · prototype

```
Target * PXR_BOOST_NAMESPACE::python::detail::upcast_impl(Source *,Target *)
```

[Разбор связанной реализации](symbols-0769.md#sym-768083)

<a id="sym-768076"></a>

## PXR_BOOST_NAMESPACE::python::detail::upcast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/cast.hpp, строка 30 · function

```
Target * PXR_BOOST_NAMESPACE::python::detail::upcast(Source * p,yes_convertible,no_convertible,Target *)
```

AST · строки 30–33

```
32 Возвращает p
```

<a id="sym-768077"></a>

## PXR_BOOST_NAMESPACE::python::detail::upcast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/cast.hpp, строка 36 · function

```
Target * PXR_BOOST_NAMESPACE::python::detail::upcast(Source * p,no_convertible,no_convertible,Target *)
```

AST · строки 36–41

```
38 Операция — typedef typename base_type_traits<Source>::type base;
40 Возвращает detail::upcast_impl((base*)p, (Target*)0)
```

<a id="sym-768078"></a>

## PXR_BOOST_NAMESPACE::python::detail::upcaster::execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/cast.hpp, строка 47 · function

```
T * PXR_BOOST_NAMESPACE::python::detail::upcaster::execute(T * x,T *)
```

AST · строки 47–47

```
47 Возвращает x
```

<a id="sym-768079"></a>

## PXR_BOOST_NAMESPACE::python::detail::upcaster::execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/cast.hpp, строка 54 · function

```
Target * PXR_BOOST_NAMESPACE::python::detail::upcaster::execute(Source * x,Target *)
```

AST · строки 54–60

```
56 Возвращает detail::upcast( x, detail::convertible<Target*>::check(x) , detail::convertible<Source*>::check((Target*)0) , (Target*)0)
```

<a id="sym-768080"></a>

## PXR_BOOST_NAMESPACE::python::detail::downcast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/cast.hpp, строка 65 · function

```
Target * PXR_BOOST_NAMESPACE::python::detail::downcast(Source * p,yes_convertible)
```

AST · строки 65–68

```
67 Возвращает static_cast<Target*>(p)
```

<a id="sym-768081"></a>

## PXR_BOOST_NAMESPACE::python::detail::downcast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/cast.hpp, строка 71 · function

```
Target * PXR_BOOST_NAMESPACE::python::detail::downcast(Source * p,no_convertible,type<Target> * =0)
```

AST · строки 71–75

```
73 Операция — typedef typename base_type_traits<Source>::type base;
74 Возвращает (Target*)detail::downcast<base>(p, convertible<Source*>::check((base*)0))
```

<a id="sym-768082"></a>

## PXR_BOOST_NAMESPACE::python::detail::assert_castable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/cast.hpp, строка 78 · function

```
void PXR_BOOST_NAMESPACE::python::detail::assert_castable(type<T> * =0)
```

Границы Ctags с фрагментами · строки 78–81

```
80 Объявляет — [[maybe_unused]] typedef char must_be_a_complete_type[sizeof(T)];
```

<a id="sym-768083"></a>

## PXR_BOOST_NAMESPACE::python::detail::upcast_impl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/cast.hpp, строка 84 · function

```
Target * PXR_BOOST_NAMESPACE::python::detail::upcast_impl(Source * x,Target *)
```

AST · строки 84–91

```
86 Операция — typedef typename detail::add_cv<Source>::type src_t;
87 Операция — typedef typename detail::add_cv<Target>::type target_t;
88 Объявляет — bool const same = detail::is_same<src_t,target_t>::value;
90 Возвращает detail::upcaster<same>::execute(x, (Target*)0)
```

<a id="sym-768084"></a>

## PXR_BOOST_NAMESPACE::python::upcast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/cast.hpp, строка 95 · function

```
Target * PXR_BOOST_NAMESPACE::python::upcast(Source * x,Target * =0)
```

AST · строки 95–101

```
97 Вызывает detail::assert_castable<Source>()
98 Вызывает detail::assert_castable<Target>()
99 Возвращает detail::upcast_impl(x, (Target*)0)
```

<a id="sym-768085"></a>

## PXR_BOOST_NAMESPACE::python::downcast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/cast.hpp, строка 104 · function

```
Target * PXR_BOOST_NAMESPACE::python::downcast(Source * x,Target * =0)
```

AST · строки 104–109

```
106 Вызывает detail::assert_castable<Source>()
107 Вызывает detail::assert_castable<Target>()
108 Возвращает detail::downcast<Target>(x, detail::convertible<Source*>::check((Target*)0))
```

<a id="sym-768086"></a>

## PXR_BOOST_NAMESPACE::python::detail::error::not_a_derived_class_member

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/class.hpp, строка 90 · function

```
void PXR_BOOST_NAMESPACE::python::detail::error::not_a_derived_class_member(Default)
```

AST · строки 90–90

```
90 Пустое тело функции.
```

<a id="sym-768087"></a>

## PXR_BOOST_NAMESPACE::python::detail::error::virtual_function_default::must_be_derived_class_member

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/class.hpp, строка 97 · function

```
void PXR_BOOST_NAMESPACE::python::detail::error::virtual_function_default::must_be_derived_class_member(Default const &)
```

AST с фрагментами · строки 97–103

```
101 Объявляет — [[maybe_unused]] typedef typename assertion<detail::is_member_function_pointer<Fn> >::failed test2;
102 Вызывает not_a_derived_class_member<Default>(Fn())
```

<a id="sym-768088"></a>

## PXR_BOOST_NAMESPACE::python::class_::id_vector::id_vector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/class.hpp, строка 132 · function

```
PXR_BOOST_NAMESPACE::python::class_::id_vector::id_vector()
```

AST · строки 132–139

```
135 Записывает в ids[0] значение detail::unwrap_type_id((W*)0, (W*)0)
138 Вызывает insert_bases(std::make_index_sequence<detail::mpl2::size<bases>::value>())
```

<a id="sym-768089"></a>

## PXR_BOOST_NAMESPACE::python::class_::id_vector::insert_bases

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/class.hpp, строка 142 · function

```
void PXR_BOOST_NAMESPACE::python::class_::id_vector::insert_bases(std::index_sequence<I...>)
```

AST · строки 142–145

```
144 Операция — ((ids[I+1] = type_id<typename detail::mpl2::at_c<bases, I>::type>()), ...)
```

<a id="sym-768090"></a>

## PXR_BOOST_NAMESPACE::python::class_::class_

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/class.hpp, строка 156 · prototype

```
PXR_BOOST_NAMESPACE::python::class_::class_(char const * name,char const * doc=0)
```

[Разбор связанной реализации](symbols-0769.md#sym-768130)

Комментарий исходника

```
Construct with the class name, with or without docstring, and default __init__() function
```

<a id="sym-768091"></a>

## PXR_BOOST_NAMESPACE::python::class_::class_

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/class.hpp, строка 159 · prototype

```
PXR_BOOST_NAMESPACE::python::class_::class_(char const * name,no_init_t)
```

[Разбор связанной реализации](symbols-0769.md#sym-768131)

Комментарий исходника

```
Construct with class name, no docstring, and an uncallable __init__ function
```

<a id="sym-768092"></a>

## PXR_BOOST_NAMESPACE::python::class_::class_

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/class.hpp, строка 162 · prototype

```
PXR_BOOST_NAMESPACE::python::class_::class_(char const * name,char const * doc,no_init_t)
```

[Разбор связанной реализации](symbols-0769.md#sym-768132)

Комментарий исходника

```
Construct with class name, docstring, and an uncallable __init__ function
```

<a id="sym-768093"></a>

## PXR_BOOST_NAMESPACE::python::class_::class_

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/class.hpp, строка 166 · function

```
PXR_BOOST_NAMESPACE::python::class_::class_(char const * name,init_base<DerivedT> const & i)
```

AST · строки 166–170

```
167 Инициализирует — : base(name, id_vector::size, id_vector().ids)
169 Вызывает this->initialize(i)
```

<a id="sym-768094"></a>

## PXR_BOOST_NAMESPACE::python::class_::class_

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/class.hpp, строка 174 · function

```
PXR_BOOST_NAMESPACE::python::class_::class_(char const * name,char const * doc,init_base<DerivedT> const & i)
```

AST · строки 174–178

```
175 Инициализирует — : base(name, id_vector::size, id_vector().ids, doc)
177 Вызывает this->initialize(i)
```

<a id="sym-768095"></a>

## PXR_BOOST_NAMESPACE::python::class_::def

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/class.hpp, строка 184 · function

```
self & PXR_BOOST_NAMESPACE::python::class_::def(def_visitor<Derived> const & visitor)
```

Границы Ctags · строки 184–188

```
186 Вызывает visitor.visit(*this)
187 Возвращает *this
```

<a id="sym-768096"></a>

## PXR_BOOST_NAMESPACE::python::class_::def

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/class.hpp, строка 194 · function

```
self & PXR_BOOST_NAMESPACE::python::class_::def(char const * name,F f)
```

Границы Ctags · строки 194–200

```
196 Вызывает this->def_impl( detail::unwrap_wrapper((W*)0) , name, f, detail::def_helper<char const*>(0), &f)
199 Возвращает *this
```

<a id="sym-768097"></a>

## PXR_BOOST_NAMESPACE::python::class_::def

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/class.hpp, строка 203 · function

```
self & PXR_BOOST_NAMESPACE::python::class_::def(char const * name,A1 a1,A2 const & a2)
```

Границы Ctags · строки 203–207

```
205 Вызывает this->def_maybe_overloads(name, a1, a2, &a2)
206 Возвращает *this
```

<a id="sym-768098"></a>

## PXR_BOOST_NAMESPACE::python::class_::def

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/class.hpp, строка 210 · function

```
self & PXR_BOOST_NAMESPACE::python::class_::def(char const * name,Fn fn,A1 const & a1,A2 const & a2)
```

Границы Ctags · строки 210–223

```
216 Вызывает this->def_impl( detail::unwrap_wrapper((W*)0) , name, fn , detail::def_helper<A1,A2>(a1,a2) , &fn)
222 Возвращает *this
```

<a id="sym-768099"></a>

## PXR_BOOST_NAMESPACE::python::class_::def

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/class.hpp, строка 226 · function

```
self & PXR_BOOST_NAMESPACE::python::class_::def(char const * name,Fn fn,A1 const & a1,A2 const & a2,A3 const & a3)
```

Границы Ctags · строки 226–235

```
228 Вызывает this->def_impl( detail::unwrap_wrapper((W*)0) , name, fn , detail::def_helper<A1,A2,A3>(a1,a2,a3) , &fn)
234 Возвращает *this
```

<a id="sym-768100"></a>

## PXR_BOOST_NAMESPACE::python::class_::def_readonly

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/class.hpp, строка 241 · function

```
self & PXR_BOOST_NAMESPACE::python::class_::def_readonly(char const * name,D const & d,char const * doc=0)
```

Возвращает результат this->def_readonly_impl с аргументами name, d, doc. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 241–244

```
243 Возвращает this->def_readonly_impl(name, d, doc)
```

<a id="sym-768101"></a>

## PXR_BOOST_NAMESPACE::python::class_::def_readwrite

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/class.hpp, строка 247 · function

```
self & PXR_BOOST_NAMESPACE::python::class_::def_readwrite(char const * name,D const & d,char const * doc=0)
```

Возвращает результат this->def_readwrite_impl с аргументами name, d, doc. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 247–250

```
249 Возвращает this->def_readwrite_impl(name, d, doc)
```

<a id="sym-768102"></a>

## PXR_BOOST_NAMESPACE::python::class_::def_readonly

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/class.hpp, строка 253 · function

```
self & PXR_BOOST_NAMESPACE::python::class_::def_readonly(char const * name,D & d,char const * doc=0)
```

Возвращает результат this->def_readonly_impl с аргументами name, d, doc. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 253–256

```
255 Возвращает this->def_readonly_impl(name, d, doc)
```

<a id="sym-768103"></a>

## PXR_BOOST_NAMESPACE::python::class_::def_readwrite

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/class.hpp, строка 259 · function

```
self & PXR_BOOST_NAMESPACE::python::class_::def_readwrite(char const * name,D & d,char const * doc=0)
```

Возвращает результат this->def_readwrite_impl с аргументами name, d, doc. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 259–262

```
261 Возвращает this->def_readwrite_impl(name, d, doc)
```

<a id="sym-768104"></a>

## PXR_BOOST_NAMESPACE::python::class_::add_property

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/class.hpp, строка 266 · function

```
self & PXR_BOOST_NAMESPACE::python::class_::add_property(char const * name,Get fget,char const * docstr=0)
```

Границы Ctags · строки 266–270

```
268 Вызывает base::add_property(name, this->make_getter(fget), docstr)
269 Возвращает *this
```

<a id="sym-768105"></a>

## PXR_BOOST_NAMESPACE::python::class_::add_property

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/class.hpp, строка 273 · function

```
self & PXR_BOOST_NAMESPACE::python::class_::add_property(char const * name,Get fget,Set fset,char const * docstr=0)
```

Границы Ctags · строки 273–278

```
275 Вызывает base::add_property( name, this->make_getter(fget), this->make_setter(fset), docstr)
277 Возвращает *this
```

<a id="sym-768106"></a>

## PXR_BOOST_NAMESPACE::python::class_::add_static_property

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/class.hpp, строка 281 · function

```
self & PXR_BOOST_NAMESPACE::python::class_::add_static_property(char const * name,Get fget)
```

Границы Ctags · строки 281–285

```
283 Вызывает base::add_static_property(name, object(fget))
284 Возвращает *this
```

<a id="sym-768107"></a>

## PXR_BOOST_NAMESPACE::python::class_::add_static_property

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/class.hpp, строка 288 · function

```
self & PXR_BOOST_NAMESPACE::python::class_::add_static_property(char const * name,Get fget,Set fset)
```

Границы Ctags · строки 288–292

```
290 Вызывает base::add_static_property(name, object(fget), object(fset))
291 Возвращает *this
```

<a id="sym-768108"></a>

## PXR_BOOST_NAMESPACE::python::class_::setattr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/class.hpp, строка 295 · function

```
self & PXR_BOOST_NAMESPACE::python::class_::setattr(char const * name,U const & x)
```

Границы Ctags · строки 295–299

```
297 Вызывает this->base::setattr(name, object(x))
298 Возвращает *this
```

<a id="sym-768109"></a>

## PXR_BOOST_NAMESPACE::python::class_::def_pickle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/class.hpp, строка 303 · function

```
self & PXR_BOOST_NAMESPACE::python::class_::def_pickle(PickleSuiteType const & x)
```

Границы Ctags · строки 303–313

```
305 Вызывает error_messages::must_be_derived_from_pickle_suite(x)
306 Вызывает detail::pickle_suite_finalize<PickleSuiteType>::register_( *this, &PickleSuiteType::getinitargs, &PickleSuiteType::getstate, &PickleSuiteType::setstate, PickleSuiteType::getstate_manages_dict())
312 Возвращает *this
```

<a id="sym-768110"></a>

## PXR_BOOST_NAMESPACE::python::class_::enable_pickling

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/class.hpp, строка 315 · function

```
self & PXR_BOOST_NAMESPACE::python::class_::enable_pickling()
```

Границы Ctags · строки 315–319

```
317 Вызывает this->base::enable_pickling_(false)
318 Возвращает *this
```

<a id="sym-768111"></a>

## PXR_BOOST_NAMESPACE::python::class_::staticmethod

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/class.hpp, строка 321 · function

```
self & PXR_BOOST_NAMESPACE::python::class_::staticmethod(char const * name)
```

Границы Ctags · строки 321–325

```
323 Вызывает this->make_method_static(name)
324 Возвращает *this
```

<a id="sym-768112"></a>

## PXR_BOOST_NAMESPACE::python::class_::make_getter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/class.hpp, строка 336 · function

```
object PXR_BOOST_NAMESPACE::python::class_::make_getter(F f)
```

AST · строки 336–344

```
338 Операция — typedef typename api::is_object_operators<F>::type is_obj_or_proxy;
340 Возвращает this->make_fn_impl( detail::unwrap_wrapper((W*)0) , f, is_obj_or_proxy(), (char*)0, detail::is_data_member_pointer<F>() )
```

<a id="sym-768113"></a>

## PXR_BOOST_NAMESPACE::python::class_::make_setter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/class.hpp, строка 347 · function

```
object PXR_BOOST_NAMESPACE::python::class_::make_setter(F f)
```

AST · строки 347–355

```
349 Операция — typedef typename api::is_object_operators<F>::type is_obj_or_proxy;
351 Возвращает this->make_fn_impl( detail::unwrap_wrapper((W*)0) , f, is_obj_or_proxy(), (int*)0, detail::is_data_member_pointer<F>() )
```

<a id="sym-768114"></a>

## PXR_BOOST_NAMESPACE::python::class_::make_fn_impl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/class.hpp, строка 358 · function

```
object PXR_BOOST_NAMESPACE::python::class_::make_fn_impl(T *,F const & f,detail::mpl2::false_,void *,detail::mpl2::false_)
```

AST · строки 358–361

```
360 Возвращает python::make_function(f, default_call_policies(), detail::get_signature(f, (T*)0))
```

<a id="sym-768115"></a>

## PXR_BOOST_NAMESPACE::python::class_::make_fn_impl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/class.hpp, строка 364 · function

```
object PXR_BOOST_NAMESPACE::python::class_::make_fn_impl(T *,D B::* pm_,detail::mpl2::false_,char *,detail::mpl2::true_)
```

AST · строки 364–368

```
366 Объявляет — D T::*pm = pm_;
367 Возвращает python::make_getter(pm)
```

<a id="sym-768116"></a>

## PXR_BOOST_NAMESPACE::python::class_::make_fn_impl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/class.hpp, строка 371 · function

```
object PXR_BOOST_NAMESPACE::python::class_::make_fn_impl(T *,D B::* pm_,detail::mpl2::false_,int *,detail::mpl2::true_)
```

AST · строки 371–375

```
373 Объявляет — D T::*pm = pm_;
374 Возвращает python::make_setter(pm)
```

<a id="sym-768117"></a>

## PXR_BOOST_NAMESPACE::python::class_::make_fn_impl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/class.hpp, строка 378 · function

```
object PXR_BOOST_NAMESPACE::python::class_::make_fn_impl(T *,F const & x,detail::mpl2::true_,void *,detail::mpl2::false_)
```

AST · строки 378–381

```
380 Возвращает x
```

<a id="sym-768118"></a>

## PXR_BOOST_NAMESPACE::python::class_::def_readonly_impl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/class.hpp, строка 385 · function

```
self & PXR_BOOST_NAMESPACE::python::class_::def_readonly_impl(char const * name,D B::* pm_,char const * doc)
```

Возвращает результат this->add_property с аргументами name, pm_, doc. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 385–389

```
388 Возвращает this->add_property(name, pm_, doc)
```

<a id="sym-768119"></a>

## PXR_BOOST_NAMESPACE::python::class_::def_readwrite_impl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/class.hpp, строка 392 · function

```
self & PXR_BOOST_NAMESPACE::python::class_::def_readwrite_impl(char const * name,D B::* pm_,char const * doc)
```

Возвращает результат this->add_property с аргументами name, pm_, pm_, doc. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 392–396

```
395 Возвращает this->add_property(name, pm_, pm_, doc)
```

<a id="sym-768120"></a>

## PXR_BOOST_NAMESPACE::python::class_::def_readonly_impl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/class.hpp, строка 399 · function

```
self & PXR_BOOST_NAMESPACE::python::class_::def_readonly_impl(char const * name,D & d,char const *)
```

Границы Ctags · строки 399–403

```
402 Возвращает this->add_static_property(name, python::make_getter(d))
```

<a id="sym-768121"></a>

## PXR_BOOST_NAMESPACE::python::class_::def_readwrite_impl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/class.hpp, строка 406 · function

```
self & PXR_BOOST_NAMESPACE::python::class_::def_readwrite_impl(char const * name,D & d,char const *)
```

Границы Ctags · строки 406–410

```
409 Возвращает this->add_static_property(name, python::make_getter(d), python::make_setter(d))
```

<a id="sym-768122"></a>

## PXR_BOOST_NAMESPACE::python::class_::initialize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/class.hpp, строка 413 · function

```
void PXR_BOOST_NAMESPACE::python::class_::initialize(DefVisitor const & i)
```

AST · строки 413–421

```
415 Вызывает metadata::register_()
417 Операция — typedef typename metadata::holder holder;
418 Вызывает this->set_instance_size( objects::additional_instance_size<holder>::value )
420 Вызывает this->def(i)
```

<a id="sym-768123"></a>

## PXR_BOOST_NAMESPACE::python::class_::initialize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/class.hpp, строка 423 · function

```
void PXR_BOOST_NAMESPACE::python::class_::initialize(no_init_t)
```

AST · строки 423–427

```
425 Вызывает metadata::register_()
426 Вызывает this->def_no_init()
```

<a id="sym-768124"></a>

## PXR_BOOST_NAMESPACE::python::class_::def_impl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/class.hpp, строка 435 · function

```
void PXR_BOOST_NAMESPACE::python::class_::def_impl(T *,char const * name,LeafVisitor,Helper const & helper,def_visitor<Visitor> const * v)
```

Передаёт управление v->visit с аргументами *this, name, helper. Сам вызов записан как отдельная инструкция.

AST · строки 435–444

```
443 Вызывает v->visit(*this, name, helper)
```

<a id="sym-768125"></a>

## PXR_BOOST_NAMESPACE::python::class_::def_impl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/class.hpp, строка 447 · function

```
void PXR_BOOST_NAMESPACE::python::class_::def_impl(T *,char const * name,Fn fn,Helper const & helper,...)
```

AST · строки 447–468

```
455 Вызывает objects::add_to_namespace( *this , name , make_function( fn , helper.policies() , helper.keywords() , detail::get_signature(fn, (T*)0) ) , helper.doc() )
467 Вызывает this->def_default(name, fn, helper, detail::mpl2::bool_<Helper::has_default_implementation>())
```

<a id="sym-768126"></a>

## PXR_BOOST_NAMESPACE::python::class_::def_default

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/class.hpp, строка 478 · function

```
void PXR_BOOST_NAMESPACE::python::class_::def_default(char const * name,Fn,Helper const & helper,detail::mpl2::bool_<true>)
```

AST · строки 478–492

```
484 Вызывает detail::error::virtual_function_default<W,Fn>::must_be_derived_class_member( helper.default_implementation())
487 Вызывает objects::add_to_namespace( *this, name, make_function( helper.default_implementation(), helper.policies(), helper.keywords()) )
```

<a id="sym-768127"></a>

## PXR_BOOST_NAMESPACE::python::class_::def_default

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/class.hpp, строка 495 · function

```
void PXR_BOOST_NAMESPACE::python::class_::def_default(char const *,Fn,Helper const &,detail::mpl2::bool_<false>)
```

AST · строки 495–496

```
496 Пустое тело функции.
```

<a id="sym-768128"></a>

## PXR_BOOST_NAMESPACE::python::class_::def_maybe_overloads

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/class.hpp, строка 507 · function

```
void PXR_BOOST_NAMESPACE::python::class_::def_maybe_overloads(char const * name,SigT sig,OverloadsT const & overloads,detail::overloads_base const *)
```

AST · строки 507–518

```
516 Вызывает detail::define_with_defaults( name, overloads, *this, detail::get_signature(sig))
```

<a id="sym-768129"></a>

## PXR_BOOST_NAMESPACE::python::class_::def_maybe_overloads

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/class.hpp, строка 521 · function

```
void PXR_BOOST_NAMESPACE::python::class_::def_maybe_overloads(char const * name,Fn fn,A1 const & a1,...)
```

AST · строки 521–535

```
527 Вызывает this->def_impl( detail::unwrap_wrapper((W*)0) , name , fn , detail::def_helper<A1>(a1) , &fn )
```

<a id="sym-768130"></a>

## PXR_BOOST_NAMESPACE::python::class_::class_

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/class.hpp, строка 545 · function

```
PXR_BOOST_NAMESPACE::python::class_::class_(char const * name,char const * doc)
```

AST · строки 545–550

```
546 Инициализирует — : base(name, id_vector::size, id_vector().ids, doc)
548 Вызывает this->initialize(init<>())
```

<a id="sym-768131"></a>

## PXR_BOOST_NAMESPACE::python::class_::class_

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/class.hpp, строка 553 · function

```
PXR_BOOST_NAMESPACE::python::class_::class_(char const * name,no_init_t)
```

AST · строки 553–557

```
554 Инициализирует — : base(name, id_vector::size, id_vector().ids)
556 Вызывает this->initialize(no_init)
```

<a id="sym-768132"></a>

## PXR_BOOST_NAMESPACE::python::class_::class_

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/class.hpp, строка 560 · function

```
PXR_BOOST_NAMESPACE::python::class_::class_(char const * name,char const * doc,no_init_t)
```

AST · строки 560–564

```
561 Инициализирует — : base(name, id_vector::size, id_vector().ids, doc)
563 Вызывает this->initialize(no_init)
```

<a id="sym-768133"></a>

## PXR_BOOST_NAMESPACE::python::converter::pointer_cref_arg_from_python::pointer_cref_arg_from_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/arg_from_python.hpp, строка 57 · prototype

```
PXR_BOOST_NAMESPACE::python::converter::pointer_cref_arg_from_python::pointer_cref_arg_from_python(PyObject *)
```

[Разбор связанной реализации](symbols-0769.md#sym-768152)

<a id="sym-768134"></a>

## PXR_BOOST_NAMESPACE::python::converter::pointer_cref_arg_from_python::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/arg_from_python.hpp, строка 58 · prototype

```
T PXR_BOOST_NAMESPACE::python::converter::pointer_cref_arg_from_python::operator ()() const
```

[Разбор связанной реализации](symbols-0769.md#sym-768154)

<a id="sym-768135"></a>

## PXR_BOOST_NAMESPACE::python::converter::pointer_cref_arg_from_python::convertible

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/arg_from_python.hpp, строка 59 · prototype

```
bool PXR_BOOST_NAMESPACE::python::converter::pointer_cref_arg_from_python::convertible() const
```

[Разбор связанной реализации](symbols-0769.md#sym-768153)

<a id="sym-768136"></a>

## PXR_BOOST_NAMESPACE::python::converter::arg_lvalue_from_python_base::arg_lvalue_from_python_base

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/arg_from_python.hpp, строка 71 · prototype

```
PXR_BOOST_NAMESPACE::python::converter::arg_lvalue_from_python_base::arg_lvalue_from_python_base(void * result)
```

[Разбор связанной реализации](symbols-0769.md#sym-768148)

<a id="sym-768137"></a>

## PXR_BOOST_NAMESPACE::python::converter::arg_lvalue_from_python_base::convertible

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/arg_from_python.hpp, строка 72 · prototype

```
bool PXR_BOOST_NAMESPACE::python::converter::arg_lvalue_from_python_base::convertible() const
```

[Разбор связанной реализации](symbols-0769.md#sym-768149)

<a id="sym-768138"></a>

## PXR_BOOST_NAMESPACE::python::converter::arg_lvalue_from_python_base::result

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/arg_from_python.hpp, строка 75 · prototype

```
void * const & PXR_BOOST_NAMESPACE::python::converter::arg_lvalue_from_python_base::result() const
```

[Разбор связанной реализации](symbols-0769.md#sym-768150)

<a id="sym-768139"></a>

## PXR_BOOST_NAMESPACE::python::converter::pointer_arg_from_python::pointer_arg_from_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/arg_from_python.hpp, строка 87 · prototype

```
PXR_BOOST_NAMESPACE::python::converter::pointer_arg_from_python::pointer_arg_from_python(PyObject *)
```

[Разбор связанной реализации](symbols-0769.md#sym-768155)

<a id="sym-768140"></a>

## PXR_BOOST_NAMESPACE::python::converter::pointer_arg_from_python::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/arg_from_python.hpp, строка 88 · prototype

```
T PXR_BOOST_NAMESPACE::python::converter::pointer_arg_from_python::operator ()() const
```

[Разбор связанной реализации](symbols-0769.md#sym-768156)

<a id="sym-768141"></a>

## PXR_BOOST_NAMESPACE::python::converter::reference_arg_from_python::reference_arg_from_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/arg_from_python.hpp, строка 97 · prototype

```
PXR_BOOST_NAMESPACE::python::converter::reference_arg_from_python::reference_arg_from_python(PyObject *)
```

[Разбор связанной реализации](symbols-0769.md#sym-768157)

<a id="sym-768142"></a>

## PXR_BOOST_NAMESPACE::python::converter::reference_arg_from_python::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/arg_from_python.hpp, строка 98 · prototype

```
T PXR_BOOST_NAMESPACE::python::converter::reference_arg_from_python::operator ()() const
```

[Разбор связанной реализации](symbols-0769.md#sym-768158)

<a id="sym-768143"></a>

## PXR_BOOST_NAMESPACE::python::converter::arg_rvalue_from_python::arg_rvalue_from_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/arg_from_python.hpp, строка 122 · prototype

```
PXR_BOOST_NAMESPACE::python::converter::arg_rvalue_from_python::arg_rvalue_from_python(PyObject *)
```

[Разбор связанной реализации](symbols-0769.md#sym-768159)

<a id="sym-768144"></a>

## PXR_BOOST_NAMESPACE::python::converter::arg_rvalue_from_python::convertible

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/arg_from_python.hpp, строка 123 · prototype

```
bool PXR_BOOST_NAMESPACE::python::converter::arg_rvalue_from_python::convertible() const
```

[Разбор связанной реализации](symbols-0769.md#sym-768160)

<a id="sym-768145"></a>

## PXR_BOOST_NAMESPACE::python::converter::arg_rvalue_from_python::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/arg_from_python.hpp, строка 128 · prototype

```
arg_rvalue_from_python<T>::result_type PXR_BOOST_NAMESPACE::python::converter::arg_rvalue_from_python::operator ()()
```

[Разбор связанной реализации](symbols-0769.md#sym-768161)

<a id="sym-768146"></a>

## PXR_BOOST_NAMESPACE::python::converter::back_reference_arg_from_python::back_reference_arg_from_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/arg_from_python.hpp, строка 146 · prototype

```
PXR_BOOST_NAMESPACE::python::converter::back_reference_arg_from_python::back_reference_arg_from_python(PyObject *)
```

[Разбор связанной реализации](symbols-0769.md#sym-768162)

<a id="sym-768147"></a>

## PXR_BOOST_NAMESPACE::python::converter::back_reference_arg_from_python::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/arg_from_python.hpp, строка 147 · prototype

```
T PXR_BOOST_NAMESPACE::python::converter::back_reference_arg_from_python::operator ()()
```

[Разбор связанной реализации](symbols-0769.md#sym-768163)

<a id="sym-768148"></a>

## PXR_BOOST_NAMESPACE::python::converter::arg_lvalue_from_python_base::arg_lvalue_from_python_base

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/arg_from_python.hpp, строка 209 · function

```
PXR_BOOST_NAMESPACE::python::converter::arg_lvalue_from_python_base::arg_lvalue_from_python_base(void * result)
```

AST · строки 209–212

```
210 Инициализирует — : m_result(result)
211 Пустое тело функции.
```

<a id="sym-768149"></a>

## PXR_BOOST_NAMESPACE::python::converter::arg_lvalue_from_python_base::convertible

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/arg_from_python.hpp, строка 214 · function

```
bool PXR_BOOST_NAMESPACE::python::converter::arg_lvalue_from_python_base::convertible() const
```

Результат определяет оператор != для левого операнда m_result и правого операнда 0.

AST · строки 214–217

```
216 Возвращает m_result != 0
```

<a id="sym-768150"></a>

## PXR_BOOST_NAMESPACE::python::converter::arg_lvalue_from_python_base::result

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/arg_from_python.hpp, строка 219 · function

```
void * const & PXR_BOOST_NAMESPACE::python::converter::arg_lvalue_from_python_base::result() const
```

Границы Ctags · строки 219–222

```
221 Возвращает m_result
```

<a id="sym-768151"></a>

## PXR_BOOST_NAMESPACE::python::converter::detail::null_ptr_reference

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/arg_from_python.hpp, строка 239 · function

```
U & PXR_BOOST_NAMESPACE::python::converter::detail::null_ptr_reference(U & (*)())
```

Границы Ctags · строки 239–242

```
241 Возвращает null_ptr_owner<U>::value
```

<a id="sym-768152"></a>

## PXR_BOOST_NAMESPACE::python::converter::pointer_cref_arg_from_python::pointer_cref_arg_from_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/arg_from_python.hpp, строка 246 · function

```
PXR_BOOST_NAMESPACE::python::converter::pointer_cref_arg_from_python::pointer_cref_arg_from_python(PyObject * p)
```

AST · строки 246–255

```
251 Вызывает python::detail::write_void_ptr_reference( m_result.bytes , p == Py_None ? p : converter::get_lvalue_from_python(p, registered_pointee<T>::converters) , (T(*)())0)
```

<a id="sym-768153"></a>

## PXR_BOOST_NAMESPACE::python::converter::pointer_cref_arg_from_python::convertible

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/arg_from_python.hpp, строка 258 · function

```
bool PXR_BOOST_NAMESPACE::python::converter::pointer_cref_arg_from_python::convertible() const
```

AST · строки 258–261

```
260 Возвращает python::detail::void_ptr_to_reference(m_result.bytes, (T(*)())0) != 0
```

<a id="sym-768154"></a>

## PXR_BOOST_NAMESPACE::python::converter::pointer_cref_arg_from_python::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/arg_from_python.hpp, строка 263 · function

```
T PXR_BOOST_NAMESPACE::python::converter::pointer_cref_arg_from_python::operator ()() const
```

AST · строки 263–269

```
265 Возвращает (*(void**)m_result.bytes == Py_None) // None ==> 0 ? detail::null_ptr_reference((T(*)())0) // Otherwise, return a U*const& to the m_result storage. : python::detail::void_ptr_to_reference(m_result.bytes, (T(*)())0)
```

<a id="sym-768155"></a>

## PXR_BOOST_NAMESPACE::python::converter::pointer_arg_from_python::pointer_arg_from_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/arg_from_python.hpp, строка 274 · function

```
PXR_BOOST_NAMESPACE::python::converter::pointer_arg_from_python::pointer_arg_from_python(PyObject * p)
```

AST · строки 274–278

```
275 Инициализирует — : arg_lvalue_from_python_base( p == Py_None ? p : converter::get_lvalue_from_python(p, registered_pointee<T>::converters))
277 Пустое тело функции.
```

<a id="sym-768156"></a>

## PXR_BOOST_NAMESPACE::python::converter::pointer_arg_from_python::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/arg_from_python.hpp, строка 281 · function

```
T PXR_BOOST_NAMESPACE::python::converter::pointer_arg_from_python::operator ()() const
```

AST · строки 281–284

```
283 Возвращает (result() == Py_None) ? 0 : T(result())
```

<a id="sym-768157"></a>

## PXR_BOOST_NAMESPACE::python::converter::reference_arg_from_python::reference_arg_from_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/arg_from_python.hpp, строка 289 · function

```
PXR_BOOST_NAMESPACE::python::converter::reference_arg_from_python::reference_arg_from_python(PyObject * p)
```

AST · строки 289–292

```
290 Инициализирует — : arg_lvalue_from_python_base(converter::get_lvalue_from_python(p,registered<T>::converters))
291 Пустое тело функции.
```

<a id="sym-768158"></a>

## PXR_BOOST_NAMESPACE::python::converter::reference_arg_from_python::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/arg_from_python.hpp, строка 295 · function

```
T PXR_BOOST_NAMESPACE::python::converter::reference_arg_from_python::operator ()() const
```

AST · строки 295–298

```
297 Возвращает python::detail::void_ptr_to_reference(result(), (T(*)())0)
```

<a id="sym-768159"></a>

## PXR_BOOST_NAMESPACE::python::converter::arg_rvalue_from_python::arg_rvalue_from_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/arg_from_python.hpp, строка 304 · function

```
PXR_BOOST_NAMESPACE::python::converter::arg_rvalue_from_python::arg_rvalue_from_python(PyObject * obj)
```

AST · строки 304–308

```
305 Инициализирует — : m_data(converter::rvalue_from_python_stage1(obj, registered<T>::converters)) , m_source(obj)
307 Пустое тело функции.
```

<a id="sym-768160"></a>

## PXR_BOOST_NAMESPACE::python::converter::arg_rvalue_from_python::convertible

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/arg_from_python.hpp, строка 311 · function

```
bool PXR_BOOST_NAMESPACE::python::converter::arg_rvalue_from_python::convertible() const
```

Результат определяет оператор != для левого операнда m_data.stage1.convertible и правого операнда 0.

AST · строки 311–314

```
313 Возвращает m_data.stage1.convertible != 0
```

<a id="sym-768161"></a>

## PXR_BOOST_NAMESPACE::python::converter::arg_rvalue_from_python::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/arg_from_python.hpp, строка 318 · function

```
arg_rvalue_from_python<T>::result_type PXR_BOOST_NAMESPACE::python::converter::arg_rvalue_from_python::operator ()()
```

AST · строки 318–324

```
320 Если (m_data.stage1.construct != 0)
321   Вызывает m_data.stage1.construct(m_source, &m_data.stage1)
323 Возвращает python::detail::void_ptr_to_reference(m_data.stage1.convertible, (result_type(*)())0)
```

<a id="sym-768162"></a>

## PXR_BOOST_NAMESPACE::python::converter::back_reference_arg_from_python::back_reference_arg_from_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/arg_from_python.hpp, строка 329 · function

```
PXR_BOOST_NAMESPACE::python::converter::back_reference_arg_from_python::back_reference_arg_from_python(PyObject * x)
```

AST · строки 329–332

```
330 Инициализирует — : base(x), m_source(x)
331 Пустое тело функции.
```

<a id="sym-768163"></a>

## PXR_BOOST_NAMESPACE::python::converter::back_reference_arg_from_python::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/arg_from_python.hpp, строка 336 · function

```
T PXR_BOOST_NAMESPACE::python::converter::back_reference_arg_from_python::operator ()()
```

AST · строки 336–339

```
338 Возвращает T(m_source, base::operator()())
```

<a id="sym-768164"></a>

## PXR_BOOST_NAMESPACE::python::converter::detail::function_arg_to_python::function_arg_to_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/arg_to_python.hpp, строка 49 · prototype

```
PXR_BOOST_NAMESPACE::python::converter::detail::function_arg_to_python::function_arg_to_python(T const & x)
```

[Разбор связанной реализации](symbols-0769.md#sym-768179)

<a id="sym-768165"></a>

## PXR_BOOST_NAMESPACE::python::converter::detail::reference_arg_to_python::reference_arg_to_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/arg_to_python.hpp, строка 55 · prototype

```
PXR_BOOST_NAMESPACE::python::converter::detail::reference_arg_to_python::reference_arg_to_python(T & x)
```

[Разбор связанной реализации](symbols-0769.md#sym-768183)

<a id="sym-768166"></a>

## PXR_BOOST_NAMESPACE::python::converter::detail::reference_arg_to_python::get_object

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/arg_to_python.hpp, строка 57 · prototype

```
PyObject * PXR_BOOST_NAMESPACE::python::converter::detail::reference_arg_to_python::get_object(T & x)
```

[Разбор связанной реализации](symbols-0769.md#sym-768182)

<a id="sym-768167"></a>

## PXR_BOOST_NAMESPACE::python::converter::detail::shared_ptr_arg_to_python::shared_ptr_arg_to_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/arg_to_python.hpp, строка 63 · prototype

```
PXR_BOOST_NAMESPACE::python::converter::detail::shared_ptr_arg_to_python::shared_ptr_arg_to_python(T const & x)
```

[Разбор связанной реализации](symbols-0769.md#sym-768184)

<a id="sym-768168"></a>

## PXR_BOOST_NAMESPACE::python::converter::detail::shared_ptr_arg_to_python::get_object

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/arg_to_python.hpp, строка 65 · prototype

```
PyObject * PXR_BOOST_NAMESPACE::python::converter::detail::shared_ptr_arg_to_python::get_object(T & x)
```

Реализация для этой записи пока не установлена.

<a id="sym-768169"></a>

## PXR_BOOST_NAMESPACE::python::converter::detail::value_arg_to_python::value_arg_to_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/arg_to_python.hpp, строка 72 · prototype

```
PXR_BOOST_NAMESPACE::python::converter::detail::value_arg_to_python::value_arg_to_python(T const &)
```

[Разбор связанной реализации](symbols-0769.md#sym-768180)

Комментарий исходника

```
Throw an exception if the conversion can't succeed
```

<a id="sym-768170"></a>

## PXR_BOOST_NAMESPACE::python::converter::detail::pointer_deep_arg_to_python::pointer_deep_arg_to_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/arg_to_python.hpp, строка 79 · prototype

```
PXR_BOOST_NAMESPACE::python::converter::detail::pointer_deep_arg_to_python::pointer_deep_arg_to_python(Ptr)
```

[Разбор связанной реализации](symbols-0769.md#sym-768181)

Комментарий исходника

```
Throw an exception if the conversion can't succeed
```

<a id="sym-768171"></a>

## PXR_BOOST_NAMESPACE::python::converter::detail::pointer_shallow_arg_to_python::pointer_shallow_arg_to_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/arg_to_python.hpp, строка 86 · prototype

```
PXR_BOOST_NAMESPACE::python::converter::detail::pointer_shallow_arg_to_python::pointer_shallow_arg_to_python(Ptr)
```

[Разбор связанной реализации](symbols-0769.md#sym-768185)

Комментарий исходника

```
Throw an exception if the conversion can't succeed
```

<a id="sym-768172"></a>

## PXR_BOOST_NAMESPACE::python::converter::detail::pointer_shallow_arg_to_python::get_object

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/arg_to_python.hpp, строка 88 · prototype

```
PyObject * PXR_BOOST_NAMESPACE::python::converter::detail::pointer_shallow_arg_to_python::get_object(Ptr p)
```

[Разбор связанной реализации](symbols-0769.md#sym-768186)

<a id="sym-768173"></a>

## PXR_BOOST_NAMESPACE::python::converter::detail::object_manager_arg_to_python::object_manager_arg_to_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/arg_to_python.hpp, строка 95 · function

```
PXR_BOOST_NAMESPACE::python::converter::detail::object_manager_arg_to_python::object_manager_arg_to_python(T const & x)
```

AST · строки 95–95

```
95 Инициализирует — : m_src(x)
95 Пустое тело функции.
```

<a id="sym-768174"></a>

## PXR_BOOST_NAMESPACE::python::converter::detail::object_manager_arg_to_python::get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/arg_to_python.hpp, строка 97 · function

```
PyObject * PXR_BOOST_NAMESPACE::python::converter::detail::object_manager_arg_to_python::get() const
```

AST · строки 97–100

```
99 Возвращает python::upcast<PyObject>(get_managed_object(m_src, tag))
```

<a id="sym-768175"></a>

## PXR_BOOST_NAMESPACE::python::converter::arg_to_python::arg_to_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/arg_to_python.hpp, строка 165 · prototype

```
PXR_BOOST_NAMESPACE::python::converter::arg_to_python::arg_to_python(T const & x)
```

[Разбор связанной реализации](symbols-0769.md#sym-768187)

Комментарий исходника

```
Throw an exception if the conversion can't succeed
```

<a id="sym-768176"></a>

## PXR_BOOST_NAMESPACE::python::converter::detail::reject_raw_object_helper::error

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/arg_to_python.hpp, строка 184 · function

```
void PXR_BOOST_NAMESPACE::python::converter::detail::reject_raw_object_helper::error(Convertibility)
```

AST · строки 184–187

```
186 Вызывает cannot_convert_raw_PyObject<T*>::to_python_use_handle_instead()
```

<a id="sym-768177"></a>

## PXR_BOOST_NAMESPACE::python::converter::detail::reject_raw_object_helper::error

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/arg_to_python.hpp, строка 188 · function

```
void PXR_BOOST_NAMESPACE::python::converter::detail::reject_raw_object_helper::error(...)
```

AST · строки 188–188

```
188 Пустое тело функции.
```

<a id="sym-768178"></a>

## PXR_BOOST_NAMESPACE::python::converter::detail::reject_raw_object_ptr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/arg_to_python.hpp, строка 192 · function

```
void PXR_BOOST_NAMESPACE::python::converter::detail::reject_raw_object_ptr(T *)
```

AST · строки 192–203

```
194 Вызывает reject_raw_object_helper<T,yes_convertible>::error( python::detail::convertible<PyObject const volatile*>::check((T*)0))
197 Операция — typedef typename std::remove_cv<T>::type value_type;
199 Вызывает reject_raw_object_helper<T,no_convertible>::error( python::detail::convertible<unspecialized*>::check( (base_type_traits<value_type>*)0 ))
```

<a id="sym-768179"></a>

## PXR_BOOST_NAMESPACE::python::converter::detail::function_arg_to_python::function_arg_to_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/arg_to_python.hpp, строка 207 · function

```
PXR_BOOST_NAMESPACE::python::converter::detail::function_arg_to_python::function_arg_to_python(T const & x)
```

AST · строки 207–210

```
208 Инициализирует — : handle<>(python::objects::make_function_handle(x))
209 Пустое тело функции.
```

<a id="sym-768180"></a>

## PXR_BOOST_NAMESPACE::python::converter::detail::value_arg_to_python::value_arg_to_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/arg_to_python.hpp, строка 213 · function

```
PXR_BOOST_NAMESPACE::python::converter::detail::value_arg_to_python::value_arg_to_python(T const & x)
```

AST · строки 213–216

```
214 Инициализирует — : arg_to_python_base(&x, registered<T>::converters)
215 Пустое тело функции.
```

<a id="sym-768181"></a>

## PXR_BOOST_NAMESPACE::python::converter::detail::pointer_deep_arg_to_python::pointer_deep_arg_to_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/arg_to_python.hpp, строка 219 · function

```
PXR_BOOST_NAMESPACE::python::converter::detail::pointer_deep_arg_to_python::pointer_deep_arg_to_python(Ptr x)
```

AST · строки 219–223

```
220 Инициализирует — : arg_to_python_base(x, registered_pointee<Ptr>::converters)
222 Вызывает detail::reject_raw_object_ptr((Ptr)0)
```

<a id="sym-768182"></a>

## PXR_BOOST_NAMESPACE::python::converter::detail::reference_arg_to_python::get_object

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/arg_to_python.hpp, строка 226 · function

```
PyObject * PXR_BOOST_NAMESPACE::python::converter::detail::reference_arg_to_python::get_object(T & x)
```

AST · строки 226–230

```
228 Объявляет — to_python_indirect<T&,python::detail::make_reference_holder> convert;
229 Возвращает convert(x)
```

<a id="sym-768183"></a>

## PXR_BOOST_NAMESPACE::python::converter::detail::reference_arg_to_python::reference_arg_to_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/arg_to_python.hpp, строка 233 · function

```
PXR_BOOST_NAMESPACE::python::converter::detail::reference_arg_to_python::reference_arg_to_python(T & x)
```

AST · строки 233–236

```
234 Инициализирует — : handle<>(reference_arg_to_python<T>::get_object(x))
235 Пустое тело функции.
```

<a id="sym-768184"></a>

## PXR_BOOST_NAMESPACE::python::converter::detail::shared_ptr_arg_to_python::shared_ptr_arg_to_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/arg_to_python.hpp, строка 239 · function

```
PXR_BOOST_NAMESPACE::python::converter::detail::shared_ptr_arg_to_python::shared_ptr_arg_to_python(T const & x)
```

AST · строки 239–242

```
240 Инициализирует — : handle<>(shared_ptr_to_python(x))
241 Пустое тело функции.
```

<a id="sym-768185"></a>

## PXR_BOOST_NAMESPACE::python::converter::detail::pointer_shallow_arg_to_python::pointer_shallow_arg_to_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/arg_to_python.hpp, строка 245 · function

```
PXR_BOOST_NAMESPACE::python::converter::detail::pointer_shallow_arg_to_python::pointer_shallow_arg_to_python(Ptr x)
```

AST · строки 245–249

```
246 Инициализирует — : handle<>(pointer_shallow_arg_to_python<Ptr>::get_object(x))
248 Вызывает detail::reject_raw_object_ptr((Ptr)0)
```

<a id="sym-768186"></a>

## PXR_BOOST_NAMESPACE::python::converter::detail::pointer_shallow_arg_to_python::get_object

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/arg_to_python.hpp, строка 252 · function

```
PyObject * PXR_BOOST_NAMESPACE::python::converter::detail::pointer_shallow_arg_to_python::get_object(Ptr x)
```

AST · строки 252–256

```
254 Объявляет — to_python_indirect<Ptr,python::detail::make_reference_holder> convert;
255 Возвращает convert(x)
```

<a id="sym-768187"></a>

## PXR_BOOST_NAMESPACE::python::converter::arg_to_python::arg_to_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/arg_to_python.hpp, строка 260 · function

```
PXR_BOOST_NAMESPACE::python::converter::arg_to_python::arg_to_python(T const & x)
```

AST · строки 260–262

```
261 Инициализирует — : base(x)
262 Пустое тело функции.
```

<a id="sym-768188"></a>

## PXR_BOOST_NAMESPACE::python::converter::detail::arg_to_python_base::arg_to_python_base

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/arg_to_python_base.hpp, строка 27 · prototype

```
PXR_BOOST_NAMESPACE::python::converter::detail::arg_to_python_base::arg_to_python_base(void const volatile * source,registration const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-768189"></a>

## PXR_BOOST_NAMESPACE::python::converter::as_to_python_function::convert_function_must_take_value_or_const_reference

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/as_to_python_function.hpp, строка 30 · function

```
void PXR_BOOST_NAMESPACE::python::converter::as_to_python_function::convert_function_must_take_value_or_const_reference(U (*)(T),int,T * =0)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-768190"></a>

## PXR_BOOST_NAMESPACE::python::converter::as_to_python_function::convert_function_must_take_value_or_const_reference

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/as_to_python_function.hpp, строка 32 · function

```
void PXR_BOOST_NAMESPACE::python::converter::as_to_python_function::convert_function_must_take_value_or_const_reference(U (*)(T const &),long...)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-768191"></a>

## PXR_BOOST_NAMESPACE::python::converter::as_to_python_function::convert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/as_to_python_function.hpp, строка 34 · function

```
PyObject * PXR_BOOST_NAMESPACE::python::converter::as_to_python_function::convert(void const * x)
```

AST · строки 34–50

```
36 Вызывает convert_function_must_take_value_or_const_reference(&ToPython::convert, 1L)
49 Возвращает ToPython::convert(*const_cast<T*>(static_cast<T const*>(x)))
```

<a id="sym-768192"></a>

## PXR_BOOST_NAMESPACE::python::converter::as_to_python_function::get_pytype

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/as_to_python_function.hpp, строка 52 · function

```
PyTypeObject const * PXR_BOOST_NAMESPACE::python::converter::as_to_python_function::get_pytype()
```

Возвращает результат ToPython::get_pytype без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает ToPython::get_pytype()
```

<a id="sym-768193"></a>

## PXR_BOOST_NAMESPACE::python::converter::do_return_to_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/builtin_converters.hpp, строка 35 · prototype

```
PXR_BOOST_PYTHON_DECL PyObject * PXR_BOOST_NAMESPACE::python::converter::do_return_to_python(char)
```

Реализация для этой записи пока не установлена.

<a id="sym-768194"></a>

## PXR_BOOST_NAMESPACE::python::converter::do_return_to_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/builtin_converters.hpp, строка 36 · prototype

```
PXR_BOOST_PYTHON_DECL PyObject * PXR_BOOST_NAMESPACE::python::converter::do_return_to_python(char const *)
```

Реализация для этой записи пока не установлена.

<a id="sym-768195"></a>

## PXR_BOOST_NAMESPACE::python::converter::do_return_to_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/builtin_converters.hpp, строка 37 · prototype

```
PXR_BOOST_PYTHON_DECL PyObject * PXR_BOOST_NAMESPACE::python::converter::do_return_to_python(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-768196"></a>

## PXR_BOOST_NAMESPACE::python::converter::do_arg_to_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/builtin_converters.hpp, строка 38 · prototype

```
PXR_BOOST_PYTHON_DECL PyObject * PXR_BOOST_NAMESPACE::python::converter::do_arg_to_python(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-768197"></a>

## PXR_BOOST_NAMESPACE::python::converter::initialize_builtin_converters

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/builtin_converters.hpp, строка 192 · prototype

```
void PXR_BOOST_NAMESPACE::python::converter::initialize_builtin_converters()
```

Реализация для этой записи пока не установлена.

<a id="sym-768198"></a>

## PXR_BOOST_NAMESPACE::python::converter::get_lvalue_from_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/from_python.hpp, строка 24 · prototype

```
PXR_BOOST_PYTHON_DECL void * PXR_BOOST_NAMESPACE::python::converter::get_lvalue_from_python(PyObject * source,registration const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-768199"></a>

## PXR_BOOST_NAMESPACE::python::converter::implicit_rvalue_convertible_from_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/from_python.hpp, строка 27 · prototype

```
PXR_BOOST_PYTHON_DECL bool PXR_BOOST_NAMESPACE::python::converter::implicit_rvalue_convertible_from_python(PyObject * source,registration const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-768200"></a>

## PXR_BOOST_NAMESPACE::python::converter::rvalue_from_python_stage1

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/from_python.hpp, строка 30 · prototype

```
PXR_BOOST_PYTHON_DECL rvalue_from_python_stage1_data PXR_BOOST_NAMESPACE::python::converter::rvalue_from_python_stage1(PyObject * source,registration const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-768201"></a>

## PXR_BOOST_NAMESPACE::python::converter::rvalue_from_python_stage2

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/from_python.hpp, строка 33 · prototype

```
PXR_BOOST_PYTHON_DECL void * PXR_BOOST_NAMESPACE::python::converter::rvalue_from_python_stage2(PyObject * source,rvalue_from_python_stage1_data &,registration const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-768202"></a>

## PXR_BOOST_NAMESPACE::python::converter::rvalue_result_from_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/from_python.hpp, строка 36 · prototype

```
PXR_BOOST_PYTHON_DECL void * PXR_BOOST_NAMESPACE::python::converter::rvalue_result_from_python(PyObject *,rvalue_from_python_stage1_data &)
```

Реализация для этой записи пока не установлена.

<a id="sym-768203"></a>

## PXR_BOOST_NAMESPACE::python::converter::reference_result_from_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/from_python.hpp, строка 39 · prototype

```
PXR_BOOST_PYTHON_DECL void * PXR_BOOST_NAMESPACE::python::converter::reference_result_from_python(PyObject *,registration const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-768204"></a>

## PXR_BOOST_NAMESPACE::python::converter::pointer_result_from_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/from_python.hpp, строка 40 · prototype

```
PXR_BOOST_PYTHON_DECL void * PXR_BOOST_NAMESPACE::python::converter::pointer_result_from_python(PyObject *,registration const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-768205"></a>

## PXR_BOOST_NAMESPACE::python::converter::void_result_from_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/from_python.hpp, строка 42 · prototype

```
PXR_BOOST_PYTHON_DECL void PXR_BOOST_NAMESPACE::python::converter::void_result_from_python(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-768206"></a>

## PXR_BOOST_NAMESPACE::python::converter::throw_no_pointer_from_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/from_python.hpp, строка 44 · prototype

```
PXR_BOOST_PYTHON_DECL void PXR_BOOST_NAMESPACE::python::converter::throw_no_pointer_from_python(PyObject *,registration const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-768207"></a>

## PXR_BOOST_NAMESPACE::python::converter::throw_no_reference_from_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/from_python.hpp, строка 45 · prototype

```
PXR_BOOST_PYTHON_DECL void PXR_BOOST_NAMESPACE::python::converter::throw_no_reference_from_python(PyObject *,registration const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-768208"></a>

## PXR_BOOST_NAMESPACE::python::converter::implicit::convertible

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/implicit.hpp, строка 27 · function

```
void * PXR_BOOST_NAMESPACE::python::converter::implicit::convertible(PyObject * obj)
```

AST · строки 27–35

```
33 Возвращает implicit_rvalue_convertible_from_python(obj, registered<Source>::converters) ? obj : 0
```

<a id="sym-768209"></a>

## PXR_BOOST_NAMESPACE::python::converter::implicit::construct

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/implicit.hpp, строка 37 · function

```
void PXR_BOOST_NAMESPACE::python::converter::implicit::construct(PyObject * obj,rvalue_from_python_stage1_data * data)
```

AST · строки 37–49

```
39 Объявляет — void* storage = ((rvalue_from_python_storage<Target>*)data)->storage.bytes;
41 Объявляет — arg_from_python<Source> get_source(obj);
42 Объявляет — [[maybe_unused]] bool convertible = get_source.convertible();
43 Вызывает assert(convertible)
45 Операция — new (storage) Target(get_source())
48 Записывает в data->convertible значение storage
```

<a id="sym-768210"></a>

## PXR_BOOST_NAMESPACE::python::converter::object_manager_value_arg_from_python::object_manager_value_arg_from_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/obj_mgr_arg_from_python.hpp, строка 35 · prototype

```
PXR_BOOST_NAMESPACE::python::converter::object_manager_value_arg_from_python::object_manager_value_arg_from_python(PyObject *)
```

[Разбор связанной реализации](symbols-0769.md#sym-768219)

<a id="sym-768211"></a>

## PXR_BOOST_NAMESPACE::python::converter::object_manager_value_arg_from_python::convertible

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/obj_mgr_arg_from_python.hpp, строка 36 · prototype

```
bool PXR_BOOST_NAMESPACE::python::converter::object_manager_value_arg_from_python::convertible() const
```

[Разбор связанной реализации](symbols-0769.md#sym-768220)

<a id="sym-768212"></a>

## PXR_BOOST_NAMESPACE::python::converter::object_manager_value_arg_from_python::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/obj_mgr_arg_from_python.hpp, строка 37 · prototype

```
T PXR_BOOST_NAMESPACE::python::converter::object_manager_value_arg_from_python::operator ()() const
```

[Разбор связанной реализации](symbols-0769.md#sym-768221)

<a id="sym-768213"></a>

## PXR_BOOST_NAMESPACE::python::converter::object_manager_ref_arg_from_python::object_manager_ref_arg_from_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/obj_mgr_arg_from_python.hpp, строка 56 · prototype

```
PXR_BOOST_NAMESPACE::python::converter::object_manager_ref_arg_from_python::object_manager_ref_arg_from_python(PyObject *)
```

[Разбор связанной реализации](symbols-0769.md#sym-768222)

<a id="sym-768214"></a>

## PXR_BOOST_NAMESPACE::python::converter::object_manager_ref_arg_from_python::object_manager_ref_arg_from_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/obj_mgr_arg_from_python.hpp, строка 59 · prototype

```
PXR_BOOST_NAMESPACE::python::converter::object_manager_ref_arg_from_python::object_manager_ref_arg_from_python(object_manager_ref_arg_from_python const &)
```

Явное объявление · строки 59–59

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-768215"></a>

## PXR_BOOST_NAMESPACE::python::converter::object_manager_ref_arg_from_python::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/obj_mgr_arg_from_python.hpp, строка 61 · prototype

```
object_manager_ref_arg_from_python & PXR_BOOST_NAMESPACE::python::converter::object_manager_ref_arg_from_python::operator =(object_manager_ref_arg_from_python const &)
```

Явное объявление · строки 61–61

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-768216"></a>

## PXR_BOOST_NAMESPACE::python::converter::object_manager_ref_arg_from_python::convertible

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/obj_mgr_arg_from_python.hpp, строка 64 · prototype

```
bool PXR_BOOST_NAMESPACE::python::converter::object_manager_ref_arg_from_python::convertible() const
```

[Разбор связанной реализации](symbols-0769.md#sym-768225)

<a id="sym-768217"></a>

## PXR_BOOST_NAMESPACE::python::converter::object_manager_ref_arg_from_python::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/obj_mgr_arg_from_python.hpp, строка 65 · prototype

```
Ref PXR_BOOST_NAMESPACE::python::converter::object_manager_ref_arg_from_python::operator ()() const
```

[Разбор связанной реализации](symbols-0769.md#sym-768226)

<a id="sym-768218"></a>

## PXR_BOOST_NAMESPACE::python::converter::object_manager_ref_arg_from_python::~object_manager_ref_arg_from_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/obj_mgr_arg_from_python.hpp, строка 66 · prototype

```
PXR_BOOST_NAMESPACE::python::converter::object_manager_ref_arg_from_python::~object_manager_ref_arg_from_python()
```

[Разбор связанной реализации](symbols-0769.md#sym-768223)

<a id="sym-768219"></a>

## PXR_BOOST_NAMESPACE::python::converter::object_manager_value_arg_from_python::object_manager_value_arg_from_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/obj_mgr_arg_from_python.hpp, строка 76 · function

```
PXR_BOOST_NAMESPACE::python::converter::object_manager_value_arg_from_python::object_manager_value_arg_from_python(PyObject * x)
```

AST · строки 76–79

```
77 Инициализирует — : m_source(x)
78 Пустое тело функции.
```

<a id="sym-768220"></a>

## PXR_BOOST_NAMESPACE::python::converter::object_manager_value_arg_from_python::convertible

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/obj_mgr_arg_from_python.hpp, строка 82 · function

```
bool PXR_BOOST_NAMESPACE::python::converter::object_manager_value_arg_from_python::convertible() const
```

AST · строки 82–85

```
84 Возвращает object_manager_traits<T>::check(m_source)
```

<a id="sym-768221"></a>

## PXR_BOOST_NAMESPACE::python::converter::object_manager_value_arg_from_python::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/obj_mgr_arg_from_python.hpp, строка 88 · function

```
T PXR_BOOST_NAMESPACE::python::converter::object_manager_value_arg_from_python::operator ()() const
```

AST · строки 88–91

```
90 Возвращает T(python::detail::borrowed_reference(m_source))
```

<a id="sym-768222"></a>

## PXR_BOOST_NAMESPACE::python::converter::object_manager_ref_arg_from_python::object_manager_ref_arg_from_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/obj_mgr_arg_from_python.hpp, строка 94 · function

```
PXR_BOOST_NAMESPACE::python::converter::object_manager_ref_arg_from_python::object_manager_ref_arg_from_python(PyObject * x)
```

AST · строки 94–103

```
96 Ветка препроцессора — # if defined(__EDG_VERSION__) && __EDG_VERSION__ <= 243
98   Объявляет — python::detail::borrowed_reference x_ = python::detail::borrowed_reference(x);
99   Вызывает python::detail::construct_referent<Ref>(m_result.bytes, x_)
100   Ветка препроцессора — # else
101     Вызывает python::detail::construct_referent<Ref>(m_result.bytes, (python::detail::borrowed_reference)x)
```

<a id="sym-768223"></a>

## PXR_BOOST_NAMESPACE::python::converter::object_manager_ref_arg_from_python::~object_manager_ref_arg_from_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/obj_mgr_arg_from_python.hpp, строка 106 · function

```
PXR_BOOST_NAMESPACE::python::converter::object_manager_ref_arg_from_python::~object_manager_ref_arg_from_python()
```

AST · строки 106–109

```
108 Вызывает python::detail::destroy_referent<Ref>(this->m_result.bytes)
```

<a id="sym-768224"></a>

## PXR_BOOST_NAMESPACE::python::converter::detail::object_manager_ref_check

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/obj_mgr_arg_from_python.hpp, строка 114 · function

```
bool PXR_BOOST_NAMESPACE::python::converter::detail::object_manager_ref_check(T const & x)
```

AST · строки 114–117

```
116 Возвращает object_manager_traits<T>::check(get_managed_object(x, tag))
```

<a id="sym-768225"></a>

## PXR_BOOST_NAMESPACE::python::converter::object_manager_ref_arg_from_python::convertible

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/obj_mgr_arg_from_python.hpp, строка 121 · function

```
bool PXR_BOOST_NAMESPACE::python::converter::object_manager_ref_arg_from_python::convertible() const
```

AST · строки 121–125

```
123 Возвращает detail::object_manager_ref_check( python::detail::void_ptr_to_reference(this->m_result.bytes, (Ref(*)())0))
```

<a id="sym-768226"></a>

## PXR_BOOST_NAMESPACE::python::converter::object_manager_ref_arg_from_python::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/obj_mgr_arg_from_python.hpp, строка 128 · function

```
Ref PXR_BOOST_NAMESPACE::python::converter::object_manager_ref_arg_from_python::operator ()() const
```

AST · строки 128–132

```
130 Возвращает python::detail::void_ptr_to_reference( this->m_result.bytes, (Ref(*)())0)
```

<a id="sym-768227"></a>

## PXR_BOOST_NAMESPACE::python::converter::handle_object_manager_traits::adopt

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/object_manager.hpp, строка 97 · function

```
null_ok<typename T::element_type> * PXR_BOOST_NAMESPACE::python::converter::handle_object_manager_traits::adopt(PyObject * p)
```

AST · строки 97–100

```
99 Возвращает python::allow_null(base::checked_downcast(p))
```

<a id="sym-768228"></a>

## PXR_BOOST_NAMESPACE::python::converter::detail::pointer_typeid_select::execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/pointer_type_id.hpp, строка 27 · function

```
type_info PXR_BOOST_NAMESPACE::python::converter::detail::pointer_typeid_select::execute(T * (*)()=0)
```

AST · строки 27–30

```
29 Возвращает type_id<T>()
```

<a id="sym-768229"></a>

## PXR_BOOST_NAMESPACE::python::converter::detail::pointer_typeid_select::execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/pointer_type_id.hpp, строка 37 · function

```
type_info PXR_BOOST_NAMESPACE::python::converter::detail::pointer_typeid_select::execute(T * const volatile & (*)()=0)
```

AST · строки 37–40

```
39 Возвращает type_id<T>()
```

<a id="sym-768230"></a>

## PXR_BOOST_NAMESPACE::python::converter::detail::pointer_typeid_select::execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/pointer_type_id.hpp, строка 43 · function

```
type_info PXR_BOOST_NAMESPACE::python::converter::detail::pointer_typeid_select::execute(T * volatile & (*)()=0)
```

AST · строки 43–46

```
45 Возвращает type_id<T>()
```

<a id="sym-768231"></a>

## PXR_BOOST_NAMESPACE::python::converter::detail::pointer_typeid_select::execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/pointer_type_id.hpp, строка 49 · function

```
type_info PXR_BOOST_NAMESPACE::python::converter::detail::pointer_typeid_select::execute(T * const & (*)()=0)
```

AST · строки 49–52

```
51 Возвращает type_id<T>()
```

<a id="sym-768232"></a>

## PXR_BOOST_NAMESPACE::python::converter::detail::pointer_typeid_select::execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/pointer_type_id.hpp, строка 55 · function

```
type_info PXR_BOOST_NAMESPACE::python::converter::detail::pointer_typeid_select::execute(T * & (*)()=0)
```

AST · строки 55–58

```
57 Возвращает type_id<T>()
```

<a id="sym-768233"></a>

## PXR_BOOST_NAMESPACE::python::converter::pointer_type_id

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/pointer_type_id.hpp, строка 67 · function

```
type_info PXR_BOOST_NAMESPACE::python::converter::pointer_type_id(T (*)()=0)
```

AST · строки 67–72

```
69 Возвращает detail::pointer_typeid_select< PXR_BOOST_NAMESPACE::python::detail::is_lvalue_reference<T>::value >::execute((T(*)())0)
```

<a id="sym-768234"></a>

## PXR_BOOST_NAMESPACE::python::converter::pyobject_traits::check

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/pyobject_traits.hpp, строка 27 · function

```
bool PXR_BOOST_NAMESPACE::python::converter::pyobject_traits::check(PyObject *)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 27–27

```
27 Возвращает true
```

<a id="sym-768235"></a>

## PXR_BOOST_NAMESPACE::python::converter::pyobject_traits::checked_downcast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/pyobject_traits.hpp, строка 28 · function

```
PyObject * PXR_BOOST_NAMESPACE::python::converter::pyobject_traits::checked_downcast(PyObject * x)
```

AST · строки 28–28

```
28 Возвращает x
```

<a id="sym-768236"></a>

## PXR_BOOST_NAMESPACE::python::converter::pyobject_traits::get_pytype

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/pyobject_traits.hpp, строка 30 · function

```
PyTypeObject const * PXR_BOOST_NAMESPACE::python::converter::pyobject_traits::get_pytype()
```

AST · строки 30–30

```
30 Возвращает 0
```

<a id="sym-768237"></a>

## PXR_BOOST_NAMESPACE::python::converter::PXR_BOOST_PYTHON_BUILTIN_OBJECT_TRAITS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/pyobject_traits.hpp, строка 43 · prototype

```
PXR_BOOST_NAMESPACE::python::converter::PXR_BOOST_PYTHON_BUILTIN_OBJECT_TRAITS(Type)
```

[Одноимённые определения макроса](macros.md#macro-1680)

Комментарий исходника

```
This is not an exhaustive list; should be expanded.
```

<a id="sym-768238"></a>

## PXR_BOOST_NAMESPACE::python::converter::PXR_BOOST_PYTHON_BUILTIN_OBJECT_TRAITS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/pyobject_traits.hpp, строка 44 · prototype

```
PXR_BOOST_NAMESPACE::python::converter::PXR_BOOST_PYTHON_BUILTIN_OBJECT_TRAITS(List)
```

[Одноимённые определения макроса](macros.md#macro-1680)

<a id="sym-768239"></a>

## PXR_BOOST_NAMESPACE::python::converter::PXR_BOOST_PYTHON_BUILTIN_OBJECT_TRAITS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/pyobject_traits.hpp, строка 46 · prototype

```
PXR_BOOST_NAMESPACE::python::converter::PXR_BOOST_PYTHON_BUILTIN_OBJECT_TRAITS(Int)
```

[Одноимённые определения макроса](macros.md#macro-1680)

<a id="sym-768240"></a>

## PXR_BOOST_NAMESPACE::python::converter::PXR_BOOST_PYTHON_BUILTIN_OBJECT_TRAITS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/pyobject_traits.hpp, строка 48 · prototype

```
PXR_BOOST_NAMESPACE::python::converter::PXR_BOOST_PYTHON_BUILTIN_OBJECT_TRAITS(Long)
```

[Одноимённые определения макроса](macros.md#macro-1680)

<a id="sym-768241"></a>

## PXR_BOOST_NAMESPACE::python::converter::PXR_BOOST_PYTHON_BUILTIN_OBJECT_TRAITS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/pyobject_traits.hpp, строка 49 · prototype

```
PXR_BOOST_NAMESPACE::python::converter::PXR_BOOST_PYTHON_BUILTIN_OBJECT_TRAITS(Dict)
```

[Одноимённые определения макроса](macros.md#macro-1680)

<a id="sym-768242"></a>

## PXR_BOOST_NAMESPACE::python::converter::PXR_BOOST_PYTHON_BUILTIN_OBJECT_TRAITS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/pyobject_traits.hpp, строка 50 · prototype

```
PXR_BOOST_NAMESPACE::python::converter::PXR_BOOST_PYTHON_BUILTIN_OBJECT_TRAITS(Tuple)
```

[Одноимённые определения макроса](macros.md#macro-1680)

<a id="sym-768243"></a>

## PXR_BOOST_NAMESPACE::python::converter::checked_downcast_impl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/pyobject_type.hpp, строка 21 · function

```
PXR_BOOST_PYTHON_DECL PyObject * PXR_BOOST_NAMESPACE::python::converter::checked_downcast_impl(PyObject * obj,PyTypeObject * type)
```

AST · строки 21–24

```
23 Возвращает (PyType_IsSubtype(Py_TYPE(obj), type) ? obj : NULL)
```

<a id="sym-768244"></a>

## PXR_BOOST_NAMESPACE::python::converter::pyobject_type::check

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/pyobject_type.hpp, строка 30 · function

```
bool PXR_BOOST_NAMESPACE::python::converter::pyobject_type::check(PyObject * x)
```

AST · строки 30–33

```
32 Возвращает ::PyObject_IsInstance(x, (PyObject*)pytype)
```

<a id="sym-768245"></a>

## PXR_BOOST_NAMESPACE::python::converter::pyobject_type::checked_downcast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/pyobject_type.hpp, строка 35 · function

```
Object * PXR_BOOST_NAMESPACE::python::converter::pyobject_type::checked_downcast(PyObject * x)
```

AST · строки 35–40

```
37 Возвращает python::downcast<Object>( (checked_downcast_impl)(x, pytype) )
```

<a id="sym-768246"></a>

## PXR_BOOST_NAMESPACE::python::converter::pyobject_type::get_pytype

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/pyobject_type.hpp, строка 42 · function

```
PyTypeObject const * PXR_BOOST_NAMESPACE::python::converter::pyobject_type::get_pytype()
```

AST · строки 42–42

```
42 Возвращает pytype
```

<a id="sym-768247"></a>

## PXR_BOOST_NAMESPACE::python::converter::wrap_pytype::get_pytype

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/pytype_function.hpp, строка 30 · function

```
PyTypeObject const * PXR_BOOST_NAMESPACE::python::converter::wrap_pytype::get_pytype()
```

AST · строки 30–33

```
32 Возвращает python_type
```

<a id="sym-768248"></a>

## PXR_BOOST_NAMESPACE::python::converter::detail::unwind_type_id_helper::execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/pytype_function.hpp, строка 47 · function

```
result_type PXR_BOOST_NAMESPACE::python::converter::detail::unwind_type_id_helper::execute(U *)
```

AST · строки 47–49

```
48 Возвращает python::type_id<U>()
```

<a id="sym-768249"></a>

## PXR_BOOST_NAMESPACE::python::converter::detail::unwind_type_id_

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/pytype_function.hpp, строка 53 · function

```
python::type_info PXR_BOOST_NAMESPACE::python::converter::detail::unwind_type_id_(type<T> * =0,python::detail::mpl2::false_ * =0)
```

Границы Ctags · строки 53–56

```
55 Возвращает PXR_BOOST_NAMESPACE::python::detail::unwind_type<unwind_type_id_helper, T> ()
```

<a id="sym-768250"></a>

## PXR_BOOST_NAMESPACE::python::converter::detail::unwind_type_id_

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/pytype_function.hpp, строка 58 · function

```
python::type_info PXR_BOOST_NAMESPACE::python::converter::detail::unwind_type_id_(type<void> * =0,python::detail::mpl2::true_ * =0)
```

Границы Ctags · строки 58–61

```
60 Возвращает type_id<void>()
```

<a id="sym-768251"></a>

## PXR_BOOST_NAMESPACE::python::converter::detail::unwind_type_id

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/pytype_function.hpp, строка 64 · function

```
python::type_info PXR_BOOST_NAMESPACE::python::converter::detail::unwind_type_id(type<T> * p=0)
```

AST · строки 64–67

```
66 Возвращает unwind_type_id_(p, (python::detail::mpl2::bool_<PXR_BOOST_NAMESPACE::python::detail::is_void<T>::value >*)0 )
```

<a id="sym-768252"></a>

## PXR_BOOST_NAMESPACE::python::converter::expected_pytype_for_arg::get_pytype

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/pytype_function.hpp, строка 74 · function

```
PyTypeObject const * PXR_BOOST_NAMESPACE::python::converter::expected_pytype_for_arg::get_pytype()
```

AST · строки 74–80

```
76 Объявляет — const converter::registration *r=converter::registry::query( detail::unwind_type_id_((type<T>*)0, (python::detail::mpl2::bool_<PXR_BOOST_NAMESPACE::python::detail::is_void<T>::value >*)0 ) );
79 Возвращает r ? r->expected_from_python_type(): 0
```

<a id="sym-768253"></a>

## PXR_BOOST_NAMESPACE::python::converter::registered_pytype::get_pytype

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/pytype_function.hpp, строка 87 · function

```
PyTypeObject const * PXR_BOOST_NAMESPACE::python::converter::registered_pytype::get_pytype()
```

AST · строки 87–93

```
89 Объявляет — const converter::registration *r=converter::registry::query( detail::unwind_type_id_((type<T>*) 0, (python::detail::mpl2::bool_<PXR_BOOST_NAMESPACE::python::detail::is_void<T>::value >*)0 ) );
92 Возвращает r ? r->m_class_object: 0
```

<a id="sym-768254"></a>

## PXR_BOOST_NAMESPACE::python::converter::registered_pytype_direct::get_pytype

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/pytype_function.hpp, строка 100 · function

```
PyTypeObject const * PXR_BOOST_NAMESPACE::python::converter::registered_pytype_direct::get_pytype()
```

AST · строки 100–103

```
102 Возвращает registered<T>::converters.m_class_object
```

<a id="sym-768255"></a>

## PXR_BOOST_NAMESPACE::python::converter::expected_from_python_type_direct::get_pytype

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/pytype_function.hpp, строка 112 · function

```
PyTypeObject const * PXR_BOOST_NAMESPACE::python::converter::expected_from_python_type_direct::get_pytype()
```

AST · строки 112–115

```
114 Возвращает registered<T>::converters.expected_from_python_type()
```

<a id="sym-768256"></a>

## PXR_BOOST_NAMESPACE::python::converter::to_python_target_type::get_pytype

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/pytype_function.hpp, строка 121 · function

```
PyTypeObject const * PXR_BOOST_NAMESPACE::python::converter::to_python_target_type::get_pytype()
```

AST · строки 121–127

```
123 Объявляет — const converter::registration *r=converter::registry::query( detail::unwind_type_id_((type<T>*)0, (python::detail::mpl2::bool_<PXR_BOOST_NAMESPACE::python::detail::is_void<T>::value >*)0 ) );
126 Возвращает r ? r->to_python_target_type(): 0
```

<a id="sym-768257"></a>

## PXR_BOOST_NAMESPACE::python::converter::to_python_target_type_direct::get_pytype

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/pytype_function.hpp, строка 133 · function

```
PyTypeObject const * PXR_BOOST_NAMESPACE::python::converter::to_python_target_type_direct::get_pytype()
```

AST · строки 133–136

```
135 Возвращает registered<T>::converters.to_python_target_type()
```

<a id="sym-768258"></a>

## PXR_BOOST_NAMESPACE::python::converter::pytype_object_manager_traits::adopt

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/pytype_object_mgr_traits.hpp, строка 36 · prototype

```
python::detail::new_reference PXR_BOOST_NAMESPACE::python::converter::pytype_object_manager_traits::adopt(PyObject *)
```

[Разбор связанной реализации](symbols-0769.md#sym-768259)

<a id="sym-768259"></a>

## PXR_BOOST_NAMESPACE::python::converter::pytype_object_manager_traits::adopt

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/pytype_object_mgr_traits.hpp, строка 43 · function

```
python::detail::new_reference PXR_BOOST_NAMESPACE::python::converter::pytype_object_manager_traits::adopt(PyObject * x)
```

AST · строки 43–46

```
45 Возвращает python::detail::new_reference(python::pytype_check(pytype, x))
```

<a id="sym-768260"></a>

## PXR_BOOST_NAMESPACE::python::converter::detail::register_shared_ptr0

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/registered.hpp, строка 79 · function

```
void PXR_BOOST_NAMESPACE::python::converter::detail::register_shared_ptr0(...)
```

AST · строки 79–81

```
80 Пустое тело функции.
```

<a id="sym-768261"></a>

## PXR_BOOST_NAMESPACE::python::converter::detail::register_shared_ptr0

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/registered.hpp, строка 86 · function

```
void PXR_BOOST_NAMESPACE::python::converter::detail::register_shared_ptr0(boost::shared_ptr<T> *)
```

AST · строки 86–89

```
88 Вызывает registry::lookup_shared_ptr(type_id<boost::shared_ptr<T> >())
```

<a id="sym-768262"></a>

## PXR_BOOST_NAMESPACE::python::converter::detail::register_shared_ptr0

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/registered.hpp, строка 94 · function

```
void PXR_BOOST_NAMESPACE::python::converter::detail::register_shared_ptr0(std::shared_ptr<T> *)
```

AST · строки 94–97

```
96 Вызывает registry::lookup_shared_ptr(type_id<std::shared_ptr<T> >())
```

<a id="sym-768263"></a>

## PXR_BOOST_NAMESPACE::python::converter::detail::register_shared_ptr1

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/registered.hpp, строка 101 · function

```
void PXR_BOOST_NAMESPACE::python::converter::detail::register_shared_ptr1(T const volatile *)
```

AST · строки 101–104

```
103 Вызывает detail::register_shared_ptr0((T*)0)
```

<a id="sym-768264"></a>

## PXR_BOOST_NAMESPACE::python::converter::detail::registry_lookup2

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/registered.hpp, строка 108 · function

```
registration const & PXR_BOOST_NAMESPACE::python::converter::detail::registry_lookup2(T & (*)())
```

AST · строки 108–112

```
110 Вызывает detail::register_shared_ptr1((T*)0)
111 Возвращает registry::lookup(type_id<T&>())
```

<a id="sym-768265"></a>

## PXR_BOOST_NAMESPACE::python::converter::detail::registry_lookup1

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/registered.hpp, строка 116 · function

```
registration const & PXR_BOOST_NAMESPACE::python::converter::detail::registry_lookup1(type<T>)
```

AST · строки 116–119

```
118 Возвращает registry_lookup2((T(*)())0)
```

<a id="sym-768266"></a>

## PXR_BOOST_NAMESPACE::python::converter::detail::registry_lookup1

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/registered.hpp, строка 122 · function

```
registration const & PXR_BOOST_NAMESPACE::python::converter::detail::registry_lookup1(type<const volatile void>)
```

AST · строки 122–126

```
124 Вызывает detail::register_shared_ptr1((void*)0)
125 Возвращает registry::lookup(type_id<void>())
```

<a id="sym-768267"></a>

## PXR_BOOST_NAMESPACE::python::converter::registration::registration

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/registrations.hpp, строка 44 · prototype

```
PXR_BOOST_NAMESPACE::python::converter::registration::registration(type_info target,bool is_shared_ptr=false)
```

[Разбор связанной реализации](symbols-0769.md#sym-768273)

<a id="sym-768268"></a>

## PXR_BOOST_NAMESPACE::python::converter::registration::~registration

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/registrations.hpp, строка 45 · prototype

```
PXR_BOOST_NAMESPACE::python::converter::registration::~registration()
```

Реализация для этой записи пока не установлена.

<a id="sym-768269"></a>

## PXR_BOOST_NAMESPACE::python::converter::registration::to_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/registrations.hpp, строка 48 · prototype

```
PyObject * PXR_BOOST_NAMESPACE::python::converter::registration::to_python(void const volatile *) const
```

Комментарий исходника

```
Convert the appropriately-typed data to Python
```

<a id="sym-768270"></a>

## PXR_BOOST_NAMESPACE::python::converter::registration::get_class_object

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/registrations.hpp, строка 52 · prototype

```
PyTypeObject * PXR_BOOST_NAMESPACE::python::converter::registration::get_class_object() const
```

Комментарий исходника

```
Return the class object, or raise an appropriate Python
exception if no class has been registered.
```

<a id="sym-768271"></a>

## PXR_BOOST_NAMESPACE::python::converter::registration::expected_from_python_type

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/registrations.hpp, строка 56 · prototype

```
PyTypeObject const * PXR_BOOST_NAMESPACE::python::converter::registration::expected_from_python_type() const
```

Комментарий исходника

```
Return common denominator of the python class objects,
convertable to target. Inspects the m_class_object and the value_chains.
```

<a id="sym-768272"></a>

## PXR_BOOST_NAMESPACE::python::converter::registration::to_python_target_type

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/registrations.hpp, строка 57 · prototype

```
PyTypeObject const * PXR_BOOST_NAMESPACE::python::converter::registration::to_python_target_type() const
```

Реализация для этой записи пока не установлена.

<a id="sym-768273"></a>

## PXR_BOOST_NAMESPACE::python::converter::registration::registration

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/registrations.hpp, строка 84 · function

```
PXR_BOOST_NAMESPACE::python::converter::registration::registration(type_info target_type,bool is_shared_ptr)
```

AST · строки 84–92

```
85 Инициализирует — : target_type(target_type) , lvalue_chain(0) , rvalue_chain(0) , m_class_object(0) , m_to_python(0) , m_to_python_target_type(0) , is_shared_ptr(is_shared_ptr)
92 Пустое тело функции.
```

<a id="sym-768274"></a>

## PXR_BOOST_NAMESPACE::python::converter::operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/registrations.hpp, строка 94 · function

```
bool PXR_BOOST_NAMESPACE::python::converter::operator <(registration const & lhs,registration const & rhs)
```

Результат определяет оператор < для левого операнда lhs.target_type и правого операнда rhs.target_type.

AST · строки 94–97

```
96 Возвращает lhs.target_type < rhs.target_type
```

<a id="sym-768275"></a>

## PXR_BOOST_NAMESPACE::python::converter::registry::lookup

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/registry.hpp, строка 30 · prototype

```
PXR_BOOST_PYTHON_DECL registration const & PXR_BOOST_NAMESPACE::python::converter::registry::lookup(type_info)
```

Комментарий исходника

```
Get the registration corresponding to the type, creating it if necessary
```

<a id="sym-768276"></a>

## PXR_BOOST_NAMESPACE::python::converter::registry::lookup_shared_ptr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/registry.hpp, строка 34 · prototype

```
PXR_BOOST_PYTHON_DECL registration const & PXR_BOOST_NAMESPACE::python::converter::registry::lookup_shared_ptr(type_info)
```

Комментарий исходника

```
Get the registration corresponding to the type, creating it if
necessary.  Use this first when the type is a shared_ptr.
```

<a id="sym-768277"></a>

## PXR_BOOST_NAMESPACE::python::converter::registry::query

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/registry.hpp, строка 37 · prototype

```
PXR_BOOST_PYTHON_DECL registration const * PXR_BOOST_NAMESPACE::python::converter::registry::query(type_info)
```

Комментарий исходника

```
Return a pointer to the corresponding registration, if one exists
```

<a id="sym-768278"></a>

## PXR_BOOST_NAMESPACE::python::converter::registry::insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/registry.hpp, строка 39 · prototype

```
PXR_BOOST_PYTHON_DECL void PXR_BOOST_NAMESPACE::python::converter::registry::insert(to_python_function_t,type_info,PyTypeObject const * (* to_python_target_type)()=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-768279"></a>

## PXR_BOOST_NAMESPACE::python::converter::registry::insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/registry.hpp, строка 42 · prototype

```
PXR_BOOST_PYTHON_DECL void PXR_BOOST_NAMESPACE::python::converter::registry::insert(convertible_function,type_info,PyTypeObject const * (* expected_pytype)()=0)
```

Комментарий исходника

```
Insert an lvalue from_python converter
```

<a id="sym-768280"></a>

## PXR_BOOST_NAMESPACE::python::converter::registry::insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/registry.hpp, строка 45 · prototype

```
PXR_BOOST_PYTHON_DECL void PXR_BOOST_NAMESPACE::python::converter::registry::insert(convertible_function,constructor_function,type_info,PyTypeObject const * (* expected_pytype)()=0)
```

Комментарий исходника

```
Insert an rvalue from_python converter
```

<a id="sym-768281"></a>

## PXR_BOOST_NAMESPACE::python::converter::registry::push_back

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/registry.hpp, строка 54 · prototype

```
PXR_BOOST_PYTHON_DECL void PXR_BOOST_NAMESPACE::python::converter::registry::push_back(convertible_function,constructor_function,type_info,PyTypeObject const * (* expected_pytype)()=0)
```

Комментарий исходника

```
Insert an rvalue from_python converter at the tail of the
chain. Used for implicit conversions
```

<a id="sym-768282"></a>

## PXR_BOOST_NAMESPACE::python::converter::detail::return_pointer_from_python::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/return_from_python.hpp, строка 39 · prototype

```
T PXR_BOOST_NAMESPACE::python::converter::detail::return_pointer_from_python::operator ()(PyObject *) const
```

[Разбор связанной реализации](symbols-0769.md#sym-768291)

<a id="sym-768283"></a>

## PXR_BOOST_NAMESPACE::python::converter::detail::return_reference_from_python::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/return_from_python.hpp, строка 46 · prototype

```
T PXR_BOOST_NAMESPACE::python::converter::detail::return_reference_from_python::operator ()(PyObject *) const
```

[Разбор связанной реализации](symbols-0769.md#sym-768290)

<a id="sym-768284"></a>

## PXR_BOOST_NAMESPACE::python::converter::detail::return_rvalue_from_python::return_rvalue_from_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/return_from_python.hpp, строка 54 · prototype

```
PXR_BOOST_NAMESPACE::python::converter::detail::return_rvalue_from_python::return_rvalue_from_python()
```

[Разбор связанной реализации](symbols-0769.md#sym-768288)

<a id="sym-768285"></a>

## PXR_BOOST_NAMESPACE::python::converter::detail::return_rvalue_from_python::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/return_from_python.hpp, строка 55 · prototype

```
result_type PXR_BOOST_NAMESPACE::python::converter::detail::return_rvalue_from_python::operator ()(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-768286"></a>

## PXR_BOOST_NAMESPACE::python::converter::detail::return_object_manager_from_python::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/return_from_python.hpp, строка 64 · prototype

```
result_type PXR_BOOST_NAMESPACE::python::converter::detail::return_object_manager_from_python::operator ()(PyObject *) const
```

Реализация для этой записи пока не установлена.

<a id="sym-768287"></a>

## PXR_BOOST_NAMESPACE::python::converter::return_from_python::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/return_from_python.hpp, строка 107 · function

```
result_type PXR_BOOST_NAMESPACE::python::converter::return_from_python::operator ()(PyObject * x) const
```

AST · строки 107–110

```
109 Вызывает (void_result_from_python)(x)
```

<a id="sym-768288"></a>

## PXR_BOOST_NAMESPACE::python::converter::detail::return_rvalue_from_python::return_rvalue_from_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/return_from_python.hpp, строка 119 · function

```
PXR_BOOST_NAMESPACE::python::converter::detail::return_rvalue_from_python::return_rvalue_from_python()
```

AST · строки 119–124

```
120 Инициализирует — : m_data( const_cast<registration*>(&registered<T>::converters) )
123 Пустое тело функции.
```

<a id="sym-768289"></a>

## PXR_BOOST_NAMESPACE::python::converter::detail::return_rvalue_from_python::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/return_from_python.hpp, строка 128 · function

```
return_rvalue_from_python<T>::result_type PXR_BOOST_NAMESPACE::python::converter::detail::return_rvalue_from_python::operator ()(PyObject * obj)
```

AST · строки 128–138

```
134 Объявляет — handle<> holder(obj);
136 Возвращает *(T*) (rvalue_result_from_python)(obj, m_data.stage1)
```

<a id="sym-768290"></a>

## PXR_BOOST_NAMESPACE::python::converter::detail::return_reference_from_python::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/return_from_python.hpp, строка 141 · function

```
T PXR_BOOST_NAMESPACE::python::converter::detail::return_reference_from_python::operator ()(PyObject * obj) const
```

AST · строки 141–146

```
143 Возвращает python::detail::void_ptr_to_reference( (reference_result_from_python)(obj, registered<T>::converters) , (T(*)())0)
```

<a id="sym-768291"></a>

## PXR_BOOST_NAMESPACE::python::converter::detail::return_pointer_from_python::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/return_from_python.hpp, строка 149 · function

```
T PXR_BOOST_NAMESPACE::python::converter::detail::return_pointer_from_python::operator ()(PyObject * obj) const
```

AST · строки 149–154

```
151 Возвращает T( (pointer_result_from_python)(obj, registered_pointee<T>::converters) )
```

<a id="sym-768292"></a>

## PXR_BOOST_NAMESPACE::python::converter::detail::return_object_manager_from_python::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/return_from_python.hpp, строка 157 · function

```
T PXR_BOOST_NAMESPACE::python::converter::detail::return_object_manager_from_python::operator ()(PyObject * obj) const
```

AST · строки 157–162

```
159 Возвращает T( object_manager_traits<T>::adopt(expect_non_null(obj)) )
```

<a id="sym-768293"></a>

## PXR_BOOST_NAMESPACE::python::converter::rvalue_from_python_data::PXR_BOOST_PYTHON_OFFSETOF

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/rvalue_from_python_data.hpp, строка 106 · prototype

```
static_assert (==0) PXR_BOOST_NAMESPACE::python::converter::rvalue_from_python_data::PXR_BOOST_PYTHON_OFFSETOF(rvalue_from_python_storage<T>,stage1)
```

Комментарий исходника

```
This must always be a POD struct with m_data its first member.
```

<a id="sym-768294"></a>

## PXR_BOOST_NAMESPACE::python::converter::rvalue_from_python_data::rvalue_from_python_data

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/rvalue_from_python_data.hpp, строка 110 · prototype

```
PXR_BOOST_NAMESPACE::python::converter::rvalue_from_python_data::rvalue_from_python_data(rvalue_from_python_stage1_data const &)
```

[Разбор связанной реализации](symbols-0769.md#sym-768299)

Комментарий исходника

```
The usual constructor
```

<a id="sym-768295"></a>

## PXR_BOOST_NAMESPACE::python::converter::rvalue_from_python_data::rvalue_from_python_data

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/rvalue_from_python_data.hpp, строка 115 · prototype

```
PXR_BOOST_NAMESPACE::python::converter::rvalue_from_python_data::rvalue_from_python_data(void * convertible)
```

[Разбор связанной реализации](symbols-0769.md#sym-768300)

Комментарий исходника

```
This constructor just sets m_convertible -- used by
implicitly_convertible<> to perform the final step of the
conversion, where the construct() function is already known.
```

<a id="sym-768296"></a>

## PXR_BOOST_NAMESPACE::python::converter::rvalue_from_python_data::rvalue_from_python_data

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/rvalue_from_python_data.hpp, строка 118 · prototype

```
PXR_BOOST_NAMESPACE::python::converter::rvalue_from_python_data::rvalue_from_python_data(rvalue_from_python_data const &)
```

Явное объявление · строки 118–118

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-768297"></a>

## PXR_BOOST_NAMESPACE::python::converter::rvalue_from_python_data::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/rvalue_from_python_data.hpp, строка 119 · prototype

```
rvalue_from_python_data & PXR_BOOST_NAMESPACE::python::converter::rvalue_from_python_data::operator =(rvalue_from_python_data const &)
```

Явное объявление · строки 119–119

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-768298"></a>

## PXR_BOOST_NAMESPACE::python::converter::rvalue_from_python_data::~rvalue_from_python_data

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/rvalue_from_python_data.hpp, строка 122 · prototype

```
PXR_BOOST_NAMESPACE::python::converter::rvalue_from_python_data::~rvalue_from_python_data()
```

[Разбор связанной реализации](symbols-0769.md#sym-768301)

Комментарий исходника

```
Destroys any object constructed in the storage.
```

<a id="sym-768299"></a>

## PXR_BOOST_NAMESPACE::python::converter::rvalue_from_python_data::rvalue_from_python_data

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/rvalue_from_python_data.hpp, строка 132 · function

```
PXR_BOOST_NAMESPACE::python::converter::rvalue_from_python_data::rvalue_from_python_data(rvalue_from_python_stage1_data const & _stage1)
```

Выполняет присваивание this->stage1 из _stage1. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 132–135

```
134 Записывает в this->stage1 значение _stage1
```

<a id="sym-768300"></a>

## PXR_BOOST_NAMESPACE::python::converter::rvalue_from_python_data::rvalue_from_python_data

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/rvalue_from_python_data.hpp, строка 138 · function

```
PXR_BOOST_NAMESPACE::python::converter::rvalue_from_python_data::rvalue_from_python_data(void * convertible)
```

Выполняет присваивание this->stage1.convertible из convertible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 138–141

```
140 Записывает в this->stage1.convertible значение convertible
```

<a id="sym-768301"></a>

## PXR_BOOST_NAMESPACE::python::converter::rvalue_from_python_data::~rvalue_from_python_data

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/rvalue_from_python_data.hpp, строка 144 · function

```
PXR_BOOST_NAMESPACE::python::converter::rvalue_from_python_data::~rvalue_from_python_data()
```

AST · строки 144–154

```
146 Если (this->stage1.convertible == this->storage.bytes)
148   Объявляет — size_t allocated = sizeof(this->storage);
149   Объявляет — void *ptr = this->storage.bytes;
150   Объявляет — void *aligned_storage = std::align(PXR_BOOST_NAMESPACE::python::detail::alignment_of<T>::value, 0, ptr, allocated);
152   Вызывает python::detail::destroy_referent<ref_type>(aligned_storage)
```

<a id="sym-768302"></a>

## PXR_BOOST_NAMESPACE::python::converter::shared_ptr_deleter::shared_ptr_deleter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/shared_ptr_deleter.hpp, строка 20 · prototype

```
PXR_BOOST_NAMESPACE::python::converter::shared_ptr_deleter::shared_ptr_deleter(handle<> owner)
```

Реализация для этой записи пока не установлена.

<a id="sym-768303"></a>

## PXR_BOOST_NAMESPACE::python::converter::shared_ptr_deleter::~shared_ptr_deleter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/shared_ptr_deleter.hpp, строка 21 · prototype

```
PXR_BOOST_NAMESPACE::python::converter::shared_ptr_deleter::~shared_ptr_deleter()
```

Реализация для этой записи пока не установлена.

<a id="sym-768304"></a>

## PXR_BOOST_NAMESPACE::python::converter::shared_ptr_deleter::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/shared_ptr_deleter.hpp, строка 23 · prototype

```
void PXR_BOOST_NAMESPACE::python::converter::shared_ptr_deleter::operator ()(void const *)
```

Реализация для этой записи пока не установлена.

<a id="sym-768305"></a>

## PXR_BOOST_NAMESPACE::python::converter::shared_ptr_from_python::shared_ptr_from_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/shared_ptr_from_python.hpp, строка 36 · function

```
PXR_BOOST_NAMESPACE::python::converter::shared_ptr_from_python::shared_ptr_from_python()
```

AST с фрагментами · строки 36–43

```
38 Вызывает converter::registry::insert(&convertible, &construct, type_id<SP<T> >() #ifndef PXR_BOOST_PYTHON_NO_PY_SIGNATURES , &converter::expected_from_python_type_direct<T>::get_pytype #endif )
```

<a id="sym-768306"></a>

## PXR_BOOST_NAMESPACE::python::converter::shared_ptr_from_python::convertible

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/shared_ptr_from_python.hpp, строка 46 · function

```
void * PXR_BOOST_NAMESPACE::python::converter::shared_ptr_from_python::convertible(PyObject * p)
```

AST · строки 46–52

```
48 Если (p == Py_None)
49   Возвращает p
51 Возвращает converter::get_lvalue_from_python(p, registered<T>::converters)
```

<a id="sym-768307"></a>

## PXR_BOOST_NAMESPACE::python::converter::shared_ptr_from_python::construct

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/shared_ptr_from_python.hpp, строка 54 · function

```
void PXR_BOOST_NAMESPACE::python::converter::shared_ptr_from_python::construct(PyObject * source,rvalue_from_python_stage1_data * data)
```

AST · строки 54–74

```
56 Объявляет — void* const storage = ((converter::rvalue_from_python_storage<SP<T> >*)data)->storage.bytes;
58 Если (data->convertible == source)
59   Операция — new (storage) SP<T>()
60 Иначе
62   Объявляет — void *const storage = ((converter::rvalue_from_python_storage<SP<T> >*)data)->storage.bytes;
64   Если (data->convertible == source)
65     Операция — new (storage) SP<T>()
66   Иначе
68     Объявляет — SP<void> hold_convertible_ref_count((void*)0, shared_ptr_deleter(handle<>(borrowed(source))) );
70     Операция — new (storage) SP<T>(hold_convertible_ref_count, static_cast<T*>(data->convertible))
73 Записывает в data->convertible значение storage
```

<a id="sym-768308"></a>

## PXR_BOOST_NAMESPACE::python::converter::shared_ptr_to_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/shared_ptr_to_python.hpp, строка 29 · function

```
PyObject * PXR_BOOST_NAMESPACE::python::converter::shared_ptr_to_python(boost::shared_ptr<T> const & x)
```

AST · строки 29–37

```
31 Если (!x)
32   Возвращает python::detail::none()
33 Иначе
33   Если (shared_ptr_deleter* d = boost::get_deleter<shared_ptr_deleter>(x))
34     Возвращает incref(d->owner.get())
35   Иначе
36     Возвращает converter::registered<boost::shared_ptr<T> const&>::converters.to_python(&x)
```

<a id="sym-768309"></a>

## PXR_BOOST_NAMESPACE::python::converter::shared_ptr_to_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/converter/shared_ptr_to_python.hpp, строка 41 · function

```
PyObject * PXR_BOOST_NAMESPACE::python::converter::shared_ptr_to_python(std::shared_ptr<T> const & x)
```

AST · строки 41–49

```
43 Если (!x)
44   Возвращает python::detail::none()
45 Иначе
45   Если (shared_ptr_deleter* d = std::get_deleter<shared_ptr_deleter>(x))
46     Возвращает incref(d->owner.get())
47   Иначе
48     Возвращает converter::registered<std::shared_ptr<T> const&>::converters.to_python(&x)
```

<a id="sym-768310"></a>

## PXR_BOOST_NAMESPACE::python::detail::member::member

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/data_members.hpp, строка 54 · function

```
PXR_BOOST_NAMESPACE::python::detail::member::member(Data Class::* which)
```

AST · строки 54–54

```
54 Инициализирует — : m_which(which)
54 Пустое тело функции.
```

<a id="sym-768311"></a>

## PXR_BOOST_NAMESPACE::python::detail::member::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/data_members.hpp, строка 56 · function

```
Data & PXR_BOOST_NAMESPACE::python::detail::member::operator ()(Class & c) const
```

Границы Ctags · строки 56–59

```
58 Возвращает c.*m_which
```

<a id="sym-768312"></a>

## PXR_BOOST_NAMESPACE::python::detail::member::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/data_members.hpp, строка 61 · function

```
void PXR_BOOST_NAMESPACE::python::detail::member::operator ()(Class & c,typename value_arg<Data>::type d) const
```

AST · строки 61–64

```
63 Записывает в c.*m_which значение d
```

<a id="sym-768313"></a>

## PXR_BOOST_NAMESPACE::python::detail::datum::datum

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/data_members.hpp, строка 75 · function

```
PXR_BOOST_NAMESPACE::python::detail::datum::datum(Data * which)
```

AST · строки 75–75

```
75 Инициализирует — : m_which(which)
75 Пустое тело функции.
```

<a id="sym-768314"></a>

## PXR_BOOST_NAMESPACE::python::detail::datum::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/data_members.hpp, строка 77 · function

```
Data & PXR_BOOST_NAMESPACE::python::detail::datum::operator ()() const
```

Границы Ctags · строки 77–80

```
79 Возвращает *m_which
```

<a id="sym-768315"></a>

## PXR_BOOST_NAMESPACE::python::detail::datum::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/data_members.hpp, строка 82 · function

```
void PXR_BOOST_NAMESPACE::python::detail::datum::operator ()(typename value_arg<Data>::type d) const
```

AST · строки 82–85

```
84 Записывает в *m_which значение d
```

<a id="sym-768316"></a>

## PXR_BOOST_NAMESPACE::python::detail::make_getter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/data_members.hpp, строка 156 · function

```
object PXR_BOOST_NAMESPACE::python::detail::make_getter(D * d,Policies const & policies,detail::false_,int)
```

AST · строки 156–161

```
158 Возвращает python::make_function( detail::datum<D>(d), policies, python::type_list<D&>() )
```

<a id="sym-768317"></a>

## PXR_BOOST_NAMESPACE::python::detail::make_getter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/data_members.hpp, строка 165 · function

```
object PXR_BOOST_NAMESPACE::python::detail::make_getter(D * d,not_specified,detail::false_,long)
```

AST · строки 165–169

```
167 Операция — typedef typename default_datum_getter_policy<D>::type policies;
168 Возвращает detail::make_getter(d, policies(), detail::false_(), 0)
```

<a id="sym-768318"></a>

## PXR_BOOST_NAMESPACE::python::detail::make_getter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/data_members.hpp, строка 173 · function

```
object PXR_BOOST_NAMESPACE::python::detail::make_getter(D C::* pm,Policies const & policies,detail::true_,int)
```

AST · строки 173–181

```
175 Операция — typedef C Class;
176 Возвращает python::make_function( detail::member<D,Class>(pm) , policies , python::type_list<D&,Class&>() )
```

<a id="sym-768319"></a>

## PXR_BOOST_NAMESPACE::python::detail::make_getter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/data_members.hpp, строка 185 · function

```
object PXR_BOOST_NAMESPACE::python::detail::make_getter(D C::* pm,not_specified,detail::true_,long)
```

AST · строки 185–189

```
187 Операция — typedef typename default_member_getter_policy<D>::type policies;
188 Возвращает detail::make_getter(pm, policies(), detail::true_(), 0)
```

<a id="sym-768320"></a>

## PXR_BOOST_NAMESPACE::python::detail::make_getter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/data_members.hpp, строка 193 · function

```
object PXR_BOOST_NAMESPACE::python::detail::make_getter(D & d,P & p,detail::false_,...)
```

AST · строки 193–197

```
196 Возвращает detail::make_getter(&d, p, detail::false_(), 0L)
```

<a id="sym-768321"></a>

## PXR_BOOST_NAMESPACE::python::detail::make_setter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/data_members.hpp, строка 209 · function

```
object PXR_BOOST_NAMESPACE::python::detail::make_setter(D * p,Policies const & policies,detail::false_,int)
```

AST · строки 209–214

```
211 Возвращает python::make_function( detail::datum<D>(p), policies, python::type_list<void,D const&>() )
```

<a id="sym-768322"></a>

## PXR_BOOST_NAMESPACE::python::detail::make_setter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/data_members.hpp, строка 218 · function

```
object PXR_BOOST_NAMESPACE::python::detail::make_setter(D C::* pm,Policies const & policies,detail::true_,int)
```

AST · строки 218–225

```
220 Возвращает python::make_function( detail::member<D,C>(pm) , policies , python::type_list<void, C&, D const&>() )
```

<a id="sym-768323"></a>

## PXR_BOOST_NAMESPACE::python::detail::make_setter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/data_members.hpp, строка 229 · function

```
object PXR_BOOST_NAMESPACE::python::detail::make_setter(D & x,Policies const & policies,detail::false_,...)
```

AST · строки 229–232

```
231 Возвращает detail::make_setter(&x, policies, detail::false_(), 0L)
```

<a id="sym-768324"></a>

## PXR_BOOST_NAMESPACE::python::make_getter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/data_members.hpp, строка 243 · function

```
object PXR_BOOST_NAMESPACE::python::make_getter(D & d,Policies const & policies)
```

AST · строки 243–246

```
245 Возвращает detail::make_getter(d, policies, detail::is_member_pointer<D>(), 0L)
```

<a id="sym-768325"></a>

## PXR_BOOST_NAMESPACE::python::make_getter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/data_members.hpp, строка 249 · function

```
object PXR_BOOST_NAMESPACE::python::make_getter(D const & d,Policies const & policies)
```

AST · строки 249–252

```
251 Возвращает detail::make_getter(d, policies, detail::is_member_pointer<D>(), 0L)
```

<a id="sym-768326"></a>

## PXR_BOOST_NAMESPACE::python::make_getter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/data_members.hpp, строка 255 · function

```
object PXR_BOOST_NAMESPACE::python::make_getter(D & x)
```

AST · строки 255–260

```
257 Объявляет — detail::not_specified policy = detail::not_specified();
259 Возвращает detail::make_getter(x, policy, detail::is_member_pointer<D>(), 0L)
```

<a id="sym-768327"></a>

## PXR_BOOST_NAMESPACE::python::make_getter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/data_members.hpp, строка 263 · function

```
object PXR_BOOST_NAMESPACE::python::make_getter(D const & d)
```

AST · строки 263–268

```
265 Объявляет — detail::not_specified policy = detail::not_specified();
267 Возвращает detail::make_getter(d, policy, detail::is_member_pointer<D>(), 0L)
```

<a id="sym-768328"></a>

## PXR_BOOST_NAMESPACE::python::make_setter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/data_members.hpp, строка 278 · function

```
object PXR_BOOST_NAMESPACE::python::make_setter(D & x,Policies const & policies)
```

AST · строки 278–281

```
280 Возвращает detail::make_setter(x, policies, detail::is_member_pointer<D>(), 0)
```

<a id="sym-768329"></a>

## PXR_BOOST_NAMESPACE::python::make_setter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/data_members.hpp, строка 284 · function

```
object PXR_BOOST_NAMESPACE::python::make_setter(D const & x,Policies const & policies)
```

AST · строки 284–287

```
286 Возвращает detail::make_setter(x, policies, detail::is_member_pointer<D>(), 0)
```

<a id="sym-768330"></a>

## PXR_BOOST_NAMESPACE::python::make_setter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/data_members.hpp, строка 290 · function

```
object PXR_BOOST_NAMESPACE::python::make_setter(D & x)
```

AST · строки 290–293

```
292 Возвращает detail::make_setter(x, default_call_policies(), detail::is_member_pointer<D>(), 0)
```

<a id="sym-768331"></a>

## PXR_BOOST_NAMESPACE::python::make_setter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/data_members.hpp, строка 296 · function

```
object PXR_BOOST_NAMESPACE::python::make_setter(D const & x)
```

AST · строки 296–299

```
298 Возвращает detail::make_setter(x, default_call_policies(), detail::is_member_pointer<D>(), 0)
```

<a id="sym-768332"></a>

## PXR_BOOST_NAMESPACE::python::detail::def_from_helper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/def.hpp, строка 42 · function

```
void PXR_BOOST_NAMESPACE::python::detail::def_from_helper(char const * name,F const & fn,Helper const & helper)
```

AST с фрагментами · строки 42–57

```
46 Объявляет — [[maybe_unused]] typedef typename error::multiple_functions_passed_to_def< Helper::has_default_implementation >::type assertion;
50 Вызывает detail::scope_setattr_doc( name, PXR_BOOST_NAMESPACE::python::make_function( fn , helper.policies() , helper.keywords()) , helper.doc() )
```

<a id="sym-768333"></a>

## PXR_BOOST_NAMESPACE::python::detail::def_maybe_overloads

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/def.hpp, строка 67 · function

```
void PXR_BOOST_NAMESPACE::python::detail::def_maybe_overloads(char const * name,Fn fn,A1 const & a1,...)
```

AST · строки 67–74

```
73 Вызывает detail::def_from_helper(name, fn, def_helper<A1>(a1))
```

<a id="sym-768334"></a>

## PXR_BOOST_NAMESPACE::python::detail::def_maybe_overloads

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/def.hpp, строка 77 · function

```
void PXR_BOOST_NAMESPACE::python::detail::def_maybe_overloads(char const * name,SigT sig,StubsT const & stubs,detail::overloads_base const *)
```

AST · строки 77–87

```
83 Объявляет — scope current;
85 Вызывает detail::define_with_defaults( name, stubs, current, detail::get_signature(sig))
```

<a id="sym-768335"></a>

## PXR_BOOST_NAMESPACE::python::detail::make_function1

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/def.hpp, строка 90 · function

```
object PXR_BOOST_NAMESPACE::python::detail::make_function1(T fn,...)
```

Возвращает результат make_function с аргументами fn. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–90

```
90 Возвращает make_function(fn)
```

<a id="sym-768336"></a>

## PXR_BOOST_NAMESPACE::python::detail::make_function1

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/def.hpp, строка 93 · function

```
object PXR_BOOST_NAMESPACE::python::detail::make_function1(object const & x,object const *)
```

AST · строки 93–93

```
93 Возвращает x
```

<a id="sym-768337"></a>

## PXR_BOOST_NAMESPACE::python::def

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/def.hpp, строка 97 · function

```
void PXR_BOOST_NAMESPACE::python::def(char const * name,Fn fn)
```

AST · строки 97–100

```
99 Вызывает detail::scope_setattr_doc(name, detail::make_function1(fn, &fn), 0)
```

<a id="sym-768338"></a>

## PXR_BOOST_NAMESPACE::python::def

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/def.hpp, строка 103 · function

```
void PXR_BOOST_NAMESPACE::python::def(char const * name,Arg1T arg1,Arg2T const & arg2)
```

Передаёт управление detail::def_maybe_overloads с аргументами name, arg1, arg2, &arg2. Сам вызов записан как отдельная инструкция.

AST · строки 103–106

```
105 Вызывает detail::def_maybe_overloads(name, arg1, arg2, &arg2)
```

<a id="sym-768339"></a>

## PXR_BOOST_NAMESPACE::python::def

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/def.hpp, строка 109 · function

```
void PXR_BOOST_NAMESPACE::python::def(char const * name,F f,A1 const & a1,A2 const & a2)
```

AST · строки 109–112

```
111 Вызывает detail::def_from_helper(name, f, detail::def_helper<A1,A2>(a1,a2))
```

<a id="sym-768340"></a>

## PXR_BOOST_NAMESPACE::python::def

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/def.hpp, строка 115 · function

```
void PXR_BOOST_NAMESPACE::python::def(char const * name,F f,A1 const & a1,A2 const & a2,A3 const & a3)
```

AST · строки 115–118

```
117 Вызывает detail::def_from_helper(name, f, detail::def_helper<A1,A2,A3>(a1,a2,a3))
```

<a id="sym-768341"></a>

## PXR_BOOST_NAMESPACE::python::def_visitor_access::visit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/def_visitor.hpp, строка 29 · function

```
void PXR_BOOST_NAMESPACE::python::def_visitor_access::visit(V const & v,classT & c)
```

AST · строки 29–32

```
31 Вызывает v.derived_visitor().visit(c)
```

<a id="sym-768342"></a>

## PXR_BOOST_NAMESPACE::python::def_visitor_access::visit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/def_visitor.hpp, строка 36 · function

```
void PXR_BOOST_NAMESPACE::python::def_visitor_access::visit(V const & v,classT & c,char const * name,OptionalArgs const & options)
```

AST · строки 36–44

```
43 Вызывает v.derived_visitor().visit(c, name, options)
```

<a id="sym-768343"></a>

## PXR_BOOST_NAMESPACE::python::def_visitor::visit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/def_visitor.hpp, строка 58 · function

```
void PXR_BOOST_NAMESPACE::python::def_visitor::visit(classT & c) const
```

Передаёт управление def_visitor_access::visit с аргументами *this, c. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает def_visitor_access::visit(*this, c)
```

<a id="sym-768344"></a>

## PXR_BOOST_NAMESPACE::python::def_visitor::visit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/def_visitor.hpp, строка 65 · function

```
void PXR_BOOST_NAMESPACE::python::def_visitor::visit(classT & c,char const * name,OptionalArgs const & options) const
```

Передаёт управление def_visitor_access::visit с аргументами *this, c, name, options. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает def_visitor_access::visit(*this, c, name, options)
```

<a id="sym-768345"></a>

## PXR_BOOST_NAMESPACE::python::def_visitor::derived_visitor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/def_visitor.hpp, строка 71 · function

```
DerivedVisitor const & PXR_BOOST_NAMESPACE::python::def_visitor::derived_visitor() const
```

Границы Ctags · строки 71–74

```
73 Возвращает static_cast<DerivedVisitor const&>(*this)
```

<a id="sym-768346"></a>

## PXR_BOOST_NAMESPACE::python::default_call_policies::precall

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/default_call_policies.hpp, строка 45 · function

```
bool PXR_BOOST_NAMESPACE::python::default_call_policies::precall(ArgumentPackage const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 45–48

```
47 Возвращает true
```

<a id="sym-768347"></a>

## PXR_BOOST_NAMESPACE::python::default_call_policies::postcall

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/default_call_policies.hpp, строка 52 · function

```
PyObject * PXR_BOOST_NAMESPACE::python::default_call_policies::postcall(ArgumentPackage const &,PyObject * result)
```

AST · строки 52–55

```
54 Возвращает result
```

<a id="sym-768348"></a>

## PXR_BOOST_NAMESPACE::python::detail::aix_init_module

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/aix_init_module.hpp, строка 30 · prototype

```
void PXR_BOOST_NAMESPACE::python::detail::aix_init_module(so_load_function,char const * name,void (* init_module)())
```

Реализация для этой записи пока не установлена.

<a id="sym-768349"></a>

## PXR_BOOST_NAMESPACE::python::get_managed_object

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/borrowed_ptr.hpp, строка 81 · function

```
T * PXR_BOOST_NAMESPACE::python::get_managed_object(detail::borrowed<T> const volatile * p,tag_t)
```

AST · строки 81–84

```
83 Возвращает (T*)p
```

<a id="sym-768350"></a>

## PXR_BOOST_NAMESPACE::python::detail::policies_holder::policies_holder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/caller.hpp, строка 52 · function

```
PXR_BOOST_NAMESPACE::python::detail::policies_holder::policies_holder(Policies const & p)
```

AST · строки 52–52

```
52 Инициализирует — : m_p(p)
52 Пустое тело функции.
```

<a id="sym-768351"></a>

## PXR_BOOST_NAMESPACE::python::detail::policies_holder::second

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/caller.hpp, строка 53 · function

```
Policies & PXR_BOOST_NAMESPACE::python::detail::policies_holder::second()
```

Границы Ctags · строки 53–53

```
53 Возвращает m_p
```

<a id="sym-768352"></a>

## PXR_BOOST_NAMESPACE::python::detail::policies_holder::second

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/caller.hpp, строка 54 · function

```
Policies const & PXR_BOOST_NAMESPACE::python::detail::policies_holder::second() const
```

Границы Ctags · строки 54–54

```
54 Возвращает m_p
```

<a id="sym-768353"></a>

## PXR_BOOST_NAMESPACE::python::detail::policies_holder::policies_holder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/caller.hpp, строка 64 · function

```
PXR_BOOST_NAMESPACE::python::detail::policies_holder::policies_holder(Policies const & p)
```

AST · строки 64–64

```
64 Инициализирует — : Policies(p)
64 Пустое тело функции.
```

<a id="sym-768354"></a>

## PXR_BOOST_NAMESPACE::python::detail::policies_holder::second

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/caller.hpp, строка 65 · function

```
Policies & PXR_BOOST_NAMESPACE::python::detail::policies_holder::second()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 65–65

```
65 Возвращает *this
```

<a id="sym-768355"></a>

## PXR_BOOST_NAMESPACE::python::detail::policies_holder::second

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/caller.hpp, строка 66 · function

```
Policies const & PXR_BOOST_NAMESPACE::python::detail::policies_holder::second() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 66–66

```
66 Возвращает *this
```

<a id="sym-768356"></a>

## PXR_BOOST_NAMESPACE::python::detail::function_and_policies::function_and_policies

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/caller.hpp, строка 72 · function

```
PXR_BOOST_NAMESPACE::python::detail::function_and_policies::function_and_policies(F const & f,Policies const & p)
```

AST · строки 72–73

```
73 Инициализирует — : policies_holder<Policies>(p), m_f(f)
73 Пустое тело функции.
```

<a id="sym-768357"></a>

## PXR_BOOST_NAMESPACE::python::detail::function_and_policies::first

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/caller.hpp, строка 75 · function

```
F & PXR_BOOST_NAMESPACE::python::detail::function_and_policies::first()
```

Границы Ctags · строки 75–75

```
75 Возвращает m_f
```

<a id="sym-768358"></a>

## PXR_BOOST_NAMESPACE::python::detail::function_and_policies::first

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/caller.hpp, строка 76 · function

```
F const & PXR_BOOST_NAMESPACE::python::detail::function_and_policies::first() const
```

Границы Ctags · строки 76–76

```
76 Возвращает m_f
```

<a id="sym-768359"></a>

## PXR_BOOST_NAMESPACE::python::detail::get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/caller.hpp, строка 83 · function

```
PyObject * PXR_BOOST_NAMESPACE::python::detail::get(detail::mpl2::int_<N>,PyObject * const & args_)
```

Возвращает результат PyTuple_GET_ITEM с аргументами args_,N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает PyTuple_GET_ITEM(args_,N)
```

<a id="sym-768360"></a>

## PXR_BOOST_NAMESPACE::python::detail::arity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/caller.hpp, строка 88 · function

```
Py_ssize_t PXR_BOOST_NAMESPACE::python::detail::arity(PyObject * const & args_)
```

Возвращает результат PyTuple_GET_SIZE с аргументами args_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает PyTuple_GET_SIZE(args_)
```

<a id="sym-768361"></a>

## PXR_BOOST_NAMESPACE::python::detail::create_result_converter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/caller.hpp, строка 112 · function

```
ResultConverter PXR_BOOST_NAMESPACE::python::detail::create_result_converter(ArgPackage const & args_,ResultConverter *,converter::context_result_converter *)
```

Возвращает результат ResultConverter с аргументами args_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–119

```
118 Возвращает ResultConverter(args_)
```

<a id="sym-768362"></a>

## PXR_BOOST_NAMESPACE::python::detail::create_result_converter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/caller.hpp, строка 122 · function

```
ResultConverter PXR_BOOST_NAMESPACE::python::detail::create_result_converter(ArgPackage const &,ResultConverter *,...)
```

Возвращает результат ResultConverter без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–129

```
128 Возвращает ResultConverter()
```

<a id="sym-768363"></a>

## PXR_BOOST_NAMESPACE::python::detail::converter_target_type::get_pytype

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/caller.hpp, строка 135 · function

```
PyTypeObject const * PXR_BOOST_NAMESPACE::python::detail::converter_target_type::get_pytype()
```

AST · строки 135–138

```
137 Возвращает create_result_converter((PyObject*)0, (ResultConverter *)0, (ResultConverter *)0).get_pytype()
```

<a id="sym-768364"></a>

## PXR_BOOST_NAMESPACE::python::detail::converter_target_type::get_pytype

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/caller.hpp, строка 144 · function

```
PyTypeObject const * PXR_BOOST_NAMESPACE::python::detail::converter_target_type::get_pytype()
```

AST · строки 144–147

```
146 Возвращает 0
```

<a id="sym-768365"></a>

## PXR_BOOST_NAMESPACE::python::detail::get_ret

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/caller.hpp, строка 152 · function

```
const signature_element * PXR_BOOST_NAMESPACE::python::detail::get_ret()
```

AST · строки 152–164

```
154 Операция — typedef typename Policies::template extract_return_type<Sig>::type rtype;
155 Операция — typedef typename select_result_converter<Policies, rtype>::type result_converter;
157 Объявляет — static const signature_element ret = { (detail::is_void<rtype>::value ? "void" : type_id<rtype>().name()) , &detail::converter_target_type<result_converter>::get_pytype , indirect_traits::is_reference_to_non_const<rtype>::value };
163 Возвращает &ret
```

<a id="sym-768366"></a>

## PXR_BOOST_NAMESPACE::python::detail::caller::caller

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/caller.hpp, строка 213 · function

```
PXR_BOOST_NAMESPACE::python::detail::caller::caller(F f,CallPolicies p)
```

AST · строки 213–213

```
213 Инициализирует — : base(f,p)
213 Пустое тело функции.
```

<a id="sym-768367"></a>

## PXR_BOOST_NAMESPACE::python::detail::caller_arity::impl::impl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/caller.hpp, строка 228 · function

```
PXR_BOOST_NAMESPACE::python::detail::caller_arity::impl::impl(F f,Policies p)
```

AST · строки 228–228

```
228 Инициализирует — : m_data(f,p)
228 Пустое тело функции.
```

<a id="sym-768368"></a>

## PXR_BOOST_NAMESPACE::python::detail::caller_arity::impl::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/caller.hpp, строка 230 · function

```
PyObject * PXR_BOOST_NAMESPACE::python::detail::caller_arity::impl::operator ()(PyObject * args_,PyObject *)
```

AST · строки 230–262

```
235 Операция — typedef Ret result_t;
236 Операция — typedef typename select_result_converter<Policies, result_t>::type result_converter;
237 Операция — typedef typename Policies::argument_package argument_package;
239 Объявляет — argument_package inner_args(args_);
241 Возвращает [&](auto... arg) -> PyObject* { if ((!arg.convertible() || ...)) { return 0; } // all converters have been checked. Now we can do the // precall part of the policy if (!m_data.second().precall(inner_args)) return 0; PyObject* result = detail::invoke( detail::invoke_tag<result_t,F>() , create_result_converter(args_, (result_converter*)0, (result_converter*)0) , m_data.first() , arg... ); return m_data.second().postcall(inner_args, result); }(arg_from_python<Args>(get(detail::mpl2::int_<N>(), inner_args))...)
```

<a id="sym-768369"></a>

## PXR_BOOST_NAMESPACE::python::detail::caller_arity::impl::operator ()::__anon272150e20202

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/caller.hpp, строка 242 · function

```
PyObject * PXR_BOOST_NAMESPACE::python::detail::caller_arity::impl::operator ()::__anon272150e20202(auto... arg)
```

Лямбда AST · строки 242–261

```
241 Захват лямбды — [&]
243 Если ((!arg.convertible() || ...))
244   Возвращает 0
249 Если (!m_data.second().precall(inner_args))
250   Возвращает 0
252 Объявляет — PyObject* result = detail::invoke( detail::invoke_tag<result_t,F>() , create_result_converter(args_, (result_converter*)0, (result_converter*)0) , m_data.first() , arg... );
259 Возвращает m_data.second().postcall(inner_args, result)
```

<a id="sym-768370"></a>

## PXR_BOOST_NAMESPACE::python::detail::caller_arity::impl::min_arity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/caller.hpp, строка 264 · function

```
unsigned PXR_BOOST_NAMESPACE::python::detail::caller_arity::impl::min_arity()
```

AST · строки 264–264

```
264 Возвращает sizeof...(N)
```

<a id="sym-768371"></a>

## PXR_BOOST_NAMESPACE::python::detail::caller_arity::impl::signature

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/caller.hpp, строка 266 · function

```
py_func_sig_info PXR_BOOST_NAMESPACE::python::detail::caller_arity::impl::signature()
```

AST · строки 266–281

```
268 Объявляет — const signature_element * sig = detail::signature<Sig>::elements();
269 Ветка препроцессора — #ifndef PXR_BOOST_PYTHON_NO_PY_SIGNATURES
273   Объявляет — const signature_element * ret = detail::get_ret<Policies, Sig>();
275   Объявляет — py_func_sig_info res = {sig, ret };
276   Ветка препроцессора — #else
277     Объявляет — py_func_sig_info res = {sig, sig };
280 Возвращает res
```

<a id="sym-768372"></a>

## PXR_BOOST_NAMESPACE::python::detail::construct_pointee

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/construct.hpp, строка 19 · function

```
void PXR_BOOST_NAMESPACE::python::detail::construct_pointee(void * storage,Arg & x,T const volatile *)
```

AST · строки 19–22

```
21 Операция — new (storage) T(x)
```

<a id="sym-768373"></a>

## PXR_BOOST_NAMESPACE::python::detail::construct_referent_impl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/construct.hpp, строка 25 · function

```
void PXR_BOOST_NAMESPACE::python::detail::construct_referent_impl(void * storage,Arg & x,T & (*)())
```

AST · строки 25–28

```
27 Вызывает construct_pointee(storage, x, (T*)0)
```

<a id="sym-768374"></a>

## PXR_BOOST_NAMESPACE::python::detail::construct_referent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/construct.hpp, строка 31 · function

```
void PXR_BOOST_NAMESPACE::python::detail::construct_referent(void * storage,Arg const & x,T (* tag)()=0)
```

Передаёт управление construct_referent_impl с аргументами storage, x, tag. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает construct_referent_impl(storage, x, tag)
```

<a id="sym-768375"></a>

## PXR_BOOST_NAMESPACE::python::detail::construct_referent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/construct.hpp, строка 37 · function

```
void PXR_BOOST_NAMESPACE::python::detail::construct_referent(void * storage,Arg & x,T (* tag)()=0)
```

Передаёт управление construct_referent_impl с аргументами storage, x, tag. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает construct_referent_impl(storage, x, tag)
```

<a id="sym-768376"></a>

## PXR_BOOST_NAMESPACE::python::detail::convertible::check

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/convertible.hpp, строка 32 · function

```
no_convertible PXR_BOOST_NAMESPACE::python::detail::convertible::check(...)
```

AST · строки 32–32

```
32 Возвращает 0
```

<a id="sym-768377"></a>

## PXR_BOOST_NAMESPACE::python::detail::convertible::check

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/convertible.hpp, строка 33 · function

```
yes_convertible PXR_BOOST_NAMESPACE::python::detail::convertible::check(Target)
```

AST · строки 33–33

```
33 Возвращает 0
```

<a id="sym-768378"></a>

## PXR_BOOST_NAMESPACE::python::detail::dealloc

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/dealloc.hpp, строка 20 · function

```
void PXR_BOOST_NAMESPACE::python::detail::dealloc(PyObject * self)
```

Передаёт управление PyObject_Del с аргументами self. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает PyObject_Del(self)
```

<a id="sym-768379"></a>

## PXR_BOOST_NAMESPACE::python::detail::decorated_type_info::decorated_type_info

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/decorated_type_id.hpp, строка 26 · prototype

```
PXR_BOOST_NAMESPACE::python::detail::decorated_type_info::decorated_type_info(type_info,decoration=decoration ())
```

[Разбор связанной реализации](symbols-0769.md#sym-768388)

<a id="sym-768380"></a>

## PXR_BOOST_NAMESPACE::python::detail::decorated_type_info::operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/decorated_type_id.hpp, строка 28 · prototype

```
bool PXR_BOOST_NAMESPACE::python::detail::decorated_type_info::operator <(decorated_type_info const & rhs) const
```

[Разбор связанной реализации](symbols-0769.md#sym-768389)

<a id="sym-768381"></a>

## PXR_BOOST_NAMESPACE::python::detail::decorated_type_info::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/decorated_type_id.hpp, строка 29 · prototype

```
bool PXR_BOOST_NAMESPACE::python::detail::decorated_type_info::operator ==(decorated_type_info const & rhs) const
```

[Разбор связанной реализации](symbols-0769.md#sym-768390)

<a id="sym-768382"></a>

## PXR_BOOST_NAMESPACE::python::detail::decorated_type_info::operator >

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/decorated_type_id.hpp, строка 31 · prototype

```
bool PXR_BOOST_NAMESPACE::python::detail::decorated_type_info::operator >(decorated_type_info const & rhs) const
```

[Разбор связанной реализации](symbols-0769.md#sym-768391)

<a id="sym-768383"></a>

## PXR_BOOST_NAMESPACE::python::detail::decorated_type_info::operator <=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/decorated_type_id.hpp, строка 32 · prototype

```
bool PXR_BOOST_NAMESPACE::python::detail::decorated_type_info::operator <=(decorated_type_info const & rhs) const
```

[Разбор связанной реализации](symbols-0769.md#sym-768392)

<a id="sym-768384"></a>

## PXR_BOOST_NAMESPACE::python::detail::decorated_type_info::operator >=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/decorated_type_id.hpp, строка 33 · prototype

```
bool PXR_BOOST_NAMESPACE::python::detail::decorated_type_info::operator >=(decorated_type_info const & rhs) const
```

[Разбор связанной реализации](symbols-0769.md#sym-768393)

<a id="sym-768385"></a>

## PXR_BOOST_NAMESPACE::python::detail::decorated_type_info::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/decorated_type_id.hpp, строка 34 · prototype

```
bool PXR_BOOST_NAMESPACE::python::detail::decorated_type_info::operator !=(decorated_type_info const & rhs) const
```

[Разбор связанной реализации](symbols-0769.md#sym-768394)

<a id="sym-768386"></a>

## PXR_BOOST_NAMESPACE::python::detail::decorated_type_info::operator type_info const&

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/decorated_type_id.hpp, строка 38 · prototype

```
PXR_BOOST_NAMESPACE::python::detail::decorated_type_info::operator type_info const&() const
```

[Разбор связанной реализации](symbols-0769.md#sym-768395)

<a id="sym-768387"></a>

## PXR_BOOST_NAMESPACE::python::detail::decorated_type_id

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/decorated_type_id.hpp, строка 48 · function

```
decorated_type_info PXR_BOOST_NAMESPACE::python::detail::decorated_type_id(type<T> * =0)
```

Границы Ctags · строки 48–60

```
50 Возвращает decorated_type_info( type_id<T>() , decorated_type_info::decoration( (is_const<T>::value || indirect_traits::is_reference_to_const<T>::value ? decorated_type_info::const_ : 0) | (is_volatile<T>::value || indirect_traits::is_reference_to_volatile<T>::value ? decorated_type_info::volatile_ : 0) | (is_reference<T>::value ? decorated_type_info::reference : 0) ) )
```

<a id="sym-768388"></a>

## PXR_BOOST_NAMESPACE::python::detail::decorated_type_info::decorated_type_info

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/decorated_type_id.hpp, строка 62 · function

```
PXR_BOOST_NAMESPACE::python::detail::decorated_type_info::decorated_type_info(type_info base_t,decoration decoration)
```

AST · строки 62–66

```
63 Инициализирует — : m_decoration(decoration) , m_base_type(base_t)
65 Пустое тело функции.
```

<a id="sym-768389"></a>

## PXR_BOOST_NAMESPACE::python::detail::decorated_type_info::operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/decorated_type_id.hpp, строка 68 · function

```
bool PXR_BOOST_NAMESPACE::python::detail::decorated_type_info::operator <(decorated_type_info const & rhs) const
```

AST · строки 68–73

```
70 Возвращает m_decoration < rhs.m_decoration || (m_decoration == rhs.m_decoration && m_base_type < rhs.m_base_type)
```

<a id="sym-768390"></a>

## PXR_BOOST_NAMESPACE::python::detail::decorated_type_info::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/decorated_type_id.hpp, строка 75 · function

```
bool PXR_BOOST_NAMESPACE::python::detail::decorated_type_info::operator ==(decorated_type_info const & rhs) const
```

AST · строки 75–78

```
77 Возвращает m_decoration == rhs.m_decoration && m_base_type == rhs.m_base_type
```

<a id="sym-768391"></a>

## PXR_BOOST_NAMESPACE::python::detail::decorated_type_info::operator >

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/decorated_type_id.hpp, строка 80 · function

```
bool PXR_BOOST_NAMESPACE::python::detail::decorated_type_info::operator >(decorated_type_info const & rhs) const
```

AST · строки 80–83

```
82 Возвращает rhs < *this
```

<a id="sym-768392"></a>

## PXR_BOOST_NAMESPACE::python::detail::decorated_type_info::operator <=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/decorated_type_id.hpp, строка 85 · function

```
bool PXR_BOOST_NAMESPACE::python::detail::decorated_type_info::operator <=(decorated_type_info const & rhs) const
```

AST · строки 85–88

```
87 Возвращает !(rhs < *this)
```

<a id="sym-768393"></a>

## PXR_BOOST_NAMESPACE::python::detail::decorated_type_info::operator >=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/decorated_type_id.hpp, строка 90 · function

```
bool PXR_BOOST_NAMESPACE::python::detail::decorated_type_info::operator >=(decorated_type_info const & rhs) const
```

AST · строки 90–93

```
92 Возвращает !(*this < rhs)
```

<a id="sym-768394"></a>

## PXR_BOOST_NAMESPACE::python::detail::decorated_type_info::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/decorated_type_id.hpp, строка 95 · function

```
bool PXR_BOOST_NAMESPACE::python::detail::decorated_type_info::operator !=(decorated_type_info const & rhs) const
```

AST · строки 95–98

```
97 Возвращает !(*this == rhs)
```

<a id="sym-768395"></a>

## PXR_BOOST_NAMESPACE::python::detail::decorated_type_info::operator type_info const&

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/decorated_type_id.hpp, строка 100 · function

```
PXR_BOOST_NAMESPACE::python::detail::decorated_type_info::operator type_info const&() const
```

Границы Ctags · строки 100–103

```
102 Возвращает m_base_type
```

<a id="sym-768396"></a>

## PXR_BOOST_NAMESPACE::python::detail::operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/decorated_type_id.hpp, строка 105 · prototype

```
PXR_BOOST_PYTHON_DECL std::ostream & PXR_BOOST_NAMESPACE::python::detail::operator <<(std::ostream &,decorated_type_info const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-768397"></a>

## PXR_BOOST_NAMESPACE::python::detail::decref_guard::decref_guard

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/decref_guard.hpp, строка 20 · function

```
PXR_BOOST_NAMESPACE::python::detail::decref_guard::decref_guard(PyObject * o)
```

AST · строки 20–20

```
20 Инициализирует — : obj(o)
20 Пустое тело функции.
```

<a id="sym-768398"></a>

## PXR_BOOST_NAMESPACE::python::detail::decref_guard::~decref_guard

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/decref_guard.hpp, строка 21 · function

```
PXR_BOOST_NAMESPACE::python::detail::decref_guard::~decref_guard()
```

Передаёт управление Py_XDECREF с аргументами obj. Сам вызов записан как отдельная инструкция.

AST · строки 21–21

```
21 Вызывает Py_XDECREF(obj)
```

<a id="sym-768399"></a>

## PXR_BOOST_NAMESPACE::python::detail::decref_guard::cancel

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/decref_guard.hpp, строка 22 · function

```
void PXR_BOOST_NAMESPACE::python::detail::decref_guard::cancel()
```

Выполняет присваивание obj из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 22–22

```
22 Записывает в obj значение 0
```

<a id="sym-768400"></a>

## PXR_BOOST_NAMESPACE::python::detail::tuple_extract::compute_index

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/def_helper.hpp, строка 47 · function

```
size_t PXR_BOOST_NAMESPACE::python::detail::tuple_extract::compute_index()
```

AST · строки 47–53

```
49 Объявляет — size_t idx = 0;
50 Объявляет — [[maybe_unused]] const bool found_match = ((match_t<T>::value ? true : (++idx, false)) || ...);
52 Возвращает idx
```

<a id="sym-768401"></a>

## PXR_BOOST_NAMESPACE::python::detail::tuple_extract::extract

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/def_helper.hpp, строка 62 · function

```
result_type PXR_BOOST_NAMESPACE::python::detail::tuple_extract::extract(tuple_type const & x)
```

AST · строки 62–65

```
64 Возвращает std::get<match_index>(x)
```

<a id="sym-768402"></a>

## PXR_BOOST_NAMESPACE::python::detail::def_helper::def_helper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/def_helper.hpp, строка 147 · function

```
PXR_BOOST_NAMESPACE::python::detail::def_helper::def_helper(T1 const & a1)
```

AST · строки 147–147

```
147 Инициализирует — : m_all(a1,m_nil,m_nil,m_nil,{},{},{},{})
147 Пустое тело функции.
```

<a id="sym-768403"></a>

## PXR_BOOST_NAMESPACE::python::detail::def_helper::def_helper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/def_helper.hpp, строка 148 · function

```
PXR_BOOST_NAMESPACE::python::detail::def_helper::def_helper(T1 const & a1,T2 const & a2)
```

AST · строки 148–148

```
148 Инициализирует — : m_all(a1,a2,m_nil,m_nil,{},{},{},{})
148 Пустое тело функции.
```

<a id="sym-768404"></a>

## PXR_BOOST_NAMESPACE::python::detail::def_helper::def_helper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/def_helper.hpp, строка 149 · function

```
PXR_BOOST_NAMESPACE::python::detail::def_helper::def_helper(T1 const & a1,T2 const & a2,T3 const & a3)
```

AST · строки 149–149

```
149 Инициализирует — : m_all(a1,a2,a3,m_nil,{},{},{},{})
149 Пустое тело функции.
```

<a id="sym-768405"></a>

## PXR_BOOST_NAMESPACE::python::detail::def_helper::def_helper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/def_helper.hpp, строка 150 · function

```
PXR_BOOST_NAMESPACE::python::detail::def_helper::def_helper(T1 const & a1,T2 const & a2,T3 const & a3,T4 const & a4)
```

AST · строки 150–150

```
150 Инициализирует — : m_all(a1,a2,a3,a4,{},{},{},{})
150 Пустое тело функции.
```

<a id="sym-768406"></a>

## PXR_BOOST_NAMESPACE::python::detail::def_helper::doc

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/def_helper.hpp, строка 165 · function

```
char const * PXR_BOOST_NAMESPACE::python::detail::def_helper::doc() const
```

AST · строки 165–168

```
167 Возвращает doc_extract<all_t>::extract(m_all)
```

<a id="sym-768407"></a>

## PXR_BOOST_NAMESPACE::python::detail::def_helper::keywords

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/def_helper.hpp, строка 170 · function

```
keyword_extract<all_t>::result_type PXR_BOOST_NAMESPACE::python::detail::def_helper::keywords() const
```

AST · строки 170–173

```
172 Возвращает keyword_extract<all_t>::extract(m_all)
```

<a id="sym-768408"></a>

## PXR_BOOST_NAMESPACE::python::detail::def_helper::policies

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/def_helper.hpp, строка 175 · function

```
policy_extract<all_t>::result_type PXR_BOOST_NAMESPACE::python::detail::def_helper::policies() const
```

AST · строки 175–178

```
177 Возвращает policy_extract<all_t>::extract(m_all)
```

<a id="sym-768409"></a>

## PXR_BOOST_NAMESPACE::python::detail::def_helper::default_implementation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/def_helper.hpp, строка 180 · function

```
default_implementation_t PXR_BOOST_NAMESPACE::python::detail::def_helper::default_implementation() const
```

AST · строки 180–183

```
182 Возвращает default_implementation_extract<all_t>::extract(m_all)
```

<a id="sym-768410"></a>

## PXR_BOOST_NAMESPACE::python::detail::name_space_def

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/defaults_def.hpp, строка 49 · function

```
void PXR_BOOST_NAMESPACE::python::detail::name_space_def(NameSpaceT & name_space,char const * name,Func f,keyword_range const & kw,CallPolicies const & policies,char const * doc,objects::class_base *)
```

AST · строки 49–67

```
59 Операция — typedef typename NameSpaceT::wrapped_type wrapped_type;
61 Вызывает objects::add_to_namespace( name_space, name, detail::make_keyword_range_function( f, policies, kw, get_signature(f, (wrapped_type*)0)) , doc )
```

<a id="sym-768411"></a>

## PXR_BOOST_NAMESPACE::python::detail::name_space_def

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/defaults_def.hpp, строка 70 · function

```
void PXR_BOOST_NAMESPACE::python::detail::name_space_def(object & name_space,char const * name,Func f,keyword_range const & kw,CallPolicies const & policies,char const * doc,...)
```

AST · строки 70–86

```
80 Объявляет — scope within(name_space);
82 Вызывает detail::scope_setattr_doc( name , detail::make_keyword_range_function(f, policies, kw) , doc)
```

<a id="sym-768412"></a>

## PXR_BOOST_NAMESPACE::python::detail::name_space_def

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/defaults_def.hpp, строка 90 · function

```
void PXR_BOOST_NAMESPACE::python::detail::name_space_def(NameSpaceT & name_space,char const * name,Func f,keyword_range const & kw,CallPolicies const & policies,char const * doc,module *)
```

Передаёт управление name_space.def с аргументами name, f, policies, doc. Сам вызов записан как отдельная инструкция.

AST · строки 90–101

```
100 Вызывает name_space.def(name, f, policies, doc)
```

<a id="sym-768413"></a>

## PXR_BOOST_NAMESPACE::python::detail::define_stub_function::define

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/defaults_def.hpp, строка 131 · function

```
void PXR_BOOST_NAMESPACE::python::detail::define_stub_function::define(char const * name,StubsT const &,keyword_range const & kw,CallPolicies const & policies,NameSpaceT & name_space,char const * doc)
```

AST · строки 131–149

```
139 Операция — using FuncT = typename StubsT::template func<N>;
141 Вызывает detail::name_space_def( name_space , name , &FuncT::theFn , kw , policies , doc , &name_space)
```

<a id="sym-768414"></a>

## PXR_BOOST_NAMESPACE::python::detail::define_with_defaults_helper::def

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/defaults_def.hpp, строка 181 · function

```
void PXR_BOOST_NAMESPACE::python::detail::define_with_defaults_helper::def(char const * name,StubsT stubs,keyword_range kw,CallPolicies const & policies,NameSpaceT & name_space,char const * doc)
```

AST · строки 181–197

```
190 Вызывает define_stub_function<N>::define(name, stubs, kw, policies, name_space, doc)
192 Если (kw.second > kw.first)
193   Операция — --kw.second
196 Вызывает define_with_defaults_helper<N-1>::def(name, stubs, kw, policies, name_space, doc)
```

<a id="sym-768415"></a>

## PXR_BOOST_NAMESPACE::python::detail::define_with_defaults_helper::def

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/defaults_def.hpp, строка 205 · function

```
void PXR_BOOST_NAMESPACE::python::detail::define_with_defaults_helper::def(char const * name,StubsT stubs,keyword_range const & kw,CallPolicies const & policies,NameSpaceT & name_space,char const * doc)
```

AST · строки 205–216

```
214 Вызывает define_stub_function<0>::define(name, stubs, kw, policies, name_space, doc)
```

<a id="sym-768416"></a>

## PXR_BOOST_NAMESPACE::python::detail::define_with_defaults

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/defaults_def.hpp, строка 249 · function

```
void PXR_BOOST_NAMESPACE::python::detail::define_with_defaults(char const * name,OverloadsT const & overloads,NameSpaceT & name_space,SigT const &)
```

AST · строки 249–276

```
255 Операция — typedef typename detail::mpl2::front<SigT>::type return_type;
256 Операция — typedef typename OverloadsT::void_return_type void_return_type;
257 Операция — typedef typename OverloadsT::non_void_return_type non_void_return_type;
259 Операция — typedef typename mpl2::if_c< is_same<void, return_type>::value , void_return_type , non_void_return_type >::type stubs_type;
265 Операция — static_assert( (stubs_type::max_args) <= detail::mpl2::size<SigT>::value);
268 Операция — typedef typename stubs_type::template gen<SigT> gen_type;
269 Вызывает define_with_defaults_helper<stubs_type::n_funcs-1>::def( name , gen_type() , overloads.keywords() , overloads.call_policies() , name_space , overloads.doc_string())
```

<a id="sym-768417"></a>

## PXR_BOOST_NAMESPACE::python::detail::overloads_base::overloads_base

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/defaults_gen.hpp, строка 32 · function

```
PXR_BOOST_NAMESPACE::python::detail::overloads_base::overloads_base(char const * doc_)
```

AST · строки 32–33

```
33 Инициализирует — : m_doc(doc_)
33 Пустое тело функции.
```

<a id="sym-768418"></a>

## PXR_BOOST_NAMESPACE::python::detail::overloads_base::overloads_base

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/defaults_gen.hpp, строка 35 · function

```
PXR_BOOST_NAMESPACE::python::detail::overloads_base::overloads_base(char const * doc_,detail::keyword_range const & kw)
```

AST · строки 35–36

```
36 Инициализирует — : m_doc(doc_), m_keywords(kw)
36 Пустое тело функции.
```

<a id="sym-768419"></a>

## PXR_BOOST_NAMESPACE::python::detail::overloads_base::doc_string

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/defaults_gen.hpp, строка 38 · function

```
char const * PXR_BOOST_NAMESPACE::python::detail::overloads_base::doc_string() const
```

AST · строки 38–41

```
40 Возвращает m_doc
```

<a id="sym-768420"></a>

## PXR_BOOST_NAMESPACE::python::detail::overloads_base::keywords

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/defaults_gen.hpp, строка 43 · function

```
detail::keyword_range const & PXR_BOOST_NAMESPACE::python::detail::overloads_base::keywords() const
```

Границы Ctags · строки 43–46

```
45 Возвращает m_keywords
```

<a id="sym-768421"></a>

## PXR_BOOST_NAMESPACE::python::detail::overloads_proxy::overloads_proxy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/defaults_gen.hpp, строка 62 · function

```
PXR_BOOST_NAMESPACE::python::detail::overloads_proxy::overloads_proxy(CallPoliciesT const & policies_,char const * doc,keyword_range const & kw)
```

AST · строки 62–69

```
67 Инициализирует — : overloads_base(doc, kw) , policies(policies_)
69 Пустое тело функции.
```

<a id="sym-768422"></a>

## PXR_BOOST_NAMESPACE::python::detail::overloads_proxy::call_policies

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/defaults_gen.hpp, строка 72 · function

```
CallPoliciesT PXR_BOOST_NAMESPACE::python::detail::overloads_proxy::call_policies() const
```

AST · строки 72–75

```
74 Возвращает policies
```

<a id="sym-768423"></a>

## PXR_BOOST_NAMESPACE::python::detail::overloads_common::overloads_common

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/defaults_gen.hpp, строка 88 · function

```
PXR_BOOST_NAMESPACE::python::detail::overloads_common::overloads_common(char const * doc)
```

AST · строки 88–89

```
89 Инициализирует — : overloads_base(doc)
89 Пустое тело функции.
```

<a id="sym-768424"></a>

## PXR_BOOST_NAMESPACE::python::detail::overloads_common::overloads_common

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/defaults_gen.hpp, строка 91 · function

```
PXR_BOOST_NAMESPACE::python::detail::overloads_common::overloads_common(char const * doc,keyword_range const & kw)
```

AST · строки 91–92

```
92 Инициализирует — : overloads_base(doc, kw)
92 Пустое тело функции.
```

<a id="sym-768425"></a>

## PXR_BOOST_NAMESPACE::python::detail::overloads_common::call_policies

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/defaults_gen.hpp, строка 95 · function

```
default_call_policies PXR_BOOST_NAMESPACE::python::detail::overloads_common::call_policies() const
```

Возвращает результат default_call_policies без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает default_call_policies()
```

<a id="sym-768426"></a>

## PXR_BOOST_NAMESPACE::python::detail::overloads_common::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/defaults_gen.hpp, строка 102 · function

```
overloads_proxy<CallPoliciesT,DerivedT> PXR_BOOST_NAMESPACE::python::detail::overloads_common::operator [](CallPoliciesT const & policies) const
```

AST · строки 102–106

```
104 Возвращает overloads_proxy<CallPoliciesT, DerivedT>( policies, this->doc_string(), this->keywords())
```

<a id="sym-768427"></a>

## PXR_BOOST_NAMESPACE::python::detail::value_destroyer::execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/destroy.hpp, строка 25 · function

```
void PXR_BOOST_NAMESPACE::python::detail::value_destroyer::execute(T const volatile * p)
```

AST · строки 25–28

```
27 Вызывает p->~T()
```

<a id="sym-768428"></a>

## PXR_BOOST_NAMESPACE::python::detail::value_destroyer::execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/destroy.hpp, строка 35 · function

```
void PXR_BOOST_NAMESPACE::python::detail::value_destroyer::execute(A *,T const volatile * const first)
```

AST · строки 35–43

```
37 Цикл — for (T const volatile* p = first; p != first + sizeof(A)/sizeof(T); ++p)
39   Вызывает value_destroyer< is_array<T>::value >::execute(p)
```

<a id="sym-768429"></a>

## PXR_BOOST_NAMESPACE::python::detail::value_destroyer::execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/destroy.hpp, строка 46 · function

```
void PXR_BOOST_NAMESPACE::python::detail::value_destroyer::execute(T const volatile * p)
```

Передаёт управление execute с аргументами p, *p. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает execute(p, *p)
```

<a id="sym-768430"></a>

## PXR_BOOST_NAMESPACE::python::detail::destroy_referent_impl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/destroy.hpp, строка 53 · function

```
void PXR_BOOST_NAMESPACE::python::detail::destroy_referent_impl(void * p,T & (*)())
```

AST · строки 53–60

```
57 Вызывает value_destroyer< (is_array<T>::value) >::execute((const volatile T*)p)
```

<a id="sym-768431"></a>

## PXR_BOOST_NAMESPACE::python::detail::destroy_referent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/destroy.hpp, строка 63 · function

```
void PXR_BOOST_NAMESPACE::python::detail::destroy_referent(void * p,T (*)()=0)
```

AST · строки 63–66

```
65 Вызывает destroy_referent_impl(p, (T(*)())0)
```

<a id="sym-768432"></a>

## PXR_BOOST_NAMESPACE::python::detail::exception_handler::exception_handler

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/exception_handler.hpp, строка 30 · prototype

```
PXR_BOOST_NAMESPACE::python::detail::exception_handler::exception_handler(handler_function const & impl)
```

Реализация для этой записи пока не установлена.

<a id="sym-768433"></a>

## PXR_BOOST_NAMESPACE::python::detail::exception_handler::handle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/exception_handler.hpp, строка 32 · prototype

```
bool PXR_BOOST_NAMESPACE::python::detail::exception_handler::handle(std::function<void ()> const & f) const
```

[Разбор связанной реализации](symbols-0769.md#sym-768435)

<a id="sym-768434"></a>

## PXR_BOOST_NAMESPACE::python::detail::exception_handler::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/exception_handler.hpp, строка 34 · prototype

```
bool PXR_BOOST_NAMESPACE::python::detail::exception_handler::operator ()(std::function<void ()> const & f) const
```

Реализация для этой записи пока не установлена.

<a id="sym-768435"></a>

## PXR_BOOST_NAMESPACE::python::detail::exception_handler::handle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/exception_handler.hpp, строка 46 · function

```
bool PXR_BOOST_NAMESPACE::python::detail::exception_handler::handle(std::function<void ()> const & f) const
```

Возвращает результат this->m_impl с аргументами *this, f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает this->m_impl(*this, f)
```

<a id="sym-768436"></a>

## PXR_BOOST_NAMESPACE::python::detail::register_exception_handler

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/exception_handler.hpp, строка 51 · prototype

```
PXR_BOOST_PYTHON_DECL void PXR_BOOST_NAMESPACE::python::detail::register_exception_handler(handler_function const & f)
```

Реализация для этой записи пока не установлена.

<a id="sym-768437"></a>

## PXR_BOOST_NAMESPACE::python::detail::force_instantiate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/force_instantiate.hpp, строка 22 · function

```
void PXR_BOOST_NAMESPACE::python::detail::force_instantiate(T const &)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-768438"></a>

## PXR_BOOST_NAMESPACE::python::detail::bad_integer_cast::bad_integer_cast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/integer_cast.hpp, строка 23 · prototype

```
PXR_BOOST_NAMESPACE::python::detail::bad_integer_cast::bad_integer_cast()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-768439"></a>

## PXR_BOOST_NAMESPACE::python::detail::negative_overflow::what

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/integer_cast.hpp, строка 30 · function

```
char const * PXR_BOOST_NAMESPACE::python::detail::negative_overflow::what() const
```

AST · строки 30–31

```
31 Возвращает "bad integer conversion: negative overflow"
```

<a id="sym-768440"></a>

## PXR_BOOST_NAMESPACE::python::detail::positive_overflow::what

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/integer_cast.hpp, строка 38 · function

```
char const * PXR_BOOST_NAMESPACE::python::detail::positive_overflow::what() const
```

AST · строки 38–39

```
39 Возвращает "bad integer conversion: positive overflow"
```

<a id="sym-768441"></a>

## PXR_BOOST_NAMESPACE::python::detail::integer_compare_less

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/integer_cast.hpp, строка 44 · function

```
bool PXR_BOOST_NAMESPACE::python::detail::integer_compare_less(T t,U u)
```

AST · строки 44–57

```
46 Операция — static_assert(std::is_integral_v<T> && std::is_integral_v<U>);
48 Если (std::is_signed_v<T> == std::is_signed_v<U>)
49   Возвращает t < u
51 Иначе
51   Если (std::is_signed_v<T>)
52     Возвращает t < 0 || std::make_unsigned_t<T>(t) < u
54   Иначе
55     Возвращает u >= 0 && t < std::make_unsigned_t<U>(u)
```

<a id="sym-768442"></a>

## PXR_BOOST_NAMESPACE::python::detail::integer_cast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/integer_cast.hpp, строка 61 · function

```
To PXR_BOOST_NAMESPACE::python::detail::integer_cast(From from)
```

AST · строки 61–77

```
63 Операция — static_assert(std::is_integral_v<To> && std::is_integral_v<From>);
65 Операция — using FromLimits = std::numeric_limits<From>;
66 Операция — using ToLimits = std::numeric_limits<To>;
69 Если (integer_compare_less(from, ToLimits::min()))
70   Выбрасывает исключение — throw negative_overflow();
72 Если (integer_compare_less(ToLimits::max(), from))
73   Выбрасывает исключение — throw positive_overflow();
76 Возвращает static_cast<To>(from)
```

<a id="sym-768443"></a>

## PXR_BOOST_NAMESPACE::python::detail::invoke

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/invoke.hpp, строка 60 · function

```
PyObject * PXR_BOOST_NAMESPACE::python::detail::invoke(invoke_tag_<false,false>,RC const & rc,F & f,AC &...ac)
```

AST · строки 60–63

```
62 Возвращает rc(f( ac()... ))
```

<a id="sym-768444"></a>

## PXR_BOOST_NAMESPACE::python::detail::invoke

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/invoke.hpp, строка 66 · function

```
PyObject * PXR_BOOST_NAMESPACE::python::detail::invoke(invoke_tag_<true,false>,RC const &,F & f,AC &...ac)
```

AST · строки 66–70

```
68 Вызывает f( ac()... )
69 Возвращает none()
```

<a id="sym-768445"></a>

## PXR_BOOST_NAMESPACE::python::detail::invoke

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/invoke.hpp, строка 73 · function

```
PyObject * PXR_BOOST_NAMESPACE::python::detail::invoke(invoke_tag_<false,true>,RC const & rc,F & f,TC & tc,AC &...ac)
```

AST · строки 73–76

```
75 Возвращает rc( (tc().*f)(ac()...) )
```

<a id="sym-768446"></a>

## PXR_BOOST_NAMESPACE::python::detail::invoke

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/invoke.hpp, строка 79 · function

```
PyObject * PXR_BOOST_NAMESPACE::python::detail::invoke(invoke_tag_<true,true>,RC const &,F & f,TC & tc,AC &...ac)
```

AST · строки 79–83

```
81 Вызывает (tc().*f)(ac()...)
82 Возвращает none()
```

<a id="sym-768447"></a>

## PXR_BOOST_NAMESPACE::python::detail::is_wrapper_helper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/is_wrapper.hpp, строка 25 · prototype

```
is_not_wrapper PXR_BOOST_NAMESPACE::python::detail::is_wrapper_helper(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-768448"></a>

## PXR_BOOST_NAMESPACE::python::detail::is_wrapper_helper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/is_wrapper.hpp, строка 27 · prototype

```
char PXR_BOOST_NAMESPACE::python::detail::is_wrapper_helper(wrapper<T> const volatile *)
```

Реализация для этой записи пока не установлена.

<a id="sym-768449"></a>

## PXR_BOOST_NAMESPACE::python::detail::make_keyword_range_function

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/make_keyword_range_fn.hpp, строка 34 · function

```
object PXR_BOOST_NAMESPACE::python::detail::make_keyword_range_function(F f,Policies const & policies,keyword_range const & kw)
```

AST · строки 34–41

```
39 Возвращает detail::make_function_aux( f, policies, detail::get_signature(f), kw, detail::mpl2::int_<0>())
```

<a id="sym-768450"></a>

## PXR_BOOST_NAMESPACE::python::detail::make_keyword_range_function

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/make_keyword_range_fn.hpp, строка 44 · function

```
object PXR_BOOST_NAMESPACE::python::detail::make_keyword_range_function(F f,Policies const & policies,keyword_range const & kw,Signature const & sig)
```

AST · строки 44–52

```
50 Возвращает detail::make_function_aux( f, policies, sig, kw, detail::mpl2::int_<0>())
```

<a id="sym-768451"></a>

## PXR_BOOST_NAMESPACE::python::detail::make_keyword_range_constructor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/make_keyword_range_fn.hpp, строка 62 · function

```
object PXR_BOOST_NAMESPACE::python::detail::make_keyword_range_constructor(CallPolicies const & policies,detail::keyword_range const & kw,Holder * =0,ArgList * =0,Arity * =0)
```

AST · строки 62–76

```
68 Ветка препроцессора — #if !defined( PXR_BOOST_PYTHON_NO_PY_SIGNATURES) && defined( PXR_BOOST_PYTHON_PY_SIGNATURES_PROPER_INIT_SELF_TYPE)
69   Вызывает python_class<typename Holder::value_type>::register_()
71 Возвращает detail::make_keyword_range_function( objects::make_holder<Arity::value> ::template apply<Holder,ArgList>::execute , policies , kw)
```

<a id="sym-768452"></a>

## PXR_BOOST_NAMESPACE::python::detail::map_entry::map_entry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/map_entry.hpp, строка 23 · function

```
PXR_BOOST_NAMESPACE::python::detail::map_entry::map_entry()
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-768453"></a>

## PXR_BOOST_NAMESPACE::python::detail::map_entry::map_entry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/map_entry.hpp, строка 24 · function

```
PXR_BOOST_NAMESPACE::python::detail::map_entry::map_entry(Key k)
```

AST · строки 24–24

```
24 Инициализирует — : key(k), value()
24 Пустое тело функции.
```

<a id="sym-768454"></a>

## PXR_BOOST_NAMESPACE::python::detail::map_entry::map_entry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/map_entry.hpp, строка 25 · function

```
PXR_BOOST_NAMESPACE::python::detail::map_entry::map_entry(Key k,Value v)
```

AST · строки 25–25

```
25 Инициализирует — : key(k), value(v)
25 Пустое тело функции.
```

<a id="sym-768455"></a>

## PXR_BOOST_NAMESPACE::python::detail::map_entry::operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/map_entry.hpp, строка 27 · function

```
bool PXR_BOOST_NAMESPACE::python::detail::map_entry::operator <(map_entry const & rhs) const
```

Результат определяет оператор < для левого операнда this->key и правого операнда rhs.key.

AST · строки 27–30

```
29 Возвращает this->key < rhs.key
```

<a id="sym-768456"></a>

## PXR_BOOST_NAMESPACE::python::detail::operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/map_entry.hpp, строка 37 · function

```
bool PXR_BOOST_NAMESPACE::python::detail::operator <(map_entry<Key,Value> const & e,Key const & k)
```

Результат определяет оператор < для левого операнда e.key и правого операнда k.

AST · строки 37–40

```
39 Возвращает e.key < k
```

<a id="sym-768457"></a>

## PXR_BOOST_NAMESPACE::python::detail::operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/map_entry.hpp, строка 43 · function

```
bool PXR_BOOST_NAMESPACE::python::detail::operator <(Key const & k,map_entry<Key,Value> const & e)
```

Результат определяет оператор < для левого операнда k и правого операнда e.key.

AST · строки 43–46

```
45 Возвращает k < e.key
```

<a id="sym-768458"></a>

## PXR_BOOST_NAMESPACE::python::detail::typeid_nonref

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/msvc_typeinfo.hpp, строка 36 · function

```
typeinfo PXR_BOOST_NAMESPACE::python::detail::typeid_nonref(T const volatile *)
```

Возвращает результат typeid с аргументами T. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает typeid(T)
```

<a id="sym-768459"></a>

## PXR_BOOST_NAMESPACE::python::detail::typeid_ref_1

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/msvc_typeinfo.hpp, строка 39 · function

```
typeinfo PXR_BOOST_NAMESPACE::python::detail::typeid_ref_1(T & (*)())
```

AST · строки 39–42

```
41 Возвращает detail::typeid_nonref((T*)0)
```

<a id="sym-768460"></a>

## PXR_BOOST_NAMESPACE::python::detail::typeid_ref

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/msvc_typeinfo.hpp, строка 46 · function

```
typeinfo PXR_BOOST_NAMESPACE::python::detail::typeid_ref(type<T> *,T & (*)(type<T>))
```

AST · строки 46–49

```
48 Возвращает detail::typeid_nonref((T*)0)
```

<a id="sym-768461"></a>

## PXR_BOOST_NAMESPACE::python::detail::typeid_ref

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/msvc_typeinfo.hpp, строка 53 · function

```
typeinfo PXR_BOOST_NAMESPACE::python::detail::typeid_ref(type<T> *,...)
```

AST · строки 53–56

```
55 Возвращает detail::typeid_ref_1((T(*)())0)
```

<a id="sym-768462"></a>

## PXR_BOOST_NAMESPACE::python::detail::is_ref_tester1

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/msvc_typeinfo.hpp, строка 64 · function

```
T & (*)(type<T>) PXR_BOOST_NAMESPACE::python::detail::is_ref_tester1(type<T>)
```

Границы Ctags · строки 64–64

```
64 Возвращает 0
```

<a id="sym-768463"></a>

## PXR_BOOST_NAMESPACE::python::detail::is_ref_tester1

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/msvc_typeinfo.hpp, строка 65 · function

```
char BOOST_PYTT_DECL PXR_BOOST_NAMESPACE::python::detail::is_ref_tester1(...)
```

AST · строки 65–65

```
65 Возвращает 0
```

<a id="sym-768464"></a>

## PXR_BOOST_NAMESPACE::python::detail::msvc_typeid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/msvc_typeinfo.hpp, строка 68 · function

```
typeinfo PXR_BOOST_NAMESPACE::python::detail::msvc_typeid(type<T> *)
```

AST · строки 68–73

```
70 Возвращает detail::typeid_ref( (type<T>*)0, detail::is_ref_tester1(type<T>()) )
```

<a id="sym-768465"></a>

## PXR_BOOST_NAMESPACE::python::detail::msvc_typeid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/msvc_typeinfo.hpp, строка 76 · function

```
typeinfo PXR_BOOST_NAMESPACE::python::detail::msvc_typeid(type<void> *)
```

Возвращает результат typeid с аргументами void. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST с фрагментами · строки 76–79

```
78 Возвращает typeid(void)
```

<a id="sym-768466"></a>

## PXR_BOOST_NAMESPACE::python::detail::assert_array_typeid_compiles

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/msvc_typeinfo.hpp, строка 82 · function

```
typeinfo PXR_BOOST_NAMESPACE::python::detail::assert_array_typeid_compiles()
```

AST · строки 82–86

```
84 Возвращает msvc_typeid((type<char const[3]>*)0) , msvc_typeid((type<char[3]>*)0)
```

<a id="sym-768467"></a>

## PXR_BOOST_NAMESPACE::python::detail::none

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/none.hpp, строка 24 · function

```
PyObject * PXR_BOOST_NAMESPACE::python::detail::none()
```

AST · строки 24–24

```
24 Вызывает Py_INCREF(Py_None)
24 Возвращает Py_None
```

<a id="sym-768468"></a>

## PXR_BOOST_NAMESPACE::python::detail::nullary_function_adaptor::nullary_function_adaptor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/nullary_function_adaptor.hpp, строка 26 · function

```
PXR_BOOST_NAMESPACE::python::detail::nullary_function_adaptor::nullary_function_adaptor(NullaryFunction fn)
```

AST · строки 26–28

```
27 Инициализирует — : m_fn(fn)
28 Пустое тело функции.
```

<a id="sym-768469"></a>

## PXR_BOOST_NAMESPACE::python::detail::nullary_function_adaptor::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/nullary_function_adaptor.hpp, строка 31 · function

```
void PXR_BOOST_NAMESPACE::python::detail::nullary_function_adaptor::operator ()(A const &...) const
```

Передаёт управление m_fn без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 31–31

```
31 Вызывает m_fn()
```

<a id="sym-768470"></a>

## PXR_BOOST_NAMESPACE::python::detail::define_with_defaults

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/overloads_fwd.hpp, строка 22 · prototype

```
void PXR_BOOST_NAMESPACE::python::detail::define_with_defaults(char const * name,OverloadsT const &,NameSpaceT &,SigT const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-768471"></a>

## PXR_BOOST_NAMESPACE::python::detail::python_class::converter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/python_type.hpp, строка 27 · function

```
void * PXR_BOOST_NAMESPACE::python::detail::python_class::converter(PyObject * p)
```

AST · строки 27–29

```
28 Возвращает p
```

<a id="sym-768472"></a>

## PXR_BOOST_NAMESPACE::python::detail::python_class::register_

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/python_type.hpp, строка 31 · function

```
void PXR_BOOST_NAMESPACE::python::detail::python_class::register_()
```

AST · строки 31–39

```
33 Объявляет — static bool first_time = true;
35 Если ( !first_time )
35   Завершает вызов без значения
37 Записывает в first_time значение false
38 Вызывает converter::registry::insert(&converter, PXR_BOOST_NAMESPACE::python::type_id<this_type>(), &converter::registered_pytype_direct<T>::get_pytype)
```

<a id="sym-768473"></a>

## PXR_BOOST_NAMESPACE::python::detail::result

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/result.hpp, строка 33 · function

```
type<R> * PXR_BOOST_NAMESPACE::python::detail::result(R (*)(A...),int=0)
```

AST · строки 33–36

```
35 Возвращает 0
```

<a id="sym-768474"></a>

## PXR_BOOST_NAMESPACE::python::detail::PXR_BOOST_PYTHON_APPLY_QUALIFIERS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/result.hpp, строка 45 · function

```
PXR_BOOST_NAMESPACE::python::detail::PXR_BOOST_PYTHON_APPLY_QUALIFIERS(PXR_BOOST_PYTHON_RESULT_MEMBER_FN)
```

Границы Ctags · строки 45–50

```
50 Возвращает 0
```

<a id="sym-768475"></a>

## PXR_BOOST_NAMESPACE::python::detail::result

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/result.hpp, строка 54 · function

```
type<typename X::result_type> * PXR_BOOST_NAMESPACE::python::detail::result(X const &,short=0)
```

AST · строки 54–54

```
54 Возвращает 0
```

<a id="sym-768476"></a>

## PXR_BOOST_NAMESPACE::python::detail::scope_setattr_doc

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/scope.hpp, строка 20 · prototype

```
void PXR_BOOST_PYTHON_DECL PXR_BOOST_NAMESPACE::python::detail::scope_setattr_doc(char const * name,object const & obj,char const * doc)
```

Реализация для этой записи пока не установлена.

<a id="sym-768477"></a>

## PXR_BOOST_NAMESPACE::python::detail::signature_arity::impl::elements

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/signature.hpp, строка 69 · function

```
signature_element const * PXR_BOOST_NAMESPACE::python::detail::signature_arity::impl::elements()
```

AST с фрагментами · строки 69–89

```
71 Объявляет — static signature_element const result[sizeof...(N)+1] = { #ifndef PXR_BOOST_PYTHON_NO_PY_SIGNATURES { type_id<typename detail::mpl2::at_c<Sig,N>::type>().name() , &converter::expected_pytype_for_arg<typename detail::mpl2::at_c<Sig,N>::type>::get_pytype , indirect_traits::is_reference_to_non_const<typename detail::mpl2::at_c<Sig,N>::type>::value }..., #else { type_id<typename detail::mpl2::at_c<Sig,N>::type>().name() , 0 , indirect_traits::is_reference_to_non_const<typename detail::mpl2::at_c<Sig,N>::type>::value }..., #endif {0,0,0} };
88 Возвращает result
```

<a id="sym-768478"></a>

## PXR_BOOST_NAMESPACE::python::detail::target

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/target.hpp, строка 24 · function

```
void (*)() PXR_BOOST_NAMESPACE::python::detail::target(R (*)())
```

Границы Ctags · строки 24–27

```
26 Возвращает 0
```

<a id="sym-768479"></a>

## PXR_BOOST_NAMESPACE::python::detail::target

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/target.hpp, строка 30 · function

```
A0 (*)() PXR_BOOST_NAMESPACE::python::detail::target(R (*)(A0,A...))
```

Границы Ctags · строки 30–33

```
32 Возвращает 0
```

<a id="sym-768480"></a>

## PXR_BOOST_NAMESPACE::python::detail::PXR_BOOST_PYTHON_APPLY_QUALIFIERS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/target.hpp, строка 42 · function

```
PXR_BOOST_NAMESPACE::python::detail::PXR_BOOST_PYTHON_APPLY_QUALIFIERS(PXR_BOOST_PYTHON_TARGET_MEMBER_FN)
```

Границы Ctags · строки 42–47

```
47 Возвращает 0
```

<a id="sym-768481"></a>

## PXR_BOOST_NAMESPACE::python::detail::translate_exception::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/translate_exception.hpp, строка 34 · function

```
bool PXR_BOOST_NAMESPACE::python::detail::translate_exception::operator ()(exception_handler const & handler,std::function<void ()> const & f,typename param_type<Translate>::type translate) const
```

AST · строки 34–48

```
39 Защищённый блок — try
41   Возвращает handler(f)
43   Обработчик исключения — catch(exception_cref e)
45     Вызывает translate(e)
46     Возвращает true
```

<a id="sym-768482"></a>

## PXR_BOOST_NAMESPACE::python::detail::unwind_type

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/unwind_type.hpp, строка 28 · prototype

```
Generator::result_type PXR_BOOST_NAMESPACE::python::detail::unwind_type(U const & p,Generator * =0)
```

[Разбор связанной реализации](symbols-0769.md#sym-768491)

<a id="sym-768483"></a>

## PXR_BOOST_NAMESPACE::python::detail::unwind_type

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/unwind_type.hpp, строка 33 · prototype

```
Generator::result_type PXR_BOOST_NAMESPACE::python::detail::unwind_type(type<U> * p=0,Generator * =0)
```

[Разбор связанной реализации](symbols-0769.md#sym-768496)

<a id="sym-768484"></a>

## PXR_BOOST_NAMESPACE::python::detail::unwind_type_cv

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/unwind_type.hpp, строка 38 · function

```
Generator::result_type PXR_BOOST_NAMESPACE::python::detail::unwind_type_cv(U * p,cv_unqualified,Generator * =0)
```

Возвращает результат Generator::execute с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает Generator::execute(p)
```

<a id="sym-768485"></a>

## PXR_BOOST_NAMESPACE::python::detail::unwind_type_cv

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/unwind_type.hpp, строка 45 · function

```
Generator::result_type PXR_BOOST_NAMESPACE::python::detail::unwind_type_cv(U const * p,const_,Generator * =0)
```

AST · строки 45–48

```
47 Возвращает unwind_type(const_cast<U*>(p), (Generator*)0)
```

<a id="sym-768486"></a>

## PXR_BOOST_NAMESPACE::python::detail::unwind_type_cv

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/unwind_type.hpp, строка 52 · function

```
Generator::result_type PXR_BOOST_NAMESPACE::python::detail::unwind_type_cv(U volatile * p,volatile_,Generator * =0)
```

AST · строки 52–55

```
54 Возвращает unwind_type(const_cast<U*>(p), (Generator*)0)
```

<a id="sym-768487"></a>

## PXR_BOOST_NAMESPACE::python::detail::unwind_type_cv

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/unwind_type.hpp, строка 59 · function

```
Generator::result_type PXR_BOOST_NAMESPACE::python::detail::unwind_type_cv(U const volatile * p,const_volatile_,Generator * =0)
```

AST · строки 59–62

```
61 Возвращает unwind_type(const_cast<U*>(p), (Generator*)0)
```

<a id="sym-768488"></a>

## PXR_BOOST_NAMESPACE::python::detail::unwind_ptr_type

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/unwind_type.hpp, строка 66 · function

```
Generator::result_type PXR_BOOST_NAMESPACE::python::detail::unwind_ptr_type(U * p,Generator * =0)
```

AST · строки 66–70

```
68 Операция — typedef typename cv_category<U>::type tag;
69 Возвращает unwind_type_cv<Generator>(p, tag())
```

<a id="sym-768489"></a>

## PXR_BOOST_NAMESPACE::python::detail::unwind_helper::execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/unwind_type.hpp, строка 77 · function

```
Generator::result_type PXR_BOOST_NAMESPACE::python::detail::unwind_helper::execute(U p,Generator * =0)
```

AST · строки 77–80

```
79 Возвращает unwind_ptr_type(p, (Generator*)0)
```

<a id="sym-768490"></a>

## PXR_BOOST_NAMESPACE::python::detail::unwind_helper::execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/unwind_type.hpp, строка 88 · function

```
Generator::result_type PXR_BOOST_NAMESPACE::python::detail::unwind_helper::execute(U & p,Generator * =0)
```

AST · строки 88–91

```
90 Возвращает unwind_ptr_type(&p, (Generator*)0)
```

<a id="sym-768491"></a>

## PXR_BOOST_NAMESPACE::python::detail::unwind_type

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/unwind_type.hpp, строка 97 · function

```
Generator::result_type PXR_BOOST_NAMESPACE::python::detail::unwind_type(U const & p,Generator *)
```

AST · строки 97–103

```
102 Возвращает unwind_helper<detail::is_pointer<U>::value>::execute(p, (Generator*)0)
```

<a id="sym-768492"></a>

## PXR_BOOST_NAMESPACE::python::detail::unwind_helper2::execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/unwind_type.hpp, строка 113 · function

```
Generator::result_type PXR_BOOST_NAMESPACE::python::detail::unwind_helper2::execute(U (*)(),Generator * =0)
```

AST · строки 113–116

```
115 Возвращает unwind_ptr_type((U*)0, (Generator*)0)
```

<a id="sym-768493"></a>

## PXR_BOOST_NAMESPACE::python::detail::unwind_helper2::execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/unwind_type.hpp, строка 124 · function

```
Generator::result_type PXR_BOOST_NAMESPACE::python::detail::unwind_helper2::execute(U * (*)(),Generator * =0)
```

AST · строки 124–127

```
126 Возвращает unwind_ptr_type((U*)0, (Generator*)0)
```

<a id="sym-768494"></a>

## PXR_BOOST_NAMESPACE::python::detail::unwind_helper2::execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/unwind_type.hpp, строка 135 · function

```
Generator::result_type PXR_BOOST_NAMESPACE::python::detail::unwind_helper2::execute(U & (*)(),Generator * =0)
```

AST · строки 135–138

```
137 Возвращает unwind_ptr_type((U*)0, (Generator*)0)
```

<a id="sym-768495"></a>

## PXR_BOOST_NAMESPACE::python::detail::unwind_helper2::execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/unwind_type.hpp, строка 146 · function

```
Generator::result_type PXR_BOOST_NAMESPACE::python::detail::unwind_helper2::execute(U & (*)(),Generator * =0)
```

AST · строки 146–149

```
148 Возвращает unwind_ptr_type(U(0), (Generator*)0)
```

<a id="sym-768496"></a>

## PXR_BOOST_NAMESPACE::python::detail::unwind_type

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/unwind_type.hpp, строка 162 · function

```
Generator::result_type PXR_BOOST_NAMESPACE::python::detail::unwind_type(type<U> *,Generator *)
```

AST · строки 162–176

```
167 Объявляет — static constexpr int indirection = (detail::is_pointer<U>::value ? pointer_ : 0 + (indirect_traits::is_reference_to_pointer<U>::value ? reference_to_pointer_ : detail::is_lvalue_reference<U>::value ? reference_ : 0));
175 Возвращает unwind_helper2<indirection>::execute((U(*)())0,(Generator*)0)
```

<a id="sym-768497"></a>

## PXR_BOOST_NAMESPACE::python::detail::unwrap_type_id

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/unwrap_type_id.hpp, строка 26 · function

```
type_info PXR_BOOST_NAMESPACE::python::detail::unwrap_type_id(T *,...)
```

AST · строки 26–29

```
28 Возвращает type_id<T>()
```

<a id="sym-768498"></a>

## PXR_BOOST_NAMESPACE::python::detail::unwrap_type_id

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/unwrap_type_id.hpp, строка 32 · function

```
type_info PXR_BOOST_NAMESPACE::python::detail::unwrap_type_id(U *,wrapper<T> *)
```

AST · строки 32–35

```
34 Возвращает type_id<T>()
```

<a id="sym-768499"></a>

## PXR_BOOST_NAMESPACE::python::detail::unwrap_wrapper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/unwrap_wrapper.hpp, строка 35 · function

```
unwrap_wrapper_<T>::type * PXR_BOOST_NAMESPACE::python::detail::unwrap_wrapper(T *)
```

AST · строки 35–38

```
37 Возвращает 0
```

<a id="sym-768500"></a>

## PXR_BOOST_NAMESPACE::python::detail::void_ptr_to_reference

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/void_ptr.hpp, строка 21 · function

```
U & PXR_BOOST_NAMESPACE::python::detail::void_ptr_to_reference(void const volatile * p,U & (*)())
```

Границы Ctags · строки 21–24

```
23 Возвращает *(U*)p
```

<a id="sym-768501"></a>

## PXR_BOOST_NAMESPACE::python::detail::write_void_ptr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/void_ptr.hpp, строка 27 · function

```
void PXR_BOOST_NAMESPACE::python::detail::write_void_ptr(void const volatile * storage,void * ptr,T *)
```

AST · строки 27–30

```
29 Записывает в *(T**)storage значение (T*)ptr
```

<a id="sym-768502"></a>

## PXR_BOOST_NAMESPACE::python::detail::write_void_ptr_reference

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/void_ptr.hpp, строка 34 · function

```
void PXR_BOOST_NAMESPACE::python::detail::write_void_ptr_reference(void const volatile * storage,void * ptr,U & (*)())
```

AST · строки 34–39

```
37 Операция — typedef typename remove_cv<U>::type u_stripped;
38 Вызывает write_void_ptr(storage, ptr, u_stripped(0))
```

<a id="sym-768503"></a>

## PXR_BOOST_NAMESPACE::python::detail::void_return::void_return

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/void_return.hpp, строка 20 · function

```
PXR_BOOST_NAMESPACE::python::detail::void_return::void_return()
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-768504"></a>

## PXR_BOOST_NAMESPACE::python::detail::void_return::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/void_return.hpp, строка 22 · prototype

```
void PXR_BOOST_NAMESPACE::python::detail::void_return::operator =(void_return const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-768505"></a>

## PXR_BOOST_NAMESPACE::python::detail::wrapper_base_::get_owner

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/wrapper_base.hpp, строка 28 · prototype

```
PyObject * PXR_BOOST_NAMESPACE::python::detail::wrapper_base_::get_owner(wrapper_base const volatile & w)
```

[Разбор связанной реализации](symbols-0769.md#sym-768513)

<a id="sym-768506"></a>

## PXR_BOOST_NAMESPACE::python::detail::wrapper_base_::owner_impl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/wrapper_base.hpp, строка 31 · function

```
PyObject * PXR_BOOST_NAMESPACE::python::detail::wrapper_base_::owner_impl(void const volatile *,detail::false_)
```

AST · строки 31–34

```
33 Возвращает 0
```

<a id="sym-768507"></a>

## PXR_BOOST_NAMESPACE::python::detail::wrapper_base_::owner_impl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/wrapper_base.hpp, строка 38 · prototype

```
PyObject * PXR_BOOST_NAMESPACE::python::detail::wrapper_base_::owner_impl(T const volatile * x,detail::true_)
```

[Разбор связанной реализации](symbols-0769.md#sym-768512)

<a id="sym-768508"></a>

## PXR_BOOST_NAMESPACE::python::detail::wrapper_base_::owner

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/wrapper_base.hpp, строка 42 · function

```
PyObject * PXR_BOOST_NAMESPACE::python::detail::wrapper_base_::owner(T const volatile * x)
```

AST · строки 42–45

```
44 Возвращает wrapper_base_::owner_impl(x,is_polymorphic<T>())
```

<a id="sym-768509"></a>

## PXR_BOOST_NAMESPACE::python::detail::wrapper_base::wrapper_base

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/wrapper_base.hpp, строка 53 · function

```
PXR_BOOST_NAMESPACE::python::detail::wrapper_base::wrapper_base()
```

AST · строки 53–53

```
53 Инициализирует — : m_self(0)
53 Пустое тело функции.
```

<a id="sym-768510"></a>

## PXR_BOOST_NAMESPACE::python::detail::wrapper_base::get_override

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/wrapper_base.hpp, строка 55 · prototype

```
override PXR_BOOST_NAMESPACE::python::detail::wrapper_base::get_override(char const * name,PyTypeObject * class_object) const
```

Реализация для этой записи пока не установлена.

<a id="sym-768511"></a>

## PXR_BOOST_NAMESPACE::python::detail::wrapper_base::detach

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/wrapper_base.hpp, строка 59 · prototype

```
void PXR_BOOST_NAMESPACE::python::detail::wrapper_base::detach()
```

Реализация для этой записи пока не установлена.

<a id="sym-768512"></a>

## PXR_BOOST_NAMESPACE::python::detail::wrapper_base_::owner_impl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/wrapper_base.hpp, строка 69 · function

```
PyObject * PXR_BOOST_NAMESPACE::python::detail::wrapper_base_::owner_impl(T const volatile * x,detail::true_)
```

AST · строки 69–76

```
71 Если (wrapper_base const volatile* w = dynamic_cast<wrapper_base const volatile*>(x))
73   Возвращает wrapper_base_::get_owner(*w)
75 Возвращает 0
```

<a id="sym-768513"></a>

## PXR_BOOST_NAMESPACE::python::detail::wrapper_base_::get_owner

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/wrapper_base.hpp, строка 78 · function

```
PyObject * PXR_BOOST_NAMESPACE::python::detail::wrapper_base_::get_owner(wrapper_base const volatile & w)
```

AST · строки 78–81

```
80 Возвращает w.m_self
```

<a id="sym-768514"></a>

## PXR_BOOST_NAMESPACE::python::detail::initialize_wrapper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/wrapper_base.hpp, строка 84 · function

```
void PXR_BOOST_NAMESPACE::python::detail::initialize_wrapper(PyObject * self,wrapper_base * w)
```

Выполняет присваивание w->m_self из self. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 84–87

```
86 Записывает в w->m_self значение self
```

<a id="sym-768515"></a>

## PXR_BOOST_NAMESPACE::python::detail::initialize_wrapper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/detail/wrapper_base.hpp, строка 89 · function

```
void PXR_BOOST_NAMESPACE::python::detail::initialize_wrapper(PyObject *,...)
```

AST · строки 89–89

```
89 Пустое тело функции.
```

<a id="sym-768516"></a>

## PXR_BOOST_NAMESPACE::python::detail::dict_base::clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/dict.hpp, строка 32 · prototype

```
void PXR_BOOST_NAMESPACE::python::detail::dict_base::clear()
```

Комментарий исходника

```
D.clear() -> None.  Remove all items from D.
```

<a id="sym-768517"></a>

## PXR_BOOST_NAMESPACE::python::detail::dict_base::copy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/dict.hpp, строка 35 · prototype

```
dict PXR_BOOST_NAMESPACE::python::detail::dict_base::copy()
```

Комментарий исходника

```
D.copy() -> a shallow copy of D
```

<a id="sym-768518"></a>

## PXR_BOOST_NAMESPACE::python::detail::dict_base::get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/dict.hpp, строка 38 · prototype

```
object PXR_BOOST_NAMESPACE::python::detail::dict_base::get(object_cref k) const
```

Комментарий исходника

```
D.get(k[,d]) -> D[k] if D.has_key(k), else d.  d defaults to None.
```

<a id="sym-768519"></a>

## PXR_BOOST_NAMESPACE::python::detail::dict_base::get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/dict.hpp, строка 40 · prototype

```
object PXR_BOOST_NAMESPACE::python::detail::dict_base::get(object_cref k,object_cref d) const
```

Реализация для этой записи пока не установлена.

<a id="sym-768520"></a>

## PXR_BOOST_NAMESPACE::python::detail::dict_base::has_key

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/dict.hpp, строка 43 · prototype

```
bool PXR_BOOST_NAMESPACE::python::detail::dict_base::has_key(object_cref k) const
```

Комментарий исходника

```
D.has_key(k) -> 1 if D has a key k, else 0
```

<a id="sym-768521"></a>

## PXR_BOOST_NAMESPACE::python::detail::dict_base::items

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/dict.hpp, строка 46 · prototype

```
list PXR_BOOST_NAMESPACE::python::detail::dict_base::items() const
```

Комментарий исходника

```
D.items() -> list of D's (key, value) pairs, as 2-tuples
```

<a id="sym-768522"></a>

## PXR_BOOST_NAMESPACE::python::detail::dict_base::iteritems

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/dict.hpp, строка 49 · prototype

```
object PXR_BOOST_NAMESPACE::python::detail::dict_base::iteritems() const
```

Комментарий исходника

```
D.iteritems() -> an iterator over the (key, value) items of D
```

<a id="sym-768523"></a>

## PXR_BOOST_NAMESPACE::python::detail::dict_base::iterkeys

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/dict.hpp, строка 52 · prototype

```
object PXR_BOOST_NAMESPACE::python::detail::dict_base::iterkeys() const
```

Комментарий исходника

```
D.iterkeys() -> an iterator over the keys of D
```

<a id="sym-768524"></a>

## PXR_BOOST_NAMESPACE::python::detail::dict_base::itervalues

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/dict.hpp, строка 55 · prototype

```
object PXR_BOOST_NAMESPACE::python::detail::dict_base::itervalues() const
```

Комментарий исходника

```
D.itervalues() -> an iterator over the values of D
```

<a id="sym-768525"></a>

## PXR_BOOST_NAMESPACE::python::detail::dict_base::keys

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/dict.hpp, строка 58 · prototype

```
list PXR_BOOST_NAMESPACE::python::detail::dict_base::keys() const
```

Комментарий исходника

```
D.keys() -> list of D's keys
```

<a id="sym-768526"></a>

## PXR_BOOST_NAMESPACE::python::detail::dict_base::popitem

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/dict.hpp, строка 62 · prototype

```
tuple PXR_BOOST_NAMESPACE::python::detail::dict_base::popitem()
```

Комментарий исходника

```
D.popitem() -> (k, v), remove and return some (key, value) pair as a
2-tuple; but raise KeyError if D is empty
```

<a id="sym-768527"></a>

## PXR_BOOST_NAMESPACE::python::detail::dict_base::setdefault

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/dict.hpp, строка 65 · prototype

```
object PXR_BOOST_NAMESPACE::python::detail::dict_base::setdefault(object_cref k)
```

Комментарий исходника

```
D.setdefault(k[,d]) -> D.get(k,d), also set D[k]=d if not D.has_key(k)
```

<a id="sym-768528"></a>

## PXR_BOOST_NAMESPACE::python::detail::dict_base::setdefault

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/dict.hpp, строка 67 · prototype

```
object PXR_BOOST_NAMESPACE::python::detail::dict_base::setdefault(object_cref k,object_cref d)
```

Реализация для этой записи пока не установлена.

<a id="sym-768529"></a>

## PXR_BOOST_NAMESPACE::python::detail::dict_base::update

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/dict.hpp, строка 70 · prototype

```
void PXR_BOOST_NAMESPACE::python::detail::dict_base::update(object_cref E)
```

Комментарий исходника

```
D.update(E) -> None.  Update D from E: for k in E.keys(): D[k] = E[k]
```

<a id="sym-768530"></a>

## PXR_BOOST_NAMESPACE::python::detail::dict_base::values

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/dict.hpp, строка 73 · prototype

```
list PXR_BOOST_NAMESPACE::python::detail::dict_base::values() const
```

Комментарий исходника

```
D.values() -> list of D's values
```

<a id="sym-768531"></a>

## PXR_BOOST_NAMESPACE::python::detail::dict_base::dict_base

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/dict.hpp, строка 80 · prototype

```
PXR_BOOST_NAMESPACE::python::detail::dict_base::dict_base()
```

Комментарий исходника

```
dict() -> new empty dictionary.
dict(mapping) -> new dictionary initialized from a mapping object's
(key, value) pairs.
dict(seq) -> new dictionary initialized as if via:
```

<a id="sym-768532"></a>

## PXR_BOOST_NAMESPACE::python::detail::dict_base::dict_base

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/dict.hpp, строка 81 · prototype

```
PXR_BOOST_NAMESPACE::python::detail::dict_base::dict_base(object_cref data)
```

Реализация для этой записи пока не установлена.

<a id="sym-768533"></a>

## PXR_BOOST_NAMESPACE::python::detail::dict_base::call

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/dict.hpp, строка 85 · prototype

```
detail::new_reference PXR_BOOST_NAMESPACE::python::detail::dict_base::call(object const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-768534"></a>

## PXR_BOOST_NAMESPACE::python::dict::dict

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/dict.hpp, строка 97 · function

```
PXR_BOOST_NAMESPACE::python::dict::dict()
```

AST · строки 97–97

```
97 Пустое тело функции.
```

<a id="sym-768535"></a>

## PXR_BOOST_NAMESPACE::python::dict::dict

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/dict.hpp, строка 100 · function

```
PXR_BOOST_NAMESPACE::python::dict::dict(T const & data)
```

AST · строки 100–103

```
101 Инициализирует — : base(object(data))
102 Пустое тело функции.
```

<a id="sym-768536"></a>

## PXR_BOOST_NAMESPACE::python::dict::get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/dict.hpp, строка 106 · function

```
object PXR_BOOST_NAMESPACE::python::dict::get(T const & k) const
```

AST · строки 106–109

```
108 Возвращает base::get(object(k))
```

<a id="sym-768537"></a>

## PXR_BOOST_NAMESPACE::python::dict::get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/dict.hpp, строка 112 · function

```
object PXR_BOOST_NAMESPACE::python::dict::get(T1 const & k,T2 const & d) const
```

AST · строки 112–115

```
114 Возвращает base::get(object(k),object(d))
```

<a id="sym-768538"></a>

## PXR_BOOST_NAMESPACE::python::dict::has_key

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/dict.hpp, строка 118 · function

```
bool PXR_BOOST_NAMESPACE::python::dict::has_key(T const & k) const
```

AST · строки 118–121

```
120 Возвращает base::has_key(object(k))
```

<a id="sym-768539"></a>

## PXR_BOOST_NAMESPACE::python::dict::setdefault

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/dict.hpp, строка 124 · function

```
object PXR_BOOST_NAMESPACE::python::dict::setdefault(T const & k)
```

AST · строки 124–127

```
126 Возвращает base::setdefault(object(k))
```

<a id="sym-768540"></a>

## PXR_BOOST_NAMESPACE::python::dict::setdefault

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/dict.hpp, строка 130 · function

```
object PXR_BOOST_NAMESPACE::python::dict::setdefault(T1 const & k,T2 const & d)
```

AST · строки 130–133

```
132 Возвращает base::setdefault(object(k),object(d))
```

<a id="sym-768541"></a>

## PXR_BOOST_NAMESPACE::python::dict::update

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/dict.hpp, строка 136 · function

```
void PXR_BOOST_NAMESPACE::python::dict::update(T const & E)
```

AST · строки 136–139

```
138 Вызывает base::update(object(E))
```

<a id="sym-768542"></a>

## PXR_BOOST_NAMESPACE::python::docstring_options::docstring_options

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/docstring_options.hpp, строка 25 · function

```
PXR_BOOST_NAMESPACE::python::docstring_options::docstring_options(bool show_all=true)
```

AST · строки 25–33

```
27 Записывает в previous_show_user_defined_ значение show_user_defined_
28 Записывает в previous_show_py_signatures_ значение show_py_signatures_
29 Записывает в previous_show_cpp_signatures_ значение show_cpp_signatures_
30 Записывает в show_user_defined_ значение show_all
31 Записывает в show_cpp_signatures_ значение show_all
32 Записывает в show_py_signatures_ значение show_all
```

<a id="sym-768543"></a>

## PXR_BOOST_NAMESPACE::python::docstring_options::docstring_options

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/docstring_options.hpp, строка 35 · function

```
PXR_BOOST_NAMESPACE::python::docstring_options::docstring_options(bool show_user_defined,bool show_signatures)
```

AST · строки 35–43

```
37 Записывает в previous_show_user_defined_ значение show_user_defined_
38 Записывает в previous_show_cpp_signatures_ значение show_cpp_signatures_
39 Записывает в previous_show_py_signatures_ значение show_py_signatures_
40 Записывает в show_user_defined_ значение show_user_defined
41 Записывает в show_cpp_signatures_ значение show_signatures
42 Записывает в show_py_signatures_ значение show_signatures
```

<a id="sym-768544"></a>

## PXR_BOOST_NAMESPACE::python::docstring_options::docstring_options

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/docstring_options.hpp, строка 45 · function

```
PXR_BOOST_NAMESPACE::python::docstring_options::docstring_options(bool show_user_defined,bool show_py_signatures,bool show_cpp_signatures)
```

AST · строки 45–53

```
47 Записывает в previous_show_user_defined_ значение show_user_defined_
48 Записывает в previous_show_cpp_signatures_ значение show_cpp_signatures_
49 Записывает в previous_show_py_signatures_ значение show_py_signatures_
50 Записывает в show_user_defined_ значение show_user_defined
51 Записывает в show_cpp_signatures_ значение show_cpp_signatures
52 Записывает в show_py_signatures_ значение show_py_signatures
```

<a id="sym-768545"></a>

## PXR_BOOST_NAMESPACE::python::docstring_options::~docstring_options

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/docstring_options.hpp, строка 55 · function

```
PXR_BOOST_NAMESPACE::python::docstring_options::~docstring_options()
```

AST · строки 55–60

```
57 Записывает в show_user_defined_ значение previous_show_user_defined_
58 Записывает в show_cpp_signatures_ значение previous_show_cpp_signatures_
59 Записывает в show_py_signatures_ значение previous_show_py_signatures_
```

<a id="sym-768546"></a>

## PXR_BOOST_NAMESPACE::python::docstring_options::docstring_options

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/docstring_options.hpp, строка 62 · prototype

```
PXR_BOOST_NAMESPACE::python::docstring_options::docstring_options(docstring_options const &)
```

Явное объявление · строки 62–62

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-768547"></a>

## PXR_BOOST_NAMESPACE::python::docstring_options::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/docstring_options.hpp, строка 63 · prototype

```
docstring_options & PXR_BOOST_NAMESPACE::python::docstring_options::operator =(docstring_options const &)
```

Явное объявление · строки 63–63

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-768548"></a>

## PXR_BOOST_NAMESPACE::python::docstring_options::disable_user_defined

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/docstring_options.hpp, строка 66 · function

```
void PXR_BOOST_NAMESPACE::python::docstring_options::disable_user_defined()
```

Выполняет присваивание show_user_defined_ из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 66–66

```
66 Записывает в show_user_defined_ значение false
```

<a id="sym-768549"></a>

## PXR_BOOST_NAMESPACE::python::docstring_options::enable_user_defined

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/docstring_options.hpp, строка 69 · function

```
void PXR_BOOST_NAMESPACE::python::docstring_options::enable_user_defined()
```

Выполняет присваивание show_user_defined_ из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 69–69

```
69 Записывает в show_user_defined_ значение true
```

<a id="sym-768550"></a>

## PXR_BOOST_NAMESPACE::python::docstring_options::disable_py_signatures

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/docstring_options.hpp, строка 72 · function

```
void PXR_BOOST_NAMESPACE::python::docstring_options::disable_py_signatures()
```

Выполняет присваивание show_py_signatures_ из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 72–75

```
74 Записывает в show_py_signatures_ значение false
```

<a id="sym-768551"></a>

## PXR_BOOST_NAMESPACE::python::docstring_options::enable_py_signatures

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/docstring_options.hpp, строка 78 · function

```
void PXR_BOOST_NAMESPACE::python::docstring_options::enable_py_signatures()
```

Выполняет присваивание show_py_signatures_ из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 78–81

```
80 Записывает в show_py_signatures_ значение true
```

<a id="sym-768552"></a>

## PXR_BOOST_NAMESPACE::python::docstring_options::disable_cpp_signatures

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/docstring_options.hpp, строка 84 · function

```
void PXR_BOOST_NAMESPACE::python::docstring_options::disable_cpp_signatures()
```

Выполняет присваивание show_cpp_signatures_ из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 84–87

```
86 Записывает в show_cpp_signatures_ значение false
```

<a id="sym-768553"></a>

## PXR_BOOST_NAMESPACE::python::docstring_options::enable_cpp_signatures

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/docstring_options.hpp, строка 90 · function

```
void PXR_BOOST_NAMESPACE::python::docstring_options::enable_cpp_signatures()
```

Выполняет присваивание show_cpp_signatures_ из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 90–93

```
92 Записывает в show_cpp_signatures_ значение true
```

<a id="sym-768554"></a>

## PXR_BOOST_NAMESPACE::python::docstring_options::disable_signatures

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/docstring_options.hpp, строка 96 · function

```
void PXR_BOOST_NAMESPACE::python::docstring_options::disable_signatures()
```

AST · строки 96–100

```
98 Записывает в show_cpp_signatures_ значение false
99 Записывает в show_py_signatures_ значение false
```

<a id="sym-768555"></a>

## PXR_BOOST_NAMESPACE::python::docstring_options::enable_signatures

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/docstring_options.hpp, строка 103 · function

```
void PXR_BOOST_NAMESPACE::python::docstring_options::enable_signatures()
```

AST · строки 103–107

```
105 Записывает в show_cpp_signatures_ значение true
106 Записывает в show_py_signatures_ значение true
```

<a id="sym-768556"></a>

## PXR_BOOST_NAMESPACE::python::docstring_options::disable_all

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/docstring_options.hpp, строка 110 · function

```
void PXR_BOOST_NAMESPACE::python::docstring_options::disable_all()
```

AST · строки 110–115

```
112 Записывает в show_user_defined_ значение false
113 Записывает в show_cpp_signatures_ значение false
114 Записывает в show_py_signatures_ значение false
```

<a id="sym-768557"></a>

## PXR_BOOST_NAMESPACE::python::docstring_options::enable_all

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/docstring_options.hpp, строка 118 · function

```
void PXR_BOOST_NAMESPACE::python::docstring_options::enable_all()
```

AST · строки 118–123

```
120 Записывает в show_user_defined_ значение true
121 Записывает в show_cpp_signatures_ значение true
122 Записывает в show_py_signatures_ значение true
```

<a id="sym-768558"></a>

## PXR_BOOST_NAMESPACE::python::enum_::enum_

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/enum.hpp, строка 30 · prototype

```
PXR_BOOST_NAMESPACE::python::enum_::enum_(char const * name,char const * doc=0)
```

[Разбор связанной реализации](symbols-0769.md#sym-768564)

Комментарий исходника

```
Declare a new enumeration type in the current scope()
```

<a id="sym-768559"></a>

## PXR_BOOST_NAMESPACE::python::enum_::value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/enum.hpp, строка 33 · prototype

```
enum_<T> & PXR_BOOST_NAMESPACE::python::enum_::value(char const * name,T)
```

[Разбор связанной реализации](symbols-0769.md#sym-768568)

Комментарий исходника

```
Add a new enumeration value with the given name and value.
```

<a id="sym-768560"></a>

## PXR_BOOST_NAMESPACE::python::enum_::export_values

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/enum.hpp, строка 37 · prototype

```
enum_<T> & PXR_BOOST_NAMESPACE::python::enum_::export_values()
```

[Разбор связанной реализации](symbols-0769.md#sym-768569)

Комментарий исходника

```
Add all of the defined enumeration values to the current scope with the
same names used here.
```

<a id="sym-768561"></a>

## PXR_BOOST_NAMESPACE::python::enum_::to_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/enum.hpp, строка 39 · prototype

```
PyObject * PXR_BOOST_NAMESPACE::python::enum_::to_python(void const * x)
```

[Разбор связанной реализации](symbols-0769.md#sym-768565)

<a id="sym-768562"></a>

## PXR_BOOST_NAMESPACE::python::enum_::convertible_from_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/enum.hpp, строка 40 · prototype

```
void * PXR_BOOST_NAMESPACE::python::enum_::convertible_from_python(PyObject * obj)
```

[Разбор связанной реализации](symbols-0769.md#sym-768566)

<a id="sym-768563"></a>

## PXR_BOOST_NAMESPACE::python::enum_::construct

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/enum.hpp, строка 41 · prototype

```
void PXR_BOOST_NAMESPACE::python::enum_::construct(PyObject * obj,converter::rvalue_from_python_stage1_data * data)
```

[Разбор связанной реализации](symbols-0769.md#sym-768567)

<a id="sym-768564"></a>

## PXR_BOOST_NAMESPACE::python::enum_::enum_

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/enum.hpp, строка 45 · function

```
PXR_BOOST_NAMESPACE::python::enum_::enum_(char const * name,char const * doc)
```

AST · строки 45–55

```
46 Инициализирует — : base( name , &enum_<T>::to_python , &enum_<T>::convertible_from_python , &enum_<T>::construct , type_id<T>() , doc )
54 Пустое тело функции.
```

<a id="sym-768565"></a>

## PXR_BOOST_NAMESPACE::python::enum_::to_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/enum.hpp, строка 60 · function

```
PyObject * PXR_BOOST_NAMESPACE::python::enum_::to_python(void const * x)
```

AST · строки 60–65

```
62 Возвращает base::to_python( converter::registered<T>::converters.m_class_object , static_cast<long>(*(T const*)x))
```

<a id="sym-768566"></a>

## PXR_BOOST_NAMESPACE::python::enum_::convertible_from_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/enum.hpp, строка 75 · function

```
void * PXR_BOOST_NAMESPACE::python::enum_::convertible_from_python(PyObject * obj)
```

AST · строки 75–83

```
77 Возвращает PyObject_IsInstance( obj , upcast<PyObject>( converter::registered<T>::converters.m_class_object)) ? obj : 0
```

<a id="sym-768567"></a>

## PXR_BOOST_NAMESPACE::python::enum_::construct

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/enum.hpp, строка 88 · function

```
void PXR_BOOST_NAMESPACE::python::enum_::construct(PyObject * obj,converter::rvalue_from_python_stage1_data * data)
```

AST · строки 88–98

```
90 Ветка препроцессора — #if PY_VERSION_HEX >= 0x03000000
91   Объявляет — T x = static_cast<T>(PyLong_AS_LONG(obj));
92   Ветка препроцессора — #else
93     Объявляет — T x = static_cast<T>(PyInt_AS_LONG(obj));
95 Объявляет — void* const storage = ((converter::rvalue_from_python_storage<T>*)data)->storage.bytes;
96 Операция — new (storage) T(x)
97 Записывает в data->convertible значение storage
```

<a id="sym-768568"></a>

## PXR_BOOST_NAMESPACE::python::enum_::value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/enum.hpp, строка 101 · function

```
enum_<T> & PXR_BOOST_NAMESPACE::python::enum_::value(char const * name,T x)
```

Границы Ctags · строки 101–105

```
103 Вызывает this->add_value(name, static_cast<long>(x))
104 Возвращает *this
```

<a id="sym-768569"></a>

## PXR_BOOST_NAMESPACE::python::enum_::export_values

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/enum.hpp, строка 108 · function

```
enum_<T> & PXR_BOOST_NAMESPACE::python::enum_::export_values()
```

Границы Ctags · строки 108–112

```
110 Вызывает this->base::export_values()
111 Возвращает *this
```

<a id="sym-768570"></a>

## PXR_BOOST_NAMESPACE::python::error_already_set::~error_already_set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/errors.hpp, строка 27 · prototype

```
PXR_BOOST_NAMESPACE::python::error_already_set::~error_already_set()
```

Реализация для этой записи пока не установлена.

<a id="sym-768571"></a>

## PXR_BOOST_NAMESPACE::python::handle_exception_impl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/errors.hpp, строка 32 · prototype

```
PXR_BOOST_PYTHON_DECL bool PXR_BOOST_NAMESPACE::python::handle_exception_impl(std::function<void ()>)
```

Комментарий исходника

```
Handles exceptions caught just before returning to Python code.
Returns true iff an exception was caught.
```

<a id="sym-768572"></a>

## PXR_BOOST_NAMESPACE::python::handle_exception

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/errors.hpp, строка 35 · function

```
bool PXR_BOOST_NAMESPACE::python::handle_exception(T f)
```

AST · строки 35–38

```
37 Возвращает handle_exception_impl(std::function<void()>(std::ref(f)))
```

<a id="sym-768573"></a>

## PXR_BOOST_NAMESPACE::python::detail::rethrow

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/errors.hpp, строка 40 · function

```
void PXR_BOOST_NAMESPACE::python::detail::rethrow()
```

AST · строки 40–40

```
40 Выбрасывает исключение — throw;
```

<a id="sym-768574"></a>

## PXR_BOOST_NAMESPACE::python::handle_exception

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/errors.hpp, строка 42 · function

```
void PXR_BOOST_NAMESPACE::python::handle_exception()
```

Передаёт управление handle_exception с аргументами detail::rethrow. Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает handle_exception(detail::rethrow)
```

<a id="sym-768575"></a>

## PXR_BOOST_NAMESPACE::python::throw_error_already_set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/errors.hpp, строка 47 · prototype

```
PXR_BOOST_PYTHON_DECL void PXR_BOOST_NAMESPACE::python::throw_error_already_set()
```

Реализация для этой записи пока не установлена.

<a id="sym-768576"></a>

## PXR_BOOST_NAMESPACE::python::expect_non_null

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/errors.hpp, строка 50 · function

```
T * PXR_BOOST_NAMESPACE::python::expect_non_null(T * x)
```

AST · строки 50–55

```
52 Если (x == 0)
53   Вызывает throw_error_already_set()
54 Возвращает x
```

<a id="sym-768577"></a>

## PXR_BOOST_NAMESPACE::python::pytype_check

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/errors.hpp, строка 59 · prototype

```
PXR_BOOST_PYTHON_DECL PyObject * PXR_BOOST_NAMESPACE::python::pytype_check(PyTypeObject * pytype,PyObject * source)
```

Комментарий исходника

```
Return source if it is an instance of pytype; throw an appropriate
exception otherwise.
```

<a id="sym-768578"></a>

## PXR_BOOST_NAMESPACE::python::register_exception_translator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/exception_translator.hpp, строка 25 · function

```
void PXR_BOOST_NAMESPACE::python::register_exception_translator(Translate translate,type<ExceptionType> * =0)
```

AST · строки 25–36

```
31 Объявляет — using std::placeholders::_1;
32 Объявляет — using std::placeholders::_2;
33 Вызывает detail::register_exception_handler( std::bind<bool>(detail::translate_exception<ExceptionType,Translate>(), _1, _2, translate) )
```

<a id="sym-768579"></a>

## PXR_BOOST_NAMESPACE::python::eval

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/exec.hpp, строка 29 · prototype

```
object PXR_BOOST_PYTHON_DECL PXR_BOOST_NAMESPACE::python::eval(str string,object global=object (),object local=object ())
```

Реализация для этой записи пока не установлена.

<a id="sym-768580"></a>

## PXR_BOOST_NAMESPACE::python::eval

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/exec.hpp, строка 33 · prototype

```
object PXR_BOOST_PYTHON_DECL PXR_BOOST_NAMESPACE::python::eval(char const * string,object global=object (),object local=object ())
```

Реализация для этой записи пока не установлена.

<a id="sym-768581"></a>

## PXR_BOOST_NAMESPACE::python::exec_statement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/exec.hpp, строка 40 · prototype

```
object PXR_BOOST_PYTHON_DECL PXR_BOOST_NAMESPACE::python::exec_statement(str string,object global=object (),object local=object ())
```

Реализация для этой записи пока не установлена.

<a id="sym-768582"></a>

## PXR_BOOST_NAMESPACE::python::exec_statement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/exec.hpp, строка 44 · prototype

```
object PXR_BOOST_PYTHON_DECL PXR_BOOST_NAMESPACE::python::exec_statement(char const * string,object global=object (),object local=object ())
```

Реализация для этой записи пока не установлена.

<a id="sym-768583"></a>

## PXR_BOOST_NAMESPACE::python::exec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/exec.hpp, строка 51 · prototype

```
object PXR_BOOST_PYTHON_DECL PXR_BOOST_NAMESPACE::python::exec(str string,object global=object (),object local=object ())
```

Реализация для этой записи пока не установлена.

<a id="sym-768584"></a>

## PXR_BOOST_NAMESPACE::python::exec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/exec.hpp, строка 55 · prototype

```
object PXR_BOOST_PYTHON_DECL PXR_BOOST_NAMESPACE::python::exec(char const * string,object global=object (),object local=object ())
```

Реализация для этой записи пока не установлена.

<a id="sym-768585"></a>

## PXR_BOOST_NAMESPACE::python::exec_file

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/exec.hpp, строка 62 · prototype

```
object PXR_BOOST_PYTHON_DECL PXR_BOOST_NAMESPACE::python::exec_file(str filename,object global=object (),object local=object ())
```

Реализация для этой записи пока не установлена.

<a id="sym-768586"></a>

## PXR_BOOST_NAMESPACE::python::exec_file

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/exec.hpp, строка 66 · prototype

```
object PXR_BOOST_PYTHON_DECL PXR_BOOST_NAMESPACE::python::exec_file(char const * filename,object global=object (),object local=object ())
```

Реализация для этой записи пока не установлена.

<a id="sym-768587"></a>

## PXR_BOOST_NAMESPACE::python::converter::extract_pointer::extract_pointer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/extract.hpp, строка 45 · prototype

```
PXR_BOOST_NAMESPACE::python::converter::extract_pointer::extract_pointer(PyObject *)
```

[Разбор связанной реализации](symbols-0769.md#sym-768612)

<a id="sym-768588"></a>

## PXR_BOOST_NAMESPACE::python::converter::extract_pointer::check

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/extract.hpp, строка 47 · prototype

```
bool PXR_BOOST_NAMESPACE::python::converter::extract_pointer::check() const
```

[Разбор связанной реализации](symbols-0769.md#sym-768613)

<a id="sym-768589"></a>

## PXR_BOOST_NAMESPACE::python::converter::extract_pointer::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/extract.hpp, строка 48 · prototype

```
Ptr PXR_BOOST_NAMESPACE::python::converter::extract_pointer::operator ()() const
```

[Разбор связанной реализации](symbols-0769.md#sym-768614)

<a id="sym-768590"></a>

## PXR_BOOST_NAMESPACE::python::converter::extract_reference::extract_reference

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/extract.hpp, строка 59 · prototype

```
PXR_BOOST_NAMESPACE::python::converter::extract_reference::extract_reference(PyObject *)
```

[Разбор связанной реализации](symbols-0769.md#sym-768609)

<a id="sym-768591"></a>

## PXR_BOOST_NAMESPACE::python::converter::extract_reference::check

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/extract.hpp, строка 61 · prototype

```
bool PXR_BOOST_NAMESPACE::python::converter::extract_reference::check() const
```

[Разбор связанной реализации](symbols-0769.md#sym-768610)

<a id="sym-768592"></a>

## PXR_BOOST_NAMESPACE::python::converter::extract_reference::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/extract.hpp, строка 62 · prototype

```
Ref PXR_BOOST_NAMESPACE::python::converter::extract_reference::operator ()() const
```

[Разбор связанной реализации](symbols-0769.md#sym-768611)

<a id="sym-768593"></a>

## PXR_BOOST_NAMESPACE::python::converter::extract_rvalue::extract_rvalue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/extract.hpp, строка 78 · prototype

```
PXR_BOOST_NAMESPACE::python::converter::extract_rvalue::extract_rvalue(PyObject *)
```

[Разбор связанной реализации](symbols-0769.md#sym-768606)

<a id="sym-768594"></a>

## PXR_BOOST_NAMESPACE::python::converter::extract_rvalue::extract_rvalue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/extract.hpp, строка 80 · prototype

```
PXR_BOOST_NAMESPACE::python::converter::extract_rvalue::extract_rvalue(extract_rvalue const &)
```

Явное объявление · строки 80–80

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-768595"></a>

## PXR_BOOST_NAMESPACE::python::converter::extract_rvalue::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/extract.hpp, строка 81 · prototype

```
extract_rvalue & PXR_BOOST_NAMESPACE::python::converter::extract_rvalue::operator =(extract_rvalue const &)
```

Явное объявление · строки 81–81

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-768596"></a>

## PXR_BOOST_NAMESPACE::python::converter::extract_rvalue::check

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/extract.hpp, строка 83 · prototype

```
bool PXR_BOOST_NAMESPACE::python::converter::extract_rvalue::check() const
```

[Разбор связанной реализации](symbols-0769.md#sym-768607)

<a id="sym-768597"></a>

## PXR_BOOST_NAMESPACE::python::converter::extract_rvalue::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/extract.hpp, строка 84 · prototype

```
result_type PXR_BOOST_NAMESPACE::python::converter::extract_rvalue::operator ()() const
```

Реализация для этой записи пока не установлена.

<a id="sym-768598"></a>

## PXR_BOOST_NAMESPACE::python::converter::extract_object_manager::extract_object_manager

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/extract.hpp, строка 94 · prototype

```
PXR_BOOST_NAMESPACE::python::converter::extract_object_manager::extract_object_manager(PyObject *)
```

[Разбор связанной реализации](symbols-0769.md#sym-768615)

<a id="sym-768599"></a>

## PXR_BOOST_NAMESPACE::python::converter::extract_object_manager::check

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/extract.hpp, строка 96 · prototype

```
bool PXR_BOOST_NAMESPACE::python::converter::extract_object_manager::check() const
```

[Разбор связанной реализации](symbols-0769.md#sym-768616)

<a id="sym-768600"></a>

## PXR_BOOST_NAMESPACE::python::converter::extract_object_manager::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/extract.hpp, строка 97 · prototype

```
result_type PXR_BOOST_NAMESPACE::python::converter::extract_object_manager::operator ()() const
```

Реализация для этой записи пока не установлена.

<a id="sym-768601"></a>

## PXR_BOOST_NAMESPACE::python::extract::operator result_type

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/extract.hpp, строка 139 · function

```
PXR_BOOST_NAMESPACE::python::extract::operator result_type() const
```

Границы Ctags · строки 139–142

```
141 Возвращает (*this)()
```

<a id="sym-768602"></a>

## PXR_BOOST_NAMESPACE::python::extract::extract

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/extract.hpp, строка 144 · prototype

```
PXR_BOOST_NAMESPACE::python::extract::extract(PyObject *)
```

[Разбор связанной реализации](symbols-0769.md#sym-768604)

<a id="sym-768603"></a>

## PXR_BOOST_NAMESPACE::python::extract::extract

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/extract.hpp, строка 145 · prototype

```
PXR_BOOST_NAMESPACE::python::extract::extract(api::object const &)
```

[Разбор связанной реализации](symbols-0769.md#sym-768605)

<a id="sym-768604"></a>

## PXR_BOOST_NAMESPACE::python::extract::extract

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/extract.hpp, строка 152 · function

```
PXR_BOOST_NAMESPACE::python::extract::extract(PyObject * o)
```

AST · строки 152–155

```
153 Инициализирует — : base(o)
154 Пустое тело функции.
```

<a id="sym-768605"></a>

## PXR_BOOST_NAMESPACE::python::extract::extract

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/extract.hpp, строка 158 · function

```
PXR_BOOST_NAMESPACE::python::extract::extract(api::object const & o)
```

AST · строки 158–161

```
159 Инициализирует — : base(o.ptr())
160 Пустое тело функции.
```

<a id="sym-768606"></a>

## PXR_BOOST_NAMESPACE::python::converter::extract_rvalue::extract_rvalue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/extract.hpp, строка 166 · function

```
PXR_BOOST_NAMESPACE::python::converter::extract_rvalue::extract_rvalue(PyObject * x)
```

AST · строки 166–172

```
167 Инициализирует — : m_source(x) , m_data( (rvalue_from_python_stage1)(x, registered<T>::converters) )
171 Пустое тело функции.
```

<a id="sym-768607"></a>

## PXR_BOOST_NAMESPACE::python::converter::extract_rvalue::check

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/extract.hpp, строка 176 · function

```
bool PXR_BOOST_NAMESPACE::python::converter::extract_rvalue::check() const
```

AST · строки 176–179

```
178 Возвращает m_data.stage1.convertible
```

<a id="sym-768608"></a>

## PXR_BOOST_NAMESPACE::python::converter::extract_rvalue::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/extract.hpp, строка 183 · function

```
extract_rvalue<T>::result_type PXR_BOOST_NAMESPACE::python::converter::extract_rvalue::operator ()() const
```

AST · строки 183–191

```
185 Возвращает *(T*)( // Only do the stage2 conversion once m_data.stage1.convertible == m_data.storage.bytes ? m_data.storage.bytes : (rvalue_from_python_stage2)(m_source, m_data.stage1, registered<T>::converters) )
```

<a id="sym-768609"></a>

## PXR_BOOST_NAMESPACE::python::converter::extract_reference::extract_reference

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/extract.hpp, строка 194 · function

```
PXR_BOOST_NAMESPACE::python::converter::extract_reference::extract_reference(PyObject * obj)
```

AST · строки 194–200

```
195 Инициализирует — : m_source(obj) , m_result( (get_lvalue_from_python)(obj, registered<Ref>::converters) )
199 Пустое тело функции.
```

<a id="sym-768610"></a>

## PXR_BOOST_NAMESPACE::python::converter::extract_reference::check

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/extract.hpp, строка 203 · function

```
bool PXR_BOOST_NAMESPACE::python::converter::extract_reference::check() const
```

Результат определяет оператор != для левого операнда m_result и правого операнда 0.

AST · строки 203–206

```
205 Возвращает m_result != 0
```

<a id="sym-768611"></a>

## PXR_BOOST_NAMESPACE::python::converter::extract_reference::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/extract.hpp, строка 209 · function

```
Ref PXR_BOOST_NAMESPACE::python::converter::extract_reference::operator ()() const
```

AST · строки 209–215

```
211 Если (m_result == 0)
212   Вызывает (throw_no_reference_from_python)(m_source, registered<Ref>::converters)
214 Возвращает python::detail::void_ptr_to_reference(m_result, (Ref(*)())0)
```

<a id="sym-768612"></a>

## PXR_BOOST_NAMESPACE::python::converter::extract_pointer::extract_pointer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/extract.hpp, строка 218 · function

```
PXR_BOOST_NAMESPACE::python::converter::extract_pointer::extract_pointer(PyObject * obj)
```

AST · строки 218–224

```
219 Инициализирует — : m_source(obj) , m_result( obj == Py_None ? 0 : (get_lvalue_from_python)(obj, registered_pointee<Ptr>::converters) )
223 Пустое тело функции.
```

<a id="sym-768613"></a>

## PXR_BOOST_NAMESPACE::python::converter::extract_pointer::check

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/extract.hpp, строка 227 · function

```
bool PXR_BOOST_NAMESPACE::python::converter::extract_pointer::check() const
```

AST · строки 227–230

```
229 Возвращает m_source == Py_None || m_result != 0
```

<a id="sym-768614"></a>

## PXR_BOOST_NAMESPACE::python::converter::extract_pointer::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/extract.hpp, строка 233 · function

```
Ptr PXR_BOOST_NAMESPACE::python::converter::extract_pointer::operator ()() const
```

AST · строки 233–239

```
235 Если (m_result == 0 && m_source != Py_None)
236   Вызывает (throw_no_pointer_from_python)(m_source, registered_pointee<Ptr>::converters)
238 Возвращает Ptr(m_result)
```

<a id="sym-768615"></a>

## PXR_BOOST_NAMESPACE::python::converter::extract_object_manager::extract_object_manager

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/extract.hpp, строка 242 · function

```
PXR_BOOST_NAMESPACE::python::converter::extract_object_manager::extract_object_manager(PyObject * obj)
```

AST · строки 242–245

```
243 Инициализирует — : m_source(obj)
244 Пустое тело функции.
```

<a id="sym-768616"></a>

## PXR_BOOST_NAMESPACE::python::converter::extract_object_manager::check

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/extract.hpp, строка 248 · function

```
bool PXR_BOOST_NAMESPACE::python::converter::extract_object_manager::check() const
```

AST · строки 248–251

```
250 Возвращает object_manager_traits<T>::check(m_source)
```

<a id="sym-768617"></a>

## PXR_BOOST_NAMESPACE::python::converter::extract_object_manager::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/extract.hpp, строка 254 · function

```
T PXR_BOOST_NAMESPACE::python::converter::extract_object_manager::operator ()() const
```

AST · строки 254–259

```
256 Возвращает T( object_manager_traits<T>::adopt(python::incref(m_source)) )
```

<a id="sym-768618"></a>

## PXR_BOOST_NAMESPACE::python::allow_null

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/handle.hpp, строка 32 · function

```
null_ok<T> * PXR_BOOST_NAMESPACE::python::allow_null(T * p)
```

AST · строки 32–35

```
34 Возвращает (null_ok<T>*)p
```

<a id="sym-768619"></a>

## PXR_BOOST_NAMESPACE::python::detail::manage_ptr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/handle.hpp, строка 40 · function

```
T * PXR_BOOST_NAMESPACE::python::detail::manage_ptr(detail::borrowed<null_ok<T>> * p,int)
```

AST · строки 40–43

```
42 Возвращает python::xincref((T*)p)
```

<a id="sym-768620"></a>

## PXR_BOOST_NAMESPACE::python::detail::manage_ptr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/handle.hpp, строка 46 · function

```
T * PXR_BOOST_NAMESPACE::python::detail::manage_ptr(null_ok<detail::borrowed<T>> * p,int)
```

AST · строки 46–49

```
48 Возвращает python::xincref((T*)p)
```

<a id="sym-768621"></a>

## PXR_BOOST_NAMESPACE::python::detail::manage_ptr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/handle.hpp, строка 52 · function

```
T * PXR_BOOST_NAMESPACE::python::detail::manage_ptr(detail::borrowed<T> * p,long)
```

AST · строки 52–55

```
54 Возвращает python::incref(expect_non_null((T*)p))
```

<a id="sym-768622"></a>

## PXR_BOOST_NAMESPACE::python::detail::manage_ptr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/handle.hpp, строка 58 · function

```
T * PXR_BOOST_NAMESPACE::python::detail::manage_ptr(null_ok<T> * p,long)
```

AST · строки 58–61

```
60 Возвращает (T*)p
```

<a id="sym-768623"></a>

## PXR_BOOST_NAMESPACE::python::detail::manage_ptr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/handle.hpp, строка 64 · function

```
T * PXR_BOOST_NAMESPACE::python::detail::manage_ptr(T * p,...)
```

Возвращает результат expect_non_null с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает expect_non_null(p)
```

<a id="sym-768624"></a>

## PXR_BOOST_NAMESPACE::python::handle::handle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/handle.hpp, строка 79 · prototype

```
PXR_BOOST_NAMESPACE::python::handle::handle()
```

[Разбор связанной реализации](symbols-0769.md#sym-768640)

<a id="sym-768625"></a>

## PXR_BOOST_NAMESPACE::python::handle::~handle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/handle.hpp, строка 80 · prototype

```
PXR_BOOST_NAMESPACE::python::handle::~handle()
```

[Разбор связанной реализации](symbols-0769.md#sym-768641)

<a id="sym-768626"></a>

## PXR_BOOST_NAMESPACE::python::handle::handle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/handle.hpp, строка 83 · function

```
PXR_BOOST_NAMESPACE::python::handle::handle(Y * p)
```

AST · строки 83–90

```
84 Инициализирует — : m_p( python::upcast<T>( detail::manage_ptr(p, 0) ) )
89 Пустое тело функции.
```

<a id="sym-768627"></a>

## PXR_BOOST_NAMESPACE::python::handle::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/handle.hpp, строка 92 · function

```
handle & PXR_BOOST_NAMESPACE::python::handle::operator =(handle const & r)
```

Границы Ctags · строки 92–97

```
94 Вызывает python::xdecref(m_p)
95 Записывает в m_p значение python::xincref(r.m_p)
96 Возвращает *this
```

<a id="sym-768628"></a>

## PXR_BOOST_NAMESPACE::python::handle::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/handle.hpp, строка 100 · function

```
handle & PXR_BOOST_NAMESPACE::python::handle::operator =(handle<Y> const & r)
```

Границы Ctags · строки 100–105

```
102 Вызывает python::xdecref(m_p)
103 Записывает в m_p значение python::xincref(python::upcast<T>(r.get()))
104 Возвращает *this
```

<a id="sym-768629"></a>

## PXR_BOOST_NAMESPACE::python::handle::handle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/handle.hpp, строка 108 · function

```
PXR_BOOST_NAMESPACE::python::handle::handle(handle<Y> const & r)
```

AST · строки 108–111

```
109 Инициализирует — : m_p(python::xincref(python::upcast<T>(r.get())))
110 Пустое тело функции.
```

<a id="sym-768630"></a>

## PXR_BOOST_NAMESPACE::python::handle::handle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/handle.hpp, строка 113 · function

```
PXR_BOOST_NAMESPACE::python::handle::handle(handle const & r)
```

AST · строки 113–116

```
114 Инициализирует — : m_p(python::xincref(r.m_p))
115 Пустое тело функции.
```

<a id="sym-768631"></a>

## PXR_BOOST_NAMESPACE::python::handle::operator ->

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/handle.hpp, строка 118 · prototype

```
T * PXR_BOOST_NAMESPACE::python::handle::operator ->() const
```

[Разбор связанной реализации](symbols-0769.md#sym-768642)

<a id="sym-768632"></a>

## PXR_BOOST_NAMESPACE::python::handle::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/handle.hpp, строка 119 · prototype

```
T & PXR_BOOST_NAMESPACE::python::handle::operator *() const
```

[Разбор связанной реализации](symbols-0769.md#sym-768643)

<a id="sym-768633"></a>

## PXR_BOOST_NAMESPACE::python::handle::get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/handle.hpp, строка 120 · prototype

```
T * PXR_BOOST_NAMESPACE::python::handle::get() const
```

[Разбор связанной реализации](symbols-0769.md#sym-768644)

<a id="sym-768634"></a>

## PXR_BOOST_NAMESPACE::python::handle::release

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/handle.hpp, строка 121 · prototype

```
T * PXR_BOOST_NAMESPACE::python::handle::release()
```

[Разбор связанной реализации](symbols-0769.md#sym-768646)

<a id="sym-768635"></a>

## PXR_BOOST_NAMESPACE::python::handle::reset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/handle.hpp, строка 122 · prototype

```
void PXR_BOOST_NAMESPACE::python::handle::reset()
```

[Разбор связанной реализации](symbols-0769.md#sym-768647)

<a id="sym-768636"></a>

## PXR_BOOST_NAMESPACE::python::handle::operator bool_type

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/handle.hpp, строка 124 · function

```
PXR_BOOST_NAMESPACE::python::handle::operator bool_type() const
```

Границы Ctags · строки 124–127

```
126 Возвращает m_p ? &handle<T>::get : 0
```

<a id="sym-768637"></a>

## PXR_BOOST_NAMESPACE::python::handle::operator !

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/handle.hpp, строка 128 · prototype

```
bool PXR_BOOST_NAMESPACE::python::handle::operator !() const
```

[Разбор связанной реализации](symbols-0769.md#sym-768645)

<a id="sym-768638"></a>

## PXR_BOOST_NAMESPACE::python::handle::handle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/handle.hpp, строка 132 · function

```
PXR_BOOST_NAMESPACE::python::handle::handle(detail::borrowed_reference x)
```

AST · строки 132–138

```
133 Инициализирует — : m_p( python::incref( downcast<T>((PyObject*)x) ))
137 Пустое тело функции.
```

<a id="sym-768639"></a>

## PXR_BOOST_NAMESPACE::python::get_pointer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/handle.hpp, строка 144 · function

```
T * PXR_BOOST_NAMESPACE::python::get_pointer(python::handle<T> const & p)
```

Возвращает результат p.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–147

```
146 Возвращает p.get()
```

<a id="sym-768640"></a>

## PXR_BOOST_NAMESPACE::python::handle::handle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/handle.hpp, строка 175 · function

```
PXR_BOOST_NAMESPACE::python::handle::handle()
```

AST · строки 175–178

```
176 Инициализирует — : m_p(0)
177 Пустое тело функции.
```

<a id="sym-768641"></a>

## PXR_BOOST_NAMESPACE::python::handle::~handle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/handle.hpp, строка 181 · function

```
PXR_BOOST_NAMESPACE::python::handle::~handle()
```

Передаёт управление python::xdecref с аргументами m_p. Сам вызов записан как отдельная инструкция.

AST · строки 181–184

```
183 Вызывает python::xdecref(m_p)
```

<a id="sym-768642"></a>

## PXR_BOOST_NAMESPACE::python::handle::operator ->

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/handle.hpp, строка 187 · function

```
T * PXR_BOOST_NAMESPACE::python::handle::operator ->() const
```

AST · строки 187–190

```
189 Возвращает m_p
```

<a id="sym-768643"></a>

## PXR_BOOST_NAMESPACE::python::handle::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/handle.hpp, строка 193 · function

```
T & PXR_BOOST_NAMESPACE::python::handle::operator *() const
```

Границы Ctags · строки 193–196

```
195 Возвращает *m_p
```

<a id="sym-768644"></a>

## PXR_BOOST_NAMESPACE::python::handle::get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/handle.hpp, строка 199 · function

```
T * PXR_BOOST_NAMESPACE::python::handle::get() const
```

AST · строки 199–202

```
201 Возвращает m_p
```

<a id="sym-768645"></a>

## PXR_BOOST_NAMESPACE::python::handle::operator !

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/handle.hpp, строка 205 · function

```
bool PXR_BOOST_NAMESPACE::python::handle::operator !() const
```

Результат определяет оператор == для левого операнда m_p и правого операнда 0.

AST · строки 205–208

```
207 Возвращает m_p == 0
```

<a id="sym-768646"></a>

## PXR_BOOST_NAMESPACE::python::handle::release

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/handle.hpp, строка 211 · function

```
T * PXR_BOOST_NAMESPACE::python::handle::release()
```

AST · строки 211–216

```
213 Объявляет — T* result = m_p;
214 Записывает в m_p значение 0
215 Возвращает result
```

<a id="sym-768647"></a>

## PXR_BOOST_NAMESPACE::python::handle::reset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/handle.hpp, строка 219 · function

```
void PXR_BOOST_NAMESPACE::python::handle::reset()
```

AST · строки 219–223

```
221 Вызывает python::xdecref(m_p)
222 Записывает в m_p значение 0
```

<a id="sym-768648"></a>

## PXR_BOOST_NAMESPACE::python::get_managed_object

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/handle.hpp, строка 228 · function

```
PyObject * PXR_BOOST_NAMESPACE::python::get_managed_object(handle<T> const & h,tag_t)
```

AST · строки 228–231

```
230 Возвращает h.get() ? python::upcast<PyObject>(h.get()) : Py_None
```

<a id="sym-768649"></a>

## PXR_BOOST_NAMESPACE::python::implicitly_convertible

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/implicit.hpp, строка 28 · function

```
void PXR_BOOST_NAMESPACE::python::implicitly_convertible(type<Source> * =0,type<Target> * =0)
```

Границы Ctags с фрагментами · строки 28–40

```
30 Операция — typedef converter::implicit<Source,Target> functions;
32 Вызывает converter::registry::push_back( &functions::convertible , &functions::construct , type_id<Target>() #ifndef PXR_BOOST_PYTHON_NO_PY_SIGNATURES , &converter::expected_from_python_type_direct<Source>::get_pytype #endif )
```

<a id="sym-768650"></a>

## PXR_BOOST_NAMESPACE::python::import

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/import.hpp, строка 25 · prototype

```
object PXR_BOOST_PYTHON_DECL PXR_BOOST_NAMESPACE::python::import(str name)
```

Комментарий исходника

```
Import the named module and return a reference to it.
```

<a id="sym-768651"></a>

## PXR_BOOST_NAMESPACE::python::init_base::init_base

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/init.hpp, строка 81 · function

```
PXR_BOOST_NAMESPACE::python::init_base::init_base(char const * doc_,detail::keyword_range const & keywords_)
```

AST · строки 81–83

```
82 Инициализирует — : m_doc(doc_), m_keywords(keywords_)
83 Пустое тело функции.
```

<a id="sym-768652"></a>

## PXR_BOOST_NAMESPACE::python::init_base::init_base

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/init.hpp, строка 85 · function

```
PXR_BOOST_NAMESPACE::python::init_base::init_base(char const * doc_)
```

AST · строки 85–87

```
86 Инициализирует — : m_doc(doc_)
87 Пустое тело функции.
```

<a id="sym-768653"></a>

## PXR_BOOST_NAMESPACE::python::init_base::derived

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/init.hpp, строка 89 · function

```
DerivedT const & PXR_BOOST_NAMESPACE::python::init_base::derived() const
```

Границы Ctags · строки 89–92

```
91 Возвращает *static_cast<DerivedT const*>(this)
```

<a id="sym-768654"></a>

## PXR_BOOST_NAMESPACE::python::init_base::doc_string

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/init.hpp, строка 94 · function

```
char const * PXR_BOOST_NAMESPACE::python::init_base::doc_string() const
```

AST · строки 94–97

```
96 Возвращает m_doc
```

<a id="sym-768655"></a>

## PXR_BOOST_NAMESPACE::python::init_base::keywords

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/init.hpp, строка 99 · function

```
detail::keyword_range const & PXR_BOOST_NAMESPACE::python::init_base::keywords() const
```

Границы Ctags · строки 99–102

```
101 Возвращает m_keywords
```

<a id="sym-768656"></a>

## PXR_BOOST_NAMESPACE::python::init_base::call_policies

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/init.hpp, строка 104 · function

```
default_call_policies PXR_BOOST_NAMESPACE::python::init_base::call_policies()
```

Возвращает результат default_call_policies без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–107

```
106 Возвращает default_call_policies()
```

<a id="sym-768657"></a>

## PXR_BOOST_NAMESPACE::python::init_base::visit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/init.hpp, строка 125 · function

```
void PXR_BOOST_NAMESPACE::python::init_base::visit(classT & cl) const
```

AST · строки 125–138

```
127 Операция — typedef typename DerivedT::signature signature;
128 Операция — typedef typename DerivedT::n_arguments n_arguments;
129 Операция — typedef typename DerivedT::n_defaults n_defaults;
131 Вызывает detail::define_class_init_helper<n_defaults::value>::apply( cl , derived().call_policies() , signature() , n_arguments() , derived().doc_string() , derived().keywords())
```

<a id="sym-768658"></a>

## PXR_BOOST_NAMESPACE::python::init_with_call_policies::init_with_call_policies

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/init.hpp, строка 157 · function

```
PXR_BOOST_NAMESPACE::python::init_with_call_policies::init_with_call_policies(CallPoliciesT const & policies_,char const * doc_,detail::keyword_range const & keywords)
```

AST · строки 157–164

```
162 Инициализирует — : base(doc_, keywords) , m_policies(policies_)
164 Пустое тело функции.
```

<a id="sym-768659"></a>

## PXR_BOOST_NAMESPACE::python::init_with_call_policies::call_policies

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/init.hpp, строка 166 · function

```
CallPoliciesT const & PXR_BOOST_NAMESPACE::python::init_with_call_policies::call_policies() const
```

Границы Ctags · строки 166–169

```
168 Возвращает this->m_policies
```

<a id="sym-768660"></a>

## PXR_BOOST_NAMESPACE::python::init::init

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/init.hpp, строка 246 · function

```
PXR_BOOST_NAMESPACE::python::init::init(char const * doc_=0)
```

AST · строки 246–249

```
247 Инициализирует — : base(doc_)
248 Пустое тело функции.
```

<a id="sym-768661"></a>

## PXR_BOOST_NAMESPACE::python::init::init

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/init.hpp, строка 252 · function

```
PXR_BOOST_NAMESPACE::python::init::init(char const * doc_,detail::keywords<N> const & kw)
```

AST с фрагментами · строки 252–258

```
253 Инициализирует — : base(doc_, kw.range())
255 Объявляет — [[maybe_unused]] typedef typename detail::error::more_keywords_than_init_arguments< N, n_arguments::value + 1 >::too_many_keywords assertion;
```

<a id="sym-768662"></a>

## PXR_BOOST_NAMESPACE::python::init::init

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/init.hpp, строка 261 · function

```
PXR_BOOST_NAMESPACE::python::init::init(detail::keywords<N> const & kw,char const * doc_=0)
```

AST с фрагментами · строки 261–267

```
262 Инициализирует — : base(doc_, kw.range())
264 Объявляет — [[maybe_unused]] typedef typename detail::error::more_keywords_than_init_arguments< N, n_arguments::value + 1 >::too_many_keywords assertion;
```

<a id="sym-768663"></a>

## PXR_BOOST_NAMESPACE::python::init::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/init.hpp, строка 271 · function

```
init_with_call_policies<CallPoliciesT,self_t> PXR_BOOST_NAMESPACE::python::init::operator [](CallPoliciesT const & policies) const
```

AST · строки 271–275

```
273 Возвращает init_with_call_policies<CallPoliciesT, self_t>( policies, this->doc_string(), this->keywords())
```

<a id="sym-768664"></a>

## PXR_BOOST_NAMESPACE::python::detail::def_init_aux

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/init.hpp, строка 329 · function

```
void PXR_BOOST_NAMESPACE::python::detail::def_init_aux(ClassT & cl,Signature const &,NArgs,CallPoliciesT const & policies,char const * doc,detail::keyword_range const & keywords_)
```

AST · строки 329–347

```
338 Вызывает cl.def( "__init__" , detail::make_keyword_range_constructor<Signature,NArgs>( policies , keywords_ , (typename ClassT::metadata::holder*)0 ) , doc )
```

<a id="sym-768665"></a>

## PXR_BOOST_NAMESPACE::python::detail::define_class_init_helper::apply

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/init.hpp, строка 366 · function

```
void PXR_BOOST_NAMESPACE::python::detail::define_class_init_helper::apply(ClassT & cl,CallPoliciesT const & policies,Signature const & args,NArgs,char const * doc,detail::keyword_range keywords)
```

AST · строки 366–382

```
374 Вызывает detail::def_init_aux(cl, args, NArgs(), policies, doc, keywords)
376 Если (keywords.second > keywords.first)
377   Операция — --keywords.second
379 Операция — typedef typename detail::mpl2::int_<NArgs::value - 1> next_nargs;
380 Вызывает define_class_init_helper<NDefaults-1>::apply( cl, policies, Signature(), next_nargs(), doc, keywords)
```

<a id="sym-768666"></a>

## PXR_BOOST_NAMESPACE::python::detail::define_class_init_helper::apply

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/init.hpp, строка 399 · function

```
void PXR_BOOST_NAMESPACE::python::detail::define_class_init_helper::apply(ClassT & cl,CallPoliciesT const & policies,Signature const & args,NArgs,char const * doc,detail::keyword_range const & keywords)
```

AST · строки 399–408

```
407 Вызывает detail::def_init_aux(cl, args, NArgs(), policies, doc, keywords)
```

<a id="sym-768667"></a>

## PXR_BOOST_NAMESPACE::python::instance_holder::instance_holder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/instance_holder.hpp, строка 26 · prototype

```
PXR_BOOST_NAMESPACE::python::instance_holder::instance_holder()
```

Вхождение вызова · строки 26–26

```
26 В теле другой функции вызывается instance_holder(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-768668"></a>

## PXR_BOOST_NAMESPACE::python::instance_holder::~instance_holder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/instance_holder.hpp, строка 27 · prototype

```
PXR_BOOST_NAMESPACE::python::instance_holder::~instance_holder()
```

Реализация для этой записи пока не установлена.

<a id="sym-768669"></a>

## PXR_BOOST_NAMESPACE::python::instance_holder::instance_holder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/instance_holder.hpp, строка 29 · prototype

```
PXR_BOOST_NAMESPACE::python::instance_holder::instance_holder(instance_holder const &)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-768670"></a>

## PXR_BOOST_NAMESPACE::python::instance_holder::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/instance_holder.hpp, строка 30 · prototype

```
instance_holder & PXR_BOOST_NAMESPACE::python::instance_holder::operator =(instance_holder const &)
```

Явное объявление · строки 30–30

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-768671"></a>

## PXR_BOOST_NAMESPACE::python::instance_holder::next

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/instance_holder.hpp, строка 33 · prototype

```
instance_holder * PXR_BOOST_NAMESPACE::python::instance_holder::next() const
```

[Разбор связанной реализации](symbols-0769.md#sym-768676)

Комментарий исходника

```
return the next holder in a chain
```

<a id="sym-768672"></a>

## PXR_BOOST_NAMESPACE::python::instance_holder::holds

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/instance_holder.hpp, строка 41 · prototype

```
void * PXR_BOOST_NAMESPACE::python::instance_holder::holds(type_info,bool null_ptr_only)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-768673"></a>

## PXR_BOOST_NAMESPACE::python::instance_holder::install

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/instance_holder.hpp, строка 43 · prototype

```
void PXR_BOOST_NAMESPACE::python::instance_holder::install(PyObject * inst)
```

Реализация для этой записи пока не установлена.

<a id="sym-768674"></a>

## PXR_BOOST_NAMESPACE::python::instance_holder::allocate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/instance_holder.hpp, строка 50 · prototype

```
void * PXR_BOOST_NAMESPACE::python::instance_holder::allocate(PyObject *,std::size_t offset,std::size_t size,std::size_t alignment=1)
```

Комментарий исходника

```
Allocate storage for an object of the given size at the given
offset in the Python instance<> object if bytes are available
there. Otherwise allocate size bytes of heap memory.
```

<a id="sym-768675"></a>

## PXR_BOOST_NAMESPACE::python::instance_holder::deallocate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/instance_holder.hpp, строка 54 · prototype

```
void PXR_BOOST_NAMESPACE::python::instance_holder::deallocate(PyObject *,void * storage)
```

Комментарий исходника

```
Deallocate storage from the heap if it was not carved out of
the given Python object by allocate(), above.
```

<a id="sym-768676"></a>

## PXR_BOOST_NAMESPACE::python::instance_holder::next

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/instance_holder.hpp, строка 65 · function

```
instance_holder * PXR_BOOST_NAMESPACE::python::instance_holder::next() const
```

AST · строки 65–68

```
67 Возвращает m_next
```

<a id="sym-768677"></a>

## PXR_BOOST_NAMESPACE::python::detail::make_iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/iterator.hpp, строка 33 · function

```
object PXR_BOOST_NAMESPACE::python::detail::make_iterator(Accessor1 get_start,Accessor2 get_finish,NextPolicies next_policies,Target & (*)())
```

AST · строки 33–56

```
47 Возвращает objects::make_iterator_function<Target>( [get_start](auto&& x) { return std::invoke(get_start, std::forward<decltype(x)>(x)); } , [get_finish](auto&& x) { return std::invoke(get_finish, std::forward<decltype(x)>(x)); } , next_policies )
```

<a id="sym-768678"></a>

## PXR_BOOST_NAMESPACE::python::detail::make_iterator::__anond3d249570102

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/iterator.hpp, строка 48 · function

```
PXR_BOOST_NAMESPACE::python::detail::make_iterator::__anond3d249570102(auto&& x)
```

Лямбда AST · строки 48–50

```
48 Захват лямбды — [get_start]
49 Возвращает std::invoke(get_start, std::forward<decltype(x)>(x))
```

<a id="sym-768679"></a>

## PXR_BOOST_NAMESPACE::python::detail::make_iterator::__anond3d249570202

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/iterator.hpp, строка 51 · function

```
PXR_BOOST_NAMESPACE::python::detail::make_iterator::__anond3d249570202(auto&& x)
```

Лямбда AST · строки 51–53

```
51 Захват лямбды — [get_finish]
52 Возвращает std::invoke(get_finish, std::forward<decltype(x)>(x))
```

<a id="sym-768680"></a>

## PXR_BOOST_NAMESPACE::python::detail::iterators_impl::apply::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/iterator.hpp, строка 66 · function

```
iterator PXR_BOOST_NAMESPACE::python::detail::iterators_impl::apply::begin(T & x)
```

Возвращает результат x.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–66

```
66 Возвращает x.begin()
```

<a id="sym-768681"></a>

## PXR_BOOST_NAMESPACE::python::detail::iterators_impl::apply::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/iterator.hpp, строка 67 · function

```
iterator PXR_BOOST_NAMESPACE::python::detail::iterators_impl::apply::end(T & x)
```

Возвращает результат x.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–67

```
67 Возвращает x.end()
```

<a id="sym-768682"></a>

## PXR_BOOST_NAMESPACE::python::detail::iterators_impl::apply::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/iterator.hpp, строка 78 · function

```
iterator PXR_BOOST_NAMESPACE::python::detail::iterators_impl::apply::begin(T & x)
```

Возвращает результат x.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–78

```
78 Возвращает x.begin()
```

<a id="sym-768683"></a>

## PXR_BOOST_NAMESPACE::python::detail::iterators_impl::apply::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/iterator.hpp, строка 79 · function

```
iterator PXR_BOOST_NAMESPACE::python::detail::iterators_impl::apply::end(T & x)
```

Возвращает результат x.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–79

```
79 Возвращает x.end()
```

<a id="sym-768684"></a>

## PXR_BOOST_NAMESPACE::python::range

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/iterator.hpp, строка 98 · function

```
object PXR_BOOST_NAMESPACE::python::range(Accessor1 start,Accessor2 finish)
```

AST · строки 98–105

```
100 Возвращает detail::make_iterator( start, finish , objects::default_iterator_call_policies() , detail::target(start) )
```

<a id="sym-768685"></a>

## PXR_BOOST_NAMESPACE::python::range

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/iterator.hpp, строка 110 · function

```
object PXR_BOOST_NAMESPACE::python::range(Accessor1 start,Accessor2 finish,NextPolicies * =0)
```

AST · строки 110–113

```
112 Возвращает detail::make_iterator(start, finish, NextPolicies(), detail::target(start))
```

<a id="sym-768686"></a>

## PXR_BOOST_NAMESPACE::python::range

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/iterator.hpp, строка 118 · function

```
object PXR_BOOST_NAMESPACE::python::range(Accessor1 start,Accessor2 finish,NextPolicies * =0,type<Target> * =0)
```

AST · строки 118–122

```
121 Возвращает detail::make_iterator(start, finish, NextPolicies(), (Target&(*)())0)
```

<a id="sym-768687"></a>

## PXR_BOOST_NAMESPACE::python::iterator::iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/iterator.hpp, строка 132 · function

```
PXR_BOOST_NAMESPACE::python::iterator::iterator()
```

AST · строки 132–138

```
133 Инициализирует — : object( python::range<NextPolicies>( &iterators<Container>::begin, &iterators<Container>::end ))
137 Пустое тело функции.
```

<a id="sym-768688"></a>

## PXR_BOOST_NAMESPACE::python::detail::list_base::append

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/list.hpp, строка 28 · prototype

```
void PXR_BOOST_NAMESPACE::python::detail::list_base::append(object_cref)
```

Реализация для этой записи пока не установлена.

<a id="sym-768689"></a>

## PXR_BOOST_NAMESPACE::python::detail::list_base::count

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/list.hpp, строка 30 · prototype

```
ssize_t PXR_BOOST_NAMESPACE::python::detail::list_base::count(object_cref value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-768690"></a>

## PXR_BOOST_NAMESPACE::python::detail::list_base::extend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/list.hpp, строка 32 · prototype

```
void PXR_BOOST_NAMESPACE::python::detail::list_base::extend(object_cref sequence)
```

Реализация для этой записи пока не установлена.

<a id="sym-768691"></a>

## PXR_BOOST_NAMESPACE::python::detail::list_base::index

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/list.hpp, строка 34 · prototype

```
long PXR_BOOST_NAMESPACE::python::detail::list_base::index(object_cref value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-768692"></a>

## PXR_BOOST_NAMESPACE::python::detail::list_base::insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/list.hpp, строка 36 · prototype

```
void PXR_BOOST_NAMESPACE::python::detail::list_base::insert(ssize_t index,object_cref)
```

Реализация для этой записи пока не установлена.

<a id="sym-768693"></a>

## PXR_BOOST_NAMESPACE::python::detail::list_base::insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/list.hpp, строка 37 · prototype

```
void PXR_BOOST_NAMESPACE::python::detail::list_base::insert(object const & index,object_cref)
```

Реализация для этой записи пока не установлена.

<a id="sym-768694"></a>

## PXR_BOOST_NAMESPACE::python::detail::list_base::pop

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/list.hpp, строка 39 · prototype

```
object PXR_BOOST_NAMESPACE::python::detail::list_base::pop()
```

[Одноимённые определения макроса](macros.md#macro-2332)

<a id="sym-768695"></a>

## PXR_BOOST_NAMESPACE::python::detail::list_base::pop

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/list.hpp, строка 40 · prototype

```
object PXR_BOOST_NAMESPACE::python::detail::list_base::pop(ssize_t index)
```

[Одноимённые определения макроса](macros.md#macro-2332)

<a id="sym-768696"></a>

## PXR_BOOST_NAMESPACE::python::detail::list_base::pop

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/list.hpp, строка 41 · prototype

```
object PXR_BOOST_NAMESPACE::python::detail::list_base::pop(object const & index)
```

[Одноимённые определения макроса](macros.md#macro-2332)

<a id="sym-768697"></a>

## PXR_BOOST_NAMESPACE::python::detail::list_base::remove

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/list.hpp, строка 43 · prototype

```
void PXR_BOOST_NAMESPACE::python::detail::list_base::remove(object_cref value)
```

Реализация для этой записи пока не установлена.

<a id="sym-768698"></a>

## PXR_BOOST_NAMESPACE::python::detail::list_base::reverse

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/list.hpp, строка 45 · prototype

```
void PXR_BOOST_NAMESPACE::python::detail::list_base::reverse()
```

Реализация для этой записи пока не установлена.

<a id="sym-768699"></a>

## PXR_BOOST_NAMESPACE::python::detail::list_base::sort

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/list.hpp, строка 47 · prototype

```
void PXR_BOOST_NAMESPACE::python::detail::list_base::sort()
```

Реализация для этой записи пока не установлена.

<a id="sym-768700"></a>

## PXR_BOOST_NAMESPACE::python::detail::list_base::sort

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/list.hpp, строка 49 · prototype

```
void PXR_BOOST_NAMESPACE::python::detail::list_base::sort(args_proxy const & args,kwds_proxy const & kwds)
```

Реализация для этой записи пока не установлена.

<a id="sym-768701"></a>

## PXR_BOOST_NAMESPACE::python::detail::list_base::sort

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/list.hpp, строка 52 · prototype

```
void PXR_BOOST_NAMESPACE::python::detail::list_base::sort(object_cref cmpfunc)
```

Реализация для этой записи пока не установлена.

<a id="sym-768702"></a>

## PXR_BOOST_NAMESPACE::python::detail::list_base::list_base

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/list.hpp, строка 56 · prototype

```
PXR_BOOST_NAMESPACE::python::detail::list_base::list_base()
```

Вхождение вызова · строки 56–56

```
56 В теле другой функции вызывается list_base(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-768703"></a>

## PXR_BOOST_NAMESPACE::python::detail::list_base::list_base

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/list.hpp, строка 57 · prototype

```
PXR_BOOST_NAMESPACE::python::detail::list_base::list_base(object_cref sequence)
```

Реализация для этой записи пока не установлена.

<a id="sym-768704"></a>

## PXR_BOOST_NAMESPACE::python::detail::list_base::call

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/list.hpp, строка 61 · prototype

```
detail::new_non_null_reference PXR_BOOST_NAMESPACE::python::detail::list_base::call(object const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-768705"></a>

## PXR_BOOST_NAMESPACE::python::list::list

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/list.hpp, строка 69 · function

```
PXR_BOOST_NAMESPACE::python::list::list()
```

AST · строки 69–69

```
69 Пустое тело функции.
```

<a id="sym-768706"></a>

## PXR_BOOST_NAMESPACE::python::list::list

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/list.hpp, строка 72 · function

```
PXR_BOOST_NAMESPACE::python::list::list(T const & sequence)
```

AST · строки 72–75

```
73 Инициализирует — : base(object(sequence))
74 Пустое тело функции.
```

<a id="sym-768707"></a>

## PXR_BOOST_NAMESPACE::python::list::append

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/list.hpp, строка 78 · function

```
void PXR_BOOST_NAMESPACE::python::list::append(T const & x)
```

AST · строки 78–81

```
80 Вызывает base::append(object(x))
```

<a id="sym-768708"></a>

## PXR_BOOST_NAMESPACE::python::list::count

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/list.hpp, строка 84 · function

```
ssize_t PXR_BOOST_NAMESPACE::python::list::count(T const & value) const
```

AST · строки 84–87

```
86 Возвращает base::count(object(value))
```

<a id="sym-768709"></a>

## PXR_BOOST_NAMESPACE::python::list::extend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/list.hpp, строка 90 · function

```
void PXR_BOOST_NAMESPACE::python::list::extend(T const & x)
```

AST · строки 90–93

```
92 Вызывает base::extend(object(x))
```

<a id="sym-768710"></a>

## PXR_BOOST_NAMESPACE::python::list::index

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/list.hpp, строка 96 · function

```
long PXR_BOOST_NAMESPACE::python::list::index(T const & x) const
```

AST · строки 96–99

```
98 Возвращает base::index(object(x))
```

<a id="sym-768711"></a>

## PXR_BOOST_NAMESPACE::python::list::insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/list.hpp, строка 102 · function

```
void PXR_BOOST_NAMESPACE::python::list::insert(ssize_t index,T const & x)
```

AST · строки 102–105

```
104 Вызывает base::insert(index, object(x))
```

<a id="sym-768712"></a>

## PXR_BOOST_NAMESPACE::python::list::insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/list.hpp, строка 108 · function

```
void PXR_BOOST_NAMESPACE::python::list::insert(object const & index,T const & x)
```

AST · строки 108–111

```
110 Вызывает base::insert(index, object(x))
```

<a id="sym-768713"></a>

## PXR_BOOST_NAMESPACE::python::list::pop

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/list.hpp, строка 113 · function

```
object PXR_BOOST_NAMESPACE::python::list::pop()
```

Возвращает результат base::pop без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–113

```
113 Возвращает base::pop()
```

<a id="sym-768714"></a>

## PXR_BOOST_NAMESPACE::python::list::pop

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/list.hpp, строка 114 · function

```
object PXR_BOOST_NAMESPACE::python::list::pop(ssize_t index)
```

Возвращает результат base::pop с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–114

```
114 Возвращает base::pop(index)
```

<a id="sym-768715"></a>

## PXR_BOOST_NAMESPACE::python::list::pop

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/list.hpp, строка 117 · function

```
object PXR_BOOST_NAMESPACE::python::list::pop(T const & index)
```

AST · строки 117–120

```
119 Возвращает base::pop(object(index))
```

<a id="sym-768716"></a>

## PXR_BOOST_NAMESPACE::python::list::remove

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/list.hpp, строка 123 · function

```
void PXR_BOOST_NAMESPACE::python::list::remove(T const & value)
```

AST · строки 123–126

```
125 Вызывает base::remove(object(value))
```

<a id="sym-768717"></a>

## PXR_BOOST_NAMESPACE::python::list::sort

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/list.hpp, строка 129 · function

```
void PXR_BOOST_NAMESPACE::python::list::sort()
```

Передаёт управление base::sort без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 129–129

```
129 Вызывает base::sort()
```

<a id="sym-768718"></a>

## PXR_BOOST_NAMESPACE::python::list::sort

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/list.hpp, строка 132 · function

```
void PXR_BOOST_NAMESPACE::python::list::sort(T const & value)
```

AST · строки 132–135

```
134 Вызывает base::sort(object(value))
```

<a id="sym-768719"></a>

## PXR_BOOST_NAMESPACE::python::detail::long_base::long_base

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/long.hpp, строка 28 · prototype

```
PXR_BOOST_NAMESPACE::python::detail::long_base::long_base()
```

Реализация для этой записи пока не установлена.

<a id="sym-768720"></a>

## PXR_BOOST_NAMESPACE::python::detail::long_base::long_base

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/long.hpp, строка 29 · prototype

```
PXR_BOOST_NAMESPACE::python::detail::long_base::long_base(object_cref rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-768721"></a>

## PXR_BOOST_NAMESPACE::python::detail::long_base::long_base

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/long.hpp, строка 30 · prototype

```
PXR_BOOST_NAMESPACE::python::detail::long_base::long_base(object_cref rhs,object_cref base)
```

Реализация для этой записи пока не установлена.

<a id="sym-768722"></a>

## PXR_BOOST_NAMESPACE::python::detail::long_base::call

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/long.hpp, строка 35 · prototype

```
detail::new_reference PXR_BOOST_NAMESPACE::python::detail::long_base::call(object const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-768723"></a>

## PXR_BOOST_NAMESPACE::python::detail::long_base::call

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/long.hpp, строка 36 · prototype

```
detail::new_reference PXR_BOOST_NAMESPACE::python::detail::long_base::call(object const &,object const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-768724"></a>

## PXR_BOOST_NAMESPACE::python::long_::long_

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/long.hpp, строка 44 · function

```
PXR_BOOST_NAMESPACE::python::long_::long_()
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-768725"></a>

## PXR_BOOST_NAMESPACE::python::long_::long_

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/long.hpp, строка 47 · function

```
PXR_BOOST_NAMESPACE::python::long_::long_(T const & rhs)
```

AST · строки 47–50

```
48 Инициализирует — : detail::long_base(object(rhs))
49 Пустое тело функции.
```

<a id="sym-768726"></a>

## PXR_BOOST_NAMESPACE::python::long_::long_

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/long.hpp, строка 53 · function

```
PXR_BOOST_NAMESPACE::python::long_::long_(T const & rhs,U const & base)
```

AST · строки 53–56

```
54 Инициализирует — : detail::long_base(object(rhs), object(base))
55 Пустое тело функции.
```

<a id="sym-768727"></a>

## PXR_BOOST_NAMESPACE::python::detail::extractor_type_id

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/lvalue_from_pytype.hpp, строка 33 · function

```
type_info PXR_BOOST_NAMESPACE::python::detail::extractor_type_id(T & (*)(U))
```

AST · строки 33–36

```
35 Возвращает type_id<T>()
```

<a id="sym-768728"></a>

## PXR_BOOST_NAMESPACE::python::detail::normalized_extractor::execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/lvalue_from_pytype.hpp, строка 45 · function

```
void * PXR_BOOST_NAMESPACE::python::detail::normalized_extractor::execute(PyObject * op)
```

AST · строки 45–52

```
47 Операция — typedef typename add_lvalue_reference<U>::type param;
48 Возвращает &Extractor::execute( PXR_BOOST_NAMESPACE::python::detail::void_ptr_to_reference( op, (param(*)())0 ) )
```

<a id="sym-768729"></a>

## PXR_BOOST_NAMESPACE::python::detail::normalize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/lvalue_from_pytype.hpp, строка 62 · function

```
normalized_extractor<Extractor,U> PXR_BOOST_NAMESPACE::python::detail::normalize(T (*)(U),Extractor * =0)
```

AST · строки 62–65

```
64 Возвращает normalized_extractor<Extractor, U>()
```

<a id="sym-768730"></a>

## PXR_BOOST_NAMESPACE::python::extract_member::execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/lvalue_from_pytype.hpp, строка 73 · function

```
MemberType & PXR_BOOST_NAMESPACE::python::extract_member::execute(InstanceType & c)
```

Границы Ctags · строки 73–77

```
75 Операция — (void)Py_TYPE(&c)
76 Возвращает c.*member
```

<a id="sym-768731"></a>

## PXR_BOOST_NAMESPACE::python::extract_identity::execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/lvalue_from_pytype.hpp, строка 85 · function

```
InstanceType & PXR_BOOST_NAMESPACE::python::extract_identity::execute(InstanceType & c)
```

Границы Ctags · строки 85–89

```
87 Операция — (void)Py_TYPE(&c)
88 Возвращает c
```

<a id="sym-768732"></a>

## PXR_BOOST_NAMESPACE::python::lvalue_from_pytype::lvalue_from_pytype

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/lvalue_from_pytype.hpp, строка 98 · function

```
PXR_BOOST_NAMESPACE::python::lvalue_from_pytype::lvalue_from_pytype()
```

AST с фрагментами · строки 98–107

```
100 Вызывает converter::registry::insert ( &extract , detail::extractor_type_id(&Extractor::execute) #ifndef PXR_BOOST_PYTHON_NO_PY_SIGNATURES , &get_pytype #endif )
```

<a id="sym-768733"></a>

## PXR_BOOST_NAMESPACE::python::lvalue_from_pytype::extract

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/lvalue_from_pytype.hpp, строка 109 · function

```
void * PXR_BOOST_NAMESPACE::python::lvalue_from_pytype::extract(PyObject * op)
```

AST · строки 109–117

```
111 Возвращает PyObject_TypeCheck(op, const_cast<PyTypeObject*>(python_type)) ? const_cast<void*>( static_cast<void const volatile*>( detail::normalize<Extractor>(&Extractor::execute).execute(op))) : 0
```

<a id="sym-768734"></a>

## PXR_BOOST_NAMESPACE::python::lvalue_from_pytype::get_pytype

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/lvalue_from_pytype.hpp, строка 119 · function

```
PyTypeObject const * PXR_BOOST_NAMESPACE::python::lvalue_from_pytype::get_pytype()
```

AST · строки 119–119

```
119 Возвращает python_type
```

<a id="sym-768735"></a>

## PXR_BOOST_NAMESPACE::python::detail::install_holder::install_holder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/make_constructor.hpp, строка 42 · function

```
PXR_BOOST_NAMESPACE::python::detail::install_holder::install_holder(PyObject * args_)
```

AST · строки 42–43

```
43 Инициализирует — : m_self(PyTuple_GetItem(args_, 0))
43 Пустое тело функции.
```

<a id="sym-768736"></a>

## PXR_BOOST_NAMESPACE::python::detail::install_holder::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/make_constructor.hpp, строка 45 · function

```
PyObject * PXR_BOOST_NAMESPACE::python::detail::install_holder::operator ()(T x) const
```

AST · строки 45–49

```
47 Вызывает dispatch(x, is_pointer<T>())
48 Возвращает none()
```

<a id="sym-768737"></a>

## PXR_BOOST_NAMESPACE::python::detail::install_holder::dispatch

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/make_constructor.hpp, строка 53 · function

```
void PXR_BOOST_NAMESPACE::python::detail::install_holder::dispatch(U * x,detail::true_) const
```

AST · строки 53–57

```
55 Объявляет — std::unique_ptr<U> owner(x);
56 Вызывает dispatch(std::move(owner), detail::false_())
```

<a id="sym-768738"></a>

## PXR_BOOST_NAMESPACE::python::detail::install_holder::dispatch

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/make_constructor.hpp, строка 60 · function

```
void PXR_BOOST_NAMESPACE::python::detail::install_holder::dispatch(Ptr x,detail::false_) const
```

AST · строки 60–74

```
62 Операция — typedef typename pointee<Ptr>::type value_type;
63 Операция — typedef objects::pointer_holder<Ptr,value_type> holder;
64 Операция — typedef objects::instance<holder> instance_t;
66 Объявляет — void* memory = holder::allocate(this->m_self, offsetof(instance_t, storage), sizeof(holder));
67 Защищённый блок — try
68   Вызывает (new (memory) holder(std::move(x)))->install(this->m_self)
70   Обработчик исключения — catch(...)
71     Вызывает holder::deallocate(this->m_self, memory)
72     Выбрасывает исключение — throw;
```

<a id="sym-768739"></a>

## PXR_BOOST_NAMESPACE::python::detail::offset_args::offset_args

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/make_constructor.hpp, строка 91 · function

```
PXR_BOOST_NAMESPACE::python::detail::offset_args::offset_args(BaseArgs base_)
```

AST · строки 91–91

```
91 Инициализирует — : base(base_)
91 Пустое тело функции.
```

<a id="sym-768740"></a>

## PXR_BOOST_NAMESPACE::python::detail::get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/make_constructor.hpp, строка 96 · function

```
PyObject * PXR_BOOST_NAMESPACE::python::detail::get(detail::mpl2::int_<N>,offset_args<BaseArgs,Offset> const & args_)
```

AST · строки 96–99

```
98 Возвращает get(detail::mpl2::int_<(N+Offset::value)>(), args_.base)
```

<a id="sym-768741"></a>

## PXR_BOOST_NAMESPACE::python::detail::arity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/make_constructor.hpp, строка 102 · function

```
unsigned PXR_BOOST_NAMESPACE::python::detail::arity(offset_args<BaseArgs,Offset> const & args_)
```

AST · строки 102–105

```
104 Возвращает arity(args_.base) - Offset::value
```

<a id="sym-768742"></a>

## PXR_BOOST_NAMESPACE::python::detail::constructor_policy::constructor_policy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/make_constructor.hpp, строка 110 · function

```
PXR_BOOST_NAMESPACE::python::detail::constructor_policy::constructor_policy(BasePolicy_ base)
```

AST · строки 110–110

```
110 Инициализирует — : BasePolicy_(base)
110 Пустое тело функции.
```

<a id="sym-768743"></a>

## PXR_BOOST_NAMESPACE::python::detail::make_constructor_aux

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/make_constructor.hpp, строка 148 · function

```
object PXR_BOOST_NAMESPACE::python::detail::make_constructor_aux(F f,CallPolicies const & p,Sig const &)
```

AST · строки 148–164

```
154 Операция — typedef typename outer_constructor_signature<Sig>::type outer_signature;
156 Операция — typedef constructor_policy<CallPolicies> inner_policy;
158 Возвращает objects::function_object( objects::py_function( detail::caller<F,inner_policy,Sig>(f, inner_policy(p)) , outer_signature() ) )
```

<a id="sym-768744"></a>

## PXR_BOOST_NAMESPACE::python::detail::make_constructor_aux

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/make_constructor.hpp, строка 171 · function

```
object PXR_BOOST_NAMESPACE::python::detail::make_constructor_aux(F f,CallPolicies const & p,Sig const &,detail::keyword_range const & kw,NumKeywords)
```

AST с фрагментами · строки 171–196

```
179 Операция — enum { arity = detail::mpl2::size<Sig>::value - 1 }
181 Объявляет — [[maybe_unused]] typedef typename detail::error::more_keywords_than_function_arguments< NumKeywords::value, arity >::too_many_keywords assertion;
185 Операция — typedef typename outer_constructor_signature<Sig>::type outer_signature;
187 Операция — typedef constructor_policy<CallPolicies> inner_policy;
189 Возвращает objects::function_object( objects::py_function( detail::caller<F,inner_policy,Sig>(f, inner_policy(p)) , outer_signature() ) , kw )
```

<a id="sym-768745"></a>

## PXR_BOOST_NAMESPACE::python::detail::make_constructor_dispatch

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/make_constructor.hpp, строка 207 · function

```
object PXR_BOOST_NAMESPACE::python::detail::make_constructor_dispatch(F f,CallPolicies const & policies,Keywords const & kw,detail::mpl2::true_)
```

AST · строки 207–216

```
209 Возвращает detail::make_constructor_aux( f , policies , detail::get_signature(f) , kw.range() , detail::mpl2::int_<Keywords::size>() )
```

<a id="sym-768746"></a>

## PXR_BOOST_NAMESPACE::python::detail::make_constructor_dispatch

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/make_constructor.hpp, строка 219 · function

```
object PXR_BOOST_NAMESPACE::python::detail::make_constructor_dispatch(F f,CallPolicies const & policies,Signature const & sig,detail::mpl2::false_)
```

Возвращает результат detail::make_constructor_aux с аргументами  f , policies , sig . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–226

```
221 Возвращает detail::make_constructor_aux( f , policies , sig )
```

<a id="sym-768747"></a>

## PXR_BOOST_NAMESPACE::python::make_constructor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/make_constructor.hpp, строка 235 · function

```
object PXR_BOOST_NAMESPACE::python::make_constructor(F f)
```

AST · строки 235–239

```
237 Возвращает detail::make_constructor_aux( f,default_call_policies(), detail::get_signature(f))
```

<a id="sym-768748"></a>

## PXR_BOOST_NAMESPACE::python::make_constructor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/make_constructor.hpp, строка 242 · function

```
object PXR_BOOST_NAMESPACE::python::make_constructor(F f,CallPolicies const & policies)
```

AST · строки 242–246

```
244 Возвращает detail::make_constructor_aux( f, policies, detail::get_signature(f))
```

<a id="sym-768749"></a>

## PXR_BOOST_NAMESPACE::python::make_constructor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/make_constructor.hpp, строка 249 · function

```
object PXR_BOOST_NAMESPACE::python::make_constructor(F f,CallPolicies const & policies,KeywordsOrSignature const & keywords_or_signature)
```

AST · строки 249–264

```
254 Операция — typedef typename detail::is_reference_to_keywords<KeywordsOrSignature&>::type is_kw;
258 Возвращает detail::make_constructor_dispatch( f , policies , keywords_or_signature , is_kw() )
```

<a id="sym-768750"></a>

## PXR_BOOST_NAMESPACE::python::make_constructor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/make_constructor.hpp, строка 267 · function

```
object PXR_BOOST_NAMESPACE::python::make_constructor(F f,CallPolicies const & policies,Keywords const & kw,Signature const & sig)
```

AST · строки 267–281

```
274 Возвращает detail::make_constructor_aux( f , policies , sig , kw.range() , detail::mpl2::int_<Keywords::size>() )
```

<a id="sym-768751"></a>

## PXR_BOOST_NAMESPACE::python::detail::make_function_aux

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/make_function.hpp, строка 38 · function

```
object PXR_BOOST_NAMESPACE::python::detail::make_function_aux(F f,CallPolicies const & p,Sig const &)
```

AST · строки 38–47

```
44 Возвращает objects::function_object( detail::caller<F,CallPolicies,Sig>(f, p) )
```

<a id="sym-768752"></a>

## PXR_BOOST_NAMESPACE::python::detail::make_function_aux

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/make_function.hpp, строка 54 · function

```
object PXR_BOOST_NAMESPACE::python::detail::make_function_aux(F f,CallPolicies const & p,Sig const &,detail::keyword_range const & kw,NumKeywords)
```

AST с фрагментами · строки 54–71

```
62 Операция — enum { arity = detail::mpl2::size<Sig>::value - 1 }
64 Объявляет — [[maybe_unused]] typedef typename detail::error::more_keywords_than_function_arguments< NumKeywords::value, arity >::too_many_keywords assertion;
68 Возвращает objects::function_object( detail::caller<F,CallPolicies,Sig>(f, p) , kw)
```

<a id="sym-768753"></a>

## PXR_BOOST_NAMESPACE::python::detail::make_function_dispatch

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/make_function.hpp, строка 79 · function

```
object PXR_BOOST_NAMESPACE::python::detail::make_function_dispatch(F f,CallPolicies const & policies,Keywords const & kw,detail::mpl2::true_)
```

AST · строки 79–88

```
81 Возвращает detail::make_function_aux( f , policies , detail::get_signature(f) , kw.range() , detail::mpl2::int_<Keywords::size>() )
```

<a id="sym-768754"></a>

## PXR_BOOST_NAMESPACE::python::detail::make_function_dispatch

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/make_function.hpp, строка 91 · function

```
object PXR_BOOST_NAMESPACE::python::detail::make_function_dispatch(F f,CallPolicies const & policies,Signature const & sig,detail::mpl2::false_)
```

Возвращает результат detail::make_function_aux с аргументами  f , policies , sig . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–98

```
93 Возвращает detail::make_function_aux( f , policies , sig )
```

<a id="sym-768755"></a>

## PXR_BOOST_NAMESPACE::python::make_function

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/make_function.hpp, строка 109 · function

```
object PXR_BOOST_NAMESPACE::python::make_function(F f)
```

AST · строки 109–113

```
111 Возвращает detail::make_function_aux( f,default_call_policies(), detail::get_signature(f))
```

<a id="sym-768756"></a>

## PXR_BOOST_NAMESPACE::python::make_function

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/make_function.hpp, строка 116 · function

```
object PXR_BOOST_NAMESPACE::python::make_function(F f,CallPolicies const & policies)
```

AST · строки 116–120

```
118 Возвращает detail::make_function_aux( f, policies, detail::get_signature(f))
```

<a id="sym-768757"></a>

## PXR_BOOST_NAMESPACE::python::make_function

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/make_function.hpp, строка 123 · function

```
object PXR_BOOST_NAMESPACE::python::make_function(F f,CallPolicies const & policies,KeywordsOrSignature const & keywords_or_signature)
```

AST · строки 123–138

```
128 Операция — typedef typename detail::is_reference_to_keywords<KeywordsOrSignature&>::type is_kw;
132 Возвращает detail::make_function_dispatch( f , policies , keywords_or_signature , is_kw() )
```

<a id="sym-768758"></a>

## PXR_BOOST_NAMESPACE::python::make_function

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/make_function.hpp, строка 141 · function

```
object PXR_BOOST_NAMESPACE::python::make_function(F f,CallPolicies const & policies,Keywords const & kw,Signature const & sig)
```

AST · строки 141–155

```
148 Возвращает detail::make_function_aux( f , policies , sig , kw.range() , detail::mpl2::int_<Keywords::size>() )
```

<a id="sym-768759"></a>

## PXR_BOOST_NAMESPACE::python::detail::init_module

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/module_init.hpp, строка 24 · prototype

```
PXR_BOOST_PYTHON_DECL PyObject * PXR_BOOST_NAMESPACE::python::detail::init_module(PyModuleDef &,void (*)())
```

Реализация для этой записи пока не установлена.

<a id="sym-768760"></a>

## PXR_BOOST_NAMESPACE::python::len

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object.hpp, строка 26 · function

```
ssize_t PXR_BOOST_NAMESPACE::python::len(object const & obj)
```

AST · строки 26–31

```
28 Объявляет — ssize_t result = PyObject_Length(obj.ptr());
29 Если (PyErr_Occurred())
29   Вызывает throw_error_already_set()
30 Возвращает result
```

<a id="sym-768761"></a>

## PXR_BOOST_NAMESPACE::python::objects::add_to_namespace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/add_to_namespace.hpp, строка 23 · prototype

```
PXR_BOOST_PYTHON_DECL void PXR_BOOST_NAMESPACE::python::objects::add_to_namespace(object const & name_space,char const * name,object const & attribute)
```

Комментарий исходника

```

A setattr that's "smart" about function overloading (and docstrings).
```

<a id="sym-768762"></a>

## PXR_BOOST_NAMESPACE::python::objects::add_to_namespace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/add_to_namespace.hpp, строка 26 · prototype

```
PXR_BOOST_PYTHON_DECL void PXR_BOOST_NAMESPACE::python::objects::add_to_namespace(object const & name_space,char const * name,object const & attribute,char const * doc)
```

Реализация для этой записи пока не установлена.

<a id="sym-768763"></a>

## PXR_BOOST_NAMESPACE::python::objects::class_base::class_base

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/class.hpp, строка 28 · prototype

```
PXR_BOOST_NAMESPACE::python::objects::class_base::class_base(char const * name,std::size_t num_types,type_info const * const types,char const * doc=0)
```

Комментарий исходника

```
constructor
```

<a id="sym-768764"></a>

## PXR_BOOST_NAMESPACE::python::objects::class_base::enable_pickling_

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/class.hpp, строка 41 · prototype

```
void PXR_BOOST_NAMESPACE::python::objects::class_base::enable_pickling_(bool getstate_manages_dict)
```

Комментарий исходника

```
Implementation detail. Hiding this in the private section would
require use of template friend declarations.
```

<a id="sym-768765"></a>

## PXR_BOOST_NAMESPACE::python::objects::class_base::add_property

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/class.hpp, строка 44 · prototype

```
void PXR_BOOST_NAMESPACE::python::objects::class_base::add_property(char const * name,object const & fget,char const * docstr)
```

Реализация для этой записи пока не установлена.

<a id="sym-768766"></a>

## PXR_BOOST_NAMESPACE::python::objects::class_base::add_property

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/class.hpp, строка 46 · prototype

```
void PXR_BOOST_NAMESPACE::python::objects::class_base::add_property(char const * name,object const & fget,object const & fset,char const * docstr)
```

Реализация для этой записи пока не установлена.

<a id="sym-768767"></a>

## PXR_BOOST_NAMESPACE::python::objects::class_base::add_static_property

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/class.hpp, строка 49 · prototype

```
void PXR_BOOST_NAMESPACE::python::objects::class_base::add_static_property(char const * name,object const & fget)
```

Реализация для этой записи пока не установлена.

<a id="sym-768768"></a>

## PXR_BOOST_NAMESPACE::python::objects::class_base::add_static_property

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/class.hpp, строка 50 · prototype

```
void PXR_BOOST_NAMESPACE::python::objects::class_base::add_static_property(char const * name,object const & fget,object const & fset)
```

Реализация для этой записи пока не установлена.

<a id="sym-768769"></a>

## PXR_BOOST_NAMESPACE::python::objects::class_base::setattr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/class.hpp, строка 53 · prototype

```
void PXR_BOOST_NAMESPACE::python::objects::class_base::setattr(char const * name,object const &)
```

Комментарий исходника

```
Retrieve the underlying object
```

<a id="sym-768770"></a>

## PXR_BOOST_NAMESPACE::python::objects::class_base::set_instance_size

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/class.hpp, строка 58 · prototype

```
void PXR_BOOST_NAMESPACE::python::objects::class_base::set_instance_size(std::size_t bytes)
```

Комментарий исходника

```
Set a special attribute in the class which tells Boost.Python
to allocate extra bytes for embedded C++ objects in Python
instances.
```

<a id="sym-768771"></a>

## PXR_BOOST_NAMESPACE::python::objects::class_base::def_no_init

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/class.hpp, строка 62 · prototype

```
void PXR_BOOST_NAMESPACE::python::objects::class_base::def_no_init()
```

Комментарий исходника

```
Set an __init__ function which throws an appropriate exception
for abstract classes.
```

<a id="sym-768772"></a>

## PXR_BOOST_NAMESPACE::python::objects::class_base::make_method_static

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/class.hpp, строка 66 · prototype

```
void PXR_BOOST_NAMESPACE::python::objects::class_base::make_method_static(const char * method_name)
```

Комментарий исходника

```
Effects:
setattr(self, staticmethod(getattr(self, method_name)))
```

<a id="sym-768773"></a>

## PXR_BOOST_NAMESPACE::python::objects::registered_class_object

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/class_detail.hpp, строка 21 · prototype

```
PXR_BOOST_PYTHON_DECL type_handle PXR_BOOST_NAMESPACE::python::objects::registered_class_object(type_info id)
```

Реализация для этой записи пока не установлена.

<a id="sym-768774"></a>

## PXR_BOOST_NAMESPACE::python::objects::class_metatype

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/class_detail.hpp, строка 22 · prototype

```
PXR_BOOST_PYTHON_DECL type_handle PXR_BOOST_NAMESPACE::python::objects::class_metatype()
```

Реализация для этой записи пока не установлена.

<a id="sym-768775"></a>

## PXR_BOOST_NAMESPACE::python::objects::class_type

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/class_detail.hpp, строка 23 · prototype

```
PXR_BOOST_PYTHON_DECL type_handle PXR_BOOST_NAMESPACE::python::objects::class_type()
```

Реализация для этой записи пока не установлена.

<a id="sym-768776"></a>

## PXR_BOOST_NAMESPACE::python::objects::copy_class_object

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/class_metadata.hpp, строка 46 · prototype

```
PXR_BOOST_PYTHON_DECL void PXR_BOOST_NAMESPACE::python::objects::copy_class_object(type_info const & src,type_info const & dst)
```

Реализация для этой записи пока не установлена.

<a id="sym-768777"></a>

## PXR_BOOST_NAMESPACE::python::objects::register_base_of::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/class_metadata.hpp, строка 55 · function

```
void PXR_BOOST_NAMESPACE::python::objects::register_base_of::operator ()(Base *) const
```

AST · строки 55–67

```
57 Операция — static_assert(!(PXR_BOOST_NAMESPACE::python::detail::is_same<Base,Derived>::value));
60 Вызывает register_dynamic_id<Base>()
63 Вызывает register_conversion<Derived,Base>(false)
66 Вызывает this->register_downcast((Base*)0, PXR_BOOST_NAMESPACE::python::detail::is_polymorphic<Base>())
```

<a id="sym-768778"></a>

## PXR_BOOST_NAMESPACE::python::objects::register_base_of::register_downcast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/class_metadata.hpp, строка 70 · function

```
void PXR_BOOST_NAMESPACE::python::objects::register_base_of::register_downcast(void *,PXR_BOOST_NAMESPACE::python::detail::false_)
```

AST · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-768779"></a>

## PXR_BOOST_NAMESPACE::python::objects::register_base_of::register_downcast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/class_metadata.hpp, строка 73 · function

```
void PXR_BOOST_NAMESPACE::python::objects::register_base_of::register_downcast(Base *,PXR_BOOST_NAMESPACE::python::detail::true_)
```

AST · строки 73–76

```
75 Вызывает register_conversion<Base, Derived>(true)
```

<a id="sym-768780"></a>

## PXR_BOOST_NAMESPACE::python::objects::register_bases

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/class_metadata.hpp, строка 85 · function

```
void PXR_BOOST_NAMESPACE::python::objects::register_bases(std::index_sequence<I...>)
```

AST с фрагментами · строки 85–92

```
87 Операция — ((register_base_of<T>()( typename python::detail::add_pointer< typename python::detail::mpl2::at_c<Bases, I>::type >::type(nullptr)) ), ...)
```

<a id="sym-768781"></a>

## PXR_BOOST_NAMESPACE::python::objects::register_shared_ptr_from_python_and_casts

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/class_metadata.hpp, строка 95 · function

```
void PXR_BOOST_NAMESPACE::python::objects::register_shared_ptr_from_python_and_casts(T *,Bases)
```

AST · строки 95–110

```
98 Ветка препроцессора — #ifdef PXR_BOOST_PYTHON_HAS_BOOST_SHARED_PTR
99   Вызывает python::detail::force_instantiate(converter::shared_ptr_from_python<T, boost::shared_ptr>())
101 Вызывает python::detail::force_instantiate(converter::shared_ptr_from_python<T, std::shared_ptr>())
107 Вызывает register_dynamic_id<T>()
108 Вызывает register_bases<T, Bases>( std::make_index_sequence<python::detail::mpl2::size<Bases>::value>())
```

<a id="sym-768782"></a>

## PXR_BOOST_NAMESPACE::python::objects::class_metadata::register_

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/class_metadata.hpp, строка 216 · function

```
void PXR_BOOST_NAMESPACE::python::objects::class_metadata::register_()
```

AST · строки 216–219

```
218 Вызывает class_metadata::register_aux((T*)0)
```

<a id="sym-768783"></a>

## PXR_BOOST_NAMESPACE::python::objects::class_metadata::register_aux

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/class_metadata.hpp, строка 223 · function

```
void PXR_BOOST_NAMESPACE::python::objects::class_metadata::register_aux(python::wrapper<T2> *)
```

AST · строки 223–227

```
225 Операция — typedef typename python::detail::mpl2::not_<PXR_BOOST_NAMESPACE::python::detail::is_same<T2,wrapped> >::type use_callback;
226 Вызывает class_metadata::register_aux2((T2*)0, use_callback())
```

<a id="sym-768784"></a>

## PXR_BOOST_NAMESPACE::python::objects::class_metadata::register_aux

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/class_metadata.hpp, строка 229 · function

```
void PXR_BOOST_NAMESPACE::python::objects::class_metadata::register_aux(void *)
```

AST · строки 229–233

```
231 Операция — typedef typename python::detail::is_base_and_derived<T,wrapped>::type use_callback;
232 Вызывает class_metadata::register_aux2((T*)0, use_callback())
```

<a id="sym-768785"></a>

## PXR_BOOST_NAMESPACE::python::objects::class_metadata::register_aux2

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/class_metadata.hpp, строка 236 · function

```
void PXR_BOOST_NAMESPACE::python::objects::class_metadata::register_aux2(T2 *,Callback)
```

AST · строки 236–245

```
238 Вызывает objects::register_shared_ptr_from_python_and_casts((T2*)0, bases())
239 Вызывает class_metadata::maybe_register_callback_class((T2*)0, Callback())
241 Вызывает class_metadata::maybe_register_class_to_python((T2*)0, is_noncopyable())
243 Вызывает class_metadata::maybe_register_pointer_to_python( (T2*)0, (use_value_holder*)0, (use_back_reference*)0)
```

<a id="sym-768786"></a>

## PXR_BOOST_NAMESPACE::python::objects::class_metadata::maybe_register_pointer_to_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/class_metadata.hpp, строка 251 · function

```
void PXR_BOOST_NAMESPACE::python::objects::class_metadata::maybe_register_pointer_to_python(...)
```

AST · строки 251–251

```
251 Пустое тело функции.
```

<a id="sym-768787"></a>

## PXR_BOOST_NAMESPACE::python::objects::class_metadata::maybe_register_pointer_to_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/class_metadata.hpp, строка 254 · function

```
void PXR_BOOST_NAMESPACE::python::objects::class_metadata::maybe_register_pointer_to_python(void *,void *,python::detail::mpl2::true_ *)
```

AST · строки 254–258

```
256 Вызывает objects::copy_class_object(python::type_id<T>(), python::type_id<back_reference<T const &> >())
257 Вызывает objects::copy_class_object(python::type_id<T>(), python::type_id<back_reference<T &> >())
```

<a id="sym-768788"></a>

## PXR_BOOST_NAMESPACE::python::objects::class_metadata::maybe_register_pointer_to_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/class_metadata.hpp, строка 262 · function

```
void PXR_BOOST_NAMESPACE::python::objects::class_metadata::maybe_register_pointer_to_python(T2 *,python::detail::mpl2::false_ *,python::detail::mpl2::false_ *)
```

AST · строки 262–274

```
264 Вызывает python::detail::force_instantiate( objects::class_value_wrapper< held_type , make_ptr_instance<T2, pointer_holder<held_type, T2> > >() )
270 Ветка препроцессора — #ifndef PXR_BOOST_PYTHON_NO_PY_SIGNATURES
272   Вызывает objects::copy_class_object(python::type_id<T2>(), python::type_id<held_type>())
```

<a id="sym-768789"></a>

## PXR_BOOST_NAMESPACE::python::objects::class_metadata::maybe_register_class_to_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/class_metadata.hpp, строка 278 · function

```
void PXR_BOOST_NAMESPACE::python::objects::class_metadata::maybe_register_class_to_python(void *,python::detail::mpl2::true_)
```

AST · строки 278–278

```
278 Пустое тело функции.
```

<a id="sym-768790"></a>

## PXR_BOOST_NAMESPACE::python::objects::class_metadata::maybe_register_class_to_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/class_metadata.hpp, строка 282 · function

```
void PXR_BOOST_NAMESPACE::python::objects::class_metadata::maybe_register_class_to_python(T2 *,python::detail::mpl2::false_)
```

AST · строки 282–289

```
284 Вызывает python::detail::force_instantiate(class_cref_wrapper<T2, make_instance<T2, holder> >())
285 Ветка препроцессора — #ifndef PXR_BOOST_PYTHON_NO_PY_SIGNATURES
287   Вызывает objects::copy_class_object(python::type_id<T2>(), python::type_id<held_type>())
```

<a id="sym-768791"></a>

## PXR_BOOST_NAMESPACE::python::objects::class_metadata::maybe_register_callback_class

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/class_metadata.hpp, строка 294 · function

```
void PXR_BOOST_NAMESPACE::python::objects::class_metadata::maybe_register_callback_class(void *,python::detail::mpl2::false_)
```

AST · строки 294–294

```
294 Пустое тело функции.
```

<a id="sym-768792"></a>

## PXR_BOOST_NAMESPACE::python::objects::class_metadata::maybe_register_callback_class

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/class_metadata.hpp, строка 297 · function

```
void PXR_BOOST_NAMESPACE::python::objects::class_metadata::maybe_register_callback_class(T2 *,python::detail::mpl2::true_)
```

AST · строки 297–303

```
299 Вызывает objects::register_shared_ptr_from_python_and_casts( (wrapped*)0, python::type_list<T2>())
302 Вызывает objects::copy_class_object(python::type_id<T2>(), python::type_id<wrapped>())
```

<a id="sym-768793"></a>

## PXR_BOOST_NAMESPACE::python::objects::make_ref

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/class_wrapper.hpp, строка 35 · function

```
const std::reference_wrapper<T> PXR_BOOST_NAMESPACE::python::objects::make_ref(T & x)
```

Возвращает результат std::ref с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает std::ref(x)
```

<a id="sym-768794"></a>

## PXR_BOOST_NAMESPACE::python::objects::class_cref_wrapper::convert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/class_wrapper.hpp, строка 44 · function

```
PyObject * PXR_BOOST_NAMESPACE::python::objects::class_cref_wrapper::convert(Src const & x)
```

AST · строки 44–47

```
46 Возвращает MakeInstance::execute(make_ref(x))
```

<a id="sym-768795"></a>

## PXR_BOOST_NAMESPACE::python::objects::class_cref_wrapper::get_pytype

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/class_wrapper.hpp, строка 49 · function

```
PyTypeObject const * PXR_BOOST_NAMESPACE::python::objects::class_cref_wrapper::get_pytype()
```

AST · строки 49–49

```
49 Возвращает converter::registered_pytype_direct<Src>::get_pytype()
```

<a id="sym-768796"></a>

## PXR_BOOST_NAMESPACE::python::objects::class_value_wrapper::convert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/class_wrapper.hpp, строка 57 · function

```
PyObject * PXR_BOOST_NAMESPACE::python::objects::class_value_wrapper::convert(Src x)
```

Возвращает результат MakeInstance::execute с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает MakeInstance::execute(x)
```

<a id="sym-768797"></a>

## PXR_BOOST_NAMESPACE::python::objects::class_value_wrapper::get_pytype

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/class_wrapper.hpp, строка 62 · function

```
PyTypeObject const * PXR_BOOST_NAMESPACE::python::objects::class_value_wrapper::get_pytype()
```

Возвращает результат MakeInstance::get_pytype без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–62

```
62 Возвращает MakeInstance::get_pytype()
```

<a id="sym-768798"></a>

## PXR_BOOST_NAMESPACE::python::objects::enum_base::enum_base

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/enum_base.hpp, строка 27 · prototype

```
PXR_BOOST_NAMESPACE::python::objects::enum_base::enum_base(char const * name,converter::to_python_function_t,converter::convertible_function,converter::constructor_function,type_info,const char * doc=0)
```

Вхождение вызова · строки 27–34

```
27 В теле другой функции вызывается enum_base( char const* name , converter::to_python_function_t , converter::convertible_function , converter::constructor_function , type_info , const char *doc = 0 ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-768799"></a>

## PXR_BOOST_NAMESPACE::python::objects::enum_base::add_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/enum_base.hpp, строка 36 · prototype

```
void PXR_BOOST_NAMESPACE::python::objects::enum_base::add_value(char const * name,long value)
```

Реализация для этой записи пока не установлена.

<a id="sym-768800"></a>

## PXR_BOOST_NAMESPACE::python::objects::enum_base::export_values

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/enum_base.hpp, строка 37 · prototype

```
void PXR_BOOST_NAMESPACE::python::objects::enum_base::export_values()
```

Реализация для этой записи пока не установлена.

<a id="sym-768801"></a>

## PXR_BOOST_NAMESPACE::python::objects::enum_base::to_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/enum_base.hpp, строка 39 · prototype

```
PyObject * PXR_BOOST_NAMESPACE::python::objects::enum_base::to_python(PyTypeObject * type,long x)
```

Реализация для этой записи пока не установлена.

<a id="sym-768802"></a>

## PXR_BOOST_NAMESPACE::python::objects::find_instance_impl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/find_instance.hpp, строка 25 · prototype

```
PXR_BOOST_PYTHON_DECL void * PXR_BOOST_NAMESPACE::python::objects::find_instance_impl(PyObject *,type_info,bool null_shared_ptr_only=false)
```

Комментарий исходника

```
Given a type_id, find the instance data which corresponds to it, or
return 0 in case no such type is held.  If null_shared_ptr_only is
true and the type being sought is a shared_ptr, only find an
instance if it turns out to be NULL.  Needed for shared_ptr rvalue
from_python support.
```

<a id="sym-768803"></a>

## PXR_BOOST_NAMESPACE::python::objects::reference_to_value::reference_to_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/forward.hpp, строка 36 · function

```
PXR_BOOST_NAMESPACE::python::objects::reference_to_value::reference_to_value(reference x)
```

AST · строки 36–36

```
36 Инициализирует — : m_value(x)
36 Пустое тело функции.
```

<a id="sym-768804"></a>

## PXR_BOOST_NAMESPACE::python::objects::reference_to_value::get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/forward.hpp, строка 37 · function

```
reference PXR_BOOST_NAMESPACE::python::objects::reference_to_value::get() const
```

AST · строки 37–37

```
37 Возвращает m_value
```

<a id="sym-768805"></a>

## PXR_BOOST_NAMESPACE::python::objects::do_unforward

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/forward.hpp, строка 84 · function

```
reference_to_value<T>::reference PXR_BOOST_NAMESPACE::python::objects::do_unforward(reference_to_value<T> const & x,int)
```

Возвращает результат x.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает x.get()
```

<a id="sym-768806"></a>

## PXR_BOOST_NAMESPACE::python::objects::do_unforward

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/forward.hpp, строка 91 · function

```
std::reference_wrapper<T>::type & PXR_BOOST_NAMESPACE::python::objects::do_unforward(std::reference_wrapper<T> const & x,int)
```

Возвращает результат x.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает x.get()
```

<a id="sym-768807"></a>

## PXR_BOOST_NAMESPACE::python::objects::do_unforward

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/forward.hpp, строка 97 · function

```
T const & PXR_BOOST_NAMESPACE::python::objects::do_unforward(T const & x,...)
```

Границы Ctags · строки 97–100

```
99 Возвращает x
```

<a id="sym-768808"></a>

## PXR_BOOST_NAMESPACE::python::objects::function::function

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/function.hpp, строка 27 · prototype

```
PXR_BOOST_NAMESPACE::python::objects::function::function(py_function const &,python::detail::keyword const * names_and_defaults,unsigned num_keywords)
```

Реализация для этой записи пока не установлена.

<a id="sym-768809"></a>

## PXR_BOOST_NAMESPACE::python::objects::function::~function

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/function.hpp, строка 32 · prototype

```
PXR_BOOST_NAMESPACE::python::objects::function::~function()
```

Реализация для этой записи пока не установлена.

<a id="sym-768810"></a>

## PXR_BOOST_NAMESPACE::python::objects::function::call

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/function.hpp, строка 34 · prototype

```
PyObject * PXR_BOOST_NAMESPACE::python::objects::function::call(PyObject *,PyObject *) const
```

Реализация для этой записи пока не установлена.

<a id="sym-768811"></a>

## PXR_BOOST_NAMESPACE::python::objects::function::add_to_namespace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/function.hpp, строка 39 · prototype

```
void PXR_BOOST_NAMESPACE::python::objects::function::add_to_namespace(object const & name_space,char const * name,object const & attribute)
```

Комментарий исходника

```
Add an attribute to the name_space with the given name. If it is
a function object (this class), and an existing function is
already there, add it as an overload.
```

<a id="sym-768812"></a>

## PXR_BOOST_NAMESPACE::python::objects::function::add_to_namespace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/function.hpp, строка 42 · prototype

```
void PXR_BOOST_NAMESPACE::python::objects::function::add_to_namespace(object const & name_space,char const * name,object const & attribute,char const * doc)
```

Реализация для этой записи пока не установлена.

<a id="sym-768813"></a>

## PXR_BOOST_NAMESPACE::python::objects::function::doc

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/function.hpp, строка 45 · prototype

```
object const & PXR_BOOST_NAMESPACE::python::objects::function::doc() const
```

[Разбор связанной реализации](symbols-0769.md#sym-768821)

<a id="sym-768814"></a>

## PXR_BOOST_NAMESPACE::python::objects::function::doc

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/function.hpp, строка 46 · prototype

```
void PXR_BOOST_NAMESPACE::python::objects::function::doc(object const & x)
```

[Разбор связанной реализации](symbols-0769.md#sym-768822)

<a id="sym-768815"></a>

## PXR_BOOST_NAMESPACE::python::objects::function::name

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/function.hpp, строка 48 · prototype

```
object const & PXR_BOOST_NAMESPACE::python::objects::function::name() const
```

[Разбор связанной реализации](symbols-0769.md#sym-768823)

<a id="sym-768816"></a>

## PXR_BOOST_NAMESPACE::python::objects::function::get_namespace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/function.hpp, строка 50 · function

```
object const & PXR_BOOST_NAMESPACE::python::objects::function::get_namespace() const
```

Границы Ctags · строки 50–50

```
50 Возвращает m_namespace
```

<a id="sym-768817"></a>

## PXR_BOOST_NAMESPACE::python::objects::function::signature

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/function.hpp, строка 53 · prototype

```
object PXR_BOOST_NAMESPACE::python::objects::function::signature(bool show_return_type=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-768818"></a>

## PXR_BOOST_NAMESPACE::python::objects::function::signatures

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/function.hpp, строка 54 · prototype

```
object PXR_BOOST_NAMESPACE::python::objects::function::signatures(bool show_return_type=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-768819"></a>

## PXR_BOOST_NAMESPACE::python::objects::function::argument_error

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/function.hpp, строка 55 · prototype

```
void PXR_BOOST_NAMESPACE::python::objects::function::argument_error(PyObject * args,PyObject * keywords) const
```

Реализация для этой записи пока не установлена.

<a id="sym-768820"></a>

## PXR_BOOST_NAMESPACE::python::objects::function::add_overload

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/function.hpp, строка 56 · prototype

```
void PXR_BOOST_NAMESPACE::python::objects::function::add_overload(handle<function> const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-768821"></a>

## PXR_BOOST_NAMESPACE::python::objects::function::doc

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/function.hpp, строка 72 · function

```
object const & PXR_BOOST_NAMESPACE::python::objects::function::doc() const
```

Границы Ctags · строки 72–75

```
74 Возвращает this->m_doc
```

<a id="sym-768822"></a>

## PXR_BOOST_NAMESPACE::python::objects::function::doc

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/function.hpp, строка 77 · function

```
void PXR_BOOST_NAMESPACE::python::objects::function::doc(object const & x)
```

Выполняет присваивание this->m_doc из x. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 77–80

```
79 Записывает в this->m_doc значение x
```

<a id="sym-768823"></a>

## PXR_BOOST_NAMESPACE::python::objects::function::name

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/function.hpp, строка 82 · function

```
object const & PXR_BOOST_NAMESPACE::python::objects::function::name() const
```

Границы Ctags · строки 82–85

```
84 Возвращает this->m_name
```

<a id="sym-768824"></a>

## PXR_BOOST_NAMESPACE::python::objects::function_doc_signature_generator::py_type_str

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/function_doc_signature.hpp, строка 29 · prototype

```
const char * PXR_BOOST_NAMESPACE::python::objects::function_doc_signature_generator::py_type_str(const python::detail::signature_element & s)
```

Реализация для этой записи пока не установлена.

<a id="sym-768825"></a>

## PXR_BOOST_NAMESPACE::python::objects::function_doc_signature_generator::arity_cmp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/function_doc_signature.hpp, строка 30 · prototype

```
bool PXR_BOOST_NAMESPACE::python::objects::function_doc_signature_generator::arity_cmp(function const * f1,function const * f2)
```

Реализация для этой записи пока не установлена.

<a id="sym-768826"></a>

## PXR_BOOST_NAMESPACE::python::objects::function_doc_signature_generator::are_seq_overloads

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/function_doc_signature.hpp, строка 31 · prototype

```
bool PXR_BOOST_NAMESPACE::python::objects::function_doc_signature_generator::are_seq_overloads(function const * f1,function const * f2,bool check_docs)
```

Реализация для этой записи пока не установлена.

<a id="sym-768827"></a>

## PXR_BOOST_NAMESPACE::python::objects::function_doc_signature_generator::flatten

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/function_doc_signature.hpp, строка 32 · prototype

```
std::vector<function const * > PXR_BOOST_NAMESPACE::python::objects::function_doc_signature_generator::flatten(function const * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-768828"></a>

## PXR_BOOST_NAMESPACE::python::objects::function_doc_signature_generator::split_seq_overloads

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/function_doc_signature.hpp, строка 33 · prototype

```
std::vector<function const * > PXR_BOOST_NAMESPACE::python::objects::function_doc_signature_generator::split_seq_overloads(const std::vector<function const * > & funcs,bool split_on_doc_change)
```

Реализация для этой записи пока не установлена.

<a id="sym-768829"></a>

## PXR_BOOST_NAMESPACE::python::objects::function_doc_signature_generator::raw_function_pretty_signature

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/function_doc_signature.hpp, строка 34 · prototype

```
str PXR_BOOST_NAMESPACE::python::objects::function_doc_signature_generator::raw_function_pretty_signature(function const * f,size_t n_overloads,bool cpp_types=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-768830"></a>

## PXR_BOOST_NAMESPACE::python::objects::function_doc_signature_generator::parameter_string

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/function_doc_signature.hpp, строка 35 · prototype

```
str PXR_BOOST_NAMESPACE::python::objects::function_doc_signature_generator::parameter_string(py_function const & f,size_t n,object arg_names,bool cpp_types)
```

Реализация для этой записи пока не установлена.

<a id="sym-768831"></a>

## PXR_BOOST_NAMESPACE::python::objects::function_doc_signature_generator::pretty_signature

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/function_doc_signature.hpp, строка 36 · prototype

```
str PXR_BOOST_NAMESPACE::python::objects::function_doc_signature_generator::pretty_signature(function const * f,size_t n_overloads,bool cpp_types=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-768832"></a>

## PXR_BOOST_NAMESPACE::python::objects::function_doc_signature_generator::function_doc_signatures

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/function_doc_signature.hpp, строка 39 · prototype

```
list PXR_BOOST_NAMESPACE::python::objects::function_doc_signature_generator::function_doc_signatures(function const * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-768833"></a>

## PXR_BOOST_NAMESPACE::python::objects::function_handle_impl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/function_handle.hpp, строка 24 · prototype

```
PXR_BOOST_PYTHON_DECL handle<> PXR_BOOST_NAMESPACE::python::objects::function_handle_impl(py_function const & f)
```

Реализация для этой записи пока не установлена.

<a id="sym-768834"></a>

## PXR_BOOST_NAMESPACE::python::objects::function_handle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/function_handle.hpp, строка 30 · function

```
handle<> PXR_BOOST_NAMESPACE::python::objects::function_handle(F const & f,Signature)
```

AST · строки 30–41

```
32 Операция — enum { n_arguments = python::detail::mpl2::size<Signature>::value - 1 }
34 Возвращает objects::function_handle_impl( python::detail::caller< F,default_call_policies,Signature >( f, default_call_policies() ) )
```

<a id="sym-768835"></a>

## PXR_BOOST_NAMESPACE::python::objects::make_function_handle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/function_handle.hpp, строка 46 · function

```
handle<> PXR_BOOST_NAMESPACE::python::objects::make_function_handle(F f)
```

AST · строки 46–49

```
48 Возвращает objects::function_handle(f, python::detail::get_signature(f))
```

<a id="sym-768836"></a>

## PXR_BOOST_NAMESPACE::python::objects::function_object

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/function_object.hpp, строка 25 · prototype

```
PXR_BOOST_PYTHON_DECL api::object PXR_BOOST_NAMESPACE::python::objects::function_object(py_function const & f,python::detail::keyword_range const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-768837"></a>

## PXR_BOOST_NAMESPACE::python::objects::function_object

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/function_object.hpp, строка 29 · prototype

```
PXR_BOOST_PYTHON_DECL api::object PXR_BOOST_NAMESPACE::python::objects::function_object(py_function const & f,python::detail::keyword_range const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-768838"></a>

## PXR_BOOST_NAMESPACE::python::objects::function_object

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/function_object.hpp, строка 33 · prototype

```
PXR_BOOST_PYTHON_DECL api::object PXR_BOOST_NAMESPACE::python::objects::function_object(py_function const & f)
```

Реализация для этой записи пока не установлена.

<a id="sym-768839"></a>

## PXR_BOOST_NAMESPACE::python::objects::add_to_namespace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/function_object.hpp, строка 39 · prototype

```
PXR_BOOST_PYTHON_DECL void PXR_BOOST_NAMESPACE::python::objects::add_to_namespace(object const & name_space,char const * name,object const & attribute)
```

Комментарий исходника

```
Add an attribute to the name_space with the given name. If it is
a Boost.Python function object
(boost/python/object/function.hpp), and an existing function is
already there, add it as an overload.
```

<a id="sym-768840"></a>

## PXR_BOOST_NAMESPACE::python::objects::add_to_namespace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/function_object.hpp, строка 42 · prototype

```
PXR_BOOST_PYTHON_DECL void PXR_BOOST_NAMESPACE::python::objects::add_to_namespace(object const & name_space,char const * name,object const & attribute,char const * doc)
```

Реализация для этой записи пока не установлена.

<a id="sym-768841"></a>

## PXR_BOOST_NAMESPACE::python::objects::register_dynamic_id_aux

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/inheritance.hpp, строка 29 · prototype

```
PXR_BOOST_PYTHON_DECL void PXR_BOOST_NAMESPACE::python::objects::register_dynamic_id_aux(class_id static_id,dynamic_id_function get_dynamic_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-768842"></a>

## PXR_BOOST_NAMESPACE::python::objects::add_cast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/inheritance.hpp, строка 32 · prototype

```
PXR_BOOST_PYTHON_DECL void PXR_BOOST_NAMESPACE::python::objects::add_cast(class_id src_t,class_id dst_t,void * (* cast)(void *),bool is_downcast)
```

Реализация для этой записи пока не установлена.

<a id="sym-768843"></a>

## PXR_BOOST_NAMESPACE::python::objects::polymorphic_id_generator::execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/inheritance.hpp, строка 45 · function

```
dynamic_id_t PXR_BOOST_NAMESPACE::python::objects::polymorphic_id_generator::execute(void * p_)
```

AST · строки 45–49

```
47 Объявляет — T* p = static_cast<T*>(p_);
48 Возвращает std::make_pair(dynamic_cast<void*>(p), class_id(typeid(*p)))
```

<a id="sym-768844"></a>

## PXR_BOOST_NAMESPACE::python::objects::non_polymorphic_id_generator::execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/inheritance.hpp, строка 56 · function

```
dynamic_id_t PXR_BOOST_NAMESPACE::python::objects::non_polymorphic_id_generator::execute(void * p_)
```

AST · строки 56–59

```
58 Возвращает std::make_pair(p_, python::type_id<T>())
```

<a id="sym-768845"></a>

## PXR_BOOST_NAMESPACE::python::objects::register_dynamic_id

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/inheritance.hpp, строка 75 · function

```
void PXR_BOOST_NAMESPACE::python::objects::register_dynamic_id(T * =0)
```

Границы Ctags · строки 75–80

```
77 Операция — typedef typename dynamic_id_generator<T>::type generator;
78 Вызывает register_dynamic_id_aux( python::type_id<T>(), &generator::execute)
```

<a id="sym-768846"></a>

## PXR_BOOST_NAMESPACE::python::objects::dynamic_cast_generator::execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/inheritance.hpp, строка 91 · function

```
void * PXR_BOOST_NAMESPACE::python::objects::dynamic_cast_generator::execute(void * source)
```

AST · строки 91–95

```
93 Возвращает dynamic_cast<Target*>( static_cast<Source*>(source))
```

<a id="sym-768847"></a>

## PXR_BOOST_NAMESPACE::python::objects::implicit_cast_generator::execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/inheritance.hpp, строка 102 · function

```
void * PXR_BOOST_NAMESPACE::python::objects::implicit_cast_generator::execute(void * source)
```

AST · строки 102–106

```
104 Объявляет — Target* result = static_cast<Source*>(source);
105 Возвращает result
```

<a id="sym-768848"></a>

## PXR_BOOST_NAMESPACE::python::objects::find_static_type

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/inheritance_query.hpp, строка 20 · prototype

```
PXR_BOOST_PYTHON_DECL void * PXR_BOOST_NAMESPACE::python::objects::find_static_type(void * p,type_info src,type_info dst)
```

Реализация для этой записи пока не установлена.

<a id="sym-768849"></a>

## PXR_BOOST_NAMESPACE::python::objects::find_dynamic_type

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/inheritance_query.hpp, строка 21 · prototype

```
PXR_BOOST_PYTHON_DECL void * PXR_BOOST_NAMESPACE::python::objects::find_dynamic_type(void * p,type_info src,type_info dst)
```

Реализация для этой записи пока не установлена.

<a id="sym-768850"></a>

## PXR_BOOST_NAMESPACE::python::objects::iterator_range::iterator_range

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/iterator.hpp, строка 52 · prototype

```
PXR_BOOST_NAMESPACE::python::objects::iterator_range::iterator_range(object sequence,Iterator start,Iterator finish)
```

[Разбор связанной реализации](symbols-0769.md#sym-768858)

<a id="sym-768851"></a>

## PXR_BOOST_NAMESPACE::python::objects::iterator_range::next::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/iterator.hpp, строка 67 · function

```
result_type PXR_BOOST_NAMESPACE::python::objects::iterator_range::next::operator ()(iterator_range<NextPolicies,Iterator> & self)
```

AST · строки 67–72

```
69 Если (self.m_start == self.m_finish)
70   Вызывает stop_iteration_error()
71 Возвращает *self.m_start++
```

<a id="sym-768852"></a>

## PXR_BOOST_NAMESPACE::python::objects::detail::demand_iterator_class

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/iterator.hpp, строка 88 · function

```
object PXR_BOOST_NAMESPACE::python::objects::detail::demand_iterator_class(char const * name,Iterator * =0,NextPolicies const & policies=NextPolicies ())
```

AST с фрагментами · строки 88–115

```
90 Операция — typedef iterator_range<NextPolicies,Iterator> range_;
93 Объявляет — handle<> class_obj( objects::registered_class_object(python::type_id<range_>()));
96 Если (class_obj.get() != 0)
97   Возвращает object(class_obj)
99 Операция — typedef typename range_::next_fn next_fn;
100 Операция — typedef typename next_fn::result_type result_type;
102 Возвращает class_<range_>(name, no_init) .def("__iter__", identity_function()) .def( #if PY_VERSION_HEX >= 0x03000000 "__next__" #else "next" #endif , make_function( next_fn() , policies , type_list<result_type,range_&>() ))
```

<a id="sym-768853"></a>

## PXR_BOOST_NAMESPACE::python::objects::detail::py_iter_::py_iter_

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/iterator.hpp, строка 127 · function

```
PXR_BOOST_NAMESPACE::python::objects::detail::py_iter_::py_iter_(Accessor1 const & get_start,Accessor2 const & get_finish)
```

AST · строки 127–130

```
128 Инициализирует — : m_get_start(get_start) , m_get_finish(get_finish)
130 Пустое тело функции.
```

<a id="sym-768854"></a>

## PXR_BOOST_NAMESPACE::python::objects::detail::py_iter_::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/iterator.hpp, строка 137 · function

```
iterator_range<NextPolicies,Iterator> PXR_BOOST_NAMESPACE::python::objects::detail::py_iter_::operator ()(back_reference<Target &> x) const
```

AST · строки 137–147

```
140 Вызывает detail::demand_iterator_class("iterator", (Iterator*)0, NextPolicies())
142 Возвращает iterator_range<NextPolicies,Iterator>( x.source() , m_get_start(x.get()) , m_get_finish(x.get()) )
```

<a id="sym-768855"></a>

## PXR_BOOST_NAMESPACE::python::objects::detail::make_iterator_function

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/iterator.hpp, строка 154 · function

```
object PXR_BOOST_NAMESPACE::python::objects::detail::make_iterator_function(Accessor1 const & get_start,Accessor2 const & get_finish,NextPolicies const &,Iterator const & (*)(),type<Target> *,int)
```

AST · строки 154–168

```
163 Возвращает make_function( py_iter_<Target,Iterator,Accessor1,Accessor2,NextPolicies>(get_start, get_finish) , default_call_policies() , type_list<iterator_range<NextPolicies,Iterator>, back_reference<Target&> >() )
```

<a id="sym-768856"></a>

## PXR_BOOST_NAMESPACE::python::objects::detail::make_iterator_function

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/iterator.hpp, строка 171 · function

```
object PXR_BOOST_NAMESPACE::python::objects::detail::make_iterator_function(Accessor1 const & get_start,Accessor2 const & get_finish,NextPolicies const & next_policies,Iterator & (*)(),type<Target> *,...)
```

AST · строки 171–187

```
179 Возвращает make_iterator_function( get_start , get_finish , next_policies , (Iterator const&(*)())0 , (type<Target>*)0 , 0 )
```

<a id="sym-768857"></a>

## PXR_BOOST_NAMESPACE::python::objects::make_iterator_function

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/iterator.hpp, строка 198 · function

```
object PXR_BOOST_NAMESPACE::python::objects::make_iterator_function(Accessor1 const & get_start,Accessor2 const & get_finish,NextPolicies const & next_policies,type<Target> * =0)
```

AST · строки 198–217

```
205 Операция — typedef std::invoke_result_t<Accessor1, Target&> iterator;
206 Операция — typedef typename PXR_BOOST_NAMESPACE::python::detail::add_const<iterator>::type iterator_const;
207 Операция — typedef typename PXR_BOOST_NAMESPACE::python::detail::add_lvalue_reference<iterator_const>::type iterator_cref;
209 Возвращает detail::make_iterator_function( get_start , get_finish , next_policies , (iterator_cref(*)())0 , (type<Target>*)0 , 0 )
```

<a id="sym-768858"></a>

## PXR_BOOST_NAMESPACE::python::objects::iterator_range::iterator_range

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/iterator.hpp, строка 223 · function

```
PXR_BOOST_NAMESPACE::python::objects::iterator_range::iterator_range(object sequence,Iterator start,Iterator finish)
```

AST · строки 223–227

```
225 Инициализирует — : m_sequence(sequence), m_start(start), m_finish(finish)
226 Пустое тело функции.
```

<a id="sym-768859"></a>

## PXR_BOOST_NAMESPACE::python::objects::identity_function

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/iterator_core.hpp, строка 20 · prototype

```
PXR_BOOST_PYTHON_DECL object const & PXR_BOOST_NAMESPACE::python::objects::identity_function()
```

Реализация для этой записи пока не установлена.

<a id="sym-768860"></a>

## PXR_BOOST_NAMESPACE::python::objects::stop_iteration_error

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/iterator_core.hpp, строка 21 · prototype

```
PXR_BOOST_PYTHON_DECL void PXR_BOOST_NAMESPACE::python::objects::stop_iteration_error()
```

Реализация для этой записи пока не установлена.

<a id="sym-768861"></a>

## PXR_BOOST_NAMESPACE::python::objects::make_nurse_and_patient

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/life_support.hpp, строка 20 · prototype

```
PXR_BOOST_PYTHON_DECL PyObject * PXR_BOOST_NAMESPACE::python::objects::make_nurse_and_patient(PyObject * nurse,PyObject * patient)
```

Реализация для этой записи пока не установлена.

<a id="sym-768862"></a>

## PXR_BOOST_NAMESPACE::python::objects::make_holder_impl::apply::execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/make_holder.hpp, строка 43 · function

```
void PXR_BOOST_NAMESPACE::python::objects::make_holder_impl::apply::execute(PXR_BOOST_NAMESPACE::python::detail::python_class<typename Holder::value_type> * p,typename python::detail::mpl2::at_c<ArgList,N>::type...a)
```

Границы Ctags с фрагментами · строки 43–63

```
51 Операция — typedef instance<Holder> instance_t;
53 Объявляет — void* memory = Holder::allocate(p, offsetof(instance_t, storage), sizeof(Holder), PXR_BOOST_NAMESPACE::python::detail::alignment_of<Holder>::value);
55 Защищённый блок — try
56   Вызывает (new (memory) Holder( p, typename forward<decltype(a)>::type(a)...))->install(p)
59   Обработчик исключения — catch(...)
60     Вызывает Holder::deallocate(p, memory)
61     Выбрасывает исключение — throw;
```

<a id="sym-768863"></a>

## PXR_BOOST_NAMESPACE::python::objects::make_instance_impl::execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/make_instance.hpp, строка 33 · function

```
PyObject * PXR_BOOST_NAMESPACE::python::objects::make_instance_impl::execute(Arg & x)
```

AST · строки 33–67

```
35 Операция — static_assert((python::detail::mpl2::or_<PXR_BOOST_NAMESPACE::python::detail::is_class<T>, PXR_BOOST_NAMESPACE::python::detail::is_union<T> >::value));
38 Объявляет — PyTypeObject* type = Derived::get_class_object(x);
40 Если (type == 0)
41   Возвращает python::detail::none()
43 Объявляет — PyObject* raw_result = type->tp_alloc( type, objects::additional_instance_size<Holder>::value);
46 Если (raw_result != 0)
48   Объявляет — python::detail::decref_guard protect(raw_result);
50   Объявляет — instance_t* instance = (instance_t*)raw_result;
54   Объявляет — Holder *holder =Derived::construct(instance->storage.bytes, (PyObject*)instance, x);
55   Вызывает holder->install(raw_result)
59   Объявляет — const size_t offset = reinterpret_cast<size_t>(holder) - reinterpret_cast<size_t>(instance->storage.bytes) + offsetof(instance_t, storage);
61   Вызывает Py_SET_SIZE(instance, offset)
64   Вызывает protect.cancel()
66 Возвращает raw_result
```

<a id="sym-768864"></a>

## PXR_BOOST_NAMESPACE::python::objects::make_instance::get_class_object

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/make_instance.hpp, строка 76 · function

```
PyTypeObject * PXR_BOOST_NAMESPACE::python::objects::make_instance::get_class_object(U &)
```

AST · строки 76–79

```
78 Возвращает converter::registered<T>::converters.get_class_object()
```

<a id="sym-768865"></a>

## PXR_BOOST_NAMESPACE::python::objects::make_instance::construct

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/make_instance.hpp, строка 81 · function

```
Holder * PXR_BOOST_NAMESPACE::python::objects::make_instance::construct(void * storage,PyObject * instance,std::reference_wrapper<T const> x)
```

AST · строки 81–87

```
83 Объявляет — size_t allocated = objects::additional_instance_size<Holder>::value;
84 Объявляет — void* aligned_storage = std::align(PXR_BOOST_NAMESPACE::python::detail::alignment_of<Holder>::value, sizeof(Holder), storage, allocated);
86 Возвращает new (aligned_storage) Holder(instance, x)
```

<a id="sym-768866"></a>

## PXR_BOOST_NAMESPACE::python::objects::make_ptr_instance::construct

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/make_ptr_instance.hpp, строка 29 · function

```
Holder * PXR_BOOST_NAMESPACE::python::objects::make_ptr_instance::construct(void * storage,PyObject *,Arg & x)
```

AST · строки 29–32

```
31 Возвращает new (storage) Holder(std::move(x))
```

<a id="sym-768867"></a>

## PXR_BOOST_NAMESPACE::python::objects::make_ptr_instance::get_class_object

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/make_ptr_instance.hpp, строка 35 · function

```
PyTypeObject * PXR_BOOST_NAMESPACE::python::objects::make_ptr_instance::get_class_object(Ptr const & x)
```

AST · строки 35–39

```
37 Объявляет — using python::detail::get_pointer;
38 Возвращает get_class_object_impl(get_pointer(x))
```

<a id="sym-768868"></a>

## PXR_BOOST_NAMESPACE::python::objects::make_ptr_instance::get_pytype

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/make_ptr_instance.hpp, строка 41 · function

```
PyTypeObject const * PXR_BOOST_NAMESPACE::python::objects::make_ptr_instance::get_pytype()
```

AST · строки 41–44

```
43 Возвращает converter::registered<T>::converters.get_class_object()
```

<a id="sym-768869"></a>

## PXR_BOOST_NAMESPACE::python::objects::make_ptr_instance::get_class_object_impl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/make_ptr_instance.hpp, строка 48 · function

```
PyTypeObject * PXR_BOOST_NAMESPACE::python::objects::make_ptr_instance::get_class_object_impl(U const volatile * p)
```

AST с фрагментами · строки 48–59

```
50 Если (p == 0)
51   Возвращает 0
53 Объявляет — PyTypeObject* derived = get_derived_class_object( typename PXR_BOOST_NAMESPACE::python::detail::is_polymorphic<U>::type(), p);
56 Если (derived)
57   Возвращает derived
58 Возвращает converter::registered<T>::converters.get_class_object()
```

<a id="sym-768870"></a>

## PXR_BOOST_NAMESPACE::python::objects::make_ptr_instance::get_derived_class_object

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/make_ptr_instance.hpp, строка 62 · function

```
PyTypeObject * PXR_BOOST_NAMESPACE::python::objects::make_ptr_instance::get_derived_class_object(PXR_BOOST_NAMESPACE::python::detail::true_,U const volatile * x)
```

AST · строки 62–68

```
64 Объявляет — converter::registration const* r = converter::registry::query( type_info(typeid(*x)) );
67 Возвращает r ? r->m_class_object : 0
```

<a id="sym-768871"></a>

## PXR_BOOST_NAMESPACE::python::objects::make_ptr_instance::get_derived_class_object

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/make_ptr_instance.hpp, строка 71 · function

```
PyTypeObject * PXR_BOOST_NAMESPACE::python::objects::make_ptr_instance::get_derived_class_object(PXR_BOOST_NAMESPACE::python::detail::false_,U *)
```

AST · строки 71–74

```
73 Возвращает 0
```

<a id="sym-768872"></a>

## PXR_BOOST_NAMESPACE::python::make_instance_reduce_function

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/pickle_support.hpp, строка 27 · prototype

```
PXR_BOOST_PYTHON_DECL object const & PXR_BOOST_NAMESPACE::python::make_instance_reduce_function()
```

Реализация для этой записи пока не установлена.

<a id="sym-768873"></a>

## PXR_BOOST_NAMESPACE::python::error_messages::must_be_derived_from_pickle_suite

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/pickle_support.hpp, строка 36 · function

```
void PXR_BOOST_NAMESPACE::python::error_messages::must_be_derived_from_pickle_suite(pickle_suite const &)
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-768874"></a>

## PXR_BOOST_NAMESPACE::python::pickle_suite::getinitargs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/pickle_support.hpp, строка 47 · function

```
inaccessible * PXR_BOOST_NAMESPACE::python::pickle_suite::getinitargs()
```

AST · строки 47–47

```
47 Возвращает 0
```

<a id="sym-768875"></a>

## PXR_BOOST_NAMESPACE::python::pickle_suite::getstate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/pickle_support.hpp, строка 48 · function

```
inaccessible * PXR_BOOST_NAMESPACE::python::pickle_suite::getstate()
```

AST · строки 48–48

```
48 Возвращает 0
```

<a id="sym-768876"></a>

## PXR_BOOST_NAMESPACE::python::pickle_suite::setstate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/pickle_support.hpp, строка 49 · function

```
inaccessible * PXR_BOOST_NAMESPACE::python::pickle_suite::setstate()
```

AST · строки 49–49

```
49 Возвращает 0
```

<a id="sym-768877"></a>

## PXR_BOOST_NAMESPACE::python::pickle_suite::getstate_manages_dict

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/pickle_support.hpp, строка 50 · function

```
bool PXR_BOOST_NAMESPACE::python::pickle_suite::getstate_manages_dict()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 50–50

```
50 Возвращает false
```

<a id="sym-768878"></a>

## PXR_BOOST_NAMESPACE::python::detail::pickle_suite_registration::register_

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/pickle_support.hpp, строка 62 · function

```
void PXR_BOOST_NAMESPACE::python::detail::pickle_suite_registration::register_(Class_ & cl,tuple (* getinitargs_fn)(Tgetinitargs),inaccessible * (*)(),inaccessible * (*)(),bool)
```

AST · строки 62–71

```
69 Вызывает cl.enable_pickling_(false)
70 Вызывает cl.def("__getinitargs__", getinitargs_fn)
```

<a id="sym-768879"></a>

## PXR_BOOST_NAMESPACE::python::detail::pickle_suite_registration::register_

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/pickle_support.hpp, строка 78 · function

```
void PXR_BOOST_NAMESPACE::python::detail::pickle_suite_registration::register_(Class_ & cl,inaccessible * (*)(),Rgetstate (* getstate_fn)(Tgetstate),void (* setstate_fn)(Tsetstate,Ttuple),bool getstate_manages_dict)
```

AST · строки 78–88

```
85 Вызывает cl.enable_pickling_(getstate_manages_dict)
86 Вызывает cl.def("__getstate__", getstate_fn)
87 Вызывает cl.def("__setstate__", setstate_fn)
```

<a id="sym-768880"></a>

## PXR_BOOST_NAMESPACE::python::detail::pickle_suite_registration::register_

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/pickle_support.hpp, строка 96 · function

```
void PXR_BOOST_NAMESPACE::python::detail::pickle_suite_registration::register_(Class_ & cl,tuple (* getinitargs_fn)(Tgetinitargs),Rgetstate (* getstate_fn)(Tgetstate),void (* setstate_fn)(Tsetstate,Ttuple),bool getstate_manages_dict)
```

AST · строки 96–107

```
103 Вызывает cl.enable_pickling_(getstate_manages_dict)
104 Вызывает cl.def("__getinitargs__", getinitargs_fn)
105 Вызывает cl.def("__getstate__", getstate_fn)
106 Вызывает cl.def("__setstate__", setstate_fn)
```

<a id="sym-768881"></a>

## PXR_BOOST_NAMESPACE::python::detail::pickle_suite_registration::register_

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/pickle_support.hpp, строка 112 · function

```
void PXR_BOOST_NAMESPACE::python::detail::pickle_suite_registration::register_(Class_ &,...)
```

AST с фрагментами · строки 112–119

```
116 Объявляет — [[maybe_unused]] typedef typename error_messages::missing_pickle_suite_function_or_incorrect_signature< Class_>::error_type error_type;
```

<a id="sym-768882"></a>

## PXR_BOOST_NAMESPACE::python::objects::pointer_holder::pointer_holder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/pointer_holder.hpp, строка 46 · prototype

```
PXR_BOOST_NAMESPACE::python::objects::pointer_holder::pointer_holder(Pointer)
```

[Разбор связанной реализации](symbols-0769.md#sym-768890)

<a id="sym-768883"></a>

## PXR_BOOST_NAMESPACE::python::objects::pointer_holder::pointer_holder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/pointer_holder.hpp, строка 51 · function

```
PXR_BOOST_NAMESPACE::python::objects::pointer_holder::pointer_holder(PyObject * self,A...a)
```

AST · строки 51–56

```
52 Инициализирует — : m_p(new Value(objects::do_unforward(a,0)...))
54 Объявляет — using python::detail::get_pointer;
55 Вызывает python::detail::initialize_wrapper(self, get_pointer(this->m_p))
```

<a id="sym-768884"></a>

## PXR_BOOST_NAMESPACE::python::objects::pointer_holder::holds

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/pointer_holder.hpp, строка 61 · prototype

```
void * PXR_BOOST_NAMESPACE::python::objects::pointer_holder::holds(type_info,bool null_ptr_only)
```

[Разбор связанной реализации](symbols-0769.md#sym-768892)

<a id="sym-768885"></a>

## PXR_BOOST_NAMESPACE::python::objects::pointer_holder::holds_wrapped

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/pointer_holder.hpp, строка 64 · function

```
void * PXR_BOOST_NAMESPACE::python::objects::pointer_holder::holds_wrapped(type_info dst_t,wrapper<T> *,T * p)
```

AST · строки 64–67

```
66 Возвращает python::type_id<T>() == dst_t ? p : 0
```

<a id="sym-768886"></a>

## PXR_BOOST_NAMESPACE::python::objects::pointer_holder::holds_wrapped

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/pointer_holder.hpp, строка 69 · function

```
void * PXR_BOOST_NAMESPACE::python::objects::pointer_holder::holds_wrapped(type_info,...)
```

AST · строки 69–72

```
71 Возвращает 0
```

<a id="sym-768887"></a>

## PXR_BOOST_NAMESPACE::python::objects::pointer_holder_back_reference::pointer_holder_back_reference

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/pointer_holder.hpp, строка 88 · prototype

```
PXR_BOOST_NAMESPACE::python::objects::pointer_holder_back_reference::pointer_holder_back_reference(Pointer)
```

[Разбор связанной реализации](symbols-0769.md#sym-768891)

Комментарий исходника

```
Not sure about this one -- can it work? The source object
undoubtedly does not carry the correct back reference pointer.
```

<a id="sym-768888"></a>

## PXR_BOOST_NAMESPACE::python::objects::pointer_holder_back_reference::pointer_holder_back_reference

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/pointer_holder.hpp, строка 92 · function

```
PXR_BOOST_NAMESPACE::python::objects::pointer_holder_back_reference::pointer_holder_back_reference(PyObject * p,A...a)
```

AST · строки 92–95

```
94 Инициализирует — : m_p(new held_type(p, objects::do_unforward(a, 0)...))
95 Пустое тело функции.
```

<a id="sym-768889"></a>

## PXR_BOOST_NAMESPACE::python::objects::pointer_holder_back_reference::holds

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/pointer_holder.hpp, строка 98 · prototype

```
void * PXR_BOOST_NAMESPACE::python::objects::pointer_holder_back_reference::holds(type_info,bool null_ptr_only)
```

[Разбор связанной реализации](symbols-0769.md#sym-768893)

<a id="sym-768890"></a>

## PXR_BOOST_NAMESPACE::python::objects::pointer_holder::pointer_holder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/pointer_holder.hpp, строка 105 · function

```
PXR_BOOST_NAMESPACE::python::objects::pointer_holder::pointer_holder(Pointer p)
```

AST · строки 105–108

```
106 Инициализирует — : m_p(std::move(p))
107 Пустое тело функции.
```

<a id="sym-768891"></a>

## PXR_BOOST_NAMESPACE::python::objects::pointer_holder_back_reference::pointer_holder_back_reference

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/pointer_holder.hpp, строка 111 · function

```
PXR_BOOST_NAMESPACE::python::objects::pointer_holder_back_reference::pointer_holder_back_reference(Pointer p)
```

AST · строки 111–114

```
112 Инициализирует — : m_p(std::move(p))
113 Пустое тело функции.
```

<a id="sym-768892"></a>

## PXR_BOOST_NAMESPACE::python::objects::pointer_holder::holds

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/pointer_holder.hpp, строка 117 · function

```
void * PXR_BOOST_NAMESPACE::python::objects::pointer_holder::holds(type_info dst_t,bool null_ptr_only)
```

AST · строки 117–140

```
119 Операция — typedef typename PXR_BOOST_NAMESPACE::python::detail::remove_const< Value >::type non_const_value;
120 Объявляет — using python::detail::get_pointer;
122 Если (dst_t == python::type_id<Pointer>() && !(null_ptr_only && get_pointer(this->m_p)) )
125   Возвращает &this->m_p
127 Объявляет — Value* p0 = get_pointer(this->m_p) ;
130 Объявляет — non_const_value* p = const_cast<non_const_value*>( p0 );
132 Если (p == 0)
133   Возвращает 0
135 Если (void* wrapped = holds_wrapped(dst_t, p, p))
136   Возвращает wrapped
138 Объявляет — type_info src_t = python::type_id<non_const_value>();
139 Возвращает src_t == dst_t ? p : find_dynamic_type(p, src_t, dst_t)
```

<a id="sym-768893"></a>

## PXR_BOOST_NAMESPACE::python::objects::pointer_holder_back_reference::holds

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/pointer_holder.hpp, строка 143 · function

```
void * PXR_BOOST_NAMESPACE::python::objects::pointer_holder_back_reference::holds(type_info dst_t,bool null_ptr_only)
```

AST · строки 143–162

```
145 Объявляет — using python::detail::get_pointer;
147 Если (dst_t == python::type_id<Pointer>() && !(null_ptr_only && get_pointer(this->m_p)) )
150   Возвращает &this->m_p
152 Если (!get_pointer(this->m_p))
153   Возвращает 0
155 Объявляет — Value* p = get_pointer(m_p);
157 Если (dst_t == python::type_id<held_type>())
158   Возвращает p
160 Объявляет — type_info src_t = python::type_id<Value>();
161 Возвращает src_t == dst_t ? p : find_dynamic_type(p, src_t, dst_t)
```

<a id="sym-768894"></a>

## PXR_BOOST_NAMESPACE::python::objects::py_function_impl_base::~py_function_impl_base

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/py_function.hpp, строка 29 · prototype

```
PXR_BOOST_NAMESPACE::python::objects::py_function_impl_base::~py_function_impl_base()
```

Реализация для этой записи пока не установлена.

<a id="sym-768895"></a>

## PXR_BOOST_NAMESPACE::python::objects::py_function_impl_base::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/py_function.hpp, строка 30 · prototype

```
PyObject * PXR_BOOST_NAMESPACE::python::objects::py_function_impl_base::operator ()(PyObject *,PyObject *)
```

Явное объявление · строки 30–30

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-768896"></a>

## PXR_BOOST_NAMESPACE::python::objects::py_function_impl_base::min_arity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/py_function.hpp, строка 31 · prototype

```
unsigned PXR_BOOST_NAMESPACE::python::objects::py_function_impl_base::min_arity() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-768897"></a>

## PXR_BOOST_NAMESPACE::python::objects::py_function_impl_base::max_arity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/py_function.hpp, строка 32 · prototype

```
unsigned PXR_BOOST_NAMESPACE::python::objects::py_function_impl_base::max_arity() const
```

Реализация для этой записи пока не установлена.

<a id="sym-768898"></a>

## PXR_BOOST_NAMESPACE::python::objects::py_function_impl_base::signature

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/py_function.hpp, строка 33 · prototype

```
python::detail::py_func_sig_info PXR_BOOST_NAMESPACE::python::objects::py_function_impl_base::signature() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-768899"></a>

## PXR_BOOST_NAMESPACE::python::objects::caller_py_function_impl::caller_py_function_impl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/py_function.hpp, строка 39 · function

```
PXR_BOOST_NAMESPACE::python::objects::caller_py_function_impl::caller_py_function_impl(Caller const & caller)
```

AST · строки 39–41

```
40 Инициализирует — : m_caller(caller)
41 Пустое тело функции.
```

<a id="sym-768900"></a>

## PXR_BOOST_NAMESPACE::python::objects::caller_py_function_impl::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/py_function.hpp, строка 43 · function

```
PyObject * PXR_BOOST_NAMESPACE::python::objects::caller_py_function_impl::operator ()(PyObject * args,PyObject * kw)
```

Возвращает результат m_caller с аргументами args, kw. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает m_caller(args, kw)
```

<a id="sym-768901"></a>

## PXR_BOOST_NAMESPACE::python::objects::caller_py_function_impl::min_arity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/py_function.hpp, строка 48 · function

```
unsigned PXR_BOOST_NAMESPACE::python::objects::caller_py_function_impl::min_arity() const
```

Возвращает результат m_caller.min_arity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает m_caller.min_arity()
```

<a id="sym-768902"></a>

## PXR_BOOST_NAMESPACE::python::objects::caller_py_function_impl::signature

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/py_function.hpp, строка 53 · function

```
python::detail::py_func_sig_info PXR_BOOST_NAMESPACE::python::objects::caller_py_function_impl::signature() const
```

Возвращает результат m_caller.signature без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает m_caller.signature()
```

<a id="sym-768903"></a>

## PXR_BOOST_NAMESPACE::python::objects::signature_py_function_impl::signature_py_function_impl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/py_function.hpp, строка 65 · function

```
PXR_BOOST_NAMESPACE::python::objects::signature_py_function_impl::signature_py_function_impl(Caller const & caller)
```

AST · строки 65–67

```
66 Инициализирует — : m_caller(caller)
67 Пустое тело функции.
```

<a id="sym-768904"></a>

## PXR_BOOST_NAMESPACE::python::objects::signature_py_function_impl::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/py_function.hpp, строка 69 · function

```
PyObject * PXR_BOOST_NAMESPACE::python::objects::signature_py_function_impl::operator ()(PyObject * args,PyObject * kw)
```

Возвращает результат m_caller с аргументами args, kw. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает m_caller(args, kw)
```

<a id="sym-768905"></a>

## PXR_BOOST_NAMESPACE::python::objects::signature_py_function_impl::min_arity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/py_function.hpp, строка 74 · function

```
unsigned PXR_BOOST_NAMESPACE::python::objects::signature_py_function_impl::min_arity() const
```

AST · строки 74–77

```
76 Возвращает python::detail::mpl2::size<Sig>::value - 1
```

<a id="sym-768906"></a>

## PXR_BOOST_NAMESPACE::python::objects::signature_py_function_impl::signature

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/py_function.hpp, строка 79 · function

```
python::detail::py_func_sig_info PXR_BOOST_NAMESPACE::python::objects::signature_py_function_impl::signature() const
```

AST · строки 79–84

```
81 Объявляет — python::detail::signature_element const* sig = python::detail::signature<Sig>::elements();
82 Объявляет — python::detail::py_func_sig_info res = {sig, sig};
83 Возвращает res
```

<a id="sym-768907"></a>

## PXR_BOOST_NAMESPACE::python::objects::full_py_function_impl::full_py_function_impl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/py_function.hpp, строка 93 · function

```
PXR_BOOST_NAMESPACE::python::objects::full_py_function_impl::full_py_function_impl(Caller const & caller,unsigned min_arity,unsigned max_arity)
```

AST · строки 93–97

```
94 Инициализирует — : m_caller(caller) , m_min_arity(min_arity) , m_max_arity(max_arity > min_arity ? max_arity : min_arity)
97 Пустое тело функции.
```

<a id="sym-768908"></a>

## PXR_BOOST_NAMESPACE::python::objects::full_py_function_impl::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/py_function.hpp, строка 99 · function

```
PyObject * PXR_BOOST_NAMESPACE::python::objects::full_py_function_impl::operator ()(PyObject * args,PyObject * kw)
```

Возвращает результат m_caller с аргументами args, kw. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает m_caller(args, kw)
```

<a id="sym-768909"></a>

## PXR_BOOST_NAMESPACE::python::objects::full_py_function_impl::min_arity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/py_function.hpp, строка 104 · function

```
unsigned PXR_BOOST_NAMESPACE::python::objects::full_py_function_impl::min_arity() const
```

AST · строки 104–107

```
106 Возвращает m_min_arity
```

<a id="sym-768910"></a>

## PXR_BOOST_NAMESPACE::python::objects::full_py_function_impl::max_arity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/py_function.hpp, строка 109 · function

```
unsigned PXR_BOOST_NAMESPACE::python::objects::full_py_function_impl::max_arity() const
```

AST · строки 109–112

```
111 Возвращает m_max_arity
```

<a id="sym-768911"></a>

## PXR_BOOST_NAMESPACE::python::objects::full_py_function_impl::signature

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/py_function.hpp, строка 114 · function

```
python::detail::py_func_sig_info PXR_BOOST_NAMESPACE::python::objects::full_py_function_impl::signature() const
```

AST · строки 114–119

```
116 Объявляет — python::detail::signature_element const* sig = python::detail::signature<Sig>::elements();
117 Объявляет — python::detail::py_func_sig_info res = {sig, sig};
118 Возвращает res
```

<a id="sym-768912"></a>

## PXR_BOOST_NAMESPACE::python::objects::py_function::py_function

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/py_function.hpp, строка 130 · function

```
PXR_BOOST_NAMESPACE::python::objects::py_function::py_function(Caller const & caller)
```

AST · строки 130–132

```
131 Инициализирует — : m_impl(new caller_py_function_impl<Caller>(caller))
132 Пустое тело функции.
```

<a id="sym-768913"></a>

## PXR_BOOST_NAMESPACE::python::objects::py_function::py_function

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/py_function.hpp, строка 135 · function

```
PXR_BOOST_NAMESPACE::python::objects::py_function::py_function(Caller const & caller,Sig)
```

AST · строки 135–137

```
136 Инициализирует — : m_impl(new signature_py_function_impl<Caller, Sig>(caller))
137 Пустое тело функции.
```

<a id="sym-768914"></a>

## PXR_BOOST_NAMESPACE::python::objects::py_function::py_function

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/py_function.hpp, строка 140 · function

```
PXR_BOOST_NAMESPACE::python::objects::py_function::py_function(Caller const & caller,Sig,int min_arity,int max_arity=0)
```

AST · строки 140–142

```
141 Инициализирует — : m_impl(new full_py_function_impl<Caller, Sig>(caller, min_arity, max_arity))
142 Пустое тело функции.
```

<a id="sym-768915"></a>

## PXR_BOOST_NAMESPACE::python::objects::py_function::py_function

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/py_function.hpp, строка 144 · function

```
PXR_BOOST_NAMESPACE::python::objects::py_function::py_function(py_function const & rhs)
```

AST · строки 144–146

```
145 Инициализирует — : m_impl(std::move(rhs.m_impl))
146 Пустое тело функции.
```

<a id="sym-768916"></a>

## PXR_BOOST_NAMESPACE::python::objects::py_function::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/py_function.hpp, строка 148 · function

```
PyObject * PXR_BOOST_NAMESPACE::python::objects::py_function::operator ()(PyObject * args,PyObject * kw) const
```

AST · строки 148–151

```
150 Возвращает (*m_impl)(args, kw)
```

<a id="sym-768917"></a>

## PXR_BOOST_NAMESPACE::python::objects::py_function::min_arity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/py_function.hpp, строка 153 · function

```
unsigned PXR_BOOST_NAMESPACE::python::objects::py_function::min_arity() const
```

Возвращает результат m_impl->min_arity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–156

```
155 Возвращает m_impl->min_arity()
```

<a id="sym-768918"></a>

## PXR_BOOST_NAMESPACE::python::objects::py_function::max_arity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/py_function.hpp, строка 158 · function

```
unsigned PXR_BOOST_NAMESPACE::python::objects::py_function::max_arity() const
```

Возвращает результат m_impl->max_arity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–161

```
160 Возвращает m_impl->max_arity()
```

<a id="sym-768919"></a>

## PXR_BOOST_NAMESPACE::python::objects::py_function::signature

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/py_function.hpp, строка 163 · function

```
python::detail::signature_element const * PXR_BOOST_NAMESPACE::python::objects::py_function::signature() const
```

AST · строки 163–166

```
165 Возвращает m_impl->signature().signature
```

<a id="sym-768920"></a>

## PXR_BOOST_NAMESPACE::python::objects::py_function::get_return_type

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/py_function.hpp, строка 168 · function

```
python::detail::signature_element const & PXR_BOOST_NAMESPACE::python::objects::py_function::get_return_type() const
```

Границы Ctags · строки 168–171

```
170 Возвращает *m_impl->signature().ret
```

<a id="sym-768921"></a>

## PXR_BOOST_NAMESPACE::python::objects::stl_input_iterator_impl::stl_input_iterator_impl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/stl_iterator_core.hpp, строка 23 · prototype

```
PXR_BOOST_NAMESPACE::python::objects::stl_input_iterator_impl::stl_input_iterator_impl()
```

Вхождение вызова · строки 23–23

```
23 В теле другой функции вызывается stl_input_iterator_impl(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-768922"></a>

## PXR_BOOST_NAMESPACE::python::objects::stl_input_iterator_impl::stl_input_iterator_impl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/stl_iterator_core.hpp, строка 24 · prototype

```
PXR_BOOST_NAMESPACE::python::objects::stl_input_iterator_impl::stl_input_iterator_impl(PXR_BOOST_NAMESPACE::python::object const & ob)
```

Реализация для этой записи пока не установлена.

<a id="sym-768923"></a>

## PXR_BOOST_NAMESPACE::python::objects::stl_input_iterator_impl::increment

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/stl_iterator_core.hpp, строка 25 · prototype

```
void PXR_BOOST_NAMESPACE::python::objects::stl_input_iterator_impl::increment()
```

Реализация для этой записи пока не установлена.

<a id="sym-768924"></a>

## PXR_BOOST_NAMESPACE::python::objects::stl_input_iterator_impl::equal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/stl_iterator_core.hpp, строка 26 · prototype

```
bool PXR_BOOST_NAMESPACE::python::objects::stl_input_iterator_impl::equal(stl_input_iterator_impl const & that) const
```

Реализация для этой записи пока не установлена.

<a id="sym-768925"></a>

## PXR_BOOST_NAMESPACE::python::objects::stl_input_iterator_impl::current

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/stl_iterator_core.hpp, строка 27 · prototype

```
PXR_BOOST_NAMESPACE::python::handle<> const & PXR_BOOST_NAMESPACE::python::objects::stl_input_iterator_impl::current() const
```

Реализация для этой записи пока не установлена.

<a id="sym-768926"></a>

## PXR_BOOST_NAMESPACE::python::objects::value_holder::value_holder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/value_holder.hpp, строка 41 · function

```
PXR_BOOST_NAMESPACE::python::objects::value_holder::value_holder(PyObject * self,A...a)
```

AST · строки 41–46

```
43 Инициализирует — : m_held(objects::do_unforward(a, 0)...)
45 Вызывает python::detail::initialize_wrapper(self, std::addressof(this->m_held))
```

<a id="sym-768927"></a>

## PXR_BOOST_NAMESPACE::python::objects::value_holder::holds

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/value_holder.hpp, строка 49 · prototype

```
void * PXR_BOOST_NAMESPACE::python::objects::value_holder::holds(type_info,bool null_ptr_only)
```

[Разбор связанной реализации](symbols-0769.md#sym-768932)

<a id="sym-768928"></a>

## PXR_BOOST_NAMESPACE::python::objects::value_holder::holds_wrapped

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/value_holder.hpp, строка 52 · function

```
void * PXR_BOOST_NAMESPACE::python::objects::value_holder::holds_wrapped(type_info dst_t,wrapper<T> *,T * p)
```

AST · строки 52–55

```
54 Возвращает python::type_id<T>() == dst_t ? p : 0
```

<a id="sym-768929"></a>

## PXR_BOOST_NAMESPACE::python::objects::value_holder::holds_wrapped

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/value_holder.hpp, строка 57 · function

```
void * PXR_BOOST_NAMESPACE::python::objects::value_holder::holds_wrapped(type_info,...)
```

AST · строки 57–60

```
59 Возвращает 0
```

<a id="sym-768930"></a>

## PXR_BOOST_NAMESPACE::python::objects::value_holder_back_reference::value_holder_back_reference

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/value_holder.hpp, строка 73 · function

```
PXR_BOOST_NAMESPACE::python::objects::value_holder_back_reference::value_holder_back_reference(PyObject * p,A...a)
```

AST · строки 73–77

```
75 Инициализирует — : m_held(p, objects::do_unforward(a, 0)...)
76 Пустое тело функции.
```

<a id="sym-768931"></a>

## PXR_BOOST_NAMESPACE::python::objects::value_holder_back_reference::holds

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/value_holder.hpp, строка 80 · prototype

```
void * PXR_BOOST_NAMESPACE::python::objects::value_holder_back_reference::holds(type_info,bool null_ptr_only)
```

[Разбор связанной реализации](symbols-0769.md#sym-768933)

<a id="sym-768932"></a>

## PXR_BOOST_NAMESPACE::python::objects::value_holder::holds

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/value_holder.hpp, строка 87 · function

```
void * PXR_BOOST_NAMESPACE::python::objects::value_holder::holds(type_info dst_t,bool)
```

AST · строки 87–95

```
89 Если (void* wrapped = holds_wrapped(dst_t, std::addressof(m_held), std::addressof(m_held)))
90   Возвращает wrapped
92 Объявляет — type_info src_t = python::type_id<Value>();
93 Возвращает src_t == dst_t ? std::addressof(m_held) : find_static_type(std::addressof(m_held), src_t, dst_t)
```

<a id="sym-768933"></a>

## PXR_BOOST_NAMESPACE::python::objects::value_holder_back_reference::holds

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object/value_holder.hpp, строка 98 · function

```
void * PXR_BOOST_NAMESPACE::python::objects::value_holder_back_reference::holds(type_info dst_t,bool)
```

AST · строки 98–110

```
101 Объявляет — type_info src_t = python::type_id<Value>();
102 Объявляет — Value* x = &m_held;
104 Если (dst_t == src_t)
105   Возвращает x
106 Иначе
106   Если (dst_t == python::type_id<Held>())
107     Возвращает &m_held
108   Иначе
109     Возвращает find_static_type(x, src_t, dst_t)
```

<a id="sym-768934"></a>

## PXR_BOOST_NAMESPACE::python::api::const_attribute_policies::get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_attributes.hpp, строка 27 · prototype

```
object PXR_BOOST_NAMESPACE::python::api::const_attribute_policies::get(object const & target,char const * key)
```

[Разбор связанной реализации](symbols-0769.md#sym-768945)

<a id="sym-768935"></a>

## PXR_BOOST_NAMESPACE::python::api::const_attribute_policies::get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_attributes.hpp, строка 28 · prototype

```
object PXR_BOOST_NAMESPACE::python::api::const_attribute_policies::get(object const & target,object const & key)
```

Реализация для этой записи пока не установлена.

<a id="sym-768936"></a>

## PXR_BOOST_NAMESPACE::python::api::attribute_policies::set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_attributes.hpp, строка 33 · prototype

```
object const & PXR_BOOST_NAMESPACE::python::api::attribute_policies::set(object const & target,char const * key,object const & value)
```

[Разбор связанной реализации](symbols-0769.md#sym-768947)

<a id="sym-768937"></a>

## PXR_BOOST_NAMESPACE::python::api::attribute_policies::del

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_attributes.hpp, строка 34 · prototype

```
void PXR_BOOST_NAMESPACE::python::api::attribute_policies::del(object const & target,char const * key)
```

[Разбор связанной реализации](symbols-0769.md#sym-768949)

<a id="sym-768938"></a>

## PXR_BOOST_NAMESPACE::python::api::const_objattribute_policies::get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_attributes.hpp, строка 40 · prototype

```
object PXR_BOOST_NAMESPACE::python::api::const_objattribute_policies::get(object const & target,object const & key)
```

[Разбор связанной реализации](symbols-0769.md#sym-768946)

<a id="sym-768939"></a>

## PXR_BOOST_NAMESPACE::python::api::objattribute_policies::set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_attributes.hpp, строка 45 · prototype

```
object const & PXR_BOOST_NAMESPACE::python::api::objattribute_policies::set(object const & target,object const & key,object const & value)
```

[Разбор связанной реализации](symbols-0769.md#sym-768948)

<a id="sym-768940"></a>

## PXR_BOOST_NAMESPACE::python::api::objattribute_policies::del

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_attributes.hpp, строка 46 · prototype

```
void PXR_BOOST_NAMESPACE::python::api::objattribute_policies::del(object const & target,object const & key)
```

[Разбор связанной реализации](symbols-0769.md#sym-768950)

<a id="sym-768941"></a>

## PXR_BOOST_NAMESPACE::python::api::object_operators::attr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_attributes.hpp, строка 53 · function

```
object_attribute PXR_BOOST_NAMESPACE::python::api::object_operators::attr(char const * name)
```

AST · строки 53–57

```
55 Объявляет — object_cref2 x = *static_cast<U*>(this);
56 Возвращает object_attribute(x, name)
```

<a id="sym-768942"></a>

## PXR_BOOST_NAMESPACE::python::api::object_operators::attr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_attributes.hpp, строка 60 · function

```
const_object_attribute PXR_BOOST_NAMESPACE::python::api::object_operators::attr(char const * name) const
```

AST · строки 60–64

```
62 Объявляет — object_cref2 x = *static_cast<U const*>(this);
63 Возвращает const_object_attribute(x, name)
```

<a id="sym-768943"></a>

## PXR_BOOST_NAMESPACE::python::api::object_operators::attr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_attributes.hpp, строка 67 · function

```
object_objattribute PXR_BOOST_NAMESPACE::python::api::object_operators::attr(object const & name)
```

AST · строки 67–71

```
69 Объявляет — object_cref2 x = *static_cast<U*>(this);
70 Возвращает object_objattribute(x, name)
```

<a id="sym-768944"></a>

## PXR_BOOST_NAMESPACE::python::api::object_operators::attr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_attributes.hpp, строка 74 · function

```
const_object_objattribute PXR_BOOST_NAMESPACE::python::api::object_operators::attr(object const & name) const
```

AST · строки 74–78

```
76 Объявляет — object_cref2 x = *static_cast<U const*>(this);
77 Возвращает const_object_objattribute(x, name)
```

<a id="sym-768945"></a>

## PXR_BOOST_NAMESPACE::python::api::const_attribute_policies::get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_attributes.hpp, строка 80 · function

```
object PXR_BOOST_NAMESPACE::python::api::const_attribute_policies::get(object const & target,char const * key)
```

Возвращает результат python::getattr с аргументами target, key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает python::getattr(target, key)
```

<a id="sym-768946"></a>

## PXR_BOOST_NAMESPACE::python::api::const_objattribute_policies::get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_attributes.hpp, строка 85 · function

```
object PXR_BOOST_NAMESPACE::python::api::const_objattribute_policies::get(object const & target,object const & key)
```

Возвращает результат python::getattr с аргументами target, key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает python::getattr(target, key)
```

<a id="sym-768947"></a>

## PXR_BOOST_NAMESPACE::python::api::attribute_policies::set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_attributes.hpp, строка 90 · function

```
object const & PXR_BOOST_NAMESPACE::python::api::attribute_policies::set(object const & target,char const * key,object const & value)
```

Границы Ctags · строки 90–97

```
95 Вызывает python::setattr(target, key, value)
96 Возвращает value
```

<a id="sym-768948"></a>

## PXR_BOOST_NAMESPACE::python::api::objattribute_policies::set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_attributes.hpp, строка 99 · function

```
object const & PXR_BOOST_NAMESPACE::python::api::objattribute_policies::set(object const & target,object const & key,object const & value)
```

Границы Ctags · строки 99–106

```
104 Вызывает python::setattr(target, key, value)
105 Возвращает value
```

<a id="sym-768949"></a>

## PXR_BOOST_NAMESPACE::python::api::attribute_policies::del

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_attributes.hpp, строка 108 · function

```
void PXR_BOOST_NAMESPACE::python::api::attribute_policies::del(object const & target,char const * key)
```

Передаёт управление python::delattr с аргументами target, key. Сам вызов записан как отдельная инструкция.

AST · строки 108–113

```
112 Вызывает python::delattr(target, key)
```

<a id="sym-768950"></a>

## PXR_BOOST_NAMESPACE::python::api::objattribute_policies::del

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_attributes.hpp, строка 115 · function

```
void PXR_BOOST_NAMESPACE::python::api::objattribute_policies::del(object const & target,object const & key)
```

Передаёт управление python::delattr с аргументами target, key. Сам вызов записан как отдельная инструкция.

AST · строки 115–120

```
119 Вызывает python::delattr(target, key)
```

<a id="sym-768951"></a>

## PXR_BOOST_NAMESPACE::python::api::object_operators::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 102 · prototype

```
object PXR_BOOST_NAMESPACE::python::api::object_operators::operator ()() const
```

Комментарий исходника

```
function call
```

<a id="sym-768952"></a>

## PXR_BOOST_NAMESPACE::python::api::object_operators::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 106 · prototype

```
detail::dependent<object,A0>::type PXR_BOOST_NAMESPACE::python::api::object_operators::operator ()(A0 const & a0,A const &...a) const
```

Реализация для этой записи пока не установлена.

<a id="sym-768953"></a>

## PXR_BOOST_NAMESPACE::python::api::object_operators::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 108 · prototype

```
detail::args_proxy PXR_BOOST_NAMESPACE::python::api::object_operators::operator *() const
```

[Разбор связанной реализации](symbols-0770.md#sym-769001)

<a id="sym-768954"></a>

## PXR_BOOST_NAMESPACE::python::api::object_operators::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 109 · prototype

```
object PXR_BOOST_NAMESPACE::python::api::object_operators::operator ()(detail::args_proxy const & args) const
```

[Разбор связанной реализации](symbols-0770.md#sym-769002)

<a id="sym-768955"></a>

## PXR_BOOST_NAMESPACE::python::api::object_operators::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 110 · prototype

```
object PXR_BOOST_NAMESPACE::python::api::object_operators::operator ()(detail::args_proxy const & args,detail::kwds_proxy const & kwds) const
```

[Разбор связанной реализации](symbols-0770.md#sym-769003)

<a id="sym-768956"></a>

## PXR_BOOST_NAMESPACE::python::api::object_operators::operator bool_type

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 115 · prototype

```
PXR_BOOST_NAMESPACE::python::api::object_operators::operator bool_type() const
```

Комментарий исходника

```
truth value testing
```

<a id="sym-768957"></a>

## PXR_BOOST_NAMESPACE::python::api::object_operators::operator !

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 116 · prototype

```
bool PXR_BOOST_NAMESPACE::python::api::object_operators::operator !() const
```

Реализация для этой записи пока не установлена.

<a id="sym-768958"></a>

## PXR_BOOST_NAMESPACE::python::api::object_operators::attr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 120 · prototype

```
const_object_attribute PXR_BOOST_NAMESPACE::python::api::object_operators::attr(char const *) const
```

Комментарий исходника

```
Attribute access
```

<a id="sym-768959"></a>

## PXR_BOOST_NAMESPACE::python::api::object_operators::attr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 121 · prototype

```
object_attribute PXR_BOOST_NAMESPACE::python::api::object_operators::attr(char const *)
```

Реализация для этой записи пока не установлена.

<a id="sym-768960"></a>

## PXR_BOOST_NAMESPACE::python::api::object_operators::attr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 122 · prototype

```
const_object_objattribute PXR_BOOST_NAMESPACE::python::api::object_operators::attr(object const &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-768961"></a>

## PXR_BOOST_NAMESPACE::python::api::object_operators::attr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 123 · prototype

```
object_objattribute PXR_BOOST_NAMESPACE::python::api::object_operators::attr(object const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-768962"></a>

## PXR_BOOST_NAMESPACE::python::api::object_operators::contains

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 127 · prototype

```
object PXR_BOOST_NAMESPACE::python::api::object_operators::contains(T const & key) const
```

[Разбор связанной реализации](symbols-0770.md#sym-769004)

Комментарий исходника

```
Wrap 'in' operator (aka. __contains__)
```

<a id="sym-768963"></a>

## PXR_BOOST_NAMESPACE::python::api::object_operators::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 131 · prototype

```
const_object_item PXR_BOOST_NAMESPACE::python::api::object_operators::operator [](object_cref) const
```

Комментарий исходника

```
item access
```

<a id="sym-768964"></a>

## PXR_BOOST_NAMESPACE::python::api::object_operators::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 132 · prototype

```
object_item PXR_BOOST_NAMESPACE::python::api::object_operators::operator [](object_cref)
```

Реализация для этой записи пока не установлена.

<a id="sym-768965"></a>

## PXR_BOOST_NAMESPACE::python::api::object_operators::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 136 · prototype

```
const_object_item PXR_BOOST_NAMESPACE::python::api::object_operators::operator [](T const & key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-768966"></a>

## PXR_BOOST_NAMESPACE::python::api::object_operators::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 140 · prototype

```
object_item PXR_BOOST_NAMESPACE::python::api::object_operators::operator [](T const & key)
```

Реализация для этой записи пока не установлена.

<a id="sym-768967"></a>

## PXR_BOOST_NAMESPACE::python::api::object_operators::slice

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 144 · prototype

```
const_object_slice PXR_BOOST_NAMESPACE::python::api::object_operators::slice(object_cref,object_cref) const
```

Комментарий исходника

```
slicing
```

<a id="sym-768968"></a>

## PXR_BOOST_NAMESPACE::python::api::object_operators::slice

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 145 · prototype

```
object_slice PXR_BOOST_NAMESPACE::python::api::object_operators::slice(object_cref,object_cref)
```

Реализация для этой записи пока не установлена.

<a id="sym-768969"></a>

## PXR_BOOST_NAMESPACE::python::api::object_operators::slice

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 147 · prototype

```
const_object_slice PXR_BOOST_NAMESPACE::python::api::object_operators::slice(slice_nil,object_cref) const
```

Реализация для этой записи пока не установлена.

<a id="sym-768970"></a>

## PXR_BOOST_NAMESPACE::python::api::object_operators::slice

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 148 · prototype

```
object_slice PXR_BOOST_NAMESPACE::python::api::object_operators::slice(slice_nil,object_cref)
```

Реализация для этой записи пока не установлена.

<a id="sym-768971"></a>

## PXR_BOOST_NAMESPACE::python::api::object_operators::slice

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 150 · prototype

```
const_object_slice PXR_BOOST_NAMESPACE::python::api::object_operators::slice(object_cref,slice_nil) const
```

Реализация для этой записи пока не установлена.

<a id="sym-768972"></a>

## PXR_BOOST_NAMESPACE::python::api::object_operators::slice

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 151 · prototype

```
object_slice PXR_BOOST_NAMESPACE::python::api::object_operators::slice(object_cref,slice_nil)
```

Реализация для этой записи пока не установлена.

<a id="sym-768973"></a>

## PXR_BOOST_NAMESPACE::python::api::object_operators::slice

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 153 · prototype

```
const_object_slice PXR_BOOST_NAMESPACE::python::api::object_operators::slice(slice_nil,slice_nil) const
```

Реализация для этой записи пока не установлена.

<a id="sym-768974"></a>

## PXR_BOOST_NAMESPACE::python::api::object_operators::slice

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 154 · prototype

```
object_slice PXR_BOOST_NAMESPACE::python::api::object_operators::slice(slice_nil,slice_nil)
```

Реализация для этой записи пока не установлена.

<a id="sym-768975"></a>

## PXR_BOOST_NAMESPACE::python::api::object_operators::slice

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 158 · prototype

```
const_object_slice PXR_BOOST_NAMESPACE::python::api::object_operators::slice(T const & start,V const & end) const
```

Реализация для этой записи пока не установлена.

<a id="sym-768976"></a>

## PXR_BOOST_NAMESPACE::python::api::object_operators::slice

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 162 · prototype

```
object_slice PXR_BOOST_NAMESPACE::python::api::object_operators::slice(T const & start,V const & end)
```

Реализация для этой записи пока не установлена.

<a id="sym-768977"></a>

## PXR_BOOST_NAMESPACE::python::api::object_operators::visit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 167 · function

```
void PXR_BOOST_NAMESPACE::python::api::object_operators::visit(ClassT & cl,char const * name,python::detail::def_helper<DocStringT> const & helper) const
```

AST · строки 167–176

```
171 Операция — static_assert( (detail::is_same<char const*,DocStringT>::value || detail::is_string_literal<DocStringT const>::value));
175 Вызывает objects::add_to_namespace(cl, name, this->derived_visitor(), helper.doc())
```

<a id="sym-768978"></a>

## PXR_BOOST_NAMESPACE::python::api::object_base::object_base

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 198 · prototype

```
PXR_BOOST_NAMESPACE::python::api::object_base::object_base(object_base const &)
```

[Разбор связанной реализации](symbols-0770.md#sym-769006)

Комментарий исходника

```
copy constructor without NULL checking, for efficiency.
```

<a id="sym-768979"></a>

## PXR_BOOST_NAMESPACE::python::api::object_base::object_base

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 199 · prototype

```
PXR_BOOST_NAMESPACE::python::api::object_base::object_base(PyObject * ptr)
```

[Разбор связанной реализации](symbols-0770.md#sym-769007)

<a id="sym-768980"></a>

## PXR_BOOST_NAMESPACE::python::api::object_base::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 201 · prototype

```
object_base & PXR_BOOST_NAMESPACE::python::api::object_base::operator =(object_base const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-768981"></a>

## PXR_BOOST_NAMESPACE::python::api::object_base::~object_base

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 202 · prototype

```
PXR_BOOST_NAMESPACE::python::api::object_base::~object_base()
```

[Разбор связанной реализации](symbols-0770.md#sym-769009)

<a id="sym-768982"></a>

## PXR_BOOST_NAMESPACE::python::api::object_base::ptr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 205 · prototype

```
PyObject * PXR_BOOST_NAMESPACE::python::api::object_base::ptr() const
```

[Разбор связанной реализации](symbols-0770.md#sym-769013)

Комментарий исходника

```
Underlying object access -- returns a borrowed reference
```

<a id="sym-768983"></a>

## PXR_BOOST_NAMESPACE::python::api::object_base::is_none

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 207 · prototype

```
bool PXR_BOOST_NAMESPACE::python::api::object_base::is_none() const
```

[Разбор связанной реализации](symbols-0770.md#sym-769014)

<a id="sym-768984"></a>

## PXR_BOOST_NAMESPACE::python::api::do_unforward_cref

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 222 · function

```
objects::unforward_cref<T>::type PXR_BOOST_NAMESPACE::python::api::do_unforward_cref(T const & x)
```

AST · строки 222–225

```
224 Возвращает x
```

<a id="sym-768985"></a>

## PXR_BOOST_NAMESPACE::python::api::object_base_initializer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 230 · function

```
PyObject * PXR_BOOST_NAMESPACE::python::api::object_base_initializer(T const & x)
```

AST · строки 230–243

```
232 Операция — typedef typename is_derived< typename objects::unforward_cref<T>::type , object >::type is_obj;
237 Возвращает object_initializer< typename unwrap_reference<T>::type >::get( x , is_obj() )
```

<a id="sym-768986"></a>

## PXR_BOOST_NAMESPACE::python::api::object::object

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 249 · prototype

```
PXR_BOOST_NAMESPACE::python::api::object::object()
```

Комментарий исходника

```
default constructor creates a None object
```

<a id="sym-768987"></a>

## PXR_BOOST_NAMESPACE::python::api::object::object

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 253 · function

```
PXR_BOOST_NAMESPACE::python::api::object::object(T const & x)
```

AST · строки 253–256

```
254 Инициализирует — : object_base(object_base_initializer(x))
255 Пустое тело функции.
```

<a id="sym-768988"></a>

## PXR_BOOST_NAMESPACE::python::api::object::object

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 259 · prototype

```
PXR_BOOST_PYTHON_DECL PXR_BOOST_NAMESPACE::python::api::object::object(handle<> const &)
```

Комментарий исходника

```
Throw error_already_set() if the handle is null.
```

<a id="sym-768989"></a>

## PXR_BOOST_NAMESPACE::python::api::object::object

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 263 · prototype

```
PXR_BOOST_NAMESPACE::python::api::object::object(detail::borrowed_reference)
```

Реализация для этой записи пока не установлена.

<a id="sym-768990"></a>

## PXR_BOOST_NAMESPACE::python::api::object::object

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 264 · prototype

```
PXR_BOOST_NAMESPACE::python::api::object::object(detail::new_reference)
```

Реализация для этой записи пока не установлена.

<a id="sym-768991"></a>

## PXR_BOOST_NAMESPACE::python::api::object::object

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 265 · prototype

```
PXR_BOOST_NAMESPACE::python::api::object::object(detail::new_non_null_reference)
```

Реализация для этой записи пока не установлена.

<a id="sym-768992"></a>

## PXR_BOOST_NAMESPACE::python::api::object_initializer_impl::get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 287 · function

```
PyObject * PXR_BOOST_NAMESPACE::python::api::object_initializer_impl::get(object const & x,detail::true_)
```

AST · строки 287–290

```
289 Возвращает python::incref(x.ptr())
```

<a id="sym-768993"></a>

## PXR_BOOST_NAMESPACE::python::api::object_initializer_impl::get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 294 · function

```
PyObject * PXR_BOOST_NAMESPACE::python::api::object_initializer_impl::get(T const & x,detail::false_)
```

AST · строки 294–297

```
296 Возвращает python::incref(converter::arg_to_python<T>(x).get())
```

<a id="sym-768994"></a>

## PXR_BOOST_NAMESPACE::python::api::object_initializer_impl::get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 305 · function

```
PyObject * PXR_BOOST_NAMESPACE::python::api::object_initializer_impl::get(proxy<Policies> const & x,detail::false_)
```

AST с фрагментами · строки 305–308

```
307 Возвращает python::incref(x.operator object().ptr())
```

<a id="sym-768995"></a>

## PXR_BOOST_NAMESPACE::python::api::object_initializer_impl::get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 316 · function

```
PyObject * PXR_BOOST_NAMESPACE::python::api::object_initializer_impl::get(T const & x,U)
```

AST · строки 316–319

```
318 Возвращает python::incref(get_managed_object(x, PXR_BOOST_NAMESPACE::python::tag))
```

<a id="sym-768996"></a>

## PXR_BOOST_NAMESPACE::python::detail::call_proxy::call_proxy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 347 · function

```
PXR_BOOST_NAMESPACE::python::detail::call_proxy::call_proxy(object target)
```

AST · строки 347–347

```
347 Инициализирует — : m_target(target)
347 Пустое тело функции.
```

<a id="sym-768997"></a>

## PXR_BOOST_NAMESPACE::python::detail::call_proxy::operator object

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 348 · function

```
PXR_BOOST_NAMESPACE::python::detail::call_proxy::operator object() const
```

Границы Ctags · строки 348–348

```
348 Возвращает m_target
```

<a id="sym-768998"></a>

## PXR_BOOST_NAMESPACE::python::detail::kwds_proxy::kwds_proxy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 357 · function

```
PXR_BOOST_NAMESPACE::python::detail::kwds_proxy::kwds_proxy(object o=object ())
```

AST · строки 357–357

```
357 Инициализирует — : call_proxy(o)
357 Пустое тело функции.
```

<a id="sym-768999"></a>

## PXR_BOOST_NAMESPACE::python::detail::args_proxy::args_proxy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 362 · function

```
PXR_BOOST_NAMESPACE::python::detail::args_proxy::args_proxy(object o)
```

AST · строки 362–362

```
362 Инициализирует — : call_proxy(o)
362 Пустое тело функции.
```

<a id="sym-769000"></a>

## PXR_BOOST_NAMESPACE::python::detail::args_proxy::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 363 · function

```
kwds_proxy PXR_BOOST_NAMESPACE::python::detail::args_proxy::operator *() const
```

Возвращает результат kwds_proxy с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 363–363

```
363 Возвращает kwds_proxy(*this)
```

