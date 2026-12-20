# Записи 2001001–2002000

[По модулям](README.md) · [Предыдущий том](symbols-2001.md) · [Следующий том](symbols-2003.md)

<a id="sym-2001001"></a>

## base::internal::ExpectedImpl::ExpectedImpl

Source/ThirdParty/WebRTC/5414/Include/base/types/expected_internal.h, строка 229 · function

```
base::internal::ExpectedImpl::ExpectedImpl(ExpectedImpl && rhs)
```

AST · строки 229–233

```
230 Инициализирует — : data_(std::move(rhs.data_))
231 Вызывает CHECK(!rhs.is_moved_from())
232 Вызывает rhs.set_is_moved_from()
```

<a id="sym-2001002"></a>

## base::internal::ExpectedImpl::ExpectedImpl

Source/ThirdParty/WebRTC/5414/Include/base/types/expected_internal.h, строка 236 · function

```
base::internal::ExpectedImpl::ExpectedImpl(const ExpectedImpl<U,G> & rhs)
```

AST · строки 236–242

```
237 Если (rhs.has_value())
238   Вызывает emplace_value(rhs.value())
239 Иначе
240   Вызывает emplace_error(rhs.error())
```

<a id="sym-2001003"></a>

## base::internal::ExpectedImpl::ExpectedImpl

Source/ThirdParty/WebRTC/5414/Include/base/types/expected_internal.h, строка 245 · function

```
base::internal::ExpectedImpl::ExpectedImpl(ExpectedImpl<U,G> && rhs)
```

AST · строки 245–252

```
246 Если (rhs.has_value())
247   Вызывает emplace_value(std::move(rhs.value()))
248 Иначе
249   Вызывает emplace_error(std::move(rhs.error()))
251 Вызывает rhs.set_is_moved_from()
```

<a id="sym-2001004"></a>

## base::internal::ExpectedImpl::ExpectedImpl

Source/ThirdParty/WebRTC/5414/Include/base/types/expected_internal.h, строка 255 · function

```
base::internal::ExpectedImpl::ExpectedImpl(decltype(kValTag) ,Args &&...args)
```

AST · строки 255–256

```
256 Инициализирует — : data_(kValTag, std::forward<Args>(args)...)
256 Пустое тело функции.
```

<a id="sym-2001005"></a>

## base::internal::ExpectedImpl::ExpectedImpl

Source/ThirdParty/WebRTC/5414/Include/base/types/expected_internal.h, строка 259 · function

```
base::internal::ExpectedImpl::ExpectedImpl(decltype(kValTag) ,std::initializer_list<U> il,Args &&...args)
```

AST · строки 259–262

```
262 Инициализирует — : data_(kValTag, il, std::forward<Args>(args)...)
262 Пустое тело функции.
```

<a id="sym-2001006"></a>

## base::internal::ExpectedImpl::ExpectedImpl

Source/ThirdParty/WebRTC/5414/Include/base/types/expected_internal.h, строка 265 · function

```
base::internal::ExpectedImpl::ExpectedImpl(decltype(kErrTag) ,Args &&...args)
```

AST · строки 265–266

```
266 Инициализирует — : data_(kErrTag, std::forward<Args>(args)...)
266 Пустое тело функции.
```

<a id="sym-2001007"></a>

## base::internal::ExpectedImpl::ExpectedImpl

Source/ThirdParty/WebRTC/5414/Include/base/types/expected_internal.h, строка 269 · function

```
base::internal::ExpectedImpl::ExpectedImpl(decltype(kErrTag) ,std::initializer_list<U> il,Args &&...args)
```

AST · строки 269–272

```
272 Инициализирует — : data_(kErrTag, il, std::forward<Args>(args)...)
272 Пустое тело функции.
```

<a id="sym-2001008"></a>

## base::internal::ExpectedImpl::operator =

Source/ThirdParty/WebRTC/5414/Include/base/types/expected_internal.h, строка 274 · function

```
ExpectedImpl & base::internal::ExpectedImpl::operator =(const ExpectedImpl & rhs)
```

Границы Ctags · строки 274–278

```
275 Вызывает CHECK(!rhs.is_moved_from())
276 Записывает в data_ значение rhs.data_
277 Возвращает *this
```

<a id="sym-2001009"></a>

## base::internal::ExpectedImpl::operator =

Source/ThirdParty/WebRTC/5414/Include/base/types/expected_internal.h, строка 280 · function

```
ExpectedImpl & base::internal::ExpectedImpl::operator =(ExpectedImpl && rhs)
```

Границы Ctags · строки 280–285

```
281 Вызывает CHECK(!rhs.is_moved_from())
282 Записывает в data_ значение std::move(rhs.data_)
283 Вызывает rhs.set_is_moved_from()
284 Возвращает *this
```

<a id="sym-2001010"></a>

## base::internal::ExpectedImpl::emplace_value

Source/ThirdParty/WebRTC/5414/Include/base/types/expected_internal.h, строка 288 · function

```
T & base::internal::ExpectedImpl::emplace_value(Args &&...args)
```

Границы Ctags · строки 288–290

```
289 Возвращает data_.template emplace<kValIdx>(std::forward<Args>(args)...)
```

<a id="sym-2001011"></a>

## base::internal::ExpectedImpl::emplace_value

Source/ThirdParty/WebRTC/5414/Include/base/types/expected_internal.h, строка 293 · function

```
T & base::internal::ExpectedImpl::emplace_value(std::initializer_list<U> il,Args &&...args)
```

Границы Ctags · строки 293–296

```
295 Возвращает data_.template emplace<kValIdx>(il, std::forward<Args>(args)...)
```

<a id="sym-2001012"></a>

## base::internal::ExpectedImpl::emplace_error

Source/ThirdParty/WebRTC/5414/Include/base/types/expected_internal.h, строка 299 · function

```
E & base::internal::ExpectedImpl::emplace_error(Args &&...args)
```

Границы Ctags · строки 299–301

```
300 Возвращает data_.template emplace<kErrIdx>(std::forward<Args>(args)...)
```

<a id="sym-2001013"></a>

## base::internal::ExpectedImpl::emplace_error

Source/ThirdParty/WebRTC/5414/Include/base/types/expected_internal.h, строка 304 · function

```
E & base::internal::ExpectedImpl::emplace_error(std::initializer_list<U> il,Args &&...args)
```

Границы Ctags · строки 304–307

```
306 Возвращает data_.template emplace<kErrIdx>(il, std::forward<Args>(args)...)
```

<a id="sym-2001014"></a>

## base::internal::ExpectedImpl::swap

Source/ThirdParty/WebRTC/5414/Include/base/types/expected_internal.h, строка 309 · function

```
void base::internal::ExpectedImpl::swap(ExpectedImpl & rhs)
```

AST · строки 309–313

```
310 Вызывает CHECK(!is_moved_from())
311 Вызывает CHECK(!rhs.is_moved_from())
312 Вызывает data_.swap(rhs.data_)
```

<a id="sym-2001015"></a>

## base::internal::ExpectedImpl::has_value

Source/ThirdParty/WebRTC/5414/Include/base/types/expected_internal.h, строка 315 · function

```
bool base::internal::ExpectedImpl::has_value() const
```

AST · строки 315–318

```
316 Вызывает CHECK(!is_moved_from())
317 Возвращает data_.index() == kValIdx
```

<a id="sym-2001016"></a>

## base::internal::ExpectedImpl::value

Source/ThirdParty/WebRTC/5414/Include/base/types/expected_internal.h, строка 322 · function

```
T & base::internal::ExpectedImpl::value()
```

Границы Ctags · строки 322–322

```
322 Возвращает absl::get<kValIdx>(data_)
```

<a id="sym-2001017"></a>

## base::internal::ExpectedImpl::value

Source/ThirdParty/WebRTC/5414/Include/base/types/expected_internal.h, строка 323 · function

```
const T & base::internal::ExpectedImpl::value() const
```

Границы Ctags · строки 323–325

```
324 Возвращает absl::get<kValIdx>(data_)
```

<a id="sym-2001018"></a>

## base::internal::ExpectedImpl::error

Source/ThirdParty/WebRTC/5414/Include/base/types/expected_internal.h, строка 327 · function

```
E & base::internal::ExpectedImpl::error()
```

Границы Ctags · строки 327–327

```
327 Возвращает absl::get<kErrIdx>(data_)
```

<a id="sym-2001019"></a>

## base::internal::ExpectedImpl::error

Source/ThirdParty/WebRTC/5414/Include/base/types/expected_internal.h, строка 328 · function

```
const E & base::internal::ExpectedImpl::error() const
```

Границы Ctags · строки 328–330

```
329 Возвращает absl::get<kErrIdx>(data_)
```

<a id="sym-2001020"></a>

## base::internal::ExpectedImpl::is_moved_from

Source/ThirdParty/WebRTC/5414/Include/base/types/expected_internal.h, строка 337 · function

```
bool base::internal::ExpectedImpl::is_moved_from() const
```

AST · строки 337–339

```
338 Возвращает data_.index() == kNulIdx
```

<a id="sym-2001021"></a>

## base::internal::ExpectedImpl::set_is_moved_from

Source/ThirdParty/WebRTC/5414/Include/base/types/expected_internal.h, строка 341 · function

```
void base::internal::ExpectedImpl::set_is_moved_from()
```

AST · строки 341–343

```
342 Вызывает data_.template emplace<kNulIdx>()
```

<a id="sym-2001022"></a>

## base::internal::AndThen

Source/ThirdParty/WebRTC/5414/Include/base/types/expected_internal.h, строка 349 · function

```
auto base::internal::AndThen(Exp && exp,F && f)
```

AST · строки 349–371

```
350 Операция — using T = remove_cvref_t<decltype(exp.value())>;
351 Операция — using E = remove_cvref_t<decltype(exp.error())>;
353 Объявляет — auto invoke_f = [&]() -> decltype(auto) { if constexpr (!std::is_void_v<T>) { return std::invoke(std::forward<F>(f), std::forward<Exp>(exp).value()); } else { return std::invoke(std::forward<F>(f)); } };
361 Операция — using U = remove_cvref_t<decltype(invoke_f())>;
362 Операция — static_assert(internal::IsExpected<U>::value, "expected<T, E>::and_then: Result of f() must be a " "specialization of expected");
365 Операция — static_assert( std::is_same_v<typename U::error_type, E>, "expected<T, E>::and_then: Result of f() must have E as error_type");
369 Возвращает exp.has_value() ? invoke_f() : U(unexpect, std::forward<Exp>(exp).error())
```

<a id="sym-2001023"></a>

## base::internal::OrElse

Source/ThirdParty/WebRTC/5414/Include/base/types/expected_internal.h, строка 374 · function

```
auto base::internal::OrElse(Exp && exp,F && f)
```

AST · строки 374–395

```
375 Операция — using T = remove_cvref_t<decltype(exp.value())>;
376 Операция — using G = remove_cvref_t< std::invoke_result_t<F, decltype(std::forward<Exp>(exp).error())>>;
379 Операция — static_assert(internal::IsExpected<G>::value, "expected<T, E>::or_else: Result of f() must be a " "specialization of expected");
382 Операция — static_assert( std::is_same_v<typename G::value_type, T>, "expected<T, E>::or_else: Result of f() must have T as value_type");
386 Если (!exp.has_value())
387   Возвращает std::invoke(std::forward<F>(f), std::forward<Exp>(exp).error())
390 Если (!std::is_void_v<T>)
391   Возвращает G(absl::in_place, std::forward<Exp>(exp).value())
392 Иначе
393   Возвращает G()
```

<a id="sym-2001024"></a>

## base::internal::Transform

Source/ThirdParty/WebRTC/5414/Include/base/types/expected_internal.h, строка 398 · function

```
auto base::internal::Transform(Exp && exp,F && f)
```

AST · строки 398–442

```
399 Операция — using T = remove_cvref_t<decltype(exp.value())>;
400 Операция — using E = remove_cvref_t<decltype(exp.error())>;
402 Объявляет — auto invoke_f = [&]() -> decltype(auto) { if constexpr (!std::is_void_v<T>) { return std::invoke(std::forward<F>(f), std::forward<Exp>(exp).value()); } else { return std::invoke(std::forward<F>(f)); } };
410 Операция — using U = std::remove_cv_t<decltype(invoke_f())>;
411 Если (!std::is_void_v<U>)
412   Операция — static_assert(!std::is_array_v<U>, "expected<T, E>::transform: Result of f() should " "not be an Array");
415   Операция — static_assert(!std::is_same_v<U, absl::in_place_t>, "expected<T, E>::transform: Result of f() should " "not be absl::in_place_t");
418   Операция — static_assert(!std::is_same_v<U, unexpect_t>, "expected<T, E>::transform: Result of f() should " "not be unexpect_t");
421   Операция — static_assert(!internal::IsOk<U>::value, "expected<T, E>::transform: Result of f() should " "not be a specialization of ok");
424   Операция — static_assert(!internal::IsUnexpected<U>::value, "expected<T, E>::transform: Result of f() should " "not be a specialization of unexpected");
427   Операция — static_assert(std::is_object_v<U>, "expected<T, E>::transform: Result of f() should be " "an object type");
432 Если (!exp.has_value())
433   Возвращает expected<U, E>(unexpect, std::forward<Exp>(exp).error())
436 Если (!std::is_void_v<U>)
437   Возвращает expected<U, E>(absl::in_place, invoke_f())
438 Иначе
439   Вызывает invoke_f()
440   Возвращает expected<U, E>()
```

<a id="sym-2001025"></a>

## base::internal::TransformError

Source/ThirdParty/WebRTC/5414/Include/base/types/expected_internal.h, строка 445 · function

```
auto base::internal::TransformError(Exp && exp,F && f)
```

AST · строки 445–480

```
446 Операция — using T = remove_cvref_t<decltype(exp.value())>;
447 Операция — using G = std::remove_cv_t< std::invoke_result_t<F, decltype(std::forward<Exp>(exp).error())>>;
450 Операция — static_assert( !std::is_array_v<G>, "expected<T, E>::transform_error: Result of f() should not be an Array");
453 Операция — static_assert(!std::is_same_v<G, absl::in_place_t>, "expected<T, E>::transform_error: Result of f() should not be " "absl::in_place_t");
456 Операция — static_assert(!std::is_same_v<G, unexpect_t>, "expected<T, E>::transform_error: Result of f() should not be " "unexpect_t");
459 Операция — static_assert(!internal::IsOk<G>::value, "expected<T, E>::transform_error: Result of f() should not be " "a specialization of ok");
462 Операция — static_assert(!internal::IsUnexpected<G>::value, "expected<T, E>::transform_error: Result of f() should not be " "a specialization of unexpected");
465 Операция — static_assert(std::is_object_v<G>, "expected<T, E>::transform_error: Result of f() should be an " "object type");
469 Если (!exp.has_value())
470   Возвращает expected<T, G>( unexpect, std::invoke(std::forward<F>(f), std::forward<Exp>(exp).error()))
475 Если (std::is_void_v<T>)
476   Возвращает expected<T, G>()
477 Иначе
478   Возвращает expected<T, G>(absl::in_place, std::forward<Exp>(exp).value())
```

<a id="sym-2001026"></a>

## base::IdType::Generator::Generator

Source/ThirdParty/WebRTC/5414/Include/base/types/id_type.h, строка 77 · prototype

```
base::IdType::Generator::Generator()
```

Явное объявление · строки 77–77

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2001027"></a>

## base::IdType::Generator::GenerateNextId

Source/ThirdParty/WebRTC/5414/Include/base/types/id_type.h, строка 80 · function

```
IdType base::IdType::Generator::GenerateNextId()
```

Возвращает результат FromUnsafeValue с аргументами next_id_++. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–80

```
80 Возвращает FromUnsafeValue(next_id_++)
```

<a id="sym-2001028"></a>

## base::IdType::Generator::Generator

Source/ThirdParty/WebRTC/5414/Include/base/types/id_type.h, строка 83 · prototype

```
base::IdType::Generator::Generator(const Generator &)
```

Явное объявление · строки 83–83

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2001029"></a>

## base::IdType::Generator::operator =

Source/ThirdParty/WebRTC/5414/Include/base/types/id_type.h, строка 84 · prototype

```
Generator & base::IdType::Generator::operator =(const Generator &)
```

Явное объявление · строки 84–84

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2001030"></a>

## base::IdType::IdType

Source/ThirdParty/WebRTC/5414/Include/base/types/id_type.h, строка 91 · function

```
base::IdType::IdType()
```

AST · строки 91–92

```
92 Инициализирует — : StrongAlias<TypeMarker, WrappedType>::StrongAlias(kInvalidValue)
92 Пустое тело функции.
```

<a id="sym-2001031"></a>

## base::IdType::is_null

Source/ThirdParty/WebRTC/5414/Include/base/types/id_type.h, строка 94 · function

```
bool base::IdType::is_null() const
```

AST · строки 94–94

```
94 Возвращает this->value() == kInvalidValue
```

<a id="sym-2001032"></a>

## base::IdType::operator bool

Source/ThirdParty/WebRTC/5414/Include/base/types/id_type.h, строка 95 · function

```
base::IdType::operator bool() const
```

Границы Ctags · строки 95–95

```
95 Возвращает !is_null()
```

<a id="sym-2001033"></a>

## base::IdType::FromUnsafeValue

Source/ThirdParty/WebRTC/5414/Include/base/types/id_type.h, строка 100 · function

```
IdType base::IdType::FromUnsafeValue(WrappedType value)
```

Возвращает результат IdType с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–102

```
101 Возвращает IdType(value)
```

<a id="sym-2001034"></a>

## base::IdType::GetUnsafeValue

Source/ThirdParty/WebRTC/5414/Include/base/types/id_type.h, строка 103 · function

```
WrappedType base::IdType::GetUnsafeValue() const
```

Возвращает результат this->value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–103

```
103 Возвращает this->value()
```

<a id="sym-2001035"></a>

## base::optional_ref::optional_ref

Source/ThirdParty/WebRTC/5414/Include/base/types/optional_ref.h, строка 87 · prototype

```
base::optional_ref::optional_ref()
```

Явное объявление · строки 87–87

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2001036"></a>

## base::optional_ref::optional_ref

Source/ThirdParty/WebRTC/5414/Include/base/types/optional_ref.h, строка 89 · function

```
base::optional_ref::optional_ref(absl::nullopt_t)
```

AST · строки 89–89

```
89 Пустое тело функции.
```

<a id="sym-2001037"></a>

## base::optional_ref::optional_ref

Source/ThirdParty/WebRTC/5414/Include/base/types/optional_ref.h, строка 100 · function

```
base::optional_ref::optional_ref(const absl::optional<U> & o ABSL_ATTRIBUTE_LIFETIME_BOUND)
```

AST · строки 100–102

```
102 Инициализирует — : ptr_(o ? &*o : nullptr)
102 Пустое тело функции.
```

<a id="sym-2001038"></a>

## base::optional_ref::optional_ref

Source/ThirdParty/WebRTC/5414/Include/base/types/optional_ref.h, строка 105 · function

```
base::optional_ref::optional_ref(absl::optional<U> & o ABSL_ATTRIBUTE_LIFETIME_BOUND)
```

AST · строки 105–106

```
106 Инициализирует — : ptr_(o ? &*o : nullptr)
106 Пустое тело функции.
```

<a id="sym-2001039"></a>

## base::optional_ref::optional_ref

Source/ThirdParty/WebRTC/5414/Include/base/types/optional_ref.h, строка 116 · function

```
base::optional_ref::optional_ref(U * p ABSL_ATTRIBUTE_LIFETIME_BOUND)
```

AST · строки 116–116

```
116 Инициализирует — : ptr_(p)
116 Пустое тело функции.
```

<a id="sym-2001040"></a>

## base::optional_ref::optional_ref

Source/ThirdParty/WebRTC/5414/Include/base/types/optional_ref.h, строка 126 · function

```
base::optional_ref::optional_ref(const U & r ABSL_ATTRIBUTE_LIFETIME_BOUND)
```

AST · строки 126–127

```
127 Инициализирует — : ptr_(std::addressof(r))
127 Пустое тело функции.
```

<a id="sym-2001041"></a>

## base::optional_ref::optional_ref

Source/ThirdParty/WebRTC/5414/Include/base/types/optional_ref.h, строка 130 · function

```
base::optional_ref::optional_ref(U & r ABSL_ATTRIBUTE_LIFETIME_BOUND)
```

AST · строки 130–131

```
131 Инициализирует — : ptr_(std::addressof(r))
131 Пустое тело функции.
```

<a id="sym-2001042"></a>

## base::optional_ref::optional_ref

Source/ThirdParty/WebRTC/5414/Include/base/types/optional_ref.h, строка 136 · prototype

```
base::optional_ref::optional_ref(std::nullptr_t)
```

Явное объявление · строки 136–136

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2001043"></a>

## base::optional_ref::optional_ref

Source/ThirdParty/WebRTC/5414/Include/base/types/optional_ref.h, строка 142 · function

```
base::optional_ref::optional_ref(optional_ref<std::remove_const_t<U>> rhs)
```

AST · строки 142–143

```
143 Инициализирует — : ptr_(rhs.as_ptr())
143 Пустое тело функции.
```

<a id="sym-2001044"></a>

## base::optional_ref::optional_ref

Source/ThirdParty/WebRTC/5414/Include/base/types/optional_ref.h, строка 149 · prototype

```
base::optional_ref::optional_ref(const optional_ref &)
```

Явное объявление · строки 149–149

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2001045"></a>

## base::optional_ref::operator =

Source/ThirdParty/WebRTC/5414/Include/base/types/optional_ref.h, строка 150 · prototype

```
optional_ref & base::optional_ref::operator =(const optional_ref &)
```

Явное объявление · строки 150–150

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2001046"></a>

## base::optional_ref::operator ->

Source/ThirdParty/WebRTC/5414/Include/base/types/optional_ref.h, строка 153 · function

```
T * base::optional_ref::operator ->() const
```

AST · строки 153–156

```
154 Вызывает CHECK(ptr_)
155 Возвращает ptr_
```

<a id="sym-2001047"></a>

## base::optional_ref::operator *

Source/ThirdParty/WebRTC/5414/Include/base/types/optional_ref.h, строка 159 · function

```
T & base::optional_ref::operator *() const
```

Границы Ctags · строки 159–162

```
160 Вызывает CHECK(ptr_)
161 Возвращает *ptr_
```

<a id="sym-2001048"></a>

## base::optional_ref::has_value

Source/ThirdParty/WebRTC/5414/Include/base/types/optional_ref.h, строка 165 · function

```
bool base::optional_ref::has_value() const
```

AST · строки 165–165

```
165 Возвращает ptr_
```

<a id="sym-2001049"></a>

## base::optional_ref::value

Source/ThirdParty/WebRTC/5414/Include/base/types/optional_ref.h, строка 168 · function

```
T & base::optional_ref::value() const
```

Границы Ctags · строки 168–171

```
169 Вызывает CHECK(ptr_)
170 Возвращает *ptr_
```

<a id="sym-2001050"></a>

## base::optional_ref::as_ptr

Source/ThirdParty/WebRTC/5414/Include/base/types/optional_ref.h, строка 174 · function

```
T * base::optional_ref::as_ptr() const
```

AST · строки 174–174

```
174 Возвращает ptr_
```

<a id="sym-2001051"></a>

## base::optional_ref::CopyAsOptional

Source/ThirdParty/WebRTC/5414/Include/base/types/optional_ref.h, строка 181 · function

```
absl::optional<U> base::optional_ref::CopyAsOptional() const
```

AST · строки 181–183

```
182 Возвращает ptr_ ? absl::optional<U>(*ptr_) : absl::nullopt
```

<a id="sym-2001052"></a>

## base::optional_ref

Source/ThirdParty/WebRTC/5414/Include/base/types/optional_ref.h, строка 190 · prototype

```
base::optional_ref(const T &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001053"></a>

## base::optional_ref

Source/ThirdParty/WebRTC/5414/Include/base/types/optional_ref.h, строка 192 · prototype

```
base::optional_ref(T &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001054"></a>

## base::optional_ref

Source/ThirdParty/WebRTC/5414/Include/base/types/optional_ref.h, строка 195 · prototype

```
base::optional_ref(const absl::optional<T> &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001055"></a>

## base::optional_ref

Source/ThirdParty/WebRTC/5414/Include/base/types/optional_ref.h, строка 197 · prototype

```
base::optional_ref(absl::optional<T> &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001056"></a>

## base::optional_ref

Source/ThirdParty/WebRTC/5414/Include/base/types/optional_ref.h, строка 200 · prototype

```
base::optional_ref(T *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001057"></a>

## base::OptionalToPtr

Source/ThirdParty/WebRTC/5414/Include/base/types/optional_util.h, строка 39 · function

```
const T * base::OptionalToPtr(const absl::optional<T> & optional)
```

AST · строки 39–41

```
40 Возвращает optional.has_value() ? &optional.value() : nullptr
```

<a id="sym-2001058"></a>

## base::OptionalToPtr

Source/ThirdParty/WebRTC/5414/Include/base/types/optional_util.h, строка 44 · function

```
T * base::OptionalToPtr(absl::optional<T> & optional)
```

AST · строки 44–46

```
45 Возвращает optional.has_value() ? &optional.value() : nullptr
```

<a id="sym-2001059"></a>

## base::OptionalFromPtr

Source/ThirdParty/WebRTC/5414/Include/base/types/optional_util.h, строка 50 · function

```
absl::optional<T> base::OptionalFromPtr(const T * value)
```

AST · строки 50–52

```
51 Возвращает value ? absl::optional<T>(*value) : absl::nullopt
```

<a id="sym-2001060"></a>

## base::PassKey::PassKey

Source/ThirdParty/WebRTC/5414/Include/base/types/pass_key.h, строка 41 · function

```
base::PassKey::PassKey()
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-2001061"></a>

## base::StrongAlias::StrongAlias

Source/ThirdParty/WebRTC/5414/Include/base/types/strong_alias.h, строка 81 · prototype

```
base::StrongAlias::StrongAlias()
```

Явное объявление · строки 81–81

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2001062"></a>

## base::StrongAlias::StrongAlias

Source/ThirdParty/WebRTC/5414/Include/base/types/strong_alias.h, строка 82 · function

```
base::StrongAlias::StrongAlias(const UnderlyingType & v)
```

AST · строки 82–82

```
82 Инициализирует — : value_(v)
82 Пустое тело функции.
```

<a id="sym-2001063"></a>

## base::StrongAlias::StrongAlias

Source/ThirdParty/WebRTC/5414/Include/base/types/strong_alias.h, строка 83 · function

```
base::StrongAlias::StrongAlias(UnderlyingType && v)
```

AST · строки 83–84

```
84 Инициализирует — : value_(std::move(v))
84 Пустое тело функции.
```

<a id="sym-2001064"></a>

## base::StrongAlias::operator ->

Source/ThirdParty/WebRTC/5414/Include/base/types/strong_alias.h, строка 86 · function

```
UnderlyingType * base::StrongAlias::operator ->()
```

Применяет унарный оператор & к value_ и возвращает результат.

AST · строки 86–86

```
86 Возвращает &value_
```

<a id="sym-2001065"></a>

## base::StrongAlias::operator ->

Source/ThirdParty/WebRTC/5414/Include/base/types/strong_alias.h, строка 87 · function

```
const UnderlyingType * base::StrongAlias::operator ->() const
```

Применяет унарный оператор & к value_ и возвращает результат.

AST · строки 87–87

```
87 Возвращает &value_
```

<a id="sym-2001066"></a>

## base::StrongAlias::operator *

Source/ThirdParty/WebRTC/5414/Include/base/types/strong_alias.h, строка 89 · function

```
UnderlyingType & base::StrongAlias::operator *()
```

Границы Ctags · строки 89–89

```
89 Возвращает value_
```

<a id="sym-2001067"></a>

## base::StrongAlias::operator *

Source/ThirdParty/WebRTC/5414/Include/base/types/strong_alias.h, строка 90 · function

```
const UnderlyingType & base::StrongAlias::operator *() const
```

Границы Ctags · строки 90–90

```
90 Возвращает value_
```

<a id="sym-2001068"></a>

## base::StrongAlias::operator *

Source/ThirdParty/WebRTC/5414/Include/base/types/strong_alias.h, строка 91 · function

```
UnderlyingType && base::StrongAlias::operator *()
```

Возвращает результат std::move с аргументами value_. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 91–91

```
91 Возвращает std::move(value_)
```

<a id="sym-2001069"></a>

## base::StrongAlias::operator *

Source/ThirdParty/WebRTC/5414/Include/base/types/strong_alias.h, строка 92 · function

```
const UnderlyingType && base::StrongAlias::operator *() const
```

Возвращает результат std::move с аргументами value_. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 92–94

```
93 Возвращает std::move(value_)
```

<a id="sym-2001070"></a>

## base::StrongAlias::value

Source/ThirdParty/WebRTC/5414/Include/base/types/strong_alias.h, строка 96 · function

```
UnderlyingType & base::StrongAlias::value()
```

Границы Ctags · строки 96–96

```
96 Возвращает value_
```

<a id="sym-2001071"></a>

## base::StrongAlias::value

Source/ThirdParty/WebRTC/5414/Include/base/types/strong_alias.h, строка 97 · function

```
const UnderlyingType & base::StrongAlias::value() const
```

Границы Ctags · строки 97–97

```
97 Возвращает value_
```

<a id="sym-2001072"></a>

## base::StrongAlias::value

Source/ThirdParty/WebRTC/5414/Include/base/types/strong_alias.h, строка 98 · function

```
UnderlyingType && base::StrongAlias::value()
```

Возвращает результат std::move с аргументами value_. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 98–98

```
98 Возвращает std::move(value_)
```

<a id="sym-2001073"></a>

## base::StrongAlias::value

Source/ThirdParty/WebRTC/5414/Include/base/types/strong_alias.h, строка 99 · function

```
const UnderlyingType && base::StrongAlias::value() const
```

Возвращает результат std::move с аргументами value_. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 99–99

```
99 Возвращает std::move(value_)
```

<a id="sym-2001074"></a>

## base::StrongAlias::operator const UnderlyingType&

Source/ThirdParty/WebRTC/5414/Include/base/types/strong_alias.h, строка 101 · function

```
base::StrongAlias::operator const UnderlyingType&() const
```

Границы Ctags · строки 101–101

```
101 Возвращает value_
```

<a id="sym-2001075"></a>

## base::StrongAlias::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/types/strong_alias.h, строка 103 · function

```
bool base::StrongAlias::operator ==(const StrongAlias & other) const
```

Результат определяет оператор == для левого операнда value_ и правого операнда other.value_.

AST · строки 103–105

```
104 Возвращает value_ == other.value_
```

<a id="sym-2001076"></a>

## base::StrongAlias::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/types/strong_alias.h, строка 106 · function

```
bool base::StrongAlias::operator !=(const StrongAlias & other) const
```

Результат определяет оператор != для левого операнда value_ и правого операнда other.value_.

AST · строки 106–108

```
107 Возвращает value_ != other.value_
```

<a id="sym-2001077"></a>

## base::StrongAlias::operator <

Source/ThirdParty/WebRTC/5414/Include/base/types/strong_alias.h, строка 109 · function

```
bool base::StrongAlias::operator <(const StrongAlias & other) const
```

Результат определяет оператор < для левого операнда value_ и правого операнда other.value_.

AST · строки 109–111

```
110 Возвращает value_ < other.value_
```

<a id="sym-2001078"></a>

## base::StrongAlias::operator <=

Source/ThirdParty/WebRTC/5414/Include/base/types/strong_alias.h, строка 112 · function

```
bool base::StrongAlias::operator <=(const StrongAlias & other) const
```

Результат определяет оператор <= для левого операнда value_ и правого операнда other.value_.

AST · строки 112–114

```
113 Возвращает value_ <= other.value_
```

<a id="sym-2001079"></a>

## base::StrongAlias::operator >

Source/ThirdParty/WebRTC/5414/Include/base/types/strong_alias.h, строка 115 · function

```
bool base::StrongAlias::operator >(const StrongAlias & other) const
```

Результат определяет оператор > для левого операнда value_ и правого операнда other.value_.

AST · строки 115–117

```
116 Возвращает value_ > other.value_
```

<a id="sym-2001080"></a>

## base::StrongAlias::operator >=

Source/ThirdParty/WebRTC/5414/Include/base/types/strong_alias.h, строка 118 · function

```
bool base::StrongAlias::operator >=(const StrongAlias & other) const
```

Результат определяет оператор >= для левого операнда value_ и правого операнда other.value_.

AST · строки 118–120

```
119 Возвращает value_ >= other.value_
```

<a id="sym-2001081"></a>

## base::StrongAlias::Hasher::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/types/strong_alias.h, строка 136 · function

```
result_type base::StrongAlias::Hasher::operator ()(const argument_type & id) const
```

AST · строки 136–138

```
137 Возвращает std::hash<UnderlyingType>()(id.value())
```

<a id="sym-2001082"></a>

## base::StrongAlias::WriteIntoTrace

Source/ThirdParty/WebRTC/5414/Include/base/types/strong_alias.h, строка 144 · function

```
perfetto::check_traced_value_support<U>::type base::StrongAlias::WriteIntoTrace(perfetto::TracedValue && context) const
```

AST · строки 144–147

```
146 Вызывает perfetto::WriteIntoTracedValue(std::move(context), value_)
```

<a id="sym-2001083"></a>

## base::operator <<

Source/ThirdParty/WebRTC/5414/Include/base/types/strong_alias.h, строка 158 · function

```
std::ostream & base::operator <<(std::ostream & stream,const StrongAlias<TagType,UnderlyingType> & alias)
```

Границы Ctags · строки 158–161

```
160 Возвращает stream << alias.value()
```

<a id="sym-2001084"></a>

## base::TokenType::TokenType

Source/ThirdParty/WebRTC/5414/Include/base/types/token_type.h, строка 26 · function

```
base::TokenType::TokenType()
```

AST · строки 26–26

```
26 Инициализирует — : Super(UnguessableToken::Create())
26 Пустое тело функции.
```

<a id="sym-2001085"></a>

## base::TokenType::TokenType

Source/ThirdParty/WebRTC/5414/Include/base/types/token_type.h, строка 27 · function

```
base::TokenType::TokenType(const UnguessableToken & token)
```

AST · строки 27–32

```
27 Инициализирует — : Super(token)
31 Вызывает CHECK(!token.is_empty())
```

<a id="sym-2001086"></a>

## base::TokenType::TokenType

Source/ThirdParty/WebRTC/5414/Include/base/types/token_type.h, строка 33 · prototype

```
base::TokenType::TokenType(const TokenType & token)
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2001087"></a>

## base::TokenType::TokenType

Source/ThirdParty/WebRTC/5414/Include/base/types/token_type.h, строка 34 · prototype

```
base::TokenType::TokenType(TokenType && token)
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2001088"></a>

## base::TokenType::operator =

Source/ThirdParty/WebRTC/5414/Include/base/types/token_type.h, строка 35 · prototype

```
TokenType & base::TokenType::operator =(const TokenType & token)
```

Явное объявление · строки 35–35

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2001089"></a>

## base::TokenType::operator =

Source/ThirdParty/WebRTC/5414/Include/base/types/token_type.h, строка 36 · prototype

```
TokenType & base::TokenType::operator =(TokenType && token)
```

Явное объявление · строки 36–36

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2001090"></a>

## base::TokenType::Hasher::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/types/token_type.h, строка 45 · function

```
result_type base::TokenType::Hasher::operator ()(const argument_type & token) const
```

AST · строки 45–47

```
46 Возвращает UnguessableTokenHash()(token.value())
```

<a id="sym-2001091"></a>

## base::TokenType::ToString

Source/ThirdParty/WebRTC/5414/Include/base/types/token_type.h, строка 51 · function

```
std::string base::TokenType::ToString() const
```

AST · строки 51–51

```
51 Возвращает this->value().ToString()
```

<a id="sym-2001092"></a>

## base::UnguessableToken::Create

Source/ThirdParty/WebRTC/5414/Include/base/unguessable_token.h, строка 51 · prototype

```
UnguessableToken base::UnguessableToken::Create()
```

Комментарий исходника

```
Create a unique UnguessableToken.
```

<a id="sym-2001093"></a>

## base::UnguessableToken::Null

Source/ThirdParty/WebRTC/5414/Include/base/unguessable_token.h, строка 57 · prototype

```
const UnguessableToken & base::UnguessableToken::Null()
```

Комментарий исходника

```
Returns a reference to a global null UnguessableToken. This should only be
used for functions that need to return a reference to an UnguessableToken,
and should not be used as a general-purpose substitute for invoking the
default constructor.
```

<a id="sym-2001094"></a>

## base::UnguessableToken::Deserialize

Source/ThirdParty/WebRTC/5414/Include/base/unguessable_token.h, строка 64 · prototype

```
UnguessableToken base::UnguessableToken::Deserialize(uint64_t high,uint64_t low)
```

Комментарий исходника

```
Return a UnguessableToken built from the high/low bytes provided.
It should only be used in deserialization scenarios.

NOTE: If the deserialized token is empty, it means that it was never
initialized via Create(). This is a security issue, and should be handled.
```

<a id="sym-2001095"></a>

## base::UnguessableToken::UnguessableToken

Source/ThirdParty/WebRTC/5414/Include/base/unguessable_token.h, строка 68 · prototype

```
base::UnguessableToken::UnguessableToken()
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2001096"></a>

## base::UnguessableToken::UnguessableToken

Source/ThirdParty/WebRTC/5414/Include/base/unguessable_token.h, строка 70 · prototype

```
base::UnguessableToken::UnguessableToken(const UnguessableToken &)
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2001097"></a>

## base::UnguessableToken::operator =

Source/ThirdParty/WebRTC/5414/Include/base/unguessable_token.h, строка 71 · prototype

```
UnguessableToken & base::UnguessableToken::operator =(const UnguessableToken &)
```

Явное объявление · строки 71–71

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2001098"></a>

## base::UnguessableToken::UnguessableToken

Source/ThirdParty/WebRTC/5414/Include/base/unguessable_token.h, строка 72 · prototype

```
base::UnguessableToken::UnguessableToken(UnguessableToken &&)
```

Явное объявление · строки 72–72

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2001099"></a>

## base::UnguessableToken::operator =

Source/ThirdParty/WebRTC/5414/Include/base/unguessable_token.h, строка 73 · prototype

```
UnguessableToken & base::UnguessableToken::operator =(UnguessableToken &&)
```

Явное объявление · строки 73–73

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2001100"></a>

## base::UnguessableToken::GetHighForSerialization

Source/ThirdParty/WebRTC/5414/Include/base/unguessable_token.h, строка 76 · function

```
uint64_t base::UnguessableToken::GetHighForSerialization() const
```

AST · строки 76–79

```
77 Вызывает DCHECK(!is_empty())
78 Возвращает token_.high()
```

<a id="sym-2001101"></a>

## base::UnguessableToken::GetLowForSerialization

Source/ThirdParty/WebRTC/5414/Include/base/unguessable_token.h, строка 82 · function

```
uint64_t base::UnguessableToken::GetLowForSerialization() const
```

AST · строки 82–85

```
83 Вызывает DCHECK(!is_empty())
84 Возвращает token_.low()
```

<a id="sym-2001102"></a>

## base::UnguessableToken::is_empty

Source/ThirdParty/WebRTC/5414/Include/base/unguessable_token.h, строка 87 · function

```
bool base::UnguessableToken::is_empty() const
```

Возвращает результат token_.is_zero без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–87

```
87 Возвращает token_.is_zero()
```

<a id="sym-2001103"></a>

## base::UnguessableToken::ToString

Source/ThirdParty/WebRTC/5414/Include/base/unguessable_token.h, строка 90 · function

```
std::string base::UnguessableToken::ToString() const
```

Возвращает результат token_.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–90

```
90 Возвращает token_.ToString()
```

<a id="sym-2001104"></a>

## base::UnguessableToken::operator bool

Source/ThirdParty/WebRTC/5414/Include/base/unguessable_token.h, строка 92 · function

```
base::UnguessableToken::operator bool() const
```

Границы Ctags · строки 92–92

```
92 Возвращает !is_empty()
```

<a id="sym-2001105"></a>

## base::UnguessableToken::AsBytes

Source/ThirdParty/WebRTC/5414/Include/base/unguessable_token.h, строка 94 · function

```
span<const uint8_t,16> base::UnguessableToken::AsBytes() const
```

Возвращает результат token_.AsBytes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–94

```
94 Возвращает token_.AsBytes()
```

<a id="sym-2001106"></a>

## base::UnguessableToken::operator <

Source/ThirdParty/WebRTC/5414/Include/base/unguessable_token.h, строка 96 · function

```
bool base::UnguessableToken::operator <(const UnguessableToken & other) const
```

Результат определяет оператор < для левого операнда token_ и правого операнда other.token_.

AST · строки 96–98

```
97 Возвращает token_ < other.token_
```

<a id="sym-2001107"></a>

## base::UnguessableToken::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/unguessable_token.h, строка 100 · prototype

```
bool base::UnguessableToken::operator ==(const UnguessableToken & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001108"></a>

## base::UnguessableToken::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/unguessable_token.h, строка 102 · function

```
bool base::UnguessableToken::operator !=(const UnguessableToken & other) const
```

AST · строки 102–104

```
103 Возвращает !(*this == other)
```

<a id="sym-2001109"></a>

## base::UnguessableToken::CreateForTesting

Source/ThirdParty/WebRTC/5414/Include/base/unguessable_token.h, строка 107 · function

```
UnguessableToken base::UnguessableToken::CreateForTesting(uint64_t high,uint64_t low)
```

Возвращает результат Deserialize с аргументами high, low. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–109

```
108 Возвращает Deserialize(high, low)
```

<a id="sym-2001110"></a>

## base::UnguessableToken::UnguessableToken

Source/ThirdParty/WebRTC/5414/Include/base/unguessable_token.h, строка 114 · prototype

```
base::UnguessableToken::UnguessableToken(const Token & token)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001111"></a>

## base::operator <<

Source/ThirdParty/WebRTC/5414/Include/base/unguessable_token.h, строка 119 · prototype

```
BASE_EXPORT std::ostream & base::operator <<(std::ostream & out,const UnguessableToken & token)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001112"></a>

## base::UnguessableTokenHash::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/unguessable_token.h, строка 124 · function

```
size_t base::UnguessableTokenHash::operator ()(const base::UnguessableToken & token) const
```

AST · строки 124–127

```
125 Вызывает DCHECK(token)
126 Возвращает TokenHash()(token.token_)
```

<a id="sym-2001113"></a>

## base::detail::dict_iterator::pointer::pointer

Source/ThirdParty/WebRTC/5414/Include/base/value_iterators.h, строка 38 · prototype

```
base::detail::dict_iterator::pointer::pointer(const reference & ref)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001114"></a>

## base::detail::dict_iterator::pointer::pointer

Source/ThirdParty/WebRTC/5414/Include/base/value_iterators.h, строка 39 · prototype

```
base::detail::dict_iterator::pointer::pointer(const pointer & ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001115"></a>

## base::detail::dict_iterator::pointer::operator =

Source/ThirdParty/WebRTC/5414/Include/base/value_iterators.h, строка 40 · prototype

```
pointer & base::detail::dict_iterator::pointer::operator =(const pointer & ptr)
```

Явное объявление · строки 40–40

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2001116"></a>

## base::detail::dict_iterator::pointer::operator ->

Source/ThirdParty/WebRTC/5414/Include/base/value_iterators.h, строка 42 · function

```
reference * base::detail::dict_iterator::pointer::operator ->()
```

Применяет унарный оператор & к ref_ и возвращает результат.

AST · строки 42–42

```
42 Возвращает &ref_
```

<a id="sym-2001117"></a>

## base::detail::dict_iterator::dict_iterator

Source/ThirdParty/WebRTC/5414/Include/base/value_iterators.h, строка 48 · prototype

```
base::detail::dict_iterator::dict_iterator(DictStorage::iterator dict_iter)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001118"></a>

## base::detail::dict_iterator::dict_iterator

Source/ThirdParty/WebRTC/5414/Include/base/value_iterators.h, строка 49 · prototype

```
base::detail::dict_iterator::dict_iterator(const dict_iterator & dict_iter)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001119"></a>

## base::detail::dict_iterator::operator =

Source/ThirdParty/WebRTC/5414/Include/base/value_iterators.h, строка 50 · prototype

```
dict_iterator & base::detail::dict_iterator::operator =(const dict_iterator & dict_iter)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001120"></a>

## base::detail::dict_iterator::~dict_iterator

Source/ThirdParty/WebRTC/5414/Include/base/value_iterators.h, строка 51 · prototype

```
base::detail::dict_iterator::~dict_iterator()
```

Реализация для этой записи пока не установлена.

<a id="sym-2001121"></a>

## base::detail::dict_iterator::operator *

Source/ThirdParty/WebRTC/5414/Include/base/value_iterators.h, строка 53 · prototype

```
reference base::detail::dict_iterator::operator *()
```

Реализация для этой записи пока не установлена.

<a id="sym-2001122"></a>

## base::detail::dict_iterator::operator ->

Source/ThirdParty/WebRTC/5414/Include/base/value_iterators.h, строка 54 · prototype

```
pointer base::detail::dict_iterator::operator ->()
```

Реализация для этой записи пока не установлена.

<a id="sym-2001123"></a>

## base::detail::dict_iterator::operator ++

Source/ThirdParty/WebRTC/5414/Include/base/value_iterators.h, строка 56 · prototype

```
dict_iterator & base::detail::dict_iterator::operator ++()
```

Реализация для этой записи пока не установлена.

<a id="sym-2001124"></a>

## base::detail::dict_iterator::operator ++

Source/ThirdParty/WebRTC/5414/Include/base/value_iterators.h, строка 57 · prototype

```
dict_iterator base::detail::dict_iterator::operator ++(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001125"></a>

## base::detail::dict_iterator::operator --

Source/ThirdParty/WebRTC/5414/Include/base/value_iterators.h, строка 58 · prototype

```
dict_iterator & base::detail::dict_iterator::operator --()
```

Реализация для этой записи пока не установлена.

<a id="sym-2001126"></a>

## base::detail::dict_iterator::operator --

Source/ThirdParty/WebRTC/5414/Include/base/value_iterators.h, строка 59 · prototype

```
dict_iterator base::detail::dict_iterator::operator --(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001127"></a>

## base::detail::dict_iterator::GetUnderlyingIteratorDoNotUse

Source/ThirdParty/WebRTC/5414/Include/base/value_iterators.h, строка 70 · function

```
const DictStorage::iterator & base::detail::dict_iterator::GetUnderlyingIteratorDoNotUse()
```

Границы Ctags · строки 70–72

```
71 Возвращает dict_iter_
```

<a id="sym-2001128"></a>

## base::detail::const_dict_iterator::pointer::pointer

Source/ThirdParty/WebRTC/5414/Include/base/value_iterators.h, строка 92 · prototype

```
base::detail::const_dict_iterator::pointer::pointer(const reference & ref)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001129"></a>

## base::detail::const_dict_iterator::pointer::pointer

Source/ThirdParty/WebRTC/5414/Include/base/value_iterators.h, строка 93 · prototype

```
base::detail::const_dict_iterator::pointer::pointer(const pointer & ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001130"></a>

## base::detail::const_dict_iterator::pointer::operator =

Source/ThirdParty/WebRTC/5414/Include/base/value_iterators.h, строка 94 · prototype

```
pointer & base::detail::const_dict_iterator::pointer::operator =(const pointer & ptr)
```

Явное объявление · строки 94–94

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2001131"></a>

## base::detail::const_dict_iterator::pointer::operator ->

Source/ThirdParty/WebRTC/5414/Include/base/value_iterators.h, строка 96 · function

```
const reference * base::detail::const_dict_iterator::pointer::operator ->() const
```

Применяет унарный оператор & к ref_ и возвращает результат.

AST · строки 96–96

```
96 Возвращает &ref_
```

<a id="sym-2001132"></a>

## base::detail::const_dict_iterator::const_dict_iterator

Source/ThirdParty/WebRTC/5414/Include/base/value_iterators.h, строка 102 · prototype

```
base::detail::const_dict_iterator::const_dict_iterator(DictStorage::const_iterator dict_iter)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001133"></a>

## base::detail::const_dict_iterator::const_dict_iterator

Source/ThirdParty/WebRTC/5414/Include/base/value_iterators.h, строка 103 · prototype

```
base::detail::const_dict_iterator::const_dict_iterator(const const_dict_iterator & dict_iter)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001134"></a>

## base::detail::const_dict_iterator::operator =

Source/ThirdParty/WebRTC/5414/Include/base/value_iterators.h, строка 104 · prototype

```
const_dict_iterator & base::detail::const_dict_iterator::operator =(const const_dict_iterator & dict_iter)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001135"></a>

## base::detail::const_dict_iterator::~const_dict_iterator

Source/ThirdParty/WebRTC/5414/Include/base/value_iterators.h, строка 105 · prototype

```
base::detail::const_dict_iterator::~const_dict_iterator()
```

Реализация для этой записи пока не установлена.

<a id="sym-2001136"></a>

## base::detail::const_dict_iterator::operator *

Source/ThirdParty/WebRTC/5414/Include/base/value_iterators.h, строка 107 · prototype

```
reference base::detail::const_dict_iterator::operator *() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001137"></a>

## base::detail::const_dict_iterator::operator ->

Source/ThirdParty/WebRTC/5414/Include/base/value_iterators.h, строка 108 · prototype

```
pointer base::detail::const_dict_iterator::operator ->() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001138"></a>

## base::detail::const_dict_iterator::operator ++

Source/ThirdParty/WebRTC/5414/Include/base/value_iterators.h, строка 110 · prototype

```
const_dict_iterator & base::detail::const_dict_iterator::operator ++()
```

Реализация для этой записи пока не установлена.

<a id="sym-2001139"></a>

## base::detail::const_dict_iterator::operator ++

Source/ThirdParty/WebRTC/5414/Include/base/value_iterators.h, строка 111 · prototype

```
const_dict_iterator base::detail::const_dict_iterator::operator ++(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001140"></a>

## base::detail::const_dict_iterator::operator --

Source/ThirdParty/WebRTC/5414/Include/base/value_iterators.h, строка 112 · prototype

```
const_dict_iterator & base::detail::const_dict_iterator::operator --()
```

Реализация для этой записи пока не установлена.

<a id="sym-2001141"></a>

## base::detail::const_dict_iterator::operator --

Source/ThirdParty/WebRTC/5414/Include/base/value_iterators.h, строка 113 · prototype

```
const_dict_iterator base::detail::const_dict_iterator::operator --(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001142"></a>

## base::detail::const_dict_iterator::GetUnderlyingIteratorDoNotUse

Source/ThirdParty/WebRTC/5414/Include/base/value_iterators.h, строка 124 · function

```
const DictStorage::const_iterator & base::detail::const_dict_iterator::GetUnderlyingIteratorDoNotUse()
```

Границы Ctags · строки 124–126

```
125 Возвращает dict_iter_
```

<a id="sym-2001143"></a>

## base::detail::dict_iterator_proxy::dict_iterator_proxy

Source/ThirdParty/WebRTC/5414/Include/base/value_iterators.h, строка 151 · prototype

```
base::detail::dict_iterator_proxy::dict_iterator_proxy(DictStorage * storage)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001144"></a>

## base::detail::dict_iterator_proxy::size

Source/ThirdParty/WebRTC/5414/Include/base/value_iterators.h, строка 153 · prototype

```
size_type base::detail::dict_iterator_proxy::size() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001145"></a>

## base::detail::dict_iterator_proxy::begin

Source/ThirdParty/WebRTC/5414/Include/base/value_iterators.h, строка 155 · prototype

```
iterator base::detail::dict_iterator_proxy::begin()
```

Реализация для этой записи пока не установлена.

<a id="sym-2001146"></a>

## base::detail::dict_iterator_proxy::begin

Source/ThirdParty/WebRTC/5414/Include/base/value_iterators.h, строка 156 · prototype

```
const_iterator base::detail::dict_iterator_proxy::begin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001147"></a>

## base::detail::dict_iterator_proxy::end

Source/ThirdParty/WebRTC/5414/Include/base/value_iterators.h, строка 157 · prototype

```
iterator base::detail::dict_iterator_proxy::end()
```

Реализация для этой записи пока не установлена.

<a id="sym-2001148"></a>

## base::detail::dict_iterator_proxy::end

Source/ThirdParty/WebRTC/5414/Include/base/value_iterators.h, строка 158 · prototype

```
const_iterator base::detail::dict_iterator_proxy::end() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001149"></a>

## base::detail::dict_iterator_proxy::rbegin

Source/ThirdParty/WebRTC/5414/Include/base/value_iterators.h, строка 160 · prototype

```
reverse_iterator base::detail::dict_iterator_proxy::rbegin()
```

Реализация для этой записи пока не установлена.

<a id="sym-2001150"></a>

## base::detail::dict_iterator_proxy::rbegin

Source/ThirdParty/WebRTC/5414/Include/base/value_iterators.h, строка 161 · prototype

```
const_reverse_iterator base::detail::dict_iterator_proxy::rbegin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001151"></a>

## base::detail::dict_iterator_proxy::rend

Source/ThirdParty/WebRTC/5414/Include/base/value_iterators.h, строка 162 · prototype

```
reverse_iterator base::detail::dict_iterator_proxy::rend()
```

Реализация для этой записи пока не установлена.

<a id="sym-2001152"></a>

## base::detail::dict_iterator_proxy::rend

Source/ThirdParty/WebRTC/5414/Include/base/value_iterators.h, строка 163 · prototype

```
const_reverse_iterator base::detail::dict_iterator_proxy::rend() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001153"></a>

## base::detail::dict_iterator_proxy::cbegin

Source/ThirdParty/WebRTC/5414/Include/base/value_iterators.h, строка 165 · prototype

```
const_dict_iterator base::detail::dict_iterator_proxy::cbegin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001154"></a>

## base::detail::dict_iterator_proxy::cend

Source/ThirdParty/WebRTC/5414/Include/base/value_iterators.h, строка 166 · prototype

```
const_dict_iterator base::detail::dict_iterator_proxy::cend() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001155"></a>

## base::detail::dict_iterator_proxy::crbegin

Source/ThirdParty/WebRTC/5414/Include/base/value_iterators.h, строка 167 · prototype

```
const_reverse_iterator base::detail::dict_iterator_proxy::crbegin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001156"></a>

## base::detail::dict_iterator_proxy::crend

Source/ThirdParty/WebRTC/5414/Include/base/value_iterators.h, строка 168 · prototype

```
const_reverse_iterator base::detail::dict_iterator_proxy::crend() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001157"></a>

## base::detail::const_dict_iterator_proxy::const_dict_iterator_proxy

Source/ThirdParty/WebRTC/5414/Include/base/value_iterators.h, строка 192 · prototype

```
base::detail::const_dict_iterator_proxy::const_dict_iterator_proxy(const DictStorage * storage)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001158"></a>

## base::detail::const_dict_iterator_proxy::size

Source/ThirdParty/WebRTC/5414/Include/base/value_iterators.h, строка 194 · prototype

```
size_type base::detail::const_dict_iterator_proxy::size() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001159"></a>

## base::detail::const_dict_iterator_proxy::begin

Source/ThirdParty/WebRTC/5414/Include/base/value_iterators.h, строка 196 · prototype

```
const_iterator base::detail::const_dict_iterator_proxy::begin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001160"></a>

## base::detail::const_dict_iterator_proxy::end

Source/ThirdParty/WebRTC/5414/Include/base/value_iterators.h, строка 197 · prototype

```
const_iterator base::detail::const_dict_iterator_proxy::end() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001161"></a>

## base::detail::const_dict_iterator_proxy::rbegin

Source/ThirdParty/WebRTC/5414/Include/base/value_iterators.h, строка 199 · prototype

```
const_reverse_iterator base::detail::const_dict_iterator_proxy::rbegin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001162"></a>

## base::detail::const_dict_iterator_proxy::rend

Source/ThirdParty/WebRTC/5414/Include/base/value_iterators.h, строка 200 · prototype

```
const_reverse_iterator base::detail::const_dict_iterator_proxy::rend() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001163"></a>

## base::detail::const_dict_iterator_proxy::cbegin

Source/ThirdParty/WebRTC/5414/Include/base/value_iterators.h, строка 202 · prototype

```
const_iterator base::detail::const_dict_iterator_proxy::cbegin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001164"></a>

## base::detail::const_dict_iterator_proxy::cend

Source/ThirdParty/WebRTC/5414/Include/base/value_iterators.h, строка 203 · prototype

```
const_iterator base::detail::const_dict_iterator_proxy::cend() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001165"></a>

## base::detail::const_dict_iterator_proxy::crbegin

Source/ThirdParty/WebRTC/5414/Include/base/value_iterators.h, строка 204 · prototype

```
const_reverse_iterator base::detail::const_dict_iterator_proxy::crbegin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001166"></a>

## base::detail::const_dict_iterator_proxy::crend

Source/ThirdParty/WebRTC/5414/Include/base/value_iterators.h, строка 205 · prototype

```
const_reverse_iterator base::detail::const_dict_iterator_proxy::crend() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001167"></a>

## base::Value::FromUniquePtrValue

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 243 · prototype

```
Value base::Value::FromUniquePtrValue(std::unique_ptr<Value> val)
```

Комментарий исходника

```
Adaptors for converting from the old way to the new way and vice versa.
```

<a id="sym-2001168"></a>

## base::Value::ToUniquePtrValue

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 244 · prototype

```
std::unique_ptr<Value> base::Value::ToUniquePtrValue(Value val)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001169"></a>

## base::Value::AsDictionaryValue

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 245 · prototype

```
const DictionaryValue & base::Value::AsDictionaryValue(const Value & val)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001170"></a>

## base::Value::AsListValue

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 246 · prototype

```
const ListValue & base::Value::AsListValue(const Value & val)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001171"></a>

## base::Value::Value

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 248 · prototype

```
base::Value::Value()
```

Реализация для этой записи пока не установлена.

<a id="sym-2001172"></a>

## base::Value::Value

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 250 · prototype

```
base::Value::Value(Value &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001173"></a>

## base::Value::operator =

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 251 · prototype

```
Value & base::Value::operator =(Value &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001174"></a>

## base::Value::Value

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 254 · prototype

```
base::Value::Value(const Value &)
```

Явное объявление · строки 254–254

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2001175"></a>

## base::Value::operator =

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 255 · prototype

```
Value & base::Value::operator =(const Value &)
```

Явное объявление · строки 255–255

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2001176"></a>

## base::Value::Clone

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 258 · prototype

```
Value base::Value::Clone() const
```

Комментарий исходника

```
Creates a deep copy of this value.
```

<a id="sym-2001177"></a>

## base::Value::Value

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 262 · prototype

```
base::Value::Value(Type type)
```

Комментарий исходника

```
Creates a `Value` of `type`. The data of the corresponding type will be
default constructed.
```

<a id="sym-2001178"></a>

## base::Value::Value

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 265 · prototype

```
base::Value::Value(bool value)
```

Комментарий исходника

```
Constructor for `Value::Type::BOOLEAN`.
```

<a id="sym-2001179"></a>

## base::Value::Value

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 276 · prototype

```
base::Value::Value(const T *)
```

Явное объявление · строки 276–276

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2001180"></a>

## base::Value::Value

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 279 · prototype

```
base::Value::Value(int value)
```

Комментарий исходника

```
Constructor for `Value::Type::INT`.
```

<a id="sym-2001181"></a>

## base::Value::Value

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 282 · prototype

```
base::Value::Value(double value)
```

Комментарий исходника

```
Constructor for `Value::Type::DOUBLE`.
```

<a id="sym-2001182"></a>

## base::Value::Value

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 285 · prototype

```
base::Value::Value(StringPiece value)
```

Комментарий исходника

```
Constructors for `Value::Type::STRING`.
```

<a id="sym-2001183"></a>

## base::Value::Value

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 286 · prototype

```
base::Value::Value(StringPiece16 value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001184"></a>

## base::Value::Value

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 289 · prototype

```
base::Value::Value(const char * value)
```

Комментарий исходника

```
`char*` and `char16_t*` are needed to provide a more specific overload than
the deleted `const T*` overload above.
```

<a id="sym-2001185"></a>

## base::Value::Value

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 290 · prototype

```
base::Value::Value(const char16_t * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001186"></a>

## base::Value::Value

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 292 · prototype

```
base::Value::Value(std::string && value)
```

Комментарий исходника

```
`std::string&&` allows for efficient move construction.
```

<a id="sym-2001187"></a>

## base::Value::Value

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 295 · prototype

```
base::Value::Value(const std::vector<char> & value)
```

Комментарий исходника

```
Constructors for `Value::Type::BINARY`.
```

<a id="sym-2001188"></a>

## base::Value::Value

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 296 · prototype

```
base::Value::Value(base::span<const uint8_t> value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001189"></a>

## base::Value::Value

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 297 · prototype

```
base::Value::Value(BlobStorage && value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001190"></a>

## base::Value::Value

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 300 · prototype

```
base::Value::Value(Dict && value)
```

Комментарий исходника

```
Constructor for `Value::Type::DICT`.
```

<a id="sym-2001191"></a>

## base::Value::Value

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 303 · prototype

```
base::Value::Value(List && value)
```

Комментарий исходника

```
Constructor for `Value::Type::LIST`.
```

<a id="sym-2001192"></a>

## base::Value::~Value

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 305 · prototype

```
base::Value::~Value()
```

Реализация для этой записи пока не установлена.

<a id="sym-2001193"></a>

## base::Value::GetTypeName

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 308 · prototype

```
const char * base::Value::GetTypeName(Type type)
```

Комментарий исходника

```
Returns the name for a given `type`.
```

<a id="sym-2001194"></a>

## base::Value::type

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 311 · function

```
Type base::Value::type() const
```

AST · строки 311–311

```
311 Возвращает static_cast<Type>(data_.index())
```

<a id="sym-2001195"></a>

## base::Value::is_none

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 314 · function

```
bool base::Value::is_none() const
```

AST · строки 314–314

```
314 Возвращает type() == Type::NONE
```

<a id="sym-2001196"></a>

## base::Value::is_bool

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 315 · function

```
bool base::Value::is_bool() const
```

AST · строки 315–315

```
315 Возвращает type() == Type::BOOLEAN
```

<a id="sym-2001197"></a>

## base::Value::is_int

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 316 · function

```
bool base::Value::is_int() const
```

AST · строки 316–316

```
316 Возвращает type() == Type::INTEGER
```

<a id="sym-2001198"></a>

## base::Value::is_double

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 317 · function

```
bool base::Value::is_double() const
```

AST · строки 317–317

```
317 Возвращает type() == Type::DOUBLE
```

<a id="sym-2001199"></a>

## base::Value::is_string

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 318 · function

```
bool base::Value::is_string() const
```

AST · строки 318–318

```
318 Возвращает type() == Type::STRING
```

<a id="sym-2001200"></a>

## base::Value::is_blob

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 319 · function

```
bool base::Value::is_blob() const
```

AST · строки 319–319

```
319 Возвращает type() == Type::BINARY
```

<a id="sym-2001201"></a>

## base::Value::is_dict

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 320 · function

```
bool base::Value::is_dict() const
```

AST · строки 320–320

```
320 Возвращает type() == Type::DICT
```

<a id="sym-2001202"></a>

## base::Value::is_list

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 321 · function

```
bool base::Value::is_list() const
```

AST · строки 321–321

```
321 Возвращает type() == Type::LIST
```

<a id="sym-2001203"></a>

## base::Value::GetIfBool

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 327 · prototype

```
absl::optional<bool> base::Value::GetIfBool() const
```

Комментарий исходника

```
Returns the stored data if the type matches, or `absl::nullopt`/`nullptr`
otherwise. `bool`, `int`, and `double` are returned in a wrapped
`absl::optional`; blobs, `Value::Dict`, and `Value::List` are returned by
pointer.
```

<a id="sym-2001204"></a>

## base::Value::GetIfInt

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 328 · prototype

```
absl::optional<int> base::Value::GetIfInt() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001205"></a>

## base::Value::GetIfDouble

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 331 · prototype

```
absl::optional<double> base::Value::GetIfDouble() const
```

Комментарий исходника

```
Returns a non-null value for both `Value::Type::DOUBLE` and
`Value::Type::INT`, converting the latter to a double.
```

<a id="sym-2001206"></a>

## base::Value::GetIfString

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 332 · prototype

```
const std::string * base::Value::GetIfString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001207"></a>

## base::Value::GetIfString

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 333 · prototype

```
std::string * base::Value::GetIfString()
```

Реализация для этой записи пока не установлена.

<a id="sym-2001208"></a>

## base::Value::GetIfBlob

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 334 · prototype

```
const BlobStorage * base::Value::GetIfBlob() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001209"></a>

## base::Value::GetIfDict

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 335 · prototype

```
const Dict * base::Value::GetIfDict() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001210"></a>

## base::Value::GetIfDict

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 336 · prototype

```
Dict * base::Value::GetIfDict()
```

Реализация для этой записи пока не установлена.

<a id="sym-2001211"></a>

## base::Value::GetIfList

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 337 · prototype

```
const List * base::Value::GetIfList() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001212"></a>

## base::Value::GetIfList

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 338 · prototype

```
List * base::Value::GetIfList()
```

Реализация для этой записи пока не установлена.

<a id="sym-2001213"></a>

## base::Value::GetBool

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 343 · prototype

```
bool base::Value::GetBool() const
```

Комментарий исходника

```
Similar to the `GetIf...()` variants above, but fails with a `CHECK()` on a
type mismatch. `bool`, `int`, and `double` are returned by value; blobs,
`Value::Dict`, and `Value::List` are returned by reference.
```

<a id="sym-2001214"></a>

## base::Value::GetInt

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 344 · prototype

```
int base::Value::GetInt() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001215"></a>

## base::Value::GetDouble

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 347 · prototype

```
double base::Value::GetDouble() const
```

Комментарий исходника

```
Returns a value for both `Value::Type::DOUBLE` and `Value::Type::INT`,
converting the latter to a double.
```

<a id="sym-2001216"></a>

## base::Value::GetString

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 348 · prototype

```
const std::string & base::Value::GetString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001217"></a>

## base::Value::GetString

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 349 · prototype

```
std::string & base::Value::GetString()
```

Реализация для этой записи пока не установлена.

<a id="sym-2001218"></a>

## base::Value::GetBlob

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 350 · prototype

```
const BlobStorage & base::Value::GetBlob() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001219"></a>

## base::Value::GetDict

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 351 · prototype

```
const Dict & base::Value::GetDict() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1127](symbols-2002.md#sym-2001457) · [строка 1128](symbols-2002.md#sym-2001458)

<a id="sym-2001220"></a>

## base::Value::GetDict

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 352 · prototype

```
Dict & base::Value::GetDict()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1127](symbols-2002.md#sym-2001457) · [строка 1128](symbols-2002.md#sym-2001458)

<a id="sym-2001221"></a>

## base::Value::GetList

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 353 · prototype

```
const List & base::Value::GetList() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1129](symbols-2002.md#sym-2001459) · [строка 1130](symbols-2002.md#sym-2001460)

<a id="sym-2001222"></a>

## base::Value::GetList

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 354 · prototype

```
List & base::Value::GetList()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1129](symbols-2002.md#sym-2001459) · [строка 1130](symbols-2002.md#sym-2001460)

<a id="sym-2001223"></a>

## base::Value::TakeString

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 361 · prototype

```
std::string base::Value::TakeString()
```

Комментарий исходника

```
Transfers ownership of the underlying value. Similarly to `Get...()`
variants above, fails with a `CHECK()` on a type mismatch. After
transferring the ownership `*this` is in a valid, but unspecified, state.
Prefer over `std::move(value.Get...())` so clang-tidy can warn about
potential use-after-move mistakes.
```

<a id="sym-2001224"></a>

## base::Value::TakeDict

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 362 · prototype

```
Dict base::Value::TakeDict()
```

Реализация для этой записи пока не установлена.

<a id="sym-2001225"></a>

## base::Value::TakeList

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 363 · prototype

```
List base::Value::TakeList()
```

Реализация для этой записи пока не установлена.

<a id="sym-2001226"></a>

## base::Value::Dict::Dict

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 371 · prototype

```
base::Value::Dict::Dict()
```

Вхождение вызова · строки 371–371

```
371 В теле другой функции вызывается Dict(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2001227"></a>

## base::Value::Dict::Dict

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 373 · prototype

```
base::Value::Dict::Dict(Dict &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001228"></a>

## base::Value::Dict::operator =

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 374 · prototype

```
Dict & base::Value::Dict::operator =(Dict &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001229"></a>

## base::Value::Dict::Dict

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 377 · prototype

```
base::Value::Dict::Dict(const Dict &)
```

Явное объявление · строки 377–377

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2001230"></a>

## base::Value::Dict::operator =

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 378 · prototype

```
Dict & base::Value::Dict::operator =(const Dict &)
```

Явное объявление · строки 378–378

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2001231"></a>

## base::Value::Dict::Dict

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 385 · function

```
base::Value::Dict::Dict(std::move_iterator<IteratorType> first,std::move_iterator<IteratorType> last)
```

AST · строки 385–400

```
389 Объявляет — std::vector<std::pair<std::string, std::unique_ptr<Value>>> values;
390 Цикл — for (auto current = first; current != last; ++current)
394   Объявляет — auto value = *current;
395   Вызывает values.emplace_back(std::move(value.first), std::make_unique<Value>(std::move(value.second)))
398 Записывает в storage_ значение flat_map<std::string, std::unique_ptr<Value>>(std::move(values))
```

<a id="sym-2001232"></a>

## base::Value::Dict::~Dict

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 402 · prototype

```
base::Value::Dict::~Dict()
```

Реализация для этой записи пока не установлена.

<a id="sym-2001233"></a>

## base::Value::Dict::empty

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 409 · prototype

```
bool base::Value::Dict::empty() const
```

Комментарий исходника

```
Returns true if there are no entries in this dictionary and false
otherwise.
```

<a id="sym-2001234"></a>

## base::Value::Dict::size

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 412 · prototype

```
size_t base::Value::Dict::size() const
```

Комментарий исходника

```
Returns the number of entries in this dictionary.
```

<a id="sym-2001235"></a>

## base::Value::Dict::begin

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 415 · prototype

```
iterator base::Value::Dict::begin()
```

Комментарий исходника

```
Returns an iterator to the first entry in this dictionary.
```

<a id="sym-2001236"></a>

## base::Value::Dict::begin

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 416 · prototype

```
const_iterator base::Value::Dict::begin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001237"></a>

## base::Value::Dict::cbegin

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 417 · prototype

```
const_iterator base::Value::Dict::cbegin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001238"></a>

## base::Value::Dict::end

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 421 · prototype

```
iterator base::Value::Dict::end()
```

Комментарий исходника

```
Returns an iterator following the last entry in this dictionary. May not
be dereferenced.
```

<a id="sym-2001239"></a>

## base::Value::Dict::end

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 422 · prototype

```
const_iterator base::Value::Dict::end() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001240"></a>

## base::Value::Dict::cend

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 423 · prototype

```
const_iterator base::Value::Dict::cend() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001241"></a>

## base::Value::Dict::contains

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 426 · prototype

```
bool base::Value::Dict::contains(base::StringPiece key) const
```

Комментарий исходника

```
Returns true if `key` is an entry in this dictionary.
```

<a id="sym-2001242"></a>

## base::Value::Dict::clear

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 429 · prototype

```
void base::Value::Dict::clear()
```

Комментарий исходника

```
Removes all entries from this dictionary.
```

<a id="sym-2001243"></a>

## base::Value::Dict::erase

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 433 · prototype

```
iterator base::Value::Dict::erase(iterator pos)
```

Комментарий исходника

```
Removes the entry referenced by `pos` in this dictionary and returns an
iterator to the entry following the removed entry.
```

<a id="sym-2001244"></a>

## base::Value::Dict::erase

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 434 · prototype

```
iterator base::Value::Dict::erase(const_iterator pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001245"></a>

## base::Value::Dict::Clone

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 437 · prototype

```
Dict base::Value::Dict::Clone() const
```

Комментарий исходника

```
Creates a deep copy of this dictionary.
```

<a id="sym-2001246"></a>

## base::Value::Dict::Merge

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 444 · prototype

```
void base::Value::Dict::Merge(Dict dict)
```

Комментарий исходника

```
Merges the entries from `dict` into this dictionary. If an entry with the
same key exists in this dictionary and `dict`:
- if both entries are dictionaries, they will be recursively merged
- otherwise, the already-existing entry in this dictionary will be
overwritten with the entry from `dict`.
```

<a id="sym-2001247"></a>

## base::Value::Dict::Find

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 448 · prototype

```
const Value * base::Value::Dict::Find(StringPiece key) const
```

Комментарий исходника

```
Finds the entry corresponding to `key` in this dictionary. Returns
nullptr if there is no such entry.
```

<a id="sym-2001248"></a>

## base::Value::Dict::Find

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 449 · prototype

```
Value * base::Value::Dict::Find(StringPiece key)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001249"></a>

## base::Value::Dict::FindBool

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 455 · prototype

```
absl::optional<bool> base::Value::Dict::FindBool(StringPiece key) const
```

Комментарий исходника

```
Similar to `Find()` above, but returns `absl::nullopt`/`nullptr` if the
type of the entry does not match. `bool`, `int`, and `double` are
returned in a wrapped `absl::optional`; blobs, `Value::Dict`, and
`Value::List` are returned by pointer.
```

<a id="sym-2001250"></a>

## base::Value::Dict::FindInt

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 456 · prototype

```
absl::optional<int> base::Value::Dict::FindInt(StringPiece key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001251"></a>

## base::Value::Dict::FindDouble

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 459 · prototype

```
absl::optional<double> base::Value::Dict::FindDouble(StringPiece key) const
```

Комментарий исходника

```
Returns a non-null value for both `Value::Type::DOUBLE` and
`Value::Type::INT`, converting the latter to a double.
```

<a id="sym-2001252"></a>

## base::Value::Dict::FindString

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 460 · prototype

```
const std::string * base::Value::Dict::FindString(StringPiece key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001253"></a>

## base::Value::Dict::FindString

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 461 · prototype

```
std::string * base::Value::Dict::FindString(StringPiece key)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001254"></a>

## base::Value::Dict::FindBlob

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 462 · prototype

```
const BlobStorage * base::Value::Dict::FindBlob(StringPiece key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001255"></a>

## base::Value::Dict::FindDict

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 463 · prototype

```
const Dict * base::Value::Dict::FindDict(StringPiece key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001256"></a>

## base::Value::Dict::FindDict

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 464 · prototype

```
Dict * base::Value::Dict::FindDict(StringPiece key)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001257"></a>

## base::Value::Dict::FindList

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 465 · prototype

```
const List * base::Value::Dict::FindList(StringPiece key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001258"></a>

## base::Value::Dict::FindList

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 466 · prototype

```
List * base::Value::Dict::FindList(StringPiece key)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001259"></a>

## base::Value::Dict::EnsureDict

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 472 · prototype

```
Dict * base::Value::Dict::EnsureDict(StringPiece key)
```

Комментарий исходника

```
If there's a value of the specified type at `key` in this dictionary,
returns it. Otherwise, creates an empty container of the specified type,
inserts it at `key`, and returns it. If there's a value of some other
type at `key`, will overwrite that entry.
```

<a id="sym-2001260"></a>

## base::Value::Dict::EnsureList

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 473 · prototype

```
List * base::Value::Dict::EnsureList(StringPiece key)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001261"></a>

## base::Value::Dict::Set

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 477 · prototype

```
Value * base::Value::Dict::Set(StringPiece key,Value && value)
```

Комментарий исходника

```
Sets an entry with `key` and `value` in this dictionary, overwriting any
existing entry with the same `key`. Returns a pointer to the set `value`.
```

<a id="sym-2001262"></a>

## base::Value::Dict::Set

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 478 · prototype

```
Value * base::Value::Dict::Set(StringPiece key,bool value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001263"></a>

## base::Value::Dict::Set

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 480 · prototype

```
Value * base::Value::Dict::Set(StringPiece,const T *)
```

Явное объявление · строки 480–480

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2001264"></a>

## base::Value::Dict::Set

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 481 · prototype

```
Value * base::Value::Dict::Set(StringPiece key,int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001265"></a>

## base::Value::Dict::Set

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 482 · prototype

```
Value * base::Value::Dict::Set(StringPiece key,double value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001266"></a>

## base::Value::Dict::Set

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 483 · prototype

```
Value * base::Value::Dict::Set(StringPiece key,StringPiece value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001267"></a>

## base::Value::Dict::Set

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 484 · prototype

```
Value * base::Value::Dict::Set(StringPiece key,StringPiece16 value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001268"></a>

## base::Value::Dict::Set

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 485 · prototype

```
Value * base::Value::Dict::Set(StringPiece key,const char * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001269"></a>

## base::Value::Dict::Set

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 486 · prototype

```
Value * base::Value::Dict::Set(StringPiece key,const char16_t * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001270"></a>

## base::Value::Dict::Set

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 487 · prototype

```
Value * base::Value::Dict::Set(StringPiece key,std::string && value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001271"></a>

## base::Value::Dict::Set

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 488 · prototype

```
Value * base::Value::Dict::Set(StringPiece key,BlobStorage && value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001272"></a>

## base::Value::Dict::Set

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 489 · prototype

```
Value * base::Value::Dict::Set(StringPiece key,Dict && value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001273"></a>

## base::Value::Dict::Set

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 490 · prototype

```
Value * base::Value::Dict::Set(StringPiece key,List && value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001274"></a>

## base::Value::Dict::Remove

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 494 · prototype

```
bool base::Value::Dict::Remove(StringPiece key)
```

Комментарий исходника

```
Removes the entry corresponding to `key` from this dictionary. Returns
true if an entry was removed or false otherwise.
```

<a id="sym-2001275"></a>

## base::Value::Dict::Extract

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 498 · prototype

```
absl::optional<Value> base::Value::Dict::Extract(StringPiece key)
```

Комментарий исходника

```
Similar to `Remove()`, but returns the value corresponding to the removed
entry or `absl::nullopt` otherwise.
```

<a id="sym-2001276"></a>

## base::Value::Dict::FindByDottedPath

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 512 · prototype

```
const Value * base::Value::Dict::FindByDottedPath(StringPiece path) const
```

Комментарий исходника

```
Equivalent to the above methods but operating on paths instead of keys.
A path is shorthand syntax for referring to a key nested inside
intermediate dictionaries, with components delimited by ".". Paths may
not be empty.

Prefer the non-path methods above when possible. Paths that have only one
component (i.e. no dots in the path) should never use the path-based
methods.

Originally, the path-based APIs were the only way of specifying a key, so
there are likely to be many legacy (and unnecessary) uses of the path
APIs that do not actually require traversing nested dictionaries.
```

<a id="sym-2001277"></a>

## base::Value::Dict::FindByDottedPath

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 513 · prototype

```
Value * base::Value::Dict::FindByDottedPath(StringPiece path)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001278"></a>

## base::Value::Dict::FindBoolByDottedPath

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 515 · prototype

```
absl::optional<bool> base::Value::Dict::FindBoolByDottedPath(StringPiece path) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001279"></a>

## base::Value::Dict::FindIntByDottedPath

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 516 · prototype

```
absl::optional<int> base::Value::Dict::FindIntByDottedPath(StringPiece path) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001280"></a>

## base::Value::Dict::FindDoubleByDottedPath

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 519 · prototype

```
absl::optional<double> base::Value::Dict::FindDoubleByDottedPath(StringPiece path) const
```

Комментарий исходника

```
Returns a non-null value for both `Value::Type::DOUBLE` and
`Value::Type::INT`, converting the latter to a double.
```

<a id="sym-2001281"></a>

## base::Value::Dict::FindStringByDottedPath

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 520 · prototype

```
const std::string * base::Value::Dict::FindStringByDottedPath(StringPiece path) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001282"></a>

## base::Value::Dict::FindStringByDottedPath

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 521 · prototype

```
std::string * base::Value::Dict::FindStringByDottedPath(StringPiece path)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001283"></a>

## base::Value::Dict::FindBlobByDottedPath

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 522 · prototype

```
const BlobStorage * base::Value::Dict::FindBlobByDottedPath(StringPiece path) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001284"></a>

## base::Value::Dict::FindDictByDottedPath

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 523 · prototype

```
const Dict * base::Value::Dict::FindDictByDottedPath(StringPiece path) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001285"></a>

## base::Value::Dict::FindDictByDottedPath

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 524 · prototype

```
Dict * base::Value::Dict::FindDictByDottedPath(StringPiece path)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001286"></a>

## base::Value::Dict::FindListByDottedPath

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 525 · prototype

```
const List * base::Value::Dict::FindListByDottedPath(StringPiece path) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001287"></a>

## base::Value::Dict::FindListByDottedPath

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 526 · prototype

```
List * base::Value::Dict::FindListByDottedPath(StringPiece path)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001288"></a>

## base::Value::Dict::SetByDottedPath

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 532 · prototype

```
Value * base::Value::Dict::SetByDottedPath(StringPiece path,Value && value)
```

Комментарий исходника

```
Creates a new entry with a dictionary for any non-last component that is
missing an entry while performing the path traversal. Will fail if any
non-last component of the path refers to an already-existing entry that
is not a dictionary. Returns `nullptr` on failure.
```

<a id="sym-2001289"></a>

## base::Value::Dict::SetByDottedPath

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 533 · prototype

```
Value * base::Value::Dict::SetByDottedPath(StringPiece path,bool value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001290"></a>

## base::Value::Dict::SetByDottedPath

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 535 · prototype

```
Value * base::Value::Dict::SetByDottedPath(StringPiece,const T *)
```

Явное объявление · строки 535–535

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2001291"></a>

## base::Value::Dict::SetByDottedPath

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 536 · prototype

```
Value * base::Value::Dict::SetByDottedPath(StringPiece path,int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001292"></a>

## base::Value::Dict::SetByDottedPath

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 537 · prototype

```
Value * base::Value::Dict::SetByDottedPath(StringPiece path,double value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001293"></a>

## base::Value::Dict::SetByDottedPath

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 538 · prototype

```
Value * base::Value::Dict::SetByDottedPath(StringPiece path,StringPiece value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001294"></a>

## base::Value::Dict::SetByDottedPath

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 539 · prototype

```
Value * base::Value::Dict::SetByDottedPath(StringPiece path,StringPiece16 value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001295"></a>

## base::Value::Dict::SetByDottedPath

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 540 · prototype

```
Value * base::Value::Dict::SetByDottedPath(StringPiece path,const char * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001296"></a>

## base::Value::Dict::SetByDottedPath

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 541 · prototype

```
Value * base::Value::Dict::SetByDottedPath(StringPiece path,const char16_t * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001297"></a>

## base::Value::Dict::SetByDottedPath

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 542 · prototype

```
Value * base::Value::Dict::SetByDottedPath(StringPiece path,std::string && value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001298"></a>

## base::Value::Dict::SetByDottedPath

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 543 · prototype

```
Value * base::Value::Dict::SetByDottedPath(StringPiece path,BlobStorage && value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001299"></a>

## base::Value::Dict::SetByDottedPath

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 544 · prototype

```
Value * base::Value::Dict::SetByDottedPath(StringPiece path,Dict && value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001300"></a>

## base::Value::Dict::SetByDottedPath

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 545 · prototype

```
Value * base::Value::Dict::SetByDottedPath(StringPiece path,List && value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001301"></a>

## base::Value::Dict::RemoveByDottedPath

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 547 · prototype

```
bool base::Value::Dict::RemoveByDottedPath(StringPiece path)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001302"></a>

## base::Value::Dict::ExtractByDottedPath

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 549 · prototype

```
absl::optional<Value> base::Value::Dict::ExtractByDottedPath(StringPiece path)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001303"></a>

## base::Value::Dict::DebugString

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 552 · prototype

```
std::string base::Value::Dict::DebugString() const
```

Комментарий исходника

```
Serializes to a string for logging and debug purposes.
```

<a id="sym-2001304"></a>

## base::Value::Dict::WriteIntoTrace

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 556 · prototype

```
void base::Value::Dict::WriteIntoTrace(perfetto::TracedValue) const
```

Комментарий исходника

```
Write this object into a trace.
```

<a id="sym-2001305"></a>

## base::Value::Dict::Dict

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 570 · prototype

```
base::Value::Dict::Dict(const flat_map<std::string,std::unique_ptr<Value>> & storage)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001306"></a>

## base::Value::List::List

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 582 · prototype

```
base::Value::List::List()
```

Вхождение вызова · строки 582–582

```
582 В теле другой функции вызывается List(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2001307"></a>

## base::Value::List::List

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 584 · prototype

```
base::Value::List::List(List &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001308"></a>

## base::Value::List::operator =

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 585 · prototype

```
List & base::Value::List::operator =(List &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001309"></a>

## base::Value::List::List

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 588 · prototype

```
base::Value::List::List(const List &)
```

Явное объявление · строки 588–588

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2001310"></a>

## base::Value::List::operator =

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 589 · prototype

```
List & base::Value::List::operator =(const List &)
```

Явное объявление · строки 589–589

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2001311"></a>

## base::Value::List::~List

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 591 · prototype

```
base::Value::List::~List()
```

Реализация для этой записи пока не установлена.

<a id="sym-2001312"></a>

## base::Value::List::empty

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 597 · prototype

```
bool base::Value::List::empty() const
```

Комментарий исходника

```
Returns true if there are no values in this list and false otherwise.
```

<a id="sym-2001313"></a>

## base::Value::List::size

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 600 · prototype

```
size_t base::Value::List::size() const
```

Комментарий исходника

```
Returns the number of values in this list.
```

<a id="sym-2001314"></a>

## base::Value::List::begin

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 603 · prototype

```
iterator base::Value::List::begin()
```

Комментарий исходника

```
Returns an iterator to the first value in this list.
```

<a id="sym-2001315"></a>

## base::Value::List::begin

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 604 · prototype

```
const_iterator base::Value::List::begin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001316"></a>

## base::Value::List::cbegin

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 605 · prototype

```
const_iterator base::Value::List::cbegin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001317"></a>

## base::Value::List::end

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 609 · prototype

```
iterator base::Value::List::end()
```

Комментарий исходника

```
Returns an iterator following the last value in this list. May not be
dereferenced.
```

<a id="sym-2001318"></a>

## base::Value::List::end

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 610 · prototype

```
const_iterator base::Value::List::end() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001319"></a>

## base::Value::List::cend

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 611 · prototype

```
const_iterator base::Value::List::cend() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001320"></a>

## base::Value::List::front

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 615 · prototype

```
const Value & base::Value::List::front() const
```

Комментарий исходника

```
Returns a reference to the first value in the container. Fails with
`CHECK()` if the list is empty.
```

<a id="sym-2001321"></a>

## base::Value::List::front

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 616 · prototype

```
Value & base::Value::List::front()
```

Реализация для этой записи пока не установлена.

<a id="sym-2001322"></a>

## base::Value::List::back

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 620 · prototype

```
const Value & base::Value::List::back() const
```

Комментарий исходника

```
Returns a reference to the last value in the container. Fails with
`CHECK()` if the list is empty.
```

<a id="sym-2001323"></a>

## base::Value::List::back

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 621 · prototype

```
Value & base::Value::List::back()
```

Реализация для этой записи пока не установлена.

<a id="sym-2001324"></a>

## base::Value::List::reserve

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 625 · prototype

```
void base::Value::List::reserve(size_t capacity)
```

Комментарий исходника

```
Increase the capacity of the backing container, but does not change
the size. Assume all existing iterators will be invalidated.
```

<a id="sym-2001325"></a>

## base::Value::List::operator []

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 629 · prototype

```
const Value & base::Value::List::operator [](size_t index) const
```

Комментарий исходника

```
Returns a reference to the value at `index` in this list. Fails with a
`CHECK()` if `index >= size()`.
```

<a id="sym-2001326"></a>

## base::Value::List::operator []

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 630 · prototype

```
Value & base::Value::List::operator [](size_t index)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001327"></a>

## base::Value::List::clear

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 633 · prototype

```
void base::Value::List::clear()
```

Комментарий исходника

```
Removes all value from this list.
```

<a id="sym-2001328"></a>

## base::Value::List::erase

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 637 · prototype

```
iterator base::Value::List::erase(iterator pos)
```

Комментарий исходника

```
Removes the value referenced by `pos` in this list and returns an
iterator to the value following the removed value.
```

<a id="sym-2001329"></a>

## base::Value::List::erase

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 638 · prototype

```
const_iterator base::Value::List::erase(const_iterator pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001330"></a>

## base::Value::List::erase

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 643 · prototype

```
iterator base::Value::List::erase(iterator first,iterator last)
```

Комментарий исходника

```
Remove the values in the range [`first`, `last`). Returns iterator to the
first value following the removed range, which is `last`. If `first` ==
`last`, removes nothing and returns `last`.
```

<a id="sym-2001331"></a>

## base::Value::List::erase

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 644 · prototype

```
const_iterator base::Value::List::erase(const_iterator first,const_iterator last)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001332"></a>

## base::Value::List::Clone

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 647 · prototype

```
List base::Value::List::Clone() const
```

Комментарий исходника

```
Creates a deep copy of this dictionary.
```

<a id="sym-2001333"></a>

## base::Value::List::Append

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 650 · prototype

```
void base::Value::List::Append(Value && value)
```

Комментарий исходника

```
Appends `value` to the end of this list.
```

<a id="sym-2001334"></a>

## base::Value::List::Append

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 651 · prototype

```
void base::Value::List::Append(bool value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001335"></a>

## base::Value::List::Append

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 653 · prototype

```
void base::Value::List::Append(const T *)
```

Явное объявление · строки 653–653

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2001336"></a>

## base::Value::List::Append

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 654 · prototype

```
void base::Value::List::Append(int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001337"></a>

## base::Value::List::Append

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 655 · prototype

```
void base::Value::List::Append(double value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001338"></a>

## base::Value::List::Append

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 656 · prototype

```
void base::Value::List::Append(StringPiece value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001339"></a>

## base::Value::List::Append

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 657 · prototype

```
void base::Value::List::Append(StringPiece16 value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001340"></a>

## base::Value::List::Append

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 658 · prototype

```
void base::Value::List::Append(const char * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001341"></a>

## base::Value::List::Append

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 659 · prototype

```
void base::Value::List::Append(const char16_t * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001342"></a>

## base::Value::List::Append

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 660 · prototype

```
void base::Value::List::Append(std::string && value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001343"></a>

## base::Value::List::Append

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 661 · prototype

```
void base::Value::List::Append(BlobStorage && value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001344"></a>

## base::Value::List::Append

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 662 · prototype

```
void base::Value::List::Append(Dict && value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001345"></a>

## base::Value::List::Append

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 663 · prototype

```
void base::Value::List::Append(List && value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001346"></a>

## base::Value::List::Insert

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 669 · prototype

```
iterator base::Value::List::Insert(const_iterator pos,Value && value)
```

Комментарий исходника

```
Inserts `value` before `pos` in this list. Returns an iterator to the
inserted value.
TODO(dcheng): Should this provide the same set of overloads that Append()
does?
```

<a id="sym-2001347"></a>

## base::Value::List::EraseValue

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 672 · prototype

```
size_t base::Value::List::EraseValue(const Value & value)
```

Комментарий исходника

```
Erases all values equal to `value` from this list.
```

<a id="sym-2001348"></a>

## base::Value::List::EraseIf

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 676 · function

```
size_t base::Value::List::EraseIf(Predicate predicate)
```

Возвращает результат base::EraseIf с аргументами storage_, predicate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 676–678

```
677 Возвращает base::EraseIf(storage_, predicate)
```

<a id="sym-2001349"></a>

## base::Value::List::DebugString

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 681 · prototype

```
std::string base::Value::List::DebugString() const
```

Комментарий исходника

```
Serializes to a string for logging and debug purposes.
```

<a id="sym-2001350"></a>

## base::Value::List::WriteIntoTrace

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 685 · prototype

```
void base::Value::List::WriteIntoTrace(perfetto::TracedValue) const
```

Комментарий исходника

```
Write this object into a trace.
```

<a id="sym-2001351"></a>

## base::Value::List::List

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 699 · prototype

```
base::Value::List::List(const std::vector<Value> & storage)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001352"></a>

## base::Value::GetListDeprecated

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 712 · prototype

```
DeprecatedListView base::Value::GetListDeprecated()
```

Комментарий исходника

```
Returns the Values in a list as a view. The mutable overload allows for
modification of the underlying values, but does not allow changing the
structure of the list.

DEPRECATED: prefer direct use `base::Value::List` where possible, or
`GetList()` otherwise.
```

<a id="sym-2001353"></a>

## base::Value::GetListDeprecated

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 713 · prototype

```
DeprecatedConstListView base::Value::GetListDeprecated() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001354"></a>

## base::Value::Append

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 718 · prototype

```
void base::Value::Append(Value && value)
```

Комментарий исходника

```
Appends `value` to the end of the list.

DEPRECATED: prefer `Value::List::Append()`.
```

<a id="sym-2001355"></a>

## base::Value::Append

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 720 · prototype

```
void base::Value::Append(bool value)
```

Комментарий исходника

```
DEPRECATED: prefer `Value::List::Append()`.
```

<a id="sym-2001356"></a>

## base::Value::Append

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 722 · prototype

```
void base::Value::Append(const T * ptr)
```

Явное объявление · строки 722–722

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2001357"></a>

## base::Value::Append

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 724 · prototype

```
void base::Value::Append(int value)
```

Комментарий исходника

```
DEPRECATED: prefer `Value::List::Append()`.
```

<a id="sym-2001358"></a>

## base::Value::Append

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 726 · prototype

```
void base::Value::Append(double value)
```

Комментарий исходника

```
DEPRECATED: prefer `Value::List::Append()`.
```

<a id="sym-2001359"></a>

## base::Value::Append

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 728 · prototype

```
void base::Value::Append(StringPiece value)
```

Комментарий исходника

```
DEPRECATED: prefer `Value::List::Append()`.
```

<a id="sym-2001360"></a>

## base::Value::Append

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 730 · prototype

```
void base::Value::Append(StringPiece16 value)
```

Комментарий исходника

```
DEPRECATED: prefer `Value::List::Append()`.
```

<a id="sym-2001361"></a>

## base::Value::Append

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 732 · prototype

```
void base::Value::Append(const char * value)
```

Комментарий исходника

```
DEPRECATED: prefer `Value::List::Append()`.
```

<a id="sym-2001362"></a>

## base::Value::Append

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 734 · prototype

```
void base::Value::Append(std::string && value)
```

Комментарий исходника

```
DEPRECATED: prefer `Value::List::Append()`.
```

<a id="sym-2001363"></a>

## base::Value::ClearList

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 739 · prototype

```
void base::Value::ClearList()
```

Комментарий исходника

```
Erases all Values from the list.

DEPRECATED: prefer `Value::List::clear()`.
```

<a id="sym-2001364"></a>

## base::Value::FindKey

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 747 · prototype

```
Value * base::Value::FindKey(StringPiece key)
```

Комментарий исходника

```
`FindKey` looks up `key` in the underlying dictionary. If found, it returns
a pointer to the element. Otherwise it returns nullptr.

DEPRECATED: prefer `Value::Dict::Find()`.
```

<a id="sym-2001365"></a>

## base::Value::FindKey

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 748 · prototype

```
const Value * base::Value::FindKey(StringPiece key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001366"></a>

## base::Value::FindKeyOfType

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 756 · prototype

```
Value * base::Value::FindKeyOfType(StringPiece key,Type type)
```

Комментарий исходника

```
`FindKeyOfType` is similar to `FindKey`, but it also requires the found
value to have type `type`. If no type is found, or the found value is of a
different type nullptr is returned.

DEPRECATED: prefer `Value::Dict::FindBool()`, `Value::Dict::FindInt()`, et
cetera.
```

<a id="sym-2001367"></a>

## base::Value::FindKeyOfType

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 757 · prototype

```
const Value * base::Value::FindKeyOfType(StringPiece key,Type type) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001368"></a>

## base::Value::FindBoolKey

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 764 · prototype

```
absl::optional<bool> base::Value::FindBoolKey(StringPiece key) const
```

Комментарий исходника

```
These are convenience forms of `FindKey`. They return `absl::nullopt` or
`nullptr` if the value is not found or doesn't have the type specified in
the function's name.

DEPRECATED: prefer `Value::Dict::FindBool()`.
```

<a id="sym-2001369"></a>

## base::Value::FindIntKey

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 766 · prototype

```
absl::optional<int> base::Value::FindIntKey(StringPiece key) const
```

Комментарий исходника

```
DEPRECATED: prefer `Value::Dict::FindInt()`.
```

<a id="sym-2001370"></a>

## base::Value::FindDoubleKey

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 771 · prototype

```
absl::optional<double> base::Value::FindDoubleKey(StringPiece key) const
```

Комментарий исходника

```
Returns a non-null value for both `Value::Type::DOUBLE` and
`Value::Type::INT`, converting the latter to a double.

DEPRECATED: prefer `Value::Dict::FindDouble()`.
```

<a id="sym-2001371"></a>

## base::Value::FindStringKey

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 773 · prototype

```
const std::string * base::Value::FindStringKey(StringPiece key) const
```

Комментарий исходника

```
DEPRECATED: prefer `Value::Dict::FindString()`.
```

<a id="sym-2001372"></a>

## base::Value::FindStringKey

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 774 · prototype

```
std::string * base::Value::FindStringKey(StringPiece key)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001373"></a>

## base::Value::FindBlobKey

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 776 · prototype

```
const BlobStorage * base::Value::FindBlobKey(StringPiece key) const
```

Комментарий исходника

```
DEPRECATED: prefer `Value::Dict::FindBlob()`.
```

<a id="sym-2001374"></a>

## base::Value::FindDictKey

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 778 · prototype

```
const Value * base::Value::FindDictKey(StringPiece key) const
```

Комментарий исходника

```
DEPRECATED: prefer `Value::Dict::FindDict()`.
```

<a id="sym-2001375"></a>

## base::Value::FindDictKey

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 779 · prototype

```
Value * base::Value::FindDictKey(StringPiece key)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001376"></a>

## base::Value::FindListKey

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 781 · prototype

```
const Value * base::Value::FindListKey(StringPiece key) const
```

Комментарий исходника

```
DEPRECATED: prefer `Value::Dict::FindList()`.
```

<a id="sym-2001377"></a>

## base::Value::FindListKey

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 782 · prototype

```
Value * base::Value::FindListKey(StringPiece key)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001378"></a>

## base::Value::SetKey

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 791 · prototype

```
Value * base::Value::SetKey(StringPiece key,Value && value)
```

Комментарий исходника

```
`SetKey` looks up `key` in the underlying dictionary and sets the mapped
value to `value`. If `key` could not be found, a new element is inserted.
A pointer to the modified item is returned.

Note: Prefer `Set<Type>Key()` if the input is not already a `Value`.

DEPRECATED: Prefer `Value::Dict::Set()`.
```

<a id="sym-2001379"></a>

## base::Value::SetBoolKey

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 799 · prototype

```
Value * base::Value::SetBoolKey(StringPiece key,bool val)
```

Комментарий исходника

```
`Set`Type>Key` looks up `key` in the underlying dictionary and associates a
corresponding Value() constructed from the second parameter. Compared to
`SetKey()`, this avoids un-necessary temporary `Value()` creation, as well
ambiguities in the value type.

DEPRECATED: Prefer `Value::Dict::Set()`.
```

<a id="sym-2001380"></a>

## base::Value::SetIntKey

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 801 · prototype

```
Value * base::Value::SetIntKey(StringPiece key,int val)
```

Комментарий исходника

```
DEPRECATED: Prefer `Value::Dict::Set()`.
```

<a id="sym-2001381"></a>

## base::Value::SetDoubleKey

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 803 · prototype

```
Value * base::Value::SetDoubleKey(StringPiece key,double val)
```

Комментарий исходника

```
DEPRECATED: Prefer `Value::Dict::Set()`.
```

<a id="sym-2001382"></a>

## base::Value::SetStringKey

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 805 · prototype

```
Value * base::Value::SetStringKey(StringPiece key,StringPiece val)
```

Комментарий исходника

```
DEPRECATED: Prefer `Value::Dict::Set()`.
```

<a id="sym-2001383"></a>

## base::Value::SetStringKey

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 807 · prototype

```
Value * base::Value::SetStringKey(StringPiece key,StringPiece16 val)
```

Комментарий исходника

```
DEPRECATED: Prefer `Value::Dict::Set()`.
```

<a id="sym-2001384"></a>

## base::Value::SetStringKey

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 809 · prototype

```
Value * base::Value::SetStringKey(StringPiece key,const char * val)
```

Комментарий исходника

```
DEPRECATED: Prefer `Value::Dict::Set()`.
```

<a id="sym-2001385"></a>

## base::Value::SetStringKey

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 811 · prototype

```
Value * base::Value::SetStringKey(StringPiece key,std::string && val)
```

Комментарий исходника

```
DEPRECATED: Prefer `Value::Dict::Set()`.
```

<a id="sym-2001386"></a>

## base::Value::RemoveKey

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 819 · prototype

```
bool base::Value::RemoveKey(StringPiece key)
```

Комментарий исходника

```
This attempts to remove the value associated with `key`. In case of
failure, e.g. the key does not exist, false is returned and the underlying
dictionary is not changed. In case of success, `key` is deleted from the
dictionary and the method returns true.

Deprecated: Prefer `Value::Dict::Remove()`.
```

<a id="sym-2001387"></a>

## base::Value::ExtractKey

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 827 · prototype

```
absl::optional<Value> base::Value::ExtractKey(StringPiece key)
```

Комментарий исходника

```
This attempts to extract the value associated with `key`. In case of
failure, e.g. the key does not exist, nullopt is returned and the
underlying dictionary is not changed. In case of success, `key` is deleted
from the dictionary and the method returns the extracted Value.

DEPRECATED: Prefer `Value::Dict::Extract()`.
```

<a id="sym-2001388"></a>

## base::Value::FindPath

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 837 · prototype

```
Value * base::Value::FindPath(StringPiece path)
```

Комментарий исходника

```
Searches a hierarchy of dictionary values for a given value. If a path
of dictionaries exist, returns the item at that path. If any of the path
components do not exist or if any but the last path components are not
dictionaries, returns nullptr. The type of the leaf Value is not checked.

This version takes a StringPiece for the path, using dots as separators.

DEPRECATED: Prefer `Value::Dict::FindByDottedPath()`.
```

<a id="sym-2001389"></a>

## base::Value::FindPath

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 838 · prototype

```
const Value * base::Value::FindPath(StringPiece path) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001390"></a>

## base::Value::FindPath

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 853 · prototype

```
Value * base::Value::FindPath(std::initializer_list<StringPiece> path)
```

Комментарий исходника

```
There are also deprecated versions that take the path parameter
as either a std::initializer_list<StringPiece> or a
span<const StringPiece>. The latter is useful to use a
std::vector<std::string> as a parameter but creates huge dynamic
allocations and should be avoided!
Note: If there is only one component in the path, use `FindKey()` instead.

Example:
std::vector<StringPiece> components = ...
auto* found = FindPath(components);

DEPRECATED: These are not common, and there is no currently planned
replacement.
```

<a id="sym-2001391"></a>

## base::Value::FindPath

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 854 · prototype

```
Value * base::Value::FindPath(span<const StringPiece> path)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001392"></a>

## base::Value::FindPath

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 855 · prototype

```
const Value * base::Value::FindPath(std::initializer_list<StringPiece> path) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001393"></a>

## base::Value::FindPath

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 856 · prototype

```
const Value * base::Value::FindPath(span<const StringPiece> path) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001394"></a>

## base::Value::FindPathOfType

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 867 · prototype

```
const Value * base::Value::FindPathOfType(StringPiece path,Type type) const
```

Комментарий исходника

```
Like FindPath() but will only return the value if the leaf Value type
matches the given type. Will return nullptr otherwise.
Note: Prefer `Find<Type>Path()` for simple values.

Note: If there is only one component in the path, use `FindKeyOfType()`
instead for slightly better performance.

DEPRECATED: Use `Value::Dict::FindBoolByDottedPath()`,
`Value::Dict::FindIntByDottedPath()`, et cetera.
```

<a id="sym-2001395"></a>

## base::Value::FindBoolPath

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 875 · prototype

```
absl::optional<bool> base::Value::FindBoolPath(StringPiece path) const
```

Комментарий исходника

```
Convenience accessors used when the expected type of a value is known.
Similar to Find<Type>Key() but accepts paths instead of keys.

DEPRECATED: Use `Value::Dict::FindBoolByDottedPath()`, or
`Value::Dict::FindBool()` if the path only has one component, i.e. has no
dots.
```

<a id="sym-2001396"></a>

## base::Value::FindIntPath

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 879 · prototype

```
absl::optional<int> base::Value::FindIntPath(StringPiece path) const
```

Комментарий исходника

```
DEPRECATED: Use `Value::Dict::FindIntByDottedPath()`, or
`Value::Dict::FindInt()` if the path only has one component, i.e. has no
dots.
```

<a id="sym-2001397"></a>

## base::Value::FindDoublePath

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 883 · prototype

```
absl::optional<double> base::Value::FindDoublePath(StringPiece path) const
```

Комментарий исходника

```
DEPRECATED: Use `Value::Dict::FindDoubleByDottedPath()`, or
`Value::Dict::FindDouble()` if the path only has one component, i.e. has no
dots.
```

<a id="sym-2001398"></a>

## base::Value::FindStringPath

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 887 · prototype

```
const std::string * base::Value::FindStringPath(StringPiece path) const
```

Комментарий исходника

```
DEPRECATED: Use `Value::Dict::FindStringByDottedPath()`, or
`Value::Dict::FindString()` if the path only has one component, i.e. has no
dots.
```

<a id="sym-2001399"></a>

## base::Value::FindStringPath

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 888 · prototype

```
std::string * base::Value::FindStringPath(StringPiece path)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001400"></a>

## base::Value::FindDictPath

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 892 · prototype

```
Value * base::Value::FindDictPath(StringPiece path)
```

Комментарий исходника

```
DEPRECATED: Use `Value::Dict::FindDictByDottedPath()`, or
`Value::Dict::FindDict()` if the path only has one component, i.e. has no
dots.
```

<a id="sym-2001401"></a>

## base::Value::FindDictPath

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 893 · prototype

```
const Value * base::Value::FindDictPath(StringPiece path) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001402"></a>

## base::Value::FindListPath

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 897 · prototype

```
Value * base::Value::FindListPath(StringPiece path)
```

Комментарий исходника

```
DEPRECATED: Use `Value::Dict::FindListByDottedPath()`, or
`Value::Dict::FindList()` if the path only has one component, i.e. has no
dots.
```

<a id="sym-2001403"></a>

## base::Value::FindListPath

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 898 · prototype

```
const Value * base::Value::FindListPath(StringPiece path) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001404"></a>

## base::Value::FindPathOfType

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 905 · prototype

```
Value * base::Value::FindPathOfType(std::initializer_list<StringPiece> path,Type type)
```

Комментарий исходника

```
The following forms are deprecated too, use the ones that take the path
as a single StringPiece instead.

DEPRECATED: These are not common, and there is no currently planned
replacement.
```

<a id="sym-2001405"></a>

## base::Value::FindPathOfType

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 906 · prototype

```
Value * base::Value::FindPathOfType(span<const StringPiece> path,Type type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001406"></a>

## base::Value::FindPathOfType

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 907 · prototype

```
const Value * base::Value::FindPathOfType(std::initializer_list<StringPiece> path,Type type) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001407"></a>

## base::Value::FindPathOfType

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 909 · prototype

```
const Value * base::Value::FindPathOfType(span<const StringPiece> path,Type type) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001408"></a>

## base::Value::SetPath

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 924 · prototype

```
Value * base::Value::SetPath(StringPiece path,Value && value)
```

Комментарий исходника

```
Sets the given path, expanding and creating dictionary keys as necessary.

If the current value is not a dictionary, the function returns nullptr. If
path components do not exist, they will be created. If any but the last
components matches a value that is not a dictionary, the function will fail
(it will not overwrite the value) and return nullptr. The last path
component will be unconditionally overwritten if it exists, and created if
it doesn't.

Note: If there is only one component in the path, use `SetKey()` instead.
Note: Using `Set<Type>Path()` might be more convenient and efficient.

DEPRECATED: Use `Value::Dict::SetByDottedPath()`.
```

<a id="sym-2001409"></a>

## base::Value::SetBoolPath

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 930 · prototype

```
Value * base::Value::SetBoolPath(StringPiece path,bool value)
```

Комментарий исходника

```
These setters are more convenient and efficient than the corresponding
SetPath(...) call.

DEPRECATED: Use `Value::Dict::SetByDottedPath()`.
```

<a id="sym-2001410"></a>

## base::Value::SetIntPath

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 932 · prototype

```
Value * base::Value::SetIntPath(StringPiece path,int value)
```

Комментарий исходника

```
DEPRECATED: Use `Value::Dict::SetByDottedPath()`.
```

<a id="sym-2001411"></a>

## base::Value::SetDoublePath

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 934 · prototype

```
Value * base::Value::SetDoublePath(StringPiece path,double value)
```

Комментарий исходника

```
DEPRECATED: Use `Value::Dict::SetByDottedPath()`.
```

<a id="sym-2001412"></a>

## base::Value::SetStringPath

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 936 · prototype

```
Value * base::Value::SetStringPath(StringPiece path,StringPiece value)
```

Комментарий исходника

```
DEPRECATED: Use `Value::Dict::SetByDottedPath()`.
```

<a id="sym-2001413"></a>

## base::Value::SetStringPath

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 938 · prototype

```
Value * base::Value::SetStringPath(StringPiece path,const char * value)
```

Комментарий исходника

```
DEPRECATED: Use `Value::Dict::SetByDottedPath()`.
```

<a id="sym-2001414"></a>

## base::Value::SetStringPath

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 940 · prototype

```
Value * base::Value::SetStringPath(StringPiece path,std::string && value)
```

Комментарий исходника

```
DEPRECATED: Use `Value::Dict::SetByDottedPath()`.
```

<a id="sym-2001415"></a>

## base::Value::SetStringPath

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 942 · prototype

```
Value * base::Value::SetStringPath(StringPiece path,StringPiece16 value)
```

Комментарий исходника

```
DEPRECATED: Use `Value::Dict::SetByDottedPath()`.
```

<a id="sym-2001416"></a>

## base::Value::SetPath

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 945 · prototype

```
Value * base::Value::SetPath(std::initializer_list<StringPiece> path,Value && value)
```

Комментарий исходника

```
DEPRECATED: Use `Value::Dict::SetByDottedPath()`.
```

<a id="sym-2001417"></a>

## base::Value::SetPath

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 946 · prototype

```
Value * base::Value::SetPath(span<const StringPiece> path,Value && value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001418"></a>

## base::Value::RemovePath

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 958 · prototype

```
bool base::Value::RemovePath(StringPiece path)
```

Комментарий исходника

```
Tries to remove a Value at the given path.

If the current value is not a dictionary or any path component does not
exist, this operation fails, leaves underlying Values untouched and returns
`false`. In case intermediate dictionaries become empty as a result of this
path removal, they will be removed as well.
Note: If there is only one component in the path, use `RemoveKey()`
instead.

DEPRECATED: Use `Value::Dict::RemoveByDottedPath()`.
```

<a id="sym-2001419"></a>

## base::Value::DictItems

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 977 · prototype

```
dict_iterator_proxy base::Value::DictItems()
```

Комментарий исходника

```
`DictItems` returns a proxy object that exposes iterators to the underlying
dictionary. These are intended for iteration over all items in the
dictionary and are compatible with for-each loops and standard library
algorithms.

Unlike with std::map, a range-for over the non-const version of
`DictItems()` will range over items of type
`pair<const std::string&, Value&>`, so code of the form
for (auto kv : my_value.DictItems())
Mutate(kv.second);
will actually alter `my_value` in place (if it isn't const).

DEPRECATED: Use a range-based for loop over `base::Value::Dict` directly
instead.
```

<a id="sym-2001420"></a>

## base::Value::DictItems

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 978 · prototype

```
const_dict_iterator_proxy base::Value::DictItems() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001421"></a>

## base::Value::DictSize

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 981 · prototype

```
size_t base::Value::DictSize() const
```

Комментарий исходника

```
DEPRECATED: prefer `Value::Dict::size()`.
```

<a id="sym-2001422"></a>

## base::Value::DictEmpty

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 984 · prototype

```
bool base::Value::DictEmpty() const
```

Комментарий исходника

```
DEPRECATED: prefer `Value::Dict::empty()`.
```

<a id="sym-2001423"></a>

## base::Value::DictClear

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 987 · prototype

```
void base::Value::DictClear()
```

Комментарий исходника

```
DEPRECATED: prefer `Value::Dict::clear()`.
```

<a id="sym-2001424"></a>

## base::Value::MergeDictionary

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 998 · prototype

```
void base::Value::MergeDictionary(const Value * dictionary)
```

Комментарий исходника

```
Merge `dictionary` into this value. This is done recursively, i.e. any
sub-dictionaries will be merged as well. In case of key collisions, the
passed in dictionary takes precedence and data already present will be
replaced. Values within `dictionary` are deep-copied, so `dictionary` may
be freed any time after this call.
Note: This requires that `type()` and `dictionary->type()` is
Type::DICT.

DEPRECATED: prefer `Value::Dict::Merge()`.
```

<a id="sym-2001425"></a>

## base::Value::GetAsDictionary

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1008 · prototype

```
bool base::Value::GetAsDictionary(DictionaryValue ** out_value)
```

Комментарий исходника

```
These methods allow the convenient retrieval of the contents of the Value.
If the current object can be converted into the given type, the value is
returned through the `out_value` parameter and true is returned;
otherwise, false is returned and `out_value` is unchanged.
DictionaryValue::From is the equivalent for std::unique_ptr conversions.

DEPRECATED: prefer direct use `base::Value::Dict` where possible, or
`GetIfDict()` otherwise.
```

<a id="sym-2001426"></a>

## base::Value::GetAsDictionary

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1009 · prototype

```
bool base::Value::GetAsDictionary(const DictionaryValue ** out_value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001427"></a>

## base::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1022 · function

```
bool base::operator ==(bool lhs,const Value & rhs)
```

Результат определяет оператор == для левого операнда rhs и правого операнда lhs.

AST · строки 1022–1022

```
1022 Возвращает rhs == lhs
```

<a id="sym-2001428"></a>

## base::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1023 · function

```
bool base::operator !=(const Value & lhs,bool rhs)
```

AST · строки 1023–1023

```
1023 Возвращает !(lhs == rhs)
```

<a id="sym-2001429"></a>

## base::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1024 · function

```
bool base::operator !=(bool lhs,const Value & rhs)
```

AST · строки 1024–1024

```
1024 Возвращает !(lhs == rhs)
```

<a id="sym-2001430"></a>

## base::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1034 · function

```
bool base::operator ==(int lhs,const Value & rhs)
```

Результат определяет оператор == для левого операнда rhs и правого операнда lhs.

AST · строки 1034–1034

```
1034 Возвращает rhs == lhs
```

<a id="sym-2001431"></a>

## base::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1035 · function

```
bool base::operator !=(const Value & lhs,int rhs)
```

AST · строки 1035–1035

```
1035 Возвращает !(lhs == rhs)
```

<a id="sym-2001432"></a>

## base::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1036 · function

```
bool base::operator !=(int lhs,const Value & rhs)
```

AST · строки 1036–1036

```
1036 Возвращает !(lhs == rhs)
```

<a id="sym-2001433"></a>

## base::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1038 · function

```
bool base::operator ==(double lhs,const Value & rhs)
```

Результат определяет оператор == для левого операнда rhs и правого операнда lhs.

AST · строки 1038–1038

```
1038 Возвращает rhs == lhs
```

<a id="sym-2001434"></a>

## base::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1039 · function

```
bool base::operator !=(const Value & lhs,double rhs)
```

AST · строки 1039–1039

```
1039 Возвращает !(lhs == rhs)
```

<a id="sym-2001435"></a>

## base::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1040 · function

```
bool base::operator !=(double lhs,const Value & rhs)
```

AST · строки 1040–1040

```
1040 Возвращает !(lhs == rhs)
```

<a id="sym-2001436"></a>

## base::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1047 · function

```
bool base::operator ==(StringPiece lhs,const Value & rhs)
```

Результат определяет оператор == для левого операнда rhs и правого операнда lhs.

AST · строки 1047–1049

```
1048 Возвращает rhs == lhs
```

<a id="sym-2001437"></a>

## base::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1050 · function

```
bool base::operator !=(const Value & lhs,StringPiece rhs)
```

AST · строки 1050–1052

```
1051 Возвращает !(lhs == rhs)
```

<a id="sym-2001438"></a>

## base::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1053 · function

```
bool base::operator !=(StringPiece lhs,const Value & rhs)
```

AST · строки 1053–1055

```
1054 Возвращает !(lhs == rhs)
```

<a id="sym-2001439"></a>

## base::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1056 · function

```
bool base::operator ==(const Value & lhs,const char * rhs)
```

AST · строки 1056–1058

```
1057 Возвращает lhs == StringPiece(rhs)
```

<a id="sym-2001440"></a>

## base::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1059 · function

```
bool base::operator ==(const char * lhs,const Value & rhs)
```

Результат определяет оператор == для левого операнда rhs и правого операнда lhs.

AST · строки 1059–1061

```
1060 Возвращает rhs == lhs
```

<a id="sym-2001441"></a>

## base::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1062 · function

```
bool base::operator !=(const Value & lhs,const char * rhs)
```

AST · строки 1062–1064

```
1063 Возвращает !(lhs == rhs)
```

<a id="sym-2001442"></a>

## base::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1065 · function

```
bool base::operator !=(const char * lhs,const Value & rhs)
```

AST · строки 1065–1067

```
1066 Возвращает !(lhs == rhs)
```

<a id="sym-2001443"></a>

## base::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1068 · function

```
bool base::operator ==(const Value & lhs,const std::string & rhs)
```

AST · строки 1068–1070

```
1069 Возвращает lhs == StringPiece(rhs)
```

<a id="sym-2001444"></a>

## base::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1071 · function

```
bool base::operator ==(const std::string & lhs,const Value & rhs)
```

Результат определяет оператор == для левого операнда rhs и правого операнда lhs.

AST · строки 1071–1073

```
1072 Возвращает rhs == lhs
```

<a id="sym-2001445"></a>

## base::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1074 · function

```
bool base::operator !=(const Value & lhs,const std::string & rhs)
```

AST · строки 1074–1076

```
1075 Возвращает !(lhs == rhs)
```

<a id="sym-2001446"></a>

## base::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1077 · function

```
bool base::operator !=(const std::string & lhs,const Value & rhs)
```

AST · строки 1077–1079

```
1078 Возвращает !(lhs == rhs)
```

<a id="sym-2001447"></a>

## base::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1083 · function

```
bool base::operator ==(const Value::Dict & lhs,const Value & rhs)
```

Результат определяет оператор == для левого операнда rhs и правого операнда lhs.

AST · строки 1083–1085

```
1084 Возвращает rhs == lhs
```

<a id="sym-2001448"></a>

## base::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1086 · function

```
bool base::operator !=(const Value & lhs,const Value::Dict & rhs)
```

AST · строки 1086–1088

```
1087 Возвращает !(lhs == rhs)
```

<a id="sym-2001449"></a>

## base::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1089 · function

```
bool base::operator !=(const Value::Dict & lhs,const Value & rhs)
```

AST · строки 1089–1091

```
1090 Возвращает !(lhs == rhs)
```

<a id="sym-2001450"></a>

## base::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1093 · function

```
bool base::operator ==(const Value::List & lhs,const Value & rhs)
```

Результат определяет оператор == для левого операнда rhs и правого операнда lhs.

AST · строки 1093–1095

```
1094 Возвращает rhs == lhs
```

<a id="sym-2001451"></a>

## base::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1096 · function

```
bool base::operator !=(const Value & lhs,const Value::List & rhs)
```

AST · строки 1096–1098

```
1097 Возвращает !(lhs == rhs)
```

<a id="sym-2001452"></a>

## base::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1099 · function

```
bool base::operator !=(const Value::List & lhs,const Value & rhs)
```

AST · строки 1099–1101

```
1100 Возвращает !(lhs == rhs)
```

<a id="sym-2001453"></a>

## base::Value::EstimateMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1106 · prototype

```
size_t base::Value::EstimateMemoryUsage() const
```

Комментарий исходника

```
Estimates dynamic memory usage. Requires tracing support
(enable_base_tracing gn flag), otherwise always returns 0. See
base/trace_event/memory_usage_estimator.h for more info.
```

<a id="sym-2001454"></a>

## base::Value::DebugString

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1109 · prototype

```
std::string base::Value::DebugString() const
```

Комментарий исходника

```
Serializes to a string for logging and debug purposes.
```

<a id="sym-2001455"></a>

## base::Value::WriteIntoTrace

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1113 · prototype

```
void base::Value::WriteIntoTrace(perfetto::TracedValue) const
```

Комментарий исходника

```
Write this object into a trace.
```

<a id="sym-2001456"></a>

## base::Value::Visit

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1117 · function

```
auto base::Value::Visit(Visitor && visitor) const
```

AST · строки 1117–1119

```
1118 Возвращает absl::visit(std::forward<Visitor>(visitor), data_)
```

<a id="sym-2001457"></a>

## base::Value::dict

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1127 · function

```
const LegacyDictStorage & base::Value::dict() const
```

Границы Ctags · строки 1127–1127

```
1127 Возвращает GetDict().storage_
```

<a id="sym-2001458"></a>

## base::Value::dict

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1128 · function

```
LegacyDictStorage & base::Value::dict()
```

Границы Ctags · строки 1128–1128

```
1128 Возвращает GetDict().storage_
```

<a id="sym-2001459"></a>

## base::Value::list

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1129 · function

```
const ListStorage & base::Value::list() const
```

Границы Ctags · строки 1129–1129

```
1129 Возвращает GetList().storage_
```

<a id="sym-2001460"></a>

## base::Value::list

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1130 · function

```
ListStorage & base::Value::list()
```

Границы Ctags · строки 1130–1130

```
1130 Возвращает GetList().storage_
```

<a id="sym-2001461"></a>

## base::Value::Value

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1133 · prototype

```
base::Value::Value(const LegacyDictStorage & storage)
```

Комментарий исходника

```
Internal constructors, allowing the simplify the implementation of Clone().
```

<a id="sym-2001462"></a>

## base::Value::Value

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1134 · prototype

```
base::Value::Value(LegacyDictStorage && storage)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001463"></a>

## base::Value::DoubleStorage::DoubleStorage

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1150 · prototype

```
base::Value::DoubleStorage::DoubleStorage(double v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001464"></a>

## base::Value::DoubleStorage::DoubleStorage

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1151 · prototype

```
base::Value::DoubleStorage::DoubleStorage(const DoubleStorage &)
```

Явное объявление · строки 1151–1151

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2001465"></a>

## base::Value::DoubleStorage::operator =

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1152 · prototype

```
DoubleStorage & base::Value::DoubleStorage::operator =(const DoubleStorage &)
```

Явное объявление · строки 1152–1152

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2001466"></a>

## base::Value::DoubleStorage::operator double

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1166 · function

```
base::Value::DoubleStorage::operator double() const
```

Границы Ctags · строки 1166–1166

```
1166 Возвращает base::bit_cast<double>(v_)
```

<a id="sym-2001467"></a>

## base::Value::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1169 · function

```
bool base::Value::operator ==(const DoubleStorage & lhs,const DoubleStorage & rhs)
```

AST · строки 1169–1171

```
1170 Возвращает double{lhs} == double{rhs}
```

<a id="sym-2001468"></a>

## base::Value::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1173 · function

```
bool base::Value::operator !=(const DoubleStorage & lhs,const DoubleStorage & rhs)
```

AST · строки 1173–1175

```
1174 Возвращает !(lhs == rhs)
```

<a id="sym-2001469"></a>

## base::Value::operator <

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1177 · function

```
bool base::Value::operator <(const DoubleStorage & lhs,const DoubleStorage & rhs)
```

AST · строки 1177–1179

```
1178 Возвращает double{lhs} < double{rhs}
```

<a id="sym-2001470"></a>

## base::Value::operator >

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1181 · function

```
bool base::Value::operator >(const DoubleStorage & lhs,const DoubleStorage & rhs)
```

Результат определяет оператор < для левого операнда rhs и правого операнда lhs.

AST · строки 1181–1183

```
1182 Возвращает rhs < lhs
```

<a id="sym-2001471"></a>

## base::Value::operator <=

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1185 · function

```
bool base::Value::operator <=(const DoubleStorage & lhs,const DoubleStorage & rhs)
```

AST · строки 1185–1187

```
1186 Возвращает !(rhs < lhs)
```

<a id="sym-2001472"></a>

## base::Value::operator >=

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1189 · function

```
bool base::Value::operator >=(const DoubleStorage & lhs,const DoubleStorage & rhs)
```

AST · строки 1189–1191

```
1190 Возвращает !(lhs < rhs)
```

<a id="sym-2001473"></a>

## base::Value::Value

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1197 · prototype

```
base::Value::Value(absl::monostate)
```

Комментарий исходника

```
Internal constructors, allowing the simplify the implementation of Clone().
```

<a id="sym-2001474"></a>

## base::Value::Value

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1198 · prototype

```
base::Value::Value(DoubleStorage storage)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001475"></a>

## base::DictAdapterForMigration::DictAdapterForMigration

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1233 · prototype

```
base::DictAdapterForMigration::DictAdapterForMigration()
```

Явное объявление · строки 1233–1233

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2001476"></a>

## base::DictAdapterForMigration::DictAdapterForMigration

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1236 · prototype

```
base::DictAdapterForMigration::DictAdapterForMigration(const Value::Dict &)
```

Комментарий исходника

```
NOLINTNEXTLINE(google-explicit-constructor)
```

<a id="sym-2001477"></a>

## base::DictAdapterForMigration::DictAdapterForMigration

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1238 · prototype

```
base::DictAdapterForMigration::DictAdapterForMigration(const DictionaryValue &)
```

Комментарий исходника

```
NOLINTNEXTLINE(google-explicit-constructor)
```

<a id="sym-2001478"></a>

## base::DictAdapterForMigration::empty

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1240 · prototype

```
bool base::DictAdapterForMigration::empty() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001479"></a>

## base::DictAdapterForMigration::size

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1241 · prototype

```
size_t base::DictAdapterForMigration::size() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001480"></a>

## base::DictAdapterForMigration::begin

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1243 · prototype

```
const_iterator base::DictAdapterForMigration::begin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001481"></a>

## base::DictAdapterForMigration::cbegin

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1244 · prototype

```
const_iterator base::DictAdapterForMigration::cbegin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001482"></a>

## base::DictAdapterForMigration::end

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1245 · prototype

```
const_iterator base::DictAdapterForMigration::end() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001483"></a>

## base::DictAdapterForMigration::cend

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1246 · prototype

```
const_iterator base::DictAdapterForMigration::cend() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001484"></a>

## base::DictAdapterForMigration::contains

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1248 · prototype

```
bool base::DictAdapterForMigration::contains(base::StringPiece key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001485"></a>

## base::DictAdapterForMigration::Clone

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1250 · prototype

```
Value::Dict base::DictAdapterForMigration::Clone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001486"></a>

## base::DictAdapterForMigration::Find

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1252 · prototype

```
const Value * base::DictAdapterForMigration::Find(StringPiece key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001487"></a>

## base::DictAdapterForMigration::FindBool

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1253 · prototype

```
absl::optional<bool> base::DictAdapterForMigration::FindBool(StringPiece key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001488"></a>

## base::DictAdapterForMigration::FindInt

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1254 · prototype

```
absl::optional<int> base::DictAdapterForMigration::FindInt(StringPiece key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001489"></a>

## base::DictAdapterForMigration::FindDouble

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1255 · prototype

```
absl::optional<double> base::DictAdapterForMigration::FindDouble(StringPiece key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001490"></a>

## base::DictAdapterForMigration::FindString

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1256 · prototype

```
const std::string * base::DictAdapterForMigration::FindString(StringPiece key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001491"></a>

## base::DictAdapterForMigration::FindBlob

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1257 · prototype

```
const Value::BlobStorage * base::DictAdapterForMigration::FindBlob(StringPiece key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001492"></a>

## base::DictAdapterForMigration::FindDict

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1258 · prototype

```
const Value::Dict * base::DictAdapterForMigration::FindDict(StringPiece key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001493"></a>

## base::DictAdapterForMigration::FindList

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1259 · prototype

```
const Value::List * base::DictAdapterForMigration::FindList(StringPiece key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001494"></a>

## base::DictAdapterForMigration::FindByDottedPath

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1261 · prototype

```
const Value * base::DictAdapterForMigration::FindByDottedPath(StringPiece path) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001495"></a>

## base::DictAdapterForMigration::FindBoolByDottedPath

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1263 · prototype

```
absl::optional<bool> base::DictAdapterForMigration::FindBoolByDottedPath(StringPiece path) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001496"></a>

## base::DictAdapterForMigration::FindIntByDottedPath

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1264 · prototype

```
absl::optional<int> base::DictAdapterForMigration::FindIntByDottedPath(StringPiece path) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001497"></a>

## base::DictAdapterForMigration::FindDoubleByDottedPath

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1265 · prototype

```
absl::optional<double> base::DictAdapterForMigration::FindDoubleByDottedPath(StringPiece path) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001498"></a>

## base::DictAdapterForMigration::FindStringByDottedPath

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1266 · prototype

```
const std::string * base::DictAdapterForMigration::FindStringByDottedPath(StringPiece path) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001499"></a>

## base::DictAdapterForMigration::FindBlobByDottedPath

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1267 · prototype

```
const Value::BlobStorage * base::DictAdapterForMigration::FindBlobByDottedPath(StringPiece path) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001500"></a>

## base::DictAdapterForMigration::FindDictByDottedPath

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1268 · prototype

```
const Value::Dict * base::DictAdapterForMigration::FindDictByDottedPath(StringPiece path) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001501"></a>

## base::DictAdapterForMigration::FindListByDottedPath

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1269 · prototype

```
const Value::List * base::DictAdapterForMigration::FindListByDottedPath(StringPiece path) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001502"></a>

## base::DictAdapterForMigration::DebugString

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1271 · prototype

```
std::string base::DictAdapterForMigration::DebugString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001503"></a>

## base::DictAdapterForMigration::WriteIntoTrace

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1274 · prototype

```
void base::DictAdapterForMigration::WriteIntoTrace(perfetto::TracedValue) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001504"></a>

## base::DictAdapterForMigration::dict_for_test

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1277 · prototype

```
const Value::Dict & base::DictAdapterForMigration::dict_for_test() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001505"></a>

## base::DictionaryValue::From

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1291 · prototype

```
std::unique_ptr<DictionaryValue> base::DictionaryValue::From(std::unique_ptr<Value> value)
```

Комментарий исходника

```
Returns `value` if it is a dictionary, nullptr otherwise.
```

<a id="sym-2001506"></a>

## base::DictionaryValue::DictionaryValue

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1293 · prototype

```
base::DictionaryValue::DictionaryValue()
```

Вхождение вызова · строки 1293–1293

```
1293 В теле другой функции вызывается DictionaryValue(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2001507"></a>

## base::DictionaryValue::DictionaryValue

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1294 · prototype

```
base::DictionaryValue::DictionaryValue(const LegacyDictStorage & in_dict)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001508"></a>

## base::DictionaryValue::DictionaryValue

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1295 · prototype

```
base::DictionaryValue::DictionaryValue(LegacyDictStorage && in_dict)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001509"></a>

## base::DictionaryValue::Set

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1309 · prototype

```
Value * base::DictionaryValue::Set(StringPiece path,std::unique_ptr<Value> in_value)
```

Комментарий исходника

```
Sets the Value associated with the given path starting from this object.
A path has the form "<key>" or "<key>.<key>.[...]", where "." indexes
into the next DictionaryValue down.  Obviously, "." can't be used
within a key, but there are no other restrictions on keys.
If the key at any step of the way doesn't exist, or exists but isn't
a DictionaryValue, a new DictionaryValue will be created and attached
to the path in that location. `in_value` must be non-null.
Returns a pointer to the inserted value.

DEPRECATED: prefer `Value::Dict::Set()` (if the path only has one
component, i.e. has no dots), or `Value::Dict::SetByDottedPath()`
otherwise.
```

<a id="sym-2001510"></a>

## base::DictionaryValue::SetBoolean

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1317 · prototype

```
Value * base::DictionaryValue::SetBoolean(StringPiece path,bool in_value)
```

Комментарий исходника

```
Convenience forms of Set().  These methods will replace any existing
value at that path, even if it has a different type.

DEPRECATED: prefer `Value::Dict::Set()` (if the path only has one
component, i.e. has no dots), or `Value::Dict::SetByDottedPath()`
otherwise.
```

<a id="sym-2001511"></a>

## base::DictionaryValue::SetInteger

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1321 · prototype

```
Value * base::DictionaryValue::SetInteger(StringPiece path,int in_value)
```

Комментарий исходника

```
DEPRECATED: prefer `Value::Dict::Set()` (if the path only has one
component, i.e. has no dots), or `Value::Dict::SetByDottedPath()`
otherwise.
```

<a id="sym-2001512"></a>

## base::DictionaryValue::SetString

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1325 · prototype

```
Value * base::DictionaryValue::SetString(StringPiece path,StringPiece in_value)
```

Комментарий исходника

```
DEPRECATED: prefer `Value::Dict::Set()` (if the path only has one
component, i.e. has no dots), or `Value::Dict::SetByDottedPath()`
otherwise.
```

<a id="sym-2001513"></a>

## base::DictionaryValue::SetString

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1329 · prototype

```
Value * base::DictionaryValue::SetString(StringPiece path,const std::u16string & in_value)
```

Комментарий исходника

```
DEPRECATED: prefer `Value::Dict::Set()` (if the path only has one
component, i.e. has no dots), or `Value::Dict::SetByDottedPath()`
otherwise.
```

<a id="sym-2001514"></a>

## base::DictionaryValue::SetList

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1333 · prototype

```
ListValue * base::DictionaryValue::SetList(StringPiece path,std::unique_ptr<ListValue> in_value)
```

Комментарий исходника

```
DEPRECATED: prefer `Value::Dict::Set()` (if the path only has one
component, i.e. has no dots), or `Value::Dict::SetByDottedPath()`
otherwise.
```

<a id="sym-2001515"></a>

## base::DictionaryValue::Get

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1347 · prototype

```
bool base::DictionaryValue::Get(StringPiece path,const Value ** out_value) const
```

Комментарий исходника

```
Gets the Value associated with the given path starting from this object.
A path has the form "<key>" or "<key>.<key>.[...]", where "." indexes
into the next DictionaryValue down.  If the path can be resolved
successfully, the value for the last key in the path will be returned
through the `out_value` parameter, and the function will return true.
Otherwise, it will return false and `out_value` will be untouched.
Note that the dictionary always owns the value that's returned.
`out_value` is optional and will only be set if non-NULL.

DEPRECATED: prefer `Value::Dict::Find()` (if the path only has one
component, i.e. has no dots), or `Value::Dict::FindByDottedPath()`
otherwise.
```

<a id="sym-2001516"></a>

## base::DictionaryValue::Get

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1348 · prototype

```
bool base::DictionaryValue::Get(StringPiece path,Value ** out_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001517"></a>

## base::DictionaryValue::GetInteger

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1358 · prototype

```
bool base::DictionaryValue::GetInteger(StringPiece path,int * out_value) const
```

Комментарий исходника

```
These are convenience forms of `Get()`.  The value will be retrieved
and the return value will be true if the path is valid and the value at
the end of the path can be returned in the form specified.
`out_value` is optional and will only be set if non-NULL.

DEPRECATED: prefer `Value::Dict::FindInt()` (if the path only has one
component, i.e. has no dots), or `Value::Dict::FindIntByDottedPath()`
otherwise.
```

<a id="sym-2001518"></a>

## base::DictionaryValue::GetString

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1362 · prototype

```
bool base::DictionaryValue::GetString(StringPiece path,std::string * out_value) const
```

Комментарий исходника

```
DEPRECATED: prefer `Value::Dict::FindString()` (if the path only has one
component, i.e. has no dots), or `Value::Dict::FindStringByDottedPath()`
otherwise.
```

<a id="sym-2001519"></a>

## base::DictionaryValue::GetDictionary

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1366 · prototype

```
bool base::DictionaryValue::GetDictionary(StringPiece path,const DictionaryValue ** out_value) const
```

Комментарий исходника

```
DEPRECATED: prefer `Value::Dict::FindDict()` (if the path only has one
component, i.e. has no dots), or `Value::Dict::FindDictByDottedPath()`
otherwise.
```

<a id="sym-2001520"></a>

## base::DictionaryValue::GetDictionary

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1367 · prototype

```
bool base::DictionaryValue::GetDictionary(StringPiece path,DictionaryValue ** out_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001521"></a>

## base::DictionaryValue::GetList

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1371 · prototype

```
bool base::DictionaryValue::GetList(StringPiece path,const ListValue ** out_value) const
```

Комментарий исходника

```
DEPRECATED: prefer `Value::Dict::FindList()` (if the path only has one
component, i.e. has no dots), or `Value::Dict::FindListByDottedPath()`
otherwise.
```

<a id="sym-2001522"></a>

## base::DictionaryValue::GetList

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1372 · prototype

```
bool base::DictionaryValue::GetList(StringPiece path,ListValue ** out_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001523"></a>

## base::DictionaryValue::Swap

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1375 · prototype

```
void base::DictionaryValue::Swap(DictionaryValue * other)
```

Комментарий исходника

```
Swaps contents with the `other` dictionary.
```

<a id="sym-2001524"></a>

## base::ListValue::From

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1387 · prototype

```
std::unique_ptr<ListValue> base::ListValue::From(std::unique_ptr<Value> value)
```

Комментарий исходника

```
Returns `value` if it is a list, nullptr otherwise.
```

<a id="sym-2001525"></a>

## base::ListValue::ListValue

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1389 · prototype

```
base::ListValue::ListValue()
```

Вхождение вызова · строки 1389–1389

```
1389 В теле другой функции вызывается ListValue(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2001526"></a>

## base::ListValue::Append

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1397 · prototype

```
void base::ListValue::Append(base::Value::Dict in_dict)
```

Комментарий исходника

```
DEPRECATED: prefer `Value::List::Append()`. Provided to simplify
incremental migration and intentionally only defined on ListValue and not
Value.
```

<a id="sym-2001527"></a>

## base::ListValue::Append

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1398 · prototype

```
void base::ListValue::Append(base::Value::List in_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001528"></a>

## base::ValueView::ValueView

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1422 · prototype

```
base::ValueView::ValueView()
```

Явное объявление · строки 1422–1422

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2001529"></a>

## base::ValueView::ValueView

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1423 · function

```
base::ValueView::ValueView(bool value)
```

AST · строки 1423–1423

```
1423 Инициализирует — : data_view_(value)
1423 Пустое тело функции.
```

<a id="sym-2001530"></a>

## base::ValueView::ValueView

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1425 · prototype

```
base::ValueView::ValueView(const T *)
```

Явное объявление · строки 1425–1425

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2001531"></a>

## base::ValueView::ValueView

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1426 · function

```
base::ValueView::ValueView(int value)
```

AST · строки 1426–1426

```
1426 Инициализирует — : data_view_(value)
1426 Пустое тело функции.
```

<a id="sym-2001532"></a>

## base::ValueView::ValueView

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1427 · function

```
base::ValueView::ValueView(double value)
```

AST · строки 1427–1428

```
1428 Инициализирует — : data_view_(absl::in_place_type_t<Value::DoubleStorage>(), value)
1428 Пустое тело функции.
```

<a id="sym-2001533"></a>

## base::ValueView::ValueView

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1429 · function

```
base::ValueView::ValueView(StringPiece value)
```

AST · строки 1429–1429

```
1429 Инициализирует — : data_view_(value)
1429 Пустое тело функции.
```

<a id="sym-2001534"></a>

## base::ValueView::ValueView

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1430 · function

```
base::ValueView::ValueView(const char * value)
```

AST · строки 1430–1430

```
1430 Инициализирует — : ValueView(StringPiece(value))
1430 Пустое тело функции.
```

<a id="sym-2001535"></a>

## base::ValueView::ValueView

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1431 · function

```
base::ValueView::ValueView(const std::string & value)
```

AST · строки 1431–1431

```
1431 Инициализирует — : ValueView(StringPiece(value))
1431 Пустое тело функции.
```

<a id="sym-2001536"></a>

## base::ValueView::ValueView

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1436 · function

```
base::ValueView::ValueView(const Value::BlobStorage & value)
```

AST · строки 1436–1436

```
1436 Инициализирует — : data_view_(value)
1436 Пустое тело функции.
```

<a id="sym-2001537"></a>

## base::ValueView::ValueView

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1437 · function

```
base::ValueView::ValueView(const Value::Dict & value)
```

AST · строки 1437–1437

```
1437 Инициализирует — : data_view_(value)
1437 Пустое тело функции.
```

<a id="sym-2001538"></a>

## base::ValueView::ValueView

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1438 · function

```
base::ValueView::ValueView(const Value::List & value)
```

AST · строки 1438–1438

```
1438 Инициализирует — : data_view_(value)
1438 Пустое тело функции.
```

<a id="sym-2001539"></a>

## base::ValueView::ValueView

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1439 · prototype

```
base::ValueView::ValueView(const Value & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001540"></a>

## base::ValueView::Visit

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1444 · function

```
auto base::ValueView::Visit(Visitor && visitor) const
```

AST · строки 1444–1446

```
1445 Возвращает absl::visit(std::forward<Visitor>(visitor), data_view_)
```

<a id="sym-2001541"></a>

## base::ValueView::ToValue

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1449 · prototype

```
Value base::ValueView::ToValue() const
```

Комментарий исходника

```
Returns a clone of the underlying Value.
```

<a id="sym-2001542"></a>

## base::ValueView::data_view_for_test

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1464 · function

```
const ViewType & base::ValueView::data_view_for_test() const
```

Границы Ctags · строки 1464–1464

```
1464 Возвращает data_view_
```

<a id="sym-2001543"></a>

## base::ValueSerializer::~ValueSerializer

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1474 · prototype

```
base::ValueSerializer::~ValueSerializer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2001544"></a>

## base::ValueSerializer::Serialize

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1476 · prototype

```
bool base::ValueSerializer::Serialize(ValueView root)
```

Явное объявление · строки 1476–1476

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2001545"></a>

## base::ValueDeserializer::~ValueDeserializer

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1483 · prototype

```
base::ValueDeserializer::~ValueDeserializer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2001546"></a>

## base::ValueDeserializer::Deserialize

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1495 · prototype

```
std::unique_ptr<Value> base::ValueDeserializer::Deserialize(int * error_code,std::string * error_message)
```

Явное объявление · строки 1495–1495

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2001547"></a>

## base::ValueDeserializer::ErrorCodeIsDataError

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1522 · function

```
bool base::ValueDeserializer::ErrorCodeIsDataError(int error_code)
```

AST · строки 1522–1525

```
1523 Возвращает (kErrorCodeInvalidFormat <= error_code) && (error_code < kErrorCodeFirstMetadataError)
```

<a id="sym-2001548"></a>

## base::operator <<

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1529 · prototype

```
BASE_EXPORT std::ostream & base::operator <<(std::ostream & out,const Value & value)
```

Комментарий исходника

```
Stream operator so Values can be pretty printed by gtest.
```

<a id="sym-2001549"></a>

## base::operator <<

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1530 · prototype

```
BASE_EXPORT std::ostream & base::operator <<(std::ostream & out,const Value::Dict & dict)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001550"></a>

## base::operator <<

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1532 · prototype

```
BASE_EXPORT std::ostream & base::operator <<(std::ostream & out,const Value::List & list)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001551"></a>

## base::operator <<

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1537 · function

```
BASE_EXPORT std::ostream & base::operator <<(std::ostream & out,const DictionaryValue & value)
```

Границы Ctags · строки 1537–1540

```
1539 Возвращает out << static_cast<const Value&>(value)
```

<a id="sym-2001552"></a>

## base::operator <<

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1542 · function

```
BASE_EXPORT std::ostream & base::operator <<(std::ostream & out,const ListValue & value)
```

Границы Ctags · строки 1542–1545

```
1544 Возвращает out << static_cast<const Value&>(value)
```

<a id="sym-2001553"></a>

## base::operator <<

Source/ThirdParty/WebRTC/5414/Include/base/values.h, строка 1548 · prototype

```
BASE_EXPORT std::ostream & base::operator <<(std::ostream & out,const Value::Type & type)
```

Комментарий исходника

```
Stream operator so that enum class Types can be used in log statements.
```

<a id="sym-2001554"></a>

## base::Version::Version

Source/ThirdParty/WebRTC/5414/Include/base/version.h, строка 25 · prototype

```
base::Version::Version()
```

Комментарий исходника

```
The only thing you can legally do to a default constructed
Version object is assign to it.
```

<a id="sym-2001555"></a>

## base::Version::Version

Source/ThirdParty/WebRTC/5414/Include/base/version.h, строка 27 · prototype

```
base::Version::Version(const Version & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001556"></a>

## base::Version::Version

Source/ThirdParty/WebRTC/5414/Include/base/version.h, строка 32 · prototype

```
base::Version::Version(StringPiece version_str)
```

Комментарий исходника

```
Initializes from a decimal dotted version number, like "0.1.1".
Each component is limited to a uint16_t. Call IsValid() to learn
the outcome.
```

<a id="sym-2001557"></a>

## base::Version::Version

Source/ThirdParty/WebRTC/5414/Include/base/version.h, строка 36 · prototype

```
base::Version::Version(std::vector<uint32_t> components)
```

Комментарий исходника

```
Initializes from a vector of components, like {1, 2, 3, 4}. Call IsValid()
to learn the outcome.
```

<a id="sym-2001558"></a>

## base::Version::~Version

Source/ThirdParty/WebRTC/5414/Include/base/version.h, строка 38 · prototype

```
base::Version::~Version()
```

Реализация для этой записи пока не установлена.

<a id="sym-2001559"></a>

## base::Version::IsValid

Source/ThirdParty/WebRTC/5414/Include/base/version.h, строка 41 · prototype

```
bool base::Version::IsValid() const
```

Комментарий исходника

```
Returns true if the object contains a valid version number.
```

<a id="sym-2001560"></a>

## base::Version::IsValidWildcardString

Source/ThirdParty/WebRTC/5414/Include/base/version.h, строка 47 · prototype

```
bool base::Version::IsValidWildcardString(StringPiece wildcard_string)
```

Комментарий исходника

```
Returns true if the version wildcard string is valid. The version wildcard
string may end with ".*" (e.g. 1.2.*, 1.*). Any other arrangement with "*"
is invalid (e.g. 1.*.3 or 1.2.3*). This functions defaults to standard
Version behavior (IsValid) if no wildcard is present.
```

<a id="sym-2001561"></a>

## base::Version::CompareTo

Source/ThirdParty/WebRTC/5414/Include/base/version.h, строка 50 · prototype

```
int base::Version::CompareTo(const Version & other) const
```

Комментарий исходника

```
Returns -1, 0, 1 for <, ==, >.
```

<a id="sym-2001562"></a>

## base::Version::CompareToWildcardString

Source/ThirdParty/WebRTC/5414/Include/base/version.h, строка 56 · prototype

```
int base::Version::CompareToWildcardString(StringPiece wildcard_string) const
```

Комментарий исходника

```
Given a valid version object, compare if a |wildcard_string| results in a
newer version. This function will default to CompareTo if the string does
not end in wildcard sequence ".*". IsValidWildcard(wildcard_string) must be
true before using this function.
```

<a id="sym-2001563"></a>

## base::Version::GetString

Source/ThirdParty/WebRTC/5414/Include/base/version.h, строка 59 · prototype

```
std::string base::Version::GetString() const
```

Комментарий исходника

```
Return the string representation of this version.
```

<a id="sym-2001564"></a>

## base::Version::components

Source/ThirdParty/WebRTC/5414/Include/base/version.h, строка 61 · function

```
const std::vector<uint32_t> & base::Version::components() const
```

Границы Ctags · строки 61–61

```
61 Возвращает components_
```

<a id="sym-2001565"></a>

## base::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/version.h, строка 67 · prototype

```
BASE_EXPORT bool base::operator ==(const Version & v1,const Version & v2)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001566"></a>

## base::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/version.h, строка 68 · prototype

```
BASE_EXPORT bool base::operator !=(const Version & v1,const Version & v2)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001567"></a>

## base::operator <

Source/ThirdParty/WebRTC/5414/Include/base/version.h, строка 69 · prototype

```
BASE_EXPORT bool base::operator <(const Version & v1,const Version & v2)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001568"></a>

## base::operator <=

Source/ThirdParty/WebRTC/5414/Include/base/version.h, строка 70 · prototype

```
BASE_EXPORT bool base::operator <=(const Version & v1,const Version & v2)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001569"></a>

## base::operator >

Source/ThirdParty/WebRTC/5414/Include/base/version.h, строка 71 · prototype

```
BASE_EXPORT bool base::operator >(const Version & v1,const Version & v2)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001570"></a>

## base::operator >=

Source/ThirdParty/WebRTC/5414/Include/base/version.h, строка 72 · prototype

```
BASE_EXPORT bool base::operator >=(const Version & v1,const Version & v2)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001571"></a>

## base::operator <<

Source/ThirdParty/WebRTC/5414/Include/base/version.h, строка 73 · prototype

```
BASE_EXPORT std::ostream & base::operator <<(std::ostream & stream,const Version & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001572"></a>

## logging::VlogInfo::VlogInfo

Source/ThirdParty/WebRTC/5414/Include/base/vlog.h, строка 40 · prototype

```
logging::VlogInfo::VlogInfo(const std::string & v_switch,const std::string & vmodule_switch,int * min_log_level)
```

Комментарий исходника

```
|v_switch| gives the default maximal active V-logging level; 0 is
the default.  Normally positive values are used for V-logging
levels.

|vmodule_switch| gives the per-module maximal V-logging levels to
override the value given by |v_switch|.
E.g. "my_module=2,foo*=3" would change the logging level for all
code in source files "my_module.*" and "foo*.*" ("-inl" suffixes
are also disregarded for this matching).

|min_log_level| points to an int that stores the log level. If a valid
|v_switch| is provided, it will set the log level, and the default
vlog severity will be read from there.

Any pattern containing a forward or backward slash will be tested
against the whole pathname and not just the module.  E.g.,
"*/foo/bar/*=2" would change the logging level for all code in
source files under a "foo/bar" directory.
```

<a id="sym-2001573"></a>

## logging::VlogInfo::VlogInfo

Source/ThirdParty/WebRTC/5414/Include/base/vlog.h, строка 43 · prototype

```
logging::VlogInfo::VlogInfo(const VlogInfo &)
```

Явное объявление · строки 43–43

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2001574"></a>

## logging::VlogInfo::operator =

Source/ThirdParty/WebRTC/5414/Include/base/vlog.h, строка 44 · prototype

```
VlogInfo & logging::VlogInfo::operator =(const VlogInfo &)
```

Явное объявление · строки 44–44

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2001575"></a>

## logging::VlogInfo::~VlogInfo

Source/ThirdParty/WebRTC/5414/Include/base/vlog.h, строка 45 · prototype

```
logging::VlogInfo::~VlogInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-2001576"></a>

## logging::VlogInfo::GetVlogLevel

Source/ThirdParty/WebRTC/5414/Include/base/vlog.h, строка 49 · prototype

```
int logging::VlogInfo::GetVlogLevel(base::StringPiece file) const
```

Комментарий исходника

```
Returns the vlog level for a given file (usually taken from
__FILE__).
```

<a id="sym-2001577"></a>

## logging::VlogInfo::WithSwitches

Source/ThirdParty/WebRTC/5414/Include/base/vlog.h, строка 53 · prototype

```
VlogInfo * logging::VlogInfo::WithSwitches(const std::string & vmodule_switch) const
```

Комментарий исходника

```
Returns a new VlogInfo based on |this| but with extra modules/levels added
according to |vmodule_switch|.
```

<a id="sym-2001578"></a>

## logging::VlogInfo::SetMaxVlogLevel

Source/ThirdParty/WebRTC/5414/Include/base/vlog.h, строка 56 · prototype

```
void logging::VlogInfo::SetMaxVlogLevel(int level)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001579"></a>

## logging::VlogInfo::GetMaxVlogLevel

Source/ThirdParty/WebRTC/5414/Include/base/vlog.h, строка 57 · prototype

```
int logging::VlogInfo::GetMaxVlogLevel() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001580"></a>

## logging::VlogInfo::VmodulePattern::VmodulePattern

Source/ThirdParty/WebRTC/5414/Include/base/vlog.h, строка 64 · prototype

```
logging::VlogInfo::VmodulePattern::VmodulePattern(const std::string & pattern)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001581"></a>

## logging::VlogInfo::VmodulePattern::VmodulePattern

Source/ThirdParty/WebRTC/5414/Include/base/vlog.h, строка 66 · prototype

```
logging::VlogInfo::VmodulePattern::VmodulePattern()
```

Реализация для этой записи пока не установлена.

<a id="sym-2001582"></a>

## logging::VlogInfo::VlogInfo

Source/ThirdParty/WebRTC/5414/Include/base/vlog.h, строка 73 · prototype

```
logging::VlogInfo::VlogInfo(std::vector<VmodulePattern> vmodule_levels,int * min_log_level)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001583"></a>

## logging::VlogInfo::ParseVmoduleLevels

Source/ThirdParty/WebRTC/5414/Include/base/vlog.h, строка 77 · prototype

```
std::vector<VmodulePattern> logging::VlogInfo::ParseVmoduleLevels(const std::string & vmodule_switch)
```

Комментарий исходника

```
Parses `VmodulePatterns` from a string, typically provided on the
commandline.
```

<a id="sym-2001584"></a>

## logging::MatchVlogPattern

Source/ThirdParty/WebRTC/5414/Include/base/vlog.h, строка 94 · prototype

```
BASE_EXPORT bool logging::MatchVlogPattern(base::StringPiece string,base::StringPiece vlog_pattern)
```

Комментарий исходника

```
Returns true if the string passed in matches the vlog pattern.  The
vlog pattern string can contain wildcards like * and ?.  ? matches
exactly one character while * matches 0 or more characters.  Also,
as a special case, a / or \ character matches either / or \.

Examples:
"kh?n" matches "khan" but not "khn" or "khaan"
"kh*n" matches "khn", "khan", or even "khaaaaan"
"/foo\bar" matches "/foo/bar", "\foo\bar", or "/foo\bar"
(disregarding C escaping rules)
```

<a id="sym-2001585"></a>

## base::win::AccessToken::Group::GetSid

Source/ThirdParty/WebRTC/5414/Include/base/win/access_token.h, строка 28 · function

```
const Sid & base::win::AccessToken::Group::GetSid() const
```

Границы Ctags · строки 28–28

```
28 Возвращает sid_
```

<a id="sym-2001586"></a>

## base::win::AccessToken::Group::GetAttributes

Source/ThirdParty/WebRTC/5414/Include/base/win/access_token.h, строка 30 · function

```
DWORD base::win::AccessToken::Group::GetAttributes() const
```

AST · строки 30–30

```
30 Возвращает attributes_
```

<a id="sym-2001587"></a>

## base::win::AccessToken::Group::IsIntegrity

Source/ThirdParty/WebRTC/5414/Include/base/win/access_token.h, строка 32 · prototype

```
bool base::win::AccessToken::Group::IsIntegrity() const
```

Комментарий исходника

```
Returns true if the group is an integrity level.
```

<a id="sym-2001588"></a>

## base::win::AccessToken::Group::IsEnabled

Source/ThirdParty/WebRTC/5414/Include/base/win/access_token.h, строка 34 · prototype

```
bool base::win::AccessToken::Group::IsEnabled() const
```

Комментарий исходника

```
Returns true if the group is enabled.
```

<a id="sym-2001589"></a>

## base::win::AccessToken::Group::IsDenyOnly

Source/ThirdParty/WebRTC/5414/Include/base/win/access_token.h, строка 36 · prototype

```
bool base::win::AccessToken::Group::IsDenyOnly() const
```

Комментарий исходника

```
Returns true if the group is deny only.
```

<a id="sym-2001590"></a>

## base::win::AccessToken::Group::IsLogonId

Source/ThirdParty/WebRTC/5414/Include/base/win/access_token.h, строка 38 · prototype

```
bool base::win::AccessToken::Group::IsLogonId() const
```

Комментарий исходника

```
Returns true if the group is the logon ID.
```

<a id="sym-2001591"></a>

## base::win::AccessToken::Group::Group

Source/ThirdParty/WebRTC/5414/Include/base/win/access_token.h, строка 40 · prototype

```
base::win::AccessToken::Group::Group(Sid && sid,DWORD attributes)
```

Вхождение вызова · строки 40–40

```
40 В теле другой функции вызывается Group(Sid&& sid, DWORD attributes). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2001592"></a>

## base::win::AccessToken::Group::Group

Source/ThirdParty/WebRTC/5414/Include/base/win/access_token.h, строка 41 · prototype

```
base::win::AccessToken::Group::Group(Group &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001593"></a>

## base::win::AccessToken::Group::~Group

Source/ThirdParty/WebRTC/5414/Include/base/win/access_token.h, строка 42 · prototype

```
base::win::AccessToken::Group::~Group()
```

Реализация для этой записи пока не установлена.

<a id="sym-2001594"></a>

## base::win::AccessToken::Privilege::GetLuid

Source/ThirdParty/WebRTC/5414/Include/base/win/access_token.h, строка 53 · function

```
CHROME_LUID base::win::AccessToken::Privilege::GetLuid() const
```

AST · строки 53–53

```
53 Возвращает luid_
```

<a id="sym-2001595"></a>

## base::win::AccessToken::Privilege::GetAttributes

Source/ThirdParty/WebRTC/5414/Include/base/win/access_token.h, строка 55 · function

```
DWORD base::win::AccessToken::Privilege::GetAttributes() const
```

AST · строки 55–55

```
55 Возвращает attributes_
```

<a id="sym-2001596"></a>

## base::win::AccessToken::Privilege::GetName

Source/ThirdParty/WebRTC/5414/Include/base/win/access_token.h, строка 57 · prototype

```
std::wstring base::win::AccessToken::Privilege::GetName() const
```

Комментарий исходника

```
Get the name of the privilege.
```

<a id="sym-2001597"></a>

## base::win::AccessToken::Privilege::IsEnabled

Source/ThirdParty/WebRTC/5414/Include/base/win/access_token.h, строка 59 · prototype

```
bool base::win::AccessToken::Privilege::IsEnabled() const
```

Комментарий исходника

```
Returns true if the privilege is enabled.
```

<a id="sym-2001598"></a>

## base::win::AccessToken::Privilege::Privilege

Source/ThirdParty/WebRTC/5414/Include/base/win/access_token.h, строка 61 · prototype

```
base::win::AccessToken::Privilege::Privilege(CHROME_LUID luid,DWORD attributes)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001599"></a>

## base::win::AccessToken::Dacl::Dacl

Source/ThirdParty/WebRTC/5414/Include/base/win/access_token.h, строка 72 · prototype

```
base::win::AccessToken::Dacl::Dacl(const ACL * dacl)
```

Комментарий исходника

```
Constructor, makes a copy of |dacl|.
```

<a id="sym-2001600"></a>

## base::win::AccessToken::Dacl::Dacl

Source/ThirdParty/WebRTC/5414/Include/base/win/access_token.h, строка 73 · prototype

```
base::win::AccessToken::Dacl::Dacl(const Dacl &)
```

Явное объявление · строки 73–73

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2001601"></a>

## base::win::AccessToken::Dacl::operator =

Source/ThirdParty/WebRTC/5414/Include/base/win/access_token.h, строка 74 · prototype

```
Dacl & base::win::AccessToken::Dacl::operator =(const Dacl &)
```

Явное объявление · строки 74–74

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2001602"></a>

## base::win::AccessToken::Dacl::Dacl

Source/ThirdParty/WebRTC/5414/Include/base/win/access_token.h, строка 75 · prototype

```
base::win::AccessToken::Dacl::Dacl(Dacl &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001603"></a>

## base::win::AccessToken::Dacl::~Dacl

Source/ThirdParty/WebRTC/5414/Include/base/win/access_token.h, строка 76 · prototype

```
base::win::AccessToken::Dacl::~Dacl()
```

Реализация для этой записи пока не установлена.

<a id="sym-2001604"></a>

## base::win::AccessToken::Dacl::GetAcl

Source/ThirdParty/WebRTC/5414/Include/base/win/access_token.h, строка 79 · prototype

```
ACL * base::win::AccessToken::Dacl::GetAcl() const
```

Комментарий исходника

```
Get a typed pointer to the ACL.
```

<a id="sym-2001605"></a>

## base::win::AccessToken::FromToken

Source/ThirdParty/WebRTC/5414/Include/base/win/access_token.h, строка 90 · prototype

```
absl::optional<AccessToken> base::win::AccessToken::FromToken(HANDLE token)
```

Комментарий исходника

```
Creates an AccessToken object from a token handle.
|token| the token handle. This handle will be duplicated for TOKEN_QUERY
access, therefore the caller must be granted that access to the token
object. The AccessToken object owns its own copy of the token handle so
the original can be closed.
```

<a id="sym-2001606"></a>

## base::win::AccessToken::FromProcess

Source/ThirdParty/WebRTC/5414/Include/base/win/access_token.h, строка 100 · prototype

```
absl::optional<AccessToken> base::win::AccessToken::FromProcess(HANDLE process,bool impersonation=false)
```

Комментарий исходника

```
Creates an AccessToken object from a process handle.
|process| the process handle. The handle needs to have
PROCESS_QUERY_LIMITED_INFORMATION access to the handle and TOKEN_QUERY
access to the token object.
|impersonation| if true then the process token will be duplicated to an
impersonation token. This allows you to call the IsMember API which
requires an impersonation token. To duplicate TOKEN_DUPLICATE access is
required.
```

<a id="sym-2001607"></a>

## base::win::AccessToken::FromCurrentProcess

Source/ThirdParty/WebRTC/5414/Include/base/win/access_token.h, строка 108 · prototype

```
absl::optional<AccessToken> base::win::AccessToken::FromCurrentProcess(bool impersonation=false)
```

Комментарий исходника

```
Creates an AccessToken object for the current process.
|impersonation| if true then the process token will be duplicated to an
impersonation token. This allows you to call the IsMember API which
requires an impersonation token. To duplicate TOKEN_DUPLICATE access is
required.
```

<a id="sym-2001608"></a>

## base::win::AccessToken::FromThread

Source/ThirdParty/WebRTC/5414/Include/base/win/access_token.h, строка 120 · prototype

```
absl::optional<AccessToken> base::win::AccessToken::FromThread(HANDLE thread,bool open_as_self=true)
```

Комментарий исходника

```
Creates an AccessToken object from a thread handle. The thread must be
impersonating a token for this to succeed.
|thread| the thread handle. The handle needs to have
THREAD_QUERY_LIMITED_INFORMATION access and TOKEN_QUERY access to the
token object.
|open_as_self| open the token using the process token rather than the
current thread's impersonated token.
If the thread isn't impersonating it will return an empty value and the
Win32 last error code will be ERROR_NO_TOKEN.
```

<a id="sym-2001609"></a>

## base::win::AccessToken::FromCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/win/access_token.h, строка 129 · prototype

```
absl::optional<AccessToken> base::win::AccessToken::FromCurrentThread(bool open_as_self=true)
```

Комментарий исходника

```
Creates an AccessToken object from the current thread. The thread must be
impersonating a token for this to succeed.
|open_as_self| open the thread handle using the process token rather
than the current thread's impersonated token.
If the thread isn't impersonating it will return an empty value and the
Win32 last error code will be ERROR_NO_TOKEN.
```

<a id="sym-2001610"></a>

## base::win::AccessToken::FromEffective

Source/ThirdParty/WebRTC/5414/Include/base/win/access_token.h, строка 135 · prototype

```
absl::optional<AccessToken> base::win::AccessToken::FromEffective()
```

Комментарий исходника

```
Creates an AccessToken object for the current thread's effective token.
If the thread is impersonating then it'll try and open the thread token,
otherwise it'll open the process token.
```

<a id="sym-2001611"></a>

## base::win::AccessToken::AccessToken

Source/ThirdParty/WebRTC/5414/Include/base/win/access_token.h, строка 137 · prototype

```
base::win::AccessToken::AccessToken(const AccessToken &)
```

Явное объявление · строки 137–137

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2001612"></a>

## base::win::AccessToken::operator =

Source/ThirdParty/WebRTC/5414/Include/base/win/access_token.h, строка 138 · prototype

```
AccessToken & base::win::AccessToken::operator =(const AccessToken &)
```

Явное объявление · строки 138–138

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2001613"></a>

## base::win::AccessToken::AccessToken

Source/ThirdParty/WebRTC/5414/Include/base/win/access_token.h, строка 139 · prototype

```
base::win::AccessToken::AccessToken(AccessToken &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001614"></a>

## base::win::AccessToken::operator =

Source/ThirdParty/WebRTC/5414/Include/base/win/access_token.h, строка 140 · prototype

```
AccessToken & base::win::AccessToken::operator =(AccessToken &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001615"></a>

## base::win::AccessToken::~AccessToken

Source/ThirdParty/WebRTC/5414/Include/base/win/access_token.h, строка 141 · prototype

```
base::win::AccessToken::~AccessToken()
```

Реализация для этой записи пока не установлена.

<a id="sym-2001616"></a>

## base::win::AccessToken::User

Source/ThirdParty/WebRTC/5414/Include/base/win/access_token.h, строка 144 · prototype

```
Sid base::win::AccessToken::User() const
```

Комментарий исходника

```
Get the token's user SID.
```

<a id="sym-2001617"></a>

## base::win::AccessToken::UserGroup

Source/ThirdParty/WebRTC/5414/Include/base/win/access_token.h, строка 147 · prototype

```
Group base::win::AccessToken::UserGroup() const
```

Комментарий исходника

```
Get the token's user group.
```

<a id="sym-2001618"></a>

## base::win::AccessToken::Owner

Source/ThirdParty/WebRTC/5414/Include/base/win/access_token.h, строка 151 · prototype

```
Sid base::win::AccessToken::Owner() const
```

Комментарий исходника

```
Get the token's owner SID. This can be different to the user SID, it's
used as the default owner for new secured objects.
```

<a id="sym-2001619"></a>

## base::win::AccessToken::PrimaryGroup

Source/ThirdParty/WebRTC/5414/Include/base/win/access_token.h, строка 154 · prototype

```
Sid base::win::AccessToken::PrimaryGroup() const
```

Комментарий исходника

```
Get the token's primary group SID.
```

<a id="sym-2001620"></a>

## base::win::AccessToken::LogonId

Source/ThirdParty/WebRTC/5414/Include/base/win/access_token.h, строка 159 · prototype

```
absl::optional<Sid> base::win::AccessToken::LogonId() const
```

Комментарий исходника

```
Get the token logon SID. Returns an empty value if the token doesn't have
a logon SID. If the logon SID doesn't exist then the Win32 last error code
will be ERROR_NOT_FOUND.
```

<a id="sym-2001621"></a>

## base::win::AccessToken::IntegrityLevel

Source/ThirdParty/WebRTC/5414/Include/base/win/access_token.h, строка 163 · prototype

```
DWORD base::win::AccessToken::IntegrityLevel() const
```

Комментарий исходника

```
Get the token's integrity level. Returns MAXDWORD if the token doesn't
have an integrity level.
```

<a id="sym-2001622"></a>

## base::win::AccessToken::SessionId

Source/ThirdParty/WebRTC/5414/Include/base/win/access_token.h, строка 167 · prototype

```
DWORD base::win::AccessToken::SessionId() const
```

Комментарий исходника

```
Get the token's session ID. Returns MAXDWORD if the token if the session
ID can't be queried.
```

<a id="sym-2001623"></a>

## base::win::AccessToken::Groups

Source/ThirdParty/WebRTC/5414/Include/base/win/access_token.h, строка 170 · prototype

```
std::vector<Group> base::win::AccessToken::Groups() const
```

Комментарий исходника

```
The token's group list.
```

<a id="sym-2001624"></a>

## base::win::AccessToken::IsRestricted

Source/ThirdParty/WebRTC/5414/Include/base/win/access_token.h, строка 173 · prototype

```
bool base::win::AccessToken::IsRestricted() const
```

Комментарий исходника

```
Get whether the token is a restricted.
```

<a id="sym-2001625"></a>

## base::win::AccessToken::RestrictedSids

Source/ThirdParty/WebRTC/5414/Include/base/win/access_token.h, строка 177 · prototype

```
std::vector<Group> base::win::AccessToken::RestrictedSids() const
```

Комментарий исходника

```
The token's restricted SIDs list. If not a restricted token this will
return an empty vector.
```

<a id="sym-2001626"></a>

## base::win::AccessToken::IsAppContainer

Source/ThirdParty/WebRTC/5414/Include/base/win/access_token.h, строка 180 · prototype

```
bool base::win::AccessToken::IsAppContainer() const
```

Комментарий исходника

```
Get whether the token is an appcontainer.
```

<a id="sym-2001627"></a>

## base::win::AccessToken::AppContainerSid

Source/ThirdParty/WebRTC/5414/Include/base/win/access_token.h, строка 184 · prototype

```
absl::optional<Sid> base::win::AccessToken::AppContainerSid() const
```

Комментарий исходника

```
Get the token's appcontainer SID. If not an appcontainer token this will
return an empty value.
```

<a id="sym-2001628"></a>

## base::win::AccessToken::Capabilities

Source/ThirdParty/WebRTC/5414/Include/base/win/access_token.h, строка 188 · prototype

```
std::vector<Group> base::win::AccessToken::Capabilities() const
```

Комментарий исходника

```
The token's capabilities. If not an appcontainer token this will return an
empty vector.
```

<a id="sym-2001629"></a>

## base::win::AccessToken::LinkedToken

Source/ThirdParty/WebRTC/5414/Include/base/win/access_token.h, строка 191 · prototype

```
absl::optional<AccessToken> base::win::AccessToken::LinkedToken() const
```

Комментарий исходника

```
Get the UAC linked token.
```

<a id="sym-2001630"></a>

## base::win::AccessToken::DefaultDacl

Source/ThirdParty/WebRTC/5414/Include/base/win/access_token.h, строка 195 · prototype

```
absl::optional<Dacl> base::win::AccessToken::DefaultDacl() const
```

Комментарий исходника

```
Get the default DACL for the token. Returns an empty value if the token
doesn't have a default DACL.
```

<a id="sym-2001631"></a>

## base::win::AccessToken::Id

Source/ThirdParty/WebRTC/5414/Include/base/win/access_token.h, строка 198 · prototype

```
CHROME_LUID base::win::AccessToken::Id() const
```

Комментарий исходника

```
Get the token's ID.
```

<a id="sym-2001632"></a>

## base::win::AccessToken::AuthenticationId

Source/ThirdParty/WebRTC/5414/Include/base/win/access_token.h, строка 201 · prototype

```
CHROME_LUID base::win::AccessToken::AuthenticationId() const
```

Комментарий исходника

```
Get the token's authentication ID.
```

<a id="sym-2001633"></a>

## base::win::AccessToken::Privileges

Source/ThirdParty/WebRTC/5414/Include/base/win/access_token.h, строка 204 · prototype

```
std::vector<Privilege> base::win::AccessToken::Privileges() const
```

Комментарий исходника

```
Get the token's privileges.
```

<a id="sym-2001634"></a>

## base::win::AccessToken::IsElevated

Source/ThirdParty/WebRTC/5414/Include/base/win/access_token.h, строка 207 · prototype

```
bool base::win::AccessToken::IsElevated() const
```

Комментарий исходника

```
Get whether the token is elevated.
```

<a id="sym-2001635"></a>

## base::win::AccessToken::IsMember

Source/ThirdParty/WebRTC/5414/Include/base/win/access_token.h, строка 213 · prototype

```
bool base::win::AccessToken::IsMember(const Sid & sid) const
```

Комментарий исходника

```
Checks if the sid is a member of the token's groups. The token must be
an impersonation token rather than a primary token. If the token is not an
impersonation token then it returns false and the Win32 last error will be
set to ERROR_NO_IMPERSONATION_TOKEN.
```

<a id="sym-2001636"></a>

## base::win::AccessToken::IsMember

Source/ThirdParty/WebRTC/5414/Include/base/win/access_token.h, строка 219 · prototype

```
bool base::win::AccessToken::IsMember(WellKnownSid known_sid) const
```

Комментарий исходника

```
Checks if the well known sid is a member of the token's groups. The token
must be an impersonation token rather than a primary token. If the token
is not an impersonation token then it returns false and the Win32 last
error will be set to ERROR_NO_IMPERSONATION_TOKEN.
```

<a id="sym-2001637"></a>

## base::win::AccessToken::IsImpersonation

Source/ThirdParty/WebRTC/5414/Include/base/win/access_token.h, строка 223 · prototype

```
bool base::win::AccessToken::IsImpersonation() const
```

Комментарий исходника

```
Checks if the token is an impersonation token. If false then it's a primary
token.
```

<a id="sym-2001638"></a>

## base::win::AccessToken::IsIdentification

Source/ThirdParty/WebRTC/5414/Include/base/win/access_token.h, строка 229 · prototype

```
bool base::win::AccessToken::IsIdentification() const
```

Комментарий исходника

```
Checks if the token can only be used for identification. This is based on
the security impersonation level of the token. If the level is less than
or equal to SecurityIdentification this function returns true. Always
returns false for a primary token.
```

<a id="sym-2001639"></a>

## base::win::AccessToken::AccessToken

Source/ThirdParty/WebRTC/5414/Include/base/win/access_token.h, строка 232 · prototype

```
base::win::AccessToken::AccessToken(HANDLE token)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001640"></a>

## base::win::AsyncOperation::AsyncOperation

Source/ThirdParty/WebRTC/5414/Include/base/win/async_operation.h, строка 104 · function

```
base::win::AsyncOperation::AsyncOperation()
```

AST · строки 104–110

```
108 Записывает в callback_ значение base::BindOnce(&AsyncOperation::OnResult, weak_factory_.GetWeakPtr())
```

<a id="sym-2001641"></a>

## base::win::AsyncOperation::AsyncOperation

Source/ThirdParty/WebRTC/5414/Include/base/win/async_operation.h, строка 112 · prototype

```
base::win::AsyncOperation::AsyncOperation(const AsyncOperation &)
```

Явное объявление · строки 112–112

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2001642"></a>

## base::win::AsyncOperation::operator =

Source/ThirdParty/WebRTC/5414/Include/base/win/async_operation.h, строка 113 · prototype

```
AsyncOperation & base::win::AsyncOperation::operator =(const AsyncOperation &)
```

Явное объявление · строки 113–113

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2001643"></a>

## base::win::AsyncOperation::~AsyncOperation

Source/ThirdParty/WebRTC/5414/Include/base/win/async_operation.h, строка 115 · function

```
base::win::AsyncOperation::~AsyncOperation()
```

Передаёт управление DCHECK_CALLED_ON_VALID_THREAD с аргументами thread_checker_. Сам вызов записан как отдельная инструкция.

AST · строки 115–115

```
115 Вызывает DCHECK_CALLED_ON_VALID_THREAD(thread_checker_)
```

<a id="sym-2001644"></a>

## base::win::AsyncOperation::put_Completed

Source/ThirdParty/WebRTC/5414/Include/base/win/async_operation.h, строка 118 · function

```
IFACEMETHODIMP base::win::AsyncOperation::put_Completed(Handler * handler)
```

AST · строки 118–122

```
119 Вызывает DCHECK_CALLED_ON_VALID_THREAD(thread_checker_)
120 Записывает в handler_ значение handler
121 Возвращает S_OK
```

<a id="sym-2001645"></a>

## base::win::AsyncOperation::get_Completed

Source/ThirdParty/WebRTC/5414/Include/base/win/async_operation.h, строка 123 · function

```
IFACEMETHODIMP base::win::AsyncOperation::get_Completed(Handler ** handler)
```

AST · строки 123–126

```
124 Вызывает DCHECK_CALLED_ON_VALID_THREAD(thread_checker_)
125 Возвращает handler_.CopyTo(handler)
```

<a id="sym-2001646"></a>

## base::win::AsyncOperation::GetResults

Source/ThirdParty/WebRTC/5414/Include/base/win/async_operation.h, строка 127 · function

```
IFACEMETHODIMP base::win::AsyncOperation::GetResults(AbiT * results)
```

AST · строки 127–130

```
128 Вызывает DCHECK_CALLED_ON_VALID_THREAD(thread_checker_)
129 Возвращает results_ ? internal::CopyTo(results_, results) : E_PENDING
```

<a id="sym-2001647"></a>

## base::win::AsyncOperation::callback

Source/ThirdParty/WebRTC/5414/Include/base/win/async_operation.h, строка 132 · function

```
ResultCallback base::win::AsyncOperation::callback()
```

AST · строки 132–136

```
133 Вызывает DCHECK_CALLED_ON_VALID_THREAD(thread_checker_)
134 Вызывает DCHECK(!callback_.is_null())
135 Возвращает std::move(callback_)
```

<a id="sym-2001648"></a>

## base::win::AsyncOperation::InvokeCompletedHandler

Source/ThirdParty/WebRTC/5414/Include/base/win/async_operation.h, строка 139 · function

```
void base::win::AsyncOperation::InvokeCompletedHandler()
```

Передаёт управление handler_->Invoke с аргументами this, ABI::Windows::Foundation::AsyncStatus::Completed. Сам вызов записан как отдельная инструкция.

AST · строки 139–141

```
140 Вызывает handler_->Invoke(this, ABI::Windows::Foundation::AsyncStatus::Completed)
```

<a id="sym-2001649"></a>

## base::win::AsyncOperation::OnResult

Source/ThirdParty/WebRTC/5414/Include/base/win/async_operation.h, строка 143 · function

```
void base::win::AsyncOperation::OnResult(StorageT result)
```

AST · строки 143–148

```
144 Вызывает DCHECK_CALLED_ON_VALID_THREAD(thread_checker_)
145 Вызывает DCHECK(!results_)
146 Записывает в results_ значение std::move(result)
147 Вызывает InvokeCompletedHandler()
```

<a id="sym-2001650"></a>

## base::win::AsyncOperation::THREAD_CHECKER

Source/ThirdParty/WebRTC/5414/Include/base/win/async_operation.h, строка 154 · prototype

```
base::win::AsyncOperation::THREAD_CHECKER(thread_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1873)

<a id="sym-2001651"></a>

## base::win::AtlThrowImpl

Source/ThirdParty/WebRTC/5414/Include/base/win/atl_throw.h, строка 30 · prototype

```
BASE_EXPORT void __stdcall base::win::AtlThrowImpl(HRESULT hr)
```

Комментарий исходника

```
Crash the process forthwith in case of ATL errors.
```

<a id="sym-2001652"></a>

## ATL::AtlThrowLastWin32

Source/ThirdParty/WebRTC/5414/Include/base/win/atl_throw.h, строка 40 · prototype

```
ATL_NOINLINE void WINAPI ATL::AtlThrowLastWin32()
```

Реализация для этой записи пока не установлена.

<a id="sym-2001653"></a>

## base::win::internal::ComInitBalancer::ComInitBalancer

Source/ThirdParty/WebRTC/5414/Include/base/win/com_init_balancer.h, строка 36 · prototype

```
base::win::internal::ComInitBalancer::ComInitBalancer(DWORD co_init)
```

Комментарий исходника

```
Constructs a COM initialize balancer. |co_init| defines the apartment's
concurrency model used by the balancer.
```

<a id="sym-2001654"></a>

## base::win::internal::ComInitBalancer::ComInitBalancer

Source/ThirdParty/WebRTC/5414/Include/base/win/com_init_balancer.h, строка 38 · prototype

```
base::win::internal::ComInitBalancer::ComInitBalancer(const ComInitBalancer &)
```

Явное объявление · строки 38–38

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2001655"></a>

## base::win::internal::ComInitBalancer::operator =

Source/ThirdParty/WebRTC/5414/Include/base/win/com_init_balancer.h, строка 39 · prototype

```
ComInitBalancer & base::win::internal::ComInitBalancer::operator =(const ComInitBalancer &)
```

Явное объявление · строки 39–39

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2001656"></a>

## base::win::internal::ComInitBalancer::Disable

Source/ThirdParty/WebRTC/5414/Include/base/win/com_init_balancer.h, строка 45 · prototype

```
void base::win::internal::ComInitBalancer::Disable()
```

Комментарий исходника

```
Disables balancer by revoking the registered spy and consequently
unblocking attempts to uninitialize the COM library.
```

<a id="sym-2001657"></a>

## base::win::internal::ComInitBalancer::GetReferenceCountForTesting

Source/ThirdParty/WebRTC/5414/Include/base/win/com_init_balancer.h, строка 47 · prototype

```
DWORD base::win::internal::ComInitBalancer::GetReferenceCountForTesting() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001658"></a>

## base::win::internal::ComInitBalancer::PreInitialize

Source/ThirdParty/WebRTC/5414/Include/base/win/com_init_balancer.h, строка 51 · prototype

```
IFACEMETHODIMP base::win::internal::ComInitBalancer::PreInitialize(DWORD apartment_type,DWORD reference_count)
```

Комментарий исходника

```
IInitializeSpy:
```

<a id="sym-2001659"></a>

## base::win::internal::ComInitBalancer::PostInitialize

Source/ThirdParty/WebRTC/5414/Include/base/win/com_init_balancer.h, строка 53 · prototype

```
IFACEMETHODIMP base::win::internal::ComInitBalancer::PostInitialize(HRESULT result,DWORD apartment_type,DWORD new_reference_count)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001660"></a>

## base::win::internal::ComInitBalancer::PreUninitialize

Source/ThirdParty/WebRTC/5414/Include/base/win/com_init_balancer.h, строка 56 · prototype

```
IFACEMETHODIMP base::win::internal::ComInitBalancer::PreUninitialize(DWORD reference_count)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001661"></a>

## base::win::internal::ComInitBalancer::PostUninitialize

Source/ThirdParty/WebRTC/5414/Include/base/win/com_init_balancer.h, строка 57 · prototype

```
IFACEMETHODIMP base::win::internal::ComInitBalancer::PostUninitialize(DWORD new_reference_count)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001662"></a>

## base::win::internal::ComInitBalancer::THREAD_CHECKER

Source/ThirdParty/WebRTC/5414/Include/base/win/com_init_balancer.h, строка 66 · prototype

```
base::win::internal::ComInitBalancer::THREAD_CHECKER(thread_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1873)

<a id="sym-2001663"></a>

## base::win::ComInitCheckHook::ComInitCheckHook

Source/ThirdParty/WebRTC/5414/Include/base/win/com_init_check_hook.h, строка 35 · prototype

```
base::win::ComInitCheckHook::ComInitCheckHook()
```

Вхождение вызова · строки 35–35

```
35 В теле другой функции вызывается ComInitCheckHook(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2001664"></a>

## base::win::ComInitCheckHook::ComInitCheckHook

Source/ThirdParty/WebRTC/5414/Include/base/win/com_init_check_hook.h, строка 37 · prototype

```
base::win::ComInitCheckHook::ComInitCheckHook(const ComInitCheckHook &)
```

Явное объявление · строки 37–37

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2001665"></a>

## base::win::ComInitCheckHook::operator =

Source/ThirdParty/WebRTC/5414/Include/base/win/com_init_check_hook.h, строка 38 · prototype

```
ComInitCheckHook & base::win::ComInitCheckHook::operator =(const ComInitCheckHook &)
```

Явное объявление · строки 38–38

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2001666"></a>

## base::win::ComInitCheckHook::~ComInitCheckHook

Source/ThirdParty/WebRTC/5414/Include/base/win/com_init_check_hook.h, строка 40 · prototype

```
base::win::ComInitCheckHook::~ComInitCheckHook()
```

Реализация для этой записи пока не установлена.

<a id="sym-2001667"></a>

## base::win::ComInitCheckHook::DisableCOMChecksForProcess

Source/ThirdParty/WebRTC/5414/Include/base/win/com_init_check_hook.h, строка 49 · prototype

```
void base::win::ComInitCheckHook::DisableCOMChecksForProcess()
```

Реализация для этой записи пока не установлена.

<a id="sym-2001668"></a>

## base::win::GetComApartmentTypeForThread

Source/ThirdParty/WebRTC/5414/Include/base/win/com_init_util.h, строка 24 · prototype

```
BASE_EXPORT ComApartmentType base::win::GetComApartmentTypeForThread()
```

Комментарий исходника

```
Get the current apartment type.
```

<a id="sym-2001669"></a>

## base::win::AssertComInitialized

Source/ThirdParty/WebRTC/5414/Include/base/win/com_init_util.h, строка 30 · prototype

```
BASE_EXPORT void base::win::AssertComInitialized(const char * message=nullptr)
```

Комментарий исходника

```
DCHECKs if COM is not initialized on this thread as an STA or MTA.
|message| is optional and is used for the DCHECK if specified.
```

<a id="sym-2001670"></a>

## base::win::AssertComApartmentType

Source/ThirdParty/WebRTC/5414/Include/base/win/com_init_util.h, строка 34 · prototype

```
BASE_EXPORT void base::win::AssertComApartmentType(ComApartmentType apartment_type)
```

Комментарий исходника

```
DCHECKs if |apartment_type| is not the same as the current thread's apartment
type.
```

<a id="sym-2001671"></a>

## base::win::AssertComInitialized

Source/ThirdParty/WebRTC/5414/Include/base/win/com_init_util.h, строка 37 · function

```
void base::win::AssertComInitialized()
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-2001672"></a>

## base::win::AssertComApartmentType

Source/ThirdParty/WebRTC/5414/Include/base/win/com_init_util.h, строка 38 · function

```
void base::win::AssertComApartmentType(ComApartmentType apartment_type)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-2001673"></a>

## base::win::ResolveCoreWinRTDelayload

Source/ThirdParty/WebRTC/5414/Include/base/win/core_winrt_util.h, строка 23 · prototype

```
BASE_EXPORT bool base::win::ResolveCoreWinRTDelayload()
```

Реализация для этой записи пока не установлена.

<a id="sym-2001674"></a>

## base::win::RoGetActivationFactory

Source/ThirdParty/WebRTC/5414/Include/base/win/core_winrt_util.h, строка 28 · prototype

```
BASE_EXPORT HRESULT base::win::RoGetActivationFactory(HSTRING class_id,const IID & iid,void ** out_factory)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 42](symbols-2002.md#sym-2001676)

<a id="sym-2001675"></a>

## base::win::RoActivateInstance

Source/ThirdParty/WebRTC/5414/Include/base/win/core_winrt_util.h, строка 32 · prototype

```
BASE_EXPORT HRESULT base::win::RoActivateInstance(HSTRING class_id,IInspectable ** instance)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001676"></a>

## base::win::GetActivationFactory

Source/ThirdParty/WebRTC/5414/Include/base/win/core_winrt_util.h, строка 37 · function

```
HRESULT base::win::GetActivationFactory(InterfaceType ** factory)
```

AST · строки 37–44

```
38 Объявляет — ScopedHString class_id_hstring = ScopedHString::Create(runtime_class_id);
39 Если (!class_id_hstring.is_valid())
40   Возвращает E_FAIL
42 Возвращает base::win::RoGetActivationFactory(class_id_hstring.get(), IID_PPV_ARGS(factory))
```

<a id="sym-2001677"></a>

## base::win::IsDarkModeAvailable

Source/ThirdParty/WebRTC/5414/Include/base/win/dark_mode_support.h, строка 14 · prototype

```
BASE_EXPORT bool base::win::IsDarkModeAvailable()
```

Комментарий исходника

```
Returns true if this version of Windows supports dark mode.
```

<a id="sym-2001678"></a>

## base::win::AllowDarkModeForApp

Source/ThirdParty/WebRTC/5414/Include/base/win/dark_mode_support.h, строка 17 · prototype

```
BASE_EXPORT void base::win::AllowDarkModeForApp(bool allow)
```

Комментарий исходника

```
Sets whether the process can support Windows dark mode.
```

<a id="sym-2001679"></a>

## base::win::AllowDarkModeForWindow

Source/ThirdParty/WebRTC/5414/Include/base/win/dark_mode_support.h, строка 20 · prototype

```
BASE_EXPORT bool base::win::AllowDarkModeForWindow(HWND hwnd,bool allow)
```

Комментарий исходника

```
Sets whether the given HWND can support Windows dark mode.
```

<a id="sym-2001680"></a>

## base::win::CanLaunchDefaultAppsSettingsModernDialog

Source/ThirdParty/WebRTC/5414/Include/base/win/default_apps_util.h, строка 15 · prototype

```
BASE_EXPORT bool base::win::CanLaunchDefaultAppsSettingsModernDialog()
```

Комментарий исходника

```
Returns true if the OS has a default apps settings dialog. This method
returns false on Win7.
```

<a id="sym-2001681"></a>

## base::win::LaunchDefaultAppsSettingsModernDialog

Source/ThirdParty/WebRTC/5414/Include/base/win/default_apps_util.h, строка 21 · prototype

```
BASE_EXPORT bool base::win::LaunchDefaultAppsSettingsModernDialog(base::WStringPiece protocol)
```

Комментарий исходника

```
Launches the Windows 'settings' modern app with the 'default apps' view
focused. If `protocol` is not empty, it also highlights the `protocol` in
the dialog. Returns true if the default apps dialog was successfully opened,
and the `protocol`, if not empty, was highlighted.
```

<a id="sym-2001682"></a>

## base::win::test::DispatchStub::DispatchStub

Source/ThirdParty/WebRTC/5414/Include/base/win/dispatch_stub.h, строка 21 · prototype

```
base::win::test::DispatchStub::DispatchStub()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2001683"></a>

## base::win::test::DispatchStub::DispatchStub

Source/ThirdParty/WebRTC/5414/Include/base/win/dispatch_stub.h, строка 22 · prototype

```
base::win::test::DispatchStub::DispatchStub(const DispatchStub &)
```

Явное объявление · строки 22–22

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2001684"></a>

## base::win::test::DispatchStub::operator =

Source/ThirdParty/WebRTC/5414/Include/base/win/dispatch_stub.h, строка 23 · prototype

```
DispatchStub & base::win::test::DispatchStub::operator =(const DispatchStub &)
```

Явное объявление · строки 23–23

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2001685"></a>

## base::win::test::DispatchStub::GetTypeInfoCount

Source/ThirdParty/WebRTC/5414/Include/base/win/dispatch_stub.h, строка 26 · prototype

```
IFACEMETHODIMP base::win::test::DispatchStub::GetTypeInfoCount(UINT *)
```

Комментарий исходника

```
IDispatch:
```

<a id="sym-2001686"></a>

## base::win::test::DispatchStub::GetTypeInfo

Source/ThirdParty/WebRTC/5414/Include/base/win/dispatch_stub.h, строка 27 · prototype

```
IFACEMETHODIMP base::win::test::DispatchStub::GetTypeInfo(UINT,LCID,ITypeInfo **)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001687"></a>

## base::win::test::DispatchStub::GetIDsOfNames

Source/ThirdParty/WebRTC/5414/Include/base/win/dispatch_stub.h, строка 28 · prototype

```
IFACEMETHODIMP base::win::test::DispatchStub::GetIDsOfNames(REFIID,LPOLESTR *,UINT,LCID,DISPID *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001688"></a>

## base::win::test::DispatchStub::Invoke

Source/ThirdParty/WebRTC/5414/Include/base/win/dispatch_stub.h, строка 29 · prototype

```
IFACEMETHODIMP base::win::test::DispatchStub::Invoke(DISPID,REFIID,LCID,WORD,DISPPARAMS *,VARIANT *,EXCEPINFO *,UINT *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001689"></a>

## base::win::i18n::LanguageSelector::LanguageSelector

Source/ThirdParty/WebRTC/5414/Include/base/win/embedded_i18n/language_selector.h, строка 38 · prototype

```
base::win::i18n::LanguageSelector::LanguageSelector(WStringPiece preferred_language,span<const LangToOffset> languages_to_offset)
```

Комментарий исходника

```
Constructor to be used for users of this class that will provide the actual
language offsets that will be used.
|preferred_language| is an optional language used to as higher priority
language when determining the matched language. This languages will
take precedence over the system defined languages.
|languages_to_offset_begin| and |languages_to_offset_end| point to a sorted
array of language identifiers (and their offsets) for which translations
are available.
```

<a id="sym-2001690"></a>

## base::win::i18n::LanguageSelector::LanguageSelector

Source/ThirdParty/WebRTC/5414/Include/base/win/embedded_i18n/language_selector.h, строка 47 · prototype

```
base::win::i18n::LanguageSelector::LanguageSelector(const std::vector<std::wstring> & candidates,span<const LangToOffset> languages_to_offset)
```

Комментарий исходника

```
Constructor for testing purposes.
|candidates| is a list of all candidate languages that can be used to
determine which language to use.
|languages_to_offset_begin| and |languages_to_offset_end| point to a sorted
array of language identifiers (and their offsets) for which translations
are available.
```

<a id="sym-2001691"></a>

## base::win::i18n::LanguageSelector::LanguageSelector

Source/ThirdParty/WebRTC/5414/Include/base/win/embedded_i18n/language_selector.h, строка 50 · prototype

```
base::win::i18n::LanguageSelector::LanguageSelector(const LanguageSelector &)
```

Явное объявление · строки 50–50

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2001692"></a>

## base::win::i18n::LanguageSelector::operator =

Source/ThirdParty/WebRTC/5414/Include/base/win/embedded_i18n/language_selector.h, строка 51 · prototype

```
LanguageSelector & base::win::i18n::LanguageSelector::operator =(const LanguageSelector &)
```

Явное объявление · строки 51–51

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2001693"></a>

## base::win::i18n::LanguageSelector::~LanguageSelector

Source/ThirdParty/WebRTC/5414/Include/base/win/embedded_i18n/language_selector.h, строка 53 · prototype

```
base::win::i18n::LanguageSelector::~LanguageSelector()
```

Реализация для этой записи пока не установлена.

<a id="sym-2001694"></a>

## base::win::i18n::LanguageSelector::offset

Source/ThirdParty/WebRTC/5414/Include/base/win/embedded_i18n/language_selector.h, строка 56 · function

```
size_t base::win::i18n::LanguageSelector::offset() const
```

AST · строки 56–56

```
56 Возвращает selected_offset_
```

<a id="sym-2001695"></a>

## base::win::i18n::LanguageSelector::matched_candidate

Source/ThirdParty/WebRTC/5414/Include/base/win/embedded_i18n/language_selector.h, строка 59 · function

```
const std::wstring & base::win::i18n::LanguageSelector::matched_candidate() const
```

Границы Ctags · строки 59–59

```
59 Возвращает matched_candidate_
```

<a id="sym-2001696"></a>

## base::win::i18n::LanguageSelector::selected_translation

Source/ThirdParty/WebRTC/5414/Include/base/win/embedded_i18n/language_selector.h, строка 62 · function

```
const std::wstring & base::win::i18n::LanguageSelector::selected_translation() const
```

Границы Ctags · строки 62–64

```
63 Возвращает selected_language_
```

<a id="sym-2001697"></a>

## base::win::EnumVariant::EnumVariant

Source/ThirdParty/WebRTC/5414/Include/base/win/enum_variant.h, строка 26 · prototype

```
base::win::EnumVariant::EnumVariant(ULONG count)
```

Комментарий исходника

```
The constructor allocates a vector of empty ScopedVariants of size |count|.
Use ItemAt to set the value of each item in the array.
```

<a id="sym-2001698"></a>

## base::win::EnumVariant::Next

Source/ThirdParty/WebRTC/5414/Include/base/win/enum_variant.h, строка 29 · prototype

```
IFACEMETHODIMP base::win::EnumVariant::Next(ULONG requested_count,VARIANT * out_elements,ULONG * out_elements_received)
```

Комментарий исходника

```
IEnumVARIANT:
```

<a id="sym-2001699"></a>

## base::win::EnumVariant::Skip

Source/ThirdParty/WebRTC/5414/Include/base/win/enum_variant.h, строка 32 · prototype

```
IFACEMETHODIMP base::win::EnumVariant::Skip(ULONG skip_count)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001700"></a>

## base::win::EnumVariant::Reset

Source/ThirdParty/WebRTC/5414/Include/base/win/enum_variant.h, строка 33 · prototype

```
IFACEMETHODIMP base::win::EnumVariant::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-2001701"></a>

## base::win::EnumVariant::Clone

Source/ThirdParty/WebRTC/5414/Include/base/win/enum_variant.h, строка 34 · prototype

```
IFACEMETHODIMP base::win::EnumVariant::Clone(IEnumVARIANT ** out_cloned_object)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001702"></a>

## base::win::EnumVariant::ItemAt

Source/ThirdParty/WebRTC/5414/Include/base/win/enum_variant.h, строка 37 · prototype

```
VARIANT * base::win::EnumVariant::ItemAt(ULONG index)
```

Комментарий исходника

```
Returns a mutable pointer to the item at position |index|.
```

<a id="sym-2001703"></a>

## base::win::EtwTraceConsumerBase::EtwTraceConsumerBase

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_consumer.h, строка 39 · prototype

```
base::win::EtwTraceConsumerBase::EtwTraceConsumerBase()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2001704"></a>

## base::win::EtwTraceConsumerBase::EtwTraceConsumerBase

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_consumer.h, строка 41 · prototype

```
base::win::EtwTraceConsumerBase::EtwTraceConsumerBase(const EtwTraceConsumerBase &)
```

Явное объявление · строки 41–41

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2001705"></a>

## base::win::EtwTraceConsumerBase::operator =

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_consumer.h, строка 42 · prototype

```
EtwTraceConsumerBase & base::win::EtwTraceConsumerBase::operator =(const EtwTraceConsumerBase &)
```

Явное объявление · строки 42–42

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2001706"></a>

## base::win::EtwTraceConsumerBase::~EtwTraceConsumerBase

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_consumer.h, строка 44 · function

```
base::win::EtwTraceConsumerBase::~EtwTraceConsumerBase()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 44–44

```
44 Вызывает Close()
```

<a id="sym-2001707"></a>

## base::win::EtwTraceConsumerBase::OpenRealtimeSession

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_consumer.h, строка 51 · prototype

```
HRESULT base::win::EtwTraceConsumerBase::OpenRealtimeSession(const wchar_t * session_name)
```

[Разбор связанной реализации](symbols-2002.md#sym-2001715)

Комментарий исходника

```
Opens the named realtime session, which must be existent.
Note: You can use OpenRealtimeSession or OpenFileSession
to open as many as MAXIMUM_WAIT_OBJECTS (63) sessions at
any one time, though only one of them may be a realtime
session.
```

<a id="sym-2001708"></a>

## base::win::EtwTraceConsumerBase::OpenFileSession

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_consumer.h, строка 57 · prototype

```
HRESULT base::win::EtwTraceConsumerBase::OpenFileSession(const wchar_t * file_name)
```

[Разбор связанной реализации](symbols-2002.md#sym-2001716)

Комментарий исходника

```
Opens the event trace log in "file_name", which must be a full or
relative path to an existing event trace log file.
Note: You can use OpenRealtimeSession or OpenFileSession
to open as many as kNumSessions at any one time.
```

<a id="sym-2001709"></a>

## base::win::EtwTraceConsumerBase::Consume

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_consumer.h, строка 60 · prototype

```
HRESULT base::win::EtwTraceConsumerBase::Consume()
```

[Разбор связанной реализации](symbols-2002.md#sym-2001717)

Комментарий исходника

```
Consume all open sessions from beginning to end.
```

<a id="sym-2001710"></a>

## base::win::EtwTraceConsumerBase::Close

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_consumer.h, строка 63 · prototype

```
HRESULT base::win::EtwTraceConsumerBase::Close()
```

[Разбор связанной реализации](symbols-2002.md#sym-2001718)

Комментарий исходника

```
Close all open sessions.
```

<a id="sym-2001711"></a>

## base::win::EtwTraceConsumerBase::ProcessEvent

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_consumer.h, строка 67 · function

```
void base::win::EtwTraceConsumerBase::ProcessEvent(EVENT_TRACE * event)
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-2001712"></a>

## base::win::EtwTraceConsumerBase::ProcessBuffer

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_consumer.h, строка 69 · function

```
bool base::win::EtwTraceConsumerBase::ProcessBuffer(EVENT_TRACE_LOGFILE * buffer)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 69–71

```
70 Возвращает true
```

<a id="sym-2001713"></a>

## base::win::EtwTraceConsumerBase::ProcessEventCallback

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_consumer.h, строка 79 · function

```
void WINAPI base::win::EtwTraceConsumerBase::ProcessEventCallback(EVENT_TRACE * event)
```

Передаёт управление ImplClass::ProcessEvent с аргументами event. Сам вызов записан как отдельная инструкция.

AST · строки 79–81

```
80 Вызывает ImplClass::ProcessEvent(event)
```

<a id="sym-2001714"></a>

## base::win::EtwTraceConsumerBase::ProcessBufferCallback

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_consumer.h, строка 82 · function

```
ULONG WINAPI base::win::EtwTraceConsumerBase::ProcessBufferCallback(PEVENT_TRACE_LOGFILE buffer)
```

Возвращает результат ImplClass::ProcessBuffer с аргументами buffer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–84

```
83 Возвращает ImplClass::ProcessBuffer(buffer)
```

<a id="sym-2001715"></a>

## base::win::EtwTraceConsumerBase::OpenRealtimeSession

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_consumer.h, строка 88 · function

```
HRESULT base::win::EtwTraceConsumerBase::OpenRealtimeSession(const wchar_t * session_name)
```

AST · строки 88–102

```
90 Объявляет — EVENT_TRACE_LOGFILE logfile = {};
91 Записывает в logfile.LoggerName значение const_cast<wchar_t*>(session_name)
92 Записывает в logfile.LogFileMode значение EVENT_TRACE_REAL_TIME_MODE
93 Записывает в logfile.BufferCallback значение &ProcessBufferCallback
94 Записывает в logfile.EventCallback значение &ProcessEventCallback
95 Записывает в logfile.Context значение this
96 Объявляет — TRACEHANDLE trace_handle = ::OpenTrace(&logfile);
97 Если (reinterpret_cast<TRACEHANDLE>(INVALID_HANDLE_VALUE) == trace_handle)
98   Возвращает HRESULT_FROM_WIN32(::GetLastError())
100 Вызывает trace_handles_.push_back(trace_handle)
101 Возвращает S_OK
```

<a id="sym-2001716"></a>

## base::win::EtwTraceConsumerBase::OpenFileSession

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_consumer.h, строка 105 · function

```
HRESULT base::win::EtwTraceConsumerBase::OpenFileSession(const wchar_t * file_name)
```

AST · строки 105–118

```
107 Объявляет — EVENT_TRACE_LOGFILE logfile = {};
108 Записывает в logfile.LogFileName значение const_cast<wchar_t*>(file_name)
109 Записывает в logfile.BufferCallback значение &ProcessBufferCallback
110 Записывает в logfile.EventCallback значение &ProcessEventCallback
111 Записывает в logfile.Context значение this
112 Объявляет — TRACEHANDLE trace_handle = ::OpenTrace(&logfile);
113 Если (reinterpret_cast<TRACEHANDLE>(INVALID_HANDLE_VALUE) == trace_handle)
114   Возвращает HRESULT_FROM_WIN32(::GetLastError())
116 Вызывает trace_handles_.push_back(trace_handle)
117 Возвращает S_OK
```

<a id="sym-2001717"></a>

## base::win::EtwTraceConsumerBase::Consume

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_consumer.h, строка 121 · function

```
HRESULT base::win::EtwTraceConsumerBase::Consume()
```

AST · строки 121–128

```
122 Объявляет — base::ScopedBlockingCall scoped_blocking_call(FROM_HERE, base::BlockingType::MAY_BLOCK);
124 Объявляет — ULONG err = ::ProcessTrace(&trace_handles_[0], static_cast<ULONG>(trace_handles_.size()), nullptr, nullptr);
127 Возвращает HRESULT_FROM_WIN32(err)
```

<a id="sym-2001718"></a>

## base::win::EtwTraceConsumerBase::Close

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_consumer.h, строка 131 · function

```
HRESULT base::win::EtwTraceConsumerBase::Close()
```

AST · строки 131–145

```
132 Объявляет — HRESULT hr = S_OK;
133 Цикл — for (size_t i = 0; i < trace_handles_.size(); ++i)
134   Если (NULL != trace_handles_[i])
135     Объявляет — ULONG ret = ::CloseTrace(trace_handles_[i]);
136     Записывает в trace_handles_[i] значение NULL
138     Если (FAILED(HRESULT_FROM_WIN32(ret)))
139       Записывает в hr значение HRESULT_FROM_WIN32(ret)
142 Вызывает trace_handles_.clear()
144 Возвращает hr
```

<a id="sym-2001719"></a>

## base::win::EtwTraceProperties::EtwTraceProperties

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_controller.h, строка 41 · prototype

```
base::win::EtwTraceProperties::EtwTraceProperties()
```

Вхождение вызова · строки 41–41

```
41 В теле другой функции вызывается EtwTraceProperties(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2001720"></a>

## base::win::EtwTraceProperties::EtwTraceProperties

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_controller.h, строка 43 · prototype

```
base::win::EtwTraceProperties::EtwTraceProperties(const EtwTraceProperties &)
```

Явное объявление · строки 43–43

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2001721"></a>

## base::win::EtwTraceProperties::operator =

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_controller.h, строка 44 · prototype

```
EtwTraceProperties & base::win::EtwTraceProperties::operator =(const EtwTraceProperties &)
```

Явное объявление · строки 44–44

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2001722"></a>

## base::win::EtwTraceProperties::get

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_controller.h, строка 46 · function

```
EVENT_TRACE_PROPERTIES * base::win::EtwTraceProperties::get()
```

Применяет унарный оператор & к properties_ и возвращает результат.

AST · строки 46–46

```
46 Возвращает &properties_
```

<a id="sym-2001723"></a>

## base::win::EtwTraceProperties::get

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_controller.h, строка 48 · function

```
const EVENT_TRACE_PROPERTIES * base::win::EtwTraceProperties::get() const
```

AST · строки 48–50

```
49 Возвращает reinterpret_cast<const EVENT_TRACE_PROPERTIES*>(&properties_)
```

<a id="sym-2001724"></a>

## base::win::EtwTraceProperties::GetLoggerName

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_controller.h, строка 52 · function

```
const wchar_t * base::win::EtwTraceProperties::GetLoggerName() const
```

AST · строки 52–54

```
53 Возвращает reinterpret_cast<const wchar_t*>(buffer_ + get()->LoggerNameOffset)
```

<a id="sym-2001725"></a>

## base::win::EtwTraceProperties::SetLoggerName

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_controller.h, строка 57 · prototype

```
HRESULT base::win::EtwTraceProperties::SetLoggerName(const wchar_t * logger_name)
```

Комментарий исходника

```
Copies logger_name to the properties structure.
```

<a id="sym-2001726"></a>

## base::win::EtwTraceProperties::GetLoggerFileName

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_controller.h, строка 58 · function

```
const wchar_t * base::win::EtwTraceProperties::GetLoggerFileName() const
```

AST · строки 58–60

```
59 Возвращает reinterpret_cast<const wchar_t*>(buffer_ + get()->LogFileNameOffset)
```

<a id="sym-2001727"></a>

## base::win::EtwTraceProperties::SetLoggerFileName

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_controller.h, строка 63 · prototype

```
HRESULT base::win::EtwTraceProperties::SetLoggerFileName(const wchar_t * logger_file_name)
```

Комментарий исходника

```
Copies logger_file_name to the properties structure.
```

<a id="sym-2001728"></a>

## base::win::EtwTraceController::EtwTraceController

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_controller.h, строка 89 · prototype

```
base::win::EtwTraceController::EtwTraceController()
```

Вхождение вызова · строки 89–89

```
89 В теле другой функции вызывается EtwTraceController(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2001729"></a>

## base::win::EtwTraceController::EtwTraceController

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_controller.h, строка 91 · prototype

```
base::win::EtwTraceController::EtwTraceController(const EtwTraceController &)
```

Явное объявление · строки 91–91

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2001730"></a>

## base::win::EtwTraceController::operator =

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_controller.h, строка 92 · prototype

```
EtwTraceController & base::win::EtwTraceController::operator =(const EtwTraceController &)
```

Явное объявление · строки 92–92

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2001731"></a>

## base::win::EtwTraceController::~EtwTraceController

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_controller.h, строка 94 · prototype

```
base::win::EtwTraceController::~EtwTraceController()
```

Реализация для этой записи пока не установлена.

<a id="sym-2001732"></a>

## base::win::EtwTraceController::Start

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_controller.h, строка 97 · prototype

```
HRESULT base::win::EtwTraceController::Start(const wchar_t * session_name,EtwTraceProperties * prop)
```

Комментарий исходника

```
Start a session with given name and properties.
```

<a id="sym-2001733"></a>

## base::win::EtwTraceController::StartFileSession

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_controller.h, строка 100 · prototype

```
HRESULT base::win::EtwTraceController::StartFileSession(const wchar_t * session_name,const wchar_t * logfile_path,bool realtime=false)
```

Комментарий исходника

```
Starts a session tracing to a file with some default properties.
```

<a id="sym-2001734"></a>

## base::win::EtwTraceController::StartRealtimeSession

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_controller.h, строка 106 · prototype

```
HRESULT base::win::EtwTraceController::StartRealtimeSession(const wchar_t * session_name,size_t buffer_size)
```

Комментарий исходника

```
Starts a realtime session with some default properties.  |buffer_size| is
in KB.  A default value for |buffer_size| is used if 0 is passed in.
```

<a id="sym-2001735"></a>

## base::win::EtwTraceController::EnableProvider

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_controller.h, строка 111 · prototype

```
HRESULT base::win::EtwTraceController::EnableProvider(const GUID & provider,UCHAR level,ULONG flags=0xFFFFFFFF)
```

Комментарий исходника

```
Enables "provider" at "level" for this session.
This will cause all providers registered with the GUID
"provider" to start tracing at the new level, systemwide.
```

<a id="sym-2001736"></a>

## base::win::EtwTraceController::DisableProvider

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_controller.h, строка 115 · prototype

```
HRESULT base::win::EtwTraceController::DisableProvider(const GUID & provider)
```

Комментарий исходника

```
Disables "provider".
```

<a id="sym-2001737"></a>

## base::win::EtwTraceController::Stop

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_controller.h, строка 119 · prototype

```
HRESULT base::win::EtwTraceController::Stop(EtwTraceProperties * properties)
```

Комментарий исходника

```
Stops our session and retrieve the new properties of the session,
properties may be NULL.
```

<a id="sym-2001738"></a>

## base::win::EtwTraceController::Flush

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_controller.h, строка 123 · prototype

```
HRESULT base::win::EtwTraceController::Flush(EtwTraceProperties * properties)
```

Комментарий исходника

```
Flushes our session and retrieve the current properties,
properties may be NULL.
```

<a id="sym-2001739"></a>

## base::win::EtwTraceController::Start

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_controller.h, строка 127 · prototype

```
HRESULT base::win::EtwTraceController::Start(const wchar_t * session_name,EtwTraceProperties * properties,TRACEHANDLE * session_handle)
```

Комментарий исходника

```
Static utility functions for controlling
sessions we don't necessarily own.
```

<a id="sym-2001740"></a>

## base::win::EtwTraceController::Query

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_controller.h, строка 131 · prototype

```
HRESULT base::win::EtwTraceController::Query(const wchar_t * session_name,EtwTraceProperties * properties)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001741"></a>

## base::win::EtwTraceController::Update

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_controller.h, строка 134 · prototype

```
HRESULT base::win::EtwTraceController::Update(const wchar_t * session_name,EtwTraceProperties * properties)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001742"></a>

## base::win::EtwTraceController::Stop

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_controller.h, строка 137 · prototype

```
HRESULT base::win::EtwTraceController::Stop(const wchar_t * session_name,EtwTraceProperties * properties)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001743"></a>

## base::win::EtwTraceController::Flush

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_controller.h, строка 139 · prototype

```
HRESULT base::win::EtwTraceController::Flush(const wchar_t * session_name,EtwTraceProperties * properties)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001744"></a>

## base::win::EtwTraceController::session

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_controller.h, строка 143 · function

```
TRACEHANDLE base::win::EtwTraceController::session() const
```

AST · строки 143–143

```
143 Возвращает session_
```

<a id="sym-2001745"></a>

## base::win::EtwTraceController::session_name

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_controller.h, строка 144 · function

```
const wchar_t * base::win::EtwTraceController::session_name() const
```

Возвращает результат session_name_.c_str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–144

```
144 Возвращает session_name_.c_str()
```

<a id="sym-2001746"></a>

## base::win::EtwMofEvent::EtwMofEvent

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_provider.h, строка 49 · function

```
base::win::EtwMofEvent::EtwMofEvent()
```

AST · строки 49–49

```
49 Вызывает memset(static_cast<Super*>(this), 0, sizeof(Super))
```

<a id="sym-2001747"></a>

## base::win::EtwMofEvent::EtwMofEvent

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_provider.h, строка 51 · function

```
base::win::EtwMofEvent::EtwMofEvent(const EtwEventClass & event_class,EtwEventType type,EtwEventLevel level)
```

AST · строки 51–60

```
54 Вызывает memset(static_cast<Super*>(this), 0, sizeof(Super))
55 Записывает в header.Size значение sizeof(Super)
56 Записывает в header.Guid значение event_class
57 Записывает в header.Class.Type значение type
58 Записывает в header.Class.Level значение level
59 Записывает в header.Flags значение WNODE_FLAG_TRACED_GUID | WNODE_FLAG_USE_MOF_PTR
```

<a id="sym-2001748"></a>

## base::win::EtwMofEvent::EtwMofEvent

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_provider.h, строка 62 · function

```
base::win::EtwMofEvent::EtwMofEvent(const EtwEventClass & event_class,EtwEventType type,EtwEventVersion version,EtwEventLevel level)
```

AST · строки 62–73

```
66 Вызывает memset(static_cast<Super*>(this), 0, sizeof(Super))
67 Записывает в header.Size значение sizeof(Super)
68 Записывает в header.Guid значение event_class
69 Записывает в header.Class.Type значение type
70 Записывает в header.Class.Version значение version
71 Записывает в header.Class.Level значение level
72 Записывает в header.Flags значение WNODE_FLAG_TRACED_GUID | WNODE_FLAG_USE_MOF_PTR
```

<a id="sym-2001749"></a>

## base::win::EtwMofEvent::EtwMofEvent

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_provider.h, строка 75 · prototype

```
base::win::EtwMofEvent::EtwMofEvent(const EtwMofEvent &)
```

Явное объявление · строки 75–75

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2001750"></a>

## base::win::EtwMofEvent::operator =

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_provider.h, строка 76 · prototype

```
EtwMofEvent & base::win::EtwMofEvent::operator =(const EtwMofEvent &)
```

Явное объявление · строки 76–76

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2001751"></a>

## base::win::EtwMofEvent::SetField

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_provider.h, строка 78 · function

```
void base::win::EtwMofEvent::SetField(size_t field,size_t size,const void * data)
```

AST · строки 78–84

```
80 Если ((field < N) && (size <= std::numeric_limits<uint32_t>::max()))
81   Записывает в fields[field].DataPtr значение reinterpret_cast<ULONG64>(data)
82   Записывает в fields[field].Length значение static_cast<ULONG>(size)
```

<a id="sym-2001752"></a>

## base::win::EtwMofEvent::get

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_provider.h, строка 86 · function

```
EVENT_TRACE_HEADER * base::win::EtwMofEvent::get()
```

Применяет унарный оператор & к header и возвращает результат.

AST · строки 86–86

```
86 Возвращает &header
```

<a id="sym-2001753"></a>

## base::win::EtwTraceProvider::EtwTraceProvider

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_provider.h, строка 101 · prototype

```
base::win::EtwTraceProvider::EtwTraceProvider(const GUID & provider_name)
```

Комментарий исходника

```
Creates an event trace provider identified by provider_name, which
will be the name registered with Event Tracing for Windows (ETW).
```

<a id="sym-2001754"></a>

## base::win::EtwTraceProvider::EtwTraceProvider

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_provider.h, строка 105 · prototype

```
base::win::EtwTraceProvider::EtwTraceProvider()
```

Комментарий исходника

```
Creates an unnamed event trace provider, the provider must be given
a name before registration.
```

<a id="sym-2001755"></a>

## base::win::EtwTraceProvider::EtwTraceProvider

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_provider.h, строка 107 · prototype

```
base::win::EtwTraceProvider::EtwTraceProvider(const EtwTraceProvider &)
```

Явное объявление · строки 107–107

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2001756"></a>

## base::win::EtwTraceProvider::operator =

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_provider.h, строка 108 · prototype

```
EtwTraceProvider & base::win::EtwTraceProvider::operator =(const EtwTraceProvider &)
```

Явное объявление · строки 108–108

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2001757"></a>

## base::win::EtwTraceProvider::~EtwTraceProvider

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_provider.h, строка 110 · prototype

```
base::win::EtwTraceProvider::~EtwTraceProvider()
```

Реализация для этой записи пока не установлена.

<a id="sym-2001758"></a>

## base::win::EtwTraceProvider::Register

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_provider.h, строка 117 · prototype

```
ULONG base::win::EtwTraceProvider::Register()
```

Комментарий исходника

```
Registers the trace provider with Event Tracing for Windows.
Note: from this point forward ETW may call the provider's control
callback. If the provider's name is enabled in some trace session
already, the callback may occur recursively from this call, so
call this only when you're ready to handle callbacks.
```

<a id="sym-2001759"></a>

## base::win::EtwTraceProvider::Unregister

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_provider.h, строка 119 · prototype

```
ULONG base::win::EtwTraceProvider::Unregister()
```

Комментарий исходника

```
Unregisters the trace provider with ETW.
```

<a id="sym-2001760"></a>

## base::win::EtwTraceProvider::set_provider_name

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_provider.h, строка 122 · function

```
void base::win::EtwTraceProvider::set_provider_name(const GUID & provider_name)
```

Выполняет присваивание provider_name_ из provider_name. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 122–124

```
123 Записывает в provider_name_ значение provider_name
```

<a id="sym-2001761"></a>

## base::win::EtwTraceProvider::provider_name

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_provider.h, строка 125 · function

```
const GUID & base::win::EtwTraceProvider::provider_name() const
```

Границы Ctags · строки 125–125

```
125 Возвращает provider_name_
```

<a id="sym-2001762"></a>

## base::win::EtwTraceProvider::registration_handle

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_provider.h, строка 126 · function

```
TRACEHANDLE base::win::EtwTraceProvider::registration_handle() const
```

AST · строки 126–126

```
126 Возвращает registration_handle_
```

<a id="sym-2001763"></a>

## base::win::EtwTraceProvider::session_handle

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_provider.h, строка 127 · function

```
TRACEHANDLE base::win::EtwTraceProvider::session_handle() const
```

AST · строки 127–127

```
127 Возвращает session_handle_
```

<a id="sym-2001764"></a>

## base::win::EtwTraceProvider::enable_flags

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_provider.h, строка 128 · function

```
EtwEventFlags base::win::EtwTraceProvider::enable_flags() const
```

AST · строки 128–128

```
128 Возвращает enable_flags_
```

<a id="sym-2001765"></a>

## base::win::EtwTraceProvider::enable_level

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_provider.h, строка 129 · function

```
EtwEventLevel base::win::EtwTraceProvider::enable_level() const
```

AST · строки 129–129

```
129 Возвращает enable_level_
```

<a id="sym-2001766"></a>

## base::win::EtwTraceProvider::ShouldLog

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_provider.h, строка 134 · function

```
bool base::win::EtwTraceProvider::ShouldLog(EtwEventLevel level,EtwEventFlags flags)
```

AST · строки 134–137

```
135 Возвращает NULL != session_handle_ && level >= enable_level_ && (0 != (flags & enable_flags_))
```

<a id="sym-2001767"></a>

## base::win::EtwTraceProvider::Log

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_provider.h, строка 141 · prototype

```
ULONG base::win::EtwTraceProvider::Log(const EtwEventClass & event_class,EtwEventType type,EtwEventLevel level,const char * message)
```

Комментарий исходника

```
Simple wrappers to log Unicode and ANSI strings.
Do nothing if !ShouldLog(level, 0xFFFFFFFF).
```

<a id="sym-2001768"></a>

## base::win::EtwTraceProvider::Log

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_provider.h, строка 145 · prototype

```
ULONG base::win::EtwTraceProvider::Log(const EtwEventClass & event_class,EtwEventType type,EtwEventLevel level,const wchar_t * message)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001769"></a>

## base::win::EtwTraceProvider::Log

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_provider.h, строка 151 · prototype

```
ULONG base::win::EtwTraceProvider::Log(EVENT_TRACE_HEADER * event)
```

Комментарий исходника

```
Log the provided event.
```

<a id="sym-2001770"></a>

## base::win::EtwTraceProvider::OnEventsEnabled

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_provider.h, строка 158 · function

```
void base::win::EtwTraceProvider::OnEventsEnabled()
```

AST · строки 158–158

```
158 Пустое тело функции.
```

<a id="sym-2001771"></a>

## base::win::EtwTraceProvider::OnEventsDisabled

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_provider.h, строка 164 · function

```
void base::win::EtwTraceProvider::OnEventsDisabled()
```

AST · строки 164–164

```
164 Пустое тело функции.
```

<a id="sym-2001772"></a>

## base::win::EtwTraceProvider::PostEventsDisabled

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_provider.h, строка 171 · function

```
void base::win::EtwTraceProvider::PostEventsDisabled()
```

AST · строки 171–171

```
171 Пустое тело функции.
```

<a id="sym-2001773"></a>

## base::win::EtwTraceProvider::EnableEvents

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_provider.h, строка 174 · prototype

```
ULONG base::win::EtwTraceProvider::EnableEvents(PVOID buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001774"></a>

## base::win::EtwTraceProvider::DisableEvents

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_provider.h, строка 175 · prototype

```
ULONG base::win::EtwTraceProvider::DisableEvents()
```

Реализация для этой записи пока не установлена.

<a id="sym-2001775"></a>

## base::win::EtwTraceProvider::Callback

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_provider.h, строка 176 · prototype

```
ULONG base::win::EtwTraceProvider::Callback(WMIDPREQUESTCODE request,PVOID buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001776"></a>

## base::win::EtwTraceProvider::ControlCallback

Source/ThirdParty/WebRTC/5414/Include/base/win/event_trace_provider.h, строка 177 · prototype

```
ULONG WINAPI base::win::EtwTraceProvider::ControlCallback(WMIDPREQUESTCODE request,PVOID context,ULONG * reserved,PVOID buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001777"></a>

## base::win::HStringCompare

Source/ThirdParty/WebRTC/5414/Include/base/win/hstring_compare.h, строка 21 · prototype

```
BASE_EXPORT HRESULT base::win::HStringCompare(HSTRING string1,HSTRING string2,INT32 * result)
```

Комментарий исходника

```
HStringCompare provides a delayloaded version of WindowsCompareStringOrdinal
function, which compares HSTRING values.

Note that it requires certain functions that are only available on Windows 8
and later, and that these functions need to be delayloaded to avoid breaking
Chrome on Windows 7.
```

<a id="sym-2001778"></a>

## base::win::HStringReference::ResolveCoreWinRTStringDelayload

Source/ThirdParty/WebRTC/5414/Include/base/win/hstring_reference.h, строка 44 · prototype

```
bool base::win::HStringReference::ResolveCoreWinRTStringDelayload()
```

Комментарий исходника

```
Loads all required HSTRING functions, available from Win8 and onwards.
```

<a id="sym-2001779"></a>

## base::win::HStringReference::HStringReference

Source/ThirdParty/WebRTC/5414/Include/base/win/hstring_reference.h, строка 46 · prototype

```
base::win::HStringReference::HStringReference(const wchar_t * str,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001780"></a>

## base::win::HStringReference::HStringReference

Source/ThirdParty/WebRTC/5414/Include/base/win/hstring_reference.h, строка 47 · prototype

```
base::win::HStringReference::HStringReference(const wchar_t * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001781"></a>

## base::win::HStringReference::Get

Source/ThirdParty/WebRTC/5414/Include/base/win/hstring_reference.h, строка 49 · function

```
HSTRING base::win::HStringReference::Get() const
```

AST · строки 49–49

```
49 Возвращает hstring_
```

<a id="sym-2001782"></a>

## base::win::HStringReference::HStringReference

Source/ThirdParty/WebRTC/5414/Include/base/win/hstring_reference.h, строка 62 · prototype

```
base::win::HStringReference::HStringReference(const HStringReference &)
```

Явное объявление · строки 62–62

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2001783"></a>

## base::win::HStringReference::operator =

Source/ThirdParty/WebRTC/5414/Include/base/win/hstring_reference.h, строка 63 · prototype

```
HStringReference & base::win::HStringReference::operator =(const HStringReference &)
```

Явное объявление · строки 63–63

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2001784"></a>

## base::win::i18n::GetUserPreferredUILanguageList

Source/ThirdParty/WebRTC/5414/Include/base/win/i18n.h, строка 20 · prototype

```
BASE_EXPORT bool base::win::i18n::GetUserPreferredUILanguageList(std::vector<std::wstring> * languages)
```

Комментарий исходника

```
Adds to |languages| the list of user preferred UI languages from MUI, if
available, falling-back on the user default UI language otherwise.  Returns
true if at least one language is added.
```

<a id="sym-2001785"></a>

## base::win::i18n::GetThreadPreferredUILanguageList

Source/ThirdParty/WebRTC/5414/Include/base/win/i18n.h, строка 26 · prototype

```
BASE_EXPORT bool base::win::i18n::GetThreadPreferredUILanguageList(std::vector<std::wstring> * languages)
```

Комментарий исходника

```
Adds to |languages| the list of thread, process, user, and system preferred
UI languages from MUI, if available, falling-back on the user default UI
language otherwise.  Returns true if at least one language is added.
```

<a id="sym-2001786"></a>

## base::win::IATPatchFunction::IATPatchFunction

Source/ThirdParty/WebRTC/5414/Include/base/win/iat_patch_function.h, строка 25 · prototype

```
base::win::IATPatchFunction::IATPatchFunction()
```

Вхождение вызова · строки 25–25

```
25 В теле другой функции вызывается IATPatchFunction(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2001787"></a>

## base::win::IATPatchFunction::IATPatchFunction

Source/ThirdParty/WebRTC/5414/Include/base/win/iat_patch_function.h, строка 27 · prototype

```
base::win::IATPatchFunction::IATPatchFunction(const IATPatchFunction &)
```

Явное объявление · строки 27–27

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2001788"></a>

## base::win::IATPatchFunction::operator =

Source/ThirdParty/WebRTC/5414/Include/base/win/iat_patch_function.h, строка 28 · prototype

```
IATPatchFunction & base::win::IATPatchFunction::operator =(const IATPatchFunction &)
```

Явное объявление · строки 28–28

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2001789"></a>

## base::win::IATPatchFunction::~IATPatchFunction

Source/ThirdParty/WebRTC/5414/Include/base/win/iat_patch_function.h, строка 30 · prototype

```
base::win::IATPatchFunction::~IATPatchFunction()
```

Реализация для этой записи пока не установлена.

<a id="sym-2001790"></a>

## base::win::IATPatchFunction::Patch

Source/ThirdParty/WebRTC/5414/Include/base/win/iat_patch_function.h, строка 49 · prototype

```
DWORD base::win::IATPatchFunction::Patch(const wchar_t * module,const char * imported_from_module,const char * function_name,void * new_function)
```

Комментарий исходника

```
Intercept a function in an import table of a specific
module. Save the original function and the import
table address. These values will be used later
during Unpatch

Arguments:
module                 Module to be intercepted
imported_from_module   Module that exports the 'function_name'
function_name          Name of the API to be intercepted

Returns: Windows error code (winerror.h). NO_ERROR if successful

Note: Patching a function will make the IAT patch take some "ownership" on
|module|.  It will LoadLibrary(module) to keep the DLL alive until a call
to Unpatch(), which will call FreeLibrary() and allow the module to be
unloaded.  The idea is to help prevent the DLL from going away while a
patch is still active.
```

<a id="sym-2001791"></a>

## base::win::IATPatchFunction::PatchFromModule

Source/ThirdParty/WebRTC/5414/Include/base/win/iat_patch_function.h, строка 55 · prototype

```
DWORD base::win::IATPatchFunction::PatchFromModule(HMODULE module,const char * imported_from_module,const char * function_name,void * new_function)
```

Комментарий исходника

```
Same as Patch(), but uses a handle to a |module| instead of the DLL name.
```

<a id="sym-2001792"></a>

## base::win::IATPatchFunction::Unpatch

Source/ThirdParty/WebRTC/5414/Include/base/win/iat_patch_function.h, строка 64 · prototype

```
DWORD base::win::IATPatchFunction::Unpatch()
```

Комментарий исходника

```
Unpatch the IAT entry using internally saved original
function.

Returns: Windows error code (winerror.h). NO_ERROR if successful
```

<a id="sym-2001793"></a>

## base::win::IATPatchFunction::is_patched

Source/ThirdParty/WebRTC/5414/Include/base/win/iat_patch_function.h, строка 66 · function

```
bool base::win::IATPatchFunction::is_patched() const
```

AST · строки 66–66

```
66 Возвращает (nullptr != intercept_function_)
```

<a id="sym-2001794"></a>

## base::win::IATPatchFunction::original_function

Source/ThirdParty/WebRTC/5414/Include/base/win/iat_patch_function.h, строка 68 · prototype

```
void * base::win::IATPatchFunction::original_function() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001795"></a>

## base::win::internal::KeyValuePair::KeyValuePair

Source/ThirdParty/WebRTC/5414/Include/base/win/map.h, строка 70 · function

```
base::win::internal::KeyValuePair::KeyValuePair(StorageK key,StorageV value)
```

AST · строки 70–71

```
71 Инициализирует — : key_(std::move(key)), value_(std::move(value))
71 Пустое тело функции.
```

<a id="sym-2001796"></a>

## base::win::internal::KeyValuePair::get_Key

Source/ThirdParty/WebRTC/5414/Include/base/win/map.h, строка 74 · function

```
IFACEMETHODIMP base::win::internal::KeyValuePair::get_Key(AbiK * key)
```

Возвращает результат CopyTo с аргументами key_, key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–74

```
74 Возвращает CopyTo(key_, key)
```

<a id="sym-2001797"></a>

## base::win::internal::KeyValuePair::get_Value

Source/ThirdParty/WebRTC/5414/Include/base/win/map.h, строка 76 · function

```
IFACEMETHODIMP base::win::internal::KeyValuePair::get_Value(AbiV * value)
```

Возвращает результат CopyTo с аргументами value_, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–76

```
76 Возвращает CopyTo(value_, value)
```

<a id="sym-2001798"></a>

## base::win::internal::MapChangedEventArgs::MapChangedEventArgs

Source/ThirdParty/WebRTC/5414/Include/base/win/map.h, строка 91 · function

```
base::win::internal::MapChangedEventArgs::MapChangedEventArgs(ABI::Windows::Foundation::Collections::CollectionChange change,K key)
```

AST · строки 91–94

```
94 Инициализирует — : change_(change), key_(std::move(key))
94 Пустое тело функции.
```

<a id="sym-2001799"></a>

## base::win::internal::MapChangedEventArgs::~MapChangedEventArgs

Source/ThirdParty/WebRTC/5414/Include/base/win/map.h, строка 96 · prototype

```
base::win::internal::MapChangedEventArgs::~MapChangedEventArgs()
```

Явное объявление · строки 96–96

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2001800"></a>

## base::win::internal::MapChangedEventArgs::get_CollectionChange

Source/ThirdParty/WebRTC/5414/Include/base/win/map.h, строка 99 · function

```
IFACEMETHODIMP base::win::internal::MapChangedEventArgs::get_CollectionChange(ABI::Windows::Foundation::Collections::CollectionChange * value)
```

AST · строки 99–103

```
101 Записывает в *value значение change_
102 Возвращает S_OK
```

<a id="sym-2001801"></a>

## base::win::internal::MapChangedEventArgs::get_Key

Source/ThirdParty/WebRTC/5414/Include/base/win/map.h, строка 105 · function

```
IFACEMETHODIMP base::win::internal::MapChangedEventArgs::get_Key(K * value)
```

AST · строки 105–108

```
106 Записывает в *value значение key_
107 Возвращает S_OK
```

<a id="sym-2001802"></a>

## base::win::Map::MapIterator::MapIterator

Source/ThirdParty/WebRTC/5414/Include/base/win/map.h, строка 167 · function

```
base::win::Map::MapIterator::MapIterator(Microsoft::WRL::ComPtr<MapView> view)
```

AST · строки 167–171

```
168 Инициализирует — : view_(std::move(view))
169 Вызывает DCHECK(view_->ValidState())
170 Вызывает ConvertMapToVectorIterator()
```

<a id="sym-2001803"></a>

## base::win::Map::MapIterator::get_Current

Source/ThirdParty/WebRTC/5414/Include/base/win/map.h, строка 174 · function

```
IFACEMETHODIMP base::win::Map::MapIterator::get_Current(ABI::Windows::Foundation::Collections::IKeyValuePair<LogicalK,LogicalV> ** current)
```

AST · строки 174–180

```
178 Возвращает view_->ValidState() ? iterator_->get_Current(current) : E_CHANGED_STATE
```

<a id="sym-2001804"></a>

## base::win::Map::MapIterator::get_HasCurrent

Source/ThirdParty/WebRTC/5414/Include/base/win/map.h, строка 182 · function

```
IFACEMETHODIMP base::win::Map::MapIterator::get_HasCurrent(boolean * has_current)
```

AST · строки 182–185

```
183 Возвращает view_->ValidState() ? iterator_->get_HasCurrent(has_current) : E_CHANGED_STATE
```

<a id="sym-2001805"></a>

## base::win::Map::MapIterator::MoveNext

Source/ThirdParty/WebRTC/5414/Include/base/win/map.h, строка 187 · function

```
IFACEMETHODIMP base::win::Map::MapIterator::MoveNext(boolean * has_current)
```

AST · строки 187–190

```
188 Возвращает view_->ValidState() ? iterator_->MoveNext(has_current) : E_CHANGED_STATE
```

<a id="sym-2001806"></a>

## base::win::Map::MapIterator::GetMany

Source/ThirdParty/WebRTC/5414/Include/base/win/map.h, строка 192 · function

```
IFACEMETHODIMP base::win::Map::MapIterator::GetMany(unsigned capacity,ABI::Windows::Foundation::Collections::IKeyValuePair<LogicalK,LogicalV> ** value,unsigned * actual)
```

AST · строки 192–199

```
197 Возвращает view_->ValidState() ? iterator_->GetMany(capacity, value, actual) : E_CHANGED_STATE
```

<a id="sym-2001807"></a>

## base::win::Map::MapIterator::ConvertMapToVectorIterator

Source/ThirdParty/WebRTC/5414/Include/base/win/map.h, строка 203 · function

```
void base::win::Map::MapIterator::ConvertMapToVectorIterator()
```

AST · строки 203–223

```
205 Объявляет — auto vector = Microsoft::WRL::Make< Vector<ABI::Windows::Foundation::Collections::IKeyValuePair< LogicalK, LogicalV>*>>();
210 Перебор — for (const auto& pair : view_->get_map())
211   Объявляет — auto key_value_pair = Microsoft::WRL::Make<internal::KeyValuePair<AbiK, AbiV>>( pair.first, pair.second);
214   Вызывает vector->Append(key_value_pair.Get())
221 Объявляет — HRESULT hr = vector->First(&iterator_);
222 Вызывает DCHECK(SUCCEEDED(hr))
```

<a id="sym-2001808"></a>

## base::win::Map::MapView::MapView

Source/ThirdParty/WebRTC/5414/Include/base/win/map.h, строка 247 · function

```
base::win::Map::MapView::MapView(Microsoft::WRL::ComPtr<Map<LogicalK,LogicalV>> map)
```

AST · строки 247–250

```
248 Инициализирует — : map_(std::move(map))
249 Вызывает map_->add_MapChanged(this, &map_changed_token_)
```

<a id="sym-2001809"></a>

## base::win::Map::MapView::~MapView

Source/ThirdParty/WebRTC/5414/Include/base/win/map.h, строка 252 · function

```
base::win::Map::MapView::~MapView()
```

AST · строки 252–255

```
253 Если (map_)
254   Вызывает map_->remove_MapChanged(map_changed_token_)
```

<a id="sym-2001810"></a>

## base::win::Map::MapView::Lookup

Source/ThirdParty/WebRTC/5414/Include/base/win/map.h, строка 258 · function

```
IFACEMETHODIMP base::win::Map::MapView::Lookup(AbiK key,AbiV * value)
```

AST · строки 258–260

```
259 Возвращает map_ ? map_->Lookup(key, value) : E_CHANGED_STATE
```

<a id="sym-2001811"></a>

## base::win::Map::MapView::get_Size

Source/ThirdParty/WebRTC/5414/Include/base/win/map.h, строка 262 · function

```
IFACEMETHODIMP base::win::Map::MapView::get_Size(unsigned int * size)
```

AST · строки 262–264

```
263 Возвращает map_ ? map_->get_Size(size) : E_CHANGED_STATE
```

<a id="sym-2001812"></a>

## base::win::Map::MapView::HasKey

Source/ThirdParty/WebRTC/5414/Include/base/win/map.h, строка 266 · function

```
IFACEMETHODIMP base::win::Map::MapView::HasKey(AbiK key,boolean * found)
```

AST · строки 266–268

```
267 Возвращает map_ ? map_->HasKey(key, found) : E_CHANGED_STATE
```

<a id="sym-2001813"></a>

## base::win::Map::MapView::Split

Source/ThirdParty/WebRTC/5414/Include/base/win/map.h, строка 270 · function

```
IFACEMETHODIMP base::win::Map::MapView::Split(ABI::Windows::Foundation::Collections::IMapView<LogicalK,LogicalV> ** first_partition,ABI::Windows::Foundation::Collections::IMapView<LogicalK,LogicalV> ** second_partition)
```

AST · строки 270–277

```
275 Вызывает NOTIMPLEMENTED()
276 Возвращает E_NOTIMPL
```

<a id="sym-2001814"></a>

## base::win::Map::MapView::First

Source/ThirdParty/WebRTC/5414/Include/base/win/map.h, строка 280 · function

```
IFACEMETHODIMP base::win::Map::MapView::First(ABI::Windows::Foundation::Collections::IIterator<ABI::Windows::Foundation::Collections::IKeyValuePair<LogicalK,LogicalV> * > ** first)
```

AST · строки 280–286

```
285 Возвращает map_ ? map_->First(first) : E_CHANGED_STATE
```

<a id="sym-2001815"></a>

## base::win::Map::MapView::Invoke

Source/ThirdParty/WebRTC/5414/Include/base/win/map.h, строка 289 · function

```
IFACEMETHODIMP base::win::Map::MapView::Invoke(ABI::Windows::Foundation::Collections::IObservableMap<LogicalK,LogicalV> * sender,ABI::Windows::Foundation::Collections::IMapChangedEventArgs<LogicalK> * e)
```

AST · строки 289–298

```
294 Вызывает DCHECK_EQ(map_.Get(), sender)
295 Вызывает map_.Reset()
296 Вызывает sender->remove_MapChanged(map_changed_token_)
297 Возвращает S_OK
```

<a id="sym-2001816"></a>

## base::win::Map::MapView::get_map

Source/ThirdParty/WebRTC/5414/Include/base/win/map.h, строка 302 · function

```
const std::map<StorageK,StorageV,internal::Less> & base::win::Map::MapView::get_map()
```

Границы Ctags · строки 302–305

```
303 Вызывает DCHECK(map_)
304 Возвращает map_->map_
```

<a id="sym-2001817"></a>

## base::win::Map::MapView::ValidState

Source/ThirdParty/WebRTC/5414/Include/base/win/map.h, строка 307 · function

```
bool base::win::Map::MapView::ValidState() const
```

AST · строки 307–307

```
307 Возвращает map_
```

<a id="sym-2001818"></a>

## base::win::Map::Map

Source/ThirdParty/WebRTC/5414/Include/base/win/map.h, строка 315 · prototype

```
base::win::Map::Map()
```

Явное объявление · строки 315–315

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2001819"></a>

## base::win::Map::Map

Source/ThirdParty/WebRTC/5414/Include/base/win/map.h, строка 316 · function

```
base::win::Map::Map(const std::map<StorageK,StorageV,internal::Less> & map)
```

AST · строки 316–317

```
317 Инициализирует — : map_(map)
317 Пустое тело функции.
```

<a id="sym-2001820"></a>

## base::win::Map::Map

Source/ThirdParty/WebRTC/5414/Include/base/win/map.h, строка 318 · function

```
base::win::Map::Map(std::map<StorageK,StorageV,internal::Less> && map)
```

AST · строки 318–319

```
319 Инициализирует — : map_(std::move(map))
319 Пустое тело функции.
```

<a id="sym-2001821"></a>

## base::win::Map::Lookup

Source/ThirdParty/WebRTC/5414/Include/base/win/map.h, строка 322 · function

```
IFACEMETHODIMP base::win::Map::Lookup(AbiK key,AbiV * value)
```

AST · строки 322–328

```
323 Объявляет — auto it = map_.find(key);
324 Если (it == map_.cend())
325   Возвращает E_BOUNDS
327 Возвращает internal::CopyTo(it->second, value)
```

<a id="sym-2001822"></a>

## base::win::Map::get_Size

Source/ThirdParty/WebRTC/5414/Include/base/win/map.h, строка 330 · function

```
IFACEMETHODIMP base::win::Map::get_Size(unsigned int * size)
```

AST · строки 330–333

```
331 Записывает в *size значение map_.size()
332 Возвращает S_OK
```

<a id="sym-2001823"></a>

## base::win::Map::HasKey

Source/ThirdParty/WebRTC/5414/Include/base/win/map.h, строка 335 · function

```
IFACEMETHODIMP base::win::Map::HasKey(AbiK key,boolean * found)
```

AST · строки 335–338

```
336 Записывает в *found значение Contains(map_, key)
337 Возвращает S_OK
```

<a id="sym-2001824"></a>

## base::win::Map::GetView

Source/ThirdParty/WebRTC/5414/Include/base/win/map.h, строка 340 · function

```
IFACEMETHODIMP base::win::Map::GetView(ABI::Windows::Foundation::Collections::IMapView<LogicalK,LogicalV> ** view)
```

AST · строки 340–344

```
343 Возвращает Microsoft::WRL::Make<MapView>(this).CopyTo(view)
```

<a id="sym-2001825"></a>

## base::win::Map::Insert

Source/ThirdParty/WebRTC/5414/Include/base/win/map.h, строка 346 · function

```
IFACEMETHODIMP base::win::Map::Insert(AbiK key,AbiV value,boolean * replaced)
```

AST · строки 346–355

```
347 Объявляет — auto [it, inserted] = map_.insert_or_assign(key, std::move(value));
348 Записывает в *replaced значение !inserted
349 Вызывает NotifyMapChanged(*replaced ? ABI::Windows::Foundation::Collections:: CollectionChange_ItemChanged : ABI::Windows::Foundation::Collections:: CollectionChange_ItemInserted, key)
354 Возвращает S_OK
```

<a id="sym-2001826"></a>

## base::win::Map::Remove

Source/ThirdParty/WebRTC/5414/Include/base/win/map.h, строка 357 · function

```
IFACEMETHODIMP base::win::Map::Remove(AbiK key)
```

AST · строки 357–365

```
358 Если (!map_.erase(key))
359   Возвращает E_BOUNDS
361 Вызывает NotifyMapChanged( ABI::Windows::Foundation::Collections::CollectionChange_ItemRemoved, key)
364 Возвращает S_OK
```

<a id="sym-2001827"></a>

## base::win::Map::Clear

Source/ThirdParty/WebRTC/5414/Include/base/win/map.h, строка 367 · function

```
IFACEMETHODIMP base::win::Map::Clear()
```

AST · строки 367–372

```
368 Вызывает map_.clear()
369 Вызывает NotifyMapChanged( ABI::Windows::Foundation::Collections::CollectionChange_Reset, 0)
371 Возвращает S_OK
```

<a id="sym-2001828"></a>

## base::win::Map::add_MapChanged

Source/ThirdParty/WebRTC/5414/Include/base/win/map.h, строка 375 · function

```
IFACEMETHODIMP base::win::Map::add_MapChanged(ABI::Windows::Foundation::Collections::MapChangedEventHandler<LogicalK,LogicalV> * handler,EventRegistrationToken * token)
```

AST · строки 375–383

```
380 Записывает в token->value значение handler_id_++
381 Вызывает handlers_.emplace_hint(handlers_.end(), token->value, handler)
382 Возвращает S_OK
```

<a id="sym-2001829"></a>

## base::win::Map::remove_MapChanged

Source/ThirdParty/WebRTC/5414/Include/base/win/map.h, строка 385 · function

```
IFACEMETHODIMP base::win::Map::remove_MapChanged(EventRegistrationToken token)
```

AST · строки 385–387

```
386 Возвращает handlers_.erase(token.value) ? S_OK : E_BOUNDS
```

<a id="sym-2001830"></a>

## base::win::Map::First

Source/ThirdParty/WebRTC/5414/Include/base/win/map.h, строка 390 · function

```
IFACEMETHODIMP base::win::Map::First(ABI::Windows::Foundation::Collections::IIterator<ABI::Windows::Foundation::Collections::IKeyValuePair<LogicalK,LogicalV> * > ** first)
```

AST · строки 390–398

```
395 Возвращает Microsoft::WRL::Make<MapIterator>( Microsoft::WRL::Make<MapView>(this)) .CopyTo(first)
```

<a id="sym-2001831"></a>

## base::win::Map::~Map

Source/ThirdParty/WebRTC/5414/Include/base/win/map.h, строка 401 · function

```
base::win::Map::~Map()
```

AST · строки 401–406

```
405 Вызывает DCHECK(handlers_.empty())
```

<a id="sym-2001832"></a>

## base::win::Map::NotifyMapChanged

Source/ThirdParty/WebRTC/5414/Include/base/win/map.h, строка 408 · function

```
void base::win::Map::NotifyMapChanged(ABI::Windows::Foundation::Collections::CollectionChange change,AbiK key)
```

AST · строки 408–419

```
411 Объявляет — auto args = Microsoft::WRL::Make<internal::MapChangedEventArgs<AbiK>>(change, key);
416 Объявляет — auto handlers = handlers_;
417 Перебор — for (auto& handler : handlers)
418   Вызывает handler.second->Invoke(this, args.Get())
```

<a id="sym-2001833"></a>

## base::win::MessageWindow::MessageWindow

Source/ThirdParty/WebRTC/5414/Include/base/win/message_window.h, строка 37 · prototype

```
base::win::MessageWindow::MessageWindow()
```

Вхождение вызова · строки 37–37

```
37 В теле другой функции вызывается MessageWindow(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2001834"></a>

## base::win::MessageWindow::MessageWindow

Source/ThirdParty/WebRTC/5414/Include/base/win/message_window.h, строка 39 · prototype

```
base::win::MessageWindow::MessageWindow(const MessageWindow &)
```

Явное объявление · строки 39–39

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2001835"></a>

## base::win::MessageWindow::operator =

Source/ThirdParty/WebRTC/5414/Include/base/win/message_window.h, строка 40 · prototype

```
MessageWindow & base::win::MessageWindow::operator =(const MessageWindow &)
```

Явное объявление · строки 40–40

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2001836"></a>

## base::win::MessageWindow::~MessageWindow

Source/ThirdParty/WebRTC/5414/Include/base/win/message_window.h, строка 42 · prototype

```
base::win::MessageWindow::~MessageWindow()
```

Реализация для этой записи пока не установлена.

<a id="sym-2001837"></a>

## base::win::MessageWindow::Create

Source/ThirdParty/WebRTC/5414/Include/base/win/message_window.h, строка 46 · prototype

```
bool base::win::MessageWindow::Create(MessageCallback message_callback)
```

Комментарий исходника

```
Creates a message-only window. The incoming messages will be passed by
|message_callback|. |message_callback| must outlive |this|.
```

<a id="sym-2001838"></a>

## base::win::MessageWindow::CreateNamed

Source/ThirdParty/WebRTC/5414/Include/base/win/message_window.h, строка 49 · prototype

```
bool base::win::MessageWindow::CreateNamed(MessageCallback message_callback,const std::wstring & window_name)
```

Комментарий исходника

```
Same as Create() but assigns the name to the created window.
```

<a id="sym-2001839"></a>

## base::win::MessageWindow::hwnd

Source/ThirdParty/WebRTC/5414/Include/base/win/message_window.h, строка 52 · function

```
HWND base::win::MessageWindow::hwnd() const
```

AST · строки 52–52

```
52 Возвращает window_
```

<a id="sym-2001840"></a>

## base::win::MessageWindow::FindWindow

Source/ThirdParty/WebRTC/5414/Include/base/win/message_window.h, строка 56 · prototype

```
HWND base::win::MessageWindow::FindWindow(const std::wstring & window_name)
```

Комментарий исходника

```
Retrieves a handle of the first message-only window with matching
|window_name|.
```

<a id="sym-2001841"></a>

## base::win::MessageWindow::DoCreate

Source/ThirdParty/WebRTC/5414/Include/base/win/message_window.h, строка 63 · prototype

```
bool base::win::MessageWindow::DoCreate(MessageCallback message_callback,const wchar_t * window_name)
```

Комментарий исходника

```
Contains the actual window creation code.
```

<a id="sym-2001842"></a>

## base::win::MessageWindow::WindowProc

Source/ThirdParty/WebRTC/5414/Include/base/win/message_window.h, строка 66 · prototype

```
LRESULT CALLBACK base::win::MessageWindow::WindowProc(HWND hwnd,UINT message,WPARAM wparam,LPARAM lparam)
```

Комментарий исходника

```
Invoked by the OS to process incoming window messages.
```

<a id="sym-2001843"></a>

## base::win::MessageWindow::THREAD_CHECKER

Source/ThirdParty/WebRTC/5414/Include/base/win/message_window.h, строка 77 · prototype

```
base::win::MessageWindow::THREAD_CHECKER(thread_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1873)

<a id="sym-2001844"></a>

## base::win::GetLastNtStatus

Source/ThirdParty/WebRTC/5414/Include/base/win/nt_status.h, строка 18 · prototype

```
BASE_EXPORT NTSTATUS base::win::GetLastNtStatus()
```

Комментарий исходника

```
Returns the value of the most recent thread-local NTSTATUS value, i.e.
LastStatusValue from the Thread Environment Block (TEB). This may be used,
for example, to deduce more information about the outcome of an API call
where the meaning of GetLastError() is ambiguous.
```

<a id="sym-2001845"></a>

## base::win::ObjectWatcher::Delegate::~Delegate

Source/ThirdParty/WebRTC/5414/Include/base/win/object_watcher.h, строка 59 · prototype

```
base::win::ObjectWatcher::Delegate::~Delegate()
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2001846"></a>

## base::win::ObjectWatcher::Delegate::OnObjectSignaled

Source/ThirdParty/WebRTC/5414/Include/base/win/object_watcher.h, строка 63 · prototype

```
void base::win::ObjectWatcher::Delegate::OnObjectSignaled(HANDLE object)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2001847"></a>

## base::win::ObjectWatcher::ObjectWatcher

Source/ThirdParty/WebRTC/5414/Include/base/win/object_watcher.h, строка 66 · prototype

```
base::win::ObjectWatcher::ObjectWatcher()
```

Реализация для этой записи пока не установлена.

<a id="sym-2001848"></a>

## base::win::ObjectWatcher::ObjectWatcher

Source/ThirdParty/WebRTC/5414/Include/base/win/object_watcher.h, строка 68 · prototype

```
base::win::ObjectWatcher::ObjectWatcher(const ObjectWatcher &)
```

Явное объявление · строки 68–68

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2001849"></a>

## base::win::ObjectWatcher::operator =

Source/ThirdParty/WebRTC/5414/Include/base/win/object_watcher.h, строка 69 · prototype

```
ObjectWatcher & base::win::ObjectWatcher::operator =(const ObjectWatcher &)
```

Явное объявление · строки 69–69

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2001850"></a>

## base::win::ObjectWatcher::~ObjectWatcher

Source/ThirdParty/WebRTC/5414/Include/base/win/object_watcher.h, строка 71 · prototype

```
base::win::ObjectWatcher::~ObjectWatcher()
```

Реализация для этой записи пока не установлена.

<a id="sym-2001851"></a>

## base::win::ObjectWatcher::StartWatchingOnce

Source/ThirdParty/WebRTC/5414/Include/base/win/object_watcher.h, строка 77 · prototype

```
bool base::win::ObjectWatcher::StartWatchingOnce(HANDLE object,Delegate * delegate,const Location & from_here=Location::Current ())
```

Комментарий исходника

```
When the object is signaled, the given delegate is notified on the sequence
where StartWatchingOnce is called. The ObjectWatcher is not responsible for
deleting the delegate.
Returns whether watching was successfully initiated.
```

<a id="sym-2001852"></a>

## base::win::ObjectWatcher::StartWatchingMultipleTimes

Source/ThirdParty/WebRTC/5414/Include/base/win/object_watcher.h, строка 86 · prototype

```
bool base::win::ObjectWatcher::StartWatchingMultipleTimes(HANDLE object,Delegate * delegate,const Location & from_here=Location::Current ())
```

Комментарий исходника

```
Notifies the delegate, on the sequence where this method is called, each
time the object is set. By definition, the handle must be an auto-reset
object. The caller must ensure that it (or any Windows system code) doesn't
reset the event or else the delegate won't be called.
Returns whether watching was successfully initiated.
```

<a id="sym-2001853"></a>

## base::win::ObjectWatcher::StopWatching

Source/ThirdParty/WebRTC/5414/Include/base/win/object_watcher.h, строка 96 · prototype

```
bool base::win::ObjectWatcher::StopWatching()
```

Комментарий исходника

```
Stops watching.  Does nothing if the watch has already completed.  If the
watch is still active, then it is canceled, and the associated delegate is
not notified.

Returns true if the watch was canceled.  Otherwise, false is returned.
```

<a id="sym-2001854"></a>

## base::win::ObjectWatcher::IsWatching

Source/ThirdParty/WebRTC/5414/Include/base/win/object_watcher.h, строка 99 · prototype

```
bool base::win::ObjectWatcher::IsWatching() const
```

Комментарий исходника

```
Returns true if currently watching an object.
```

<a id="sym-2001855"></a>

## base::win::ObjectWatcher::GetWatchedObject

Source/ThirdParty/WebRTC/5414/Include/base/win/object_watcher.h, строка 102 · prototype

```
HANDLE base::win::ObjectWatcher::GetWatchedObject() const
```

Комментарий исходника

```
Returns the handle of the object being watched.
```

<a id="sym-2001856"></a>

## base::win::ObjectWatcher::DoneWaiting

Source/ThirdParty/WebRTC/5414/Include/base/win/object_watcher.h, строка 106 · prototype

```
void CALLBACK base::win::ObjectWatcher::DoneWaiting(void * param,BOOLEAN timed_out)
```

Комментарий исходника

```
Called on a background thread when done waiting.
```

<a id="sym-2001857"></a>

## base::win::ObjectWatcher::StartWatchingInternal

Source/ThirdParty/WebRTC/5414/Include/base/win/object_watcher.h, строка 109 · prototype

```
bool base::win::ObjectWatcher::StartWatchingInternal(HANDLE object,Delegate * delegate,bool execute_only_once,const Location & from_here)
```

Комментарий исходника

```
Helper used by StartWatchingOnce and StartWatchingMultipleTimes.
```

<a id="sym-2001858"></a>

## base::win::ObjectWatcher::Signal

Source/ThirdParty/WebRTC/5414/Include/base/win/object_watcher.h, строка 114 · prototype

```
void base::win::ObjectWatcher::Signal(Delegate * delegate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001859"></a>

## base::win::ObjectWatcher::Reset

Source/ThirdParty/WebRTC/5414/Include/base/win/object_watcher.h, строка 116 · prototype

```
void base::win::ObjectWatcher::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-2001860"></a>

## base::win::internal::ModifyCode

Source/ThirdParty/WebRTC/5414/Include/base/win/patch_util.h, строка 19 · prototype

```
BASE_EXPORT DWORD base::win::internal::ModifyCode(void * destination,const void * source,size_t length)
```

Комментарий исходника

```
Copies |length| bytes from |source| to |destination|, temporarily setting
|destination| to writable. Returns a Windows error code or NO_ERROR if
successful.
```

<a id="sym-2001861"></a>

## base::win::PEImage::PEImage

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image.h, строка 89 · function

```
base::win::PEImage::PEImage(HMODULE module)
```

AST · строки 89–89

```
89 Инициализирует — : module_(module)
89 Пустое тело функции.
```

<a id="sym-2001862"></a>

## base::win::PEImage::PEImage

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image.h, строка 90 · function

```
base::win::PEImage::PEImage(const void * module)
```

AST · строки 90–92

```
91 Записывает в module_ значение reinterpret_cast<HMODULE>(const_cast<void*>(module))
```

<a id="sym-2001863"></a>

## base::win::PEImage::~PEImage

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image.h, строка 94 · prototype

```
base::win::PEImage::~PEImage()
```

Явное объявление · строки 94–94

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2001864"></a>

## base::win::PEImage::module

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image.h, строка 97 · prototype

```
HMODULE base::win::PEImage::module() const
```

[Разбор связанной реализации](symbols-2002.md#sym-2001900)

Комментарий исходника

```
Gets the HMODULE for this object.
```

<a id="sym-2001865"></a>

## base::win::PEImage::set_module

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image.h, строка 100 · prototype

```
void base::win::PEImage::set_module(HMODULE module)
```

Комментарий исходника

```
Sets this object's HMODULE.
```

<a id="sym-2001866"></a>

## base::win::PEImage::IsOrdinal

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image.h, строка 103 · prototype

```
bool base::win::PEImage::IsOrdinal(LPCSTR name)
```

[Разбор связанной реализации](symbols-2002.md#sym-2001898)

Комментарий исходника

```
Checks if this symbol is actually an ordinal.
```

<a id="sym-2001867"></a>

## base::win::PEImage::ToOrdinal

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image.h, строка 106 · prototype

```
WORD base::win::PEImage::ToOrdinal(LPCSTR name)
```

[Разбор связанной реализации](symbols-2002.md#sym-2001899)

Комментарий исходника

```
Converts a named symbol to the corresponding ordinal.
```

<a id="sym-2001868"></a>

## base::win::PEImage::GetDosHeader

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image.h, строка 109 · prototype

```
PIMAGE_DOS_HEADER base::win::PEImage::GetDosHeader() const
```

Комментарий исходника

```
Returns the DOS_HEADER for this PE.
```

<a id="sym-2001869"></a>

## base::win::PEImage::GetNTHeaders

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image.h, строка 112 · prototype

```
PIMAGE_NT_HEADERS base::win::PEImage::GetNTHeaders() const
```

Комментарий исходника

```
Returns the NT_HEADER for this PE.
```

<a id="sym-2001870"></a>

## base::win::PEImage::GetNumSections

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image.h, строка 115 · prototype

```
WORD base::win::PEImage::GetNumSections() const
```

Комментарий исходника

```
Returns number of sections of this PE.
```

<a id="sym-2001871"></a>

## base::win::PEImage::GetSectionHeader

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image.h, строка 119 · prototype

```
PIMAGE_SECTION_HEADER base::win::PEImage::GetSectionHeader(WORD section) const
```

Комментарий исходника

```
Returns the header for a given section.
returns NULL if there is no such section.
```

<a id="sym-2001872"></a>

## base::win::PEImage::GetImageDirectoryEntrySize

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image.h, строка 123 · prototype

```
DWORD base::win::PEImage::GetImageDirectoryEntrySize(UINT directory) const
```

Комментарий исходника

```
Returns the size of a given directory entry or 0 if |directory| is out of
bounds.
```

<a id="sym-2001873"></a>

## base::win::PEImage::GetImageDirectoryEntryAddr

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image.h, строка 127 · prototype

```
PVOID base::win::PEImage::GetImageDirectoryEntryAddr(UINT directory) const
```

Комментарий исходника

```
Returns the address of a given directory entry or NULL if |directory| is
out of bounds.
```

<a id="sym-2001874"></a>

## base::win::PEImage::GetImageSectionFromAddr

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image.h, строка 133 · prototype

```
PIMAGE_SECTION_HEADER base::win::PEImage::GetImageSectionFromAddr(PVOID address) const
```

Комментарий исходника

```
Returns the section header for a given address.
Use: s = image.GetImageSectionFromAddr(a);
Post: 's' is the section header of the section that contains 'a'
or NULL if there is no such section.
```

<a id="sym-2001875"></a>

## base::win::PEImage::GetImageSectionHeaderByName

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image.h, строка 136 · prototype

```
PIMAGE_SECTION_HEADER base::win::PEImage::GetImageSectionHeaderByName(LPCSTR section_name) const
```

Комментарий исходника

```
Returns the section header for a given section.
```

<a id="sym-2001876"></a>

## base::win::PEImage::GetFirstImportChunk

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image.h, строка 139 · prototype

```
PIMAGE_IMPORT_DESCRIPTOR base::win::PEImage::GetFirstImportChunk() const
```

[Разбор связанной реализации](symbols-2002.md#sym-2001901)

Комментарий исходника

```
Returns the first block of imports.
```

<a id="sym-2001877"></a>

## base::win::PEImage::GetExportDirectory

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image.h, строка 142 · prototype

```
PIMAGE_EXPORT_DIRECTORY base::win::PEImage::GetExportDirectory() const
```

[Разбор связанной реализации](symbols-2002.md#sym-2001902)

Комментарий исходника

```
Returns the exports directory.
```

<a id="sym-2001878"></a>

## base::win::PEImage::GetDebugId

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image.h, строка 157 · prototype

```
bool base::win::PEImage::GetDebugId(LPGUID guid,LPDWORD age,LPCSTR * pdb_filename,size_t * pdb_filename_length) const
```

Комментарий исходника

```
Retrieves the contents of the image's CodeView debug entry, returning true
if such an entry is found and is within a section mapped into the current
process's memory. |guid|, |age|, and |pdb_filename| are each optional and
may be NULL. |pdb_filename_length| is mandatory if |pdb_filename| is not
NULL, as the latter is populated with a direct reference to a string in the
image that is is not guaranteed to be terminated (note: informal
documentation indicates that it should be terminated, but the data is
untrusted). Furthermore, owing to its nature of being a string in the
image, it is only valid while the image is mapped into the process, and the
caller is not responsible for freeing it. |pdb_filename_length| is
populated with the string length of |pdb_filename| (not including a
terminator) and must be used rather than relying on |pdb_filename| being
properly terminated.
```

<a id="sym-2001879"></a>

## base::win::PEImage::GetExportEntry

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image.h, строка 168 · prototype

```
PDWORD base::win::PEImage::GetExportEntry(LPCSTR name) const
```

Комментарий исходника

```
Returns a given export entry.
Use: e = image.GetExportEntry(f);
Pre: 'f' is either a zero terminated string or ordinal
Post: 'e' is a pointer to the export directory entry
that contains 'f's export RVA, or NULL if 'f'
is not exported from this image
```

<a id="sym-2001880"></a>

## base::win::PEImage::GetProcAddress

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image.h, строка 178 · prototype

```
FARPROC base::win::PEImage::GetProcAddress(LPCSTR function_name) const
```

Комментарий исходника

```
Returns the address for a given exported symbol.
Use: p = image.GetProcAddress(f);
Pre: 'f' is either a zero terminated string or ordinal.
Post: if 'f' is a non-forwarded export from image, 'p' is
the exported function. If 'f' is a forwarded export
then p is the special value -1. In this case
RVAToAddr(*GetExportEntry) can be used to resolve
the string that describes the forward.
```

<a id="sym-2001881"></a>

## base::win::PEImage::GetProcOrdinal

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image.h, строка 182 · prototype

```
bool base::win::PEImage::GetProcOrdinal(LPCSTR function_name,WORD * ordinal) const
```

Комментарий исходника

```
Retrieves the ordinal for a given exported symbol.
Returns true if the symbol was found.
```

<a id="sym-2001882"></a>

## base::win::PEImage::EnumSections

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image.h, строка 187 · prototype

```
bool base::win::PEImage::EnumSections(EnumSectionsFunction callback,PVOID cookie) const
```

Комментарий исходника

```
Enumerates PE sections.
cookie is a generic cookie to pass to the callback.
Returns true on success.
```

<a id="sym-2001883"></a>

## base::win::PEImage::EnumExports

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image.h, строка 192 · prototype

```
bool base::win::PEImage::EnumExports(EnumExportsFunction callback,PVOID cookie) const
```

Комментарий исходника

```
Enumerates PE exports.
cookie is a generic cookie to pass to the callback.
Returns true on success.
```

<a id="sym-2001884"></a>

## base::win::PEImage::EnumAllImports

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image.h, строка 199 · prototype

```
bool base::win::PEImage::EnumAllImports(EnumImportsFunction callback,PVOID cookie,LPCSTR target_module_name) const
```

Комментарий исходника

```
Enumerates PE imports.
cookie is a generic cookie to pass to the callback.
Returns true on success.
Use |target_module_name| to ensure the callback is only invoked for the
specified module.
```

<a id="sym-2001885"></a>

## base::win::PEImage::EnumImportChunks

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image.h, строка 208 · prototype

```
bool base::win::PEImage::EnumImportChunks(EnumImportChunksFunction callback,PVOID cookie,LPCSTR target_module_name) const
```

Комментарий исходника

```
Enumerates PE import blocks.
cookie is a generic cookie to pass to the callback.
Returns true on success.
Use |target_module_name| to ensure the callback is only invoked for the
specified module.
```

<a id="sym-2001886"></a>

## base::win::PEImage::EnumOneImportChunk

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image.h, строка 215 · prototype

```
bool base::win::PEImage::EnumOneImportChunk(EnumImportsFunction callback,LPCSTR module_name,PIMAGE_THUNK_DATA name_table,PIMAGE_THUNK_DATA iat,PVOID cookie) const
```

Комментарий исходника

```
Enumerates the imports from a single PE import block.
cookie is a generic cookie to pass to the callback.
Returns true on success.
```

<a id="sym-2001887"></a>

## base::win::PEImage::EnumAllDelayImports

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image.h, строка 227 · prototype

```
bool base::win::PEImage::EnumAllDelayImports(EnumImportsFunction callback,PVOID cookie,LPCSTR target_module_name) const
```

Комментарий исходника

```
Enumerates PE delay imports.
cookie is a generic cookie to pass to the callback.
Returns true on success.
Use |target_module_name| to ensure the callback is only invoked for the
specified module. If this parameter is non-null then all delayloaded
imports are resolved when the target module is found.
```

<a id="sym-2001888"></a>

## base::win::PEImage::EnumDelayImportChunks

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image.h, строка 237 · prototype

```
bool base::win::PEImage::EnumDelayImportChunks(EnumDelayImportChunksFunction callback,PVOID cookie,LPCSTR target_module_name) const
```

Комментарий исходника

```
Enumerates PE delay import blocks.
cookie is a generic cookie to pass to the callback.
Returns true on success.
Use |target_module_name| to ensure the callback is only invoked for the
specified module. If this parameter is non-null then all delayloaded
imports are resolved when the target module is found.
```

<a id="sym-2001889"></a>

## base::win::PEImage::EnumOneDelayImportChunk

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image.h, строка 244 · prototype

```
bool base::win::PEImage::EnumOneDelayImportChunk(EnumImportsFunction callback,PImgDelayDescr delay_descriptor,LPCSTR module_name,PIMAGE_THUNK_DATA name_table,PIMAGE_THUNK_DATA iat,PVOID cookie) const
```

Комментарий исходника

```
Enumerates imports from a single PE delay import block.
cookie is a generic cookie to pass to the callback.
Returns true on success.
```

<a id="sym-2001890"></a>

## base::win::PEImage::EnumRelocs

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image.h, строка 254 · prototype

```
bool base::win::PEImage::EnumRelocs(EnumRelocsFunction callback,PVOID cookie) const
```

Комментарий исходника

```
Enumerates PE relocation entries.
cookie is a generic cookie to pass to the callback.
Returns true on success.
```

<a id="sym-2001891"></a>

## base::win::PEImage::VerifyMagic

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image.h, строка 258 · prototype

```
bool base::win::PEImage::VerifyMagic() const
```

Комментарий исходника

```
Verifies the magic values on the PE file.
Returns true if all values are correct.
```

<a id="sym-2001892"></a>

## base::win::PEImage::RVAToAddr

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image.h, строка 261 · prototype

```
PVOID base::win::PEImage::RVAToAddr(uintptr_t rva) const
```

Комментарий исходника

```
Converts an rva value to the appropriate address.
```

<a id="sym-2001893"></a>

## base::win::PEImage::ImageRVAToOnDiskOffset

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image.h, строка 265 · prototype

```
bool base::win::PEImage::ImageRVAToOnDiskOffset(uintptr_t rva,DWORD * on_disk_offset) const
```

Комментарий исходника

```
Converts an rva value to an offset on disk.
Returns true on success.
```

<a id="sym-2001894"></a>

## base::win::PEImage::ImageAddrToOnDiskOffset

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image.h, строка 269 · prototype

```
bool base::win::PEImage::ImageAddrToOnDiskOffset(LPVOID address,DWORD * on_disk_offset) const
```

Комментарий исходника

```
Converts an address to an offset on disk.
Returns true on success.
```

<a id="sym-2001895"></a>

## base::win::PEImage::GetDataDirectory

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image.h, строка 274 · prototype

```
const IMAGE_DATA_DIRECTORY * base::win::PEImage::GetDataDirectory(UINT directory) const
```

Комментарий исходника

```
Returns a pointer to a data directory, or NULL if |directory| is out of
range.
```

<a id="sym-2001896"></a>

## base::win::PEImageAsData::PEImageAsData

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image.h, строка 283 · function

```
base::win::PEImageAsData::PEImageAsData(HMODULE hModule)
```

AST · строки 283–283

```
283 Инициализирует — : PEImage(hModule)
283 Пустое тело функции.
```

<a id="sym-2001897"></a>

## base::win::PEImageAsData::RVAToAddr

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image.h, строка 285 · prototype

```
PVOID base::win::PEImageAsData::RVAToAddr(uintptr_t rva) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2001898"></a>

## base::win::PEImage::IsOrdinal

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image.h, строка 288 · function

```
bool base::win::PEImage::IsOrdinal(LPCSTR name)
```

AST · строки 288–290

```
289 Возвращает reinterpret_cast<uintptr_t>(name) <= 0xFFFF
```

<a id="sym-2001899"></a>

## base::win::PEImage::ToOrdinal

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image.h, строка 292 · function

```
WORD base::win::PEImage::ToOrdinal(LPCSTR name)
```

AST · строки 292–294

```
293 Возвращает static_cast<WORD>(reinterpret_cast<intptr_t>(name))
```

<a id="sym-2001900"></a>

## base::win::PEImage::module

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image.h, строка 296 · function

```
HMODULE base::win::PEImage::module() const
```

AST · строки 296–298

```
297 Возвращает module_
```

<a id="sym-2001901"></a>

## base::win::PEImage::GetFirstImportChunk

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image.h, строка 300 · function

```
PIMAGE_IMPORT_DESCRIPTOR base::win::PEImage::GetFirstImportChunk() const
```

AST · строки 300–303

```
301 Возвращает reinterpret_cast<PIMAGE_IMPORT_DESCRIPTOR>( GetImageDirectoryEntryAddr(IMAGE_DIRECTORY_ENTRY_IMPORT))
```

<a id="sym-2001902"></a>

## base::win::PEImage::GetExportDirectory

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image.h, строка 305 · function

```
PIMAGE_EXPORT_DIRECTORY base::win::PEImage::GetExportDirectory() const
```

AST · строки 305–308

```
306 Возвращает reinterpret_cast<PIMAGE_EXPORT_DIRECTORY>( GetImageDirectoryEntryAddr(IMAGE_DIRECTORY_ENTRY_EXPORT))
```

<a id="sym-2001903"></a>

## base::win::PeImageReader::PeImageReader

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image_reader.h, строка 44 · prototype

```
base::win::PeImageReader::PeImageReader()
```

Вхождение вызова · строки 44–44

```
44 В теле другой функции вызывается PeImageReader(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2001904"></a>

## base::win::PeImageReader::PeImageReader

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image_reader.h, строка 46 · prototype

```
base::win::PeImageReader::PeImageReader(const PeImageReader &)
```

Явное объявление · строки 46–46

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2001905"></a>

## base::win::PeImageReader::operator =

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image_reader.h, строка 47 · prototype

```
PeImageReader & base::win::PeImageReader::operator =(const PeImageReader &)
```

Явное объявление · строки 47–47

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2001906"></a>

## base::win::PeImageReader::~PeImageReader

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image_reader.h, строка 49 · prototype

```
base::win::PeImageReader::~PeImageReader()
```

Реализация для этой записи пока не установлена.

<a id="sym-2001907"></a>

## base::win::PeImageReader::Initialize

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image_reader.h, строка 52 · prototype

```
bool base::win::PeImageReader::Initialize(const uint8_t * image_data,size_t image_size)
```

Комментарий исходника

```
Returns false if the given data does not appear to be a valid PE image.
```

<a id="sym-2001908"></a>

## base::win::PeImageReader::GetWordSize

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image_reader.h, строка 55 · prototype

```
WordSize base::win::PeImageReader::GetWordSize()
```

Комментарий исходника

```
Returns the machine word size for the image.
```

<a id="sym-2001909"></a>

## base::win::PeImageReader::GetDosHeader

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image_reader.h, строка 57 · prototype

```
const IMAGE_DOS_HEADER * base::win::PeImageReader::GetDosHeader()
```

Реализация для этой записи пока не установлена.

<a id="sym-2001910"></a>

## base::win::PeImageReader::GetCoffFileHeader

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image_reader.h, строка 58 · prototype

```
const IMAGE_FILE_HEADER * base::win::PeImageReader::GetCoffFileHeader()
```

Реализация для этой записи пока не установлена.

<a id="sym-2001911"></a>

## base::win::PeImageReader::GetOptionalHeaderData

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image_reader.h, строка 61 · prototype

```
const uint8_t * base::win::PeImageReader::GetOptionalHeaderData(size_t * optional_data_size)
```

Комментарий исходника

```
Returns a pointer to the optional header and its size.
```

<a id="sym-2001912"></a>

## base::win::PeImageReader::GetNumberOfSections

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image_reader.h, строка 62 · prototype

```
size_t base::win::PeImageReader::GetNumberOfSections()
```

Реализация для этой записи пока не установлена.

<a id="sym-2001913"></a>

## base::win::PeImageReader::GetSectionHeaderAt

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image_reader.h, строка 63 · prototype

```
const IMAGE_SECTION_HEADER * base::win::PeImageReader::GetSectionHeaderAt(size_t index)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001914"></a>

## base::win::PeImageReader::GetExportSection

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image_reader.h, строка 67 · prototype

```
const uint8_t * base::win::PeImageReader::GetExportSection(size_t * section_size)
```

Комментарий исходника

```
Returns a pointer to the image's export data (.edata) section and its size,
or nullptr if the section is not present.
```

<a id="sym-2001915"></a>

## base::win::PeImageReader::GetNumberOfDebugEntries

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image_reader.h, строка 69 · prototype

```
size_t base::win::PeImageReader::GetNumberOfDebugEntries()
```

Реализация для этой записи пока не установлена.

<a id="sym-2001916"></a>

## base::win::PeImageReader::GetDebugEntry

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image_reader.h, строка 70 · prototype

```
const IMAGE_DEBUG_DIRECTORY * base::win::PeImageReader::GetDebugEntry(size_t index,const uint8_t ** raw_data,size_t * raw_data_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001917"></a>

## base::win::PeImageReader::EnumCertificates

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image_reader.h, строка 79 · prototype

```
bool base::win::PeImageReader::EnumCertificates(EnumCertificatesCallback callback,void * context)
```

Комментарий исходника

```
Invokes |callback| once per attribute certificate entry. |context| is a
caller-specific value that is passed to |callback|. Returns true if all
certificate entries are visited (even if there are no such entries) and
|callback| returns true for each. Conversely, returns |false| if |callback|
returns false or if the image is malformed in any way.
```

<a id="sym-2001918"></a>

## base::win::PeImageReader::GetSizeOfImage

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image_reader.h, строка 82 · prototype

```
DWORD base::win::PeImageReader::GetSizeOfImage()
```

Комментарий исходника

```
Returns the size of the image file.
```

<a id="sym-2001919"></a>

## base::win::PeImageReader::OptionalHeader::~OptionalHeader

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image_reader.h, строка 97 · prototype

```
base::win::PeImageReader::OptionalHeader::~OptionalHeader()
```

Явное объявление · строки 97–97

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2001920"></a>

## base::win::PeImageReader::OptionalHeader::GetWordSize

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image_reader.h, строка 99 · prototype

```
WordSize base::win::PeImageReader::OptionalHeader::GetWordSize()
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2001921"></a>

## base::win::PeImageReader::OptionalHeader::GetDataDirectoryOffset

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image_reader.h, строка 103 · prototype

```
size_t base::win::PeImageReader::OptionalHeader::GetDataDirectoryOffset()
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2001922"></a>

## base::win::PeImageReader::OptionalHeader::GetDataDirectorySize

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image_reader.h, строка 106 · prototype

```
DWORD base::win::PeImageReader::OptionalHeader::GetDataDirectorySize()
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2001923"></a>

## base::win::PeImageReader::OptionalHeader::GetDataDirectoryEntries

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image_reader.h, строка 109 · prototype

```
const IMAGE_DATA_DIRECTORY * base::win::PeImageReader::OptionalHeader::GetDataDirectoryEntries()
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2001924"></a>

## base::win::PeImageReader::OptionalHeader::GetSizeOfImage

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image_reader.h, строка 112 · prototype

```
DWORD base::win::PeImageReader::OptionalHeader::GetSizeOfImage()
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2001925"></a>

## base::win::PeImageReader::Clear

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image_reader.h, строка 118 · prototype

```
void base::win::PeImageReader::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-2001926"></a>

## base::win::PeImageReader::ValidateDosHeader

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image_reader.h, строка 119 · prototype

```
bool base::win::PeImageReader::ValidateDosHeader()
```

Реализация для этой записи пока не установлена.

<a id="sym-2001927"></a>

## base::win::PeImageReader::ValidatePeSignature

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image_reader.h, строка 120 · prototype

```
bool base::win::PeImageReader::ValidatePeSignature()
```

Реализация для этой записи пока не установлена.

<a id="sym-2001928"></a>

## base::win::PeImageReader::ValidateCoffFileHeader

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image_reader.h, строка 121 · prototype

```
bool base::win::PeImageReader::ValidateCoffFileHeader()
```

Реализация для этой записи пока не установлена.

<a id="sym-2001929"></a>

## base::win::PeImageReader::ValidateOptionalHeader

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image_reader.h, строка 122 · prototype

```
bool base::win::PeImageReader::ValidateOptionalHeader()
```

Реализация для этой записи пока не установлена.

<a id="sym-2001930"></a>

## base::win::PeImageReader::ValidateSectionHeaders

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image_reader.h, строка 123 · prototype

```
bool base::win::PeImageReader::ValidateSectionHeaders()
```

Реализация для этой записи пока не установлена.

<a id="sym-2001931"></a>

## base::win::PeImageReader::GetOptionalHeaderStart

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image_reader.h, строка 126 · prototype

```
const uint8_t * base::win::PeImageReader::GetOptionalHeaderStart()
```

Комментарий исходника

```
Return a pointer to the first byte of the image's optional header.
```

<a id="sym-2001932"></a>

## base::win::PeImageReader::GetOptionalHeaderSize

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image_reader.h, строка 127 · prototype

```
size_t base::win::PeImageReader::GetOptionalHeaderSize()
```

Реализация для этой записи пока не установлена.

<a id="sym-2001933"></a>

## base::win::PeImageReader::GetDataDirectoryEntryAt

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image_reader.h, строка 131 · prototype

```
const IMAGE_DATA_DIRECTORY * base::win::PeImageReader::GetDataDirectoryEntryAt(size_t index)
```

Комментарий исходника

```
Returns the desired directory entry, or nullptr if |index| is out of
bounds.
```

<a id="sym-2001934"></a>

## base::win::PeImageReader::FindSectionFromRva

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image_reader.h, строка 136 · prototype

```
const IMAGE_SECTION_HEADER * base::win::PeImageReader::FindSectionFromRva(uint32_t relative_address)
```

Комментарий исходника

```
Returns the header for the section that contains the given address, or
nullptr if the address is out of bounds or the image does not contain the
section.
```

<a id="sym-2001935"></a>

## base::win::PeImageReader::GetImageData

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image_reader.h, строка 140 · prototype

```
const uint8_t * base::win::PeImageReader::GetImageData(size_t index,size_t * data_length)
```

Комментарий исходника

```
Returns a pointer to the |data_length| bytes referenced by the |index|'th
data directory entry.
```

<a id="sym-2001936"></a>

## base::win::PeImageReader::GetStructureAt

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image_reader.h, строка 147 · function

```
bool base::win::PeImageReader::GetStructureAt(size_t offset,const T ** structure)
```

AST · строки 147–149

```
148 Возвращает GetStructureAt(offset, sizeof(**structure), structure)
```

<a id="sym-2001937"></a>

## base::win::PeImageReader::GetStructureAt

Source/ThirdParty/WebRTC/5414/Include/base/win/pe_image_reader.h, строка 156 · function

```
bool base::win::PeImageReader::GetStructureAt(size_t offset,size_t structure_size,const T ** structure)
```

AST · строки 156–165

```
159 Если (offset > image_size_)
160   Возвращает false
161 Если (structure_size > image_size_ - offset)
162   Возвращает false
163 Записывает в *structure значение reinterpret_cast<const T*>(image_data_ + offset)
164 Возвращает true
```

<a id="sym-2001938"></a>

## base::win::internal::ToCString

Source/ThirdParty/WebRTC/5414/Include/base/win/post_async_results.h, строка 29 · function

```
const char * base::win::internal::ToCString(AsyncStatus async_status)
```

AST · строки 29–43

```
30 Выбор ветви — switch (async_status)
31   Ветка AsyncStatus::Started
32     Возвращает "AsyncStatus::Started"
33   Ветка AsyncStatus::Completed
34     Возвращает "AsyncStatus::Completed"
35   Ветка AsyncStatus::Canceled
36     Возвращает "AsyncStatus::Canceled"
37   Ветка AsyncStatus::Error
38     Возвращает "AsyncStatus::Error"
41 Вызывает NOTREACHED()
42 Возвращает ""
```

<a id="sym-2001939"></a>

## base::win::internal::GetAsyncResultsT

Source/ThirdParty/WebRTC/5414/Include/base/win/post_async_results.h, строка 70 · function

```
HRESULT base::win::internal::GetAsyncResultsT(IAsyncOperationT<T> * async_operation,AsyncStatus async_status,AsyncResultsT<T> * results)
```

AST · строки 70–97

```
73 Если (async_status == AsyncStatus::Completed)
78   Объявляет — HRESULT hr = async_operation->GetResults(&(*results));
79   Если (FAILED(hr))
80     Записывает в *results значение AsyncResultsT<T>{}
81   Возвращает hr
84 Записывает в *results значение AsyncResultsT<T>{}
85 Объявляет — Microsoft::WRL::ComPtr<ABI::Windows::Foundation::IAsyncInfo> async_info;
86 Объявляет — HRESULT hr = async_operation->QueryInterface(IID_PPV_ARGS(&async_info));
87 Если (FAILED(hr))
88   Возвращает hr
90 Объявляет — HRESULT operation_hr;
91 Записывает в hr значение async_info->get_ErrorCode(&operation_hr)
92 Если (FAILED(hr))
93   Возвращает hr
95 Вызывает DCHECK(FAILED(operation_hr))
96 Возвращает operation_hr
```

<a id="sym-2001940"></a>

## base::win::internal::PostAsyncOperationCompletedHandler

Source/ThirdParty/WebRTC/5414/Include/base/win/post_async_results.h, строка 110 · function

```
HRESULT base::win::internal::PostAsyncOperationCompletedHandler(IAsyncOperationT<T> * async_operation,IAsyncOperationCompletedHandlerT<T> completed_handler)
```

AST с фрагментами · строки 110–152

```
113 Операция — using AsyncResult = std::pair<Microsoft::WRL::ComPtr<IAsyncOperationT<T>>, AsyncStatus>;
116 Объявляет — auto internal_completed_handler = base::BindOnce([](IAsyncOperationT<T>* async_operation, AsyncStatus async_status) -> AsyncResult { // Posting the results to the TaskRunner is required, since this // CompletedHandler might be invoked on an arbitrary thread however // the raw |async_operation| pointer is only guaranteed to be valid // for the lifetime of this call, so to ensure it is still valid // through the lifetime of the call to the |completed_handler| we // capture it in an appropriate ref-counted pointer. return std::make_pair(async_operation, async_status); }) .Then(base::BindPostTask( base::SequencedTaskRunnerHandle::Get(), base::BindOnce( [](IAsyncOperationCompletedHandlerT<T> completed_handler, AsyncResult async_result) { std::move(completed_handler) .Run(async_result.first.Get(), async_result.second); }, std::move(completed_handler))));
137 Операция — using CompletedHandler = Microsoft::WRL::Implements< Microsoft::WRL::RuntimeClassFlags<Microsoft::WRL::ClassicCom>, ABI::Windows::Foundation::IAsyncOperationCompletedHandler<T>, Microsoft::WRL::FtmBase>;
142 Возвращает async_operation->put_Completed( Microsoft::WRL::Callback<CompletedHandler>( [internal_completed_handler(std::move(internal_completed_handler))]( IAsyncOperationT<T>* async_operation, AsyncStatus async_status) mutable { std::move(internal_completed_handler) .Run(async_operation, async_status); return S_OK; }) .Get())
```

<a id="sym-2001941"></a>

## base::win::internal::PostAsyncOperationCompletedHandler::__anon3d3622760102

Source/ThirdParty/WebRTC/5414/Include/base/win/post_async_results.h, строка 118 · function

```
AsyncResult base::win::internal::PostAsyncOperationCompletedHandler::__anon3d3622760102(IAsyncOperationT<T>* async_operation, AsyncStatus async_status)
```

Лямбда AST · строки 118–126

```
117 Захват лямбды — []
125 Возвращает std::make_pair(async_operation, async_status)
```

<a id="sym-2001942"></a>

## base::win::internal::PostAsyncOperationCompletedHandler::__anon3d3622760202

Source/ThirdParty/WebRTC/5414/Include/base/win/post_async_results.h, строка 131 · function

```
base::win::internal::PostAsyncOperationCompletedHandler::__anon3d3622760202(IAsyncOperationCompletedHandlerT<T> completed_handler, AsyncResult async_result)
```

Лямбда AST · строки 131–134

```
130 Захват лямбды — []
132 Вызывает std::move(completed_handler) .Run(async_result.first.Get(), async_result.second)
```

<a id="sym-2001943"></a>

## base::win::internal::PostAsyncOperationCompletedHandler::__anon3d3622760302

Source/ThirdParty/WebRTC/5414/Include/base/win/post_async_results.h, строка 146 · function

```
base::win::internal::PostAsyncOperationCompletedHandler::__anon3d3622760302( IAsyncOperationT<T>* async_operation, AsyncStatus async_status)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-2001943)

<a id="sym-2001944"></a>

## base::win::PostAsyncHandlers

Source/ThirdParty/WebRTC/5414/Include/base/win/post_async_results.h, строка 168 · function

```
HRESULT base::win::PostAsyncHandlers(internal::IAsyncOperationT<T> * async_operation,base::OnceCallback<void (internal::AsyncResultsT<T>)> success_callback)
```

AST · строки 168–185

```
171 Возвращает internal::PostAsyncOperationCompletedHandler( async_operation, base::BindOnce( [](base::OnceCallback<void(internal::AsyncResultsT<T>)> success_callback, internal::IAsyncOperationT<T>* async_operation, AsyncStatus async_status) { internal::AsyncResultsT<T> results; HRESULT hr = internal::GetAsyncResultsT(async_operation, async_status, &results); if (SUCCEEDED(hr)) std::move(success_callback).Run(results); }, std::move(success_callback)))
```

<a id="sym-2001945"></a>

## base::win::PostAsyncHandlers::__anon3d3622760402

Source/ThirdParty/WebRTC/5414/Include/base/win/post_async_results.h, строка 177 · function

```
base::win::PostAsyncHandlers::__anon3d3622760402(base::OnceCallback<void(internal::AsyncResultsT<T>)> success_callback, internal::IAsyncOperationT<T>* async_operation, AsyncStatus async_status)
```

Лямбда AST · строки 177–183

```
174 Захват лямбды — []
178 Объявляет — internal::AsyncResultsT<T> results;
179 Объявляет — HRESULT hr = internal::GetAsyncResultsT(async_operation, async_status, &results);
181 Если (SUCCEEDED(hr))
182   Вызывает std::move(success_callback).Run(results)
```

<a id="sym-2001946"></a>

## base::win::PostAsyncHandlers

Source/ThirdParty/WebRTC/5414/Include/base/win/post_async_results.h, строка 199 · function

```
HRESULT base::win::PostAsyncHandlers(internal::IAsyncOperationT<T> * async_operation,base::OnceCallback<void (internal::AsyncResultsT<T>)> success_callback,base::OnceCallback<void ()> failure_callback)
```

AST · строки 199–220

```
203 Возвращает internal::PostAsyncOperationCompletedHandler( async_operation, base::BindOnce( [](base::OnceCallback<void(internal::AsyncResultsT<T>)> success_callback, base::OnceCallback<void()> failure_callback, internal::IAsyncOperationT<T>* async_operation, AsyncStatus async_status) { internal::AsyncResultsT<T> results; HRESULT hr = internal::GetAsyncResultsT(async_operation, async_status, &results); if (SUCCEEDED(hr)) std::move(success_callback).Run(results); else std::move(failure_callback).Run(); }, std::move(success_callback), std::move(failure_callback)))
```

<a id="sym-2001947"></a>

## base::win::PostAsyncHandlers::__anon3d3622760502

Source/ThirdParty/WebRTC/5414/Include/base/win/post_async_results.h, строка 210 · function

```
base::win::PostAsyncHandlers::__anon3d3622760502(base::OnceCallback<void(internal::AsyncResultsT<T>)> success_callback, base::OnceCallback<void()> failure_callback, internal::IAsyncOperationT<T>* async_operation, AsyncStatus async_status)
```

Лямбда AST · строки 210–218

```
206 Захват лямбды — []
211 Объявляет — internal::AsyncResultsT<T> results;
212 Объявляет — HRESULT hr = internal::GetAsyncResultsT(async_operation, async_status, &results);
214 Если (SUCCEEDED(hr))
215   Вызывает std::move(success_callback).Run(results)
216 Иначе
217   Вызывает std::move(failure_callback).Run()
```

<a id="sym-2001948"></a>

## base::win::PostAsyncHandlers

Source/ThirdParty/WebRTC/5414/Include/base/win/post_async_results.h, строка 234 · function

```
HRESULT base::win::PostAsyncHandlers(internal::IAsyncOperationT<T> * async_operation,base::OnceCallback<void (internal::AsyncResultsT<T>)> success_callback,base::OnceCallback<void (HRESULT)> failure_callback)
```

AST · строки 234–255

```
238 Возвращает internal::PostAsyncOperationCompletedHandler( async_operation, base::BindOnce( [](base::OnceCallback<void(internal::AsyncResultsT<T>)> success_callback, base::OnceCallback<void(HRESULT)> failure_callback, internal::IAsyncOperationT<T>* async_operation, AsyncStatus async_status) { internal::AsyncResultsT<T> results; HRESULT hr = internal::GetAsyncResultsT(async_operation, async_status, &results); if (SUCCEEDED(hr)) std::move(success_callback).Run(results); else std::move(failure_callback).Run(hr); }, std::move(success_callback), std::move(failure_callback)))
```

<a id="sym-2001949"></a>

## base::win::PostAsyncHandlers::__anon3d3622760602

Source/ThirdParty/WebRTC/5414/Include/base/win/post_async_results.h, строка 245 · function

```
base::win::PostAsyncHandlers::__anon3d3622760602(base::OnceCallback<void(internal::AsyncResultsT<T>)> success_callback, base::OnceCallback<void(HRESULT)> failure_callback, internal::IAsyncOperationT<T>* async_operation, AsyncStatus async_status)
```

Лямбда AST · строки 245–253

```
241 Захват лямбды — []
246 Объявляет — internal::AsyncResultsT<T> results;
247 Объявляет — HRESULT hr = internal::GetAsyncResultsT(async_operation, async_status, &results);
249 Если (SUCCEEDED(hr))
250   Вызывает std::move(success_callback).Run(results)
251 Иначе
252   Вызывает std::move(failure_callback).Run(hr)
```

<a id="sym-2001950"></a>

## base::win::PostAsyncHandlers

Source/ThirdParty/WebRTC/5414/Include/base/win/post_async_results.h, строка 275 · function

```
HRESULT base::win::PostAsyncHandlers(internal::IAsyncOperationT<T> * async_operation,base::OnceCallback<void (internal::AsyncResultsT<T>)> success_callback,base::OnceCallback<void (HRESULT,internal::AsyncResultsT<T>)> failure_callback)
```

AST · строки 275–301

```
280 Возвращает internal::PostAsyncOperationCompletedHandler( async_operation, base::BindOnce( [](base::OnceCallback<void(internal::AsyncResultsT<T>)> success_callback, base::OnceCallback<void(HRESULT, internal::AsyncResultsT<T>)> failure_callback, internal::IAsyncOperationT<T>* async_operation, AsyncStatus async_status) { internal::AsyncResultsT<T> results; HRESULT hr = internal::GetAsyncResultsT( async_operation, async_status == AsyncStatus::Error ? AsyncStatus::Completed : async_status, &results); if (SUCCEEDED(hr) && async_status == AsyncStatus::Completed) std::move(success_callback).Run(results); else std::move(failure_callback).Run(hr, results); }, std::move(success_callback), std::move(failure_callback)))
```

<a id="sym-2001951"></a>

## base::win::PostAsyncHandlers::__anon3d3622760702

Source/ThirdParty/WebRTC/5414/Include/base/win/post_async_results.h, строка 288 · function

```
base::win::PostAsyncHandlers::__anon3d3622760702(base::OnceCallback<void(internal::AsyncResultsT<T>)> success_callback, base::OnceCallback<void(HRESULT, internal::AsyncResultsT<T>)> failure_callback, internal::IAsyncOperationT<T>* async_operation, AsyncStatus async_status)
```

Лямбда AST · строки 288–299

```
283 Захват лямбды — []
289 Объявляет — internal::AsyncResultsT<T> results;
290 Объявляет — HRESULT hr = internal::GetAsyncResultsT( async_operation, async_status == AsyncStatus::Error ? AsyncStatus::Completed : async_status, &results);
295 Если (SUCCEEDED(hr) && async_status == AsyncStatus::Completed)
296   Вызывает std::move(success_callback).Run(results)
297 Иначе
298   Вызывает std::move(failure_callback).Run(hr, results)
```

<a id="sym-2001952"></a>

## base::win::PostAsyncResults

Source/ThirdParty/WebRTC/5414/Include/base/win/post_async_results.h, строка 316 · function

```
HRESULT base::win::PostAsyncResults(Microsoft::WRL::ComPtr<internal::IAsyncOperationT<T>> async_operation,base::OnceCallback<void (internal::AsyncResultsT<T>)> callback)
```

AST · строки 316–343

```
319 Возвращает internal::PostAsyncOperationCompletedHandler( async_operation.Get(), base::BindOnce( [](Microsoft::WRL::ComPtr<internal::IAsyncOperationT<T>> original_async_operation, base::OnceCallback<void(internal::AsyncResultsT<T>)> callback, internal::IAsyncOperationT<T>* async_operation, AsyncStatus async_status) { DCHECK(original_async_operation.Get() == async_operation); if (async_status != AsyncStatus::Completed) { VLOG(2) << "Got unexpected AsyncStatus: " << internal::ToCString(async_status); } internal::AsyncResultsT<T> results; HRESULT hr = internal::GetAsyncResultsT(async_operation, async_status, &results); if (FAILED(hr)) { VLOG(2) << "GetAsyncResultsT failed: " << logging::SystemErrorCodeToString(hr); } std::move(callback).Run(results); }, async_operation, std::move(callback)))
```

<a id="sym-2001953"></a>

## base::win::PostAsyncResults::__anon3d3622760802

Source/ThirdParty/WebRTC/5414/Include/base/win/post_async_results.h, строка 326 · function

```
base::win::PostAsyncResults::__anon3d3622760802(Microsoft::WRL::ComPtr<internal::IAsyncOperationT<T>> original_async_operation, base::OnceCallback<void(internal::AsyncResultsT<T>)> callback, internal::IAsyncOperationT<T>* async_operation, AsyncStatus async_status)
```

Лямбда AST · строки 326–341

```
322 Захват лямбды — []
327 Вызывает DCHECK(original_async_operation.Get() == async_operation)
328 Если (async_status != AsyncStatus::Completed)
329   Операция — VLOG(2) << "Got unexpected AsyncStatus: " << internal::ToCString(async_status)
333 Объявляет — internal::AsyncResultsT<T> results;
334 Объявляет — HRESULT hr = internal::GetAsyncResultsT(async_operation, async_status, &results);
336 Если (FAILED(hr))
337   Операция — VLOG(2) << "GetAsyncResultsT failed: " << logging::SystemErrorCodeToString(hr)
340 Вызывает std::move(callback).Run(results)
```

<a id="sym-2001954"></a>

## base::win::RegisterInvalidParamHandler

Source/ThirdParty/WebRTC/5414/Include/base/win/process_startup_helper.h, строка 18 · prototype

```
BASE_EXPORT void base::win::RegisterInvalidParamHandler()
```

Комментарий исходника

```
Register the invalid param handler and pure call handler to be able to
notify breakpad when it happens.
```

<a id="sym-2001955"></a>

## base::win::SetupCRT

Source/ThirdParty/WebRTC/5414/Include/base/win/process_startup_helper.h, строка 21 · prototype

```
BASE_EXPORT void base::win::SetupCRT(const CommandLine & command_line)
```

Комментарий исходника

```
Sets up the CRT's debugging macros to output to stdout.
```

<a id="sym-2001956"></a>

## base::win::Reference::Reference

Source/ThirdParty/WebRTC/5414/Include/base/win/reference.h, строка 28 · function

```
base::win::Reference::Reference(const AbiT & value)
```

AST · строки 28–28

```
28 Инициализирует — : value_(value)
28 Пустое тело функции.
```

<a id="sym-2001957"></a>

## base::win::Reference::Reference

Source/ThirdParty/WebRTC/5414/Include/base/win/reference.h, строка 29 · function

```
base::win::Reference::Reference(AbiT && value)
```

AST · строки 29–29

```
29 Инициализирует — : value_(std::move(value))
29 Пустое тело функции.
```

<a id="sym-2001958"></a>

## base::win::Reference::Reference

Source/ThirdParty/WebRTC/5414/Include/base/win/reference.h, строка 31 · prototype

```
base::win::Reference::Reference(const Reference &)
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2001959"></a>

## base::win::Reference::operator =

Source/ThirdParty/WebRTC/5414/Include/base/win/reference.h, строка 32 · prototype

```
Reference & base::win::Reference::operator =(const Reference &)
```

Явное объявление · строки 32–32

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2001960"></a>

## base::win::Reference::get_Value

Source/ThirdParty/WebRTC/5414/Include/base/win/reference.h, строка 35 · function

```
IFACEMETHODIMP base::win::Reference::get_Value(AbiT * value)
```

AST · строки 35–38

```
36 Записывает в *value значение value_
37 Возвращает S_OK
```

<a id="sym-2001961"></a>

## base::win::Reference::~Reference

Source/ThirdParty/WebRTC/5414/Include/base/win/reference.h, строка 41 · prototype

```
base::win::Reference::~Reference()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2001962"></a>

## base::win::RegKey::RegKey

Source/ThirdParty/WebRTC/5414/Include/base/win/registry.h, строка 35 · prototype

```
base::win::RegKey::RegKey()
```

Вхождение вызова · строки 35–35

```
35 В теле другой функции вызывается RegKey(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2001963"></a>

## base::win::RegKey::RegKey

Source/ThirdParty/WebRTC/5414/Include/base/win/registry.h, строка 36 · prototype

```
base::win::RegKey::RegKey(HKEY key)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001964"></a>

## base::win::RegKey::RegKey

Source/ThirdParty/WebRTC/5414/Include/base/win/registry.h, строка 37 · prototype

```
base::win::RegKey::RegKey(HKEY rootkey,const wchar_t * subkey,REGSAM access)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001965"></a>

## base::win::RegKey::RegKey

Source/ThirdParty/WebRTC/5414/Include/base/win/registry.h, строка 38 · prototype

```
base::win::RegKey::RegKey(RegKey && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001966"></a>

## base::win::RegKey::operator =

Source/ThirdParty/WebRTC/5414/Include/base/win/registry.h, строка 39 · prototype

```
RegKey & base::win::RegKey::operator =(RegKey && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001967"></a>

## base::win::RegKey::RegKey

Source/ThirdParty/WebRTC/5414/Include/base/win/registry.h, строка 41 · prototype

```
base::win::RegKey::RegKey(const RegKey &)
```

Явное объявление · строки 41–41

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2001968"></a>

## base::win::RegKey::operator =

Source/ThirdParty/WebRTC/5414/Include/base/win/registry.h, строка 42 · prototype

```
RegKey & base::win::RegKey::operator =(const RegKey &)
```

Явное объявление · строки 42–42

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2001969"></a>

## base::win::RegKey::~RegKey

Source/ThirdParty/WebRTC/5414/Include/base/win/registry.h, строка 44 · prototype

```
base::win::RegKey::~RegKey()
```

Реализация для этой записи пока не установлена.

<a id="sym-2001970"></a>

## base::win::RegKey::Create

Source/ThirdParty/WebRTC/5414/Include/base/win/registry.h, строка 46 · prototype

```
LONG base::win::RegKey::Create(HKEY rootkey,const wchar_t * subkey,REGSAM access)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001971"></a>

## base::win::RegKey::CreateWithDisposition

Source/ThirdParty/WebRTC/5414/Include/base/win/registry.h, строка 48 · prototype

```
LONG base::win::RegKey::CreateWithDisposition(HKEY rootkey,const wchar_t * subkey,DWORD * disposition,REGSAM access)
```

Реализация для этой записи пока не установлена.

<a id="sym-2001972"></a>

## base::win::RegKey::CreateKey

Source/ThirdParty/WebRTC/5414/Include/base/win/registry.h, строка 54 · prototype

```
LONG base::win::RegKey::CreateKey(const wchar_t * name,REGSAM access)
```

Комментарий исходника

```
Creates a subkey or open it if it already exists.
```

<a id="sym-2001973"></a>

## base::win::RegKey::Open

Source/ThirdParty/WebRTC/5414/Include/base/win/registry.h, строка 57 · prototype

```
LONG base::win::RegKey::Open(HKEY rootkey,const wchar_t * subkey,REGSAM access)
```

Комментарий исходника

```
Opens an existing reg key.
```

<a id="sym-2001974"></a>

## base::win::RegKey::OpenKey

Source/ThirdParty/WebRTC/5414/Include/base/win/registry.h, строка 60 · prototype

```
LONG base::win::RegKey::OpenKey(const wchar_t * relative_key_name,REGSAM access)
```

Комментарий исходника

```
Opens an existing reg key, given the relative key name.
```

<a id="sym-2001975"></a>

## base::win::RegKey::Close

Source/ThirdParty/WebRTC/5414/Include/base/win/registry.h, строка 63 · prototype

```
void base::win::RegKey::Close()
```

Комментарий исходника

```
Closes this reg key.
```

<a id="sym-2001976"></a>

## base::win::RegKey::Set

Source/ThirdParty/WebRTC/5414/Include/base/win/registry.h, строка 66 · prototype

```
void base::win::RegKey::Set(HKEY key)
```

Комментарий исходника

```
Replaces the handle of the registry key and takes ownership of the handle.
```

<a id="sym-2001977"></a>

## base::win::RegKey::Take

Source/ThirdParty/WebRTC/5414/Include/base/win/registry.h, строка 69 · prototype

```
HKEY base::win::RegKey::Take()
```

Комментарий исходника

```
Transfers ownership away from this object.
```

<a id="sym-2001978"></a>

## base::win::RegKey::HasValue

Source/ThirdParty/WebRTC/5414/Include/base/win/registry.h, строка 73 · prototype

```
bool base::win::RegKey::HasValue(const wchar_t * value_name) const
```

Комментарий исходника

```
Returns false if this key does not have the specified value, or if an error
occurrs while attempting to access it.
```

<a id="sym-2001979"></a>

## base::win::RegKey::GetValueCount

Source/ThirdParty/WebRTC/5414/Include/base/win/registry.h, строка 77 · prototype

```
DWORD base::win::RegKey::GetValueCount() const
```

Комментарий исходника

```
Returns the number of values for this key, or 0 if the number cannot be
determined.
```

<a id="sym-2001980"></a>

## base::win::RegKey::GetLastWriteTime

Source/ThirdParty/WebRTC/5414/Include/base/win/registry.h, строка 80 · prototype

```
FILETIME base::win::RegKey::GetLastWriteTime() const
```

Комментарий исходника

```
Returns the last write time or 0 on failure.
```

<a id="sym-2001981"></a>

## base::win::RegKey::GetValueNameAt

Source/ThirdParty/WebRTC/5414/Include/base/win/registry.h, строка 83 · prototype

```
LONG base::win::RegKey::GetValueNameAt(DWORD index,std::wstring * name) const
```

Комментарий исходника

```
Determines the nth value's name.
```

<a id="sym-2001982"></a>

## base::win::RegKey::Valid

Source/ThirdParty/WebRTC/5414/Include/base/win/registry.h, строка 86 · function

```
bool base::win::RegKey::Valid() const
```

Результат определяет оператор != для левого операнда key_ и правого операнда nullptr.

AST · строки 86–86

```
86 Возвращает key_ != nullptr
```

<a id="sym-2001983"></a>

## base::win::RegKey::DeleteKey

Source/ThirdParty/WebRTC/5414/Include/base/win/registry.h, строка 90 · prototype

```
LONG base::win::RegKey::DeleteKey(const wchar_t * name)
```

Комментарий исходника

```
Kills a key and everything that lives below it; please be careful when
using it.
```

<a id="sym-2001984"></a>

## base::win::RegKey::DeleteEmptyKey

Source/ThirdParty/WebRTC/5414/Include/base/win/registry.h, строка 94 · prototype

```
LONG base::win::RegKey::DeleteEmptyKey(const wchar_t * name)
```

Комментарий исходника

```
Deletes an empty subkey.  If the subkey has subkeys or values then this
will fail.
```

<a id="sym-2001985"></a>

## base::win::RegKey::DeleteValue

Source/ThirdParty/WebRTC/5414/Include/base/win/registry.h, строка 97 · prototype

```
LONG base::win::RegKey::DeleteValue(const wchar_t * name)
```

Комментарий исходника

```
Deletes a single value within the key.
```

<a id="sym-2001986"></a>

## base::win::RegKey::ReadValueDW

Source/ThirdParty/WebRTC/5414/Include/base/win/registry.h, строка 103 · prototype

```
LONG base::win::RegKey::ReadValueDW(const wchar_t * name,DWORD * out_value) const
```

Комментарий исходника

```
Reads a REG_DWORD (uint32_t) into |out_value|. If |name| is null or empty,
reads the key's default value, if any.
```

<a id="sym-2001987"></a>

## base::win::RegKey::ReadInt64

Source/ThirdParty/WebRTC/5414/Include/base/win/registry.h, строка 107 · prototype

```
LONG base::win::RegKey::ReadInt64(const wchar_t * name,int64_t * out_value) const
```

Комментарий исходника

```
Reads a REG_QWORD (int64_t) into |out_value|. If |name| is null or empty,
reads the key's default value, if any.
```

<a id="sym-2001988"></a>

## base::win::RegKey::ReadValue

Source/ThirdParty/WebRTC/5414/Include/base/win/registry.h, строка 111 · prototype

```
LONG base::win::RegKey::ReadValue(const wchar_t * name,std::wstring * out_value) const
```

Комментарий исходника

```
Reads a string into |out_value|. If |name| is null or empty, reads
the key's default value, if any.
```

<a id="sym-2001989"></a>

## base::win::RegKey::ReadValues

Source/ThirdParty/WebRTC/5414/Include/base/win/registry.h, строка 116 · prototype

```
LONG base::win::RegKey::ReadValues(const wchar_t * name,std::vector<std::wstring> * values)
```

Комментарий исходника

```
Reads a REG_MULTI_SZ registry field into a vector of strings. Clears
|values| initially and adds further strings to the list. Returns
ERROR_CANTREAD if type is not REG_MULTI_SZ.
```

<a id="sym-2001990"></a>

## base::win::RegKey::ReadValue

Source/ThirdParty/WebRTC/5414/Include/base/win/registry.h, строка 120 · prototype

```
LONG base::win::RegKey::ReadValue(const wchar_t * name,void * data,DWORD * dsize,DWORD * dtype) const
```

Комментарий исходника

```
Reads raw data into |data|. If |name| is null or empty, reads the key's
default value, if any.
```

<a id="sym-2001991"></a>

## base::win::RegKey::WriteValue

Source/ThirdParty/WebRTC/5414/Include/base/win/registry.h, строка 128 · prototype

```
LONG base::win::RegKey::WriteValue(const wchar_t * name,DWORD in_value)
```

Комментарий исходника

```
Sets an int32_t value.
```

<a id="sym-2001992"></a>

## base::win::RegKey::WriteValue

Source/ThirdParty/WebRTC/5414/Include/base/win/registry.h, строка 131 · prototype

```
LONG base::win::RegKey::WriteValue(const wchar_t * name,const wchar_t * in_value)
```

Комментарий исходника

```
Sets a string value.
```

<a id="sym-2001993"></a>

## base::win::RegKey::WriteValue

Source/ThirdParty/WebRTC/5414/Include/base/win/registry.h, строка 134 · prototype

```
LONG base::win::RegKey::WriteValue(const wchar_t * name,const void * data,DWORD dsize,DWORD dtype)
```

Комментарий исходника

```
Sets raw data, including type.
```

<a id="sym-2001994"></a>

## base::win::RegKey::StartWatching

Source/ThirdParty/WebRTC/5414/Include/base/win/registry.h, строка 144 · prototype

```
bool base::win::RegKey::StartWatching(ChangeCallback callback)
```

Комментарий исходника

```
Starts watching the key to see if any of its values have changed.
The key must have been opened with the KEY_NOTIFY access privilege.
Returns true on success.
To stop watching, delete this RegKey object. To continue watching the
object after the callback is invoked, call StartWatching again.
```

<a id="sym-2001995"></a>

## base::win::RegKey::Handle

Source/ThirdParty/WebRTC/5414/Include/base/win/registry.h, строка 146 · function

```
HKEY base::win::RegKey::Handle() const
```

AST · строки 146–146

```
146 Возвращает key_
```

<a id="sym-2001996"></a>

## base::win::RegKey::RegDelRecurse

Source/ThirdParty/WebRTC/5414/Include/base/win/registry.h, строка 152 · prototype

```
LONG base::win::RegKey::RegDelRecurse(HKEY root_key,const wchar_t * name,REGSAM access)
```

Комментарий исходника

```
Recursively deletes a key and all of its subkeys.
```

<a id="sym-2001997"></a>

## base::win::RegistryValueIterator::RegistryValueIterator

Source/ThirdParty/WebRTC/5414/Include/base/win/registry.h, строка 163 · prototype

```
base::win::RegistryValueIterator::RegistryValueIterator(HKEY root_key,const wchar_t * folder_key)
```

Комментарий исходника

```
Constructs a Registry Value Iterator with default WOW64 access.
```

<a id="sym-2001998"></a>

## base::win::RegistryValueIterator::RegistryValueIterator

Source/ThirdParty/WebRTC/5414/Include/base/win/registry.h, строка 170 · prototype

```
base::win::RegistryValueIterator::RegistryValueIterator(HKEY root_key,const wchar_t * folder_key,REGSAM wow64access)
```

Комментарий исходника

```
Constructs a Registry Key Iterator with specific WOW64 access, one of
KEY_WOW64_32KEY or KEY_WOW64_64KEY, or 0.
Note: |wow64access| should be the same access used to open |root_key|
previously, or a predefined key (e.g. HKEY_LOCAL_MACHINE).
See http://msdn.microsoft.com/en-us/library/windows/desktop/aa384129.aspx.
```

<a id="sym-2001999"></a>

## base::win::RegistryValueIterator::RegistryValueIterator

Source/ThirdParty/WebRTC/5414/Include/base/win/registry.h, строка 174 · prototype

```
base::win::RegistryValueIterator::RegistryValueIterator(const RegistryValueIterator &)
```

Явное объявление · строки 174–174

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2002000"></a>

## base::win::RegistryValueIterator::operator =

Source/ThirdParty/WebRTC/5414/Include/base/win/registry.h, строка 175 · prototype

```
RegistryValueIterator & base::win::RegistryValueIterator::operator =(const RegistryValueIterator &)
```

Явное объявление · строки 175–175

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

