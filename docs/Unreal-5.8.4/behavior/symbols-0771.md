# Записи 770001–771000

[По модулям](README.md) · [Предыдущий том](symbols-0770.md) · [Следующий том](symbols-0772.md)

<a id="sym-770001"></a>

## HdBufferArrayRange::GetMaxNumElements

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferArrayRange.h, строка 90 · prototype

```
size_t HdBufferArrayRange::GetMaxNumElements() const
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-770002"></a>

## HdBufferArrayRange::GetUsageHint

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferArrayRange.h, строка 93 · prototype

```
HdBufferArrayUsageHint HdBufferArrayRange::GetUsageHint() const
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-770003"></a>

## HdBufferArrayRange::SetBufferArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferArrayRange.h, строка 96 · prototype

```
void HdBufferArrayRange::SetBufferArray(HdBufferArray * bufferArray)
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-770004"></a>

## HdBufferArrayRange::DebugDump

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferArrayRange.h, строка 99 · prototype

```
void HdBufferArrayRange::DebugDump(std::ostream & out) const
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-770005"></a>

## HdBufferArrayRange::IsAggregatedWith

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferArrayRange.h, строка 102 · function

```
bool HdBufferArrayRange::IsAggregatedWith(HdBufferArrayRangeSharedPtr const & other) const
```

AST · строки 102–104

```
103 Возвращает (other && (_GetAggregation() == other->_GetAggregation()))
```

<a id="sym-770006"></a>

## HdBufferArrayRange::GetBufferSpecs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferArrayRange.h, строка 107 · prototype

```
void HdBufferArrayRange::GetBufferSpecs(HdBufferSpecVector * bufferSpecs) const
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-770007"></a>

## HdBufferArrayRange::_GetAggregation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferArrayRange.h, строка 111 · prototype

```
const void * HdBufferArrayRange::_GetAggregation() const
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-770008"></a>

## HdBufferArrayRange::HdBufferArrayRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferArrayRange.h, строка 114 · prototype

```
HdBufferArrayRange::HdBufferArrayRange(const HdBufferArrayRange &)
```

Явное объявление · строки 114–114

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-770009"></a>

## HdBufferArrayRange::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferArrayRange.h, строка 115 · prototype

```
HdBufferArrayRange & HdBufferArrayRange::operator =(const HdBufferArrayRange &)
```

Явное объявление · строки 115–115

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-770010"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferArrayRange.h, строка 120 · prototype

```
HD_API std::ostream & operator <<(std::ostream & out,const HdBufferArrayRange & self)
```

Реализация для этой записи пока не установлена.

<a id="sym-770011"></a>

## HdBufferArrayRangeContainer::HdBufferArrayRangeContainer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferArrayRange.h, строка 131 · function

```
HdBufferArrayRangeContainer::HdBufferArrayRangeContainer(int size)
```

AST · строки 131–131

```
131 Инициализирует — : _ranges(size)
131 Пустое тело функции.
```

<a id="sym-770012"></a>

## HdBufferArrayRangeContainer::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferArrayRange.h, строка 136 · prototype

```
HD_API void HdBufferArrayRangeContainer::Set(int index,HdBufferArrayRangeSharedPtr const & range)
```

Реализация для этой записи пока не установлена.

<a id="sym-770013"></a>

## HdBufferArrayRangeContainer::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferArrayRange.h, строка 141 · prototype

```
HD_API HdBufferArrayRangeSharedPtr const & HdBufferArrayRangeContainer::Get(int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-770014"></a>

## HdBufferArrayRangeContainer::Resize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferArrayRange.h, строка 146 · prototype

```
HD_API void HdBufferArrayRangeContainer::Resize(int size)
```

Реализация для этой записи пока не установлена.

<a id="sym-770015"></a>

## HdBufferSource::HdBufferSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferSource.h, строка 41 · function

```
HdBufferSource::HdBufferSource()
```

AST · строки 41–41

```
41 Инициализирует — : _state(UNRESOLVED)
41 Пустое тело функции.
```

<a id="sym-770016"></a>

## HdBufferSource::~HdBufferSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferSource.h, строка 44 · prototype

```
HD_API HdBufferSource::~HdBufferSource()
```

Реализация для этой записи пока не установлена.

<a id="sym-770017"></a>

## HdBufferSource::GetName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferSource.h, строка 47 · prototype

```
TfToken const & HdBufferSource::GetName() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-770018"></a>

## HdBufferSource::GetBufferSpecs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferSource.h, строка 51 · prototype

```
void HdBufferSource::GetBufferSpecs(HdBufferSpecVector * specs) const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-770019"></a>

## HdBufferSource::ComputeHash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferSource.h, строка 55 · prototype

```
HD_API size_t HdBufferSource::ComputeHash() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770020"></a>

## HdBufferSource::Resolve

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferSource.h, строка 65 · prototype

```
bool HdBufferSource::Resolve()
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-770021"></a>

## HdBufferSource::GetData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferSource.h, строка 70 · prototype

```
void const * HdBufferSource::GetData() const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-770022"></a>

## HdBufferSource::GetTupleType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferSource.h, строка 73 · prototype

```
HdTupleType HdBufferSource::GetTupleType() const
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-770023"></a>

## HdBufferSource::GetNumElements

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferSource.h, строка 77 · prototype

```
size_t HdBufferSource::GetNumElements() const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-770024"></a>

## HdBufferSource::IsResolved

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferSource.h, строка 80 · function

```
bool HdBufferSource::IsResolved() const
```

Результат определяет оператор >= для левого операнда _state и правого операнда RESOLVED.

AST · строки 80–82

```
81 Возвращает _state >= RESOLVED
```

<a id="sym-770025"></a>

## HdBufferSource::HasResolveError

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferSource.h, строка 85 · function

```
bool HdBufferSource::HasResolveError() const
```

Результат определяет оператор == для левого операнда _state и правого операнда RESOLVE_ERROR.

AST · строки 85–87

```
86 Возвращает _state == RESOLVE_ERROR
```

<a id="sym-770026"></a>

## HdBufferSource::HasPreChainedBuffer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferSource.h, строка 106 · prototype

```
HD_API bool HdBufferSource::HasPreChainedBuffer() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770027"></a>

## HdBufferSource::GetPreChainedBuffer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferSource.h, строка 110 · prototype

```
HD_API HdBufferSourceSharedPtr HdBufferSource::GetPreChainedBuffer() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770028"></a>

## HdBufferSource::HasChainedBuffer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferSource.h, строка 114 · prototype

```
HD_API bool HdBufferSource::HasChainedBuffer() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770029"></a>

## HdBufferSource::GetChainedBuffers

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferSource.h, строка 118 · prototype

```
HD_API HdBufferSourceSharedPtrVector HdBufferSource::GetChainedBuffers() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770030"></a>

## HdBufferSource::IsValid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferSource.h, строка 127 · prototype

```
HD_API bool HdBufferSource::IsValid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770031"></a>

## HdBufferSource::_SetResolved

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferSource.h, строка 132 · function

```
void HdBufferSource::_SetResolved()
```

AST · строки 132–135

```
133 Вызывает TF_VERIFY(_state == BEING_RESOLVED)
134 Записывает в _state значение RESOLVED
```

<a id="sym-770032"></a>

## HdBufferSource::_SetResolveError

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferSource.h, строка 146 · function

```
void HdBufferSource::_SetResolveError()
```

AST · строки 146–149

```
147 Вызывает TF_VERIFY(_state == BEING_RESOLVED)
148 Записывает в _state значение RESOLVE_ERROR
```

<a id="sym-770033"></a>

## HdBufferSource::_TryLock

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferSource.h, строка 156 · function

```
bool HdBufferSource::_TryLock()
```

AST · строки 156–159

```
157 Объявляет — State oldState = UNRESOLVED;
158 Возвращает _state.compare_exchange_strong(oldState, BEING_RESOLVED)
```

<a id="sym-770034"></a>

## HdBufferSource::_CheckValid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferSource.h, строка 177 · prototype

```
bool HdBufferSource::_CheckValid() const
```

Явное объявление · строки 177–177

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-770035"></a>

## HdBufferSource::HdBufferSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferSource.h, строка 181 · function

```
HdBufferSource::HdBufferSource(State state)
```

AST · строки 181–181

```
181 Инициализирует — : _state(state)
181 Пустое тело функции.
```

<a id="sym-770036"></a>

## HdBufferSource::HdBufferSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferSource.h, строка 185 · prototype

```
HdBufferSource::HdBufferSource(const HdBufferSource &)
```

Явное объявление · строки 185–185

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-770037"></a>

## HdBufferSource::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferSource.h, строка 186 · prototype

```
HdBufferSource & HdBufferSource::operator =(const HdBufferSource &)
```

Явное объявление · строки 186–186

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-770038"></a>

## HdResolvedBufferSource::HdResolvedBufferSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferSource.h, строка 195 · function

```
HdResolvedBufferSource::HdResolvedBufferSource()
```

AST · строки 195–195

```
195 Инициализирует — : HdBufferSource(RESOLVED)
195 Пустое тело функции.
```

<a id="sym-770039"></a>

## HdResolvedBufferSource::Resolve

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferSource.h, строка 198 · function

```
HD_API bool HdResolvedBufferSource::Resolve()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 198–198

```
198 Возвращает true
```

<a id="sym-770040"></a>

## HdComputedBufferSource::GetName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferSource.h, строка 212 · prototype

```
HD_API TfToken const & HdComputedBufferSource::GetName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770041"></a>

## HdComputedBufferSource::ComputeHash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferSource.h, строка 214 · prototype

```
HD_API size_t HdComputedBufferSource::ComputeHash() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770042"></a>

## HdComputedBufferSource::GetData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferSource.h, строка 216 · prototype

```
HD_API void const * HdComputedBufferSource::GetData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770043"></a>

## HdComputedBufferSource::GetTupleType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferSource.h, строка 218 · prototype

```
HD_API HdTupleType HdComputedBufferSource::GetTupleType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770044"></a>

## HdComputedBufferSource::GetNumElements

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferSource.h, строка 220 · prototype

```
HD_API size_t HdComputedBufferSource::GetNumElements() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770045"></a>

## HdComputedBufferSource::_SetResult

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferSource.h, строка 223 · function

```
void HdComputedBufferSource::_SetResult(HdBufferSourceSharedPtr const & result)
```

Выполняет присваивание _result из result. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 223–225

```
224 Записывает в _result значение result
```

<a id="sym-770046"></a>

## HdNullBufferSource::GetName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferSource.h, строка 237 · prototype

```
HD_API TfToken const & HdNullBufferSource::GetName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770047"></a>

## HdNullBufferSource::GetData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferSource.h, строка 239 · prototype

```
HD_API void const * HdNullBufferSource::GetData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770048"></a>

## HdNullBufferSource::ComputeHash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferSource.h, строка 241 · prototype

```
HD_API size_t HdNullBufferSource::ComputeHash() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770049"></a>

## HdNullBufferSource::GetNumElements

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferSource.h, строка 243 · prototype

```
HD_API size_t HdNullBufferSource::GetNumElements() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770050"></a>

## HdNullBufferSource::GetTupleType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferSource.h, строка 245 · prototype

```
HD_API HdTupleType HdNullBufferSource::GetTupleType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770051"></a>

## HdNullBufferSource::GetBufferSpecs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferSource.h, строка 247 · prototype

```
HD_API void HdNullBufferSource::GetBufferSpecs(HdBufferSpecVector * specs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-770052"></a>

## HdBufferSpec::HdBufferSpec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferSpec.h, строка 38 · function

```
HdBufferSpec::HdBufferSpec(TfToken const & name,HdTupleType tupleType)
```

AST · строки 38–39

```
38 Инициализирует — : name(name), tupleType(tupleType)
39 Пустое тело функции.
```

<a id="sym-770053"></a>

## HdBufferSpec::GetBufferSpecs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferSpec.h, строка 43 · function

```
void HdBufferSpec::GetBufferSpecs(T const & sources,HdBufferSpecVector * bufferSpecs)
```

AST · строки 43–50

```
45 Перебор — for (auto const &src : sources)
46   Если (src->IsValid())
47     Вызывает src->GetBufferSpecs(bufferSpecs)
```

<a id="sym-770054"></a>

## HdBufferSpec::IsSubset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferSpec.h, строка 55 · prototype

```
HD_API bool HdBufferSpec::IsSubset(HdBufferSpecVector const & subset,HdBufferSpecVector const & superset)
```

Реализация для этой записи пока не установлена.

<a id="sym-770055"></a>

## HdBufferSpec::ComputeUnion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferSpec.h, строка 63 · prototype

```
HD_API HdBufferSpecVector HdBufferSpec::ComputeUnion(HdBufferSpecVector const & spec1,HdBufferSpecVector const & spec2)
```

Реализация для этой записи пока не установлена.

<a id="sym-770056"></a>

## HdBufferSpec::ComputeDifference

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferSpec.h, строка 70 · prototype

```
HD_API HdBufferSpecVector HdBufferSpec::ComputeDifference(HdBufferSpecVector const & spec1,HdBufferSpecVector const & spec2)
```

Реализация для этой записи пока не установлена.

<a id="sym-770057"></a>

## HdBufferSpec::Dump

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferSpec.h, строка 75 · prototype

```
HD_API void HdBufferSpec::Dump(HdBufferSpecVector const & specs)
```

Реализация для этой записи пока не установлена.

<a id="sym-770058"></a>

## HdBufferSpec::Hash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferSpec.h, строка 79 · prototype

```
HD_API size_t HdBufferSpec::Hash() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770059"></a>

## HdBufferSpec::HashFunctor::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferSpec.h, строка 83 · function

```
size_t HdBufferSpec::HashFunctor::operator ()(HdBufferSpec const & spec) const
```

Возвращает результат spec.Hash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–85

```
84 Возвращает spec.Hash()
```

<a id="sym-770060"></a>

## HdBufferSpec::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferSpec.h, строка 89 · function

```
bool HdBufferSpec::operator ==(HdBufferSpec const & other) const
```

AST · строки 89–91

```
90 Возвращает name == other.name && tupleType == other.tupleType
```

<a id="sym-770061"></a>

## HdBufferSpec::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferSpec.h, строка 92 · function

```
bool HdBufferSpec::operator !=(HdBufferSpec const & other) const
```

AST · строки 92–94

```
93 Возвращает !(*this == other)
```

<a id="sym-770062"></a>

## HdBufferSpec::operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferSpec.h, строка 97 · function

```
bool HdBufferSpec::operator <(HdBufferSpec const & other) const
```

AST · строки 97–100

```
98 Возвращает name < other.name || (name == other.name && tupleType < other.tupleType)
```

<a id="sym-770063"></a>

## TfHashAppend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferSpec.h, строка 109 · function

```
void TfHashAppend(HashState & h,HdBufferSpec const & bs)
```

Передаёт управление h.Append с аргументами bs.name, bs.tupleType. Сам вызов записан как отдельная инструкция.

AST · строки 109–112

```
111 Вызывает h.Append(bs.name, bs.tupleType)
```

<a id="sym-770064"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/builtinMaterialSchema.h, строка 38 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(HdBuiltinMaterialSchemaTokens,HD_API,HD_BUILTIN_MATERIAL_SCHEMA_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-770065"></a>

## HdBuiltinMaterialSchema::HdBuiltinMaterialSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/builtinMaterialSchema.h, строка 52 · function

```
HdBuiltinMaterialSchema::HdBuiltinMaterialSchema(HdContainerDataSourceHandle container)
```

AST · строки 52–53

```
53 Инициализирует — : HdSchema(container)
53 Пустое тело функции.
```

<a id="sym-770066"></a>

## HdBuiltinMaterialSchema::GetFromParent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/builtinMaterialSchema.h, строка 61 · prototype

```
HD_API HdBuiltinMaterialSchema HdBuiltinMaterialSchema::GetFromParent(const HdContainerDataSourceHandle & fromParentContainer)
```

Реализация для этой записи пока не установлена.

<a id="sym-770067"></a>

## HdBuiltinMaterialSchema::GetBuiltinMaterial

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/builtinMaterialSchema.h, строка 73 · prototype

```
HD_API HdBoolDataSourceHandle HdBuiltinMaterialSchema::GetBuiltinMaterial() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770068"></a>

## HdBuiltinMaterialSchema::GetSchemaToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/builtinMaterialSchema.h, строка 83 · prototype

```
HD_API const TfToken & HdBuiltinMaterialSchema::GetSchemaToken()
```

Реализация для этой записи пока не установлена.

<a id="sym-770069"></a>

## HdBuiltinMaterialSchema::GetDefaultLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/builtinMaterialSchema.h, строка 88 · prototype

```
HD_API const HdDataSourceLocator & HdBuiltinMaterialSchema::GetDefaultLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-770070"></a>

## HdBuiltinMaterialSchema::GetBuiltinMaterialLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/builtinMaterialSchema.h, строка 103 · prototype

```
HD_API const HdDataSourceLocator & HdBuiltinMaterialSchema::GetBuiltinMaterialLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-770071"></a>

## HdBuiltinMaterialSchema::BuildRetained

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/builtinMaterialSchema.h, строка 118 · prototype

```
HD_API HdContainerDataSourceHandle HdBuiltinMaterialSchema::BuildRetained(const HdBoolDataSourceHandle & builtinMaterial)
```

Реализация для этой записи пока не установлена.

<a id="sym-770072"></a>

## HdBuiltinMaterialSchema::Builder::SetBuiltinMaterial

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/builtinMaterialSchema.h, строка 132 · prototype

```
HD_API Builder & HdBuiltinMaterialSchema::Builder::SetBuiltinMaterial(const HdBoolDataSourceHandle & builtinMaterial)
```

Реализация для этой записи пока не установлена.

<a id="sym-770073"></a>

## HdBuiltinMaterialSchema::Builder::Build

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/builtinMaterialSchema.h, строка 137 · prototype

```
HD_API HdContainerDataSourceHandle HdBuiltinMaterialSchema::Builder::Build()
```

Реализация для этой записи пока не установлена.

<a id="sym-770074"></a>

## TF_DECLARE_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cachingSceneIndex.h, строка 21 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_REF_PTRS(HdCachingSceneIndex)
```

[Одноимённые определения макроса](macros.md#macro-1865)

<a id="sym-770075"></a>

## HdCachingSceneIndex::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cachingSceneIndex.h, строка 33 · function

```
HdCachingSceneIndexRefPtr HdCachingSceneIndex::New(HdSceneIndexBaseRefPtr const & inputScene)
```

AST · строки 33–37

```
35 Возвращает TfCreateRefPtr( new HdCachingSceneIndex(inputScene))
```

<a id="sym-770076"></a>

## HdCachingSceneIndex::~HdCachingSceneIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cachingSceneIndex.h, строка 40 · prototype

```
HD_API HdCachingSceneIndex::~HdCachingSceneIndex()
```

Реализация для этой записи пока не установлена.

<a id="sym-770077"></a>

## HdCachingSceneIndex::GetPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cachingSceneIndex.h, строка 43 · prototype

```
HD_API HdSceneIndexPrim HdCachingSceneIndex::GetPrim(const SdfPath & primPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-770078"></a>

## HdCachingSceneIndex::GetChildPrimPaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cachingSceneIndex.h, строка 46 · prototype

```
HD_API SdfPathVector HdCachingSceneIndex::GetChildPrimPaths(const SdfPath & primPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-770079"></a>

## HdCachingSceneIndex::HdCachingSceneIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cachingSceneIndex.h, строка 51 · prototype

```
HD_API HdCachingSceneIndex::HdCachingSceneIndex(HdSceneIndexBaseRefPtr const & inputScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-770080"></a>

## HdCachingSceneIndex::_PrimsAdded

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cachingSceneIndex.h, строка 54 · prototype

```
void HdCachingSceneIndex::_PrimsAdded(const HdSceneIndexBase & sender,const HdSceneIndexObserver::AddedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-770081"></a>

## HdCachingSceneIndex::_PrimsRemoved

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cachingSceneIndex.h, строка 58 · prototype

```
void HdCachingSceneIndex::_PrimsRemoved(const HdSceneIndexBase & sender,const HdSceneIndexObserver::RemovedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-770082"></a>

## HdCachingSceneIndex::_PrimsDirtied

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cachingSceneIndex.h, строка 62 · prototype

```
void HdCachingSceneIndex::_PrimsDirtied(const HdSceneIndexBase & sender,const HdSceneIndexObserver::DirtiedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-770083"></a>

## HdCachingSceneIndex::_ConsolidateRecentPrims

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cachingSceneIndex.h, строка 70 · prototype

```
void HdCachingSceneIndex::_ConsolidateRecentPrims()
```

Комментарий исходника

```
Consolidate _recentPrims into _prims.
```

<a id="sym-770084"></a>

## HdCachingSceneIndex::_ConsolidateRecentChildPaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cachingSceneIndex.h, строка 73 · prototype

```
void HdCachingSceneIndex::_ConsolidateRecentChildPaths()
```

Комментарий исходника

```
Consolidate _recentChildPaths into _childPaths.
```

<a id="sym-770085"></a>

## HdCachingSceneIndex::_ConsolidateRecent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cachingSceneIndex.h, строка 76 · prototype

```
void HdCachingSceneIndex::_ConsolidateRecent()
```

Комментарий исходника

```
Consolidate both.
```

<a id="sym-770086"></a>

## HdCachingSceneIndex::_PathHashCompare::equal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cachingSceneIndex.h, строка 79 · function

```
bool HdCachingSceneIndex::_PathHashCompare::equal(const SdfPath & a,const SdfPath & b)
```

Результат определяет оператор == для левого операнда a и правого операнда b.

AST · строки 79–81

```
80 Возвращает a == b
```

<a id="sym-770087"></a>

## HdCachingSceneIndex::_PathHashCompare::hash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cachingSceneIndex.h, строка 82 · function

```
size_t HdCachingSceneIndex::_PathHashCompare::hash(const SdfPath & path)
```

Возвращает результат hash_value с аргументами path. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–84

```
83 Возвращает hash_value(path)
```

<a id="sym-770088"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/camera.h, строка 82 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(HdCameraTokens,HD_API,HD_CAMERA_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-770089"></a>

## HdCamera::HdCamera

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/camera.h, строка 97 · prototype

```
HD_API HdCamera::HdCamera(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-770090"></a>

## HdCamera::~HdCamera

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/camera.h, строка 99 · prototype

```
HD_API HdCamera::~HdCamera()
```

Реализация для этой записи пока не установлена.

<a id="sym-770091"></a>

## HdCamera::Sync

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/camera.h, строка 126 · prototype

```
HD_API void HdCamera::Sync(HdSceneDelegate * sceneDelegate,HdRenderParam * renderParam,HdDirtyBits * dirtyBits)
```

Реализация для этой записи пока не установлена.

<a id="sym-770092"></a>

## HdCamera::GetInitialDirtyBitsMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/camera.h, строка 135 · prototype

```
HD_API HdDirtyBits HdCamera::GetInitialDirtyBitsMask() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770093"></a>

## HdCamera::GetTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/camera.h, строка 142 · function

```
GfMatrix4d const & HdCamera::GetTransform() const
```

Границы Ctags · строки 142–144

```
143 Возвращает _transform
```

<a id="sym-770094"></a>

## HdCamera::GetProjection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/camera.h, строка 147 · function

```
Projection HdCamera::GetProjection() const
```

AST · строки 147–149

```
148 Возвращает _projection
```

<a id="sym-770095"></a>

## HdCamera::GetHorizontalAperture

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/camera.h, строка 152 · function

```
float HdCamera::GetHorizontalAperture() const
```

AST · строки 152–154

```
153 Возвращает _horizontalAperture
```

<a id="sym-770096"></a>

## HdCamera::GetVerticalAperture

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/camera.h, строка 157 · function

```
float HdCamera::GetVerticalAperture() const
```

AST · строки 157–159

```
158 Возвращает _verticalAperture
```

<a id="sym-770097"></a>

## HdCamera::GetHorizontalApertureOffset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/camera.h, строка 162 · function

```
float HdCamera::GetHorizontalApertureOffset() const
```

AST · строки 162–164

```
163 Возвращает _horizontalApertureOffset
```

<a id="sym-770098"></a>

## HdCamera::GetVerticalApertureOffset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/camera.h, строка 167 · function

```
float HdCamera::GetVerticalApertureOffset() const
```

AST · строки 167–169

```
168 Возвращает _verticalApertureOffset
```

<a id="sym-770099"></a>

## HdCamera::GetFocalLength

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/camera.h, строка 172 · function

```
float HdCamera::GetFocalLength() const
```

AST · строки 172–174

```
173 Возвращает _focalLength
```

<a id="sym-770100"></a>

## HdCamera::GetClippingRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/camera.h, строка 177 · function

```
GfRange1f const & HdCamera::GetClippingRange() const
```

Границы Ctags · строки 177–179

```
178 Возвращает _clippingRange
```

<a id="sym-770101"></a>

## HdCamera::GetClipPlanes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/camera.h, строка 182 · function

```
std::vector<GfVec4d> const & HdCamera::GetClipPlanes() const
```

Границы Ctags · строки 182–184

```
183 Возвращает _clipPlanes
```

<a id="sym-770102"></a>

## HdCamera::GetFStop

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/camera.h, строка 187 · function

```
float HdCamera::GetFStop() const
```

AST · строки 187–189

```
188 Возвращает _fStop
```

<a id="sym-770103"></a>

## HdCamera::GetFocusDistance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/camera.h, строка 192 · function

```
float HdCamera::GetFocusDistance() const
```

AST · строки 192–194

```
193 Возвращает _focusDistance
```

<a id="sym-770104"></a>

## HdCamera::GetFocusOn

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/camera.h, строка 196 · function

```
bool HdCamera::GetFocusOn() const
```

AST · строки 196–198

```
197 Возвращает _focusOn
```

<a id="sym-770105"></a>

## HdCamera::GetDofAspect

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/camera.h, строка 200 · function

```
float HdCamera::GetDofAspect() const
```

AST · строки 200–202

```
201 Возвращает _dofAspect
```

<a id="sym-770106"></a>

## HdCamera::GetSplitDiopterCount

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/camera.h, строка 204 · function

```
int HdCamera::GetSplitDiopterCount() const
```

AST · строки 204–206

```
205 Возвращает _splitDiopterCount
```

<a id="sym-770107"></a>

## HdCamera::GetSplitDiopterAngle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/camera.h, строка 208 · function

```
float HdCamera::GetSplitDiopterAngle() const
```

AST · строки 208–210

```
209 Возвращает _splitDiopterAngle
```

<a id="sym-770108"></a>

## HdCamera::GetSplitDiopterOffset1

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/camera.h, строка 212 · function

```
float HdCamera::GetSplitDiopterOffset1() const
```

AST · строки 212–214

```
213 Возвращает _splitDiopterOffset1
```

<a id="sym-770109"></a>

## HdCamera::GetSplitDiopterWidth1

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/camera.h, строка 216 · function

```
float HdCamera::GetSplitDiopterWidth1() const
```

AST · строки 216–218

```
217 Возвращает _splitDiopterWidth1
```

<a id="sym-770110"></a>

## HdCamera::GetSplitDiopterFocusDistance1

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/camera.h, строка 220 · function

```
float HdCamera::GetSplitDiopterFocusDistance1() const
```

AST · строки 220–222

```
221 Возвращает _splitDiopterFocusDistance1
```

<a id="sym-770111"></a>

## HdCamera::GetSplitDiopterOffset2

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/camera.h, строка 224 · function

```
float HdCamera::GetSplitDiopterOffset2() const
```

AST · строки 224–226

```
225 Возвращает _splitDiopterOffset2
```

<a id="sym-770112"></a>

## HdCamera::GetSplitDiopterWidth2

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/camera.h, строка 228 · function

```
float HdCamera::GetSplitDiopterWidth2() const
```

AST · строки 228–230

```
229 Возвращает _splitDiopterWidth2
```

<a id="sym-770113"></a>

## HdCamera::GetSplitDiopterFocusDistance2

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/camera.h, строка 232 · function

```
float HdCamera::GetSplitDiopterFocusDistance2() const
```

AST · строки 232–234

```
233 Возвращает _splitDiopterFocusDistance2
```

<a id="sym-770114"></a>

## HdCamera::GetShutterOpen

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/camera.h, строка 236 · function

```
double HdCamera::GetShutterOpen() const
```

AST · строки 236–238

```
237 Возвращает _shutterOpen
```

<a id="sym-770115"></a>

## HdCamera::GetShutterClose

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/camera.h, строка 240 · function

```
double HdCamera::GetShutterClose() const
```

AST · строки 240–242

```
241 Возвращает _shutterClose
```

<a id="sym-770116"></a>

## HdCamera::GetExposure

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/camera.h, строка 251 · function

```
float HdCamera::GetExposure() const
```

AST · строки 251–253

```
252 Возвращает _exposure
```

<a id="sym-770117"></a>

## HdCamera::GetLinearExposureScale

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/camera.h, строка 260 · function

```
float HdCamera::GetLinearExposureScale() const
```

AST · строки 260–262

```
261 Возвращает _linearExposureScale
```

<a id="sym-770118"></a>

## HdCamera::GetLensDistortionType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/camera.h, строка 264 · function

```
TfToken HdCamera::GetLensDistortionType() const
```

AST · строки 264–266

```
265 Возвращает _lensDistortionType
```

<a id="sym-770119"></a>

## HdCamera::GetLensDistortionK1

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/camera.h, строка 268 · function

```
float HdCamera::GetLensDistortionK1() const
```

AST · строки 268–270

```
269 Возвращает _lensDistortionK1
```

<a id="sym-770120"></a>

## HdCamera::GetLensDistortionK2

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/camera.h, строка 272 · function

```
float HdCamera::GetLensDistortionK2() const
```

AST · строки 272–274

```
273 Возвращает _lensDistortionK2
```

<a id="sym-770121"></a>

## HdCamera::GetLensDistortionCenter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/camera.h, строка 276 · function

```
const GfVec2f & HdCamera::GetLensDistortionCenter() const
```

Границы Ctags · строки 276–278

```
277 Возвращает _lensDistortionCenter
```

<a id="sym-770122"></a>

## HdCamera::GetLensDistortionAnaSq

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/camera.h, строка 280 · function

```
float HdCamera::GetLensDistortionAnaSq() const
```

AST · строки 280–282

```
281 Возвращает _lensDistortionAnaSq
```

<a id="sym-770123"></a>

## HdCamera::GetLensDistortionAsym

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/camera.h, строка 284 · function

```
const GfVec2f & HdCamera::GetLensDistortionAsym() const
```

Границы Ctags · строки 284–286

```
285 Возвращает _lensDistortionAsym
```

<a id="sym-770124"></a>

## HdCamera::GetLensDistortionScale

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/camera.h, строка 288 · function

```
float HdCamera::GetLensDistortionScale() const
```

AST · строки 288–290

```
289 Возвращает _lensDistortionScale
```

<a id="sym-770125"></a>

## HdCamera::GetLensDistortionIor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/camera.h, строка 292 · function

```
float HdCamera::GetLensDistortionIor() const
```

AST · строки 292–294

```
293 Возвращает _lensDistortionIor
```

<a id="sym-770126"></a>

## HdCamera::GetWindowPolicy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/camera.h, строка 298 · function

```
const CameraUtilConformWindowPolicy & HdCamera::GetWindowPolicy() const
```

Границы Ctags · строки 298–300

```
299 Возвращает _windowPolicy
```

<a id="sym-770127"></a>

## HdCamera::ComputeProjectionMatrix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/camera.h, строка 309 · prototype

```
HD_API GfMatrix4d HdCamera::ComputeProjectionMatrix() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770128"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cameraSchema.h, строка 66 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(HdCameraSchemaTokens,HD_API,HD_CAMERA_SCHEMA_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-770129"></a>

## HdCameraSchema::HdCameraSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cameraSchema.h, строка 80 · function

```
HdCameraSchema::HdCameraSchema(HdContainerDataSourceHandle container)
```

AST · строки 80–81

```
81 Инициализирует — : HdSchema(container)
81 Пустое тело функции.
```

<a id="sym-770130"></a>

## HdCameraSchema::GetFromParent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cameraSchema.h, строка 89 · prototype

```
HD_API HdCameraSchema HdCameraSchema::GetFromParent(const HdContainerDataSourceHandle & fromParentContainer)
```

Реализация для этой записи пока не установлена.

<a id="sym-770131"></a>

## HdCameraSchema::GetProjection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cameraSchema.h, строка 101 · prototype

```
HD_API HdTokenDataSourceHandle HdCameraSchema::GetProjection() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770132"></a>

## HdCameraSchema::GetHorizontalAperture

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cameraSchema.h, строка 104 · prototype

```
HD_API HdFloatDataSourceHandle HdCameraSchema::GetHorizontalAperture() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770133"></a>

## HdCameraSchema::GetVerticalAperture

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cameraSchema.h, строка 107 · prototype

```
HD_API HdFloatDataSourceHandle HdCameraSchema::GetVerticalAperture() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770134"></a>

## HdCameraSchema::GetHorizontalApertureOffset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cameraSchema.h, строка 110 · prototype

```
HD_API HdFloatDataSourceHandle HdCameraSchema::GetHorizontalApertureOffset() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770135"></a>

## HdCameraSchema::GetVerticalApertureOffset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cameraSchema.h, строка 113 · prototype

```
HD_API HdFloatDataSourceHandle HdCameraSchema::GetVerticalApertureOffset() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770136"></a>

## HdCameraSchema::GetFocalLength

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cameraSchema.h, строка 116 · prototype

```
HD_API HdFloatDataSourceHandle HdCameraSchema::GetFocalLength() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770137"></a>

## HdCameraSchema::GetClippingRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cameraSchema.h, строка 119 · prototype

```
HD_API HdVec2fDataSourceHandle HdCameraSchema::GetClippingRange() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770138"></a>

## HdCameraSchema::GetClippingPlanes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cameraSchema.h, строка 122 · prototype

```
HD_API HdVec4dArrayDataSourceHandle HdCameraSchema::GetClippingPlanes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770139"></a>

## HdCameraSchema::GetFStop

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cameraSchema.h, строка 125 · prototype

```
HD_API HdFloatDataSourceHandle HdCameraSchema::GetFStop() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770140"></a>

## HdCameraSchema::GetFocusDistance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cameraSchema.h, строка 128 · prototype

```
HD_API HdFloatDataSourceHandle HdCameraSchema::GetFocusDistance() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770141"></a>

## HdCameraSchema::GetShutterOpen

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cameraSchema.h, строка 131 · prototype

```
HD_API HdDoubleDataSourceHandle HdCameraSchema::GetShutterOpen() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770142"></a>

## HdCameraSchema::GetShutterClose

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cameraSchema.h, строка 134 · prototype

```
HD_API HdDoubleDataSourceHandle HdCameraSchema::GetShutterClose() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770143"></a>

## HdCameraSchema::GetExposure

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cameraSchema.h, строка 137 · prototype

```
HD_API HdFloatDataSourceHandle HdCameraSchema::GetExposure() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770144"></a>

## HdCameraSchema::GetExposureTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cameraSchema.h, строка 140 · prototype

```
HD_API HdFloatDataSourceHandle HdCameraSchema::GetExposureTime() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770145"></a>

## HdCameraSchema::GetExposureIso

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cameraSchema.h, строка 143 · prototype

```
HD_API HdFloatDataSourceHandle HdCameraSchema::GetExposureIso() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770146"></a>

## HdCameraSchema::GetExposureFStop

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cameraSchema.h, строка 146 · prototype

```
HD_API HdFloatDataSourceHandle HdCameraSchema::GetExposureFStop() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770147"></a>

## HdCameraSchema::GetExposureResponsivity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cameraSchema.h, строка 149 · prototype

```
HD_API HdFloatDataSourceHandle HdCameraSchema::GetExposureResponsivity() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770148"></a>

## HdCameraSchema::GetLinearExposureScale

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cameraSchema.h, строка 152 · prototype

```
HD_API HdFloatDataSourceHandle HdCameraSchema::GetLinearExposureScale() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770149"></a>

## HdCameraSchema::GetFocusOn

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cameraSchema.h, строка 155 · prototype

```
HD_API HdBoolDataSourceHandle HdCameraSchema::GetFocusOn() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770150"></a>

## HdCameraSchema::GetDofAspect

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cameraSchema.h, строка 158 · prototype

```
HD_API HdFloatDataSourceHandle HdCameraSchema::GetDofAspect() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770151"></a>

## HdCameraSchema::GetSplitDiopter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cameraSchema.h, строка 161 · prototype

```
HD_API HdSplitDiopterSchema HdCameraSchema::GetSplitDiopter() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770152"></a>

## HdCameraSchema::GetLensDistortion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cameraSchema.h, строка 164 · prototype

```
HD_API HdLensDistortionSchema HdCameraSchema::GetLensDistortion() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770153"></a>

## HdCameraSchema::GetNamespacedProperties

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cameraSchema.h, строка 167 · prototype

```
HD_API HdSampledDataSourceContainerContainerSchema HdCameraSchema::GetNamespacedProperties() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770154"></a>

## HdCameraSchema::GetSchemaToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cameraSchema.h, строка 177 · prototype

```
HD_API const TfToken & HdCameraSchema::GetSchemaToken()
```

Реализация для этой записи пока не установлена.

<a id="sym-770155"></a>

## HdCameraSchema::GetDefaultLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cameraSchema.h, строка 182 · prototype

```
HD_API const HdDataSourceLocator & HdCameraSchema::GetDefaultLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-770156"></a>

## HdCameraSchema::GetShutterOpenLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cameraSchema.h, строка 197 · prototype

```
HD_API const HdDataSourceLocator & HdCameraSchema::GetShutterOpenLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-770157"></a>

## HdCameraSchema::GetShutterCloseLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cameraSchema.h, строка 201 · prototype

```
HD_API const HdDataSourceLocator & HdCameraSchema::GetShutterCloseLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-770158"></a>

## HdCameraSchema::GetExposureLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cameraSchema.h, строка 205 · prototype

```
HD_API const HdDataSourceLocator & HdCameraSchema::GetExposureLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-770159"></a>

## HdCameraSchema::GetExposureTimeLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cameraSchema.h, строка 209 · prototype

```
HD_API const HdDataSourceLocator & HdCameraSchema::GetExposureTimeLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-770160"></a>

## HdCameraSchema::GetExposureIsoLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cameraSchema.h, строка 213 · prototype

```
HD_API const HdDataSourceLocator & HdCameraSchema::GetExposureIsoLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-770161"></a>

## HdCameraSchema::GetExposureFStopLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cameraSchema.h, строка 217 · prototype

```
HD_API const HdDataSourceLocator & HdCameraSchema::GetExposureFStopLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-770162"></a>

## HdCameraSchema::GetExposureResponsivityLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cameraSchema.h, строка 221 · prototype

```
HD_API const HdDataSourceLocator & HdCameraSchema::GetExposureResponsivityLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-770163"></a>

## HdCameraSchema::GetLinearExposureScaleLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cameraSchema.h, строка 225 · prototype

```
HD_API const HdDataSourceLocator & HdCameraSchema::GetLinearExposureScaleLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-770164"></a>

## HdCameraSchema::GetNamespacedPropertiesLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cameraSchema.h, строка 229 · prototype

```
HD_API const HdDataSourceLocator & HdCameraSchema::GetNamespacedPropertiesLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-770165"></a>

## HdCameraSchema::BuildRetained

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cameraSchema.h, строка 244 · prototype

```
HD_API HdContainerDataSourceHandle HdCameraSchema::BuildRetained(const HdTokenDataSourceHandle & projection,const HdFloatDataSourceHandle & horizontalAperture,const HdFloatDataSourceHandle & verticalAperture,const HdFloatDataSourceHandle & horizontalApertureOffset,const HdFloatDataSourceHandle & verticalApertureOffset,const HdFloatDataSourceHandle & focalLength,const HdVec2fDataSourceHandle & clippingRange,const HdVec4dArrayDataSourceHandle & clippingPlanes,const HdFloatDataSourceHandle & fStop,const HdFloatDataSourceHandle & focusDistance,const HdDoubleDataSourceHandle & shutterOpen,const HdDoubleDataSourceHandle & shutterClose,const HdFloatDataSourceHandle & exposure,const HdFloatDataSourceHandle & exposureTime,const HdFloatDataSourceHandle & exposureIso,const HdFloatDataSourceHandle & exposureFStop,const HdFloatDataSourceHandle & exposureResponsivity,const HdFloatDataSourceHandle & linearExposureScale,const HdBoolDataSourceHandle & focusOn,const HdFloatDataSourceHandle & dofAspect,const HdContainerDataSourceHandle & splitDiopter,const HdContainerDataSourceHandle & lensDistortion,const HdContainerDataSourceHandle & namespacedProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-770166"></a>

## HdCameraSchema::Builder::SetProjection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cameraSchema.h, строка 280 · prototype

```
HD_API Builder & HdCameraSchema::Builder::SetProjection(const HdTokenDataSourceHandle & projection)
```

Реализация для этой записи пока не установлена.

<a id="sym-770167"></a>

## HdCameraSchema::Builder::SetHorizontalAperture

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cameraSchema.h, строка 283 · prototype

```
HD_API Builder & HdCameraSchema::Builder::SetHorizontalAperture(const HdFloatDataSourceHandle & horizontalAperture)
```

Реализация для этой записи пока не установлена.

<a id="sym-770168"></a>

## HdCameraSchema::Builder::SetVerticalAperture

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cameraSchema.h, строка 286 · prototype

```
HD_API Builder & HdCameraSchema::Builder::SetVerticalAperture(const HdFloatDataSourceHandle & verticalAperture)
```

Реализация для этой записи пока не установлена.

<a id="sym-770169"></a>

## HdCameraSchema::Builder::SetHorizontalApertureOffset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cameraSchema.h, строка 289 · prototype

```
HD_API Builder & HdCameraSchema::Builder::SetHorizontalApertureOffset(const HdFloatDataSourceHandle & horizontalApertureOffset)
```

Реализация для этой записи пока не установлена.

<a id="sym-770170"></a>

## HdCameraSchema::Builder::SetVerticalApertureOffset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cameraSchema.h, строка 292 · prototype

```
HD_API Builder & HdCameraSchema::Builder::SetVerticalApertureOffset(const HdFloatDataSourceHandle & verticalApertureOffset)
```

Реализация для этой записи пока не установлена.

<a id="sym-770171"></a>

## HdCameraSchema::Builder::SetFocalLength

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cameraSchema.h, строка 295 · prototype

```
HD_API Builder & HdCameraSchema::Builder::SetFocalLength(const HdFloatDataSourceHandle & focalLength)
```

Реализация для этой записи пока не установлена.

<a id="sym-770172"></a>

## HdCameraSchema::Builder::SetClippingRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cameraSchema.h, строка 298 · prototype

```
HD_API Builder & HdCameraSchema::Builder::SetClippingRange(const HdVec2fDataSourceHandle & clippingRange)
```

Реализация для этой записи пока не установлена.

<a id="sym-770173"></a>

## HdCameraSchema::Builder::SetClippingPlanes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cameraSchema.h, строка 301 · prototype

```
HD_API Builder & HdCameraSchema::Builder::SetClippingPlanes(const HdVec4dArrayDataSourceHandle & clippingPlanes)
```

Реализация для этой записи пока не установлена.

<a id="sym-770174"></a>

## HdCameraSchema::Builder::SetFStop

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cameraSchema.h, строка 304 · prototype

```
HD_API Builder & HdCameraSchema::Builder::SetFStop(const HdFloatDataSourceHandle & fStop)
```

Реализация для этой записи пока не установлена.

<a id="sym-770175"></a>

## HdCameraSchema::Builder::SetFocusDistance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cameraSchema.h, строка 307 · prototype

```
HD_API Builder & HdCameraSchema::Builder::SetFocusDistance(const HdFloatDataSourceHandle & focusDistance)
```

Реализация для этой записи пока не установлена.

<a id="sym-770176"></a>

## HdCameraSchema::Builder::SetShutterOpen

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cameraSchema.h, строка 310 · prototype

```
HD_API Builder & HdCameraSchema::Builder::SetShutterOpen(const HdDoubleDataSourceHandle & shutterOpen)
```

Реализация для этой записи пока не установлена.

<a id="sym-770177"></a>

## HdCameraSchema::Builder::SetShutterClose

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cameraSchema.h, строка 313 · prototype

```
HD_API Builder & HdCameraSchema::Builder::SetShutterClose(const HdDoubleDataSourceHandle & shutterClose)
```

Реализация для этой записи пока не установлена.

<a id="sym-770178"></a>

## HdCameraSchema::Builder::SetExposure

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cameraSchema.h, строка 316 · prototype

```
HD_API Builder & HdCameraSchema::Builder::SetExposure(const HdFloatDataSourceHandle & exposure)
```

Реализация для этой записи пока не установлена.

<a id="sym-770179"></a>

## HdCameraSchema::Builder::SetExposureTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cameraSchema.h, строка 319 · prototype

```
HD_API Builder & HdCameraSchema::Builder::SetExposureTime(const HdFloatDataSourceHandle & exposureTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-770180"></a>

## HdCameraSchema::Builder::SetExposureIso

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cameraSchema.h, строка 322 · prototype

```
HD_API Builder & HdCameraSchema::Builder::SetExposureIso(const HdFloatDataSourceHandle & exposureIso)
```

Реализация для этой записи пока не установлена.

<a id="sym-770181"></a>

## HdCameraSchema::Builder::SetExposureFStop

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cameraSchema.h, строка 325 · prototype

```
HD_API Builder & HdCameraSchema::Builder::SetExposureFStop(const HdFloatDataSourceHandle & exposureFStop)
```

Реализация для этой записи пока не установлена.

<a id="sym-770182"></a>

## HdCameraSchema::Builder::SetExposureResponsivity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cameraSchema.h, строка 328 · prototype

```
HD_API Builder & HdCameraSchema::Builder::SetExposureResponsivity(const HdFloatDataSourceHandle & exposureResponsivity)
```

Реализация для этой записи пока не установлена.

<a id="sym-770183"></a>

## HdCameraSchema::Builder::SetLinearExposureScale

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cameraSchema.h, строка 331 · prototype

```
HD_API Builder & HdCameraSchema::Builder::SetLinearExposureScale(const HdFloatDataSourceHandle & linearExposureScale)
```

Реализация для этой записи пока не установлена.

<a id="sym-770184"></a>

## HdCameraSchema::Builder::SetFocusOn

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cameraSchema.h, строка 334 · prototype

```
HD_API Builder & HdCameraSchema::Builder::SetFocusOn(const HdBoolDataSourceHandle & focusOn)
```

Реализация для этой записи пока не установлена.

<a id="sym-770185"></a>

## HdCameraSchema::Builder::SetDofAspect

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cameraSchema.h, строка 337 · prototype

```
HD_API Builder & HdCameraSchema::Builder::SetDofAspect(const HdFloatDataSourceHandle & dofAspect)
```

Реализация для этой записи пока не установлена.

<a id="sym-770186"></a>

## HdCameraSchema::Builder::SetSplitDiopter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cameraSchema.h, строка 340 · prototype

```
HD_API Builder & HdCameraSchema::Builder::SetSplitDiopter(const HdContainerDataSourceHandle & splitDiopter)
```

Реализация для этой записи пока не установлена.

<a id="sym-770187"></a>

## HdCameraSchema::Builder::SetLensDistortion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cameraSchema.h, строка 343 · prototype

```
HD_API Builder & HdCameraSchema::Builder::SetLensDistortion(const HdContainerDataSourceHandle & lensDistortion)
```

Реализация для этой записи пока не установлена.

<a id="sym-770188"></a>

## HdCameraSchema::Builder::SetNamespacedProperties

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cameraSchema.h, строка 346 · prototype

```
HD_API Builder & HdCameraSchema::Builder::SetNamespacedProperties(const HdContainerDataSourceHandle & namespacedProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-770189"></a>

## HdCameraSchema::Builder::Build

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cameraSchema.h, строка 351 · prototype

```
HD_API HdContainerDataSourceHandle HdCameraSchema::Builder::Build()
```

Реализация для этой записи пока не установлена.

<a id="sym-770190"></a>

## HdCameraSchema::BuildProjectionDataSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cameraSchema.h, строка 387 · prototype

```
HD_API HdTokenDataSourceHandle HdCameraSchema::BuildProjectionDataSource(const TfToken & projection)
```

Реализация для этой записи пока не установлена.

<a id="sym-770191"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/capsuleSchema.h, строка 46 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(HdCapsuleSchemaTokens,HD_API,HD_CAPSULE_SCHEMA_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-770192"></a>

## HdCapsuleSchema::HdCapsuleSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/capsuleSchema.h, строка 60 · function

```
HdCapsuleSchema::HdCapsuleSchema(HdContainerDataSourceHandle container)
```

AST · строки 60–61

```
61 Инициализирует — : HdSchema(container)
61 Пустое тело функции.
```

<a id="sym-770193"></a>

## HdCapsuleSchema::GetFromParent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/capsuleSchema.h, строка 69 · prototype

```
HD_API HdCapsuleSchema HdCapsuleSchema::GetFromParent(const HdContainerDataSourceHandle & fromParentContainer)
```

Реализация для этой записи пока не установлена.

<a id="sym-770194"></a>

## HdCapsuleSchema::GetHeight

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/capsuleSchema.h, строка 81 · prototype

```
HD_API HdDoubleDataSourceHandle HdCapsuleSchema::GetHeight() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770195"></a>

## HdCapsuleSchema::GetRadius

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/capsuleSchema.h, строка 87 · prototype

```
HD_API HdDoubleDataSourceHandle HdCapsuleSchema::GetRadius() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770196"></a>

## HdCapsuleSchema::GetRadiusTop

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/capsuleSchema.h, строка 90 · prototype

```
HD_API HdDoubleDataSourceHandle HdCapsuleSchema::GetRadiusTop() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770197"></a>

## HdCapsuleSchema::GetRadiusBottom

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/capsuleSchema.h, строка 93 · prototype

```
HD_API HdDoubleDataSourceHandle HdCapsuleSchema::GetRadiusBottom() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770198"></a>

## HdCapsuleSchema::GetAxis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/capsuleSchema.h, строка 96 · prototype

```
HD_API HdTokenDataSourceHandle HdCapsuleSchema::GetAxis() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770199"></a>

## HdCapsuleSchema::GetSchemaToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/capsuleSchema.h, строка 106 · prototype

```
HD_API const TfToken & HdCapsuleSchema::GetSchemaToken()
```

Реализация для этой записи пока не установлена.

<a id="sym-770200"></a>

## HdCapsuleSchema::GetDefaultLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/capsuleSchema.h, строка 111 · prototype

```
HD_API const HdDataSourceLocator & HdCapsuleSchema::GetDefaultLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-770201"></a>

## HdCapsuleSchema::BuildRetained

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/capsuleSchema.h, строка 127 · prototype

```
HD_API HdContainerDataSourceHandle HdCapsuleSchema::BuildRetained(const HdDoubleDataSourceHandle & height,const HdDoubleDataSourceHandle & radius,const HdDoubleDataSourceHandle & radiusTop,const HdDoubleDataSourceHandle & radiusBottom,const HdTokenDataSourceHandle & axis)
```

Реализация для этой записи пока не установлена.

<a id="sym-770202"></a>

## HdCapsuleSchema::Builder::SetHeight

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/capsuleSchema.h, строка 145 · prototype

```
HD_API Builder & HdCapsuleSchema::Builder::SetHeight(const HdDoubleDataSourceHandle & height)
```

Реализация для этой записи пока не установлена.

<a id="sym-770203"></a>

## HdCapsuleSchema::Builder::SetRadius

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/capsuleSchema.h, строка 148 · prototype

```
HD_API Builder & HdCapsuleSchema::Builder::SetRadius(const HdDoubleDataSourceHandle & radius)
```

Реализация для этой записи пока не установлена.

<a id="sym-770204"></a>

## HdCapsuleSchema::Builder::SetRadiusTop

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/capsuleSchema.h, строка 151 · prototype

```
HD_API Builder & HdCapsuleSchema::Builder::SetRadiusTop(const HdDoubleDataSourceHandle & radiusTop)
```

Реализация для этой записи пока не установлена.

<a id="sym-770205"></a>

## HdCapsuleSchema::Builder::SetRadiusBottom

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/capsuleSchema.h, строка 154 · prototype

```
HD_API Builder & HdCapsuleSchema::Builder::SetRadiusBottom(const HdDoubleDataSourceHandle & radiusBottom)
```

Реализация для этой записи пока не установлена.

<a id="sym-770206"></a>

## HdCapsuleSchema::Builder::SetAxis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/capsuleSchema.h, строка 157 · prototype

```
HD_API Builder & HdCapsuleSchema::Builder::SetAxis(const HdTokenDataSourceHandle & axis)
```

Реализация для этой записи пока не установлена.

<a id="sym-770207"></a>

## HdCapsuleSchema::Builder::Build

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/capsuleSchema.h, строка 162 · prototype

```
HD_API HdContainerDataSourceHandle HdCapsuleSchema::Builder::Build()
```

Реализация для этой записи пока не установлена.

<a id="sym-770208"></a>

## HdCapsuleSchema::BuildAxisDataSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/capsuleSchema.h, строка 181 · prototype

```
HD_API HdTokenDataSourceHandle HdCapsuleSchema::BuildAxisDataSource(const TfToken & axis)
```

Реализация для этой записи пока не установлена.

<a id="sym-770209"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/categoriesSchema.h, строка 38 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(HdCategoriesSchemaTokens,HD_API,HD_CATEGORIES_SCHEMA_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-770210"></a>

## HdCategoriesSchema::HdCategoriesSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/categoriesSchema.h, строка 52 · function

```
HdCategoriesSchema::HdCategoriesSchema(HdContainerDataSourceHandle container)
```

AST · строки 52–53

```
53 Инициализирует — : HdSchema(container)
53 Пустое тело функции.
```

<a id="sym-770211"></a>

## HdCategoriesSchema::GetFromParent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/categoriesSchema.h, строка 61 · prototype

```
HD_API HdCategoriesSchema HdCategoriesSchema::GetFromParent(const HdContainerDataSourceHandle & fromParentContainer)
```

Реализация для этой записи пока не установлена.

<a id="sym-770212"></a>

## HdCategoriesSchema::GetIncludedCategoryNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/categoriesSchema.h, строка 68 · prototype

```
HD_API VtArray<TfToken> HdCategoriesSchema::GetIncludedCategoryNames()
```

Реализация для этой записи пока не установлена.

<a id="sym-770213"></a>

## HdCategoriesSchema::IsIncludedInCategory

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/categoriesSchema.h, строка 71 · prototype

```
HD_API bool HdCategoriesSchema::IsIncludedInCategory(const TfToken & categoryName)
```

Реализация для этой записи пока не установлена.

<a id="sym-770214"></a>

## HdCategoriesSchema::BuildRetained

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/categoriesSchema.h, строка 74 · prototype

```
HD_API HdContainerDataSourceHandle HdCategoriesSchema::BuildRetained(size_t includedNameCount,const TfToken * includedNames,size_t excludedNameCount,const TfToken * excludedNames)
```

Реализация для этой записи пока не установлена.

<a id="sym-770215"></a>

## HdCategoriesSchema::GetSchemaToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/categoriesSchema.h, строка 93 · prototype

```
HD_API const TfToken & HdCategoriesSchema::GetSchemaToken()
```

Реализация для этой записи пока не установлена.

<a id="sym-770216"></a>

## HdCategoriesSchema::GetDefaultLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/categoriesSchema.h, строка 98 · prototype

```
HD_API const HdDataSourceLocator & HdCategoriesSchema::GetDefaultLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-770217"></a>

## HdChangeTracker::HdChangeTracker

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 87 · prototype

```
HD_API HdChangeTracker::HdChangeTracker()
```

Реализация для этой записи пока не установлена.

<a id="sym-770218"></a>

## HdChangeTracker::~HdChangeTracker

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 89 · prototype

```
HD_API HdChangeTracker::~HdChangeTracker()
```

Реализация для этой записи пока не установлена.

<a id="sym-770219"></a>

## HdChangeTracker::RprimInserted

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 98 · prototype

```
HD_API void HdChangeTracker::RprimInserted(SdfPath const & id,HdDirtyBits initialDirtyState)
```

Реализация для этой записи пока не установлена.

<a id="sym-770220"></a>

## HdChangeTracker::RprimRemoved

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 102 · prototype

```
HD_API void HdChangeTracker::RprimRemoved(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-770221"></a>

## HdChangeTracker::GetRprimDirtyBits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 112 · prototype

```
HD_API HdDirtyBits HdChangeTracker::GetRprimDirtyBits(SdfPath const & id) const
```

Реализация для этой записи пока не установлена.

<a id="sym-770222"></a>

## HdChangeTracker::MarkRprimDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 117 · prototype

```
HD_API void HdChangeTracker::MarkRprimDirty(SdfPath const & id,HdDirtyBits bits=AllDirty)
```

Реализация для этой записи пока не установлена.

<a id="sym-770223"></a>

## HdChangeTracker::MarkRprimClean

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 123 · prototype

```
HD_API void HdChangeTracker::MarkRprimClean(SdfPath const & id,HdDirtyBits newBits=Clean)
```

Реализация для этой записи пока не установлена.

<a id="sym-770224"></a>

## HdChangeTracker::MarkPrimvarDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 127 · prototype

```
HD_API void HdChangeTracker::MarkPrimvarDirty(SdfPath const & id,TfToken const & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-770225"></a>

## HdChangeTracker::MarkAllRprimsDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 133 · prototype

```
HD_API void HdChangeTracker::MarkAllRprimsDirty(HdDirtyBits bits)
```

Реализация для этой записи пока не установлена.

<a id="sym-770226"></a>

## HdChangeTracker::ResetVaryingState

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 143 · prototype

```
HD_API void HdChangeTracker::ResetVaryingState()
```

Реализация для этой записи пока не установлена.

<a id="sym-770227"></a>

## HdChangeTracker::ResetRprimVaryingState

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 149 · prototype

```
HD_API void HdChangeTracker::ResetRprimVaryingState(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-770228"></a>

## HdChangeTracker::IsRprimDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 156 · prototype

```
HD_API bool HdChangeTracker::IsRprimDirty(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-770229"></a>

## HdChangeTracker::IsExtentDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 160 · prototype

```
HD_API bool HdChangeTracker::IsExtentDirty(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-770230"></a>

## HdChangeTracker::IsDisplayStyleDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 164 · prototype

```
HD_API bool HdChangeTracker::IsDisplayStyleDirty(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-770231"></a>

## HdChangeTracker::IsPrimvarDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 169 · prototype

```
HD_API bool HdChangeTracker::IsPrimvarDirty(SdfPath const & id,TfToken const & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-770232"></a>

## HdChangeTracker::IsAnyPrimvarDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 173 · prototype

```
HD_API bool HdChangeTracker::IsAnyPrimvarDirty(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-770233"></a>

## HdChangeTracker::IsTopologyDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 177 · prototype

```
HD_API bool HdChangeTracker::IsTopologyDirty(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-770234"></a>

## HdChangeTracker::IsDoubleSidedDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 181 · prototype

```
HD_API bool HdChangeTracker::IsDoubleSidedDirty(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-770235"></a>

## HdChangeTracker::IsCullStyleDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 185 · prototype

```
HD_API bool HdChangeTracker::IsCullStyleDirty(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-770236"></a>

## HdChangeTracker::IsSubdivTagsDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 189 · prototype

```
HD_API bool HdChangeTracker::IsSubdivTagsDirty(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-770237"></a>

## HdChangeTracker::IsTransformDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 193 · prototype

```
HD_API bool HdChangeTracker::IsTransformDirty(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-770238"></a>

## HdChangeTracker::IsVisibilityDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 197 · prototype

```
HD_API bool HdChangeTracker::IsVisibilityDirty(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-770239"></a>

## HdChangeTracker::IsPrimIdDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 201 · prototype

```
HD_API bool HdChangeTracker::IsPrimIdDirty(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-770240"></a>

## HdChangeTracker::IsDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 205 · function

```
bool HdChangeTracker::IsDirty(HdDirtyBits dirtyBits)
```

AST · строки 205–207

```
206 Возвращает (dirtyBits & AllDirty) != 0
```

<a id="sym-770241"></a>

## HdChangeTracker::IsClean

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 210 · function

```
bool HdChangeTracker::IsClean(HdDirtyBits dirtyBits)
```

AST · строки 210–212

```
211 Возвращает (dirtyBits & AllDirty) == 0
```

<a id="sym-770242"></a>

## HdChangeTracker::IsVarying

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 215 · function

```
bool HdChangeTracker::IsVarying(HdDirtyBits dirtyBits)
```

AST · строки 215–217

```
216 Возвращает (dirtyBits & Varying) != 0
```

<a id="sym-770243"></a>

## HdChangeTracker::IsExtentDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 221 · prototype

```
HD_API bool HdChangeTracker::IsExtentDirty(HdDirtyBits dirtyBits,SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-770244"></a>

## HdChangeTracker::IsDisplayStyleDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 225 · prototype

```
HD_API bool HdChangeTracker::IsDisplayStyleDirty(HdDirtyBits dirtyBits,SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-770245"></a>

## HdChangeTracker::IsSubdivTagsDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 229 · prototype

```
HD_API bool HdChangeTracker::IsSubdivTagsDirty(HdDirtyBits dirtyBits,SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-770246"></a>

## HdChangeTracker::IsPrimvarDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 234 · prototype

```
HD_API bool HdChangeTracker::IsPrimvarDirty(HdDirtyBits dirtyBits,SdfPath const & id,TfToken const & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-770247"></a>

## HdChangeTracker::IsAnyPrimvarDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 240 · prototype

```
HD_API bool HdChangeTracker::IsAnyPrimvarDirty(HdDirtyBits dirtyBits,SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-770248"></a>

## HdChangeTracker::IsTopologyDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 244 · prototype

```
HD_API bool HdChangeTracker::IsTopologyDirty(HdDirtyBits dirtyBits,SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-770249"></a>

## HdChangeTracker::IsDoubleSidedDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 248 · prototype

```
HD_API bool HdChangeTracker::IsDoubleSidedDirty(HdDirtyBits dirtyBits,SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-770250"></a>

## HdChangeTracker::IsCullStyleDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 252 · prototype

```
HD_API bool HdChangeTracker::IsCullStyleDirty(HdDirtyBits dirtyBits,SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-770251"></a>

## HdChangeTracker::IsTransformDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 256 · prototype

```
HD_API bool HdChangeTracker::IsTransformDirty(HdDirtyBits dirtyBits,SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-770252"></a>

## HdChangeTracker::IsVisibilityDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 260 · prototype

```
HD_API bool HdChangeTracker::IsVisibilityDirty(HdDirtyBits dirtyBits,SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-770253"></a>

## HdChangeTracker::IsPrimIdDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 264 · prototype

```
HD_API bool HdChangeTracker::IsPrimIdDirty(HdDirtyBits dirtyBits,SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-770254"></a>

## HdChangeTracker::IsInstancerDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 268 · prototype

```
HD_API bool HdChangeTracker::IsInstancerDirty(HdDirtyBits dirtyBits,SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-770255"></a>

## HdChangeTracker::IsInstanceIndexDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 272 · prototype

```
HD_API bool HdChangeTracker::IsInstanceIndexDirty(HdDirtyBits dirtyBits,SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-770256"></a>

## HdChangeTracker::IsReprDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 275 · prototype

```
HD_API bool HdChangeTracker::IsReprDirty(HdDirtyBits dirtyBits,SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-770257"></a>

## HdChangeTracker::MarkPrimvarDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 281 · prototype

```
HD_API void HdChangeTracker::MarkPrimvarDirty(HdDirtyBits * dirtyBits,TfToken const & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-770258"></a>

## HdChangeTracker::TaskInserted

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 291 · prototype

```
HD_API void HdChangeTracker::TaskInserted(SdfPath const & id,HdDirtyBits initialDirtyState)
```

Реализация для этой записи пока не установлена.

<a id="sym-770259"></a>

## HdChangeTracker::TaskRemoved

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 295 · prototype

```
HD_API void HdChangeTracker::TaskRemoved(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-770260"></a>

## HdChangeTracker::MarkTaskDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 299 · prototype

```
HD_API void HdChangeTracker::MarkTaskDirty(SdfPath const & id,HdDirtyBits bits=AllDirty)
```

Реализация для этой записи пока не установлена.

<a id="sym-770261"></a>

## HdChangeTracker::GetTaskDirtyBits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 303 · prototype

```
HD_API HdDirtyBits HdChangeTracker::GetTaskDirtyBits(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-770262"></a>

## HdChangeTracker::MarkTaskClean

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 307 · prototype

```
HD_API void HdChangeTracker::MarkTaskClean(SdfPath const & id,HdDirtyBits newBits=Clean)
```

Реализация для этой записи пока не установлена.

<a id="sym-770263"></a>

## HdChangeTracker::GetRenderTagVersion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 312 · prototype

```
HD_API unsigned HdChangeTracker::GetRenderTagVersion() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770264"></a>

## HdChangeTracker::GetTaskRenderTagsVersion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 316 · prototype

```
HD_API unsigned HdChangeTracker::GetTaskRenderTagsVersion() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770265"></a>

## HdChangeTracker::InstancerInserted

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 326 · prototype

```
HD_API void HdChangeTracker::InstancerInserted(SdfPath const & id,HdDirtyBits initialDirtyState)
```

Реализация для этой записи пока не установлена.

<a id="sym-770266"></a>

## HdChangeTracker::InstancerRemoved

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 330 · prototype

```
HD_API void HdChangeTracker::InstancerRemoved(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-770267"></a>

## HdChangeTracker::GetInstancerDirtyBits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 334 · prototype

```
HD_API HdDirtyBits HdChangeTracker::GetInstancerDirtyBits(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-770268"></a>

## HdChangeTracker::MarkInstancerDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 339 · prototype

```
HD_API void HdChangeTracker::MarkInstancerDirty(SdfPath const & id,HdDirtyBits bits=AllDirty)
```

Реализация для этой записи пока не установлена.

<a id="sym-770269"></a>

## HdChangeTracker::MarkInstancerClean

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 343 · prototype

```
HD_API void HdChangeTracker::MarkInstancerClean(SdfPath const & id,HdDirtyBits newBits=Clean)
```

Реализация для этой записи пока не установлена.

<a id="sym-770270"></a>

## HdChangeTracker::AddInstancerRprimDependency

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 349 · prototype

```
HD_API void HdChangeTracker::AddInstancerRprimDependency(SdfPath const & instancerId,SdfPath const & rprimId)
```

Реализация для этой записи пока не установлена.

<a id="sym-770271"></a>

## HdChangeTracker::RemoveInstancerRprimDependency

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 355 · prototype

```
HD_API void HdChangeTracker::RemoveInstancerRprimDependency(SdfPath const & instancerId,SdfPath const & rprimId)
```

Реализация для этой записи пока не установлена.

<a id="sym-770272"></a>

## HdChangeTracker::AddInstancerInstancerDependency

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 362 · prototype

```
HD_API void HdChangeTracker::AddInstancerInstancerDependency(SdfPath const & parentInstancerId,SdfPath const & instancerId)
```

Реализация для этой записи пока не установлена.

<a id="sym-770273"></a>

## HdChangeTracker::RemoveInstancerInstancerDependency

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 368 · prototype

```
HD_API void HdChangeTracker::RemoveInstancerInstancerDependency(SdfPath const & parentInstancerId,SdfPath const & instancerId)
```

Реализация для этой записи пока не установлена.

<a id="sym-770274"></a>

## HdChangeTracker::SprimInserted

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 379 · prototype

```
HD_API void HdChangeTracker::SprimInserted(SdfPath const & id,HdDirtyBits initialDirtyState)
```

Реализация для этой записи пока не установлена.

<a id="sym-770275"></a>

## HdChangeTracker::SprimRemoved

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 383 · prototype

```
HD_API void HdChangeTracker::SprimRemoved(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-770276"></a>

## HdChangeTracker::GetSprimDirtyBits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 387 · prototype

```
HD_API HdDirtyBits HdChangeTracker::GetSprimDirtyBits(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-770277"></a>

## HdChangeTracker::MarkSprimDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 391 · prototype

```
HD_API void HdChangeTracker::MarkSprimDirty(SdfPath const & id,HdDirtyBits bits)
```

Реализация для этой записи пока не установлена.

<a id="sym-770278"></a>

## HdChangeTracker::MarkSprimClean

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 395 · prototype

```
HD_API void HdChangeTracker::MarkSprimClean(SdfPath const & id,HdDirtyBits newBits=Clean)
```

Реализация для этой записи пока не установлена.

<a id="sym-770279"></a>

## HdChangeTracker::AddInstancerSprimDependency

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 401 · prototype

```
HD_API void HdChangeTracker::AddInstancerSprimDependency(SdfPath const & instancerId,SdfPath const & sprimId)
```

Реализация для этой записи пока не установлена.

<a id="sym-770280"></a>

## HdChangeTracker::RemoveInstancerSprimDependency

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 407 · prototype

```
HD_API void HdChangeTracker::RemoveInstancerSprimDependency(SdfPath const & instancerId,SdfPath const & sprimId)
```

Реализация для этой записи пока не установлена.

<a id="sym-770281"></a>

## HdChangeTracker::AddSprimSprimDependency

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 413 · prototype

```
HD_API void HdChangeTracker::AddSprimSprimDependency(SdfPath const & parentSprimId,SdfPath const & sprimId)
```

Реализация для этой записи пока не установлена.

<a id="sym-770282"></a>

## HdChangeTracker::RemoveSprimSprimDependency

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 419 · prototype

```
HD_API void HdChangeTracker::RemoveSprimSprimDependency(SdfPath const & parentSprimId,SdfPath const & sprimId)
```

Реализация для этой записи пока не установлена.

<a id="sym-770283"></a>

## HdChangeTracker::RemoveSprimFromSprimSprimDependencies

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 424 · prototype

```
HD_API void HdChangeTracker::RemoveSprimFromSprimSprimDependencies(SdfPath const & sprimId)
```

Реализация для этой записи пока не установлена.

<a id="sym-770284"></a>

## HdChangeTracker::BprimInserted

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 434 · prototype

```
HD_API void HdChangeTracker::BprimInserted(SdfPath const & id,HdDirtyBits initialDirtyState)
```

Реализация для этой записи пока не установлена.

<a id="sym-770285"></a>

## HdChangeTracker::BprimRemoved

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 438 · prototype

```
HD_API void HdChangeTracker::BprimRemoved(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-770286"></a>

## HdChangeTracker::GetBprimDirtyBits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 442 · prototype

```
HD_API HdDirtyBits HdChangeTracker::GetBprimDirtyBits(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-770287"></a>

## HdChangeTracker::MarkBprimDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 446 · prototype

```
HD_API void HdChangeTracker::MarkBprimDirty(SdfPath const & id,HdDirtyBits bits)
```

Реализация для этой записи пока не установлена.

<a id="sym-770288"></a>

## HdChangeTracker::MarkBprimClean

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 450 · prototype

```
HD_API void HdChangeTracker::MarkBprimClean(SdfPath const & id,HdDirtyBits newBits=Clean)
```

Реализация для этой записи пока не установлена.

<a id="sym-770289"></a>

## HdChangeTracker::AddCollection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 460 · prototype

```
HD_API void HdChangeTracker::AddCollection(TfToken const & collectionName)
```

Реализация для этой записи пока не установлена.

<a id="sym-770290"></a>

## HdChangeTracker::MarkCollectionDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 465 · prototype

```
HD_API void HdChangeTracker::MarkCollectionDirty(TfToken const & collectionName)
```

Реализация для этой записи пока не установлена.

<a id="sym-770291"></a>

## HdChangeTracker::GetCollectionVersion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 469 · prototype

```
HD_API unsigned HdChangeTracker::GetCollectionVersion(TfToken const & collectionName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-770292"></a>

## HdChangeTracker::GetVisibilityChangeCount

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 474 · prototype

```
HD_API unsigned HdChangeTracker::GetVisibilityChangeCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770293"></a>

## HdChangeTracker::GetInstanceIndicesChangeCount

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 480 · prototype

```
HD_API unsigned HdChangeTracker::GetInstanceIndicesChangeCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770294"></a>

## HdChangeTracker::GetVaryingStateVersion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 484 · function

```
unsigned HdChangeTracker::GetVaryingStateVersion() const
```

AST · строки 484–486

```
485 Возвращает _varyingStateVersion
```

<a id="sym-770295"></a>

## HdChangeTracker::GetRprimIndexVersion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 497 · function

```
unsigned HdChangeTracker::GetRprimIndexVersion() const
```

AST · строки 497–499

```
498 Возвращает _rprimIndexVersion
```

<a id="sym-770296"></a>

## HdChangeTracker::GetSprimIndexVersion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 504 · function

```
unsigned HdChangeTracker::GetSprimIndexVersion() const
```

AST · строки 504–506

```
505 Возвращает _sprimIndexVersion
```

<a id="sym-770297"></a>

## HdChangeTracker::GetBprimIndexVersion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 511 · function

```
unsigned HdChangeTracker::GetBprimIndexVersion() const
```

AST · строки 511–513

```
512 Возвращает _bprimIndexVersion
```

<a id="sym-770298"></a>

## HdChangeTracker::GetInstancerIndexVersion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 518 · function

```
unsigned HdChangeTracker::GetInstancerIndexVersion() const
```

AST · строки 518–520

```
519 Возвращает _instancerIndexVersion
```

<a id="sym-770299"></a>

## HdChangeTracker::GetSceneStateVersion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 528 · function

```
unsigned HdChangeTracker::GetSceneStateVersion() const
```

AST · строки 528–530

```
529 Возвращает _sceneStateVersion
```

<a id="sym-770300"></a>

## HdChangeTracker::AddState

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 540 · prototype

```
HD_API void HdChangeTracker::AddState(TfToken const & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-770301"></a>

## HdChangeTracker::MarkStateDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 545 · prototype

```
HD_API void HdChangeTracker::MarkStateDirty(TfToken const & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-770302"></a>

## HdChangeTracker::GetStateVersion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 549 · prototype

```
HD_API unsigned HdChangeTracker::GetStateVersion(TfToken const & name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-770303"></a>

## HdChangeTracker::StringifyDirtyBits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 557 · prototype

```
HD_API std::string HdChangeTracker::StringifyDirtyBits(HdDirtyBits dirtyBits)
```

Реализация для этой записи пока не установлена.

<a id="sym-770304"></a>

## HdChangeTracker::DumpDirtyBits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 560 · prototype

```
HD_API void HdChangeTracker::DumpDirtyBits(HdDirtyBits dirtyBits)
```

Реализация для этой записи пока не установлена.

<a id="sym-770305"></a>

## HdChangeTracker::HdChangeTracker

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 567 · prototype

```
HdChangeTracker::HdChangeTracker(const HdChangeTracker &)
```

Явное объявление · строки 567–567

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-770306"></a>

## HdChangeTracker::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 568 · prototype

```
HdChangeTracker & HdChangeTracker::operator =(const HdChangeTracker &)
```

Явное объявление · строки 568–568

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-770307"></a>

## HdChangeTracker::_LogCacheAccess

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 571 · prototype

```
void HdChangeTracker::_LogCacheAccess(TfToken const & cacheName,SdfPath const & id,bool hit)
```

Реализация для этой записи пока не установлена.

<a id="sym-770308"></a>

## HdChangeTracker::_PathHashCompare::equal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 579 · function

```
bool HdChangeTracker::_PathHashCompare::equal(const SdfPath & a,const SdfPath & b)
```

Результат определяет оператор == для левого операнда a и правого операнда b.

AST · строки 579–580

```
580 Возвращает a == b
```

<a id="sym-770309"></a>

## HdChangeTracker::_PathHashCompare::hash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 582 · function

```
size_t HdChangeTracker::_PathHashCompare::hash(const SdfPath & path)
```

Возвращает результат hash_value с аргументами path. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 582–583

```
583 Возвращает hash_value(path)
```

<a id="sym-770310"></a>

## HdChangeTracker::_AddDependency

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 614 · prototype

```
void HdChangeTracker::_AddDependency(_DependencyMap & depMap,SdfPath const & parent,SdfPath const & child)
```

Комментарий исходника

```
Dependency map helpers
```

<a id="sym-770311"></a>

## HdChangeTracker::_RemoveDependency

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 616 · prototype

```
void HdChangeTracker::_RemoveDependency(_DependencyMap & depMap,SdfPath const & parent,SdfPath const & child)
```

Реализация для этой записи пока не установлена.

<a id="sym-770312"></a>

## HdChangeTracker::_SetTargetSceneIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 660 · prototype

```
void HdChangeTracker::_SetTargetSceneIndex(HdRetainedSceneIndex * emulationSceneIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-770313"></a>

## HdChangeTracker::_SetDisableEmulationAPI

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 661 · prototype

```
void HdChangeTracker::_SetDisableEmulationAPI(bool)
```

Реализация для этой записи пока не установлена.

<a id="sym-770314"></a>

## HdChangeTracker::_MarkRprimDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 672 · prototype

```
void HdChangeTracker::_MarkRprimDirty(SdfPath const & id,HdDirtyBits bits=AllDirty)
```

Реализация для этой записи пока не установлена.

<a id="sym-770315"></a>

## HdChangeTracker::_MarkSprimDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 673 · prototype

```
void HdChangeTracker::_MarkSprimDirty(SdfPath const & id,HdDirtyBits bits=AllDirty)
```

Реализация для этой записи пока не установлена.

<a id="sym-770316"></a>

## HdChangeTracker::_MarkBprimDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 674 · prototype

```
void HdChangeTracker::_MarkBprimDirty(SdfPath const & id,HdDirtyBits bits=AllDirty)
```

Реализация для этой записи пока не установлена.

<a id="sym-770317"></a>

## HdChangeTracker::_MarkInstancerDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 675 · prototype

```
void HdChangeTracker::_MarkInstancerDirty(SdfPath const & id,HdDirtyBits bits=AllDirty)
```

Реализация для этой записи пока не установлена.

<a id="sym-770318"></a>

## HdChangeTracker::_MarkTaskDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/changeTracker.h, строка 676 · prototype

```
void HdChangeTracker::_MarkTaskDirty(SdfPath const & id,HdDirtyBits bits=AllDirty)
```

Реализация для этой записи пока не установлена.

<a id="sym-770319"></a>

## TF_DECLARE_WEAK_AND_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/collectionExpressionEvaluator.h, строка 30 · prototype

```
TF_DECLARE_WEAK_AND_REF_PTRS(HdSceneIndexBase)
```

[Одноимённые определения макроса](macros.md#macro-1866)

<a id="sym-770320"></a>

## HdCollectionExpressionEvaluator::HdCollectionExpressionEvaluator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/collectionExpressionEvaluator.h, строка 44 · prototype

```
HdCollectionExpressionEvaluator::HdCollectionExpressionEvaluator()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-770321"></a>

## HdCollectionExpressionEvaluator::HdCollectionExpressionEvaluator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/collectionExpressionEvaluator.h, строка 50 · prototype

```
HD_API HdCollectionExpressionEvaluator::HdCollectionExpressionEvaluator(const HdSceneIndexBaseRefPtr & sceneIndex,const SdfPathExpression & expr)
```

Реализация для этой записи пока не установлена.

<a id="sym-770322"></a>

## HdCollectionExpressionEvaluator::HdCollectionExpressionEvaluator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/collectionExpressionEvaluator.h, строка 58 · prototype

```
HD_API HdCollectionExpressionEvaluator::HdCollectionExpressionEvaluator(const HdSceneIndexBaseRefPtr & sceneIndex,const SdfPathExpression & expr,const HdCollectionPredicateLibrary & predicateLib)
```

Реализация для этой записи пока не установлена.

<a id="sym-770323"></a>

## HdCollectionExpressionEvaluator::IsEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/collectionExpressionEvaluator.h, строка 65 · function

```
bool HdCollectionExpressionEvaluator::IsEmpty() const
```

AST · строки 65–67

```
66 Возвращает !_sceneIndex || _eval.IsEmpty()
```

<a id="sym-770324"></a>

## HdCollectionExpressionEvaluator::GetSceneIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/collectionExpressionEvaluator.h, строка 72 · function

```
HdSceneIndexBaseRefPtr HdCollectionExpressionEvaluator::GetSceneIndex() const
```

AST · строки 72–74

```
73 Возвращает _sceneIndex
```

<a id="sym-770325"></a>

## HdCollectionExpressionEvaluator::Match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/collectionExpressionEvaluator.h, строка 81 · prototype

```
HD_API SdfPredicateFunctionResult HdCollectionExpressionEvaluator::Match(const SdfPath & path) const
```

Реализация для этой записи пока не установлена.

<a id="sym-770326"></a>

## HdCollectionExpressionEvaluator::PopulateAllMatches

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/collectionExpressionEvaluator.h, строка 94 · prototype

```
HD_API void HdCollectionExpressionEvaluator::PopulateAllMatches(const SdfPath & rootPath,SdfPathVector * const result) const
```

Реализация для этой записи пока не установлена.

<a id="sym-770327"></a>

## HdCollectionExpressionEvaluator::PopulateMatches

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/collectionExpressionEvaluator.h, строка 143 · prototype

```
HD_API void HdCollectionExpressionEvaluator::PopulateMatches(const SdfPath & rootPath,MatchKind matchKind,SdfPathVector * const result) const
```

Реализация для этой записи пока не установлена.

<a id="sym-770328"></a>

## HdGetCollectionPredicateLibrary

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/collectionPredicateLibrary.h, строка 105 · prototype

```
HD_API const HdCollectionPredicateLibrary & HdGetCollectionPredicateLibrary()
```

Реализация для этой записи пока не установлена.

<a id="sym-770329"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/collectionSchema.h, строка 39 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(HdCollectionSchemaTokens,HD_API,HD_COLLECTION_SCHEMA_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-770330"></a>

## HdCollectionSchema::HdCollectionSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/collectionSchema.h, строка 53 · function

```
HdCollectionSchema::HdCollectionSchema(HdContainerDataSourceHandle container)
```

AST · строки 53–54

```
54 Инициализирует — : HdSchema(container)
54 Пустое тело функции.
```

<a id="sym-770331"></a>

## HdCollectionSchema::GetFromParent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/collectionSchema.h, строка 62 · prototype

```
HD_API HdCollectionSchema HdCollectionSchema::GetFromParent(const HdContainerDataSourceHandle & fromParentContainer)
```

Реализация для этой записи пока не установлена.

<a id="sym-770332"></a>

## HdCollectionSchema::GetMembershipExpression

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/collectionSchema.h, строка 74 · prototype

```
HD_API HdPathExpressionDataSourceHandle HdCollectionSchema::GetMembershipExpression() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770333"></a>

## HdCollectionSchema::GetSchemaToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/collectionSchema.h, строка 84 · prototype

```
HD_API const TfToken & HdCollectionSchema::GetSchemaToken()
```

Реализация для этой записи пока не установлена.

<a id="sym-770334"></a>

## HdCollectionSchema::GetDefaultLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/collectionSchema.h, строка 89 · prototype

```
HD_API const HdDataSourceLocator & HdCollectionSchema::GetDefaultLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-770335"></a>

## HdCollectionSchema::BuildRetained

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/collectionSchema.h, строка 105 · prototype

```
HD_API HdContainerDataSourceHandle HdCollectionSchema::BuildRetained(const HdPathExpressionDataSourceHandle & membershipExpression)
```

Реализация для этой записи пока не установлена.

<a id="sym-770336"></a>

## HdCollectionSchema::Builder::SetMembershipExpression

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/collectionSchema.h, строка 119 · prototype

```
HD_API Builder & HdCollectionSchema::Builder::SetMembershipExpression(const HdPathExpressionDataSourceHandle & membershipExpression)
```

Реализация для этой записи пока не установлена.

<a id="sym-770337"></a>

## HdCollectionSchema::Builder::Build

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/collectionSchema.h, строка 124 · prototype

```
HD_API HdContainerDataSourceHandle HdCollectionSchema::Builder::Build()
```

Реализация для этой записи пока не установлена.

<a id="sym-770338"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/collectionsSchema.h, строка 39 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(HdCollectionsSchemaTokens,HD_API,HD_COLLECTIONS_SCHEMA_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-770339"></a>

## HdCollectionsSchema::HdCollectionsSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/collectionsSchema.h, строка 56 · function

```
HdCollectionsSchema::HdCollectionsSchema(HdContainerDataSourceHandle container)
```

AST · строки 56–57

```
57 Инициализирует — : HdSchema(container)
57 Пустое тело функции.
```

<a id="sym-770340"></a>

## HdCollectionsSchema::GetFromParent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/collectionsSchema.h, строка 65 · prototype

```
HD_API HdCollectionsSchema HdCollectionsSchema::GetFromParent(const HdContainerDataSourceHandle & fromParentContainer)
```

Реализация для этой записи пока не установлена.

<a id="sym-770341"></a>

## HdCollectionsSchema::GetCollectionNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/collectionsSchema.h, строка 77 · prototype

```
HD_API TfTokenVector HdCollectionsSchema::GetCollectionNames() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770342"></a>

## HdCollectionsSchema::GetCollection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/collectionsSchema.h, строка 80 · prototype

```
HD_API HdCollectionSchema HdCollectionsSchema::GetCollection(const TfToken & name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-770343"></a>

## HdCollectionsSchema::GetSchemaToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/collectionsSchema.h, строка 90 · prototype

```
HD_API const TfToken & HdCollectionsSchema::GetSchemaToken()
```

Реализация для этой записи пока не установлена.

<a id="sym-770344"></a>

## HdCollectionsSchema::GetDefaultLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/collectionsSchema.h, строка 95 · prototype

```
HD_API const HdDataSourceLocator & HdCollectionsSchema::GetDefaultLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-770345"></a>

## HdCollectionsSchema::BuildRetained

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/collectionsSchema.h, строка 103 · prototype

```
HD_API HdContainerDataSourceHandle HdCollectionsSchema::BuildRetained(size_t count,const TfToken * names,const HdDataSourceBaseHandle * values)
```

Реализация для этой записи пока не установлена.

<a id="sym-770346"></a>

## HdCommandArgDescriptor::HdCommandArgDescriptor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/command.h, строка 30 · prototype

```
HdCommandArgDescriptor::HdCommandArgDescriptor()
```

Вхождение вызова · строки 30–30

```
30 В теле другой функции вызывается HdCommandArgDescriptor(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-770347"></a>

## HdCommandArgDescriptor::HdCommandArgDescriptor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/command.h, строка 32 · function

```
HdCommandArgDescriptor::HdCommandArgDescriptor(const TfToken & argName,const VtValue & defaultValue_)
```

AST · строки 32–36

```
34 Инициализирует — : argName(argName) , defaultValue(defaultValue_)
36 Пустое тело функции.
```

<a id="sym-770348"></a>

## HdCommandDescriptor::HdCommandDescriptor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/command.h, строка 63 · prototype

```
HdCommandDescriptor::HdCommandDescriptor()
```

Реализация для этой записи пока не установлена.

<a id="sym-770349"></a>

## HdCommandDescriptor::HdCommandDescriptor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/command.h, строка 65 · function

```
HdCommandDescriptor::HdCommandDescriptor(const TfToken & name_,const std::string & description_="",const HdCommandArgDescriptors & args_=HdCommandArgDescriptors ())
```

AST · строки 65–72

```
69 Инициализирует — : commandName(name_) , commandDescription(description_) , commandArgs(args_)
72 Пустое тело функции.
```

<a id="sym-770350"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/coneSchema.h, строка 44 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(HdConeSchemaTokens,HD_API,HD_CONE_SCHEMA_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-770351"></a>

## HdConeSchema::HdConeSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/coneSchema.h, строка 58 · function

```
HdConeSchema::HdConeSchema(HdContainerDataSourceHandle container)
```

AST · строки 58–59

```
59 Инициализирует — : HdSchema(container)
59 Пустое тело функции.
```

<a id="sym-770352"></a>

## HdConeSchema::GetFromParent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/coneSchema.h, строка 67 · prototype

```
HD_API HdConeSchema HdConeSchema::GetFromParent(const HdContainerDataSourceHandle & fromParentContainer)
```

Реализация для этой записи пока не установлена.

<a id="sym-770353"></a>

## HdConeSchema::GetHeight

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/coneSchema.h, строка 79 · prototype

```
HD_API HdDoubleDataSourceHandle HdConeSchema::GetHeight() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770354"></a>

## HdConeSchema::GetRadius

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/coneSchema.h, строка 82 · prototype

```
HD_API HdDoubleDataSourceHandle HdConeSchema::GetRadius() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770355"></a>

## HdConeSchema::GetAxis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/coneSchema.h, строка 85 · prototype

```
HD_API HdTokenDataSourceHandle HdConeSchema::GetAxis() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770356"></a>

## HdConeSchema::GetSchemaToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/coneSchema.h, строка 95 · prototype

```
HD_API const TfToken & HdConeSchema::GetSchemaToken()
```

Реализация для этой записи пока не установлена.

<a id="sym-770357"></a>

## HdConeSchema::GetDefaultLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/coneSchema.h, строка 100 · prototype

```
HD_API const HdDataSourceLocator & HdConeSchema::GetDefaultLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-770358"></a>

## HdConeSchema::BuildRetained

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/coneSchema.h, строка 116 · prototype

```
HD_API HdContainerDataSourceHandle HdConeSchema::BuildRetained(const HdDoubleDataSourceHandle & height,const HdDoubleDataSourceHandle & radius,const HdTokenDataSourceHandle & axis)
```

Реализация для этой записи пока не установлена.

<a id="sym-770359"></a>

## HdConeSchema::Builder::SetHeight

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/coneSchema.h, строка 132 · prototype

```
HD_API Builder & HdConeSchema::Builder::SetHeight(const HdDoubleDataSourceHandle & height)
```

Реализация для этой записи пока не установлена.

<a id="sym-770360"></a>

## HdConeSchema::Builder::SetRadius

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/coneSchema.h, строка 135 · prototype

```
HD_API Builder & HdConeSchema::Builder::SetRadius(const HdDoubleDataSourceHandle & radius)
```

Реализация для этой записи пока не установлена.

<a id="sym-770361"></a>

## HdConeSchema::Builder::SetAxis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/coneSchema.h, строка 138 · prototype

```
HD_API Builder & HdConeSchema::Builder::SetAxis(const HdTokenDataSourceHandle & axis)
```

Реализация для этой записи пока не установлена.

<a id="sym-770362"></a>

## HdConeSchema::Builder::Build

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/coneSchema.h, строка 143 · prototype

```
HD_API HdContainerDataSourceHandle HdConeSchema::Builder::Build()
```

Реализация для этой записи пока не установлена.

<a id="sym-770363"></a>

## HdConeSchema::BuildAxisDataSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/coneSchema.h, строка 160 · prototype

```
HD_API HdTokenDataSourceHandle HdConeSchema::BuildAxisDataSource(const TfToken & axis)
```

Реализация для этой записи пока не установлена.

<a id="sym-770364"></a>

## HdContainerDataSourceEditor::HdContainerDataSourceEditor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/containerDataSourceEditor.h, строка 83 · function

```
HdContainerDataSourceEditor::HdContainerDataSourceEditor()
```

AST · строки 83–83

```
83 Пустое тело функции.
```

<a id="sym-770365"></a>

## HdContainerDataSourceEditor::HdContainerDataSourceEditor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/containerDataSourceEditor.h, строка 84 · function

```
HdContainerDataSourceEditor::HdContainerDataSourceEditor(HdContainerDataSourceHandle initialContainer)
```

AST · строки 84–86

```
86 Инициализирует — : _initialContainer(initialContainer)
86 Пустое тело функции.
```

<a id="sym-770366"></a>

## HdContainerDataSourceEditor::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/containerDataSourceEditor.h, строка 91 · prototype

```
HD_API HdContainerDataSourceEditor & HdContainerDataSourceEditor::Set(const HdDataSourceLocator & locator,const HdDataSourceBaseHandle & dataSource)
```

Реализация для этой записи пока не установлена.

<a id="sym-770367"></a>

## HdContainerDataSourceEditor::Overlay

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/containerDataSourceEditor.h, строка 99 · prototype

```
HD_API HdContainerDataSourceEditor & HdContainerDataSourceEditor::Overlay(const HdDataSourceLocator & locator,const HdContainerDataSourceHandle & containerDataSource)
```

Реализация для этой записи пока не установлена.

<a id="sym-770368"></a>

## HdContainerDataSourceEditor::Finish

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/containerDataSourceEditor.h, строка 105 · prototype

```
HD_API HdContainerDataSourceHandle HdContainerDataSourceEditor::Finish()
```

Реализация для этой записи пока не установлена.

<a id="sym-770369"></a>

## HdContainerDataSourceEditor::ComputeDirtyLocators

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/containerDataSourceEditor.h, строка 111 · prototype

```
HD_API HdDataSourceLocatorSet HdContainerDataSourceEditor::ComputeDirtyLocators(const HdDataSourceLocatorSet & locatorSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-770370"></a>

## HdContainerDataSourceEditor::_FinishWithNoInitialContainer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/containerDataSourceEditor.h, строка 115 · prototype

```
HdContainerDataSourceHandle HdContainerDataSourceEditor::_FinishWithNoInitialContainer()
```

Реализация для этой записи пока не установлена.

<a id="sym-770371"></a>

## HdContainerDataSourceEditor::_GetNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/containerDataSourceEditor.h, строка 142 · prototype

```
_NodeSharedPtr HdContainerDataSourceEditor::_GetNode(const HdDataSourceLocator & locator)
```

Реализация для этой записи пока не установлена.

<a id="sym-770372"></a>

## HdContainerDataSourceEditor::_NodeContainerDataSource::HD_DECLARE_DATASOURCE

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/containerDataSourceEditor.h, строка 147 · prototype

```
HdContainerDataSourceEditor::_NodeContainerDataSource::HD_DECLARE_DATASOURCE(_NodeContainerDataSource)
```

[Одноимённые определения макроса](macros.md#macro-618)

<a id="sym-770373"></a>

## HdContainerDataSourceEditor::_NodeContainerDataSource::_NodeContainerDataSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/containerDataSourceEditor.h, строка 148 · prototype

```
HdContainerDataSourceEditor::_NodeContainerDataSource::_NodeContainerDataSource(_NodeSharedPtr node)
```

Реализация для этой записи пока не установлена.

<a id="sym-770374"></a>

## HdContainerDataSourceEditor::_NodeContainerDataSource::GetNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/containerDataSourceEditor.h, строка 150 · prototype

```
TfTokenVector HdContainerDataSourceEditor::_NodeContainerDataSource::GetNames()
```

Реализация для этой записи пока не установлена.

<a id="sym-770375"></a>

## HdContainerDataSourceEditor::_NodeContainerDataSource::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/containerDataSourceEditor.h, строка 151 · prototype

```
HdDataSourceBaseHandle HdContainerDataSourceEditor::_NodeContainerDataSource::Get(const TfToken & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-770376"></a>

## HdContainerSchema::HdContainerSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/containerSchema.h, строка 22 · function

```
HdContainerSchema::HdContainerSchema(HdContainerDataSourceHandle container)
```

AST · строки 22–24

```
23 Инициализирует — : HdSchema(std::move(container))
24 Пустое тело функции.
```

<a id="sym-770377"></a>

## HdContainerSchema::GetNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/containerSchema.h, строка 27 · prototype

```
HD_API TfTokenVector HdContainerSchema::GetNames() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770378"></a>

## HdContainerSchema::BuildRetained

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/containerSchema.h, строка 31 · prototype

```
HD_API HdContainerDataSourceHandle HdContainerSchema::BuildRetained(size_t count,const TfToken * names,const HdDataSourceBaseHandle * values)
```

Реализация для этой записи пока не установлена.

<a id="sym-770379"></a>

## HdContainerOfTypedSampledDataSourcesSchema::HdContainerOfTypedSampledDataSourcesSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/containerSchema.h, строка 45 · function

```
HdContainerOfTypedSampledDataSourcesSchema::HdContainerOfTypedSampledDataSourcesSchema(HdContainerDataSourceHandle container)
```

AST · строки 45–48

```
47 Инициализирует — : HdContainerSchema(std::move(container))
48 Пустое тело функции.
```

<a id="sym-770380"></a>

## HdContainerOfTypedSampledDataSourcesSchema::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/containerSchema.h, строка 50 · function

```
T::Handle HdContainerOfTypedSampledDataSourcesSchema::Get(const TfToken & name) const
```

AST · строки 50–52

```
51 Возвращает _GetTypedDataSource<T>(name)
```

<a id="sym-770381"></a>

## HdContainerOfSchemasSchema::HdContainerOfSchemasSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/containerSchema.h, строка 67 · function

```
HdContainerOfSchemasSchema::HdContainerOfSchemasSchema(HdContainerDataSourceHandle container)
```

AST · строки 67–69

```
68 Инициализирует — : HdContainerSchema(std::move(container))
69 Пустое тело функции.
```

<a id="sym-770382"></a>

## HdContainerOfSchemasSchema::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/containerSchema.h, строка 71 · function

```
Schema HdContainerOfSchemasSchema::Get(const TfToken & name) const
```

AST · строки 71–74

```
72 Операция — using DataSource = typename Schema::UnderlyingDataSource;
73 Возвращает Schema(_GetTypedDataSource<DataSource>(name))
```

<a id="sym-770383"></a>

## HdCoordSys::HdCoordSys

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/coordSys.h, строка 43 · prototype

```
HD_API HdCoordSys::HdCoordSys(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-770384"></a>

## HdCoordSys::~HdCoordSys

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/coordSys.h, строка 45 · prototype

```
HD_API HdCoordSys::~HdCoordSys()
```

Реализация для этой записи пока не установлена.

<a id="sym-770385"></a>

## HdCoordSys::GetName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/coordSys.h, строка 60 · function

```
TfToken HdCoordSys::GetName() const
```

AST · строки 60–60

```
60 Возвращает _name
```

<a id="sym-770386"></a>

## HdCoordSys::Sync

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/coordSys.h, строка 63 · prototype

```
HD_API void HdCoordSys::Sync(HdSceneDelegate * sceneDelegate,HdRenderParam * renderParam,HdDirtyBits * dirtyBits)
```

Реализация для этой записи пока не установлена.

<a id="sym-770387"></a>

## HdCoordSys::GetInitialDirtyBitsMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/coordSys.h, строка 68 · prototype

```
HD_API HdDirtyBits HdCoordSys::GetInitialDirtyBitsMask() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770388"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/coordSysBindingSchema.h, строка 38 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(HdCoordSysBindingSchemaTokens,HD_API,HD_COORD_SYS_BINDING_SCHEMA_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-770389"></a>

## HdCoordSysBindingSchema::HdCoordSysBindingSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/coordSysBindingSchema.h, строка 52 · function

```
HdCoordSysBindingSchema::HdCoordSysBindingSchema(HdContainerDataSourceHandle container)
```

AST · строки 52–53

```
53 Инициализирует — : HdSchema(container)
53 Пустое тело функции.
```

<a id="sym-770390"></a>

## HdCoordSysBindingSchema::GetFromParent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/coordSysBindingSchema.h, строка 61 · prototype

```
HD_API HdCoordSysBindingSchema HdCoordSysBindingSchema::GetFromParent(const HdContainerDataSourceHandle & fromParentContainer)
```

Реализация для этой записи пока не установлена.

<a id="sym-770391"></a>

## HdCoordSysBindingSchema::GetCoordSysBindingNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/coordSysBindingSchema.h, строка 73 · prototype

```
HD_API TfTokenVector HdCoordSysBindingSchema::GetCoordSysBindingNames() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770392"></a>

## HdCoordSysBindingSchema::GetCoordSysBinding

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/coordSysBindingSchema.h, строка 76 · prototype

```
HD_API HdPathDataSourceHandle HdCoordSysBindingSchema::GetCoordSysBinding(const TfToken & name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-770393"></a>

## HdCoordSysBindingSchema::GetSchemaToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/coordSysBindingSchema.h, строка 86 · prototype

```
HD_API const TfToken & HdCoordSysBindingSchema::GetSchemaToken()
```

Реализация для этой записи пока не установлена.

<a id="sym-770394"></a>

## HdCoordSysBindingSchema::GetDefaultLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/coordSysBindingSchema.h, строка 91 · prototype

```
HD_API const HdDataSourceLocator & HdCoordSysBindingSchema::GetDefaultLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-770395"></a>

## HdCoordSysBindingSchema::BuildRetained

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/coordSysBindingSchema.h, строка 99 · prototype

```
HD_API HdContainerDataSourceHandle HdCoordSysBindingSchema::BuildRetained(size_t count,const TfToken * names,const HdDataSourceBaseHandle * values)
```

Реализация для этой записи пока не установлена.

<a id="sym-770396"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/coordSysSchema.h, строка 39 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(HdCoordSysSchemaTokens,HD_API,HD_COORD_SYS_SCHEMA_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-770397"></a>

## HdCoordSysSchema::HdCoordSysSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/coordSysSchema.h, строка 53 · function

```
HdCoordSysSchema::HdCoordSysSchema(HdContainerDataSourceHandle container)
```

AST · строки 53–54

```
54 Инициализирует — : HdSchema(container)
54 Пустое тело функции.
```

<a id="sym-770398"></a>

## HdCoordSysSchema::GetFromParent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/coordSysSchema.h, строка 62 · prototype

```
HD_API HdCoordSysSchema HdCoordSysSchema::GetFromParent(const HdContainerDataSourceHandle & fromParentContainer)
```

Реализация для этой записи пока не установлена.

<a id="sym-770399"></a>

## HdCoordSysSchema::GetName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/coordSysSchema.h, строка 74 · prototype

```
HD_API HdTokenDataSourceHandle HdCoordSysSchema::GetName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770400"></a>

## HdCoordSysSchema::GetSchemaToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/coordSysSchema.h, строка 84 · prototype

```
HD_API const TfToken & HdCoordSysSchema::GetSchemaToken()
```

Реализация для этой записи пока не установлена.

<a id="sym-770401"></a>

## HdCoordSysSchema::GetDefaultLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/coordSysSchema.h, строка 89 · prototype

```
HD_API const HdDataSourceLocator & HdCoordSysSchema::GetDefaultLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-770402"></a>

## HdCoordSysSchema::BuildRetained

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/coordSysSchema.h, строка 105 · prototype

```
HD_API HdContainerDataSourceHandle HdCoordSysSchema::BuildRetained(const HdTokenDataSourceHandle & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-770403"></a>

## HdCoordSysSchema::Builder::SetName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/coordSysSchema.h, строка 119 · prototype

```
HD_API Builder & HdCoordSysSchema::Builder::SetName(const HdTokenDataSourceHandle & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-770404"></a>

## HdCoordSysSchema::Builder::Build

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/coordSysSchema.h, строка 124 · prototype

```
HD_API HdContainerDataSourceHandle HdCoordSysSchema::Builder::Build()
```

Реализация для этой записи пока не установлена.

<a id="sym-770405"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cubeSchema.h, строка 39 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(HdCubeSchemaTokens,HD_API,HD_CUBE_SCHEMA_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-770406"></a>

## HdCubeSchema::HdCubeSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cubeSchema.h, строка 53 · function

```
HdCubeSchema::HdCubeSchema(HdContainerDataSourceHandle container)
```

AST · строки 53–54

```
54 Инициализирует — : HdSchema(container)
54 Пустое тело функции.
```

<a id="sym-770407"></a>

## HdCubeSchema::GetFromParent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cubeSchema.h, строка 62 · prototype

```
HD_API HdCubeSchema HdCubeSchema::GetFromParent(const HdContainerDataSourceHandle & fromParentContainer)
```

Реализация для этой записи пока не установлена.

<a id="sym-770408"></a>

## HdCubeSchema::GetSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cubeSchema.h, строка 74 · prototype

```
HD_API HdDoubleDataSourceHandle HdCubeSchema::GetSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770409"></a>

## HdCubeSchema::GetSchemaToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cubeSchema.h, строка 84 · prototype

```
HD_API const TfToken & HdCubeSchema::GetSchemaToken()
```

Реализация для этой записи пока не установлена.

<a id="sym-770410"></a>

## HdCubeSchema::GetDefaultLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cubeSchema.h, строка 89 · prototype

```
HD_API const HdDataSourceLocator & HdCubeSchema::GetDefaultLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-770411"></a>

## HdCubeSchema::BuildRetained

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cubeSchema.h, строка 105 · prototype

```
HD_API HdContainerDataSourceHandle HdCubeSchema::BuildRetained(const HdDoubleDataSourceHandle & size)
```

Реализация для этой записи пока не установлена.

<a id="sym-770412"></a>

## HdCubeSchema::Builder::SetSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cubeSchema.h, строка 119 · prototype

```
HD_API Builder & HdCubeSchema::Builder::SetSize(const HdDoubleDataSourceHandle & size)
```

Реализация для этой записи пока не установлена.

<a id="sym-770413"></a>

## HdCubeSchema::Builder::Build

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cubeSchema.h, строка 124 · prototype

```
HD_API HdContainerDataSourceHandle HdCubeSchema::Builder::Build()
```

Реализация для этой записи пока не установлена.

<a id="sym-770414"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cylinderSchema.h, строка 46 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(HdCylinderSchemaTokens,HD_API,HD_CYLINDER_SCHEMA_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-770415"></a>

## HdCylinderSchema::HdCylinderSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cylinderSchema.h, строка 60 · function

```
HdCylinderSchema::HdCylinderSchema(HdContainerDataSourceHandle container)
```

AST · строки 60–61

```
61 Инициализирует — : HdSchema(container)
61 Пустое тело функции.
```

<a id="sym-770416"></a>

## HdCylinderSchema::GetFromParent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cylinderSchema.h, строка 69 · prototype

```
HD_API HdCylinderSchema HdCylinderSchema::GetFromParent(const HdContainerDataSourceHandle & fromParentContainer)
```

Реализация для этой записи пока не установлена.

<a id="sym-770417"></a>

## HdCylinderSchema::GetHeight

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cylinderSchema.h, строка 81 · prototype

```
HD_API HdDoubleDataSourceHandle HdCylinderSchema::GetHeight() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770418"></a>

## HdCylinderSchema::GetRadius

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cylinderSchema.h, строка 87 · prototype

```
HD_API HdDoubleDataSourceHandle HdCylinderSchema::GetRadius() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770419"></a>

## HdCylinderSchema::GetRadiusTop

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cylinderSchema.h, строка 90 · prototype

```
HD_API HdDoubleDataSourceHandle HdCylinderSchema::GetRadiusTop() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770420"></a>

## HdCylinderSchema::GetRadiusBottom

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cylinderSchema.h, строка 93 · prototype

```
HD_API HdDoubleDataSourceHandle HdCylinderSchema::GetRadiusBottom() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770421"></a>

## HdCylinderSchema::GetAxis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cylinderSchema.h, строка 96 · prototype

```
HD_API HdTokenDataSourceHandle HdCylinderSchema::GetAxis() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770422"></a>

## HdCylinderSchema::GetSchemaToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cylinderSchema.h, строка 106 · prototype

```
HD_API const TfToken & HdCylinderSchema::GetSchemaToken()
```

Реализация для этой записи пока не установлена.

<a id="sym-770423"></a>

## HdCylinderSchema::GetDefaultLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cylinderSchema.h, строка 111 · prototype

```
HD_API const HdDataSourceLocator & HdCylinderSchema::GetDefaultLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-770424"></a>

## HdCylinderSchema::BuildRetained

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cylinderSchema.h, строка 127 · prototype

```
HD_API HdContainerDataSourceHandle HdCylinderSchema::BuildRetained(const HdDoubleDataSourceHandle & height,const HdDoubleDataSourceHandle & radius,const HdDoubleDataSourceHandle & radiusTop,const HdDoubleDataSourceHandle & radiusBottom,const HdTokenDataSourceHandle & axis)
```

Реализация для этой записи пока не установлена.

<a id="sym-770425"></a>

## HdCylinderSchema::Builder::SetHeight

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cylinderSchema.h, строка 145 · prototype

```
HD_API Builder & HdCylinderSchema::Builder::SetHeight(const HdDoubleDataSourceHandle & height)
```

Реализация для этой записи пока не установлена.

<a id="sym-770426"></a>

## HdCylinderSchema::Builder::SetRadius

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cylinderSchema.h, строка 148 · prototype

```
HD_API Builder & HdCylinderSchema::Builder::SetRadius(const HdDoubleDataSourceHandle & radius)
```

Реализация для этой записи пока не установлена.

<a id="sym-770427"></a>

## HdCylinderSchema::Builder::SetRadiusTop

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cylinderSchema.h, строка 151 · prototype

```
HD_API Builder & HdCylinderSchema::Builder::SetRadiusTop(const HdDoubleDataSourceHandle & radiusTop)
```

Реализация для этой записи пока не установлена.

<a id="sym-770428"></a>

## HdCylinderSchema::Builder::SetRadiusBottom

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cylinderSchema.h, строка 154 · prototype

```
HD_API Builder & HdCylinderSchema::Builder::SetRadiusBottom(const HdDoubleDataSourceHandle & radiusBottom)
```

Реализация для этой записи пока не установлена.

<a id="sym-770429"></a>

## HdCylinderSchema::Builder::SetAxis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cylinderSchema.h, строка 157 · prototype

```
HD_API Builder & HdCylinderSchema::Builder::SetAxis(const HdTokenDataSourceHandle & axis)
```

Реализация для этой записи пока не установлена.

<a id="sym-770430"></a>

## HdCylinderSchema::Builder::Build

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cylinderSchema.h, строка 162 · prototype

```
HD_API HdContainerDataSourceHandle HdCylinderSchema::Builder::Build()
```

Реализация для этой записи пока не установлена.

<a id="sym-770431"></a>

## HdCylinderSchema::BuildAxisDataSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/cylinderSchema.h, строка 181 · prototype

```
HD_API HdTokenDataSourceHandle HdCylinderSchema::BuildAxisDataSource(const TfToken & axis)
```

Реализация для этой записи пока не установлена.

<a id="sym-770432"></a>

## HdDataSourceBase::HD_DECLARE_DATASOURCE_ABSTRACT

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSource.h, строка 83 · prototype

```
HdDataSourceBase::HD_DECLARE_DATASOURCE_ABSTRACT(HdDataSourceBase)
```

[Одноимённые определения макроса](macros.md#macro-619)

<a id="sym-770433"></a>

## HD_DECLARE_DATASOURCE_HANDLES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSource.h, строка 89 · prototype

```
HD_DECLARE_DATASOURCE_HANDLES(HdDataSourceBase)
```

[Одноимённые определения макроса](macros.md#macro-620)

<a id="sym-770434"></a>

## HdContainerDataSource::HD_DECLARE_DATASOURCE_ABSTRACT

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSource.h, строка 101 · prototype

```
HdContainerDataSource::HD_DECLARE_DATASOURCE_ABSTRACT(HdContainerDataSource)
```

[Одноимённые определения макроса](macros.md#macro-619)

<a id="sym-770435"></a>

## HdContainerDataSource::GetNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSource.h, строка 105 · prototype

```
TfTokenVector HdContainerDataSource::GetNames()
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-770436"></a>

## HdContainerDataSource::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSource.h, строка 109 · prototype

```
HdDataSourceBaseHandle HdContainerDataSource::Get(const TfToken & name)
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-770437"></a>

## HdContainerDataSource::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSource.h, строка 116 · prototype

```
HD_API HdDataSourceBaseHandle HdContainerDataSource::Get(const Handle & container,const HdDataSourceLocator & locator)
```

Реализация для этой записи пока не установлена.

<a id="sym-770438"></a>

## HD_DECLARE_DATASOURCE_HANDLES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSource.h, строка 121 · prototype

```
HD_DECLARE_DATASOURCE_HANDLES(HdContainerDataSource)
```

[Одноимённые определения макроса](macros.md#macro-620)

<a id="sym-770439"></a>

## HdVectorDataSource::HD_DECLARE_DATASOURCE_ABSTRACT

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSource.h, строка 133 · prototype

```
HdVectorDataSource::HD_DECLARE_DATASOURCE_ABSTRACT(HdVectorDataSource)
```

[Одноимённые определения макроса](macros.md#macro-619)

<a id="sym-770440"></a>

## HdVectorDataSource::GetNumElements

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSource.h, строка 137 · prototype

```
size_t HdVectorDataSource::GetNumElements()
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-770441"></a>

## HdVectorDataSource::GetElement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSource.h, строка 142 · prototype

```
HdDataSourceBaseHandle HdVectorDataSource::GetElement(size_t element)
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-770442"></a>

## HD_DECLARE_DATASOURCE_HANDLES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSource.h, строка 145 · prototype

```
HD_DECLARE_DATASOURCE_HANDLES(HdVectorDataSource)
```

[Одноимённые определения макроса](macros.md#macro-620)

<a id="sym-770443"></a>

## HdSampledDataSource::HD_DECLARE_DATASOURCE_ABSTRACT

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSource.h, строка 155 · prototype

```
HdSampledDataSource::HD_DECLARE_DATASOURCE_ABSTRACT(HdSampledDataSource)
```

[Одноимённые определения макроса](macros.md#macro-619)

<a id="sym-770444"></a>

## HdSampledDataSource::GetValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSource.h, строка 164 · prototype

```
VtValue HdSampledDataSource::GetValue(Time shutterOffset)
```

Явное объявление · строки 164–164

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-770445"></a>

## HdSampledDataSource::GetContributingSampleTimesForInterval

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSource.h, строка 179 · prototype

```
bool HdSampledDataSource::GetContributingSampleTimesForInterval(Time startTime,Time endTime,std::vector<Time> * outSampleTimes)
```

Явное объявление · строки 179–179

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-770446"></a>

## HD_DECLARE_DATASOURCE_HANDLES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSource.h, строка 185 · prototype

```
HD_DECLARE_DATASOURCE_HANDLES(HdSampledDataSource)
```

[Одноимённые определения макроса](macros.md#macro-620)

<a id="sym-770447"></a>

## HdTypedSampledDataSource::HD_DECLARE_DATASOURCE_ABSTRACT

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSource.h, строка 195 · prototype

```
HdTypedSampledDataSource::HD_DECLARE_DATASOURCE_ABSTRACT(HdTypedSampledDataSource<T>)
```

[Одноимённые определения макроса](macros.md#macro-619)

<a id="sym-770448"></a>

## HdTypedSampledDataSource::GetTypedValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSource.h, строка 200 · prototype

```
T HdTypedSampledDataSource::GetTypedValue(Time shutterOffset)
```

Явное объявление · строки 200–200

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-770449"></a>

## HdBlockDataSource::HD_DECLARE_DATASOURCE

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSource.h, строка 214 · prototype

```
HdBlockDataSource::HD_DECLARE_DATASOURCE(HdBlockDataSource)
```

[Одноимённые определения макроса](macros.md#macro-618)

<a id="sym-770450"></a>

## HdBlockDataSource::HdBlockDataSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSource.h, строка 216 · function

```
HdBlockDataSource::HdBlockDataSource()
```

AST · строки 216–216

```
216 Пустое тело функции.
```

<a id="sym-770451"></a>

## HD_DECLARE_DATASOURCE_HANDLES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSource.h, строка 219 · prototype

```
HD_DECLARE_DATASOURCE_HANDLES(HdBlockDataSource)
```

[Одноимённые определения макроса](macros.md#macro-620)

<a id="sym-770452"></a>

## HdGetMergedContributingSampleTimesForInterval

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSource.h, строка 226 · prototype

```
HD_API bool HdGetMergedContributingSampleTimesForInterval(size_t count,const HdSampledDataSourceHandle * inputDataSources,HdSampledDataSource::Time startTime,HdSampledDataSource::Time endTime,std::vector<HdSampledDataSource::Time> * outSampleTimes)
```

Реализация для этой записи пока не установлена.

<a id="sym-770453"></a>

## HdDebugPrintDataSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSource.h, строка 236 · prototype

```
HD_API void HdDebugPrintDataSource(std::ostream &,HdDataSourceBaseHandle,int indentLevel=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-770454"></a>

## HdDebugPrintDataSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSource.h, строка 244 · prototype

```
HD_API void HdDebugPrintDataSource(HdDataSourceBaseHandle,int indentLevel=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-770455"></a>

## HdDataSourceHash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceHash.h, строка 30 · prototype

```
HD_API HdDataSourceHashType HdDataSourceHash(HdDataSourceBaseHandle const & ds,const HdSampledDataSource::Time startTime,const HdSampledDataSource::Time endTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-770456"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLegacyPrim.h, строка 33 · prototype

```
TF_DECLARE_PUBLIC_TOKENS(HdLegacyPrimTypeTokens,HD_API,HD_LEGACY_PRIMTYPE_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-770457"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLegacyPrim.h, строка 42 · prototype

```
TF_DECLARE_PUBLIC_TOKENS(HdLegacyFlagTokens,HD_API,HD_LEGACY_FLAG_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-770458"></a>

## HdDataSourceLegacyPrim::HD_DECLARE_DATASOURCE

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLegacyPrim.h, строка 54 · prototype

```
HdDataSourceLegacyPrim::HD_DECLARE_DATASOURCE(HdDataSourceLegacyPrim)
```

[Одноимённые определения макроса](macros.md#macro-618)

<a id="sym-770459"></a>

## HdDataSourceLegacyPrim::GetNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLegacyPrim.h, строка 56 · prototype

```
TfTokenVector HdDataSourceLegacyPrim::GetNames()
```

Реализация для этой записи пока не установлена.

<a id="sym-770460"></a>

## HdDataSourceLegacyPrim::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLegacyPrim.h, строка 57 · prototype

```
HdDataSourceBaseHandle HdDataSourceLegacyPrim::Get(const TfToken & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-770461"></a>

## HdDataSourceLegacyPrim::PrimDirtied

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLegacyPrim.h, строка 61 · prototype

```
void HdDataSourceLegacyPrim::PrimDirtied(const HdDataSourceLocatorSet & locators)
```

Комментарий исходника

```
This clears internal cached values and is currently called only by
HdLegacyPrimSceneIndex in response to its own DirtyPrims method
```

<a id="sym-770462"></a>

## HdDataSourceLegacyPrim::GetCachedLocators

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLegacyPrim.h, строка 64 · prototype

```
const HdDataSourceLocatorSet & HdDataSourceLegacyPrim::GetCachedLocators()
```

Комментарий исходника

```
Return which locators PrimDirtied will respond to...
```

<a id="sym-770463"></a>

## HdDataSourceLegacyPrim::HdDataSourceLegacyPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLegacyPrim.h, строка 67 · prototype

```
HdDataSourceLegacyPrim::HdDataSourceLegacyPrim(const SdfPath & id,const TfToken & type,HdSceneDelegate * sceneDelegate)
```

Реализация для этой записи пока не установлена.

<a id="sym-770464"></a>

## HdDataSourceLegacyPrim::_GetPrimvarsDataSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLegacyPrim.h, строка 73 · prototype

```
HdDataSourceBaseHandle HdDataSourceLegacyPrim::_GetPrimvarsDataSource()
```

Реализация для этой записи пока не установлена.

<a id="sym-770465"></a>

## HdDataSourceLegacyPrim::_GetExtComputationPrimvarsDataSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLegacyPrim.h, строка 74 · prototype

```
HdDataSourceBaseHandle HdDataSourceLegacyPrim::_GetExtComputationPrimvarsDataSource()
```

Реализация для этой записи пока не установлена.

<a id="sym-770466"></a>

## HdDataSourceLegacyPrim::_GetMaterialBindingsDataSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLegacyPrim.h, строка 75 · prototype

```
HdDataSourceBaseHandle HdDataSourceLegacyPrim::_GetMaterialBindingsDataSource()
```

Реализация для этой записи пока не установлена.

<a id="sym-770467"></a>

## HdDataSourceLegacyPrim::_GetXformDataSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLegacyPrim.h, строка 76 · prototype

```
HdDataSourceBaseHandle HdDataSourceLegacyPrim::_GetXformDataSource()
```

Реализация для этой записи пока не установлена.

<a id="sym-770468"></a>

## HdDataSourceLegacyPrim::_GetMaterialDataSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLegacyPrim.h, строка 77 · prototype

```
HdDataSourceBaseHandle HdDataSourceLegacyPrim::_GetMaterialDataSource()
```

Реализация для этой записи пока не установлена.

<a id="sym-770469"></a>

## HdDataSourceLegacyPrim::_GetIntegratorDataSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLegacyPrim.h, строка 78 · prototype

```
HdDataSourceBaseHandle HdDataSourceLegacyPrim::_GetIntegratorDataSource()
```

Реализация для этой записи пока не установлена.

<a id="sym-770470"></a>

## HdDataSourceLegacyPrim::_GetSampleFilterDataSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLegacyPrim.h, строка 79 · prototype

```
HdDataSourceBaseHandle HdDataSourceLegacyPrim::_GetSampleFilterDataSource()
```

Реализация для этой записи пока не установлена.

<a id="sym-770471"></a>

## HdDataSourceLegacyPrim::_GetDisplayFilterDataSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLegacyPrim.h, строка 80 · prototype

```
HdDataSourceBaseHandle HdDataSourceLegacyPrim::_GetDisplayFilterDataSource()
```

Реализация для этой записи пока не установлена.

<a id="sym-770472"></a>

## HdDataSourceLegacyPrim::_GetDisplayStyleDataSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLegacyPrim.h, строка 81 · prototype

```
HdDataSourceBaseHandle HdDataSourceLegacyPrim::_GetDisplayStyleDataSource()
```

Реализация для этой записи пока не установлена.

<a id="sym-770473"></a>

## HdDataSourceLegacyPrim::_GetInstancedByDataSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLegacyPrim.h, строка 82 · prototype

```
HdDataSourceBaseHandle HdDataSourceLegacyPrim::_GetInstancedByDataSource()
```

Реализация для этой записи пока не установлена.

<a id="sym-770474"></a>

## HdDataSourceLegacyPrim::_GetInstancerTopologyDataSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLegacyPrim.h, строка 83 · prototype

```
HdDataSourceBaseHandle HdDataSourceLegacyPrim::_GetInstancerTopologyDataSource()
```

Реализация для этой записи пока не установлена.

<a id="sym-770475"></a>

## HdDataSourceLegacyPrim::_GetVolumeFieldBindingDataSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLegacyPrim.h, строка 84 · prototype

```
HdDataSourceBaseHandle HdDataSourceLegacyPrim::_GetVolumeFieldBindingDataSource()
```

Реализация для этой записи пока не установлена.

<a id="sym-770476"></a>

## HdDataSourceLegacyPrim::_GetCoordSysBindingDataSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLegacyPrim.h, строка 85 · prototype

```
HdDataSourceBaseHandle HdDataSourceLegacyPrim::_GetCoordSysBindingDataSource()
```

Реализация для этой записи пока не установлена.

<a id="sym-770477"></a>

## HdDataSourceLegacyPrim::_GetVisibilityDataSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLegacyPrim.h, строка 86 · prototype

```
HdDataSourceBaseHandle HdDataSourceLegacyPrim::_GetVisibilityDataSource()
```

Реализация для этой записи пока не установлена.

<a id="sym-770478"></a>

## HdDataSourceLegacyPrim::_GetPurposeDataSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLegacyPrim.h, строка 87 · prototype

```
HdDataSourceBaseHandle HdDataSourceLegacyPrim::_GetPurposeDataSource()
```

Реализация для этой записи пока не установлена.

<a id="sym-770479"></a>

## HdDataSourceLegacyPrim::_GetExtentDataSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLegacyPrim.h, строка 88 · prototype

```
HdDataSourceBaseHandle HdDataSourceLegacyPrim::_GetExtentDataSource()
```

Реализация для этой записи пока не установлена.

<a id="sym-770480"></a>

## HdDataSourceLegacyPrim::_GetCategoriesDataSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLegacyPrim.h, строка 89 · prototype

```
HdDataSourceBaseHandle HdDataSourceLegacyPrim::_GetCategoriesDataSource()
```

Реализация для этой записи пока не установлена.

<a id="sym-770481"></a>

## HdDataSourceLegacyPrim::_GetInstanceCategoriesDataSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLegacyPrim.h, строка 90 · prototype

```
HdDataSourceBaseHandle HdDataSourceLegacyPrim::_GetInstanceCategoriesDataSource()
```

Реализация для этой записи пока не установлена.

<a id="sym-770482"></a>

## HdDataSourceLegacyPrim::_IsLight

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLegacyPrim.h, строка 92 · prototype

```
bool HdDataSourceLegacyPrim::_IsLight()
```

Реализация для этой записи пока не установлена.

<a id="sym-770483"></a>

## HdDataSourceLegacyPrim::_IsInstanceable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLegacyPrim.h, строка 93 · prototype

```
bool HdDataSourceLegacyPrim::_IsInstanceable()
```

Реализация для этой записи пока не установлена.

<a id="sym-770484"></a>

## HD_DECLARE_DATASOURCE_HANDLES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLegacyPrim.h, строка 114 · prototype

```
HD_DECLARE_DATASOURCE_HANDLES(HdDataSourceLegacyPrim)
```

[Одноимённые определения макроса](macros.md#macro-620)

<a id="sym-770485"></a>

## HdLegacyPrimTypeIsVolumeField

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLegacyPrim.h, строка 116 · prototype

```
bool HdLegacyPrimTypeIsVolumeField(TfToken const & primType)
```

Реализация для этой записи пока не установлена.

<a id="sym-770486"></a>

## HdDataSourceLegacyTaskPrim::HD_DECLARE_DATASOURCE

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLegacyTaskPrim.h, строка 31 · prototype

```
HdDataSourceLegacyTaskPrim::HD_DECLARE_DATASOURCE(HdDataSourceLegacyTaskPrim)
```

[Одноимённые определения макроса](macros.md#macro-618)

<a id="sym-770487"></a>

## HdDataSourceLegacyTaskPrim::GetNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLegacyTaskPrim.h, строка 35 · prototype

```
TfTokenVector HdDataSourceLegacyTaskPrim::GetNames()
```

Реализация для этой записи пока не установлена.

<a id="sym-770488"></a>

## HdDataSourceLegacyTaskPrim::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLegacyTaskPrim.h, строка 36 · prototype

```
HdDataSourceBaseHandle HdDataSourceLegacyTaskPrim::Get(const TfToken & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-770489"></a>

## HdDataSourceLegacyTaskPrim::HdDataSourceLegacyTaskPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLegacyTaskPrim.h, строка 39 · prototype

```
HdDataSourceLegacyTaskPrim::HdDataSourceLegacyTaskPrim(const SdfPath & id,HdSceneDelegate * sceneDelegate,HdLegacyTaskFactorySharedPtr factory)
```

Реализация для этой записи пока не установлена.

<a id="sym-770490"></a>

## HD_DECLARE_DATASOURCE_HANDLES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLegacyTaskPrim.h, строка 49 · prototype

```
HD_DECLARE_DATASOURCE_HANDLES(HdDataSourceLegacyTaskPrim)
```

[Одноимённые определения макроса](macros.md#macro-620)

<a id="sym-770491"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 49 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(HdDataSourceLocatorSentinelTokens,HD_API,HD_DATA_SOURCE_LOCATOR_SENTINEL_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

Комментарий исходника

```
Special tokens in a data source locator.

HdDataSourceLocatorSentinelTokens->container indicates that
the container data source needs to be refetched even though none of
its contained data sources have changed unless indicated by another
data source locator.

For example, assume that MyFilteringSceneIndex::GetPrim("/MyPrim")
previously returned the result from the input scene index but now
returns
HdContainerDataSourceEditor(_GetInputScene()->GetPrim("/MyPrim"))
.Set(HdDataSourceLocator("foo", "bar", "mySource"), mySource)
.Finish().
Then it needs to send prims dirtied with
HdDataSourceLocatorSet{
HdDataSourceLocator(
HdDataSourceLocatorSentinelTokens->container),
HdDataSourceLocator(
"foo", HdDataSourceLocatorSentinelTokens->container),
HdDataSourceLocator(
"foo", "bar", HdDataSourceLocatorSentinelTokens->container),
HdDataSourceLocator(
"foo", "bar", "mySource")}.
```

<a id="sym-770492"></a>

## HdDataSourceLocator::EmptyLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 67 · prototype

```
HD_API const HdDataSourceLocator & HdDataSourceLocator::EmptyLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-770493"></a>

## HdDataSourceLocator::HdDataSourceLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 74 · prototype

```
HD_API HdDataSourceLocator::HdDataSourceLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-770494"></a>

## HdDataSourceLocator::HdDataSourceLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 84 · prototype

```
HD_API HdDataSourceLocator::HdDataSourceLocator(const TfToken & t1)
```

Реализация для этой записи пока не установлена.

<a id="sym-770495"></a>

## HdDataSourceLocator::HdDataSourceLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 86 · prototype

```
HD_API HdDataSourceLocator::HdDataSourceLocator(const TfToken & t1,const TfToken & t2)
```

Реализация для этой записи пока не установлена.

<a id="sym-770496"></a>

## HdDataSourceLocator::HdDataSourceLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 88 · prototype

```
HD_API HdDataSourceLocator::HdDataSourceLocator(const TfToken & t1,const TfToken & t2,const TfToken & t3)
```

Реализация для этой записи пока не установлена.

<a id="sym-770497"></a>

## HdDataSourceLocator::HdDataSourceLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 91 · prototype

```
HD_API HdDataSourceLocator::HdDataSourceLocator(const TfToken & t1,const TfToken & t2,const TfToken & t3,const TfToken & t4)
```

Реализация для этой записи пока не установлена.

<a id="sym-770498"></a>

## HdDataSourceLocator::HdDataSourceLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 94 · prototype

```
HD_API HdDataSourceLocator::HdDataSourceLocator(const TfToken & t1,const TfToken & t2,const TfToken & t3,const TfToken & t4,const TfToken & t5)
```

Реализация для этой записи пока не установлена.

<a id="sym-770499"></a>

## HdDataSourceLocator::HdDataSourceLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 97 · prototype

```
HD_API HdDataSourceLocator::HdDataSourceLocator(const TfToken & t1,const TfToken & t2,const TfToken & t3,const TfToken & t4,const TfToken & t5,const TfToken & t6)
```

Реализация для этой записи пока не установлена.

<a id="sym-770500"></a>

## HdDataSourceLocator::HdDataSourceLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 105 · prototype

```
HD_API HdDataSourceLocator::HdDataSourceLocator(size_t count,const TfToken * tokens)
```

Реализация для этой записи пока не установлена.

<a id="sym-770501"></a>

## HdDataSourceLocator::HdDataSourceLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 108 · prototype

```
HdDataSourceLocator::HdDataSourceLocator(const HdDataSourceLocator & rhs)
```

Явное объявление · строки 108–108

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-770502"></a>

## HdDataSourceLocator::GetElementCount

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 112 · prototype

```
HD_API size_t HdDataSourceLocator::GetElementCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770503"></a>

## HdDataSourceLocator::GetElement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 119 · prototype

```
HD_API const TfToken & HdDataSourceLocator::GetElement(size_t i) const
```

Реализация для этой записи пока не установлена.

<a id="sym-770504"></a>

## HdDataSourceLocator::GetFirstElement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 123 · prototype

```
HD_API const TfToken & HdDataSourceLocator::GetFirstElement() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770505"></a>

## HdDataSourceLocator::GetLastElement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 127 · prototype

```
HD_API const TfToken & HdDataSourceLocator::GetLastElement() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770506"></a>

## HdDataSourceLocator::ReplaceLastElement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 134 · prototype

```
HD_API HdDataSourceLocator HdDataSourceLocator::ReplaceLastElement(const TfToken & name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-770507"></a>

## HdDataSourceLocator::RemoveLastElement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 140 · prototype

```
HD_API HdDataSourceLocator HdDataSourceLocator::RemoveLastElement() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770508"></a>

## HdDataSourceLocator::RemoveFirstElement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 146 · prototype

```
HD_API HdDataSourceLocator HdDataSourceLocator::RemoveFirstElement() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770509"></a>

## HdDataSourceLocator::Append

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 150 · prototype

```
HD_API HdDataSourceLocator HdDataSourceLocator::Append(const TfToken & name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-770510"></a>

## HdDataSourceLocator::Append

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 154 · prototype

```
HD_API HdDataSourceLocator HdDataSourceLocator::Append(const HdDataSourceLocator & locator) const
```

Реализация для этой записи пока не установлена.

<a id="sym-770511"></a>

## HdDataSourceLocator::Prepend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 158 · prototype

```
HD_API HdDataSourceLocator HdDataSourceLocator::Prepend(const TfToken & name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-770512"></a>

## HdDataSourceLocator::Prepend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 162 · prototype

```
HD_API HdDataSourceLocator HdDataSourceLocator::Prepend(const HdDataSourceLocator & locator) const
```

Реализация для этой записи пока не установлена.

<a id="sym-770513"></a>

## HdDataSourceLocator::HasPrefix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 168 · prototype

```
HD_API bool HdDataSourceLocator::HasPrefix(const HdDataSourceLocator & prefix) const
```

Реализация для этой записи пока не установлена.

<a id="sym-770514"></a>

## HdDataSourceLocator::GetCommonPrefix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 174 · prototype

```
HD_API HdDataSourceLocator HdDataSourceLocator::GetCommonPrefix(const HdDataSourceLocator & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-770515"></a>

## HdDataSourceLocator::ReplacePrefix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 180 · prototype

```
HD_API HdDataSourceLocator HdDataSourceLocator::ReplacePrefix(const HdDataSourceLocator & oldPrefix,const HdDataSourceLocator & newPrefix) const
```

Реализация для этой записи пока не установлена.

<a id="sym-770516"></a>

## HdDataSourceLocator::Intersects

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 189 · prototype

```
HD_API bool HdDataSourceLocator::Intersects(const HdDataSourceLocator & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-770517"></a>

## HdDataSourceLocator::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 191 · function

```
bool HdDataSourceLocator::operator ==(const HdDataSourceLocator & rhs) const
```

Результат определяет оператор == для левого операнда _tokens и правого операнда rhs._tokens.

AST · строки 191–193

```
192 Возвращает _tokens == rhs._tokens
```

<a id="sym-770518"></a>

## HdDataSourceLocator::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 195 · function

```
bool HdDataSourceLocator::operator !=(const HdDataSourceLocator & rhs) const
```

Результат определяет оператор != для левого операнда _tokens и правого операнда rhs._tokens.

AST · строки 195–197

```
196 Возвращает _tokens != rhs._tokens
```

<a id="sym-770519"></a>

## HdDataSourceLocator::operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 201 · prototype

```
HD_API bool HdDataSourceLocator::operator <(const HdDataSourceLocator & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-770520"></a>

## HdDataSourceLocator::IsEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 203 · function

```
bool HdDataSourceLocator::IsEmpty() const
```

Возвращает результат _tokens.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–205

```
204 Возвращает _tokens.empty()
```

<a id="sym-770521"></a>

## HdDataSourceLocator::GetString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 211 · prototype

```
HD_API std::string HdDataSourceLocator::GetString(const char * delimiter="/") const
```

Реализация для этой записи пока не установлена.

<a id="sym-770522"></a>

## TfHashAppend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 214 · function

```
void TfHashAppend(HashState & h,HdDataSourceLocator const & myObj)
```

AST · строки 214–216

```
215 Вызывает h.AppendContiguous(myObj._tokens.data(), myObj._tokens.size())
```

<a id="sym-770523"></a>

## HdDataSourceLocator::Hash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 218 · prototype

```
size_t HdDataSourceLocator::Hash() const
```

[Разбор связанной реализации](symbols-0771.md#sym-770524)

<a id="sym-770524"></a>

## HdDataSourceLocator::Hash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 226 · function

```
size_t HdDataSourceLocator::Hash() const
```

AST · строки 226–229

```
228 Возвращает TfHash()(*this)
```

<a id="sym-770525"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 231 · prototype

```
HD_API std::ostream & operator <<(std::ostream & out,const HdDataSourceLocator & self)
```

Реализация для этой записи пока не установлена.

<a id="sym-770526"></a>

## HdDataSourceLocatorSet::HdDataSourceLocatorSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 258 · function

```
HdDataSourceLocatorSet::HdDataSourceLocatorSet()
```

AST · строки 258–258

```
258 Пустое тело функции.
```

<a id="sym-770527"></a>

## HdDataSourceLocatorSet::UniversalSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 262 · prototype

```
HD_API const HdDataSourceLocatorSet & HdDataSourceLocatorSet::UniversalSet()
```

Реализация для этой записи пока не установлена.

<a id="sym-770528"></a>

## HdDataSourceLocatorSet::HdDataSourceLocatorSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 265 · prototype

```
HD_API HdDataSourceLocatorSet::HdDataSourceLocatorSet(const HdDataSourceLocator & locator)
```

Реализация для этой записи пока не установлена.

<a id="sym-770529"></a>

## HdDataSourceLocatorSet::HdDataSourceLocatorSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 269 · prototype

```
HD_API HdDataSourceLocatorSet::HdDataSourceLocatorSet(const std::initializer_list<const HdDataSourceLocator> & l)
```

Реализация для этой записи пока не установлена.

<a id="sym-770530"></a>

## HdDataSourceLocatorSet::HdDataSourceLocatorSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 273 · prototype

```
HdDataSourceLocatorSet::HdDataSourceLocatorSet(const HdDataSourceLocatorSet & rhs)
```

Явное объявление · строки 273–273

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-770531"></a>

## HdDataSourceLocatorSet::HdDataSourceLocatorSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 276 · prototype

```
HdDataSourceLocatorSet::HdDataSourceLocatorSet(HdDataSourceLocatorSet && rhs)
```

Явное объявление · строки 276–276

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-770532"></a>

## HdDataSourceLocatorSet::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 279 · prototype

```
HdDataSourceLocatorSet & HdDataSourceLocatorSet::operator =(HdDataSourceLocatorSet && rhs)
```

Явное объявление · строки 279–279

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-770533"></a>

## HdDataSourceLocatorSet::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 282 · prototype

```
HdDataSourceLocatorSet & HdDataSourceLocatorSet::operator =(const HdDataSourceLocatorSet & rhs)
```

Явное объявление · строки 282–282

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-770534"></a>

## HdDataSourceLocatorSet::insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 286 · prototype

```
HD_API void HdDataSourceLocatorSet::insert(const HdDataSourceLocator & locator)
```

Реализация для этой записи пока не установлена.

<a id="sym-770535"></a>

## HdDataSourceLocatorSet::insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 290 · prototype

```
HD_API void HdDataSourceLocatorSet::insert(const HdDataSourceLocatorSet & locatorSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-770536"></a>

## HdDataSourceLocatorSet::insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 294 · prototype

```
HD_API void HdDataSourceLocatorSet::insert(HdDataSourceLocatorSet && locatorSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-770537"></a>

## HdDataSourceLocatorSet::append

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 299 · prototype

```
HD_API void HdDataSourceLocatorSet::append(const HdDataSourceLocator & locator)
```

Реализация для этой записи пока не установлена.

<a id="sym-770538"></a>

## HdDataSourceLocatorSet::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 301 · function

```
bool HdDataSourceLocatorSet::operator ==(const HdDataSourceLocatorSet & rhs) const
```

Результат определяет оператор == для левого операнда _locators и правого операнда rhs._locators.

AST · строки 301–303

```
302 Возвращает _locators == rhs._locators
```

<a id="sym-770539"></a>

## HdDataSourceLocatorSet::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 305 · function

```
bool HdDataSourceLocatorSet::operator !=(const HdDataSourceLocatorSet & rhs) const
```

AST · строки 305–307

```
306 Возвращает !(*this == rhs)
```

<a id="sym-770540"></a>

## HdDataSourceLocatorSet::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 312 · prototype

```
HD_API const_iterator HdDataSourceLocatorSet::begin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770541"></a>

## HdDataSourceLocatorSet::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 314 · prototype

```
HD_API const_iterator HdDataSourceLocatorSet::end() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770542"></a>

## HdDataSourceLocatorSet::Intersects

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 323 · prototype

```
HD_API bool HdDataSourceLocatorSet::Intersects(const HdDataSourceLocator & locator) const
```

Реализация для этой записи пока не установлена.

<a id="sym-770543"></a>

## HdDataSourceLocatorSet::Intersects

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 332 · prototype

```
HD_API bool HdDataSourceLocatorSet::Intersects(const HdDataSourceLocatorSet & locatorSet) const
```

Реализация для этой записи пока не установлена.

<a id="sym-770544"></a>

## HdDataSourceLocatorSet::IsEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 336 · prototype

```
HD_API bool HdDataSourceLocatorSet::IsEmpty() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770545"></a>

## HdDataSourceLocatorSet::Contains

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 344 · prototype

```
HD_API bool HdDataSourceLocatorSet::Contains(const HdDataSourceLocator & locator) const
```

Реализация для этой записи пока не установлена.

<a id="sym-770546"></a>

## HdDataSourceLocatorSet::ReplacePrefix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 351 · prototype

```
HD_API HdDataSourceLocatorSet HdDataSourceLocatorSet::ReplacePrefix(const HdDataSourceLocator & oldPrefix,const HdDataSourceLocator & newPrefix) const
```

Реализация для этой записи пока не установлена.

<a id="sym-770547"></a>

## HdDataSourceLocatorSet::Intersection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 370 · prototype

```
HD_API IntersectionView HdDataSourceLocatorSet::Intersection(const HdDataSourceLocator & locator) const
```

Реализация для этой записи пока не установлена.

<a id="sym-770548"></a>

## HdDataSourceLocatorSet::_Normalize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 374 · prototype

```
void HdDataSourceLocatorSet::_Normalize()
```

Комментарий исходника

```
Sort and uniquify it.
```

<a id="sym-770549"></a>

## HdDataSourceLocatorSet::_InsertAndDeleteSuffixes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 376 · prototype

```
void HdDataSourceLocatorSet::_InsertAndDeleteSuffixes(_Locators::iterator * position,const HdDataSourceLocator & locator)
```

Реализация для этой записи пока не установлена.

<a id="sym-770550"></a>

## HdDataSourceLocatorSet::_FirstIntersection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 379 · prototype

```
const_iterator HdDataSourceLocatorSet::_FirstIntersection(const HdDataSourceLocator & locator) const
```

Реализация для этой записи пока не установлена.

<a id="sym-770551"></a>

## HdDataSourceLocatorSet::IntersectionIterator::IntersectionIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 395 · function

```
HdDataSourceLocatorSet::IntersectionIterator::IntersectionIterator()
```

AST · строки 395–398

```
396 Инициализирует — : _isFirst(false)
397 Пустое тело функции.
```

<a id="sym-770552"></a>

## HdDataSourceLocatorSet::IntersectionIterator::IntersectionIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 400 · function

```
HdDataSourceLocatorSet::IntersectionIterator::IntersectionIterator(const bool isFirst,const const_iterator & iterator,const const_iterator & end,const HdDataSourceLocator & locator)
```

AST · строки 400–409

```
404 Инициализирует — : _isFirst(isFirst) , _iterator(iterator) , _end(end) , _locator(locator)
408 Пустое тело функции.
```

<a id="sym-770553"></a>

## HdDataSourceLocatorSet::IntersectionIterator::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 412 · prototype

```
HD_API const HdDataSourceLocator & HdDataSourceLocatorSet::IntersectionIterator::operator *() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770554"></a>

## HdDataSourceLocatorSet::IntersectionIterator::operator ->

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 414 · function

```
const HdDataSourceLocator * HdDataSourceLocatorSet::IntersectionIterator::operator ->() const
```

Возвращает результат std::addressof с аргументами **this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 414–417

```
416 Возвращает std::addressof(**this)
```

<a id="sym-770555"></a>

## HdDataSourceLocatorSet::IntersectionIterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 420 · prototype

```
HD_API IntersectionIterator & HdDataSourceLocatorSet::IntersectionIterator::operator ++()
```

Реализация для этой записи пока не установлена.

<a id="sym-770556"></a>

## HdDataSourceLocatorSet::IntersectionIterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 423 · prototype

```
HD_API IntersectionIterator HdDataSourceLocatorSet::IntersectionIterator::operator ++(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-770557"></a>

## HdDataSourceLocatorSet::IntersectionIterator::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 425 · function

```
bool HdDataSourceLocatorSet::IntersectionIterator::operator ==(const IntersectionIterator & other) const
```

Результат определяет оператор == для левого операнда _iterator и правого операнда other._iterator.

AST · строки 425–428

```
427 Возвращает _iterator == other._iterator
```

<a id="sym-770558"></a>

## HdDataSourceLocatorSet::IntersectionIterator::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 430 · function

```
bool HdDataSourceLocatorSet::IntersectionIterator::operator !=(const IntersectionIterator & other) const
```

Результат определяет оператор != для левого операнда _iterator и правого операнда other._iterator.

AST · строки 430–433

```
432 Возвращает _iterator != other._iterator
```

<a id="sym-770559"></a>

## HdDataSourceLocatorSet::IntersectionView::IntersectionView

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 445 · function

```
HdDataSourceLocatorSet::IntersectionView::IntersectionView(const IntersectionIterator & begin,const IntersectionIterator & end)
```

AST · строки 445–450

```
447 Инициализирует — : _begin(begin) , _end(end)
449 Пустое тело функции.
```

<a id="sym-770560"></a>

## HdDataSourceLocatorSet::IntersectionView::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 452 · function

```
const IntersectionIterator & HdDataSourceLocatorSet::IntersectionView::begin() const
```

Границы Ctags · строки 452–452

```
452 Возвращает _begin
```

<a id="sym-770561"></a>

## HdDataSourceLocatorSet::IntersectionView::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 454 · function

```
const IntersectionIterator & HdDataSourceLocatorSet::IntersectionView::end() const
```

Границы Ctags · строки 454–454

```
454 Возвращает _end
```

<a id="sym-770562"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceLocator.h, строка 461 · prototype

```
HD_API std::ostream & operator <<(std::ostream & out,const HdDataSourceLocatorSet & self)
```

Реализация для этой записи пока не установлена.

<a id="sym-770563"></a>

## HdDataSourceMaterialNetworkInterface::HdDataSourceMaterialNetworkInterface

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceMaterialNetworkInterface.h, строка 33 · function

```
HdDataSourceMaterialNetworkInterface::HdDataSourceMaterialNetworkInterface(const SdfPath & materialPrimPath,const HdContainerDataSourceHandle & networkContainer,const HdContainerDataSourceHandle & primContainer)
```

AST · строки 33–45

```
37 Инициализирует — : _materialPrimPath(materialPrimPath) , _networkSchema(networkContainer) , _networkEditor(networkContainer) , _primContainer(primContainer) , _nodesSchema(nullptr) , _lastAccessedNodeSchema(nullptr) , _lastAccessedNodeParametersSchema(nullptr) , _lastAccessedNodeConnectionsSchema(nullptr)
45 Пустое тело функции.
```

<a id="sym-770564"></a>

## HdDataSourceMaterialNetworkInterface::GetMaterialPrimPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceMaterialNetworkInterface.h, строка 48 · function

```
HD_API SdfPath HdDataSourceMaterialNetworkInterface::GetMaterialPrimPath() const
```

AST · строки 48–50

```
49 Возвращает _materialPrimPath
```

<a id="sym-770565"></a>

## HdDataSourceMaterialNetworkInterface::GetMaterialConfigKeys

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceMaterialNetworkInterface.h, строка 53 · prototype

```
HD_API TfTokenVector HdDataSourceMaterialNetworkInterface::GetMaterialConfigKeys() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770566"></a>

## HdDataSourceMaterialNetworkInterface::GetMaterialConfigValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceMaterialNetworkInterface.h, строка 55 · prototype

```
HD_API VtValue HdDataSourceMaterialNetworkInterface::GetMaterialConfigValue(const TfToken & key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-770567"></a>

## HdDataSourceMaterialNetworkInterface::GetModelAssetName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceMaterialNetworkInterface.h, строка 58 · prototype

```
HD_API std::string HdDataSourceMaterialNetworkInterface::GetModelAssetName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770568"></a>

## HdDataSourceMaterialNetworkInterface::GetNodeNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceMaterialNetworkInterface.h, строка 61 · prototype

```
HD_API TfTokenVector HdDataSourceMaterialNetworkInterface::GetNodeNames() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770569"></a>

## HdDataSourceMaterialNetworkInterface::GetNodeType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceMaterialNetworkInterface.h, строка 64 · prototype

```
HD_API TfToken HdDataSourceMaterialNetworkInterface::GetNodeType(const TfToken & nodeName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-770570"></a>

## HdDataSourceMaterialNetworkInterface::GetNodeTypeInfoKeys

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceMaterialNetworkInterface.h, строка 67 · prototype

```
HD_API TfTokenVector HdDataSourceMaterialNetworkInterface::GetNodeTypeInfoKeys(const TfToken & nodeName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-770571"></a>

## HdDataSourceMaterialNetworkInterface::GetNodeTypeInfoValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceMaterialNetworkInterface.h, строка 69 · prototype

```
HD_API VtValue HdDataSourceMaterialNetworkInterface::GetNodeTypeInfoValue(const TfToken & nodeName,const TfToken & value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-770572"></a>

## HdDataSourceMaterialNetworkInterface::GetAuthoredNodeParameterNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceMaterialNetworkInterface.h, строка 73 · prototype

```
HD_API TfTokenVector HdDataSourceMaterialNetworkInterface::GetAuthoredNodeParameterNames(const TfToken & nodeName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-770573"></a>

## HdDataSourceMaterialNetworkInterface::GetNodeParameterValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceMaterialNetworkInterface.h, строка 77 · prototype

```
HD_API VtValue HdDataSourceMaterialNetworkInterface::GetNodeParameterValue(const TfToken & nodeName,const TfToken & paramName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-770574"></a>

## HdDataSourceMaterialNetworkInterface::GetNodeParameterData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceMaterialNetworkInterface.h, строка 82 · prototype

```
HD_API HdMaterialNetworkInterface::NodeParamData HdDataSourceMaterialNetworkInterface::GetNodeParameterData(const TfToken & nodeName,const TfToken & paramName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-770575"></a>

## HdDataSourceMaterialNetworkInterface::GetNodeInputConnectionNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceMaterialNetworkInterface.h, строка 87 · prototype

```
HD_API TfTokenVector HdDataSourceMaterialNetworkInterface::GetNodeInputConnectionNames(const TfToken & nodeName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-770576"></a>

## HdDataSourceMaterialNetworkInterface::GetNodeInputConnection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceMaterialNetworkInterface.h, строка 91 · prototype

```
HD_API InputConnectionVector HdDataSourceMaterialNetworkInterface::GetNodeInputConnection(const TfToken & nodeName,const TfToken & inputName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-770577"></a>

## HdDataSourceMaterialNetworkInterface::DeleteNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceMaterialNetworkInterface.h, строка 96 · prototype

```
HD_API void HdDataSourceMaterialNetworkInterface::DeleteNode(const TfToken & nodeName)
```

Реализация для этой записи пока не установлена.

<a id="sym-770578"></a>

## HdDataSourceMaterialNetworkInterface::SetNodeType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceMaterialNetworkInterface.h, строка 102 · prototype

```
HD_API void HdDataSourceMaterialNetworkInterface::SetNodeType(const TfToken & nodeName,const TfToken & nodeType)
```

Реализация для этой записи пока не установлена.

<a id="sym-770579"></a>

## HdDataSourceMaterialNetworkInterface::SetNodeTypeInfoValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceMaterialNetworkInterface.h, строка 107 · prototype

```
HD_API void HdDataSourceMaterialNetworkInterface::SetNodeTypeInfoValue(const TfToken & nodeName,const TfToken & key,const VtValue & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-770580"></a>

## HdDataSourceMaterialNetworkInterface::SetNodeParameterValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceMaterialNetworkInterface.h, строка 113 · prototype

```
HD_API void HdDataSourceMaterialNetworkInterface::SetNodeParameterValue(const TfToken & nodeName,const TfToken & paramName,const VtValue & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-770581"></a>

## HdDataSourceMaterialNetworkInterface::SetNodeParameterData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceMaterialNetworkInterface.h, строка 119 · prototype

```
HD_API void HdDataSourceMaterialNetworkInterface::SetNodeParameterData(const TfToken & nodeName,const TfToken & paramName,const NodeParamData & paramData)
```

Реализация для этой записи пока не установлена.

<a id="sym-770582"></a>

## HdDataSourceMaterialNetworkInterface::DeleteNodeParameter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceMaterialNetworkInterface.h, строка 125 · prototype

```
HD_API void HdDataSourceMaterialNetworkInterface::DeleteNodeParameter(const TfToken & nodeName,const TfToken & paramName)
```

Реализация для этой записи пока не установлена.

<a id="sym-770583"></a>

## HdDataSourceMaterialNetworkInterface::SetNodeInputConnection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceMaterialNetworkInterface.h, строка 130 · prototype

```
HD_API void HdDataSourceMaterialNetworkInterface::SetNodeInputConnection(const TfToken & nodeName,const TfToken & inputName,const InputConnectionVector & connections)
```

Реализация для этой записи пока не установлена.

<a id="sym-770584"></a>

## HdDataSourceMaterialNetworkInterface::DeleteNodeInputConnection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceMaterialNetworkInterface.h, строка 136 · prototype

```
HD_API void HdDataSourceMaterialNetworkInterface::DeleteNodeInputConnection(const TfToken & nodeName,const TfToken & inputName)
```

Реализация для этой записи пока не установлена.

<a id="sym-770585"></a>

## HdDataSourceMaterialNetworkInterface::GetTerminalNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceMaterialNetworkInterface.h, строка 141 · prototype

```
HD_API TfTokenVector HdDataSourceMaterialNetworkInterface::GetTerminalNames() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770586"></a>

## HdDataSourceMaterialNetworkInterface::GetTerminalConnection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceMaterialNetworkInterface.h, строка 144 · prototype

```
HD_API InputConnectionResult HdDataSourceMaterialNetworkInterface::GetTerminalConnection(const TfToken & terminalName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-770587"></a>

## HdDataSourceMaterialNetworkInterface::DeleteTerminal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceMaterialNetworkInterface.h, строка 148 · prototype

```
HD_API void HdDataSourceMaterialNetworkInterface::DeleteTerminal(const TfToken & terminalName)
```

Реализация для этой записи пока не установлена.

<a id="sym-770588"></a>

## HdDataSourceMaterialNetworkInterface::SetTerminalConnection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceMaterialNetworkInterface.h, строка 152 · prototype

```
HD_API void HdDataSourceMaterialNetworkInterface::SetTerminalConnection(const TfToken & terminalName,const InputConnection & connection)
```

Реализация для этой записи пока не установлена.

<a id="sym-770589"></a>

## HdDataSourceMaterialNetworkInterface::Finish

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceMaterialNetworkInterface.h, строка 157 · prototype

```
HD_API HdContainerDataSourceHandle HdDataSourceMaterialNetworkInterface::Finish()
```

Реализация для этой записи пока не установлена.

<a id="sym-770590"></a>

## HdDataSourceMaterialNetworkInterface::_GetOriginalNodeTypeInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceMaterialNetworkInterface.h, строка 164 · prototype

```
HdContainerDataSourceHandle HdDataSourceMaterialNetworkInterface::_GetOriginalNodeTypeInfo(const TfToken & nodeName) const
```

Комментарий исходника

```
Return the nodeTypeInfo dataSource, if it exists, for the specified
\p nodeName. Does NOT take into account any overrides of the nodeType
data that may have been authored by SetNodeTypeInfoValue().
```

<a id="sym-770591"></a>

## HdDataSourceMaterialNetworkInterface::_GetNodeTypeInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceMaterialNetworkInterface.h, строка 169 · prototype

```
HdContainerDataSourceHandle HdDataSourceMaterialNetworkInterface::_GetNodeTypeInfo(const TfToken & nodeName) const
```

Комментарий исходника

```
Return the nodeTypeInfo dataSource for the supplied \p nodeName,
taking into account any overrides that may have been authored.
```

<a id="sym-770592"></a>

## HdDataSourceMaterialNetworkInterface::_SetOverride

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceMaterialNetworkInterface.h, строка 185 · prototype

```
void HdDataSourceMaterialNetworkInterface::_SetOverride(const HdDataSourceLocator & loc,const HdDataSourceBaseHandle & ds)
```

Реализация для этой записи пока не установлена.

<a id="sym-770593"></a>

## HdDataSourceMaterialNetworkInterface::_ResetIfNecessaryAndGetNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceMaterialNetworkInterface.h, строка 200 · prototype

```
HdMaterialNodeSchema HdDataSourceMaterialNetworkInterface::_ResetIfNecessaryAndGetNode(const TfToken & nodeName) const
```

Комментарий исходника

```
cache some common child containers to avoid repeated access
```

<a id="sym-770594"></a>

## HdDataSourceMaterialNetworkInterface::_GetNodeParameters

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceMaterialNetworkInterface.h, строка 202 · prototype

```
HdMaterialNodeParameterContainerSchema HdDataSourceMaterialNetworkInterface::_GetNodeParameters(const TfToken & nodeName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-770595"></a>

## HdDataSourceMaterialNetworkInterface::_GetNodeConnections

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dataSourceMaterialNetworkInterface.h, строка 204 · prototype

```
HdMaterialConnectionVectorContainerSchema HdDataSourceMaterialNetworkInterface::_GetNodeConnections(const TfToken & nodeName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-770596"></a>

## TF_DEBUG_CODES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/debugCodes.h, строка 17 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DEBUG_CODES(HD_BPRIM_ADDED,HD_BPRIM_REMOVED,HD_BUFFER_ARRAY_INFO,HD_BUFFER_ARRAY_RANGE_CLEANED,HD_CACHE_HITS,HD_CACHE_MISSES,HD_COUNTER_CHANGED,HD_DIRTY_ALL_COLLECTIONS,HD_DIRTY_LIST,HD_DISABLE_MULTITHREADED_RPRIM_SYNC,HD_DRAWITEMS_CULLED,HD_ENGINE_PHASE_INFO,HD_EXT_COMPUTATION_ADDED,HD_EXT_COMPUTATION_REMOVED,HD_EXT_COMPUTATION_UPDATED,HD_EXT_COMPUTATION_EXECUTION,HD_FREEZE_CULL_FRUSTUM,HD_INSTANCER_ADDED,HD_INSTANCER_CLEANED,HD_INSTANCER_REMOVED,HD_INSTANCER_UPDATED,HD_RENDER_SETTINGS,HD_RENDERER_PLUGIN,HD_RPRIM_ADDED,HD_RPRIM_CLEANED,HD_RPRIM_REMOVED,HD_RPRIM_UPDATED,HD_SAFE_MODE,HD_SELECTION_UPDATE,HD_SHARED_EXT_COMPUTATION_DATA,HD_SPRIM_ADDED,HD_SPRIM_REMOVED,HD_SYNC_ALL,HD_TASK_ADDED,HD_TASK_REMOVED,HD_VARYING_STATE)
```

[Одноимённые определения макроса](macros.md#macro-1863)

<a id="sym-770597"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dependenciesSchema.h, строка 39 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(HdDependenciesSchemaTokens,HD_API,HD_DEPENDENCIES_SCHEMA_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-770598"></a>

## HdDependenciesSchema::HdDependenciesSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dependenciesSchema.h, строка 53 · function

```
HdDependenciesSchema::HdDependenciesSchema(HdContainerDataSourceHandle container)
```

AST · строки 53–54

```
54 Инициализирует — : HdSchema(container)
54 Пустое тело функции.
```

<a id="sym-770599"></a>

## HdDependenciesSchema::GetFromParent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dependenciesSchema.h, строка 62 · prototype

```
HD_API HdDependenciesSchema HdDependenciesSchema::GetFromParent(const HdContainerDataSourceHandle & fromParentContainer)
```

Реализация для этой записи пока не установлена.

<a id="sym-770600"></a>

## HdDependenciesSchema::GetEntries

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dependenciesSchema.h, строка 73 · prototype

```
HD_API EntryVector HdDependenciesSchema::GetEntries()
```

Реализация для этой записи пока не установлена.

<a id="sym-770601"></a>

## HdDependenciesSchema::GetSchemaToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dependenciesSchema.h, строка 88 · prototype

```
HD_API const TfToken & HdDependenciesSchema::GetSchemaToken()
```

Реализация для этой записи пока не установлена.

<a id="sym-770602"></a>

## HdDependenciesSchema::GetDefaultLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dependenciesSchema.h, строка 93 · prototype

```
HD_API const HdDataSourceLocator & HdDependenciesSchema::GetDefaultLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-770603"></a>

## HdDependenciesSchema::BuildRetained

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dependenciesSchema.h, строка 101 · prototype

```
HD_API HdContainerDataSourceHandle HdDependenciesSchema::BuildRetained(size_t count,const TfToken * names,const HdDataSourceBaseHandle * values)
```

Реализация для этой записи пока не установлена.

<a id="sym-770604"></a>

## TF_DECLARE_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dependencyForwardingSceneIndex.h, строка 24 · prototype

```
TF_DECLARE_REF_PTRS(HdDependencyForwardingSceneIndex)
```

[Одноимённые определения макроса](macros.md#macro-1865)

<a id="sym-770605"></a>

## HdDependencyForwardingSceneIndex::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dependencyForwardingSceneIndex.h, строка 32 · function

```
HdDependencyForwardingSceneIndexRefPtr HdDependencyForwardingSceneIndex::New(HdSceneIndexBaseRefPtr inputScene)
```

AST · строки 32–36

```
34 Возвращает TfCreateRefPtr( new HdDependencyForwardingSceneIndex(inputScene))
```

<a id="sym-770606"></a>

## HdDependencyForwardingSceneIndex::GetPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dependencyForwardingSceneIndex.h, строка 40 · prototype

```
HD_API HdSceneIndexPrim HdDependencyForwardingSceneIndex::GetPrim(const SdfPath & primPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-770607"></a>

## HdDependencyForwardingSceneIndex::GetChildPrimPaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dependencyForwardingSceneIndex.h, строка 43 · prototype

```
HD_API SdfPathVector HdDependencyForwardingSceneIndex::GetChildPrimPaths(const SdfPath & primPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-770608"></a>

## HdDependencyForwardingSceneIndex::SetManualGarbageCollect

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dependencyForwardingSceneIndex.h, строка 50 · prototype

```
HD_API void HdDependencyForwardingSceneIndex::SetManualGarbageCollect(bool manualGarbageCollect)
```

Реализация для этой записи пока не установлена.

<a id="sym-770609"></a>

## HdDependencyForwardingSceneIndex::HdDependencyForwardingSceneIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dependencyForwardingSceneIndex.h, строка 54 · prototype

```
HD_API HdDependencyForwardingSceneIndex::HdDependencyForwardingSceneIndex(HdSceneIndexBaseRefPtr inputScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-770610"></a>

## HdDependencyForwardingSceneIndex::_PrimsAdded

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dependencyForwardingSceneIndex.h, строка 57 · prototype

```
void HdDependencyForwardingSceneIndex::_PrimsAdded(const HdSceneIndexBase & sender,const HdSceneIndexObserver::AddedPrimEntries & entries)
```

Комментарий исходника

```
satisfying HdSingleInputFilteringSceneIndexBase
```

<a id="sym-770611"></a>

## HdDependencyForwardingSceneIndex::_PrimsRemoved

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dependencyForwardingSceneIndex.h, строка 61 · prototype

```
void HdDependencyForwardingSceneIndex::_PrimsRemoved(const HdSceneIndexBase & sender,const HdSceneIndexObserver::RemovedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-770612"></a>

## HdDependencyForwardingSceneIndex::_PrimsDirtied

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dependencyForwardingSceneIndex.h, строка 65 · prototype

```
void HdDependencyForwardingSceneIndex::_PrimsDirtied(const HdSceneIndexBase & sender,const HdSceneIndexObserver::DirtiedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-770613"></a>

## HdDependencyForwardingSceneIndex::_AffectedPrimDependencyEntry::_AffectedPrimDependencyEntry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dependencyForwardingSceneIndex.h, строка 115 · function

```
HdDependencyForwardingSceneIndex::_AffectedPrimDependencyEntry::_AffectedPrimDependencyEntry()
```

AST · строки 115–116

```
116 Инициализирует — : locatorsEntryMap(), flaggedForDeletion(false)
116 Пустое тело функции.
```

<a id="sym-770614"></a>

## HdDependencyForwardingSceneIndex::_AffectedPrimDependencyEntry::_AffectedPrimDependencyEntry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dependencyForwardingSceneIndex.h, строка 117 · function

```
HdDependencyForwardingSceneIndex::_AffectedPrimDependencyEntry::_AffectedPrimDependencyEntry(const _AffectedPrimDependencyEntry & rhs)
```

AST · строки 117–119

```
118 Инициализирует — : locatorsEntryMap(rhs.locatorsEntryMap) , flaggedForDeletion(rhs.flaggedForDeletion.load())
119 Пустое тело функции.
```

<a id="sym-770615"></a>

## HdDependencyForwardingSceneIndex::_AffectedPrimDependencyEntry::_AffectedPrimDependencyEntry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dependencyForwardingSceneIndex.h, строка 120 · function

```
HdDependencyForwardingSceneIndex::_AffectedPrimDependencyEntry::_AffectedPrimDependencyEntry(_AffectedPrimDependencyEntry && rhs)
```

AST · строки 120–122

```
121 Инициализирует — : locatorsEntryMap(std::move(rhs.locatorsEntryMap)) , flaggedForDeletion(rhs.flaggedForDeletion.load())
122 Пустое тело функции.
```

<a id="sym-770616"></a>

## HdDependencyForwardingSceneIndex::_AffectedPrimDependencyEntry::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dependencyForwardingSceneIndex.h, строка 123 · function

```
_AffectedPrimDependencyEntry & HdDependencyForwardingSceneIndex::_AffectedPrimDependencyEntry::operator =(const _AffectedPrimDependencyEntry & rhs)
```

Границы Ctags · строки 123–130

```
125 Если (this != &rhs)
126   Записывает в locatorsEntryMap значение rhs.locatorsEntryMap
127   Записывает в flaggedForDeletion значение rhs.flaggedForDeletion.load()
129 Возвращает *this
```

<a id="sym-770617"></a>

## HdDependencyForwardingSceneIndex::_AffectedPrimToDependsOnPathsEntry::_AffectedPrimToDependsOnPathsEntry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dependencyForwardingSceneIndex.h, строка 177 · function

```
HdDependencyForwardingSceneIndex::_AffectedPrimToDependsOnPathsEntry::_AffectedPrimToDependsOnPathsEntry()
```

AST · строки 177–178

```
178 Инициализирует — : dependsOnPaths(), flaggedForDeletion(false)
178 Пустое тело функции.
```

<a id="sym-770618"></a>

## HdDependencyForwardingSceneIndex::_AffectedPrimToDependsOnPathsEntry::_AffectedPrimToDependsOnPathsEntry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dependencyForwardingSceneIndex.h, строка 179 · function

```
HdDependencyForwardingSceneIndex::_AffectedPrimToDependsOnPathsEntry::_AffectedPrimToDependsOnPathsEntry(const _AffectedPrimToDependsOnPathsEntry & rhs)
```

AST · строки 179–182

```
181 Инициализирует — : dependsOnPaths(rhs.dependsOnPaths) , flaggedForDeletion(rhs.flaggedForDeletion.load())
182 Пустое тело функции.
```

<a id="sym-770619"></a>

## HdDependencyForwardingSceneIndex::_AffectedPrimToDependsOnPathsEntry::_AffectedPrimToDependsOnPathsEntry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dependencyForwardingSceneIndex.h, строка 183 · function

```
HdDependencyForwardingSceneIndex::_AffectedPrimToDependsOnPathsEntry::_AffectedPrimToDependsOnPathsEntry(_AffectedPrimToDependsOnPathsEntry && rhs)
```

AST · строки 183–186

```
185 Инициализирует — : dependsOnPaths(std::move(rhs.dependsOnPaths)) , flaggedForDeletion(rhs.flaggedForDeletion.load())
186 Пустое тело функции.
```

<a id="sym-770620"></a>

## HdDependencyForwardingSceneIndex::_AffectedPrimToDependsOnPathsEntry::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dependencyForwardingSceneIndex.h, строка 187 · function

```
_AffectedPrimToDependsOnPathsEntry & HdDependencyForwardingSceneIndex::_AffectedPrimToDependsOnPathsEntry::operator =(const _AffectedPrimToDependsOnPathsEntry & rhs)
```

Границы Ctags · строки 187–194

```
189 Если (this != &rhs)
190   Записывает в dependsOnPaths значение rhs.dependsOnPaths
191   Записывает в flaggedForDeletion значение rhs.flaggedForDeletion.load()
193 Возвращает *this
```

<a id="sym-770621"></a>

## HdDependencyForwardingSceneIndex::_ClearDependencies

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dependencyForwardingSceneIndex.h, строка 217 · prototype

```
void HdDependencyForwardingSceneIndex::_ClearDependencies(const SdfPath & primPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-770622"></a>

## HdDependencyForwardingSceneIndex::_UpdateDependencies

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dependencyForwardingSceneIndex.h, строка 218 · prototype

```
void HdDependencyForwardingSceneIndex::_UpdateDependencies(const SdfPath & primPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-770623"></a>

## HdDependencyForwardingSceneIndex::_ResetDependencies

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dependencyForwardingSceneIndex.h, строка 219 · prototype

```
void HdDependencyForwardingSceneIndex::_ResetDependencies()
```

Реализация для этой записи пока не установлена.

<a id="sym-770624"></a>

## HdDependencyForwardingSceneIndex::_VisitedNode::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dependencyForwardingSceneIndex.h, строка 239 · function

```
bool HdDependencyForwardingSceneIndex::_VisitedNode::operator ==(_VisitedNode const & rhs) const
```

AST · строки 239–242

```
241 Возвращает primPath == rhs.primPath && locator == rhs.locator
```

<a id="sym-770625"></a>

## HdDependencyForwardingSceneIndex::TfHashAppend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dependencyForwardingSceneIndex.h, строка 245 · function

```
void HdDependencyForwardingSceneIndex::TfHashAppend(HashState & h,_VisitedNode const & myObj)
```

AST · строки 245–248

```
246 Вызывает h.Append(myObj.primPath)
247 Вызывает h.Append(myObj.locator)
```

<a id="sym-770626"></a>

## HdDependencyForwardingSceneIndex::_VisitedNode::Hash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dependencyForwardingSceneIndex.h, строка 250 · prototype

```
size_t HdDependencyForwardingSceneIndex::_VisitedNode::Hash() const
```

[Разбор связанной реализации](symbols-0771.md#sym-770630)

<a id="sym-770627"></a>

## HdDependencyForwardingSceneIndex::_VisitedNode::HashFunctor::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dependencyForwardingSceneIndex.h, строка 252 · function

```
size_t HdDependencyForwardingSceneIndex::_VisitedNode::HashFunctor::operator ()(_VisitedNode const & node) const
```

Возвращает результат node.Hash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–254

```
253 Возвращает node.Hash()
```

<a id="sym-770628"></a>

## HdDependencyForwardingSceneIndex::_PrimDirtied

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dependencyForwardingSceneIndex.h, строка 267 · prototype

```
void HdDependencyForwardingSceneIndex::_PrimDirtied(const SdfPath & primPath,const HdDataSourceLocatorSet & sourceLocator,_VisitedNodeSet * visited,_AdditionalDirtiedVector * moreDirtiedEntries,_PathSet * rebuildDependencies)
```

Комментарий исходника

```
impl for PrimDirtied which handles propogation of PrimDirtied notices
for affected prims/dataSources.
```

<a id="sym-770629"></a>

## HdDependencyForwardingSceneIndex::RemoveDeletedEntries

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dependencyForwardingSceneIndex.h, строка 294 · prototype

```
HD_API void HdDependencyForwardingSceneIndex::RemoveDeletedEntries(SdfPathVector * removedAffectedPrimPaths=nullptr,SdfPathVector * removedDependedOnPrimPaths=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-770630"></a>

## HdDependencyForwardingSceneIndex::_VisitedNode::Hash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dependencyForwardingSceneIndex.h, строка 304 · function

```
size_t HdDependencyForwardingSceneIndex::_VisitedNode::Hash() const
```

Границы Ctags · строки 304–307

```
306 Возвращает TfHash()(*this)
```

<a id="sym-770631"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dependencySchema.h, строка 40 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(HdDependencySchemaTokens,HD_API,HD_DEPENDENCY_SCHEMA_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-770632"></a>

## HdDependencySchema::HdDependencySchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dependencySchema.h, строка 54 · function

```
HdDependencySchema::HdDependencySchema(HdContainerDataSourceHandle container)
```

AST · строки 54–55

```
55 Инициализирует — : HdSchema(container)
55 Пустое тело функции.
```

<a id="sym-770633"></a>

## HdDependencySchema::GetDependedOnPrimPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dependencySchema.h, строка 66 · prototype

```
HD_API HdPathDataSourceHandle HdDependencySchema::GetDependedOnPrimPath() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770634"></a>

## HdDependencySchema::GetDependedOnDataSourceLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dependencySchema.h, строка 69 · prototype

```
HD_API HdLocatorDataSourceHandle HdDependencySchema::GetDependedOnDataSourceLocator() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770635"></a>

## HdDependencySchema::GetAffectedDataSourceLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dependencySchema.h, строка 72 · prototype

```
HD_API HdLocatorDataSourceHandle HdDependencySchema::GetAffectedDataSourceLocator() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770636"></a>

## HdDependencySchema::BuildRetained

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dependencySchema.h, строка 88 · prototype

```
HD_API HdContainerDataSourceHandle HdDependencySchema::BuildRetained(const HdPathDataSourceHandle & dependedOnPrimPath,const HdLocatorDataSourceHandle & dependedOnDataSourceLocator,const HdLocatorDataSourceHandle & affectedDataSourceLocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-770637"></a>

## HdDependencySchema::Builder::SetDependedOnPrimPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dependencySchema.h, строка 104 · prototype

```
HD_API Builder & HdDependencySchema::Builder::SetDependedOnPrimPath(const HdPathDataSourceHandle & dependedOnPrimPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-770638"></a>

## HdDependencySchema::Builder::SetDependedOnDataSourceLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dependencySchema.h, строка 107 · prototype

```
HD_API Builder & HdDependencySchema::Builder::SetDependedOnDataSourceLocator(const HdLocatorDataSourceHandle & dependedOnDataSourceLocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-770639"></a>

## HdDependencySchema::Builder::SetAffectedDataSourceLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dependencySchema.h, строка 110 · prototype

```
HD_API Builder & HdDependencySchema::Builder::SetAffectedDataSourceLocator(const HdLocatorDataSourceHandle & affectedDataSourceLocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-770640"></a>

## HdDependencySchema::Builder::Build

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dependencySchema.h, строка 115 · prototype

```
HD_API HdContainerDataSourceHandle HdDependencySchema::Builder::Build()
```

Реализация для этой записи пока не установлена.

<a id="sym-770641"></a>

## HdDirtyBitsTranslator::RprimDirtyBitsToLocatorSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dirtyBitsTranslator.h, строка 26 · prototype

```
HD_API void HdDirtyBitsTranslator::RprimDirtyBitsToLocatorSet(TfToken const & primType,const HdDirtyBits bits,HdDataSourceLocatorSet * set)
```

Реализация для этой записи пока не установлена.

<a id="sym-770642"></a>

## HdDirtyBitsTranslator::SprimDirtyBitsToLocatorSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dirtyBitsTranslator.h, строка 29 · prototype

```
HD_API void HdDirtyBitsTranslator::SprimDirtyBitsToLocatorSet(TfToken const & primType,const HdDirtyBits bits,HdDataSourceLocatorSet * set)
```

Реализация для этой записи пока не установлена.

<a id="sym-770643"></a>

## HdDirtyBitsTranslator::BprimDirtyBitsToLocatorSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dirtyBitsTranslator.h, строка 32 · prototype

```
HD_API void HdDirtyBitsTranslator::BprimDirtyBitsToLocatorSet(TfToken const & primType,const HdDirtyBits bits,HdDataSourceLocatorSet * set)
```

Реализация для этой записи пока не установлена.

<a id="sym-770644"></a>

## HdDirtyBitsTranslator::InstancerDirtyBitsToLocatorSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dirtyBitsTranslator.h, строка 35 · prototype

```
HD_API void HdDirtyBitsTranslator::InstancerDirtyBitsToLocatorSet(TfToken const & primType,const HdDirtyBits bits,HdDataSourceLocatorSet * set)
```

Реализация для этой записи пока не установлена.

<a id="sym-770645"></a>

## HdDirtyBitsTranslator::TaskDirtyBitsToLocatorSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dirtyBitsTranslator.h, строка 38 · prototype

```
HD_API void HdDirtyBitsTranslator::TaskDirtyBitsToLocatorSet(const HdDirtyBits bits,HdDataSourceLocatorSet * set)
```

Реализация для этой записи пока не установлена.

<a id="sym-770646"></a>

## HdDirtyBitsTranslator::RprimLocatorSetToDirtyBits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dirtyBitsTranslator.h, строка 43 · prototype

```
HD_API HdDirtyBits HdDirtyBitsTranslator::RprimLocatorSetToDirtyBits(TfToken const & primType,HdDataSourceLocatorSet const & set)
```

Реализация для этой записи пока не установлена.

<a id="sym-770647"></a>

## HdDirtyBitsTranslator::SprimLocatorSetToDirtyBits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dirtyBitsTranslator.h, строка 46 · prototype

```
HD_API HdDirtyBits HdDirtyBitsTranslator::SprimLocatorSetToDirtyBits(TfToken const & primType,HdDataSourceLocatorSet const & set,const TfTokenVector & renderContexts={})
```

Реализация для этой записи пока не установлена.

<a id="sym-770648"></a>

## HdDirtyBitsTranslator::BprimLocatorSetToDirtyBits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dirtyBitsTranslator.h, строка 50 · prototype

```
HD_API HdDirtyBits HdDirtyBitsTranslator::BprimLocatorSetToDirtyBits(TfToken const & primType,HdDataSourceLocatorSet const & set)
```

Реализация для этой записи пока не установлена.

<a id="sym-770649"></a>

## HdDirtyBitsTranslator::InstancerLocatorSetToDirtyBits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dirtyBitsTranslator.h, строка 53 · prototype

```
HD_API HdDirtyBits HdDirtyBitsTranslator::InstancerLocatorSetToDirtyBits(TfToken const & primType,HdDataSourceLocatorSet const & set)
```

Реализация для этой записи пока не установлена.

<a id="sym-770650"></a>

## HdDirtyBitsTranslator::TaskLocatorSetToDirtyBits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dirtyBitsTranslator.h, строка 56 · prototype

```
HD_API HdDirtyBits HdDirtyBitsTranslator::TaskLocatorSetToDirtyBits(HdDataSourceLocatorSet const & set)
```

Реализация для этой записи пока не установлена.

<a id="sym-770651"></a>

## HdDirtyBitsTranslator::RegisterTranslatorsForCustomSprimType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dirtyBitsTranslator.h, строка 69 · prototype

```
HD_API void HdDirtyBitsTranslator::RegisterTranslatorsForCustomSprimType(TfToken const & primType,LocatorSetToDirtyBitsFnc sToBFnc,DirtyBitsToLocatorSetFnc bToSFnc)
```

Реализация для этой записи пока не установлена.

<a id="sym-770652"></a>

## HdDirtyBitsTranslator::RegisterTranslatorsForCustomRprimType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dirtyBitsTranslator.h, строка 74 · prototype

```
HD_API void HdDirtyBitsTranslator::RegisterTranslatorsForCustomRprimType(TfToken const & primType,LocatorSetToDirtyBitsFnc sToBFnc,DirtyBitsToLocatorSetFnc bToSFnc)
```

Реализация для этой записи пока не установлена.

<a id="sym-770653"></a>

## HdDirtyList::HdDirtyList

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dirtyList.h, строка 89 · prototype

```
HD_API HdDirtyList::HdDirtyList(HdRenderIndex & index)
```

Реализация для этой записи пока не установлена.

<a id="sym-770654"></a>

## HdDirtyList::GetDirtyRprims

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dirtyList.h, строка 101 · prototype

```
HD_API SdfPathVector const & HdDirtyList::GetDirtyRprims()
```

Реализация для этой записи пока не установлена.

<a id="sym-770655"></a>

## HdDirtyList::UpdateRenderTagsAndReprSelectors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dirtyList.h, строка 106 · prototype

```
HD_API void HdDirtyList::UpdateRenderTagsAndReprSelectors(TfTokenVector const & tags,HdReprSelectorVector const & reprs)
```

Реализация для этой записи пока не установлена.

<a id="sym-770656"></a>

## HdDirtyList::PruneToVaryingRprims

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dirtyList.h, строка 111 · function

```
void HdDirtyList::PruneToVaryingRprims()
```

Выполняет присваивание _pruneDirtyList из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 111–113

```
112 Записывает в _pruneDirtyList значение true
```

<a id="sym-770657"></a>

## HdDirtyList::_GetChangeTracker

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dirtyList.h, строка 116 · prototype

```
HdChangeTracker & HdDirtyList::_GetChangeTracker() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770658"></a>

## HdDirtyList::_UpdateDirtyIdsIfNeeded

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/dirtyList.h, строка 117 · prototype

```
void HdDirtyList::_UpdateDirtyIdsIfNeeded()
```

Реализация для этой записи пока не установлена.

<a id="sym-770659"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/displayFilterSchema.h, строка 40 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(HdDisplayFilterSchemaTokens,HD_API,HD_DISPLAY_FILTER_SCHEMA_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-770660"></a>

## HdDisplayFilterSchema::HdDisplayFilterSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/displayFilterSchema.h, строка 54 · function

```
HdDisplayFilterSchema::HdDisplayFilterSchema(HdContainerDataSourceHandle container)
```

AST · строки 54–55

```
55 Инициализирует — : HdSchema(container)
55 Пустое тело функции.
```

<a id="sym-770661"></a>

## HdDisplayFilterSchema::GetFromParent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/displayFilterSchema.h, строка 63 · prototype

```
HD_API HdDisplayFilterSchema HdDisplayFilterSchema::GetFromParent(const HdContainerDataSourceHandle & fromParentContainer)
```

Реализация для этой записи пока не установлена.

<a id="sym-770662"></a>

## HdDisplayFilterSchema::GetResource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/displayFilterSchema.h, строка 75 · prototype

```
HD_API HdMaterialNodeSchema HdDisplayFilterSchema::GetResource() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770663"></a>

## HdDisplayFilterSchema::GetSchemaToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/displayFilterSchema.h, строка 85 · prototype

```
HD_API const TfToken & HdDisplayFilterSchema::GetSchemaToken()
```

Реализация для этой записи пока не установлена.

<a id="sym-770664"></a>

## HdDisplayFilterSchema::GetDefaultLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/displayFilterSchema.h, строка 90 · prototype

```
HD_API const HdDataSourceLocator & HdDisplayFilterSchema::GetDefaultLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-770665"></a>

## HdDisplayFilterSchema::GetResourceLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/displayFilterSchema.h, строка 105 · prototype

```
HD_API const HdDataSourceLocator & HdDisplayFilterSchema::GetResourceLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-770666"></a>

## HdDisplayFilterSchema::BuildRetained

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/displayFilterSchema.h, строка 120 · prototype

```
HD_API HdContainerDataSourceHandle HdDisplayFilterSchema::BuildRetained(const HdContainerDataSourceHandle & resource)
```

Реализация для этой записи пока не установлена.

<a id="sym-770667"></a>

## HdDisplayFilterSchema::Builder::SetResource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/displayFilterSchema.h, строка 134 · prototype

```
HD_API Builder & HdDisplayFilterSchema::Builder::SetResource(const HdContainerDataSourceHandle & resource)
```

Реализация для этой записи пока не установлена.

<a id="sym-770668"></a>

## HdDisplayFilterSchema::Builder::Build

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/displayFilterSchema.h, строка 139 · prototype

```
HD_API HdContainerDataSourceHandle HdDisplayFilterSchema::Builder::Build()
```

Реализация для этой записи пока не установлена.

<a id="sym-770669"></a>

## HdDrawItem::HdDrawItem

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/drawItem.h, строка 53 · prototype

```
HD_API HdDrawItem::HdDrawItem(HdRprimSharedData const * sharedData)
```

Реализация для этой записи пока не установлена.

<a id="sym-770670"></a>

## HdDrawItem::~HdDrawItem

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/drawItem.h, строка 56 · prototype

```
HD_API HdDrawItem::~HdDrawItem()
```

Реализация для этой записи пока не установлена.

<a id="sym-770671"></a>

## HdDrawItem::GetRprimID

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/drawItem.h, строка 58 · function

```
SdfPath const & HdDrawItem::GetRprimID() const
```

Границы Ctags · строки 58–58

```
58 Возвращает _sharedData->rprimID
```

<a id="sym-770672"></a>

## HdDrawItem::GetBounds

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/drawItem.h, строка 60 · function

```
GfBBox3d const & HdDrawItem::GetBounds() const
```

Границы Ctags · строки 60–60

```
60 Возвращает _sharedData->bounds
```

<a id="sym-770673"></a>

## HdDrawItem::GetExtent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/drawItem.h, строка 62 · function

```
GfRange3d const & HdDrawItem::GetExtent() const
```

Возвращает результат _sharedData->bounds.GetRange без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 62–64

```
63 Возвращает _sharedData->bounds.GetRange()
```

<a id="sym-770674"></a>

## HdDrawItem::GetMatrix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/drawItem.h, строка 66 · function

```
GfMatrix4d const & HdDrawItem::GetMatrix() const
```

Возвращает результат _sharedData->bounds.GetMatrix без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 66–68

```
67 Возвращает _sharedData->bounds.GetMatrix()
```

<a id="sym-770675"></a>

## HdDrawItem::GetDrawingCoord

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/drawItem.h, строка 70 · function

```
HdDrawingCoord * HdDrawItem::GetDrawingCoord()
```

Применяет унарный оператор & к _drawingCoord и возвращает результат.

AST · строки 70–72

```
71 Возвращает &_drawingCoord
```

<a id="sym-770676"></a>

## HdDrawItem::GetVisible

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/drawItem.h, строка 75 · function

```
bool HdDrawItem::GetVisible() const
```

AST · строки 75–75

```
75 Возвращает _sharedData->visible
```

<a id="sym-770677"></a>

## HdDrawItem::GetMaterialTag

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/drawItem.h, строка 77 · function

```
TfToken const & HdDrawItem::GetMaterialTag() const
```

Границы Ctags · строки 77–79

```
78 Возвращает _materialTag
```

<a id="sym-770678"></a>

## HdDrawItem::SetMaterialTag

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/drawItem.h, строка 81 · function

```
void HdDrawItem::SetMaterialTag(TfToken const & materialTag)
```

Выполняет присваивание _materialTag из materialTag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 81–83

```
82 Записывает в _materialTag значение materialTag
```

<a id="sym-770679"></a>

## HdDrawItem::_GetDrawingCoord

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/drawItem.h, строка 87 · function

```
HdDrawingCoord const & HdDrawItem::_GetDrawingCoord() const
```

Границы Ctags · строки 87–89

```
88 Возвращает _drawingCoord
```

<a id="sym-770680"></a>

## HdDrawItem::_GetSharedData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/drawItem.h, строка 92 · function

```
HdRprimSharedData const * HdDrawItem::_GetSharedData() const
```

AST · строки 92–94

```
93 Возвращает _sharedData
```

<a id="sym-770681"></a>

## HdDrawingCoord::HdDrawingCoord

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/drawingCoord.h, строка 72 · function

```
HdDrawingCoord::HdDrawingCoord()
```

AST · строки 72–83

```
72 Инициализирует — : // default slots: _topology(2), _instancePrimvar(Unassigned), _constantPrimvar(0), _vertexPrimvar(1), _elementPrimvar(3), _instanceIndex(4), _faceVaryingPrimvar(5), _topologyVisibility(6), _varyingPrimvar(7)
82 Пустое тело функции.
```

<a id="sym-770682"></a>

## HdDrawingCoord::GetConstantPrimvarIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/drawingCoord.h, строка 85 · function

```
int HdDrawingCoord::GetConstantPrimvarIndex() const
```

AST · строки 85–85

```
85 Возвращает _constantPrimvar
```

<a id="sym-770683"></a>

## HdDrawingCoord::SetConstantPrimvarIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/drawingCoord.h, строка 86 · function

```
void HdDrawingCoord::SetConstantPrimvarIndex(int slot)
```

Выполняет присваивание _constantPrimvar из slot. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 86–86

```
86 Записывает в _constantPrimvar значение slot
```

<a id="sym-770684"></a>

## HdDrawingCoord::GetVertexPrimvarIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/drawingCoord.h, строка 87 · function

```
int HdDrawingCoord::GetVertexPrimvarIndex() const
```

AST · строки 87–87

```
87 Возвращает _vertexPrimvar
```

<a id="sym-770685"></a>

## HdDrawingCoord::SetVertexPrimvarIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/drawingCoord.h, строка 88 · function

```
void HdDrawingCoord::SetVertexPrimvarIndex(int slot)
```

Выполняет присваивание _vertexPrimvar из slot. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 88–88

```
88 Записывает в _vertexPrimvar значение slot
```

<a id="sym-770686"></a>

## HdDrawingCoord::GetTopologyIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/drawingCoord.h, строка 89 · function

```
int HdDrawingCoord::GetTopologyIndex() const
```

AST · строки 89–89

```
89 Возвращает _topology
```

<a id="sym-770687"></a>

## HdDrawingCoord::SetTopologyIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/drawingCoord.h, строка 90 · function

```
void HdDrawingCoord::SetTopologyIndex(int slot)
```

Выполняет присваивание _topology из slot. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 90–90

```
90 Записывает в _topology значение slot
```

<a id="sym-770688"></a>

## HdDrawingCoord::GetElementPrimvarIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/drawingCoord.h, строка 91 · function

```
int HdDrawingCoord::GetElementPrimvarIndex() const
```

AST · строки 91–91

```
91 Возвращает _elementPrimvar
```

<a id="sym-770689"></a>

## HdDrawingCoord::SetElementPrimvarIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/drawingCoord.h, строка 92 · function

```
void HdDrawingCoord::SetElementPrimvarIndex(int slot)
```

Выполняет присваивание _elementPrimvar из slot. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 92–92

```
92 Записывает в _elementPrimvar значение slot
```

<a id="sym-770690"></a>

## HdDrawingCoord::GetInstanceIndexIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/drawingCoord.h, строка 93 · function

```
int HdDrawingCoord::GetInstanceIndexIndex() const
```

AST · строки 93–93

```
93 Возвращает _instanceIndex
```

<a id="sym-770691"></a>

## HdDrawingCoord::SetInstanceIndexIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/drawingCoord.h, строка 94 · function

```
void HdDrawingCoord::SetInstanceIndexIndex(int slot)
```

Выполняет присваивание _instanceIndex из slot. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 94–94

```
94 Записывает в _instanceIndex значение slot
```

<a id="sym-770692"></a>

## HdDrawingCoord::GetFaceVaryingPrimvarIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/drawingCoord.h, строка 95 · function

```
int HdDrawingCoord::GetFaceVaryingPrimvarIndex() const
```

AST · строки 95–95

```
95 Возвращает _faceVaryingPrimvar
```

<a id="sym-770693"></a>

## HdDrawingCoord::SetFaceVaryingPrimvarIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/drawingCoord.h, строка 96 · function

```
void HdDrawingCoord::SetFaceVaryingPrimvarIndex(int slot)
```

Выполняет присваивание _faceVaryingPrimvar из slot. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 96–96

```
96 Записывает в _faceVaryingPrimvar значение slot
```

<a id="sym-770694"></a>

## HdDrawingCoord::GetTopologyVisibilityIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/drawingCoord.h, строка 97 · function

```
int HdDrawingCoord::GetTopologyVisibilityIndex() const
```

AST · строки 97–97

```
97 Возвращает _topologyVisibility
```

<a id="sym-770695"></a>

## HdDrawingCoord::SetTopologyVisibilityIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/drawingCoord.h, строка 98 · function

```
void HdDrawingCoord::SetTopologyVisibilityIndex(int slot)
```

Выполняет присваивание _topologyVisibility из slot. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 98–98

```
98 Записывает в _topologyVisibility значение slot
```

<a id="sym-770696"></a>

## HdDrawingCoord::GetVaryingPrimvarIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/drawingCoord.h, строка 99 · function

```
int HdDrawingCoord::GetVaryingPrimvarIndex() const
```

AST · строки 99–99

```
99 Возвращает _varyingPrimvar
```

<a id="sym-770697"></a>

## HdDrawingCoord::SetVaryingPrimvarIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/drawingCoord.h, строка 100 · function

```
void HdDrawingCoord::SetVaryingPrimvarIndex(int slot)
```

Выполняет присваивание _varyingPrimvar из slot. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 100–100

```
100 Записывает в _varyingPrimvar значение slot
```

<a id="sym-770698"></a>

## HdDrawingCoord::SetInstancePrimvarBaseIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/drawingCoord.h, строка 103 · function

```
void HdDrawingCoord::SetInstancePrimvarBaseIndex(int slot)
```

Выполняет присваивание _instancePrimvar из slot. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 103–103

```
103 Записывает в _instancePrimvar значение slot
```

<a id="sym-770699"></a>

## HdDrawingCoord::GetInstancePrimvarIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/drawingCoord.h, строка 104 · function

```
int HdDrawingCoord::GetInstancePrimvarIndex(int level) const
```

AST · строки 104–107

```
105 Вызывает TF_VERIFY(_instancePrimvar != Unassigned)
106 Возвращает _instancePrimvar + level
```

<a id="sym-770700"></a>

## HdEngine::HdEngine

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/engine.h, строка 34 · prototype

```
HD_API HdEngine::HdEngine()
```

Реализация для этой записи пока не установлена.

<a id="sym-770701"></a>

## HdEngine::~HdEngine

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/engine.h, строка 36 · prototype

```
HD_API HdEngine::~HdEngine()
```

Реализация для этой записи пока не установлена.

<a id="sym-770702"></a>

## HdEngine::SetTaskContextData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/engine.h, строка 48 · prototype

```
HD_API void HdEngine::SetTaskContextData(const TfToken & id,const VtValue & data)
```

Реализация для этой записи пока не установлена.

<a id="sym-770703"></a>

## HdEngine::GetTaskContextData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/engine.h, строка 53 · prototype

```
HD_API bool HdEngine::GetTaskContextData(const TfToken & id,VtValue * data) const
```

Реализация для этой записи пока не установлена.

<a id="sym-770704"></a>

## HdEngine::RemoveTaskContextData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/engine.h, строка 57 · prototype

```
HD_API void HdEngine::RemoveTaskContextData(const TfToken & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-770705"></a>

## HdEngine::ClearTaskContextData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/engine.h, строка 61 · prototype

```
HD_API void HdEngine::ClearTaskContextData()
```

Реализация для этой записи пока не установлена.

<a id="sym-770706"></a>

## HdEngine::Execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/engine.h, строка 67 · prototype

```
HD_API void HdEngine::Execute(HdRenderIndex * index,HdTaskSharedPtrVector * tasks)
```

Реализация для этой записи пока не установлена.

<a id="sym-770707"></a>

## HdEngine::Execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/engine.h, строка 72 · prototype

```
HD_API void HdEngine::Execute(HdRenderIndex * index,const SdfPathVector & taskPaths)
```

Реализация для этой записи пока не установлена.

<a id="sym-770708"></a>

## HdEngine::AreTasksConverged

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/engine.h, строка 76 · prototype

```
HD_API bool HdEngine::AreTasksConverged(HdRenderIndex * index,const SdfPathVector & taskPaths)
```

Реализация для этой записи пока не установлена.

<a id="sym-770709"></a>

## HdInvertCullStyle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/enums.h, строка 118 · prototype

```
HD_API HdCullStyle HdInvertCullStyle(HdCullStyle cs)
```

Реализация для этой записи пока не установлена.

<a id="sym-770710"></a>

## HdExtComputation::HdExtComputation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputation.h, строка 44 · prototype

```
HD_API HdExtComputation::HdExtComputation(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-770711"></a>

## HdExtComputation::~HdExtComputation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputation.h, строка 47 · prototype

```
HD_API HdExtComputation::~HdExtComputation()
```

Реализация для этой записи пока не установлена.

<a id="sym-770712"></a>

## HdExtComputation::Sync

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputation.h, строка 76 · prototype

```
HD_API void HdExtComputation::Sync(HdSceneDelegate * sceneDelegate,HdRenderParam * renderParam,HdDirtyBits * dirtyBits)
```

Реализация для этой записи пока не установлена.

<a id="sym-770713"></a>

## HdExtComputation::GetInitialDirtyBitsMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputation.h, строка 81 · prototype

```
HD_API HdDirtyBits HdExtComputation::GetInitialDirtyBitsMask() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770714"></a>

## HdExtComputation::GetDispatchCount

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputation.h, строка 84 · prototype

```
HD_API size_t HdExtComputation::GetDispatchCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770715"></a>

## HdExtComputation::GetElementCount

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputation.h, строка 87 · function

```
HD_API size_t HdExtComputation::GetElementCount() const
```

AST · строки 87–87

```
87 Возвращает _elementCount
```

<a id="sym-770716"></a>

## HdExtComputation::GetSceneInputNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputation.h, строка 90 · function

```
HD_API TfTokenVector const & HdExtComputation::GetSceneInputNames() const
```

Границы Ctags · строки 90–92

```
91 Возвращает _sceneInputNames
```

<a id="sym-770717"></a>

## HdExtComputation::GetOutputNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputation.h, строка 95 · prototype

```
HD_API TfTokenVector HdExtComputation::GetOutputNames() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770718"></a>

## HdExtComputation::GetComputationInputs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputation.h, строка 99 · function

```
HD_API HdExtComputationInputDescriptorVector const & HdExtComputation::GetComputationInputs() const
```

AST · строки 99–101

```
100 Возвращает _computationInputs
```

<a id="sym-770719"></a>

## HdExtComputation::GetComputationOutputs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputation.h, строка 105 · function

```
HD_API HdExtComputationOutputDescriptorVector const & HdExtComputation::GetComputationOutputs() const
```

AST · строки 105–107

```
106 Возвращает _computationOutputs
```

<a id="sym-770720"></a>

## HdExtComputation::GetGpuKernelSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputation.h, строка 110 · function

```
HD_API const std::string & HdExtComputation::GetGpuKernelSource() const
```

Границы Ctags · строки 110–110

```
110 Возвращает _gpuKernelSource
```

<a id="sym-770721"></a>

## HdExtComputation::IsInputAggregation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputation.h, строка 113 · prototype

```
HD_API bool HdExtComputation::IsInputAggregation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770722"></a>

## HdExtComputation::_Sync

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputation.h, строка 118 · prototype

```
HD_API void HdExtComputation::_Sync(HdSceneDelegate * sceneDelegate,HdRenderParam * renderParam,HdDirtyBits * dirtyBits)
```

Реализация для этой записи пока не установлена.

<a id="sym-770723"></a>

## HdExtComputation::_IsEnabledSharedExtComputationData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputation.h, строка 123 · prototype

```
HD_API bool HdExtComputation::_IsEnabledSharedExtComputationData()
```

Реализация для этой записи пока не установлена.

<a id="sym-770724"></a>

## HdExtComputation::HdExtComputation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputation.h, строка 134 · prototype

```
HdExtComputation::HdExtComputation()
```

Явное объявление · строки 134–134

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-770725"></a>

## HdExtComputation::HdExtComputation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputation.h, строка 135 · prototype

```
HdExtComputation::HdExtComputation(const HdExtComputation &)
```

Явное объявление · строки 135–135

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-770726"></a>

## HdExtComputation::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputation.h, строка 136 · prototype

```
HdExtComputation & HdExtComputation::operator =(const HdExtComputation &)
```

Явное объявление · строки 136–136

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-770727"></a>

## HdExtComputationContext::HdExtComputationContext

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationContext.h, строка 22 · prototype

```
HdExtComputationContext::HdExtComputationContext()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-770728"></a>

## HdExtComputationContext::~HdExtComputationContext

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationContext.h, строка 23 · prototype

```
HdExtComputationContext::~HdExtComputationContext()
```

Реализация для этой записи пока не установлена.

<a id="sym-770729"></a>

## HdExtComputationContext::GetInputValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationContext.h, строка 31 · prototype

```
const VtValue & HdExtComputationContext::GetInputValue(const TfToken & name) const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-770730"></a>

## HdExtComputationContext::GetTypedInputValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationContext.h, строка 40 · prototype

```
T HdExtComputationContext::GetTypedInputValue(const TfToken & name) const
```

[Разбор связанной реализации](symbols-0771.md#sym-770738)

Комментарий исходника

```

Obtains the value of an named input to the computation.

The code will issue a coding error and return a default constructed
value if the input is missing or is of the wrong type.
```

<a id="sym-770731"></a>

## HdExtComputationContext::GetOptionalInputValuePtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationContext.h, строка 47 · prototype

```
const VtValue * HdExtComputationContext::GetOptionalInputValuePtr(const TfToken & name) const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-770732"></a>

## HdExtComputationContext::GetOptionalTypedInputValuePtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationContext.h, строка 58 · prototype

```
const T * HdExtComputationContext::GetOptionalTypedInputValuePtr(const TfToken & name) const
```

[Разбор связанной реализации](symbols-0771.md#sym-770739)

Комментарий исходника

```

Obtains the value of an named input to the computation.

If the input isn't present, a nullptr will be returned. If the input
is of the wrong type, a coding error will be issued and a nullptr will
be returned.
```

<a id="sym-770733"></a>

## HdExtComputationContext::SetOutputValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationContext.h, строка 63 · prototype

```
void HdExtComputationContext::SetOutputValue(const TfToken & name,const VtValue & output)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-770734"></a>

## HdExtComputationContext::SetTypedOutputValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationContext.h, строка 69 · prototype

```
void HdExtComputationContext::SetTypedOutputValue(const TfToken & name,const T & output)
```

[Разбор связанной реализации](symbols-0771.md#sym-770740)

Комментарий исходника

```

Set the value of the specified output.
```

<a id="sym-770735"></a>

## HdExtComputationContext::RaiseComputationError

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationContext.h, строка 75 · prototype

```
void HdExtComputationContext::RaiseComputationError()
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-770736"></a>

## HdExtComputationContext::HdExtComputationContext

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationContext.h, строка 78 · prototype

```
HdExtComputationContext::HdExtComputationContext(const HdExtComputationContext &)
```

Явное объявление · строки 78–78

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-770737"></a>

## HdExtComputationContext::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationContext.h, строка 79 · prototype

```
HdExtComputationContext & HdExtComputationContext::operator =(const HdExtComputationContext &)
```

Явное объявление · строки 79–79

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-770738"></a>

## HdExtComputationContext::GetTypedInputValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationContext.h, строка 85 · function

```
T HdExtComputationContext::GetTypedInputValue(const TfToken & name) const
```

AST · строки 85–97

```
87 Объявляет — const VtValue &v = GetInputValue(name);
88 Если (!v.IsHolding<T>())
89   Вызывает TF_CODING_ERROR( "HdExtComputationContext::GetTypedInputValue<T> called with type T" "not matching the type of the input value for '%s'.", name.GetText())
93   Возвращает {}
96 Возвращает v.UncheckedGet<T>()
```

<a id="sym-770739"></a>

## HdExtComputationContext::GetOptionalTypedInputValuePtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationContext.h, строка 101 · function

```
const T * HdExtComputationContext::GetOptionalTypedInputValuePtr(const TfToken & name) const
```

AST · строки 101–117

```
103 Объявляет — const VtValue * const v = GetOptionalInputValuePtr(name);
104 Если (!v)
105   Возвращает nullptr
108 Если (!v->IsHolding<T>())
109   Вызывает TF_CODING_ERROR( "HdExtComputationContext::GetOptionalTypedInputValue<T> called with " "type T not matching the type of the input value for '%s'.", name.GetText())
113   Возвращает nullptr
116 Возвращает &(v->UncheckedGet<T>())
```

<a id="sym-770740"></a>

## HdExtComputationContext::SetTypedOutputValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationContext.h, строка 122 · function

```
void HdExtComputationContext::SetTypedOutputValue(const TfToken & name,const T & output)
```

AST · строки 122–125

```
124 Вызывает SetOutputValue(name, VtValue(output))
```

<a id="sym-770741"></a>

## HdExtComputationContextInternal::HdExtComputationContextInternal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationContextInternal.h, строка 26 · prototype

```
HD_API HdExtComputationContextInternal::HdExtComputationContextInternal()
```

Реализация для этой записи пока не установлена.

<a id="sym-770742"></a>

## HdExtComputationContextInternal::~HdExtComputationContextInternal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationContextInternal.h, строка 29 · prototype

```
HD_API HdExtComputationContextInternal::~HdExtComputationContextInternal()
```

Реализация для этой записи пока не установлена.

<a id="sym-770743"></a>

## HdExtComputationContextInternal::GetInputValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationContextInternal.h, строка 38 · prototype

```
HD_API const VtValue & HdExtComputationContextInternal::GetInputValue(const TfToken & name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-770744"></a>

## HdExtComputationContextInternal::GetOptionalInputValuePtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationContextInternal.h, строка 46 · prototype

```
HD_API const VtValue * HdExtComputationContextInternal::GetOptionalInputValuePtr(const TfToken & name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-770745"></a>

## HdExtComputationContextInternal::SetOutputValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationContextInternal.h, строка 52 · prototype

```
HD_API void HdExtComputationContextInternal::SetOutputValue(const TfToken & name,const VtValue & output)
```

Реализация для этой записи пока не установлена.

<a id="sym-770746"></a>

## HdExtComputationContextInternal::SetInputValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationContextInternal.h, строка 59 · prototype

```
HD_API void HdExtComputationContextInternal::SetInputValue(const TfToken & name,const VtValue & input)
```

Реализация для этой записи пока не установлена.

<a id="sym-770747"></a>

## HdExtComputationContextInternal::GetOutputValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationContextInternal.h, строка 64 · prototype

```
HD_API bool HdExtComputationContextInternal::GetOutputValue(const TfToken & name,VtValue * output) const
```

Реализация для этой записи пока не установлена.

<a id="sym-770748"></a>

## HdExtComputationContextInternal::HasComputationError

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationContextInternal.h, строка 69 · prototype

```
HD_API bool HdExtComputationContextInternal::HasComputationError()
```

Реализация для этой записи пока не установлена.

<a id="sym-770749"></a>

## HdExtComputationContextInternal::RaiseComputationError

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationContextInternal.h, строка 76 · prototype

```
HD_API void HdExtComputationContextInternal::RaiseComputationError()
```

Реализация для этой записи пока не установлена.

<a id="sym-770750"></a>

## HdExtComputationContextInternal::HdExtComputationContextInternal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationContextInternal.h, строка 86 · prototype

```
HdExtComputationContextInternal::HdExtComputationContextInternal(const HdExtComputationContextInternal &)
```

Явное объявление · строки 86–86

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-770751"></a>

## HdExtComputationContextInternal::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationContextInternal.h, строка 88 · prototype

```
HdExtComputationContextInternal & HdExtComputationContextInternal::operator =(const HdExtComputationContextInternal &)
```

Явное объявление · строки 88–88

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-770752"></a>

## HdExtComputationCpuCallback::~HdExtComputationCpuCallback

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationCpuCallback.h, строка 29 · prototype

```
HD_API HdExtComputationCpuCallback::~HdExtComputationCpuCallback()
```

Реализация для этой записи пока не установлена.

<a id="sym-770753"></a>

## HdExtComputationCpuCallback::Compute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationCpuCallback.h, строка 32 · prototype

```
void HdExtComputationCpuCallback::Compute(HdExtComputationContext * ctx)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-770754"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationInputComputationSchema.h, строка 39 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(HdExtComputationInputComputationSchemaTokens,HD_API,HD_EXT_COMPUTATION_INPUT_COMPUTATION_SCHEMA_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-770755"></a>

## HdExtComputationInputComputationSchema::HdExtComputationInputComputationSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationInputComputationSchema.h, строка 53 · function

```
HdExtComputationInputComputationSchema::HdExtComputationInputComputationSchema(HdContainerDataSourceHandle container)
```

AST · строки 53–54

```
54 Инициализирует — : HdSchema(container)
54 Пустое тело функции.
```

<a id="sym-770756"></a>

## HdExtComputationInputComputationSchema::GetSourceComputation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationInputComputationSchema.h, строка 65 · prototype

```
HD_API HdPathDataSourceHandle HdExtComputationInputComputationSchema::GetSourceComputation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770757"></a>

## HdExtComputationInputComputationSchema::GetSourceComputationOutputName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationInputComputationSchema.h, строка 68 · prototype

```
HD_API HdTokenDataSourceHandle HdExtComputationInputComputationSchema::GetSourceComputationOutputName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770758"></a>

## HdExtComputationInputComputationSchema::BuildRetained

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationInputComputationSchema.h, строка 84 · prototype

```
HD_API HdContainerDataSourceHandle HdExtComputationInputComputationSchema::BuildRetained(const HdPathDataSourceHandle & sourceComputation,const HdTokenDataSourceHandle & sourceComputationOutputName)
```

Реализация для этой записи пока не установлена.

<a id="sym-770759"></a>

## HdExtComputationInputComputationSchema::Builder::SetSourceComputation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationInputComputationSchema.h, строка 99 · prototype

```
HD_API Builder & HdExtComputationInputComputationSchema::Builder::SetSourceComputation(const HdPathDataSourceHandle & sourceComputation)
```

Реализация для этой записи пока не установлена.

<a id="sym-770760"></a>

## HdExtComputationInputComputationSchema::Builder::SetSourceComputationOutputName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationInputComputationSchema.h, строка 102 · prototype

```
HD_API Builder & HdExtComputationInputComputationSchema::Builder::SetSourceComputationOutputName(const HdTokenDataSourceHandle & sourceComputationOutputName)
```

Реализация для этой записи пока не установлена.

<a id="sym-770761"></a>

## HdExtComputationInputComputationSchema::Builder::Build

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationInputComputationSchema.h, строка 107 · prototype

```
HD_API HdContainerDataSourceHandle HdExtComputationInputComputationSchema::Builder::Build()
```

Реализация для этой записи пока не установлена.

<a id="sym-770762"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationOutputSchema.h, строка 38 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(HdExtComputationOutputSchemaTokens,HD_API,HD_EXT_COMPUTATION_OUTPUT_SCHEMA_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-770763"></a>

## HdExtComputationOutputSchema::HdExtComputationOutputSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationOutputSchema.h, строка 52 · function

```
HdExtComputationOutputSchema::HdExtComputationOutputSchema(HdContainerDataSourceHandle container)
```

AST · строки 52–53

```
53 Инициализирует — : HdSchema(container)
53 Пустое тело функции.
```

<a id="sym-770764"></a>

## HdExtComputationOutputSchema::GetValueType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationOutputSchema.h, строка 64 · prototype

```
HD_API HdTupleTypeDataSourceHandle HdExtComputationOutputSchema::GetValueType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770765"></a>

## HdExtComputationOutputSchema::BuildRetained

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationOutputSchema.h, строка 80 · prototype

```
HD_API HdContainerDataSourceHandle HdExtComputationOutputSchema::BuildRetained(const HdTupleTypeDataSourceHandle & valueType)
```

Реализация для этой записи пока не установлена.

<a id="sym-770766"></a>

## HdExtComputationOutputSchema::Builder::SetValueType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationOutputSchema.h, строка 94 · prototype

```
HD_API Builder & HdExtComputationOutputSchema::Builder::SetValueType(const HdTupleTypeDataSourceHandle & valueType)
```

Реализация для этой записи пока не установлена.

<a id="sym-770767"></a>

## HdExtComputationOutputSchema::Builder::Build

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationOutputSchema.h, строка 99 · prototype

```
HD_API HdContainerDataSourceHandle HdExtComputationOutputSchema::Builder::Build()
```

Реализация для этой записи пока не установлена.

<a id="sym-770768"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationPrimvarSchema.h, строка 43 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(HdExtComputationPrimvarSchemaTokens,HD_API,HD_EXT_COMPUTATION_PRIMVAR_SCHEMA_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-770769"></a>

## HdExtComputationPrimvarSchema::HdExtComputationPrimvarSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationPrimvarSchema.h, строка 57 · function

```
HdExtComputationPrimvarSchema::HdExtComputationPrimvarSchema(HdContainerDataSourceHandle container)
```

AST · строки 57–58

```
58 Инициализирует — : HdSchema(container)
58 Пустое тело функции.
```

<a id="sym-770770"></a>

## HdExtComputationPrimvarSchema::BuildInterpolationDataSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationPrimvarSchema.h, строка 65 · function

```
HdTokenDataSourceHandle HdExtComputationPrimvarSchema::BuildInterpolationDataSource(TfToken interpolation)
```

Возвращает результат HdPrimvarSchema::BuildInterpolationDataSource с аргументами interpolation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает HdPrimvarSchema::BuildInterpolationDataSource(interpolation)
```

<a id="sym-770771"></a>

## HdExtComputationPrimvarSchema::BuildRoleDataSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationPrimvarSchema.h, строка 70 · function

```
HdTokenDataSourceHandle HdExtComputationPrimvarSchema::BuildRoleDataSource(TfToken role)
```

Возвращает результат HdPrimvarSchema::BuildRoleDataSource с аргументами role. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–72

```
71 Возвращает HdPrimvarSchema::BuildRoleDataSource(role)
```

<a id="sym-770772"></a>

## HdExtComputationPrimvarSchema::GetInterpolation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationPrimvarSchema.h, строка 80 · prototype

```
HD_API HdTokenDataSourceHandle HdExtComputationPrimvarSchema::GetInterpolation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770773"></a>

## HdExtComputationPrimvarSchema::GetRole

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationPrimvarSchema.h, строка 83 · prototype

```
HD_API HdTokenDataSourceHandle HdExtComputationPrimvarSchema::GetRole() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770774"></a>

## HdExtComputationPrimvarSchema::GetSourceComputation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationPrimvarSchema.h, строка 86 · prototype

```
HD_API HdPathDataSourceHandle HdExtComputationPrimvarSchema::GetSourceComputation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770775"></a>

## HdExtComputationPrimvarSchema::GetSourceComputationOutputName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationPrimvarSchema.h, строка 89 · prototype

```
HD_API HdTokenDataSourceHandle HdExtComputationPrimvarSchema::GetSourceComputationOutputName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770776"></a>

## HdExtComputationPrimvarSchema::GetValueType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationPrimvarSchema.h, строка 92 · prototype

```
HD_API HdTupleTypeDataSourceHandle HdExtComputationPrimvarSchema::GetValueType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770777"></a>

## HdExtComputationPrimvarSchema::BuildRetained

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationPrimvarSchema.h, строка 108 · prototype

```
HD_API HdContainerDataSourceHandle HdExtComputationPrimvarSchema::BuildRetained(const HdTokenDataSourceHandle & interpolation,const HdTokenDataSourceHandle & role,const HdPathDataSourceHandle & sourceComputation,const HdTokenDataSourceHandle & sourceComputationOutputName,const HdTupleTypeDataSourceHandle & valueType)
```

Реализация для этой записи пока не установлена.

<a id="sym-770778"></a>

## HdExtComputationPrimvarSchema::Builder::SetInterpolation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationPrimvarSchema.h, строка 126 · prototype

```
HD_API Builder & HdExtComputationPrimvarSchema::Builder::SetInterpolation(const HdTokenDataSourceHandle & interpolation)
```

Реализация для этой записи пока не установлена.

<a id="sym-770779"></a>

## HdExtComputationPrimvarSchema::Builder::SetRole

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationPrimvarSchema.h, строка 129 · prototype

```
HD_API Builder & HdExtComputationPrimvarSchema::Builder::SetRole(const HdTokenDataSourceHandle & role)
```

Реализация для этой записи пока не установлена.

<a id="sym-770780"></a>

## HdExtComputationPrimvarSchema::Builder::SetSourceComputation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationPrimvarSchema.h, строка 132 · prototype

```
HD_API Builder & HdExtComputationPrimvarSchema::Builder::SetSourceComputation(const HdPathDataSourceHandle & sourceComputation)
```

Реализация для этой записи пока не установлена.

<a id="sym-770781"></a>

## HdExtComputationPrimvarSchema::Builder::SetSourceComputationOutputName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationPrimvarSchema.h, строка 135 · prototype

```
HD_API Builder & HdExtComputationPrimvarSchema::Builder::SetSourceComputationOutputName(const HdTokenDataSourceHandle & sourceComputationOutputName)
```

Реализация для этой записи пока не установлена.

<a id="sym-770782"></a>

## HdExtComputationPrimvarSchema::Builder::SetValueType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationPrimvarSchema.h, строка 138 · prototype

```
HD_API Builder & HdExtComputationPrimvarSchema::Builder::SetValueType(const HdTupleTypeDataSourceHandle & valueType)
```

Реализация для этой записи пока не установлена.

<a id="sym-770783"></a>

## HdExtComputationPrimvarSchema::Builder::Build

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationPrimvarSchema.h, строка 143 · prototype

```
HD_API HdContainerDataSourceHandle HdExtComputationPrimvarSchema::Builder::Build()
```

Реализация для этой записи пока не установлена.

<a id="sym-770784"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationPrimvarsSchema.h, строка 39 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(HdExtComputationPrimvarsSchemaTokens,HD_API,HD_EXT_COMPUTATION_PRIMVARS_SCHEMA_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-770785"></a>

## HdExtComputationPrimvarsSchema::HdExtComputationPrimvarsSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationPrimvarsSchema.h, строка 53 · function

```
HdExtComputationPrimvarsSchema::HdExtComputationPrimvarsSchema(HdContainerDataSourceHandle container)
```

AST · строки 53–54

```
54 Инициализирует — : HdSchema(container)
54 Пустое тело функции.
```

<a id="sym-770786"></a>

## HdExtComputationPrimvarsSchema::GetFromParent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationPrimvarsSchema.h, строка 62 · prototype

```
HD_API HdExtComputationPrimvarsSchema HdExtComputationPrimvarsSchema::GetFromParent(const HdContainerDataSourceHandle & fromParentContainer)
```

Реализация для этой записи пока не установлена.

<a id="sym-770787"></a>

## HdExtComputationPrimvarsSchema::GetExtComputationPrimvarNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationPrimvarsSchema.h, строка 74 · prototype

```
HD_API TfTokenVector HdExtComputationPrimvarsSchema::GetExtComputationPrimvarNames() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770788"></a>

## HdExtComputationPrimvarsSchema::GetExtComputationPrimvar

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationPrimvarsSchema.h, строка 77 · prototype

```
HD_API HdExtComputationPrimvarSchema HdExtComputationPrimvarsSchema::GetExtComputationPrimvar(const TfToken & name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-770789"></a>

## HdExtComputationPrimvarsSchema::GetSchemaToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationPrimvarsSchema.h, строка 87 · prototype

```
HD_API const TfToken & HdExtComputationPrimvarsSchema::GetSchemaToken()
```

Реализация для этой записи пока не установлена.

<a id="sym-770790"></a>

## HdExtComputationPrimvarsSchema::GetDefaultLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationPrimvarsSchema.h, строка 92 · prototype

```
HD_API const HdDataSourceLocator & HdExtComputationPrimvarsSchema::GetDefaultLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-770791"></a>

## HdExtComputationPrimvarsSchema::BuildRetained

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationPrimvarsSchema.h, строка 100 · prototype

```
HD_API HdContainerDataSourceHandle HdExtComputationPrimvarsSchema::BuildRetained(size_t count,const TfToken * names,const HdDataSourceBaseHandle * values)
```

Реализация для этой записи пока не установлена.

<a id="sym-770792"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationSchema.h, строка 54 · prototype

```
TF_DECLARE_PUBLIC_TOKENS(HdExtComputationSchemaTokens,HD_API,HD_EXT_COMPUTATION_SCHEMA_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-770793"></a>

## HdExtComputationSchema::HdExtComputationSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationSchema.h, строка 68 · function

```
HdExtComputationSchema::HdExtComputationSchema(HdContainerDataSourceHandle container)
```

AST · строки 68–69

```
69 Инициализирует — : HdSchema(container)
69 Пустое тело функции.
```

<a id="sym-770794"></a>

## HdExtComputationSchema::GetFromParent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationSchema.h, строка 77 · prototype

```
HD_API HdExtComputationSchema HdExtComputationSchema::GetFromParent(const HdContainerDataSourceHandle & fromParentContainer)
```

Реализация для этой записи пока не установлена.

<a id="sym-770795"></a>

## HdExtComputationSchema::GetInputValues

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationSchema.h, строка 89 · prototype

```
HD_API HdSampledDataSourceContainerSchema HdExtComputationSchema::GetInputValues() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770796"></a>

## HdExtComputationSchema::GetInputComputations

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationSchema.h, строка 92 · prototype

```
HD_API HdExtComputationInputComputationContainerSchema HdExtComputationSchema::GetInputComputations() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770797"></a>

## HdExtComputationSchema::GetOutputs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationSchema.h, строка 95 · prototype

```
HD_API HdExtComputationOutputContainerSchema HdExtComputationSchema::GetOutputs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770798"></a>

## HdExtComputationSchema::GetGlslKernel

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationSchema.h, строка 98 · prototype

```
HD_API HdStringDataSourceHandle HdExtComputationSchema::GetGlslKernel() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770799"></a>

## HdExtComputationSchema::GetCpuCallback

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationSchema.h, строка 101 · prototype

```
HD_API HdExtComputationCpuCallbackDataSourceHandle HdExtComputationSchema::GetCpuCallback() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770800"></a>

## HdExtComputationSchema::GetDispatchCount

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationSchema.h, строка 104 · prototype

```
HD_API HdSizetDataSourceHandle HdExtComputationSchema::GetDispatchCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770801"></a>

## HdExtComputationSchema::GetElementCount

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationSchema.h, строка 107 · prototype

```
HD_API HdSizetDataSourceHandle HdExtComputationSchema::GetElementCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770802"></a>

## HdExtComputationSchema::GetSchemaToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationSchema.h, строка 117 · prototype

```
HD_API const TfToken & HdExtComputationSchema::GetSchemaToken()
```

Реализация для этой записи пока не установлена.

<a id="sym-770803"></a>

## HdExtComputationSchema::GetDefaultLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationSchema.h, строка 122 · prototype

```
HD_API const HdDataSourceLocator & HdExtComputationSchema::GetDefaultLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-770804"></a>

## HdExtComputationSchema::GetInputValuesLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationSchema.h, строка 137 · prototype

```
HD_API const HdDataSourceLocator & HdExtComputationSchema::GetInputValuesLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-770805"></a>

## HdExtComputationSchema::GetInputComputationsLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationSchema.h, строка 141 · prototype

```
HD_API const HdDataSourceLocator & HdExtComputationSchema::GetInputComputationsLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-770806"></a>

## HdExtComputationSchema::GetOutputsLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationSchema.h, строка 145 · prototype

```
HD_API const HdDataSourceLocator & HdExtComputationSchema::GetOutputsLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-770807"></a>

## HdExtComputationSchema::GetGlslKernelLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationSchema.h, строка 149 · prototype

```
HD_API const HdDataSourceLocator & HdExtComputationSchema::GetGlslKernelLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-770808"></a>

## HdExtComputationSchema::GetCpuCallbackLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationSchema.h, строка 153 · prototype

```
HD_API const HdDataSourceLocator & HdExtComputationSchema::GetCpuCallbackLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-770809"></a>

## HdExtComputationSchema::GetDispatchCountLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationSchema.h, строка 157 · prototype

```
HD_API const HdDataSourceLocator & HdExtComputationSchema::GetDispatchCountLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-770810"></a>

## HdExtComputationSchema::GetElementCountLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationSchema.h, строка 161 · prototype

```
HD_API const HdDataSourceLocator & HdExtComputationSchema::GetElementCountLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-770811"></a>

## HdExtComputationSchema::BuildRetained

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationSchema.h, строка 176 · prototype

```
HD_API HdContainerDataSourceHandle HdExtComputationSchema::BuildRetained(const HdContainerDataSourceHandle & inputValues,const HdContainerDataSourceHandle & inputComputations,const HdContainerDataSourceHandle & outputs,const HdStringDataSourceHandle & glslKernel,const HdExtComputationCpuCallbackDataSourceHandle & cpuCallback,const HdSizetDataSourceHandle & dispatchCount,const HdSizetDataSourceHandle & elementCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-770812"></a>

## HdExtComputationSchema::Builder::SetInputValues

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationSchema.h, строка 196 · prototype

```
HD_API Builder & HdExtComputationSchema::Builder::SetInputValues(const HdContainerDataSourceHandle & inputValues)
```

Реализация для этой записи пока не установлена.

<a id="sym-770813"></a>

## HdExtComputationSchema::Builder::SetInputComputations

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationSchema.h, строка 199 · prototype

```
HD_API Builder & HdExtComputationSchema::Builder::SetInputComputations(const HdContainerDataSourceHandle & inputComputations)
```

Реализация для этой записи пока не установлена.

<a id="sym-770814"></a>

## HdExtComputationSchema::Builder::SetOutputs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationSchema.h, строка 202 · prototype

```
HD_API Builder & HdExtComputationSchema::Builder::SetOutputs(const HdContainerDataSourceHandle & outputs)
```

Реализация для этой записи пока не установлена.

<a id="sym-770815"></a>

## HdExtComputationSchema::Builder::SetGlslKernel

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationSchema.h, строка 205 · prototype

```
HD_API Builder & HdExtComputationSchema::Builder::SetGlslKernel(const HdStringDataSourceHandle & glslKernel)
```

Реализация для этой записи пока не установлена.

<a id="sym-770816"></a>

## HdExtComputationSchema::Builder::SetCpuCallback

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationSchema.h, строка 208 · prototype

```
HD_API Builder & HdExtComputationSchema::Builder::SetCpuCallback(const HdExtComputationCpuCallbackDataSourceHandle & cpuCallback)
```

Реализация для этой записи пока не установлена.

<a id="sym-770817"></a>

## HdExtComputationSchema::Builder::SetDispatchCount

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationSchema.h, строка 211 · prototype

```
HD_API Builder & HdExtComputationSchema::Builder::SetDispatchCount(const HdSizetDataSourceHandle & dispatchCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-770818"></a>

## HdExtComputationSchema::Builder::SetElementCount

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationSchema.h, строка 214 · prototype

```
HD_API Builder & HdExtComputationSchema::Builder::SetElementCount(const HdSizetDataSourceHandle & elementCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-770819"></a>

## HdExtComputationSchema::Builder::Build

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationSchema.h, строка 219 · prototype

```
HD_API HdContainerDataSourceHandle HdExtComputationSchema::Builder::Build()
```

Реализация для этой записи пока не установлена.

<a id="sym-770820"></a>

## HdExtComputationUtils::GetComputedPrimvarValues

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationUtils.h, строка 45 · prototype

```
HD_API ValueStore HdExtComputationUtils::GetComputedPrimvarValues(HdExtComputationPrimvarDescriptorVector const & compPrimvars,HdSceneDelegate * sceneDelegate)
```

Реализация для этой записи пока не установлена.

<a id="sym-770821"></a>

## HdExtComputationUtils::SampleComputedPrimvarValues

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationUtils.h, строка 60 · prototype

```
void HdExtComputationUtils::SampleComputedPrimvarValues(HdExtComputationPrimvarDescriptorVector const & compPrimvars,HdSceneDelegate * sceneDelegate,size_t maxSampleCount,SampledValueStore<CAPACITY> * computedPrimvarValueStore)
```

[Разбор связанной реализации](symbols-0771.md#sym-770830)

<a id="sym-770822"></a>

## HdExtComputationUtils::SampleComputedPrimvarValues

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationUtils.h, строка 69 · prototype

```
void HdExtComputationUtils::SampleComputedPrimvarValues(HdExtComputationPrimvarDescriptorVector const & compPrimvars,HdSceneDelegate * sceneDelegate,float startTime,float endTime,size_t maxSampleCount,SampledValueStore<CAPACITY> * computedPrimvarValueStore)
```

[Разбор связанной реализации](symbols-0771.md#sym-770831)

<a id="sym-770823"></a>

## HdExtComputationUtils::DependencySort

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationUtils.h, строка 88 · prototype

```
HD_API bool HdExtComputationUtils::DependencySort(ComputationDependencyMap cdm,HdExtComputationConstPtrVector * sortedComps)
```

Реализация для этой записи пока не установлена.

<a id="sym-770824"></a>

## HdExtComputationUtils::PrintDependencyMap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationUtils.h, строка 93 · prototype

```
HD_API void HdExtComputationUtils::PrintDependencyMap(ComputationDependencyMap const & cdm)
```

Реализация для этой записи пока не установлена.

<a id="sym-770825"></a>

## HdExtComputationUtils::_SampleComputedPrimvarValues

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationUtils.h, строка 98 · prototype

```
void HdExtComputationUtils::_SampleComputedPrimvarValues(HdExtComputationPrimvarDescriptorVector const & compPrimvars,HdSceneDelegate * sceneDelegate,std::optional<std::pair<float,float>> startAndEndTime,size_t maxSampleCount,SampledValueStore<CAPACITY> * computedPrimvarValueStore)
```

[Разбор связанной реализации](symbols-0771.md#sym-770832)

<a id="sym-770826"></a>

## HdExtComputationUtils::_GenerateDependencyMap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationUtils.h, строка 107 · prototype

```
HD_API ComputationDependencyMap HdExtComputationUtils::_GenerateDependencyMap(HdExtComputationPrimvarDescriptorVector const & compPrimvars,HdSceneDelegate * sceneDelegate)
```

Реализация для этой записи пока не установлена.

<a id="sym-770827"></a>

## HdExtComputationUtils::_ExecuteSampledComputations

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationUtils.h, строка 113 · prototype

```
void HdExtComputationUtils::_ExecuteSampledComputations(HdExtComputationConstPtrVector computations,HdSceneDelegate * sceneDelegate,std::optional<std::pair<float,float>> startAndEndTime,size_t maxSampleCount,SampledValueStore<CAPACITY> * valueStore)
```

[Разбор связанной реализации](symbols-0771.md#sym-770833)

<a id="sym-770828"></a>

## HdExtComputationUtils::_LimitTimeSamples

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationUtils.h, строка 124 · prototype

```
HD_API void HdExtComputationUtils::_LimitTimeSamples(size_t maxSampleCount,std::vector<double> * times)
```

Реализация для этой записи пока не установлена.

<a id="sym-770829"></a>

## HdExtComputationUtils::_InvokeComputation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationUtils.h, строка 133 · prototype

```
HD_API bool HdExtComputationUtils::_InvokeComputation(HdSceneDelegate & sceneDelegate,HdExtComputation const & computation,TfSpan<const VtValue> sceneInputValues,TfSpan<const VtValue> compInputValues,TfSpan<VtValue> compOutputValues)
```

Реализация для этой записи пока не установлена.

<a id="sym-770830"></a>

## HdExtComputationUtils::SampleComputedPrimvarValues

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationUtils.h, строка 143 · function

```
void HdExtComputationUtils::SampleComputedPrimvarValues(HdExtComputationPrimvarDescriptorVector const & compPrimvars,HdSceneDelegate * sceneDelegate,size_t maxSampleCount,SampledValueStore<CAPACITY> * computedPrimvarValueStore)
```

AST · строки 143–156

```
150 Вызывает _SampleComputedPrimvarValues<CAPACITY>( compPrimvars, sceneDelegate, /* startAndEndTime = */ std::nullopt, maxSampleCount, computedPrimvarValueStore)
```

<a id="sym-770831"></a>

## HdExtComputationUtils::SampleComputedPrimvarValues

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationUtils.h, строка 160 · function

```
void HdExtComputationUtils::SampleComputedPrimvarValues(HdExtComputationPrimvarDescriptorVector const & compPrimvars,HdSceneDelegate * sceneDelegate,float startTime,float endTime,size_t maxSampleCount,SampledValueStore<CAPACITY> * computedPrimvarValueStore)
```

AST · строки 160–174

```
168 Вызывает _SampleComputedPrimvarValues<CAPACITY>( compPrimvars, sceneDelegate, { {startTime, endTime }}, maxSampleCount, computedPrimvarValueStore)
```

<a id="sym-770832"></a>

## HdExtComputationUtils::_SampleComputedPrimvarValues

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationUtils.h, строка 178 · function

```
void HdExtComputationUtils::_SampleComputedPrimvarValues(HdExtComputationPrimvarDescriptorVector const & compPrimvars,HdSceneDelegate * sceneDelegate,std::optional<std::pair<float,float>> startAndEndTime,size_t maxSampleCount,SampledValueStore<CAPACITY> * computedPrimvarValueStore)
```

AST · строки 178–211

```
186 Вызывает HD_TRACE_FUNCTION()
189 Объявляет — ComputationDependencyMap cdm = _GenerateDependencyMap(compPrimvars, sceneDelegate);
193 Объявляет — HdExtComputationConstPtrVector sortedComputations;
194 Объявляет — bool success = DependencySort(cdm, &sortedComputations);
195 Если (!success)
196   Завершает вызов без значения
200 Объявляет — SampledValueStore<CAPACITY> valueStore;
201 Вызывает _ExecuteSampledComputations<CAPACITY>(sortedComputations, sceneDelegate, startAndEndTime, maxSampleCount, &valueStore)
207 Перебор — for (auto const& pv : compPrimvars)
208   Объявляет — TfToken const& compOutputName = pv.sourceComputationOutputName;
209   Записывает в (*computedPrimvarValueStore)[pv.name] значение valueStore[compOutputName]
```

<a id="sym-770833"></a>

## HdExtComputationUtils::_ExecuteSampledComputations

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extComputationUtils.h, строка 215 · function

```
void HdExtComputationUtils::_ExecuteSampledComputations(HdExtComputationConstPtrVector computations,HdSceneDelegate * sceneDelegate,std::optional<std::pair<float,float>> startAndEndTime,size_t maxSampleCount,SampledValueStore<CAPACITY> * valueStore)
```

AST · строки 215–328

```
223 Вызывает HD_TRACE_FUNCTION()
225 Перебор — for (auto const& comp : computations)
226   Объявляет — SdfPath const& compId = comp->GetId();
228   Объявляет — TfTokenVector const& sceneInputNames = comp->GetSceneInputNames();
229   Объявляет — HdExtComputationInputDescriptorVector const& compInputs = comp->GetComputationInputs();
231   Объявляет — HdExtComputationOutputDescriptorVector const& compOutputs = comp->GetComputationOutputs();
235   Объявляет — std::vector<double> times;
236   Перебор — for (TfToken const& input : sceneInputNames)
237     Объявляет — auto &samples = (*valueStore)[input];
238     Если (startAndEndTime)
239       Вызывает sceneDelegate->SampleExtComputationInput( compId, input, startAndEndTime->first, startAndEndTime->second, &samples)
243     Иначе
244       Вызывает sceneDelegate->SampleExtComputationInput( compId, input, &samples)
249     Цикл — for (size_t i = 0; i < samples.count; ++i)
250       Вызывает times.push_back(samples.times[i])
253   Если (comp->IsInputAggregation())
256     Переходит к следующей итерации — continue;
260   Перебор — for (auto const& computedInput : compInputs)
261     Объявляет — auto const& samples = valueStore->at(computedInput.sourceComputationOutputName);
263     Цикл — for (size_t i = 0; i < samples.count; ++i)
264       Вызывает times.push_back(samples.times[i])
269   Вызывает _LimitTimeSamples(maxSampleCount, &times)
272   Перебор — for (const TfToken &name : comp->GetOutputNames())
274     Объявляет — auto &output_samples = (*valueStore)[name];
275     Вызывает output_samples.Resize(times.size())
276     Записывает в output_samples.count значение 0
279   Объявляет — TfSmallVector<VtValue, CAPACITY> sceneInputValues;
280   Вызывает sceneInputValues.reserve(sceneInputNames.size())
282   Объявляет — TfSmallVector<VtValue, CAPACITY> compInputValues;
283   Вызывает compInputValues.reserve(compInputs.size())
285   Объявляет — TfSmallVector<VtValue, CAPACITY> compOutputValues;
288   Перебор — for (double t : times)
292     Вызывает sceneInputValues.clear()
293     Перебор — for (auto const& sceneInput : comp->GetSceneInputNames())
294       Объявляет — auto const& samples = valueStore->at(sceneInput);
295       Вызывает sceneInputValues.push_back(samples.Resample(t))
298     Вызывает compInputValues.clear()
299     Перебор — for (auto const& computedInput : compInputs)
300       Объявляет — auto const& samples = valueStore->at(computedInput.sourceComputationOutputName);
302       Вызывает compInputValues.push_back(samples.Resample(t))
305     Вызывает compOutputValues.resize(compOutputs.size())
306     Если (!_InvokeComputation(*sceneDelegate, *comp, TfMakeSpan(sceneInputValues), TfMakeSpan(compInputValues), TfMakeSpan(compOutputValues)))
312       Переходит к следующей итерации — continue;
317     Цикл — for (size_t i = 0; i < compOutputValues.size(); ++i)
318       Объявляет — auto &output_samples = (*valueStore)[compOutputs[i].name];
320       Записывает в output_samples.times[output_samples.count] значение t
321       Записывает в output_samples.values[output_samples.count] значение std::move(compOutputValues[i])
323       Операция — ++output_samples.count
```

<a id="sym-770834"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extentSchema.h, строка 40 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(HdExtentSchemaTokens,HD_API,HD_EXTENT_SCHEMA_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-770835"></a>

## HdExtentSchema::HdExtentSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extentSchema.h, строка 54 · function

```
HdExtentSchema::HdExtentSchema(HdContainerDataSourceHandle container)
```

AST · строки 54–55

```
55 Инициализирует — : HdSchema(container)
55 Пустое тело функции.
```

<a id="sym-770836"></a>

## HdExtentSchema::GetFromParent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extentSchema.h, строка 63 · prototype

```
HD_API HdExtentSchema HdExtentSchema::GetFromParent(const HdContainerDataSourceHandle & fromParentContainer)
```

Реализация для этой записи пока не установлена.

<a id="sym-770837"></a>

## HdExtentSchema::GetMin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extentSchema.h, строка 75 · prototype

```
HD_API HdVec3dDataSourceHandle HdExtentSchema::GetMin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770838"></a>

## HdExtentSchema::GetMax

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extentSchema.h, строка 78 · prototype

```
HD_API HdVec3dDataSourceHandle HdExtentSchema::GetMax() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770839"></a>

## HdExtentSchema::GetSchemaToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extentSchema.h, строка 88 · prototype

```
HD_API const TfToken & HdExtentSchema::GetSchemaToken()
```

Реализация для этой записи пока не установлена.

<a id="sym-770840"></a>

## HdExtentSchema::GetDefaultLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extentSchema.h, строка 93 · prototype

```
HD_API const HdDataSourceLocator & HdExtentSchema::GetDefaultLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-770841"></a>

## HdExtentSchema::BuildRetained

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extentSchema.h, строка 109 · prototype

```
HD_API HdContainerDataSourceHandle HdExtentSchema::BuildRetained(const HdVec3dDataSourceHandle & min,const HdVec3dDataSourceHandle & max)
```

Реализация для этой записи пока не установлена.

<a id="sym-770842"></a>

## HdExtentSchema::Builder::SetMin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extentSchema.h, строка 124 · prototype

```
HD_API Builder & HdExtentSchema::Builder::SetMin(const HdVec3dDataSourceHandle & min)
```

Реализация для этой записи пока не установлена.

<a id="sym-770843"></a>

## HdExtentSchema::Builder::SetMax

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extentSchema.h, строка 127 · prototype

```
HD_API Builder & HdExtentSchema::Builder::SetMax(const HdVec3dDataSourceHandle & max)
```

Реализация для этой записи пока не установлена.

<a id="sym-770844"></a>

## HdExtentSchema::Builder::Build

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/extentSchema.h, строка 132 · prototype

```
HD_API HdContainerDataSourceHandle HdExtentSchema::Builder::Build()
```

Реализация для этой записи пока не установлена.

<a id="sym-770845"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/field.h, строка 23 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(HdFieldTokens,HD_API,HD_FIELD_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-770846"></a>

## HdField::HdField

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/field.h, строка 37 · prototype

```
HD_API HdField::HdField(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-770847"></a>

## HdField::~HdField

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/field.h, строка 39 · prototype

```
HD_API HdField::~HdField()
```

Реализация для этой записи пока не установлена.

<a id="sym-770848"></a>

## TF_DECLARE_WEAK_AND_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/filteringSceneIndex.h, строка 26 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_WEAK_AND_REF_PTRS(HdFilteringSceneIndexBase)
```

[Одноимённые определения макроса](macros.md#macro-1866)

<a id="sym-770849"></a>

## HdFilteringSceneIndexBase::GetInputScenes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/filteringSceneIndex.h, строка 37 · prototype

```
std::vector<HdSceneIndexBaseRefPtr> HdFilteringSceneIndexBase::GetInputScenes() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-770850"></a>

## HdEncapsulatingSceneIndexBase::GetEncapsulatedScenes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/filteringSceneIndex.h, строка 108 · prototype

```
std::vector<HdSceneIndexBaseRefPtr> HdEncapsulatingSceneIndexBase::GetEncapsulatedScenes() const
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-770851"></a>

## HdEncapsulatingSceneIndexBase::Cast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/filteringSceneIndex.h, строка 110 · prototype

```
HdEncapsulatingSceneIndexBase * HdEncapsulatingSceneIndexBase::Cast(const HdSceneIndexBaseRefPtr &)
```

Реализация для этой записи пока не установлена.

<a id="sym-770852"></a>

## TF_DECLARE_WEAK_AND_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/filteringSceneIndex.h, строка 113 · prototype

```
TF_DECLARE_WEAK_AND_REF_PTRS(HdSingleInputFilteringSceneIndexBase)
```

[Одноимённые определения макроса](macros.md#macro-1866)

<a id="sym-770853"></a>

## HdSingleInputFilteringSceneIndexBase::GetInputScenes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/filteringSceneIndex.h, строка 125 · prototype

```
HD_API std::vector<HdSceneIndexBaseRefPtr> HdSingleInputFilteringSceneIndexBase::GetInputScenes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770854"></a>

## HdSingleInputFilteringSceneIndexBase::HdSingleInputFilteringSceneIndexBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/filteringSceneIndex.h, строка 129 · prototype

```
HD_API HdSingleInputFilteringSceneIndexBase::HdSingleInputFilteringSceneIndexBase(const HdSceneIndexBaseRefPtr & inputSceneIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-770855"></a>

## HdSingleInputFilteringSceneIndexBase::_PrimsAdded

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/filteringSceneIndex.h, строка 132 · prototype

```
void HdSingleInputFilteringSceneIndexBase::_PrimsAdded(const HdSceneIndexBase & sender,const HdSceneIndexObserver::AddedPrimEntries & entries)
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-770856"></a>

## HdSingleInputFilteringSceneIndexBase::_PrimsRemoved

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/filteringSceneIndex.h, строка 136 · prototype

```
void HdSingleInputFilteringSceneIndexBase::_PrimsRemoved(const HdSceneIndexBase & sender,const HdSceneIndexObserver::RemovedPrimEntries & entries)
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-770857"></a>

## HdSingleInputFilteringSceneIndexBase::_PrimsDirtied

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/filteringSceneIndex.h, строка 140 · prototype

```
void HdSingleInputFilteringSceneIndexBase::_PrimsDirtied(const HdSceneIndexBase & sender,const HdSceneIndexObserver::DirtiedPrimEntries & entries)
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-770858"></a>

## HdSingleInputFilteringSceneIndexBase::_PrimsRenamed

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/filteringSceneIndex.h, строка 146 · prototype

```
HD_API void HdSingleInputFilteringSceneIndexBase::_PrimsRenamed(const HdSceneIndexBase & sender,const HdSceneIndexObserver::RenamedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-770859"></a>

## HdSingleInputFilteringSceneIndexBase::_GetInputSceneIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/filteringSceneIndex.h, строка 154 · function

```
const HdSceneIndexBaseRefPtr & HdSingleInputFilteringSceneIndexBase::_GetInputSceneIndex() const
```

Границы Ctags · строки 154–156

```
155 Возвращает _inputSceneIndex
```

<a id="sym-770860"></a>

## HdSingleInputFilteringSceneIndexBase::_Observer::_Observer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/filteringSceneIndex.h, строка 167 · function

```
HdSingleInputFilteringSceneIndexBase::_Observer::_Observer(HdSingleInputFilteringSceneIndexBase * owner)
```

AST · строки 167–168

```
168 Инициализирует — : _owner(owner)
168 Пустое тело функции.
```

<a id="sym-770861"></a>

## HdSingleInputFilteringSceneIndexBase::_Observer::PrimsAdded

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/filteringSceneIndex.h, строка 171 · prototype

```
HD_API void HdSingleInputFilteringSceneIndexBase::_Observer::PrimsAdded(const HdSceneIndexBase & sender,const AddedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-770862"></a>

## HdSingleInputFilteringSceneIndexBase::_Observer::PrimsRemoved

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/filteringSceneIndex.h, строка 176 · prototype

```
HD_API void HdSingleInputFilteringSceneIndexBase::_Observer::PrimsRemoved(const HdSceneIndexBase & sender,const RemovedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-770863"></a>

## HdSingleInputFilteringSceneIndexBase::_Observer::PrimsDirtied

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/filteringSceneIndex.h, строка 181 · prototype

```
HD_API void HdSingleInputFilteringSceneIndexBase::_Observer::PrimsDirtied(const HdSceneIndexBase & sender,const DirtiedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-770864"></a>

## HdSingleInputFilteringSceneIndexBase::_Observer::PrimsRenamed

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/filteringSceneIndex.h, строка 186 · prototype

```
HD_API void HdSingleInputFilteringSceneIndexBase::_Observer::PrimsRenamed(const HdSceneIndexBase & sender,const RenamedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-770865"></a>

## Hd_FlatNormals::ComputeFlatNormals

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/flatNormals.h, строка 37 · prototype

```
HD_API VtArray<GfVec3f> Hd_FlatNormals::ComputeFlatNormals(HdMeshTopology const * topology,GfVec3f const * pointsPtr)
```

Реализация для этой записи пока не установлена.

<a id="sym-770866"></a>

## Hd_FlatNormals::ComputeFlatNormals

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/flatNormals.h, строка 41 · prototype

```
HD_API VtArray<GfVec3d> Hd_FlatNormals::ComputeFlatNormals(HdMeshTopology const * topology,GfVec3d const * pointsPtr)
```

Реализация для этой записи пока не установлена.

<a id="sym-770867"></a>

## Hd_FlatNormals::ComputeFlatNormalsPacked

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/flatNormals.h, строка 45 · prototype

```
HD_API VtArray<HdVec4f_2_10_10_10_REV> Hd_FlatNormals::ComputeFlatNormalsPacked(HdMeshTopology const * topology,GfVec3f const * pointsPtr)
```

Реализация для этой записи пока не установлена.

<a id="sym-770868"></a>

## Hd_FlatNormals::ComputeFlatNormalsPacked

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/flatNormals.h, строка 49 · prototype

```
HD_API VtArray<HdVec4f_2_10_10_10_REV> Hd_FlatNormals::ComputeFlatNormalsPacked(HdMeshTopology const * topology,GfVec3d const * pointsPtr)
```

Реализация для этой записи пока не установлена.

<a id="sym-770869"></a>

## Hd_FlatNormals::Hd_FlatNormals

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/flatNormals.h, строка 54 · prototype

```
Hd_FlatNormals::Hd_FlatNormals()
```

Явное объявление · строки 54–54

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-770870"></a>

## Hd_FlatNormals::~Hd_FlatNormals

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/flatNormals.h, строка 55 · prototype

```
Hd_FlatNormals::~Hd_FlatNormals()
```

Явное объявление · строки 55–55

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-770871"></a>

## HdFlattenedDataSourceProvider::Context::Context

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/flattenedDataSourceProvider.h, строка 35 · function

```
HdFlattenedDataSourceProvider::Context::Context(const HdSceneIndexBase & flatteningSceneIndex,const SdfPath & primPath,const TfToken & name,const HdSceneIndexPrim & inputPrim)
```

AST · строки 35–45

```
40 Инициализирует — : _flatteningSceneIndex(flatteningSceneIndex) , _primPath(primPath) , _name(name) , _inputPrim(inputPrim)
44 Пустое тело функции.
```

<a id="sym-770872"></a>

## HdFlattenedDataSourceProvider::Context::GetInputDataSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/flattenedDataSourceProvider.h, строка 50 · prototype

```
HD_API HdContainerDataSourceHandle HdFlattenedDataSourceProvider::Context::GetInputDataSource() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770873"></a>

## HdFlattenedDataSourceProvider::Context::GetFlattenedDataSourceFromParentPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/flattenedDataSourceProvider.h, строка 54 · prototype

```
HD_API HdContainerDataSourceHandle HdFlattenedDataSourceProvider::Context::GetFlattenedDataSourceFromParentPrim() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770874"></a>

## HdFlattenedDataSourceProvider::Context::GetInputPrimType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/flattenedDataSourceProvider.h, строка 57 · function

```
HD_API const TfToken & HdFlattenedDataSourceProvider::Context::GetInputPrimType() const
```

Границы Ctags · строки 57–59

```
58 Возвращает _inputPrim.primType
```

<a id="sym-770875"></a>

## HdFlattenedDataSourceProvider::~HdFlattenedDataSourceProvider

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/flattenedDataSourceProvider.h, строка 69 · prototype

```
HD_API HdFlattenedDataSourceProvider::~HdFlattenedDataSourceProvider()
```

Реализация для этой записи пока не установлена.

<a id="sym-770876"></a>

## HdFlattenedDataSourceProvider::GetFlattenedDataSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/flattenedDataSourceProvider.h, строка 72 · prototype

```
HdContainerDataSourceHandle HdFlattenedDataSourceProvider::GetFlattenedDataSource(const Context & ctx) const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-770877"></a>

## HdFlattenedDataSourceProvider::ComputeDirtyLocatorsForDescendants

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/flattenedDataSourceProvider.h, строка 97 · prototype

```
void HdFlattenedDataSourceProvider::ComputeDirtyLocatorsForDescendants(HdDataSourceLocatorSet * locators) const
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-770878"></a>

## HdMakeDataSourceContainingFlattenedDataSourceProvider::Make

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/flattenedDataSourceProvider.h, строка 106 · function

```
HdTypedSampledDataSource<HdFlattenedDataSourceProviderSharedPtr>::Handle HdMakeDataSourceContainingFlattenedDataSourceProvider::Make()
```

AST · строки 106–111

```
108 Операция — using DataSource = HdRetainedTypedSampledDataSource<HdFlattenedDataSourceProviderSharedPtr>;
110 Возвращает DataSource::New(std::make_shared<T>())
```

<a id="sym-770879"></a>

## HdFlattenedDataSourceProviders

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/flattenedDataSourceProviders.h, строка 21 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE HD_API HdContainerDataSourceHandle HdFlattenedDataSourceProviders()
```

Реализация для этой записи пока не установлена.

<a id="sym-770880"></a>

## HdFlattenedOverlayDataSourceProvider::GetFlattenedDataSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/flattenedOverlayDataSourceProvider.h, строка 24 · prototype

```
HD_API HdContainerDataSourceHandle HdFlattenedOverlayDataSourceProvider::GetFlattenedDataSource(const Context &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-770881"></a>

## HdFlattenedOverlayDataSourceProvider::ComputeDirtyLocatorsForDescendants

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/flattenedOverlayDataSourceProvider.h, строка 28 · prototype

```
HD_API void HdFlattenedOverlayDataSourceProvider::ComputeDirtyLocatorsForDescendants(HdDataSourceLocatorSet * locators) const
```

Реализация для этой записи пока не установлена.

<a id="sym-770882"></a>

## HdFlattenedPrimvarsDataSourceProvider::GetFlattenedDataSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/flattenedPrimvarsDataSourceProvider.h, строка 19 · prototype

```
HD_API HdContainerDataSourceHandle HdFlattenedPrimvarsDataSourceProvider::GetFlattenedDataSource(const Context &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-770883"></a>

## HdFlattenedPrimvarsDataSourceProvider::ComputeDirtyLocatorsForDescendants

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/flattenedPrimvarsDataSourceProvider.h, строка 23 · prototype

```
HD_API void HdFlattenedPrimvarsDataSourceProvider::ComputeDirtyLocatorsForDescendants(HdDataSourceLocatorSet * locators) const
```

Реализация для этой записи пока не установлена.

<a id="sym-770884"></a>

## HdFlattenedPurposeDataSourceProvider::GetFlattenedDataSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/flattenedPurposeDataSourceProvider.h, строка 19 · prototype

```
HD_API HdContainerDataSourceHandle HdFlattenedPurposeDataSourceProvider::GetFlattenedDataSource(const Context &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-770885"></a>

## HdFlattenedPurposeDataSourceProvider::ComputeDirtyLocatorsForDescendants

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/flattenedPurposeDataSourceProvider.h, строка 23 · prototype

```
HD_API void HdFlattenedPurposeDataSourceProvider::ComputeDirtyLocatorsForDescendants(HdDataSourceLocatorSet * locators) const
```

Реализация для этой записи пока не установлена.

<a id="sym-770886"></a>

## HdFlattenedVisibilityDataSourceProvider::GetFlattenedDataSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/flattenedVisibilityDataSourceProvider.h, строка 19 · prototype

```
HD_API HdContainerDataSourceHandle HdFlattenedVisibilityDataSourceProvider::GetFlattenedDataSource(const Context &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-770887"></a>

## HdFlattenedVisibilityDataSourceProvider::ComputeDirtyLocatorsForDescendants

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/flattenedVisibilityDataSourceProvider.h, строка 23 · prototype

```
HD_API void HdFlattenedVisibilityDataSourceProvider::ComputeDirtyLocatorsForDescendants(HdDataSourceLocatorSet * locators) const
```

Реализация для этой записи пока не установлена.

<a id="sym-770888"></a>

## HdFlattenedXformDataSourceProvider::GetFlattenedDataSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/flattenedXformDataSourceProvider.h, строка 19 · prototype

```
HD_API HdContainerDataSourceHandle HdFlattenedXformDataSourceProvider::GetFlattenedDataSource(const Context &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-770889"></a>

## HdFlattenedXformDataSourceProvider::ComputeDirtyLocatorsForDescendants

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/flattenedXformDataSourceProvider.h, строка 23 · prototype

```
HD_API void HdFlattenedXformDataSourceProvider::ComputeDirtyLocatorsForDescendants(HdDataSourceLocatorSet * locators) const
```

Реализация для этой записи пока не установлена.

<a id="sym-770890"></a>

## TF_DECLARE_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/flatteningSceneIndex.h, строка 33 · prototype

```
TF_DECLARE_REF_PTRS(HdFlatteningSceneIndex)
```

[Одноимённые определения макроса](macros.md#macro-1865)

<a id="sym-770891"></a>

## HdFlatteningSceneIndex::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/flatteningSceneIndex.h, строка 55 · function

```
HdFlatteningSceneIndexRefPtr HdFlatteningSceneIndex::New(HdSceneIndexBaseRefPtr const & inputScene,HdContainerDataSourceHandle const & inputArgs)
```

AST · строки 55–60

```
58 Возвращает TfCreateRefPtr( new HdFlatteningSceneIndex(inputScene, inputArgs))
```

<a id="sym-770892"></a>

## HdFlatteningSceneIndex::~HdFlatteningSceneIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/flatteningSceneIndex.h, строка 63 · prototype

```
HD_API HdFlatteningSceneIndex::~HdFlatteningSceneIndex()
```

Реализация для этой записи пока не установлена.

<a id="sym-770893"></a>

## HdFlatteningSceneIndex::GetPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/flatteningSceneIndex.h, строка 67 · prototype

```
HD_API HdSceneIndexPrim HdFlatteningSceneIndex::GetPrim(const SdfPath & primPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-770894"></a>

## HdFlatteningSceneIndex::GetChildPrimPaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/flatteningSceneIndex.h, строка 70 · prototype

```
HD_API SdfPathVector HdFlatteningSceneIndex::GetChildPrimPaths(const SdfPath & primPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-770895"></a>

## HdFlatteningSceneIndex::GetFlattenedDataSourceNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/flatteningSceneIndex.h, строка 74 · function

```
const TfTokenVector & HdFlatteningSceneIndex::GetFlattenedDataSourceNames() const
```

AST · строки 74–76

```
75 Возвращает _dataSourceNames
```

<a id="sym-770896"></a>

## HdFlatteningSceneIndex::GetFlattenedDataSourceProviders

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/flatteningSceneIndex.h, строка 80 · function

```
const HdFlattenedDataSourceProviderSharedPtrVector & HdFlatteningSceneIndex::GetFlattenedDataSourceProviders() const
```

AST · строки 80–82

```
81 Возвращает _dataSourceProviders
```

<a id="sym-770897"></a>

## HdFlatteningSceneIndex::HdFlatteningSceneIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/flatteningSceneIndex.h, строка 87 · prototype

```
HD_API HdFlatteningSceneIndex::HdFlatteningSceneIndex(HdSceneIndexBaseRefPtr const & inputScene,HdContainerDataSourceHandle const & inputArgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-770898"></a>

## HdFlatteningSceneIndex::_PrimsAdded

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/flatteningSceneIndex.h, строка 92 · prototype

```
void HdFlatteningSceneIndex::_PrimsAdded(const HdSceneIndexBase & sender,const HdSceneIndexObserver::AddedPrimEntries & entries)
```

Комментарий исходника

```
satisfying HdSingleInputFilteringSceneIndexBase
```

<a id="sym-770899"></a>

## HdFlatteningSceneIndex::_PrimsRemoved

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/flatteningSceneIndex.h, строка 96 · prototype

```
void HdFlatteningSceneIndex::_PrimsRemoved(const HdSceneIndexBase & sender,const HdSceneIndexObserver::RemovedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-770900"></a>

## HdFlatteningSceneIndex::_PrimsDirtied

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/flatteningSceneIndex.h, строка 100 · prototype

```
void HdFlatteningSceneIndex::_PrimsDirtied(const HdSceneIndexBase & sender,const HdSceneIndexObserver::DirtiedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-770901"></a>

## HdFlatteningSceneIndex::_ConsolidateRecentPrims

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/flatteningSceneIndex.h, строка 111 · prototype

```
void HdFlatteningSceneIndex::_ConsolidateRecentPrims()
```

Комментарий исходника

```
Consolidate _recentPrims into _prims.
```

<a id="sym-770902"></a>

## HdFlatteningSceneIndex::_DirtyHierarchy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/flatteningSceneIndex.h, строка 116 · prototype

```
void HdFlatteningSceneIndex::_DirtyHierarchy(const SdfPath & primPath,const _DataSourceLocatorSetVector & relativeDirtyLocators,const HdDataSourceLocatorSet & dirtyLocators,_AdditionalDirtiedVector * additionalDirty) const
```

Реализация для этой записи пока не установлена.

<a id="sym-770903"></a>

## HdFlatteningSceneIndex::_PrimDirtied

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/flatteningSceneIndex.h, строка 122 · prototype

```
void HdFlatteningSceneIndex::_PrimDirtied(const HdSceneIndexObserver::DirtiedPrimEntry & entry,_AdditionalDirtiedVector * additionalDirty) const
```

Реализация для этой записи пока не установлена.

<a id="sym-770904"></a>

## HdFlatteningSceneIndex::_PathHashCompare::equal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/flatteningSceneIndex.h, строка 145 · function

```
bool HdFlatteningSceneIndex::_PathHashCompare::equal(const SdfPath & a,const SdfPath & b)
```

Результат определяет оператор == для левого операнда a и правого операнда b.

AST · строки 145–147

```
146 Возвращает a == b
```

<a id="sym-770905"></a>

## HdFlatteningSceneIndex::_PathHashCompare::hash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/flatteningSceneIndex.h, строка 148 · function

```
size_t HdFlatteningSceneIndex::_PathHashCompare::hash(const SdfPath & path)
```

Возвращает результат hash_value с аргументами path. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–150

```
149 Возвращает hash_value(path)
```

<a id="sym-770906"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/geomSubset.h, строка 46 · prototype

```
HD_API bool operator ==(const HdGeomSubset & lhs,const HdGeomSubset & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-770907"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/geomSubsetSchema.h, строка 43 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(HdGeomSubsetSchemaTokens,HD_API,HD_GEOM_SUBSET_SCHEMA_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-770908"></a>

## HdGeomSubsetSchema::HdGeomSubsetSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/geomSubsetSchema.h, строка 57 · function

```
HdGeomSubsetSchema::HdGeomSubsetSchema(HdContainerDataSourceHandle container)
```

AST · строки 57–58

```
58 Инициализирует — : HdSchema(container)
58 Пустое тело функции.
```

<a id="sym-770909"></a>

## HdGeomSubsetSchema::GetFromParent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/geomSubsetSchema.h, строка 66 · prototype

```
HD_API HdGeomSubsetSchema HdGeomSubsetSchema::GetFromParent(const HdContainerDataSourceHandle & fromParentContainer)
```

Реализация для этой записи пока не установлена.

<a id="sym-770910"></a>

## HdGeomSubsetSchema::GetType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/geomSubsetSchema.h, строка 78 · prototype

```
HD_API HdTokenDataSourceHandle HdGeomSubsetSchema::GetType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770911"></a>

## HdGeomSubsetSchema::GetIndices

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/geomSubsetSchema.h, строка 81 · prototype

```
HD_API HdIntArrayDataSourceHandle HdGeomSubsetSchema::GetIndices() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770912"></a>

## HdGeomSubsetSchema::GetSchemaToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/geomSubsetSchema.h, строка 91 · prototype

```
HD_API const TfToken & HdGeomSubsetSchema::GetSchemaToken()
```

Реализация для этой записи пока не установлена.

<a id="sym-770913"></a>

## HdGeomSubsetSchema::GetDefaultLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/geomSubsetSchema.h, строка 96 · prototype

```
HD_API const HdDataSourceLocator & HdGeomSubsetSchema::GetDefaultLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-770914"></a>

## HdGeomSubsetSchema::BuildRetained

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/geomSubsetSchema.h, строка 112 · prototype

```
HD_API HdContainerDataSourceHandle HdGeomSubsetSchema::BuildRetained(const HdTokenDataSourceHandle & type,const HdIntArrayDataSourceHandle & indices)
```

Реализация для этой записи пока не установлена.

<a id="sym-770915"></a>

## HdGeomSubsetSchema::Builder::SetType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/geomSubsetSchema.h, строка 127 · prototype

```
HD_API Builder & HdGeomSubsetSchema::Builder::SetType(const HdTokenDataSourceHandle & type)
```

Реализация для этой записи пока не установлена.

<a id="sym-770916"></a>

## HdGeomSubsetSchema::Builder::SetIndices

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/geomSubsetSchema.h, строка 130 · prototype

```
HD_API Builder & HdGeomSubsetSchema::Builder::SetIndices(const HdIntArrayDataSourceHandle & indices)
```

Реализация для этой записи пока не установлена.

<a id="sym-770917"></a>

## HdGeomSubsetSchema::Builder::Build

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/geomSubsetSchema.h, строка 135 · prototype

```
HD_API HdContainerDataSourceHandle HdGeomSubsetSchema::Builder::Build()
```

Реализация для этой записи пока не установлена.

<a id="sym-770918"></a>

## HdGeomSubsetSchema::BuildTypeDataSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/geomSubsetSchema.h, строка 151 · prototype

```
HD_API HdTokenDataSourceHandle HdGeomSubsetSchema::BuildTypeDataSource(const TfToken & type)
```

Реализация для этой записи пока не установлена.

<a id="sym-770919"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/imageShader.h, строка 28 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(HdImageShaderTokens,HD_API,HD_IMAGE_SHADER_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-770920"></a>

## HdImageShader::HdImageShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/imageShader.h, строка 43 · prototype

```
HD_API HdImageShader::HdImageShader(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-770921"></a>

## HdImageShader::~HdImageShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/imageShader.h, строка 45 · prototype

```
HD_API HdImageShader::~HdImageShader()
```

Реализация для этой записи пока не установлена.

<a id="sym-770922"></a>

## HdImageShader::Sync

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/imageShader.h, строка 69 · prototype

```
HD_API void HdImageShader::Sync(HdSceneDelegate * sceneDelegate,HdRenderParam * renderParam,HdDirtyBits * dirtyBits)
```

Реализация для этой записи пока не установлена.

<a id="sym-770923"></a>

## HdImageShader::GetInitialDirtyBitsMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/imageShader.h, строка 78 · prototype

```
HD_API HdDirtyBits HdImageShader::GetInitialDirtyBitsMask() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770924"></a>

## HdImageShader::GetEnabled

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/imageShader.h, строка 84 · prototype

```
HD_API bool HdImageShader::GetEnabled() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770925"></a>

## HdImageShader::GetPriority

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/imageShader.h, строка 87 · prototype

```
HD_API int HdImageShader::GetPriority() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770926"></a>

## HdImageShader::GetFilePath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/imageShader.h, строка 90 · prototype

```
HD_API const std::string & HdImageShader::GetFilePath() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770927"></a>

## HdImageShader::GetConstants

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/imageShader.h, строка 93 · prototype

```
HD_API const VtDictionary & HdImageShader::GetConstants() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770928"></a>

## HdImageShader::GetMaterialNetwork

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/imageShader.h, строка 96 · prototype

```
HD_API const HdMaterialNetworkInterface * HdImageShader::GetMaterialNetwork() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770929"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/imageShaderSchema.h, строка 45 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(HdImageShaderSchemaTokens,HD_API,HD_IMAGE_SHADER_SCHEMA_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-770930"></a>

## HdImageShaderSchema::HdImageShaderSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/imageShaderSchema.h, строка 59 · function

```
HdImageShaderSchema::HdImageShaderSchema(HdContainerDataSourceHandle container)
```

AST · строки 59–60

```
60 Инициализирует — : HdSchema(container)
60 Пустое тело функции.
```

<a id="sym-770931"></a>

## HdImageShaderSchema::GetFromParent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/imageShaderSchema.h, строка 68 · prototype

```
HD_API HdImageShaderSchema HdImageShaderSchema::GetFromParent(const HdContainerDataSourceHandle & fromParentContainer)
```

Реализация для этой записи пока не установлена.

<a id="sym-770932"></a>

## HdImageShaderSchema::GetEnabled

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/imageShaderSchema.h, строка 80 · prototype

```
HD_API HdBoolDataSourceHandle HdImageShaderSchema::GetEnabled() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770933"></a>

## HdImageShaderSchema::GetPriority

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/imageShaderSchema.h, строка 83 · prototype

```
HD_API HdIntDataSourceHandle HdImageShaderSchema::GetPriority() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770934"></a>

## HdImageShaderSchema::GetFilePath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/imageShaderSchema.h, строка 86 · prototype

```
HD_API HdStringDataSourceHandle HdImageShaderSchema::GetFilePath() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770935"></a>

## HdImageShaderSchema::GetConstants

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/imageShaderSchema.h, строка 89 · prototype

```
HD_API HdSampledDataSourceContainerSchema HdImageShaderSchema::GetConstants() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770936"></a>

## HdImageShaderSchema::GetMaterialNetwork

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/imageShaderSchema.h, строка 92 · prototype

```
HD_API HdMaterialNetworkSchema HdImageShaderSchema::GetMaterialNetwork() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770937"></a>

## HdImageShaderSchema::GetSchemaToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/imageShaderSchema.h, строка 102 · prototype

```
HD_API const TfToken & HdImageShaderSchema::GetSchemaToken()
```

Реализация для этой записи пока не установлена.

<a id="sym-770938"></a>

## HdImageShaderSchema::GetDefaultLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/imageShaderSchema.h, строка 107 · prototype

```
HD_API const HdDataSourceLocator & HdImageShaderSchema::GetDefaultLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-770939"></a>

## HdImageShaderSchema::GetEnabledLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/imageShaderSchema.h, строка 122 · prototype

```
HD_API const HdDataSourceLocator & HdImageShaderSchema::GetEnabledLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-770940"></a>

## HdImageShaderSchema::GetPriorityLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/imageShaderSchema.h, строка 126 · prototype

```
HD_API const HdDataSourceLocator & HdImageShaderSchema::GetPriorityLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-770941"></a>

## HdImageShaderSchema::GetFilePathLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/imageShaderSchema.h, строка 130 · prototype

```
HD_API const HdDataSourceLocator & HdImageShaderSchema::GetFilePathLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-770942"></a>

## HdImageShaderSchema::GetConstantsLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/imageShaderSchema.h, строка 134 · prototype

```
HD_API const HdDataSourceLocator & HdImageShaderSchema::GetConstantsLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-770943"></a>

## HdImageShaderSchema::GetMaterialNetworkLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/imageShaderSchema.h, строка 138 · prototype

```
HD_API const HdDataSourceLocator & HdImageShaderSchema::GetMaterialNetworkLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-770944"></a>

## HdImageShaderSchema::BuildRetained

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/imageShaderSchema.h, строка 153 · prototype

```
HD_API HdContainerDataSourceHandle HdImageShaderSchema::BuildRetained(const HdBoolDataSourceHandle & enabled,const HdIntDataSourceHandle & priority,const HdStringDataSourceHandle & filePath,const HdContainerDataSourceHandle & constants,const HdContainerDataSourceHandle & materialNetwork)
```

Реализация для этой записи пока не установлена.

<a id="sym-770945"></a>

## HdImageShaderSchema::Builder::SetEnabled

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/imageShaderSchema.h, строка 171 · prototype

```
HD_API Builder & HdImageShaderSchema::Builder::SetEnabled(const HdBoolDataSourceHandle & enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-770946"></a>

## HdImageShaderSchema::Builder::SetPriority

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/imageShaderSchema.h, строка 174 · prototype

```
HD_API Builder & HdImageShaderSchema::Builder::SetPriority(const HdIntDataSourceHandle & priority)
```

Реализация для этой записи пока не установлена.

<a id="sym-770947"></a>

## HdImageShaderSchema::Builder::SetFilePath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/imageShaderSchema.h, строка 177 · prototype

```
HD_API Builder & HdImageShaderSchema::Builder::SetFilePath(const HdStringDataSourceHandle & filePath)
```

Реализация для этой записи пока не установлена.

<a id="sym-770948"></a>

## HdImageShaderSchema::Builder::SetConstants

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/imageShaderSchema.h, строка 180 · prototype

```
HD_API Builder & HdImageShaderSchema::Builder::SetConstants(const HdContainerDataSourceHandle & constants)
```

Реализация для этой записи пока не установлена.

<a id="sym-770949"></a>

## HdImageShaderSchema::Builder::SetMaterialNetwork

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/imageShaderSchema.h, строка 183 · prototype

```
HD_API Builder & HdImageShaderSchema::Builder::SetMaterialNetwork(const HdContainerDataSourceHandle & materialNetwork)
```

Реализация для этой записи пока не установлена.

<a id="sym-770950"></a>

## HdImageShaderSchema::Builder::Build

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/imageShaderSchema.h, строка 188 · prototype

```
HD_API HdContainerDataSourceHandle HdImageShaderSchema::Builder::Build()
```

Реализация для этой записи пока не установлена.

<a id="sym-770951"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/instanceCategoriesSchema.h, строка 39 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(HdInstanceCategoriesSchemaTokens,HD_API,HD_INSTANCE_CATEGORIES_SCHEMA_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-770952"></a>

## HdInstanceCategoriesSchema::HdInstanceCategoriesSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/instanceCategoriesSchema.h, строка 53 · function

```
HdInstanceCategoriesSchema::HdInstanceCategoriesSchema(HdContainerDataSourceHandle container)
```

AST · строки 53–54

```
54 Инициализирует — : HdSchema(container)
54 Пустое тело функции.
```

<a id="sym-770953"></a>

## HdInstanceCategoriesSchema::GetFromParent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/instanceCategoriesSchema.h, строка 62 · prototype

```
HD_API HdInstanceCategoriesSchema HdInstanceCategoriesSchema::GetFromParent(const HdContainerDataSourceHandle & fromParentContainer)
```

Реализация для этой записи пока не установлена.

<a id="sym-770954"></a>

## HdInstanceCategoriesSchema::GetCategoriesValues

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/instanceCategoriesSchema.h, строка 74 · prototype

```
HD_API HdVectorDataSourceHandle HdInstanceCategoriesSchema::GetCategoriesValues() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770955"></a>

## HdInstanceCategoriesSchema::GetSchemaToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/instanceCategoriesSchema.h, строка 84 · prototype

```
HD_API const TfToken & HdInstanceCategoriesSchema::GetSchemaToken()
```

Реализация для этой записи пока не установлена.

<a id="sym-770956"></a>

## HdInstanceCategoriesSchema::GetDefaultLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/instanceCategoriesSchema.h, строка 89 · prototype

```
HD_API const HdDataSourceLocator & HdInstanceCategoriesSchema::GetDefaultLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-770957"></a>

## HdInstanceCategoriesSchema::BuildRetained

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/instanceCategoriesSchema.h, строка 105 · prototype

```
HD_API HdContainerDataSourceHandle HdInstanceCategoriesSchema::BuildRetained(const HdVectorDataSourceHandle & categoriesValues)
```

Реализация для этой записи пока не установлена.

<a id="sym-770958"></a>

## HdInstanceCategoriesSchema::Builder::SetCategoriesValues

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/instanceCategoriesSchema.h, строка 119 · prototype

```
HD_API Builder & HdInstanceCategoriesSchema::Builder::SetCategoriesValues(const HdVectorDataSourceHandle & categoriesValues)
```

Реализация для этой записи пока не установлена.

<a id="sym-770959"></a>

## HdInstanceCategoriesSchema::Builder::Build

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/instanceCategoriesSchema.h, строка 124 · prototype

```
HD_API HdContainerDataSourceHandle HdInstanceCategoriesSchema::Builder::Build()
```

Реализация для этой записи пока не установлена.

<a id="sym-770960"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/instanceIndicesSchema.h, строка 40 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(HdInstanceIndicesSchemaTokens,HD_API,HD_INSTANCE_INDICES_SCHEMA_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-770961"></a>

## HdInstanceIndicesSchema::HdInstanceIndicesSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/instanceIndicesSchema.h, строка 54 · function

```
HdInstanceIndicesSchema::HdInstanceIndicesSchema(HdContainerDataSourceHandle container)
```

AST · строки 54–55

```
55 Инициализирует — : HdSchema(container)
55 Пустое тело функции.
```

<a id="sym-770962"></a>

## HdInstanceIndicesSchema::GetInstancer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/instanceIndicesSchema.h, строка 66 · prototype

```
HD_API HdPathDataSourceHandle HdInstanceIndicesSchema::GetInstancer() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770963"></a>

## HdInstanceIndicesSchema::GetPrototypeIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/instanceIndicesSchema.h, строка 69 · prototype

```
HD_API HdIntDataSourceHandle HdInstanceIndicesSchema::GetPrototypeIndex() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770964"></a>

## HdInstanceIndicesSchema::GetInstanceIndices

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/instanceIndicesSchema.h, строка 72 · prototype

```
HD_API HdIntArrayDataSourceHandle HdInstanceIndicesSchema::GetInstanceIndices() const
```

Реализация для этой записи пока не установлена.

<a id="sym-770965"></a>

## HdInstanceIndicesSchema::BuildRetained

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/instanceIndicesSchema.h, строка 88 · prototype

```
HD_API HdContainerDataSourceHandle HdInstanceIndicesSchema::BuildRetained(const HdPathDataSourceHandle & instancer,const HdIntDataSourceHandle & prototypeIndex,const HdIntArrayDataSourceHandle & instanceIndices)
```

Реализация для этой записи пока не установлена.

<a id="sym-770966"></a>

## HdInstanceIndicesSchema::Builder::SetInstancer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/instanceIndicesSchema.h, строка 104 · prototype

```
HD_API Builder & HdInstanceIndicesSchema::Builder::SetInstancer(const HdPathDataSourceHandle & instancer)
```

Реализация для этой записи пока не установлена.

<a id="sym-770967"></a>

## HdInstanceIndicesSchema::Builder::SetPrototypeIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/instanceIndicesSchema.h, строка 107 · prototype

```
HD_API Builder & HdInstanceIndicesSchema::Builder::SetPrototypeIndex(const HdIntDataSourceHandle & prototypeIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-770968"></a>

## HdInstanceIndicesSchema::Builder::SetInstanceIndices

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/instanceIndicesSchema.h, строка 110 · prototype

```
HD_API Builder & HdInstanceIndicesSchema::Builder::SetInstanceIndices(const HdIntArrayDataSourceHandle & instanceIndices)
```

Реализация для этой записи пока не установлена.

<a id="sym-770969"></a>

## HdInstanceIndicesSchema::Builder::Build

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/instanceIndicesSchema.h, строка 115 · prototype

```
HD_API HdContainerDataSourceHandle HdInstanceIndicesSchema::Builder::Build()
```

Реализация для этой записи пока не установлена.

<a id="sym-770970"></a>

## HdInstance::ValueHolder::ValueHolder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/instanceRegistry.h, строка 51 · function

```
HdInstance::ValueHolder::ValueHolder(ValueType const & value=ValueType ())
```

AST · строки 51–54

```
52 Инициализирует — : value(value) , recycleCounter(0)
54 Пустое тело функции.
```

<a id="sym-770971"></a>

## HdInstance::ValueHolder::ResetRecycleCounter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/instanceRegistry.h, строка 55 · function

```
void HdInstance::ValueHolder::ResetRecycleCounter()
```

Выполняет присваивание recycleCounter из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 55–57

```
56 Записывает в recycleCounter значение 0
```

<a id="sym-770972"></a>

## HdInstance::HdInstance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/instanceRegistry.h, строка 67 · prototype

```
HdInstance::HdInstance()
```

Явное объявление · строки 67–67

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-770973"></a>

## HdInstance::HdInstance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/instanceRegistry.h, строка 71 · function

```
HdInstance::HdInstance(KeyType const & key,ValueType const & value,RegistryLock && registryLock,Dictionary * container)
```

AST · строки 71–80

```
75 Инициализирует — : _key(key) , _value(value) , _registryLock(std::move(registryLock)) , _container(container) , _isFirstInstance(!bool(_value))
80 Пустое тело функции.
```

<a id="sym-770974"></a>

## HdInstance::HdInstance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/instanceRegistry.h, строка 85 · function

```
HdInstance::HdInstance(KeyType const & key)
```

AST · строки 85–91

```
86 Инициализирует — : _key(key) , _value(ValueType()) , _registryLock() , _container(nullptr) , _isFirstInstance(!bool(_value))
91 Пустое тело функции.
```

<a id="sym-770975"></a>

## HdInstance::GetKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/instanceRegistry.h, строка 94 · function

```
KeyType const & HdInstance::GetKey() const
```

Границы Ctags · строки 94–94

```
94 Возвращает _key
```

<a id="sym-770976"></a>

## HdInstance::GetValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/instanceRegistry.h, строка 97 · function

```
ValueType const & HdInstance::GetValue() const
```

Границы Ctags · строки 97–97

```
97 Возвращает _value
```

<a id="sym-770977"></a>

## HdInstance::SetValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/instanceRegistry.h, строка 100 · function

```
void HdInstance::SetValue(ValueType const & value)
```

AST · строки 100–103

```
101 Если (_container)
101   Записывает в (*_container)[_key] значение ValueHolder(value)
102 Записывает в _value значение value
```

<a id="sym-770978"></a>

## HdInstance::IsFirstInstance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/instanceRegistry.h, строка 106 · function

```
bool HdInstance::IsFirstInstance() const
```

AST · строки 106–108

```
107 Возвращает _isFirstInstance
```

<a id="sym-770979"></a>

## HdInstanceRegistry::HdInstanceRegistry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/instanceRegistry.h, строка 133 · prototype

```
HdInstanceRegistry::HdInstanceRegistry()
```

Явное объявление · строки 133–133

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-770980"></a>

## HdInstanceRegistry::HdInstanceRegistry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/instanceRegistry.h, строка 137 · function

```
HdInstanceRegistry::HdInstanceRegistry(const HdInstanceRegistry & other)
```

AST · строки 137–140

```
138 Инициализирует — : _dictionary(other._dictionary) , _registryMutex()
140 Пустое тело функции.
```

<a id="sym-770981"></a>

## HdInstanceRegistry::GetInstance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/instanceRegistry.h, строка 143 · prototype

```
InstanceType HdInstanceRegistry::GetInstance(typename InstanceType::KeyType const & key)
```

Комментарий исходника

```
Returns a shared instance for given key.
```

<a id="sym-770982"></a>

## HdInstanceRegistry::FindInstance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/instanceRegistry.h, строка 148 · prototype

```
InstanceType HdInstanceRegistry::FindInstance(typename InstanceType::KeyType const & key,bool * found)
```

Комментарий исходника

```
Returns a shared instance for a given key
only if the key exists in the dictionary.
```

<a id="sym-770983"></a>

## HdInstanceRegistry::GarbageCollect

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/instanceRegistry.h, строка 156 · prototype

```
size_t HdInstanceRegistry::GarbageCollect(int recycleCount=0)
```

[Разбор связанной реализации](symbols-0771.md#sym-770993)

Комментарий исходника

```
Removes unreferenced entries and returns the count
of remaining entries. When recycleCount is greater than zero,
unreferenced entries will not be removed until GarbageCollect() is
called that many more times, i.e. allowing unreferenced entries to
be recycled if they are needed again.
```

<a id="sym-770984"></a>

## HdInstanceRegistry::GarbageCollect

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/instanceRegistry.h, строка 165 · prototype

```
size_t HdInstanceRegistry::GarbageCollect(Callback && callback,int recycleCount=0)
```

[Разбор связанной реализации](symbols-0771.md#sym-770995)

Комментарий исходника

```
Removes unreferenced entries and returns the count
of remaining entries. If an entry is to be removed, callback function
"callback" will be called on the entry before removal. When
recycleCount is greater than zero, unreferenced entries will not be
removed until GarbageCollect() is called that many more times, i.e.
allowing unreferenced entries to be recycled if they are needed again.
```

<a id="sym-770985"></a>

## HdInstanceRegistry::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/instanceRegistry.h, строка 170 · function

```
const_iterator HdInstanceRegistry::begin() const
```

Возвращает результат _dictionary.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–170

```
170 Возвращает _dictionary.begin()
```

<a id="sym-770986"></a>

## HdInstanceRegistry::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/instanceRegistry.h, строка 171 · function

```
const_iterator HdInstanceRegistry::end() const
```

Возвращает результат _dictionary.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–171

```
171 Возвращает _dictionary.end()
```

<a id="sym-770987"></a>

## HdInstanceRegistry::size

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/instanceRegistry.h, строка 173 · function

```
size_t HdInstanceRegistry::size() const
```

Возвращает результат _dictionary.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–173

```
173 Возвращает _dictionary.size()
```

<a id="sym-770988"></a>

## HdInstanceRegistry::Invalidate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/instanceRegistry.h, строка 175 · prototype

```
void HdInstanceRegistry::Invalidate()
```

[Разбор связанной реализации](symbols-0771.md#sym-770996)

<a id="sym-770989"></a>

## HdInstanceRegistry::_IsUnique

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/instanceRegistry.h, строка 179 · function

```
bool HdInstanceRegistry::_IsUnique(std::shared_ptr<T> const & value)
```

AST · строки 179–181

```
180 Возвращает value.use_count() == 1
```

<a id="sym-770990"></a>

## HdInstanceRegistry::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/instanceRegistry.h, строка 186 · prototype

```
HdInstanceRegistry & HdInstanceRegistry::operator =(HdInstanceRegistry &)
```

Явное объявление · строки 186–186

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-770991"></a>

## HdInstanceRegistry::GetInstance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/instanceRegistry.h, строка 194 · function

```
HdInstance<VALUE> HdInstanceRegistry::GetInstance(typename HdInstance<VALUE>::KeyType const & key)
```

AST с фрагментами · строки 194–213

```
197 Вызывает HD_TRACE_FUNCTION()
198 Вызывает HF_MALLOC_TAG_FUNCTION()
202 Объявляет — typename InstanceType::RegistryLock lock(_registryMutex);
204 Объявляет — typename InstanceType::Dictionary::iterator it = _dictionary.find(key);
205 Если (it == _dictionary.end())
207   Записывает в it значение _dictionary.insert( std::make_pair(key, typename InstanceType::ValueHolder())).first
211 Вызывает it->second.ResetRecycleCounter()
212 Возвращает InstanceType(key, it->second.value, std::move(lock), &_dictionary)
```

<a id="sym-770992"></a>

## HdInstanceRegistry::FindInstance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/instanceRegistry.h, строка 217 · function

```
HdInstance<VALUE> HdInstanceRegistry::FindInstance(typename HdInstance<VALUE>::KeyType const & key,bool * found)
```

AST · строки 217–236

```
220 Вызывает HD_TRACE_FUNCTION()
221 Вызывает HF_MALLOC_TAG_FUNCTION()
225 Объявляет — typename InstanceType::RegistryLock lock(_registryMutex);
227 Объявляет — typename InstanceType::Dictionary::iterator it = _dictionary.find(key);
228 Если (it == _dictionary.end())
229   Записывает в *found значение false
230   Возвращает InstanceType(key, VALUE(), std::move(lock), nullptr)
231 Иначе
232   Записывает в *found значение true
233   Вызывает it->second.ResetRecycleCounter()
234   Возвращает InstanceType(key, it->second.value,std::move(lock),&_dictionary)
```

<a id="sym-770993"></a>

## HdInstanceRegistry::GarbageCollect

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/instanceRegistry.h, строка 240 · function

```
size_t HdInstanceRegistry::GarbageCollect(int recycleCount)
```

AST · строки 240–244

```
243 Возвращает GarbageCollect([](void*){}, recycleCount)
```

<a id="sym-770994"></a>

## HdInstanceRegistry::GarbageCollect::__anondae085080102

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/instanceRegistry.h, строка 243 · function

```
HdInstanceRegistry::GarbageCollect::__anondae085080102(void*)
```

Лямбда AST · строки 243–243

```
243 Захват лямбды — []
243 Пустое тело функции.
```

<a id="sym-770995"></a>

## HdInstanceRegistry::GarbageCollect

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/instanceRegistry.h, строка 249 · function

```
size_t HdInstanceRegistry::GarbageCollect(Callback && callback,int recycleCount)
```

AST · строки 249–274

```
251 Вызывает HD_TRACE_FUNCTION()
252 Вызывает HF_MALLOC_TAG_FUNCTION()
255 Если (recycleCount < 0)
256   Возвращает _dictionary.size()
259 Объявляет — size_t inUseCount = 0;
260 Цикл — for (typename InstanceType::Dictionary::iterator it = _dictionary.begin(); it != _dictionary.end();)
264   Объявляет — bool isUnique = _IsUnique(it->second.value);
265   Если (isUnique && (++it->second.recycleCounter > recycleCount))
266     Вызывает std::forward<Callback>(callback)(it->second.value.get())
267     Записывает в it значение _dictionary.unsafe_erase(it)
268   Иначе
269     Операция — ++it
270     Операция — ++inUseCount
273 Возвращает inUseCount
```

<a id="sym-770996"></a>

## HdInstanceRegistry::Invalidate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/instanceRegistry.h, строка 278 · function

```
void HdInstanceRegistry::Invalidate()
```

AST · строки 278–284

```
280 Вызывает HD_TRACE_FUNCTION()
281 Вызывает HF_MALLOC_TAG_FUNCTION()
283 Вызывает _dictionary.clear()
```

<a id="sym-770997"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/instanceSchema.h, строка 41 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(HdInstanceSchemaTokens,HD_API,HD_INSTANCE_SCHEMA_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-770998"></a>

## HdInstanceSchema::HdInstanceSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/instanceSchema.h, строка 64 · function

```
HdInstanceSchema::HdInstanceSchema(HdContainerDataSourceHandle container)
```

AST · строки 64–65

```
65 Инициализирует — : HdSchema(container)
65 Пустое тело функции.
```

<a id="sym-770999"></a>

## HdInstanceSchema::GetFromParent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/instanceSchema.h, строка 73 · prototype

```
HD_API HdInstanceSchema HdInstanceSchema::GetFromParent(const HdContainerDataSourceHandle & fromParentContainer)
```

Реализация для этой записи пока не установлена.

<a id="sym-771000"></a>

## HdInstanceSchema::GetInstancer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/instanceSchema.h, строка 92 · prototype

```
HD_API HdPathDataSourceHandle HdInstanceSchema::GetInstancer() const
```

Реализация для этой записи пока не установлена.

