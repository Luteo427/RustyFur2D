# Записи 1744001–1745000

[По модулям](README.md) · [Предыдущий том](symbols-1744.md) · [Следующий том](symbols-1746.md)

<a id="sym-1744001"></a>

## boost::scope::scope_fail::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/scope_fail.hpp, строка 183 · prototype

```
scope_fail & boost::scope::scope_fail::operator =(scope_fail const &)
```

Явное объявление · строки 183–183

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1744002"></a>

## boost::scope::scope_fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/scope_fail.hpp, строка 188 · prototype

```
boost::scope::scope_fail(Func)
```

Реализация для этой записи пока не установлена.

<a id="sym-1744003"></a>

## boost::scope::scope_fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/scope_fail.hpp, строка 191 · prototype

```
boost::scope::scope_fail(Func,bool)
```

Реализация для этой записи пока не установлена.

<a id="sym-1744004"></a>

## boost::scope::scope_fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/scope_fail.hpp, строка 198 · prototype

```
boost::scope::scope_fail(Func,Cond)
```

Реализация для этой записи пока не установлена.

<a id="sym-1744005"></a>

## boost::scope::scope_fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/scope_fail.hpp, строка 205 · prototype

```
boost::scope::scope_fail(Func,Cond,bool)
```

Реализация для этой записи пока не установлена.

<a id="sym-1744006"></a>

## boost::scope::make_scope_fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/scope_fail.hpp, строка 218 · function

```
scope_fail<typename std::decay<F>::type> boost::scope::make_scope_fail(F && func,bool active=true)
```

AST · строки 218–226

```
225 Возвращает scope_fail< typename std::decay< F >::type >(static_cast< F&& >(func), active)
```

<a id="sym-1744007"></a>

## boost::scope::make_scope_fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/scope_fail.hpp, строка 249 · function

```
boost::scope::make_scope_fail(F && func,C && cond,bool active=true)
```

AST · строки 249–258

```
257 Возвращает scope_fail< typename std::decay< F >::type, typename std::decay< C >::type >(static_cast< F&& >(func), static_cast< C&& >(cond), active)
```

<a id="sym-1744008"></a>

## boost::scope::detail::logical_not::logical_not

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/scope_success.hpp, строка 63 · function

```
boost::scope::detail::logical_not::logical_not()
```

AST · строки 63–66

```
63 Инициализирует — : m_func()
65 Пустое тело функции.
```

<a id="sym-1744009"></a>

## boost::scope::detail::logical_not::logical_not

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/scope_success.hpp, строка 75 · function

```
boost::scope::detail::logical_not::logical_not(F && func)
```

AST · строки 75–78

```
75 Инициализирует — : m_func(static_cast< F&& >(func))
77 Пустое тело функции.
```

<a id="sym-1744010"></a>

## boost::scope::detail::logical_not::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/scope_success.hpp, строка 80 · function

```
result_type boost::scope::detail::logical_not::operator ()() const
```

AST · строки 80–83

```
82 Возвращает !m_func()
```

<a id="sym-1744011"></a>

## boost::scope::scope_success::scope_success

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/scope_success.hpp, строка 149 · function

```
boost::scope::scope_success::scope_success(F && func,bool active=true)
```

AST · строки 149–153

```
150 Инициализирует — : base_type(static_cast< F&& >(func), active)
152 Пустое тело функции.
```

<a id="sym-1744012"></a>

## boost::scope::scope_success::scope_success

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/scope_success.hpp, строка 183 · function

```
boost::scope::scope_success::scope_success(F && func,C && cond,bool active=true)
```

AST · строки 183–187

```
184 Инициализирует — : base_type(static_cast< F&& >(func), static_cast< C&& >(cond), active)
186 Пустое тело функции.
```

<a id="sym-1744013"></a>

## boost::scope::scope_success::scope_success

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/scope_success.hpp, строка 218 · function

```
boost::scope::scope_success::scope_success(scope_success && that)
```

AST · строки 218–222

```
219 Инициализирует — : base_type(static_cast< base_type&& >(that))
221 Пустое тело функции.
```

<a id="sym-1744014"></a>

## boost::scope::scope_success::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/scope_success.hpp, строка 224 · prototype

```
scope_success & boost::scope::scope_success::operator =(scope_success &&)
```

Явное объявление · строки 224–224

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1744015"></a>

## boost::scope::scope_success::scope_success

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/scope_success.hpp, строка 226 · prototype

```
boost::scope::scope_success::scope_success(scope_success const &)
```

Явное объявление · строки 226–226

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1744016"></a>

## boost::scope::scope_success::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/scope_success.hpp, строка 227 · prototype

```
scope_success & boost::scope::scope_success::operator =(scope_success const &)
```

Явное объявление · строки 227–227

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1744017"></a>

## boost::scope::scope_success

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/scope_success.hpp, строка 232 · prototype

```
boost::scope::scope_success(Func)
```

Реализация для этой записи пока не установлена.

<a id="sym-1744018"></a>

## boost::scope::scope_success

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/scope_success.hpp, строка 235 · prototype

```
boost::scope::scope_success(Func,bool)
```

Реализация для этой записи пока не установлена.

<a id="sym-1744019"></a>

## boost::scope::scope_success

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/scope_success.hpp, строка 242 · prototype

```
boost::scope::scope_success(Func,Cond)
```

Реализация для этой записи пока не установлена.

<a id="sym-1744020"></a>

## boost::scope::scope_success

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/scope_success.hpp, строка 249 · prototype

```
boost::scope::scope_success(Func,Cond,bool)
```

Реализация для этой записи пока не установлена.

<a id="sym-1744021"></a>

## boost::scope::make_scope_success

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/scope_success.hpp, строка 262 · function

```
scope_success<typename std::decay<F>::type> boost::scope::make_scope_success(F && func,bool active=true)
```

AST · строки 262–270

```
269 Возвращает scope_success< typename std::decay< F >::type >(static_cast< F&& >(func), active)
```

<a id="sym-1744022"></a>

## boost::scope::make_scope_success

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/scope_success.hpp, строка 293 · function

```
boost::scope::make_scope_success(F && func,C && cond,bool active=true)
```

AST · строки 293–302

```
301 Возвращает scope_success< typename std::decay< F >::type, typename std::decay< C >::type >(static_cast< F&& >(func), static_cast< C&& >(cond), active)
```

<a id="sym-1744023"></a>

## boost::scope::unallocated_resource::make_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 62 · function

```
decltype(DefaultValue) boost::scope::unallocated_resource::make_default()
```

AST · строки 62–65

```
64 Возвращает DefaultValue
```

<a id="sym-1744024"></a>

## boost::scope::unallocated_resource::is_allocated

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 69 · function

```
bool boost::scope::unallocated_resource::is_allocated(Resource const & res)
```

AST · строки 69–74

```
71 Операция — static_assert(noexcept(res != DefaultValue && (... && (res != UnallocatedValues))), "Invalid unallocated resource value types: comparing resource values with the unallocated values must be noexcept");
73 Возвращает res != DefaultValue && (... && (res != UnallocatedValues))
```

<a id="sym-1744025"></a>

## boost::scope::detail::ref_wrapper::ref_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 112 · function

```
boost::scope::detail::ref_wrapper::ref_wrapper(T & value)
```

AST · строки 112–115

```
112 Инициализирует — : m_value(boost::addressof(value))
114 Пустое тело функции.
```

<a id="sym-1744026"></a>

## boost::scope::detail::ref_wrapper::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 117 · function

```
ref_wrapper & boost::scope::detail::ref_wrapper::operator =(T & value)
```

Границы Ctags · строки 117–121

```
119 Записывает в m_value значение boost::addressof(value)
120 Возвращает *this
```

<a id="sym-1744027"></a>

## boost::scope::detail::ref_wrapper::ref_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 123 · prototype

```
boost::scope::detail::ref_wrapper::ref_wrapper(T &&)
```

Явное объявление · строки 123–123

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1744028"></a>

## boost::scope::detail::ref_wrapper::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 124 · prototype

```
ref_wrapper & boost::scope::detail::ref_wrapper::operator =(T &&)
```

Явное объявление · строки 124–124

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1744029"></a>

## boost::scope::detail::ref_wrapper::operator T&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 126 · function

```
boost::scope::detail::ref_wrapper::operator T&() const
```

Границы Ctags · строки 126–129

```
128 Возвращает *m_value
```

<a id="sym-1744030"></a>

## boost::scope::detail::ref_wrapper::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 132 · function

```
void boost::scope::detail::ref_wrapper::operator () (Args &&...args) const
```

AST · строки 132–135

```
134 Вызывает (*m_value)(static_cast< Args&& >(args)...)
```

<a id="sym-1744031"></a>

## boost::scope::detail::resource_holder::resource_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 166 · function

```
boost::scope::detail::resource_holder::resource_holder()
```

AST · строки 166–169

```
166 Инициализирует — : resource_base()
168 Пустое тело функции.
```

<a id="sym-1744032"></a>

## boost::scope::detail::resource_holder::resource_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 175 · function

```
boost::scope::detail::resource_holder::resource_holder(R && res)
```

AST · строки 175–178

```
175 Инициализирует — : resource_base(static_cast< R&& >(res))
177 Пустое тело функции.
```

<a id="sym-1744033"></a>

## boost::scope::detail::resource_holder::resource_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 185 · function

```
boost::scope::detail::resource_holder::resource_holder(R && res,D && del,bool allocated)
```

AST · строки 185–188

```
185 Инициализирует — : resource_holder(static_cast< R&& >(res), static_cast< D&& >(del), allocated, typename std::is_nothrow_constructible< resource_type, R >::type())
187 Пустое тело функции.
```

<a id="sym-1744034"></a>

## boost::scope::detail::resource_holder::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 190 · function

```
resource_type & boost::scope::detail::resource_holder::get()
```

Возвращает результат resource_base::get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 190–193

```
192 Возвращает resource_base::get()
```

<a id="sym-1744035"></a>

## boost::scope::detail::resource_holder::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 195 · function

```
resource_type const & boost::scope::detail::resource_holder::get() const
```

Возвращает результат resource_base::get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 195–198

```
197 Возвращает resource_base::get()
```

<a id="sym-1744036"></a>

## boost::scope::detail::resource_holder::get_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 200 · function

```
internal_resource_type & boost::scope::detail::resource_holder::get_internal()
```

Возвращает результат resource_base::get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 200–203

```
202 Возвращает resource_base::get()
```

<a id="sym-1744037"></a>

## boost::scope::detail::resource_holder::get_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 205 · function

```
internal_resource_type const & boost::scope::detail::resource_holder::get_internal() const
```

Возвращает результат resource_base::get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 205–208

```
207 Возвращает resource_base::get()
```

<a id="sym-1744038"></a>

## boost::scope::detail::resource_holder::move_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 210 · function

```
void boost::scope::detail::resource_holder::move_from(internal_resource_type && that)
```

AST · строки 210–213

```
212 Записывает в resource_base::get() значение static_cast< internal_resource_type&& >(that)
```

<a id="sym-1744039"></a>

## boost::scope::detail::resource_holder::resource_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 217 · function

```
boost::scope::detail::resource_holder::resource_holder(R && res,D && del,bool allocated,std::true_type)
```

AST · строки 217–220

```
217 Инициализирует — : resource_base(static_cast< R&& >(res))
219 Пустое тело функции.
```

<a id="sym-1744040"></a>

## boost::scope::detail::resource_holder::resource_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 223 · function

```
boost::scope::detail::resource_holder::resource_holder(R && res,D && del,bool allocated,std::false_type)
```

Границы Ctags · строки 223–231

```
229 Если (allocated)
230   Вызывает del(res)
```

<a id="sym-1744041"></a>

## boost::scope::detail::resource_holder::resource_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 250 · function

```
boost::scope::detail::resource_holder::resource_holder()
```

AST · строки 250–253

```
250 Инициализирует — : m_resource()
252 Пустое тело функции.
```

<a id="sym-1744042"></a>

## boost::scope::detail::resource_holder::resource_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 259 · function

```
boost::scope::detail::resource_holder::resource_holder(R && res)
```

AST · строки 259–262

```
259 Инициализирует — : m_resource(static_cast< R&& >(res))
261 Пустое тело функции.
```

<a id="sym-1744043"></a>

## boost::scope::detail::resource_holder::resource_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 269 · function

```
boost::scope::detail::resource_holder::resource_holder(R && res,D && del,bool allocated)
```

AST · строки 269–272

```
269 Инициализирует — : resource_holder(static_cast< R&& >(res), static_cast< D&& >(del), allocated, typename std::is_nothrow_constructible< resource_type, R >::type())
271 Пустое тело функции.
```

<a id="sym-1744044"></a>

## boost::scope::detail::resource_holder::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 274 · function

```
resource_type & boost::scope::detail::resource_holder::get()
```

Границы Ctags · строки 274–277

```
276 Возвращает m_resource
```

<a id="sym-1744045"></a>

## boost::scope::detail::resource_holder::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 279 · function

```
resource_type const & boost::scope::detail::resource_holder::get() const
```

Границы Ctags · строки 279–282

```
281 Возвращает m_resource
```

<a id="sym-1744046"></a>

## boost::scope::detail::resource_holder::get_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 284 · function

```
internal_resource_type & boost::scope::detail::resource_holder::get_internal()
```

Границы Ctags · строки 284–287

```
286 Возвращает m_resource
```

<a id="sym-1744047"></a>

## boost::scope::detail::resource_holder::get_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 289 · function

```
internal_resource_type const & boost::scope::detail::resource_holder::get_internal() const
```

Границы Ctags · строки 289–292

```
291 Возвращает m_resource
```

<a id="sym-1744048"></a>

## boost::scope::detail::resource_holder::move_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 294 · function

```
void boost::scope::detail::resource_holder::move_from(internal_resource_type && that)
```

AST · строки 294–300

```
297 Объявляет — internal_resource_type* p = boost::addressof(m_resource);
298 Вызывает p->~internal_resource_type()
299 Операция — new (p) internal_resource_type(static_cast< typename detail::move_or_copy_construct_ref< resource_type >::type >(that))
```

<a id="sym-1744049"></a>

## boost::scope::detail::resource_holder::resource_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 304 · function

```
boost::scope::detail::resource_holder::resource_holder(R && res,D && del,bool allocated,std::true_type)
```

AST · строки 304–307

```
304 Инициализирует — : m_resource(static_cast< R&& >(res))
306 Пустое тело функции.
```

<a id="sym-1744050"></a>

## boost::scope::detail::resource_holder::resource_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 310 · function

```
boost::scope::detail::resource_holder::resource_holder(R && res,D && del,bool allocated,std::false_type)
```

Границы Ctags · строки 310–318

```
316 Если (allocated)
317   Вызывает del(res)
```

<a id="sym-1744051"></a>

## boost::scope::detail::deleter_holder::deleter_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 338 · function

```
boost::scope::detail::deleter_holder::deleter_holder()
```

AST · строки 338–341

```
338 Инициализирует — : deleter_base()
340 Пустое тело функции.
```

<a id="sym-1744052"></a>

## boost::scope::detail::deleter_holder::deleter_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 347 · function

```
boost::scope::detail::deleter_holder::deleter_holder(D && del)
```

AST · строки 347–350

```
347 Инициализирует — : deleter_base(static_cast< D&& >(del))
349 Пустое тело функции.
```

<a id="sym-1744053"></a>

## boost::scope::detail::deleter_holder::deleter_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 356 · function

```
boost::scope::detail::deleter_holder::deleter_holder(D && del,resource_type & res,bool allocated)
```

AST · строки 356–359

```
356 Инициализирует — : deleter_holder(static_cast< D&& >(del), res, allocated, typename std::is_nothrow_constructible< internal_deleter_type, D >::type())
358 Пустое тело функции.
```

<a id="sym-1744054"></a>

## boost::scope::detail::deleter_holder::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 361 · function

```
deleter_type & boost::scope::detail::deleter_holder::get()
```

Возвращает результат deleter_base::get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 361–364

```
363 Возвращает deleter_base::get()
```

<a id="sym-1744055"></a>

## boost::scope::detail::deleter_holder::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 366 · function

```
deleter_type const & boost::scope::detail::deleter_holder::get() const
```

Возвращает результат deleter_base::get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 366–369

```
368 Возвращает deleter_base::get()
```

<a id="sym-1744056"></a>

## boost::scope::detail::deleter_holder::get_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 371 · function

```
internal_deleter_type & boost::scope::detail::deleter_holder::get_internal()
```

Возвращает результат deleter_base::get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 371–374

```
373 Возвращает deleter_base::get()
```

<a id="sym-1744057"></a>

## boost::scope::detail::deleter_holder::get_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 376 · function

```
internal_deleter_type const & boost::scope::detail::deleter_holder::get_internal() const
```

Возвращает результат deleter_base::get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 376–379

```
378 Возвращает deleter_base::get()
```

<a id="sym-1744058"></a>

## boost::scope::detail::deleter_holder::deleter_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 383 · function

```
boost::scope::detail::deleter_holder::deleter_holder(D && del,resource_type & res,bool allocated,std::true_type)
```

AST · строки 383–386

```
383 Инициализирует — : deleter_base(static_cast< D&& >(del))
385 Пустое тело функции.
```

<a id="sym-1744059"></a>

## boost::scope::detail::deleter_holder::deleter_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 389 · function

```
boost::scope::detail::deleter_holder::deleter_holder(D && del,resource_type & res,bool allocated,std::false_type)
```

Границы Ctags · строки 389–397

```
395 Если (BOOST_LIKELY(allocated))
396   Вызывает del(res)
```

<a id="sym-1744060"></a>

## boost::scope::detail::unique_resource_data::traits_type::make_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 457 · prototype

```
static_assert (noexcept (),"Invalid unique_resource resource traits: make_default must be noexcept") boost::scope::detail::unique_resource_data::traits_type::make_default()
```

Реализация для этой записи пока не установлена.

<a id="sym-1744061"></a>

## boost::scope::detail::unique_resource_data::traits_type::is_allocated

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 460 · prototype

```
static_assert (noexcept (),"Invalid unique_resource resource traits: is_allocated must be noexcept") boost::scope::detail::unique_resource_data::traits_type::is_allocated(std::declval<resource_type const &> ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1744062"></a>

## boost::scope::detail::unique_resource_data::unique_resource_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 470 · function

```
boost::scope::detail::unique_resource_data::unique_resource_data()
```

AST · строки 470–478

```
474 Инициализирует — : resource_holder(traits_type::make_default()), deleter_holder()
477 Пустое тело функции.
```

<a id="sym-1744063"></a>

## boost::scope::detail::unique_resource_data::unique_resource_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 480 · prototype

```
boost::scope::detail::unique_resource_data::unique_resource_data(unique_resource_data const &)
```

Явное объявление · строки 480–480

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1744064"></a>

## boost::scope::detail::unique_resource_data::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 481 · prototype

```
unique_resource_data & boost::scope::detail::unique_resource_data::operator =(unique_resource_data const &)
```

Явное объявление · строки 481–481

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1744065"></a>

## boost::scope::detail::unique_resource_data::unique_resource_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 483 · function

```
boost::scope::detail::unique_resource_data::unique_resource_data(unique_resource_data && that)
```

AST · строки 483–495

```
487 Инициализирует — : unique_resource_data ( static_cast< unique_resource_data&& >(that), typename std::is_nothrow_constructible< internal_resource_type, typename detail::move_or_copy_construct_ref< resource_type >::type >::type(), typename std::is_nothrow_constructible< internal_deleter_type, typename detail::move_or_copy_construct_ref< deleter_type >::type >::type() )
494 Пустое тело функции.
```

<a id="sym-1744066"></a>

## boost::scope::detail::unique_resource_data::unique_resource_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 504 · function

```
boost::scope::detail::unique_resource_data::unique_resource_data(default_resource_t,D && del)
```

AST · строки 504–512

```
508 Инициализирует — : resource_holder(traits_type::make_default()), deleter_holder(static_cast< D&& >(del))
511 Пустое тело функции.
```

<a id="sym-1744067"></a>

## boost::scope::detail::unique_resource_data::unique_resource_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 523 · function

```
boost::scope::detail::unique_resource_data::unique_resource_data(R && res,D && del)
```

AST · строки 523–533

```
527 Инициализирует — : unique_resource_data(static_cast< R&& >(res), static_cast< D&& >(del), traits_type::is_allocated(res))
532 Операция — static_assert(noexcept(traits_type::is_allocated(res)), "Invalid unique_resource resource traits: is_allocated must be noexcept");
```

<a id="sym-1744068"></a>

## boost::scope::detail::unique_resource_data::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 541 · function

```
std::enable_if<Requires,unique_resource_data &>::type boost::scope::detail::unique_resource_data::operator =(unique_resource_data && that)
```

AST с фрагментами · строки 541–549

```
547 Фрагмент с неоднозначным синтаксисом — assign(static_cast< unique_resource_data&& >(that), typename std::is_nothrow_move_assignable< internal_deleter_type >::type())
547 Операция — ;
548 Возвращает *this
```

<a id="sym-1744069"></a>

## boost::scope::detail::unique_resource_data::get_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 551 · function

```
resource_type & boost::scope::detail::unique_resource_data::get_resource()
```

Возвращает результат resource_holder::get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 551–554

```
553 Возвращает resource_holder::get()
```

<a id="sym-1744070"></a>

## boost::scope::detail::unique_resource_data::get_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 556 · function

```
resource_type const & boost::scope::detail::unique_resource_data::get_resource() const
```

Возвращает результат resource_holder::get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 556–559

```
558 Возвращает resource_holder::get()
```

<a id="sym-1744071"></a>

## boost::scope::detail::unique_resource_data::get_internal_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 561 · function

```
internal_resource_type & boost::scope::detail::unique_resource_data::get_internal_resource()
```

Возвращает результат resource_holder::get_internal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 561–564

```
563 Возвращает resource_holder::get_internal()
```

<a id="sym-1744072"></a>

## boost::scope::detail::unique_resource_data::get_internal_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 566 · function

```
internal_resource_type const & boost::scope::detail::unique_resource_data::get_internal_resource() const
```

Возвращает результат resource_holder::get_internal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 566–569

```
568 Возвращает resource_holder::get_internal()
```

<a id="sym-1744073"></a>

## boost::scope::detail::unique_resource_data::get_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 571 · function

```
deleter_type & boost::scope::detail::unique_resource_data::get_deleter()
```

Возвращает результат deleter_holder::get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 571–574

```
573 Возвращает deleter_holder::get()
```

<a id="sym-1744074"></a>

## boost::scope::detail::unique_resource_data::get_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 576 · function

```
deleter_type const & boost::scope::detail::unique_resource_data::get_deleter() const
```

Возвращает результат deleter_holder::get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 576–579

```
578 Возвращает deleter_holder::get()
```

<a id="sym-1744075"></a>

## boost::scope::detail::unique_resource_data::get_internal_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 581 · function

```
internal_deleter_type & boost::scope::detail::unique_resource_data::get_internal_deleter()
```

Возвращает результат deleter_holder::get_internal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 581–584

```
583 Возвращает deleter_holder::get_internal()
```

<a id="sym-1744076"></a>

## boost::scope::detail::unique_resource_data::get_internal_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 586 · function

```
internal_deleter_type const & boost::scope::detail::unique_resource_data::get_internal_deleter() const
```

Возвращает результат deleter_holder::get_internal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 586–589

```
588 Возвращает deleter_holder::get_internal()
```

<a id="sym-1744077"></a>

## boost::scope::detail::unique_resource_data::is_allocated

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 591 · function

```
bool boost::scope::detail::unique_resource_data::is_allocated() const
```

AST · строки 591–594

```
593 Возвращает traits_type::is_allocated(get_resource())
```

<a id="sym-1744078"></a>

## boost::scope::detail::unique_resource_data::set_unallocated

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 596 · function

```
void boost::scope::detail::unique_resource_data::set_unallocated()
```

AST · строки 596–599

```
598 Записывает в get_internal_resource() значение traits_type::make_default()
```

<a id="sym-1744079"></a>

## boost::scope::detail::unique_resource_data::assign_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 602 · function

```
void boost::scope::detail::unique_resource_data::assign_resource(R && res)
```

AST · строки 602–605

```
604 Записывает в get_internal_resource() значение static_cast< R&& >(res)
```

<a id="sym-1744080"></a>

## boost::scope::detail::unique_resource_data::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 617 · function

```
std::enable_if<Requires>::type boost::scope::detail::unique_resource_data::swap(unique_resource_data & that)
```

AST с фрагментами · строки 617–629

```
620 Вызывает swap_impl ( that, std::integral_constant< bool, detail::is_nothrow_swappable< internal_resource_type >::value >(), std::integral_constant< bool, detail::conjunction< detail::is_nothrow_swappable< internal_resource_type >, detail::is_nothrow_swappable< internal_deleter_type > >::value >() )
```

<a id="sym-1744081"></a>

## boost::scope::detail::unique_resource_data::unique_resource_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 632 · function

```
boost::scope::detail::unique_resource_data::unique_resource_data(unique_resource_data && that,std::true_type,std::true_type)
```

AST · строки 632–637

```
632 Инициализирует — : resource_holder(static_cast< typename detail::move_or_copy_construct_ref< resource_type >::type >(that.get_resource())), deleter_holder(static_cast< typename detail::move_or_copy_construct_ref< deleter_type >::type >(that.get_deleter()))
636 Вызывает that.set_unallocated()
```

<a id="sym-1744082"></a>

## boost::scope::detail::unique_resource_data::unique_resource_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 639 · function

```
boost::scope::detail::unique_resource_data::unique_resource_data(unique_resource_data && that,std::false_type,std::true_type)
```

AST · строки 639–644

```
639 Инициализирует — : resource_holder(static_cast< resource_type const& >(that.get_resource())), deleter_holder(static_cast< typename detail::move_or_copy_construct_ref< deleter_type >::type >(that.get_deleter()))
643 Вызывает that.set_unallocated()
```

<a id="sym-1744083"></a>

## boost::scope::detail::unique_resource_data::unique_resource_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 646 · function

```
boost::scope::detail::unique_resource_data::unique_resource_data(unique_resource_data && that,std::true_type,std::false_type)
```

Границы Ctags · строки 646–657

```
656 Вызывает that.resource_holder::move_from(static_cast< internal_resource_type&& >(resource_holder::get_internal()))
```

<a id="sym-1744084"></a>

## boost::scope::detail::unique_resource_data::unique_resource_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 659 · function

```
boost::scope::detail::unique_resource_data::unique_resource_data(unique_resource_data && that,std::false_type,std::false_type)
```

AST · строки 659–664

```
659 Инициализирует — : resource_holder(static_cast< resource_type const& >(that.get_resource())), deleter_holder(static_cast< deleter_type const& >(that.get_deleter()))
663 Вызывает that.set_unallocated()
```

<a id="sym-1744085"></a>

## boost::scope::detail::unique_resource_data::unique_resource_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 674 · function

```
boost::scope::detail::unique_resource_data::unique_resource_data(R && res,D && del,bool allocated)
```

AST · строки 674–682

```
678 Инициализирует — : resource_holder(static_cast< R&& >(res), static_cast< D&& >(del), allocated), deleter_holder(static_cast< D&& >(del), resource_holder::get(), allocated)
681 Пустое тело функции.
```

<a id="sym-1744086"></a>

## boost::scope::detail::unique_resource_data::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 684 · function

```
void boost::scope::detail::unique_resource_data::assign(unique_resource_data && that,std::true_type)
```

AST · строки 684–691

```
687 Записывает в get_internal_resource() значение static_cast< typename detail::move_or_copy_assign_ref< resource_type >::type >(that.get_resource())
688 Записывает в get_internal_deleter() значение static_cast< typename detail::move_or_copy_assign_ref< deleter_type >::type >(that.get_deleter())
690 Вызывает that.set_unallocated()
```

<a id="sym-1744087"></a>

## boost::scope::detail::unique_resource_data::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 693 · function

```
void boost::scope::detail::unique_resource_data::assign(unique_resource_data && that,std::false_type)
```

AST · строки 693–699

```
695 Записывает в get_internal_deleter() значение static_cast< typename detail::move_or_copy_assign_ref< deleter_type >::type >(that.get_deleter())
696 Записывает в get_internal_resource() значение static_cast< typename detail::move_or_copy_assign_ref< resource_type >::type >(that.get_resource())
698 Вызывает that.set_unallocated()
```

<a id="sym-1744088"></a>

## boost::scope::detail::unique_resource_data::swap_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 701 · function

```
void boost::scope::detail::unique_resource_data::swap_impl(unique_resource_data & that,std::true_type,std::true_type)
```

AST · строки 701–705

```
703 Вызывает boost::core::invoke_swap(get_internal_resource(), that.get_internal_resource())
704 Вызывает boost::core::invoke_swap(get_internal_deleter(), that.get_internal_deleter())
```

<a id="sym-1744089"></a>

## boost::scope::detail::unique_resource_data::swap_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 707 · function

```
void boost::scope::detail::unique_resource_data::swap_impl(unique_resource_data & that,std::true_type,std::false_type)
```

AST · строки 707–711

```
709 Вызывает boost::core::invoke_swap(get_internal_deleter(), that.get_internal_deleter())
710 Вызывает boost::core::invoke_swap(get_internal_resource(), that.get_internal_resource())
```

<a id="sym-1744090"></a>

## boost::scope::detail::unique_resource_data::swap_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 713 · function

```
void boost::scope::detail::unique_resource_data::swap_impl(unique_resource_data & that,std::false_type,std::false_type)
```

AST · строки 713–717

```
715 Вызывает boost::core::invoke_swap(get_internal_resource(), that.get_internal_resource())
716 Вызывает boost::core::invoke_swap(get_internal_deleter(), that.get_internal_deleter())
```

<a id="sym-1744091"></a>

## boost::scope::detail::unique_resource_data::unique_resource_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 746 · function

```
boost::scope::detail::unique_resource_data::unique_resource_data()
```

AST · строки 746–752

```
747 Инициализирует — : resource_holder(), deleter_holder(), m_allocated(false)
751 Пустое тело функции.
```

<a id="sym-1744092"></a>

## boost::scope::detail::unique_resource_data::unique_resource_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 754 · prototype

```
boost::scope::detail::unique_resource_data::unique_resource_data(unique_resource_data const &)
```

Явное объявление · строки 754–754

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1744093"></a>

## boost::scope::detail::unique_resource_data::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 755 · prototype

```
unique_resource_data & boost::scope::detail::unique_resource_data::operator =(unique_resource_data const &)
```

Явное объявление · строки 755–755

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1744094"></a>

## boost::scope::detail::unique_resource_data::unique_resource_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 764 · function

```
boost::scope::detail::unique_resource_data::unique_resource_data(unique_resource_data && that)
```

AST · строки 764–776

```
768 Инициализирует — : unique_resource_data ( static_cast< unique_resource_data&& >(that), typename std::is_nothrow_constructible< internal_resource_type, typename detail::move_or_copy_construct_ref< resource_type >::type >::type(), typename std::is_nothrow_constructible< internal_deleter_type, typename detail::move_or_copy_construct_ref< deleter_type >::type >::type() )
775 Пустое тело функции.
```

<a id="sym-1744095"></a>

## boost::scope::detail::unique_resource_data::unique_resource_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 785 · function

```
boost::scope::detail::unique_resource_data::unique_resource_data(default_resource_t,D && del)
```

AST · строки 785–794

```
789 Инициализирует — : resource_holder(), deleter_holder(static_cast< D&& >(del)), m_allocated(false)
793 Пустое тело функции.
```

<a id="sym-1744096"></a>

## boost::scope::detail::unique_resource_data::unique_resource_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 805 · function

```
boost::scope::detail::unique_resource_data::unique_resource_data(R && res,D && del)
```

AST · строки 805–814

```
809 Инициализирует — : resource_holder(static_cast< R&& >(res), static_cast< D&& >(del), true), deleter_holder(static_cast< D&& >(del), resource_holder::get(), true), m_allocated(true)
813 Пустое тело функции.
```

<a id="sym-1744097"></a>

## boost::scope::detail::unique_resource_data::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 822 · function

```
std::enable_if<Requires,unique_resource_data &>::type boost::scope::detail::unique_resource_data::operator =(unique_resource_data && that)
```

AST с фрагментами · строки 822–830

```
828 Фрагмент с неоднозначным синтаксисом — assign(static_cast< unique_resource_data&& >(that), typename std::is_nothrow_move_assignable< internal_deleter_type >::type())
828 Операция — ;
829 Возвращает *this
```

<a id="sym-1744098"></a>

## boost::scope::detail::unique_resource_data::get_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 832 · function

```
resource_type & boost::scope::detail::unique_resource_data::get_resource()
```

Возвращает результат resource_holder::get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 832–835

```
834 Возвращает resource_holder::get()
```

<a id="sym-1744099"></a>

## boost::scope::detail::unique_resource_data::get_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 837 · function

```
resource_type const & boost::scope::detail::unique_resource_data::get_resource() const
```

Возвращает результат resource_holder::get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 837–840

```
839 Возвращает resource_holder::get()
```

<a id="sym-1744100"></a>

## boost::scope::detail::unique_resource_data::get_internal_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 842 · function

```
internal_resource_type & boost::scope::detail::unique_resource_data::get_internal_resource()
```

Возвращает результат resource_holder::get_internal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 842–845

```
844 Возвращает resource_holder::get_internal()
```

<a id="sym-1744101"></a>

## boost::scope::detail::unique_resource_data::get_internal_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 847 · function

```
internal_resource_type const & boost::scope::detail::unique_resource_data::get_internal_resource() const
```

Возвращает результат resource_holder::get_internal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 847–850

```
849 Возвращает resource_holder::get_internal()
```

<a id="sym-1744102"></a>

## boost::scope::detail::unique_resource_data::get_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 852 · function

```
deleter_type & boost::scope::detail::unique_resource_data::get_deleter()
```

Возвращает результат deleter_holder::get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 852–855

```
854 Возвращает deleter_holder::get()
```

<a id="sym-1744103"></a>

## boost::scope::detail::unique_resource_data::get_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 857 · function

```
deleter_type const & boost::scope::detail::unique_resource_data::get_deleter() const
```

Возвращает результат deleter_holder::get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 857–860

```
859 Возвращает deleter_holder::get()
```

<a id="sym-1744104"></a>

## boost::scope::detail::unique_resource_data::get_internal_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 862 · function

```
internal_deleter_type & boost::scope::detail::unique_resource_data::get_internal_deleter()
```

Возвращает результат deleter_holder::get_internal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 862–865

```
864 Возвращает deleter_holder::get_internal()
```

<a id="sym-1744105"></a>

## boost::scope::detail::unique_resource_data::get_internal_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 867 · function

```
internal_deleter_type const & boost::scope::detail::unique_resource_data::get_internal_deleter() const
```

Возвращает результат deleter_holder::get_internal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 867–870

```
869 Возвращает deleter_holder::get_internal()
```

<a id="sym-1744106"></a>

## boost::scope::detail::unique_resource_data::is_allocated

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 872 · function

```
bool boost::scope::detail::unique_resource_data::is_allocated() const
```

AST · строки 872–875

```
874 Возвращает m_allocated
```

<a id="sym-1744107"></a>

## boost::scope::detail::unique_resource_data::set_unallocated

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 877 · function

```
void boost::scope::detail::unique_resource_data::set_unallocated()
```

Выполняет присваивание m_allocated из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 877–880

```
879 Записывает в m_allocated значение false
```

<a id="sym-1744108"></a>

## boost::scope::detail::unique_resource_data::assign_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 883 · function

```
void boost::scope::detail::unique_resource_data::assign_resource(R && res)
```

AST · строки 883–887

```
885 Записывает в get_internal_resource() значение static_cast< R&& >(res)
886 Записывает в m_allocated значение true
```

<a id="sym-1744109"></a>

## boost::scope::detail::unique_resource_data::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 899 · function

```
std::enable_if<Requires>::type boost::scope::detail::unique_resource_data::swap(unique_resource_data & that)
```

AST с фрагментами · строки 899–911

```
902 Вызывает swap_impl ( that, std::integral_constant< bool, detail::is_nothrow_swappable< internal_resource_type >::value >(), std::integral_constant< bool, detail::conjunction< detail::is_nothrow_swappable< internal_resource_type >, detail::is_nothrow_swappable< internal_deleter_type > >::value >() )
```

<a id="sym-1744110"></a>

## boost::scope::detail::unique_resource_data::unique_resource_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 914 · function

```
boost::scope::detail::unique_resource_data::unique_resource_data(unique_resource_data && that,std::true_type,std::true_type)
```

AST · строки 914–920

```
914 Инициализирует — : resource_holder(static_cast< typename detail::move_or_copy_construct_ref< resource_type >::type >(that.get_resource())), deleter_holder(static_cast< typename detail::move_or_copy_construct_ref< deleter_type >::type >(that.get_deleter())), m_allocated(that.m_allocated)
919 Записывает в that.m_allocated значение false
```

<a id="sym-1744111"></a>

## boost::scope::detail::unique_resource_data::unique_resource_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 922 · function

```
boost::scope::detail::unique_resource_data::unique_resource_data(unique_resource_data && that,std::false_type,std::true_type)
```

AST · строки 922–928

```
922 Инициализирует — : resource_holder(static_cast< resource_type const& >(that.get_resource())), deleter_holder(static_cast< typename detail::move_or_copy_construct_ref< deleter_type >::type >(that.get_deleter())), m_allocated(that.m_allocated)
927 Записывает в that.m_allocated значение false
```

<a id="sym-1744112"></a>

## boost::scope::detail::unique_resource_data::unique_resource_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 930 · function

```
boost::scope::detail::unique_resource_data::unique_resource_data(unique_resource_data && that,std::true_type,std::false_type)
```

Границы Ctags · строки 930–942

```
941 Вызывает that.resource_holder::move_from(static_cast< internal_resource_type&& >(resource_holder::get_internal()))
```

<a id="sym-1744113"></a>

## boost::scope::detail::unique_resource_data::unique_resource_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 944 · function

```
boost::scope::detail::unique_resource_data::unique_resource_data(unique_resource_data && that,std::false_type,std::false_type)
```

AST · строки 944–950

```
944 Инициализирует — : resource_holder(static_cast< resource_type const& >(that.get_resource())), deleter_holder(static_cast< deleter_type const& >(that.get_deleter())), m_allocated(that.m_allocated)
949 Записывает в that.m_allocated значение false
```

<a id="sym-1744114"></a>

## boost::scope::detail::unique_resource_data::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 952 · function

```
void boost::scope::detail::unique_resource_data::assign(unique_resource_data && that,std::true_type)
```

AST · строки 952–960

```
955 Записывает в get_internal_resource() значение static_cast< typename detail::move_or_copy_assign_ref< resource_type >::type >(that.get_resource())
956 Записывает в get_internal_deleter() значение static_cast< typename detail::move_or_copy_assign_ref< deleter_type >::type >(that.get_deleter())
958 Записывает в m_allocated значение that.m_allocated
959 Записывает в that.m_allocated значение false
```

<a id="sym-1744115"></a>

## boost::scope::detail::unique_resource_data::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 962 · function

```
void boost::scope::detail::unique_resource_data::assign(unique_resource_data && that,std::false_type)
```

AST · строки 962–969

```
964 Записывает в get_internal_deleter() значение static_cast< typename detail::move_or_copy_assign_ref< deleter_type >::type >(that.get_deleter())
965 Записывает в get_internal_resource() значение static_cast< typename detail::move_or_copy_assign_ref< resource_type >::type >(that.get_resource())
967 Записывает в m_allocated значение that.m_allocated
968 Записывает в that.m_allocated значение false
```

<a id="sym-1744116"></a>

## boost::scope::detail::unique_resource_data::swap_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 971 · function

```
void boost::scope::detail::unique_resource_data::swap_impl(unique_resource_data & that,std::true_type,std::true_type)
```

AST · строки 971–976

```
973 Вызывает boost::core::invoke_swap(get_internal_resource(), that.get_internal_resource())
974 Вызывает boost::core::invoke_swap(get_internal_deleter(), that.get_internal_deleter())
975 Вызывает boost::core::invoke_swap(m_allocated, that.m_allocated)
```

<a id="sym-1744117"></a>

## boost::scope::detail::unique_resource_data::swap_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 978 · function

```
void boost::scope::detail::unique_resource_data::swap_impl(unique_resource_data & that,std::true_type,std::false_type)
```

AST · строки 978–983

```
980 Вызывает boost::core::invoke_swap(get_internal_deleter(), that.get_internal_deleter())
981 Вызывает boost::core::invoke_swap(get_internal_resource(), that.get_internal_resource())
982 Вызывает boost::core::invoke_swap(m_allocated, that.m_allocated)
```

<a id="sym-1744118"></a>

## boost::scope::detail::unique_resource_data::swap_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 985 · function

```
void boost::scope::detail::unique_resource_data::swap_impl(unique_resource_data & that,std::false_type,std::false_type)
```

AST · строки 985–990

```
987 Вызывает boost::core::invoke_swap(get_internal_resource(), that.get_internal_resource())
988 Вызывает boost::core::invoke_swap(get_internal_deleter(), that.get_internal_deleter())
989 Вызывает boost::core::invoke_swap(m_allocated, that.m_allocated)
```

<a id="sym-1744119"></a>

## boost::scope::detail::is_dereferenceable_impl::_is_dereferenceable_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 997 · prototype

```
std::true_type boost::scope::detail::is_dereferenceable_impl::_is_dereferenceable_check(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1744120"></a>

## boost::scope::detail::is_dereferenceable_impl::_is_dereferenceable_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 999 · prototype

```
std::false_type boost::scope::detail::is_dereferenceable_impl::_is_dereferenceable_check(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1744121"></a>

## boost::scope::unique_resource::unique_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 1152 · function

```
boost::scope::unique_resource::unique_resource()
```

AST · строки 1152–1154

```
1153 Пустое тело функции.
```

<a id="sym-1744122"></a>

## boost::scope::unique_resource::unique_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 1180 · function

```
boost::scope::unique_resource::unique_resource(default_resource_t res,D && del)
```

AST · строки 1180–1194

```
1187 Инициализирует — : m_data ( res, static_cast< typename detail::move_or_copy_construct_ref< D, deleter_type >::type >(del) )
1193 Пустое тело функции.
```

<a id="sym-1744123"></a>

## boost::scope::unique_resource::unique_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 1219 · function

```
boost::scope::unique_resource::unique_resource(R && res)
```

AST · строки 1219–1233

```
1226 Инициализирует — : m_data ( static_cast< typename detail::move_or_copy_construct_ref< R, resource_type >::type >(res), static_cast< typename detail::move_or_copy_construct_ref< deleter_type >::type >(deleter_type()) )
1232 Пустое тело функции.
```

<a id="sym-1744124"></a>

## boost::scope::unique_resource::unique_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 1267 · function

```
boost::scope::unique_resource::unique_resource(R && res,D && del)
```

AST · строки 1267–1281

```
1274 Инициализирует — : m_data ( static_cast< typename detail::move_or_copy_construct_ref< R, resource_type >::type >(res), static_cast< typename detail::move_or_copy_construct_ref< D, deleter_type >::type >(del) )
1280 Пустое тело функции.
```

<a id="sym-1744125"></a>

## boost::scope::unique_resource::unique_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 1283 · prototype

```
boost::scope::unique_resource::unique_resource(unique_resource const &)
```

Явное объявление · строки 1283–1283

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1744126"></a>

## boost::scope::unique_resource::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 1284 · prototype

```
unique_resource & boost::scope::unique_resource::operator =(unique_resource const &)
```

Явное объявление · строки 1284–1284

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1744127"></a>

## boost::scope::unique_resource::unique_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 1313 · function

```
boost::scope::unique_resource::unique_resource(unique_resource && that)
```

AST · строки 1313–1316

```
1313 Инициализирует — : m_data(static_cast< data&& >(that.m_data))
1315 Пустое тело функции.
```

<a id="sym-1744128"></a>

## boost::scope::unique_resource::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 1345 · function

```
std::enable_if<Requires,unique_resource &>::type boost::scope::unique_resource::operator =(unique_resource && that)
```

AST · строки 1345–1351

```
1348 Вызывает reset()
1349 Записывает в m_data значение static_cast< data&& >(that.m_data)
1350 Возвращает *this
```

<a id="sym-1744129"></a>

## boost::scope::unique_resource::~unique_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 1358 · function

```
boost::scope::unique_resource::~unique_resource()
```

AST · строки 1358–1362

```
1360 Если (BOOST_LIKELY(m_data.is_allocated()))
1361   Вызывает m_data.get_deleter()(m_data.get_resource())
```

<a id="sym-1744130"></a>

## boost::scope::unique_resource::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 1371 · function

```
boost::scope::unique_resource::operator bool() const
```

Возвращает результат m_data.is_allocated без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1371–1374

```
1373 Возвращает m_data.is_allocated()
```

<a id="sym-1744131"></a>

## boost::scope::unique_resource::allocated

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 1381 · function

```
bool boost::scope::unique_resource::allocated() const
```

Возвращает результат m_data.is_allocated без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1381–1384

```
1383 Возвращает m_data.is_allocated()
```

<a id="sym-1744132"></a>

## boost::scope::unique_resource::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 1391 · function

```
resource_type const & boost::scope::unique_resource::get() const
```

Возвращает результат m_data.get_resource без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1391–1394

```
1393 Возвращает m_data.get_resource()
```

<a id="sym-1744133"></a>

## boost::scope::unique_resource::get_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 1401 · function

```
deleter_type const & boost::scope::unique_resource::get_deleter() const
```

Возвращает результат m_data.get_deleter без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1401–1404

```
1403 Возвращает m_data.get_deleter()
```

<a id="sym-1744134"></a>

## boost::scope::unique_resource::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 1413 · function

```
void boost::scope::unique_resource::release()
```

Передаёт управление m_data.set_unallocated без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1413–1416

```
1415 Вызывает m_data.set_unallocated()
```

<a id="sym-1744135"></a>

## boost::scope::unique_resource::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 1425 · function

```
void boost::scope::unique_resource::reset()
```

AST · строки 1425–1432

```
1427 Если (BOOST_LIKELY(m_data.is_allocated()))
1429   Вызывает m_data.get_deleter()(m_data.get_resource())
1430   Вызывает m_data.set_unallocated()
```

<a id="sym-1744136"></a>

## boost::scope::unique_resource::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 1459 · function

```
boost::scope::unique_resource::reset(R && res)
```

AST с фрагментами · строки 1459–1475

```
1467 Фрагмент с неоднозначным синтаксисом — reset_impl ( static_cast< R&& >(res), typename detail::conjunction< detail::is_nothrow_invocable< deleter_type&, resource_type& >, std::is_nothrow_assignable< internal_resource_type&, typename detail::move_or_copy_assign_ref< R, resource_type >::type > >::type() )
1474 Операция — ;
```

<a id="sym-1744137"></a>

## boost::scope::unique_resource::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 1496 · function

```
std::enable_if<Requires,resource_type const &>::type boost::scope::unique_resource::operator ->() const
```

Возвращает результат get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1496–1499

```
1498 Возвращает get()
```

<a id="sym-1744138"></a>

## boost::scope::unique_resource::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 1516 · function

```
detail::dereference_traits<resource_type,Requires>::result_type boost::scope::unique_resource::operator *() const
```

AST · строки 1516–1520

```
1519 Возвращает *get()
```

<a id="sym-1744139"></a>

## boost::scope::unique_resource::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 1545 · function

```
std::enable_if<Requires>::type boost::scope::unique_resource::swap(unique_resource & that)
```

Передаёт управление m_data.swap с аргументами that.m_data. Сам вызов записан как отдельная инструкция.

AST · строки 1545–1549

```
1548 Вызывает m_data.swap(that.m_data)
```

<a id="sym-1744140"></a>

## boost::scope::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 1562 · function

```
std::enable_if<Requires>::type boost::scope::swap(unique_resource & left,unique_resource & right)
```

Передаёт управление left.swap с аргументами right. Сам вызов записан как отдельная инструкция.

AST · строки 1562–1566

```
1565 Вызывает left.swap(right)
```

<a id="sym-1744141"></a>

## boost::scope::unique_resource::reset_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 1572 · function

```
void boost::scope::unique_resource::reset_impl(R && res,std::true_type)
```

AST · строки 1572–1576

```
1574 Вызывает reset()
1575 Вызывает m_data.assign_resource(static_cast< typename detail::move_or_copy_assign_ref< R, resource_type >::type >(res))
```

<a id="sym-1744142"></a>

## boost::scope::unique_resource::reset_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 1580 · function

```
void boost::scope::unique_resource::reset_impl(R && res,std::false_type)
```

AST · строки 1580–1592

```
1582 Защищённый блок — try
1584   Вызывает reset()
1585   Вызывает m_data.assign_resource(static_cast< typename detail::move_or_copy_assign_ref< R, resource_type >::type >(res))
1587   Обработчик исключения — catch (...)
1589     Вызывает m_data.get_deleter()(static_cast< R&& >(res))
1590     Выбрасывает исключение — throw;
```

<a id="sym-1744143"></a>

## boost::scope::unique_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 1602 · prototype

```
boost::scope::unique_resource(Resource,Deleter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1744144"></a>

## boost::scope::make_unique_resource_checked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource.hpp, строка 1622 · function

```
unique_resource<typename std::decay<Resource>::type,typename std::decay<Deleter>::type> boost::scope::make_unique_resource_checked(Resource && res,Invalid const & invalid,Deleter && del)
```

AST · строки 1622–1635

```
1630 Операция — using unique_resource_type = unique_resource< typename std::decay< Resource >::type, typename std::decay< Deleter >::type >;
1631 Если (!(res == invalid))
1632   Возвращает unique_resource_type(static_cast< Resource&& >(res), static_cast< Deleter&& >(del))
1633 Иначе
1634   Возвращает unique_resource_type(default_resource_t(), static_cast< Deleter&& >(del))
```

<a id="sym-1744145"></a>

## boost::scope::make_unique_resource_checked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope/unique_resource_fwd.hpp, строка 35 · prototype

```
unique_resource<typename std::decay<Resource>::type,typename std::decay<Deleter>::type> boost::scope::make_unique_resource_checked(Resource && res,Invalid const & invalid,Deleter && del)
```

[Разбор связанной реализации](symbols-1745.md#sym-1744144)

<a id="sym-1744146"></a>

## boost::scope_exit::detail::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope_exit.hpp, строка 198 · function

```
void boost::scope_exit::detail::operator >(int,declared const &)
```

AST · строки 198–198

```
198 Пустое тело функции.
```

<a id="sym-1744147"></a>

## boost::scope_exit::detail::member::member

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope_exit.hpp, строка 231 · function

```
boost::scope_exit::detail::member::member(T & ref)
```

AST · строки 231–231

```
231 Инициализирует — : value(ref)
231 Пустое тело функции.
```

<a id="sym-1744148"></a>

## boost::scope_exit::detail::member::member

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope_exit.hpp, строка 240 · function

```
boost::scope_exit::detail::member::member(T & val)
```

AST · строки 240–240

```
240 Инициализирует — : value(val)
240 Пустое тело функции.
```

<a id="sym-1744149"></a>

## boost::scope_exit::detail::deref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope_exit.hpp, строка 244 · function

```
T & boost::scope_exit::detail::deref(T * p,ref_tag)
```

Границы Ctags · строки 244–244

```
244 Возвращает *p
```

<a id="sym-1744150"></a>

## boost::scope_exit::detail::deref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope_exit.hpp, строка 245 · function

```
T & boost::scope_exit::detail::deref(T & r,val_tag)
```

Границы Ctags · строки 245–245

```
245 Возвращает r
```

<a id="sym-1744151"></a>

## boost::scope_exit::detail::wrap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope_exit.hpp, строка 253 · prototype

```
wrapper<T> boost::scope_exit::detail::wrap(T &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1744152"></a>

## boost::scope_exit::aux::msvc_typeof_this::encode_counter::__if_exists

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope_exit.hpp, строка 357 · function

```
boost::scope_exit::aux::msvc_typeof_this::encode_counter::__if_exists(the_counter<N+256>)
```

AST · строки 357–360

```
358 Вызывает BOOST_STATIC_CONSTANT(unsigned, count=(encode_counter<T,N + 257>::count))
```

<a id="sym-1744153"></a>

## boost::scope_exit::aux::msvc_typeof_this::encode_counter::__if_not_exists

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope_exit.hpp, строка 361 · function

```
boost::scope_exit::aux::msvc_typeof_this::encode_counter::__if_not_exists(the_counter<N+256>)
```

AST · строки 361–388

```
362 Вложенное определение — __if_exists(the_counter<N + 64>) {
366 Вложенное определение — __if_not_exists(the_counter<N + 64>) {
```

<a id="sym-1744154"></a>

## boost::scope_exit::aux::msvc_typeof_this::encode_type::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope_exit.hpp, строка 462 · prototype

```
boost::scope_exit::aux::msvc_typeof_this::encode_type::BOOST_STATIC_CONSTANT(unsigned,value=encode_counter<T>::count)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1744155"></a>

## boost::scope_exit::aux::msvc_typeof_this::encode_type::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope_exit.hpp, строка 465 · prototype

```
boost::scope_exit::aux::msvc_typeof_this::encode_type::BOOST_STATIC_CONSTANT(unsigned,next=value+1)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1744156"></a>

## boost::scope_exit::aux::msvc_typeof_this::encode_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope_exit.hpp, строка 477 · prototype

```
boost::enable_if_<!boost::is_function<T>::value,typename sizer<T>::type>::type boost::scope_exit::aux::msvc_typeof_this::encode_start(T const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1744157"></a>

## boost::scope_exit::aux::msvc_typeof_this::encode_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope_exit.hpp, строка 483 · prototype

```
boost::enable_if_<boost::is_function<T>::value,typename sizer<T>::type>::type boost::scope_exit::aux::msvc_typeof_this::encode_start(T &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1744158"></a>

## boost::scope_exit::aux::msvc_typeof_this::typeof_register_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope_exit.hpp, строка 486 · prototype

```
msvc_register_type<T,Organizer> boost::scope_exit::aux::msvc_typeof_this::typeof_register_type(const T &,Organizer * =0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1744159"></a>

## boost::scope_exit::aux::guard::guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope_exit.hpp, строка 703 · function

```
boost::scope_exit::aux::guard::guard(This _this)
```

AST · строки 703–703

```
703 Инициализирует — : this_(_this)
703 Пустое тело функции.
```

<a id="sym-1744160"></a>

## boost::scope_exit::aux::guard::~guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope_exit.hpp, строка 704 · function

```
boost::scope_exit::aux::guard::~guard()
```

AST · строки 704–704

```
704 Если (f_)
704   Вызывает f_(this_)
```

<a id="sym-1744161"></a>

## boost::scope_exit::aux::guard::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope_exit.hpp, строка 706 · function

```
void boost::scope_exit::aux::guard::operator =(Lambda f)
```

Выполняет присваивание f_ из f. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 706–706

```
706 Записывает в f_ значение f
```

<a id="sym-1744162"></a>

## boost::scope_exit::aux::guard::~guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope_exit.hpp, строка 714 · function

```
boost::scope_exit::aux::guard::~guard()
```

AST · строки 714–714

```
714 Если (f_)
714   Вызывает f_()
```

<a id="sym-1744163"></a>

## boost::scope_exit::aux::guard::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/scope_exit.hpp, строка 716 · function

```
void boost::scope_exit::aux::guard::operator =(Lambda f)
```

Выполняет присваивание f_ из f. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 716–716

```
716 Записывает в f_ значение f
```

<a id="sym-1744164"></a>

## boost::serialization::serialize_adl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/access.hpp, строка 36 · prototype

```
void boost::serialization::serialize_adl(Archive &,T &,const unsigned int)
```

[Разбор связанной реализации](symbols-1745.md#sym-1744479)

Комментарий исходника

```
forward declarations
```

<a id="sym-1744165"></a>

## boost::serialization::access::member_save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/access.hpp, строка 85 · function

```
void boost::serialization::access::member_save(Archive & ar,T & t,const unsigned int file_version)
```

Передаёт управление t.save с аргументами ar, file_version. Сам вызов записан как отдельная инструкция.

AST · строки 85–92

```
91 Вызывает t.save(ar, file_version)
```

<a id="sym-1744166"></a>

## boost::serialization::access::member_load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/access.hpp, строка 94 · function

```
void boost::serialization::access::member_load(Archive & ar,T & t,const unsigned int file_version)
```

Передаёт управление t.load с аргументами ar, file_version. Сам вызов записан как отдельная инструкция.

AST · строки 94–100

```
99 Вызывает t.load(ar, file_version)
```

<a id="sym-1744167"></a>

## boost::serialization::access::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/access.hpp, строка 102 · function

```
void boost::serialization::access::serialize(Archive & ar,T & t,const unsigned int file_version)
```

Передаёт управление t.serialize с аргументами ar, file_version. Сам вызов записан как отдельная инструкция.

AST · строки 102–117

```
116 Вызывает t.serialize(ar, file_version)
```

<a id="sym-1744168"></a>

## boost::serialization::access::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/access.hpp, строка 119 · function

```
void boost::serialization::access::destroy(const T * t)
```

AST · строки 119–124

```
123 Операция — delete const_cast<T *>(t)
```

<a id="sym-1744169"></a>

## boost::serialization::access::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/access.hpp, строка 126 · function

```
void boost::serialization::access::construct(T * t)
```

AST · строки 126–131

```
130 Операция — ::new(t)T
```

<a id="sym-1744170"></a>

## boost::serialization::access::cast_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/access.hpp, строка 133 · function

```
T & boost::serialization::access::cast_reference(U & u)
```

Границы Ctags · строки 133–135

```
134 Возвращает static_cast<T &>(u)
```

<a id="sym-1744171"></a>

## boost::serialization::access::cast_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/access.hpp, строка 137 · function

```
T * boost::serialization::access::cast_pointer(U * u)
```

AST · строки 137–139

```
138 Возвращает static_cast<T *>(u)
```

<a id="sym-1744172"></a>

## boost::serialization::stl::archive_input_unordered_map::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/archive_input_unordered_map.hpp, строка 35 · function

```
void boost::serialization::stl::archive_input_unordered_map::operator ()(Archive & ar,Container & s,const unsigned int v)
```

AST · строки 35–54

```
40 Операция — typedef typename Container::value_type type;
41 Объявляет — detail::stack_construct<Archive, type> t(ar, v);
42 Операция — ar >> boost::serialization::make_nvp("item", t.reference())
43 Объявляет — std::pair<typename Container::const_iterator, bool> result = s.insert(boost::move(t.reference()));
48 Если (result.second)
49   Вызывает ar.reset_object_address( & (result.first->second), & t.reference().second )
```

<a id="sym-1744173"></a>

## boost::serialization::stl::archive_input_unordered_multimap::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/archive_input_unordered_map.hpp, строка 61 · function

```
void boost::serialization::stl::archive_input_unordered_multimap::operator ()(Archive & ar,Container & s,const unsigned int v)
```

AST · строки 61–78

```
66 Операция — typedef typename Container::value_type type;
67 Объявляет — detail::stack_construct<Archive, type> t(ar, v);
68 Операция — ar >> boost::serialization::make_nvp("item", t.reference())
69 Объявляет — typename Container::const_iterator result = s.insert(t.reference());
74 Вызывает ar.reset_object_address( & result->second, & t.reference() )
```

<a id="sym-1744174"></a>

## boost::serialization::stl::archive_input_unordered_set::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/archive_input_unordered_set.hpp, строка 34 · function

```
void boost::serialization::stl::archive_input_unordered_set::operator ()(Archive & ar,Container & s,const unsigned int v)
```

AST · строки 34–47

```
39 Операция — typedef typename Container::value_type type;
40 Объявляет — detail::stack_construct<Archive, type> t(ar, v);
42 Операция — ar >> boost::serialization::make_nvp("item", t.reference())
43 Объявляет — std::pair<typename Container::const_iterator, bool> result = s.insert(boost::move(t.reference()));
45 Если (result.second)
46   Вызывает ar.reset_object_address(& (* result.first), & t.reference())
```

<a id="sym-1744175"></a>

## boost::serialization::stl::archive_input_unordered_multiset::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/archive_input_unordered_set.hpp, строка 54 · function

```
void boost::serialization::stl::archive_input_unordered_multiset::operator ()(Archive & ar,Container & s,const unsigned int v)
```

AST · строки 54–65

```
59 Операция — typedef typename Container::value_type type;
60 Объявляет — detail::stack_construct<Archive, type> t(ar, v);
61 Операция — ar >> boost::serialization::make_nvp("item", t.reference())
62 Объявляет — typename Container::const_iterator result = s.insert(boost::move(t.reference()));
64 Вызывает ar.reset_object_address(& (* result), & t.reference())
```

<a id="sym-1744176"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/array.hpp, строка 36 · function

```
void boost::serialization::serialize(Archive & ar,std::array<T,N> & a,const unsigned int)
```

AST · строки 36–43

```
38 Операция — ar & boost::serialization::make_nvp( "elems", *static_cast<T (*)[N]>(static_cast<void *>(a.data())) )
```

<a id="sym-1744177"></a>

## boost::serialization::array_wrapper::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/array_wrapper.hpp, строка 34 · prototype

```
array_wrapper & boost::serialization::array_wrapper::operator =(const array_wrapper & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1744178"></a>

## boost::serialization::array_wrapper::array_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/array_wrapper.hpp, строка 41 · function

```
boost::serialization::array_wrapper::array_wrapper(const array_wrapper & rhs)
```

AST · строки 41–44

```
41 Инициализирует — : m_t(rhs.m_t), m_element_count(rhs.m_element_count)
44 Пустое тело функции.
```

<a id="sym-1744179"></a>

## boost::serialization::array_wrapper::array_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/array_wrapper.hpp, строка 46 · function

```
boost::serialization::array_wrapper::array_wrapper(T * t,std::size_t s)
```

AST · строки 46–49

```
46 Инициализирует — : m_t(t), m_element_count(s)
49 Пустое тело функции.
```

<a id="sym-1744180"></a>

## boost::serialization::array_wrapper::serialize_optimized

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/array_wrapper.hpp, строка 53 · function

```
void boost::serialization::array_wrapper::serialize_optimized(Archive & ar,const unsigned int,mpl::false_) const
```

AST · строки 53–60

```
56 Объявляет — std::size_t c = count();
57 Объявляет — T * t = address();
58 Цикл с условием — while(0 < c--)
59   Операция — ar & boost::serialization::make_nvp("item", *t++)
```

<a id="sym-1744181"></a>

## boost::serialization::array_wrapper::serialize_optimized

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/array_wrapper.hpp, строка 64 · function

```
void boost::serialization::array_wrapper::serialize_optimized(Archive & ar,const unsigned int version,mpl::true_)
```

Передаёт управление boost::serialization::split_member с аргументами ar, *this, version. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает boost::serialization::split_member(ar, *this, version)
```

<a id="sym-1744182"></a>

## boost::serialization::array_wrapper::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/array_wrapper.hpp, строка 71 · function

```
void boost::serialization::array_wrapper::save(Archive & ar,const unsigned int version) const
```

Передаёт управление ar.save_array с аргументами *this,version. Сам вызов записан как отдельная инструкция.

AST · строки 71–74

```
73 Вызывает ar.save_array(*this,version)
```

<a id="sym-1744183"></a>

## boost::serialization::array_wrapper::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/array_wrapper.hpp, строка 78 · function

```
void boost::serialization::array_wrapper::load(Archive & ar,const unsigned int version)
```

Передаёт управление ar.load_array с аргументами *this,version. Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает ar.load_array(*this,version)
```

<a id="sym-1744184"></a>

## boost::serialization::array_wrapper::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/array_wrapper.hpp, строка 85 · function

```
void boost::serialization::array_wrapper::serialize(Archive & ar,const unsigned int version)
```

AST · строки 85–92

```
87 Операция — typedef typename boost::serialization::use_array_optimization<Archive>::template apply< typename remove_const< T >::type >::type use_optimized;
91 Вызывает serialize_optimized(ar,version,use_optimized())
```

<a id="sym-1744185"></a>

## boost::serialization::array_wrapper::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/array_wrapper.hpp, строка 94 · function

```
T * boost::serialization::array_wrapper::address() const
```

AST · строки 94–97

```
96 Возвращает m_t
```

<a id="sym-1744186"></a>

## boost::serialization::array_wrapper::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/array_wrapper.hpp, строка 99 · function

```
std::size_t boost::serialization::array_wrapper::count() const
```

AST · строки 99–102

```
101 Возвращает m_element_count
```

<a id="sym-1744187"></a>

## boost::serialization::make_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/array_wrapper.hpp, строка 111 · function

```
const array_wrapper<T> boost::serialization::make_array(T * t,S s)
```

AST · строки 111–114

```
112 Объявляет — const array_wrapper< T > a(t, s);
113 Возвращает a
```

<a id="sym-1744188"></a>

## boost::serialization::detail::base_register::polymorphic::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/base_object.hpp, строка 64 · function

```
void const * boost::serialization::detail::base_register::polymorphic::invoke()
```

AST · строки 64–68

```
65 Объявляет — Base const * const b = 0;
66 Объявляет — Derived const * const d = 0;
67 Возвращает & void_cast_register(d, b)
```

<a id="sym-1744189"></a>

## boost::serialization::detail::base_register::non_polymorphic::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/base_object.hpp, строка 71 · function

```
void const * boost::serialization::detail::base_register::non_polymorphic::invoke()
```

AST · строки 71–73

```
72 Возвращает 0
```

<a id="sym-1744190"></a>

## boost::serialization::detail::base_register::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/base_object.hpp, строка 75 · function

```
void const * boost::serialization::detail::base_register::invoke()
```

AST · строки 75–82

```
76 Операция — typedef typename mpl::eval_if< is_polymorphic<Base>, mpl::identity<polymorphic>, mpl::identity<non_polymorphic> >::type type;
81 Возвращает type::invoke()
```

<a id="sym-1744191"></a>

## boost::serialization::base_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/base_object.hpp, строка 88 · function

```
detail::base_cast<Base,Derived>::type & boost::serialization::base_object(Derived & d)
```

AST · строки 88–95

```
90 Вызывает BOOST_STATIC_ASSERT(( is_base_and_derived<Base,Derived>::value))
91 Вызывает BOOST_STATIC_ASSERT(! is_pointer<Derived>::value)
92 Операция — typedef typename detail::base_cast<Base, Derived>::type type;
93 Вызывает detail::base_register<type, Derived>::invoke()
94 Возвращает access::cast_reference<type, Derived>(d)
```

<a id="sym-1744192"></a>

## boost::serialization::binary_object::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/binary_object.hpp, строка 45 · function

```
void boost::serialization::binary_object::save(Archive & ar,const unsigned int) const
```

Передаёт управление ar.save_binary с аргументами m_t, m_size. Сам вызов записан как отдельная инструкция.

AST · строки 45–47

```
46 Вызывает ar.save_binary(m_t, m_size)
```

<a id="sym-1744193"></a>

## boost::serialization::binary_object::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/binary_object.hpp, строка 49 · function

```
void boost::serialization::binary_object::load(Archive & ar,const unsigned int) const
```

AST · строки 49–51

```
50 Вызывает ar.load_binary(const_cast<void *>(m_t), m_size)
```

<a id="sym-1744194"></a>

## boost::serialization::binary_object::BOOST_SERIALIZATION_SPLIT_MEMBER

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/binary_object.hpp, строка 52 · function

```
boost::serialization::binary_object::BOOST_SERIALIZATION_SPLIT_MEMBER()
```

Границы Ctags · строки 52–57

```
54 Записывает в m_t значение rhs.m_t
55 Записывает в m_size значение rhs.m_size
56 Возвращает *this
```

<a id="sym-1744195"></a>

## boost::serialization::binary_object::binary_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/binary_object.hpp, строка 58 · function

```
boost::serialization::binary_object::binary_object(const void * const t,std::size_t size)
```

AST · строки 58–61

```
58 Инициализирует — : m_t(t), m_size(size)
61 Пустое тело функции.
```

<a id="sym-1744196"></a>

## boost::serialization::binary_object::binary_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/binary_object.hpp, строка 62 · function

```
boost::serialization::binary_object::binary_object(const binary_object & rhs)
```

AST · строки 62–65

```
62 Инициализирует — : m_t(rhs.m_t), m_size(rhs.m_size)
65 Пустое тело функции.
```

<a id="sym-1744197"></a>

## boost::serialization::make_binary_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/binary_object.hpp, строка 72 · function

```
const binary_object boost::serialization::make_binary_object(const void * t,std::size_t size)
```

Возвращает результат binary_object с аргументами t, size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–74

```
73 Возвращает binary_object(t, size)
```

<a id="sym-1744198"></a>

## boost::serialization::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/bitset.hpp, строка 30 · function

```
void boost::serialization::save(Archive & ar,std::bitset<size> const & t,const unsigned int)
```

AST · строки 30–41

```
35 Объявляет — const std::string bits = t.template to_string< std::string::value_type, std::string::traits_type, std::string::allocator_type >();
40 Операция — ar << BOOST_SERIALIZATION_NVP( bits )
```

<a id="sym-1744199"></a>

## boost::serialization::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/bitset.hpp, строка 44 · function

```
void boost::serialization::load(Archive & ar,std::bitset<size> & t,const unsigned int)
```

AST · строки 44–52

```
49 Объявляет — std::string bits;
50 Операция — ar >> BOOST_SERIALIZATION_NVP( bits )
51 Записывает в t значение std::bitset<size>(bits)
```

<a id="sym-1744200"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/bitset.hpp, строка 55 · function

```
void boost::serialization::serialize(Archive & ar,std::bitset<size> & t,const unsigned int version)
```

Передаёт управление boost::serialization::split_free с аргументами  ar, t, version . Сам вызов записан как отдельная инструкция.

AST · строки 55–61

```
60 Вызывает boost::serialization::split_free( ar, t, version )
```

<a id="sym-1744201"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/boost_array.hpp, строка 23 · function

```
void boost::serialization::serialize(Archive & ar,boost::array<T,N> & a,const unsigned int)
```

AST · строки 23–26

```
25 Операция — ar & boost::serialization::make_nvp("elems", a.elems)
```

<a id="sym-1744202"></a>

## boost::serialization::collection_size_type::collection_size_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/collection_size_type.hpp, строка 25 · function

```
boost::serialization::collection_size_type::collection_size_type()
```

AST · строки 25–25

```
25 Инициализирует — : t(0)
25 Пустое тело функции.
```

<a id="sym-1744203"></a>

## boost::serialization::collection_size_type::collection_size_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/collection_size_type.hpp, строка 26 · function

```
boost::serialization::collection_size_type::collection_size_type(const std::size_t & t_)
```

AST · строки 26–28

```
26 Инициализирует — : t(t_)
28 Пустое тело функции.
```

<a id="sym-1744204"></a>

## boost::serialization::collection_size_type::collection_size_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/collection_size_type.hpp, строка 29 · function

```
boost::serialization::collection_size_type::collection_size_type(const collection_size_type & t_)
```

AST · строки 29–31

```
29 Инициализирует — : t(t_.t)
31 Пустое тело функции.
```

<a id="sym-1744205"></a>

## boost::serialization::collection_size_type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/collection_size_type.hpp, строка 32 · function

```
collection_size_type & boost::serialization::collection_size_type::operator =(const collection_size_type & rhs)
```

Границы Ctags · строки 32–35

```
33 Записывает в t значение rhs.t
34 Возвращает *this
```

<a id="sym-1744206"></a>

## boost::serialization::collection_size_type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/collection_size_type.hpp, строка 36 · function

```
collection_size_type & boost::serialization::collection_size_type::operator =(const unsigned int & rhs)
```

Границы Ctags · строки 36–39

```
37 Записывает в t значение rhs
38 Возвращает *this
```

<a id="sym-1744207"></a>

## boost::serialization::collection_size_type::operator base_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/collection_size_type.hpp, строка 41 · function

```
boost::serialization::collection_size_type::operator base_type() const
```

Границы Ctags · строки 41–43

```
42 Возвращает t
```

<a id="sym-1744208"></a>

## boost::serialization::collection_size_type::operator base_type&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/collection_size_type.hpp, строка 45 · function

```
boost::serialization::collection_size_type::operator base_type&()
```

Границы Ctags · строки 45–47

```
46 Возвращает t
```

<a id="sym-1744209"></a>

## boost::serialization::collection_size_type::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/collection_size_type.hpp, строка 48 · function

```
bool boost::serialization::collection_size_type::operator ==(const collection_size_type & rhs) const
```

Результат определяет оператор == для левого операнда t и правого операнда rhs.t.

AST · строки 48–50

```
49 Возвращает t == rhs.t
```

<a id="sym-1744210"></a>

## boost::serialization::collection_size_type::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/collection_size_type.hpp, строка 51 · function

```
bool boost::serialization::collection_size_type::operator <(const collection_size_type & rhs) const
```

Результат определяет оператор < для левого операнда t и правого операнда rhs.t.

AST · строки 51–53

```
52 Возвращает t < rhs.t
```

<a id="sym-1744211"></a>

## boost::serialization::stl::collection_load_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/collections_load_imp.hpp, строка 62 · function

```
boost::enable_if<typename detail::is_default_constructible<typename T::value_type>,void>::type boost::serialization::stl::collection_load_impl(Archive & ar,T & t,collection_size_type count,item_version_type)
```

AST · строки 62–74

```
68 Вызывает t.resize(count)
69 Объявляет — typename T::iterator hint;
70 Записывает в hint значение t.begin()
71 Цикл с условием — while(count-- > 0)
72   Операция — ar >> boost::serialization::make_nvp("item", *hint++)
```

<a id="sym-1744212"></a>

## boost::serialization::stl::collection_load_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/collections_load_imp.hpp, строка 86 · function

```
boost::disable_if<typename detail::is_default_constructible<typename T::value_type>,void>::type boost::serialization::stl::collection_load_impl(Archive & ar,T & t,collection_size_type count,item_version_type item_version)
```

AST · строки 86–99

```
92 Вызывает t.clear()
93 Цикл с условием — while(count-- > 0)
94   Объявляет — detail::stack_construct<Archive, typename T::value_type> u(ar, item_version);
95   Операция — ar >> boost::serialization::make_nvp("item", u.reference())
96   Вызывает t.push_back(boost::move(u.reference()))
97   Вызывает ar.reset_object_address(& t.back() , u.address())
```

<a id="sym-1744213"></a>

## boost::serialization::stl::save_collection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/collections_save_imp.hpp, строка 38 · function

```
void boost::serialization::stl::save_collection(Archive & ar,const Container & s,collection_size_type count)
```

AST · строки 38–61

```
43 Операция — ar << BOOST_SERIALIZATION_NVP(count)
45 Объявляет — const item_version_type item_version( version<typename Container::value_type>::value );
49 Операция — ar << BOOST_SERIALIZATION_NVP(item_version)
51 Объявляет — typename Container::const_iterator it = s.begin();
52 Цикл с условием — while(count-- > 0)
54   Вызывает boost::serialization::save_construct_data_adl( ar, boost::addressof(*it), item_version )
59   Операция — ar << boost::serialization::make_nvp("item", *it++)
```

<a id="sym-1744214"></a>

## boost::serialization::stl::save_collection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/collections_save_imp.hpp, строка 64 · function

```
void boost::serialization::stl::save_collection(Archive & ar,const Container & s)
```

AST · строки 64–69

```
67 Объявляет — collection_size_type count(s.size());
68 Вызывает save_collection(ar, s, count)
```

<a id="sym-1744215"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/complex.hpp, строка 31 · function

```
void boost::serialization::serialize(Archive & ar,std::complex<T> & t,const unsigned int file_version)
```

Передаёт управление boost::serialization::split_free с аргументами ar, t, file_version. Сам вызов записан как отдельная инструкция.

AST · строки 31–37

```
36 Вызывает boost::serialization::split_free(ar, t, file_version)
```

<a id="sym-1744216"></a>

## boost::serialization::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/complex.hpp, строка 40 · function

```
void boost::serialization::save(Archive & ar,std::complex<T> const & t,const unsigned int)
```

AST · строки 40–49

```
45 Объявляет — const T re = t.real();
46 Объявляет — const T im = t.imag();
47 Операция — ar << boost::serialization::make_nvp("real", re)
48 Операция — ar << boost::serialization::make_nvp("imag", im)
```

<a id="sym-1744217"></a>

## boost::serialization::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/complex.hpp, строка 52 · function

```
void boost::serialization::load(Archive & ar,std::complex<T> & t,const unsigned int)
```

AST · строки 52–62

```
57 Объявляет — T re;
58 Объявляет — T im;
59 Операция — ar >> boost::serialization::make_nvp("real", re)
60 Операция — ar >> boost::serialization::make_nvp("imag", im)
61 Записывает в t значение std::complex< T >(re,im)
```

<a id="sym-1744218"></a>

## boost::serialization::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/deque.hpp, строка 32 · function

```
void boost::serialization::save(Archive & ar,const std::deque<U,Allocator> & t,const unsigned int)
```

AST · строки 32–40

```
37 Вызывает boost::serialization::stl::save_collection< Archive, std::deque<U, Allocator> >(ar, t)
```

<a id="sym-1744219"></a>

## boost::serialization::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/deque.hpp, строка 43 · function

```
void boost::serialization::load(Archive & ar,std::deque<U,Allocator> & t,const unsigned int)
```

AST · строки 43–59

```
48 Объявляет — const boost::serialization::library_version_type library_version( ar.get_library_version() );
52 Объявляет — item_version_type item_version(0);
53 Объявляет — collection_size_type count;
54 Операция — ar >> BOOST_SERIALIZATION_NVP(count)
55 Если (boost::serialization::library_version_type(3) < library_version)
56   Операция — ar >> BOOST_SERIALIZATION_NVP(item_version)
58 Вызывает stl::collection_load_impl(ar, t, count, item_version)
```

<a id="sym-1744220"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/deque.hpp, строка 64 · function

```
void boost::serialization::serialize(Archive & ar,std::deque<U,Allocator> & t,const unsigned int file_version)
```

Передаёт управление boost::serialization::split_free с аргументами ar, t, file_version. Сам вызов записан как отдельная инструкция.

AST · строки 64–70

```
69 Вызывает boost::serialization::split_free(ar, t, file_version)
```

<a id="sym-1744221"></a>

## boost_132::sp_scalar_constructor_hook

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_count_132.hpp, строка 54 · prototype

```
void boost_132::sp_scalar_constructor_hook(void * px,std::size_t size,void * pn)
```

Реализация для этой записи пока не установлена.

<a id="sym-1744222"></a>

## boost_132::sp_array_constructor_hook

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_count_132.hpp, строка 55 · prototype

```
void boost_132::sp_array_constructor_hook(void * px)
```

Реализация для этой записи пока не установлена.

<a id="sym-1744223"></a>

## boost_132::sp_scalar_destructor_hook

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_count_132.hpp, строка 56 · prototype

```
void boost_132::sp_scalar_destructor_hook(void * px,std::size_t size,void * pn)
```

Реализация для этой записи пока не установлена.

<a id="sym-1744224"></a>

## boost_132::sp_array_destructor_hook

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_count_132.hpp, строка 57 · prototype

```
void boost_132::sp_array_destructor_hook(void * px)
```

Реализация для этой записи пока не установлена.

<a id="sym-1744225"></a>

## boost_132::bad_weak_ptr::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_count_132.hpp, строка 73 · function

```
char const * boost_132::bad_weak_ptr::what() const
```

Границы Ctags · строки 73–76

```
75 Возвращает "boost::bad_weak_ptr"
```

<a id="sym-1744226"></a>

## boost_132::detail::sp_counted_base::sp_counted_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_count_132.hpp, строка 89 · function

```
boost_132::detail::sp_counted_base::sp_counted_base()
```

AST · строки 89–91

```
89 Инициализирует — : use_count_(1), weak_count_(1)
90 Пустое тело функции.
```

<a id="sym-1744227"></a>

## boost_132::detail::sp_counted_base::~sp_counted_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_count_132.hpp, строка 93 · function

```
boost_132::detail::sp_counted_base::~sp_counted_base()
```

AST · строки 93–95

```
94 Пустое тело функции.
```

<a id="sym-1744228"></a>

## boost_132::detail::sp_counted_base::dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_count_132.hpp, строка 100 · prototype

```
void boost_132::detail::sp_counted_base::dispose()
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1744229"></a>

## boost_132::detail::sp_counted_base::destruct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_count_132.hpp, строка 104 · function

```
void boost_132::detail::sp_counted_base::destruct()
```

AST · строки 104–107

```
106 Операция — delete this
```

<a id="sym-1744230"></a>

## boost_132::detail::sp_counted_base::get_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_count_132.hpp, строка 109 · prototype

```
void * boost_132::detail::sp_counted_base::get_deleter(std::type_info const & ti)
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1744231"></a>

## boost_132::detail::sp_counted_base::add_ref_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_count_132.hpp, строка 111 · function

```
void boost_132::detail::sp_counted_base::add_ref_copy()
```

AST · строки 111–117

```
113 Ветка препроцессора — #if defined(BOOST_HAS_THREADS)
114   Объявляет — mutex_type::scoped_lock lock(mtx_);
116 Операция — ++use_count_
```

<a id="sym-1744232"></a>

## boost_132::detail::sp_counted_base::add_ref_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_count_132.hpp, строка 119 · function

```
void boost_132::detail::sp_counted_base::add_ref_lock()
```

AST · строки 119–126

```
121 Ветка препроцессора — #if defined(BOOST_HAS_THREADS)
122   Объявляет — mutex_type::scoped_lock lock(mtx_);
124 Если (use_count_ == 0)
124   Вызывает boost::serialization::throw_exception(bad_weak_ptr())
125 Операция — ++use_count_
```

<a id="sym-1744233"></a>

## boost_132::detail::sp_counted_base::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_count_132.hpp, строка 128 · function

```
void boost_132::detail::sp_counted_base::release()
```

AST · строки 128–141

```
131 Ветка препроцессора — #if defined(BOOST_HAS_THREADS)
132   Объявляет — mutex_type::scoped_lock lock(mtx_);
134 Объявляет — long new_use_count = --use_count_;
136 Если (new_use_count != 0)
136   Завершает вызов без значения
139 Вызывает dispose()
140 Вызывает weak_release()
```

<a id="sym-1744234"></a>

## boost_132::detail::sp_counted_base::weak_add_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_count_132.hpp, строка 143 · function

```
void boost_132::detail::sp_counted_base::weak_add_ref()
```

AST · строки 143–149

```
145 Ветка препроцессора — #if defined(BOOST_HAS_THREADS)
146   Объявляет — mutex_type::scoped_lock lock(mtx_);
148 Операция — ++weak_count_
```

<a id="sym-1744235"></a>

## boost_132::detail::sp_counted_base::weak_release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_count_132.hpp, строка 151 · function

```
void boost_132::detail::sp_counted_base::weak_release()
```

AST · строки 151–166

```
153 Объявляет — long new_weak_count;
156 Ветка препроцессора — #if defined(BOOST_HAS_THREADS)
157   Объявляет — mutex_type::scoped_lock lock(mtx_);
159 Записывает в new_weak_count значение --weak_count_
162 Если (new_weak_count == 0)
164   Вызывает destruct()
```

<a id="sym-1744236"></a>

## boost_132::detail::sp_counted_base::use_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_count_132.hpp, строка 168 · function

```
long boost_132::detail::sp_counted_base::use_count() const
```

AST · строки 168–174

```
170 Ветка препроцессора — #if defined(BOOST_HAS_THREADS)
171   Объявляет — mutex_type::scoped_lock lock(mtx_);
173 Возвращает use_count_
```

<a id="sym-1744237"></a>

## boost_132::detail::sp_counted_base::sp_counted_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_count_132.hpp, строка 178 · prototype

```
boost_132::detail::sp_counted_base::sp_counted_base(sp_counted_base const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1744238"></a>

## boost_132::detail::sp_counted_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_count_132.hpp, строка 179 · prototype

```
sp_counted_base & boost_132::detail::sp_counted_base::operator =(sp_counted_base const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1744239"></a>

## boost_132::detail::cbi_call_constructor_hook

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_count_132.hpp, строка 191 · function

```
void boost_132::detail::cbi_call_constructor_hook(sp_counted_base * pn,T * px,boost::checked_deleter<T> const &)
```

AST · строки 191–194

```
193 Вызывает boost::sp_scalar_constructor_hook(px, sizeof(T), pn)
```

<a id="sym-1744240"></a>

## boost_132::detail::cbi_call_constructor_hook

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_count_132.hpp, строка 196 · function

```
void boost_132::detail::cbi_call_constructor_hook(sp_counted_base *,T * px,boost::checked_array_deleter<T> const &)
```

Передаёт управление boost::sp_array_constructor_hook с аргументами px. Сам вызов записан как отдельная инструкция.

AST · строки 196–199

```
198 Вызывает boost::sp_array_constructor_hook(px)
```

<a id="sym-1744241"></a>

## boost_132::detail::cbi_call_constructor_hook

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_count_132.hpp, строка 201 · function

```
void boost_132::detail::cbi_call_constructor_hook(sp_counted_base *,P const &,D const &,long)
```

AST · строки 201–203

```
202 Пустое тело функции.
```

<a id="sym-1744242"></a>

## boost_132::detail::cbi_call_destructor_hook

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_count_132.hpp, строка 205 · function

```
void boost_132::detail::cbi_call_destructor_hook(sp_counted_base * pn,T * px,boost::checked_deleter<T> const &)
```

AST · строки 205–208

```
207 Вызывает boost::sp_scalar_destructor_hook(px, sizeof(T), pn)
```

<a id="sym-1744243"></a>

## boost_132::detail::cbi_call_destructor_hook

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_count_132.hpp, строка 210 · function

```
void boost_132::detail::cbi_call_destructor_hook(sp_counted_base *,T * px,boost::checked_array_deleter<T> const &)
```

Передаёт управление boost::sp_array_destructor_hook с аргументами px. Сам вызов записан как отдельная инструкция.

AST · строки 210–213

```
212 Вызывает boost::sp_array_destructor_hook(px)
```

<a id="sym-1744244"></a>

## boost_132::detail::cbi_call_destructor_hook

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_count_132.hpp, строка 215 · function

```
void boost_132::detail::cbi_call_destructor_hook(sp_counted_base *,P const &,D const &,long)
```

AST · строки 215–217

```
216 Пустое тело функции.
```

<a id="sym-1744245"></a>

## boost_132::detail::sp_counted_base_impl::sp_counted_base_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_count_132.hpp, строка 235 · prototype

```
boost_132::detail::sp_counted_base_impl::sp_counted_base_impl(sp_counted_base_impl const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1744246"></a>

## boost_132::detail::sp_counted_base_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_count_132.hpp, строка 236 · prototype

```
sp_counted_base_impl & boost_132::detail::sp_counted_base_impl::operator =(sp_counted_base_impl const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1744247"></a>

## boost_132::detail::sp_counted_base_impl::sp_counted_base_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_count_132.hpp, строка 244 · function

```
boost_132::detail::sp_counted_base_impl::sp_counted_base_impl(P p,D d)
```

AST · строки 244–249

```
244 Инициализирует — : ptr(p), del(d)
246 Ветка препроцессора — #if defined(BOOST_SP_ENABLE_DEBUG_HOOKS)
247   Вызывает detail::cbi_call_constructor_hook(this, p, d, 0)
```

<a id="sym-1744248"></a>

## boost_132::detail::sp_counted_base_impl::dispose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_count_132.hpp, строка 251 · function

```
void boost_132::detail::sp_counted_base_impl::dispose()
```

AST · строки 251–257

```
253 Ветка препроцессора — #if defined(BOOST_SP_ENABLE_DEBUG_HOOKS)
254   Вызывает detail::cbi_call_destructor_hook(this, ptr, del, 0)
256 Вызывает del(ptr)
```

<a id="sym-1744249"></a>

## boost_132::detail::sp_counted_base_impl::get_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_count_132.hpp, строка 259 · function

```
void * boost_132::detail::sp_counted_base_impl::get_deleter(std::type_info const & ti)
```

AST · строки 259–262

```
261 Возвращает ti == typeid(D)? &del: 0
```

<a id="sym-1744250"></a>

## boost_132::detail::sp_counted_base_impl::operator new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_count_132.hpp, строка 266 · function

```
void * boost_132::detail::sp_counted_base_impl::operator new(std::size_t)
```

AST · строки 266–269

```
268 Возвращает std::allocator<this_type>().allocate(1, static_cast<this_type *>(0))
```

<a id="sym-1744251"></a>

## boost_132::detail::sp_counted_base_impl::operator delete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_count_132.hpp, строка 271 · function

```
void boost_132::detail::sp_counted_base_impl::operator delete(void * p)
```

AST · строки 271–274

```
273 Вызывает std::allocator<this_type>().deallocate(static_cast<this_type *>(p), 1)
```

<a id="sym-1744252"></a>

## boost_132::detail::sp_counted_base_impl::operator new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_count_132.hpp, строка 280 · function

```
void * boost_132::detail::sp_counted_base_impl::operator new(std::size_t)
```

AST · строки 280–283

```
282 Возвращает boost::detail::quick_allocator<this_type>::alloc()
```

<a id="sym-1744253"></a>

## boost_132::detail::sp_counted_base_impl::operator delete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_count_132.hpp, строка 285 · function

```
void boost_132::detail::sp_counted_base_impl::operator delete(void * p)
```

AST · строки 285–288

```
287 Вызывает boost::detail::quick_allocator<this_type>::dealloc(p)
```

<a id="sym-1744254"></a>

## boost_132::detail::shared_count::shared_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_count_132.hpp, строка 316 · function

```
boost_132::detail::shared_count::shared_count()
```

Границы Ctags · строки 316–321

```
320 Пустое тело функции.
```

<a id="sym-1744255"></a>

## boost_132::detail::shared_count::shared_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_count_132.hpp, строка 323 · function

```
boost_132::detail::shared_count::shared_count(P p,D d)
```

Границы Ctags · строки 323–351

```
328 Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
330   Защищённый блок — try
332     Записывает в pi_ значение new sp_counted_base_impl<P, D>(p, d)
334     Обработчик исключения — catch(...)
336       Вызывает d(p)
337       Выбрасывает исключение — throw;
340   Ветка препроцессора — #else
342     Записывает в pi_ значение new sp_counted_base_impl<P, D>(p, d)
344     Если (pi_ == 0)
346       Вызывает d(p)
347       Вызывает boost::serialization::throw_exception(std::bad_alloc())
```

<a id="sym-1744256"></a>

## boost_132::detail::shared_count::shared_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_count_132.hpp, строка 358 · function

```
boost_132::detail::shared_count::shared_count(std::auto_ptr<Y> & r)
```

AST · строки 358–368

```
358 Инициализирует — : pi_( new sp_counted_base_impl< Y *, boost::checked_deleter<Y> >(r.get(), boost::checked_deleter<Y>())) #if defined(BOOST_SP_ENABLE_DEBUG_HOOKS) , id_(shared_count_id)
367 Вызывает r.release()
```

<a id="sym-1744257"></a>

## boost_132::detail::shared_count::~shared_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_count_132.hpp, строка 372 · function

```
boost_132::detail::shared_count::~shared_count()
```

AST · строки 372–378

```
374 Если (pi_ != 0)
374   Вызывает pi_->release()
375 Ветка препроцессора — #if defined(BOOST_SP_ENABLE_DEBUG_HOOKS)
376   Записывает в id_ значение 0
```

<a id="sym-1744258"></a>

## boost_132::detail::shared_count::shared_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_count_132.hpp, строка 380 · function

```
boost_132::detail::shared_count::shared_count(shared_count const & r)
```

Границы Ctags · строки 380–386

```
385 Если (pi_ != 0)
385   Вызывает pi_->add_ref_copy()
```

<a id="sym-1744259"></a>

## boost_132::detail::shared_count::shared_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_count_132.hpp, строка 388 · prototype

```
boost_132::detail::shared_count::shared_count(weak_count const & r)
```

[Разбор связанной реализации](symbols-1745.md#sym-1744277)

<a id="sym-1744260"></a>

## boost_132::detail::shared_count::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_count_132.hpp, строка 390 · function

```
shared_count & boost_132::detail::shared_count::operator =(shared_count const & r)
```

Границы Ctags · строки 390–402

```
392 Объявляет — sp_counted_base * tmp = r.pi_;
394 Если (tmp != pi_)
396   Если (tmp != 0)
396     Вызывает tmp->add_ref_copy()
397   Если (pi_ != 0)
397     Вызывает pi_->release()
398   Записывает в pi_ значение tmp
401 Возвращает *this
```

<a id="sym-1744261"></a>

## boost_132::detail::shared_count::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_count_132.hpp, строка 404 · function

```
void boost_132::detail::shared_count::swap(shared_count & r)
```

AST · строки 404–409

```
406 Объявляет — sp_counted_base * tmp = r.pi_;
407 Записывает в r.pi_ значение pi_
408 Записывает в pi_ значение tmp
```

<a id="sym-1744262"></a>

## boost_132::detail::shared_count::use_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_count_132.hpp, строка 411 · function

```
long boost_132::detail::shared_count::use_count() const
```

AST · строки 411–414

```
413 Возвращает pi_ != 0? pi_->use_count(): 0
```

<a id="sym-1744263"></a>

## boost_132::detail::shared_count::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_count_132.hpp, строка 416 · function

```
bool boost_132::detail::shared_count::unique() const
```

AST · строки 416–419

```
418 Возвращает use_count() == 1
```

<a id="sym-1744264"></a>

## boost_132::detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_count_132.hpp, строка 421 · function

```
bool boost_132::detail::operator ==(shared_count const & a,shared_count const & b)
```

Результат определяет оператор == для левого операнда a.pi_ и правого операнда b.pi_.

AST · строки 421–424

```
423 Возвращает a.pi_ == b.pi_
```

<a id="sym-1744265"></a>

## boost_132::detail::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_count_132.hpp, строка 426 · function

```
bool boost_132::detail::operator <(shared_count const & a,shared_count const & b)
```

AST · строки 426–429

```
428 Возвращает std::less<sp_counted_base *>()(a.pi_, b.pi_)
```

<a id="sym-1744266"></a>

## boost_132::detail::shared_count::get_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_count_132.hpp, строка 431 · function

```
void * boost_132::detail::shared_count::get_deleter(std::type_info const & ti) const
```

AST · строки 431–434

```
433 Возвращает pi_? pi_->get_deleter(ti): 0
```

<a id="sym-1744267"></a>

## boost_132::detail::weak_count::weak_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_count_132.hpp, строка 456 · function

```
boost_132::detail::weak_count::weak_count()
```

Границы Ctags · строки 456–461

```
460 Пустое тело функции.
```

<a id="sym-1744268"></a>

## boost_132::detail::weak_count::weak_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_count_132.hpp, строка 463 · function

```
boost_132::detail::weak_count::weak_count(shared_count const & r)
```

Границы Ctags · строки 463–469

```
468 Если (pi_ != 0)
468   Вызывает pi_->weak_add_ref()
```

<a id="sym-1744269"></a>

## boost_132::detail::weak_count::weak_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_count_132.hpp, строка 471 · function

```
boost_132::detail::weak_count::weak_count(weak_count const & r)
```

Границы Ctags · строки 471–477

```
476 Если (pi_ != 0)
476   Вызывает pi_->weak_add_ref()
```

<a id="sym-1744270"></a>

## boost_132::detail::weak_count::~weak_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_count_132.hpp, строка 479 · function

```
boost_132::detail::weak_count::~weak_count()
```

AST · строки 479–485

```
481 Если (pi_ != 0)
481   Вызывает pi_->weak_release()
482 Ветка препроцессора — #if defined(BOOST_SP_ENABLE_DEBUG_HOOKS)
483   Записывает в id_ значение 0
```

<a id="sym-1744271"></a>

## boost_132::detail::weak_count::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_count_132.hpp, строка 487 · function

```
weak_count & boost_132::detail::weak_count::operator =(shared_count const & r)
```

Границы Ctags · строки 487–495

```
489 Объявляет — sp_counted_base * tmp = r.pi_;
490 Если (tmp != 0)
490   Вызывает tmp->weak_add_ref()
491 Если (pi_ != 0)
491   Вызывает pi_->weak_release()
492 Записывает в pi_ значение tmp
494 Возвращает *this
```

<a id="sym-1744272"></a>

## boost_132::detail::weak_count::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_count_132.hpp, строка 497 · function

```
weak_count & boost_132::detail::weak_count::operator =(weak_count const & r)
```

Границы Ctags · строки 497–505

```
499 Объявляет — sp_counted_base * tmp = r.pi_;
500 Если (tmp != 0)
500   Вызывает tmp->weak_add_ref()
501 Если (pi_ != 0)
501   Вызывает pi_->weak_release()
502 Записывает в pi_ значение tmp
504 Возвращает *this
```

<a id="sym-1744273"></a>

## boost_132::detail::weak_count::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_count_132.hpp, строка 507 · function

```
void boost_132::detail::weak_count::swap(weak_count & r)
```

AST · строки 507–512

```
509 Объявляет — sp_counted_base * tmp = r.pi_;
510 Записывает в r.pi_ значение pi_
511 Записывает в pi_ значение tmp
```

<a id="sym-1744274"></a>

## boost_132::detail::weak_count::use_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_count_132.hpp, строка 514 · function

```
long boost_132::detail::weak_count::use_count() const
```

AST · строки 514–517

```
516 Возвращает pi_ != 0? pi_->use_count(): 0
```

<a id="sym-1744275"></a>

## boost_132::detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_count_132.hpp, строка 519 · function

```
bool boost_132::detail::operator ==(weak_count const & a,weak_count const & b)
```

Результат определяет оператор == для левого операнда a.pi_ и правого операнда b.pi_.

AST · строки 519–522

```
521 Возвращает a.pi_ == b.pi_
```

<a id="sym-1744276"></a>

## boost_132::detail::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_count_132.hpp, строка 524 · function

```
bool boost_132::detail::operator <(weak_count const & a,weak_count const & b)
```

AST · строки 524–527

```
526 Возвращает std::less<sp_counted_base *>()(a.pi_, b.pi_)
```

<a id="sym-1744277"></a>

## boost_132::detail::shared_count::shared_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_count_132.hpp, строка 530 · function

```
boost_132::detail::shared_count::shared_count(weak_count const & r)
```

Границы Ctags · строки 530–543

```
535 Если (pi_ != 0)
537   Вызывает pi_->add_ref_lock()
539 Иначе
541   Вызывает boost::serialization::throw_exception(bad_weak_ptr())
```

<a id="sym-1744278"></a>

## boost_132::detail::sp_enable_shared_from_this

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_ptr_132.hpp, строка 86 · function

```
void boost_132::detail::sp_enable_shared_from_this(shared_count const & pn,enable_shared_from_this<T> const * pe,Y const * px)
```

AST · строки 86–89

```
88 Если (pe != 0)
88   Вызывает pe->_internal_weak_this._internal_assign(const_cast<Y*>(px), pn)
```

<a id="sym-1744279"></a>

## boost_132::detail::sp_enable_shared_from_this

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_ptr_132.hpp, строка 91 · function

```
void boost_132::detail::sp_enable_shared_from_this(shared_count const &,...)
```

AST · строки 91–93

```
92 Пустое тело функции.
```

<a id="sym-1744280"></a>

## boost_132::shared_ptr::shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_ptr_132.hpp, строка 119 · function

```
boost_132::shared_ptr::shared_ptr()
```

AST · строки 119–121

```
119 Инициализирует — : px(0), pn()
120 Пустое тело функции.
```

<a id="sym-1744281"></a>

## boost_132::shared_ptr::shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_ptr_132.hpp, строка 124 · function

```
boost_132::shared_ptr::shared_ptr(Y * p)
```

AST · строки 124–127

```
124 Инициализирует — : px(p), pn(p, boost::checked_deleter<Y>())
126 Вызывает detail::sp_enable_shared_from_this( pn, p, p )
```

<a id="sym-1744282"></a>

## boost_132::shared_ptr::shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_ptr_132.hpp, строка 135 · function

```
boost_132::shared_ptr::shared_ptr(Y * p,D d)
```

AST · строки 135–138

```
135 Инициализирует — : px(p), pn(p, d)
137 Вызывает detail::sp_enable_shared_from_this( pn, p, p )
```

<a id="sym-1744283"></a>

## boost_132::shared_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_ptr_132.hpp, строка 144 · function

```
shared_ptr & boost_132::shared_ptr::operator =(shared_ptr const & r)
```

Границы Ctags · строки 144–149

```
146 Записывает в px значение r.px
147 Записывает в pn значение r.pn
148 Возвращает *this
```

<a id="sym-1744284"></a>

## boost_132::shared_ptr::shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_ptr_132.hpp, строка 153 · function

```
boost_132::shared_ptr::shared_ptr(weak_ptr<Y> const & r)
```

AST · строки 153–157

```
153 Инициализирует — : pn(r.pn)
156 Записывает в px значение r.px
```

<a id="sym-1744285"></a>

## boost_132::shared_ptr::shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_ptr_132.hpp, строка 160 · function

```
boost_132::shared_ptr::shared_ptr(shared_ptr<Y> const & r)
```

AST · строки 160–162

```
160 Инициализирует — : px(r.px), pn(r.pn)
161 Пустое тело функции.
```

<a id="sym-1744286"></a>

## boost_132::shared_ptr::shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_ptr_132.hpp, строка 165 · function

```
boost_132::shared_ptr::shared_ptr(shared_ptr<Y> const & r,detail::static_cast_tag)
```

AST · строки 165–167

```
165 Инициализирует — : px(static_cast<element_type *>(r.px)), pn(r.pn)
166 Пустое тело функции.
```

<a id="sym-1744287"></a>

## boost_132::shared_ptr::shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_ptr_132.hpp, строка 170 · function

```
boost_132::shared_ptr::shared_ptr(shared_ptr<Y> const & r,detail::const_cast_tag)
```

AST · строки 170–172

```
170 Инициализирует — : px(const_cast<element_type *>(r.px)), pn(r.pn)
171 Пустое тело функции.
```

<a id="sym-1744288"></a>

## boost_132::shared_ptr::shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_ptr_132.hpp, строка 175 · function

```
boost_132::shared_ptr::shared_ptr(shared_ptr<Y> const & r,detail::dynamic_cast_tag)
```

AST · строки 175–181

```
175 Инициализирует — : px(dynamic_cast<element_type *>(r.px)), pn(r.pn)
177 Если (px == 0)
179   Записывает в pn значение detail::shared_count()
```

<a id="sym-1744289"></a>

## boost_132::shared_ptr::shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_ptr_132.hpp, строка 184 · function

```
boost_132::shared_ptr::shared_ptr(shared_ptr<Y> const & r,detail::polymorphic_cast_tag)
```

AST · строки 184–190

```
184 Инициализирует — : px(dynamic_cast<element_type *>(r.px)), pn(r.pn)
186 Если (px == 0)
188   Вызывает boost::serialization::throw_exception(std::bad_cast())
```

<a id="sym-1744290"></a>

## boost_132::shared_ptr::shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_ptr_132.hpp, строка 195 · function

```
boost_132::shared_ptr::shared_ptr(std::auto_ptr<Y> & r)
```

AST · строки 195–200

```
195 Инициализирует — : px(r.get()), pn()
197 Объявляет — Y * tmp = r.get();
198 Записывает в pn значение detail::shared_count(r)
199 Вызывает detail::sp_enable_shared_from_this( pn, tmp, tmp )
```

<a id="sym-1744291"></a>

## boost_132::shared_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_ptr_132.hpp, строка 207 · function

```
shared_ptr & boost_132::shared_ptr::operator =(shared_ptr<Y> const & r)
```

Границы Ctags · строки 207–212

```
209 Записывает в px значение r.px
210 Записывает в pn значение r.pn
211 Возвращает *this
```

<a id="sym-1744292"></a>

## boost_132::shared_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_ptr_132.hpp, строка 219 · function

```
shared_ptr & boost_132::shared_ptr::operator =(std::auto_ptr<Y> & r)
```

Границы Ctags · строки 219–223

```
221 Вызывает this_type(r).swap(*this)
222 Возвращает *this
```

<a id="sym-1744293"></a>

## boost_132::shared_ptr::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_ptr_132.hpp, строка 227 · function

```
void boost_132::shared_ptr::reset()
```

AST · строки 227–230

```
229 Вызывает this_type().swap(*this)
```

<a id="sym-1744294"></a>

## boost_132::shared_ptr::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_ptr_132.hpp, строка 232 · function

```
void boost_132::shared_ptr::reset(Y * p)
```

AST · строки 232–236

```
234 Вызывает BOOST_ASSERT(p == 0 || p != px)
235 Вызывает this_type(p).swap(*this)
```

<a id="sym-1744295"></a>

## boost_132::shared_ptr::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_ptr_132.hpp, строка 238 · function

```
void boost_132::shared_ptr::reset(Y * p,D d)
```

AST · строки 238–241

```
240 Вызывает this_type(p, d).swap(*this)
```

<a id="sym-1744296"></a>

## boost_132::shared_ptr::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_ptr_132.hpp, строка 243 · function

```
reference boost_132::shared_ptr::operator *() const
```

AST · строки 243–247

```
245 Вызывает BOOST_ASSERT(px != 0)
246 Возвращает *px
```

<a id="sym-1744297"></a>

## boost_132::shared_ptr::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_ptr_132.hpp, строка 249 · function

```
T * boost_132::shared_ptr::operator ->() const
```

AST · строки 249–253

```
251 Вызывает BOOST_ASSERT(px != 0)
252 Возвращает px
```

<a id="sym-1744298"></a>

## boost_132::shared_ptr::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_ptr_132.hpp, строка 255 · function

```
T * boost_132::shared_ptr::get() const
```

AST · строки 255–258

```
257 Возвращает px
```

<a id="sym-1744299"></a>

## boost_132::shared_ptr::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_ptr_132.hpp, строка 264 · function

```
boost_132::shared_ptr::operator bool() const
```

Результат определяет оператор != для левого операнда px и правого операнда 0.

Границы Ctags · строки 264–267

```
266 Возвращает px != 0
```

<a id="sym-1744300"></a>

## boost_132::shared_ptr::operator unspecified_bool_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_ptr_132.hpp, строка 272 · function

```
boost_132::shared_ptr::operator unspecified_bool_type() const
```

Границы Ctags · строки 272–275

```
274 Возвращает px == 0? 0: &this_type::get
```

<a id="sym-1744301"></a>

## boost_132::shared_ptr::operator unspecified_bool_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_ptr_132.hpp, строка 281 · function

```
boost_132::shared_ptr::operator unspecified_bool_type() const
```

Границы Ctags · строки 281–284

```
283 Возвращает px == 0? 0: &this_type::px
```

<a id="sym-1744302"></a>

## boost_132::shared_ptr::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_ptr_132.hpp, строка 290 · function

```
bool boost_132::shared_ptr::operator !() const
```

Результат определяет оператор == для левого операнда px и правого операнда 0.

AST · строки 290–293

```
292 Возвращает px == 0
```

<a id="sym-1744303"></a>

## boost_132::shared_ptr::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_ptr_132.hpp, строка 295 · function

```
bool boost_132::shared_ptr::unique() const
```

Возвращает результат pn.unique без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 295–298

```
297 Возвращает pn.unique()
```

<a id="sym-1744304"></a>

## boost_132::shared_ptr::use_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_ptr_132.hpp, строка 300 · function

```
long boost_132::shared_ptr::use_count() const
```

Возвращает результат pn.use_count без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 300–303

```
302 Возвращает pn.use_count()
```

<a id="sym-1744305"></a>

## boost_132::shared_ptr::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_ptr_132.hpp, строка 305 · function

```
void boost_132::shared_ptr::swap(shared_ptr<T> & other)
```

AST · строки 305–309

```
307 Вызывает std::swap(px, other.px)
308 Вызывает pn.swap(other.pn)
```

<a id="sym-1744306"></a>

## boost_132::shared_ptr::_internal_less

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_ptr_132.hpp, строка 311 · function

```
bool boost_132::shared_ptr::_internal_less(shared_ptr<Y> const & rhs) const
```

Результат определяет оператор < для левого операнда pn и правого операнда rhs.pn.

AST · строки 311–314

```
313 Возвращает pn < rhs.pn
```

<a id="sym-1744307"></a>

## boost_132::shared_ptr::_internal_get_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_ptr_132.hpp, строка 316 · function

```
void * boost_132::shared_ptr::_internal_get_deleter(std::type_info const & ti) const
```

Возвращает результат pn.get_deleter с аргументами ti. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 316–319

```
318 Возвращает pn.get_deleter(ti)
```

<a id="sym-1744308"></a>

## boost_132::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_ptr_132.hpp, строка 339 · function

```
bool boost_132::operator ==(shared_ptr<T> const & a,shared_ptr<U> const & b)
```

AST · строки 339–342

```
341 Возвращает a.get() == b.get()
```

<a id="sym-1744309"></a>

## boost_132::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_ptr_132.hpp, строка 344 · function

```
bool boost_132::operator !=(shared_ptr<T> const & a,shared_ptr<U> const & b)
```

AST · строки 344–347

```
346 Возвращает a.get() != b.get()
```

<a id="sym-1744310"></a>

## boost_132::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_ptr_132.hpp, строка 349 · function

```
bool boost_132::operator <(shared_ptr<T> const & a,shared_ptr<U> const & b)
```

Возвращает результат a._internal_less с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 349–352

```
351 Возвращает a._internal_less(b)
```

<a id="sym-1744311"></a>

## boost_132::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_ptr_132.hpp, строка 354 · function

```
void boost_132::swap(shared_ptr<T> & a,shared_ptr<T> & b)
```

Передаёт управление a.swap с аргументами b. Сам вызов записан как отдельная инструкция.

AST · строки 354–357

```
356 Вызывает a.swap(b)
```

<a id="sym-1744312"></a>

## boost_132::static_pointer_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_ptr_132.hpp, строка 359 · function

```
shared_ptr<T> boost_132::static_pointer_cast(shared_ptr<U> const & r)
```

AST · строки 359–362

```
361 Возвращает shared_ptr< T >(r, detail::static_cast_tag())
```

<a id="sym-1744313"></a>

## boost_132::const_pointer_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_ptr_132.hpp, строка 364 · function

```
shared_ptr<T> boost_132::const_pointer_cast(shared_ptr<U> const & r)
```

AST · строки 364–367

```
366 Возвращает shared_ptr< T >(r, detail::const_cast_tag())
```

<a id="sym-1744314"></a>

## boost_132::dynamic_pointer_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_ptr_132.hpp, строка 369 · function

```
shared_ptr<T> boost_132::dynamic_pointer_cast(shared_ptr<U> const & r)
```

AST · строки 369–372

```
371 Возвращает shared_ptr< T >(r, detail::dynamic_cast_tag())
```

<a id="sym-1744315"></a>

## boost_132::shared_static_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_ptr_132.hpp, строка 376 · function

```
shared_ptr<T> boost_132::shared_static_cast(shared_ptr<U> const & r)
```

AST · строки 376–379

```
378 Возвращает shared_ptr< T >(r, detail::static_cast_tag())
```

<a id="sym-1744316"></a>

## boost_132::shared_dynamic_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_ptr_132.hpp, строка 381 · function

```
shared_ptr<T> boost_132::shared_dynamic_cast(shared_ptr<U> const & r)
```

AST · строки 381–384

```
383 Возвращает shared_ptr< T >(r, detail::dynamic_cast_tag())
```

<a id="sym-1744317"></a>

## boost_132::shared_polymorphic_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_ptr_132.hpp, строка 386 · function

```
shared_ptr<T> boost_132::shared_polymorphic_cast(shared_ptr<U> const & r)
```

AST · строки 386–389

```
388 Возвращает shared_ptr< T >(r, detail::polymorphic_cast_tag())
```

<a id="sym-1744318"></a>

## boost_132::shared_polymorphic_downcast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_ptr_132.hpp, строка 391 · function

```
shared_ptr<T> boost_132::shared_polymorphic_downcast(shared_ptr<U> const & r)
```

AST · строки 391–395

```
393 Вызывает BOOST_ASSERT(dynamic_cast<T *>(r.get()) == r.get())
394 Возвращает shared_static_cast< T >(r)
```

<a id="sym-1744319"></a>

## boost_132::get_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_ptr_132.hpp, строка 399 · function

```
T * boost_132::get_pointer(shared_ptr<T> const & p)
```

Возвращает результат p.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 399–402

```
401 Возвращает p.get()
```

<a id="sym-1744320"></a>

## boost_132::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_ptr_132.hpp, строка 407 · function

```
std::basic_ostream<E,T> & boost_132::operator <<(std::basic_ostream<E,T> & os,shared_ptr<Y> const & p)
```

Границы Ctags · строки 407–411

```
409 Операция — os << p.get()
410 Возвращает os
```

<a id="sym-1744321"></a>

## boost_132::get_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_ptr_132.hpp, строка 420 · function

```
D * boost_132::get_deleter(shared_ptr<T> const & p)
```

AST · строки 420–424

```
422 Объявляет — void const * q = p._internal_get_deleter(typeid(D));
423 Возвращает const_cast<D *>(static_cast<D const *>(q))
```

<a id="sym-1744322"></a>

## boost_132::get_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_ptr_132.hpp, строка 428 · function

```
D * boost_132::get_deleter(shared_ptr<T> const & p)
```

AST · строки 428–431

```
430 Возвращает static_cast<D *>(p._internal_get_deleter(typeid(D)))
```

<a id="sym-1744323"></a>

## boost::shared_ptr::shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_ptr_nmt_132.hpp, строка 44 · function

```
boost::shared_ptr::shared_ptr(T * p=0)
```

AST · строки 44–69

```
44 Инициализирует — : px(p)
46 Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
48   Защищённый блок — try // prevent leak if new throws
50     Записывает в pn значение new count_type(1)
52     Обработчик исключения — catch(...)
54       Вызывает boost::checked_delete(p)
55       Выбрасывает исключение — throw;
58   Ветка препроцессора — #else
60     Записывает в pn значение new count_type(1)
62     Если (pn == 0)
64       Вызывает boost::checked_delete(p)
65       Вызывает boost::serialization::throw_exception(std::bad_alloc())
```

<a id="sym-1744324"></a>

## boost::shared_ptr::~shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_ptr_nmt_132.hpp, строка 71 · function

```
boost::shared_ptr::~shared_ptr()
```

AST · строки 71–78

```
73 Если (--*pn == 0)
75   Вызывает boost::checked_delete(px)
76   Операция — delete pn
```

<a id="sym-1744325"></a>

## boost::shared_ptr::shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_ptr_nmt_132.hpp, строка 80 · function

```
boost::shared_ptr::shared_ptr(shared_ptr const & r)
```

AST · строки 80–84

```
80 Инициализирует — : px(r.px)
82 Записывает в pn значение r.pn
83 Операция — ++*pn
```

<a id="sym-1744326"></a>

## boost::shared_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_ptr_nmt_132.hpp, строка 86 · function

```
shared_ptr & boost::shared_ptr::operator =(shared_ptr const & r)
```

Границы Ctags · строки 86–90

```
88 Вызывает shared_ptr(r).swap(*this)
89 Возвращает *this
```

<a id="sym-1744327"></a>

## boost::shared_ptr::shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_ptr_nmt_132.hpp, строка 94 · function

```
boost::shared_ptr::shared_ptr(std::auto_ptr<T> & r)
```

AST · строки 94–98

```
96 Записывает в pn значение new count_type(1)
97 Записывает в px значение r.release()
```

<a id="sym-1744328"></a>

## boost::shared_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_ptr_nmt_132.hpp, строка 100 · function

```
shared_ptr & boost::shared_ptr::operator =(std::auto_ptr<T> & r)
```

Границы Ctags · строки 100–104

```
102 Вызывает shared_ptr(r).swap(*this)
103 Возвращает *this
```

<a id="sym-1744329"></a>

## boost::shared_ptr::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_ptr_nmt_132.hpp, строка 108 · function

```
void boost::shared_ptr::reset(T * p=0)
```

AST · строки 108–112

```
110 Вызывает BOOST_ASSERT(p == 0 || p != px)
111 Вызывает shared_ptr(p).swap(*this)
```

<a id="sym-1744330"></a>

## boost::shared_ptr::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_ptr_nmt_132.hpp, строка 114 · function

```
T & boost::shared_ptr::operator *() const
```

Границы Ctags · строки 114–118

```
116 Вызывает BOOST_ASSERT(px != 0)
117 Возвращает *px
```

<a id="sym-1744331"></a>

## boost::shared_ptr::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_ptr_nmt_132.hpp, строка 120 · function

```
T * boost::shared_ptr::operator ->() const
```

AST · строки 120–124

```
122 Вызывает BOOST_ASSERT(px != 0)
123 Возвращает px
```

<a id="sym-1744332"></a>

## boost::shared_ptr::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_ptr_nmt_132.hpp, строка 126 · function

```
T * boost::shared_ptr::get() const
```

AST · строки 126–129

```
128 Возвращает px
```

<a id="sym-1744333"></a>

## boost::shared_ptr::use_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_ptr_nmt_132.hpp, строка 131 · function

```
long boost::shared_ptr::use_count() const
```

AST · строки 131–134

```
133 Возвращает *pn
```

<a id="sym-1744334"></a>

## boost::shared_ptr::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_ptr_nmt_132.hpp, строка 136 · function

```
bool boost::shared_ptr::unique() const
```

AST · строки 136–139

```
138 Возвращает *pn == 1
```

<a id="sym-1744335"></a>

## boost::shared_ptr::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_ptr_nmt_132.hpp, строка 141 · function

```
void boost::shared_ptr::swap(shared_ptr<T> & other)
```

AST · строки 141–145

```
143 Вызывает std::swap(px, other.px)
144 Вызывает std::swap(pn, other.pn)
```

<a id="sym-1744336"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_ptr_nmt_132.hpp, строка 153 · function

```
bool boost::operator ==(shared_ptr<T> const & a,shared_ptr<U> const & b)
```

AST · строки 153–156

```
155 Возвращает a.get() == b.get()
```

<a id="sym-1744337"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_ptr_nmt_132.hpp, строка 158 · function

```
bool boost::operator !=(shared_ptr<T> const & a,shared_ptr<U> const & b)
```

AST · строки 158–161

```
160 Возвращает a.get() != b.get()
```

<a id="sym-1744338"></a>

## boost::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_ptr_nmt_132.hpp, строка 163 · function

```
bool boost::operator <(shared_ptr<T> const & a,shared_ptr<T> const & b)
```

AST · строки 163–166

```
165 Возвращает std::less<T*>()(a.get(), b.get())
```

<a id="sym-1744339"></a>

## boost::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_ptr_nmt_132.hpp, строка 168 · function

```
void boost::swap(shared_ptr<T> & a,shared_ptr<T> & b)
```

Передаёт управление a.swap с аргументами b. Сам вызов записан как отдельная инструкция.

AST · строки 168–171

```
170 Вызывает a.swap(b)
```

<a id="sym-1744340"></a>

## boost::get_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/shared_ptr_nmt_132.hpp, строка 175 · function

```
T * boost::get_pointer(shared_ptr<T> const & p)
```

Возвращает результат p.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–178

```
177 Возвращает p.get()
```

<a id="sym-1744341"></a>

## boost::serialization::detail::stack_allocate::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/stack_constructor.hpp, строка 31 · function

```
T * boost::serialization::detail::stack_allocate::address()
```

AST · строки 31–33

```
32 Возвращает static_cast<T*>(storage_.address())
```

<a id="sym-1744342"></a>

## boost::serialization::detail::stack_allocate::reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/stack_constructor.hpp, строка 34 · function

```
T & boost::serialization::detail::stack_allocate::reference()
```

Границы Ctags · строки 34–36

```
35 Возвращает * address()
```

<a id="sym-1744343"></a>

## boost::serialization::detail::stack_construct::stack_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/stack_constructor.hpp, строка 49 · function

```
boost::serialization::detail::stack_construct::stack_construct(Archive & ar,const unsigned int version)
```

AST · строки 49–56

```
51 Вызывает boost::serialization::load_construct_data_adl( ar, this->address(), version )
```

<a id="sym-1744344"></a>

## boost::serialization::detail::stack_construct::~stack_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/detail/stack_constructor.hpp, строка 57 · function

```
boost::serialization::detail::stack_construct::~stack_construct()
```

AST · строки 57–59

```
58 Вызывает this->address()->~T()
```

<a id="sym-1744345"></a>

## boost::archive::detail::export_impl::enable_load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/export.hpp, строка 61 · function

```
const basic_pointer_iserializer & boost::archive::detail::export_impl::enable_load(mpl::true_)
```

AST · строки 61–65

```
62 Возвращает boost::serialization::singleton< pointer_iserializer<Archive, Serializable> >::get_const_instance()
```

<a id="sym-1744346"></a>

## boost::archive::detail::export_impl::enable_save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/export.hpp, строка 68 · function

```
const basic_pointer_oserializer & boost::archive::detail::export_impl::enable_save(mpl::true_)
```

AST · строки 68–72

```
69 Возвращает boost::serialization::singleton< pointer_oserializer<Archive, Serializable> >::get_const_instance()
```

<a id="sym-1744347"></a>

## boost::archive::detail::export_impl::enable_load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/export.hpp, строка 73 · function

```
void boost::archive::detail::export_impl::enable_load(mpl::false_)
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-1744348"></a>

## boost::archive::detail::export_impl::enable_save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/export.hpp, строка 74 · function

```
void boost::archive::detail::export_impl::enable_save(mpl::false_)
```

AST · строки 74–74

```
74 Пустое тело функции.
```

<a id="sym-1744349"></a>

## boost::archive::detail::ptr_serialization_support::instantiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/export.hpp, строка 86 · prototype

```
BOOST_DLLEXPORT void boost::archive::detail::ptr_serialization_support::instantiate()
```

[Разбор связанной реализации](symbols-1745.md#sym-1744350)

<a id="sym-1744350"></a>

## boost::archive::detail::ptr_serialization_support::instantiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/export.hpp, строка 97 · function

```
BOOST_DLLEXPORT void boost::archive::detail::ptr_serialization_support::instantiate()
```

AST с фрагментами · строки 97–106

```
99 Фрагмент с неоднозначным синтаксисом — export_impl<Archive,Serializable>::enable_save( typename Archive::is_saving() )
101 Операция — ;
103 Фрагмент с неоднозначным синтаксисом — export_impl<Archive,Serializable>::enable_load( typename Archive::is_loading() )
105 Операция — ;
```

<a id="sym-1744351"></a>

## boost::archive::detail::extra_detail::guid_initializer::export_guid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/export.hpp, строка 117 · function

```
void boost::archive::detail::extra_detail::guid_initializer::export_guid(mpl::false_) const
```

AST · строки 117–122

```
121 Вызывает instantiate_ptr_serialization((T*)0, 0, adl_tag())
```

<a id="sym-1744352"></a>

## boost::archive::detail::extra_detail::guid_initializer::export_guid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/export.hpp, строка 123 · function

```
void boost::archive::detail::extra_detail::guid_initializer::export_guid(mpl::true_) const
```

AST · строки 123–124

```
123 Пустое тело функции.
```

<a id="sym-1744353"></a>

## boost::archive::detail::extra_detail::guid_initializer::export_guid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/export.hpp, строка 125 · function

```
guid_initializer const & boost::archive::detail::extra_detail::guid_initializer::export_guid() const
```

Границы Ctags · строки 125–133

```
126 Вызывает BOOST_STATIC_WARNING(boost::is_polymorphic< T >::value)
131 Вызывает export_guid(boost::serialization::is_abstract< T >())
132 Возвращает *this
```

<a id="sym-1744354"></a>

## boost::serialization::extended_type_info::is_less_than

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/extended_type_info.hpp, строка 54 · prototype

```
bool boost::serialization::extended_type_info::is_less_than(const extended_type_info &) const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1744355"></a>

## boost::serialization::extended_type_info::is_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/extended_type_info.hpp, строка 55 · prototype

```
bool boost::serialization::extended_type_info::is_equal(const extended_type_info &) const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1744356"></a>

## boost::serialization::extended_type_info::key_unregister

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/extended_type_info.hpp, строка 59 · prototype

```
BOOST_SERIALIZATION_DECL void boost::serialization::extended_type_info::key_unregister() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1744357"></a>

## boost::serialization::extended_type_info::key_register

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/extended_type_info.hpp, строка 60 · prototype

```
BOOST_SERIALIZATION_DECL void boost::serialization::extended_type_info::key_register() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1744358"></a>

## boost::serialization::extended_type_info::extended_type_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/extended_type_info.hpp, строка 64 · prototype

```
BOOST_SERIALIZATION_DECL boost::serialization::extended_type_info::extended_type_info(const unsigned int type_info_key,const char * key)
```

Комментарий исходника

```
this class can't be used as is. It's just the
common functionality for all type_info replacement
systems.  Hence, make these protected
```

<a id="sym-1744359"></a>

## boost::serialization::extended_type_info::~extended_type_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/extended_type_info.hpp, строка 68 · prototype

```
BOOST_SERIALIZATION_DECL boost::serialization::extended_type_info::~extended_type_info()
```

Реализация для этой записи пока не установлена.

<a id="sym-1744360"></a>

## boost::serialization::extended_type_info::get_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/extended_type_info.hpp, строка 70 · function

```
const char * boost::serialization::extended_type_info::get_key() const
```

AST · строки 70–72

```
71 Возвращает m_key
```

<a id="sym-1744361"></a>

## boost::serialization::extended_type_info::get_debug_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/extended_type_info.hpp, строка 73 · prototype

```
const char * boost::serialization::extended_type_info::get_debug_info() const
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1744362"></a>

## boost::serialization::extended_type_info::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/extended_type_info.hpp, строка 74 · prototype

```
BOOST_SERIALIZATION_DECL bool boost::serialization::extended_type_info::operator <(const extended_type_info & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1744363"></a>

## boost::serialization::extended_type_info::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/extended_type_info.hpp, строка 75 · prototype

```
BOOST_SERIALIZATION_DECL bool boost::serialization::extended_type_info::operator ==(const extended_type_info & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1744364"></a>

## boost::serialization::extended_type_info::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/extended_type_info.hpp, строка 76 · function

```
bool boost::serialization::extended_type_info::operator !=(const extended_type_info & rhs) const
```

AST · строки 76–78

```
77 Возвращает !(operator==(rhs))
```

<a id="sym-1744365"></a>

## boost::serialization::extended_type_info::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/extended_type_info.hpp, строка 82 · prototype

```
BOOST_SERIALIZATION_DECL const extended_type_info * boost::serialization::extended_type_info::find(const char * key)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 122](symbols-1745.md#sym-1744379)

<a id="sym-1744366"></a>

## boost::serialization::extended_type_info::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/extended_type_info.hpp, строка 84 · prototype

```
void * boost::serialization::extended_type_info::construct(unsigned int=0,...) const
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1744367"></a>

## boost::serialization::extended_type_info::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/extended_type_info.hpp, строка 85 · prototype

```
void boost::serialization::extended_type_info::destroy(void const * const) const
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1744368"></a>

## boost::serialization::ext::guid_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/extended_type_info.hpp, строка 95 · function

```
const char * boost::serialization::ext::guid_impl::call()
```

AST · строки 95–98

```
97 Возвращает NULL
```

<a id="sym-1744369"></a>

## boost::serialization::guid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/extended_type_info.hpp, строка 103 · function

```
const char * boost::serialization::guid()
```

AST · строки 103–105

```
104 Возвращает ext::guid_impl<T>::call()
```

<a id="sym-1744370"></a>

## boost::serialization::no_rtti_system::extended_type_info_no_rtti_0::extended_type_info_no_rtti_0

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/extended_type_info_no_rtti.hpp, строка 61 · prototype

```
BOOST_SERIALIZATION_DECL boost::serialization::no_rtti_system::extended_type_info_no_rtti_0::extended_type_info_no_rtti_0(const char * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1744371"></a>

## boost::serialization::no_rtti_system::extended_type_info_no_rtti_0::~extended_type_info_no_rtti_0

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/extended_type_info_no_rtti.hpp, строка 62 · prototype

```
BOOST_SERIALIZATION_DECL boost::serialization::no_rtti_system::extended_type_info_no_rtti_0::~extended_type_info_no_rtti_0()
```

Реализация для этой записи пока не установлена.

<a id="sym-1744372"></a>

## boost::serialization::no_rtti_system::extended_type_info_no_rtti_0::is_less_than

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/extended_type_info_no_rtti.hpp, строка 65 · prototype

```
BOOST_SERIALIZATION_DECL bool boost::serialization::no_rtti_system::extended_type_info_no_rtti_0::is_less_than(const boost::serialization::extended_type_info & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1744373"></a>

## boost::serialization::no_rtti_system::extended_type_info_no_rtti_0::is_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/extended_type_info_no_rtti.hpp, строка 67 · prototype

```
BOOST_SERIALIZATION_DECL bool boost::serialization::no_rtti_system::extended_type_info_no_rtti_0::is_equal(const boost::serialization::extended_type_info & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1744374"></a>

## boost::serialization::extended_type_info_no_rtti::action::defined::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/extended_type_info_no_rtti.hpp, строка 80 · function

```
const char * boost::serialization::extended_type_info_no_rtti::action::defined::invoke()
```

AST · строки 80–82

```
81 Возвращает guid< T >()
```

<a id="sym-1744375"></a>

## boost::serialization::extended_type_info_no_rtti::action::undefined::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/extended_type_info_no_rtti.hpp, строка 90 · prototype

```
const char * boost::serialization::extended_type_info_no_rtti::action::undefined::invoke()
```

Реализация для этой записи пока не установлена.

<a id="sym-1744376"></a>

## boost::serialization::extended_type_info_no_rtti::action::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/extended_type_info_no_rtti.hpp, строка 92 · function

```
const char * boost::serialization::extended_type_info_no_rtti::action::invoke()
```

AST · строки 92–100

```
93 Операция — typedef typename boost::mpl::if_c< tf, defined, undefined >::type type;
99 Возвращает type::invoke()
```

<a id="sym-1744377"></a>

## boost::serialization::extended_type_info_no_rtti::extended_type_info_no_rtti

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/extended_type_info_no_rtti.hpp, строка 103 · function

```
boost::serialization::extended_type_info_no_rtti::extended_type_info_no_rtti()
```

AST · строки 103–108

```
103 Инициализирует — : no_rtti_system::extended_type_info_no_rtti_0( action<guid_defined< T >::value >::invoke())
107 Вызывает key_register()
```

<a id="sym-1744378"></a>

## boost::serialization::extended_type_info_no_rtti::~extended_type_info_no_rtti

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/extended_type_info_no_rtti.hpp, строка 109 · function

```
boost::serialization::extended_type_info_no_rtti::~extended_type_info_no_rtti()
```

Передаёт управление key_unregister без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 109–111

```
110 Вызывает key_unregister()
```

<a id="sym-1744379"></a>

## boost::serialization::extended_type_info_no_rtti::get_derived_extended_type_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/extended_type_info_no_rtti.hpp, строка 113 · function

```
const extended_type_info * boost::serialization::extended_type_info_no_rtti::get_derived_extended_type_info(const T & t) const
```

AST · строки 113–123

```
119 Вызывает BOOST_STATIC_WARNING(boost::is_polymorphic< T >::value)
120 Объявляет — const char * derived_key = t.get_key();
121 Вызывает BOOST_ASSERT(NULL != derived_key)
122 Возвращает boost::serialization::extended_type_info::find(derived_key)
```

<a id="sym-1744380"></a>

## boost::serialization::extended_type_info_no_rtti::get_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/extended_type_info_no_rtti.hpp, строка 124 · function

```
const char * boost::serialization::extended_type_info_no_rtti::get_key() const
```

AST · строки 124–126

```
125 Возвращает action<guid_defined< T >::value >::invoke()
```

<a id="sym-1744381"></a>

## boost::serialization::extended_type_info_no_rtti::get_debug_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/extended_type_info_no_rtti.hpp, строка 127 · function

```
const char * boost::serialization::extended_type_info_no_rtti::get_debug_info() const
```

AST · строки 127–129

```
128 Возвращает action<guid_defined< T >::value >::invoke()
```

<a id="sym-1744382"></a>

## boost::serialization::extended_type_info_no_rtti::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/extended_type_info_no_rtti.hpp, строка 130 · function

```
void * boost::serialization::extended_type_info_no_rtti::construct(unsigned int count,...) const
```

AST · строки 130–150

```
132 Объявляет — std::va_list ap;
133 Вызывает va_start(ap, count)
134 Выбор ветви — switch(count)
135   Ветка 0
136     Возвращает factory<typename boost::remove_const< T >::type, 0>(ap)
137   Ветка 1
138     Возвращает factory<typename boost::remove_const< T >::type, 1>(ap)
139   Ветка 2
140     Возвращает factory<typename boost::remove_const< T >::type, 2>(ap)
141   Ветка 3
142     Возвращает factory<typename boost::remove_const< T >::type, 3>(ap)
143   Ветка 4
144     Возвращает factory<typename boost::remove_const< T >::type, 4>(ap)
145   Ветка default
146     Вызывает BOOST_ASSERT(false)
148     Возвращает NULL
```

<a id="sym-1744383"></a>

## boost::serialization::extended_type_info_no_rtti::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/extended_type_info_no_rtti.hpp, строка 151 · function

```
void boost::serialization::extended_type_info_no_rtti::destroy(void const * const p) const
```

AST · строки 151–156

```
152 Вызывает boost::serialization::access::destroy( static_cast<T const *>(p) )
```

<a id="sym-1744384"></a>

## boost::serialization::typeid_system::extended_type_info_typeid_0::get_debug_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/extended_type_info_typeid.hpp, строка 55 · function

```
const char * boost::serialization::typeid_system::extended_type_info_typeid_0::get_debug_info() const
```

AST · строки 55–59

```
56 Если (static_cast<const std::type_info *>(0) == m_ti)
57   Возвращает static_cast<const char *>(0)
58 Возвращает m_ti->name()
```

<a id="sym-1744385"></a>

## boost::serialization::typeid_system::extended_type_info_typeid_0::extended_type_info_typeid_0

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/extended_type_info_typeid.hpp, строка 62 · prototype

```
BOOST_SERIALIZATION_DECL boost::serialization::typeid_system::extended_type_info_typeid_0::extended_type_info_typeid_0(const char * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1744386"></a>

## boost::serialization::typeid_system::extended_type_info_typeid_0::~extended_type_info_typeid_0

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/extended_type_info_typeid.hpp, строка 63 · prototype

```
BOOST_SERIALIZATION_DECL boost::serialization::typeid_system::extended_type_info_typeid_0::~extended_type_info_typeid_0()
```

Реализация для этой записи пока не установлена.

<a id="sym-1744387"></a>

## boost::serialization::typeid_system::extended_type_info_typeid_0::type_register

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/extended_type_info_typeid.hpp, строка 64 · prototype

```
BOOST_SERIALIZATION_DECL void boost::serialization::typeid_system::extended_type_info_typeid_0::type_register(const std::type_info & ti)
```

Реализация для этой записи пока не установлена.

<a id="sym-1744388"></a>

## boost::serialization::typeid_system::extended_type_info_typeid_0::type_unregister

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/extended_type_info_typeid.hpp, строка 65 · prototype

```
BOOST_SERIALIZATION_DECL void boost::serialization::typeid_system::extended_type_info_typeid_0::type_unregister()
```

Реализация для этой записи пока не установлена.

<a id="sym-1744389"></a>

## boost::serialization::typeid_system::extended_type_info_typeid_0::get_extended_type_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/extended_type_info_typeid.hpp, строка 67 · prototype

```
BOOST_SERIALIZATION_DECL const extended_type_info * boost::serialization::typeid_system::extended_type_info_typeid_0::get_extended_type_info(const std::type_info & ti) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1744390"></a>

## boost::serialization::typeid_system::extended_type_info_typeid_0::is_less_than

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/extended_type_info_typeid.hpp, строка 70 · prototype

```
BOOST_SERIALIZATION_DECL bool boost::serialization::typeid_system::extended_type_info_typeid_0::is_less_than(const extended_type_info & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1744391"></a>

## boost::serialization::typeid_system::extended_type_info_typeid_0::is_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/extended_type_info_typeid.hpp, строка 72 · prototype

```
BOOST_SERIALIZATION_DECL bool boost::serialization::typeid_system::extended_type_info_typeid_0::is_equal(const extended_type_info & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1744392"></a>

## boost::serialization::typeid_system::extended_type_info_typeid_0::get_typeid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/extended_type_info_typeid.hpp, строка 73 · function

```
const std::type_info & boost::serialization::typeid_system::extended_type_info_typeid_0::get_typeid() const
```

Границы Ctags · строки 73–75

```
74 Возвращает *m_ti
```

<a id="sym-1744393"></a>

## boost::serialization::extended_type_info_typeid::extended_type_info_typeid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/extended_type_info_typeid.hpp, строка 86 · function

```
boost::serialization::extended_type_info_typeid::extended_type_info_typeid()
```

AST · строки 86–93

```
86 Инициализирует — : typeid_system::extended_type_info_typeid_0( boost::serialization::guid< T >() )
91 Вызывает type_register(typeid(T))
92 Вызывает key_register()
```

<a id="sym-1744394"></a>

## boost::serialization::extended_type_info_typeid::~extended_type_info_typeid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/extended_type_info_typeid.hpp, строка 94 · function

```
boost::serialization::extended_type_info_typeid::~extended_type_info_typeid()
```

AST · строки 94–97

```
95 Вызывает key_unregister()
96 Вызывает type_unregister()
```

<a id="sym-1744395"></a>

## boost::serialization::extended_type_info_typeid::get_derived_extended_type_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/extended_type_info_typeid.hpp, строка 101 · function

```
const extended_type_info * boost::serialization::extended_type_info_typeid::get_derived_extended_type_info(const T & t) const
```

AST · строки 101–109

```
104 Вызывает BOOST_STATIC_WARNING(boost::is_polymorphic< T >::value)
105 Возвращает typeid_system::extended_type_info_typeid_0::get_extended_type_info( typeid(t) )
```

<a id="sym-1744396"></a>

## boost::serialization::extended_type_info_typeid::get_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/extended_type_info_typeid.hpp, строка 110 · function

```
const char * boost::serialization::extended_type_info_typeid::get_key() const
```

AST · строки 110–112

```
111 Возвращает boost::serialization::guid< T >()
```

<a id="sym-1744397"></a>

## boost::serialization::extended_type_info_typeid::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/extended_type_info_typeid.hpp, строка 113 · function

```
void * boost::serialization::extended_type_info_typeid::construct(unsigned int count,...) const
```

AST · строки 113–133

```
115 Объявляет — std::va_list ap;
116 Вызывает va_start(ap, count)
117 Выбор ветви — switch(count)
118   Ветка 0
119     Возвращает factory<typename boost::remove_const< T >::type, 0>(ap)
120   Ветка 1
121     Возвращает factory<typename boost::remove_const< T >::type, 1>(ap)
122   Ветка 2
123     Возвращает factory<typename boost::remove_const< T >::type, 2>(ap)
124   Ветка 3
125     Возвращает factory<typename boost::remove_const< T >::type, 3>(ap)
126   Ветка 4
127     Возвращает factory<typename boost::remove_const< T >::type, 4>(ap)
128   Ветка default
129     Вызывает BOOST_ASSERT(false)
131     Возвращает NULL
```

<a id="sym-1744398"></a>

## boost::serialization::extended_type_info_typeid::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/extended_type_info_typeid.hpp, строка 134 · function

```
void boost::serialization::extended_type_info_typeid::destroy(void const * const p) const
```

AST · строки 134–139

```
135 Вызывает boost::serialization::access::destroy( static_cast<T const *>(p) )
```

<a id="sym-1744399"></a>

## boost::serialization::factory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/factory.hpp, строка 37 · function

```
T * boost::serialization::factory(std::va_list)
```

AST · строки 37–41

```
38 Вызывает BOOST_ASSERT(false)
40 Возвращает NULL
```

<a id="sym-1744400"></a>

## boost::serialization::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/forward_list.hpp, строка 39 · function

```
void boost::serialization::save(Archive & ar,const std::forward_list<U,Allocator> & t,const unsigned int)
```

AST · строки 39–49

```
44 Объявляет — const collection_size_type count(std::distance(t.cbegin(), t.cend()));
45 Вызывает boost::serialization::stl::save_collection< Archive, std::forward_list<U, Allocator> >(ar, t, count)
```

<a id="sym-1744401"></a>

## boost::serialization::stl::collection_load_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/forward_list.hpp, строка 64 · function

```
boost::disable_if<typename detail::is_default_constructible<typename std::forward_list<T,Allocator>::value_type>,void>::type boost::serialization::stl::collection_load_impl(Archive & ar,std::forward_list<T,Allocator> & t,collection_size_type count,item_version_type item_version)
```

AST · строки 64–83

```
70 Вызывает t.clear()
71 Объявляет — boost::serialization::detail::stack_construct<Archive, T> u(ar, item_version);
72 Операция — ar >> boost::serialization::make_nvp("item", u.reference())
73 Вызывает t.push_front(boost::move(u.reference()))
74 Объявляет — typename std::forward_list<T, Allocator>::iterator last;
75 Записывает в last значение t.begin()
76 Вызывает ar.reset_object_address(&(*t.begin()) , & u.reference())
77 Цикл с условием — while(--count > 0)
78   Объявляет — detail::stack_construct<Archive, T> u(ar, item_version);
79   Операция — ar >> boost::serialization::make_nvp("item", u.reference())
80   Записывает в last значение t.insert_after(last, boost::move(u.reference()))
81   Вызывает ar.reset_object_address(&(*last) , & u.reference())
```

<a id="sym-1744402"></a>

## boost::serialization::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/forward_list.hpp, строка 88 · function

```
void boost::serialization::load(Archive & ar,std::forward_list<U,Allocator> & t,const unsigned int)
```

AST · строки 88–104

```
93 Объявляет — const boost::serialization::library_version_type library_version( ar.get_library_version() );
97 Объявляет — item_version_type item_version(0);
98 Объявляет — collection_size_type count;
99 Операция — ar >> BOOST_SERIALIZATION_NVP(count)
100 Если (boost::serialization::library_version_type(3) < library_version)
101   Операция — ar >> BOOST_SERIALIZATION_NVP(item_version)
103 Вызывает stl::collection_load_impl(ar, t, count, item_version)
```

<a id="sym-1744403"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/forward_list.hpp, строка 109 · function

```
void boost::serialization::serialize(Archive & ar,std::forward_list<U,Allocator> & t,const unsigned int file_version)
```

Передаёт управление boost::serialization::split_free с аргументами ar, t, file_version. Сам вызов записан как отдельная инструкция.

AST · строки 109–115

```
114 Вызывает boost::serialization::split_free(ar, t, file_version)
```

<a id="sym-1744404"></a>

## boost::serialization::stl::load_hash_collection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/hash_collections_load_imp.hpp, строка 33 · function

```
void boost::serialization::stl::load_hash_collection(Archive & ar,Container & s)
```

AST · строки 33–69

```
35 Объявляет — collection_size_type count;
36 Объявляет — collection_size_type bucket_count;
37 Объявляет — boost::serialization::item_version_type item_version(0);
38 Объявляет — boost::serialization::library_version_type library_version( ar.get_library_version() );
42 Если (boost::serialization::library_version_type(6) != library_version)
43   Операция — ar >> BOOST_SERIALIZATION_NVP(count)
44   Операция — ar >> BOOST_SERIALIZATION_NVP(bucket_count)
46 Иначе
51   Объявляет — unsigned int c;
52   Объявляет — unsigned int bc;
53   Операция — ar >> BOOST_SERIALIZATION_NVP(c)
54   Записывает в count значение c
55   Операция — ar >> BOOST_SERIALIZATION_NVP(bc)
56   Записывает в bucket_count значение bc
58 Если (boost::serialization::library_version_type(3) < library_version)
59   Операция — ar >> BOOST_SERIALIZATION_NVP(item_version)
61 Вызывает s.clear()
62 Ветка препроцессора — #if ! defined(__MWERKS__)
63   Вызывает s.resize(bucket_count)
65 Объявляет — InputFunction ifunc;
66 Цикл с условием — while(count-- > 0)
67   Вызывает ifunc(ar, s, item_version)
```

<a id="sym-1744405"></a>

## boost::serialization::stl::save_hash_collection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/hash_collections_save_imp.hpp, строка 37 · function

```
void boost::serialization::stl::save_hash_collection(Archive & ar,const Container & s)
```

AST · строки 37–91

```
39 Объявляет — collection_size_type count(s.size());
40 Объявляет — const collection_size_type bucket_count(s.bucket_count());
41 Объявляет — const item_version_type item_version( version<typename Container::value_type>::value );
45 Ветка препроцессора — #if 0
49   Объявляет — boost::serialization::library_version_type library_version( ar.get_library_version() );
53   Если (boost::serialization::library_version_type(6) != library_version)
54     Операция — ar << BOOST_SERIALIZATION_NVP(count)
55     Операция — ar << BOOST_SERIALIZATION_NVP(bucket_count)
57   Иначе
62     Объявляет — const unsigned int c = count;
63     Объявляет — const unsigned int bc = bucket_count;
64     Операция — ar << BOOST_SERIALIZATION_NVP(c)
65     Операция — ar << BOOST_SERIALIZATION_NVP(bc)
67   Если (boost::serialization::library_version_type(3) < library_version)
71     Операция — ar << BOOST_SERIALIZATION_NVP(item_version)
73   Ветка препроцессора — #else
74     Операция — ar << BOOST_SERIALIZATION_NVP(count)
75     Операция — ar << BOOST_SERIALIZATION_NVP(bucket_count)
76     Операция — ar << BOOST_SERIALIZATION_NVP(item_version)
79 Объявляет — typename Container::const_iterator it = s.begin();
80 Цикл с условием — while(count-- > 0)
82   Вызывает boost::serialization::save_construct_data_adl( ar, &(*it), boost::serialization::version< typename Container::value_type >::value )
89   Операция — ar << boost::serialization::make_nvp("item", *it++)
```

<a id="sym-1744406"></a>

## boost::serialization::stl::archive_input_hash_map::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/hash_map.hpp, строка 39 · function

```
void boost::serialization::stl::archive_input_hash_map::operator ()(Archive & ar,Container & s,const unsigned int v)
```

AST · строки 39–59

```
44 Операция — typedef typename Container::value_type type;
45 Объявляет — detail::stack_construct<Archive, type> t(ar, v);
47 Операция — ar >> boost::serialization::make_nvp("item", t.reference())
48 Объявляет — std::pair<typename Container::const_iterator, bool> result = s.insert(boost::move(t.reference()));
53 Если (result.second)
54   Вызывает ar.reset_object_address( & (result.first->second), & t.reference().second )
```

<a id="sym-1744407"></a>

## boost::serialization::stl::archive_input_hash_multimap::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/hash_map.hpp, строка 66 · function

```
void boost::serialization::stl::archive_input_hash_multimap::operator ()(Archive & ar,Container & s,const unsigned int v)
```

AST · строки 66–84

```
71 Операция — typedef typename Container::value_type type;
72 Объявляет — detail::stack_construct<Archive, type> t(ar, v);
74 Операция — ar >> boost::serialization::make_nvp("item", t.reference())
75 Объявляет — typename Container::const_iterator result = s.insert(boost::move(t.reference()));
80 Вызывает ar.reset_object_address( & result->second, & t.reference() )
```

<a id="sym-1744408"></a>

## boost::serialization::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/hash_map.hpp, строка 97 · function

```
void boost::serialization::save(Archive & ar,const BOOST_STD_EXTENSION_NAMESPACE::hash_map<Key,T,HashFcn,EqualKey,Allocator> & t,const unsigned int file_version)
```

AST · строки 97–110

```
104 Вызывает boost::serialization::stl::save_hash_collection< Archive, BOOST_STD_EXTENSION_NAMESPACE::hash_map< Key, T, HashFcn, EqualKey, Allocator > >(ar, t)
```

<a id="sym-1744409"></a>

## boost::serialization::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/hash_map.hpp, строка 120 · function

```
void boost::serialization::load(Archive & ar,BOOST_STD_EXTENSION_NAMESPACE::hash_map<Key,T,HashFcn,EqualKey,Allocator> & t,const unsigned int file_version)
```

AST · строки 120–139

```
127 Вызывает boost::serialization::stl::load_hash_collection< Archive, BOOST_STD_EXTENSION_NAMESPACE::hash_map< Key, T, HashFcn, EqualKey, Allocator >, boost::serialization::stl::archive_input_hash_map< Archive, BOOST_STD_EXTENSION_NAMESPACE::hash_map< Key, T, HashFcn, EqualKey, Allocator > > >(ar, t)
```

<a id="sym-1744410"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/hash_map.hpp, строка 151 · function

```
void boost::serialization::serialize(Archive & ar,BOOST_STD_EXTENSION_NAMESPACE::hash_map<Key,T,HashFcn,EqualKey,Allocator> & t,const unsigned int file_version)
```

Передаёт управление boost::serialization::split_free с аргументами ar, t, file_version. Сам вызов записан как отдельная инструкция.

AST · строки 151–159

```
158 Вызывает boost::serialization::split_free(ar, t, file_version)
```

<a id="sym-1744411"></a>

## boost::serialization::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/hash_map.hpp, строка 170 · function

```
void boost::serialization::save(Archive & ar,const BOOST_STD_EXTENSION_NAMESPACE::hash_multimap<Key,T,HashFcn,EqualKey,Allocator> & t,const unsigned int file_version)
```

AST · строки 170–183

```
177 Вызывает boost::serialization::stl::save_hash_collection< Archive, BOOST_STD_EXTENSION_NAMESPACE::hash_multimap< Key, T, HashFcn, EqualKey, Allocator > >(ar, t)
```

<a id="sym-1744412"></a>

## boost::serialization::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/hash_map.hpp, строка 193 · function

```
void boost::serialization::load(Archive & ar,BOOST_STD_EXTENSION_NAMESPACE::hash_multimap<Key,T,HashFcn,EqualKey,Allocator> & t,const unsigned int file_version)
```

AST · строки 193–212

```
200 Вызывает boost::serialization::stl::load_hash_collection< Archive, BOOST_STD_EXTENSION_NAMESPACE::hash_multimap< Key, T, HashFcn, EqualKey, Allocator >, boost::serialization::stl::archive_input_hash_multimap< Archive, BOOST_STD_EXTENSION_NAMESPACE::hash_multimap< Key, T, HashFcn, EqualKey, Allocator > > >(ar, t)
```

<a id="sym-1744413"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/hash_map.hpp, строка 224 · function

```
void boost::serialization::serialize(Archive & ar,BOOST_STD_EXTENSION_NAMESPACE::hash_multimap<Key,T,HashFcn,EqualKey,Allocator> & t,const unsigned int file_version)
```

Передаёт управление boost::serialization::split_free с аргументами ar, t, file_version. Сам вызов записан как отдельная инструкция.

AST · строки 224–232

```
231 Вызывает boost::serialization::split_free(ar, t, file_version)
```

<a id="sym-1744414"></a>

## boost::serialization::stl::archive_input_hash_set::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/hash_set.hpp, строка 38 · function

```
void boost::serialization::stl::archive_input_hash_set::operator ()(Archive & ar,Container & s,const unsigned int v)
```

AST · строки 38–51

```
43 Операция — typedef typename Container::value_type type;
44 Объявляет — detail::stack_construct<Archive, type> t(ar, v);
46 Операция — ar >> boost::serialization::make_nvp("item", t.reference())
47 Объявляет — std::pair<typename Container::const_iterator, bool> result = s.insert(boost::move(t.reference()));
49 Если (result.second)
50   Вызывает ar.reset_object_address(& (* result.first), & t.reference())
```

<a id="sym-1744415"></a>

## boost::serialization::stl::archive_input_hash_multiset::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/hash_set.hpp, строка 58 · function

```
void boost::serialization::stl::archive_input_hash_multiset::operator ()(Archive & ar,Container & s,const unsigned int v)
```

AST · строки 58–70

```
63 Операция — typedef typename Container::value_type type;
64 Объявляет — detail::stack_construct<Archive, type> t(ar, v);
66 Операция — ar >> boost::serialization::make_nvp("item", t.reference())
67 Объявляет — typename Container::const_iterator result = s.insert(boost::move(t.reference()));
69 Вызывает ar.reset_object_address(& (* result), & t.reference())
```

<a id="sym-1744416"></a>

## boost::serialization::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/hash_set.hpp, строка 82 · function

```
void boost::serialization::save(Archive & ar,const BOOST_STD_EXTENSION_NAMESPACE::hash_set<Key,HashFcn,EqualKey,Allocator> & t,const unsigned int file_version)
```

AST · строки 82–95

```
89 Вызывает boost::serialization::stl::save_hash_collection< Archive, BOOST_STD_EXTENSION_NAMESPACE::hash_set< Key, HashFcn, EqualKey, Allocator > >(ar, t)
```

<a id="sym-1744417"></a>

## boost::serialization::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/hash_set.hpp, строка 104 · function

```
void boost::serialization::load(Archive & ar,BOOST_STD_EXTENSION_NAMESPACE::hash_set<Key,HashFcn,EqualKey,Allocator> & t,const unsigned int file_version)
```

AST · строки 104–123

```
111 Вызывает boost::serialization::stl::load_hash_collection< Archive, BOOST_STD_EXTENSION_NAMESPACE::hash_set< Key, HashFcn, EqualKey, Allocator >, boost::serialization::stl::archive_input_hash_set< Archive, BOOST_STD_EXTENSION_NAMESPACE::hash_set< Key, HashFcn, EqualKey, Allocator > > >(ar, t)
```

<a id="sym-1744418"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/hash_set.hpp, строка 134 · function

```
void boost::serialization::serialize(Archive & ar,BOOST_STD_EXTENSION_NAMESPACE::hash_set<Key,HashFcn,EqualKey,Allocator> & t,const unsigned int file_version)
```

Передаёт управление boost::serialization::split_free с аргументами ar, t, file_version. Сам вызов записан как отдельная инструкция.

AST · строки 134–142

```
141 Вызывает boost::serialization::split_free(ar, t, file_version)
```

<a id="sym-1744419"></a>

## boost::serialization::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/hash_set.hpp, строка 152 · function

```
void boost::serialization::save(Archive & ar,const BOOST_STD_EXTENSION_NAMESPACE::hash_multiset<Key,HashFcn,EqualKey,Allocator> & t,const unsigned int file_version)
```

AST · строки 152–165

```
159 Вызывает boost::serialization::stl::save_hash_collection< Archive, BOOST_STD_EXTENSION_NAMESPACE::hash_multiset< Key, HashFcn, EqualKey, Allocator > >(ar, t)
```

<a id="sym-1744420"></a>

## boost::serialization::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/hash_set.hpp, строка 174 · function

```
void boost::serialization::load(Archive & ar,BOOST_STD_EXTENSION_NAMESPACE::hash_multiset<Key,HashFcn,EqualKey,Allocator> & t,const unsigned int file_version)
```

AST · строки 174–193

```
181 Вызывает boost::serialization::stl::load_hash_collection< Archive, BOOST_STD_EXTENSION_NAMESPACE::hash_multiset< Key, HashFcn, EqualKey, Allocator >, boost::serialization::stl::archive_input_hash_multiset< Archive, BOOST_STD_EXTENSION_NAMESPACE::hash_multiset< Key, HashFcn, EqualKey, Allocator > > >(ar, t)
```

<a id="sym-1744421"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/hash_set.hpp, строка 204 · function

```
void boost::serialization::serialize(Archive & ar,BOOST_STD_EXTENSION_NAMESPACE::hash_multiset<Key,HashFcn,EqualKey,Allocator> & t,const unsigned int file_version)
```

Передаёт управление boost::serialization::split_free с аргументами ar, t, file_version. Сам вызов записан как отдельная инструкция.

AST · строки 204–212

```
211 Вызывает boost::serialization::split_free(ar, t, file_version)
```

<a id="sym-1744422"></a>

## boost::serialization::item_version_type::item_version_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/item_version_type.hpp, строка 31 · function

```
boost::serialization::item_version_type::item_version_type()
```

AST · строки 31–31

```
31 Инициализирует — : t(0)
31 Пустое тело функции.
```

<a id="sym-1744423"></a>

## boost::serialization::item_version_type::item_version_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/item_version_type.hpp, строка 32 · function

```
boost::serialization::item_version_type::item_version_type(const unsigned int t_)
```

AST · строки 32–34

```
32 Инициализирует — : t(t_)
33 Вызывает BOOST_ASSERT(t_ <= boost::integer_traits<base_type>::const_max)
```

<a id="sym-1744424"></a>

## boost::serialization::item_version_type::item_version_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/item_version_type.hpp, строка 35 · function

```
boost::serialization::item_version_type::item_version_type(const item_version_type & t_)
```

AST · строки 35–37

```
35 Инициализирует — : t(t_.t)
37 Пустое тело функции.
```

<a id="sym-1744425"></a>

## boost::serialization::item_version_type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/item_version_type.hpp, строка 38 · function

```
item_version_type & boost::serialization::item_version_type::operator =(item_version_type rhs)
```

Границы Ctags · строки 38–41

```
39 Записывает в t значение rhs.t
40 Возвращает *this
```

<a id="sym-1744426"></a>

## boost::serialization::item_version_type::operator base_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/item_version_type.hpp, строка 43 · function

```
boost::serialization::item_version_type::operator base_type() const
```

Границы Ctags · строки 43–45

```
44 Возвращает t
```

<a id="sym-1744427"></a>

## boost::serialization::item_version_type::operator base_type&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/item_version_type.hpp, строка 47 · function

```
boost::serialization::item_version_type::operator base_type&()
```

Границы Ctags · строки 47–49

```
48 Возвращает t
```

<a id="sym-1744428"></a>

## boost::serialization::item_version_type::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/item_version_type.hpp, строка 50 · function

```
bool boost::serialization::item_version_type::operator ==(const item_version_type & rhs) const
```

Результат определяет оператор == для левого операнда t и правого операнда rhs.t.

AST · строки 50–52

```
51 Возвращает t == rhs.t
```

<a id="sym-1744429"></a>

## boost::serialization::item_version_type::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/item_version_type.hpp, строка 53 · function

```
bool boost::serialization::item_version_type::operator <(const item_version_type & rhs) const
```

Результат определяет оператор < для левого операнда t и правого операнда rhs.t.

AST · строки 53–55

```
54 Возвращает t < rhs.t
```

<a id="sym-1744430"></a>

## boost::serialization::implementation_level_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/level.hpp, строка 79 · prototype

```
boost::serialization::implementation_level_impl::BOOST_STATIC_CONSTANT(int,value=type::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

Комментарий исходника

```
vc 7.1 doesn't like enums here
```

<a id="sym-1744431"></a>

## boost::serialization::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/level.hpp, строка 89 · function

```
bool boost::serialization::operator >=(implementation_level<T> t,enum level_type l)
```

AST · строки 89–92

```
91 Возвращает t.value >= (int)l
```

<a id="sym-1744432"></a>

## boost::serialization::library_version_type::library_version_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/library_version_type.hpp, строка 41 · function

```
boost::serialization::library_version_type::library_version_type()
```

AST · строки 41–41

```
41 Инициализирует — : t(0)
41 Пустое тело функции.
```

<a id="sym-1744433"></a>

## boost::serialization::library_version_type::library_version_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/library_version_type.hpp, строка 42 · function

```
boost::serialization::library_version_type::library_version_type(const unsigned int & t_)
```

AST · строки 42–44

```
42 Инициализирует — : t(t_)
43 Вызывает BOOST_ASSERT(t_ <= boost::integer_traits<base_type>::const_max)
```

<a id="sym-1744434"></a>

## boost::serialization::library_version_type::library_version_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/library_version_type.hpp, строка 45 · function

```
boost::serialization::library_version_type::library_version_type(const library_version_type & t_)
```

AST · строки 45–47

```
45 Инициализирует — : t(t_.t)
47 Пустое тело функции.
```

<a id="sym-1744435"></a>

## boost::serialization::library_version_type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/library_version_type.hpp, строка 48 · function

```
library_version_type & boost::serialization::library_version_type::operator =(const library_version_type & rhs)
```

Границы Ctags · строки 48–51

```
49 Записывает в t значение rhs.t
50 Возвращает *this
```

<a id="sym-1744436"></a>

## boost::serialization::library_version_type::operator base_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/library_version_type.hpp, строка 53 · function

```
boost::serialization::library_version_type::operator base_type() const
```

Границы Ctags · строки 53–55

```
54 Возвращает t
```

<a id="sym-1744437"></a>

## boost::serialization::library_version_type::operator base_type&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/library_version_type.hpp, строка 57 · function

```
boost::serialization::library_version_type::operator base_type&()
```

Границы Ctags · строки 57–59

```
58 Возвращает t
```

<a id="sym-1744438"></a>

## boost::serialization::library_version_type::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/library_version_type.hpp, строка 60 · function

```
bool boost::serialization::library_version_type::operator ==(const library_version_type & rhs) const
```

Результат определяет оператор == для левого операнда t и правого операнда rhs.t.

AST · строки 60–62

```
61 Возвращает t == rhs.t
```

<a id="sym-1744439"></a>

## boost::serialization::library_version_type::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/library_version_type.hpp, строка 63 · function

```
bool boost::serialization::library_version_type::operator <(const library_version_type & rhs) const
```

Результат определяет оператор < для левого операнда t и правого операнда rhs.t.

AST · строки 63–65

```
64 Возвращает t < rhs.t
```

<a id="sym-1744440"></a>

## boost::serialization::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/list.hpp, строка 37 · function

```
void boost::serialization::save(Archive & ar,const std::list<U,Allocator> & t,const unsigned int)
```

AST · строки 37–46

```
42 Вызывает boost::serialization::stl::save_collection< Archive, std::list<U, Allocator> >(ar, t)
```

<a id="sym-1744441"></a>

## boost::serialization::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/list.hpp, строка 49 · function

```
void boost::serialization::load(Archive & ar,std::list<U,Allocator> & t,const unsigned int)
```

AST · строки 49–65

```
54 Объявляет — const boost::serialization::library_version_type library_version( ar.get_library_version() );
58 Объявляет — item_version_type item_version(0);
59 Объявляет — collection_size_type count;
60 Операция — ar >> BOOST_SERIALIZATION_NVP(count)
61 Если (boost::serialization::library_version_type(3) < library_version)
62   Операция — ar >> BOOST_SERIALIZATION_NVP(item_version)
64 Вызывает stl::collection_load_impl(ar, t, count, item_version)
```

<a id="sym-1744442"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/list.hpp, строка 70 · function

```
void boost::serialization::serialize(Archive & ar,std::list<U,Allocator> & t,const unsigned int file_version)
```

Передаёт управление boost::serialization::split_free с аргументами ar, t, file_version. Сам вызов записан как отдельная инструкция.

AST · строки 70–76

```
75 Вызывает boost::serialization::split_free(ar, t, file_version)
```

<a id="sym-1744443"></a>

## boost::serialization::load_map_collection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/map.hpp, строка 43 · function

```
void boost::serialization::load_map_collection(Archive & ar,Container & s)
```

AST · строки 43–68

```
45 Вызывает s.clear()
46 Объявляет — const boost::serialization::library_version_type library_version( ar.get_library_version() );
50 Объявляет — item_version_type item_version(0);
51 Объявляет — collection_size_type count;
52 Операция — ar >> BOOST_SERIALIZATION_NVP(count)
53 Если (boost::serialization::library_version_type(3) < library_version)
54   Операция — ar >> BOOST_SERIALIZATION_NVP(item_version)
56 Объявляет — typename Container::iterator hint;
57 Записывает в hint значение s.begin()
58 Цикл с условием — while(count-- > 0)
59   Операция — typedef typename Container::value_type type;
60   Объявляет — detail::stack_construct<Archive, type> t(ar, item_version);
61   Операция — ar >> boost::serialization::make_nvp("item", t.reference())
62   Объявляет — typename Container::iterator result = s.insert(hint, boost::move(t.reference()));
64   Вызывает ar.reset_object_address(& (result->second), & t.reference().second)
65   Записывает в hint значение result
66   Операция — ++hint
```

<a id="sym-1744444"></a>

## boost::serialization::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/map.hpp, строка 72 · function

```
void boost::serialization::save(Archive & ar,const std::map<Key,Type,Compare,Allocator> & t,const unsigned int)
```

AST · строки 72–81

```
77 Вызывает boost::serialization::stl::save_collection< Archive, std::map<Key, Type, Compare, Allocator> >(ar, t)
```

<a id="sym-1744445"></a>

## boost::serialization::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/map.hpp, строка 84 · function

```
void boost::serialization::load(Archive & ar,std::map<Key,Type,Compare,Allocator> & t,const unsigned int)
```

Передаёт управление load_map_collection с аргументами ar, t. Сам вызов записан как отдельная инструкция.

AST · строки 84–90

```
89 Вызывает load_map_collection(ar, t)
```

<a id="sym-1744446"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/map.hpp, строка 95 · function

```
void boost::serialization::serialize(Archive & ar,std::map<Key,Type,Compare,Allocator> & t,const unsigned int file_version)
```

Передаёт управление boost::serialization::split_free с аргументами ar, t, file_version. Сам вызов записан как отдельная инструкция.

AST · строки 95–101

```
100 Вызывает boost::serialization::split_free(ar, t, file_version)
```

<a id="sym-1744447"></a>

## boost::serialization::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/map.hpp, строка 105 · function

```
void boost::serialization::save(Archive & ar,const std::multimap<Key,Type,Compare,Allocator> & t,const unsigned int)
```

AST · строки 105–114

```
110 Вызывает boost::serialization::stl::save_collection< Archive, std::multimap<Key, Type, Compare, Allocator> >(ar, t)
```

<a id="sym-1744448"></a>

## boost::serialization::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/map.hpp, строка 117 · function

```
void boost::serialization::load(Archive & ar,std::multimap<Key,Type,Compare,Allocator> & t,const unsigned int)
```

Передаёт управление load_map_collection с аргументами ar, t. Сам вызов записан как отдельная инструкция.

AST · строки 117–123

```
122 Вызывает load_map_collection(ar, t)
```

<a id="sym-1744449"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/map.hpp, строка 128 · function

```
void boost::serialization::serialize(Archive & ar,std::multimap<Key,Type,Compare,Allocator> & t,const unsigned int file_version)
```

Передаёт управление boost::serialization::split_free с аргументами ar, t, file_version. Сам вызов записан как отдельная инструкция.

AST · строки 128–134

```
133 Вызывает boost::serialization::split_free(ar, t, file_version)
```

<a id="sym-1744450"></a>

## boost::serialization::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/nvp.hpp, строка 43 · function

```
void boost::serialization::save(Archive & ar,const nvp<T> & t,const unsigned int)
```

AST · строки 43–49

```
48 Операция — ar << t.const_value()
```

<a id="sym-1744451"></a>

## boost::serialization::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/nvp.hpp, строка 51 · function

```
void boost::serialization::load(Archive & ar,nvp<T> & t,const unsigned int)
```

AST · строки 51–57

```
56 Операция — ar >> t.value()
```

<a id="sym-1744452"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/nvp.hpp, строка 60 · function

```
void boost::serialization::serialize(Archive & ar,nvp<T> & t,const unsigned int file_version)
```

Передаёт управление split_free с аргументами ar, t, file_version. Сам вызов записан как отдельная инструкция.

AST · строки 60–66

```
65 Вызывает split_free(ar, t, file_version)
```

<a id="sym-1744453"></a>

## boost::serialization::implementation_level::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/nvp.hpp, строка 73 · prototype

```
boost::serialization::implementation_level::BOOST_STATIC_CONSTANT(int,value=implementation_level::type::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1744454"></a>

## boost::serialization::implementation_level::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/nvp.hpp, строка 80 · prototype

```
boost::serialization::implementation_level::BOOST_STATIC_CONSTANT(int,value=implementation_level::type::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1744455"></a>

## boost::serialization::tracking_level::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/nvp.hpp, строка 89 · prototype

```
boost::serialization::tracking_level::BOOST_STATIC_CONSTANT(int,value=tracking_level::type::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1744456"></a>

## boost::serialization::tracking_level::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/nvp.hpp, строка 96 · prototype

```
boost::serialization::tracking_level::BOOST_STATIC_CONSTANT(int,value=tracking_level::type::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1744457"></a>

## boost::serialization::detail::save_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/optional.hpp, строка 39 · function

```
void boost::serialization::detail::save_impl(Archive & ar,const OT & ot)
```

AST · строки 39–59

```
48 Ветка препроцессора — #ifndef BOOST_NO_CXX11_HDR_TYPE_TRAITS
49   Вызывает BOOST_STATIC_ASSERT( boost::serialization::detail::is_default_constructible<typename OT::value_type>::value || boost::is_pointer<typename OT::value_type>::value )
54 Объявляет — const bool tflag(ot);
55 Операция — ar << boost::serialization::make_nvp("initialized", tflag)
56 Если (tflag)
57   Операция — ar << boost::serialization::make_nvp("value", *ot)
```

<a id="sym-1744458"></a>

## boost::serialization::detail::load_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/optional.hpp, строка 63 · function

```
void boost::serialization::detail::load_impl(Archive & ar,OT & ot,const unsigned int version)
```

AST · строки 63–87

```
68 Объявляет — bool tflag;
69 Операция — ar >> boost::serialization::make_nvp("initialized", tflag)
70 Если (! tflag)
71   Вызывает ot.reset()
72   Завершает вызов без значения
75 Если (0 == version)
76   Объявляет — boost::serialization::item_version_type item_version(0);
77   Объявляет — boost::serialization::library_version_type library_version( ar.get_library_version() );
80   Если (boost::serialization::library_version_type(3) < library_version)
81     Операция — ar >> BOOST_SERIALIZATION_NVP(item_version)
84 Объявляет — typename OT::value_type t;
85 Операция — ar >> boost::serialization::make_nvp("value",t)
86 Записывает в ot значение t
```

<a id="sym-1744459"></a>

## boost::serialization::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/optional.hpp, строка 92 · function

```
void boost::serialization::save(Archive & ar,const boost::optional<T> & ot,const unsigned int)
```

Передаёт управление detail::save_impl с аргументами ar, ot. Сам вызов записан как отдельная инструкция.

AST · строки 92–98

```
97 Вызывает detail::save_impl(ar, ot)
```

<a id="sym-1744460"></a>

## boost::serialization::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/optional.hpp, строка 102 · function

```
void boost::serialization::save(Archive & ar,const std::optional<T> & ot,const unsigned int)
```

Передаёт управление detail::save_impl с аргументами ar, ot. Сам вызов записан как отдельная инструкция.

AST · строки 102–108

```
107 Вызывает detail::save_impl(ar, ot)
```

<a id="sym-1744461"></a>

## boost::serialization::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/optional.hpp, строка 112 · function

```
void boost::serialization::load(Archive & ar,boost::optional<T> & ot,const unsigned int version)
```

Передаёт управление detail::load_impl с аргументами ar, ot, version. Сам вызов записан как отдельная инструкция.

AST · строки 112–118

```
117 Вызывает detail::load_impl(ar, ot, version)
```

<a id="sym-1744462"></a>

## boost::serialization::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/optional.hpp, строка 122 · function

```
void boost::serialization::load(Archive & ar,std::optional<T> & ot,const unsigned int version)
```

Передаёт управление detail::load_impl с аргументами ar, ot, version. Сам вызов записан как отдельная инструкция.

AST · строки 122–128

```
127 Вызывает detail::load_impl(ar, ot, version)
```

<a id="sym-1744463"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/optional.hpp, строка 132 · function

```
void boost::serialization::serialize(Archive & ar,boost::optional<T> & ot,const unsigned int version)
```

Передаёт управление boost::serialization::split_free с аргументами ar, ot, version. Сам вызов записан как отдельная инструкция.

AST · строки 132–138

```
137 Вызывает boost::serialization::split_free(ar, ot, version)
```

<a id="sym-1744464"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/optional.hpp, строка 142 · function

```
void boost::serialization::serialize(Archive & ar,std::optional<T> & ot,const unsigned int version)
```

Передаёт управление boost::serialization::split_free с аргументами ar, ot, version. Сам вызов записан как отдельная инструкция.

AST · строки 142–148

```
147 Вызывает boost::serialization::split_free(ar, ot, version)
```

<a id="sym-1744465"></a>

## boost::serialization::version::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/optional.hpp, строка 153 · prototype

```
boost::serialization::version::BOOST_STATIC_CONSTANT(int,value=1)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1744466"></a>

## boost::serialization::version::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/optional.hpp, строка 159 · prototype

```
boost::serialization::version::BOOST_STATIC_CONSTANT(int,value=1)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1744467"></a>

## boost::serialization::detail::priority_queue_save::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/priority_queue.hpp, строка 39 · function

```
void boost::serialization::detail::priority_queue_save::operator ()(Archive & ar,const unsigned int file_version) const
```

Передаёт управление save с аргументами ar, STD::priority_queue<U, Container, Compare>::c, file_version. Сам вызов записан как отдельная инструкция.

AST · строки 39–41

```
40 Вызывает save(ar, STD::priority_queue<U, Container, Compare>::c, file_version)
```

<a id="sym-1744468"></a>

## boost::serialization::detail::priority_queue_load::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/priority_queue.hpp, строка 46 · function

```
void boost::serialization::detail::priority_queue_load::operator ()(Archive & ar,const unsigned int file_version)
```

Передаёт управление load с аргументами ar, STD::priority_queue<U, Container, Compare>::c, file_version. Сам вызов записан как отдельная инструкция.

AST · строки 46–48

```
47 Вызывает load(ar, STD::priority_queue<U, Container, Compare>::c, file_version)
```

<a id="sym-1744469"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/priority_queue.hpp, строка 54 · function

```
void boost::serialization::serialize(Archive & ar,std::priority_queue<T,Container,Compare> & t,const unsigned int file_version)
```

AST · строки 54–65

```
59 Операция — typedef typename mpl::eval_if< typename Archive::is_saving, mpl::identity<detail::priority_queue_save<T, Container, Compare> >, mpl::identity<detail::priority_queue_load<T, Container, Compare> > >::type typex;
64 Вызывает static_cast<typex &>(t)(ar, file_version)
```

<a id="sym-1744470"></a>

## boost::serialization::detail::queue_save::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/queue.hpp, строка 39 · function

```
void boost::serialization::detail::queue_save::operator ()(Archive & ar,const unsigned int file_version) const
```

Передаёт управление save с аргументами ar, STD::queue<U, C>::c, file_version. Сам вызов записан как отдельная инструкция.

AST · строки 39–41

```
40 Вызывает save(ar, STD::queue<U, C>::c, file_version)
```

<a id="sym-1744471"></a>

## boost::serialization::detail::queue_load::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/queue.hpp, строка 46 · function

```
void boost::serialization::detail::queue_load::operator ()(Archive & ar,const unsigned int file_version)
```

Передаёт управление load с аргументами ar, STD::queue<U, C>::c, file_version. Сам вызов записан как отдельная инструкция.

AST · строки 46–48

```
47 Вызывает load(ar, STD::queue<U, C>::c, file_version)
```

<a id="sym-1744472"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/queue.hpp, строка 54 · function

```
void boost::serialization::serialize(Archive & ar,std::queue<T,C> & t,const unsigned int file_version)
```

AST · строки 54–65

```
59 Операция — typedef typename mpl::eval_if< typename Archive::is_saving, mpl::identity<detail::queue_save<T, C> >, mpl::identity<detail::queue_load<T, C> > >::type typex;
64 Вызывает static_cast<typex &>(t)(ar, file_version)
```

<a id="sym-1744473"></a>

## boost::serialization::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/scoped_ptr.hpp, строка 26 · function

```
void boost::serialization::save(Archive & ar,const boost::scoped_ptr<T> & t,const unsigned int)
```

AST · строки 26–33

```
31 Объявляет — T* r = t.get();
32 Операция — ar << boost::serialization::make_nvp("scoped_ptr", r)
```

<a id="sym-1744474"></a>

## boost::serialization::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/scoped_ptr.hpp, строка 36 · function

```
void boost::serialization::load(Archive & ar,boost::scoped_ptr<T> & t,const unsigned int)
```

AST · строки 36–44

```
41 Объявляет — T* r;
42 Операция — ar >> boost::serialization::make_nvp("scoped_ptr", r)
43 Вызывает t.reset(r)
```

<a id="sym-1744475"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/scoped_ptr.hpp, строка 47 · function

```
void boost::serialization::serialize(Archive & ar,boost::scoped_ptr<T> & t,const unsigned int version)
```

Передаёт управление boost::serialization::split_free с аргументами ar, t, version. Сам вызов записан как отдельная инструкция.

AST · строки 47–53

```
52 Вызывает boost::serialization::split_free(ar, t, version)
```

<a id="sym-1744476"></a>

## boost::serialization::BOOST_STRONG_TYPEDEF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/serialization.hpp, строка 52 · function

```
boost::serialization::BOOST_STRONG_TYPEDEF(unsigned int,version_type)
```

Границы Ctags · строки 52–60

```
59 Вызывает access::serialize(ar, t, static_cast<unsigned int>(file_version))
```

<a id="sym-1744477"></a>

## boost::serialization::save_construct_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/serialization.hpp, строка 64 · function

```
void boost::serialization::save_construct_data(Archive &,const T *,const unsigned int)
```

AST · строки 64–71

```
68 Пустое тело функции.
```

<a id="sym-1744478"></a>

## boost::serialization::load_construct_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/serialization.hpp, строка 75 · function

```
void boost::serialization::load_construct_data(Archive &,T * t,const unsigned int)
```

Передаёт управление access::construct с аргументами t. Сам вызов записан как отдельная инструкция.

AST · строки 75–84

```
83 Вызывает access::construct(t)
```

<a id="sym-1744479"></a>

## boost::serialization::serialize_adl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/serialization.hpp, строка 103 · function

```
void boost::serialization::serialize_adl(Archive & ar,T & t,const unsigned int file_version)
```

AST · строки 103–110

```
108 Объявляет — const version_type v(file_version);
109 Вызывает serialize(ar, t, v)
```

<a id="sym-1744480"></a>

## boost::serialization::save_construct_data_adl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/serialization.hpp, строка 113 · function

```
void boost::serialization::save_construct_data_adl(Archive & ar,const T * t,const unsigned int file_version)
```

AST · строки 113–121

```
119 Объявляет — const version_type v(file_version);
120 Вызывает save_construct_data(ar, t, v)
```

<a id="sym-1744481"></a>

## boost::serialization::load_construct_data_adl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/serialization.hpp, строка 124 · function

```
void boost::serialization::load_construct_data_adl(Archive & ar,T * t,const unsigned int file_version)
```

AST · строки 124–132

```
130 Объявляет — const version_type v(file_version);
131 Вызывает load_construct_data(ar, t, v)
```

<a id="sym-1744482"></a>

## boost::serialization::load_set_collection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/set.hpp, строка 38 · function

```
void boost::serialization::load_set_collection(Archive & ar,Container & s)
```

AST · строки 38–64

```
40 Вызывает s.clear()
41 Объявляет — const boost::serialization::library_version_type library_version( ar.get_library_version() );
45 Объявляет — item_version_type item_version(0);
46 Объявляет — collection_size_type count;
47 Операция — ar >> BOOST_SERIALIZATION_NVP(count)
48 Если (boost::serialization::library_version_type(3) < library_version)
49   Операция — ar >> BOOST_SERIALIZATION_NVP(item_version)
51 Объявляет — typename Container::iterator hint;
52 Записывает в hint значение s.begin()
53 Цикл с условием — while(count-- > 0)
54   Операция — typedef typename Container::value_type type;
55   Объявляет — detail::stack_construct<Archive, type> t(ar, item_version);
57   Операция — ar >> boost::serialization::make_nvp("item", t.reference())
58   Объявляет — typename Container::iterator result = s.insert(hint, boost::move(t.reference()));
60   Объявляет — const type * new_address = & (* result);
61   Вызывает ar.reset_object_address(new_address, & t.reference())
62   Записывает в hint значение result
```

<a id="sym-1744483"></a>

## boost::serialization::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/set.hpp, строка 67 · function

```
void boost::serialization::save(Archive & ar,const std::set<Key,Compare,Allocator> & t,const unsigned int)
```

AST · строки 67–75

```
72 Вызывает boost::serialization::stl::save_collection< Archive, std::set<Key, Compare, Allocator> >(ar, t)
```

<a id="sym-1744484"></a>

## boost::serialization::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/set.hpp, строка 78 · function

```
void boost::serialization::load(Archive & ar,std::set<Key,Compare,Allocator> & t,const unsigned int)
```

Передаёт управление load_set_collection с аргументами ar, t. Сам вызов записан как отдельная инструкция.

AST · строки 78–84

```
83 Вызывает load_set_collection(ar, t)
```

<a id="sym-1744485"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/set.hpp, строка 89 · function

```
void boost::serialization::serialize(Archive & ar,std::set<Key,Compare,Allocator> & t,const unsigned int file_version)
```

Передаёт управление boost::serialization::split_free с аргументами ar, t, file_version. Сам вызов записан как отдельная инструкция.

AST · строки 89–95

```
94 Вызывает boost::serialization::split_free(ar, t, file_version)
```

<a id="sym-1744486"></a>

## boost::serialization::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/set.hpp, строка 99 · function

```
void boost::serialization::save(Archive & ar,const std::multiset<Key,Compare,Allocator> & t,const unsigned int)
```

AST · строки 99–108

```
104 Вызывает boost::serialization::stl::save_collection< Archive, std::multiset<Key, Compare, Allocator> >(ar, t)
```

<a id="sym-1744487"></a>

## boost::serialization::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/set.hpp, строка 111 · function

```
void boost::serialization::load(Archive & ar,std::multiset<Key,Compare,Allocator> & t,const unsigned int)
```

Передаёт управление load_set_collection с аргументами ar, t. Сам вызов записан как отдельная инструкция.

AST · строки 111–117

```
116 Вызывает load_set_collection(ar, t)
```

<a id="sym-1744488"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/set.hpp, строка 122 · function

```
void boost::serialization::serialize(Archive & ar,std::multiset<Key,Compare,Allocator> & t,const unsigned int file_version)
```

Передаёт управление boost::serialization::split_free с аргументами ar, t, file_version. Сам вызов записан как отдельная инструкция.

AST · строки 122–128

```
127 Вызывает boost::serialization::split_free(ar, t, file_version)
```

<a id="sym-1744489"></a>

## boost::serialization::version::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/shared_ptr.hpp, строка 51 · prototype

```
boost::serialization::version::BOOST_STATIC_CONSTANT(int,value=type::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1744490"></a>

## boost::serialization::tracking_level::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/shared_ptr.hpp, строка 62 · prototype

```
boost::serialization::tracking_level::BOOST_STATIC_CONSTANT(int,value=type::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1744491"></a>

## boost::serialization::null_deleter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/shared_ptr.hpp, строка 84 · function

```
void boost::serialization::null_deleter::operator ()(void const *) const
```

AST · строки 84–84

```
84 Пустое тело функции.
```

<a id="sym-1744492"></a>

## boost::serialization::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/shared_ptr.hpp, строка 96 · function

```
void boost::serialization::save(Archive & ar,const boost::shared_ptr<T> & t,const unsigned int)
```

AST · строки 96–107

```
104 Вызывает BOOST_STATIC_ASSERT((tracking_level< T >::value != track_never))
105 Объявляет — const T * t_ptr = t.get();
106 Операция — ar << boost::serialization::make_nvp("px", t_ptr)
```

<a id="sym-1744493"></a>

## boost::serialization::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/shared_ptr.hpp, строка 111 · function

```
void boost::serialization::load(Archive & ar,boost::shared_ptr<T> & t,const unsigned int file_version)
```

AST · строки 111–143

```
118 Вызывает BOOST_STATIC_ASSERT((tracking_level< T >::value != track_never))
119 Объявляет — T* r;
120 Если (file_version < 1)
121   Вызывает ar.register_type(static_cast< boost_132::detail::sp_counted_base_impl<T *, null_deleter > * >(NULL))
124   Объявляет — boost_132::shared_ptr< T > sp;
125   Операция — ar >> boost::serialization::make_nvp("px", sp.px)
126   Операция — ar >> boost::serialization::make_nvp("pn", sp.pn)
128   Объявляет — boost::serialization::shared_ptr_helper<boost::shared_ptr> & h = ar.template get_helper< shared_ptr_helper<boost::shared_ptr> >( shared_ptr_helper_id );
132   Вызывает h.append(sp)
133   Записывает в r значение sp.get()
135 Иначе
136   Операция — ar >> boost::serialization::make_nvp("px", r)
138 Объявляет — shared_ptr_helper<boost::shared_ptr> & h = ar.template get_helper<shared_ptr_helper<boost::shared_ptr> >( shared_ptr_helper_id );
142 Вызывает h.reset(t,r)
```

<a id="sym-1744494"></a>

## boost::serialization::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/shared_ptr.hpp, строка 147 · function

```
void boost::serialization::load(Archive & ar,boost::shared_ptr<T> & t,const unsigned int)
```

AST · строки 147–164

```
155 Вызывает BOOST_STATIC_ASSERT((tracking_level< T >::value != track_never))
156 Объявляет — T* r;
157 Операция — ar >> boost::serialization::make_nvp("px", r)
159 Объявляет — boost::serialization::shared_ptr_helper<boost::shared_ptr> & h = ar.template get_helper<shared_ptr_helper<boost::shared_ptr> >( shared_ptr_helper_id );
163 Вызывает h.reset(t,r)
```

<a id="sym-1744495"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/shared_ptr.hpp, строка 168 · function

```
void boost::serialization::serialize(Archive & ar,boost::shared_ptr<T> & t,const unsigned int file_version)
```

AST · строки 168–180

```
175 Вызывает BOOST_STATIC_ASSERT( boost::serialization::tracking_level< T >::value != boost::serialization::track_never )
179 Вызывает boost::serialization::split_free(ar, t, file_version)
```

<a id="sym-1744496"></a>

## BOOST_STATIC_ASSERT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/shared_ptr.hpp, строка 197 · prototype

```
BOOST_STATIC_ASSERT(false)
```

[Одноимённые определения макроса](macros.md#macro-143)

<a id="sym-1744497"></a>

## boost::serialization::version::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/shared_ptr.hpp, строка 206 · prototype

```
boost::serialization::version::BOOST_STATIC_CONSTANT(int,value=type::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1744498"></a>

## boost::serialization::tracking_level::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/shared_ptr.hpp, строка 213 · prototype

```
boost::serialization::tracking_level::BOOST_STATIC_CONSTANT(int,value=type::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1744499"></a>

## boost::serialization::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/shared_ptr.hpp, строка 226 · function

```
void boost::serialization::save(Archive & ar,const std::shared_ptr<T> & t,const unsigned int)
```

AST · строки 226–237

```
234 Вызывает BOOST_STATIC_ASSERT((tracking_level< T >::value != track_never))
235 Объявляет — const T * t_ptr = t.get();
236 Операция — ar << boost::serialization::make_nvp("px", t_ptr)
```

<a id="sym-1744500"></a>

## boost::serialization::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/shared_ptr.hpp, строка 240 · function

```
void boost::serialization::load(Archive & ar,std::shared_ptr<T> & t,const unsigned int)
```

AST · строки 240–259

```
248 Вызывает BOOST_STATIC_ASSERT((tracking_level< T >::value != track_never))
249 Объявляет — T* r;
250 Операция — ar >> boost::serialization::make_nvp("px", r)
252 Объявляет — boost::serialization::shared_ptr_helper<std::shared_ptr> & h = ar.template get_helper< shared_ptr_helper<std::shared_ptr> >( shared_ptr_helper_id );
258 Вызывает h.reset(t,r)
```

<a id="sym-1744501"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/shared_ptr.hpp, строка 262 · function

```
void boost::serialization::serialize(Archive & ar,std::shared_ptr<T> & t,const unsigned int file_version)
```

AST · строки 262–274

```
269 Вызывает BOOST_STATIC_ASSERT( boost::serialization::tracking_level< T >::value != boost::serialization::track_never )
273 Вызывает boost::serialization::split_free(ar, t, file_version)
```

<a id="sym-1744502"></a>

## boost_132::serialization::detail::null_deleter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/shared_ptr_132.hpp, строка 46 · function

```
void boost_132::serialization::detail::null_deleter::operator ()(void const *) const
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-1744503"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/shared_ptr_132.hpp, строка 60 · function

```
void boost::serialization::serialize(Archive &,boost_132::detail::sp_counted_base_impl<P,D> &,const unsigned int)
```

AST · строки 60–74

```
67 Вызывает boost::serialization::void_cast_register< boost_132::detail::sp_counted_base_impl<P, D>, boost_132::detail::sp_counted_base >( static_cast<boost_132::detail::sp_counted_base_impl<P, D> *>(NULL), static_cast<boost_132::detail::sp_counted_base *>(NULL) )
```

<a id="sym-1744504"></a>

## boost::serialization::save_construct_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/shared_ptr_132.hpp, строка 77 · function

```
void boost::serialization::save_construct_data(Archive & ar,const boost_132::detail::sp_counted_base_impl<P,D> * t,const unsigned int)
```

AST · строки 77–85

```
84 Операция — ar << boost::serialization::make_nvp("ptr", t->ptr)
```

<a id="sym-1744505"></a>

## boost::serialization::load_construct_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/shared_ptr_132.hpp, строка 88 · function

```
void boost::serialization::load_construct_data(Archive & ar,boost_132::detail::sp_counted_base_impl<P,D> * t,const unsigned int)
```

AST · строки 88–113

```
93 Объявляет — P ptr_;
94 Операция — ar >> boost::serialization::make_nvp("ptr", ptr_)
102 Операция — ::new(t)boost_132::detail::sp_counted_base_impl< P, boost_132::serialization::detail::null_deleter >( ptr_, boost_132::serialization::detail::null_deleter() )
112 Записывает в t->use_count_ значение 0
```

<a id="sym-1744506"></a>

## boost::serialization::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/shared_ptr_132.hpp, строка 125 · function

```
void boost::serialization::save(Archive & ar,const boost_132::detail::shared_count & t,const unsigned int)
```

AST · строки 125–131

```
130 Операция — ar << boost::serialization::make_nvp("pi", t.pi_)
```

<a id="sym-1744507"></a>

## boost::serialization::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/shared_ptr_132.hpp, строка 134 · function

```
void boost::serialization::load(Archive & ar,boost_132::detail::shared_count & t,const unsigned int)
```

AST · строки 134–142

```
139 Операция — ar >> boost::serialization::make_nvp("pi", t.pi_)
140 Если (NULL != t.pi_)
141   Вызывает t.pi_->add_ref_copy()
```

<a id="sym-1744508"></a>

## boost::serialization::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/shared_ptr_132.hpp, строка 156 · function

```
void boost::serialization::save(Archive & ar,const boost_132::shared_ptr<T> & t,const unsigned int)
```

AST · строки 156–168

```
163 Вызывает ar.register_type(static_cast< boost_132::detail::sp_counted_base_impl<T *, boost::checked_deleter< T > > * >(NULL))
166 Операция — ar << boost::serialization::make_nvp("px", t.px)
167 Операция — ar << boost::serialization::make_nvp("pn", t.pn)
```

<a id="sym-1744509"></a>

## boost::serialization::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/shared_ptr_132.hpp, строка 171 · function

```
void boost::serialization::load(Archive & ar,boost_132::shared_ptr<T> & t,const unsigned int)
```

AST · строки 171–183

```
178 Вызывает ar.register_type(static_cast< boost_132::detail::sp_counted_base_impl<T *, boost::checked_deleter< T > > * >(NULL))
181 Операция — ar >> boost::serialization::make_nvp("px", t.px)
182 Операция — ar >> boost::serialization::make_nvp("pn", t.pn)
```

<a id="sym-1744510"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/shared_ptr_132.hpp, строка 186 · function

```
void boost::serialization::serialize(Archive & ar,boost_132::shared_ptr<T> & t,const unsigned int file_version)
```

AST · строки 186–198

```
193 Вызывает BOOST_STATIC_ASSERT( boost::serialization::tracking_level< T >::value != boost::serialization::track_never )
197 Вызывает boost::serialization::split_free(ar, t, file_version)
```

<a id="sym-1744511"></a>

## boost::serialization::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/shared_ptr_helper.hpp, строка 43 · prototype

```
void boost::serialization::load(Archive & ar,SPT<class U> & t,const unsigned int file_version)
```

Реализация для этой записи пока не установлена.

<a id="sym-1744512"></a>

## boost::serialization::shared_ptr_helper::null_deleter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/shared_ptr_helper.hpp, строка 68 · function

```
void boost::serialization::shared_ptr_helper::null_deleter::operator ()(void const *) const
```

AST · строки 68–68

```
68 Пустое тело функции.
```

<a id="sym-1744513"></a>

## boost::serialization::shared_ptr_helper::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/shared_ptr_helper.hpp, строка 95 · function

```
void boost::serialization::shared_ptr_helper::append(const boost_132::shared_ptr<const void> & t)
```

AST · строки 95–99

```
96 Если (NULL == m_pointers_132)
97   Записывает в m_pointers_132 значение new std::list<boost_132::shared_ptr<const void> >
98 Вызывает m_pointers_132->push_back(t)
```

<a id="sym-1744514"></a>

## boost::serialization::shared_ptr_helper::non_polymorphic::get_object_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/shared_ptr_helper.hpp, строка 105 · function

```
const boost::serialization::extended_type_info * boost::serialization::shared_ptr_helper::non_polymorphic::get_object_type(U &)
```

AST · строки 105–110

```
106 Возвращает & boost::serialization::singleton< typename boost::serialization::type_info_implementation< U >::type >::get_const_instance()
```

<a id="sym-1744515"></a>

## boost::serialization::shared_ptr_helper::polymorphic::get_object_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/shared_ptr_helper.hpp, строка 115 · function

```
const boost::serialization::extended_type_info * boost::serialization::shared_ptr_helper::polymorphic::get_object_type(U & u)
```

AST · строки 115–120

```
116 Возвращает boost::serialization::singleton< typename boost::serialization::type_info_implementation< U >::type >::get_const_instance().get_derived_extended_type_info(u)
```

<a id="sym-1744516"></a>

## boost::serialization::shared_ptr_helper::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/shared_ptr_helper.hpp, строка 125 · function

```
void boost::serialization::shared_ptr_helper::reset(SPT<T> & s,T * t)
```

AST · строки 125–188

```
126 Если (NULL == t)
127   Вызывает s.reset()
128   Завершает вызов без значения
130 Объявляет — const boost::serialization::extended_type_info * this_type = & boost::serialization::type_info_implementation< T >::type ::get_const_instance();
136 Операция — typedef typename mpl::if_< is_polymorphic< T >, polymorphic, non_polymorphic >::type type;
142 Объявляет — const boost::serialization::extended_type_info * true_type = type::get_object_type(*t);
147 Если (NULL == true_type)
148   Вызывает boost::serialization::throw_exception( boost::archive::archive_exception( boost::archive::archive_exception::unregistered_class, this_type->get_debug_info() ) )
157 Объявляет — const void * oid = void_downcast( *true_type, *this_type, t );
162 Если (NULL == oid)
163   Вызывает boost::serialization::throw_exception( boost::archive::archive_exception( boost::archive::archive_exception::unregistered_cast, true_type->get_debug_info(), this_type->get_debug_info() ) )
172 Если (NULL == m_o_sp)
173   Записывает в m_o_sp значение new object_shared_pointer_map
175 Объявляет — typename object_shared_pointer_map::iterator i = m_o_sp->find(oid);
178 Если (i == m_o_sp->end())
179   Вызывает s.reset(t)
180   Объявляет — std::pair<typename object_shared_pointer_map::iterator, bool> result;
181   Записывает в result значение m_o_sp->insert(std::make_pair(oid, s))
182   Вызывает BOOST_ASSERT(result.second)
185 Иначе
186   Записывает в s значение SPT<T>(i->second, t)
```

<a id="sym-1744517"></a>

## boost::serialization::shared_ptr_helper::shared_ptr_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/shared_ptr_helper.hpp, строка 190 · function

```
boost::serialization::shared_ptr_helper::shared_ptr_helper()
```

AST · строки 190–195

```
190 Инициализирует — : m_o_sp(NULL) #ifdef BOOST_SERIALIZATION_SHARED_PTR_132_HPP , m_pointers_132(NULL)
195 Пустое тело функции.
```

<a id="sym-1744518"></a>

## boost::serialization::shared_ptr_helper::~shared_ptr_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/shared_ptr_helper.hpp, строка 196 · function

```
boost::serialization::shared_ptr_helper::~shared_ptr_helper()
```

AST · строки 196–203

```
197 Если (NULL != m_o_sp)
198   Операция — delete m_o_sp
199 Ветка препроцессора — #ifdef BOOST_SERIALIZATION_SHARED_PTR_132_HPP
200   Если (NULL != m_pointers_132)
201     Операция — delete m_pointers_132
```

<a id="sym-1744519"></a>

## boost::serialization::singleton_module::get_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/singleton.hpp, строка 104 · function

```
BOOST_DLLEXPORT bool & boost::serialization::singleton_module::get_lock()
```

Границы Ctags · строки 104–107

```
105 Объявляет — static bool lock = false;
106 Возвращает lock
```

<a id="sym-1744520"></a>

## boost::serialization::singleton_module::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/singleton.hpp, строка 110 · function

```
BOOST_DLLEXPORT void boost::serialization::singleton_module::lock()
```

AST · строки 110–112

```
111 Записывает в get_lock() значение true
```

<a id="sym-1744521"></a>

## boost::serialization::singleton_module::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/singleton.hpp, строка 113 · function

```
BOOST_DLLEXPORT void boost::serialization::singleton_module::unlock()
```

AST · строки 113–115

```
114 Записывает в get_lock() значение false
```

<a id="sym-1744522"></a>

## boost::serialization::singleton_module::is_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/singleton.hpp, строка 116 · function

```
BOOST_DLLEXPORT bool boost::serialization::singleton_module::is_locked()
```

Возвращает результат get_lock без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–118

```
117 Возвращает get_lock()
```

<a id="sym-1744523"></a>

## boost::serialization::get_singleton_module

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/singleton.hpp, строка 121 · function

```
singleton_module & boost::serialization::get_singleton_module()
```

Границы Ctags · строки 121–124

```
122 Объявляет — static singleton_module m;
123 Возвращает m
```

<a id="sym-1744524"></a>

## boost::serialization::detail::singleton_wrapper::get_is_destroyed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/singleton.hpp, строка 139 · function

```
bool & boost::serialization::detail::singleton_wrapper::get_is_destroyed()
```

Границы Ctags · строки 139–145

```
143 Объявляет — static bool is_destroyed_flag = false;
144 Возвращает is_destroyed_flag
```

<a id="sym-1744525"></a>

## boost::serialization::detail::singleton_wrapper::singleton_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/singleton.hpp, строка 147 · function

```
boost::serialization::detail::singleton_wrapper::singleton_wrapper()
```

AST · строки 147–149

```
148 Вызывает BOOST_ASSERT(! is_destroyed())
```

<a id="sym-1744526"></a>

## boost::serialization::detail::singleton_wrapper::~singleton_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/singleton.hpp, строка 150 · function

```
boost::serialization::detail::singleton_wrapper::~singleton_wrapper()
```

AST · строки 150–152

```
151 Записывает в get_is_destroyed() значение true
```

<a id="sym-1744527"></a>

## boost::serialization::detail::singleton_wrapper::is_destroyed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/singleton.hpp, строка 153 · function

```
bool boost::serialization::detail::singleton_wrapper::is_destroyed()
```

Возвращает результат get_is_destroyed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–155

```
154 Возвращает get_is_destroyed()
```

<a id="sym-1744528"></a>

## boost::serialization::singleton::use

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/singleton.hpp, строка 165 · function

```
void boost::serialization::singleton::use(T const &)
```

AST · строки 165–165

```
165 Пустое тело функции.
```

<a id="sym-1744529"></a>

## boost::serialization::singleton::get_instance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/singleton.hpp, строка 166 · function

```
T & boost::serialization::singleton::get_instance()
```

Границы Ctags · строки 166–184

```
167 Вызывает BOOST_ASSERT(! is_destroyed())
171 Объявляет — static detail::singleton_wrapper< T > t;
181 Если (m_instance)
181   Вызывает use(* m_instance)
183 Возвращает static_cast<T &>(t)
```

<a id="sym-1744530"></a>

## boost::serialization::singleton::singleton

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/singleton.hpp, строка 188 · function

```
BOOST_DLLEXPORT boost::serialization::singleton::singleton()
```

AST · строки 188–188

```
188 Пустое тело функции.
```

<a id="sym-1744531"></a>

## boost::serialization::singleton::get_mutable_instance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/singleton.hpp, строка 191 · function

```
BOOST_DLLEXPORT T & boost::serialization::singleton::get_mutable_instance()
```

Границы Ctags · строки 191–194

```
192 Вызывает BOOST_ASSERT(! get_singleton_module().is_locked())
193 Возвращает get_instance()
```

<a id="sym-1744532"></a>

## boost::serialization::singleton::get_const_instance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/singleton.hpp, строка 195 · function

```
BOOST_DLLEXPORT const T & boost::serialization::singleton::get_const_instance()
```

Возвращает результат get_instance без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 195–197

```
196 Возвращает get_instance()
```

<a id="sym-1744533"></a>

## boost::serialization::singleton::is_destroyed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/singleton.hpp, строка 198 · function

```
BOOST_DLLEXPORT bool boost::serialization::singleton::is_destroyed()
```

AST · строки 198–200

```
199 Возвращает detail::singleton_wrapper< T >::is_destroyed()
```

<a id="sym-1744534"></a>

## boost::serialization::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/slist.hpp, строка 38 · function

```
void boost::serialization::save(Archive & ar,const BOOST_STD_EXTENSION_NAMESPACE::slist<U,Allocator> & t,const unsigned int file_version)
```

AST · строки 38–47

```
43 Вызывает boost::serialization::stl::save_collection< Archive, BOOST_STD_EXTENSION_NAMESPACE::slist<U, Allocator> >(ar, t)
```

<a id="sym-1744535"></a>

## boost::serialization::stl::collection_load_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/slist.hpp, строка 62 · function

```
boost::disable_if<typename detail::is_default_constructible<typename BOOST_STD_EXTENSION_NAMESPACE::slist<T,Allocator>::value_type>,void>::type boost::serialization::stl::collection_load_impl(Archive & ar,BOOST_STD_EXTENSION_NAMESPACE::slist<T,Allocator> & t,collection_size_type count,item_version_type item_version)
```

AST · строки 62–81

```
68 Вызывает t.clear()
69 Объявляет — boost::serialization::detail::stack_construct<Archive, T> u(ar, item_version);
70 Операция — ar >> boost::serialization::make_nvp("item", u.reference())
71 Вызывает t.push_front(boost::move(u.reference()))
72 Объявляет — typename BOOST_STD_EXTENSION_NAMESPACE::slist<T, Allocator>::iterator last;
73 Записывает в last значение t.begin()
74 Вызывает ar.reset_object_address(&(*t.begin()) , & u.reference())
75 Цикл с условием — while(--count > 0)
76   Объявляет — detail::stack_construct<Archive, T> u(ar, item_version);
77   Операция — ar >> boost::serialization::make_nvp("item", u.reference())
78   Записывает в last значение t.insert_after(last, boost::move(u.reference()))
79   Вызывает ar.reset_object_address(&(*last) , & u.reference())
```

<a id="sym-1744536"></a>

## boost::serialization::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/slist.hpp, строка 86 · function

```
void boost::serialization::load(Archive & ar,BOOST_STD_EXTENSION_NAMESPACE::slist<U,Allocator> & t,const unsigned int file_version)
```

AST · строки 86–124

```
91 Объявляет — const boost::serialization::library_version_type library_version( ar.get_library_version() );
95 Объявляет — item_version_type item_version(0);
96 Объявляет — collection_size_type count;
97 Операция — ar >> BOOST_SERIALIZATION_NVP(count)
98 Если (boost::serialization::library_version_type(3) < library_version)
99   Операция — ar >> BOOST_SERIALIZATION_NVP(item_version)
101 Если (detail::is_default_constructible<U>())
102   Вызывает t.resize(count)
103   Объявляет — typename BOOST_STD_EXTENSION_NAMESPACE::slist<U, Allocator>::iterator hint;
104   Записывает в hint значение t.begin()
105   Цикл с условием — while(count-- > 0)
106     Операция — ar >> boost::serialization::make_nvp("item", *hint++)
109 Иначе
110   Вызывает t.clear()
111   Объявляет — boost::serialization::detail::stack_construct<Archive, U> u(ar, item_version);
112   Операция — ar >> boost::serialization::make_nvp("item", u.reference())
113   Вызывает t.push_front(boost::move(u.reference()))
114   Объявляет — typename BOOST_STD_EXTENSION_NAMESPACE::slist<U, Allocator>::iterator last;
115   Записывает в last значение t.begin()
116   Вызывает ar.reset_object_address(&(*t.begin()) , & u.reference())
117   Цикл с условием — while(--count > 0)
118     Объявляет — detail::stack_construct<Archive, U> u(ar, item_version);
119     Операция — ar >> boost::serialization::make_nvp("item", u.reference())
120     Записывает в last значение t.insert_after(last, boost::move(u.reference()))
121     Вызывает ar.reset_object_address(&(*last) , & u.reference())
```

<a id="sym-1744537"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/slist.hpp, строка 129 · function

```
void boost::serialization::serialize(Archive & ar,BOOST_STD_EXTENSION_NAMESPACE::slist<U,Allocator> & t,const unsigned int file_version)
```

Передаёт управление boost::serialization::split_free с аргументами ar, t, file_version. Сам вызов записан как отдельная инструкция.

AST · строки 129–135

```
134 Вызывает boost::serialization::split_free(ar, t, file_version)
```

<a id="sym-1744538"></a>

## boost::serialization::smart_cast_impl::reference::polymorphic::linear::cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/smart_cast.hpp, строка 72 · function

```
T boost::serialization::smart_cast_impl::reference::polymorphic::linear::cast(U & u)
```

AST · строки 72–74

```
73 Возвращает static_cast< T >(u)
```

<a id="sym-1744539"></a>

## boost::serialization::smart_cast_impl::reference::polymorphic::cross::cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/smart_cast.hpp, строка 79 · function

```
T boost::serialization::smart_cast_impl::reference::polymorphic::cross::cast(U & u)
```

AST · строки 79–81

```
80 Возвращает dynamic_cast< T >(u)
```

<a id="sym-1744540"></a>

## boost::serialization::smart_cast_impl::reference::polymorphic::cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/smart_cast.hpp, строка 85 · function

```
T boost::serialization::smart_cast_impl::reference::polymorphic::cast(U & u)
```

AST · строки 85–115

```
87 Ветка препроцессора — #if ! defined(NDEBUG) \
90   Возвращает cross::cast(u)
91   Ветка препроцессора — #else
97     Операция — typedef typename mpl::eval_if< typename mpl::and_< mpl::not_<is_base_and_derived< typename remove_reference< T >::type, U > >, mpl::not_<is_base_and_derived< U, typename remove_reference< T >::type > > >, // borland chokes w/o full qualification here mpl::identity<cross>, mpl::identity<linear> >::type typex;
113     Возвращает typex::cast(u)
```

<a id="sym-1744541"></a>

## boost::serialization::smart_cast_impl::reference::non_polymorphic::cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/smart_cast.hpp, строка 120 · function

```
T boost::serialization::smart_cast_impl::reference::non_polymorphic::cast(U & u)
```

AST · строки 120–122

```
121 Возвращает static_cast< T >(u)
```

<a id="sym-1744542"></a>

## boost::serialization::smart_cast_impl::reference::cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/smart_cast.hpp, строка 125 · function

```
T boost::serialization::smart_cast_impl::reference::cast(U & u)
```

AST · строки 125–132

```
126 Операция — typedef typename mpl::eval_if< boost::is_polymorphic<U>, mpl::identity<polymorphic>, mpl::identity<non_polymorphic> >::type typex;
131 Возвращает typex::cast(u)
```

<a id="sym-1744543"></a>

## boost::serialization::smart_cast_impl::pointer::polymorphic::cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/smart_cast.hpp, строка 183 · function

```
T boost::serialization::smart_cast_impl::pointer::polymorphic::cast(U * u)
```

AST · строки 183–189

```
184 Объявляет — T tmp = dynamic_cast< T >(u);
185 Ветка препроцессора — #ifndef NDEBUG
186   Если ( tmp == 0 )
186     Вызывает throw_exception(std::bad_cast())
188 Возвращает tmp
```

<a id="sym-1744544"></a>

## boost::serialization::smart_cast_impl::pointer::non_polymorphic::cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/smart_cast.hpp, строка 195 · function

```
T boost::serialization::smart_cast_impl::pointer::non_polymorphic::cast(U * u)
```

AST · строки 195–197

```
196 Возвращает static_cast< T >(u)
```

<a id="sym-1744545"></a>

## boost::serialization::smart_cast_impl::pointer::cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/smart_cast.hpp, строка 201 · function

```
T boost::serialization::smart_cast_impl::pointer::cast(U * u)
```

AST · строки 201–208

```
202 Операция — typedef typename mpl::eval_if< boost::is_polymorphic<U>, mpl::identity<polymorphic>, mpl::identity<non_polymorphic> >::type typex;
207 Возвращает typex::cast(u)
```

<a id="sym-1744546"></a>

## boost::serialization::smart_cast_impl::void_pointer::cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/smart_cast.hpp, строка 215 · function

```
TPtr boost::serialization::smart_cast_impl::void_pointer::cast(UPtr uptr)
```

AST · строки 215–217

```
216 Возвращает static_cast<TPtr>(uptr)
```

<a id="sym-1744547"></a>

## boost::serialization::smart_cast_impl::error::cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/smart_cast.hpp, строка 226 · function

```
T boost::serialization::smart_cast_impl::error::cast(U)
```

AST · строки 226–229

```
227 Вызывает BOOST_STATIC_ASSERT(sizeof(T)==0)
228 Возвращает * static_cast<T *>(NULL)
```

<a id="sym-1744548"></a>

## boost::serialization::smart_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/smart_cast.hpp, строка 240 · function

```
T boost::serialization::smart_cast(U u)
```

AST · строки 240–263

```
241 Операция — typedef typename mpl::eval_if< typename mpl::or_< boost::is_same<void *, U>, boost::is_same<void *, T>, boost::is_same<const void *, U>, boost::is_same<const void *, T> >, mpl::identity<smart_cast_impl::void_pointer< T > >, // else typename mpl::eval_if<boost::is_pointer<U>, mpl::identity<smart_cast_impl::pointer< T > >, // else typename mpl::eval_if<boost::is_reference<U>, mpl::identity<smart_cast_impl::reference< T > >, // else mpl::identity<smart_cast_impl::error< T > > > > >::type typex;
262 Возвращает typex::cast(u)
```

<a id="sym-1744549"></a>

## boost::serialization::smart_cast_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/smart_cast.hpp, строка 268 · function

```
T boost::serialization::smart_cast_reference(U & u)
```

AST · строки 268–270

```
269 Возвращает smart_cast_impl::reference< T >::cast(u)
```

<a id="sym-1744550"></a>

## boost::serialization::free_saver::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/split_free.hpp, строка 36 · function

```
void boost::serialization::free_saver::invoke(Archive & ar,const T & t,const unsigned int file_version)
```

AST · строки 36–45

```
43 Объявляет — const version_type v(file_version);
44 Вызывает save(ar, t, v)
```

<a id="sym-1744551"></a>

## boost::serialization::free_loader::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/split_free.hpp, строка 49 · function

```
void boost::serialization::free_loader::invoke(Archive & ar,T & t,const unsigned int file_version)
```

AST · строки 49–58

```
56 Объявляет — const version_type v(file_version);
57 Вызывает load(ar, t, v)
```

<a id="sym-1744552"></a>

## boost::serialization::split_free

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/split_free.hpp, строка 62 · function

```
void boost::serialization::split_free(Archive & ar,T & t,const unsigned int file_version)
```

AST · строки 62–73

```
67 Операция — typedef typename mpl::eval_if< typename Archive::is_saving, mpl::identity</* detail:: */ free_saver<Archive, T> >, mpl::identity</* detail:: */ free_loader<Archive, T> > >::type typex;
72 Вызывает typex::invoke(ar, t, file_version)
```

<a id="sym-1744553"></a>

## boost::serialization::detail::member_saver::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/split_member.hpp, строка 38 · function

```
void boost::serialization::detail::member_saver::invoke(Archive & ar,const T & t,const unsigned int file_version)
```

Передаёт управление access::member_save с аргументами ar, t, file_version. Сам вызов записан как отдельная инструкция.

AST · строки 38–44

```
43 Вызывает access::member_save(ar, t, file_version)
```

<a id="sym-1744554"></a>

## boost::serialization::detail::member_loader::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/split_member.hpp, строка 49 · function

```
void boost::serialization::detail::member_loader::invoke(Archive & ar,T & t,const unsigned int file_version)
```

Передаёт управление access::member_load с аргументами ar, t, file_version. Сам вызов записан как отдельная инструкция.

AST · строки 49–55

```
54 Вызывает access::member_load(ar, t, file_version)
```

<a id="sym-1744555"></a>

## boost::serialization::split_member

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/split_member.hpp, строка 61 · function

```
void boost::serialization::split_member(Archive & ar,T & t,const unsigned int file_version)
```

AST · строки 61–70

```
64 Операция — typedef typename mpl::eval_if< typename Archive::is_saving, mpl::identity<detail::member_saver<Archive, T> >, mpl::identity<detail::member_loader<Archive, T> > >::type typex;
69 Вызывает typex::invoke(ar, t, file_version)
```

<a id="sym-1744556"></a>

## boost::serialization::detail::stack_save::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/stack.hpp, строка 39 · function

```
void boost::serialization::detail::stack_save::operator ()(Archive & ar,const unsigned int file_version) const
```

Передаёт управление save с аргументами ar, STD::stack<U, C>::c, file_version. Сам вызов записан как отдельная инструкция.

AST · строки 39–41

```
40 Вызывает save(ar, STD::stack<U, C>::c, file_version)
```

<a id="sym-1744557"></a>

## boost::serialization::detail::stack_load::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/stack.hpp, строка 46 · function

```
void boost::serialization::detail::stack_load::operator ()(Archive & ar,const unsigned int file_version)
```

Передаёт управление load с аргументами ar, STD::stack<U, C>::c, file_version. Сам вызов записан как отдельная инструкция.

AST · строки 46–48

```
47 Вызывает load(ar, STD::stack<U, C>::c, file_version)
```

<a id="sym-1744558"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/stack.hpp, строка 54 · function

```
void boost::serialization::serialize(Archive & ar,std::stack<T,C> & t,const unsigned int file_version)
```

AST · строки 54–65

```
59 Операция — typedef typename mpl::eval_if< typename Archive::is_saving, mpl::identity<detail::stack_save<T, C> >, mpl::identity<detail::stack_load<T, C> > >::type typex;
64 Вызывает static_cast<typex &>(t)(ar, file_version)
```

<a id="sym-1744559"></a>

## boost::serialization::state_saver::restore::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/state_saver.hpp, строка 53 · function

```
void boost::serialization::state_saver::restore::invoke(T & previous_ref,const T & previous_value)
```

Выполняет присваивание previous_ref из previous_value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 53–55

```
54 Записывает в previous_ref значение previous_value
```

<a id="sym-1744560"></a>

## boost::serialization::state_saver::restore_with_exception::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/state_saver.hpp, строка 59 · function

```
void boost::serialization::state_saver::restore_with_exception::invoke(T & previous_ref,const T & previous_value)
```

AST с фрагментами · строки 59–67

```
60 Операция — BOOST_TRY{ previous_ref = previous_value
```

<a id="sym-1744561"></a>

## boost::serialization::state_saver::state_saver

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/state_saver.hpp, строка 71 · function

```
boost::serialization::state_saver::state_saver(T & object)
```

AST · строки 71–76

```
73 Инициализирует — : previous_value(object), previous_ref(object)
76 Пустое тело функции.
```

<a id="sym-1744562"></a>

## boost::serialization::state_saver::~state_saver

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/state_saver.hpp, строка 78 · function

```
boost::serialization::state_saver::~state_saver()
```

AST · строки 78–89

```
79 Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
80   Операция — typedef typename mpl::eval_if< has_nothrow_copy< T >, mpl::identity<restore>, mpl::identity<restore_with_exception> >::type typex;
85   Вызывает typex::invoke(previous_ref, previous_value)
86   Ветка препроцессора — #else
87     Записывает в previous_ref значение previous_value
```

<a id="sym-1744563"></a>

## boost::serialization::std_variant_save_visitor::std_variant_save_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/std_variant.hpp, строка 39 · function

```
boost::serialization::std_variant_save_visitor::std_variant_save_visitor(Archive & ar)
```

AST · строки 39–41

```
39 Инициализирует — : m_ar(ar)
41 Пустое тело функции.
```

<a id="sym-1744564"></a>

## boost::serialization::std_variant_save_visitor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/std_variant.hpp, строка 43 · function

```
void boost::serialization::std_variant_save_visitor::operator ()(T const & value) const
```

AST · строки 43–46

```
45 Операция — m_ar << BOOST_SERIALIZATION_NVP(value)
```

<a id="sym-1744565"></a>

## boost::serialization::std_variant_load_visitor::std_variant_load_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/std_variant.hpp, строка 55 · function

```
boost::serialization::std_variant_load_visitor::std_variant_load_visitor(Archive & ar)
```

AST · строки 55–57

```
55 Инициализирует — : m_ar(ar)
57 Пустое тело функции.
```

<a id="sym-1744566"></a>

## boost::serialization::std_variant_load_visitor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/std_variant.hpp, строка 59 · function

```
void boost::serialization::std_variant_load_visitor::operator ()(T & value) const
```

AST · строки 59–62

```
61 Операция — m_ar >> BOOST_SERIALIZATION_NVP(value)
```

<a id="sym-1744567"></a>

## boost::serialization::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/std_variant.hpp, строка 68 · function

```
void boost::serialization::save(Archive & ar,std::variant<Types...> const & v,unsigned int)
```

AST · строки 68–77

```
73 Объявляет — const std::size_t which = v.index();
74 Операция — ar << BOOST_SERIALIZATION_NVP(which)
75 Объявляет — std_variant_save_visitor<Archive> visitor(ar);
76 Вызывает std::visit(visitor, v)
```

<a id="sym-1744568"></a>

## boost::serialization::variant_impl::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/std_variant.hpp, строка 113 · function

```
void boost::serialization::variant_impl::load(Archive & ar,std::size_t which,V & v,const unsigned int version)
```

AST · строки 113–135

```
119 Если (which == 0)
124   Операция — using type = mp::front<Seq>;
125   Объявляет — type value;
126   Операция — ar >> BOOST_SERIALIZATION_NVP(value)
127   Записывает в v значение std::move(value)
128   Объявляет — type * new_address = & std::get<type>(v);
129   Вызывает ar.reset_object_address(new_address, & value)
130   Завершает вызов без значения
133 Операция — using types = mp::pop_front<Seq>;
134 Вызывает variant_impl<N - 1, types>::load(ar, which - 1, v, version)
```

<a id="sym-1744569"></a>

## boost::serialization::variant_impl::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/std_variant.hpp, строка 142 · function

```
void boost::serialization::variant_impl::load(Archive &,std::size_t,V &,const unsigned int)
```

AST · строки 142–147

```
147 Пустое тело функции.
```

<a id="sym-1744570"></a>

## boost::serialization::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/std_variant.hpp, строка 151 · function

```
void boost::serialization::load(Archive & ar,std::variant<Types...> & v,const unsigned int version)
```

AST · строки 151–166

```
156 Объявляет — std::size_t which;
157 Операция — ar >> BOOST_SERIALIZATION_NVP(which)
158 Если (which >= sizeof...(Types))
160   Вызывает boost::serialization::throw_exception( boost::archive::archive_exception( boost::archive::archive_exception::unsupported_version ) )
165 Вызывает variant_impl<sizeof...(Types), mp::typelist<Types...>>::load(ar, which, v, version)
```

<a id="sym-1744571"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/std_variant.hpp, строка 169 · function

```
void boost::serialization::serialize(Archive & ar,std::variant<Types...> & v,const unsigned int file_version)
```

Передаёт управление split_free с аргументами ar,v,file_version. Сам вызов записан как отдельная инструкция.

AST · строки 169–175

```
174 Вызывает split_free(ar,v,file_version)
```

<a id="sym-1744572"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/std_variant.hpp, строка 179 · function

```
void boost::serialization::serialize(Archive & ar,std::monostate &,const unsigned int)
```

AST · строки 179–180

```
180 Пустое тело функции.
```

<a id="sym-1744573"></a>

## boost::serialization::tracking_level::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/std_variant.hpp, строка 198 · prototype

```
boost::serialization::tracking_level::BOOST_STATIC_CONSTANT(int,value=type::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1744574"></a>

## boost::serialization::throw_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/throw_exception.hpp, строка 29 · function

```
BOOST_NORETURN void boost::serialization::throw_exception(std::exception const & e)
```

AST · строки 29–31

```
30 Вызывает ::boost::throw_exception(e)
```

<a id="sym-1744575"></a>

## boost::serialization::tracking_level_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/tracking.hpp, строка 70 · prototype

```
boost::serialization::tracking_level_impl::BOOST_STATIC_CONSTANT(int,value=type::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1744576"></a>

## boost::serialization::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/tracking.hpp, строка 80 · function

```
bool boost::serialization::operator >=(tracking_level<T> t,enum tracking_type l)
```

AST · строки 80–83

```
82 Возвращает t.value >= (int)l
```

<a id="sym-1744577"></a>

## boost::serialization::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/unique_ptr.hpp, строка 30 · function

```
void boost::serialization::save(Archive & ar,const std::unique_ptr<T> & t,const unsigned int)
```

AST · строки 30–39

```
37 Объявляет — const T * const tx = t.get();
38 Операция — ar << BOOST_SERIALIZATION_NVP(tx)
```

<a id="sym-1744578"></a>

## boost::serialization::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/unique_ptr.hpp, строка 42 · function

```
void boost::serialization::load(Archive & ar,std::unique_ptr<T> & t,const unsigned int)
```

AST · строки 42–51

```
47 Объявляет — T *tx;
48 Операция — ar >> BOOST_SERIALIZATION_NVP(tx)
50 Вызывает t.reset(tx)
```

<a id="sym-1744579"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/unique_ptr.hpp, строка 56 · function

```
void boost::serialization::serialize(Archive & ar,std::unique_ptr<T> & t,const unsigned int file_version)
```

Передаёт управление boost::serialization::split_free с аргументами ar, t, file_version. Сам вызов записан как отдельная инструкция.

AST · строки 56–62

```
61 Вызывает boost::serialization::split_free(ar, t, file_version)
```

<a id="sym-1744580"></a>

## boost::serialization::stl::load_unordered_collection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/unordered_collections_load_imp.hpp, строка 47 · function

```
void boost::serialization::stl::load_unordered_collection(Archive & ar,Container & s)
```

AST · строки 47–72

```
49 Объявляет — collection_size_type count;
50 Объявляет — collection_size_type bucket_count;
51 Объявляет — boost::serialization::item_version_type item_version(0);
52 Объявляет — boost::serialization::library_version_type library_version( ar.get_library_version() );
56 Операция — ar >> BOOST_SERIALIZATION_NVP(count)
57 Операция — ar >> BOOST_SERIALIZATION_NVP(bucket_count)
58 Если (boost::serialization::library_version_type(3) < library_version)
59   Операция — ar >> BOOST_SERIALIZATION_NVP(item_version)
61 Вызывает s.clear()
67 Вызывает s.rehash(count)
68 Объявляет — InputFunction ifunc;
69 Цикл с условием — while(count-- > 0)
70   Вызывает ifunc(ar, s, item_version)
```

<a id="sym-1744581"></a>

## boost::serialization::stl::save_unordered_collection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/unordered_collections_save_imp.hpp, строка 39 · function

```
void boost::serialization::stl::save_unordered_collection(Archive & ar,const Container & s)
```

AST · строки 39–81

```
41 Объявляет — collection_size_type count(s.size());
42 Объявляет — const collection_size_type bucket_count(s.bucket_count());
43 Объявляет — const item_version_type item_version( version<typename Container::value_type>::value );
47 Ветка препроцессора — #if 0
51   Объявляет — boost::serialization::library_version_type library_version( ar.get_library_version() );
55   Операция — ar << BOOST_SERIALIZATION_NVP(count)
56   Операция — ar << BOOST_SERIALIZATION_NVP(bucket_count)
57   Если (boost::serialization::library_version_type(3) < library_version)
61     Операция — ar << BOOST_SERIALIZATION_NVP(item_version)
63   Ветка препроцессора — #else
64     Операция — ar << BOOST_SERIALIZATION_NVP(count)
65     Операция — ar << BOOST_SERIALIZATION_NVP(bucket_count)
66     Операция — ar << BOOST_SERIALIZATION_NVP(item_version)
69 Объявляет — typename Container::const_iterator it = s.begin();
70 Цикл с условием — while(count-- > 0)
72   Вызывает boost::serialization::save_construct_data_adl( ar, &(*it), boost::serialization::version< typename Container::value_type >::value )
79   Операция — ar << boost::serialization::make_nvp("item", *it++)
```

<a id="sym-1744582"></a>

## boost::serialization::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/unordered_map.hpp, строка 42 · function

```
void boost::serialization::save(Archive & ar,const std::unordered_map<Key,T,HashFcn,EqualKey,Allocator> & t,const unsigned int)
```

AST · строки 42–51

```
47 Вызывает boost::serialization::stl::save_unordered_collection< Archive, std::unordered_map<Key, T, HashFcn, EqualKey, Allocator> >(ar, t)
```

<a id="sym-1744583"></a>

## boost::serialization::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/unordered_map.hpp, строка 61 · function

```
void boost::serialization::load(Archive & ar,std::unordered_map<Key,T,HashFcn,EqualKey,Allocator> & t,const unsigned int)
```

AST · строки 61–74

```
66 Вызывает boost::serialization::stl::load_unordered_collection< Archive, std::unordered_map<Key, T, HashFcn, EqualKey, Allocator>, boost::serialization::stl::archive_input_unordered_map< Archive, std::unordered_map<Key, T, HashFcn, EqualKey, Allocator> > >(ar, t)
```

<a id="sym-1744584"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/unordered_map.hpp, строка 86 · function

```
void boost::serialization::serialize(Archive & ar,std::unordered_map<Key,T,HashFcn,EqualKey,Allocator> & t,const unsigned int file_version)
```

Передаёт управление boost::serialization::split_free с аргументами ar, t, file_version. Сам вызов записан как отдельная инструкция.

AST · строки 86–92

```
91 Вызывает boost::serialization::split_free(ar, t, file_version)
```

<a id="sym-1744585"></a>

## boost::serialization::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/unordered_map.hpp, строка 103 · function

```
void boost::serialization::save(Archive & ar,const std::unordered_multimap<Key,T,HashFcn,EqualKey,Allocator> & t,const unsigned int)
```

AST · строки 103–112

```
108 Вызывает boost::serialization::stl::save_unordered_collection< Archive, std::unordered_multimap<Key, T, HashFcn, EqualKey, Allocator> >(ar, t)
```

<a id="sym-1744586"></a>

## boost::serialization::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/unordered_map.hpp, строка 122 · function

```
void boost::serialization::load(Archive & ar,std::unordered_multimap<Key,T,HashFcn,EqualKey,Allocator> & t,const unsigned int)
```

AST · строки 122–135

```
127 Вызывает boost::serialization::stl::load_unordered_collection< Archive, std::unordered_multimap<Key, T, HashFcn, EqualKey, Allocator>, boost::serialization::stl::archive_input_unordered_multimap< Archive, std::unordered_multimap<Key, T, HashFcn, EqualKey, Allocator> > >(ar, t)
```

<a id="sym-1744587"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/unordered_map.hpp, строка 147 · function

```
void boost::serialization::serialize(Archive & ar,std::unordered_multimap<Key,T,HashFcn,EqualKey,Allocator> & t,const unsigned int file_version)
```

Передаёт управление boost::serialization::split_free с аргументами ar, t, file_version. Сам вызов записан как отдельная инструкция.

AST · строки 147–153

```
152 Вызывает boost::serialization::split_free(ar, t, file_version)
```

<a id="sym-1744588"></a>

## boost::serialization::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/unordered_set.hpp, строка 39 · function

```
void boost::serialization::save(Archive & ar,const std::unordered_set<Key,HashFcn,EqualKey,Allocator> & t,const unsigned int)
```

AST · строки 39–50

```
46 Вызывает boost::serialization::stl::save_unordered_collection< Archive, std::unordered_set<Key, HashFcn, EqualKey, Allocator> >(ar, t)
```

<a id="sym-1744589"></a>

## boost::serialization::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/unordered_set.hpp, строка 59 · function

```
void boost::serialization::load(Archive & ar,std::unordered_set<Key,HashFcn,EqualKey,Allocator> & t,const unsigned int)
```

AST · строки 59–76

```
66 Вызывает boost::serialization::stl::load_unordered_collection< Archive, std::unordered_set<Key, HashFcn, EqualKey, Allocator>, stl::archive_input_unordered_set< Archive, std::unordered_set< Key, HashFcn, EqualKey, Allocator > > >(ar, t)
```

<a id="sym-1744590"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/unordered_set.hpp, строка 87 · function

```
void boost::serialization::serialize(Archive & ar,std::unordered_set<Key,HashFcn,EqualKey,Allocator> & t,const unsigned int file_version)
```

Передаёт управление split_free с аргументами ar, t, file_version. Сам вызов записан как отдельная инструкция.

AST · строки 87–95

```
94 Вызывает split_free(ar, t, file_version)
```

<a id="sym-1744591"></a>

## boost::serialization::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/unordered_set.hpp, строка 105 · function

```
void boost::serialization::save(Archive & ar,const std::unordered_multiset<Key,HashFcn,EqualKey,Allocator> & t,const unsigned int)
```

AST · строки 105–116

```
112 Вызывает stl::save_unordered_collection< Archive, std::unordered_multiset<Key, HashFcn, EqualKey, Allocator> >(ar, t)
```

<a id="sym-1744592"></a>

## boost::serialization::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/unordered_set.hpp, строка 125 · function

```
void boost::serialization::load(Archive & ar,std::unordered_multiset<Key,HashFcn,EqualKey,Allocator> & t,const unsigned int)
```

AST · строки 125–140

```
132 Вызывает boost::serialization::stl::load_unordered_collection< Archive, std::unordered_multiset<Key, HashFcn, EqualKey, Allocator>, boost::serialization::stl::archive_input_unordered_multiset< Archive, std::unordered_multiset<Key, HashFcn, EqualKey, Allocator> > >(ar, t)
```

<a id="sym-1744593"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/unordered_set.hpp, строка 151 · function

```
void boost::serialization::serialize(Archive & ar,std::unordered_multiset<Key,HashFcn,EqualKey,Allocator> & t,const unsigned int file_version)
```

Передаёт управление boost::serialization::split_free с аргументами ar, t, file_version. Сам вызов записан как отдельная инструкция.

AST · строки 151–157

```
156 Вызывает boost::serialization::split_free(ar, t, file_version)
```

<a id="sym-1744594"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/utility.hpp, строка 33 · function

```
void boost::serialization::serialize(Archive & ar,std::pair<F,S> & p,const unsigned int)
```

AST · строки 33–44

```
41 Операция — typedef typename boost::remove_const<F>::type typef;
42 Операция — ar & boost::serialization::make_nvp("first", const_cast<typef &>(p.first))
43 Операция — ar & boost::serialization::make_nvp("second", p.second)
```

<a id="sym-1744595"></a>

## boost::serialization::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/valarray.hpp, строка 44 · function

```
void boost::serialization::save(Archive & ar,const STD::valarray<U> & t,const unsigned int)
```

AST · строки 44–55

```
46 Объявляет — const collection_size_type count(t.size());
47 Операция — ar << BOOST_SERIALIZATION_NVP(count)
48 Если (t.size())
50   Операция — ar << serialization::make_array<const U, collection_size_type>( static_cast<const U *>( boost::addressof(t[0]) ), count )
```

<a id="sym-1744596"></a>

## boost::serialization::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/valarray.hpp, строка 58 · function

```
void boost::serialization::load(Archive & ar,STD::valarray<U> & t,const unsigned int)
```

AST · строки 58–70

```
60 Объявляет — collection_size_type count;
61 Операция — ar >> BOOST_SERIALIZATION_NVP(count)
62 Вызывает t.resize(count)
63 Если (t.size())
65   Операция — ar >> serialization::make_array<U, collection_size_type>( static_cast<U *>( boost::addressof(t[0]) ), count )
```

<a id="sym-1744597"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/valarray.hpp, строка 75 · function

```
void boost::serialization::serialize(Archive & ar,STD::valarray<U> & t,const unsigned int file_version)
```

Передаёт управление boost::serialization::split_free с аргументами ar, t, file_version. Сам вызов записан как отдельная инструкция.

AST · строки 75–78

```
77 Вызывает boost::serialization::split_free(ar, t, file_version)
```

<a id="sym-1744598"></a>

## visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/variant.hpp, строка 64 · function

```
Visitor::result_type visit(Visitor visitor,const boost::variant<BOOST_VARIANT_ENUM_PARAMS (T)> & t)
```

Возвращает результат boost::apply_visitor с аргументами visitor, t. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–69

```
68 Возвращает boost::apply_visitor(visitor, t)
```

<a id="sym-1744599"></a>

## visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/variant.hpp, строка 71 · function

```
Visitor::result_type visit(Visitor visitor,const boost::variant<BOOST_VARIANT_ENUM_PARAMS (T)> & t,const boost::variant<BOOST_VARIANT_ENUM_PARAMS (T)> & u)
```

Возвращает результат boost::apply_visitor с аргументами visitor, t, u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–77

```
76 Возвращает boost::apply_visitor(visitor, t, u)
```

<a id="sym-1744600"></a>

## boost::serialization::variant_save_visitor::variant_save_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/variant.hpp, строка 86 · function

```
boost::serialization::variant_save_visitor::variant_save_visitor(Archive & ar)
```

AST · строки 86–88

```
86 Инициализирует — : m_ar(ar)
88 Пустое тело функции.
```

<a id="sym-1744601"></a>

## boost::serialization::variant_save_visitor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/variant.hpp, строка 90 · function

```
void boost::serialization::variant_save_visitor::operator ()(T const & value) const
```

AST · строки 90–92

```
91 Операция — m_ar << BOOST_SERIALIZATION_NVP(value)
```

<a id="sym-1744602"></a>

## boost::serialization::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/variant.hpp, строка 98 · function

```
void boost::serialization::save(Archive & ar,boost::variant<BOOST_VARIANT_ENUM_PARAMS (T)> const & v,unsigned int)
```

AST · строки 98–107

```
103 Объявляет — int which = v.which();
104 Операция — ar << BOOST_SERIALIZATION_NVP(which)
105 Объявляет — variant_save_visitor<Archive> visitor(ar);
106 Вызывает visit(visitor, v)
```

<a id="sym-1744603"></a>

## boost::serialization::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/variant.hpp, строка 111 · function

```
void boost::serialization::save(Archive & ar,boost::variant2::variant<Types...> const & v,unsigned int)
```

AST · строки 111–120

```
116 Объявляет — int which = v.index();
117 Операция — ar << BOOST_SERIALIZATION_NVP(which)
118 Объявляет — const variant_save_visitor<Archive> visitor(ar);
119 Вызывает visit(visitor, v)
```

<a id="sym-1744604"></a>

## boost::serialization::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/variant.hpp, строка 125 · function

```
void boost::serialization::save(Archive & ar,std::variant<Types...> const & v,unsigned int)
```

AST · строки 125–134

```
130 Объявляет — int which = v.index();
131 Операция — ar << BOOST_SERIALIZATION_NVP(which)
132 Объявляет — const variant_save_visitor<Archive> visitor(ar);
133 Вызывает visit(visitor, v)
```

<a id="sym-1744605"></a>

## boost::serialization::variant_impl::load_null::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/variant.hpp, строка 142 · function

```
void boost::serialization::variant_impl::load_null::invoke(Archive &,std::size_t,V &,const unsigned int)
```

AST · строки 142–147

```
147 Пустое тело функции.
```

<a id="sym-1744606"></a>

## boost::serialization::variant_impl::load_member::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/variant.hpp, строка 152 · function

```
void boost::serialization::variant_impl::load_member::invoke(Archive & ar,std::size_t which,V & v,const unsigned int version)
```

AST · строки 152–173

```
158 Если (which == 0)
163   Операция — typedef typename mpl::front<S>::type head_type;
164   Объявляет — head_type value;
165   Операция — ar >> BOOST_SERIALIZATION_NVP(value)
166   Записывает в v значение std::move(value)
166   Операция — ;
167   Объявляет — head_type * new_address = & get<head_type>(v);
168   Вызывает ar.reset_object_address(new_address, & value)
169   Завершает вызов без значения
171 Операция — typedef typename mpl::pop_front<S>::type type;
172 Вызывает variant_impl<type>::load_impl(ar, which - 1, v, version)
```

<a id="sym-1744607"></a>

## boost::serialization::variant_impl::load_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/variant.hpp, строка 177 · function

```
void boost::serialization::variant_impl::load_impl(Archive & ar,std::size_t which,V & v,const unsigned int version)
```

AST · строки 177–188

```
183 Операция — typedef typename mpl::eval_if<mpl::empty<S>, mpl::identity<load_null>, mpl::identity<load_member> >::type typex;
187 Вызывает typex::invoke(ar, which, v, version)
```

<a id="sym-1744608"></a>

## boost::serialization::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/variant.hpp, строка 192 · function

```
void boost::serialization::load(Archive & ar,boost::variant<BOOST_VARIANT_ENUM_PARAMS (T)> & v,const unsigned int version)
```

AST · строки 192–209

```
197 Объявляет — int which;
198 Операция — typedef typename boost::variant<BOOST_VARIANT_ENUM_PARAMS(T)>::types types;
199 Операция — ar >> BOOST_SERIALIZATION_NVP(which)
200 Если (which >= mpl::size<types>::value)
202   Вызывает boost::serialization::throw_exception( boost::archive::archive_exception( boost::archive::archive_exception::unsupported_version ) )
208 Вызывает variant_impl<types>::load_impl(ar, which, v, version)
```

<a id="sym-1744609"></a>

## boost::serialization::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/variant.hpp, строка 213 · function

```
void boost::serialization::load(Archive & ar,boost::variant2::variant<Types...> & v,const unsigned int version)
```

AST · строки 213–230

```
218 Объявляет — int which;
219 Операция — typedef typename boost::variant<Types...>::types types;
220 Операция — ar >> BOOST_SERIALIZATION_NVP(which)
221 Если (which >= sizeof...(Types))
223   Вызывает boost::serialization::throw_exception( boost::archive::archive_exception( boost::archive::archive_exception::unsupported_version ) )
229 Вызывает variant_impl<types>::load_impl(ar, which, v, version)
```

<a id="sym-1744610"></a>

## boost::serialization::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/variant.hpp, строка 235 · function

```
void boost::serialization::load(Archive & ar,std::variant<Types...> & v,const unsigned int version)
```

AST · строки 235–252

```
240 Объявляет — int which;
241 Операция — typedef typename boost::variant<Types...>::types types;
242 Операция — ar >> BOOST_SERIALIZATION_NVP(which)
243 Если (which >= sizeof...(Types))
245   Вызывает boost::serialization::throw_exception( boost::archive::archive_exception( boost::archive::archive_exception::unsupported_version ) )
251 Вызывает variant_impl<types>::load_impl(ar, which, v, version)
```

<a id="sym-1744611"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/variant.hpp, строка 256 · function

```
void boost::serialization::serialize(Archive & ar,boost::variant<BOOST_VARIANT_ENUM_PARAMS (T)> & v,const unsigned int file_version)
```

Передаёт управление boost::serialization::split_free с аргументами ar,v,file_version. Сам вызов записан как отдельная инструкция.

AST · строки 256–262

```
261 Вызывает boost::serialization::split_free(ar,v,file_version)
```

<a id="sym-1744612"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/variant.hpp, строка 266 · function

```
void boost::serialization::serialize(Archive & ar,boost::variant2::variant<Types...> & v,const unsigned int file_version)
```

Передаёт управление boost::serialization::split_free с аргументами ar,v,file_version. Сам вызов записан как отдельная инструкция.

AST · строки 266–272

```
271 Вызывает boost::serialization::split_free(ar,v,file_version)
```

<a id="sym-1744613"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/variant.hpp, строка 277 · function

```
void boost::serialization::serialize(Archive & ar,std::variant<Types...> & v,const unsigned int file_version)
```

Передаёт управление boost::serialization::split_free с аргументами ar,v,file_version. Сам вызов записан как отдельная инструкция.

AST · строки 277–283

```
282 Вызывает boost::serialization::split_free(ar,v,file_version)
```

<a id="sym-1744614"></a>

## boost::serialization::tracking_level::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/variant.hpp, строка 300 · prototype

```
boost::serialization::tracking_level::BOOST_STATIC_CONSTANT(int,value=type::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1744615"></a>

## boost::serialization::tracking_level::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/variant.hpp, строка 310 · prototype

```
boost::serialization::tracking_level::BOOST_STATIC_CONSTANT(int,value=type::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1744616"></a>

## boost::serialization::variant2_save_visitor::variant2_save_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/variant2.hpp, строка 41 · function

```
boost::serialization::variant2_save_visitor::variant2_save_visitor(Archive & ar)
```

AST · строки 41–43

```
41 Инициализирует — : m_ar(ar)
43 Пустое тело функции.
```

<a id="sym-1744617"></a>

## boost::serialization::variant2_save_visitor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/variant2.hpp, строка 45 · function

```
void boost::serialization::variant2_save_visitor::operator ()(T const & value) const
```

AST · строки 45–48

```
47 Операция — m_ar << BOOST_SERIALIZATION_NVP(value)
```

<a id="sym-1744618"></a>

## boost::serialization::variant2_load_visitor::variant2_load_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/variant2.hpp, строка 57 · function

```
boost::serialization::variant2_load_visitor::variant2_load_visitor(Archive & ar)
```

AST · строки 57–59

```
57 Инициализирует — : m_ar(ar)
59 Пустое тело функции.
```

<a id="sym-1744619"></a>

## boost::serialization::variant2_load_visitor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/variant2.hpp, строка 61 · function

```
void boost::serialization::variant2_load_visitor::operator ()(T & value) const
```

AST · строки 61–64

```
63 Операция — m_ar >> BOOST_SERIALIZATION_NVP(value)
```

<a id="sym-1744620"></a>

## boost::serialization::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/variant2.hpp, строка 70 · function

```
void boost::serialization::save(Archive & ar,variant2::variant<Types...> const & v,unsigned int)
```

AST · строки 70–79

```
75 Объявляет — const std::size_t which = v.index();
76 Операция — ar << BOOST_SERIALIZATION_NVP(which)
77 Объявляет — variant2_save_visitor<Archive> visitor(ar);
78 Вызывает std::visit(visitor, v)
```

<a id="sym-1744621"></a>

## boost::serialization::variant_impl::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/variant2.hpp, строка 85 · function

```
void boost::serialization::variant_impl::load(Archive & ar,std::size_t which,V & v,const unsigned int version)
```

AST · строки 85–107

```
91 Если (which == 0)
96   Операция — using type = mp11::mp_front<Seq>;
97   Объявляет — type value;
98   Операция — ar >> BOOST_SERIALIZATION_NVP(value)
99   Записывает в v значение std::move(value)
100   Объявляет — type * new_address = & variant2::get<type>(v);
101   Вызывает ar.reset_object_address(new_address, & value)
102   Завершает вызов без значения
105 Операция — using types = mp11::mp_pop_front<Seq>;
106 Вызывает variant_impl<types>::load(ar, which - 1, v, version)
```

<a id="sym-1744622"></a>

## boost::serialization::variant_impl::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/variant2.hpp, строка 114 · function

```
void boost::serialization::variant_impl::load(Archive &,std::size_t,V &,const unsigned int)
```

AST · строки 114–119

```
119 Пустое тело функции.
```

<a id="sym-1744623"></a>

## boost::serialization::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/variant2.hpp, строка 123 · function

```
void boost::serialization::load(Archive & ar,variant2::variant<Types...> & v,const unsigned int version)
```

AST · строки 123–138

```
128 Объявляет — std::size_t which;
129 Операция — ar >> BOOST_SERIALIZATION_NVP(which)
130 Если (which >= sizeof...(Types))
132   Вызывает boost::serialization::throw_exception( boost::archive::archive_exception( boost::archive::archive_exception::unsupported_version ) )
137 Вызывает variant_impl<sizeof...(Types), mp11::mp_list<Types...>>::load(ar, which, v, version)
```

<a id="sym-1744624"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/variant2.hpp, строка 141 · function

```
void boost::serialization::serialize(Archive & ar,variant2::variant<Types...> & v,const unsigned int file_version)
```

Передаёт управление split_free с аргументами ar,v,file_version. Сам вызов записан как отдельная инструкция.

AST · строки 141–147

```
146 Вызывает split_free(ar,v,file_version)
```

<a id="sym-1744625"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/variant2.hpp, строка 151 · function

```
void boost::serialization::serialize(Archive & ar,variant2::monostate &,const unsigned int)
```

AST · строки 151–152

```
152 Пустое тело функции.
```

<a id="sym-1744626"></a>

## boost::serialization::tracking_level::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/variant2.hpp, строка 170 · prototype

```
boost::serialization::tracking_level::BOOST_STATIC_CONSTANT(int,value=type::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1744627"></a>

## boost::serialization::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/vector.hpp, строка 61 · function

```
void boost::serialization::save(Archive & ar,const std::vector<U,Allocator> & t,const unsigned int,mpl::false_)
```

AST · строки 61–70

```
67 Вызывает boost::serialization::stl::save_collection<Archive, STD::vector<U, Allocator> >( ar, t )
```

<a id="sym-1744628"></a>

## boost::serialization::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/vector.hpp, строка 73 · function

```
void boost::serialization::load(Archive & ar,std::vector<U,Allocator> & t,const unsigned int,mpl::false_)
```

AST · строки 73–91

```
79 Объявляет — const boost::serialization::library_version_type library_version( ar.get_library_version() );
83 Объявляет — item_version_type item_version(0);
84 Объявляет — collection_size_type count;
85 Операция — ar >> BOOST_SERIALIZATION_NVP(count)
86 Если (boost::serialization::library_version_type(3) < library_version)
87   Операция — ar >> BOOST_SERIALIZATION_NVP(item_version)
89 Вызывает t.reserve(count)
90 Вызывает stl::collection_load_impl(ar, t, count, item_version)
```

<a id="sym-1744629"></a>

## boost::serialization::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/vector.hpp, строка 96 · function

```
void boost::serialization::save(Archive & ar,const std::vector<U,Allocator> & t,const unsigned int,mpl::true_)
```

AST · строки 96–110

```
102 Объявляет — const collection_size_type count(t.size());
103 Операция — ar << BOOST_SERIALIZATION_NVP(count)
104 Если (!t.empty())
106   Операция — ar << serialization::make_array<const U, collection_size_type>( static_cast<const U *>(&t[0]), count )
```

<a id="sym-1744630"></a>

## boost::serialization::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/vector.hpp, строка 113 · function

```
void boost::serialization::load(Archive & ar,std::vector<U,Allocator> & t,const unsigned int,mpl::true_)
```

AST · строки 113–132

```
119 Объявляет — collection_size_type count(t.size());
120 Операция — ar >> BOOST_SERIALIZATION_NVP(count)
121 Вызывает t.resize(count)
122 Объявляет — unsigned int item_version=0;
123 Если (BOOST_SERIALIZATION_VECTOR_VERSIONED(ar.get_library_version()))
124   Операция — ar >> BOOST_SERIALIZATION_NVP(item_version)
126 Если (!t.empty())
128   Операция — ar >> serialization::make_array<U, collection_size_type>( static_cast<U *>(&t[0]), count )
```

<a id="sym-1744631"></a>

## boost::serialization::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/vector.hpp, строка 137 · function

```
void boost::serialization::save(Archive & ar,const std::vector<U,Allocator> & t,const unsigned int file_version)
```

AST · строки 137–147

```
142 Операция — typedef typename boost::serialization::use_array_optimization<Archive>::template apply< typename remove_const<U>::type >::type use_optimized;
146 Вызывает save(ar,t,file_version, use_optimized())
```

<a id="sym-1744632"></a>

## boost::serialization::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/vector.hpp, строка 150 · function

```
void boost::serialization::load(Archive & ar,std::vector<U,Allocator> & t,const unsigned int file_version)
```

AST · строки 150–167

```
155 Ветка препроцессора — #ifdef BOOST_SERIALIZATION_VECTOR_135_HPP
156   Если (ar.get_library_version()==boost::serialization::library_version_type(5))
158     Вызывает load(ar,t,file_version, boost::is_arithmetic<U>())
159     Завершает вызов без значения
162 Операция — typedef typename boost::serialization::use_array_optimization<Archive>::template apply< typename remove_const<U>::type >::type use_optimized;
166 Вызывает load(ar,t,file_version, use_optimized())
```

<a id="sym-1744633"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/vector.hpp, строка 172 · function

```
void boost::serialization::serialize(Archive & ar,std::vector<U,Allocator> & t,const unsigned int file_version)
```

Передаёт управление boost::serialization::split_free с аргументами ar, t, file_version. Сам вызов записан как отдельная инструкция.

AST · строки 172–178

```
177 Вызывает boost::serialization::split_free(ar, t, file_version)
```

<a id="sym-1744634"></a>

## boost::serialization::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/vector.hpp, строка 183 · function

```
void boost::serialization::save(Archive & ar,const std::vector<bool,Allocator> & t,const unsigned int)
```

AST · строки 183–196

```
189 Объявляет — collection_size_type count (t.size());
190 Операция — ar << BOOST_SERIALIZATION_NVP(count)
191 Объявляет — std::vector<bool>::const_iterator it = t.begin();
192 Цикл с условием — while(count-- > 0)
193   Объявляет — bool tb = *it++;
194   Операция — ar << boost::serialization::make_nvp("item", tb)
```

<a id="sym-1744635"></a>

## boost::serialization::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/vector.hpp, строка 199 · function

```
void boost::serialization::load(Archive & ar,std::vector<bool,Allocator> & t,const unsigned int)
```

AST · строки 199–213

```
205 Объявляет — collection_size_type count;
206 Операция — ar >> BOOST_SERIALIZATION_NVP(count)
207 Вызывает t.resize(count)
208 Цикл — for(collection_size_type i = collection_size_type(0); i < count; ++i)
209   Объявляет — bool b;
210   Операция — ar >> boost::serialization::make_nvp("item", b)
211   Записывает в t[i] значение b
```

<a id="sym-1744636"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/vector.hpp, строка 218 · function

```
void boost::serialization::serialize(Archive & ar,std::vector<bool,Allocator> & t,const unsigned int file_version)
```

Передаёт управление boost::serialization::split_free с аргументами ar, t, file_version. Сам вызов записан как отдельная инструкция.

AST · строки 218–224

```
223 Вызывает boost::serialization::split_free(ar, t, file_version)
```

<a id="sym-1744637"></a>

## boost::serialization::version::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/version.hpp, строка 52 · prototype

```
boost::serialization::version::BOOST_STATIC_CONSTANT(int,value=version::type::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1744638"></a>

## boost::serialization::void_upcast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/void_cast.hpp, строка 52 · prototype

```
BOOST_SERIALIZATION_DECL void const * boost::serialization::void_upcast(extended_type_info const & derived,extended_type_info const & base,void const * const t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1744639"></a>

## boost::serialization::void_upcast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/void_cast.hpp, строка 59 · function

```
void * boost::serialization::void_upcast(extended_type_info const & derived,extended_type_info const & base,void * const t)
```

AST · строки 59–69

```
64 Возвращает const_cast<void*>(void_upcast( derived, base, const_cast<void const *>(t) ))
```

<a id="sym-1744640"></a>

## boost::serialization::void_downcast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/void_cast.hpp, строка 72 · prototype

```
BOOST_SERIALIZATION_DECL void const * boost::serialization::void_downcast(extended_type_info const & derived,extended_type_info const & base,void const * const t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1744641"></a>

## boost::serialization::void_downcast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/void_cast.hpp, строка 79 · function

```
void * boost::serialization::void_downcast(extended_type_info const & derived,extended_type_info const & base,void * const t)
```

AST · строки 79–89

```
84 Возвращает const_cast<void*>(void_downcast( derived, base, const_cast<void const *>(t) ))
```

<a id="sym-1744642"></a>

## boost::serialization::void_cast_detail::void_caster::recursive_register

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/void_cast.hpp, строка 111 · prototype

```
BOOST_SERIALIZATION_DECL void boost::serialization::void_cast_detail::void_caster::recursive_register(bool includes_virtual_base=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1744643"></a>

## boost::serialization::void_cast_detail::void_caster::recursive_unregister

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/void_cast.hpp, строка 112 · prototype

```
BOOST_SERIALIZATION_DECL void boost::serialization::void_cast_detail::void_caster::recursive_unregister() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1744644"></a>

## boost::serialization::void_cast_detail::void_caster::has_virtual_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/void_cast.hpp, строка 113 · prototype

```
bool boost::serialization::void_cast_detail::void_caster::has_virtual_base() const
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1744645"></a>

## boost::serialization::void_cast_detail::void_caster::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/void_cast.hpp, строка 126 · prototype

```
bool boost::serialization::void_cast_detail::void_caster::operator <(const void_caster & rhs) const
```

Комментарий исходника

```
note that void_casters are keyed on value of
member extended type info records - NOT their
addresses.  This is necessary in order for the
void cast operations to work across dll and exe
module boundaries.
```

<a id="sym-1744646"></a>

## boost::serialization::void_cast_detail::void_caster::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/void_cast.hpp, строка 128 · function

```
const void_caster & boost::serialization::void_cast_detail::void_caster::operator *()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 128–130

```
129 Возвращает *this
```

<a id="sym-1744647"></a>

## boost::serialization::void_cast_detail::void_caster::upcast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/void_cast.hpp, строка 132 · prototype

```
void const * boost::serialization::void_cast_detail::void_caster::upcast(void const * const t) const
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1744648"></a>

## boost::serialization::void_cast_detail::void_caster::downcast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/void_cast.hpp, строка 133 · prototype

```
void const * boost::serialization::void_cast_detail::void_caster::downcast(void const * const t) const
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1744649"></a>

## boost::serialization::void_cast_detail::void_caster::void_caster

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/void_cast.hpp, строка 135 · function

```
boost::serialization::void_cast_detail::void_caster::void_caster(extended_type_info const * derived,extended_type_info const * base,std::ptrdiff_t difference=0,void_caster const * const parent=0)
```

AST · строки 135–145

```
140 Инициализирует — : m_derived(derived), m_base(base), m_difference(difference), m_parent(parent)
145 Пустое тело функции.
```

<a id="sym-1744650"></a>

## boost::serialization::void_cast_detail::void_caster::~void_caster

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/void_cast.hpp, строка 146 · function

```
boost::serialization::void_cast_detail::void_caster::~void_caster()
```

AST · строки 146–146

```
146 Пустое тело функции.
```

<a id="sym-1744651"></a>

## boost::serialization::void_cast_detail::void_caster_primitive::downcast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/void_cast.hpp, строка 158 · function

```
void const * boost::serialization::void_cast_detail::void_caster_primitive::downcast(void const * const t) const
```

AST · строки 158–164

```
159 Объявляет — const Derived * d = boost::serialization::smart_cast<const Derived *, const Base *>( static_cast<const Base *>(t) );
163 Возвращает d
```

<a id="sym-1744652"></a>

## boost::serialization::void_cast_detail::void_caster_primitive::upcast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/void_cast.hpp, строка 165 · function

```
void const * boost::serialization::void_cast_detail::void_caster_primitive::upcast(void const * const t) const
```

AST · строки 165–171

```
166 Объявляет — const Base * b = boost::serialization::smart_cast<const Base *, const Derived *>( static_cast<const Derived *>(t) );
170 Возвращает b
```

<a id="sym-1744653"></a>

## boost::serialization::void_cast_detail::void_caster_primitive::has_virtual_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/void_cast.hpp, строка 172 · function

```
bool boost::serialization::void_cast_detail::void_caster_primitive::has_virtual_base() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 172–174

```
173 Возвращает false
```

<a id="sym-1744654"></a>

## boost::serialization::void_cast_detail::void_caster_primitive::void_caster_primitive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/void_cast.hpp, строка 176 · prototype

```
boost::serialization::void_cast_detail::void_caster_primitive::void_caster_primitive()
```

[Разбор связанной реализации](symbols-1745.md#sym-1744656)

<a id="sym-1744655"></a>

## boost::serialization::void_cast_detail::void_caster_primitive::base_offset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/void_cast.hpp, строка 180 · function

```
std::ptrdiff_t boost::serialization::void_cast_detail::void_caster_primitive::base_offset()
```

AST · строки 180–186

```
181 Объявляет — typename boost::aligned_storage<sizeof(Derived)>::type data;
182 Возвращает reinterpret_cast<char*>(&data) - reinterpret_cast<char*>( static_cast<Base*>( reinterpret_cast<Derived*>(&data)))
```

<a id="sym-1744656"></a>

## boost::serialization::void_cast_detail::void_caster_primitive::void_caster_primitive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/void_cast.hpp, строка 190 · function

```
boost::serialization::void_cast_detail::void_caster_primitive::void_caster_primitive()
```

AST · строки 190–198

```
190 Инициализирует — : void_caster( & type_info_implementation<Derived>::type::get_const_instance(), & type_info_implementation<Base>::type::get_const_instance(), base_offset() )
197 Вызывает recursive_register()
```

<a id="sym-1744657"></a>

## boost::serialization::void_cast_detail::void_caster_primitive::~void_caster_primitive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/void_cast.hpp, строка 201 · function

```
boost::serialization::void_cast_detail::void_caster_primitive::~void_caster_primitive()
```

Передаёт управление recursive_unregister без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 201–203

```
202 Вызывает recursive_unregister()
```

<a id="sym-1744658"></a>

## boost::serialization::void_cast_detail::void_caster_virtual_base::has_virtual_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/void_cast.hpp, строка 209 · function

```
bool boost::serialization::void_cast_detail::void_caster_virtual_base::has_virtual_base() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 209–211

```
210 Возвращает true
```

<a id="sym-1744659"></a>

## boost::serialization::void_cast_detail::void_caster_virtual_base::downcast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/void_cast.hpp, строка 213 · function

```
void const * boost::serialization::void_cast_detail::void_caster_virtual_base::downcast(void const * const t) const
```

AST · строки 213–219

```
214 Объявляет — const Derived * d = dynamic_cast<const Derived *>( static_cast<const Base *>(t) );
218 Возвращает d
```

<a id="sym-1744660"></a>

## boost::serialization::void_cast_detail::void_caster_virtual_base::upcast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/void_cast.hpp, строка 220 · function

```
void const * boost::serialization::void_cast_detail::void_caster_virtual_base::upcast(void const * const t) const
```

AST · строки 220–226

```
221 Объявляет — const Base * b = dynamic_cast<const Base *>( static_cast<const Derived *>(t) );
225 Возвращает b
```

<a id="sym-1744661"></a>

## boost::serialization::void_cast_detail::void_caster_virtual_base::void_caster_virtual_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/void_cast.hpp, строка 227 · prototype

```
boost::serialization::void_cast_detail::void_caster_virtual_base::void_caster_virtual_base()
```

[Разбор связанной реализации](symbols-1745.md#sym-1744662)

<a id="sym-1744662"></a>

## boost::serialization::void_cast_detail::void_caster_virtual_base::void_caster_virtual_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/void_cast.hpp, строка 236 · function

```
boost::serialization::void_cast_detail::void_caster_virtual_base::void_caster_virtual_base()
```

AST · строки 236–243

```
236 Инициализирует — : void_caster( & (type_info_implementation<Derived>::type::get_const_instance()), & (type_info_implementation<Base>::type::get_const_instance()) )
242 Вызывает recursive_register(true)
```

<a id="sym-1744663"></a>

## boost::serialization::void_cast_detail::void_caster_virtual_base::~void_caster_virtual_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/void_cast.hpp, строка 246 · function

```
boost::serialization::void_cast_detail::void_caster_virtual_base::~void_caster_virtual_base()
```

Передаёт управление recursive_unregister без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 246–248

```
247 Вызывает recursive_unregister()
```

<a id="sym-1744664"></a>

## boost::serialization::void_cast_register

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/void_cast.hpp, строка 270 · function

```
BOOST_DLLEXPORT const void_cast_detail::void_caster & boost::serialization::void_cast_register(Derived const *,Base const *)
```

Границы Ctags · строки 270–285

```
274 Операция — typedef typename mpl::eval_if<boost::is_virtual_base_of<Base,Derived>, mpl::identity< void_cast_detail::void_caster_virtual_base<Derived, Base> > ,// else mpl::identity< void_cast_detail::void_caster_primitive<Derived, Base> > >::type typex;
284 Возвращает singleton<typex>::get_const_instance()
```

<a id="sym-1744665"></a>

## boost::serialization::void_cast_register

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/void_cast_fwd.hpp, строка 30 · prototype

```
BOOST_DLLEXPORT const void_cast_detail::void_caster & boost::serialization::void_cast_register(const Derived * dnull=NULL,const Base * bnull=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1744666"></a>

## boost::serialization::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/weak_ptr.hpp, строка 26 · function

```
void boost::serialization::save(Archive & ar,const boost::weak_ptr<T> & t,const unsigned int)
```

AST · строки 26–33

```
31 Объявляет — const boost::shared_ptr< T > sp = t.lock();
32 Операция — ar << boost::serialization::make_nvp("weak_ptr", sp)
```

<a id="sym-1744667"></a>

## boost::serialization::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/weak_ptr.hpp, строка 36 · function

```
void boost::serialization::load(Archive & ar,boost::weak_ptr<T> & t,const unsigned int)
```

AST · строки 36–44

```
41 Объявляет — boost::shared_ptr< T > sp;
42 Операция — ar >> boost::serialization::make_nvp("weak_ptr", sp)
43 Записывает в t значение sp
```

<a id="sym-1744668"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/weak_ptr.hpp, строка 47 · function

```
void boost::serialization::serialize(Archive & ar,boost::weak_ptr<T> & t,const unsigned int file_version)
```

Передаёт управление boost::serialization::split_free с аргументами ar, t, file_version. Сам вызов записан как отдельная инструкция.

AST · строки 47–53

```
52 Вызывает boost::serialization::split_free(ar, t, file_version)
```

<a id="sym-1744669"></a>

## boost::serialization::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/weak_ptr.hpp, строка 65 · function

```
void boost::serialization::save(Archive & ar,const std::weak_ptr<T> & t,const unsigned int)
```

AST · строки 65–72

```
70 Объявляет — const std::shared_ptr< T > sp = t.lock();
71 Операция — ar << boost::serialization::make_nvp("weak_ptr", sp)
```

<a id="sym-1744670"></a>

## boost::serialization::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/weak_ptr.hpp, строка 75 · function

```
void boost::serialization::load(Archive & ar,std::weak_ptr<T> & t,const unsigned int)
```

AST · строки 75–83

```
80 Объявляет — std::shared_ptr< T > sp;
81 Операция — ar >> boost::serialization::make_nvp("weak_ptr", sp)
82 Записывает в t значение sp
```

<a id="sym-1744671"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/serialization/weak_ptr.hpp, строка 86 · function

```
void boost::serialization::serialize(Archive & ar,std::weak_ptr<T> & t,const unsigned int file_version)
```

Передаёт управление boost::serialization::split_free с аргументами ar, t, file_version. Сам вызов записан как отдельная инструкция.

AST · строки 86–92

```
91 Вызывает boost::serialization::split_free(ar, t, file_version)
```

<a id="sym-1744672"></a>

## boost::signals2::null_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/connection.hpp, строка 32 · function

```
void boost::signals2::null_deleter(const void *)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-1744673"></a>

## boost::signals2::detail::garbage_collecting_lock::garbage_collecting_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/connection.hpp, строка 43 · function

```
boost::signals2::detail::garbage_collecting_lock::garbage_collecting_lock(Mutex & m)
```

AST · строки 43–45

```
43 Инициализирует — : lock(m)
45 Пустое тело функции.
```

<a id="sym-1744674"></a>

## boost::signals2::detail::garbage_collecting_lock::add_trash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/connection.hpp, строка 46 · function

```
void boost::signals2::detail::garbage_collecting_lock::add_trash(const shared_ptr<void> & piece_of_trash)
```

Передаёт управление garbage.push_back с аргументами piece_of_trash. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает garbage.push_back(piece_of_trash)
```

<a id="sym-1744675"></a>

## boost::signals2::detail::connection_body_base::connection_body_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/connection.hpp, строка 61 · function

```
boost::signals2::detail::connection_body_base::connection_body_base()
```

AST · строки 61–64

```
61 Инициализирует — : _connected(true), m_slot_refcount(1)
63 Пустое тело функции.
```

<a id="sym-1744676"></a>

## boost::signals2::detail::connection_body_base::~connection_body_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/connection.hpp, строка 65 · function

```
boost::signals2::detail::connection_body_base::~connection_body_base()
```

AST · строки 65–65

```
65 Пустое тело функции.
```

<a id="sym-1744677"></a>

## boost::signals2::detail::connection_body_base::disconnect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/connection.hpp, строка 66 · function

```
void boost::signals2::detail::connection_body_base::disconnect()
```

AST · строки 66–70

```
68 Объявляет — garbage_collecting_lock<connection_body_base> local_lock(*this);
69 Вызывает nolock_disconnect(local_lock)
```

<a id="sym-1744678"></a>

## boost::signals2::detail::connection_body_base::nolock_disconnect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/connection.hpp, строка 72 · function

```
void boost::signals2::detail::connection_body_base::nolock_disconnect(garbage_collecting_lock<Mutex> & lock_arg) const
```

AST · строки 72–79

```
74 Если (_connected)
76   Записывает в _connected значение false
77   Вызывает dec_slot_refcount(lock_arg)
```

<a id="sym-1744679"></a>

## boost::signals2::detail::connection_body_base::connected

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/connection.hpp, строка 80 · prototype

```
bool boost::signals2::detail::connection_body_base::connected() const
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1744680"></a>

## boost::signals2::detail::connection_body_base::get_blocker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/connection.hpp, строка 81 · function

```
shared_ptr<void> boost::signals2::detail::connection_body_base::get_blocker()
```

AST · строки 81–91

```
83 Объявляет — unique_lock<connection_body_base> local_lock(*this);
84 Объявляет — shared_ptr<void> blocker = _weak_blocker.lock();
85 Если (blocker == shared_ptr<void>())
87   Вызывает blocker.reset(this, &null_deleter)
88   Записывает в _weak_blocker значение blocker
90 Возвращает blocker
```

<a id="sym-1744681"></a>

## boost::signals2::detail::connection_body_base::blocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/connection.hpp, строка 92 · function

```
bool boost::signals2::detail::connection_body_base::blocked() const
```

AST · строки 92–95

```
94 Возвращает !_weak_blocker.expired()
```

<a id="sym-1744682"></a>

## boost::signals2::detail::connection_body_base::nolock_nograb_blocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/connection.hpp, строка 96 · function

```
bool boost::signals2::detail::connection_body_base::nolock_nograb_blocked() const
```

AST · строки 96–99

```
98 Возвращает nolock_nograb_connected() == false || blocked()
```

<a id="sym-1744683"></a>

## boost::signals2::detail::connection_body_base::nolock_nograb_connected

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/connection.hpp, строка 100 · function

```
bool boost::signals2::detail::connection_body_base::nolock_nograb_connected() const
```

AST · строки 100–100

```
100 Возвращает _connected
```

<a id="sym-1744684"></a>

## boost::signals2::detail::connection_body_base::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/connection.hpp, строка 102 · prototype

```
void boost::signals2::detail::connection_body_base::lock()
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1744685"></a>

## boost::signals2::detail::connection_body_base::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/connection.hpp, строка 103 · prototype

```
void boost::signals2::detail::connection_body_base::unlock()
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1744686"></a>

## boost::signals2::detail::connection_body_base::inc_slot_refcount

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/connection.hpp, строка 112 · function

```
void boost::signals2::detail::connection_body_base::inc_slot_refcount(const garbage_collecting_lock<Mutex> &)
```

AST · строки 112–116

```
114 Вызывает BOOST_ASSERT(m_slot_refcount != 0)
115 Операция — ++m_slot_refcount
```

<a id="sym-1744687"></a>

## boost::signals2::detail::connection_body_base::dec_slot_refcount

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/connection.hpp, строка 122 · function

```
void boost::signals2::detail::connection_body_base::dec_slot_refcount(garbage_collecting_lock<Mutex> & lock_arg) const
```

AST · строки 122–129

```
124 Вызывает BOOST_ASSERT(m_slot_refcount != 0)
125 Если (--m_slot_refcount == 0)
127   Вызывает lock_arg.add_trash(release_slot())
```

<a id="sym-1744688"></a>

## boost::signals2::detail::connection_body_base::release_slot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/connection.hpp, строка 132 · prototype

```
shared_ptr<void> boost::signals2::detail::connection_body_base::release_slot() const
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1744689"></a>

## boost::signals2::detail::connection_body::connection_body

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/connection.hpp, строка 145 · function

```
boost::signals2::detail::connection_body::connection_body(const SlotType & slot_in,const boost::shared_ptr<mutex_type> & signal_mutex)
```

AST · строки 145–148

```
145 Инициализирует — : m_slot(new SlotType(slot_in)), _mutex(signal_mutex)
147 Пустое тело функции.
```

<a id="sym-1744690"></a>

## boost::signals2::detail::connection_body::~connection_body

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/connection.hpp, строка 149 · function

```
boost::signals2::detail::connection_body::~connection_body()
```

AST · строки 149–149

```
149 Пустое тело функции.
```

<a id="sym-1744691"></a>

## boost::signals2::detail::connection_body::connected

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/connection.hpp, строка 150 · function

```
bool boost::signals2::detail::connection_body::connected() const
```

AST · строки 150–155

```
152 Объявляет — garbage_collecting_lock<mutex_type> local_lock(*_mutex);
153 Вызывает nolock_grab_tracked_objects(local_lock, detail::null_output_iterator())
154 Возвращает nolock_nograb_connected()
```

<a id="sym-1744692"></a>

## boost::signals2::detail::connection_body::group_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/connection.hpp, строка 156 · function

```
const GroupKey & boost::signals2::detail::connection_body::group_key() const
```

Границы Ctags · строки 156–156

```
156 Возвращает _group_key
```

<a id="sym-1744693"></a>

## boost::signals2::detail::connection_body::set_group_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/connection.hpp, строка 157 · function

```
void boost::signals2::detail::connection_body::set_group_key(const GroupKey & key)
```

Выполняет присваивание _group_key из key. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 157–157

```
157 Записывает в _group_key значение key
```

<a id="sym-1744694"></a>

## boost::signals2::detail::connection_body::disconnect_expired_slot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/connection.hpp, строка 159 · function

```
void boost::signals2::detail::connection_body::disconnect_expired_slot(garbage_collecting_lock<M> & lock_arg)
```

AST · строки 159–167

```
161 Если (!m_slot)
161   Завершает вызов без значения
162 Объявляет — bool expired = slot().expired();
163 Если (expired == true)
165   Вызывает nolock_disconnect(lock_arg)
```

<a id="sym-1744695"></a>

## boost::signals2::detail::connection_body::nolock_grab_tracked_objects

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/connection.hpp, строка 169 · function

```
void boost::signals2::detail::connection_body::nolock_grab_tracked_objects(garbage_collecting_lock<M> & lock_arg,OutputIterator inserter) const
```

AST · строки 169–193

```
172 Если (!m_slot)
172   Завершает вызов без значения
173 Объявляет — slot_base::tracked_container_type::const_iterator it;
174 Цикл — for(it = slot().tracked_objects().begin(); it != slot().tracked_objects().end(); ++it)
178   Объявляет — void_shared_ptr_variant locked_object ( apply_visitor ( detail::lock_weak_ptr_visitor(), *it ) );
186   Если (apply_visitor(detail::expired_weak_ptr_visitor(), *it))
188     Вызывает nolock_disconnect(lock_arg)
189     Завершает вызов без значения
191   Записывает в *inserter++ значение locked_object
```

<a id="sym-1744696"></a>

## boost::signals2::detail::connection_body::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/connection.hpp, строка 195 · function

```
void boost::signals2::detail::connection_body::lock()
```

Передаёт управление _mutex->lock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 195–198

```
197 Вызывает _mutex->lock()
```

<a id="sym-1744697"></a>

## boost::signals2::detail::connection_body::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/connection.hpp, строка 199 · function

```
void boost::signals2::detail::connection_body::unlock()
```

Передаёт управление _mutex->unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 199–202

```
201 Вызывает _mutex->unlock()
```

<a id="sym-1744698"></a>

## boost::signals2::detail::connection_body::slot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/connection.hpp, строка 203 · function

```
SlotType & boost::signals2::detail::connection_body::slot()
```

Границы Ctags · строки 203–206

```
205 Возвращает *m_slot
```

<a id="sym-1744699"></a>

## boost::signals2::detail::connection_body::slot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/connection.hpp, строка 207 · function

```
const SlotType & boost::signals2::detail::connection_body::slot() const
```

Границы Ctags · строки 207–210

```
209 Возвращает *m_slot
```

<a id="sym-1744700"></a>

## boost::signals2::detail::connection_body::release_slot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/connection.hpp, строка 212 · function

```
shared_ptr<void> boost::signals2::detail::connection_body::release_slot() const
```

AST · строки 212–218

```
215 Объявляет — shared_ptr<void> released_slot = m_slot;
216 Вызывает m_slot.reset()
217 Возвращает released_slot
```

<a id="sym-1744701"></a>

## boost::signals2::connection::connection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/connection.hpp, строка 233 · function

```
boost::signals2::connection::connection()
```

Границы Ctags · строки 233–233

```
233 Пустое тело функции.
```

<a id="sym-1744702"></a>

## boost::signals2::connection::connection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/connection.hpp, строка 234 · function

```
boost::signals2::connection::connection(const connection & other)
```

AST · строки 234–235

```
234 Инициализирует — : _weak_connection_body(other._weak_connection_body)
235 Пустое тело функции.
```

<a id="sym-1744703"></a>

## boost::signals2::connection::connection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/connection.hpp, строка 236 · function

```
boost::signals2::connection::connection(const boost::weak_ptr<detail::connection_body_base> & connectionBody)
```

AST · строки 236–238

```
236 Инициализирует — : _weak_connection_body(connectionBody)
238 Пустое тело функции.
```

<a id="sym-1744704"></a>

## boost::signals2::connection::connection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/connection.hpp, строка 242 · function

```
boost::signals2::connection::connection(connection && other)
```

AST · строки 242–247

```
242 Инициализирует — : _weak_connection_body(std::move(other._weak_connection_body))
246 Вызывает other._weak_connection_body.reset()
```

<a id="sym-1744705"></a>

## boost::signals2::connection::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/connection.hpp, строка 248 · function

```
connection & boost::signals2::connection::operator =(connection && other)
```

Границы Ctags · строки 248–256

```
250 Если (&other == this)
250   Возвращает *this
251 Записывает в _weak_connection_body значение std::move(other._weak_connection_body)
254 Вызывает other._weak_connection_body.reset()
255 Возвращает *this
```

<a id="sym-1744706"></a>

## boost::signals2::connection::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/connection.hpp, строка 258 · function

```
connection & boost::signals2::connection::operator =(const connection & other)
```

Границы Ctags · строки 258–263

```
260 Если (&other == this)
260   Возвращает *this
261 Записывает в _weak_connection_body значение other._weak_connection_body
262 Возвращает *this
```

<a id="sym-1744707"></a>

## boost::signals2::connection::~connection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/connection.hpp, строка 265 · function

```
boost::signals2::connection::~connection()
```

AST · строки 265–265

```
265 Пустое тело функции.
```

<a id="sym-1744708"></a>

## boost::signals2::connection::disconnect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/connection.hpp, строка 266 · function

```
void boost::signals2::connection::disconnect() const
```

AST · строки 266–271

```
268 Объявляет — boost::shared_ptr<detail::connection_body_base> connectionBody(_weak_connection_body.lock());
269 Если (connectionBody == 0)
269   Завершает вызов без значения
270 Вызывает connectionBody->disconnect()
```

<a id="sym-1744709"></a>

## boost::signals2::connection::connected

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/connection.hpp, строка 272 · function

```
bool boost::signals2::connection::connected() const
```

AST · строки 272–277

```
274 Объявляет — boost::shared_ptr<detail::connection_body_base> connectionBody(_weak_connection_body.lock());
275 Если (connectionBody == 0)
275   Возвращает false
276 Возвращает connectionBody->connected()
```

<a id="sym-1744710"></a>

## boost::signals2::connection::blocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/connection.hpp, строка 278 · function

```
bool boost::signals2::connection::blocked() const
```

AST · строки 278–283

```
280 Объявляет — boost::shared_ptr<detail::connection_body_base> connectionBody(_weak_connection_body.lock());
281 Если (connectionBody == 0)
281   Возвращает true
282 Возвращает connectionBody->blocked()
```

<a id="sym-1744711"></a>

## boost::signals2::connection::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/connection.hpp, строка 284 · function

```
bool boost::signals2::connection::operator ==(const connection & other) const
```

AST · строки 284–289

```
286 Объявляет — boost::shared_ptr<detail::connection_body_base> connectionBody(_weak_connection_body.lock());
287 Объявляет — boost::shared_ptr<detail::connection_body_base> otherConnectionBody(other._weak_connection_body.lock());
288 Возвращает connectionBody == otherConnectionBody
```

<a id="sym-1744712"></a>

## boost::signals2::connection::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/connection.hpp, строка 290 · function

```
bool boost::signals2::connection::operator !=(const connection & other) const
```

AST · строки 290–293

```
292 Возвращает !(*this == other)
```

<a id="sym-1744713"></a>

## boost::signals2::connection::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/connection.hpp, строка 294 · function

```
bool boost::signals2::connection::operator <(const connection & other) const
```

AST · строки 294–299

```
296 Объявляет — boost::shared_ptr<detail::connection_body_base> connectionBody(_weak_connection_body.lock());
297 Объявляет — boost::shared_ptr<detail::connection_body_base> otherConnectionBody(other._weak_connection_body.lock());
298 Возвращает connectionBody < otherConnectionBody
```

<a id="sym-1744714"></a>

## boost::signals2::connection::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/connection.hpp, строка 300 · function

```
void boost::signals2::connection::swap(connection & other)
```

AST · строки 300–304

```
302 Объявляет — using std::swap;
303 Вызывает swap(_weak_connection_body, other._weak_connection_body)
```

<a id="sym-1744715"></a>

## boost::signals2::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/connection.hpp, строка 309 · function

```
void boost::signals2::swap(connection & conn1,connection & conn2)
```

Передаёт управление conn1.swap с аргументами conn2. Сам вызов записан как отдельная инструкция.

AST · строки 309–312

```
311 Вызывает conn1.swap(conn2)
```

<a id="sym-1744716"></a>

## boost::signals2::scoped_connection::scoped_connection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/connection.hpp, строка 317 · function

```
boost::signals2::scoped_connection::scoped_connection()
```

Границы Ctags · строки 317–317

```
317 Пустое тело функции.
```

<a id="sym-1744717"></a>

## boost::signals2::scoped_connection::scoped_connection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/connection.hpp, строка 318 · function

```
boost::signals2::scoped_connection::scoped_connection(const connection & other)
```

AST · строки 318–320

```
318 Инициализирует — : connection(other)
320 Пустое тело функции.
```

<a id="sym-1744718"></a>

## boost::signals2::scoped_connection::~scoped_connection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/connection.hpp, строка 321 · function

```
boost::signals2::scoped_connection::~scoped_connection()
```

Передаёт управление disconnect без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 321–324

```
323 Вызывает disconnect()
```

<a id="sym-1744719"></a>

## boost::signals2::scoped_connection::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/connection.hpp, строка 325 · function

```
scoped_connection & boost::signals2::scoped_connection::operator =(const connection & rhs)
```

Границы Ctags · строки 325–330

```
327 Вызывает disconnect()
328 Вызывает connection::operator=(rhs)
329 Возвращает *this
```

<a id="sym-1744720"></a>

## boost::signals2::scoped_connection::scoped_connection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/connection.hpp, строка 334 · function

```
boost::signals2::scoped_connection::scoped_connection(scoped_connection && other)
```

AST · строки 334–336

```
334 Инициализирует — : connection(std::move(other))
335 Пустое тело функции.
```

<a id="sym-1744721"></a>

## boost::signals2::scoped_connection::scoped_connection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/connection.hpp, строка 337 · function

```
boost::signals2::scoped_connection::scoped_connection(connection && other)
```

AST · строки 337–339

```
337 Инициализирует — : connection(std::move(other))
338 Пустое тело функции.
```

<a id="sym-1744722"></a>

## boost::signals2::scoped_connection::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/connection.hpp, строка 340 · function

```
scoped_connection & boost::signals2::scoped_connection::operator =(scoped_connection && other)
```

Границы Ctags · строки 340–346

```
342 Если (&other == this)
342   Возвращает *this
343 Вызывает disconnect()
344 Вызывает connection::operator=(std::move(other))
345 Возвращает *this
```

<a id="sym-1744723"></a>

## boost::signals2::scoped_connection::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/connection.hpp, строка 347 · function

```
scoped_connection & boost::signals2::scoped_connection::operator =(connection && other)
```

Границы Ctags · строки 347–353

```
349 Если (&other == this)
349   Возвращает *this
350 Вызывает disconnect()
351 Вызывает connection::operator=(std::move(other))
352 Возвращает *this
```

<a id="sym-1744724"></a>

## boost::signals2::scoped_connection::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/connection.hpp, строка 356 · function

```
connection boost::signals2::scoped_connection::release()
```

AST · строки 356–361

```
358 Объявляет — connection conn(_weak_connection_body);
359 Вызывает _weak_connection_body.reset()
360 Возвращает conn
```

<a id="sym-1744725"></a>

## boost::signals2::scoped_connection::scoped_connection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/connection.hpp, строка 363 · prototype

```
boost::signals2::scoped_connection::scoped_connection(const scoped_connection & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1744726"></a>

## boost::signals2::scoped_connection::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/connection.hpp, строка 364 · prototype

```
scoped_connection & boost::signals2::scoped_connection::operator =(const scoped_connection & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1744727"></a>

## boost::signals2::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/connection.hpp, строка 368 · function

```
void boost::signals2::swap(scoped_connection & conn1,scoped_connection & conn2)
```

Передаёт управление conn1.swap с аргументами conn2. Сам вызов записан как отдельная инструкция.

AST · строки 368–371

```
370 Вызывает conn1.swap(conn2)
```

<a id="sym-1744728"></a>

## boost::signals2::detail::adl_predestruct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/deconstruct.hpp, строка 45 · function

```
void boost::signals2::detail::adl_predestruct(...)
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-1744729"></a>

## boost::signals2::postconstructor_invoker::operator const shared_ptr<T>&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/deconstruct.hpp, строка 52 · function

```
boost::signals2::postconstructor_invoker::operator const shared_ptr<T>&() const
```

Возвращает результат postconstruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 52–55

```
54 Возвращает postconstruct()
```

<a id="sym-1744730"></a>

## boost::signals2::postconstructor_invoker::postconstruct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/deconstruct.hpp, строка 56 · function

```
const shared_ptr<T> & boost::signals2::postconstructor_invoker::postconstruct() const
```

Границы Ctags · строки 56–64

```
58 Если (!_postconstructed)
60   Вызывает adl_postconstruct(_sp, const_cast<typename boost::remove_const<T>::type *>(_sp.get()))
61   Записывает в _postconstructed значение true
63 Возвращает _sp
```

<a id="sym-1744731"></a>

## boost::signals2::postconstructor_invoker::postconstruct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/deconstruct.hpp, строка 67 · function

```
const shared_ptr<T> & boost::signals2::postconstructor_invoker::postconstruct(Args &&...args) const
```

Границы Ctags · строки 67–76

```
69 Если (!_postconstructed)
71   Вызывает adl_postconstruct(_sp, const_cast<typename boost::remove_const<T>::type *>(_sp.get()), std::forward<Args>(args)...)
73   Записывает в _postconstructed значение true
75 Возвращает _sp
```

<a id="sym-1744732"></a>

## boost::signals2::postconstructor_invoker::postconstruct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/deconstruct.hpp, строка 79 · function

```
const shared_ptr<T> & boost::signals2::postconstructor_invoker::postconstruct(const A1 & a1) const
```

Границы Ctags · строки 79–88

```
81 Если (!_postconstructed)
83   Вызывает adl_postconstruct(_sp, const_cast<typename boost::remove_const<T>::type *>(_sp.get()), a1)
85   Записывает в _postconstructed значение true
87 Возвращает _sp
```

<a id="sym-1744733"></a>

## boost::signals2::postconstructor_invoker::postconstruct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/deconstruct.hpp, строка 90 · function

```
const shared_ptr<T> & boost::signals2::postconstructor_invoker::postconstruct(const A1 & a1,const A2 & a2) const
```

Границы Ctags · строки 90–99

```
92 Если (!_postconstructed)
94   Вызывает adl_postconstruct(_sp, const_cast<typename boost::remove_const<T>::type *>(_sp.get()), a1, a2)
96   Записывает в _postconstructed значение true
98 Возвращает _sp
```

<a id="sym-1744734"></a>

## boost::signals2::postconstructor_invoker::postconstruct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/deconstruct.hpp, строка 101 · function

```
const shared_ptr<T> & boost::signals2::postconstructor_invoker::postconstruct(const A1 & a1,const A2 & a2,const A3 & a3) const
```

Границы Ctags · строки 101–110

```
103 Если (!_postconstructed)
105   Вызывает adl_postconstruct(_sp, const_cast<typename boost::remove_const<T>::type *>(_sp.get()), a1, a2, a3)
107   Записывает в _postconstructed значение true
109 Возвращает _sp
```

<a id="sym-1744735"></a>

## boost::signals2::postconstructor_invoker::postconstruct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/deconstruct.hpp, строка 112 · function

```
const shared_ptr<T> & boost::signals2::postconstructor_invoker::postconstruct(const A1 & a1,const A2 & a2,const A3 & a3,const A4 & a4) const
```

Границы Ctags · строки 112–121

```
114 Если (!_postconstructed)
116   Вызывает adl_postconstruct(_sp, const_cast<typename boost::remove_const<T>::type *>(_sp.get()), a1, a2, a3, a4)
118   Записывает в _postconstructed значение true
120 Возвращает _sp
```

<a id="sym-1744736"></a>

## boost::signals2::postconstructor_invoker::postconstruct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/deconstruct.hpp, строка 123 · function

```
const shared_ptr<T> & boost::signals2::postconstructor_invoker::postconstruct(const A1 & a1,const A2 & a2,const A3 & a3,const A4 & a4,const A5 & a5) const
```

Границы Ctags · строки 123–132

```
125 Если (!_postconstructed)
127   Вызывает adl_postconstruct(_sp, const_cast<typename boost::remove_const<T>::type *>(_sp.get()), a1, a2, a3, a4, a5)
129   Записывает в _postconstructed значение true
131 Возвращает _sp
```

<a id="sym-1744737"></a>

## boost::signals2::postconstructor_invoker::postconstruct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/deconstruct.hpp, строка 135 · function

```
const shared_ptr<T> & boost::signals2::postconstructor_invoker::postconstruct(const A1 & a1,const A2 & a2,const A3 & a3,const A4 & a4,const A5 & a5,const A6 & a6) const
```

Границы Ctags · строки 135–145

```
138 Если (!_postconstructed)
140   Вызывает adl_postconstruct(_sp, const_cast<typename boost::remove_const<T>::type *>(_sp.get()), a1, a2, a3, a4, a5, a6)
142   Записывает в _postconstructed значение true
144 Возвращает _sp
```

<a id="sym-1744738"></a>

## boost::signals2::postconstructor_invoker::postconstruct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/deconstruct.hpp, строка 148 · function

```
const shared_ptr<T> & boost::signals2::postconstructor_invoker::postconstruct(const A1 & a1,const A2 & a2,const A3 & a3,const A4 & a4,const A5 & a5,const A6 & a6,const A7 & a7) const
```

Границы Ctags · строки 148–158

```
151 Если (!_postconstructed)
153   Вызывает adl_postconstruct(_sp, const_cast<typename boost::remove_const<T>::type *>(_sp.get()), a1, a2, a3, a4, a5, a6, a7)
155   Записывает в _postconstructed значение true
157 Возвращает _sp
```

<a id="sym-1744739"></a>

## boost::signals2::postconstructor_invoker::postconstruct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/deconstruct.hpp, строка 161 · function

```
const shared_ptr<T> & boost::signals2::postconstructor_invoker::postconstruct(const A1 & a1,const A2 & a2,const A3 & a3,const A4 & a4,const A5 & a5,const A6 & a6,const A7 & a7,const A8 & a8) const
```

Границы Ctags · строки 161–171

```
164 Если (!_postconstructed)
166   Вызывает adl_postconstruct(_sp, const_cast<typename boost::remove_const<T>::type *>(_sp.get()), a1, a2, a3, a4, a5, a6, a7, a8)
168   Записывает в _postconstructed значение true
170 Возвращает _sp
```

<a id="sym-1744740"></a>

## boost::signals2::postconstructor_invoker::postconstruct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/deconstruct.hpp, строка 174 · function

```
const shared_ptr<T> & boost::signals2::postconstructor_invoker::postconstruct(const A1 & a1,const A2 & a2,const A3 & a3,const A4 & a4,const A5 & a5,const A6 & a6,const A7 & a7,const A8 & a8,const A9 & a9) const
```

Границы Ctags · строки 174–184

```
177 Если (!_postconstructed)
179   Вызывает adl_postconstruct(_sp, const_cast<typename boost::remove_const<T>::type *>(_sp.get()), a1, a2, a3, a4, a5, a6, a7, a8, a9)
181   Записывает в _postconstructed значение true
183 Возвращает _sp
```

<a id="sym-1744741"></a>

## boost::signals2::postconstructor_invoker::postconstructor_invoker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/deconstruct.hpp, строка 188 · function

```
boost::signals2::postconstructor_invoker::postconstructor_invoker(const shared_ptr<T> & sp)
```

AST · строки 188–190

```
188 Инициализирует — : _sp(sp), _postconstructed(false)
190 Пустое тело функции.
```

<a id="sym-1744742"></a>

## boost::signals2::detail::deconstruct_deleter::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/deconstruct.hpp, строка 218 · function

```
void boost::signals2::detail::deconstruct_deleter::destroy()
```

AST · строки 218–228

```
220 Если ( initialized_ )
222   Объявляет — T* p = reinterpret_cast< T* >( storage_.data_ );
223   Объявляет — using boost::signals2::detail::adl_predestruct;
224   Вызывает adl_predestruct(const_cast<typename boost::remove_const<T>::type *>(p))
225   Вызывает p->~T()
226   Записывает в initialized_ значение false
```

<a id="sym-1744743"></a>

## boost::signals2::detail::deconstruct_deleter::deconstruct_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/deconstruct.hpp, строка 232 · function

```
boost::signals2::detail::deconstruct_deleter::deconstruct_deleter()
```

AST · строки 232–234

```
232 Инициализирует — : initialized_( false )
233 Пустое тело функции.
```

<a id="sym-1744744"></a>

## boost::signals2::detail::deconstruct_deleter::deconstruct_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/deconstruct.hpp, строка 238 · function

```
boost::signals2::detail::deconstruct_deleter::deconstruct_deleter(const deconstruct_deleter &)
```

AST · строки 238–240

```
238 Инициализирует — : initialized_( false )
239 Пустое тело функции.
```

<a id="sym-1744745"></a>

## boost::signals2::detail::deconstruct_deleter::~deconstruct_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/deconstruct.hpp, строка 242 · function

```
boost::signals2::detail::deconstruct_deleter::~deconstruct_deleter()
```

Передаёт управление destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 242–245

```
244 Вызывает destroy()
```

<a id="sym-1744746"></a>

## boost::signals2::detail::deconstruct_deleter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/deconstruct.hpp, строка 247 · function

```
void boost::signals2::detail::deconstruct_deleter::operator ()(T *)
```

Передаёт управление destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 247–250

```
249 Вызывает destroy()
```

<a id="sym-1744747"></a>

## boost::signals2::detail::deconstruct_deleter::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/deconstruct.hpp, строка 252 · function

```
void * boost::signals2::detail::deconstruct_deleter::address()
```

AST · строки 252–255

```
254 Возвращает storage_.data_
```

<a id="sym-1744748"></a>

## boost::signals2::detail::deconstruct_deleter::set_initialized

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/deconstruct.hpp, строка 257 · function

```
void boost::signals2::detail::deconstruct_deleter::set_initialized()
```

Выполняет присваивание initialized_ из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 257–260

```
259 Записывает в initialized_ значение true
```

<a id="sym-1744749"></a>

## boost::signals2::deconstruct_access::deconstruct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/deconstruct.hpp, строка 269 · function

```
postconstructor_invoker<T> boost::signals2::deconstruct_access::deconstruct()
```

AST · строки 269–284

```
271 Объявляет — boost::shared_ptr< T > pt( static_cast< T* >( 0 ), detail::deconstruct_deleter< T >() );
273 Объявляет — detail::deconstruct_deleter< T > * pd = boost::get_deleter< detail::deconstruct_deleter< T > >( pt );
275 Объявляет — void * pv = pd->address();
277 Операция — new( pv ) T()
278 Вызывает pd->set_initialized()
280 Объявляет — boost::shared_ptr< T > retval( pt, static_cast< T* >( pv ) );
281 Вызывает boost::detail::sp_enable_shared_from_this(&retval, retval.get(), retval.get())
282 Возвращает retval
```

<a id="sym-1744750"></a>

## boost::signals2::deconstruct_access::deconstruct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/deconstruct.hpp, строка 291 · function

```
postconstructor_invoker<T> boost::signals2::deconstruct_access::deconstruct(Args &&...args)
```

AST · строки 291–305

```
293 Объявляет — boost::shared_ptr< T > pt( static_cast< T* >( 0 ), detail::deconstruct_deleter< T >() );
295 Объявляет — detail::deconstruct_deleter< T > * pd = boost::get_deleter< detail::deconstruct_deleter< T > >( pt );
297 Объявляет — void * pv = pd->address();
299 Операция — new( pv ) T( std::forward<Args>( args )... )
300 Вызывает pd->set_initialized()
302 Объявляет — boost::shared_ptr< T > retval( pt, static_cast< T* >( pv ) );
303 Вызывает boost::detail::sp_enable_shared_from_this(&retval, retval.get(), retval.get())
304 Возвращает retval
```

<a id="sym-1744751"></a>

## boost::signals2::deconstruct_access::deconstruct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/deconstruct.hpp, строка 310 · function

```
postconstructor_invoker<T> boost::signals2::deconstruct_access::deconstruct(A1 const & a1)
```

AST · строки 310–324

```
312 Объявляет — boost::shared_ptr< T > pt( static_cast< T* >( 0 ), detail::deconstruct_deleter< T >() );
314 Объявляет — detail::deconstruct_deleter< T > * pd = boost::get_deleter< detail::deconstruct_deleter< T > >( pt );
316 Объявляет — void * pv = pd->address();
318 Операция — new( pv ) T( a1 )
319 Вызывает pd->set_initialized()
321 Объявляет — boost::shared_ptr< T > retval( pt, static_cast< T* >( pv ) );
322 Вызывает boost::detail::sp_enable_shared_from_this(&retval, retval.get(), retval.get())
323 Возвращает retval
```

<a id="sym-1744752"></a>

## boost::signals2::deconstruct_access::deconstruct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/deconstruct.hpp, строка 327 · function

```
postconstructor_invoker<T> boost::signals2::deconstruct_access::deconstruct(A1 const & a1,A2 const & a2)
```

AST · строки 327–341

```
329 Объявляет — boost::shared_ptr< T > pt( static_cast< T* >( 0 ), detail::deconstruct_deleter< T >() );
331 Объявляет — detail::deconstruct_deleter< T > * pd = boost::get_deleter< detail::deconstruct_deleter< T > >( pt );
333 Объявляет — void * pv = pd->address();
335 Операция — new( pv ) T( a1, a2 )
336 Вызывает pd->set_initialized()
338 Объявляет — boost::shared_ptr< T > retval( pt, static_cast< T* >( pv ) );
339 Вызывает boost::detail::sp_enable_shared_from_this(&retval, retval.get(), retval.get())
340 Возвращает retval
```

<a id="sym-1744753"></a>

## boost::signals2::deconstruct_access::deconstruct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/deconstruct.hpp, строка 344 · function

```
postconstructor_invoker<T> boost::signals2::deconstruct_access::deconstruct(A1 const & a1,A2 const & a2,A3 const & a3)
```

AST · строки 344–358

```
346 Объявляет — boost::shared_ptr< T > pt( static_cast< T* >( 0 ), detail::deconstruct_deleter< T >() );
348 Объявляет — detail::deconstruct_deleter< T > * pd = boost::get_deleter< detail::deconstruct_deleter< T > >( pt );
350 Объявляет — void * pv = pd->address();
352 Операция — new( pv ) T( a1, a2, a3 )
353 Вызывает pd->set_initialized()
355 Объявляет — boost::shared_ptr< T > retval( pt, static_cast< T* >( pv ) );
356 Вызывает boost::detail::sp_enable_shared_from_this(&retval, retval.get(), retval.get())
357 Возвращает retval
```

<a id="sym-1744754"></a>

## boost::signals2::deconstruct_access::deconstruct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/deconstruct.hpp, строка 361 · function

```
postconstructor_invoker<T> boost::signals2::deconstruct_access::deconstruct(A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4)
```

AST · строки 361–375

```
363 Объявляет — boost::shared_ptr< T > pt( static_cast< T* >( 0 ), detail::deconstruct_deleter< T >() );
365 Объявляет — detail::deconstruct_deleter< T > * pd = boost::get_deleter< detail::deconstruct_deleter< T > >( pt );
367 Объявляет — void * pv = pd->address();
369 Операция — new( pv ) T( a1, a2, a3, a4 )
370 Вызывает pd->set_initialized()
372 Объявляет — boost::shared_ptr< T > retval( pt, static_cast< T* >( pv ) );
373 Вызывает boost::detail::sp_enable_shared_from_this(&retval, retval.get(), retval.get())
374 Возвращает retval
```

<a id="sym-1744755"></a>

## boost::signals2::deconstruct_access::deconstruct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/deconstruct.hpp, строка 378 · function

```
postconstructor_invoker<T> boost::signals2::deconstruct_access::deconstruct(A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5)
```

AST · строки 378–392

```
380 Объявляет — boost::shared_ptr< T > pt( static_cast< T* >( 0 ), detail::deconstruct_deleter< T >() );
382 Объявляет — detail::deconstruct_deleter< T > * pd = boost::get_deleter< detail::deconstruct_deleter< T > >( pt );
384 Объявляет — void * pv = pd->address();
386 Операция — new( pv ) T( a1, a2, a3, a4, a5 )
387 Вызывает pd->set_initialized()
389 Объявляет — boost::shared_ptr< T > retval( pt, static_cast< T* >( pv ) );
390 Вызывает boost::detail::sp_enable_shared_from_this(&retval, retval.get(), retval.get())
391 Возвращает retval
```

<a id="sym-1744756"></a>

## boost::signals2::deconstruct_access::deconstruct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/deconstruct.hpp, строка 395 · function

```
postconstructor_invoker<T> boost::signals2::deconstruct_access::deconstruct(A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6)
```

AST · строки 395–409

```
397 Объявляет — boost::shared_ptr< T > pt( static_cast< T* >( 0 ), detail::deconstruct_deleter< T >() );
399 Объявляет — detail::deconstruct_deleter< T > * pd = boost::get_deleter< detail::deconstruct_deleter< T > >( pt );
401 Объявляет — void * pv = pd->address();
403 Операция — new( pv ) T( a1, a2, a3, a4, a5, a6 )
404 Вызывает pd->set_initialized()
406 Объявляет — boost::shared_ptr< T > retval( pt, static_cast< T* >( pv ) );
407 Вызывает boost::detail::sp_enable_shared_from_this(&retval, retval.get(), retval.get())
408 Возвращает retval
```

<a id="sym-1744757"></a>

## boost::signals2::deconstruct_access::deconstruct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/deconstruct.hpp, строка 412 · function

```
postconstructor_invoker<T> boost::signals2::deconstruct_access::deconstruct(A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6,A7 const & a7)
```

AST · строки 412–426

```
414 Объявляет — boost::shared_ptr< T > pt( static_cast< T* >( 0 ), detail::deconstruct_deleter< T >() );
416 Объявляет — detail::deconstruct_deleter< T > * pd = boost::get_deleter< detail::deconstruct_deleter< T > >( pt );
418 Объявляет — void * pv = pd->address();
420 Операция — new( pv ) T( a1, a2, a3, a4, a5, a6, a7 )
421 Вызывает pd->set_initialized()
423 Объявляет — boost::shared_ptr< T > retval( pt, static_cast< T* >( pv ) );
424 Вызывает boost::detail::sp_enable_shared_from_this(&retval, retval.get(), retval.get())
425 Возвращает retval
```

<a id="sym-1744758"></a>

## boost::signals2::deconstruct_access::deconstruct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/deconstruct.hpp, строка 429 · function

```
postconstructor_invoker<T> boost::signals2::deconstruct_access::deconstruct(A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6,A7 const & a7,A8 const & a8)
```

AST · строки 429–443

```
431 Объявляет — boost::shared_ptr< T > pt( static_cast< T* >( 0 ), detail::deconstruct_deleter< T >() );
433 Объявляет — detail::deconstruct_deleter< T > * pd = boost::get_deleter< detail::deconstruct_deleter< T > >( pt );
435 Объявляет — void * pv = pd->address();
437 Операция — new( pv ) T( a1, a2, a3, a4, a5, a6, a7, a8 )
438 Вызывает pd->set_initialized()
440 Объявляет — boost::shared_ptr< T > retval( pt, static_cast< T* >( pv ) );
441 Вызывает boost::detail::sp_enable_shared_from_this(&retval, retval.get(), retval.get())
442 Возвращает retval
```

<a id="sym-1744759"></a>

## boost::signals2::deconstruct_access::deconstruct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/deconstruct.hpp, строка 446 · function

```
postconstructor_invoker<T> boost::signals2::deconstruct_access::deconstruct(A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6,A7 const & a7,A8 const & a8,A9 const & a9)
```

AST · строки 446–460

```
448 Объявляет — boost::shared_ptr< T > pt( static_cast< T* >( 0 ), detail::deconstruct_deleter< T >() );
450 Объявляет — detail::deconstruct_deleter< T > * pd = boost::get_deleter< detail::deconstruct_deleter< T > >( pt );
452 Объявляет — void * pv = pd->address();
454 Операция — new( pv ) T( a1, a2, a3, a4, a5, a6, a7, a8, a9 )
455 Вызывает pd->set_initialized()
457 Объявляет — boost::shared_ptr< T > retval( pt, static_cast< T* >( pv ) );
458 Вызывает boost::detail::sp_enable_shared_from_this(&retval, retval.get(), retval.get())
459 Возвращает retval
```

<a id="sym-1744760"></a>

## boost::signals2::deconstruct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/deconstruct.hpp, строка 469 · function

```
postconstructor_invoker<T> boost::signals2::deconstruct()
```

AST · строки 469–472

```
471 Возвращает deconstruct_access::deconstruct<T>()
```

<a id="sym-1744761"></a>

## boost::signals2::deconstruct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/deconstruct.hpp, строка 478 · function

```
postconstructor_invoker<T> boost::signals2::deconstruct(Args &&...args)
```

AST · строки 478–481

```
480 Возвращает deconstruct_access::deconstruct<T>( std::forward<Args>( args )... )
```

<a id="sym-1744762"></a>

## boost::signals2::deconstruct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/deconstruct.hpp, строка 488 · function

```
postconstructor_invoker<T> boost::signals2::deconstruct(A1 const & a1)
```

AST · строки 488–491

```
490 Возвращает deconstruct_access::deconstruct<T>(a1)
```

<a id="sym-1744763"></a>

## boost::signals2::deconstruct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/deconstruct.hpp, строка 494 · function

```
postconstructor_invoker<T> boost::signals2::deconstruct(A1 const & a1,A2 const & a2)
```

AST · строки 494–497

```
496 Возвращает deconstruct_access::deconstruct<T>(a1,a2)
```

<a id="sym-1744764"></a>

## boost::signals2::deconstruct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/deconstruct.hpp, строка 500 · function

```
postconstructor_invoker<T> boost::signals2::deconstruct(A1 const & a1,A2 const & a2,A3 const & a3)
```

AST · строки 500–503

```
502 Возвращает deconstruct_access::deconstruct<T>(a1,a2,a3)
```

<a id="sym-1744765"></a>

## boost::signals2::deconstruct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/deconstruct.hpp, строка 506 · function

```
postconstructor_invoker<T> boost::signals2::deconstruct(A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4)
```

AST · строки 506–509

```
508 Возвращает deconstruct_access::deconstruct<T>(a1,a2,a3,a4)
```

<a id="sym-1744766"></a>

## boost::signals2::deconstruct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/deconstruct.hpp, строка 512 · function

```
postconstructor_invoker<T> boost::signals2::deconstruct(A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5)
```

AST · строки 512–515

```
514 Возвращает deconstruct_access::deconstruct<T>(a1,a2,a3,a4,a5)
```

<a id="sym-1744767"></a>

## boost::signals2::deconstruct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/deconstruct.hpp, строка 518 · function

```
postconstructor_invoker<T> boost::signals2::deconstruct(A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6)
```

AST · строки 518–521

```
520 Возвращает deconstruct_access::deconstruct<T>(a1,a2,a3,a4,a5,a6)
```

<a id="sym-1744768"></a>

## boost::signals2::deconstruct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/deconstruct.hpp, строка 524 · function

```
postconstructor_invoker<T> boost::signals2::deconstruct(A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6,A7 const & a7)
```

AST · строки 524–527

```
526 Возвращает deconstruct_access::deconstruct<T>(a1,a2,a3,a4,a5,a6,a7)
```

<a id="sym-1744769"></a>

## boost::signals2::deconstruct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/deconstruct.hpp, строка 530 · function

```
postconstructor_invoker<T> boost::signals2::deconstruct(A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6,A7 const & a7,A8 const & a8)
```

AST · строки 530–533

```
532 Возвращает deconstruct_access::deconstruct<T>(a1,a2,a3,a4,a5,a6,a7,a8)
```

<a id="sym-1744770"></a>

## boost::signals2::deconstruct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/deconstruct.hpp, строка 536 · function

```
postconstructor_invoker<T> boost::signals2::deconstruct(A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6,A7 const & a7,A8 const & a8,A9 const & a9)
```

AST · строки 536–539

```
538 Возвращает deconstruct_access::deconstruct<T>(a1,a2,a3,a4,a5,a6,a7,a8,a9)
```

<a id="sym-1744771"></a>

## boost::signals2::detail::do_postconstruct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/deconstruct_ptr.hpp, строка 31 · function

```
void boost::signals2::detail::do_postconstruct(const postconstructible * ptr)
```

AST · строки 31–35

```
33 Объявляет — postconstructible *nonconst_ptr = const_cast<postconstructible*>(ptr);
34 Вызывает nonconst_ptr->postconstruct()
```

<a id="sym-1744772"></a>

## boost::signals2::detail::do_postconstruct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/deconstruct_ptr.hpp, строка 36 · function

```
void boost::signals2::detail::do_postconstruct(...)
```

AST · строки 36–38

```
37 Пустое тело функции.
```

<a id="sym-1744773"></a>

## boost::signals2::detail::do_predestruct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/deconstruct_ptr.hpp, строка 39 · function

```
void boost::signals2::detail::do_predestruct(...)
```

AST · строки 39–41

```
40 Пустое тело функции.
```

<a id="sym-1744774"></a>

## boost::signals2::detail::do_predestruct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/deconstruct_ptr.hpp, строка 42 · function

```
void boost::signals2::detail::do_predestruct(const predestructible * ptr)
```

AST с фрагментами · строки 42–54

```
44 Операция — BOOST_TRY { predestructible *nonconst_ptr = const_cast<predestructible*>(ptr)
47 Вызывает nonconst_ptr->predestruct()
```

<a id="sym-1744775"></a>

## boost::signals2::predestructing_deleter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/deconstruct_ptr.hpp, строка 60 · function

```
void boost::signals2::predestructing_deleter::operator ()(const T * ptr) const
```

AST · строки 60–64

```
62 Вызывает detail::do_predestruct(ptr)
63 Вызывает checked_delete(ptr)
```

<a id="sym-1744776"></a>

## boost::signals2::deconstruct_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/deconstruct_ptr.hpp, строка 68 · function

```
shared_ptr<T> boost::signals2::deconstruct_ptr(T * ptr)
```

AST · строки 68–74

```
70 Если (ptr == 0)
70   Возвращает shared_ptr<T>(ptr)
71 Объявляет — shared_ptr<T> shared(ptr, boost::signals2::predestructing_deleter<T>());
72 Вызывает detail::do_postconstruct(ptr)
73 Возвращает shared
```

<a id="sym-1744777"></a>

## boost::signals2::deconstruct_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/deconstruct_ptr.hpp, строка 76 · function

```
shared_ptr<T> boost::signals2::deconstruct_ptr(T * ptr,D deleter)
```

AST · строки 76–82

```
78 Объявляет — shared_ptr<T> shared(ptr, deleter);
79 Если (ptr == 0)
79   Возвращает shared
80 Вызывает detail::do_postconstruct(ptr)
81 Возвращает shared
```

<a id="sym-1744778"></a>

## boost::signals2::detail::store_n_objects::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 53 · prototype

```
boost::signals2::detail::store_n_objects::BOOST_STATIC_CONSTANT(unsigned,value=N)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1744779"></a>

## boost::signals2::detail::store_n_bytes::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 59 · prototype

```
boost::signals2::detail::store_n_bytes::BOOST_STATIC_CONSTANT(unsigned,value=N)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1744780"></a>

## boost::signals2::detail::auto_buffer_detail::compute_buffer_size::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 67 · prototype

```
boost::signals2::detail::auto_buffer_detail::compute_buffer_size::BOOST_STATIC_CONSTANT(unsigned,value=Policy::value * sizeof (T))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1744781"></a>

## boost::signals2::detail::auto_buffer_detail::compute_buffer_size::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 73 · prototype

```
boost::signals2::detail::auto_buffer_detail::compute_buffer_size::BOOST_STATIC_CONSTANT(unsigned,value=N)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1744782"></a>

## boost::signals2::detail::auto_buffer_detail::compute_buffer_objects::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 79 · prototype

```
boost::signals2::detail::auto_buffer_detail::compute_buffer_objects::BOOST_STATIC_CONSTANT(unsigned,value=Policy::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1744783"></a>

## boost::signals2::detail::auto_buffer_detail::compute_buffer_objects::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 85 · prototype

```
boost::signals2::detail::auto_buffer_detail::compute_buffer_objects::BOOST_STATIC_CONSTANT(unsigned,value=N/sizeof (T))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1744784"></a>

## boost::signals2::detail::default_grow_policy::new_capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 92 · function

```
SizeType boost::signals2::detail::default_grow_policy::new_capacity(SizeType capacity)
```

AST · строки 92–100

```
99 Возвращает capacity * 4u
```

<a id="sym-1744785"></a>

## boost::signals2::detail::default_grow_policy::should_shrink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 103 · function

```
bool boost::signals2::detail::default_grow_policy::should_shrink(SizeType,SizeType)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 103–112

```
111 Возвращает true
```

<a id="sym-1744786"></a>

## boost::signals2::detail::auto_buffer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 136 · prototype

```
boost::signals2::detail::auto_buffer::BOOST_STATIC_CONSTANT(bool,is_stack_buffer_empty=N==0u)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1744787"></a>

## boost::signals2::detail::auto_buffer::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 162 · function

```
pointer boost::signals2::detail::auto_buffer::allocate(size_type capacity_arg)
```

AST · строки 162–168

```
164 Если ( capacity_arg > N )
165   Возвращает &*get_allocator().allocate( capacity_arg )
166 Иначе
167   Возвращает static_cast<T*>( members_.address() )
```

<a id="sym-1744788"></a>

## boost::signals2::detail::auto_buffer::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 170 · function

```
void boost::signals2::detail::auto_buffer::deallocate(pointer where,size_type capacity_arg)
```

AST · строки 170–175

```
172 Если ( capacity_arg <= N )
173   Завершает вызов без значения
174 Вызывает get_allocator().deallocate( allocator_pointer(where), capacity_arg )
```

<a id="sym-1744789"></a>

## boost::signals2::detail::auto_buffer::copy_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 178 · function

```
void boost::signals2::detail::auto_buffer::copy_impl(I begin,I end,pointer where,std::random_access_iterator_tag)
```

AST · строки 178–181

```
180 Вызывает copy_rai( begin, end, where, boost::has_trivial_assign<T>() )
```

<a id="sym-1744790"></a>

## boost::signals2::detail::auto_buffer::copy_rai

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 183 · function

```
void boost::signals2::detail::auto_buffer::copy_rai(const T * begin,const T * end,pointer where,const boost::true_type &)
```

AST · строки 183–187

```
186 Вызывает std::memcpy( where, begin, sizeof(T) * std::distance(begin,end) )
```

<a id="sym-1744791"></a>

## boost::signals2::detail::auto_buffer::copy_rai

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 190 · function

```
void boost::signals2::detail::auto_buffer::copy_rai(I begin,I end,pointer where,const boost::integral_constant<bool,b> &)
```

Передаёт управление std::uninitialized_copy с аргументами  begin, end, where . Сам вызов записан как отдельная инструкция.

AST · строки 190–194

```
193 Вызывает std::uninitialized_copy( begin, end, where )
```

<a id="sym-1744792"></a>

## boost::signals2::detail::auto_buffer::copy_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 197 · function

```
void boost::signals2::detail::auto_buffer::copy_impl(I begin,I end,pointer where,std::bidirectional_iterator_tag)
```

Передаёт управление std::uninitialized_copy с аргументами  begin, end, where . Сам вызов записан как отдельная инструкция.

AST · строки 197–200

```
199 Вызывает std::uninitialized_copy( begin, end, where )
```

<a id="sym-1744793"></a>

## boost::signals2::detail::auto_buffer::copy_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 203 · function

```
void boost::signals2::detail::auto_buffer::copy_impl(I begin,I end,pointer where)
```

AST с фрагментами · строки 203–207

```
205 Фрагмент с неоднозначным синтаксисом — copy_impl( begin, end, where, typename std::iterator_traits<I>::iterator_category() )
206 Операция — ;
```

<a id="sym-1744794"></a>

## boost::signals2::detail::auto_buffer::assign_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 210 · function

```
void boost::signals2::detail::auto_buffer::assign_impl(I begin,I end,I2 where)
```

AST · строки 210–213

```
212 Вызывает assign_impl( begin, end, where, boost::has_trivial_assign<T>() )
```

<a id="sym-1744795"></a>

## boost::signals2::detail::auto_buffer::assign_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 216 · function

```
void boost::signals2::detail::auto_buffer::assign_impl(I begin,I end,I2 where,const boost::true_type &)
```

AST · строки 216–219

```
218 Вызывает std::memcpy( where, begin, sizeof(T) * std::distance(begin,end) )
```

<a id="sym-1744796"></a>

## boost::signals2::detail::auto_buffer::assign_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 222 · function

```
void boost::signals2::detail::auto_buffer::assign_impl(I begin,I end,I2 where,const boost::false_type &)
```

AST · строки 222–226

```
224 Цикл — for( ; begin != end; ++begin, ++where )
225   Записывает в *where значение *begin
```

<a id="sym-1744797"></a>

## boost::signals2::detail::auto_buffer::unchecked_push_back_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 228 · function

```
void boost::signals2::detail::auto_buffer::unchecked_push_back_n(size_type n,const boost::true_type &)
```

AST · строки 228–232

```
230 Вызывает std::uninitialized_fill( end(), end() + n, T() )
231 Обновляет size_ операцией += с n
```

<a id="sym-1744798"></a>

## boost::signals2::detail::auto_buffer::unchecked_push_back_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 234 · function

```
void boost::signals2::detail::auto_buffer::unchecked_push_back_n(size_type n,const boost::false_type &)
```

AST · строки 234–238

```
236 Цикл — for( size_type i = 0u; i < n; ++i )
237   Вызывает unchecked_push_back()
```

<a id="sym-1744799"></a>

## boost::signals2::detail::auto_buffer::auto_buffer_destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 240 · function

```
void boost::signals2::detail::auto_buffer::auto_buffer_destroy(pointer where,const boost::false_type &)
```

AST · строки 240–243

```
242 Вызывает (*where).~T()
```

<a id="sym-1744800"></a>

## boost::signals2::detail::auto_buffer::auto_buffer_destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 245 · function

```
void boost::signals2::detail::auto_buffer::auto_buffer_destroy(pointer,const boost::true_type &)
```

AST · строки 245–246

```
246 Пустое тело функции.
```

<a id="sym-1744801"></a>

## boost::signals2::detail::auto_buffer::auto_buffer_destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 248 · function

```
void boost::signals2::detail::auto_buffer::auto_buffer_destroy(pointer where)
```

AST · строки 248–251

```
250 Вызывает auto_buffer_destroy( where, boost::has_trivial_destructor<T>() )
```

<a id="sym-1744802"></a>

## boost::signals2::detail::auto_buffer::auto_buffer_destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 253 · function

```
void boost::signals2::detail::auto_buffer::auto_buffer_destroy()
```

AST · строки 253–259

```
255 Вызывает BOOST_ASSERT( is_valid() )
256 Если ( buffer_ )
258   Вызывает auto_buffer_destroy( boost::has_trivial_destructor<T>() )
```

<a id="sym-1744803"></a>

## boost::signals2::detail::auto_buffer::destroy_back_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 261 · function

```
void boost::signals2::detail::auto_buffer::destroy_back_n(size_type n,const boost::false_type &)
```

AST · строки 261–268

```
263 Вызывает BOOST_ASSERT( n > 0 )
264 Объявляет — pointer buffer = buffer_ + size_ - 1u;
265 Объявляет — pointer new_end = buffer - n;
266 Цикл — for( ; buffer > new_end; --buffer )
267   Вызывает auto_buffer_destroy( buffer )
```

<a id="sym-1744804"></a>

## boost::signals2::detail::auto_buffer::destroy_back_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 270 · function

```
void boost::signals2::detail::auto_buffer::destroy_back_n(size_type,const boost::true_type &)
```

AST · строки 270–271

```
271 Пустое тело функции.
```

<a id="sym-1744805"></a>

## boost::signals2::detail::auto_buffer::destroy_back_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 273 · function

```
void boost::signals2::detail::auto_buffer::destroy_back_n(size_type n)
```

AST · строки 273–276

```
275 Вызывает destroy_back_n( n, boost::has_trivial_destructor<T>() )
```

<a id="sym-1744806"></a>

## boost::signals2::detail::auto_buffer::auto_buffer_destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 278 · function

```
void boost::signals2::detail::auto_buffer::auto_buffer_destroy(const boost::false_type & x)
```

AST · строки 278–283

```
280 Если ( size_ )
281   Вызывает destroy_back_n( size_, x )
282 Вызывает deallocate( buffer_, members_.capacity_ )
```

<a id="sym-1744807"></a>

## boost::signals2::detail::auto_buffer::auto_buffer_destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 285 · function

```
void boost::signals2::detail::auto_buffer::auto_buffer_destroy(const boost::true_type &)
```

Передаёт управление deallocate с аргументами  buffer_, members_.capacity_ . Сам вызов записан как отдельная инструкция.

AST · строки 285–288

```
287 Вызывает deallocate( buffer_, members_.capacity_ )
```

<a id="sym-1744808"></a>

## boost::signals2::detail::auto_buffer::move_to_new_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 290 · function

```
pointer boost::signals2::detail::auto_buffer::move_to_new_buffer(size_type new_capacity,const boost::false_type &)
```

AST · строки 290–300

```
292 Объявляет — pointer new_buffer = allocate( new_capacity );
293 Объявляет — scope_guard guard = make_obj_guard( *this, &auto_buffer::deallocate, new_buffer, new_capacity );
297 Вызывает copy_impl( begin(), end(), new_buffer )
298 Вызывает guard.dismiss()
299 Возвращает new_buffer
```

<a id="sym-1744809"></a>

## boost::signals2::detail::auto_buffer::move_to_new_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 302 · function

```
pointer boost::signals2::detail::auto_buffer::move_to_new_buffer(size_type new_capacity,const boost::true_type &)
```

AST · строки 302–307

```
304 Объявляет — pointer new_buffer = allocate( new_capacity );
305 Вызывает copy_impl( begin(), end(), new_buffer )
306 Возвращает new_buffer
```

<a id="sym-1744810"></a>

## boost::signals2::detail::auto_buffer::reserve_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 309 · function

```
void boost::signals2::detail::auto_buffer::reserve_impl(size_type new_capacity)
```

AST · строки 309–317

```
311 Объявляет — pointer new_buffer = move_to_new_buffer( new_capacity, boost::has_nothrow_copy<T>() );
313 Вызывает auto_buffer_destroy()
314 Записывает в buffer_ значение new_buffer
315 Записывает в members_.capacity_ значение new_capacity
316 Вызывает BOOST_ASSERT( size_ <= members_.capacity_ )
```

<a id="sym-1744811"></a>

## boost::signals2::detail::auto_buffer::new_capacity_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 319 · function

```
size_type boost::signals2::detail::auto_buffer::new_capacity_impl(size_type n)
```

AST · строки 319–325

```
321 Вызывает BOOST_ASSERT( n > members_.capacity_ )
322 Объявляет — size_type new_capacity = GrowPolicy::new_capacity( members_.capacity_ );
324 Возвращает (std::max)(new_capacity,n)
```

<a id="sym-1744812"></a>

## boost::signals2::detail::auto_buffer::swap_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 327 · function

```
void boost::signals2::detail::auto_buffer::swap_helper(auto_buffer & l,auto_buffer & r,const boost::true_type &)
```

AST · строки 327–337

```
330 Вызывает BOOST_ASSERT( l.is_on_stack() && r.is_on_stack() )
332 Объявляет — auto_buffer temp( l.begin(), l.end() );
333 Вызывает assign_impl( r.begin(), r.end(), l.begin() )
334 Вызывает assign_impl( temp.begin(), temp.end(), r.begin() )
335 Вызывает boost::core::invoke_swap( l.size_, r.size_ )
336 Вызывает boost::core::invoke_swap( l.members_.capacity_, r.members_.capacity_ )
```

<a id="sym-1744813"></a>

## boost::signals2::detail::auto_buffer::swap_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 339 · function

```
void boost::signals2::detail::auto_buffer::swap_helper(auto_buffer & l,auto_buffer & r,const boost::false_type &)
```

AST · строки 339–362

```
342 Вызывает BOOST_ASSERT( l.is_on_stack() && r.is_on_stack() )
343 Объявляет — size_type min_size = (std::min)(l.size_,r.size_);
344 Объявляет — size_type max_size = (std::max)(l.size_,r.size_);
345 Объявляет — size_type diff = max_size - min_size;
346 Объявляет — auto_buffer* smallest = l.size_ == min_size ? &l : &r;
347 Объявляет — auto_buffer* largest = smallest == &l ? &r : &l;
353 Объявляет — size_type i = 0u;
354 Цикл — for( ; i < min_size; ++i )
355   Вызывает boost::core::invoke_swap( (*smallest)[i], (*largest)[i] )
357 Цикл — for( ; i < max_size; ++i )
358   Вызывает smallest->unchecked_push_back( (*largest)[i] )
360 Вызывает largest->pop_back_n( diff )
361 Вызывает boost::core::invoke_swap( l.members_.capacity_, r.members_.capacity_ )
```

<a id="sym-1744814"></a>

## boost::signals2::detail::auto_buffer::one_sided_swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 364 · function

```
void boost::signals2::detail::auto_buffer::one_sided_swap(auto_buffer & temp)
```

AST · строки 364–376

```
366 Вызывает BOOST_ASSERT( !temp.is_on_stack() )
367 Вызывает auto_buffer_destroy()
369 Записывает в get_allocator() значение temp.get_allocator()
370 Записывает в members_.capacity_ значение temp.members_.capacity_
371 Записывает в buffer_ значение temp.buffer_
372 Вызывает BOOST_ASSERT( temp.size_ >= size_ + 1u )
373 Записывает в size_ значение temp.size_
374 Записывает в temp.buffer_ значение 0
375 Вызывает BOOST_ASSERT( temp.is_valid() )
```

<a id="sym-1744815"></a>

## boost::signals2::detail::auto_buffer::insert_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 379 · function

```
void boost::signals2::detail::auto_buffer::insert_impl(const_iterator before,I begin_arg,I end_arg,std::input_iterator_tag)
```

AST · строки 379–387

```
382 Цикл — for( ; begin_arg != end_arg; ++begin_arg )
384   Записывает в before значение insert( before, *begin_arg )
385   Операция — ++before
```

<a id="sym-1744816"></a>

## boost::signals2::detail::auto_buffer::grow_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 389 · function

```
void boost::signals2::detail::auto_buffer::grow_back(size_type n,const boost::true_type &)
```

AST · строки 389–393

```
391 Вызывает BOOST_ASSERT( size_ + n <= members_.capacity_ )
392 Обновляет size_ операцией += с n
```

<a id="sym-1744817"></a>

## boost::signals2::detail::auto_buffer::grow_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 395 · function

```
void boost::signals2::detail::auto_buffer::grow_back(size_type n,const boost::false_type &)
```

Передаёт управление unchecked_push_back_n с аргументами n. Сам вызов записан как отдельная инструкция.

AST · строки 395–398

```
397 Вызывает unchecked_push_back_n(n)
```

<a id="sym-1744818"></a>

## boost::signals2::detail::auto_buffer::grow_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 400 · function

```
void boost::signals2::detail::auto_buffer::grow_back(size_type n)
```

AST · строки 400–403

```
402 Вызывает grow_back( n, boost::has_trivial_constructor<T>() )
```

<a id="sym-1744819"></a>

## boost::signals2::detail::auto_buffer::grow_back_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 405 · function

```
void boost::signals2::detail::auto_buffer::grow_back_one(const boost::true_type &)
```

AST · строки 405–409

```
407 Вызывает BOOST_ASSERT( size_ + 1 <= members_.capacity_ )
408 Обновляет size_ операцией += с 1
```

<a id="sym-1744820"></a>

## boost::signals2::detail::auto_buffer::grow_back_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 411 · function

```
void boost::signals2::detail::auto_buffer::grow_back_one(const boost::false_type &)
```

Передаёт управление unchecked_push_back без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 411–414

```
413 Вызывает unchecked_push_back()
```

<a id="sym-1744821"></a>

## boost::signals2::detail::auto_buffer::grow_back_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 416 · function

```
void boost::signals2::detail::auto_buffer::grow_back_one()
```

AST · строки 416–419

```
418 Вызывает grow_back_one( boost::has_trivial_constructor<T>() )
```

<a id="sym-1744822"></a>

## boost::signals2::detail::auto_buffer::insert_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 422 · function

```
void boost::signals2::detail::auto_buffer::insert_impl(const_iterator before,I begin_arg,I end_arg,std::forward_iterator_tag)
```

AST · строки 422–451

```
425 Объявляет — difference_type n = std::distance(begin_arg, end_arg);
427 Если ( size_ + n <= members_.capacity_ )
429   Объявляет — bool is_back_insertion = before == cend();
430   Если ( !is_back_insertion )
432     Вызывает grow_back( n )
433     Объявляет — iterator where = const_cast<T*>(before);
434     Вызывает std::copy( before, cend() - n, where + n )
435     Вызывает assign_impl( begin_arg, end_arg, where )
437   Иначе
439     Вызывает unchecked_push_back( begin_arg, end_arg )
441   Вызывает BOOST_ASSERT( is_valid() )
442   Завершает вызов без значения
445 Объявляет — auto_buffer temp( new_capacity_impl( size_ + n ) );
446 Вызывает temp.unchecked_push_back( cbegin(), before )
447 Вызывает temp.unchecked_push_back( begin_arg, end_arg )
448 Вызывает temp.unchecked_push_back( before, cend() )
449 Вызывает one_sided_swap( temp )
450 Вызывает BOOST_ASSERT( is_valid() )
```

<a id="sym-1744823"></a>

## boost::signals2::detail::auto_buffer::is_valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 454 · function

```
bool boost::signals2::detail::auto_buffer::is_valid() const
```

AST · строки 454–476

```
459 Если ( buffer_ == 0 )
460   Возвращает true
462 Если ( members_.capacity_ < N )
463   Возвращает false
465 Если ( !is_on_stack() && members_.capacity_ <= N )
466   Возвращает false
468 Если ( buffer_ == members_.address() )
469   Если ( members_.capacity_ > N )
470     Возвращает false
472 Если ( size_ > members_.capacity_ )
473   Возвращает false
475 Возвращает true
```

<a id="sym-1744824"></a>

## boost::signals2::detail::auto_buffer::auto_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 478 · function

```
boost::signals2::detail::auto_buffer::auto_buffer()
```

AST · строки 478–484

```
479 Инициализирует — : members_( N ), buffer_( static_cast<T*>(members_.address()) ), size_( 0u )
483 Вызывает BOOST_ASSERT( is_valid() )
```

<a id="sym-1744825"></a>

## boost::signals2::detail::auto_buffer::auto_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 486 · function

```
boost::signals2::detail::auto_buffer::auto_buffer(const auto_buffer & r)
```

AST · строки 486–494

```
487 Инициализирует — : members_( (std::max)(r.size_,size_type(N)) ), buffer_( allocate( members_.capacity_ ) ), size_( 0 )
491 Вызывает copy_impl( r.begin(), r.end(), buffer_ )
492 Записывает в size_ значение r.size_
493 Вызывает BOOST_ASSERT( is_valid() )
```

<a id="sym-1744826"></a>

## boost::signals2::detail::auto_buffer::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 496 · function

```
auto_buffer & boost::signals2::detail::auto_buffer::operator =(const auto_buffer & r)
```

Границы Ctags · строки 496–536

```
498 Если ( this == &r )
499   Возвращает *this
501 Объявляет — difference_type diff = size_ - r.size_;
502 Если ( diff >= 0 )
504   Вызывает pop_back_n( static_cast<size_type>(diff) )
505   Вызывает assign_impl( r.begin(), r.end(), begin() )
507 Иначе
509   Если ( members_.capacity_ >= r.size() )
511     Вызывает unchecked_push_back_n( static_cast<size_type>(-diff) )
512     Вызывает assign_impl( r.begin(), r.end(), begin() )
514   Иначе
518     Вызывает auto_buffer_destroy()
519     Записывает в buffer_ значение 0
520     Объявляет — pointer new_buffer = allocate( r.size() );
521     Объявляет — scope_guard guard = make_obj_guard( *this, &auto_buffer::deallocate, new_buffer, r.size() );
525     Вызывает copy_impl( r.begin(), r.end(), new_buffer )
526     Вызывает guard.dismiss()
527     Записывает в buffer_ значение new_buffer
528     Записывает в members_.capacity_ значение r.size()
529     Записывает в size_ значение members_.capacity_
533 Вызывает BOOST_ASSERT( size() == r.size() )
534 Вызывает BOOST_ASSERT( is_valid() )
535 Возвращает *this
```

<a id="sym-1744827"></a>

## boost::signals2::detail::auto_buffer::auto_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 538 · function

```
boost::signals2::detail::auto_buffer::auto_buffer(size_type capacity_arg)
```

AST · строки 538–544

```
539 Инициализирует — : members_( (std::max)(capacity_arg, size_type(N)) ), buffer_( allocate(members_.capacity_) ), size_( 0 )
543 Вызывает BOOST_ASSERT( is_valid() )
```

<a id="sym-1744828"></a>

## boost::signals2::detail::auto_buffer::auto_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 546 · function

```
boost::signals2::detail::auto_buffer::auto_buffer(size_type size_arg,optimized_const_reference init_value)
```

AST · строки 546–554

```
547 Инициализирует — : members_( (std::max)(size_arg, size_type(N)) ), buffer_( allocate(members_.capacity_) ), size_( 0 )
551 Вызывает std::uninitialized_fill( buffer_, buffer_ + size_arg, init_value )
552 Записывает в size_ значение size_arg
553 Вызывает BOOST_ASSERT( is_valid() )
```

<a id="sym-1744829"></a>

## boost::signals2::detail::auto_buffer::auto_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 556 · function

```
boost::signals2::detail::auto_buffer::auto_buffer(size_type capacity_arg,const allocator_type & a)
```

AST · строки 556–563

```
557 Инициализирует — : allocator_type( a ), members_( (std::max)(capacity_arg, size_type(N)) ), buffer_( allocate(members_.capacity_) ), size_( 0 )
562 Вызывает BOOST_ASSERT( is_valid() )
```

<a id="sym-1744830"></a>

## boost::signals2::detail::auto_buffer::auto_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 565 · function

```
boost::signals2::detail::auto_buffer::auto_buffer(size_type size_arg,optimized_const_reference init_value,const allocator_type & a)
```

AST · строки 565–575

```
567 Инициализирует — : allocator_type( a ), members_( (std::max)(size_arg, size_type(N)) ), buffer_( allocate(members_.capacity_) ), size_( 0 )
572 Вызывает std::uninitialized_fill( buffer_, buffer_ + size_arg, init_value )
573 Записывает в size_ значение size_arg
574 Вызывает BOOST_ASSERT( is_valid() )
```

<a id="sym-1744831"></a>

## boost::signals2::detail::auto_buffer::auto_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 578 · function

```
boost::signals2::detail::auto_buffer::auto_buffer(ForwardIterator begin_arg,ForwardIterator end_arg)
```

AST · строки 578–589

```
579 Инициализирует — : members_( std::distance(begin_arg, end_arg) ), buffer_( allocate(members_.capacity_) ), size_( 0 )
584 Вызывает copy_impl( begin_arg, end_arg, buffer_ )
585 Записывает в size_ значение members_.capacity_
586 Если ( members_.capacity_ < N )
587   Записывает в members_.capacity_ значение N
588 Вызывает BOOST_ASSERT( is_valid() )
```

<a id="sym-1744832"></a>

## boost::signals2::detail::auto_buffer::auto_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 592 · function

```
boost::signals2::detail::auto_buffer::auto_buffer(ForwardIterator begin_arg,ForwardIterator end_arg,const allocator_type & a)
```

AST · строки 592–604

```
594 Инициализирует — : allocator_type( a ), members_( std::distance(begin_arg, end_arg) ), buffer_( allocate(members_.capacity_) ), size_( 0 )
599 Вызывает copy_impl( begin_arg, end_arg, buffer_ )
600 Записывает в size_ значение members_.capacity_
601 Если ( members_.capacity_ < N )
602   Записывает в members_.capacity_ значение N
603 Вызывает BOOST_ASSERT( is_valid() )
```

<a id="sym-1744833"></a>

## boost::signals2::detail::auto_buffer::~auto_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 606 · function

```
boost::signals2::detail::auto_buffer::~auto_buffer()
```

Передаёт управление auto_buffer_destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 606–609

```
608 Вызывает auto_buffer_destroy()
```

<a id="sym-1744834"></a>

## boost::signals2::detail::auto_buffer::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 612 · function

```
bool boost::signals2::detail::auto_buffer::empty() const
```

Результат определяет оператор == для левого операнда size_ и правого операнда 0.

AST · строки 612–615

```
614 Возвращает size_ == 0
```

<a id="sym-1744835"></a>

## boost::signals2::detail::auto_buffer::full

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 617 · function

```
bool boost::signals2::detail::auto_buffer::full() const
```

Результат определяет оператор == для левого операнда size_ и правого операнда members_.capacity_.

AST · строки 617–620

```
619 Возвращает size_ == members_.capacity_
```

<a id="sym-1744836"></a>

## boost::signals2::detail::auto_buffer::is_on_stack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 622 · function

```
bool boost::signals2::detail::auto_buffer::is_on_stack() const
```

Результат определяет оператор <= для левого операнда members_.capacity_ и правого операнда N.

AST · строки 622–625

```
624 Возвращает members_.capacity_ <= N
```

<a id="sym-1744837"></a>

## boost::signals2::detail::auto_buffer::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 627 · function

```
size_type boost::signals2::detail::auto_buffer::size() const
```

AST · строки 627–630

```
629 Возвращает size_
```

<a id="sym-1744838"></a>

## boost::signals2::detail::auto_buffer::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 632 · function

```
size_type boost::signals2::detail::auto_buffer::capacity() const
```

AST · строки 632–635

```
634 Возвращает members_.capacity_
```

<a id="sym-1744839"></a>

## boost::signals2::detail::auto_buffer::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 638 · function

```
pointer boost::signals2::detail::auto_buffer::data()
```

AST · строки 638–641

```
640 Возвращает buffer_
```

<a id="sym-1744840"></a>

## boost::signals2::detail::auto_buffer::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 643 · function

```
const_pointer boost::signals2::detail::auto_buffer::data() const
```

AST · строки 643–646

```
645 Возвращает buffer_
```

<a id="sym-1744841"></a>

## boost::signals2::detail::auto_buffer::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 648 · function

```
allocator_type & boost::signals2::detail::auto_buffer::get_allocator()
```

Границы Ctags · строки 648–651

```
650 Возвращает static_cast<allocator_type&>(*this)
```

<a id="sym-1744842"></a>

## boost::signals2::detail::auto_buffer::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 653 · function

```
const allocator_type & boost::signals2::detail::auto_buffer::get_allocator() const
```

Границы Ctags · строки 653–656

```
655 Возвращает static_cast<const allocator_type&>(*this)
```

<a id="sym-1744843"></a>

## boost::signals2::detail::auto_buffer::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 659 · function

```
iterator boost::signals2::detail::auto_buffer::begin()
```

AST · строки 659–662

```
661 Возвращает buffer_
```

<a id="sym-1744844"></a>

## boost::signals2::detail::auto_buffer::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 664 · function

```
const_iterator boost::signals2::detail::auto_buffer::begin() const
```

AST · строки 664–667

```
666 Возвращает buffer_
```

<a id="sym-1744845"></a>

## boost::signals2::detail::auto_buffer::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 669 · function

```
iterator boost::signals2::detail::auto_buffer::end()
```

AST · строки 669–672

```
671 Возвращает buffer_ + size_
```

<a id="sym-1744846"></a>

## boost::signals2::detail::auto_buffer::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 674 · function

```
const_iterator boost::signals2::detail::auto_buffer::end() const
```

AST · строки 674–677

```
676 Возвращает buffer_ + size_
```

<a id="sym-1744847"></a>

## boost::signals2::detail::auto_buffer::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 679 · function

```
reverse_iterator boost::signals2::detail::auto_buffer::rbegin()
```

AST · строки 679–682

```
681 Возвращает reverse_iterator(end())
```

<a id="sym-1744848"></a>

## boost::signals2::detail::auto_buffer::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 684 · function

```
const_reverse_iterator boost::signals2::detail::auto_buffer::rbegin() const
```

AST · строки 684–687

```
686 Возвращает const_reverse_iterator(end())
```

<a id="sym-1744849"></a>

## boost::signals2::detail::auto_buffer::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 689 · function

```
reverse_iterator boost::signals2::detail::auto_buffer::rend()
```

AST · строки 689–692

```
691 Возвращает reverse_iterator(begin())
```

<a id="sym-1744850"></a>

## boost::signals2::detail::auto_buffer::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 694 · function

```
const_reverse_iterator boost::signals2::detail::auto_buffer::rend() const
```

AST · строки 694–697

```
696 Возвращает const_reverse_iterator(begin())
```

<a id="sym-1744851"></a>

## boost::signals2::detail::auto_buffer::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 699 · function

```
const_iterator boost::signals2::detail::auto_buffer::cbegin() const
```

AST · строки 699–702

```
701 Возвращает const_cast<const auto_buffer*>(this)->begin()
```

<a id="sym-1744852"></a>

## boost::signals2::detail::auto_buffer::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 704 · function

```
const_iterator boost::signals2::detail::auto_buffer::cend() const
```

AST · строки 704–707

```
706 Возвращает const_cast<const auto_buffer*>(this)->end()
```

<a id="sym-1744853"></a>

## boost::signals2::detail::auto_buffer::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 709 · function

```
const_reverse_iterator boost::signals2::detail::auto_buffer::crbegin() const
```

AST · строки 709–712

```
711 Возвращает const_cast<const auto_buffer*>(this)->rbegin()
```

<a id="sym-1744854"></a>

## boost::signals2::detail::auto_buffer::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 714 · function

```
const_reverse_iterator boost::signals2::detail::auto_buffer::crend() const
```

AST · строки 714–717

```
716 Возвращает const_cast<const auto_buffer*>(this)->rend()
```

<a id="sym-1744855"></a>

## boost::signals2::detail::auto_buffer::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 720 · function

```
reference boost::signals2::detail::auto_buffer::front()
```

Возвращает результат индексирования buffer_ значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа buffer_.

AST · строки 720–723

```
722 Возвращает buffer_[0]
```

<a id="sym-1744856"></a>

## boost::signals2::detail::auto_buffer::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 725 · function

```
optimized_const_reference boost::signals2::detail::auto_buffer::front() const
```

Возвращает результат индексирования buffer_ значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа buffer_.

AST · строки 725–728

```
727 Возвращает buffer_[0]
```

<a id="sym-1744857"></a>

## boost::signals2::detail::auto_buffer::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 730 · function

```
reference boost::signals2::detail::auto_buffer::back()
```

AST · строки 730–733

```
732 Возвращает buffer_[size_-1]
```

<a id="sym-1744858"></a>

## boost::signals2::detail::auto_buffer::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 735 · function

```
optimized_const_reference boost::signals2::detail::auto_buffer::back() const
```

AST · строки 735–738

```
737 Возвращает buffer_[size_-1]
```

<a id="sym-1744859"></a>

## boost::signals2::detail::auto_buffer::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 740 · function

```
reference boost::signals2::detail::auto_buffer::operator [](size_type n)
```

AST · строки 740–744

```
742 Вызывает BOOST_ASSERT( n < size_ )
743 Возвращает buffer_[n]
```

<a id="sym-1744860"></a>

## boost::signals2::detail::auto_buffer::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 746 · function

```
optimized_const_reference boost::signals2::detail::auto_buffer::operator [](size_type n) const
```

AST · строки 746–750

```
748 Вызывает BOOST_ASSERT( n < size_ )
749 Возвращает buffer_[n]
```

<a id="sym-1744861"></a>

## boost::signals2::detail::auto_buffer::unchecked_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 752 · function

```
void boost::signals2::detail::auto_buffer::unchecked_push_back()
```

AST · строки 752–757

```
754 Вызывает BOOST_ASSERT( !full() )
755 Операция — new (buffer_ + size_) T
756 Операция — ++size_
```

<a id="sym-1744862"></a>

## boost::signals2::detail::auto_buffer::unchecked_push_back_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 759 · function

```
void boost::signals2::detail::auto_buffer::unchecked_push_back_n(size_type n)
```

AST · строки 759–763

```
761 Вызывает BOOST_ASSERT( size_ + n <= members_.capacity_ )
762 Вызывает unchecked_push_back_n( n, boost::has_trivial_assign<T>() )
```

<a id="sym-1744863"></a>

## boost::signals2::detail::auto_buffer::unchecked_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 765 · function

```
void boost::signals2::detail::auto_buffer::unchecked_push_back(optimized_const_reference x)
```

AST · строки 765–770

```
767 Вызывает BOOST_ASSERT( !full() )
768 Операция — new (buffer_ + size_) T( x )
769 Операция — ++size_
```

<a id="sym-1744864"></a>

## boost::signals2::detail::auto_buffer::unchecked_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 773 · function

```
void boost::signals2::detail::auto_buffer::unchecked_push_back(ForwardIterator begin_arg,ForwardIterator end_arg)
```

AST · строки 773–779

```
776 Вызывает BOOST_ASSERT( size_ + std::distance(begin_arg, end_arg) <= members_.capacity_ )
777 Вызывает copy_impl( begin_arg, end_arg, buffer_ + size_ )
778 Обновляет size_ операцией += с std::distance(begin_arg, end_arg)
```

<a id="sym-1744865"></a>

## boost::signals2::detail::auto_buffer::reserve_precisely

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 781 · function

```
void boost::signals2::detail::auto_buffer::reserve_precisely(size_type n)
```

AST · строки 781–789

```
783 Вызывает BOOST_ASSERT( members_.capacity_ >= N )
785 Если ( n <= members_.capacity_ )
786   Завершает вызов без значения
787 Вызывает reserve_impl( n )
788 Вызывает BOOST_ASSERT( members_.capacity_ == n )
```

<a id="sym-1744866"></a>

## boost::signals2::detail::auto_buffer::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 791 · function

```
void boost::signals2::detail::auto_buffer::reserve(size_type n)
```

AST · строки 791–800

```
793 Вызывает BOOST_ASSERT( members_.capacity_ >= N )
795 Если ( n <= members_.capacity_ )
796   Завершает вызов без значения
798 Вызывает reserve_impl( new_capacity_impl( n ) )
799 Вызывает BOOST_ASSERT( members_.capacity_ >= n )
```

<a id="sym-1744867"></a>

## boost::signals2::detail::auto_buffer::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 802 · function

```
void boost::signals2::detail::auto_buffer::push_back()
```

AST · строки 802–813

```
804 Если ( size_ != members_.capacity_ )
806   Вызывает unchecked_push_back()
808 Иначе
810   Вызывает reserve( size_ + 1u )
811   Вызывает unchecked_push_back()
```

<a id="sym-1744868"></a>

## boost::signals2::detail::auto_buffer::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 815 · function

```
void boost::signals2::detail::auto_buffer::push_back(optimized_const_reference x)
```

AST · строки 815–826

```
817 Если ( size_ != members_.capacity_ )
819   Вызывает unchecked_push_back( x )
821 Иначе
823   Вызывает reserve( size_ + 1u )
824   Вызывает unchecked_push_back( x )
```

<a id="sym-1744869"></a>

## boost::signals2::detail::auto_buffer::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 829 · function

```
void boost::signals2::detail::auto_buffer::push_back(ForwardIterator begin_arg,ForwardIterator end_arg)
```

AST · строки 829–835

```
831 Объявляет — difference_type diff = std::distance(begin_arg, end_arg);
832 Если ( size_ + diff > members_.capacity_ )
833   Вызывает reserve( size_ + diff )
834 Вызывает unchecked_push_back( begin_arg, end_arg )
```

<a id="sym-1744870"></a>

## boost::signals2::detail::auto_buffer::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 837 · function

```
iterator boost::signals2::detail::auto_buffer::insert(const_iterator before,optimized_const_reference x)
```

AST · строки 837–867

```
840 Если ( size_ < members_.capacity_ )
842   Объявляет — bool is_back_insertion = before == cend();
843   Объявляет — iterator where = const_cast<T*>(before);
845   Если ( !is_back_insertion )
847     Вызывает grow_back_one()
848     Вызывает std::copy( before, cend() - 1u, where + 1u )
849     Записывает в *where значение x
850     Вызывает BOOST_ASSERT( is_valid() )
852   Иначе
854     Вызывает unchecked_push_back( x )
856   Возвращает where
859 Объявляет — auto_buffer temp( new_capacity_impl( size_ + 1u ) );
860 Вызывает temp.unchecked_push_back( cbegin(), before )
861 Объявляет — iterator result = temp.end();
862 Вызывает temp.unchecked_push_back( x )
863 Вызывает temp.unchecked_push_back( before, cend() )
864 Вызывает one_sided_swap( temp )
865 Вызывает BOOST_ASSERT( is_valid() )
866 Возвращает result
```

<a id="sym-1744871"></a>

## boost::signals2::detail::auto_buffer::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 869 · function

```
void boost::signals2::detail::auto_buffer::insert(const_iterator before,size_type n,optimized_const_reference x)
```

AST · строки 869–890

```
873 Если ( size_ + n <= members_.capacity_ )
875   Вызывает grow_back( n )
876   Объявляет — iterator where = const_cast<T*>(before);
877   Вызывает std::copy( before, cend() - n, where + n )
878   Вызывает std::fill( where, where + n, x )
879   Вызывает BOOST_ASSERT( is_valid() )
880   Завершает вызов без значения
883 Объявляет — auto_buffer temp( new_capacity_impl( size_ + n ) );
884 Вызывает temp.unchecked_push_back( cbegin(), before )
885 Вызывает std::uninitialized_fill_n( temp.end(), n, x )
886 Обновляет temp.size_ операцией += с n
887 Вызывает temp.unchecked_push_back( before, cend() )
888 Вызывает one_sided_swap( temp )
889 Вызывает BOOST_ASSERT( is_valid() )
```

<a id="sym-1744872"></a>

## boost::signals2::detail::auto_buffer::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 893 · function

```
void boost::signals2::detail::auto_buffer::insert(const_iterator before,ForwardIterator begin_arg,ForwardIterator end_arg)
```

AST · строки 893–899

```
896 Операция — typedef typename std::iterator_traits<ForwardIterator> ::iterator_category category;
898 Вызывает insert_impl( before, begin_arg, end_arg, category() )
```

<a id="sym-1744873"></a>

## boost::signals2::detail::auto_buffer::pop_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 901 · function

```
void boost::signals2::detail::auto_buffer::pop_back()
```

AST · строки 901–906

```
903 Вызывает BOOST_ASSERT( !empty() )
904 Вызывает auto_buffer_destroy( buffer_ + size_ - 1, boost::has_trivial_destructor<T>() )
905 Операция — --size_
```

<a id="sym-1744874"></a>

## boost::signals2::detail::auto_buffer::pop_back_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 908 · function

```
void boost::signals2::detail::auto_buffer::pop_back_n(size_type n)
```

AST · строки 908–916

```
910 Вызывает BOOST_ASSERT( n <= size_ )
911 Если ( n )
913   Вызывает destroy_back_n( n )
914   Обновляет size_ операцией -= с n
```

<a id="sym-1744875"></a>

## boost::signals2::detail::auto_buffer::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 918 · function

```
void boost::signals2::detail::auto_buffer::clear()
```

Передаёт управление pop_back_n с аргументами  size_ . Сам вызов записан как отдельная инструкция.

AST · строки 918–921

```
920 Вызывает pop_back_n( size_ )
```

<a id="sym-1744876"></a>

## boost::signals2::detail::auto_buffer::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 923 · function

```
iterator boost::signals2::detail::auto_buffer::erase(const_iterator where)
```

AST · строки 923–942

```
925 Вызывает BOOST_ASSERT( !empty() )
926 Вызывает BOOST_ASSERT( cbegin() <= where )
927 Вызывает BOOST_ASSERT( cend() > where )
929 Объявляет — unsigned elements = cend() - where - 1u;
931 Если ( elements > 0u )
933   Объявляет — const_iterator start = where + 1u;
934   Вызывает std::copy( start, start + elements, const_cast<T*>(where) )
937 Вызывает pop_back()
938 Вызывает BOOST_ASSERT( !full() )
939 Объявляет — iterator result = const_cast<T*>( where );
940 Вызывает BOOST_ASSERT( result <= end() )
941 Возвращает result
```

<a id="sym-1744877"></a>

## boost::signals2::detail::auto_buffer::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 944 · function

```
iterator boost::signals2::detail::auto_buffer::erase(const_iterator from,const_iterator to)
```

AST · строки 944–964

```
946 Вызывает BOOST_ASSERT( !(std::distance(from,to)>0) || !empty() )
948 Вызывает BOOST_ASSERT( cbegin() <= from )
949 Вызывает BOOST_ASSERT( cend() >= to )
951 Объявляет — unsigned elements = std::distance(to,cend());
953 Если ( elements > 0u )
955   Вызывает BOOST_ASSERT( elements > 0u )
956   Вызывает std::copy( to, to + elements, const_cast<T*>(from) )
959 Вызывает pop_back_n( std::distance(from,to) )
960 Вызывает BOOST_ASSERT( !full() )
961 Объявляет — iterator result = const_cast<T*>( from );
962 Вызывает BOOST_ASSERT( result <= end() )
963 Возвращает result
```

<a id="sym-1744878"></a>

## boost::signals2::detail::auto_buffer::shrink_to_fit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 966 · function

```
void boost::signals2::detail::auto_buffer::shrink_to_fit()
```

AST · строки 966–975

```
968 Если ( is_on_stack() || !GrowPolicy::should_shrink(size_,members_.capacity_) )
969   Завершает вызов без значения
971 Вызывает reserve_impl( size_ )
972 Записывает в members_.capacity_ значение (std::max)(size_type(N),members_.capacity_)
973 Вызывает BOOST_ASSERT( is_on_stack() || size_ == members_.capacity_ )
974 Вызывает BOOST_ASSERT( !is_on_stack() || size_ <= members_.capacity_ )
```

<a id="sym-1744879"></a>

## boost::signals2::detail::auto_buffer::uninitialized_grow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 977 · function

```
pointer boost::signals2::detail::auto_buffer::uninitialized_grow(size_type n)
```

AST · строки 977–985

```
979 Если ( size_ + n > members_.capacity_ )
980   Вызывает reserve( size_ + n )
982 Объявляет — pointer res = end();
983 Обновляет size_ операцией += с n
984 Возвращает res
```

<a id="sym-1744880"></a>

## boost::signals2::detail::auto_buffer::uninitialized_shrink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 987 · function

```
void boost::signals2::detail::auto_buffer::uninitialized_shrink(size_type n)
```

AST · строки 987–992

```
990 Вызывает BOOST_ASSERT( size_ - n <= members_.capacity_ )
991 Обновляет size_ операцией -= с n
```

<a id="sym-1744881"></a>

## boost::signals2::detail::auto_buffer::uninitialized_resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 994 · function

```
void boost::signals2::detail::auto_buffer::uninitialized_resize(size_type n)
```

AST · строки 994–1002

```
996 Если ( n > size() )
997   Вызывает uninitialized_grow( n - size() )
998 Иначе
998   Если ( n < size() )
999     Вызывает uninitialized_shrink( size() - n )
1001 Вызывает BOOST_ASSERT( size() == n )
```

<a id="sym-1744882"></a>

## boost::signals2::detail::auto_buffer::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 1010 · function

```
void boost::signals2::detail::auto_buffer::swap(auto_buffer & r)
```

AST · строки 1010–1058

```
1012 Объявляет — bool on_stack = is_on_stack();
1013 Объявляет — bool r_on_stack = r.is_on_stack();
1014 Объявляет — bool both_on_heap = !on_stack && !r_on_stack;
1015 Если ( both_on_heap )
1017   Вызывает boost::core::invoke_swap( get_allocator(), r.get_allocator() )
1018   Вызывает boost::core::invoke_swap( members_.capacity_, r.members_.capacity_ )
1019   Вызывает boost::core::invoke_swap( buffer_, r.buffer_ )
1020   Вызывает boost::core::invoke_swap( size_, r.size_ )
1021   Вызывает BOOST_ASSERT( is_valid() )
1022   Вызывает BOOST_ASSERT( r.is_valid() )
1023   Завершает вызов без значения
1026 Вызывает BOOST_ASSERT( on_stack || r_on_stack )
1027 Объявляет — bool exactly_one_on_stack = (on_stack && !r_on_stack) || (!on_stack && r_on_stack);
1034 Если ( exactly_one_on_stack )
1036   Объявляет — auto_buffer* one_on_stack = on_stack ? this : &r;
1037   Объявляет — auto_buffer* other = on_stack ? &r : this;
1038   Объявляет — pointer new_buffer = static_cast<T*>(other->members_.address());
1039   Вызывает copy_impl( one_on_stack->begin(), one_on_stack->end(), new_buffer )
1041   Вызывает one_on_stack->auto_buffer_destroy()
1042   Вызывает boost::core::invoke_swap( get_allocator(), r.get_allocator() )
1043   Вызывает boost::core::invoke_swap( members_.capacity_, r.members_.capacity_ )
1044   Вызывает boost::core::invoke_swap( size_, r.size_ )
1045   Записывает в one_on_stack->buffer_ значение other->buffer_
1046   Записывает в other->buffer_ значение new_buffer
1047   Вызывает BOOST_ASSERT( other->is_on_stack() )
1048   Вызывает BOOST_ASSERT( !one_on_stack->is_on_stack() )
1049   Вызывает BOOST_ASSERT( is_valid() )
1050   Вызывает BOOST_ASSERT( r.is_valid() )
1051   Завершает вызов без значения
1054 Вызывает BOOST_ASSERT( on_stack && r_on_stack )
1055 Вызывает swap_helper( *this, r, boost::has_trivial_assign<T>() )
1056 Вызывает BOOST_ASSERT( is_valid() )
1057 Вызывает BOOST_ASSERT( r.is_valid() )
```

<a id="sym-1744883"></a>

## boost::signals2::detail::auto_buffer::members_type::members_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 1069 · function

```
boost::signals2::detail::auto_buffer::members_type::members_type(size_type capacity)
```

AST · строки 1069–1071

```
1070 Инициализирует — : capacity_(capacity)
1071 Пустое тело функции.
```

<a id="sym-1744884"></a>

## boost::signals2::detail::auto_buffer::members_type::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 1073 · function

```
void * boost::signals2::detail::auto_buffer::members_type::address() const
```

AST · строки 1073–1074

```
1074 Возвращает const_cast<storage&>(static_cast<const storage&>(*this)).address()
```

<a id="sym-1744885"></a>

## boost::signals2::detail::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 1084 · function

```
void boost::signals2::detail::swap(auto_buffer<T,SBP,GP,A> & l,auto_buffer<T,SBP,GP,A> & r)
```

Передаёт управление l.swap с аргументами  r . Сам вызов записан как отдельная инструкция.

AST · строки 1084–1087

```
1086 Вызывает l.swap( r )
```

<a id="sym-1744886"></a>

## boost::signals2::detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 1090 · function

```
bool boost::signals2::detail::operator ==(const auto_buffer<T,SBP,GP,A> & l,const auto_buffer<T,SBP,GP,A> & r)
```

AST · строки 1090–1096

```
1093 Если ( l.size() != r.size() )
1094   Возвращает false
1095 Возвращает std::equal( l.begin(), l.end(), r.begin() )
```

<a id="sym-1744887"></a>

## boost::signals2::detail::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 1099 · function

```
bool boost::signals2::detail::operator !=(const auto_buffer<T,SBP,GP,A> & l,const auto_buffer<T,SBP,GP,A> & r)
```

AST · строки 1099–1103

```
1102 Возвращает !(l == r)
```

<a id="sym-1744888"></a>

## boost::signals2::detail::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 1106 · function

```
bool boost::signals2::detail::operator <(const auto_buffer<T,SBP,GP,A> & l,const auto_buffer<T,SBP,GP,A> & r)
```

AST · строки 1106–1111

```
1109 Возвращает std::lexicographical_compare( l.begin(), l.end(), r.begin(), r.end() )
```

<a id="sym-1744889"></a>

## boost::signals2::detail::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 1114 · function

```
bool boost::signals2::detail::operator >(const auto_buffer<T,SBP,GP,A> & l,const auto_buffer<T,SBP,GP,A> & r)
```

AST · строки 1114–1118

```
1117 Возвращает (r < l)
```

<a id="sym-1744890"></a>

## boost::signals2::detail::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 1121 · function

```
bool boost::signals2::detail::operator <=(const auto_buffer<T,SBP,GP,A> & l,const auto_buffer<T,SBP,GP,A> & r)
```

AST · строки 1121–1125

```
1124 Возвращает !(l > r)
```

<a id="sym-1744891"></a>

## boost::signals2::detail::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/auto_buffer.hpp, строка 1128 · function

```
bool boost::signals2::detail::operator >=(const auto_buffer<T,SBP,GP,A> & l,const auto_buffer<T,SBP,GP,A> & r)
```

AST · строки 1128–1132

```
1131 Возвращает !(l < r)
```

<a id="sym-1744892"></a>

## boost::signals2::detail::foreign_shared_ptr_impl_base::~foreign_shared_ptr_impl_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/foreign_ptr.hpp, строка 63 · function

```
boost::signals2::detail::foreign_shared_ptr_impl_base::~foreign_shared_ptr_impl_base()
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-1744893"></a>

## boost::signals2::detail::foreign_shared_ptr_impl_base::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/foreign_ptr.hpp, строка 64 · prototype

```
foreign_shared_ptr_impl_base * boost::signals2::detail::foreign_shared_ptr_impl_base::clone() const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1744894"></a>

## boost::signals2::detail::foreign_shared_ptr_impl::foreign_shared_ptr_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/foreign_ptr.hpp, строка 71 · function

```
boost::signals2::detail::foreign_shared_ptr_impl::foreign_shared_ptr_impl(const FSP & p)
```

AST · строки 71–72

```
71 Инициализирует — : _p(p)
72 Пустое тело функции.
```

<a id="sym-1744895"></a>

## boost::signals2::detail::foreign_shared_ptr_impl::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/foreign_ptr.hpp, строка 73 · function

```
foreign_shared_ptr_impl * boost::signals2::detail::foreign_shared_ptr_impl::clone() const
```

AST · строки 73–76

```
75 Возвращает new foreign_shared_ptr_impl(*this)
```

<a id="sym-1744896"></a>

## boost::signals2::detail::foreign_void_shared_ptr::foreign_void_shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/foreign_ptr.hpp, строка 84 · function

```
boost::signals2::detail::foreign_void_shared_ptr::foreign_void_shared_ptr()
```

AST · строки 84–86

```
84 Инициализирует — : _p(0)
86 Пустое тело функции.
```

<a id="sym-1744897"></a>

## boost::signals2::detail::foreign_void_shared_ptr::foreign_void_shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/foreign_ptr.hpp, строка 87 · function

```
boost::signals2::detail::foreign_void_shared_ptr::foreign_void_shared_ptr(const foreign_void_shared_ptr & other)
```

AST · строки 87–89

```
87 Инициализирует — : _p(other._p->clone())
89 Пустое тело функции.
```

<a id="sym-1744898"></a>

## boost::signals2::detail::foreign_void_shared_ptr::foreign_void_shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/foreign_ptr.hpp, строка 91 · function

```
boost::signals2::detail::foreign_void_shared_ptr::foreign_void_shared_ptr(const FSP & fsp)
```

AST · строки 91–93

```
91 Инициализирует — : _p(new foreign_shared_ptr_impl<FSP>(fsp))
93 Пустое тело функции.
```

<a id="sym-1744899"></a>

## boost::signals2::detail::foreign_void_shared_ptr::~foreign_void_shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/foreign_ptr.hpp, строка 94 · function

```
boost::signals2::detail::foreign_void_shared_ptr::~foreign_void_shared_ptr()
```

AST · строки 94–97

```
96 Операция — delete _p
```

<a id="sym-1744900"></a>

## boost::signals2::detail::foreign_void_shared_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/foreign_ptr.hpp, строка 98 · function

```
foreign_void_shared_ptr & boost::signals2::detail::foreign_void_shared_ptr::operator =(const foreign_void_shared_ptr & other)
```

Границы Ctags · строки 98–103

```
100 Если (&other == this)
100   Возвращает *this
101 Вызывает foreign_void_shared_ptr(other).swap(*this)
102 Возвращает *this
```

<a id="sym-1744901"></a>

## boost::signals2::detail::foreign_void_shared_ptr::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/foreign_ptr.hpp, строка 104 · function

```
void boost::signals2::detail::foreign_void_shared_ptr::swap(foreign_void_shared_ptr & other)
```

Передаёт управление boost::core::invoke_swap с аргументами _p, other._p. Сам вызов записан как отдельная инструкция.

AST · строки 104–107

```
106 Вызывает boost::core::invoke_swap(_p, other._p)
```

<a id="sym-1744902"></a>

## boost::signals2::detail::foreign_weak_ptr_impl_base::~foreign_weak_ptr_impl_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/foreign_ptr.hpp, строка 114 · function

```
boost::signals2::detail::foreign_weak_ptr_impl_base::~foreign_weak_ptr_impl_base()
```

AST · строки 114–114

```
114 Пустое тело функции.
```

<a id="sym-1744903"></a>

## boost::signals2::detail::foreign_weak_ptr_impl_base::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/foreign_ptr.hpp, строка 115 · prototype

```
foreign_void_shared_ptr boost::signals2::detail::foreign_weak_ptr_impl_base::lock() const
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1744904"></a>

## boost::signals2::detail::foreign_weak_ptr_impl_base::expired

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/foreign_ptr.hpp, строка 116 · prototype

```
bool boost::signals2::detail::foreign_weak_ptr_impl_base::expired() const
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1744905"></a>

## boost::signals2::detail::foreign_weak_ptr_impl_base::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/foreign_ptr.hpp, строка 117 · prototype

```
foreign_weak_ptr_impl_base * boost::signals2::detail::foreign_weak_ptr_impl_base::clone() const
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1744906"></a>

## boost::signals2::detail::foreign_weak_ptr_impl::foreign_weak_ptr_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/foreign_ptr.hpp, строка 124 · function

```
boost::signals2::detail::foreign_weak_ptr_impl::foreign_weak_ptr_impl(const FWP & p)
```

AST · строки 124–125

```
124 Инициализирует — : _p(p)
125 Пустое тело функции.
```

<a id="sym-1744907"></a>

## boost::signals2::detail::foreign_weak_ptr_impl::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/foreign_ptr.hpp, строка 126 · function

```
foreign_void_shared_ptr boost::signals2::detail::foreign_weak_ptr_impl::lock() const
```

AST · строки 126–129

```
128 Возвращает foreign_void_shared_ptr(_p.lock())
```

<a id="sym-1744908"></a>

## boost::signals2::detail::foreign_weak_ptr_impl::expired

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/foreign_ptr.hpp, строка 130 · function

```
bool boost::signals2::detail::foreign_weak_ptr_impl::expired() const
```

Возвращает результат _p.expired без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–133

```
132 Возвращает _p.expired()
```

<a id="sym-1744909"></a>

## boost::signals2::detail::foreign_weak_ptr_impl::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/foreign_ptr.hpp, строка 134 · function

```
foreign_weak_ptr_impl * boost::signals2::detail::foreign_weak_ptr_impl::clone() const
```

AST · строки 134–137

```
136 Возвращает new foreign_weak_ptr_impl(*this)
```

<a id="sym-1744910"></a>

## boost::signals2::detail::foreign_void_weak_ptr::foreign_void_weak_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/foreign_ptr.hpp, строка 145 · function

```
boost::signals2::detail::foreign_void_weak_ptr::foreign_void_weak_ptr()
```

AST · строки 145–146

```
146 Пустое тело функции.
```

<a id="sym-1744911"></a>

## boost::signals2::detail::foreign_void_weak_ptr::foreign_void_weak_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/foreign_ptr.hpp, строка 147 · function

```
boost::signals2::detail::foreign_void_weak_ptr::foreign_void_weak_ptr(const foreign_void_weak_ptr & other)
```

AST · строки 147–149

```
147 Инициализирует — : _p(other._p->clone())
149 Пустое тело функции.
```

<a id="sym-1744912"></a>

## boost::signals2::detail::foreign_void_weak_ptr::foreign_void_weak_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/foreign_ptr.hpp, строка 151 · function

```
boost::signals2::detail::foreign_void_weak_ptr::foreign_void_weak_ptr(const FWP & fwp)
```

AST · строки 151–153

```
151 Инициализирует — : _p(new foreign_weak_ptr_impl<FWP>(fwp))
153 Пустое тело функции.
```

<a id="sym-1744913"></a>

## boost::signals2::detail::foreign_void_weak_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/foreign_ptr.hpp, строка 154 · function

```
foreign_void_weak_ptr & boost::signals2::detail::foreign_void_weak_ptr::operator =(const foreign_void_weak_ptr & other)
```

Границы Ctags · строки 154–159

```
156 Если (&other == this)
156   Возвращает *this
157 Вызывает foreign_void_weak_ptr(other).swap(*this)
158 Возвращает *this
```

<a id="sym-1744914"></a>

## boost::signals2::detail::foreign_void_weak_ptr::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/foreign_ptr.hpp, строка 160 · function

```
void boost::signals2::detail::foreign_void_weak_ptr::swap(foreign_void_weak_ptr & other)
```

Передаёт управление boost::core::invoke_swap с аргументами _p, other._p. Сам вызов записан как отдельная инструкция.

AST · строки 160–163

```
162 Вызывает boost::core::invoke_swap(_p, other._p)
```

<a id="sym-1744915"></a>

## boost::signals2::detail::foreign_void_weak_ptr::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/foreign_ptr.hpp, строка 164 · function

```
foreign_void_shared_ptr boost::signals2::detail::foreign_void_weak_ptr::lock() const
```

Возвращает результат _p->lock без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–167

```
166 Возвращает _p->lock()
```

<a id="sym-1744916"></a>

## boost::signals2::detail::foreign_void_weak_ptr::expired

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/foreign_ptr.hpp, строка 168 · function

```
bool boost::signals2::detail::foreign_void_weak_ptr::expired() const
```

Возвращает результат _p->expired без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–171

```
170 Возвращает _p->expired()
```

<a id="sym-1744917"></a>

## boost::signals2::mutex::mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/lwm_pthreads.hpp, строка 36 · prototype

```
boost::signals2::mutex::mutex(mutex const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1744918"></a>

## boost::signals2::mutex::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/lwm_pthreads.hpp, строка 37 · prototype

```
mutex & boost::signals2::mutex::operator =(mutex const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1744919"></a>

## boost::signals2::mutex::mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/lwm_pthreads.hpp, строка 41 · function

```
boost::signals2::mutex::mutex()
```

AST · строки 41–51

```
46 Ветка препроцессора — #if defined(__hpux) && defined(_DECTHREADS_)
47   Вызывает BOOST_VERIFY(pthread_mutex_init(&m_, pthread_mutexattr_default) == 0)
48   Ветка препроцессора — #else
49     Вызывает BOOST_VERIFY(pthread_mutex_init(&m_, 0) == 0)
```

<a id="sym-1744920"></a>

## boost::signals2::mutex::~mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/lwm_pthreads.hpp, строка 53 · function

```
boost::signals2::mutex::~mutex()
```

AST · строки 53–56

```
55 Вызывает BOOST_VERIFY(pthread_mutex_destroy(&m_) == 0)
```

<a id="sym-1744921"></a>

## boost::signals2::mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/lwm_pthreads.hpp, строка 58 · function

```
void boost::signals2::mutex::lock()
```

AST · строки 58–61

```
60 Вызывает BOOST_VERIFY(pthread_mutex_lock(&m_) == 0)
```

<a id="sym-1744922"></a>

## boost::signals2::mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/lwm_pthreads.hpp, строка 63 · function

```
bool boost::signals2::mutex::try_lock()
```

AST · строки 63–66

```
65 Возвращает pthread_mutex_trylock(&m_) == 0
```

<a id="sym-1744923"></a>

## boost::signals2::mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/lwm_pthreads.hpp, строка 68 · function

```
void boost::signals2::mutex::unlock()
```

AST · строки 68–71

```
70 Вызывает BOOST_VERIFY(pthread_mutex_unlock(&m_) == 0)
```

<a id="sym-1744924"></a>

## boost::signals2::detail::InitializeCriticalSection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/lwm_win32_cs.hpp, строка 58 · prototype

```
void __stdcall boost::signals2::detail::InitializeCriticalSection(::_RTL_CRITICAL_SECTION *)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 95](symbols-1745.md#sym-1744931)

<a id="sym-1744925"></a>

## boost::signals2::detail::EnterCriticalSection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/lwm_win32_cs.hpp, строка 59 · prototype

```
void __stdcall boost::signals2::detail::EnterCriticalSection(::_RTL_CRITICAL_SECTION *)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 105](symbols-1745.md#sym-1744933)

<a id="sym-1744926"></a>

## boost::signals2::detail::TryEnterCriticalSection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/lwm_win32_cs.hpp, строка 60 · prototype

```
int __stdcall boost::signals2::detail::TryEnterCriticalSection(::_RTL_CRITICAL_SECTION *)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 111](symbols-1745.md#sym-1744934)

<a id="sym-1744927"></a>

## boost::signals2::detail::LeaveCriticalSection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/lwm_win32_cs.hpp, строка 61 · prototype

```
void __stdcall boost::signals2::detail::LeaveCriticalSection(::_RTL_CRITICAL_SECTION *)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 122](symbols-1745.md#sym-1744936)

<a id="sym-1744928"></a>

## boost::signals2::detail::DeleteCriticalSection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/lwm_win32_cs.hpp, строка 62 · prototype

```
void __stdcall boost::signals2::detail::DeleteCriticalSection(::_RTL_CRITICAL_SECTION *)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 100](symbols-1745.md#sym-1744932)

<a id="sym-1744929"></a>

## boost::signals2::mutex::mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/lwm_win32_cs.hpp, строка 88 · prototype

```
boost::signals2::mutex::mutex(mutex const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1744930"></a>

## boost::signals2::mutex::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/lwm_win32_cs.hpp, строка 89 · prototype

```
mutex & boost::signals2::mutex::operator =(mutex const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1744931"></a>

## boost::signals2::mutex::mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/lwm_win32_cs.hpp, строка 93 · function

```
boost::signals2::mutex::mutex()
```

AST · строки 93–96

```
95 Вызывает boost::signals2::detail::InitializeCriticalSection(reinterpret_cast< boost::signals2::detail::rtl_critical_section* >(&cs_))
```

<a id="sym-1744932"></a>

## boost::signals2::mutex::~mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/lwm_win32_cs.hpp, строка 98 · function

```
boost::signals2::mutex::~mutex()
```

AST · строки 98–101

```
100 Вызывает boost::signals2::detail::DeleteCriticalSection(reinterpret_cast< boost::signals2::detail::rtl_critical_section* >(&cs_))
```

<a id="sym-1744933"></a>

## boost::signals2::mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/lwm_win32_cs.hpp, строка 103 · function

```
void boost::signals2::mutex::lock()
```

AST · строки 103–106

```
105 Вызывает boost::signals2::detail::EnterCriticalSection(reinterpret_cast< boost::signals2::detail::rtl_critical_section* >(&cs_))
```

<a id="sym-1744934"></a>

## boost::signals2::mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/lwm_win32_cs.hpp, строка 109 · function

```
bool boost::signals2::mutex::try_lock()
```

AST · строки 109–112

```
111 Возвращает boost::signals2::detail::TryEnterCriticalSection(reinterpret_cast< boost::signals2::detail::rtl_critical_section* >(&cs_)) != 0
```

<a id="sym-1744935"></a>

## boost::signals2::mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/lwm_win32_cs.hpp, строка 114 · function

```
bool boost::signals2::mutex::try_lock()
```

AST · строки 114–118

```
116 Вызывает BOOST_ASSERT(false)
117 Возвращает false
```

<a id="sym-1744936"></a>

## boost::signals2::mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/lwm_win32_cs.hpp, строка 120 · function

```
void boost::signals2::mutex::unlock()
```

AST · строки 120–123

```
122 Вызывает boost::signals2::detail::LeaveCriticalSection(reinterpret_cast< boost::signals2::detail::rtl_critical_section* >(&cs_))
```

<a id="sym-1744937"></a>

## boost::signals2::detail::does_nothing::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/null_output_iterator.hpp, строка 26 · function

```
void boost::signals2::detail::does_nothing::operator ()(const T &) const
```

AST · строки 26–27

```
27 Пустое тело функции.
```

<a id="sym-1744938"></a>

## boost::signals2::detail::BOOST_SIGNALS2_PREPROCESSED_ARG_N_TYPE_CLASS_NAME

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/preprocessed_arg_type_template.hpp, строка 22 · prototype

```
meta:class boost::signals2::detail::BOOST_SIGNALS2_PREPROCESSED_ARG_N_TYPE_CLASS_NAME(BOOST_SIGNALS2_NUM_ARGS)
```

[Одноимённые определения макроса](macros.md#macro-137)

<a id="sym-1744939"></a>

## boost::signals2::detail::replace_slot_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/replace_slot_function.hpp, строка 22 · function

```
ResultSlot boost::signals2::detail::replace_slot_function(const SlotIn & slot_in,const SlotFunction & fun)
```

AST · строки 22–27

```
24 Объявляет — ResultSlot slot(fun);
25 Вызывает slot.track(slot_in)
26 Возвращает slot
```

<a id="sym-1744940"></a>

## boost::signals2::detail::combiner_invoker::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/result_type_wrapper.hpp, строка 50 · function

```
result_type boost::signals2::detail::combiner_invoker::operator ()(Combiner & combiner,InputIterator first,InputIterator last) const
```

Возвращает результат combiner с аргументами first, last. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–54

```
53 Возвращает combiner(first, last)
```

<a id="sym-1744941"></a>

## boost::signals2::detail::combiner_invoker::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/result_type_wrapper.hpp, строка 61 · function

```
result_type boost::signals2::detail::combiner_invoker::operator ()(Combiner & combiner,InputIterator first,InputIterator last) const
```

AST · строки 61–66

```
64 Вызывает combiner(first, last)
65 Возвращает result_type()
```

<a id="sym-1744942"></a>

## boost::signals2::detail::scope_guard_impl_base::scope_guard_impl_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/scope_guard.hpp, строка 51 · function

```
boost::signals2::detail::scope_guard_impl_base::scope_guard_impl_base()
```

AST · строки 51–51

```
51 Инициализирует — :dismissed_(false)
51 Пустое тело функции.
```

<a id="sym-1744943"></a>

## boost::signals2::detail::scope_guard_impl_base::dismiss

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/scope_guard.hpp, строка 52 · function

```
void boost::signals2::detail::scope_guard_impl_base::dismiss() const
```

Выполняет присваивание dismissed_ из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 52–52

```
52 Записывает в dismissed_ значение true
```

<a id="sym-1744944"></a>

## boost::signals2::detail::scope_guard_impl_base::~scope_guard_impl_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/scope_guard.hpp, строка 55 · function

```
boost::signals2::detail::scope_guard_impl_base::~scope_guard_impl_base()
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-1744945"></a>

## boost::signals2::detail::scope_guard_impl_base::scope_guard_impl_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/scope_guard.hpp, строка 57 · function

```
boost::signals2::detail::scope_guard_impl_base::scope_guard_impl_base(const scope_guard_impl_base & other)
```

AST · строки 57–61

```
57 Инициализирует — : dismissed_(other.dismissed_)
60 Вызывает other.dismiss()
```

<a id="sym-1744946"></a>

## boost::signals2::detail::scope_guard_impl_base::safe_execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/scope_guard.hpp, строка 64 · function

```
void boost::signals2::detail::scope_guard_impl_base::safe_execute(J & j)
```

AST с фрагментами · строки 64–70

```
65 Операция — BOOST_TRY{ if(!j.dismissed_)j.execute()
```

<a id="sym-1744947"></a>

## boost::signals2::detail::scope_guard_impl_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/scope_guard.hpp, строка 75 · prototype

```
scope_guard_impl_base & boost::signals2::detail::scope_guard_impl_base::operator =(const scope_guard_impl_base &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1744948"></a>

## boost::signals2::detail::obj_scope_guard_impl2::obj_scope_guard_impl2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/scope_guard.hpp, строка 84 · function

```
boost::signals2::detail::obj_scope_guard_impl2::obj_scope_guard_impl2(Obj & obj,MemFun mem_fun,P1 p1,P2 p2)
```

AST · строки 84–86

```
84 Инициализирует — : obj_(obj),mem_fun_(mem_fun),p1_(p1),p2_(p2)
86 Пустое тело функции.
```

<a id="sym-1744949"></a>

## boost::signals2::detail::obj_scope_guard_impl2::~obj_scope_guard_impl2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/scope_guard.hpp, строка 87 · function

```
boost::signals2::detail::obj_scope_guard_impl2::~obj_scope_guard_impl2()
```

Передаёт управление scope_guard_impl_base::safe_execute с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 87–87

```
87 Вызывает scope_guard_impl_base::safe_execute(*this)
```

<a id="sym-1744950"></a>

## boost::signals2::detail::obj_scope_guard_impl2::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/scope_guard.hpp, строка 88 · function

```
void boost::signals2::detail::obj_scope_guard_impl2::execute()
```

AST · строки 88–88

```
88 Вызывает (obj_.*mem_fun_)(p1_,p2_)
```

<a id="sym-1744951"></a>

## boost::signals2::detail::make_obj_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/scope_guard.hpp, строка 99 · function

```
obj_scope_guard_impl2<Obj,MemFun,P1,P2> boost::signals2::detail::make_obj_guard(Obj & obj,MemFun mem_fun,P1 p1,P2 p2)
```

AST · строки 99–102

```
101 Возвращает obj_scope_guard_impl2<Obj,MemFun,P1,P2>(obj,mem_fun,p1,p2)
```

<a id="sym-1744952"></a>

## boost::signals2::detail::BOOST_SIGNALS2_BOUND_EXTENDED_SLOT_FUNCTION_INVOKER_N

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/signal_template.hpp, строка 35 · function

```
meta:class boost::signals2::detail::BOOST_SIGNALS2_BOUND_EXTENDED_SLOT_FUNCTION_INVOKER_N(BOOST_SIGNALS2_NUM_ARGS)
```

[Одноимённые определения макроса](macros.md#macro-136)

Комментарий исходника

```
helper for bound_extended_slot_function that handles specialization for void return
```

<a id="sym-1744953"></a>

## boost::signals2::detail::get_invocable_slot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/signals_common.hpp, строка 49 · function

```
F::weak_signal_type boost::signals2::detail::get_invocable_slot(const F & signal,signal_tag)
```

AST с фрагментами · строки 49–50

```
50 Возвращает typename F::weak_signal_type(signal)
```

<a id="sym-1744954"></a>

## boost::signals2::detail::get_invocable_slot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/signals_common.hpp, строка 54 · function

```
const F & boost::signals2::detail::get_invocable_slot(const F & f,reference_tag)
```

AST · строки 54–55

```
55 Возвращает f
```

<a id="sym-1744955"></a>

## boost::signals2::detail::get_invocable_slot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/signals_common.hpp, строка 59 · function

```
const F & boost::signals2::detail::get_invocable_slot(const F & f,value_tag)
```

AST · строки 59–60

```
60 Возвращает f
```

<a id="sym-1744956"></a>

## boost::signals2::detail::tag_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/signals_common.hpp, строка 66 · function

```
get_slot_tag<F>::type boost::signals2::detail::tag_type(const F &)
```

AST · строки 66–72

```
68 Операция — typedef typename get_slot_tag<F>::type the_tag_type;
70 Объявляет — the_tag_type tag = the_tag_type();
71 Возвращает tag
```

<a id="sym-1744957"></a>

## boost::signals2::detail::slot_call_iterator_cache::slot_call_iterator_cache

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/slot_call_iterator.hpp, строка 36 · function

```
boost::signals2::detail::slot_call_iterator_cache::slot_call_iterator_cache(const Function & f_arg)
```

AST · строки 36–41

```
36 Инициализирует — : f(f_arg), connected_slot_count(0), disconnected_slot_count(0), m_active_slot(0)
41 Пустое тело функции.
```

<a id="sym-1744958"></a>

## boost::signals2::detail::slot_call_iterator_cache::~slot_call_iterator_cache

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/slot_call_iterator.hpp, строка 43 · function

```
boost::signals2::detail::slot_call_iterator_cache::~slot_call_iterator_cache()
```

AST · строки 43–50

```
45 Если (m_active_slot)
47   Объявляет — garbage_collecting_lock<connection_body_base> lock(*m_active_slot);
48   Вызывает m_active_slot->dec_slot_refcount(lock)
```

<a id="sym-1744959"></a>

## boost::signals2::detail::slot_call_iterator_cache::set_active_slot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/slot_call_iterator.hpp, строка 53 · function

```
void boost::signals2::detail::slot_call_iterator_cache::set_active_slot(garbage_collecting_lock<M> & lock,connection_body_base * active_slot)
```

AST · строки 53–61

```
56 Если (m_active_slot)
57   Вызывает m_active_slot->dec_slot_refcount(lock)
58 Записывает в m_active_slot значение active_slot
59 Если (m_active_slot)
60   Вызывает m_active_slot->inc_slot_refcount(lock)
```

<a id="sym-1744960"></a>

## boost::signals2::detail::slot_call_iterator_t::slot_call_iterator_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/slot_call_iterator.hpp, строка 94 · function

```
boost::signals2::detail::slot_call_iterator_t::slot_call_iterator_t(Iterator iter_in,Iterator end_in,cache_type & c)
```

AST · строки 94–100

```
95 Инициализирует — : iter(iter_in), end(end_in), cache(&c), callable_iter(end_in)
99 Вызывает lock_next_callable()
```

<a id="sym-1744961"></a>

## boost::signals2::detail::slot_call_iterator_t::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/slot_call_iterator.hpp, строка 103 · function

```
inherited::reference boost::signals2::detail::slot_call_iterator_t::dereference() const
```

AST с фрагментами · строки 103–118

```
105 Если (!cache->result)
106   Операция — BOOST_TRY { cache->result = cache->f(*iter)
110 Вложенное определение — BOOST_CATCH(expired_slot &)
117 Возвращает cache->result.get()
```

<a id="sym-1744962"></a>

## boost::signals2::detail::slot_call_iterator_t::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/slot_call_iterator.hpp, строка 120 · function

```
void boost::signals2::detail::slot_call_iterator_t::increment()
```

AST · строки 120–125

```
122 Операция — ++iter
123 Вызывает lock_next_callable()
124 Вызывает cache->result.reset()
```

<a id="sym-1744963"></a>

## boost::signals2::detail::slot_call_iterator_t::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/slot_call_iterator.hpp, строка 127 · function

```
bool boost::signals2::detail::slot_call_iterator_t::equal(const slot_call_iterator_t & other) const
```

Результат определяет оператор == для левого операнда iter и правого операнда other.iter.

AST · строки 127–130

```
129 Возвращает iter == other.iter
```

<a id="sym-1744964"></a>

## boost::signals2::detail::slot_call_iterator_t::set_callable_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/slot_call_iterator.hpp, строка 135 · function

```
void boost::signals2::detail::slot_call_iterator_t::set_callable_iter(lock_type & lock,Iterator newValue) const
```

AST · строки 135–142

```
137 Записывает в callable_iter значение newValue
138 Если (callable_iter == end)
139   Вызывает cache->set_active_slot(lock, 0)
140 Иначе
141   Вызывает cache->set_active_slot(lock, (*callable_iter).get())
```

<a id="sym-1744965"></a>

## boost::signals2::detail::slot_call_iterator_t::lock_next_callable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/slot_call_iterator.hpp, строка 144 · function

```
void boost::signals2::detail::slot_call_iterator_t::lock_next_callable() const
```

AST · строки 144–178

```
146 Если (iter == callable_iter)
148   Завершает вызов без значения
151 Цикл — for(;iter != end; ++iter)
153   Вызывает cache->tracked_ptrs.clear()
154   Объявляет — lock_type lock(**iter);
155   Вызывает (*iter)->nolock_grab_tracked_objects(lock, std::back_inserter(cache->tracked_ptrs))
156   Если ((*iter)->nolock_nograb_connected())
158     Операция — ++cache->connected_slot_count
159   Иначе
161     Операция — ++cache->disconnected_slot_count
163   Если ((*iter)->nolock_nograb_blocked() == false)
165     Вызывает set_callable_iter(lock, iter)
166     Выходит из ближайшего цикла или switch — break;
170 Если (iter == end)
172   Если (callable_iter != end)
174     Объявляет — lock_type lock(**callable_iter);
175     Вызывает set_callable_iter(lock, end)
```

<a id="sym-1744966"></a>

## boost::signals2::detail::group_key_less::group_key_less

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/slot_groups.hpp, строка 33 · function

```
boost::signals2::detail::group_key_less::group_key_less()
```

AST · строки 33–34

```
34 Пустое тело функции.
```

<a id="sym-1744967"></a>

## boost::signals2::detail::group_key_less::group_key_less

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/slot_groups.hpp, строка 35 · function

```
boost::signals2::detail::group_key_less::group_key_less(const GroupCompare & group_compare)
```

AST · строки 35–36

```
35 Инициализирует — : _group_compare(group_compare)
36 Пустое тело функции.
```

<a id="sym-1744968"></a>

## boost::signals2::detail::group_key_less::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/slot_groups.hpp, строка 37 · function

```
bool boost::signals2::detail::group_key_less::operator ()(const typename group_key<Group>::type & key1,const typename group_key<Group>::type & key2) const
```

AST · строки 37–42

```
39 Если (key1.first != key2.first)
39   Возвращает key1.first < key2.first
40 Если (key1.first != grouped_slots)
40   Возвращает false
41 Возвращает _group_compare(key1.second.get(), key2.second.get())
```

<a id="sym-1744969"></a>

## boost::signals2::detail::grouped_list::grouped_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/slot_groups.hpp, строка 66 · function

```
boost::signals2::detail::grouped_list::grouped_list(const group_key_compare_type & group_key_compare)
```

AST · строки 66–68

```
66 Инициализирует — : _group_key_compare(group_key_compare)
68 Пустое тело функции.
```

<a id="sym-1744970"></a>

## boost::signals2::detail::grouped_list::grouped_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/slot_groups.hpp, строка 69 · function

```
boost::signals2::detail::grouped_list::grouped_list(const grouped_list & other)
```

AST · строки 69–92

```
69 Инициализирует — : _list(other._list), _group_map(other._group_map), _group_key_compare(other._group_key_compare)
73 Объявляет — typename map_type::const_iterator other_map_it;
74 Объявляет — typename list_type::iterator this_list_it = _list.begin();
75 Объявляет — typename map_type::iterator this_map_it = _group_map.begin();
76 Цикл — for(other_map_it = other._group_map.begin(); other_map_it != other._group_map.end(); ++other_map_it, ++this_map_it)
80   Вызывает BOOST_ASSERT(this_map_it != _group_map.end())
81   Записывает в this_map_it->second значение this_list_it
82   Объявляет — typename list_type::const_iterator other_list_it = other.get_list_iterator(other_map_it);
83   Объявляет — typename map_type::const_iterator other_next_map_it = other_map_it;
84   Операция — ++other_next_map_it
85   Объявляет — typename list_type::const_iterator other_next_list_it = other.get_list_iterator(other_next_map_it);
86   Цикл с условием — while(other_list_it != other_next_list_it)
88     Операция — ++other_list_it
89     Операция — ++this_list_it
```

<a id="sym-1744971"></a>

## boost::signals2::detail::grouped_list::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/slot_groups.hpp, строка 93 · function

```
iterator boost::signals2::detail::grouped_list::begin()
```

Возвращает результат _list.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает _list.begin()
```

<a id="sym-1744972"></a>

## boost::signals2::detail::grouped_list::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/slot_groups.hpp, строка 97 · function

```
iterator boost::signals2::detail::grouped_list::end()
```

Возвращает результат _list.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает _list.end()
```

<a id="sym-1744973"></a>

## boost::signals2::detail::grouped_list::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/slot_groups.hpp, строка 101 · function

```
iterator boost::signals2::detail::grouped_list::lower_bound(const group_key_type & key)
```

AST · строки 101–105

```
103 Объявляет — map_iterator map_it = _group_map.lower_bound(key);
104 Возвращает get_list_iterator(map_it)
```

<a id="sym-1744974"></a>

## boost::signals2::detail::grouped_list::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/slot_groups.hpp, строка 106 · function

```
iterator boost::signals2::detail::grouped_list::upper_bound(const group_key_type & key)
```

AST · строки 106–110

```
108 Объявляет — map_iterator map_it = _group_map.upper_bound(key);
109 Возвращает get_list_iterator(map_it)
```

<a id="sym-1744975"></a>

## boost::signals2::detail::grouped_list::push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/slot_groups.hpp, строка 111 · function

```
void boost::signals2::detail::grouped_list::push_front(const group_key_type & key,const ValueType & value)
```

AST · строки 111–122

```
113 Объявляет — map_iterator map_it;
114 Если (key.first == front_ungrouped_slots)
116   Записывает в map_it значение _group_map.begin()
117 Иначе
119   Записывает в map_it значение _group_map.lower_bound(key)
121 Вызывает m_insert(map_it, key, value)
```

<a id="sym-1744976"></a>

## boost::signals2::detail::grouped_list::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/slot_groups.hpp, строка 123 · function

```
void boost::signals2::detail::grouped_list::push_back(const group_key_type & key,const ValueType & value)
```

AST · строки 123–134

```
125 Объявляет — map_iterator map_it;
126 Если (key.first == back_ungrouped_slots)
128   Записывает в map_it значение _group_map.end()
129 Иначе
131   Записывает в map_it значение _group_map.upper_bound(key)
133 Вызывает m_insert(map_it, key, value)
```

<a id="sym-1744977"></a>

## boost::signals2::detail::grouped_list::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/slot_groups.hpp, строка 135 · function

```
void boost::signals2::detail::grouped_list::erase(const group_key_type & key)
```

AST · строки 135–145

```
137 Объявляет — map_iterator map_it = _group_map.lower_bound(key);
138 Объявляет — iterator begin_list_it = get_list_iterator(map_it);
139 Объявляет — iterator end_list_it = upper_bound(key);
140 Если (begin_list_it != end_list_it)
142   Вызывает _list.erase(begin_list_it, end_list_it)
143   Вызывает _group_map.erase(map_it)
```

<a id="sym-1744978"></a>

## boost::signals2::detail::grouped_list::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/slot_groups.hpp, строка 146 · function

```
iterator boost::signals2::detail::grouped_list::erase(const group_key_type & key,const iterator & it)
```

AST · строки 146–166

```
148 Вызывает BOOST_ASSERT(it != _list.end())
149 Объявляет — map_iterator map_it = _group_map.lower_bound(key);
150 Вызывает BOOST_ASSERT(map_it != _group_map.end())
151 Вызывает BOOST_ASSERT(weakly_equivalent(map_it->first, key))
152 Если (map_it->second == it)
154   Объявляет — iterator next = it;
155   Операция — ++next
157   Если (next != upper_bound(key))
159     Записывает в _group_map[key] значение next
160   Иначе
162     Вызывает _group_map.erase(map_it)
165 Возвращает _list.erase(it)
```

<a id="sym-1744979"></a>

## boost::signals2::detail::grouped_list::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/slot_groups.hpp, строка 167 · function

```
void boost::signals2::detail::grouped_list::clear()
```

AST · строки 167–171

```
169 Вызывает _list.clear()
170 Вызывает _group_map.clear()
```

<a id="sym-1744980"></a>

## boost::signals2::detail::grouped_list::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/slot_groups.hpp, строка 174 · prototype

```
grouped_list & boost::signals2::detail::grouped_list::operator =(const grouped_list & other)
```

Комментарий исходника

```
Suppress default assignment operator, since it has the wrong semantics.
```

<a id="sym-1744981"></a>

## boost::signals2::detail::grouped_list::weakly_equivalent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/slot_groups.hpp, строка 176 · function

```
bool boost::signals2::detail::grouped_list::weakly_equivalent(const group_key_type & arg1,const group_key_type & arg2)
```

AST · строки 176–181

```
178 Если (_group_key_compare(arg1, arg2))
178   Возвращает false
179 Если (_group_key_compare(arg2, arg1))
179   Возвращает false
180 Возвращает true
```

<a id="sym-1744982"></a>

## boost::signals2::detail::grouped_list::m_insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/slot_groups.hpp, строка 182 · function

```
void boost::signals2::detail::grouped_list::m_insert(const map_iterator & map_it,const group_key_type & key,const ValueType & value)
```

AST с фрагментами · строки 182–199

```
184 Объявляет — iterator list_it = get_list_iterator(map_it);
185 Объявляет — iterator new_it = _list.insert(list_it, value);
186 Если (map_it != _group_map.end() && weakly_equivalent(key, map_it->first))
188   Вызывает _group_map.erase(map_it)
190 Объявляет — map_iterator lower_bound_it = _group_map.lower_bound(key);
191 Если (lower_bound_it == _group_map.end() || weakly_equivalent(lower_bound_it->first, key) == false)
197   Вызывает _group_map.insert(typename map_type::value_type(key, new_it))
```

<a id="sym-1744983"></a>

## boost::signals2::detail::grouped_list::get_list_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/slot_groups.hpp, строка 200 · function

```
iterator boost::signals2::detail::grouped_list::get_list_iterator(const const_map_iterator & map_it)
```

AST · строки 200–211

```
202 Объявляет — iterator list_it;
203 Если (map_it == _group_map.end())
205   Записывает в list_it значение _list.end()
206 Иначе
208   Записывает в list_it значение map_it->second
210 Возвращает list_it
```

<a id="sym-1744984"></a>

## boost::signals2::detail::grouped_list::get_list_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/slot_groups.hpp, строка 212 · function

```
const_iterator boost::signals2::detail::grouped_list::get_list_iterator(const const_map_iterator & map_it) const
```

AST · строки 212–223

```
214 Объявляет — const_iterator list_it;
215 Если (map_it == _group_map.end())
217   Записывает в list_it значение _list.end()
218 Иначе
220   Записывает в list_it значение map_it->second
222 Возвращает list_it
```

<a id="sym-1744985"></a>

## boost::signals2::detail::tracked_objects_visitor::tracked_objects_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/tracked_objects_visitor.hpp, строка 35 · function

```
boost::signals2::detail::tracked_objects_visitor::tracked_objects_visitor(slot_base * slot)
```

AST · строки 35–36

```
35 Инициализирует — : slot_(slot)
36 Пустое тело функции.
```

<a id="sym-1744986"></a>

## boost::signals2::detail::tracked_objects_visitor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/tracked_objects_visitor.hpp, строка 38 · function

```
void boost::signals2::detail::tracked_objects_visitor::operator ()(const T & t) const
```

AST · строки 38–41

```
40 Вызывает m_visit_reference_wrapper(t, mpl::bool_<is_reference_wrapper<T>::value>())
```

<a id="sym-1744987"></a>

## boost::signals2::detail::tracked_objects_visitor::m_visit_reference_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/tracked_objects_visitor.hpp, строка 44 · function

```
void boost::signals2::detail::tracked_objects_visitor::m_visit_reference_wrapper(const reference_wrapper<T> & t,const mpl::bool_<true> &) const
```

AST · строки 44–47

```
46 Вызывает m_visit_pointer(t.get_pointer(), mpl::bool_<true>())
```

<a id="sym-1744988"></a>

## boost::signals2::detail::tracked_objects_visitor::m_visit_reference_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/tracked_objects_visitor.hpp, строка 49 · function

```
void boost::signals2::detail::tracked_objects_visitor::m_visit_reference_wrapper(const T & t,const mpl::bool_<false> &) const
```

AST · строки 49–52

```
51 Вызывает m_visit_pointer(t, mpl::bool_<is_pointer<T>::value>())
```

<a id="sym-1744989"></a>

## boost::signals2::detail::tracked_objects_visitor::m_visit_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/tracked_objects_visitor.hpp, строка 54 · function

```
void boost::signals2::detail::tracked_objects_visitor::m_visit_pointer(const T & t,const mpl::bool_<true> &) const
```

AST · строки 54–57

```
56 Вызывает m_visit_not_function_pointer(t, mpl::bool_<!is_function<typename remove_pointer<T>::type>::value>())
```

<a id="sym-1744990"></a>

## boost::signals2::detail::tracked_objects_visitor::m_visit_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/tracked_objects_visitor.hpp, строка 59 · function

```
void boost::signals2::detail::tracked_objects_visitor::m_visit_pointer(const T & t,const mpl::bool_<false> &) const
```

AST · строки 59–62

```
61 Вызывает m_visit_pointer(boost::addressof(t), mpl::bool_<true>())
```

<a id="sym-1744991"></a>

## boost::signals2::detail::tracked_objects_visitor::m_visit_not_function_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/tracked_objects_visitor.hpp, строка 64 · function

```
void boost::signals2::detail::tracked_objects_visitor::m_visit_not_function_pointer(const T * t,const mpl::bool_<true> &) const
```

AST · строки 64–67

```
66 Вызывает m_visit_signal(t, mpl::bool_<is_signal<T>::value>())
```

<a id="sym-1744992"></a>

## boost::signals2::detail::tracked_objects_visitor::m_visit_not_function_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/tracked_objects_visitor.hpp, строка 69 · function

```
void boost::signals2::detail::tracked_objects_visitor::m_visit_not_function_pointer(const T &,const mpl::bool_<false> &) const
```

AST · строки 69–70

```
70 Пустое тело функции.
```

<a id="sym-1744993"></a>

## boost::signals2::detail::tracked_objects_visitor::m_visit_signal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/tracked_objects_visitor.hpp, строка 72 · function

```
void boost::signals2::detail::tracked_objects_visitor::m_visit_signal(const T * signal,const mpl::bool_<true> &) const
```

AST · строки 72–76

```
74 Если (signal)
75   Вызывает slot_->track_signal(*signal)
```

<a id="sym-1744994"></a>

## boost::signals2::detail::tracked_objects_visitor::m_visit_signal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/tracked_objects_visitor.hpp, строка 78 · function

```
void boost::signals2::detail::tracked_objects_visitor::m_visit_signal(const T & t,const mpl::bool_<false> &) const
```

Передаёт управление add_if_trackable с аргументами t. Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает add_if_trackable(t)
```

<a id="sym-1744995"></a>

## boost::signals2::detail::tracked_objects_visitor::add_if_trackable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/tracked_objects_visitor.hpp, строка 82 · function

```
void boost::signals2::detail::tracked_objects_visitor::add_if_trackable(const trackable * trackable) const
```

AST · строки 82–86

```
84 Если (trackable)
85   Вызывает slot_->_tracked_objects.push_back(trackable->get_weak_ptr())
```

<a id="sym-1744996"></a>

## boost::signals2::detail::tracked_objects_visitor::add_if_trackable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/tracked_objects_visitor.hpp, строка 87 · function

```
void boost::signals2::detail::tracked_objects_visitor::add_if_trackable(const void *) const
```

AST · строки 87–87

```
87 Пустое тело функции.
```

<a id="sym-1744997"></a>

## boost::signals2::detail::unique_lock::unique_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/unique_lock.hpp, строка 27 · function

```
boost::signals2::detail::unique_lock::unique_lock(Mutex & m)
```

AST · строки 27–30

```
27 Инициализирует — : _mutex(m)
29 Вызывает _mutex.lock()
```

<a id="sym-1744998"></a>

## boost::signals2::detail::unique_lock::~unique_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/unique_lock.hpp, строка 31 · function

```
boost::signals2::detail::unique_lock::~unique_lock()
```

Передаёт управление _mutex.unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает _mutex.unlock()
```

<a id="sym-1744999"></a>

## boost::signals2::detail::call_with_tuple_args::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/variadic_slot_invoker.hpp, строка 87 · function

```
R boost::signals2::detail::call_with_tuple_args::operator ()(Func & func,const BOOST_SIGNALS2_TUPLE<Args...> & args,mpl::size_t<N>) const
```

AST · строки 87–91

```
89 Операция — typedef typename make_unsigned_meta_array<N>::type indices_type;
90 Возвращает m_invoke<Func>(func, indices_type(), args)
```

<a id="sym-1745000"></a>

## boost::signals2::detail::call_with_tuple_args::m_invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/signals2/detail/variadic_slot_invoker.hpp, строка 94 · function

```
R boost::signals2::detail::call_with_tuple_args::m_invoke(Func & func,unsigned_meta_array<indices...>,const BOOST_SIGNALS2_TUPLE<Args...> & args,typename boost::disable_if<boost::is_void<typename Func::result_type>>::type * =0) const
```

AST · строки 94–99

```
98 Возвращает func(BOOST_SIGNALS2_GET<indices>(args)...)
```

