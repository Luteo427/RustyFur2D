# Записи 2034001–2035000

[По модулям](README.md) · [Предыдущий том](symbols-2034.md) · [Следующий том](symbols-2036.md)

<a id="sym-2034001"></a>

## absl::types_internal::ExpectConformanceOf::with_strict_profile

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_testing.h, строка 1237 · function

```
ABSL_MUST_USE_RESULT::testing::AssertionResult absl::types_internal::ExpectConformanceOf::with_strict_profile(ProfRange)
```

AST · строки 1237–1246

```
1239 Объявляет — ConformanceErrors test_result = (ExpectRegularityImpl< T, LogicalProfileOfT<ProfRange>, MinProfileOfT<ProfRange>, MaxProfileOfT<ProfRange>>)(absl::move(ordered_vals));
1244 Возвращает ExpectSuccess ? test_result.assertionResult() : test_result.expectFailedTests(expected_failed_tests)
```

<a id="sym-2034002"></a>

## absl::types_internal::ExpectConformanceOf::with_loose_profile

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_testing.h, строка 1253 · function

```
ABSL_MUST_USE_RESULT::testing::AssertionResult absl::types_internal::ExpectConformanceOf::with_loose_profile(Prof)
```

AST · строки 1253–1264

```
1255 Объявляет — ConformanceErrors test_result = (ExpectRegularityImpl< T, Prof, Prof, CombineProfiles<TriviallyCompleteProfile, NothrowComparableProfile>>)(absl:: move(ordered_vals));
1262 Возвращает ExpectSuccess ? test_result.assertionResult() : test_result.expectFailedTests(expected_failed_tests)
```

<a id="sym-2034003"></a>

## absl::types_internal::EquivalenceClassMaker::initializer

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_testing.h, строка 1280 · function

```
GeneratorType<Fun> absl::types_internal::EquivalenceClassMaker::initializer(GeneratorType<Fun> fun)
```

AST · строки 1280–1282

```
1281 Возвращает fun
```

<a id="sym-2034004"></a>

## absl::types_internal::NameOfImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_testing_helpers.h, строка 55 · function

```
absl::string_view absl::types_internal::NameOfImpl()
```

AST · строки 55–74

```
57 Ветка препроцессора — #if ABSL_TYPES_INTERNAL_HAS_CXA_DEMANGLE
58   Объявляет — int status = 0;
59   Объявляет — char* demangled_name = nullptr;
61   Записывает в demangled_name значение abi::__cxa_demangle(typeid(T).name(), nullptr, nullptr, &status)
64   Если (status == 0 && demangled_name != nullptr)
65     Возвращает demangled_name
66   Иначе
67     Возвращает typeid(T).name()
69   Ветка препроцессора — #else
70     Возвращает typeid(T).name()
```

<a id="sym-2034005"></a>

## absl::types_internal::NameOf

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_testing_helpers.h, строка 81 · function

```
std::string absl::types_internal::NameOf()
```

AST · строки 81–84

```
82 Объявляет — static const absl::string_view result = NameOfImpl<T>();
83 Возвращает std::string(result)
```

<a id="sym-2034006"></a>

## absl::types_internal::ForEachParameter

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_testing_helpers.h, строка 276 · function

```
void absl::types_internal::ForEachParameter(const Fun & fun,const Cases &...cases)
```

AST · строки 276–281

```
277 Объявляет — const std::initializer_list<bool> results = { (static_cast<void>(fun(cases)), true)...};
280 Операция — (void)results
```

<a id="sym-2034007"></a>

## absl::types_internal::ForEachParameterFun::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_testing_helpers.h, строка 287 · function

```
void absl::types_internal::ForEachParameterFun::operator ()(const T &...cases) const
```

AST · строки 287–289

```
288 Вызывает (ForEachParameter)(fun, cases...)
```

<a id="sym-2034008"></a>

## absl::types_internal::ForEachTupleElement

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_testing_helpers.h, строка 296 · function

```
void absl::types_internal::ForEachTupleElement(const Fun & fun,const Tup & tup)
```

Передаёт управление absl::apply с аргументами ForEachParameterFun<Fun>{fun}, tup. Сам вызов записан как отдельная инструкция.

AST · строки 296–298

```
297 Вызывает absl::apply(ForEachParameterFun<Fun>{fun}, tup)
```

<a id="sym-2034009"></a>

## absl::types_internal::ForEveryTwoImpl::WithBoundLhs::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_testing_helpers.h, строка 309 · function

```
void absl::types_internal::ForEveryTwoImpl::WithBoundLhs::operator ()(const Rhs & rhs) const
```

Передаёт управление fun с аргументами lhs, rhs. Сам вызов записан как отдельная инструкция.

AST · строки 309–311

```
310 Вызывает fun(lhs, rhs)
```

<a id="sym-2034010"></a>

## absl::types_internal::ForEveryTwoImpl::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_testing_helpers.h, строка 318 · function

```
void absl::types_internal::ForEveryTwoImpl::operator ()(const Lhs & lhs) const
```

AST · строки 318–320

```
319 Вызывает (ForEachTupleElement)(WithBoundLhs<Lhs>{fun, lhs}, args)
```

<a id="sym-2034011"></a>

## absl::types_internal::ForEveryTwo

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_testing_helpers.h, строка 327 · function

```
void absl::types_internal::ForEveryTwo(const Fun & fun,std::tuple<T...> args)
```

AST · строки 327–329

```
328 Вызывает (ForEachTupleElement)(ForEveryTwoImpl<Fun, T...>{fun, args}, args)
```

<a id="sym-2034012"></a>

## absl::types_internal::InsertEach

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_testing_helpers.h, строка 337 · function

```
void absl::types_internal::InsertEach(Container * cont)
```

AST · строки 337–338

```
337 Пустое тело функции.
```

<a id="sym-2034013"></a>

## absl::types_internal::InsertEach

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_testing_helpers.h, строка 341 · function

```
void absl::types_internal::InsertEach(Container * cont,H && head,T &&...tail)
```

AST · строки 341–344

```
342 Вызывает cont->insert(head)
343 Вызывает (InsertEach)(cont, tail...)
```

<a id="sym-2034014"></a>

## absl::types_internal::If::Invoke

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_testing_helpers.h, строка 358 · function

```
void absl::types_internal::If::Invoke(const Fun &,P &&...)
```

AST · строки 358–358

```
358 Пустое тело функции.
```

<a id="sym-2034015"></a>

## absl::types_internal::If::Invoke

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_testing_helpers.h, строка 364 · function

```
void absl::types_internal::If::Invoke(const Fun & fun,P &&...args)
```

AST · строки 364–367

```
366 Вызывает fun(absl::forward<P>(args)...)
```

<a id="sym-2034016"></a>

## absl::optional_internal::init_t::init_t

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/optional.h, строка 67 · prototype

```
absl::optional_internal::init_t::init_t()
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2034017"></a>

## absl::optional_internal::optional_data_dtor_base::destruct

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/optional.h, строка 92 · function

```
void absl::optional_internal::optional_data_dtor_base::destruct()
```

AST · строки 92–105

```
93 Если (engaged_)
95   Ветка препроцессора — #if ABSL_INTERNAL_HAVE_MIN_GNUC_VERSION(12, 0)
96     Операция — #pragma GCC diagnostic push
97     Операция — #pragma GCC diagnostic ignored "-Wmaybe-uninitialized"
99   Вызывает data_.~T()
100   Ветка препроцессора — #if ABSL_INTERNAL_HAVE_MIN_GNUC_VERSION(12, 0)
101     Операция — #pragma GCC diagnostic pop
103   Записывает в engaged_ значение false
```

<a id="sym-2034018"></a>

## absl::optional_internal::optional_data_dtor_base::optional_data_dtor_base

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/optional.h, строка 108 · function

```
absl::optional_internal::optional_data_dtor_base::optional_data_dtor_base()
```

AST · строки 108–108

```
108 Инициализирует — : engaged_(false), dummy_{{}}
108 Пустое тело функции.
```

<a id="sym-2034019"></a>

## absl::optional_internal::optional_data_dtor_base::optional_data_dtor_base

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/optional.h, строка 111 · function

```
absl::optional_internal::optional_data_dtor_base::optional_data_dtor_base(in_place_t,Args &&...args)
```

AST · строки 111–112

```
112 Инициализирует — : engaged_(true), data_(absl::forward<Args>(args)...)
112 Пустое тело функции.
```

<a id="sym-2034020"></a>

## absl::optional_internal::optional_data_dtor_base::~optional_data_dtor_base

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/optional.h, строка 114 · function

```
absl::optional_internal::optional_data_dtor_base::~optional_data_dtor_base()
```

Передаёт управление destruct без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 114–114

```
114 Вызывает destruct()
```

<a id="sym-2034021"></a>

## absl::optional_internal::optional_data_dtor_base::destruct

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/optional.h, строка 134 · function

```
void absl::optional_internal::optional_data_dtor_base::destruct()
```

Выполняет присваивание engaged_ из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 134–134

```
134 Записывает в engaged_ значение false
```

<a id="sym-2034022"></a>

## absl::optional_internal::optional_data_dtor_base::optional_data_dtor_base

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/optional.h, строка 137 · function

```
absl::optional_internal::optional_data_dtor_base::optional_data_dtor_base()
```

AST · строки 137–137

```
137 Инициализирует — : engaged_(false), dummy_{{}}
137 Пустое тело функции.
```

<a id="sym-2034023"></a>

## absl::optional_internal::optional_data_dtor_base::optional_data_dtor_base

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/optional.h, строка 140 · function

```
absl::optional_internal::optional_data_dtor_base::optional_data_dtor_base(in_place_t,Args &&...args)
```

AST · строки 140–141

```
141 Инициализирует — : engaged_(true), data_(absl::forward<Args>(args)...)
141 Пустое тело функции.
```

<a id="sym-2034024"></a>

## absl::optional_internal::optional_data_base::optional_data_base

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/optional.h, строка 151 · prototype

```
absl::optional_internal::optional_data_base::optional_data_base()
```

Явное объявление · строки 151–151

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2034025"></a>

## absl::optional_internal::optional_data_base::optional_data_base

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/optional.h, строка 154 · function

```
absl::optional_internal::optional_data_base::optional_data_base(in_place_t t,Args &&...args)
```

AST · строки 154–155

```
155 Инициализирует — : base(t, absl::forward<Args>(args)...)
155 Пустое тело функции.
```

<a id="sym-2034026"></a>

## absl::optional_internal::optional_data_base::construct

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/optional.h, строка 159 · function

```
void absl::optional_internal::optional_data_base::construct(Args &&...args)
```

AST · строки 159–163

```
161 Операция — ::new (static_cast<void*>(&this->dummy_)) T(std::forward<Args>(args)...)
162 Записывает в this->engaged_ значение true
```

<a id="sym-2034027"></a>

## absl::optional_internal::optional_data_base::assign

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/optional.h, строка 166 · function

```
void absl::optional_internal::optional_data_base::assign(U && u)
```

AST · строки 166–172

```
167 Если (this->engaged_)
168   Записывает в this->data_ значение std::forward<U>(u)
169 Иначе
170   Вызывает construct(std::forward<U>(u))
```

<a id="sym-2034028"></a>

## absl::optional_internal::optional_data::optional_data

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/optional.h, строка 213 · prototype

```
absl::optional_internal::optional_data::optional_data()
```

Явное объявление · строки 213–213

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2034029"></a>

## absl::optional_internal::optional_data::optional_data

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/optional.h, строка 215 · function

```
absl::optional_internal::optional_data::optional_data(const optional_data & rhs)
```

AST · строки 215–219

```
215 Инициализирует — : optional_data_base<T>()
216 Если (rhs.engaged_)
217   Вызывает this->construct(rhs.data_)
```

<a id="sym-2034030"></a>

## absl::optional_internal::optional_data::optional_data

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/optional.h, строка 221 · function

```
absl::optional_internal::optional_data::optional_data(optional_data && rhs)
```

AST · строки 221–228

```
224 Инициализирует — : optional_data_base<T>()
225 Если (rhs.engaged_)
226   Вызывает this->construct(std::move(rhs.data_))
```

<a id="sym-2034031"></a>

## absl::optional_internal::optional_data::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/optional.h, строка 230 · function

```
optional_data & absl::optional_internal::optional_data::operator =(const optional_data & rhs)
```

Границы Ctags · строки 230–237

```
231 Если (rhs.engaged_)
232   Вызывает this->assign(rhs.data_)
233 Иначе
234   Вызывает this->destruct()
236 Возвращает *this
```

<a id="sym-2034032"></a>

## absl::optional_internal::optional_data::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/optional.h, строка 239 · function

```
optional_data & absl::optional_internal::optional_data::operator =(optional_data && rhs)
```

Границы Ctags · строки 239–248

```
242 Если (rhs.engaged_)
243   Вызывает this->assign(std::move(rhs.data_))
244 Иначе
245   Вызывает this->destruct()
247 Возвращает *this
```

<a id="sym-2034033"></a>

## absl::optional_internal::optional_ctor_base::optional_ctor_base

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/optional.h, строка 262 · prototype

```
absl::optional_internal::optional_ctor_base::optional_ctor_base()
```

Явное объявление · строки 262–262

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2034034"></a>

## absl::optional_internal::optional_ctor_base::optional_ctor_base

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/optional.h, строка 263 · prototype

```
absl::optional_internal::optional_ctor_base::optional_ctor_base(const optional_ctor_base &)
```

Явное объявление · строки 263–263

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2034035"></a>

## absl::optional_internal::optional_ctor_base::optional_ctor_base

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/optional.h, строка 264 · prototype

```
absl::optional_internal::optional_ctor_base::optional_ctor_base(optional_ctor_base &&)
```

Явное объявление · строки 264–264

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2034036"></a>

## absl::optional_internal::optional_ctor_base::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/optional.h, строка 265 · prototype

```
optional_ctor_base & absl::optional_internal::optional_ctor_base::operator =(const optional_ctor_base &)
```

Явное объявление · строки 265–265

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2034037"></a>

## absl::optional_internal::optional_ctor_base::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/optional.h, строка 266 · prototype

```
optional_ctor_base & absl::optional_internal::optional_ctor_base::operator =(optional_ctor_base &&)
```

Явное объявление · строки 266–266

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2034038"></a>

## absl::optional_internal::optional_ctor_base::optional_ctor_base

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/optional.h, строка 272 · prototype

```
absl::optional_internal::optional_ctor_base::optional_ctor_base()
```

Явное объявление · строки 272–272

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2034039"></a>

## absl::optional_internal::optional_ctor_base::optional_ctor_base

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/optional.h, строка 273 · prototype

```
absl::optional_internal::optional_ctor_base::optional_ctor_base(const optional_ctor_base &)
```

Явное объявление · строки 273–273

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2034040"></a>

## absl::optional_internal::optional_ctor_base::optional_ctor_base

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/optional.h, строка 274 · prototype

```
absl::optional_internal::optional_ctor_base::optional_ctor_base(optional_ctor_base &&)
```

Явное объявление · строки 274–274

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2034041"></a>

## absl::optional_internal::optional_ctor_base::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/optional.h, строка 275 · prototype

```
optional_ctor_base & absl::optional_internal::optional_ctor_base::operator =(const optional_ctor_base &)
```

Явное объявление · строки 275–275

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2034042"></a>

## absl::optional_internal::optional_ctor_base::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/optional.h, строка 276 · prototype

```
optional_ctor_base & absl::optional_internal::optional_ctor_base::operator =(optional_ctor_base &&)
```

Явное объявление · строки 276–276

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2034043"></a>

## absl::optional_internal::optional_ctor_base::optional_ctor_base

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/optional.h, строка 282 · prototype

```
absl::optional_internal::optional_ctor_base::optional_ctor_base()
```

Явное объявление · строки 282–282

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2034044"></a>

## absl::optional_internal::optional_ctor_base::optional_ctor_base

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/optional.h, строка 283 · prototype

```
absl::optional_internal::optional_ctor_base::optional_ctor_base(const optional_ctor_base &)
```

Явное объявление · строки 283–283

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2034045"></a>

## absl::optional_internal::optional_ctor_base::optional_ctor_base

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/optional.h, строка 284 · prototype

```
absl::optional_internal::optional_ctor_base::optional_ctor_base(optional_ctor_base &&)
```

Явное объявление · строки 284–284

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2034046"></a>

## absl::optional_internal::optional_ctor_base::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/optional.h, строка 285 · prototype

```
optional_ctor_base & absl::optional_internal::optional_ctor_base::operator =(const optional_ctor_base &)
```

Явное объявление · строки 285–285

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2034047"></a>

## absl::optional_internal::optional_ctor_base::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/optional.h, строка 286 · prototype

```
optional_ctor_base & absl::optional_internal::optional_ctor_base::operator =(optional_ctor_base &&)
```

Явное объявление · строки 286–286

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2034048"></a>

## absl::optional_internal::optional_assign_base::optional_assign_base

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/optional.h, строка 296 · prototype

```
absl::optional_internal::optional_assign_base::optional_assign_base()
```

Явное объявление · строки 296–296

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2034049"></a>

## absl::optional_internal::optional_assign_base::optional_assign_base

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/optional.h, строка 297 · prototype

```
absl::optional_internal::optional_assign_base::optional_assign_base(const optional_assign_base &)
```

Явное объявление · строки 297–297

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2034050"></a>

## absl::optional_internal::optional_assign_base::optional_assign_base

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/optional.h, строка 298 · prototype

```
absl::optional_internal::optional_assign_base::optional_assign_base(optional_assign_base &&)
```

Явное объявление · строки 298–298

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2034051"></a>

## absl::optional_internal::optional_assign_base::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/optional.h, строка 299 · prototype

```
optional_assign_base & absl::optional_internal::optional_assign_base::operator =(const optional_assign_base &)
```

Явное объявление · строки 299–299

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2034052"></a>

## absl::optional_internal::optional_assign_base::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/optional.h, строка 300 · prototype

```
optional_assign_base & absl::optional_internal::optional_assign_base::operator =(optional_assign_base &&)
```

Явное объявление · строки 300–300

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2034053"></a>

## absl::optional_internal::optional_assign_base::optional_assign_base

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/optional.h, строка 306 · prototype

```
absl::optional_internal::optional_assign_base::optional_assign_base()
```

Явное объявление · строки 306–306

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2034054"></a>

## absl::optional_internal::optional_assign_base::optional_assign_base

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/optional.h, строка 307 · prototype

```
absl::optional_internal::optional_assign_base::optional_assign_base(const optional_assign_base &)
```

Явное объявление · строки 307–307

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2034055"></a>

## absl::optional_internal::optional_assign_base::optional_assign_base

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/optional.h, строка 308 · prototype

```
absl::optional_internal::optional_assign_base::optional_assign_base(optional_assign_base &&)
```

Явное объявление · строки 308–308

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2034056"></a>

## absl::optional_internal::optional_assign_base::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/optional.h, строка 309 · prototype

```
optional_assign_base & absl::optional_internal::optional_assign_base::operator =(const optional_assign_base &)
```

Явное объявление · строки 309–309

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2034057"></a>

## absl::optional_internal::optional_assign_base::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/optional.h, строка 310 · prototype

```
optional_assign_base & absl::optional_internal::optional_assign_base::operator =(optional_assign_base &&)
```

Явное объявление · строки 310–310

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2034058"></a>

## absl::optional_internal::optional_assign_base::optional_assign_base

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/optional.h, строка 316 · prototype

```
absl::optional_internal::optional_assign_base::optional_assign_base()
```

Явное объявление · строки 316–316

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2034059"></a>

## absl::optional_internal::optional_assign_base::optional_assign_base

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/optional.h, строка 317 · prototype

```
absl::optional_internal::optional_assign_base::optional_assign_base(const optional_assign_base &)
```

Явное объявление · строки 317–317

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2034060"></a>

## absl::optional_internal::optional_assign_base::optional_assign_base

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/optional.h, строка 318 · prototype

```
absl::optional_internal::optional_assign_base::optional_assign_base(optional_assign_base &&)
```

Явное объявление · строки 318–318

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2034061"></a>

## absl::optional_internal::optional_assign_base::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/optional.h, строка 319 · prototype

```
optional_assign_base & absl::optional_internal::optional_assign_base::operator =(const optional_assign_base &)
```

Явное объявление · строки 319–319

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2034062"></a>

## absl::optional_internal::optional_assign_base::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/optional.h, строка 320 · prototype

```
optional_assign_base & absl::optional_internal::optional_assign_base::operator =(optional_assign_base &&)
```

Явное объявление · строки 320–320

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2034063"></a>

## absl::optional_internal::convertible_to_bool

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/optional.h, строка 368 · prototype

```
bool absl::optional_internal::convertible_to_bool(bool)
```

Комментарий исходника

```
Helper function used by [optional.relops], [optional.comp_with_t],
for checking whether an expression is convertible to bool.
```

<a id="sym-2034064"></a>

## absl::optional_internal::optional_hash_base::optional_hash_base

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/optional.h, строка 376 · prototype

```
absl::optional_internal::optional_hash_base::optional_hash_base()
```

Явное объявление · строки 376–376

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2034065"></a>

## absl::optional_internal::optional_hash_base::optional_hash_base

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/optional.h, строка 377 · prototype

```
absl::optional_internal::optional_hash_base::optional_hash_base(const optional_hash_base &)
```

Явное объявление · строки 377–377

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2034066"></a>

## absl::optional_internal::optional_hash_base::optional_hash_base

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/optional.h, строка 378 · prototype

```
absl::optional_internal::optional_hash_base::optional_hash_base(optional_hash_base &&)
```

Явное объявление · строки 378–378

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2034067"></a>

## absl::optional_internal::optional_hash_base::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/optional.h, строка 379 · prototype

```
optional_hash_base & absl::optional_internal::optional_hash_base::operator =(const optional_hash_base &)
```

Явное объявление · строки 379–379

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2034068"></a>

## absl::optional_internal::optional_hash_base::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/optional.h, строка 380 · prototype

```
optional_hash_base & absl::optional_internal::optional_hash_base::operator =(optional_hash_base &&)
```

Явное объявление · строки 380–380

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2034069"></a>

## absl::optional_internal::optional_hash_base::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/optional.h, строка 388 · function

```
size_t absl::optional_internal::optional_hash_base::operator ()(const absl::optional<T> & opt) const
```

AST · строки 388–395

```
389 Вызывает absl::type_traits_internal::AssertHashEnabled<absl::remove_const_t<T>>()
390 Если (opt)
391   Возвращает std::hash<absl::remove_const_t<T> >()(*opt)
392 Иначе
393   Возвращает static_cast<size_t>(0x297814aaad196e6dULL)
```

<a id="sym-2034070"></a>

## absl::span_internal::Min

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/span.h, строка 36 · function

```
size_t absl::span_internal::Min(size_t a,size_t b)
```

AST · строки 36–36

```
36 Возвращает a < b ? a : b
```

<a id="sym-2034071"></a>

## absl::span_internal::GetDataImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/span.h, строка 40 · function

```
auto absl::span_internal::GetDataImpl(C & c,char)
```

Возвращает результат c.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает c.data()
```

<a id="sym-2034072"></a>

## absl::span_internal::GetDataImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/span.h, строка 46 · function

```
char * absl::span_internal::GetDataImpl(std::string & s,int)
```

AST · строки 46–49

```
48 Возвращает &s[0]
```

<a id="sym-2034073"></a>

## absl::span_internal::GetData

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/span.h, строка 52 · function

```
auto absl::span_internal::GetData(C & c)
```

Возвращает результат GetDataImpl с аргументами c, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает GetDataImpl(c, 0)
```

<a id="sym-2034074"></a>

## absl::span_internal::EqualImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/span.h, строка 92 · function

```
bool absl::span_internal::EqualImpl(SpanT<T> a,SpanT<T> b)
```

AST · строки 92–95

```
93 Операция — static_assert(std::is_const<T>::value, "");
94 Возвращает absl::equal(a.begin(), a.end(), b.begin(), b.end())
```

<a id="sym-2034075"></a>

## absl::span_internal::LessThanImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/span.h, строка 98 · function

```
bool absl::span_internal::LessThanImpl(SpanT<T> a,SpanT<T> b)
```

AST · строки 98–103

```
101 Операция — static_assert(std::is_const<T>::value, "");
102 Возвращает std::lexicographical_compare(a.begin(), a.end(), b.begin(), b.end())
```

<a id="sym-2034076"></a>

## absl::span_internal::IsConvertibleHelper::testval

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/span.h, строка 112 · prototype

```
std::true_type absl::span_internal::IsConvertibleHelper::testval(To)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034077"></a>

## absl::span_internal::IsConvertibleHelper::testval

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/span.h, строка 113 · prototype

```
std::false_type absl::span_internal::IsConvertibleHelper::testval(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034078"></a>

## absl::variant_internal::AccessSimpleArray

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 184 · function

```
T absl::variant_internal::AccessSimpleArray(const T & value)
```

AST · строки 184–186

```
185 Возвращает value
```

<a id="sym-2034079"></a>

## absl::variant_internal::AccessSimpleArray

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 189 · function

```
AccessedTypeT<T> absl::variant_internal::AccessSimpleArray(const SimpleArray<T,Size> & table,std::size_t head_index,SizeT...tail_indices)
```

Возвращает результат AccessSimpleArray с аргументами table.value[head_index], tail_indices.... Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–193

```
192 Возвращает AccessSimpleArray(table.value[head_index], tail_indices...)
```

<a id="sym-2034080"></a>

## absl::variant_internal::call_with_indices

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 212 · function

```
ReturnType absl::variant_internal::call_with_indices(FunctionObject && function)
```

AST · строки 212–218

```
213 Операция — static_assert( std::is_same<ReturnType, decltype(std::declval<FunctionObject>()( SizeT<Indices>()...))>::value, "Not all visitation overloads have the same return type.");
217 Возвращает absl::forward<FunctionObject>(function)(SizeT<Indices>()...)
```

<a id="sym-2034081"></a>

## absl::variant_internal::MakeVisitationMatrixImpl::Run

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 254 · function

```
ResultType absl::variant_internal::MakeVisitationMatrixImpl::Run()
```

AST · строки 254–258

```
255 Возвращает {{MakeVisitationMatrix< ReturnType, FunctionObject, EndIndices, AppendToIndexSequenceT<BoundIndices, CurrIndices>>::Run()...}}
```

<a id="sym-2034082"></a>

## absl::variant_internal::UnreachableSwitchCase::Run

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 273 · function

```
VisitIndicesResultT<Op,std::size_t> absl::variant_internal::UnreachableSwitchCase::Run(Op &&)
```

AST · строки 273–289

```
275 Ветка препроцессора — #if ABSL_HAVE_BUILTIN(__builtin_unreachable) || \
277   Вызывает __builtin_unreachable()
278   Ветка препроцессора — #elif defined(_MSC_VER)
279     Вызывает __assume(false)
280     Ветка препроцессора — #else
284       Вызывает assert(false)
287       Возвращает Run(absl::forward<Op>(op))
```

<a id="sym-2034083"></a>

## absl::variant_internal::ReachableSwitchCase::Run

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 294 · function

```
VisitIndicesResultT<Op,std::size_t> absl::variant_internal::ReachableSwitchCase::Run(Op && op)
```

AST · строки 294–296

```
295 Возвращает absl::base_internal::invoke(absl::forward<Op>(op), SizeT<I>())
```

<a id="sym-2034084"></a>

## absl::variant_internal::TypedThrowBadVariantAccess

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 328 · function

```
ReturnType absl::variant_internal::TypedThrowBadVariantAccess()
```

Передаёт управление absl::variant_internal::ThrowBadVariantAccess без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 328–330

```
329 Вызывает absl::variant_internal::ThrowBadVariantAccess()
```

<a id="sym-2034085"></a>

## absl::variant_internal::VisitIndicesSwitch::Run

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 357 · function

```
VisitIndicesResultT<Op,std::size_t> absl::variant_internal::VisitIndicesSwitch::Run(Op && op,std::size_t i)
```

AST · строки 357–429

```
358 Выбор ветви — switch (i)
359   Ветка 0
360     Возвращает PickCase<Op, 0, EndIndex>::Run(absl::forward<Op>(op))
361   Ветка 1
362     Возвращает PickCase<Op, 1, EndIndex>::Run(absl::forward<Op>(op))
363   Ветка 2
364     Возвращает PickCase<Op, 2, EndIndex>::Run(absl::forward<Op>(op))
365   Ветка 3
366     Возвращает PickCase<Op, 3, EndIndex>::Run(absl::forward<Op>(op))
367   Ветка 4
368     Возвращает PickCase<Op, 4, EndIndex>::Run(absl::forward<Op>(op))
369   Ветка 5
370     Возвращает PickCase<Op, 5, EndIndex>::Run(absl::forward<Op>(op))
371   Ветка 6
372     Возвращает PickCase<Op, 6, EndIndex>::Run(absl::forward<Op>(op))
373   Ветка 7
374     Возвращает PickCase<Op, 7, EndIndex>::Run(absl::forward<Op>(op))
375   Ветка 8
376     Возвращает PickCase<Op, 8, EndIndex>::Run(absl::forward<Op>(op))
377   Ветка 9
378     Возвращает PickCase<Op, 9, EndIndex>::Run(absl::forward<Op>(op))
379   Ветка 10
380     Возвращает PickCase<Op, 10, EndIndex>::Run(absl::forward<Op>(op))
381   Ветка 11
382     Возвращает PickCase<Op, 11, EndIndex>::Run(absl::forward<Op>(op))
383   Ветка 12
384     Возвращает PickCase<Op, 12, EndIndex>::Run(absl::forward<Op>(op))
385   Ветка 13
386     Возвращает PickCase<Op, 13, EndIndex>::Run(absl::forward<Op>(op))
387   Ветка 14
388     Возвращает PickCase<Op, 14, EndIndex>::Run(absl::forward<Op>(op))
389   Ветка 15
390     Возвращает PickCase<Op, 15, EndIndex>::Run(absl::forward<Op>(op))
391   Ветка 16
392     Возвращает PickCase<Op, 16, EndIndex>::Run(absl::forward<Op>(op))
393   Ветка 17
394     Возвращает PickCase<Op, 17, EndIndex>::Run(absl::forward<Op>(op))
395   Ветка 18
396     Возвращает PickCase<Op, 18, EndIndex>::Run(absl::forward<Op>(op))
397   Ветка 19
398     Возвращает PickCase<Op, 19, EndIndex>::Run(absl::forward<Op>(op))
399   Ветка 20
400     Возвращает PickCase<Op, 20, EndIndex>::Run(absl::forward<Op>(op))
401   Ветка 21
402     Возвращает PickCase<Op, 21, EndIndex>::Run(absl::forward<Op>(op))
403   Ветка 22
404     Возвращает PickCase<Op, 22, EndIndex>::Run(absl::forward<Op>(op))
405   Ветка 23
406     Возвращает PickCase<Op, 23, EndIndex>::Run(absl::forward<Op>(op))
407   Ветка 24
408     Возвращает PickCase<Op, 24, EndIndex>::Run(absl::forward<Op>(op))
409   Ветка 25
410     Возвращает PickCase<Op, 25, EndIndex>::Run(absl::forward<Op>(op))
411   Ветка 26
412     Возвращает PickCase<Op, 26, EndIndex>::Run(absl::forward<Op>(op))
413   Ветка 27
414     Возвращает PickCase<Op, 27, EndIndex>::Run(absl::forward<Op>(op))
415   Ветка 28
416     Возвращает PickCase<Op, 28, EndIndex>::Run(absl::forward<Op>(op))
417   Ветка 29
418     Возвращает PickCase<Op, 29, EndIndex>::Run(absl::forward<Op>(op))
419   Ветка 30
420     Возвращает PickCase<Op, 30, EndIndex>::Run(absl::forward<Op>(op))
421   Ветка 31
422     Возвращает PickCase<Op, 31, EndIndex>::Run(absl::forward<Op>(op))
423   Ветка 32
424     Возвращает PickCase<Op, 32, EndIndex>::Run(absl::forward<Op>(op))
425   Ветка default
426     Вызывает ABSL_ASSERT(i == variant_npos)
427     Возвращает absl::base_internal::invoke(absl::forward<Op>(op), NPos())
```

<a id="sym-2034086"></a>

## absl::variant_internal::VisitIndicesFallback::Run

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 435 · function

```
VisitIndicesResultT<Op,SizeT...> absl::variant_internal::VisitIndicesFallback::Run(Op && op,SizeT...indices)
```

AST · строки 435–441

```
436 Возвращает AccessSimpleArray( MakeVisitationMatrix<VisitIndicesResultT<Op, SizeT...>, Op, index_sequence<(EndIndices + 1)...>, index_sequence<>>::Run(), (indices + 1)...)(absl::forward<Op>(op))
```

<a id="sym-2034087"></a>

## absl::variant_internal::FlattenIndices::Run

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 453 · function

```
std::size_t absl::variant_internal::FlattenIndices::Run(std::size_t head,SizeType...tail)
```

AST · строки 453–455

```
454 Возвращает head + HeadSize * FlattenIndices<TailSize...>::Run(tail...)
```

<a id="sym-2034088"></a>

## absl::variant_internal::FlattenIndices::Run

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 460 · function

```
std::size_t absl::variant_internal::FlattenIndices::Run()
```

AST · строки 460–460

```
460 Возвращает 0
```

<a id="sym-2034089"></a>

## absl::variant_internal::VisitIndicesVariadicImpl::FlattenedOp::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 489 · function

```
VisitIndicesResultT<Op,decltype(EndIndices) ...> absl::variant_internal::VisitIndicesVariadicImpl::FlattenedOp::operator ()(SizeT<I>)
```

AST · строки 489–495

```
491 Возвращает base_internal::invoke( absl::forward<Op>(op), SizeT<UnflattenIndex<I, N, (EndIndices + 1)...>::value - std::size_t{1}>()...)
```

<a id="sym-2034090"></a>

## absl::variant_internal::VisitIndicesVariadicImpl::Run

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 501 · function

```
VisitIndicesResultT<Op,decltype(EndIndices) ...> absl::variant_internal::VisitIndicesVariadicImpl::Run(Op && op,SizeType...i)
```

AST · строки 501–507

```
503 Возвращает VisitIndicesSwitch<NumCasesOfSwitch<EndIndices...>::value>::Run( FlattenedOp<Op>{absl::forward<Op>(op)}, FlattenIndices<(EndIndices + std::size_t{1})...>::Run( (i + std::size_t{1})...))
```

<a id="sym-2034091"></a>

## absl::variant_internal::AccessUnion

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 548 · function

```
VariantAccessResult<I,Self> absl::variant_internal::AccessUnion(Self && self,SizeT<I>)
```

AST · строки 548–550

```
549 Возвращает reinterpret_cast<VariantAccessResult<I, Self>>(self)
```

<a id="sym-2034092"></a>

## absl::variant_internal::DeducedDestroy

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 557 · function

```
void absl::variant_internal::DeducedDestroy(T & self)
```

AST · строки 557–559

```
558 Вызывает self.~T()
```

<a id="sym-2034093"></a>

## absl::variant_internal::VariantCoreAccess::Derived

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 567 · function

```
VariantType::Variant & absl::variant_internal::VariantCoreAccess::Derived(VariantType & self)
```

Границы Ctags · строки 567–569

```
568 Возвращает static_cast<typename VariantType::Variant&>(self)
```

<a id="sym-2034094"></a>

## absl::variant_internal::VariantCoreAccess::Derived

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 572 · function

```
const typename VariantType::Variant & absl::variant_internal::VariantCoreAccess::Derived(const VariantType & self)
```

Границы Ctags · строки 572–575

```
574 Возвращает static_cast<const typename VariantType::Variant&>(self)
```

<a id="sym-2034095"></a>

## absl::variant_internal::VariantCoreAccess::Destroy

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 578 · function

```
void absl::variant_internal::VariantCoreAccess::Destroy(VariantType & self)
```

AST · строки 578–581

```
579 Вызывает Derived(self).destroy()
580 Записывает в self.index_ значение absl::variant_npos
```

<a id="sym-2034096"></a>

## absl::variant_internal::VariantCoreAccess::SetIndex

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 584 · function

```
void absl::variant_internal::VariantCoreAccess::SetIndex(Variant & self,std::size_t i)
```

Выполняет присваивание self.index_ из i. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 584–586

```
585 Записывает в self.index_ значение i
```

<a id="sym-2034097"></a>

## absl::variant_internal::VariantCoreAccess::InitFrom

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 589 · function

```
void absl::variant_internal::VariantCoreAccess::InitFrom(Variant & self,Variant && other)
```

AST · строки 589–595

```
590 Вызывает VisitIndices<absl::variant_size<Variant>::value>::Run( InitFromVisitor<Variant, Variant&&>{&self, std::forward<Variant>(other)}, other.index())
594 Записывает в self.index_ значение other.index()
```

<a id="sym-2034098"></a>

## absl::variant_internal::VariantCoreAccess::Access

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 599 · function

```
VariantAccessResult<I,Variant> absl::variant_internal::VariantCoreAccess::Access(Variant && self)
```

AST · строки 599–606

```
604 Возвращает static_cast<VariantAccessResult<I, Variant>>( variant_internal::AccessUnion(self.state_, SizeT<I>()))
```

<a id="sym-2034099"></a>

## absl::variant_internal::VariantCoreAccess::CheckedAccess

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 610 · function

```
VariantAccessResult<I,Variant> absl::variant_internal::VariantCoreAccess::CheckedAccess(Variant && self)
```

AST · строки 610–616

```
611 Если (ABSL_PREDICT_FALSE(self.index_ != I))
612   Вызывает TypedThrowBadVariantAccess<VariantAccessResult<I, Variant>>()
615 Возвращает Access<I>(absl::forward<Variant>(self))
```

<a id="sym-2034100"></a>

## absl::variant_internal::VariantCoreAccess::MoveAssignVisitor::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 623 · function

```
void absl::variant_internal::VariantCoreAccess::MoveAssignVisitor::operator ()(SizeT<NewIndex>) const
```

AST · строки 623–630

```
624 Если (left->index_ == NewIndex)
625   Записывает в Access<NewIndex>(*left) значение std::move(Access<NewIndex>(*right))
626 Иначе
627   Вызывает Derived(*left).template emplace<NewIndex>( std::move(Access<NewIndex>(*right)))
```

<a id="sym-2034101"></a>

## absl::variant_internal::VariantCoreAccess::MoveAssignVisitor::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 632 · function

```
void absl::variant_internal::VariantCoreAccess::MoveAssignVisitor::operator ()(SizeT<absl::variant_npos>) const
```

Передаёт управление Destroy с аргументами *left. Сам вызов записан как отдельная инструкция.

AST · строки 632–634

```
633 Вызывает Destroy(*left)
```

<a id="sym-2034102"></a>

## absl::variant_internal::VariantCoreAccess::MakeMoveAssignVisitor

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 641 · function

```
MoveAssignVisitor<VType> absl::variant_internal::VariantCoreAccess::MakeMoveAssignVisitor(VType * left,VType * other)
```

AST · строки 641–644

```
643 Возвращает {left, other}
```

<a id="sym-2034103"></a>

## absl::variant_internal::VariantCoreAccess::CopyAssignVisitor::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 651 · function

```
void absl::variant_internal::VariantCoreAccess::CopyAssignVisitor::operator ()(SizeT<NewIndex>) const
```

AST · строки 651–663

```
652 Операция — using New = typename absl::variant_alternative<NewIndex, DerivedType>::type;
655 Если (left->index_ == NewIndex)
656   Записывает в Access<NewIndex>(*left) значение Access<NewIndex>(*right)
657 Иначе
657   Если (std::is_nothrow_copy_constructible<New>::value || !std::is_nothrow_move_constructible<New>::value)
659     Вызывает Derived(*left).template emplace<NewIndex>(Access<NewIndex>(*right))
660   Иначе
661     Записывает в Derived(*left) значение DerivedType(Derived(*right))
```

<a id="sym-2034104"></a>

## absl::variant_internal::VariantCoreAccess::CopyAssignVisitor::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 665 · function

```
void absl::variant_internal::VariantCoreAccess::CopyAssignVisitor::operator ()(SizeT<absl::variant_npos>) const
```

Передаёт управление Destroy с аргументами *left. Сам вызов записан как отдельная инструкция.

AST · строки 665–667

```
666 Вызывает Destroy(*left)
```

<a id="sym-2034105"></a>

## absl::variant_internal::VariantCoreAccess::MakeCopyAssignVisitor

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 674 · function

```
CopyAssignVisitor<VType> absl::variant_internal::VariantCoreAccess::MakeCopyAssignVisitor(VType * left,const VType & other)
```

AST · строки 674–677

```
676 Возвращает {left, &other}
```

<a id="sym-2034106"></a>

## absl::variant_internal::VariantCoreAccess::ConversionAssignVisitor::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 685 · function

```
void absl::variant_internal::VariantCoreAccess::ConversionAssignVisitor::operator ()(SizeT<NewIndex::value>) const
```

AST · строки 685–688

```
687 Записывает в Access<NewIndex::value>(*left) значение absl::forward<QualifiedNew>(other)
```

<a id="sym-2034107"></a>

## absl::variant_internal::VariantCoreAccess::ConversionAssignVisitor::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 691 · function

```
void absl::variant_internal::VariantCoreAccess::ConversionAssignVisitor::operator ()(SizeT<OldIndex>) const
```

AST · строки 691–706

```
693 Операция — using New = typename absl::variant_alternative<NewIndex::value, Left>::type;
695 Если (std::is_nothrow_constructible<New, QualifiedNew>::value || !std::is_nothrow_move_constructible<New>::value)
697   Вызывает left->template emplace<NewIndex::value>( absl::forward<QualifiedNew>(other))
699 Иначе
703   Вызывает left->template emplace<NewIndex::value>( New(absl::forward<QualifiedNew>(other)))
```

<a id="sym-2034108"></a>

## absl::variant_internal::VariantCoreAccess::MakeConversionAssignVisitor

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 714 · function

```
ConversionAssignVisitor<Left,QualifiedNew> absl::variant_internal::VariantCoreAccess::MakeConversionAssignVisitor(Left * left,QualifiedNew && qual)
```

AST · строки 714–716

```
715 Возвращает {left, absl::forward<QualifiedNew>(qual)}
```

<a id="sym-2034109"></a>

## absl::variant_internal::VariantCoreAccess::Replace

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 721 · function

```
absl::variant_alternative<NewIndex,Self>::type & absl::variant_internal::VariantCoreAccess::Replace(Self * self,Args &&...args)
```

Границы Ctags · строки 721–729

```
723 Вызывает Destroy(*self)
724 Операция — using New = typename absl::variant_alternative<NewIndex, Self>::type;
725 Объявляет — New* const result = ::new (static_cast<void*>(&self->state_)) New(absl::forward<Args>(args)...);
727 Записывает в self->index_ значение NewIndex
728 Возвращает *result
```

<a id="sym-2034110"></a>

## absl::variant_internal::VariantCoreAccess::InitFromVisitor::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 734 · function

```
void absl::variant_internal::VariantCoreAccess::InitFromVisitor::operator ()(SizeT<NewIndex>) const
```

AST · строки 734–739

```
735 Операция — using Alternative = typename variant_alternative<NewIndex, LeftVariant>::type;
737 Операция — ::new (static_cast<void*>(&left->state_)) Alternative( Access<NewIndex>(std::forward<QualifiedRightVariant>(right)))
```

<a id="sym-2034111"></a>

## absl::variant_internal::VariantCoreAccess::InitFromVisitor::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 741 · function

```
void absl::variant_internal::VariantCoreAccess::InitFromVisitor::operator ()(SizeT<absl::variant_npos>) const
```

AST · строки 741–743

```
741 Пустое тело функции.
```

<a id="sym-2034112"></a>

## absl::variant_internal::ImaginaryFun::Run

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 853 · prototype

```
SizeT<I> absl::variant_internal::ImaginaryFun::Run(const H &,SizeT<I>)
```

Комментарий исходника

```
NOTE: const& and && are used instead of by-value due to lack of guaranteed
move elision of C++17. This may have other minor differences, but tests
pass.
```

<a id="sym-2034113"></a>

## absl::variant_internal::ImaginaryFun::Run

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 854 · prototype

```
SizeT<I> absl::variant_internal::ImaginaryFun::Run(H &&,SizeT<I>)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034114"></a>

## absl::variant_internal::PerformVisitation::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 908 · function

```
ReturnType absl::variant_internal::PerformVisitation::operator ()(SizeT<Is>...indices) const
```

AST с фрагментами · строки 908–911

```
909 Возвращает Run(typename ContainsVariantNPos<Is...>::type{}, absl::index_sequence_for<QualifiedVariants...>(), indices...)
```

<a id="sym-2034115"></a>

## absl::variant_internal::PerformVisitation::Run

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 914 · function

```
ReturnType absl::variant_internal::PerformVisitation::Run(std::false_type,index_sequence<TupIs...>,SizeT<Is>...) const
```

AST · строки 914–925

```
916 Операция — static_assert( std::is_same<ReturnType, absl::result_of_t<Op(VariantAccessResult< Is, QualifiedVariants>...)>>::value, "All visitation overloads must have the same return type.");
921 Возвращает absl::base_internal::invoke( absl::forward<Op>(op), VariantCoreAccess::Access<Is>( absl::forward<QualifiedVariants>(std::get<TupIs>(variant_tup)))...)
```

<a id="sym-2034116"></a>

## absl::variant_internal::PerformVisitation::Run

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 928 · function

```
ReturnType absl::variant_internal::PerformVisitation::Run(std::true_type,index_sequence<TupIs...>,SizeT<Is>...) const
```

Передаёт управление absl::variant_internal::ThrowBadVariantAccess без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 928–931

```
930 Вызывает absl::variant_internal::ThrowBadVariantAccess()
```

<a id="sym-2034117"></a>

## absl::variant_internal::Union::Union

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 953 · function

```
absl::variant_internal::Union::Union(NoopConstructorTag)
```

AST · строки 953–953

```
953 Пустое тело функции.
```

<a id="sym-2034118"></a>

## absl::variant_internal::Union::Union

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 967 · function

```
absl::variant_internal::Union::Union(NoopConstructorTag)
```

AST · строки 967–968

```
968 Инициализирует — : tail(NoopConstructorTag())
968 Пустое тело функции.
```

<a id="sym-2034119"></a>

## absl::variant_internal::Union::Union

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 971 · function

```
absl::variant_internal::Union::Union(EmplaceTag<0>,P &&...args)
```

AST · строки 971–972

```
972 Инициализирует — : head(absl::forward<P>(args)...)
972 Пустое тело функции.
```

<a id="sym-2034120"></a>

## absl::variant_internal::Union::Union

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 975 · function

```
absl::variant_internal::Union::Union(EmplaceTag<I>,P &&...args)
```

AST · строки 975–976

```
976 Инициализирует — : tail(EmplaceTag<I - 1>{}, absl::forward<P>(args)...)
976 Пустое тело функции.
```

<a id="sym-2034121"></a>

## absl::variant_internal::DestructibleUnionImpl::DestructibleUnionImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 992 · function

```
absl::variant_internal::DestructibleUnionImpl::DestructibleUnionImpl(NoopConstructorTag)
```

AST · строки 992–992

```
992 Пустое тело функции.
```

<a id="sym-2034122"></a>

## absl::variant_internal::DestructibleUnionImpl::DestructibleUnionImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 999 · function

```
absl::variant_internal::DestructibleUnionImpl::DestructibleUnionImpl(NoopConstructorTag)
```

AST · строки 999–1000

```
1000 Инициализирует — : tail(NoopConstructorTag())
1000 Пустое тело функции.
```

<a id="sym-2034123"></a>

## absl::variant_internal::DestructibleUnionImpl::DestructibleUnionImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1003 · function

```
absl::variant_internal::DestructibleUnionImpl::DestructibleUnionImpl(EmplaceTag<0>,P &&...args)
```

AST · строки 1003–1004

```
1004 Инициализирует — : head(absl::forward<P>(args)...)
1004 Пустое тело функции.
```

<a id="sym-2034124"></a>

## absl::variant_internal::DestructibleUnionImpl::DestructibleUnionImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1007 · function

```
absl::variant_internal::DestructibleUnionImpl::DestructibleUnionImpl(EmplaceTag<I>,P &&...args)
```

AST · строки 1007–1008

```
1008 Инициализирует — : tail(EmplaceTag<I - 1>{}, absl::forward<P>(args)...)
1008 Пустое тело функции.
```

<a id="sym-2034125"></a>

## absl::variant_internal::DestructibleUnionImpl::~DestructibleUnionImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1010 · function

```
absl::variant_internal::DestructibleUnionImpl::~DestructibleUnionImpl()
```

AST · строки 1010–1010

```
1010 Пустое тело функции.
```

<a id="sym-2034126"></a>

## absl::variant_internal::VariantStateBase::VariantStateBase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1033 · function

```
absl::variant_internal::VariantStateBase::VariantStateBase()
```

AST · строки 1033–1035

```
1035 Инициализирует — : state_(EmplaceTag<0>()), index_(0)
1035 Пустое тело функции.
```

<a id="sym-2034127"></a>

## absl::variant_internal::VariantStateBase::VariantStateBase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1038 · function

```
absl::variant_internal::VariantStateBase::VariantStateBase(EmplaceTag<I> tag,P &&...args)
```

AST · строки 1038–1039

```
1039 Инициализирует — : state_(tag, absl::forward<P>(args)...), index_(I)
1039 Пустое тело функции.
```

<a id="sym-2034128"></a>

## absl::variant_internal::VariantStateBase::VariantStateBase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1041 · function

```
absl::variant_internal::VariantStateBase::VariantStateBase(NoopConstructorTag)
```

AST · строки 1041–1042

```
1042 Инициализирует — : state_(NoopConstructorTag()), index_(variant_npos)
1042 Пустое тело функции.
```

<a id="sym-2034129"></a>

## absl::variant_internal::VariantStateBase::destroy

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1044 · function

```
void absl::variant_internal::VariantStateBase::destroy()
```

AST · строки 1044–1044

```
1044 Пустое тело функции.
```

<a id="sym-2034130"></a>

## absl::variant_internal::OverloadSet::Overload

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1065 · prototype

```
identity<T> absl::variant_internal::OverloadSet::Overload(const T &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034131"></a>

## absl::variant_internal::OverloadSet::Overload

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1072 · prototype

```
void absl::variant_internal::OverloadSet::Overload(...)
```

Комментарий исходника

```
For any case not handled above.
```

<a id="sym-2034132"></a>

## absl::variant_internal::TrivialMoveOnly::TrivialMoveOnly

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1167 · prototype

```
absl::variant_internal::TrivialMoveOnly::TrivialMoveOnly(TrivialMoveOnly &&)
```

Явное объявление · строки 1167–1167

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2034133"></a>

## absl::variant_internal::VariantStateBaseDestructorNontrivial::VariantStateBaseDestructorNontrivial

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1276 · prototype

```
absl::variant_internal::VariantStateBaseDestructorNontrivial::VariantStateBaseDestructorNontrivial()
```

Явное объявление · строки 1276–1276

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2034134"></a>

## absl::variant_internal::VariantStateBaseDestructorNontrivial::VariantStateBaseDestructorNontrivial

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1277 · prototype

```
absl::variant_internal::VariantStateBaseDestructorNontrivial::VariantStateBaseDestructorNontrivial(VariantStateBaseDestructorNontrivial &&)
```

Явное объявление · строки 1277–1277

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2034135"></a>

## absl::variant_internal::VariantStateBaseDestructorNontrivial::VariantStateBaseDestructorNontrivial

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1279 · prototype

```
absl::variant_internal::VariantStateBaseDestructorNontrivial::VariantStateBaseDestructorNontrivial(const VariantStateBaseDestructorNontrivial &)
```

Явное объявление · строки 1279–1279

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2034136"></a>

## absl::variant_internal::VariantStateBaseDestructorNontrivial::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1281 · prototype

```
VariantStateBaseDestructorNontrivial & absl::variant_internal::VariantStateBaseDestructorNontrivial::operator =(VariantStateBaseDestructorNontrivial &&)
```

Явное объявление · строки 1281–1281

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2034137"></a>

## absl::variant_internal::VariantStateBaseDestructorNontrivial::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1283 · prototype

```
VariantStateBaseDestructorNontrivial & absl::variant_internal::VariantStateBaseDestructorNontrivial::operator =(const VariantStateBaseDestructorNontrivial &)
```

Явное объявление · строки 1283–1283

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2034138"></a>

## absl::variant_internal::VariantStateBaseDestructorNontrivial::Destroyer::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1288 · function

```
void absl::variant_internal::VariantStateBaseDestructorNontrivial::Destroyer::operator ()(SizeT<I> i) const
```

AST · строки 1288–1292

```
1289 Операция — using Alternative = typename absl::variant_alternative<I, variant<T...>>::type;
1291 Вызывает variant_internal::AccessUnion(self->state_, i).~Alternative()
```

<a id="sym-2034139"></a>

## absl::variant_internal::VariantStateBaseDestructorNontrivial::Destroyer::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1294 · function

```
void absl::variant_internal::VariantStateBaseDestructorNontrivial::Destroyer::operator ()(SizeT<absl::variant_npos>) const
```

AST · строки 1294–1296

```
1294 Пустое тело функции.
```

<a id="sym-2034140"></a>

## absl::variant_internal::VariantStateBaseDestructorNontrivial::destroy

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1301 · function

```
void absl::variant_internal::VariantStateBaseDestructorNontrivial::destroy()
```

AST · строки 1301–1301

```
1301 Вызывает VisitIndices<sizeof...(T)>::Run(Destroyer{this}, index_)
```

<a id="sym-2034141"></a>

## absl::variant_internal::VariantStateBaseDestructorNontrivial::~VariantStateBaseDestructorNontrivial

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1303 · function

```
absl::variant_internal::VariantStateBaseDestructorNontrivial::~VariantStateBaseDestructorNontrivial()
```

Передаёт управление destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1303–1303

```
1303 Вызывает destroy()
```

<a id="sym-2034142"></a>

## absl::variant_internal::VariantMoveBaseNontrivial::Construct::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1320 · function

```
void absl::variant_internal::VariantMoveBaseNontrivial::Construct::operator ()(SizeT<I> i) const
```

AST · строки 1320–1325

```
1321 Операция — using Alternative = typename absl::variant_alternative<I, variant<T...>>::type;
1323 Операция — ::new (static_cast<void*>(&self->state_)) Alternative( variant_internal::AccessUnion(absl::move(other->state_), i))
```

<a id="sym-2034143"></a>

## absl::variant_internal::VariantMoveBaseNontrivial::Construct::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1327 · function

```
void absl::variant_internal::VariantMoveBaseNontrivial::Construct::operator ()(SizeT<absl::variant_npos>) const
```

AST · строки 1327–1327

```
1327 Пустое тело функции.
```

<a id="sym-2034144"></a>

## absl::variant_internal::VariantMoveBaseNontrivial::VariantMoveBaseNontrivial

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1333 · prototype

```
absl::variant_internal::VariantMoveBaseNontrivial::VariantMoveBaseNontrivial()
```

Явное объявление · строки 1333–1333

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2034145"></a>

## absl::variant_internal::VariantMoveBaseNontrivial::VariantMoveBaseNontrivial

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1334 · function

```
absl::variant_internal::VariantMoveBaseNontrivial::VariantMoveBaseNontrivial(VariantMoveBaseNontrivial && other)
```

AST · строки 1334–1339

```
1336 Инициализирует — : Base(NoopConstructorTag())
1337 Вызывает VisitIndices<sizeof...(T)>::Run(Construct{this, &other}, other.index_)
1338 Записывает в index_ значение other.index_
```

<a id="sym-2034146"></a>

## absl::variant_internal::VariantMoveBaseNontrivial::VariantMoveBaseNontrivial

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1341 · prototype

```
absl::variant_internal::VariantMoveBaseNontrivial::VariantMoveBaseNontrivial(VariantMoveBaseNontrivial const &)
```

Явное объявление · строки 1341–1341

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2034147"></a>

## absl::variant_internal::VariantMoveBaseNontrivial::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1343 · prototype

```
VariantMoveBaseNontrivial & absl::variant_internal::VariantMoveBaseNontrivial::operator =(VariantMoveBaseNontrivial &&)
```

Явное объявление · строки 1343–1343

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2034148"></a>

## absl::variant_internal::VariantMoveBaseNontrivial::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1344 · prototype

```
VariantMoveBaseNontrivial & absl::variant_internal::VariantMoveBaseNontrivial::operator =(VariantMoveBaseNontrivial const &)
```

Явное объявление · строки 1344–1344

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2034149"></a>

## absl::variant_internal::VariantCopyBaseNontrivial::VariantCopyBaseNontrivial

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1360 · prototype

```
absl::variant_internal::VariantCopyBaseNontrivial::VariantCopyBaseNontrivial()
```

Явное объявление · строки 1360–1360

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2034150"></a>

## absl::variant_internal::VariantCopyBaseNontrivial::VariantCopyBaseNontrivial

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1361 · prototype

```
absl::variant_internal::VariantCopyBaseNontrivial::VariantCopyBaseNontrivial(VariantCopyBaseNontrivial &&)
```

Явное объявление · строки 1361–1361

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2034151"></a>

## absl::variant_internal::VariantCopyBaseNontrivial::Construct::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1365 · function

```
void absl::variant_internal::VariantCopyBaseNontrivial::Construct::operator ()(SizeT<I> i) const
```

AST · строки 1365–1370

```
1366 Операция — using Alternative = typename absl::variant_alternative<I, variant<T...>>::type;
1368 Операция — ::new (static_cast<void*>(&self->state_)) Alternative(variant_internal::AccessUnion(other->state_, i))
```

<a id="sym-2034152"></a>

## absl::variant_internal::VariantCopyBaseNontrivial::Construct::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1372 · function

```
void absl::variant_internal::VariantCopyBaseNontrivial::Construct::operator ()(SizeT<absl::variant_npos>) const
```

AST · строки 1372–1372

```
1372 Пустое тело функции.
```

<a id="sym-2034153"></a>

## absl::variant_internal::VariantCopyBaseNontrivial::VariantCopyBaseNontrivial

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1378 · function

```
absl::variant_internal::VariantCopyBaseNontrivial::VariantCopyBaseNontrivial(VariantCopyBaseNontrivial const & other)
```

AST · строки 1378–1382

```
1379 Инициализирует — : Base(NoopConstructorTag())
1380 Вызывает VisitIndices<sizeof...(T)>::Run(Construct{this, &other}, other.index_)
1381 Записывает в index_ значение other.index_
```

<a id="sym-2034154"></a>

## absl::variant_internal::VariantCopyBaseNontrivial::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1384 · prototype

```
VariantCopyBaseNontrivial & absl::variant_internal::VariantCopyBaseNontrivial::operator =(VariantCopyBaseNontrivial &&)
```

Явное объявление · строки 1384–1384

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2034155"></a>

## absl::variant_internal::VariantCopyBaseNontrivial::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1385 · prototype

```
VariantCopyBaseNontrivial & absl::variant_internal::VariantCopyBaseNontrivial::operator =(VariantCopyBaseNontrivial const &)
```

Явное объявление · строки 1385–1385

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2034156"></a>

## absl::variant_internal::VariantMoveAssignBaseNontrivial::VariantMoveAssignBaseNontrivial

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1403 · prototype

```
absl::variant_internal::VariantMoveAssignBaseNontrivial::VariantMoveAssignBaseNontrivial()
```

Явное объявление · строки 1403–1403

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2034157"></a>

## absl::variant_internal::VariantMoveAssignBaseNontrivial::VariantMoveAssignBaseNontrivial

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1404 · prototype

```
absl::variant_internal::VariantMoveAssignBaseNontrivial::VariantMoveAssignBaseNontrivial(VariantMoveAssignBaseNontrivial &&)
```

Явное объявление · строки 1404–1404

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2034158"></a>

## absl::variant_internal::VariantMoveAssignBaseNontrivial::VariantMoveAssignBaseNontrivial

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1405 · prototype

```
absl::variant_internal::VariantMoveAssignBaseNontrivial::VariantMoveAssignBaseNontrivial(const VariantMoveAssignBaseNontrivial &)
```

Явное объявление · строки 1405–1405

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2034159"></a>

## absl::variant_internal::VariantMoveAssignBaseNontrivial::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1407 · prototype

```
VariantMoveAssignBaseNontrivial & absl::variant_internal::VariantMoveAssignBaseNontrivial::operator =(VariantMoveAssignBaseNontrivial const &)
```

Явное объявление · строки 1407–1407

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2034160"></a>

## absl::variant_internal::VariantMoveAssignBaseNontrivial::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1411 · function

```
VariantMoveAssignBaseNontrivial & absl::variant_internal::VariantMoveAssignBaseNontrivial::operator =(VariantMoveAssignBaseNontrivial && other)
```

AST · строки 1411–1417

```
1414 Вызывает VisitIndices<sizeof...(T)>::Run( VariantCoreAccess::MakeMoveAssignVisitor(this, &other), other.index_)
1416 Возвращает *this
```

<a id="sym-2034161"></a>

## absl::variant_internal::VariantCopyAssignBaseNontrivial::VariantCopyAssignBaseNontrivial

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1434 · prototype

```
absl::variant_internal::VariantCopyAssignBaseNontrivial::VariantCopyAssignBaseNontrivial()
```

Явное объявление · строки 1434–1434

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2034162"></a>

## absl::variant_internal::VariantCopyAssignBaseNontrivial::VariantCopyAssignBaseNontrivial

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1435 · prototype

```
absl::variant_internal::VariantCopyAssignBaseNontrivial::VariantCopyAssignBaseNontrivial(VariantCopyAssignBaseNontrivial &&)
```

Явное объявление · строки 1435–1435

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2034163"></a>

## absl::variant_internal::VariantCopyAssignBaseNontrivial::VariantCopyAssignBaseNontrivial

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1436 · prototype

```
absl::variant_internal::VariantCopyAssignBaseNontrivial::VariantCopyAssignBaseNontrivial(const VariantCopyAssignBaseNontrivial &)
```

Явное объявление · строки 1436–1436

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2034164"></a>

## absl::variant_internal::VariantCopyAssignBaseNontrivial::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1438 · prototype

```
VariantCopyAssignBaseNontrivial & absl::variant_internal::VariantCopyAssignBaseNontrivial::operator =(VariantCopyAssignBaseNontrivial &&)
```

Явное объявление · строки 1438–1438

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2034165"></a>

## absl::variant_internal::VariantCopyAssignBaseNontrivial::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1441 · function

```
VariantCopyAssignBaseNontrivial & absl::variant_internal::VariantCopyAssignBaseNontrivial::operator =(const VariantCopyAssignBaseNontrivial & other)
```

Границы Ctags · строки 1441–1446

```
1443 Вызывает VisitIndices<sizeof...(T)>::Run( VariantCoreAccess::MakeCopyAssignVisitor(this, other), other.index_)
1445 Возвращает *this
```

<a id="sym-2034166"></a>

## absl::variant_internal::EqualsOp::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1462 · function

```
bool absl::variant_internal::EqualsOp::operator ()(SizeT<absl::variant_npos>) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1462–1464

```
1463 Возвращает true
```

<a id="sym-2034167"></a>

## absl::variant_internal::EqualsOp::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1467 · function

```
bool absl::variant_internal::EqualsOp::operator ()(SizeT<I>) const
```

AST · строки 1467–1469

```
1468 Возвращает VariantCoreAccess::Access<I>(*v) == VariantCoreAccess::Access<I>(*w)
```

<a id="sym-2034168"></a>

## absl::variant_internal::NotEqualsOp::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1477 · function

```
bool absl::variant_internal::NotEqualsOp::operator ()(SizeT<absl::variant_npos>) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1477–1479

```
1478 Возвращает false
```

<a id="sym-2034169"></a>

## absl::variant_internal::NotEqualsOp::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1482 · function

```
bool absl::variant_internal::NotEqualsOp::operator ()(SizeT<I>) const
```

AST · строки 1482–1484

```
1483 Возвращает VariantCoreAccess::Access<I>(*v) != VariantCoreAccess::Access<I>(*w)
```

<a id="sym-2034170"></a>

## absl::variant_internal::LessThanOp::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1492 · function

```
bool absl::variant_internal::LessThanOp::operator ()(SizeT<absl::variant_npos>) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1492–1494

```
1493 Возвращает false
```

<a id="sym-2034171"></a>

## absl::variant_internal::LessThanOp::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1497 · function

```
bool absl::variant_internal::LessThanOp::operator ()(SizeT<I>) const
```

AST · строки 1497–1499

```
1498 Возвращает VariantCoreAccess::Access<I>(*v) < VariantCoreAccess::Access<I>(*w)
```

<a id="sym-2034172"></a>

## absl::variant_internal::GreaterThanOp::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1507 · function

```
bool absl::variant_internal::GreaterThanOp::operator ()(SizeT<absl::variant_npos>) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1507–1509

```
1508 Возвращает false
```

<a id="sym-2034173"></a>

## absl::variant_internal::GreaterThanOp::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1512 · function

```
bool absl::variant_internal::GreaterThanOp::operator ()(SizeT<I>) const
```

AST · строки 1512–1514

```
1513 Возвращает VariantCoreAccess::Access<I>(*v) > VariantCoreAccess::Access<I>(*w)
```

<a id="sym-2034174"></a>

## absl::variant_internal::LessThanOrEqualsOp::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1522 · function

```
bool absl::variant_internal::LessThanOrEqualsOp::operator ()(SizeT<absl::variant_npos>) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1522–1524

```
1523 Возвращает true
```

<a id="sym-2034175"></a>

## absl::variant_internal::LessThanOrEqualsOp::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1527 · function

```
bool absl::variant_internal::LessThanOrEqualsOp::operator ()(SizeT<I>) const
```

AST · строки 1527–1529

```
1528 Возвращает VariantCoreAccess::Access<I>(*v) <= VariantCoreAccess::Access<I>(*w)
```

<a id="sym-2034176"></a>

## absl::variant_internal::GreaterThanOrEqualsOp::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1537 · function

```
bool absl::variant_internal::GreaterThanOrEqualsOp::operator ()(SizeT<absl::variant_npos>) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1537–1539

```
1538 Возвращает true
```

<a id="sym-2034177"></a>

## absl::variant_internal::GreaterThanOrEqualsOp::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1542 · function

```
bool absl::variant_internal::GreaterThanOrEqualsOp::operator ()(SizeT<I>) const
```

AST · строки 1542–1544

```
1543 Возвращает VariantCoreAccess::Access<I>(*v) >= VariantCoreAccess::Access<I>(*w)
```

<a id="sym-2034178"></a>

## absl::variant_internal::SwapSameIndex::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1553 · function

```
void absl::variant_internal::SwapSameIndex::operator ()(SizeT<I>) const
```

AST · строки 1553–1556

```
1554 Вызывает type_traits_internal::Swap(VariantCoreAccess::Access<I>(*v), VariantCoreAccess::Access<I>(*w))
```

<a id="sym-2034179"></a>

## absl::variant_internal::SwapSameIndex::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1558 · function

```
void absl::variant_internal::SwapSameIndex::operator ()(SizeT<variant_npos>) const
```

AST · строки 1558–1558

```
1558 Пустое тело функции.
```

<a id="sym-2034180"></a>

## absl::variant_internal::Swap::generic_swap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1567 · function

```
void absl::variant_internal::Swap::generic_swap() const
```

AST · строки 1567–1573

```
1568 Объявляет — variant<Types...> tmp(std::move(*w));
1569 Вызывает VariantCoreAccess::Destroy(*w)
1570 Вызывает VariantCoreAccess::InitFrom(*w, std::move(*v))
1571 Вызывает VariantCoreAccess::Destroy(*v)
1572 Вызывает VariantCoreAccess::InitFrom(*v, std::move(tmp))
```

<a id="sym-2034181"></a>

## absl::variant_internal::Swap::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1575 · function

```
void absl::variant_internal::Swap::operator ()(SizeT<absl::variant_npos>) const
```

AST · строки 1575–1579

```
1576 Если (!v->valueless_by_exception())
1577   Вызывает generic_swap()
```

<a id="sym-2034182"></a>

## absl::variant_internal::Swap::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1582 · function

```
void absl::variant_internal::Swap::operator ()(SizeT<Wi>)
```

AST · строки 1582–1588

```
1583 Если (v->index() == Wi)
1584   Вызывает VisitIndices<sizeof...(Types)>::Run(SwapSameIndex<Types...>{v, w}, Wi)
1585 Иначе
1586   Вызывает generic_swap()
```

<a id="sym-2034183"></a>

## absl::variant_internal::VariantHashBase::VariantHashBase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1593 · prototype

```
absl::variant_internal::VariantHashBase::VariantHashBase()
```

Явное объявление · строки 1593–1593

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2034184"></a>

## absl::variant_internal::VariantHashBase::VariantHashBase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1594 · prototype

```
absl::variant_internal::VariantHashBase::VariantHashBase(const VariantHashBase &)
```

Явное объявление · строки 1594–1594

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2034185"></a>

## absl::variant_internal::VariantHashBase::VariantHashBase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1595 · prototype

```
absl::variant_internal::VariantHashBase::VariantHashBase(VariantHashBase &&)
```

Явное объявление · строки 1595–1595

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2034186"></a>

## absl::variant_internal::VariantHashBase::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1596 · prototype

```
VariantHashBase & absl::variant_internal::VariantHashBase::operator =(const VariantHashBase &)
```

Явное объявление · строки 1596–1596

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2034187"></a>

## absl::variant_internal::VariantHashBase::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1597 · prototype

```
VariantHashBase & absl::variant_internal::VariantHashBase::operator =(VariantHashBase &&)
```

Явное объявление · строки 1597–1597

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2034188"></a>

## absl::variant_internal::VariantHashVisitor::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1602 · function

```
size_t absl::variant_internal::VariantHashVisitor::operator ()(const T & t)
```

AST · строки 1602–1604

```
1603 Возвращает std::hash<T>{}(t)
```

<a id="sym-2034189"></a>

## absl::variant_internal::VariantHashBase::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/variant.h, строка 1614 · function

```
size_t absl::variant_internal::VariantHashBase::operator ()(const Variant & var) const
```

AST · строки 1614–1626

```
1615 Вызывает type_traits_internal::AssertHashEnabled<Ts...>()
1616 Если (var.valueless_by_exception())
1617   Возвращает 239799884
1619 Объявляет — size_t result = VisitIndices<variant_size<Variant>::value>::Run( PerformVisitation<VariantHashVisitor, const Variant&>{ std::forward_as_tuple(var), VariantHashVisitor{}}, var.index());
1625 Возвращает result ^ var.index()
```

<a id="sym-2034190"></a>

## absl::nullopt_t::nullopt_t

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 78 · function

```
absl::nullopt_t::nullopt_t(optional_internal::init_t)
```

AST · строки 78–78

```
78 Пустое тело функции.
```

<a id="sym-2034191"></a>

## absl::ABSL_INTERNAL_INLINE_CONSTEXPR

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 85 · prototype

```
absl::ABSL_INTERNAL_INLINE_CONSTEXPR(nullopt_t,nullopt,nullopt_t (optional_internal::init_t ()))
```

[Одноимённые определения макроса](macros.md#macro-11)

Комментарий исходника

```
nullopt

A tag constant of type `absl::nullopt_t` used to indicate an empty
`absl::optional` in certain functions, such as construction or assignment.
```

<a id="sym-2034192"></a>

## absl::optional::optional

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 133 · function

```
absl::optional::optional()
```

AST · строки 133–133

```
133 Пустое тело функции.
```

<a id="sym-2034193"></a>

## absl::optional::optional

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 136 · function

```
absl::optional::optional(nullopt_t)
```

AST · строки 136–136

```
136 Пустое тело функции.
```

<a id="sym-2034194"></a>

## absl::optional::optional

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 139 · prototype

```
absl::optional::optional(const optional &)
```

Явное объявление · строки 139–139

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2034195"></a>

## absl::optional::optional

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 142 · prototype

```
absl::optional::optional(optional &&)
```

Явное объявление · строки 142–142

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2034196"></a>

## absl::optional::optional

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 152 · function

```
absl::optional::optional(InPlaceT,Args &&...args)
```

AST · строки 152–153

```
153 Инициализирует — : data_base(in_place_t(), absl::forward<Args>(args)...)
153 Пустое тело функции.
```

<a id="sym-2034197"></a>

## absl::optional::optional

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 162 · function

```
absl::optional::optional(in_place_t,std::initializer_list<U> il,Args &&...args)
```

AST · строки 162–165

```
164 Инициализирует — : data_base(in_place_t(), il, absl::forward<Args>(args)...)
164 Пустое тело функции.
```

<a id="sym-2034198"></a>

## absl::optional::optional

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 178 · function

```
absl::optional::optional(U && v)
```

AST · строки 178–178

```
178 Инициализирует — : data_base(in_place_t(), absl::forward<U>(v))
178 Пустое тело функции.
```

<a id="sym-2034199"></a>

## absl::optional::optional

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 191 · function

```
absl::optional::optional(U && v)
```

AST · строки 191–192

```
192 Инициализирует — : data_base(in_place_t(), absl::forward<U>(v))
192 Пустое тело функции.
```

<a id="sym-2034200"></a>

## absl::optional::optional

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 205 · function

```
absl::optional::optional(const optional<U> & rhs)
```

AST · строки 205–209

```
206 Если (rhs)
207   Вызывает this->construct(*rhs)
```

<a id="sym-2034201"></a>

## absl::optional::optional

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 222 · function

```
absl::optional::optional(const optional<U> & rhs)
```

AST · строки 222–226

```
223 Если (rhs)
224   Вызывает this->construct(*rhs)
```

<a id="sym-2034202"></a>

## absl::optional::optional

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 239 · function

```
absl::optional::optional(optional<U> && rhs)
```

AST · строки 239–243

```
240 Если (rhs)
241   Вызывает this->construct(std::move(*rhs))
```

<a id="sym-2034203"></a>

## absl::optional::optional

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 256 · function

```
absl::optional::optional(optional<U> && rhs)
```

AST · строки 256–260

```
257 Если (rhs)
258   Вызывает this->construct(std::move(*rhs))
```

<a id="sym-2034204"></a>

## absl::optional::~optional

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 263 · prototype

```
absl::optional::~optional()
```

Явное объявление · строки 263–263

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2034205"></a>

## absl::optional::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 273 · function

```
optional & absl::optional::operator =(nullopt_t)
```

Границы Ctags · строки 273–276

```
274 Вызывает this->destruct()
275 Возвращает *this
```

<a id="sym-2034206"></a>

## absl::optional::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 279 · prototype

```
optional & absl::optional::operator =(const optional & src)
```

Явное объявление · строки 279–279

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2034207"></a>

## absl::optional::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 282 · prototype

```
optional & absl::optional::operator =(optional && src)
```

Явное объявление · строки 282–282

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2034208"></a>

## absl::optional::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 295 · function

```
optional & absl::optional::operator =(U && v)
```

Границы Ctags · строки 295–298

```
296 Вызывает this->assign(std::forward<U>(v))
297 Возвращает *this
```

<a id="sym-2034209"></a>

## absl::optional::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 310 · function

```
optional & absl::optional::operator =(const optional<U> & rhs)
```

Границы Ctags · строки 310–317

```
311 Если (rhs)
312   Вызывает this->assign(*rhs)
313 Иначе
314   Вызывает this->destruct()
316 Возвращает *this
```

<a id="sym-2034210"></a>

## absl::optional::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 328 · function

```
optional & absl::optional::operator =(optional<U> && rhs)
```

Границы Ctags · строки 328–335

```
329 Если (rhs)
330   Вызывает this->assign(std::move(*rhs))
331 Иначе
332   Вызывает this->destruct()
334 Возвращает *this
```

<a id="sym-2034211"></a>

## absl::optional::reset

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 342 · function

```
ABSL_ATTRIBUTE_REINITIALIZES void absl::optional::reset()
```

Передаёт управление this->destruct без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 342–342

```
342 Вызывает this->destruct()
```

<a id="sym-2034212"></a>

## absl::optional::emplace

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 360 · function

```
T & absl::optional::emplace(Args &&...args)
```

Границы Ctags · строки 360–364

```
361 Вызывает this->destruct()
362 Вызывает this->construct(std::forward<Args>(args)...)
363 Возвращает reference()
```

<a id="sym-2034213"></a>

## absl::optional::emplace

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 380 · function

```
T & absl::optional::emplace(std::initializer_list<U> il,Args &&...args)
```

Границы Ctags · строки 380–384

```
381 Вызывает this->destruct()
382 Вызывает this->construct(il, std::forward<Args>(args)...)
383 Возвращает reference()
```

<a id="sym-2034214"></a>

## absl::optional::swap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 389 · function

```
void absl::optional::swap(optional & rhs)
```

AST · строки 389–407

```
392 Если (*this)
393   Если (rhs)
394     Вызывает type_traits_internal::Swap(**this, *rhs)
395   Иначе
396     Вызывает rhs.construct(std::move(**this))
397     Вызывает this->destruct()
399 Иначе
400   Если (rhs)
401     Вызывает this->construct(std::move(*rhs))
402     Вызывает rhs.destruct()
403   Иначе
```

<a id="sym-2034215"></a>

## absl::optional::operator ->

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 417 · function

```
const T * absl::optional::operator ->() const
```

AST · строки 417–420

```
418 Вызывает ABSL_HARDENING_ASSERT(this->engaged_)
419 Возвращает std::addressof(this->data_)
```

<a id="sym-2034216"></a>

## absl::optional::operator ->

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 421 · function

```
T * absl::optional::operator ->()
```

AST · строки 421–424

```
422 Вызывает ABSL_HARDENING_ASSERT(this->engaged_)
423 Возвращает std::addressof(this->data_)
```

<a id="sym-2034217"></a>

## absl::optional::operator *

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 430 · function

```
const T & absl::optional::operator *() const
```

Границы Ctags · строки 430–432

```
431 Возвращает ABSL_HARDENING_ASSERT(this->engaged_), reference()
```

<a id="sym-2034218"></a>

## absl::optional::operator *

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 433 · function

```
T & absl::optional::operator *()
```

Границы Ctags · строки 433–436

```
434 Вызывает ABSL_HARDENING_ASSERT(this->engaged_)
435 Возвращает reference()
```

<a id="sym-2034219"></a>

## absl::optional::operator *

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 437 · function

```
const T && absl::optional::operator *() const
```

Границы Ctags · строки 437–439

```
438 Возвращает ABSL_HARDENING_ASSERT(this->engaged_), absl::move(reference())
```

<a id="sym-2034220"></a>

## absl::optional::operator *

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 440 · function

```
T && absl::optional::operator *()
```

Границы Ctags · строки 440–443

```
441 Вызывает ABSL_HARDENING_ASSERT(this->engaged_)
442 Возвращает std::move(reference())
```

<a id="sym-2034221"></a>

## absl::optional::operator bool

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 455 · function

```
absl::optional::operator bool() const
```

Границы Ctags · строки 455–455

```
455 Возвращает this->engaged_
```

<a id="sym-2034222"></a>

## absl::optional::has_value

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 461 · function

```
bool absl::optional::has_value() const
```

AST · строки 461–461

```
461 Возвращает this->engaged_
```

<a id="sym-2034223"></a>

## absl::optional::value

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 475 · function

```
const T & absl::optional::value() const
```

Границы Ctags · строки 475–479

```
476 Возвращает static_cast<bool>(*this) ? reference() : (optional_internal::throw_bad_optional_access(), reference())
```

<a id="sym-2034224"></a>

## absl::optional::value

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 480 · function

```
T & absl::optional::value()
```

Границы Ctags · строки 480–484

```
481 Возвращает static_cast<bool>(*this) ? reference() : (optional_internal::throw_bad_optional_access(), reference())
```

<a id="sym-2034225"></a>

## absl::optional::value

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 485 · function

```
T && absl::optional::value()
```

Границы Ctags · строки 485–490

```
486 Возвращает std::move( static_cast<bool>(*this) ? reference() : (optional_internal::throw_bad_optional_access(), reference()))
```

<a id="sym-2034226"></a>

## absl::optional::value

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 491 · function

```
const T && absl::optional::value() const
```

Границы Ctags · строки 491–496

```
492 Возвращает absl::move( static_cast<bool>(*this) ? reference() : (optional_internal::throw_bad_optional_access(), reference()))
```

<a id="sym-2034227"></a>

## absl::optional::value_or

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 506 · function

```
T absl::optional::value_or(U && v) const
```

AST · строки 506–514

```
507 Операция — static_assert(std::is_copy_constructible<value_type>::value, "optional<T>::value_or: T must be copy constructible");
509 Операция — static_assert(std::is_convertible<U&&, value_type>::value, "optional<T>::value_or: U must be convertible to T");
511 Возвращает static_cast<bool>(*this) ? **this : static_cast<T>(absl::forward<U>(v))
```

<a id="sym-2034228"></a>

## absl::optional::value_or

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 516 · function

```
T absl::optional::value_or(U && v)
```

AST · строки 516–523

```
517 Операция — static_assert(std::is_move_constructible<value_type>::value, "optional<T>::value_or: T must be move constructible");
519 Операция — static_assert(std::is_convertible<U&&, value_type>::value, "optional<T>::value_or: U must be convertible to T");
521 Возвращает static_cast<bool>(*this) ? std::move(**this) : static_cast<T>(std::forward<U>(v))
```

<a id="sym-2034229"></a>

## absl::optional::reference

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 527 · function

```
const T & absl::optional::reference() const
```

Границы Ctags · строки 527–527

```
527 Возвращает this->data_
```

<a id="sym-2034230"></a>

## absl::optional::reference

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 528 · function

```
T & absl::optional::reference()
```

Границы Ctags · строки 528–528

```
528 Возвращает this->data_
```

<a id="sym-2034231"></a>

## absl::swap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 552 · function

```
void absl::swap(optional<T> & a,optional<T> & b)
```

Передаёт управление a.swap с аргументами b. Сам вызов записан как отдельная инструкция.

AST · строки 552–554

```
553 Вызывает a.swap(b)
```

<a id="sym-2034232"></a>

## absl::make_optional

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 572 · function

```
optional<typename std::decay<T>::type> absl::make_optional(T && v)
```

AST · строки 572–574

```
573 Возвращает optional<typename std::decay<T>::type>(absl::forward<T>(v))
```

<a id="sym-2034233"></a>

## absl::make_optional

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 577 · function

```
optional<T> absl::make_optional(Args &&...args)
```

AST · строки 577–579

```
578 Возвращает optional<T>(in_place_t(), absl::forward<Args>(args)...)
```

<a id="sym-2034234"></a>

## absl::make_optional

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 582 · function

```
optional<T> absl::make_optional(std::initializer_list<U> il,Args &&...args)
```

AST · строки 582–586

```
584 Возвращает optional<T>(in_place_t(), il, absl::forward<Args>(args)...)
```

<a id="sym-2034235"></a>

## absl::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 603 · function

```
decltype(optional_internal::convertible_to_bool (* x==* y)) absl::operator ==(const optional<T> & x,const optional<U> & y)
```

AST · строки 603–609

```
605 Возвращает static_cast<bool>(x) != static_cast<bool>(y) ? false : static_cast<bool>(x) == false ? true : static_cast<bool>(*x == *y)
```

<a id="sym-2034236"></a>

## absl::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 614 · function

```
decltype(optional_internal::convertible_to_bool (* x!=* y)) absl::operator !=(const optional<T> & x,const optional<U> & y)
```

AST · строки 614–620

```
616 Возвращает static_cast<bool>(x) != static_cast<bool>(y) ? true : static_cast<bool>(x) == false ? false : static_cast<bool>(*x != *y)
```

<a id="sym-2034237"></a>

## absl::operator <

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 623 · function

```
decltype(optional_internal::convertible_to_bool (* x<* y)) absl::operator <(const optional<T> & x,const optional<U> & y)
```

AST · строки 623–626

```
625 Возвращает !y ? false : !x ? true : static_cast<bool>(*x < *y)
```

<a id="sym-2034238"></a>

## absl::operator >

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 629 · function

```
decltype(optional_internal::convertible_to_bool (* x> * y)) absl::operator >(const optional<T> & x,const optional<U> & y)
```

AST · строки 629–632

```
631 Возвращает !x ? false : !y ? true : static_cast<bool>(*x > *y)
```

<a id="sym-2034239"></a>

## absl::operator <=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 635 · function

```
decltype(optional_internal::convertible_to_bool (* x<=* y)) absl::operator <=(const optional<T> & x,const optional<U> & y)
```

AST · строки 635–638

```
637 Возвращает !x ? true : !y ? false : static_cast<bool>(*x <= *y)
```

<a id="sym-2034240"></a>

## absl::operator >=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 641 · function

```
decltype(optional_internal::convertible_to_bool (* x>=* y)) absl::operator >=(const optional<T> & x,const optional<U> & y)
```

AST · строки 641–644

```
643 Возвращает !y ? true : !x ? false : static_cast<bool>(*x >= *y)
```

<a id="sym-2034241"></a>

## absl::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 649 · function

```
bool absl::operator ==(const optional<T> & x,nullopt_t)
```

Возвращает результат применения оператора ! к x.

AST · строки 649–651

```
650 Возвращает !x
```

<a id="sym-2034242"></a>

## absl::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 653 · function

```
bool absl::operator ==(nullopt_t,const optional<T> & x)
```

Возвращает результат применения оператора ! к x.

AST · строки 653–655

```
654 Возвращает !x
```

<a id="sym-2034243"></a>

## absl::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 657 · function

```
bool absl::operator !=(const optional<T> & x,nullopt_t)
```

AST · строки 657–659

```
658 Возвращает static_cast<bool>(x)
```

<a id="sym-2034244"></a>

## absl::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 661 · function

```
bool absl::operator !=(nullopt_t,const optional<T> & x)
```

AST · строки 661–663

```
662 Возвращает static_cast<bool>(x)
```

<a id="sym-2034245"></a>

## absl::operator <

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 665 · function

```
bool absl::operator <(const optional<T> &,nullopt_t)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 665–667

```
666 Возвращает false
```

<a id="sym-2034246"></a>

## absl::operator <

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 669 · function

```
bool absl::operator <(nullopt_t,const optional<T> & x)
```

AST · строки 669–671

```
670 Возвращает static_cast<bool>(x)
```

<a id="sym-2034247"></a>

## absl::operator <=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 673 · function

```
bool absl::operator <=(const optional<T> & x,nullopt_t)
```

Возвращает результат применения оператора ! к x.

AST · строки 673–675

```
674 Возвращает !x
```

<a id="sym-2034248"></a>

## absl::operator <=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 677 · function

```
bool absl::operator <=(nullopt_t,const optional<T> &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 677–679

```
678 Возвращает true
```

<a id="sym-2034249"></a>

## absl::operator >

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 681 · function

```
bool absl::operator >(const optional<T> & x,nullopt_t)
```

AST · строки 681–683

```
682 Возвращает static_cast<bool>(x)
```

<a id="sym-2034250"></a>

## absl::operator >

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 685 · function

```
bool absl::operator >(nullopt_t,const optional<T> &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 685–687

```
686 Возвращает false
```

<a id="sym-2034251"></a>

## absl::operator >=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 689 · function

```
bool absl::operator >=(const optional<T> &,nullopt_t)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 689–691

```
690 Возвращает true
```

<a id="sym-2034252"></a>

## absl::operator >=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 693 · function

```
bool absl::operator >=(nullopt_t,const optional<T> & x)
```

Возвращает результат применения оператора ! к x.

AST · строки 693–695

```
694 Возвращает !x
```

<a id="sym-2034253"></a>

## absl::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 703 · function

```
decltype(optional_internal::convertible_to_bool (* x==v)) absl::operator ==(const optional<T> & x,const U & v)
```

AST · строки 703–706

```
705 Возвращает static_cast<bool>(x) ? static_cast<bool>(*x == v) : false
```

<a id="sym-2034254"></a>

## absl::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 708 · function

```
decltype(optional_internal::convertible_to_bool (v==* x)) absl::operator ==(const U & v,const optional<T> & x)
```

AST · строки 708–711

```
710 Возвращает static_cast<bool>(x) ? static_cast<bool>(v == *x) : false
```

<a id="sym-2034255"></a>

## absl::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 713 · function

```
decltype(optional_internal::convertible_to_bool (* x!=v)) absl::operator !=(const optional<T> & x,const U & v)
```

AST · строки 713–716

```
715 Возвращает static_cast<bool>(x) ? static_cast<bool>(*x != v) : true
```

<a id="sym-2034256"></a>

## absl::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 718 · function

```
decltype(optional_internal::convertible_to_bool (v!=* x)) absl::operator !=(const U & v,const optional<T> & x)
```

AST · строки 718–721

```
720 Возвращает static_cast<bool>(x) ? static_cast<bool>(v != *x) : true
```

<a id="sym-2034257"></a>

## absl::operator <

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 723 · function

```
decltype(optional_internal::convertible_to_bool (* x<v)) absl::operator <(const optional<T> & x,const U & v)
```

AST · строки 723–726

```
725 Возвращает static_cast<bool>(x) ? static_cast<bool>(*x < v) : true
```

<a id="sym-2034258"></a>

## absl::operator <

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 728 · function

```
decltype(optional_internal::convertible_to_bool (v<* x)) absl::operator <(const U & v,const optional<T> & x)
```

AST · строки 728–731

```
730 Возвращает static_cast<bool>(x) ? static_cast<bool>(v < *x) : false
```

<a id="sym-2034259"></a>

## absl::operator <=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 733 · function

```
decltype(optional_internal::convertible_to_bool (* x<=v)) absl::operator <=(const optional<T> & x,const U & v)
```

AST · строки 733–736

```
735 Возвращает static_cast<bool>(x) ? static_cast<bool>(*x <= v) : true
```

<a id="sym-2034260"></a>

## absl::operator <=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 738 · function

```
decltype(optional_internal::convertible_to_bool (v<=* x)) absl::operator <=(const U & v,const optional<T> & x)
```

AST · строки 738–741

```
740 Возвращает static_cast<bool>(x) ? static_cast<bool>(v <= *x) : false
```

<a id="sym-2034261"></a>

## absl::operator >

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 743 · function

```
decltype(optional_internal::convertible_to_bool (* x> v)) absl::operator >(const optional<T> & x,const U & v)
```

AST · строки 743–746

```
745 Возвращает static_cast<bool>(x) ? static_cast<bool>(*x > v) : false
```

<a id="sym-2034262"></a>

## absl::operator >

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 748 · function

```
decltype(optional_internal::convertible_to_bool (v> * x)) absl::operator >(const U & v,const optional<T> & x)
```

AST · строки 748–751

```
750 Возвращает static_cast<bool>(x) ? static_cast<bool>(v > *x) : true
```

<a id="sym-2034263"></a>

## absl::operator >=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 753 · function

```
decltype(optional_internal::convertible_to_bool (* x>=v)) absl::operator >=(const optional<T> & x,const U & v)
```

AST · строки 753–756

```
755 Возвращает static_cast<bool>(x) ? static_cast<bool>(*x >= v) : false
```

<a id="sym-2034264"></a>

## absl::operator >=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/optional.h, строка 758 · function

```
decltype(optional_internal::convertible_to_bool (v>=* x)) absl::operator >=(const U & v,const optional<T> & x)
```

AST · строки 758–761

```
760 Возвращает static_cast<bool>(x) ? static_cast<bool>(v >= *x) : true
```

<a id="sym-2034265"></a>

## absl::Span::Span

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 188 · function

```
absl::Span::Span()
```

AST · строки 188–188

```
188 Инициализирует — : Span(nullptr, 0)
188 Пустое тело функции.
```

<a id="sym-2034266"></a>

## absl::Span::Span

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 189 · function

```
absl::Span::Span(pointer array,size_type length)
```

AST · строки 189–190

```
190 Инициализирует — : ptr_(array), len_(length)
190 Пустое тело функции.
```

<a id="sym-2034267"></a>

## absl::Span::Span

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 194 · function

```
absl::Span::Span(T (& a)[N])
```

AST · строки 194–195

```
195 Инициализирует — : Span(a, N)
195 Пустое тело функции.
```

<a id="sym-2034268"></a>

## absl::Span::Span

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 202 · function

```
absl::Span::Span(V & v ABSL_ATTRIBUTE_LIFETIME_BOUND)
```

AST · строки 202–205

```
205 Инициализирует — : Span(span_internal::GetData(v), v.size())
205 Пустое тело функции.
```

<a id="sym-2034269"></a>

## absl::Span::Span

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 211 · function

```
absl::Span::Span(const V & v ABSL_ATTRIBUTE_LIFETIME_BOUND)
```

AST · строки 211–214

```
214 Инициализирует — : Span(span_internal::GetData(v), v.size())
214 Пустое тело функции.
```

<a id="sym-2034270"></a>

## absl::Span::Span

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 223 · function

```
absl::Span::Span(V & v)
```

AST · строки 223–224

```
224 Инициализирует — : Span(span_internal::GetData(v), v.size())
224 Пустое тело функции.
```

<a id="sym-2034271"></a>

## absl::Span::Span

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 228 · function

```
absl::Span::Span(const V & v)
```

AST · строки 228–229

```
229 Инициализирует — : Span(span_internal::GetData(v), v.size())
229 Пустое тело функции.
```

<a id="sym-2034272"></a>

## absl::Span::Span

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 268 · function

```
absl::Span::Span(std::initializer_list<value_type> v ABSL_ATTRIBUTE_LIFETIME_BOUND)
```

AST · строки 268–270

```
270 Инициализирует — : Span(v.begin(), v.size())
270 Пустое тело функции.
```

<a id="sym-2034273"></a>

## absl::Span::data

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 278 · function

```
pointer absl::Span::data() const
```

AST · строки 278–278

```
278 Возвращает ptr_
```

<a id="sym-2034274"></a>

## absl::Span::size

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 283 · function

```
size_type absl::Span::size() const
```

AST · строки 283–283

```
283 Возвращает len_
```

<a id="sym-2034275"></a>

## absl::Span::length

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 288 · function

```
size_type absl::Span::length() const
```

Возвращает результат size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 288–288

```
288 Возвращает size()
```

<a id="sym-2034276"></a>

## absl::Span::empty

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 293 · function

```
bool absl::Span::empty() const
```

AST · строки 293–293

```
293 Возвращает size() == 0
```

<a id="sym-2034277"></a>

## absl::Span::operator []

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 298 · function

```
reference absl::Span::operator [](size_type i) const
```

AST · строки 298–301

```
300 Возвращает ABSL_HARDENING_ASSERT(i < size()), *(data() + i)
```

<a id="sym-2034278"></a>

## absl::Span::at

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 306 · function

```
reference absl::Span::at(size_type i) const
```

AST · строки 306–312

```
307 Возвращает ABSL_PREDICT_TRUE(i < size()) // ? *(data() + i) : (base_internal::ThrowStdOutOfRange( "Span::at failed bounds check"), *(data() + i))
```

<a id="sym-2034279"></a>

## absl::Span::front

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 318 · function

```
reference absl::Span::front() const
```

AST · строки 318–320

```
319 Возвращает ABSL_HARDENING_ASSERT(size() > 0), *data()
```

<a id="sym-2034280"></a>

## absl::Span::back

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 326 · function

```
reference absl::Span::back() const
```

AST · строки 326–328

```
327 Возвращает ABSL_HARDENING_ASSERT(size() > 0), *(data() + size() - 1)
```

<a id="sym-2034281"></a>

## absl::Span::begin

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 334 · function

```
iterator absl::Span::begin() const
```

Возвращает результат data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 334–334

```
334 Возвращает data()
```

<a id="sym-2034282"></a>

## absl::Span::cbegin

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 340 · function

```
const_iterator absl::Span::cbegin() const
```

Возвращает результат begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 340–340

```
340 Возвращает begin()
```

<a id="sym-2034283"></a>

## absl::Span::end

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 347 · function

```
iterator absl::Span::end() const
```

AST · строки 347–347

```
347 Возвращает data() + size()
```

<a id="sym-2034284"></a>

## absl::Span::cend

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 354 · function

```
const_iterator absl::Span::cend() const
```

Возвращает результат end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 354–354

```
354 Возвращает end()
```

<a id="sym-2034285"></a>

## absl::Span::rbegin

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 360 · function

```
reverse_iterator absl::Span::rbegin() const
```

AST · строки 360–362

```
361 Возвращает reverse_iterator(end())
```

<a id="sym-2034286"></a>

## absl::Span::crbegin

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 368 · function

```
const_reverse_iterator absl::Span::crbegin() const
```

Возвращает результат rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 368–368

```
368 Возвращает rbegin()
```

<a id="sym-2034287"></a>

## absl::Span::rend

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 375 · function

```
reverse_iterator absl::Span::rend() const
```

AST · строки 375–377

```
376 Возвращает reverse_iterator(begin())
```

<a id="sym-2034288"></a>

## absl::Span::crend

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 384 · function

```
const_reverse_iterator absl::Span::crend() const
```

Возвращает результат rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 384–384

```
384 Возвращает rend()
```

<a id="sym-2034289"></a>

## absl::Span::remove_prefix

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 391 · function

```
void absl::Span::remove_prefix(size_type n)
```

AST · строки 391–395

```
392 Вызывает ABSL_HARDENING_ASSERT(size() >= n)
393 Обновляет ptr_ операцией += с n
394 Обновляет len_ операцией -= с n
```

<a id="sym-2034290"></a>

## absl::Span::remove_suffix

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 400 · function

```
void absl::Span::remove_suffix(size_type n)
```

AST · строки 400–403

```
401 Вызывает ABSL_HARDENING_ASSERT(size() >= n)
402 Обновляет len_ операцией -= с n
```

<a id="sym-2034291"></a>

## absl::Span::subspan

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 421 · function

```
Span absl::Span::subspan(size_type pos=0,size_type len=npos) const
```

AST · строки 421–425

```
422 Возвращает (pos <= size()) ? Span(data() + pos, span_internal::Min(size() - pos, len)) : (base_internal::ThrowStdOutOfRange("pos > size()"), Span())
```

<a id="sym-2034292"></a>

## absl::Span::first

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 438 · function

```
Span absl::Span::first(size_type len) const
```

AST · строки 438–442

```
439 Возвращает (len <= size()) ? Span(data(), len) : (base_internal::ThrowStdOutOfRange("len > size()"), Span())
```

<a id="sym-2034293"></a>

## absl::Span::last

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 455 · function

```
Span absl::Span::last(size_type len) const
```

AST · строки 455–459

```
456 Возвращает (len <= size()) ? Span(size() - len + data(), len) : (base_internal::ThrowStdOutOfRange("len > size()"), Span())
```

<a id="sym-2034294"></a>

## absl::AbslHashValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 463 · function

```
H absl::AbslHashValue(H h,Span v)
```

AST · строки 463–466

```
464 Возвращает H::combine(H::combine_contiguous(std::move(h), v.data(), v.size()), v.size())
```

<a id="sym-2034295"></a>

## absl::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 492 · function

```
bool absl::operator ==(Span<T> a,Span<T> b)
```

AST · строки 492–494

```
493 Возвращает span_internal::EqualImpl<Span, const T>(a, b)
```

<a id="sym-2034296"></a>

## absl::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 496 · function

```
bool absl::operator ==(Span<const T> a,Span<T> b)
```

AST · строки 496–498

```
497 Возвращает span_internal::EqualImpl<Span, const T>(a, b)
```

<a id="sym-2034297"></a>

## absl::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 500 · function

```
bool absl::operator ==(Span<T> a,Span<const T> b)
```

AST · строки 500–502

```
501 Возвращает span_internal::EqualImpl<Span, const T>(a, b)
```

<a id="sym-2034298"></a>

## absl::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 506 · function

```
bool absl::operator ==(const U & a,Span<T> b)
```

AST · строки 506–508

```
507 Возвращает span_internal::EqualImpl<Span, const T>(a, b)
```

<a id="sym-2034299"></a>

## absl::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 512 · function

```
bool absl::operator ==(Span<T> a,const U & b)
```

AST · строки 512–514

```
513 Возвращает span_internal::EqualImpl<Span, const T>(a, b)
```

<a id="sym-2034300"></a>

## absl::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 518 · function

```
bool absl::operator !=(Span<T> a,Span<T> b)
```

AST · строки 518–520

```
519 Возвращает !(a == b)
```

<a id="sym-2034301"></a>

## absl::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 522 · function

```
bool absl::operator !=(Span<const T> a,Span<T> b)
```

AST · строки 522–524

```
523 Возвращает !(a == b)
```

<a id="sym-2034302"></a>

## absl::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 526 · function

```
bool absl::operator !=(Span<T> a,Span<const T> b)
```

AST · строки 526–528

```
527 Возвращает !(a == b)
```

<a id="sym-2034303"></a>

## absl::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 532 · function

```
bool absl::operator !=(const U & a,Span<T> b)
```

AST · строки 532–534

```
533 Возвращает !(a == b)
```

<a id="sym-2034304"></a>

## absl::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 538 · function

```
bool absl::operator !=(Span<T> a,const U & b)
```

AST · строки 538–540

```
539 Возвращает !(a == b)
```

<a id="sym-2034305"></a>

## absl::operator <

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 544 · function

```
bool absl::operator <(Span<T> a,Span<T> b)
```

AST · строки 544–546

```
545 Возвращает span_internal::LessThanImpl<Span, const T>(a, b)
```

<a id="sym-2034306"></a>

## absl::operator <

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 548 · function

```
bool absl::operator <(Span<const T> a,Span<T> b)
```

AST · строки 548–550

```
549 Возвращает span_internal::LessThanImpl<Span, const T>(a, b)
```

<a id="sym-2034307"></a>

## absl::operator <

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 552 · function

```
bool absl::operator <(Span<T> a,Span<const T> b)
```

AST · строки 552–554

```
553 Возвращает span_internal::LessThanImpl<Span, const T>(a, b)
```

<a id="sym-2034308"></a>

## absl::operator <

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 558 · function

```
bool absl::operator <(const U & a,Span<T> b)
```

AST · строки 558–560

```
559 Возвращает span_internal::LessThanImpl<Span, const T>(a, b)
```

<a id="sym-2034309"></a>

## absl::operator <

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 564 · function

```
bool absl::operator <(Span<T> a,const U & b)
```

AST · строки 564–566

```
565 Возвращает span_internal::LessThanImpl<Span, const T>(a, b)
```

<a id="sym-2034310"></a>

## absl::operator >

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 570 · function

```
bool absl::operator >(Span<T> a,Span<T> b)
```

Результат определяет оператор < для левого операнда b и правого операнда a.

AST · строки 570–572

```
571 Возвращает b < a
```

<a id="sym-2034311"></a>

## absl::operator >

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 574 · function

```
bool absl::operator >(Span<const T> a,Span<T> b)
```

Результат определяет оператор < для левого операнда b и правого операнда a.

AST · строки 574–576

```
575 Возвращает b < a
```

<a id="sym-2034312"></a>

## absl::operator >

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 578 · function

```
bool absl::operator >(Span<T> a,Span<const T> b)
```

Результат определяет оператор < для левого операнда b и правого операнда a.

AST · строки 578–580

```
579 Возвращает b < a
```

<a id="sym-2034313"></a>

## absl::operator >

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 584 · function

```
bool absl::operator >(const U & a,Span<T> b)
```

Результат определяет оператор < для левого операнда b и правого операнда a.

AST · строки 584–586

```
585 Возвращает b < a
```

<a id="sym-2034314"></a>

## absl::operator >

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 590 · function

```
bool absl::operator >(Span<T> a,const U & b)
```

Результат определяет оператор < для левого операнда b и правого операнда a.

AST · строки 590–592

```
591 Возвращает b < a
```

<a id="sym-2034315"></a>

## absl::operator <=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 596 · function

```
bool absl::operator <=(Span<T> a,Span<T> b)
```

AST · строки 596–598

```
597 Возвращает !(b < a)
```

<a id="sym-2034316"></a>

## absl::operator <=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 600 · function

```
bool absl::operator <=(Span<const T> a,Span<T> b)
```

AST · строки 600–602

```
601 Возвращает !(b < a)
```

<a id="sym-2034317"></a>

## absl::operator <=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 604 · function

```
bool absl::operator <=(Span<T> a,Span<const T> b)
```

AST · строки 604–606

```
605 Возвращает !(b < a)
```

<a id="sym-2034318"></a>

## absl::operator <=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 610 · function

```
bool absl::operator <=(const U & a,Span<T> b)
```

AST · строки 610–612

```
611 Возвращает !(b < a)
```

<a id="sym-2034319"></a>

## absl::operator <=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 616 · function

```
bool absl::operator <=(Span<T> a,const U & b)
```

AST · строки 616–618

```
617 Возвращает !(b < a)
```

<a id="sym-2034320"></a>

## absl::operator >=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 622 · function

```
bool absl::operator >=(Span<T> a,Span<T> b)
```

AST · строки 622–624

```
623 Возвращает !(a < b)
```

<a id="sym-2034321"></a>

## absl::operator >=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 626 · function

```
bool absl::operator >=(Span<const T> a,Span<T> b)
```

AST · строки 626–628

```
627 Возвращает !(a < b)
```

<a id="sym-2034322"></a>

## absl::operator >=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 630 · function

```
bool absl::operator >=(Span<T> a,Span<const T> b)
```

AST · строки 630–632

```
631 Возвращает !(a < b)
```

<a id="sym-2034323"></a>

## absl::operator >=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 636 · function

```
bool absl::operator >=(const U & a,Span<T> b)
```

AST · строки 636–638

```
637 Возвращает !(a < b)
```

<a id="sym-2034324"></a>

## absl::operator >=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 642 · function

```
bool absl::operator >=(Span<T> a,const U & b)
```

AST · строки 642–644

```
643 Возвращает !(a < b)
```

<a id="sym-2034325"></a>

## absl::MakeSpan

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 683 · function

```
Span<T> absl::MakeSpan(T * ptr,size_t size)
```

AST · строки 683–685

```
684 Возвращает Span<T>(ptr, size)
```

<a id="sym-2034326"></a>

## absl::MakeSpan

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 688 · function

```
Span<T> absl::MakeSpan(T * begin,T * end)
```

AST · строки 688–691

```
689 Возвращает ABSL_HARDENING_ASSERT(begin <= end), Span<T>(begin, static_cast<size_t>(end - begin))
```

<a id="sym-2034327"></a>

## absl::MakeSpan

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 694 · function

```
auto absl::MakeSpan(C & c)
```

AST · строки 694–697

```
696 Возвращает MakeSpan(span_internal::GetData(c), c.size())
```

<a id="sym-2034328"></a>

## absl::MakeSpan

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 700 · function

```
Span<T> absl::MakeSpan(T (& array)[N])
```

AST · строки 700–702

```
701 Возвращает Span<T>(array, N)
```

<a id="sym-2034329"></a>

## absl::MakeConstSpan

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 729 · function

```
Span<const T> absl::MakeConstSpan(T * ptr,size_t size)
```

AST · строки 729–731

```
730 Возвращает Span<const T>(ptr, size)
```

<a id="sym-2034330"></a>

## absl::MakeConstSpan

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 734 · function

```
Span<const T> absl::MakeConstSpan(T * begin,T * end)
```

AST · строки 734–736

```
735 Возвращает ABSL_HARDENING_ASSERT(begin <= end), Span<const T>(begin, end - begin)
```

<a id="sym-2034331"></a>

## absl::MakeConstSpan

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 739 · function

```
auto absl::MakeConstSpan(const C & c)
```

Возвращает результат MakeSpan с аргументами c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 739–741

```
740 Возвращает MakeSpan(c)
```

<a id="sym-2034332"></a>

## absl::MakeConstSpan

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/span.h, строка 744 · function

```
Span<const T> absl::MakeConstSpan(const T (& array)[N])
```

AST · строки 744–746

```
745 Возвращает Span<const T>(array, N)
```

<a id="sym-2034333"></a>

## absl::swap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/variant.h, строка 141 · function

```
void absl::swap(variant<Ts...> & v,variant<Ts...> & w)
```

Передаёт управление v.swap с аргументами w. Сам вызов записан как отдельная инструкция.

AST · строки 141–143

```
142 Вызывает v.swap(w)
```

<a id="sym-2034334"></a>

## absl::holds_alternative

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/variant.h, строка 264 · function

```
bool absl::holds_alternative(const variant<Types...> & v)
```

AST · строки 264–271

```
265 Операция — static_assert( variant_internal::UnambiguousIndexOfImpl<variant<Types...>, T, 0>::value != sizeof...(Types), "The type T must occur exactly once in Types...");
269 Возвращает v.index() == variant_internal::UnambiguousIndexOf<variant<Types...>, T>::value
```

<a id="sym-2034335"></a>

## absl::get

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/variant.h, строка 300 · function

```
T & absl::get(variant<Types...> & v)
```

Границы Ctags · строки 300–303

```
301 Возвращает variant_internal::VariantCoreAccess::CheckedAccess< variant_internal::IndexOf<T, Types...>::value>(v)
```

<a id="sym-2034336"></a>

## absl::get

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/variant.h, строка 308 · function

```
T && absl::get(variant<Types...> && v)
```

Границы Ctags · строки 308–311

```
309 Возвращает variant_internal::VariantCoreAccess::CheckedAccess< variant_internal::IndexOf<T, Types...>::value>(absl::move(v))
```

<a id="sym-2034337"></a>

## absl::get

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/variant.h, строка 315 · function

```
const T & absl::get(const variant<Types...> & v)
```

Границы Ctags · строки 315–318

```
316 Возвращает variant_internal::VariantCoreAccess::CheckedAccess< variant_internal::IndexOf<T, Types...>::value>(v)
```

<a id="sym-2034338"></a>

## absl::get

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/variant.h, строка 323 · function

```
const T && absl::get(const variant<Types...> && v)
```

Границы Ctags · строки 323–326

```
324 Возвращает variant_internal::VariantCoreAccess::CheckedAccess< variant_internal::IndexOf<T, Types...>::value>(absl::move(v))
```

<a id="sym-2034339"></a>

## absl::get

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/variant.h, строка 330 · function

```
variant_alternative_t<I,variant<Types...>> & absl::get(variant<Types...> & v)
```

Границы Ctags · строки 330–333

```
332 Возвращает variant_internal::VariantCoreAccess::CheckedAccess<I>(v)
```

<a id="sym-2034340"></a>

## absl::get

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/variant.h, строка 338 · function

```
variant_alternative_t<I,variant<Types...>> && absl::get(variant<Types...> && v)
```

Границы Ctags · строки 338–341

```
340 Возвращает variant_internal::VariantCoreAccess::CheckedAccess<I>(absl::move(v))
```

<a id="sym-2034341"></a>

## absl::get

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/variant.h, строка 345 · function

```
const variant_alternative_t<I,variant<Types...>> & absl::get(const variant<Types...> & v)
```

Границы Ctags · строки 345–348

```
347 Возвращает variant_internal::VariantCoreAccess::CheckedAccess<I>(v)
```

<a id="sym-2034342"></a>

## absl::get

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/variant.h, строка 353 · function

```
const variant_alternative_t<I,variant<Types...>> && absl::get(const variant<Types...> && v)
```

Границы Ctags · строки 353–356

```
355 Возвращает variant_internal::VariantCoreAccess::CheckedAccess<I>(absl::move(v))
```

<a id="sym-2034343"></a>

## absl::get_if

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/variant.h, строка 372 · function

```
absl::add_pointer_t<variant_alternative_t<I,variant<Types...>>> absl::get_if(variant<Types...> * v)
```

AST · строки 372–377

```
373 Возвращает (v != nullptr && v->index() == I) ? std::addressof( variant_internal::VariantCoreAccess::Access<I>(*v)) : nullptr
```

<a id="sym-2034344"></a>

## absl::get_if

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/variant.h, строка 383 · function

```
absl::add_pointer_t<const variant_alternative_t<I,variant<Types...>>> absl::get_if(const variant<Types...> * v)
```

AST · строки 383–388

```
384 Возвращает (v != nullptr && v->index() == I) ? std::addressof( variant_internal::VariantCoreAccess::Access<I>(*v)) : nullptr
```

<a id="sym-2034345"></a>

## absl::get_if

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/variant.h, строка 393 · function

```
absl::add_pointer_t<T> absl::get_if(variant<Types...> * v)
```

AST · строки 393–395

```
394 Возвращает absl::get_if<variant_internal::IndexOf<T, Types...>::value>(v)
```

<a id="sym-2034346"></a>

## absl::get_if

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/variant.h, строка 400 · function

```
absl::add_pointer_t<const T> absl::get_if(const variant<Types...> * v)
```

AST · строки 400–403

```
402 Возвращает absl::get_if<variant_internal::IndexOf<T, Types...>::value>(v)
```

<a id="sym-2034347"></a>

## absl::visit

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/variant.h, строка 430 · function

```
variant_internal::VisitResult<Visitor,Variants...> absl::visit(Visitor && vis,Variants &&...vars)
```

AST · строки 430–438

```
432 Возвращает variant_internal:: VisitIndices<variant_size<absl::decay_t<Variants> >::value...>::Run( variant_internal::PerformVisitation<Visitor, Variants...>{ std::forward_as_tuple(absl::forward<Variants>(vars)...), absl::forward<Visitor>(vis)}, vars.index()...)
```

<a id="sym-2034348"></a>

## absl::operator <

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/variant.h, строка 448 · function

```
bool absl::operator <(monostate,monostate)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 448–448

```
448 Возвращает false
```

<a id="sym-2034349"></a>

## absl::operator >

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/variant.h, строка 449 · function

```
bool absl::operator >(monostate,monostate)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 449–449

```
449 Возвращает false
```

<a id="sym-2034350"></a>

## absl::operator <=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/variant.h, строка 450 · function

```
bool absl::operator <=(monostate,monostate)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 450–450

```
450 Возвращает true
```

<a id="sym-2034351"></a>

## absl::operator >=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/variant.h, строка 451 · function

```
bool absl::operator >=(monostate,monostate)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 451–451

```
451 Возвращает true
```

<a id="sym-2034352"></a>

## absl::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/variant.h, строка 452 · function

```
bool absl::operator ==(monostate,monostate)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 452–452

```
452 Возвращает true
```

<a id="sym-2034353"></a>

## absl::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/variant.h, строка 453 · function

```
bool absl::operator !=(monostate,monostate)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 453–453

```
453 Возвращает false
```

<a id="sym-2034354"></a>

## absl::variant::variant

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/variant.h, строка 485 · prototype

```
absl::variant::variant()
```

Комментарий исходника

```
Constructs a variant holding a default-initialized value of the first
alternative type.
```

<a id="sym-2034355"></a>

## absl::variant::variant

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/variant.h, строка 488 · prototype

```
absl::variant::variant(const variant & other)
```

Явное объявление · строки 488–488

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2034356"></a>

## absl::variant::variant

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/variant.h, строка 491 · prototype

```
absl::variant::variant(variant && other)
```

Комментарий исходника

```
Move constructor, standard semantics
```

<a id="sym-2034357"></a>

## absl::variant::variant

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/variant.h, строка 512 · function

```
absl::variant::variant(T && t)
```

AST · строки 512–513

```
513 Инициализирует — : Base(variant_internal::EmplaceTag<I>(), absl::forward<T>(t))
513 Пустое тело функции.
```

<a id="sym-2034358"></a>

## absl::variant::variant

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/variant.h, строка 524 · function

```
absl::variant::variant(in_place_type_t<T>,Args &&...args)
```

AST · строки 524–527

```
525 Инициализирует — : Base(variant_internal::EmplaceTag< variant_internal::UnambiguousIndexOf<variant, T>::value>(), absl::forward<Args>(args)...)
527 Пустое тело функции.
```

<a id="sym-2034359"></a>

## absl::variant::variant

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/variant.h, строка 538 · function

```
absl::variant::variant(in_place_type_t<T>,std::initializer_list<U> il,Args &&...args)
```

AST · строки 538–542

```
540 Инициализирует — : Base(variant_internal::EmplaceTag< variant_internal::UnambiguousIndexOf<variant, T>::value>(), il, absl::forward<Args>(args)...)
542 Пустое тело функции.
```

<a id="sym-2034360"></a>

## absl::variant::variant

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/variant.h, строка 550 · function

```
absl::variant::variant(in_place_index_t<I>,Args &&...args)
```

AST · строки 550–551

```
551 Инициализирует — : Base(variant_internal::EmplaceTag<I>(), absl::forward<Args>(args)...)
551 Пустое тело функции.
```

<a id="sym-2034361"></a>

## absl::variant::variant

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/variant.h, строка 560 · function

```
absl::variant::variant(in_place_index_t<I>,std::initializer_list<U> il,Args &&...args)
```

AST · строки 560–563

```
562 Инициализирует — : Base(variant_internal::EmplaceTag<I>(), il, absl::forward<Args>(args)...)
563 Пустое тело функции.
```

<a id="sym-2034362"></a>

## absl::variant::~variant

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/variant.h, строка 569 · prototype

```
absl::variant::~variant()
```

Явное объявление · строки 569–569

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2034363"></a>

## absl::variant::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/variant.h, строка 574 · prototype

```
variant & absl::variant::operator =(const variant & other)
```

Явное объявление · строки 574–574

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2034364"></a>

## absl::variant::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/variant.h, строка 577 · prototype

```
variant & absl::variant::operator =(variant && other)
```

Комментарий исходника

```
Move assignment operator
```

<a id="sym-2034365"></a>

## absl::variant::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/variant.h, строка 593 · function

```
variant & absl::variant::operator =(T && t)
```

Границы Ctags · строки 593–602

```
596 Вызывает variant_internal::VisitIndices<sizeof...(Tn) + 1>::Run( variant_internal::VariantCoreAccess::MakeConversionAssignVisitor( this, absl::forward<T>(t)), index())
601 Возвращает *this
```

<a id="sym-2034366"></a>

## absl::variant::emplace

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/variant.h, строка 623 · function

```
T & absl::variant::emplace(Args &&...args)
```

Границы Ctags · строки 623–627

```
624 Возвращает variant_internal::VariantCoreAccess::Replace< variant_internal::UnambiguousIndexOf<variant, T>::value>( this, absl::forward<Args>(args)...)
```

<a id="sym-2034367"></a>

## absl::variant::emplace

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/variant.h, строка 644 · function

```
T & absl::variant::emplace(std::initializer_list<U> il,Args &&...args)
```

Границы Ctags · строки 644–648

```
645 Возвращает variant_internal::VariantCoreAccess::Replace< variant_internal::UnambiguousIndexOf<variant, T>::value>( this, il, absl::forward<Args>(args)...)
```

<a id="sym-2034368"></a>

## absl::variant::emplace

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/variant.h, строка 664 · function

```
absl::variant_alternative_t<I,variant> & absl::variant::emplace(Args &&...args)
```

Границы Ctags · строки 664–667

```
665 Возвращает variant_internal::VariantCoreAccess::Replace<I>( this, absl::forward<Args>(args)...)
```

<a id="sym-2034369"></a>

## absl::variant::emplace

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/variant.h, строка 681 · function

```
absl::variant_alternative_t<I,variant> & absl::variant::emplace(std::initializer_list<U> il,Args &&...args)
```

Границы Ctags · строки 681–685

```
683 Возвращает variant_internal::VariantCoreAccess::Replace<I>( this, il, absl::forward<Args>(args)...)
```

<a id="sym-2034370"></a>

## absl::variant::valueless_by_exception

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/variant.h, строка 690 · function

```
bool absl::variant::valueless_by_exception() const
```

Результат определяет оператор == для левого операнда this->index_ и правого операнда absl::variant_npos.

AST · строки 690–692

```
691 Возвращает this->index_ == absl::variant_npos
```

<a id="sym-2034371"></a>

## absl::variant::index

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/variant.h, строка 698 · function

```
std::size_t absl::variant::index() const
```

AST · строки 698–698

```
698 Возвращает this->index_
```

<a id="sym-2034372"></a>

## absl::variant::swap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/variant.h, строка 704 · function

```
void absl::variant::swap(variant & rhs)
```

AST · строки 704–712

```
710 Возвращает variant_internal::VisitIndices<sizeof...(Tn) + 1>::Run( variant_internal::Swap<T0, Tn...>{this, &rhs}, rhs.index())
```

<a id="sym-2034373"></a>

## absl::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/variant.h, строка 747 · function

```
variant_internal::RequireAllHaveEqualT<Types...> absl::operator ==(const variant<Types...> & a,const variant<Types...> & b)
```

AST · строки 747–752

```
749 Возвращает (a.index() == b.index()) && variant_internal::VisitIndices<sizeof...(Types)>::Run( variant_internal::EqualsOp<Types...>{&a, &b}, a.index())
```

<a id="sym-2034374"></a>

## absl::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/variant.h, строка 756 · function

```
variant_internal::RequireAllHaveNotEqualT<Types...> absl::operator !=(const variant<Types...> & a,const variant<Types...> & b)
```

AST · строки 756–761

```
758 Возвращает (a.index() != b.index()) || variant_internal::VisitIndices<sizeof...(Types)>::Run( variant_internal::NotEqualsOp<Types...>{&a, &b}, a.index())
```

<a id="sym-2034375"></a>

## absl::operator <

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/variant.h, строка 765 · function

```
variant_internal::RequireAllHaveLessThanT<Types...> absl::operator <(const variant<Types...> & a,const variant<Types...> & b)
```

AST · строки 765–771

```
767 Возвращает (a.index() != b.index()) ? (a.index() + 1) < (b.index() + 1) : variant_internal::VisitIndices<sizeof...(Types)>::Run( variant_internal::LessThanOp<Types...>{&a, &b}, a.index())
```

<a id="sym-2034376"></a>

## absl::operator >

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/variant.h, строка 775 · function

```
variant_internal::RequireAllHaveGreaterThanT<Types...> absl::operator >(const variant<Types...> & a,const variant<Types...> & b)
```

AST · строки 775–782

```
777 Возвращает (a.index() != b.index()) ? (a.index() + 1) > (b.index() + 1) : variant_internal::VisitIndices<sizeof...(Types)>::Run( variant_internal::GreaterThanOp<Types...>{&a, &b}, a.index())
```

<a id="sym-2034377"></a>

## absl::operator <=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/variant.h, строка 786 · function

```
variant_internal::RequireAllHaveLessThanOrEqualT<Types...> absl::operator <=(const variant<Types...> & a,const variant<Types...> & b)
```

AST · строки 786–793

```
788 Возвращает (a.index() != b.index()) ? (a.index() + 1) < (b.index() + 1) : variant_internal::VisitIndices<sizeof...(Types)>::Run( variant_internal::LessThanOrEqualsOp<Types...>{&a, &b}, a.index())
```

<a id="sym-2034378"></a>

## absl::operator >=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/variant.h, строка 798 · function

```
variant_internal::RequireAllHaveGreaterThanOrEqualT<Types...> absl::operator >=(const variant<Types...> & a,const variant<Types...> & b)
```

AST · строки 798–804

```
799 Возвращает (a.index() != b.index()) ? (a.index() + 1) > (b.index() + 1) : variant_internal::VisitIndices<sizeof...(Types)>::Run( variant_internal::GreaterThanOrEqualsOp<Types...>{&a, &b}, a.index())
```

<a id="sym-2034379"></a>

## std::hash::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/variant.h, строка 814 · function

```
std::size_t std::hash::operator ()(absl::monostate) const
```

AST · строки 814–814

```
814 Возвращает 0
```

<a id="sym-2034380"></a>

## absl::variant_internal::ConversionVisitor::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/variant.h, строка 835 · function

```
To absl::variant_internal::ConversionVisitor::operator ()(T && v) const
```

AST · строки 835–837

```
836 Возвращает To(std::forward<T>(v))
```

<a id="sym-2034381"></a>

## absl::ConvertVariantTo

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/variant.h, строка 858 · function

```
To absl::ConvertVariantTo(Variant && variant)
```

AST · строки 858–861

```
859 Возвращает absl::visit(variant_internal::ConversionVisitor<To>{}, std::forward<Variant>(variant))
```

<a id="sym-2034382"></a>

## absl::integer_sequence::size

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/utility/utility.h, строка 78 · function

```
size_t absl::integer_sequence::size()
```

AST · строки 78–78

```
78 Возвращает sizeof...(Ints)
```

<a id="sym-2034383"></a>

## absl::utility_internal::InPlaceTypeTag::InPlaceTypeTag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/utility/utility.h, строка 120 · prototype

```
absl::utility_internal::InPlaceTypeTag::InPlaceTypeTag()
```

Явное объявление · строки 120–120

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2034384"></a>

## absl::utility_internal::InPlaceTypeTag::InPlaceTypeTag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/utility/utility.h, строка 121 · prototype

```
absl::utility_internal::InPlaceTypeTag::InPlaceTypeTag(const InPlaceTypeTag &)
```

Явное объявление · строки 121–121

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2034385"></a>

## absl::utility_internal::InPlaceTypeTag::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/utility/utility.h, строка 122 · prototype

```
InPlaceTypeTag & absl::utility_internal::InPlaceTypeTag::operator =(const InPlaceTypeTag &)
```

Явное объявление · строки 122–122

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2034386"></a>

## absl::utility_internal::InPlaceIndexTag::InPlaceIndexTag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/utility/utility.h, строка 127 · prototype

```
absl::utility_internal::InPlaceIndexTag::InPlaceIndexTag()
```

Явное объявление · строки 127–127

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2034387"></a>

## absl::utility_internal::InPlaceIndexTag::InPlaceIndexTag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/utility/utility.h, строка 128 · prototype

```
absl::utility_internal::InPlaceIndexTag::InPlaceIndexTag(const InPlaceIndexTag &)
```

Явное объявление · строки 128–128

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2034388"></a>

## absl::utility_internal::InPlaceIndexTag::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/utility/utility.h, строка 129 · prototype

```
InPlaceIndexTag & absl::utility_internal::InPlaceIndexTag::operator =(const InPlaceIndexTag &)
```

Явное объявление · строки 129–129

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2034389"></a>

## absl::in_place_type

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/utility/utility.h, строка 194 · function

```
void absl::in_place_type(utility_internal::InPlaceTypeTag<T>)
```

AST · строки 194–194

```
194 Пустое тело функции.
```

<a id="sym-2034390"></a>

## absl::in_place_index

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/utility/utility.h, строка 211 · function

```
void absl::in_place_index(utility_internal::InPlaceIndexTag<I>)
```

AST · строки 211–211

```
211 Пустое тело функции.
```

<a id="sym-2034391"></a>

## absl::move

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/utility/utility.h, строка 221 · function

```
absl::remove_reference_t<T> && absl::move(T && t)
```

Границы Ctags · строки 221–223

```
222 Возвращает static_cast<absl::remove_reference_t<T>&&>(t)
```

<a id="sym-2034392"></a>

## absl::forward

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/utility/utility.h, строка 230 · function

```
T && absl::forward(absl::remove_reference_t<T> & t)
```

Границы Ctags · строки 230–233

```
232 Возвращает static_cast<T&&>(t)
```

<a id="sym-2034393"></a>

## absl::utility_internal::apply_helper

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/utility/utility.h, строка 238 · function

```
decltype(absl::base_internal::invoke (absl::forward<Functor> (functor),std::get<Indexes> (absl::forward<Tuple> (t))...)) absl::utility_internal::apply_helper(Functor && functor,Tuple && t,index_sequence<Indexes...>)
```

AST · строки 238–245

```
242 Возвращает absl::base_internal::invoke( absl::forward<Functor>(functor), std::get<Indexes>(absl::forward<Tuple>(t))...)
```

<a id="sym-2034394"></a>

## absl::apply

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/utility/utility.h, строка 289 · function

```
decltype(utility_internal::apply_helper (absl::forward<Functor> (functor),absl::forward<Tuple> (t),absl::make_index_sequence<std::tuple_size<typename std::remove_reference<Tuple>::type>::value>{})) absl::apply(Functor && functor,Tuple && t)
```

AST · строки 289–298

```
294 Возвращает utility_internal::apply_helper( absl::forward<Functor>(functor), absl::forward<Tuple>(t), absl::make_index_sequence<std::tuple_size< typename std::remove_reference<Tuple>::type>::value>{})
```

<a id="sym-2034395"></a>

## absl::exchange

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/utility/utility.h, строка 314 · function

```
T absl::exchange(T & obj,U && new_value)
```

AST · строки 314–318

```
315 Объявляет — T old_value = absl::move(obj);
316 Записывает в obj значение absl::forward<U>(new_value)
317 Возвращает old_value
```

<a id="sym-2034396"></a>

## absl::utility_internal::make_from_tuple_impl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/utility/utility.h, строка 322 · function

```
T absl::utility_internal::make_from_tuple_impl(Tuple && tup,absl::index_sequence<I...>)
```

AST · строки 322–324

```
323 Возвращает T(std::get<I>(std::forward<Tuple>(tup))...)
```

<a id="sym-2034397"></a>

## absl::make_from_tuple

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/utility/utility.h, строка 340 · function

```
T absl::make_from_tuple(Tuple && tup)
```

AST · строки 340–345

```
341 Возвращает utility_internal::make_from_tuple_impl<T>( std::forward<Tuple>(tup), absl::make_index_sequence< std::tuple_size<absl::decay_t<Tuple>>::value>{})
```

<a id="sym-2034398"></a>

## libyuv::HashDjb2

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/compare.h, строка 23 · prototype

```
LIBYUV_API uint32_t libyuv::HashDjb2(const uint8_t * src,uint64_t count,uint32_t seed)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034399"></a>

## libyuv::ComputeHammingDistance

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/compare.h, строка 27 · prototype

```
LIBYUV_API uint64_t libyuv::ComputeHammingDistance(const uint8_t * src_a,const uint8_t * src_b,int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034400"></a>

## libyuv::ARGBDetect

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/compare.h, строка 34 · prototype

```
LIBYUV_API uint32_t libyuv::ARGBDetect(const uint8_t * argb,int stride_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034401"></a>

## libyuv::ComputeSumSquareError

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/compare.h, строка 41 · prototype

```
LIBYUV_API uint64_t libyuv::ComputeSumSquareError(const uint8_t * src_a,const uint8_t * src_b,int count)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034402"></a>

## libyuv::ComputeSumSquareErrorPlane

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/compare.h, строка 46 · prototype

```
LIBYUV_API uint64_t libyuv::ComputeSumSquareErrorPlane(const uint8_t * src_a,int stride_a,const uint8_t * src_b,int stride_b,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034403"></a>

## libyuv::SumSquareErrorToPsnr

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/compare.h, строка 56 · prototype

```
LIBYUV_API double libyuv::SumSquareErrorToPsnr(uint64_t sse,uint64_t count)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034404"></a>

## libyuv::CalcFramePsnr

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/compare.h, строка 59 · prototype

```
LIBYUV_API double libyuv::CalcFramePsnr(const uint8_t * src_a,int stride_a,const uint8_t * src_b,int stride_b,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034405"></a>

## libyuv::I420Psnr

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/compare.h, строка 67 · prototype

```
LIBYUV_API double libyuv::I420Psnr(const uint8_t * src_y_a,int stride_y_a,const uint8_t * src_u_a,int stride_u_a,const uint8_t * src_v_a,int stride_v_a,const uint8_t * src_y_b,int stride_y_b,const uint8_t * src_u_b,int stride_u_b,const uint8_t * src_v_b,int stride_v_b,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034406"></a>

## libyuv::CalcFrameSsim

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/compare.h, строка 83 · prototype

```
LIBYUV_API double libyuv::CalcFrameSsim(const uint8_t * src_a,int stride_a,const uint8_t * src_b,int stride_b,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034407"></a>

## libyuv::I420Ssim

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/compare.h, строка 91 · prototype

```
LIBYUV_API double libyuv::I420Ssim(const uint8_t * src_y_a,int stride_y_a,const uint8_t * src_u_a,int stride_u_a,const uint8_t * src_v_a,int stride_v_a,const uint8_t * src_y_b,int stride_y_b,const uint8_t * src_u_b,int stride_u_b,const uint8_t * src_v_b,int stride_v_b,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034408"></a>

## libyuv::I444ToI420

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert.h, строка 30 · prototype

```
LIBYUV_API int libyuv::I444ToI420(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_u,int dst_stride_u,uint8_t * dst_v,int dst_stride_v,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034409"></a>

## libyuv::I444ToNV12

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert.h, строка 47 · prototype

```
LIBYUV_API int libyuv::I444ToNV12(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_uv,int dst_stride_uv,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034410"></a>

## libyuv::I444ToNV21

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert.h, строка 62 · prototype

```
LIBYUV_API int libyuv::I444ToNV21(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_vu,int dst_stride_vu,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034411"></a>

## libyuv::I422ToI420

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert.h, строка 77 · prototype

```
LIBYUV_API int libyuv::I422ToI420(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_u,int dst_stride_u,uint8_t * dst_v,int dst_stride_v,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034412"></a>

## libyuv::I422ToNV21

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert.h, строка 94 · prototype

```
LIBYUV_API int libyuv::I422ToNV21(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_vu,int dst_stride_vu,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034413"></a>

## libyuv::I420Copy

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert.h, строка 110 · prototype

```
LIBYUV_API int libyuv::I420Copy(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_u,int dst_stride_u,uint8_t * dst_v,int dst_stride_v,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034414"></a>

## libyuv::I010Copy

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert.h, строка 129 · prototype

```
LIBYUV_API int libyuv::I010Copy(const uint16_t * src_y,int src_stride_y,const uint16_t * src_u,int src_stride_u,const uint16_t * src_v,int src_stride_v,uint16_t * dst_y,int dst_stride_y,uint16_t * dst_u,int dst_stride_u,uint16_t * dst_v,int dst_stride_v,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034415"></a>

## libyuv::I010ToI420

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert.h, строка 147 · prototype

```
LIBYUV_API int libyuv::I010ToI420(const uint16_t * src_y,int src_stride_y,const uint16_t * src_u,int src_stride_u,const uint16_t * src_v,int src_stride_v,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_u,int dst_stride_u,uint8_t * dst_v,int dst_stride_v,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034416"></a>

## libyuv::I400ToI420

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert.h, строка 164 · prototype

```
LIBYUV_API int libyuv::I400ToI420(const uint8_t * src_y,int src_stride_y,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_u,int dst_stride_u,uint8_t * dst_v,int dst_stride_v,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034417"></a>

## libyuv::I400ToNV21

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert.h, строка 177 · prototype

```
LIBYUV_API int libyuv::I400ToNV21(const uint8_t * src_y,int src_stride_y,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_vu,int dst_stride_vu,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034418"></a>

## libyuv::NV12ToI420

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert.h, строка 190 · prototype

```
LIBYUV_API int libyuv::NV12ToI420(const uint8_t * src_y,int src_stride_y,const uint8_t * src_uv,int src_stride_uv,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_u,int dst_stride_u,uint8_t * dst_v,int dst_stride_v,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034419"></a>

## libyuv::NV21ToI420

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert.h, строка 205 · prototype

```
LIBYUV_API int libyuv::NV21ToI420(const uint8_t * src_y,int src_stride_y,const uint8_t * src_vu,int src_stride_vu,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_u,int dst_stride_u,uint8_t * dst_v,int dst_stride_v,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034420"></a>

## libyuv::YUY2ToI420

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert.h, строка 220 · prototype

```
LIBYUV_API int libyuv::YUY2ToI420(const uint8_t * src_yuy2,int src_stride_yuy2,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_u,int dst_stride_u,uint8_t * dst_v,int dst_stride_v,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034421"></a>

## libyuv::UYVYToI420

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert.h, строка 233 · prototype

```
LIBYUV_API int libyuv::UYVYToI420(const uint8_t * src_uyvy,int src_stride_uyvy,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_u,int dst_stride_u,uint8_t * dst_v,int dst_stride_v,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034422"></a>

## libyuv::AYUVToNV12

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert.h, строка 246 · prototype

```
LIBYUV_API int libyuv::AYUVToNV12(const uint8_t * src_ayuv,int src_stride_ayuv,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_uv,int dst_stride_uv,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034423"></a>

## libyuv::AYUVToNV21

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert.h, строка 257 · prototype

```
LIBYUV_API int libyuv::AYUVToNV21(const uint8_t * src_ayuv,int src_stride_ayuv,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_vu,int dst_stride_vu,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034424"></a>

## libyuv::Android420ToI420

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert.h, строка 268 · prototype

```
LIBYUV_API int libyuv::Android420ToI420(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,int src_pixel_stride_uv,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_u,int dst_stride_u,uint8_t * dst_v,int dst_stride_v,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034425"></a>

## libyuv::ARGBToI420

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert.h, строка 286 · prototype

```
LIBYUV_API int libyuv::ARGBToI420(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_u,int dst_stride_u,uint8_t * dst_v,int dst_stride_v,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034426"></a>

## libyuv::BGRAToI420

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert.h, строка 299 · prototype

```
LIBYUV_API int libyuv::BGRAToI420(const uint8_t * src_bgra,int src_stride_bgra,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_u,int dst_stride_u,uint8_t * dst_v,int dst_stride_v,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034427"></a>

## libyuv::ABGRToI420

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert.h, строка 312 · prototype

```
LIBYUV_API int libyuv::ABGRToI420(const uint8_t * src_abgr,int src_stride_abgr,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_u,int dst_stride_u,uint8_t * dst_v,int dst_stride_v,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034428"></a>

## libyuv::RGBAToI420

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert.h, строка 325 · prototype

```
LIBYUV_API int libyuv::RGBAToI420(const uint8_t * src_rgba,int src_stride_rgba,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_u,int dst_stride_u,uint8_t * dst_v,int dst_stride_v,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034429"></a>

## libyuv::RGB24ToI420

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert.h, строка 338 · prototype

```
LIBYUV_API int libyuv::RGB24ToI420(const uint8_t * src_rgb24,int src_stride_rgb24,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_u,int dst_stride_u,uint8_t * dst_v,int dst_stride_v,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034430"></a>

## libyuv::RGB24ToJ420

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert.h, строка 351 · prototype

```
LIBYUV_API int libyuv::RGB24ToJ420(const uint8_t * src_rgb24,int src_stride_rgb24,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_u,int dst_stride_u,uint8_t * dst_v,int dst_stride_v,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034431"></a>

## libyuv::RAWToI420

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert.h, строка 364 · prototype

```
LIBYUV_API int libyuv::RAWToI420(const uint8_t * src_raw,int src_stride_raw,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_u,int dst_stride_u,uint8_t * dst_v,int dst_stride_v,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034432"></a>

## libyuv::RGB565ToI420

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert.h, строка 377 · prototype

```
LIBYUV_API int libyuv::RGB565ToI420(const uint8_t * src_rgb565,int src_stride_rgb565,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_u,int dst_stride_u,uint8_t * dst_v,int dst_stride_v,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034433"></a>

## libyuv::ARGB1555ToI420

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert.h, строка 390 · prototype

```
LIBYUV_API int libyuv::ARGB1555ToI420(const uint8_t * src_argb1555,int src_stride_argb1555,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_u,int dst_stride_u,uint8_t * dst_v,int dst_stride_v,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034434"></a>

## libyuv::ARGB4444ToI420

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert.h, строка 403 · prototype

```
LIBYUV_API int libyuv::ARGB4444ToI420(const uint8_t * src_argb4444,int src_stride_argb4444,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_u,int dst_stride_u,uint8_t * dst_v,int dst_stride_v,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034435"></a>

## libyuv::RGB24ToJ400

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert.h, строка 416 · prototype

```
LIBYUV_API int libyuv::RGB24ToJ400(const uint8_t * src_rgb24,int src_stride_rgb24,uint8_t * dst_yj,int dst_stride_yj,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034436"></a>

## libyuv::RAWToJ400

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert.h, строка 425 · prototype

```
LIBYUV_API int libyuv::RAWToJ400(const uint8_t * src_raw,int src_stride_raw,uint8_t * dst_yj,int dst_stride_yj,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034437"></a>

## libyuv::MJPGToI420

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert.h, строка 435 · prototype

```
LIBYUV_API int libyuv::MJPGToI420(const uint8_t * sample,size_t sample_size,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_u,int dst_stride_u,uint8_t * dst_v,int dst_stride_v,int src_width,int src_height,int dst_width,int dst_height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034438"></a>

## libyuv::MJPGToNV21

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert.h, строка 450 · prototype

```
LIBYUV_API int libyuv::MJPGToNV21(const uint8_t * sample,size_t sample_size,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_vu,int dst_stride_vu,int src_width,int src_height,int dst_width,int dst_height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034439"></a>

## libyuv::MJPGToNV12

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert.h, строка 463 · prototype

```
LIBYUV_API int libyuv::MJPGToNV12(const uint8_t * sample,size_t sample_size,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_uv,int dst_stride_uv,int src_width,int src_height,int dst_width,int dst_height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034440"></a>

## libyuv::MJPGSize

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert.h, строка 476 · prototype

```
LIBYUV_API int libyuv::MJPGSize(const uint8_t * sample,size_t sample_size,int * width,int * height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034441"></a>

## libyuv::ConvertToI420

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert.h, строка 504 · prototype

```
LIBYUV_API int libyuv::ConvertToI420(const uint8_t * sample,size_t sample_size,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_u,int dst_stride_u,uint8_t * dst_v,int dst_stride_v,int crop_x,int crop_y,int src_width,int src_height,int crop_width,int crop_height,enum RotationMode rotation,uint32_t fourcc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034442"></a>

## libyuv::ARGBCopy

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 58 · prototype

```
LIBYUV_API int libyuv::ARGBCopy(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_argb,int dst_stride_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034443"></a>

## libyuv::I420ToARGB

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 67 · prototype

```
LIBYUV_API int libyuv::I420ToARGB(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_argb,int dst_stride_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034444"></a>

## libyuv::I420ToABGR

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 80 · prototype

```
LIBYUV_API int libyuv::I420ToABGR(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_abgr,int dst_stride_abgr,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034445"></a>

## libyuv::J420ToARGB

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 93 · prototype

```
LIBYUV_API int libyuv::J420ToARGB(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_argb,int dst_stride_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034446"></a>

## libyuv::J420ToABGR

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 106 · prototype

```
LIBYUV_API int libyuv::J420ToABGR(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_abgr,int dst_stride_abgr,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034447"></a>

## libyuv::H420ToARGB

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 119 · prototype

```
LIBYUV_API int libyuv::H420ToARGB(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_argb,int dst_stride_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034448"></a>

## libyuv::H420ToABGR

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 132 · prototype

```
LIBYUV_API int libyuv::H420ToABGR(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_abgr,int dst_stride_abgr,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034449"></a>

## libyuv::U420ToARGB

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 145 · prototype

```
LIBYUV_API int libyuv::U420ToARGB(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_argb,int dst_stride_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034450"></a>

## libyuv::U420ToABGR

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 158 · prototype

```
LIBYUV_API int libyuv::U420ToABGR(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_abgr,int dst_stride_abgr,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034451"></a>

## libyuv::I422ToARGB

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 171 · prototype

```
LIBYUV_API int libyuv::I422ToARGB(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_argb,int dst_stride_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034452"></a>

## libyuv::I422ToABGR

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 184 · prototype

```
LIBYUV_API int libyuv::I422ToABGR(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_abgr,int dst_stride_abgr,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034453"></a>

## libyuv::J422ToARGB

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 197 · prototype

```
LIBYUV_API int libyuv::J422ToARGB(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_argb,int dst_stride_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034454"></a>

## libyuv::J422ToABGR

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 210 · prototype

```
LIBYUV_API int libyuv::J422ToABGR(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_abgr,int dst_stride_abgr,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034455"></a>

## libyuv::H422ToARGB

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 223 · prototype

```
LIBYUV_API int libyuv::H422ToARGB(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_argb,int dst_stride_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034456"></a>

## libyuv::H422ToABGR

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 236 · prototype

```
LIBYUV_API int libyuv::H422ToABGR(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_abgr,int dst_stride_abgr,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034457"></a>

## libyuv::U422ToARGB

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 249 · prototype

```
LIBYUV_API int libyuv::U422ToARGB(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_argb,int dst_stride_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034458"></a>

## libyuv::U422ToABGR

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 262 · prototype

```
LIBYUV_API int libyuv::U422ToABGR(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_abgr,int dst_stride_abgr,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034459"></a>

## libyuv::I444ToARGB

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 275 · prototype

```
LIBYUV_API int libyuv::I444ToARGB(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_argb,int dst_stride_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034460"></a>

## libyuv::I444ToABGR

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 288 · prototype

```
LIBYUV_API int libyuv::I444ToABGR(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_abgr,int dst_stride_abgr,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034461"></a>

## libyuv::J444ToARGB

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 301 · prototype

```
LIBYUV_API int libyuv::J444ToARGB(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_argb,int dst_stride_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034462"></a>

## libyuv::J444ToABGR

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 314 · prototype

```
LIBYUV_API int libyuv::J444ToABGR(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_abgr,int dst_stride_abgr,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034463"></a>

## libyuv::H444ToARGB

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 327 · prototype

```
LIBYUV_API int libyuv::H444ToARGB(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_argb,int dst_stride_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034464"></a>

## libyuv::H444ToABGR

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 340 · prototype

```
LIBYUV_API int libyuv::H444ToABGR(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_abgr,int dst_stride_abgr,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034465"></a>

## libyuv::U444ToARGB

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 353 · prototype

```
LIBYUV_API int libyuv::U444ToARGB(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_argb,int dst_stride_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034466"></a>

## libyuv::U444ToABGR

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 366 · prototype

```
LIBYUV_API int libyuv::U444ToABGR(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_abgr,int dst_stride_abgr,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034467"></a>

## libyuv::I010ToARGB

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 379 · prototype

```
LIBYUV_API int libyuv::I010ToARGB(const uint16_t * src_y,int src_stride_y,const uint16_t * src_u,int src_stride_u,const uint16_t * src_v,int src_stride_v,uint8_t * dst_argb,int dst_stride_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034468"></a>

## libyuv::I010ToABGR

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 392 · prototype

```
LIBYUV_API int libyuv::I010ToABGR(const uint16_t * src_y,int src_stride_y,const uint16_t * src_u,int src_stride_u,const uint16_t * src_v,int src_stride_v,uint8_t * dst_abgr,int dst_stride_abgr,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034469"></a>

## libyuv::H010ToARGB

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 405 · prototype

```
LIBYUV_API int libyuv::H010ToARGB(const uint16_t * src_y,int src_stride_y,const uint16_t * src_u,int src_stride_u,const uint16_t * src_v,int src_stride_v,uint8_t * dst_argb,int dst_stride_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034470"></a>

## libyuv::H010ToABGR

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 418 · prototype

```
LIBYUV_API int libyuv::H010ToABGR(const uint16_t * src_y,int src_stride_y,const uint16_t * src_u,int src_stride_u,const uint16_t * src_v,int src_stride_v,uint8_t * dst_abgr,int dst_stride_abgr,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034471"></a>

## libyuv::U010ToARGB

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 431 · prototype

```
LIBYUV_API int libyuv::U010ToARGB(const uint16_t * src_y,int src_stride_y,const uint16_t * src_u,int src_stride_u,const uint16_t * src_v,int src_stride_v,uint8_t * dst_argb,int dst_stride_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034472"></a>

## libyuv::U010ToABGR

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 444 · prototype

```
LIBYUV_API int libyuv::U010ToABGR(const uint16_t * src_y,int src_stride_y,const uint16_t * src_u,int src_stride_u,const uint16_t * src_v,int src_stride_v,uint8_t * dst_abgr,int dst_stride_abgr,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034473"></a>

## libyuv::I210ToARGB

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 457 · prototype

```
LIBYUV_API int libyuv::I210ToARGB(const uint16_t * src_y,int src_stride_y,const uint16_t * src_u,int src_stride_u,const uint16_t * src_v,int src_stride_v,uint8_t * dst_argb,int dst_stride_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034474"></a>

## libyuv::I210ToABGR

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 470 · prototype

```
LIBYUV_API int libyuv::I210ToABGR(const uint16_t * src_y,int src_stride_y,const uint16_t * src_u,int src_stride_u,const uint16_t * src_v,int src_stride_v,uint8_t * dst_abgr,int dst_stride_abgr,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034475"></a>

## libyuv::H210ToARGB

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 483 · prototype

```
LIBYUV_API int libyuv::H210ToARGB(const uint16_t * src_y,int src_stride_y,const uint16_t * src_u,int src_stride_u,const uint16_t * src_v,int src_stride_v,uint8_t * dst_argb,int dst_stride_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034476"></a>

## libyuv::H210ToABGR

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 496 · prototype

```
LIBYUV_API int libyuv::H210ToABGR(const uint16_t * src_y,int src_stride_y,const uint16_t * src_u,int src_stride_u,const uint16_t * src_v,int src_stride_v,uint8_t * dst_abgr,int dst_stride_abgr,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034477"></a>

## libyuv::U210ToARGB

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 509 · prototype

```
LIBYUV_API int libyuv::U210ToARGB(const uint16_t * src_y,int src_stride_y,const uint16_t * src_u,int src_stride_u,const uint16_t * src_v,int src_stride_v,uint8_t * dst_argb,int dst_stride_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034478"></a>

## libyuv::U210ToABGR

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 522 · prototype

```
LIBYUV_API int libyuv::U210ToABGR(const uint16_t * src_y,int src_stride_y,const uint16_t * src_u,int src_stride_u,const uint16_t * src_v,int src_stride_v,uint8_t * dst_abgr,int dst_stride_abgr,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034479"></a>

## libyuv::I420AlphaToARGB

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 535 · prototype

```
LIBYUV_API int libyuv::I420AlphaToARGB(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,const uint8_t * src_a,int src_stride_a,uint8_t * dst_argb,int dst_stride_argb,int width,int height,int attenuate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034480"></a>

## libyuv::I420AlphaToABGR

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 551 · prototype

```
LIBYUV_API int libyuv::I420AlphaToABGR(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,const uint8_t * src_a,int src_stride_a,uint8_t * dst_abgr,int dst_stride_abgr,int width,int height,int attenuate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034481"></a>

## libyuv::I400ToARGB

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 567 · prototype

```
LIBYUV_API int libyuv::I400ToARGB(const uint8_t * src_y,int src_stride_y,uint8_t * dst_argb,int dst_stride_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034482"></a>

## libyuv::J400ToARGB

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 576 · prototype

```
LIBYUV_API int libyuv::J400ToARGB(const uint8_t * src_y,int src_stride_y,uint8_t * dst_argb,int dst_stride_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034483"></a>

## libyuv::NV12ToARGB

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 588 · prototype

```
LIBYUV_API int libyuv::NV12ToARGB(const uint8_t * src_y,int src_stride_y,const uint8_t * src_uv,int src_stride_uv,uint8_t * dst_argb,int dst_stride_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034484"></a>

## libyuv::NV21ToARGB

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 599 · prototype

```
LIBYUV_API int libyuv::NV21ToARGB(const uint8_t * src_y,int src_stride_y,const uint8_t * src_vu,int src_stride_vu,uint8_t * dst_argb,int dst_stride_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034485"></a>

## libyuv::NV12ToABGR

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 610 · prototype

```
LIBYUV_API int libyuv::NV12ToABGR(const uint8_t * src_y,int src_stride_y,const uint8_t * src_uv,int src_stride_uv,uint8_t * dst_abgr,int dst_stride_abgr,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034486"></a>

## libyuv::NV21ToABGR

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 621 · prototype

```
LIBYUV_API int libyuv::NV21ToABGR(const uint8_t * src_y,int src_stride_y,const uint8_t * src_vu,int src_stride_vu,uint8_t * dst_abgr,int dst_stride_abgr,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034487"></a>

## libyuv::NV12ToRGB24

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 632 · prototype

```
LIBYUV_API int libyuv::NV12ToRGB24(const uint8_t * src_y,int src_stride_y,const uint8_t * src_uv,int src_stride_uv,uint8_t * dst_rgb24,int dst_stride_rgb24,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034488"></a>

## libyuv::NV21ToRGB24

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 643 · prototype

```
LIBYUV_API int libyuv::NV21ToRGB24(const uint8_t * src_y,int src_stride_y,const uint8_t * src_vu,int src_stride_vu,uint8_t * dst_rgb24,int dst_stride_rgb24,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034489"></a>

## libyuv::NV21ToYUV24

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 654 · prototype

```
LIBYUV_API int libyuv::NV21ToYUV24(const uint8_t * src_y,int src_stride_y,const uint8_t * src_vu,int src_stride_vu,uint8_t * dst_yuv24,int dst_stride_yuv24,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034490"></a>

## libyuv::NV12ToRAW

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 665 · prototype

```
LIBYUV_API int libyuv::NV12ToRAW(const uint8_t * src_y,int src_stride_y,const uint8_t * src_uv,int src_stride_uv,uint8_t * dst_raw,int dst_stride_raw,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034491"></a>

## libyuv::NV21ToRAW

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 676 · prototype

```
LIBYUV_API int libyuv::NV21ToRAW(const uint8_t * src_y,int src_stride_y,const uint8_t * src_vu,int src_stride_vu,uint8_t * dst_raw,int dst_stride_raw,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034492"></a>

## libyuv::YUY2ToARGB

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 687 · prototype

```
LIBYUV_API int libyuv::YUY2ToARGB(const uint8_t * src_yuy2,int src_stride_yuy2,uint8_t * dst_argb,int dst_stride_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034493"></a>

## libyuv::UYVYToARGB

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 696 · prototype

```
LIBYUV_API int libyuv::UYVYToARGB(const uint8_t * src_uyvy,int src_stride_uyvy,uint8_t * dst_argb,int dst_stride_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034494"></a>

## libyuv::I010ToAR30

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 705 · prototype

```
LIBYUV_API int libyuv::I010ToAR30(const uint16_t * src_y,int src_stride_y,const uint16_t * src_u,int src_stride_u,const uint16_t * src_v,int src_stride_v,uint8_t * dst_ar30,int dst_stride_ar30,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034495"></a>

## libyuv::I010ToAB30

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 718 · prototype

```
LIBYUV_API int libyuv::I010ToAB30(const uint16_t * src_y,int src_stride_y,const uint16_t * src_u,int src_stride_u,const uint16_t * src_v,int src_stride_v,uint8_t * dst_ab30,int dst_stride_ab30,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034496"></a>

## libyuv::H010ToAR30

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 731 · prototype

```
LIBYUV_API int libyuv::H010ToAR30(const uint16_t * src_y,int src_stride_y,const uint16_t * src_u,int src_stride_u,const uint16_t * src_v,int src_stride_v,uint8_t * dst_ar30,int dst_stride_ar30,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034497"></a>

## libyuv::H010ToAB30

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 744 · prototype

```
LIBYUV_API int libyuv::H010ToAB30(const uint16_t * src_y,int src_stride_y,const uint16_t * src_u,int src_stride_u,const uint16_t * src_v,int src_stride_v,uint8_t * dst_ab30,int dst_stride_ab30,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034498"></a>

## libyuv::U010ToAR30

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 757 · prototype

```
LIBYUV_API int libyuv::U010ToAR30(const uint16_t * src_y,int src_stride_y,const uint16_t * src_u,int src_stride_u,const uint16_t * src_v,int src_stride_v,uint8_t * dst_ar30,int dst_stride_ar30,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034499"></a>

## libyuv::U010ToAB30

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 770 · prototype

```
LIBYUV_API int libyuv::U010ToAB30(const uint16_t * src_y,int src_stride_y,const uint16_t * src_u,int src_stride_u,const uint16_t * src_v,int src_stride_v,uint8_t * dst_ab30,int dst_stride_ab30,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034500"></a>

## libyuv::I210ToAR30

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 783 · prototype

```
LIBYUV_API int libyuv::I210ToAR30(const uint16_t * src_y,int src_stride_y,const uint16_t * src_u,int src_stride_u,const uint16_t * src_v,int src_stride_v,uint8_t * dst_ar30,int dst_stride_ar30,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034501"></a>

## libyuv::I210ToAB30

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 796 · prototype

```
LIBYUV_API int libyuv::I210ToAB30(const uint16_t * src_y,int src_stride_y,const uint16_t * src_u,int src_stride_u,const uint16_t * src_v,int src_stride_v,uint8_t * dst_ab30,int dst_stride_ab30,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034502"></a>

## libyuv::H210ToAR30

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 809 · prototype

```
LIBYUV_API int libyuv::H210ToAR30(const uint16_t * src_y,int src_stride_y,const uint16_t * src_u,int src_stride_u,const uint16_t * src_v,int src_stride_v,uint8_t * dst_ar30,int dst_stride_ar30,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034503"></a>

## libyuv::H210ToAB30

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 822 · prototype

```
LIBYUV_API int libyuv::H210ToAB30(const uint16_t * src_y,int src_stride_y,const uint16_t * src_u,int src_stride_u,const uint16_t * src_v,int src_stride_v,uint8_t * dst_ab30,int dst_stride_ab30,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034504"></a>

## libyuv::U210ToAR30

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 835 · prototype

```
LIBYUV_API int libyuv::U210ToAR30(const uint16_t * src_y,int src_stride_y,const uint16_t * src_u,int src_stride_u,const uint16_t * src_v,int src_stride_v,uint8_t * dst_ar30,int dst_stride_ar30,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034505"></a>

## libyuv::U210ToAB30

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 848 · prototype

```
LIBYUV_API int libyuv::U210ToAB30(const uint16_t * src_y,int src_stride_y,const uint16_t * src_u,int src_stride_u,const uint16_t * src_v,int src_stride_v,uint8_t * dst_ab30,int dst_stride_ab30,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034506"></a>

## libyuv::BGRAToARGB

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 861 · prototype

```
LIBYUV_API int libyuv::BGRAToARGB(const uint8_t * src_bgra,int src_stride_bgra,uint8_t * dst_argb,int dst_stride_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034507"></a>

## libyuv::ABGRToARGB

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 870 · prototype

```
LIBYUV_API int libyuv::ABGRToARGB(const uint8_t * src_abgr,int src_stride_abgr,uint8_t * dst_argb,int dst_stride_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034508"></a>

## libyuv::RGBAToARGB

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 879 · prototype

```
LIBYUV_API int libyuv::RGBAToARGB(const uint8_t * src_rgba,int src_stride_rgba,uint8_t * dst_argb,int dst_stride_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034509"></a>

## libyuv::RGB24ToARGB

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 891 · prototype

```
LIBYUV_API int libyuv::RGB24ToARGB(const uint8_t * src_rgb24,int src_stride_rgb24,uint8_t * dst_argb,int dst_stride_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034510"></a>

## libyuv::RAWToARGB

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 900 · prototype

```
LIBYUV_API int libyuv::RAWToARGB(const uint8_t * src_raw,int src_stride_raw,uint8_t * dst_argb,int dst_stride_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034511"></a>

## libyuv::RAWToRGBA

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 909 · prototype

```
LIBYUV_API int libyuv::RAWToRGBA(const uint8_t * src_raw,int src_stride_raw,uint8_t * dst_rgba,int dst_stride_rgba,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034512"></a>

## libyuv::RGB565ToARGB

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 918 · prototype

```
LIBYUV_API int libyuv::RGB565ToARGB(const uint8_t * src_rgb565,int src_stride_rgb565,uint8_t * dst_argb,int dst_stride_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034513"></a>

## libyuv::ARGB1555ToARGB

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 927 · prototype

```
LIBYUV_API int libyuv::ARGB1555ToARGB(const uint8_t * src_argb1555,int src_stride_argb1555,uint8_t * dst_argb,int dst_stride_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034514"></a>

## libyuv::ARGB4444ToARGB

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 936 · prototype

```
LIBYUV_API int libyuv::ARGB4444ToARGB(const uint8_t * src_argb4444,int src_stride_argb4444,uint8_t * dst_argb,int dst_stride_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034515"></a>

## libyuv::AR30ToARGB

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 950 · prototype

```
LIBYUV_API int libyuv::AR30ToARGB(const uint8_t * src_ar30,int src_stride_ar30,uint8_t * dst_argb,int dst_stride_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034516"></a>

## libyuv::AR30ToABGR

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 959 · prototype

```
LIBYUV_API int libyuv::AR30ToABGR(const uint8_t * src_ar30,int src_stride_ar30,uint8_t * dst_abgr,int dst_stride_abgr,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034517"></a>

## libyuv::AR30ToAB30

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 968 · prototype

```
LIBYUV_API int libyuv::AR30ToAB30(const uint8_t * src_ar30,int src_stride_ar30,uint8_t * dst_ab30,int dst_stride_ab30,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034518"></a>

## libyuv::MJPGToARGB

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 978 · prototype

```
LIBYUV_API int libyuv::MJPGToARGB(const uint8_t * sample,size_t sample_size,uint8_t * dst_argb,int dst_stride_argb,int src_width,int src_height,int dst_width,int dst_height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034519"></a>

## libyuv::Android420ToARGB

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 989 · prototype

```
LIBYUV_API int libyuv::Android420ToARGB(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,int src_pixel_stride_uv,uint8_t * dst_argb,int dst_stride_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034520"></a>

## libyuv::Android420ToABGR

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 1003 · prototype

```
LIBYUV_API int libyuv::Android420ToABGR(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,int src_pixel_stride_uv,uint8_t * dst_abgr,int dst_stride_abgr,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034521"></a>

## libyuv::NV12ToRGB565

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 1017 · prototype

```
LIBYUV_API int libyuv::NV12ToRGB565(const uint8_t * src_y,int src_stride_y,const uint8_t * src_uv,int src_stride_uv,uint8_t * dst_rgb565,int dst_stride_rgb565,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034522"></a>

## libyuv::I422ToBGRA

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 1028 · prototype

```
LIBYUV_API int libyuv::I422ToBGRA(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_bgra,int dst_stride_bgra,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034523"></a>

## libyuv::I422ToABGR

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 1041 · prototype

```
LIBYUV_API int libyuv::I422ToABGR(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_abgr,int dst_stride_abgr,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034524"></a>

## libyuv::I422ToRGBA

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 1054 · prototype

```
LIBYUV_API int libyuv::I422ToRGBA(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_rgba,int dst_stride_rgba,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034525"></a>

## libyuv::I420ToARGB

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 1066 · prototype

```
LIBYUV_API int libyuv::I420ToARGB(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_argb,int dst_stride_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034526"></a>

## libyuv::I420ToBGRA

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 1078 · prototype

```
LIBYUV_API int libyuv::I420ToBGRA(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_bgra,int dst_stride_bgra,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034527"></a>

## libyuv::I420ToABGR

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 1090 · prototype

```
LIBYUV_API int libyuv::I420ToABGR(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_abgr,int dst_stride_abgr,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034528"></a>

## libyuv::I420ToRGBA

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 1102 · prototype

```
LIBYUV_API int libyuv::I420ToRGBA(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_rgba,int dst_stride_rgba,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034529"></a>

## libyuv::I420ToRGB24

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 1114 · prototype

```
LIBYUV_API int libyuv::I420ToRGB24(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_rgb24,int dst_stride_rgb24,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034530"></a>

## libyuv::I420ToRAW

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 1126 · prototype

```
LIBYUV_API int libyuv::I420ToRAW(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_raw,int dst_stride_raw,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034531"></a>

## libyuv::H420ToRGB24

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 1138 · prototype

```
LIBYUV_API int libyuv::H420ToRGB24(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_rgb24,int dst_stride_rgb24,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034532"></a>

## libyuv::H420ToRAW

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 1150 · prototype

```
LIBYUV_API int libyuv::H420ToRAW(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_raw,int dst_stride_raw,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034533"></a>

## libyuv::J420ToRGB24

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 1162 · prototype

```
LIBYUV_API int libyuv::J420ToRGB24(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_rgb24,int dst_stride_rgb24,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034534"></a>

## libyuv::J420ToRAW

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 1174 · prototype

```
LIBYUV_API int libyuv::J420ToRAW(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_raw,int dst_stride_raw,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034535"></a>

## libyuv::I420ToRGB565

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 1186 · prototype

```
LIBYUV_API int libyuv::I420ToRGB565(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_rgb565,int dst_stride_rgb565,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034536"></a>

## libyuv::J420ToRGB565

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 1198 · prototype

```
LIBYUV_API int libyuv::J420ToRGB565(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_rgb565,int dst_stride_rgb565,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034537"></a>

## libyuv::H420ToRGB565

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 1210 · prototype

```
LIBYUV_API int libyuv::H420ToRGB565(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_rgb565,int dst_stride_rgb565,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034538"></a>

## libyuv::I422ToRGB565

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 1222 · prototype

```
LIBYUV_API int libyuv::I422ToRGB565(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_rgb565,int dst_stride_rgb565,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034539"></a>

## libyuv::I420ToRGB565Dither

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 1238 · prototype

```
LIBYUV_API int libyuv::I420ToRGB565Dither(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_rgb565,int dst_stride_rgb565,const uint8_t * dither4x4,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034540"></a>

## libyuv::I420ToARGB1555

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 1251 · prototype

```
LIBYUV_API int libyuv::I420ToARGB1555(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_argb1555,int dst_stride_argb1555,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034541"></a>

## libyuv::I420ToARGB4444

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 1263 · prototype

```
LIBYUV_API int libyuv::I420ToARGB4444(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_argb4444,int dst_stride_argb4444,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034542"></a>

## libyuv::I420ToAR30

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 1276 · prototype

```
LIBYUV_API int libyuv::I420ToAR30(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_ar30,int dst_stride_ar30,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034543"></a>

## libyuv::H420ToAR30

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 1289 · prototype

```
LIBYUV_API int libyuv::H420ToAR30(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_ar30,int dst_stride_ar30,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034544"></a>

## libyuv::I420ToARGBMatrix

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 1302 · prototype

```
LIBYUV_API int libyuv::I420ToARGBMatrix(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_argb,int dst_stride_argb,const struct YuvConstants * yuvconstants,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034545"></a>

## libyuv::I422ToARGBMatrix

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 1316 · prototype

```
LIBYUV_API int libyuv::I422ToARGBMatrix(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_argb,int dst_stride_argb,const struct YuvConstants * yuvconstants,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034546"></a>

## libyuv::I444ToARGBMatrix

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 1330 · prototype

```
LIBYUV_API int libyuv::I444ToARGBMatrix(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_argb,int dst_stride_argb,const struct YuvConstants * yuvconstants,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034547"></a>

## libyuv::I010ToAR30Matrix

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 1344 · prototype

```
LIBYUV_API int libyuv::I010ToAR30Matrix(const uint16_t * src_y,int src_stride_y,const uint16_t * src_u,int src_stride_u,const uint16_t * src_v,int src_stride_v,uint8_t * dst_ar30,int dst_stride_ar30,const struct YuvConstants * yuvconstants,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034548"></a>

## libyuv::I210ToAR30Matrix

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 1358 · prototype

```
LIBYUV_API int libyuv::I210ToAR30Matrix(const uint16_t * src_y,int src_stride_y,const uint16_t * src_u,int src_stride_u,const uint16_t * src_v,int src_stride_v,uint8_t * dst_ar30,int dst_stride_ar30,const struct YuvConstants * yuvconstants,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034549"></a>

## libyuv::I010ToARGBMatrix

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 1372 · prototype

```
LIBYUV_API int libyuv::I010ToARGBMatrix(const uint16_t * src_y,int src_stride_y,const uint16_t * src_u,int src_stride_u,const uint16_t * src_v,int src_stride_v,uint8_t * dst_argb,int dst_stride_argb,const struct YuvConstants * yuvconstants,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034550"></a>

## libyuv::I210ToARGBMatrix

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 1386 · prototype

```
LIBYUV_API int libyuv::I210ToARGBMatrix(const uint16_t * src_y,int src_stride_y,const uint16_t * src_u,int src_stride_u,const uint16_t * src_v,int src_stride_v,uint8_t * dst_argb,int dst_stride_argb,const struct YuvConstants * yuvconstants,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034551"></a>

## libyuv::I420AlphaToARGBMatrix

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 1400 · prototype

```
LIBYUV_API int libyuv::I420AlphaToARGBMatrix(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,const uint8_t * src_a,int src_stride_a,uint8_t * dst_argb,int dst_stride_argb,const struct YuvConstants * yuvconstants,int width,int height,int attenuate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034552"></a>

## libyuv::NV12ToARGBMatrix

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 1417 · prototype

```
LIBYUV_API int libyuv::NV12ToARGBMatrix(const uint8_t * src_y,int src_stride_y,const uint8_t * src_uv,int src_stride_uv,uint8_t * dst_argb,int dst_stride_argb,const struct YuvConstants * yuvconstants,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034553"></a>

## libyuv::NV21ToARGBMatrix

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 1429 · prototype

```
LIBYUV_API int libyuv::NV21ToARGBMatrix(const uint8_t * src_y,int src_stride_y,const uint8_t * src_vu,int src_stride_vu,uint8_t * dst_argb,int dst_stride_argb,const struct YuvConstants * yuvconstants,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034554"></a>

## libyuv::NV12ToRGB565Matrix

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 1441 · prototype

```
LIBYUV_API int libyuv::NV12ToRGB565Matrix(const uint8_t * src_y,int src_stride_y,const uint8_t * src_uv,int src_stride_uv,uint8_t * dst_rgb565,int dst_stride_rgb565,const struct YuvConstants * yuvconstants,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034555"></a>

## libyuv::NV12ToRGB24Matrix

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 1453 · prototype

```
LIBYUV_API int libyuv::NV12ToRGB24Matrix(const uint8_t * src_y,int src_stride_y,const uint8_t * src_uv,int src_stride_uv,uint8_t * dst_rgb24,int dst_stride_rgb24,const struct YuvConstants * yuvconstants,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034556"></a>

## libyuv::NV21ToRGB24Matrix

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 1465 · prototype

```
LIBYUV_API int libyuv::NV21ToRGB24Matrix(const uint8_t * src_y,int src_stride_y,const uint8_t * src_vu,int src_stride_vu,uint8_t * dst_rgb24,int dst_stride_rgb24,const struct YuvConstants * yuvconstants,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034557"></a>

## libyuv::Android420ToARGBMatrix

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 1477 · prototype

```
LIBYUV_API int libyuv::Android420ToARGBMatrix(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,int src_pixel_stride_uv,uint8_t * dst_argb,int dst_stride_argb,const struct YuvConstants * yuvconstants,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034558"></a>

## libyuv::I422ToRGBAMatrix

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 1492 · prototype

```
LIBYUV_API int libyuv::I422ToRGBAMatrix(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_rgba,int dst_stride_rgba,const struct YuvConstants * yuvconstants,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034559"></a>

## libyuv::I420ToRGBAMatrix

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 1506 · prototype

```
LIBYUV_API int libyuv::I420ToRGBAMatrix(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_rgba,int dst_stride_rgba,const struct YuvConstants * yuvconstants,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034560"></a>

## libyuv::I420ToRGB24Matrix

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 1520 · prototype

```
LIBYUV_API int libyuv::I420ToRGB24Matrix(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_rgb24,int dst_stride_rgb24,const struct YuvConstants * yuvconstants,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034561"></a>

## libyuv::I420ToRGB565Matrix

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 1534 · prototype

```
LIBYUV_API int libyuv::I420ToRGB565Matrix(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_rgb565,int dst_stride_rgb565,const struct YuvConstants * yuvconstants,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034562"></a>

## libyuv::I420ToAR30Matrix

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 1548 · prototype

```
LIBYUV_API int libyuv::I420ToAR30Matrix(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_ar30,int dst_stride_ar30,const struct YuvConstants * yuvconstants,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034563"></a>

## libyuv::I400ToARGBMatrix

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 1562 · prototype

```
LIBYUV_API int libyuv::I400ToARGBMatrix(const uint8_t * src_y,int src_stride_y,uint8_t * dst_argb,int dst_stride_argb,const struct YuvConstants * yuvconstants,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034564"></a>

## libyuv::ConvertToARGB

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_argb.h, строка 1593 · prototype

```
LIBYUV_API int libyuv::ConvertToARGB(const uint8_t * sample,size_t sample_size,uint8_t * dst_argb,int dst_stride_argb,int crop_x,int crop_y,int src_width,int src_height,int crop_width,int crop_height,enum RotationMode rotation,uint32_t fourcc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034565"></a>

## libyuv::I420ToI010

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_from.h, строка 27 · prototype

```
LIBYUV_API int libyuv::I420ToI010(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint16_t * dst_y,int dst_stride_y,uint16_t * dst_u,int dst_stride_u,uint16_t * dst_v,int dst_stride_v,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034566"></a>

## libyuv::I420ToI422

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_from.h, строка 43 · prototype

```
LIBYUV_API int libyuv::I420ToI422(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_u,int dst_stride_u,uint8_t * dst_v,int dst_stride_v,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034567"></a>

## libyuv::I420ToI444

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_from.h, строка 59 · prototype

```
LIBYUV_API int libyuv::I420ToI444(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_u,int dst_stride_u,uint8_t * dst_v,int dst_stride_v,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034568"></a>

## libyuv::I400Copy

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_from.h, строка 76 · prototype

```
LIBYUV_API int libyuv::I400Copy(const uint8_t * src_y,int src_stride_y,uint8_t * dst_y,int dst_stride_y,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034569"></a>

## libyuv::I420ToNV12

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_from.h, строка 84 · prototype

```
LIBYUV_API int libyuv::I420ToNV12(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_uv,int dst_stride_uv,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034570"></a>

## libyuv::I420ToNV21

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_from.h, строка 98 · prototype

```
LIBYUV_API int libyuv::I420ToNV21(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_vu,int dst_stride_vu,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034571"></a>

## libyuv::I420ToYUY2

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_from.h, строка 112 · prototype

```
LIBYUV_API int libyuv::I420ToYUY2(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_yuy2,int dst_stride_yuy2,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034572"></a>

## libyuv::I420ToUYVY

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_from.h, строка 124 · prototype

```
LIBYUV_API int libyuv::I420ToUYVY(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_uyvy,int dst_stride_uyvy,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034573"></a>

## libyuv::I420ToARGB

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_from.h, строка 140 · prototype

```
LIBYUV_API int libyuv::I420ToARGB(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_argb,int dst_stride_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034574"></a>

## libyuv::I420ToABGR

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_from.h, строка 153 · prototype

```
LIBYUV_API int libyuv::I420ToABGR(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_abgr,int dst_stride_abgr,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034575"></a>

## libyuv::ConvertFromI420

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_from.h, строка 168 · prototype

```
LIBYUV_API int libyuv::ConvertFromI420(const uint8_t * y,int y_stride,const uint8_t * u,int u_stride,const uint8_t * v,int v_stride,uint8_t * dst_sample,int dst_sample_stride,int width,int height,uint32_t fourcc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034576"></a>

## libyuv::ARGBCopy

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_from_argb.h, строка 24 · prototype

```
LIBYUV_API int libyuv::ARGBCopy(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_argb,int dst_stride_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034577"></a>

## libyuv::ARGBToBGRA

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_from_argb.h, строка 33 · prototype

```
LIBYUV_API int libyuv::ARGBToBGRA(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_bgra,int dst_stride_bgra,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034578"></a>

## libyuv::ARGBToABGR

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_from_argb.h, строка 42 · prototype

```
LIBYUV_API int libyuv::ARGBToABGR(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_abgr,int dst_stride_abgr,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034579"></a>

## libyuv::ARGBToRGBA

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_from_argb.h, строка 51 · prototype

```
LIBYUV_API int libyuv::ARGBToRGBA(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_rgba,int dst_stride_rgba,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034580"></a>

## libyuv::ABGRToAR30

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_from_argb.h, строка 64 · prototype

```
LIBYUV_API int libyuv::ABGRToAR30(const uint8_t * src_abgr,int src_stride_abgr,uint8_t * dst_ar30,int dst_stride_ar30,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034581"></a>

## libyuv::ARGBToAR30

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_from_argb.h, строка 73 · prototype

```
LIBYUV_API int libyuv::ARGBToAR30(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_ar30,int dst_stride_ar30,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034582"></a>

## libyuv::ARGBToRGB24

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_from_argb.h, строка 86 · prototype

```
LIBYUV_API int libyuv::ARGBToRGB24(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_rgb24,int dst_stride_rgb24,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034583"></a>

## libyuv::ARGBToRAW

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_from_argb.h, строка 95 · prototype

```
LIBYUV_API int libyuv::ARGBToRAW(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_raw,int dst_stride_raw,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034584"></a>

## libyuv::ARGBToRGB565

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_from_argb.h, строка 104 · prototype

```
LIBYUV_API int libyuv::ARGBToRGB565(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_rgb565,int dst_stride_rgb565,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034585"></a>

## libyuv::ARGBToRGB565Dither

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_from_argb.h, строка 117 · prototype

```
LIBYUV_API int libyuv::ARGBToRGB565Dither(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_rgb565,int dst_stride_rgb565,const uint8_t * dither4x4,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034586"></a>

## libyuv::ARGBToARGB1555

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_from_argb.h, строка 127 · prototype

```
LIBYUV_API int libyuv::ARGBToARGB1555(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_argb1555,int dst_stride_argb1555,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034587"></a>

## libyuv::ARGBToARGB4444

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_from_argb.h, строка 136 · prototype

```
LIBYUV_API int libyuv::ARGBToARGB4444(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_argb4444,int dst_stride_argb4444,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034588"></a>

## libyuv::ARGBToI444

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_from_argb.h, строка 145 · prototype

```
LIBYUV_API int libyuv::ARGBToI444(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_u,int dst_stride_u,uint8_t * dst_v,int dst_stride_v,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034589"></a>

## libyuv::ARGBToI422

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_from_argb.h, строка 158 · prototype

```
LIBYUV_API int libyuv::ARGBToI422(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_u,int dst_stride_u,uint8_t * dst_v,int dst_stride_v,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034590"></a>

## libyuv::ARGBToI420

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_from_argb.h, строка 171 · prototype

```
LIBYUV_API int libyuv::ARGBToI420(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_u,int dst_stride_u,uint8_t * dst_v,int dst_stride_v,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034591"></a>

## libyuv::ARGBToJ420

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_from_argb.h, строка 184 · prototype

```
LIBYUV_API int libyuv::ARGBToJ420(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_yj,int dst_stride_yj,uint8_t * dst_u,int dst_stride_u,uint8_t * dst_v,int dst_stride_v,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034592"></a>

## libyuv::ARGBToJ422

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_from_argb.h, строка 197 · prototype

```
LIBYUV_API int libyuv::ARGBToJ422(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_yj,int dst_stride_yj,uint8_t * dst_u,int dst_stride_u,uint8_t * dst_v,int dst_stride_v,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034593"></a>

## libyuv::ARGBToJ400

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_from_argb.h, строка 210 · prototype

```
LIBYUV_API int libyuv::ARGBToJ400(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_yj,int dst_stride_yj,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034594"></a>

## libyuv::RGBAToJ400

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_from_argb.h, строка 219 · prototype

```
LIBYUV_API int libyuv::RGBAToJ400(const uint8_t * src_rgba,int src_stride_rgba,uint8_t * dst_yj,int dst_stride_yj,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034595"></a>

## libyuv::ARGBToI400

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_from_argb.h, строка 228 · prototype

```
LIBYUV_API int libyuv::ARGBToI400(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_y,int dst_stride_y,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034596"></a>

## libyuv::ARGBToG

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_from_argb.h, строка 237 · prototype

```
LIBYUV_API int libyuv::ARGBToG(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_g,int dst_stride_g,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034597"></a>

## libyuv::ARGBToNV12

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_from_argb.h, строка 246 · prototype

```
LIBYUV_API int libyuv::ARGBToNV12(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_uv,int dst_stride_uv,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034598"></a>

## libyuv::ARGBToNV21

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_from_argb.h, строка 257 · prototype

```
LIBYUV_API int libyuv::ARGBToNV21(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_vu,int dst_stride_vu,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034599"></a>

## libyuv::ABGRToNV12

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_from_argb.h, строка 268 · prototype

```
LIBYUV_API int libyuv::ABGRToNV12(const uint8_t * src_abgr,int src_stride_abgr,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_uv,int dst_stride_uv,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034600"></a>

## libyuv::ABGRToNV21

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_from_argb.h, строка 279 · prototype

```
LIBYUV_API int libyuv::ABGRToNV21(const uint8_t * src_abgr,int src_stride_abgr,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_vu,int dst_stride_vu,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034601"></a>

## libyuv::ARGBToYUY2

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_from_argb.h, строка 290 · prototype

```
LIBYUV_API int libyuv::ARGBToYUY2(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_yuy2,int dst_stride_yuy2,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034602"></a>

## libyuv::ARGBToUYVY

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/convert_from_argb.h, строка 299 · prototype

```
LIBYUV_API int libyuv::ARGBToUYVY(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_uyvy,int dst_stride_uyvy,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034603"></a>

## libyuv::InitCpuFlags

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/cpu_id.h, строка 56 · prototype

```
LIBYUV_API int libyuv::InitCpuFlags(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034604"></a>

## libyuv::TestCpuFlag

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/cpu_id.h, строка 61 · function

```
int libyuv::TestCpuFlag(int test_flag)
```

AST с фрагментами · строки 61–69

```
62 Объявляет — LIBYUV_API extern int cpu_info_;
63 Ветка препроцессора — #ifdef __ATOMIC_RELAXED
64   Объявляет — int cpu_info = __atomic_load_n(&cpu_info_, __ATOMIC_RELAXED);
65   Ветка препроцессора — #else
66     Объявляет — int cpu_info = cpu_info_;
68 Возвращает (!cpu_info ? InitCpuFlags() : cpu_info) & test_flag
```

<a id="sym-2034605"></a>

## libyuv::ArmCpuCaps

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/cpu_id.h, строка 73 · prototype

```
LIBYUV_API int libyuv::ArmCpuCaps(const char * cpuinfo_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034606"></a>

## libyuv::MipsCpuCaps

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/cpu_id.h, строка 75 · prototype

```
LIBYUV_API int libyuv::MipsCpuCaps(const char * cpuinfo_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034607"></a>

## libyuv::MaskCpuFlags

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/cpu_id.h, строка 84 · prototype

```
LIBYUV_API int libyuv::MaskCpuFlags(int enable_flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034608"></a>

## libyuv::SetCpuFlags

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/cpu_id.h, строка 102 · function

```
void libyuv::SetCpuFlags(int cpu_flags)
```

AST с фрагментами · строки 102–109

```
103 Объявляет — LIBYUV_API extern int cpu_info_;
104 Ветка препроцессора — #ifdef __ATOMIC_RELAXED
105   Вызывает __atomic_store_n(&cpu_info_, cpu_flags, __ATOMIC_RELAXED)
106   Ветка препроцессора — #else
107     Записывает в cpu_info_ значение cpu_flags
```

<a id="sym-2034609"></a>

## libyuv::CpuId

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/cpu_id.h, строка 115 · prototype

```
LIBYUV_API void libyuv::CpuId(int info_eax,int info_ecx,int * cpu_info)
```

[Одноимённые определения макроса](macros.md#macro-219)

<a id="sym-2034610"></a>

## libyuv::ValidateJpeg

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/mjpeg_decoder.h, строка 29 · prototype

```
LIBYUV_BOOL libyuv::ValidateJpeg(const uint8_t * sample,size_t sample_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034611"></a>

## libyuv::MJpegDecoder::MJpegDecoder

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/mjpeg_decoder.h, строка 79 · prototype

```
libyuv::MJpegDecoder::MJpegDecoder()
```

Вхождение вызова · строки 79–79

```
79 В теле другой функции вызывается MJpegDecoder(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2034612"></a>

## libyuv::MJpegDecoder::~MJpegDecoder

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/mjpeg_decoder.h, строка 80 · prototype

```
libyuv::MJpegDecoder::~MJpegDecoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-2034613"></a>

## libyuv::MJpegDecoder::LoadFrame

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/mjpeg_decoder.h, строка 88 · prototype

```
LIBYUV_BOOL libyuv::MJpegDecoder::LoadFrame(const uint8_t * src,size_t src_len)
```

Комментарий исходника

```
Loads a new frame, reads its headers, and determines the uncompressed
image format.
Returns LIBYUV_TRUE if image looks valid and format is supported.
If return value is LIBYUV_TRUE, then the values for all the following
getters are populated.
src_len is the size of the compressed mjpeg frame in bytes.
```

<a id="sym-2034614"></a>

## libyuv::MJpegDecoder::GetWidth

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/mjpeg_decoder.h, строка 91 · prototype

```
int libyuv::MJpegDecoder::GetWidth()
```

Комментарий исходника

```
Returns width of the last loaded frame in pixels.
```

<a id="sym-2034615"></a>

## libyuv::MJpegDecoder::GetHeight

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/mjpeg_decoder.h, строка 94 · prototype

```
int libyuv::MJpegDecoder::GetHeight()
```

Комментарий исходника

```
Returns height of the last loaded frame in pixels.
```

<a id="sym-2034616"></a>

## libyuv::MJpegDecoder::GetColorSpace

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/mjpeg_decoder.h, строка 98 · prototype

```
int libyuv::MJpegDecoder::GetColorSpace()
```

Комментарий исходника

```
Returns format of the last loaded frame. The return value is one of the
kColorSpace* constants.
```

<a id="sym-2034617"></a>

## libyuv::MJpegDecoder::GetNumComponents

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/mjpeg_decoder.h, строка 101 · prototype

```
int libyuv::MJpegDecoder::GetNumComponents()
```

Комментарий исходника

```
Number of color components in the color space.
```

<a id="sym-2034618"></a>

## libyuv::MJpegDecoder::GetHorizSampFactor

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/mjpeg_decoder.h, строка 104 · prototype

```
int libyuv::MJpegDecoder::GetHorizSampFactor(int component)
```

Комментарий исходника

```
Sample factors of the n-th component.
```

<a id="sym-2034619"></a>

## libyuv::MJpegDecoder::GetVertSampFactor

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/mjpeg_decoder.h, строка 106 · prototype

```
int libyuv::MJpegDecoder::GetVertSampFactor(int component)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034620"></a>

## libyuv::MJpegDecoder::GetHorizSubSampFactor

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/mjpeg_decoder.h, строка 108 · prototype

```
int libyuv::MJpegDecoder::GetHorizSubSampFactor(int component)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034621"></a>

## libyuv::MJpegDecoder::GetVertSubSampFactor

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/mjpeg_decoder.h, строка 110 · prototype

```
int libyuv::MJpegDecoder::GetVertSubSampFactor(int component)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034622"></a>

## libyuv::MJpegDecoder::GetImageScanlinesPerImcuRow

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/mjpeg_decoder.h, строка 113 · prototype

```
int libyuv::MJpegDecoder::GetImageScanlinesPerImcuRow()
```

Комментарий исходника

```
Public for testability.
```

<a id="sym-2034623"></a>

## libyuv::MJpegDecoder::GetComponentScanlinesPerImcuRow

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/mjpeg_decoder.h, строка 116 · prototype

```
int libyuv::MJpegDecoder::GetComponentScanlinesPerImcuRow(int component)
```

Комментарий исходника

```
Public for testability.
```

<a id="sym-2034624"></a>

## libyuv::MJpegDecoder::GetComponentWidth

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/mjpeg_decoder.h, строка 119 · prototype

```
int libyuv::MJpegDecoder::GetComponentWidth(int component)
```

Комментарий исходника

```
Width of a component in bytes.
```

<a id="sym-2034625"></a>

## libyuv::MJpegDecoder::GetComponentHeight

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/mjpeg_decoder.h, строка 122 · prototype

```
int libyuv::MJpegDecoder::GetComponentHeight(int component)
```

Комментарий исходника

```
Height of a component.
```

<a id="sym-2034626"></a>

## libyuv::MJpegDecoder::GetComponentStride

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/mjpeg_decoder.h, строка 125 · prototype

```
int libyuv::MJpegDecoder::GetComponentStride(int component)
```

Комментарий исходника

```
Width of a component in bytes with padding for DCTSIZE. Public for testing.
```

<a id="sym-2034627"></a>

## libyuv::MJpegDecoder::GetComponentSize

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/mjpeg_decoder.h, строка 128 · prototype

```
int libyuv::MJpegDecoder::GetComponentSize(int component)
```

Комментарий исходника

```
Size of a component in bytes.
```

<a id="sym-2034628"></a>

## libyuv::MJpegDecoder::UnloadFrame

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/mjpeg_decoder.h, строка 132 · prototype

```
LIBYUV_BOOL libyuv::MJpegDecoder::UnloadFrame()
```

Комментарий исходника

```
Call this after LoadFrame() if you decide you don't want to decode it
after all.
```

<a id="sym-2034629"></a>

## libyuv::MJpegDecoder::DecodeToBuffers

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/mjpeg_decoder.h, строка 141 · prototype

```
LIBYUV_BOOL libyuv::MJpegDecoder::DecodeToBuffers(uint8_t ** planes,int dst_width,int dst_height)
```

Комментарий исходника

```
Decodes the entire image into a one-buffer-per-color-component format.
dst_width must match exactly. dst_height must be <= to image height; if
less, the image is cropped. "planes" must have size equal to at least
GetNumComponents() and they must point to non-overlapping buffers of size
at least GetComponentSize(i). The pointers in planes are incremented
to point to after the end of the written data.
TODO(fbarchard): Add dst_x, dst_y to allow specific rect to be decoded.
```

<a id="sym-2034630"></a>

## libyuv::MJpegDecoder::DecodeToCallback

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/mjpeg_decoder.h, строка 147 · prototype

```
LIBYUV_BOOL libyuv::MJpegDecoder::DecodeToCallback(CallbackFunction fn,void * opaque,int dst_width,int dst_height)
```

Комментарий исходника

```
Decodes the entire image and passes the data via repeated calls to a
callback function. Each call will get the data for a whole number of
image scanlines.
TODO(fbarchard): Add dst_x, dst_y to allow specific rect to be decoded.
```

<a id="sym-2034631"></a>

## libyuv::MJpegDecoder::JpegSubsamplingTypeHelper

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/mjpeg_decoder.h, строка 153 · prototype

```
JpegSubsamplingType libyuv::MJpegDecoder::JpegSubsamplingTypeHelper(int * subsample_x,int * subsample_y,int number_of_components)
```

Комментарий исходника

```
The helper function which recognizes the jpeg sub-sampling type.
```

<a id="sym-2034632"></a>

## libyuv::MJpegDecoder::AllocOutputBuffers

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/mjpeg_decoder.h, строка 159 · prototype

```
void libyuv::MJpegDecoder::AllocOutputBuffers(int num_outbufs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034633"></a>

## libyuv::MJpegDecoder::DestroyOutputBuffers

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/mjpeg_decoder.h, строка 160 · prototype

```
void libyuv::MJpegDecoder::DestroyOutputBuffers()
```

Реализация для этой записи пока не установлена.

<a id="sym-2034634"></a>

## libyuv::MJpegDecoder::StartDecode

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/mjpeg_decoder.h, строка 162 · prototype

```
LIBYUV_BOOL libyuv::MJpegDecoder::StartDecode()
```

Реализация для этой записи пока не установлена.

<a id="sym-2034635"></a>

## libyuv::MJpegDecoder::FinishDecode

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/mjpeg_decoder.h, строка 163 · prototype

```
LIBYUV_BOOL libyuv::MJpegDecoder::FinishDecode()
```

Реализация для этой записи пока не установлена.

<a id="sym-2034636"></a>

## libyuv::MJpegDecoder::SetScanlinePointers

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/mjpeg_decoder.h, строка 165 · prototype

```
void libyuv::MJpegDecoder::SetScanlinePointers(uint8_t ** data)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034637"></a>

## libyuv::MJpegDecoder::DecodeImcuRow

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/mjpeg_decoder.h, строка 166 · prototype

```
LIBYUV_BOOL libyuv::MJpegDecoder::DecodeImcuRow()
```

Реализация для этой записи пока не установлена.

<a id="sym-2034638"></a>

## libyuv::MJpegDecoder::GetComponentScanlinePadding

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/mjpeg_decoder.h, строка 168 · prototype

```
int libyuv::MJpegDecoder::GetComponentScanlinePadding(int component)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034639"></a>

## libyuv::CopyPlane

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 45 · prototype

```
LIBYUV_API void libyuv::CopyPlane(const uint8_t * src_y,int src_stride_y,uint8_t * dst_y,int dst_stride_y,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034640"></a>

## libyuv::CopyPlane_16

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 53 · prototype

```
LIBYUV_API void libyuv::CopyPlane_16(const uint16_t * src_y,int src_stride_y,uint16_t * dst_y,int dst_stride_y,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034641"></a>

## libyuv::Convert16To8Plane

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 61 · prototype

```
LIBYUV_API void libyuv::Convert16To8Plane(const uint16_t * src_y,int src_stride_y,uint8_t * dst_y,int dst_stride_y,int scale,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034642"></a>

## libyuv::Convert8To16Plane

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 70 · prototype

```
LIBYUV_API void libyuv::Convert8To16Plane(const uint8_t * src_y,int src_stride_y,uint16_t * dst_y,int dst_stride_y,int scale,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034643"></a>

## libyuv::SetPlane

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 80 · prototype

```
LIBYUV_API void libyuv::SetPlane(uint8_t * dst_y,int dst_stride_y,int width,int height,uint32_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034644"></a>

## libyuv::SplitUVPlane

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 88 · prototype

```
LIBYUV_API void libyuv::SplitUVPlane(const uint8_t * src_uv,int src_stride_uv,uint8_t * dst_u,int dst_stride_u,uint8_t * dst_v,int dst_stride_v,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034645"></a>

## libyuv::MergeUVPlane

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 99 · prototype

```
LIBYUV_API void libyuv::MergeUVPlane(const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_uv,int dst_stride_uv,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034646"></a>

## libyuv::HalfMergeUVPlane

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 112 · prototype

```
LIBYUV_API void libyuv::HalfMergeUVPlane(const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_uv,int dst_stride_uv,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034647"></a>

## libyuv::SwapUVPlane

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 123 · prototype

```
LIBYUV_API void libyuv::SwapUVPlane(const uint8_t * src_uv,int src_stride_uv,uint8_t * dst_vu,int dst_stride_vu,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034648"></a>

## libyuv::SplitRGBPlane

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 132 · prototype

```
LIBYUV_API void libyuv::SplitRGBPlane(const uint8_t * src_rgb,int src_stride_rgb,uint8_t * dst_r,int dst_stride_r,uint8_t * dst_g,int dst_stride_g,uint8_t * dst_b,int dst_stride_b,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034649"></a>

## libyuv::MergeRGBPlane

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 145 · prototype

```
LIBYUV_API void libyuv::MergeRGBPlane(const uint8_t * src_r,int src_stride_r,const uint8_t * src_g,int src_stride_g,const uint8_t * src_b,int src_stride_b,uint8_t * dst_rgb,int dst_stride_rgb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034650"></a>

## libyuv::I400ToI400

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 158 · prototype

```
LIBYUV_API int libyuv::I400ToI400(const uint8_t * src_y,int src_stride_y,uint8_t * dst_y,int dst_stride_y,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034651"></a>

## libyuv::I422Copy

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 170 · prototype

```
LIBYUV_API int libyuv::I422Copy(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_u,int dst_stride_u,uint8_t * dst_v,int dst_stride_v,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034652"></a>

## libyuv::I444Copy

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 188 · prototype

```
LIBYUV_API int libyuv::I444Copy(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_u,int dst_stride_u,uint8_t * dst_v,int dst_stride_v,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034653"></a>

## libyuv::NV12Copy

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 204 · prototype

```
int libyuv::NV12Copy(const uint8_t * src_y,int src_stride_y,const uint8_t * src_uv,int src_stride_uv,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_uv,int dst_stride_uv,int width,int height)
```

Комментарий исходника

```
Copy NV12. Supports inverting.
```

<a id="sym-2034654"></a>

## libyuv::NV21Copy

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 209 · prototype

```
int libyuv::NV21Copy(const uint8_t * src_y,int src_stride_y,const uint8_t * src_vu,int src_stride_vu,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_vu,int dst_stride_vu,int width,int height)
```

Комментарий исходника

```
Copy NV21. Supports inverting.
```

<a id="sym-2034655"></a>

## libyuv::YUY2ToI422

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 215 · prototype

```
LIBYUV_API int libyuv::YUY2ToI422(const uint8_t * src_yuy2,int src_stride_yuy2,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_u,int dst_stride_u,uint8_t * dst_v,int dst_stride_v,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034656"></a>

## libyuv::UYVYToI422

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 228 · prototype

```
LIBYUV_API int libyuv::UYVYToI422(const uint8_t * src_uyvy,int src_stride_uyvy,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_u,int dst_stride_u,uint8_t * dst_v,int dst_stride_v,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034657"></a>

## libyuv::YUY2ToNV12

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 240 · prototype

```
LIBYUV_API int libyuv::YUY2ToNV12(const uint8_t * src_yuy2,int src_stride_yuy2,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_uv,int dst_stride_uv,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034658"></a>

## libyuv::UYVYToNV12

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 250 · prototype

```
LIBYUV_API int libyuv::UYVYToNV12(const uint8_t * src_uyvy,int src_stride_uyvy,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_uv,int dst_stride_uv,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034659"></a>

## libyuv::NV21ToNV12

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 261 · prototype

```
LIBYUV_API int libyuv::NV21ToNV12(const uint8_t * src_y,int src_stride_y,const uint8_t * src_vu,int src_stride_vu,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_uv,int dst_stride_uv,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034660"></a>

## libyuv::YUY2ToY

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 273 · prototype

```
LIBYUV_API int libyuv::YUY2ToY(const uint8_t * src_yuy2,int src_stride_yuy2,uint8_t * dst_y,int dst_stride_y,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034661"></a>

## libyuv::I420ToI400

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 282 · prototype

```
LIBYUV_API int libyuv::I420ToI400(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_y,int dst_stride_y,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034662"></a>

## libyuv::I420Mirror

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 299 · prototype

```
LIBYUV_API int libyuv::I420Mirror(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_u,int dst_stride_u,uint8_t * dst_v,int dst_stride_v,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034663"></a>

## libyuv::I400Mirror

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 320 · prototype

```
LIBYUV_API int libyuv::I400Mirror(const uint8_t * src_y,int src_stride_y,uint8_t * dst_y,int dst_stride_y,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034664"></a>

## libyuv::NV12Mirror

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 332 · prototype

```
LIBYUV_API int libyuv::NV12Mirror(const uint8_t * src_y,int src_stride_y,const uint8_t * src_uv,int src_stride_uv,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_uv,int dst_stride_uv,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034665"></a>

## libyuv::ARGBMirror

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 348 · prototype

```
LIBYUV_API int libyuv::ARGBMirror(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_argb,int dst_stride_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034666"></a>

## libyuv::RGB24Mirror

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 360 · prototype

```
LIBYUV_API int libyuv::RGB24Mirror(const uint8_t * src_rgb24,int src_stride_rgb24,uint8_t * dst_rgb24,int dst_stride_rgb24,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034667"></a>

## libyuv::MirrorPlane

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 369 · prototype

```
LIBYUV_API void libyuv::MirrorPlane(const uint8_t * src_y,int src_stride_y,uint8_t * dst_y,int dst_stride_y,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034668"></a>

## libyuv::MirrorUVPlane

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 378 · prototype

```
LIBYUV_API void libyuv::MirrorUVPlane(const uint8_t * src_uv,int src_stride_uv,uint8_t * dst_uv,int dst_stride_uv,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034669"></a>

## libyuv::RAWToRGB24

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 389 · prototype

```
LIBYUV_API int libyuv::RAWToRGB24(const uint8_t * src_raw,int src_stride_raw,uint8_t * dst_rgb24,int dst_stride_rgb24,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034670"></a>

## libyuv::I420Rect

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 398 · prototype

```
LIBYUV_API int libyuv::I420Rect(uint8_t * dst_y,int dst_stride_y,uint8_t * dst_u,int dst_stride_u,uint8_t * dst_v,int dst_stride_v,int x,int y,int width,int height,int value_y,int value_u,int value_v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034671"></a>

## libyuv::ARGBRect

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 414 · prototype

```
LIBYUV_API int libyuv::ARGBRect(uint8_t * dst_argb,int dst_stride_argb,int dst_x,int dst_y,int width,int height,uint32_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034672"></a>

## libyuv::ARGBGrayTo

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 424 · prototype

```
LIBYUV_API int libyuv::ARGBGrayTo(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_argb,int dst_stride_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034673"></a>

## libyuv::ARGBGray

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 433 · prototype

```
LIBYUV_API int libyuv::ARGBGray(uint8_t * dst_argb,int dst_stride_argb,int dst_x,int dst_y,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034674"></a>

## libyuv::ARGBSepia

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 442 · prototype

```
LIBYUV_API int libyuv::ARGBSepia(uint8_t * dst_argb,int dst_stride_argb,int dst_x,int dst_y,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034675"></a>

## libyuv::ARGBColorMatrix

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 456 · prototype

```
LIBYUV_API int libyuv::ARGBColorMatrix(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_argb,int dst_stride_argb,const int8_t * matrix_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034676"></a>

## libyuv::RGBColorMatrix

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 471 · prototype

```
LIBYUV_API int libyuv::RGBColorMatrix(uint8_t * dst_argb,int dst_stride_argb,const int8_t * matrix_rgb,int dst_x,int dst_y,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034677"></a>

## libyuv::ARGBColorTable

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 482 · prototype

```
LIBYUV_API int libyuv::ARGBColorTable(uint8_t * dst_argb,int dst_stride_argb,const uint8_t * table_argb,int dst_x,int dst_y,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034678"></a>

## libyuv::RGBColorTable

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 493 · prototype

```
LIBYUV_API int libyuv::RGBColorTable(uint8_t * dst_argb,int dst_stride_argb,const uint8_t * table_argb,int dst_x,int dst_y,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034679"></a>

## libyuv::ARGBLumaColorTable

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 505 · prototype

```
LIBYUV_API int libyuv::ARGBLumaColorTable(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_argb,int dst_stride_argb,const uint8_t * luma,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034680"></a>

## libyuv::ARGBPolynomial

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 522 · prototype

```
LIBYUV_API int libyuv::ARGBPolynomial(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_argb,int dst_stride_argb,const float * poly,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034681"></a>

## libyuv::HalfFloatPlane

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 533 · prototype

```
LIBYUV_API int libyuv::HalfFloatPlane(const uint16_t * src_y,int src_stride_y,uint16_t * dst_y,int dst_stride_y,float scale,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034682"></a>

## libyuv::ByteToFloat

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 543 · prototype

```
LIBYUV_API int libyuv::ByteToFloat(const uint8_t * src_y,float * dst_y,float scale,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034683"></a>

## libyuv::ARGBQuantize

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 550 · prototype

```
LIBYUV_API int libyuv::ARGBQuantize(uint8_t * dst_argb,int dst_stride_argb,int scale,int interval_size,int interval_offset,int dst_x,int dst_y,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034684"></a>

## libyuv::ARGBCopy

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 562 · prototype

```
LIBYUV_API int libyuv::ARGBCopy(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_argb,int dst_stride_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034685"></a>

## libyuv::ARGBCopyAlpha

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 571 · prototype

```
LIBYUV_API int libyuv::ARGBCopyAlpha(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_argb,int dst_stride_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034686"></a>

## libyuv::ARGBExtractAlpha

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 580 · prototype

```
LIBYUV_API int libyuv::ARGBExtractAlpha(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_a,int dst_stride_a,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034687"></a>

## libyuv::ARGBCopyYToAlpha

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 589 · prototype

```
LIBYUV_API int libyuv::ARGBCopyYToAlpha(const uint8_t * src_y,int src_stride_y,uint8_t * dst_argb,int dst_stride_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034688"></a>

## libyuv::GetARGBBlend

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 603 · prototype

```
LIBYUV_API ARGBBlendRow libyuv::GetARGBBlend()
```

Реализация для этой записи пока не установлена.

<a id="sym-2034689"></a>

## libyuv::ARGBBlend

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 609 · prototype

```
LIBYUV_API int libyuv::ARGBBlend(const uint8_t * src_argb0,int src_stride_argb0,const uint8_t * src_argb1,int src_stride_argb1,uint8_t * dst_argb,int dst_stride_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034690"></a>

## libyuv::BlendPlane

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 621 · prototype

```
LIBYUV_API int libyuv::BlendPlane(const uint8_t * src_y0,int src_stride_y0,const uint8_t * src_y1,int src_stride_y1,const uint8_t * alpha,int alpha_stride,uint8_t * dst_y,int dst_stride_y,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034691"></a>

## libyuv::I420Blend

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 636 · prototype

```
LIBYUV_API int libyuv::I420Blend(const uint8_t * src_y0,int src_stride_y0,const uint8_t * src_u0,int src_stride_u0,const uint8_t * src_v0,int src_stride_v0,const uint8_t * src_y1,int src_stride_y1,const uint8_t * src_u1,int src_stride_u1,const uint8_t * src_v1,int src_stride_v1,const uint8_t * alpha,int alpha_stride,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_u,int dst_stride_u,uint8_t * dst_v,int dst_stride_v,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034692"></a>

## libyuv::ARGBMultiply

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 661 · prototype

```
LIBYUV_API int libyuv::ARGBMultiply(const uint8_t * src_argb0,int src_stride_argb0,const uint8_t * src_argb1,int src_stride_argb1,uint8_t * dst_argb,int dst_stride_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034693"></a>

## libyuv::ARGBAdd

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 672 · prototype

```
LIBYUV_API int libyuv::ARGBAdd(const uint8_t * src_argb0,int src_stride_argb0,const uint8_t * src_argb1,int src_stride_argb1,uint8_t * dst_argb,int dst_stride_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034694"></a>

## libyuv::ARGBSubtract

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 683 · prototype

```
LIBYUV_API int libyuv::ARGBSubtract(const uint8_t * src_argb0,int src_stride_argb0,const uint8_t * src_argb1,int src_stride_argb1,uint8_t * dst_argb,int dst_stride_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034695"></a>

## libyuv::I422ToYUY2

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 694 · prototype

```
LIBYUV_API int libyuv::I422ToYUY2(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_yuy2,int dst_stride_yuy2,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034696"></a>

## libyuv::I422ToUYVY

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 707 · prototype

```
LIBYUV_API int libyuv::I422ToUYVY(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_uyvy,int dst_stride_uyvy,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034697"></a>

## libyuv::ARGBAttenuate

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 720 · prototype

```
LIBYUV_API int libyuv::ARGBAttenuate(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_argb,int dst_stride_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034698"></a>

## libyuv::ARGBUnattenuate

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 729 · prototype

```
LIBYUV_API int libyuv::ARGBUnattenuate(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_argb,int dst_stride_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034699"></a>

## libyuv::ARGBComputeCumulativeSum

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 740 · prototype

```
LIBYUV_API int libyuv::ARGBComputeCumulativeSum(const uint8_t * src_argb,int src_stride_argb,int32_t * dst_cumsum,int dst_stride32_cumsum,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034700"></a>

## libyuv::ARGBBlur

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 754 · prototype

```
LIBYUV_API int libyuv::ARGBBlur(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_argb,int dst_stride_argb,int32_t * dst_cumsum,int dst_stride32_cumsum,int width,int height,int radius)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034701"></a>

## libyuv::GaussPlane_F32

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 770 · prototype

```
LIBYUV_API int libyuv::GaussPlane_F32(const float * src,int src_stride,float * dst,int dst_stride,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034702"></a>

## libyuv::ARGBShade

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 779 · prototype

```
LIBYUV_API int libyuv::ARGBShade(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_argb,int dst_stride_argb,int width,int height,uint32_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034703"></a>

## libyuv::InterpolatePlane

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 792 · prototype

```
LIBYUV_API int libyuv::InterpolatePlane(const uint8_t * src0,int src_stride0,const uint8_t * src1,int src_stride1,uint8_t * dst,int dst_stride,int width,int height,int interpolation)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034704"></a>

## libyuv::ARGBInterpolate

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 805 · prototype

```
LIBYUV_API int libyuv::ARGBInterpolate(const uint8_t * src_argb0,int src_stride_argb0,const uint8_t * src_argb1,int src_stride_argb1,uint8_t * dst_argb,int dst_stride_argb,int width,int height,int interpolation)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034705"></a>

## libyuv::I420Interpolate

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 819 · prototype

```
LIBYUV_API int libyuv::I420Interpolate(const uint8_t * src0_y,int src0_stride_y,const uint8_t * src0_u,int src0_stride_u,const uint8_t * src0_v,int src0_stride_v,const uint8_t * src1_y,int src1_stride_y,const uint8_t * src1_u,int src1_stride_u,const uint8_t * src1_v,int src1_stride_v,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_u,int dst_stride_u,uint8_t * dst_v,int dst_stride_v,int width,int height,int interpolation)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034706"></a>

## libyuv::ARGBAffineRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 844 · prototype

```
LIBYUV_API void libyuv::ARGBAffineRow_C(const uint8_t * src_argb,int src_argb_stride,uint8_t * dst_argb,const float * uv_dudv,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034707"></a>

## libyuv::ARGBAffineRow_SSE2

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 851 · prototype

```
LIBYUV_API void libyuv::ARGBAffineRow_SSE2(const uint8_t * src_argb,int src_argb_stride,uint8_t * dst_argb,const float * uv_dudv,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034708"></a>

## libyuv::ARGBShuffle

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 860 · prototype

```
LIBYUV_API int libyuv::ARGBShuffle(const uint8_t * src_bgra,int src_stride_bgra,uint8_t * dst_argb,int dst_stride_argb,const uint8_t * shuffler,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034709"></a>

## libyuv::ARGBSobelToPlane

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 870 · prototype

```
LIBYUV_API int libyuv::ARGBSobelToPlane(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_y,int dst_stride_y,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034710"></a>

## libyuv::ARGBSobel

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 879 · prototype

```
LIBYUV_API int libyuv::ARGBSobel(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_argb,int dst_stride_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034711"></a>

## libyuv::ARGBSobelXY

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/planar_functions.h, строка 888 · prototype

```
LIBYUV_API int libyuv::ARGBSobelXY(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_argb,int dst_stride_argb,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034712"></a>

## libyuv::I420Rotate

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/rotate.h, строка 36 · prototype

```
LIBYUV_API int libyuv::I420Rotate(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_u,int dst_stride_u,uint8_t * dst_v,int dst_stride_v,int width,int height,enum RotationMode mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034713"></a>

## libyuv::I444Rotate

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/rotate.h, строка 54 · prototype

```
LIBYUV_API int libyuv::I444Rotate(const uint8_t * src_y,int src_stride_y,const uint8_t * src_u,int src_stride_u,const uint8_t * src_v,int src_stride_v,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_u,int dst_stride_u,uint8_t * dst_v,int dst_stride_v,int width,int height,enum RotationMode mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034714"></a>

## libyuv::NV12ToI420Rotate

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/rotate.h, строка 72 · prototype

```
LIBYUV_API int libyuv::NV12ToI420Rotate(const uint8_t * src_y,int src_stride_y,const uint8_t * src_uv,int src_stride_uv,uint8_t * dst_y,int dst_stride_y,uint8_t * dst_u,int dst_stride_u,uint8_t * dst_v,int dst_stride_v,int width,int height,enum RotationMode mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034715"></a>

## libyuv::RotatePlane

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/rotate.h, строка 88 · prototype

```
LIBYUV_API int libyuv::RotatePlane(const uint8_t * src,int src_stride,uint8_t * dst,int dst_stride,int width,int height,enum RotationMode mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034716"></a>

## libyuv::RotatePlane90

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/rotate.h, строка 98 · prototype

```
LIBYUV_API void libyuv::RotatePlane90(const uint8_t * src,int src_stride,uint8_t * dst,int dst_stride,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034717"></a>

## libyuv::RotatePlane180

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/rotate.h, строка 106 · prototype

```
LIBYUV_API void libyuv::RotatePlane180(const uint8_t * src,int src_stride,uint8_t * dst,int dst_stride,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034718"></a>

## libyuv::RotatePlane270

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/rotate.h, строка 114 · prototype

```
LIBYUV_API void libyuv::RotatePlane270(const uint8_t * src,int src_stride,uint8_t * dst,int dst_stride,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034719"></a>

## libyuv::RotateUV90

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/rotate.h, строка 126 · prototype

```
LIBYUV_API void libyuv::RotateUV90(const uint8_t * src,int src_stride,uint8_t * dst_a,int dst_stride_a,uint8_t * dst_b,int dst_stride_b,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034720"></a>

## libyuv::RotateUV180

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/rotate.h, строка 136 · prototype

```
LIBYUV_API void libyuv::RotateUV180(const uint8_t * src,int src_stride,uint8_t * dst_a,int dst_stride_a,uint8_t * dst_b,int dst_stride_b,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034721"></a>

## libyuv::RotateUV270

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/rotate.h, строка 146 · prototype

```
LIBYUV_API void libyuv::RotateUV270(const uint8_t * src,int src_stride,uint8_t * dst_a,int dst_stride_a,uint8_t * dst_b,int dst_stride_b,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034722"></a>

## libyuv::TransposePlane

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/rotate.h, строка 160 · prototype

```
LIBYUV_API void libyuv::TransposePlane(const uint8_t * src,int src_stride,uint8_t * dst,int dst_stride,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034723"></a>

## libyuv::TransposeUV

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/rotate.h, строка 168 · prototype

```
LIBYUV_API void libyuv::TransposeUV(const uint8_t * src,int src_stride,uint8_t * dst_a,int dst_stride_a,uint8_t * dst_b,int dst_stride_b,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034724"></a>

## libyuv::ARGBRotate

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/rotate_argb.h, строка 24 · prototype

```
LIBYUV_API int libyuv::ARGBRotate(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_argb,int dst_stride_argb,int src_width,int src_height,enum RotationMode mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034725"></a>

## libyuv::TransposeWxH_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/rotate_row.h, строка 68 · prototype

```
void libyuv::TransposeWxH_C(const uint8_t * src,int src_stride,uint8_t * dst,int dst_stride,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034726"></a>

## libyuv::TransposeWx8_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/rotate_row.h, строка 75 · prototype

```
void libyuv::TransposeWx8_C(const uint8_t * src,int src_stride,uint8_t * dst,int dst_stride,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034727"></a>

## libyuv::TransposeWx16_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/rotate_row.h, строка 80 · prototype

```
void libyuv::TransposeWx16_C(const uint8_t * src,int src_stride,uint8_t * dst,int dst_stride,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034728"></a>

## libyuv::TransposeWx8_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/rotate_row.h, строка 85 · prototype

```
void libyuv::TransposeWx8_NEON(const uint8_t * src,int src_stride,uint8_t * dst,int dst_stride,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034729"></a>

## libyuv::TransposeWx8_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/rotate_row.h, строка 90 · prototype

```
void libyuv::TransposeWx8_SSSE3(const uint8_t * src,int src_stride,uint8_t * dst,int dst_stride,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034730"></a>

## libyuv::TransposeWx8_MMI

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/rotate_row.h, строка 95 · prototype

```
void libyuv::TransposeWx8_MMI(const uint8_t * src,int src_stride,uint8_t * dst,int dst_stride,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034731"></a>

## libyuv::TransposeWx8_Fast_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/rotate_row.h, строка 100 · prototype

```
void libyuv::TransposeWx8_Fast_SSSE3(const uint8_t * src,int src_stride,uint8_t * dst,int dst_stride,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034732"></a>

## libyuv::TransposeWx16_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/rotate_row.h, строка 105 · prototype

```
void libyuv::TransposeWx16_MSA(const uint8_t * src,int src_stride,uint8_t * dst,int dst_stride,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034733"></a>

## libyuv::TransposeWx8_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/rotate_row.h, строка 111 · prototype

```
void libyuv::TransposeWx8_Any_NEON(const uint8_t * src,int src_stride,uint8_t * dst,int dst_stride,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034734"></a>

## libyuv::TransposeWx8_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/rotate_row.h, строка 116 · prototype

```
void libyuv::TransposeWx8_Any_SSSE3(const uint8_t * src,int src_stride,uint8_t * dst,int dst_stride,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034735"></a>

## libyuv::TransposeWx8_Any_MMI

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/rotate_row.h, строка 121 · prototype

```
void libyuv::TransposeWx8_Any_MMI(const uint8_t * src,int src_stride,uint8_t * dst,int dst_stride,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034736"></a>

## libyuv::TransposeWx8_Fast_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/rotate_row.h, строка 126 · prototype

```
void libyuv::TransposeWx8_Fast_Any_SSSE3(const uint8_t * src,int src_stride,uint8_t * dst,int dst_stride,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034737"></a>

## libyuv::TransposeWx16_Any_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/rotate_row.h, строка 131 · prototype

```
void libyuv::TransposeWx16_Any_MSA(const uint8_t * src,int src_stride,uint8_t * dst,int dst_stride,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034738"></a>

## libyuv::TransposeUVWxH_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/rotate_row.h, строка 137 · prototype

```
void libyuv::TransposeUVWxH_C(const uint8_t * src,int src_stride,uint8_t * dst_a,int dst_stride_a,uint8_t * dst_b,int dst_stride_b,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034739"></a>

## libyuv::TransposeUVWx8_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/rotate_row.h, строка 146 · prototype

```
void libyuv::TransposeUVWx8_C(const uint8_t * src,int src_stride,uint8_t * dst_a,int dst_stride_a,uint8_t * dst_b,int dst_stride_b,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034740"></a>

## libyuv::TransposeUVWx16_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/rotate_row.h, строка 153 · prototype

```
void libyuv::TransposeUVWx16_C(const uint8_t * src,int src_stride,uint8_t * dst_a,int dst_stride_a,uint8_t * dst_b,int dst_stride_b,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034741"></a>

## libyuv::TransposeUVWx8_SSE2

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/rotate_row.h, строка 160 · prototype

```
void libyuv::TransposeUVWx8_SSE2(const uint8_t * src,int src_stride,uint8_t * dst_a,int dst_stride_a,uint8_t * dst_b,int dst_stride_b,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034742"></a>

## libyuv::TransposeUVWx8_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/rotate_row.h, строка 167 · prototype

```
void libyuv::TransposeUVWx8_NEON(const uint8_t * src,int src_stride,uint8_t * dst_a,int dst_stride_a,uint8_t * dst_b,int dst_stride_b,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034743"></a>

## libyuv::TransposeUVWx8_MMI

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/rotate_row.h, строка 174 · prototype

```
void libyuv::TransposeUVWx8_MMI(const uint8_t * src,int src_stride,uint8_t * dst_a,int dst_stride_a,uint8_t * dst_b,int dst_stride_b,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034744"></a>

## libyuv::TransposeUVWx16_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/rotate_row.h, строка 181 · prototype

```
void libyuv::TransposeUVWx16_MSA(const uint8_t * src,int src_stride,uint8_t * dst_a,int dst_stride_a,uint8_t * dst_b,int dst_stride_b,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034745"></a>

## libyuv::TransposeUVWx8_Any_SSE2

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/rotate_row.h, строка 189 · prototype

```
void libyuv::TransposeUVWx8_Any_SSE2(const uint8_t * src,int src_stride,uint8_t * dst_a,int dst_stride_a,uint8_t * dst_b,int dst_stride_b,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034746"></a>

## libyuv::TransposeUVWx8_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/rotate_row.h, строка 196 · prototype

```
void libyuv::TransposeUVWx8_Any_NEON(const uint8_t * src,int src_stride,uint8_t * dst_a,int dst_stride_a,uint8_t * dst_b,int dst_stride_b,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034747"></a>

## libyuv::TransposeUVWx8_Any_MMI

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/rotate_row.h, строка 203 · prototype

```
void libyuv::TransposeUVWx8_Any_MMI(const uint8_t * src,int src_stride,uint8_t * dst_a,int dst_stride_a,uint8_t * dst_b,int dst_stride_b,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034748"></a>

## libyuv::TransposeUVWx16_Any_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/rotate_row.h, строка 210 · prototype

```
void libyuv::TransposeUVWx16_Any_MSA(const uint8_t * src,int src_stride,uint8_t * dst_a,int dst_stride_a,uint8_t * dst_b,int dst_stride_b,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034749"></a>

## libyuv::I444ToARGBRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 786 · prototype

```
void libyuv::I444ToARGBRow_NEON(const uint8_t * src_y,const uint8_t * src_u,const uint8_t * src_v,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034750"></a>

## libyuv::I422ToARGBRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 792 · prototype

```
void libyuv::I422ToARGBRow_NEON(const uint8_t * src_y,const uint8_t * src_u,const uint8_t * src_v,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034751"></a>

## libyuv::I422AlphaToARGBRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 798 · prototype

```
void libyuv::I422AlphaToARGBRow_NEON(const uint8_t * src_y,const uint8_t * src_u,const uint8_t * src_v,const uint8_t * src_a,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034752"></a>

## libyuv::I422ToARGBRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 805 · prototype

```
void libyuv::I422ToARGBRow_NEON(const uint8_t * src_y,const uint8_t * src_u,const uint8_t * src_v,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034753"></a>

## libyuv::I422ToRGBARow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 811 · prototype

```
void libyuv::I422ToRGBARow_NEON(const uint8_t * src_y,const uint8_t * src_u,const uint8_t * src_v,uint8_t * dst_rgba,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034754"></a>

## libyuv::I422ToRGB24Row_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 817 · prototype

```
void libyuv::I422ToRGB24Row_NEON(const uint8_t * src_y,const uint8_t * src_u,const uint8_t * src_v,uint8_t * dst_rgb24,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034755"></a>

## libyuv::I422ToRGB565Row_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 823 · prototype

```
void libyuv::I422ToRGB565Row_NEON(const uint8_t * src_y,const uint8_t * src_u,const uint8_t * src_v,uint8_t * dst_rgb565,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034756"></a>

## libyuv::I422ToARGB1555Row_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 829 · prototype

```
void libyuv::I422ToARGB1555Row_NEON(const uint8_t * src_y,const uint8_t * src_u,const uint8_t * src_v,uint8_t * dst_argb1555,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034757"></a>

## libyuv::I422ToARGB4444Row_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 835 · prototype

```
void libyuv::I422ToARGB4444Row_NEON(const uint8_t * src_y,const uint8_t * src_u,const uint8_t * src_v,uint8_t * dst_argb4444,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034758"></a>

## libyuv::NV12ToARGBRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 841 · prototype

```
void libyuv::NV12ToARGBRow_NEON(const uint8_t * src_y,const uint8_t * src_uv,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034759"></a>

## libyuv::NV12ToRGB565Row_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 846 · prototype

```
void libyuv::NV12ToRGB565Row_NEON(const uint8_t * src_y,const uint8_t * src_uv,uint8_t * dst_rgb565,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034760"></a>

## libyuv::NV21ToARGBRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 851 · prototype

```
void libyuv::NV21ToARGBRow_NEON(const uint8_t * src_y,const uint8_t * src_vu,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034761"></a>

## libyuv::NV12ToRGB24Row_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 856 · prototype

```
void libyuv::NV12ToRGB24Row_NEON(const uint8_t * src_y,const uint8_t * src_uv,uint8_t * dst_rgb24,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034762"></a>

## libyuv::NV21ToRGB24Row_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 861 · prototype

```
void libyuv::NV21ToRGB24Row_NEON(const uint8_t * src_y,const uint8_t * src_vu,uint8_t * dst_rgb24,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034763"></a>

## libyuv::NV21ToYUV24Row_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 866 · prototype

```
void libyuv::NV21ToYUV24Row_NEON(const uint8_t * src_y,const uint8_t * src_vu,uint8_t * dst_yuv24,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034764"></a>

## libyuv::YUY2ToARGBRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 870 · prototype

```
void libyuv::YUY2ToARGBRow_NEON(const uint8_t * src_yuy2,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034765"></a>

## libyuv::UYVYToARGBRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 874 · prototype

```
void libyuv::UYVYToARGBRow_NEON(const uint8_t * src_uyvy,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034766"></a>

## libyuv::I444ToARGBRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 878 · prototype

```
void libyuv::I444ToARGBRow_MSA(const uint8_t * src_y,const uint8_t * src_u,const uint8_t * src_v,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034767"></a>

## libyuv::I444ToARGBRow_MMI

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 884 · prototype

```
void libyuv::I444ToARGBRow_MMI(const uint8_t * src_y,const uint8_t * src_u,const uint8_t * src_v,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034768"></a>

## libyuv::I422ToARGBRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 891 · prototype

```
void libyuv::I422ToARGBRow_MSA(const uint8_t * src_y,const uint8_t * src_u,const uint8_t * src_v,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034769"></a>

## libyuv::I422ToRGBARow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 897 · prototype

```
void libyuv::I422ToRGBARow_MSA(const uint8_t * src_y,const uint8_t * src_u,const uint8_t * src_v,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034770"></a>

## libyuv::I422ToARGBRow_MMI

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 903 · prototype

```
void libyuv::I422ToARGBRow_MMI(const uint8_t * src_y,const uint8_t * src_u,const uint8_t * src_v,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034771"></a>

## libyuv::I422AlphaToARGBRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 909 · prototype

```
void libyuv::I422AlphaToARGBRow_MSA(const uint8_t * src_y,const uint8_t * src_u,const uint8_t * src_v,const uint8_t * src_a,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034772"></a>

## libyuv::I422ToRGB24Row_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 916 · prototype

```
void libyuv::I422ToRGB24Row_MSA(const uint8_t * src_y,const uint8_t * src_u,const uint8_t * src_v,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034773"></a>

## libyuv::I422ToRGB565Row_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 922 · prototype

```
void libyuv::I422ToRGB565Row_MSA(const uint8_t * src_y,const uint8_t * src_u,const uint8_t * src_v,uint8_t * dst_rgb565,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034774"></a>

## libyuv::I422ToARGB4444Row_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 928 · prototype

```
void libyuv::I422ToARGB4444Row_MSA(const uint8_t * src_y,const uint8_t * src_u,const uint8_t * src_v,uint8_t * dst_argb4444,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034775"></a>

## libyuv::I422ToARGB1555Row_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 934 · prototype

```
void libyuv::I422ToARGB1555Row_MSA(const uint8_t * src_y,const uint8_t * src_u,const uint8_t * src_v,uint8_t * dst_argb1555,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034776"></a>

## libyuv::NV12ToARGBRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 940 · prototype

```
void libyuv::NV12ToARGBRow_MSA(const uint8_t * src_y,const uint8_t * src_uv,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034777"></a>

## libyuv::NV12ToRGB565Row_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 945 · prototype

```
void libyuv::NV12ToRGB565Row_MSA(const uint8_t * src_y,const uint8_t * src_uv,uint8_t * dst_rgb565,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034778"></a>

## libyuv::NV21ToARGBRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 950 · prototype

```
void libyuv::NV21ToARGBRow_MSA(const uint8_t * src_y,const uint8_t * src_vu,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034779"></a>

## libyuv::YUY2ToARGBRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 955 · prototype

```
void libyuv::YUY2ToARGBRow_MSA(const uint8_t * src_yuy2,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034780"></a>

## libyuv::UYVYToARGBRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 959 · prototype

```
void libyuv::UYVYToARGBRow_MSA(const uint8_t * src_uyvy,uint8_t * dst_argb,const struct YuvConstants * yuvconstants,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034781"></a>

## libyuv::ARGBToYRow_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 964 · prototype

```
void libyuv::ARGBToYRow_AVX2(const uint8_t * src_argb,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034782"></a>

## libyuv::ARGBToYRow_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 965 · prototype

```
void libyuv::ARGBToYRow_Any_AVX2(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034783"></a>

## libyuv::ABGRToYRow_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 966 · prototype

```
void libyuv::ABGRToYRow_AVX2(const uint8_t * src_abgr,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034784"></a>

## libyuv::ABGRToYRow_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 967 · prototype

```
void libyuv::ABGRToYRow_Any_AVX2(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034785"></a>

## libyuv::ARGBToYRow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 968 · prototype

```
void libyuv::ARGBToYRow_SSSE3(const uint8_t * src_argb,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034786"></a>

## libyuv::ARGBToYJRow_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 969 · prototype

```
void libyuv::ARGBToYJRow_AVX2(const uint8_t * src_argb,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034787"></a>

## libyuv::ARGBToYJRow_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 970 · prototype

```
void libyuv::ARGBToYJRow_Any_AVX2(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034788"></a>

## libyuv::ARGBToYJRow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 971 · prototype

```
void libyuv::ARGBToYJRow_SSSE3(const uint8_t * src_argb,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034789"></a>

## libyuv::RGBAToYJRow_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 972 · prototype

```
void libyuv::RGBAToYJRow_AVX2(const uint8_t * src_rgba,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034790"></a>

## libyuv::RGBAToYJRow_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 973 · prototype

```
void libyuv::RGBAToYJRow_Any_AVX2(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034791"></a>

## libyuv::RGBAToYJRow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 974 · prototype

```
void libyuv::RGBAToYJRow_SSSE3(const uint8_t * src_rgba,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034792"></a>

## libyuv::BGRAToYRow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 975 · prototype

```
void libyuv::BGRAToYRow_SSSE3(const uint8_t * src_bgra,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034793"></a>

## libyuv::ABGRToYRow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 976 · prototype

```
void libyuv::ABGRToYRow_SSSE3(const uint8_t * src_abgr,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034794"></a>

## libyuv::RGBAToYRow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 977 · prototype

```
void libyuv::RGBAToYRow_SSSE3(const uint8_t * src_rgba,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034795"></a>

## libyuv::RGB24ToYRow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 978 · prototype

```
void libyuv::RGB24ToYRow_SSSE3(const uint8_t * src_rgb24,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034796"></a>

## libyuv::RGB24ToYJRow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 979 · prototype

```
void libyuv::RGB24ToYJRow_SSSE3(const uint8_t * src_rgb24,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034797"></a>

## libyuv::RAWToYRow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 980 · prototype

```
void libyuv::RAWToYRow_SSSE3(const uint8_t * src_raw,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034798"></a>

## libyuv::RAWToYJRow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 981 · prototype

```
void libyuv::RAWToYJRow_SSSE3(const uint8_t * src_raw,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034799"></a>

## libyuv::RGB24ToYJRow_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 982 · prototype

```
void libyuv::RGB24ToYJRow_AVX2(const uint8_t * src_rgb24,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034800"></a>

## libyuv::RAWToYJRow_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 983 · prototype

```
void libyuv::RAWToYJRow_AVX2(const uint8_t * src_raw,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034801"></a>

## libyuv::ARGBToYRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 984 · prototype

```
void libyuv::ARGBToYRow_NEON(const uint8_t * src_argb,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034802"></a>

## libyuv::ARGBToYJRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 985 · prototype

```
void libyuv::ARGBToYJRow_NEON(const uint8_t * src_argb,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034803"></a>

## libyuv::RGBAToYJRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 986 · prototype

```
void libyuv::RGBAToYJRow_NEON(const uint8_t * src_rgba,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034804"></a>

## libyuv::ARGBToYRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 987 · prototype

```
void libyuv::ARGBToYRow_MSA(const uint8_t * src_argb0,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034805"></a>

## libyuv::ARGBToYJRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 988 · prototype

```
void libyuv::ARGBToYJRow_MSA(const uint8_t * src_argb0,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034806"></a>

## libyuv::ARGBToYRow_MMI

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 989 · prototype

```
void libyuv::ARGBToYRow_MMI(const uint8_t * src_argb0,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034807"></a>

## libyuv::ARGBToYJRow_MMI

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 990 · prototype

```
void libyuv::ARGBToYJRow_MMI(const uint8_t * src_argb0,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034808"></a>

## libyuv::ARGBToUV444Row_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 991 · prototype

```
void libyuv::ARGBToUV444Row_NEON(const uint8_t * src_argb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034809"></a>

## libyuv::ARGBToUVRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 995 · prototype

```
void libyuv::ARGBToUVRow_NEON(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034810"></a>

## libyuv::ARGBToUV444Row_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1000 · prototype

```
void libyuv::ARGBToUV444Row_MSA(const uint8_t * src_argb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034811"></a>

## libyuv::ARGBToUVRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1004 · prototype

```
void libyuv::ARGBToUVRow_MSA(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034812"></a>

## libyuv::ARGBToUV444Row_MMI

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1009 · prototype

```
void libyuv::ARGBToUV444Row_MMI(const uint8_t * src_argb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034813"></a>

## libyuv::ARGBToUVRow_MMI

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1013 · prototype

```
void libyuv::ARGBToUVRow_MMI(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034814"></a>

## libyuv::ARGBToUVJRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1018 · prototype

```
void libyuv::ARGBToUVJRow_NEON(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034815"></a>

## libyuv::BGRAToUVRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1023 · prototype

```
void libyuv::BGRAToUVRow_NEON(const uint8_t * src_bgra,int src_stride_bgra,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034816"></a>

## libyuv::ABGRToUVRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1028 · prototype

```
void libyuv::ABGRToUVRow_NEON(const uint8_t * src_abgr,int src_stride_abgr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034817"></a>

## libyuv::RGBAToUVRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1033 · prototype

```
void libyuv::RGBAToUVRow_NEON(const uint8_t * src_rgba,int src_stride_rgba,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034818"></a>

## libyuv::RGB24ToUVRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1038 · prototype

```
void libyuv::RGB24ToUVRow_NEON(const uint8_t * src_rgb24,int src_stride_rgb24,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034819"></a>

## libyuv::RAWToUVRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1043 · prototype

```
void libyuv::RAWToUVRow_NEON(const uint8_t * src_raw,int src_stride_raw,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034820"></a>

## libyuv::RGB565ToUVRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1048 · prototype

```
void libyuv::RGB565ToUVRow_NEON(const uint8_t * src_rgb565,int src_stride_rgb565,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034821"></a>

## libyuv::ARGB1555ToUVRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1053 · prototype

```
void libyuv::ARGB1555ToUVRow_NEON(const uint8_t * src_argb1555,int src_stride_argb1555,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034822"></a>

## libyuv::ARGB4444ToUVRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1058 · prototype

```
void libyuv::ARGB4444ToUVRow_NEON(const uint8_t * src_argb4444,int src_stride_argb4444,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034823"></a>

## libyuv::ARGBToUVJRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1063 · prototype

```
void libyuv::ARGBToUVJRow_MSA(const uint8_t * src_rgb,int src_stride_rgb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034824"></a>

## libyuv::BGRAToUVRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1068 · prototype

```
void libyuv::BGRAToUVRow_MSA(const uint8_t * src_rgb,int src_stride_rgb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034825"></a>

## libyuv::ABGRToUVRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1073 · prototype

```
void libyuv::ABGRToUVRow_MSA(const uint8_t * src_rgb,int src_stride_rgb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034826"></a>

## libyuv::RGBAToUVRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1078 · prototype

```
void libyuv::RGBAToUVRow_MSA(const uint8_t * src_rgb,int src_stride_rgb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034827"></a>

## libyuv::RGB24ToUVRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1083 · prototype

```
void libyuv::RGB24ToUVRow_MSA(const uint8_t * src_rgb,int src_stride_rgb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034828"></a>

## libyuv::RAWToUVRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1088 · prototype

```
void libyuv::RAWToUVRow_MSA(const uint8_t * src_rgb,int src_stride_rgb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034829"></a>

## libyuv::RGB565ToUVRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1093 · prototype

```
void libyuv::RGB565ToUVRow_MSA(const uint8_t * src_rgb565,int src_stride_rgb565,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034830"></a>

## libyuv::ARGB1555ToUVRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1098 · prototype

```
void libyuv::ARGB1555ToUVRow_MSA(const uint8_t * src_argb1555,int src_stride_argb1555,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034831"></a>

## libyuv::ARGBToUVJRow_MMI

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1103 · prototype

```
void libyuv::ARGBToUVJRow_MMI(const uint8_t * src_rgb,int src_stride_rgb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034832"></a>

## libyuv::BGRAToUVRow_MMI

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1108 · prototype

```
void libyuv::BGRAToUVRow_MMI(const uint8_t * src_rgb,int src_stride_rgb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034833"></a>

## libyuv::ABGRToUVRow_MMI

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1113 · prototype

```
void libyuv::ABGRToUVRow_MMI(const uint8_t * src_rgb,int src_stride_rgb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034834"></a>

## libyuv::RGBAToUVRow_MMI

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1118 · prototype

```
void libyuv::RGBAToUVRow_MMI(const uint8_t * src_rgb,int src_stride_rgb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034835"></a>

## libyuv::RGB24ToUVRow_MMI

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1123 · prototype

```
void libyuv::RGB24ToUVRow_MMI(const uint8_t * src_rgb,int src_stride_rgb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034836"></a>

## libyuv::RAWToUVRow_MMI

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1128 · prototype

```
void libyuv::RAWToUVRow_MMI(const uint8_t * src_rgb,int src_stride_rgb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034837"></a>

## libyuv::RGB565ToUVRow_MMI

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1133 · prototype

```
void libyuv::RGB565ToUVRow_MMI(const uint8_t * src_rgb565,int src_stride_rgb565,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034838"></a>

## libyuv::ARGB1555ToUVRow_MMI

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1138 · prototype

```
void libyuv::ARGB1555ToUVRow_MMI(const uint8_t * src_argb1555,int src_stride_argb1555,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034839"></a>

## libyuv::ARGB4444ToUVRow_MMI

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1143 · prototype

```
void libyuv::ARGB4444ToUVRow_MMI(const uint8_t * src_argb4444,int src_stride_argb4444,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034840"></a>

## libyuv::BGRAToYRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1148 · prototype

```
void libyuv::BGRAToYRow_NEON(const uint8_t * src_bgra,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034841"></a>

## libyuv::ABGRToYRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1149 · prototype

```
void libyuv::ABGRToYRow_NEON(const uint8_t * src_abgr,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034842"></a>

## libyuv::RGBAToYRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1150 · prototype

```
void libyuv::RGBAToYRow_NEON(const uint8_t * src_rgba,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034843"></a>

## libyuv::RGB24ToYRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1151 · prototype

```
void libyuv::RGB24ToYRow_NEON(const uint8_t * src_rgb24,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034844"></a>

## libyuv::RGB24ToYJRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1152 · prototype

```
void libyuv::RGB24ToYJRow_NEON(const uint8_t * src_rgb24,uint8_t * dst_yj,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034845"></a>

## libyuv::RAWToYRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1153 · prototype

```
void libyuv::RAWToYRow_NEON(const uint8_t * src_raw,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034846"></a>

## libyuv::RAWToYJRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1154 · prototype

```
void libyuv::RAWToYJRow_NEON(const uint8_t * src_raw,uint8_t * dst_yj,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034847"></a>

## libyuv::RGB565ToYRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1155 · prototype

```
void libyuv::RGB565ToYRow_NEON(const uint8_t * src_rgb565,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034848"></a>

## libyuv::ARGB1555ToYRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1156 · prototype

```
void libyuv::ARGB1555ToYRow_NEON(const uint8_t * src_argb1555,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034849"></a>

## libyuv::ARGB4444ToYRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1159 · prototype

```
void libyuv::ARGB4444ToYRow_NEON(const uint8_t * src_argb4444,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034850"></a>

## libyuv::BGRAToYRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1162 · prototype

```
void libyuv::BGRAToYRow_MSA(const uint8_t * src_argb,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034851"></a>

## libyuv::ABGRToYRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1163 · prototype

```
void libyuv::ABGRToYRow_MSA(const uint8_t * src_argb,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034852"></a>

## libyuv::RGBAToYRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1164 · prototype

```
void libyuv::RGBAToYRow_MSA(const uint8_t * src_argb,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034853"></a>

## libyuv::RGB24ToYRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1165 · prototype

```
void libyuv::RGB24ToYRow_MSA(const uint8_t * src_argb,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034854"></a>

## libyuv::RAWToYRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1166 · prototype

```
void libyuv::RAWToYRow_MSA(const uint8_t * src_argb,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034855"></a>

## libyuv::RGB565ToYRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1167 · prototype

```
void libyuv::RGB565ToYRow_MSA(const uint8_t * src_rgb565,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034856"></a>

## libyuv::ARGB1555ToYRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1168 · prototype

```
void libyuv::ARGB1555ToYRow_MSA(const uint8_t * src_argb1555,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034857"></a>

## libyuv::BGRAToYRow_MMI

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1169 · prototype

```
void libyuv::BGRAToYRow_MMI(const uint8_t * src_argb,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034858"></a>

## libyuv::ABGRToYRow_MMI

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1170 · prototype

```
void libyuv::ABGRToYRow_MMI(const uint8_t * src_argb,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034859"></a>

## libyuv::RGBAToYRow_MMI

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1171 · prototype

```
void libyuv::RGBAToYRow_MMI(const uint8_t * src_argb,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034860"></a>

## libyuv::RGB24ToYRow_MMI

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1172 · prototype

```
void libyuv::RGB24ToYRow_MMI(const uint8_t * src_argb,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034861"></a>

## libyuv::RAWToYRow_MMI

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1173 · prototype

```
void libyuv::RAWToYRow_MMI(const uint8_t * src_argb,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034862"></a>

## libyuv::RGB565ToYRow_MMI

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1174 · prototype

```
void libyuv::RGB565ToYRow_MMI(const uint8_t * src_rgb565,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034863"></a>

## libyuv::ARGB1555ToYRow_MMI

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1175 · prototype

```
void libyuv::ARGB1555ToYRow_MMI(const uint8_t * src_argb1555,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034864"></a>

## libyuv::ARGB4444ToYRow_MMI

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1176 · prototype

```
void libyuv::ARGB4444ToYRow_MMI(const uint8_t * src_argb4444,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034865"></a>

## libyuv::ARGBToYRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1178 · prototype

```
void libyuv::ARGBToYRow_C(const uint8_t * src_argb,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034866"></a>

## libyuv::ARGBToYJRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1179 · prototype

```
void libyuv::ARGBToYJRow_C(const uint8_t * src_argb,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034867"></a>

## libyuv::RGBAToYJRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1180 · prototype

```
void libyuv::RGBAToYJRow_C(const uint8_t * src_argb0,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034868"></a>

## libyuv::BGRAToYRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1181 · prototype

```
void libyuv::BGRAToYRow_C(const uint8_t * src_argb,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034869"></a>

## libyuv::ABGRToYRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1182 · prototype

```
void libyuv::ABGRToYRow_C(const uint8_t * src_argb,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034870"></a>

## libyuv::RGBAToYRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1183 · prototype

```
void libyuv::RGBAToYRow_C(const uint8_t * src_argb,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034871"></a>

## libyuv::RGB24ToYRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1184 · prototype

```
void libyuv::RGB24ToYRow_C(const uint8_t * src_argb,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034872"></a>

## libyuv::RGB24ToYJRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1185 · prototype

```
void libyuv::RGB24ToYJRow_C(const uint8_t * src_argb,uint8_t * dst_yj,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034873"></a>

## libyuv::RAWToYRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1186 · prototype

```
void libyuv::RAWToYRow_C(const uint8_t * src_argb,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034874"></a>

## libyuv::RAWToYJRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1187 · prototype

```
void libyuv::RAWToYJRow_C(const uint8_t * src_argb,uint8_t * dst_yj,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034875"></a>

## libyuv::RGB565ToYRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1188 · prototype

```
void libyuv::RGB565ToYRow_C(const uint8_t * src_rgb565,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034876"></a>

## libyuv::ARGB1555ToYRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1189 · prototype

```
void libyuv::ARGB1555ToYRow_C(const uint8_t * src_argb1555,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034877"></a>

## libyuv::ARGB4444ToYRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1190 · prototype

```
void libyuv::ARGB4444ToYRow_C(const uint8_t * src_argb4444,uint8_t * dst_y,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034878"></a>

## libyuv::ARGBToYRow_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1191 · prototype

```
void libyuv::ARGBToYRow_Any_SSSE3(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034879"></a>

## libyuv::ARGBToYJRow_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1192 · prototype

```
void libyuv::ARGBToYJRow_Any_SSSE3(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034880"></a>

## libyuv::RGBAToYJRow_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1193 · prototype

```
void libyuv::RGBAToYJRow_Any_SSSE3(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034881"></a>

## libyuv::BGRAToYRow_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1194 · prototype

```
void libyuv::BGRAToYRow_Any_SSSE3(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034882"></a>

## libyuv::ABGRToYRow_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1195 · prototype

```
void libyuv::ABGRToYRow_Any_SSSE3(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034883"></a>

## libyuv::RGBAToYRow_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1196 · prototype

```
void libyuv::RGBAToYRow_Any_SSSE3(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034884"></a>

## libyuv::RGB24ToYRow_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1197 · prototype

```
void libyuv::RGB24ToYRow_Any_SSSE3(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034885"></a>

## libyuv::RGB24ToYJRow_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1198 · prototype

```
void libyuv::RGB24ToYJRow_Any_SSSE3(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034886"></a>

## libyuv::RAWToYRow_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1201 · prototype

```
void libyuv::RAWToYRow_Any_SSSE3(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034887"></a>

## libyuv::RAWToYJRow_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1202 · prototype

```
void libyuv::RAWToYJRow_Any_SSSE3(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034888"></a>

## libyuv::RGB24ToYJRow_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1203 · prototype

```
void libyuv::RGB24ToYJRow_Any_AVX2(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034889"></a>

## libyuv::RAWToYJRow_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1204 · prototype

```
void libyuv::RAWToYJRow_Any_AVX2(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034890"></a>

## libyuv::ARGBToYRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1205 · prototype

```
void libyuv::ARGBToYRow_Any_NEON(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034891"></a>

## libyuv::ARGBToYJRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1206 · prototype

```
void libyuv::ARGBToYJRow_Any_NEON(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034892"></a>

## libyuv::RGBAToYJRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1207 · prototype

```
void libyuv::RGBAToYJRow_Any_NEON(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034893"></a>

## libyuv::BGRAToYRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1208 · prototype

```
void libyuv::BGRAToYRow_Any_NEON(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034894"></a>

## libyuv::ABGRToYRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1209 · prototype

```
void libyuv::ABGRToYRow_Any_NEON(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034895"></a>

## libyuv::RGBAToYRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1210 · prototype

```
void libyuv::RGBAToYRow_Any_NEON(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034896"></a>

## libyuv::RGB24ToYRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1211 · prototype

```
void libyuv::RGB24ToYRow_Any_NEON(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034897"></a>

## libyuv::RGB24ToYJRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1212 · prototype

```
void libyuv::RGB24ToYJRow_Any_NEON(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034898"></a>

## libyuv::RAWToYRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1213 · prototype

```
void libyuv::RAWToYRow_Any_NEON(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034899"></a>

## libyuv::RAWToYJRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1214 · prototype

```
void libyuv::RAWToYJRow_Any_NEON(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034900"></a>

## libyuv::RGB565ToYRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1215 · prototype

```
void libyuv::RGB565ToYRow_Any_NEON(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034901"></a>

## libyuv::ARGB1555ToYRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1216 · prototype

```
void libyuv::ARGB1555ToYRow_Any_NEON(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034902"></a>

## libyuv::ARGB4444ToYRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1219 · prototype

```
void libyuv::ARGB4444ToYRow_Any_NEON(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034903"></a>

## libyuv::BGRAToYRow_Any_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1222 · prototype

```
void libyuv::BGRAToYRow_Any_MSA(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034904"></a>

## libyuv::ABGRToYRow_Any_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1223 · prototype

```
void libyuv::ABGRToYRow_Any_MSA(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034905"></a>

## libyuv::RGBAToYRow_Any_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1224 · prototype

```
void libyuv::RGBAToYRow_Any_MSA(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034906"></a>

## libyuv::ARGBToYJRow_Any_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1225 · prototype

```
void libyuv::ARGBToYJRow_Any_MSA(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034907"></a>

## libyuv::ARGBToYRow_Any_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1226 · prototype

```
void libyuv::ARGBToYRow_Any_MSA(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034908"></a>

## libyuv::RGB24ToYRow_Any_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1227 · prototype

```
void libyuv::RGB24ToYRow_Any_MSA(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034909"></a>

## libyuv::RAWToYRow_Any_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1228 · prototype

```
void libyuv::RAWToYRow_Any_MSA(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034910"></a>

## libyuv::RGB565ToYRow_Any_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1229 · prototype

```
void libyuv::RGB565ToYRow_Any_MSA(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034911"></a>

## libyuv::ARGB1555ToYRow_Any_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1230 · prototype

```
void libyuv::ARGB1555ToYRow_Any_MSA(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034912"></a>

## libyuv::BGRAToYRow_Any_MMI

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1233 · prototype

```
void libyuv::BGRAToYRow_Any_MMI(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034913"></a>

## libyuv::ABGRToYRow_Any_MMI

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1234 · prototype

```
void libyuv::ABGRToYRow_Any_MMI(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034914"></a>

## libyuv::RGBAToYRow_Any_MMI

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1235 · prototype

```
void libyuv::RGBAToYRow_Any_MMI(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034915"></a>

## libyuv::ARGBToYJRow_Any_MMI

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1236 · prototype

```
void libyuv::ARGBToYJRow_Any_MMI(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034916"></a>

## libyuv::ARGBToYRow_Any_MMI

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1237 · prototype

```
void libyuv::ARGBToYRow_Any_MMI(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034917"></a>

## libyuv::RGB24ToYRow_Any_MMI

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1238 · prototype

```
void libyuv::RGB24ToYRow_Any_MMI(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034918"></a>

## libyuv::RAWToYRow_Any_MMI

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1239 · prototype

```
void libyuv::RAWToYRow_Any_MMI(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034919"></a>

## libyuv::RGB565ToYRow_Any_MMI

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1240 · prototype

```
void libyuv::RGB565ToYRow_Any_MMI(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034920"></a>

## libyuv::ARGB1555ToYRow_Any_MMI

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1241 · prototype

```
void libyuv::ARGB1555ToYRow_Any_MMI(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034921"></a>

## libyuv::ARGB4444ToYRow_Any_MMI

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1244 · prototype

```
void libyuv::ARGB4444ToYRow_Any_MMI(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034922"></a>

## libyuv::ARGBToUVRow_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1248 · prototype

```
void libyuv::ARGBToUVRow_AVX2(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034923"></a>

## libyuv::ABGRToUVRow_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1253 · prototype

```
void libyuv::ABGRToUVRow_AVX2(const uint8_t * src_abgr,int src_stride_abgr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034924"></a>

## libyuv::ARGBToUVJRow_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1258 · prototype

```
void libyuv::ARGBToUVJRow_AVX2(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034925"></a>

## libyuv::ARGBToUVRow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1263 · prototype

```
void libyuv::ARGBToUVRow_SSSE3(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034926"></a>

## libyuv::ARGBToUVJRow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1268 · prototype

```
void libyuv::ARGBToUVJRow_SSSE3(const uint8_t * src_argb,int src_stride_argb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034927"></a>

## libyuv::BGRAToUVRow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1273 · prototype

```
void libyuv::BGRAToUVRow_SSSE3(const uint8_t * src_bgra,int src_stride_bgra,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034928"></a>

## libyuv::ABGRToUVRow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1278 · prototype

```
void libyuv::ABGRToUVRow_SSSE3(const uint8_t * src_abgr,int src_stride_abgr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034929"></a>

## libyuv::RGBAToUVRow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1283 · prototype

```
void libyuv::RGBAToUVRow_SSSE3(const uint8_t * src_rgba,int src_stride_rgba,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034930"></a>

## libyuv::ARGBToUVRow_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1288 · prototype

```
void libyuv::ARGBToUVRow_Any_AVX2(const uint8_t * src_ptr,int src_stride_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034931"></a>

## libyuv::ABGRToUVRow_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1293 · prototype

```
void libyuv::ABGRToUVRow_Any_AVX2(const uint8_t * src_ptr,int src_stride_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034932"></a>

## libyuv::ARGBToUVJRow_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1298 · prototype

```
void libyuv::ARGBToUVJRow_Any_AVX2(const uint8_t * src_ptr,int src_stride_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034933"></a>

## libyuv::ARGBToUVRow_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1303 · prototype

```
void libyuv::ARGBToUVRow_Any_SSSE3(const uint8_t * src_ptr,int src_stride_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034934"></a>

## libyuv::ARGBToUVJRow_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1308 · prototype

```
void libyuv::ARGBToUVJRow_Any_SSSE3(const uint8_t * src_ptr,int src_stride_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034935"></a>

## libyuv::BGRAToUVRow_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1313 · prototype

```
void libyuv::BGRAToUVRow_Any_SSSE3(const uint8_t * src_ptr,int src_stride_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034936"></a>

## libyuv::ABGRToUVRow_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1318 · prototype

```
void libyuv::ABGRToUVRow_Any_SSSE3(const uint8_t * src_ptr,int src_stride_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034937"></a>

## libyuv::RGBAToUVRow_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1323 · prototype

```
void libyuv::RGBAToUVRow_Any_SSSE3(const uint8_t * src_ptr,int src_stride_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034938"></a>

## libyuv::ARGBToUV444Row_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1328 · prototype

```
void libyuv::ARGBToUV444Row_Any_NEON(const uint8_t * src_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034939"></a>

## libyuv::ARGBToUVRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1332 · prototype

```
void libyuv::ARGBToUVRow_Any_NEON(const uint8_t * src_ptr,int src_stride_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034940"></a>

## libyuv::ARGBToUV444Row_Any_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1337 · prototype

```
void libyuv::ARGBToUV444Row_Any_MSA(const uint8_t * src_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034941"></a>

## libyuv::ARGBToUVRow_Any_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1341 · prototype

```
void libyuv::ARGBToUVRow_Any_MSA(const uint8_t * src_ptr,int src_stride_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034942"></a>

## libyuv::ARGBToUV444Row_Any_MMI

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1346 · prototype

```
void libyuv::ARGBToUV444Row_Any_MMI(const uint8_t * src_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034943"></a>

## libyuv::ARGBToUVRow_Any_MMI

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1350 · prototype

```
void libyuv::ARGBToUVRow_Any_MMI(const uint8_t * src_ptr,int src_stride_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034944"></a>

## libyuv::ARGBToUVJRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1355 · prototype

```
void libyuv::ARGBToUVJRow_Any_NEON(const uint8_t * src_ptr,int src_stride_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034945"></a>

## libyuv::BGRAToUVRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1360 · prototype

```
void libyuv::BGRAToUVRow_Any_NEON(const uint8_t * src_ptr,int src_stride_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034946"></a>

## libyuv::ABGRToUVRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1365 · prototype

```
void libyuv::ABGRToUVRow_Any_NEON(const uint8_t * src_ptr,int src_stride_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034947"></a>

## libyuv::RGBAToUVRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1370 · prototype

```
void libyuv::RGBAToUVRow_Any_NEON(const uint8_t * src_ptr,int src_stride_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034948"></a>

## libyuv::RGB24ToUVRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1375 · prototype

```
void libyuv::RGB24ToUVRow_Any_NEON(const uint8_t * src_ptr,int src_stride_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034949"></a>

## libyuv::RAWToUVRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1380 · prototype

```
void libyuv::RAWToUVRow_Any_NEON(const uint8_t * src_ptr,int src_stride_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034950"></a>

## libyuv::RGB565ToUVRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1385 · prototype

```
void libyuv::RGB565ToUVRow_Any_NEON(const uint8_t * src_ptr,int src_stride_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034951"></a>

## libyuv::ARGB1555ToUVRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1390 · prototype

```
void libyuv::ARGB1555ToUVRow_Any_NEON(const uint8_t * src_ptr,int src_stride_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034952"></a>

## libyuv::ARGB4444ToUVRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1395 · prototype

```
void libyuv::ARGB4444ToUVRow_Any_NEON(const uint8_t * src_ptr,int src_stride_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034953"></a>

## libyuv::ARGBToUVJRow_Any_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1400 · prototype

```
void libyuv::ARGBToUVJRow_Any_MSA(const uint8_t * src_ptr,int src_stride_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034954"></a>

## libyuv::BGRAToUVRow_Any_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1405 · prototype

```
void libyuv::BGRAToUVRow_Any_MSA(const uint8_t * src_ptr,int src_stride_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034955"></a>

## libyuv::ABGRToUVRow_Any_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1410 · prototype

```
void libyuv::ABGRToUVRow_Any_MSA(const uint8_t * src_ptr,int src_stride_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034956"></a>

## libyuv::RGBAToUVRow_Any_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1415 · prototype

```
void libyuv::RGBAToUVRow_Any_MSA(const uint8_t * src_ptr,int src_stride_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034957"></a>

## libyuv::RGB24ToUVRow_Any_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1420 · prototype

```
void libyuv::RGB24ToUVRow_Any_MSA(const uint8_t * src_ptr,int src_stride_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034958"></a>

## libyuv::RAWToUVRow_Any_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1425 · prototype

```
void libyuv::RAWToUVRow_Any_MSA(const uint8_t * src_ptr,int src_stride_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034959"></a>

## libyuv::RGB565ToUVRow_Any_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1430 · prototype

```
void libyuv::RGB565ToUVRow_Any_MSA(const uint8_t * src_ptr,int src_stride_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034960"></a>

## libyuv::ARGB1555ToUVRow_Any_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1435 · prototype

```
void libyuv::ARGB1555ToUVRow_Any_MSA(const uint8_t * src_ptr,int src_stride_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034961"></a>

## libyuv::ARGBToUVJRow_Any_MMI

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1440 · prototype

```
void libyuv::ARGBToUVJRow_Any_MMI(const uint8_t * src_ptr,int src_stride_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034962"></a>

## libyuv::BGRAToUVRow_Any_MMI

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1445 · prototype

```
void libyuv::BGRAToUVRow_Any_MMI(const uint8_t * src_ptr,int src_stride_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034963"></a>

## libyuv::ABGRToUVRow_Any_MMI

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1450 · prototype

```
void libyuv::ABGRToUVRow_Any_MMI(const uint8_t * src_ptr,int src_stride_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034964"></a>

## libyuv::RGBAToUVRow_Any_MMI

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1455 · prototype

```
void libyuv::RGBAToUVRow_Any_MMI(const uint8_t * src_ptr,int src_stride_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034965"></a>

## libyuv::RGB24ToUVRow_Any_MMI

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1460 · prototype

```
void libyuv::RGB24ToUVRow_Any_MMI(const uint8_t * src_ptr,int src_stride_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034966"></a>

## libyuv::RAWToUVRow_Any_MMI

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1465 · prototype

```
void libyuv::RAWToUVRow_Any_MMI(const uint8_t * src_ptr,int src_stride_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034967"></a>

## libyuv::RGB565ToUVRow_Any_MMI

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1470 · prototype

```
void libyuv::RGB565ToUVRow_Any_MMI(const uint8_t * src_ptr,int src_stride_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034968"></a>

## libyuv::ARGB1555ToUVRow_Any_MMI

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1475 · prototype

```
void libyuv::ARGB1555ToUVRow_Any_MMI(const uint8_t * src_ptr,int src_stride_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034969"></a>

## libyuv::ARGB4444ToUVRow_Any_MMI

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1480 · prototype

```
void libyuv::ARGB4444ToUVRow_Any_MMI(const uint8_t * src_ptr,int src_stride_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034970"></a>

## libyuv::ARGBToUVRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1485 · prototype

```
void libyuv::ARGBToUVRow_C(const uint8_t * src_rgb,int src_stride_rgb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034971"></a>

## libyuv::ARGBToUVJRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1490 · prototype

```
void libyuv::ARGBToUVJRow_C(const uint8_t * src_rgb,int src_stride_rgb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034972"></a>

## libyuv::ARGBToUVRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1495 · prototype

```
void libyuv::ARGBToUVRow_C(const uint8_t * src_rgb,int src_stride_rgb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034973"></a>

## libyuv::ARGBToUVJRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1500 · prototype

```
void libyuv::ARGBToUVJRow_C(const uint8_t * src_rgb,int src_stride_rgb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034974"></a>

## libyuv::BGRAToUVRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1505 · prototype

```
void libyuv::BGRAToUVRow_C(const uint8_t * src_rgb,int src_stride_rgb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034975"></a>

## libyuv::ABGRToUVRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1510 · prototype

```
void libyuv::ABGRToUVRow_C(const uint8_t * src_rgb,int src_stride_rgb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034976"></a>

## libyuv::RGBAToUVRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1515 · prototype

```
void libyuv::RGBAToUVRow_C(const uint8_t * src_rgb,int src_stride_rgb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034977"></a>

## libyuv::RGB24ToUVRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1520 · prototype

```
void libyuv::RGB24ToUVRow_C(const uint8_t * src_rgb,int src_stride_rgb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034978"></a>

## libyuv::RAWToUVRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1525 · prototype

```
void libyuv::RAWToUVRow_C(const uint8_t * src_rgb,int src_stride_rgb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034979"></a>

## libyuv::RGB565ToUVRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1530 · prototype

```
void libyuv::RGB565ToUVRow_C(const uint8_t * src_rgb565,int src_stride_rgb565,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034980"></a>

## libyuv::ARGB1555ToUVRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1535 · prototype

```
void libyuv::ARGB1555ToUVRow_C(const uint8_t * src_argb1555,int src_stride_argb1555,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034981"></a>

## libyuv::ARGB4444ToUVRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1540 · prototype

```
void libyuv::ARGB4444ToUVRow_C(const uint8_t * src_argb4444,int src_stride_argb4444,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034982"></a>

## libyuv::ARGBToUV444Row_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1546 · prototype

```
void libyuv::ARGBToUV444Row_SSSE3(const uint8_t * src_argb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034983"></a>

## libyuv::ARGBToUV444Row_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1550 · prototype

```
void libyuv::ARGBToUV444Row_Any_SSSE3(const uint8_t * src_ptr,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034984"></a>

## libyuv::ARGBToUV444Row_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1555 · prototype

```
void libyuv::ARGBToUV444Row_C(const uint8_t * src_argb,uint8_t * dst_u,uint8_t * dst_v,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034985"></a>

## libyuv::MirrorRow_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1560 · prototype

```
void libyuv::MirrorRow_AVX2(const uint8_t * src,uint8_t * dst,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034986"></a>

## libyuv::MirrorRow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1561 · prototype

```
void libyuv::MirrorRow_SSSE3(const uint8_t * src,uint8_t * dst,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034987"></a>

## libyuv::MirrorRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1562 · prototype

```
void libyuv::MirrorRow_NEON(const uint8_t * src,uint8_t * dst,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034988"></a>

## libyuv::MirrorRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1563 · prototype

```
void libyuv::MirrorRow_MSA(const uint8_t * src,uint8_t * dst,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034989"></a>

## libyuv::MirrorRow_MMI

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1564 · prototype

```
void libyuv::MirrorRow_MMI(const uint8_t * src,uint8_t * dst,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034990"></a>

## libyuv::MirrorRow_C

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1565 · prototype

```
void libyuv::MirrorRow_C(const uint8_t * src,uint8_t * dst,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034991"></a>

## libyuv::MirrorRow_Any_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1566 · prototype

```
void libyuv::MirrorRow_Any_AVX2(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034992"></a>

## libyuv::MirrorRow_Any_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1567 · prototype

```
void libyuv::MirrorRow_Any_SSSE3(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034993"></a>

## libyuv::MirrorRow_Any_SSE2

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1568 · prototype

```
void libyuv::MirrorRow_Any_SSE2(const uint8_t * src,uint8_t * dst,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034994"></a>

## libyuv::MirrorRow_Any_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1569 · prototype

```
void libyuv::MirrorRow_Any_NEON(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034995"></a>

## libyuv::MirrorRow_Any_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1570 · prototype

```
void libyuv::MirrorRow_Any_MSA(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034996"></a>

## libyuv::MirrorRow_Any_MMI

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1571 · prototype

```
void libyuv::MirrorRow_Any_MMI(const uint8_t * src_ptr,uint8_t * dst_ptr,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034997"></a>

## libyuv::MirrorUVRow_AVX2

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1572 · prototype

```
void libyuv::MirrorUVRow_AVX2(const uint8_t * src_uv,uint8_t * dst_uv,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034998"></a>

## libyuv::MirrorUVRow_SSSE3

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1573 · prototype

```
void libyuv::MirrorUVRow_SSSE3(const uint8_t * src_uv,uint8_t * dst_uv,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2034999"></a>

## libyuv::MirrorUVRow_NEON

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1574 · prototype

```
void libyuv::MirrorUVRow_NEON(const uint8_t * src_uv,uint8_t * dst_uv,int width)
```

Реализация для этой записи пока не установлена.

<a id="sym-2035000"></a>

## libyuv::MirrorUVRow_MSA

Source/ThirdParty/WebRTC/5414/Include/third_party/libaom/source/libaom/third_party/libyuv/include/libyuv/row.h, строка 1575 · prototype

```
void libyuv::MirrorUVRow_MSA(const uint8_t * src_uv,uint8_t * dst_uv,int width)
```

Реализация для этой записи пока не установлена.

