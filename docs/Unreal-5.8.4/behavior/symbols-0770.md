# Записи 769001–770000

[По модулям](README.md) · [Предыдущий том](symbols-0769.md) · [Следующий том](symbols-0771.md)

<a id="sym-769001"></a>

## PXR_BOOST_NAMESPACE::python::api::object_operators::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 368 · function

```
detail::args_proxy PXR_BOOST_NAMESPACE::python::api::object_operators::operator *() const
```

Границы Ctags · строки 368–372

```
370 Объявляет — object_cref2 x = *static_cast<U const*>(this);
371 Возвращает PXR_BOOST_NAMESPACE::python::detail::args_proxy(x)
```

<a id="sym-769002"></a>

## PXR_BOOST_NAMESPACE::python::api::object_operators::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 375 · function

```
object PXR_BOOST_NAMESPACE::python::api::object_operators::operator ()(detail::args_proxy const & args) const
```

Границы Ctags с фрагментами · строки 375–383

```
377 Объявляет — U const& self = *static_cast<U const*>(this);
378 Объявляет — PyObject *result = PyObject_Call(get_managed_object(self, PXR_BOOST_NAMESPACE::python::tag), args.operator object().ptr(), 0);
381 Возвращает object(PXR_BOOST_NAMESPACE::python::detail::new_reference(result))
```

<a id="sym-769003"></a>

## PXR_BOOST_NAMESPACE::python::api::object_operators::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 386 · function

```
object PXR_BOOST_NAMESPACE::python::api::object_operators::operator ()(detail::args_proxy const & args,detail::kwds_proxy const & kwds) const
```

Границы Ctags с фрагментами · строки 386–395

```
389 Объявляет — U const& self = *static_cast<U const*>(this);
390 Объявляет — PyObject *result = PyObject_Call(get_managed_object(self, PXR_BOOST_NAMESPACE::python::tag), args.operator object().ptr(), kwds.operator object().ptr());
393 Возвращает object(PXR_BOOST_NAMESPACE::python::detail::new_reference(result))
```

<a id="sym-769004"></a>

## PXR_BOOST_NAMESPACE::python::api::object_operators::contains

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 400 · function

```
object PXR_BOOST_NAMESPACE::python::api::object_operators::contains(T const & key) const
```

Границы Ctags · строки 400–403

```
402 Возвращает this->attr("__contains__")(object(key))
```

<a id="sym-769005"></a>

## PXR_BOOST_NAMESPACE::python::object::object

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 406 · function

```
PXR_BOOST_NAMESPACE::python::object::object()
```

AST · строки 406–408

```
407 Инициализирует — : object_base(python::incref(Py_None))
408 Пустое тело функции.
```

<a id="sym-769006"></a>

## PXR_BOOST_NAMESPACE::python::api::object_base::object_base

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 411 · function

```
PXR_BOOST_NAMESPACE::python::api::object_base::object_base(object_base const & rhs)
```

Границы Ctags · строки 411–413

```
413 Пустое тело функции.
```

<a id="sym-769007"></a>

## PXR_BOOST_NAMESPACE::python::api::object_base::object_base

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 415 · function

```
PXR_BOOST_NAMESPACE::python::api::object_base::object_base(PyObject * p)
```

Границы Ctags · строки 415–417

```
417 Пустое тело функции.
```

<a id="sym-769008"></a>

## PXR_BOOST_NAMESPACE::python::api::object_base::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 419 · function

```
api::object_base & PXR_BOOST_NAMESPACE::python::api::object_base::operator =(api::object_base const & rhs)
```

Границы Ctags · строки 419–425

```
421 Вызывает Py_INCREF(rhs.m_ptr)
422 Вызывает Py_DECREF(this->m_ptr)
423 Записывает в this->m_ptr значение rhs.m_ptr
424 Возвращает *this
```

<a id="sym-769009"></a>

## PXR_BOOST_NAMESPACE::python::api::object_base::~object_base

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 427 · function

```
PXR_BOOST_NAMESPACE::python::api::object_base::~object_base()
```

Границы Ctags · строки 427–431

```
429 Вызывает assert( Py_REFCNT(m_ptr) > 0 )
430 Вызывает Py_DECREF(m_ptr)
```

<a id="sym-769010"></a>

## PXR_BOOST_NAMESPACE::python::object::object

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 433 · function

```
PXR_BOOST_NAMESPACE::python::object::object(detail::borrowed_reference p)
```

AST · строки 433–435

```
434 Инициализирует — : object_base(python::incref((PyObject*)p))
435 Пустое тело функции.
```

<a id="sym-769011"></a>

## PXR_BOOST_NAMESPACE::python::object::object

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 437 · function

```
PXR_BOOST_NAMESPACE::python::object::object(detail::new_reference p)
```

AST · строки 437–439

```
438 Инициализирует — : object_base(expect_non_null((PyObject*)p))
439 Пустое тело функции.
```

<a id="sym-769012"></a>

## PXR_BOOST_NAMESPACE::python::object::object

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 441 · function

```
PXR_BOOST_NAMESPACE::python::object::object(detail::new_non_null_reference p)
```

AST · строки 441–443

```
442 Инициализирует — : object_base((PyObject*)p)
443 Пустое тело функции.
```

<a id="sym-769013"></a>

## PXR_BOOST_NAMESPACE::python::api::object_base::ptr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 445 · function

```
PyObject * PXR_BOOST_NAMESPACE::python::api::object_base::ptr() const
```

Границы Ctags · строки 445–448

```
447 Возвращает m_ptr
```

<a id="sym-769014"></a>

## PXR_BOOST_NAMESPACE::python::api::object_base::is_none

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 450 · function

```
bool PXR_BOOST_NAMESPACE::python::api::object_base::is_none() const
```

Границы Ctags · строки 450–453

```
452 Возвращает (m_ptr == Py_None)
```

<a id="sym-769015"></a>

## PXR_BOOST_NAMESPACE::python::converter::object_manager_traits::check

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 466 · function

```
bool PXR_BOOST_NAMESPACE::python::converter::object_manager_traits::check(PyObject *)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 466–466

```
466 Возвращает true
```

<a id="sym-769016"></a>

## PXR_BOOST_NAMESPACE::python::converter::object_manager_traits::adopt

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 468 · function

```
python::detail::new_non_null_reference PXR_BOOST_NAMESPACE::python::converter::object_manager_traits::adopt(PyObject * x)
```

Возвращает результат python::detail::new_non_null_reference с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 468–471

```
470 Возвращает python::detail::new_non_null_reference(x)
```

<a id="sym-769017"></a>

## PXR_BOOST_NAMESPACE::python::converter::object_manager_traits::get_pytype

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 473 · function

```
PyTypeObject const * PXR_BOOST_NAMESPACE::python::converter::object_manager_traits::get_pytype()
```

AST · строки 473–473

```
473 Возвращает 0
```

<a id="sym-769018"></a>

## PXR_BOOST_NAMESPACE::python::get_managed_object

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_core.hpp, строка 478 · function

```
PyObject * PXR_BOOST_NAMESPACE::python::get_managed_object(object const & x,tag_t)
```

Возвращает результат x.ptr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 478–481

```
480 Возвращает x.ptr()
```

<a id="sym-769019"></a>

## PXR_BOOST_NAMESPACE::python::api::const_item_policies::get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_items.hpp, строка 27 · prototype

```
object PXR_BOOST_NAMESPACE::python::api::const_item_policies::get(object const & target,object const & key)
```

[Разбор связанной реализации](symbols-0770.md#sym-769026)

<a id="sym-769020"></a>

## PXR_BOOST_NAMESPACE::python::api::item_policies::set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_items.hpp, строка 32 · prototype

```
object const & PXR_BOOST_NAMESPACE::python::api::item_policies::set(object const & target,object const & key,object const & value)
```

[Разбор связанной реализации](symbols-0770.md#sym-769027)

<a id="sym-769021"></a>

## PXR_BOOST_NAMESPACE::python::api::item_policies::del

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_items.hpp, строка 33 · prototype

```
void PXR_BOOST_NAMESPACE::python::api::item_policies::del(object const & target,object const & key)
```

[Разбор связанной реализации](symbols-0770.md#sym-769028)

<a id="sym-769022"></a>

## PXR_BOOST_NAMESPACE::python::api::object_operators::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_items.hpp, строка 41 · function

```
object_item PXR_BOOST_NAMESPACE::python::api::object_operators::operator [](object_cref key)
```

AST · строки 41–45

```
43 Объявляет — object_cref2 x = *static_cast<U*>(this);
44 Возвращает object_item(x, key)
```

<a id="sym-769023"></a>

## PXR_BOOST_NAMESPACE::python::api::object_operators::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_items.hpp, строка 49 · function

```
const_object_item PXR_BOOST_NAMESPACE::python::api::object_operators::operator [](object_cref key) const
```

AST · строки 49–53

```
51 Объявляет — object_cref2 x = *static_cast<U const*>(this);
52 Возвращает const_object_item(x, key)
```

<a id="sym-769024"></a>

## PXR_BOOST_NAMESPACE::python::api::object_operators::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_items.hpp, строка 58 · function

```
const_object_item PXR_BOOST_NAMESPACE::python::api::object_operators::operator [](T const & key) const
```

AST · строки 58–61

```
60 Возвращает (*this)[object(key)]
```

<a id="sym-769025"></a>

## PXR_BOOST_NAMESPACE::python::api::object_operators::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_items.hpp, строка 66 · function

```
object_item PXR_BOOST_NAMESPACE::python::api::object_operators::operator [](T const & key)
```

AST · строки 66–69

```
68 Возвращает (*this)[object(key)]
```

<a id="sym-769026"></a>

## PXR_BOOST_NAMESPACE::python::api::const_item_policies::get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_items.hpp, строка 71 · function

```
object PXR_BOOST_NAMESPACE::python::api::const_item_policies::get(object const & target,object const & key)
```

Возвращает результат getitem с аргументами target, key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает getitem(target, key)
```

<a id="sym-769027"></a>

## PXR_BOOST_NAMESPACE::python::api::item_policies::set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_items.hpp, строка 76 · function

```
object const & PXR_BOOST_NAMESPACE::python::api::item_policies::set(object const & target,object const & key,object const & value)
```

Границы Ctags · строки 76–83

```
81 Вызывает setitem(target, key, value)
82 Возвращает value
```

<a id="sym-769028"></a>

## PXR_BOOST_NAMESPACE::python::api::item_policies::del

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_items.hpp, строка 85 · function

```
void PXR_BOOST_NAMESPACE::python::api::item_policies::del(object const & target,object const & key)
```

Передаёт управление delitem с аргументами target, key. Сам вызов записан как отдельная инструкция.

AST · строки 85–90

```
89 Вызывает delitem(target, key)
```

<a id="sym-769029"></a>

## PXR_BOOST_NAMESPACE::python::api::is_object_operators_helper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_operators.hpp, строка 27 · prototype

```
char PXR_BOOST_NAMESPACE::python::api::is_object_operators_helper(object_operators<X> const *)
```

Реализация для этой записи пока не установлена.

<a id="sym-769030"></a>

## PXR_BOOST_NAMESPACE::python::api::is_object_operators_helper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_operators.hpp, строка 30 · prototype

```
no_type PXR_BOOST_NAMESPACE::python::api::is_object_operators_helper(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-769031"></a>

## PXR_BOOST_NAMESPACE::python::api::make_ptr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_operators.hpp, строка 32 · prototype

```
X * PXR_BOOST_NAMESPACE::python::api::make_ptr()
```

Реализация для этой записи пока не установлена.

<a id="sym-769032"></a>

## PXR_BOOST_NAMESPACE::python::api::object_operators::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_operators.hpp, строка 54 · function

```
object PXR_BOOST_NAMESPACE::python::api::object_operators::operator ()() const
```

AST · строки 54–58

```
56 Объявляет — object_cref2 f = *static_cast<U const*>(this);
57 Возвращает call<object>(f.ptr())
```

<a id="sym-769033"></a>

## PXR_BOOST_NAMESPACE::python::api::object_operators::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_operators.hpp, строка 63 · function

```
detail::dependent<object,A0>::type PXR_BOOST_NAMESPACE::python::api::object_operators::operator ()(A0 const & a0,A const &...a) const
```

AST · строки 63–68

```
65 Операция — typedef typename detail::dependent<object, A0>::type obj;
66 Объявляет — U const& self = *static_cast<U const*>(this);
67 Возвращает call<obj>(get_managed_object(self, tag), a0, a...)
```

<a id="sym-769034"></a>

## PXR_BOOST_NAMESPACE::python::api::object_operators::operator bool_type

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_operators.hpp, строка 72 · function

```
PXR_BOOST_NAMESPACE::python::api::object_operators::operator bool_type() const
```

Границы Ctags · строки 72–78

```
74 Объявляет — object_cref2 x = *static_cast<U const*>(this);
75 Объявляет — int is_true = PyObject_IsTrue(x.ptr());
76 Если (is_true < 0)
76   Вызывает throw_error_already_set()
77 Возвращает is_true ? &object::ptr : 0
```

<a id="sym-769035"></a>

## PXR_BOOST_NAMESPACE::python::api::object_operators::operator !

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_operators.hpp, строка 82 · function

```
bool PXR_BOOST_NAMESPACE::python::api::object_operators::operator !() const
```

AST · строки 82–88

```
84 Объявляет — object_cref2 x = *static_cast<U const*>(this);
85 Объявляет — int is_true = PyObject_IsTrue(x.ptr());
86 Если (is_true < 0)
86   Вызывает throw_error_already_set()
87 Возвращает !is_true
```

<a id="sym-769036"></a>

## PXR_BOOST_NAMESPACE::python::api::getattr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_protocol.hpp, строка 25 · function

```
object PXR_BOOST_NAMESPACE::python::api::getattr(Target const & target,Key const & key)
```

AST · строки 25–28

```
27 Возвращает getattr(object(target), object(key))
```

<a id="sym-769037"></a>

## PXR_BOOST_NAMESPACE::python::api::getattr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_protocol.hpp, строка 31 · function

```
object PXR_BOOST_NAMESPACE::python::api::getattr(Target const & target,Key const & key,Default const & default_)
```

AST · строки 31–34

```
33 Возвращает getattr(object(target), object(key), object(default_))
```

<a id="sym-769038"></a>

## PXR_BOOST_NAMESPACE::python::api::setattr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_protocol.hpp, строка 38 · function

```
void PXR_BOOST_NAMESPACE::python::api::setattr(object const & target,Key const & key,Value const & value)
```

AST · строки 38–41

```
40 Вызывает setattr(target, object(key), object(value))
```

<a id="sym-769039"></a>

## PXR_BOOST_NAMESPACE::python::api::delattr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_protocol.hpp, строка 44 · function

```
void PXR_BOOST_NAMESPACE::python::api::delattr(object const & target,Key const & key)
```

AST · строки 44–47

```
46 Вызывает delattr(target, object(key))
```

<a id="sym-769040"></a>

## PXR_BOOST_NAMESPACE::python::api::getitem

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_protocol.hpp, строка 50 · function

```
object PXR_BOOST_NAMESPACE::python::api::getitem(Target const & target,Key const & key)
```

AST · строки 50–53

```
52 Возвращает getitem(object(target), object(key))
```

<a id="sym-769041"></a>

## PXR_BOOST_NAMESPACE::python::api::setitem

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_protocol.hpp, строка 57 · function

```
void PXR_BOOST_NAMESPACE::python::api::setitem(object const & target,Key const & key,Value const & value)
```

AST · строки 57–60

```
59 Вызывает setitem(target, object(key), object(value))
```

<a id="sym-769042"></a>

## PXR_BOOST_NAMESPACE::python::api::delitem

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_protocol.hpp, строка 63 · function

```
void PXR_BOOST_NAMESPACE::python::api::delitem(object const & target,Key const & key)
```

AST · строки 63–66

```
65 Вызывает delitem(target, object(key))
```

<a id="sym-769043"></a>

## PXR_BOOST_NAMESPACE::python::api::getslice

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_protocol.hpp, строка 69 · function

```
object PXR_BOOST_NAMESPACE::python::api::getslice(Target const & target,Begin const & begin,End const & end)
```

AST · строки 69–72

```
71 Возвращает getslice(object(target), object(begin), object(end))
```

<a id="sym-769044"></a>

## PXR_BOOST_NAMESPACE::python::api::setslice

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_protocol.hpp, строка 75 · function

```
void PXR_BOOST_NAMESPACE::python::api::setslice(object const & target,Begin const & begin,End const & end,Value const & value)
```

AST · строки 75–78

```
77 Вызывает setslice(target, object(begin), object(end), object(value))
```

<a id="sym-769045"></a>

## PXR_BOOST_NAMESPACE::python::api::delslice

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_protocol.hpp, строка 81 · function

```
void PXR_BOOST_NAMESPACE::python::api::delslice(object const & target,Begin const & begin,End const & end)
```

AST · строки 81–84

```
83 Вызывает delslice(target, object(begin), object(end))
```

<a id="sym-769046"></a>

## PXR_BOOST_NAMESPACE::python::api::getattr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_protocol_core.hpp, строка 26 · prototype

```
PXR_BOOST_PYTHON_DECL object PXR_BOOST_NAMESPACE::python::api::getattr(object const & target,object const & key)
```

Реализация для этой записи пока не установлена.

<a id="sym-769047"></a>

## PXR_BOOST_NAMESPACE::python::api::getattr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_protocol_core.hpp, строка 27 · prototype

```
PXR_BOOST_PYTHON_DECL object PXR_BOOST_NAMESPACE::python::api::getattr(object const & target,object const & key,object const & default_)
```

Реализация для этой записи пока не установлена.

<a id="sym-769048"></a>

## PXR_BOOST_NAMESPACE::python::api::setattr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_protocol_core.hpp, строка 28 · prototype

```
PXR_BOOST_PYTHON_DECL void PXR_BOOST_NAMESPACE::python::api::setattr(object const & target,object const & key,object const & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-769049"></a>

## PXR_BOOST_NAMESPACE::python::api::delattr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_protocol_core.hpp, строка 29 · prototype

```
PXR_BOOST_PYTHON_DECL void PXR_BOOST_NAMESPACE::python::api::delattr(object const & target,object const & key)
```

Реализация для этой записи пока не установлена.

<a id="sym-769050"></a>

## PXR_BOOST_NAMESPACE::python::api::getattr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_protocol_core.hpp, строка 33 · prototype

```
PXR_BOOST_PYTHON_DECL object PXR_BOOST_NAMESPACE::python::api::getattr(object const & target,char const * key)
```

Комментарий исходника

```
These are defined for efficiency, since attributes are commonly
accessed through literal strings.
```

<a id="sym-769051"></a>

## PXR_BOOST_NAMESPACE::python::api::getattr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_protocol_core.hpp, строка 34 · prototype

```
PXR_BOOST_PYTHON_DECL object PXR_BOOST_NAMESPACE::python::api::getattr(object const & target,char const * key,object const & default_)
```

Реализация для этой записи пока не установлена.

<a id="sym-769052"></a>

## PXR_BOOST_NAMESPACE::python::api::setattr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_protocol_core.hpp, строка 35 · prototype

```
PXR_BOOST_PYTHON_DECL void PXR_BOOST_NAMESPACE::python::api::setattr(object const & target,char const * key,object const & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-769053"></a>

## PXR_BOOST_NAMESPACE::python::api::delattr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_protocol_core.hpp, строка 36 · prototype

```
PXR_BOOST_PYTHON_DECL void PXR_BOOST_NAMESPACE::python::api::delattr(object const & target,char const * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-769054"></a>

## PXR_BOOST_NAMESPACE::python::api::getitem

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_protocol_core.hpp, строка 38 · prototype

```
PXR_BOOST_PYTHON_DECL object PXR_BOOST_NAMESPACE::python::api::getitem(object const & target,object const & key)
```

Реализация для этой записи пока не установлена.

<a id="sym-769055"></a>

## PXR_BOOST_NAMESPACE::python::api::setitem

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_protocol_core.hpp, строка 39 · prototype

```
PXR_BOOST_PYTHON_DECL void PXR_BOOST_NAMESPACE::python::api::setitem(object const & target,object const & key,object const & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-769056"></a>

## PXR_BOOST_NAMESPACE::python::api::delitem

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_protocol_core.hpp, строка 40 · prototype

```
PXR_BOOST_PYTHON_DECL void PXR_BOOST_NAMESPACE::python::api::delitem(object const & target,object const & key)
```

Реализация для этой записи пока не установлена.

<a id="sym-769057"></a>

## PXR_BOOST_NAMESPACE::python::api::getslice

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_protocol_core.hpp, строка 42 · prototype

```
PXR_BOOST_PYTHON_DECL object PXR_BOOST_NAMESPACE::python::api::getslice(object const & target,handle<> const & begin,handle<> const & end)
```

Реализация для этой записи пока не установлена.

<a id="sym-769058"></a>

## PXR_BOOST_NAMESPACE::python::api::setslice

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_protocol_core.hpp, строка 43 · prototype

```
PXR_BOOST_PYTHON_DECL void PXR_BOOST_NAMESPACE::python::api::setslice(object const & target,handle<> const & begin,handle<> const & end,object const & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-769059"></a>

## PXR_BOOST_NAMESPACE::python::api::delslice

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_protocol_core.hpp, строка 44 · prototype

```
PXR_BOOST_PYTHON_DECL void PXR_BOOST_NAMESPACE::python::api::delslice(object const & target,handle<> const & begin,handle<> const & end)
```

Реализация для этой записи пока не установлена.

<a id="sym-769060"></a>

## PXR_BOOST_NAMESPACE::python::api::const_slice_policies::get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_slices.hpp, строка 29 · prototype

```
object PXR_BOOST_NAMESPACE::python::api::const_slice_policies::get(object const & target,key_type const & key)
```

[Разбор связанной реализации](symbols-0770.md#sym-769074)

<a id="sym-769061"></a>

## PXR_BOOST_NAMESPACE::python::api::slice_policies::set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_slices.hpp, строка 34 · prototype

```
object const & PXR_BOOST_NAMESPACE::python::api::slice_policies::set(object const & target,key_type const & key,object const & value)
```

[Разбор связанной реализации](symbols-0770.md#sym-769075)

<a id="sym-769062"></a>

## PXR_BOOST_NAMESPACE::python::api::slice_policies::del

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_slices.hpp, строка 35 · prototype

```
void PXR_BOOST_NAMESPACE::python::api::slice_policies::del(object const & target,key_type const & key)
```

[Разбор связанной реализации](symbols-0770.md#sym-769076)

<a id="sym-769063"></a>

## PXR_BOOST_NAMESPACE::python::api::slice_key

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_slices.hpp, строка 39 · function

```
slice_policies::key_type PXR_BOOST_NAMESPACE::python::api::slice_key(T x,U y)
```

AST · строки 39–42

```
41 Возвращает slice_policies::key_type(handle<>(x), handle<>(y))
```

<a id="sym-769064"></a>

## PXR_BOOST_NAMESPACE::python::api::object_operators::slice

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_slices.hpp, строка 49 · function

```
object_slice PXR_BOOST_NAMESPACE::python::api::object_operators::slice(object_cref start,object_cref finish)
```

AST · строки 49–53

```
51 Объявляет — object_cref2 x = *static_cast<U*>(this);
52 Возвращает object_slice(x, api::slice_key(borrowed(start.ptr()), borrowed(finish.ptr())))
```

<a id="sym-769065"></a>

## PXR_BOOST_NAMESPACE::python::api::object_operators::slice

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_slices.hpp, строка 57 · function

```
const_object_slice PXR_BOOST_NAMESPACE::python::api::object_operators::slice(object_cref start,object_cref finish) const
```

AST · строки 57–61

```
59 Объявляет — object_cref2 x = *static_cast<U const*>(this);
60 Возвращает const_object_slice(x, api::slice_key(borrowed(start.ptr()), borrowed(finish.ptr())))
```

<a id="sym-769066"></a>

## PXR_BOOST_NAMESPACE::python::api::object_operators::slice

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_slices.hpp, строка 65 · function

```
object_slice PXR_BOOST_NAMESPACE::python::api::object_operators::slice(slice_nil,object_cref finish)
```

AST · строки 65–69

```
67 Объявляет — object_cref2 x = *static_cast<U*>(this);
68 Возвращает object_slice(x, api::slice_key(allow_null((PyObject*)0), borrowed(finish.ptr())))
```

<a id="sym-769067"></a>

## PXR_BOOST_NAMESPACE::python::api::object_operators::slice

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_slices.hpp, строка 73 · function

```
const_object_slice PXR_BOOST_NAMESPACE::python::api::object_operators::slice(slice_nil,object_cref finish) const
```

AST · строки 73–77

```
75 Объявляет — object_cref2 x = *static_cast<U const*>(this);
76 Возвращает const_object_slice(x, api::slice_key(allow_null((PyObject*)0), borrowed(finish.ptr())))
```

<a id="sym-769068"></a>

## PXR_BOOST_NAMESPACE::python::api::object_operators::slice

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_slices.hpp, строка 81 · function

```
object_slice PXR_BOOST_NAMESPACE::python::api::object_operators::slice(slice_nil,slice_nil)
```

AST · строки 81–85

```
83 Объявляет — object_cref2 x = *static_cast<U*>(this);
84 Возвращает object_slice(x, api::slice_key(allow_null((PyObject*)0), allow_null((PyObject*)0)))
```

<a id="sym-769069"></a>

## PXR_BOOST_NAMESPACE::python::api::object_operators::slice

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_slices.hpp, строка 89 · function

```
const_object_slice PXR_BOOST_NAMESPACE::python::api::object_operators::slice(slice_nil,slice_nil) const
```

AST · строки 89–93

```
91 Объявляет — object_cref2 x = *static_cast<U const*>(this);
92 Возвращает const_object_slice(x, api::slice_key(allow_null((PyObject*)0), allow_null((PyObject*)0)))
```

<a id="sym-769070"></a>

## PXR_BOOST_NAMESPACE::python::api::object_operators::slice

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_slices.hpp, строка 97 · function

```
object_slice PXR_BOOST_NAMESPACE::python::api::object_operators::slice(object_cref start,slice_nil)
```

AST · строки 97–101

```
99 Объявляет — object_cref2 x = *static_cast<U*>(this);
100 Возвращает object_slice(x, api::slice_key(borrowed(start.ptr()), allow_null((PyObject*)0)))
```

<a id="sym-769071"></a>

## PXR_BOOST_NAMESPACE::python::api::object_operators::slice

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_slices.hpp, строка 105 · function

```
const_object_slice PXR_BOOST_NAMESPACE::python::api::object_operators::slice(object_cref start,slice_nil) const
```

AST · строки 105–109

```
107 Объявляет — object_cref2 x = *static_cast<U const*>(this);
108 Возвращает const_object_slice(x, api::slice_key(borrowed(start.ptr()), allow_null((PyObject*)0)))
```

<a id="sym-769072"></a>

## PXR_BOOST_NAMESPACE::python::api::object_operators::slice

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_slices.hpp, строка 114 · function

```
const_object_slice PXR_BOOST_NAMESPACE::python::api::object_operators::slice(T const & start,V const & end) const
```

AST с фрагментами · строки 114–119

```
116 Возвращает this->slice( typename slice_bound<T>::type(start) , typename slice_bound<V>::type(end))
```

<a id="sym-769073"></a>

## PXR_BOOST_NAMESPACE::python::api::object_operators::slice

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_slices.hpp, строка 124 · function

```
object_slice PXR_BOOST_NAMESPACE::python::api::object_operators::slice(T const & start,V const & end)
```

AST с фрагментами · строки 124–129

```
126 Возвращает this->slice( typename slice_bound<T>::type(start) , typename slice_bound<V>::type(end))
```

<a id="sym-769074"></a>

## PXR_BOOST_NAMESPACE::python::api::const_slice_policies::get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_slices.hpp, строка 131 · function

```
object PXR_BOOST_NAMESPACE::python::api::const_slice_policies::get(object const & target,key_type const & key)
```

Возвращает результат getslice с аргументами target, key.first, key.second. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает getslice(target, key.first, key.second)
```

<a id="sym-769075"></a>

## PXR_BOOST_NAMESPACE::python::api::slice_policies::set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_slices.hpp, строка 136 · function

```
object const & PXR_BOOST_NAMESPACE::python::api::slice_policies::set(object const & target,key_type const & key,object const & value)
```

Границы Ctags · строки 136–143

```
141 Вызывает setslice(target, key.first, key.second, value)
142 Возвращает value
```

<a id="sym-769076"></a>

## PXR_BOOST_NAMESPACE::python::api::slice_policies::del

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/object_slices.hpp, строка 145 · function

```
void PXR_BOOST_NAMESPACE::python::api::slice_policies::del(object const & target,key_type const & key)
```

Передаёт управление delslice с аргументами target, key.first, key.second. Сам вызов записан как отдельная инструкция.

AST · строки 145–150

```
149 Вызывает delslice(target, key.first, key.second)
```

<a id="sym-769077"></a>

## PXR_BOOST_NAMESPACE::python::opaque::opaque

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/opaque_pointer_converter.hpp, строка 48 · function

```
PXR_BOOST_NAMESPACE::python::opaque::opaque()
```

AST · строки 48–60

```
50 Если (type_object.tp_name == 0)
52   Записывает в type_object.tp_name значение const_cast<char*>(type_id<Pointee*>().name())
53   Если (PyType_Ready (&type_object) < 0)
55     Выбрасывает исключение — throw error_already_set();
58   Вызывает this->register_self()
```

<a id="sym-769078"></a>

## PXR_BOOST_NAMESPACE::python::opaque::extract

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/opaque_pointer_converter.hpp, строка 65 · function

```
void * PXR_BOOST_NAMESPACE::python::opaque::extract(PyObject * op)
```

AST · строки 65–71

```
67 Возвращает PyObject_TypeCheck(op, &type_object) ? static_cast<python_instance*>(static_cast<void*>(op))->x : 0
```

<a id="sym-769079"></a>

## PXR_BOOST_NAMESPACE::python::opaque::wrap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/opaque_pointer_converter.hpp, строка 73 · function

```
PyObject * PXR_BOOST_NAMESPACE::python::opaque::wrap(void const * px)
```

AST · строки 73–89

```
75 Объявляет — Pointee* x = *static_cast<Pointee*const*>(px);
77 Если (x == 0)
78   Возвращает detail::none()
80 Если ( python_instance *o = PyObject_New(python_instance, &type_object) )
82   Записывает в o->x значение x
83   Возвращает static_cast<PyObject*>(static_cast<void*>(o))
85 Иначе
87   Выбрасывает исключение — throw error_already_set();
```

<a id="sym-769080"></a>

## PXR_BOOST_NAMESPACE::python::opaque::register_self

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/opaque_pointer_converter.hpp, строка 91 · function

```
void PXR_BOOST_NAMESPACE::python::opaque::register_self()
```

AST · строки 91–106

```
93 Объявляет — converter::registration const *existing = converter::registry::query (type_id<Pointee*>());
96 Если ((existing == 0) || (existing->m_to_python == 0))
98   Ветка препроцессора — #ifndef PXR_BOOST_PYTHON_NO_PY_SIGNATURES
99     Вызывает converter::registry::insert(&extract, type_id<Pointee>(), &get_pytype)
100     Вызывает converter::registry::insert(&wrap, type_id<Pointee*>(), &get_pytype)
101     Ветка препроцессора — #else
102       Вызывает converter::registry::insert(&extract, type_id<Pointee>())
103       Вызывает converter::registry::insert(&wrap, type_id<Pointee*>())
```

<a id="sym-769081"></a>

## PXR_BOOST_NAMESPACE::python::opaque::get_pytype

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/opaque_pointer_converter.hpp, строка 116 · function

```
PyTypeObject const * PXR_BOOST_NAMESPACE::python::opaque::get_pytype()
```

Применяет унарный оператор & к type_object и возвращает результат.

AST · строки 116–116

```
116 Возвращает &type_object
```

<a id="sym-769082"></a>

## PXR_BOOST_NAMESPACE::python::detail::convert_to_string

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/operators.hpp, строка 38 · function

```
std::string PXR_BOOST_NAMESPACE::python::detail::convert_to_string(T const & x)
```

AST · строки 38–43

```
40 Объявляет — std::stringstream s;
41 Операция — s << x
42 Возвращает s.str()
```

<a id="sym-769083"></a>

## PXR_BOOST_NAMESPACE::python::detail::convert_result

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/operators.hpp, строка 48 · function

```
PyObject * PXR_BOOST_NAMESPACE::python::detail::convert_result(T const & x)
```

AST · строки 48–51

```
50 Возвращает converter::arg_to_python<T>(x).release()
```

<a id="sym-769084"></a>

## PXR_BOOST_NAMESPACE::python::detail::operator_::visit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/operators.hpp, строка 146 · function

```
void PXR_BOOST_NAMESPACE::python::detail::operator_::visit(ClassT & cl) const
```

AST · строки 146–174

```
148 Операция — typedef typename detail::mpl2::eval_if< is_same<L,self_t> , detail::mpl2::if_< is_same<R,self_t> , binary_op<id> , binary_op_l< id , typename unwrap_other<R>::type > > , detail::mpl2::if_< is_same<L,not_specified> , unary_op<id> , binary_op_r< id , typename unwrap_other<L>::type > > >::type generator;
168 Вызывает cl.def( generator::name() , &generator::template apply< typename ClassT::wrapped_type >::execute )
```

<a id="sym-769085"></a>

## PXR_BOOST_NAMESPACE::python::self_ns::pow

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/operators.hpp, строка 258 · function

```
detail::operator_<detail::op_pow,L,R> PXR_BOOST_NAMESPACE::python::self_ns::pow(L const &,R const &)
```

AST · строки 258–261

```
260 Возвращает detail::operator_<detail::op_pow,L,R>()
```

<a id="sym-769086"></a>

## PXR_BOOST_NAMESPACE::python::detail::method_result::method_result

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/override.hpp, строка 37 · function

```
PXR_BOOST_NAMESPACE::python::detail::method_result::method_result(PyObject * x)
```

AST · строки 37–39

```
38 Инициализирует — : m_obj(x)
39 Пустое тело функции.
```

<a id="sym-769087"></a>

## PXR_BOOST_NAMESPACE::python::detail::method_result::operator T

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/override.hpp, строка 43 · function

```
PXR_BOOST_NAMESPACE::python::detail::method_result::operator T()
```

Границы Ctags · строки 43–47

```
45 Объявляет — converter::return_from_python<T> converter;
46 Возвращает converter(m_obj.release())
```

<a id="sym-769088"></a>

## PXR_BOOST_NAMESPACE::python::detail::method_result::operator T&

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/override.hpp, строка 57 · function

```
PXR_BOOST_NAMESPACE::python::detail::method_result::operator T&() const
```

Границы Ctags · строки 57–61

```
59 Объявляет — converter::return_from_python<T&> converter;
60 Возвращает converter(const_cast<handle<>&>(m_obj).release())
```

<a id="sym-769089"></a>

## PXR_BOOST_NAMESPACE::python::detail::method_result::as

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/override.hpp, строка 65 · function

```
T PXR_BOOST_NAMESPACE::python::detail::method_result::as(type<T> * =0)
```

Границы Ctags · строки 65–69

```
67 Объявляет — converter::return_from_python<T> converter;
68 Возвращает converter(m_obj.release())
```

<a id="sym-769090"></a>

## PXR_BOOST_NAMESPACE::python::detail::method_result::unchecked

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/override.hpp, строка 72 · function

```
T PXR_BOOST_NAMESPACE::python::detail::method_result::unchecked(type<T> * =0)
```

Границы Ctags · строки 72–75

```
74 Возвращает extract<T>(m_obj.get())()
```

<a id="sym-769091"></a>

## PXR_BOOST_NAMESPACE::python::override::override

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/override.hpp, строка 85 · function

```
PXR_BOOST_NAMESPACE::python::override::override(handle<> x)
```

AST · строки 85–87

```
86 Инициализирует — : object(x)
87 Пустое тело функции.
```

<a id="sym-769092"></a>

## PXR_BOOST_NAMESPACE::python::override::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/override.hpp, строка 92 · function

```
detail::method_result PXR_BOOST_NAMESPACE::python::override::operator ()(A const &...a) const
```

AST · строки 92–101

```
94 Объявляет — detail::method_result x( PyObject_CallFunctionObjArgs( this->ptr() , converter::arg_to_python<A>(a).get()... , NULL ));
100 Возвращает x
```

<a id="sym-769093"></a>

## PXR_BOOST_NAMESPACE::python::api::proxy::proxy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/proxy.hpp, строка 29 · prototype

```
PXR_BOOST_NAMESPACE::python::api::proxy::proxy(object const & target,key_type const & key)
```

[Разбор связанной реализации](symbols-0770.md#sym-769099)

<a id="sym-769094"></a>

## PXR_BOOST_NAMESPACE::python::api::proxy::operator object

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/proxy.hpp, строка 30 · prototype

```
PXR_BOOST_NAMESPACE::python::api::proxy::operator object() const
```

[Разбор связанной реализации](symbols-0770.md#sym-769100)

<a id="sym-769095"></a>

## PXR_BOOST_NAMESPACE::python::api::proxy::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/proxy.hpp, строка 33 · prototype

```
proxy const & PXR_BOOST_NAMESPACE::python::api::proxy::operator =(assignment_self) const
```

Комментарий исходника

```
to support a[b] = c[d]
```

<a id="sym-769096"></a>

## PXR_BOOST_NAMESPACE::python::api::proxy::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/proxy.hpp, строка 36 · function

```
proxy const & PXR_BOOST_NAMESPACE::python::api::proxy::operator =(T const & rhs) const
```

Границы Ctags · строки 36–40

```
38 Вызывает Policies::set(m_target, m_key, object(rhs))
39 Возвращает *this
```

<a id="sym-769097"></a>

## PXR_BOOST_NAMESPACE::python::api::proxy::del

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/proxy.hpp, строка 43 · prototype

```
void PXR_BOOST_NAMESPACE::python::api::proxy::del() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769098"></a>

## PXR_BOOST_NAMESPACE::python::api::del

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/proxy.hpp, строка 52 · function

```
void PXR_BOOST_NAMESPACE::python::api::del(proxy<T> const & x)
```

Передаёт управление x.del без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает x.del()
```

<a id="sym-769099"></a>

## PXR_BOOST_NAMESPACE::python::api::proxy::proxy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/proxy.hpp, строка 62 · function

```
PXR_BOOST_NAMESPACE::python::api::proxy::proxy(object const & target,key_type const & key)
```

AST · строки 62–64

```
63 Инициализирует — : m_target(target), m_key(key)
64 Пустое тело функции.
```

<a id="sym-769100"></a>

## PXR_BOOST_NAMESPACE::python::api::proxy::operator object

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/proxy.hpp, строка 67 · function

```
PXR_BOOST_NAMESPACE::python::api::proxy::operator object() const
```

Возвращает результат Policies::get с аргументами m_target, m_key. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 67–70

```
69 Возвращает Policies::get(m_target, m_key)
```

<a id="sym-769101"></a>

## PXR_BOOST_NAMESPACE::python::api::proxy::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/proxy.hpp, строка 74 · function

```
proxy<Policies> const & PXR_BOOST_NAMESPACE::python::api::proxy::operator =(typename proxy::assignment_self rhs) const
```

Границы Ctags · строки 74–77

```
76 Возвращает *this = python::object(rhs)
```

<a id="sym-769102"></a>

## PXR_BOOST_NAMESPACE::python::api::proxy::del

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/proxy.hpp, строка 99 · function

```
PXR_BOOST_NAMESPACE::python::api::proxy::del() const
```

Передаёт управление Policies::del с аргументами m_target, m_key. Сам вызов записан как отдельная инструкция.

AST · строки 99–102

```
101 Вызывает Policies::del(m_target, m_key)
```

<a id="sym-769103"></a>

## PXR_BOOST_NAMESPACE::python::pointer_wrapper::pointer_wrapper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/ptr.hpp, строка 31 · function

```
PXR_BOOST_NAMESPACE::python::pointer_wrapper::pointer_wrapper(Ptr x)
```

AST · строки 31–31

```
31 Инициализирует — : p_(x)
31 Пустое тело функции.
```

<a id="sym-769104"></a>

## PXR_BOOST_NAMESPACE::python::pointer_wrapper::operator Ptr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/ptr.hpp, строка 32 · function

```
PXR_BOOST_NAMESPACE::python::pointer_wrapper::operator Ptr() const
```

Границы Ctags · строки 32–32

```
32 Возвращает p_
```

<a id="sym-769105"></a>

## PXR_BOOST_NAMESPACE::python::pointer_wrapper::get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/ptr.hpp, строка 33 · function

```
Ptr PXR_BOOST_NAMESPACE::python::pointer_wrapper::get() const
```

AST · строки 33–33

```
33 Возвращает p_
```

<a id="sym-769106"></a>

## PXR_BOOST_NAMESPACE::python::ptr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/ptr.hpp, строка 39 · function

```
pointer_wrapper<T> PXR_BOOST_NAMESPACE::python::ptr(T t)
```

AST · строки 39–42

```
41 Возвращает pointer_wrapper<T>(t)
```

<a id="sym-769107"></a>

## PXR_BOOST_NAMESPACE::python::detail::pure_virtual_called

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/pure_virtual.hpp, строка 33 · prototype

```
void PXR_BOOST_PYTHON_DECL PXR_BOOST_NAMESPACE::python::detail::pure_virtual_called()
```

Комментарий исходника

```
Raises a Python RuntimeError reporting that a pure virtual
function was called.
```

<a id="sym-769108"></a>

## PXR_BOOST_NAMESPACE::python::detail::error_signature

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/pure_virtual.hpp, строка 58 · function

```
replace_front2<S,void,C &>::type PXR_BOOST_NAMESPACE::python::detail::error_signature(S)
```

AST · строки 58–62

```
60 Операция — typedef typename replace_front2<S,void,C&>::type r;
61 Возвращает r()
```

<a id="sym-769109"></a>

## PXR_BOOST_NAMESPACE::python::detail::pure_virtual_visitor::pure_virtual_visitor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/pure_virtual.hpp, строка 77 · function

```
PXR_BOOST_NAMESPACE::python::detail::pure_virtual_visitor::pure_virtual_visitor(PointerToMemberFunction pmf)
```

AST · строки 77–79

```
78 Инициализирует — : m_pmf(pmf)
79 Пустое тело функции.
```

<a id="sym-769110"></a>

## PXR_BOOST_NAMESPACE::python::detail::pure_virtual_visitor::visit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/pure_virtual.hpp, строка 85 · function

```
void PXR_BOOST_NAMESPACE::python::detail::pure_virtual_visitor::visit(C_ & c,char const * name,Options & options) const
```

AST · строки 85–110

```
88 Операция — static_assert(!Options::has_default_implementation);
91 Вызывает c.def( name , m_pmf , options.doc() , options.keywords() , options.policies() )
99 Операция — typedef typename C_::metadata::held_type held_type;
102 Вызывает c.def( name , make_function( detail::nullary_function_adaptor<void(*)()>(pure_virtual_called) , default_call_policies() , detail::error_signature<held_type>(detail::get_signature(m_pmf)) ) )
```

<a id="sym-769111"></a>

## PXR_BOOST_NAMESPACE::python::pure_virtual

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/pure_virtual.hpp, строка 125 · function

```
detail::pure_virtual_visitor<PointerToMemberFunction> PXR_BOOST_NAMESPACE::python::pure_virtual(PointerToMemberFunction pmf)
```

AST · строки 125–128

```
127 Возвращает detail::pure_virtual_visitor<PointerToMemberFunction>(pmf)
```

<a id="sym-769112"></a>

## PXR_BOOST_NAMESPACE::python::detail::raw_dispatcher::raw_dispatcher

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/raw_function.hpp, строка 33 · function

```
PXR_BOOST_NAMESPACE::python::detail::raw_dispatcher::raw_dispatcher(F f)
```

AST · строки 33–33

```
33 Инициализирует — : f(f)
33 Пустое тело функции.
```

<a id="sym-769113"></a>

## PXR_BOOST_NAMESPACE::python::detail::raw_dispatcher::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/raw_function.hpp, строка 35 · function

```
PyObject * PXR_BOOST_NAMESPACE::python::detail::raw_dispatcher::operator ()(PyObject * args,PyObject * keywords)
```

AST · строки 35–45

```
37 Возвращает incref( object( f( tuple(borrowed_reference(args)) , keywords ? dict(borrowed_reference(keywords)) : dict() ) ).ptr() )
```

<a id="sym-769114"></a>

## PXR_BOOST_NAMESPACE::python::detail::make_raw_function

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/raw_function.hpp, строка 51 · prototype

```
object PXR_BOOST_PYTHON_DECL PXR_BOOST_NAMESPACE::python::detail::make_raw_function(objects::py_function)
```

Реализация для этой записи пока не установлена.

<a id="sym-769115"></a>

## PXR_BOOST_NAMESPACE::python::raw_function

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/raw_function.hpp, строка 55 · function

```
object PXR_BOOST_NAMESPACE::python::raw_function(F f,std::size_t min_args=0)
```

AST · строки 55–65

```
57 Возвращает detail::make_raw_function( objects::py_function( detail::raw_dispatcher<F>(f) , type_list<PyObject*>() , min_args , (std::numeric_limits<unsigned>::max)() ) )
```

<a id="sym-769116"></a>

## PXR_BOOST_NAMESPACE::python::incref

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/refcount.hpp, строка 22 · function

```
T * PXR_BOOST_NAMESPACE::python::incref(T * p)
```

AST · строки 22–26

```
24 Вызывает Py_INCREF(python::upcast<PyObject>(p))
25 Возвращает p
```

<a id="sym-769117"></a>

## PXR_BOOST_NAMESPACE::python::xincref

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/refcount.hpp, строка 29 · function

```
T * PXR_BOOST_NAMESPACE::python::xincref(T * p)
```

AST · строки 29–33

```
31 Вызывает Py_XINCREF(python::upcast<PyObject>(p))
32 Возвращает p
```

<a id="sym-769118"></a>

## PXR_BOOST_NAMESPACE::python::decref

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/refcount.hpp, строка 36 · function

```
void PXR_BOOST_NAMESPACE::python::decref(T * p)
```

AST · строки 36–40

```
38 Вызывает assert( Py_REFCNT(python::upcast<PyObject>(p)) > 0 )
39 Вызывает Py_DECREF(python::upcast<PyObject>(p))
```

<a id="sym-769119"></a>

## PXR_BOOST_NAMESPACE::python::xdecref

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/refcount.hpp, строка 43 · function

```
void PXR_BOOST_NAMESPACE::python::xdecref(T * p)
```

AST · строки 43–47

```
45 Вызывает assert( !p || Py_REFCNT(python::upcast<PyObject>(p)) > 0 )
46 Вызывает Py_XDECREF(python::upcast<PyObject>(p))
```

<a id="sym-769120"></a>

## PXR_BOOST_NAMESPACE::python::register_ptr_to_python

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/register_ptr_to_python.hpp, строка 23 · function

```
void PXR_BOOST_NAMESPACE::python::register_ptr_to_python()
```

AST · строки 23–33

```
25 Операция — typedef typename PXR_BOOST_NAMESPACE::python::pointee<P>::type X;
26 Вызывает objects::class_value_wrapper< P , objects::make_ptr_instance< X , objects::pointer_holder<P,X> > >()
```

<a id="sym-769121"></a>

## PXR_BOOST_NAMESPACE::python::detail::return_none::apply::type::convertible

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/return_arg.hpp, строка 50 · function

```
bool PXR_BOOST_NAMESPACE::python::detail::return_none::apply::type::convertible()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 50–53

```
52 Возвращает true
```

<a id="sym-769122"></a>

## PXR_BOOST_NAMESPACE::python::detail::return_none::apply::type::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/return_arg.hpp, строка 55 · function

```
PyObject * PXR_BOOST_NAMESPACE::python::detail::return_none::apply::type::operator ()(typename value_arg<T>::type) const
```

Возвращает результат none без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает none()
```

<a id="sym-769123"></a>

## PXR_BOOST_NAMESPACE::python::detail::return_none::apply::type::get_pytype

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/return_arg.hpp, строка 60 · function

```
PyTypeObject const * PXR_BOOST_NAMESPACE::python::detail::return_none::apply::type::get_pytype() const
```

AST · строки 60–60

```
60 Возвращает converter::expected_pytype_for_arg<T>::get_pytype()
```

<a id="sym-769124"></a>

## PXR_BOOST_NAMESPACE::python::return_arg::postcall

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/return_arg.hpp, строка 88 · function

```
PyObject * PXR_BOOST_NAMESPACE::python::return_arg::postcall(ArgumentPackage const & args,PyObject * result)
```

AST · строки 88–99

```
92 Операция — static_assert(arg_pos > 0);
94 Записывает в result значение Base::postcall(args,result)
95 Если (!result)
96   Возвращает 0
97 Вызывает Py_DECREF(result)
98 Возвращает incref( detail::get(detail::mpl2::int_<arg_pos-1>(),args) )
```

<a id="sym-769125"></a>

## PXR_BOOST_NAMESPACE::python::detail::opaque_pointee

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/return_opaque_pointer.hpp, строка 31 · function

```
void PXR_BOOST_NAMESPACE::python::detail::opaque_pointee(Pointee const volatile *)
```

Передаёт управление force_instantiate с аргументами opaque<Pointee>::instance. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает force_instantiate(opaque<Pointee>::instance)
```

<a id="sym-769126"></a>

## PXR_BOOST_NAMESPACE::python::return_opaque_pointer::apply::type::type

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/return_opaque_pointer.hpp, строка 49 · function

```
PXR_BOOST_NAMESPACE::python::return_opaque_pointer::apply::type::type()
```

AST · строки 49–49

```
49 Вызывает detail::opaque_pointee(R())
```

<a id="sym-769127"></a>

## PXR_BOOST_NAMESPACE::python::scope::scope

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/scope.hpp, строка 33 · prototype

```
PXR_BOOST_NAMESPACE::python::scope::scope(scope const &)
```

[Разбор связанной реализации](symbols-0770.md#sym-769135)

<a id="sym-769128"></a>

## PXR_BOOST_NAMESPACE::python::scope::scope

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/scope.hpp, строка 34 · prototype

```
PXR_BOOST_NAMESPACE::python::scope::scope(object const &)
```

[Разбор связанной реализации](symbols-0770.md#sym-769132)

<a id="sym-769129"></a>

## PXR_BOOST_NAMESPACE::python::scope::scope

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/scope.hpp, строка 35 · prototype

```
PXR_BOOST_NAMESPACE::python::scope::scope()
```

[Разбор связанной реализации](symbols-0770.md#sym-769133)

<a id="sym-769130"></a>

## PXR_BOOST_NAMESPACE::python::scope::~scope

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/scope.hpp, строка 36 · prototype

```
PXR_BOOST_NAMESPACE::python::scope::~scope()
```

[Разбор связанной реализации](symbols-0770.md#sym-769134)

<a id="sym-769131"></a>

## PXR_BOOST_NAMESPACE::python::scope::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/scope.hpp, строка 42 · prototype

```
void PXR_BOOST_NAMESPACE::python::scope::operator =(scope const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-769132"></a>

## PXR_BOOST_NAMESPACE::python::scope::scope

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/scope.hpp, строка 45 · function

```
PXR_BOOST_NAMESPACE::python::scope::scope(object const & new_scope)
```

AST · строки 45–50

```
46 Инициализирует — : object(new_scope) , m_previous_scope(detail::current_scope)
49 Записывает в detail::current_scope значение python::incref(new_scope.ptr())
```

<a id="sym-769133"></a>

## PXR_BOOST_NAMESPACE::python::scope::scope

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/scope.hpp, строка 52 · function

```
PXR_BOOST_NAMESPACE::python::scope::scope()
```

AST · строки 52–58

```
53 Инициализирует — : object(detail::borrowed_reference( detail::current_scope ? detail::current_scope : Py_None )) , m_previous_scope(python::xincref(detail::current_scope))
57 Пустое тело функции.
```

<a id="sym-769134"></a>

## PXR_BOOST_NAMESPACE::python::scope::~scope

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/scope.hpp, строка 60 · function

```
PXR_BOOST_NAMESPACE::python::scope::~scope()
```

AST · строки 60–64

```
62 Вызывает python::xdecref(detail::current_scope)
63 Записывает в detail::current_scope значение m_previous_scope
```

<a id="sym-769135"></a>

## PXR_BOOST_NAMESPACE::python::scope::scope

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/scope.hpp, строка 76 · function

```
PXR_BOOST_NAMESPACE::python::scope::scope(scope const & new_scope)
```

AST · строки 76–81

```
77 Инициализирует — : object(new_scope) , m_previous_scope(detail::current_scope)
80 Записывает в detail::current_scope значение python::incref(new_scope.ptr())
```

<a id="sym-769136"></a>

## PXR_BOOST_NAMESPACE::python::detail::get_signature

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/signature.hpp, строка 105 · function

```
python::type_list<RT,T...> PXR_BOOST_NAMESPACE::python::detail::get_signature(RT (*)(T...),void * =0)
```

AST · строки 105–108

```
107 Возвращает python::type_list<RT, T...>()
```

<a id="sym-769137"></a>

## PXR_BOOST_NAMESPACE::python::detail::PXR_BOOST_PYTHON_APPLY_QUALIFIERS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/signature.hpp, строка 141 · prototype

```
PXR_BOOST_NAMESPACE::python::detail::PXR_BOOST_PYTHON_APPLY_QUALIFIERS(PXR_BOOST_PYTHON_GET_SIGNATURE_MEMBERS)
```

[Одноимённые определения макроса](macros.md#macro-1679)

<a id="sym-769138"></a>

## PXR_BOOST_NAMESPACE::python::detail::slice_base::start

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/slice.hpp, строка 39 · prototype

```
object PXR_BOOST_NAMESPACE::python::detail::slice_base::start() const
```

Комментарий исходника

```
Get the Python objects associated with the slice.  In principle, these
may be any arbitrary Python type, but in practice they are usually
integers.  If one or more parameter is ommited in the Python expression
that created this slice, than that parameter is None here, and compares
equal to a default-constructed PXR_BOOST_NAMESPACE::python::object.
If a user-defined type wishes to support slicing, then support for the
special meaning associated with negative indices is up to the user.
```

<a id="sym-769139"></a>

## PXR_BOOST_NAMESPACE::python::detail::slice_base::stop

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/slice.hpp, строка 40 · prototype

```
object PXR_BOOST_NAMESPACE::python::detail::slice_base::stop() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769140"></a>

## PXR_BOOST_NAMESPACE::python::detail::slice_base::step

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/slice.hpp, строка 41 · prototype

```
object PXR_BOOST_NAMESPACE::python::detail::slice_base::step() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769141"></a>

## PXR_BOOST_NAMESPACE::python::detail::slice_base::slice_base

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/slice.hpp, строка 44 · prototype

```
PXR_BOOST_NAMESPACE::python::detail::slice_base::slice_base(PyObject *,PyObject *,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-769142"></a>

## PXR_BOOST_NAMESPACE::python::slice::slice

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/slice.hpp, строка 62 · function

```
PXR_BOOST_NAMESPACE::python::slice::slice()
```

AST · строки 62–62

```
62 Инициализирует — : base(0,0,0)
62 Пустое тело функции.
```

<a id="sym-769143"></a>

## PXR_BOOST_NAMESPACE::python::slice::slice

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/slice.hpp, строка 67 · function

```
PXR_BOOST_NAMESPACE::python::slice::slice(Integer1 start,Integer2 stop)
```

AST · строки 67–69

```
68 Инициализирует — : base( object(start).ptr(), object(stop).ptr(), 0 )
69 Пустое тело функции.
```

<a id="sym-769144"></a>

## PXR_BOOST_NAMESPACE::python::slice::slice

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/slice.hpp, строка 72 · function

```
PXR_BOOST_NAMESPACE::python::slice::slice(Integer1 start,Integer2 stop,Integer3 stride)
```

AST · строки 72–74

```
73 Инициализирует — : base( object(start).ptr(), object(stop).ptr(), object(stride).ptr() )
74 Пустое тело функции.
```

<a id="sym-769145"></a>

## PXR_BOOST_NAMESPACE::python::slice::get_indices

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/slice.hpp, строка 125 · function

```
slice::range<RandomAccessIterator> PXR_BOOST_NAMESPACE::python::slice::get_indices(const RandomAccessIterator & begin,const RandomAccessIterator & end) const
```

AST · строки 125–253

```
131 Объявляет — slice::range<RandomAccessIterator> ret;
133 Операция — typedef typename iterator_difference<RandomAccessIterator>::type difference_type;
134 Объявляет — difference_type max_dist = std::distance(begin, end);
136 Объявляет — object slice_start = this->start();
137 Объявляет — object slice_stop = this->stop();
138 Объявляет — object slice_step = this->step();
141 Если (slice_step == object())
142   Записывает в ret.step значение 1
144 Иначе
145   Записывает в ret.step значение extract<long>( slice_step)
146   Если (ret.step == 0)
147     Вызывает PyErr_SetString( PyExc_IndexError, "step size cannot be zero.")
148     Вызывает throw_error_already_set()
153 Если (slice_start == object())
154   Если (ret.step < 0)
155     Записывает в ret.start значение end
156     Операция — --ret.start
158   Иначе
159     Записывает в ret.start значение begin
161 Иначе
162   Объявляет — difference_type i = extract<long>( slice_start);
163   Если (i >= max_dist && ret.step > 0)
164     Выбрасывает исключение — throw std::invalid_argument( "Zero-length slice");
165   Если (i >= 0)
166     Записывает в ret.start значение begin
167     Вызывает std::advance( ret.start, (std::min)(i, max_dist-1))
169   Иначе
170     Если (i < -max_dist && ret.step < 0)
171       Выбрасывает исключение — throw std::invalid_argument( "Zero-length slice");
172     Записывает в ret.start значение end
174     Вызывает std::advance( ret.start, (-i < max_dist) ? i : -max_dist )
180 Если (slice_stop == object())
181   Если (ret.step < 0)
182     Записывает в ret.stop значение begin
184   Иначе
185     Записывает в ret.stop значение end
186     Вызывает std::advance( ret.stop, -1)
189 Иначе
190   Объявляет — difference_type i = extract<long>(slice_stop);
192   Если (ret.step < 0)
193     Если (i+1 >= max_dist || i == -1)
194       Выбрасывает исключение — throw std::invalid_argument( "Zero-length slice");
196     Если (i >= 0)
197       Записывает в ret.stop значение begin
198       Вызывает std::advance( ret.stop, i+1)
200     Иначе
201       Записывает в ret.stop значение end
202       Вызывает std::advance( ret.stop, (-i < max_dist) ? i : -max_dist)
205   Иначе
206     Если (i == 0 || -i >= max_dist)
207       Выбрасывает исключение — throw std::invalid_argument( "Zero-length slice");
209     Если (i > 0)
210       Записывает в ret.stop значение begin
211       Вызывает std::advance( ret.stop, (std::min)( i-1, max_dist-1))
213     Иначе
214       Записывает в ret.stop значение end
215       Вызывает std::advance( ret.stop, i-1)
225 Объявляет — typename iterator_difference<RandomAccessIterator>::type final_dist = std::distance( ret.start, ret.stop);
230 Если (final_dist == 0)
231   Возвращает ret
236 Если ((final_dist > 0) != (ret.step > 0))
237   Выбрасывает исключение — throw std::invalid_argument( "Zero-length slice.");
243 Если (final_dist < 0)
244   Объявляет — difference_type remainder = -final_dist % -ret.step;
245   Вызывает std::advance( ret.stop, remainder)
247 Иначе
248   Объявляет — difference_type remainder = final_dist % ret.step;
249   Вызывает std::advance( ret.stop, -remainder)
252 Возвращает ret
```

<a id="sym-769146"></a>

## PXR_BOOST_NAMESPACE::python::slice::get_indicies

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/slice.hpp, строка 259 · function

```
slice::range<RandomAccessIterator> PXR_BOOST_NAMESPACE::python::slice::get_indicies(const RandomAccessIterator & begin,const RandomAccessIterator & end) const
```

Возвращает результат get_indices с аргументами begin, end. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 259–263

```
262 Возвращает get_indices(begin, end)
```

<a id="sym-769147"></a>

## PXR_BOOST_NAMESPACE::python::api::slice_nil::slice_nil

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/slice_nil.hpp, строка 24 · function

```
PXR_BOOST_NAMESPACE::python::api::slice_nil::slice_nil()
```

AST · строки 24–24

```
24 Инициализирует — : object()
24 Пустое тело функции.
```

<a id="sym-769148"></a>

## PXR_BOOST_NAMESPACE::python::stl_input_iterator::stl_input_iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/stl_iterator.hpp, строка 33 · function

```
PXR_BOOST_NAMESPACE::python::stl_input_iterator::stl_input_iterator()
```

AST · строки 33–36

```
34 Инициализирует — : impl_()
35 Пустое тело функции.
```

<a id="sym-769149"></a>

## PXR_BOOST_NAMESPACE::python::stl_input_iterator::stl_input_iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/stl_iterator.hpp, строка 39 · function

```
PXR_BOOST_NAMESPACE::python::stl_input_iterator::stl_input_iterator(PXR_BOOST_NAMESPACE::python::object const & ob)
```

AST · строки 39–42

```
40 Инициализирует — : impl_(ob)
41 Пустое тело функции.
```

<a id="sym-769150"></a>

## PXR_BOOST_NAMESPACE::python::stl_input_iterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/stl_iterator.hpp, строка 44 · function

```
stl_input_iterator & PXR_BOOST_NAMESPACE::python::stl_input_iterator::operator ++()
```

Границы Ctags · строки 44–48

```
46 Вызывает increment()
47 Возвращает *this
```

<a id="sym-769151"></a>

## PXR_BOOST_NAMESPACE::python::stl_input_iterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/stl_iterator.hpp, строка 50 · function

```
stl_input_iterator PXR_BOOST_NAMESPACE::python::stl_input_iterator::operator ++(int)
```

AST · строки 50–55

```
52 Объявляет — stl_input_iterator old(*this);
53 Вызывает increment()
54 Возвращает old
```

<a id="sym-769152"></a>

## PXR_BOOST_NAMESPACE::python::stl_input_iterator::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/stl_iterator.hpp, строка 57 · function

```
ValueT PXR_BOOST_NAMESPACE::python::stl_input_iterator::operator *() const
```

Возвращает результат dereference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает dereference()
```

<a id="sym-769153"></a>

## PXR_BOOST_NAMESPACE::python::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/stl_iterator.hpp, строка 62 · function

```
bool PXR_BOOST_NAMESPACE::python::operator ==(stl_input_iterator const & lhs,stl_input_iterator const & rhs)
```

Возвращает результат lhs.equal с аргументами rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает lhs.equal(rhs)
```

<a id="sym-769154"></a>

## PXR_BOOST_NAMESPACE::python::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/stl_iterator.hpp, строка 67 · function

```
bool PXR_BOOST_NAMESPACE::python::operator !=(stl_input_iterator const & lhs,stl_input_iterator const & rhs)
```

AST · строки 67–70

```
69 Возвращает !(lhs == rhs)
```

<a id="sym-769155"></a>

## PXR_BOOST_NAMESPACE::python::stl_input_iterator::increment

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/stl_iterator.hpp, строка 73 · function

```
void PXR_BOOST_NAMESPACE::python::stl_input_iterator::increment()
```

Передаёт управление this->impl_.increment без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 73–76

```
75 Вызывает this->impl_.increment()
```

<a id="sym-769156"></a>

## PXR_BOOST_NAMESPACE::python::stl_input_iterator::dereference

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/stl_iterator.hpp, строка 78 · function

```
ValueT PXR_BOOST_NAMESPACE::python::stl_input_iterator::dereference() const
```

AST · строки 78–81

```
80 Возвращает extract<ValueT>(this->impl_.current().get())()
```

<a id="sym-769157"></a>

## PXR_BOOST_NAMESPACE::python::stl_input_iterator::equal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/stl_iterator.hpp, строка 83 · function

```
bool PXR_BOOST_NAMESPACE::python::stl_input_iterator::equal(stl_input_iterator<ValueT> const & that) const
```

Возвращает результат this->impl_.equal с аргументами that.impl_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает this->impl_.equal(that.impl_)
```

<a id="sym-769158"></a>

## PXR_BOOST_NAMESPACE::python::detail::str_base::capitalize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 38 · prototype

```
str PXR_BOOST_NAMESPACE::python::detail::str_base::capitalize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769159"></a>

## PXR_BOOST_NAMESPACE::python::detail::str_base::center

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 40 · prototype

```
str PXR_BOOST_NAMESPACE::python::detail::str_base::center(object_cref width) const
```

Реализация для этой записи пока не установлена.

<a id="sym-769160"></a>

## PXR_BOOST_NAMESPACE::python::detail::str_base::count

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 42 · prototype

```
long PXR_BOOST_NAMESPACE::python::detail::str_base::count(object_cref sub) const
```

Реализация для этой записи пока не установлена.

<a id="sym-769161"></a>

## PXR_BOOST_NAMESPACE::python::detail::str_base::count

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 44 · prototype

```
long PXR_BOOST_NAMESPACE::python::detail::str_base::count(object_cref sub,object_cref start) const
```

Реализация для этой записи пока не установлена.

<a id="sym-769162"></a>

## PXR_BOOST_NAMESPACE::python::detail::str_base::count

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 46 · prototype

```
long PXR_BOOST_NAMESPACE::python::detail::str_base::count(object_cref sub,object_cref start,object_cref end) const
```

Реализация для этой записи пока не установлена.

<a id="sym-769163"></a>

## PXR_BOOST_NAMESPACE::python::detail::str_base::decode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 49 · prototype

```
object PXR_BOOST_NAMESPACE::python::detail::str_base::decode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769164"></a>

## PXR_BOOST_NAMESPACE::python::detail::str_base::decode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 50 · prototype

```
object PXR_BOOST_NAMESPACE::python::detail::str_base::decode(object_cref encoding) const
```

Реализация для этой записи пока не установлена.

<a id="sym-769165"></a>

## PXR_BOOST_NAMESPACE::python::detail::str_base::decode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 52 · prototype

```
object PXR_BOOST_NAMESPACE::python::detail::str_base::decode(object_cref encoding,object_cref errors) const
```

Реализация для этой записи пока не установлена.

<a id="sym-769166"></a>

## PXR_BOOST_NAMESPACE::python::detail::str_base::encode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 55 · prototype

```
object PXR_BOOST_NAMESPACE::python::detail::str_base::encode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769167"></a>

## PXR_BOOST_NAMESPACE::python::detail::str_base::encode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 56 · prototype

```
object PXR_BOOST_NAMESPACE::python::detail::str_base::encode(object_cref encoding) const
```

Реализация для этой записи пока не установлена.

<a id="sym-769168"></a>

## PXR_BOOST_NAMESPACE::python::detail::str_base::encode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 57 · prototype

```
object PXR_BOOST_NAMESPACE::python::detail::str_base::encode(object_cref encoding,object_cref errors) const
```

Реализация для этой записи пока не установлена.

<a id="sym-769169"></a>

## PXR_BOOST_NAMESPACE::python::detail::str_base::endswith

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 59 · prototype

```
bool PXR_BOOST_NAMESPACE::python::detail::str_base::endswith(object_cref suffix) const
```

Реализация для этой записи пока не установлена.

<a id="sym-769170"></a>

## PXR_BOOST_NAMESPACE::python::detail::str_base::endswith

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 61 · prototype

```
bool PXR_BOOST_NAMESPACE::python::detail::str_base::endswith(object_cref suffix,object_cref start) const
```

Реализация для этой записи пока не установлена.

<a id="sym-769171"></a>

## PXR_BOOST_NAMESPACE::python::detail::str_base::endswith

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 62 · prototype

```
bool PXR_BOOST_NAMESPACE::python::detail::str_base::endswith(object_cref suffix,object_cref start,object_cref end) const
```

Реализация для этой записи пока не установлена.

<a id="sym-769172"></a>

## PXR_BOOST_NAMESPACE::python::detail::str_base::expandtabs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 64 · prototype

```
str PXR_BOOST_NAMESPACE::python::detail::str_base::expandtabs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769173"></a>

## PXR_BOOST_NAMESPACE::python::detail::str_base::expandtabs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 65 · prototype

```
str PXR_BOOST_NAMESPACE::python::detail::str_base::expandtabs(object_cref tabsize) const
```

Реализация для этой записи пока не установлена.

<a id="sym-769174"></a>

## PXR_BOOST_NAMESPACE::python::detail::str_base::find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 67 · prototype

```
long PXR_BOOST_NAMESPACE::python::detail::str_base::find(object_cref sub) const
```

Реализация для этой записи пока не установлена.

<a id="sym-769175"></a>

## PXR_BOOST_NAMESPACE::python::detail::str_base::find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 68 · prototype

```
long PXR_BOOST_NAMESPACE::python::detail::str_base::find(object_cref sub,object_cref start) const
```

Реализация для этой записи пока не установлена.

<a id="sym-769176"></a>

## PXR_BOOST_NAMESPACE::python::detail::str_base::find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 70 · prototype

```
long PXR_BOOST_NAMESPACE::python::detail::str_base::find(object_cref sub,object_cref start,object_cref end) const
```

Реализация для этой записи пока не установлена.

<a id="sym-769177"></a>

## PXR_BOOST_NAMESPACE::python::detail::str_base::index

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 72 · prototype

```
long PXR_BOOST_NAMESPACE::python::detail::str_base::index(object_cref sub) const
```

Реализация для этой записи пока не установлена.

<a id="sym-769178"></a>

## PXR_BOOST_NAMESPACE::python::detail::str_base::index

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 74 · prototype

```
long PXR_BOOST_NAMESPACE::python::detail::str_base::index(object_cref sub,object_cref start) const
```

Реализация для этой записи пока не установлена.

<a id="sym-769179"></a>

## PXR_BOOST_NAMESPACE::python::detail::str_base::index

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 75 · prototype

```
long PXR_BOOST_NAMESPACE::python::detail::str_base::index(object_cref sub,object_cref start,object_cref end) const
```

Реализация для этой записи пока не установлена.

<a id="sym-769180"></a>

## PXR_BOOST_NAMESPACE::python::detail::str_base::isalnum

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 77 · prototype

```
bool PXR_BOOST_NAMESPACE::python::detail::str_base::isalnum() const
```

[Одноимённые определения макроса](macros.md#macro-2314)

<a id="sym-769181"></a>

## PXR_BOOST_NAMESPACE::python::detail::str_base::isalpha

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 78 · prototype

```
bool PXR_BOOST_NAMESPACE::python::detail::str_base::isalpha() const
```

[Одноимённые определения макроса](macros.md#macro-2315)

<a id="sym-769182"></a>

## PXR_BOOST_NAMESPACE::python::detail::str_base::isdigit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 79 · prototype

```
bool PXR_BOOST_NAMESPACE::python::detail::str_base::isdigit() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769183"></a>

## PXR_BOOST_NAMESPACE::python::detail::str_base::islower

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 80 · prototype

```
bool PXR_BOOST_NAMESPACE::python::detail::str_base::islower() const
```

[Одноимённые определения макроса](macros.md#macro-2316)

<a id="sym-769184"></a>

## PXR_BOOST_NAMESPACE::python::detail::str_base::isspace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 81 · prototype

```
bool PXR_BOOST_NAMESPACE::python::detail::str_base::isspace() const
```

[Одноимённые определения макроса](macros.md#macro-2317)

<a id="sym-769185"></a>

## PXR_BOOST_NAMESPACE::python::detail::str_base::istitle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 82 · prototype

```
bool PXR_BOOST_NAMESPACE::python::detail::str_base::istitle() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769186"></a>

## PXR_BOOST_NAMESPACE::python::detail::str_base::isupper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 83 · prototype

```
bool PXR_BOOST_NAMESPACE::python::detail::str_base::isupper() const
```

[Одноимённые определения макроса](macros.md#macro-2318)

<a id="sym-769187"></a>

## PXR_BOOST_NAMESPACE::python::detail::str_base::join

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 85 · prototype

```
str PXR_BOOST_NAMESPACE::python::detail::str_base::join(object_cref sequence) const
```

Реализация для этой записи пока не установлена.

<a id="sym-769188"></a>

## PXR_BOOST_NAMESPACE::python::detail::str_base::ljust

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 87 · prototype

```
str PXR_BOOST_NAMESPACE::python::detail::str_base::ljust(object_cref width) const
```

Реализация для этой записи пока не установлена.

<a id="sym-769189"></a>

## PXR_BOOST_NAMESPACE::python::detail::str_base::lower

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 88 · prototype

```
str PXR_BOOST_NAMESPACE::python::detail::str_base::lower() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769190"></a>

## PXR_BOOST_NAMESPACE::python::detail::str_base::lstrip

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 89 · prototype

```
str PXR_BOOST_NAMESPACE::python::detail::str_base::lstrip() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769191"></a>

## PXR_BOOST_NAMESPACE::python::detail::str_base::replace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 91 · prototype

```
str PXR_BOOST_NAMESPACE::python::detail::str_base::replace(object_cref old,object_cref new_) const
```

Реализация для этой записи пока не установлена.

<a id="sym-769192"></a>

## PXR_BOOST_NAMESPACE::python::detail::str_base::replace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 92 · prototype

```
str PXR_BOOST_NAMESPACE::python::detail::str_base::replace(object_cref old,object_cref new_,object_cref maxsplit) const
```

Реализация для этой записи пока не установлена.

<a id="sym-769193"></a>

## PXR_BOOST_NAMESPACE::python::detail::str_base::rfind

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 93 · prototype

```
long PXR_BOOST_NAMESPACE::python::detail::str_base::rfind(object_cref sub) const
```

Реализация для этой записи пока не установлена.

<a id="sym-769194"></a>

## PXR_BOOST_NAMESPACE::python::detail::str_base::rfind

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 95 · prototype

```
long PXR_BOOST_NAMESPACE::python::detail::str_base::rfind(object_cref sub,object_cref start) const
```

Реализация для этой записи пока не установлена.

<a id="sym-769195"></a>

## PXR_BOOST_NAMESPACE::python::detail::str_base::rfind

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 97 · prototype

```
long PXR_BOOST_NAMESPACE::python::detail::str_base::rfind(object_cref sub,object_cref start,object_cref end) const
```

Реализация для этой записи пока не установлена.

<a id="sym-769196"></a>

## PXR_BOOST_NAMESPACE::python::detail::str_base::rindex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 98 · prototype

```
long PXR_BOOST_NAMESPACE::python::detail::str_base::rindex(object_cref sub) const
```

Реализация для этой записи пока не установлена.

<a id="sym-769197"></a>

## PXR_BOOST_NAMESPACE::python::detail::str_base::rindex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 99 · prototype

```
long PXR_BOOST_NAMESPACE::python::detail::str_base::rindex(object_cref sub,object_cref start) const
```

Реализация для этой записи пока не установлена.

<a id="sym-769198"></a>

## PXR_BOOST_NAMESPACE::python::detail::str_base::rindex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 102 · prototype

```
long PXR_BOOST_NAMESPACE::python::detail::str_base::rindex(object_cref sub,object_cref start,object_cref end) const
```

Реализация для этой записи пока не установлена.

<a id="sym-769199"></a>

## PXR_BOOST_NAMESPACE::python::detail::str_base::rjust

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 104 · prototype

```
str PXR_BOOST_NAMESPACE::python::detail::str_base::rjust(object_cref width) const
```

Реализация для этой записи пока не установлена.

<a id="sym-769200"></a>

## PXR_BOOST_NAMESPACE::python::detail::str_base::rstrip

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 106 · prototype

```
str PXR_BOOST_NAMESPACE::python::detail::str_base::rstrip() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769201"></a>

## PXR_BOOST_NAMESPACE::python::detail::str_base::split

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 108 · prototype

```
list PXR_BOOST_NAMESPACE::python::detail::str_base::split() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769202"></a>

## PXR_BOOST_NAMESPACE::python::detail::str_base::split

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 109 · prototype

```
list PXR_BOOST_NAMESPACE::python::detail::str_base::split(object_cref sep) const
```

Реализация для этой записи пока не установлена.

<a id="sym-769203"></a>

## PXR_BOOST_NAMESPACE::python::detail::str_base::split

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 111 · prototype

```
list PXR_BOOST_NAMESPACE::python::detail::str_base::split(object_cref sep,object_cref maxsplit) const
```

Реализация для этой записи пока не установлена.

<a id="sym-769204"></a>

## PXR_BOOST_NAMESPACE::python::detail::str_base::splitlines

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 114 · prototype

```
list PXR_BOOST_NAMESPACE::python::detail::str_base::splitlines() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769205"></a>

## PXR_BOOST_NAMESPACE::python::detail::str_base::splitlines

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 115 · prototype

```
list PXR_BOOST_NAMESPACE::python::detail::str_base::splitlines(object_cref keepends) const
```

Реализация для этой записи пока не установлена.

<a id="sym-769206"></a>

## PXR_BOOST_NAMESPACE::python::detail::str_base::startswith

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 117 · prototype

```
bool PXR_BOOST_NAMESPACE::python::detail::str_base::startswith(object_cref prefix) const
```

Реализация для этой записи пока не установлена.

<a id="sym-769207"></a>

## PXR_BOOST_NAMESPACE::python::detail::str_base::startswith

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 120 · prototype

```
bool PXR_BOOST_NAMESPACE::python::detail::str_base::startswith(object_cref prefix,object_cref start) const
```

Реализация для этой записи пока не установлена.

<a id="sym-769208"></a>

## PXR_BOOST_NAMESPACE::python::detail::str_base::startswith

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 121 · prototype

```
bool PXR_BOOST_NAMESPACE::python::detail::str_base::startswith(object_cref prefix,object_cref start,object_cref end) const
```

Реализация для этой записи пока не установлена.

<a id="sym-769209"></a>

## PXR_BOOST_NAMESPACE::python::detail::str_base::strip

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 123 · prototype

```
str PXR_BOOST_NAMESPACE::python::detail::str_base::strip() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769210"></a>

## PXR_BOOST_NAMESPACE::python::detail::str_base::swapcase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 124 · prototype

```
str PXR_BOOST_NAMESPACE::python::detail::str_base::swapcase() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769211"></a>

## PXR_BOOST_NAMESPACE::python::detail::str_base::title

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 125 · prototype

```
str PXR_BOOST_NAMESPACE::python::detail::str_base::title() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769212"></a>

## PXR_BOOST_NAMESPACE::python::detail::str_base::translate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 127 · prototype

```
str PXR_BOOST_NAMESPACE::python::detail::str_base::translate(object_cref table) const
```

Реализация для этой записи пока не установлена.

<a id="sym-769213"></a>

## PXR_BOOST_NAMESPACE::python::detail::str_base::translate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 129 · prototype

```
str PXR_BOOST_NAMESPACE::python::detail::str_base::translate(object_cref table,object_cref deletechars) const
```

Реализация для этой записи пока не установлена.

<a id="sym-769214"></a>

## PXR_BOOST_NAMESPACE::python::detail::str_base::upper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 132 · prototype

```
str PXR_BOOST_NAMESPACE::python::detail::str_base::upper() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769215"></a>

## PXR_BOOST_NAMESPACE::python::detail::str_base::str_base

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 135 · prototype

```
PXR_BOOST_NAMESPACE::python::detail::str_base::str_base()
```

Вхождение вызова · строки 135–135

```
135 В теле другой функции вызывается str_base(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-769216"></a>

## PXR_BOOST_NAMESPACE::python::detail::str_base::str_base

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 137 · prototype

```
PXR_BOOST_NAMESPACE::python::detail::str_base::str_base(const char * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-769217"></a>

## PXR_BOOST_NAMESPACE::python::detail::str_base::str_base

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 139 · prototype

```
PXR_BOOST_NAMESPACE::python::detail::str_base::str_base(char const * start,char const * finish)
```

Реализация для этой записи пока не установлена.

<a id="sym-769218"></a>

## PXR_BOOST_NAMESPACE::python::detail::str_base::str_base

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 141 · prototype

```
PXR_BOOST_NAMESPACE::python::detail::str_base::str_base(char const * start,std::size_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-769219"></a>

## PXR_BOOST_NAMESPACE::python::detail::str_base::str_base

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 143 · prototype

```
PXR_BOOST_NAMESPACE::python::detail::str_base::str_base(object_cref other)
```

Реализация для этой записи пока не установлена.

<a id="sym-769220"></a>

## PXR_BOOST_NAMESPACE::python::detail::str_base::call

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 147 · prototype

```
new_reference PXR_BOOST_NAMESPACE::python::detail::str_base::call(object const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-769221"></a>

## PXR_BOOST_NAMESPACE::python::str::str

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 156 · function

```
PXR_BOOST_NAMESPACE::python::str::str()
```

AST · строки 156–156

```
156 Пустое тело функции.
```

<a id="sym-769222"></a>

## PXR_BOOST_NAMESPACE::python::str::str

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 158 · function

```
PXR_BOOST_NAMESPACE::python::str::str(const char * s)
```

AST · строки 158–158

```
158 Инициализирует — : base(s)
158 Пустое тело функции.
```

<a id="sym-769223"></a>

## PXR_BOOST_NAMESPACE::python::str::str

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 160 · function

```
PXR_BOOST_NAMESPACE::python::str::str(char const * start,char const * finish)
```

AST · строки 160–162

```
161 Инициализирует — : base(start, finish)
162 Пустое тело функции.
```

<a id="sym-769224"></a>

## PXR_BOOST_NAMESPACE::python::str::str

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 164 · function

```
PXR_BOOST_NAMESPACE::python::str::str(char const * start,std::size_t length)
```

AST · строки 164–166

```
165 Инициализирует — : base(start, length)
166 Пустое тело функции.
```

<a id="sym-769225"></a>

## PXR_BOOST_NAMESPACE::python::str::str

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 169 · function

```
PXR_BOOST_NAMESPACE::python::str::str(T const & other)
```

AST · строки 169–172

```
170 Инициализирует — : base(object(other))
171 Пустое тело функции.
```

<a id="sym-769226"></a>

## PXR_BOOST_NAMESPACE::python::str::center

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 175 · function

```
str PXR_BOOST_NAMESPACE::python::str::center(T const & width) const
```

AST · строки 175–178

```
177 Возвращает base::center(object(width))
```

<a id="sym-769227"></a>

## PXR_BOOST_NAMESPACE::python::str::count

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 181 · function

```
long PXR_BOOST_NAMESPACE::python::str::count(T const & sub) const
```

AST · строки 181–184

```
183 Возвращает base::count(object(sub))
```

<a id="sym-769228"></a>

## PXR_BOOST_NAMESPACE::python::str::count

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 187 · function

```
long PXR_BOOST_NAMESPACE::python::str::count(T1 const & sub,T2 const & start) const
```

AST · строки 187–190

```
189 Возвращает base::count(object(sub), object(start))
```

<a id="sym-769229"></a>

## PXR_BOOST_NAMESPACE::python::str::count

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 193 · function

```
long PXR_BOOST_NAMESPACE::python::str::count(T1 const & sub,T2 const & start,T3 const & end) const
```

AST · строки 193–196

```
195 Возвращает base::count(object(sub), object(start), object(end))
```

<a id="sym-769230"></a>

## PXR_BOOST_NAMESPACE::python::str::decode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 199 · function

```
object PXR_BOOST_NAMESPACE::python::str::decode() const
```

Возвращает результат base::decode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–199

```
199 Возвращает base::decode()
```

<a id="sym-769231"></a>

## PXR_BOOST_NAMESPACE::python::str::decode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 202 · function

```
object PXR_BOOST_NAMESPACE::python::str::decode(T const & encoding) const
```

AST · строки 202–205

```
204 Возвращает base::decode(object(encoding))
```

<a id="sym-769232"></a>

## PXR_BOOST_NAMESPACE::python::str::decode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 208 · function

```
object PXR_BOOST_NAMESPACE::python::str::decode(T1 const & encoding,T2 const & errors) const
```

AST · строки 208–211

```
210 Возвращает base::decode(object(encoding),object(errors))
```

<a id="sym-769233"></a>

## PXR_BOOST_NAMESPACE::python::str::encode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 214 · function

```
object PXR_BOOST_NAMESPACE::python::str::encode() const
```

Возвращает результат base::encode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–214

```
214 Возвращает base::encode()
```

<a id="sym-769234"></a>

## PXR_BOOST_NAMESPACE::python::str::encode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 217 · function

```
object PXR_BOOST_NAMESPACE::python::str::encode(T const & encoding) const
```

AST · строки 217–220

```
219 Возвращает base::encode(object(encoding))
```

<a id="sym-769235"></a>

## PXR_BOOST_NAMESPACE::python::str::encode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 223 · function

```
object PXR_BOOST_NAMESPACE::python::str::encode(T1 const & encoding,T2 const & errors) const
```

AST · строки 223–226

```
225 Возвращает base::encode(object(encoding),object(errors))
```

<a id="sym-769236"></a>

## PXR_BOOST_NAMESPACE::python::str::endswith

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 229 · function

```
bool PXR_BOOST_NAMESPACE::python::str::endswith(T const & suffix) const
```

AST · строки 229–232

```
231 Возвращает base::endswith(object(suffix))
```

<a id="sym-769237"></a>

## PXR_BOOST_NAMESPACE::python::str::endswith

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 235 · function

```
bool PXR_BOOST_NAMESPACE::python::str::endswith(T1 const & suffix,T2 const & start) const
```

AST · строки 235–238

```
237 Возвращает base::endswith(object(suffix), object(start))
```

<a id="sym-769238"></a>

## PXR_BOOST_NAMESPACE::python::str::endswith

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 241 · function

```
bool PXR_BOOST_NAMESPACE::python::str::endswith(T1 const & suffix,T2 const & start,T3 const & end) const
```

AST · строки 241–244

```
243 Возвращает base::endswith(object(suffix), object(start), object(end))
```

<a id="sym-769239"></a>

## PXR_BOOST_NAMESPACE::python::str::expandtabs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 246 · function

```
str PXR_BOOST_NAMESPACE::python::str::expandtabs() const
```

Возвращает результат base::expandtabs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 246–246

```
246 Возвращает base::expandtabs()
```

<a id="sym-769240"></a>

## PXR_BOOST_NAMESPACE::python::str::expandtabs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 249 · function

```
str PXR_BOOST_NAMESPACE::python::str::expandtabs(T const & tabsize) const
```

AST · строки 249–252

```
251 Возвращает base::expandtabs(object(tabsize))
```

<a id="sym-769241"></a>

## PXR_BOOST_NAMESPACE::python::str::find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 255 · function

```
long PXR_BOOST_NAMESPACE::python::str::find(T const & sub) const
```

AST · строки 255–258

```
257 Возвращает base::find(object(sub))
```

<a id="sym-769242"></a>

## PXR_BOOST_NAMESPACE::python::str::find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 261 · function

```
long PXR_BOOST_NAMESPACE::python::str::find(T1 const & sub,T2 const & start) const
```

AST · строки 261–264

```
263 Возвращает base::find(object(sub), object(start))
```

<a id="sym-769243"></a>

## PXR_BOOST_NAMESPACE::python::str::find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 267 · function

```
long PXR_BOOST_NAMESPACE::python::str::find(T1 const & sub,T2 const & start,T3 const & end) const
```

AST · строки 267–270

```
269 Возвращает base::find(object(sub), object(start), object(end))
```

<a id="sym-769244"></a>

## PXR_BOOST_NAMESPACE::python::str::index

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 273 · function

```
long PXR_BOOST_NAMESPACE::python::str::index(T const & sub) const
```

AST · строки 273–276

```
275 Возвращает base::index(object(sub))
```

<a id="sym-769245"></a>

## PXR_BOOST_NAMESPACE::python::str::index

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 279 · function

```
long PXR_BOOST_NAMESPACE::python::str::index(T1 const & sub,T2 const & start) const
```

AST · строки 279–282

```
281 Возвращает base::index(object(sub), object(start))
```

<a id="sym-769246"></a>

## PXR_BOOST_NAMESPACE::python::str::index

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 285 · function

```
long PXR_BOOST_NAMESPACE::python::str::index(T1 const & sub,T2 const & start,T3 const & end) const
```

AST · строки 285–288

```
287 Возвращает base::index(object(sub), object(start), object(end))
```

<a id="sym-769247"></a>

## PXR_BOOST_NAMESPACE::python::str::join

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 291 · function

```
str PXR_BOOST_NAMESPACE::python::str::join(T const & sequence) const
```

AST · строки 291–294

```
293 Возвращает base::join(object(sequence))
```

<a id="sym-769248"></a>

## PXR_BOOST_NAMESPACE::python::str::ljust

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 297 · function

```
str PXR_BOOST_NAMESPACE::python::str::ljust(T const & width) const
```

AST · строки 297–300

```
299 Возвращает base::ljust(object(width))
```

<a id="sym-769249"></a>

## PXR_BOOST_NAMESPACE::python::str::replace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 303 · function

```
str PXR_BOOST_NAMESPACE::python::str::replace(T1 const & old,T2 const & new_) const
```

AST · строки 303–306

```
305 Возвращает base::replace(object(old),object(new_))
```

<a id="sym-769250"></a>

## PXR_BOOST_NAMESPACE::python::str::replace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 309 · function

```
str PXR_BOOST_NAMESPACE::python::str::replace(T1 const & old,T2 const & new_,T3 const & maxsplit) const
```

AST · строки 309–312

```
311 Возвращает base::replace(object(old),object(new_), object(maxsplit))
```

<a id="sym-769251"></a>

## PXR_BOOST_NAMESPACE::python::str::rfind

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 315 · function

```
long PXR_BOOST_NAMESPACE::python::str::rfind(T const & sub) const
```

AST · строки 315–318

```
317 Возвращает base::rfind(object(sub))
```

<a id="sym-769252"></a>

## PXR_BOOST_NAMESPACE::python::str::rfind

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 321 · function

```
long PXR_BOOST_NAMESPACE::python::str::rfind(T1 const & sub,T2 const & start) const
```

AST · строки 321–324

```
323 Возвращает base::rfind(object(sub), object(start))
```

<a id="sym-769253"></a>

## PXR_BOOST_NAMESPACE::python::str::rfind

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 327 · function

```
long PXR_BOOST_NAMESPACE::python::str::rfind(T1 const & sub,T2 const & start,T3 const & end) const
```

AST · строки 327–330

```
329 Возвращает base::rfind(object(sub), object(start), object(end))
```

<a id="sym-769254"></a>

## PXR_BOOST_NAMESPACE::python::str::rindex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 333 · function

```
long PXR_BOOST_NAMESPACE::python::str::rindex(T const & sub) const
```

AST · строки 333–336

```
335 Возвращает base::rindex(object(sub))
```

<a id="sym-769255"></a>

## PXR_BOOST_NAMESPACE::python::str::rindex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 339 · function

```
long PXR_BOOST_NAMESPACE::python::str::rindex(T1 const & sub,T2 const & start) const
```

AST · строки 339–342

```
341 Возвращает base::rindex(object(sub), object(start))
```

<a id="sym-769256"></a>

## PXR_BOOST_NAMESPACE::python::str::rindex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 345 · function

```
long PXR_BOOST_NAMESPACE::python::str::rindex(T1 const & sub,T2 const & start,T3 const & end) const
```

AST · строки 345–348

```
347 Возвращает base::rindex(object(sub), object(start), object(end))
```

<a id="sym-769257"></a>

## PXR_BOOST_NAMESPACE::python::str::rjust

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 351 · function

```
str PXR_BOOST_NAMESPACE::python::str::rjust(T const & width) const
```

AST · строки 351–354

```
353 Возвращает base::rjust(object(width))
```

<a id="sym-769258"></a>

## PXR_BOOST_NAMESPACE::python::str::split

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 356 · function

```
list PXR_BOOST_NAMESPACE::python::str::split() const
```

Возвращает результат base::split без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 356–356

```
356 Возвращает base::split()
```

<a id="sym-769259"></a>

## PXR_BOOST_NAMESPACE::python::str::split

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 359 · function

```
list PXR_BOOST_NAMESPACE::python::str::split(T const & sep) const
```

AST · строки 359–362

```
361 Возвращает base::split(object(sep))
```

<a id="sym-769260"></a>

## PXR_BOOST_NAMESPACE::python::str::split

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 365 · function

```
list PXR_BOOST_NAMESPACE::python::str::split(T1 const & sep,T2 const & maxsplit) const
```

AST · строки 365–368

```
367 Возвращает base::split(object(sep), object(maxsplit))
```

<a id="sym-769261"></a>

## PXR_BOOST_NAMESPACE::python::str::splitlines

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 370 · function

```
list PXR_BOOST_NAMESPACE::python::str::splitlines() const
```

Возвращает результат base::splitlines без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 370–370

```
370 Возвращает base::splitlines()
```

<a id="sym-769262"></a>

## PXR_BOOST_NAMESPACE::python::str::splitlines

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 373 · function

```
list PXR_BOOST_NAMESPACE::python::str::splitlines(T const & keepends) const
```

AST · строки 373–376

```
375 Возвращает base::splitlines(object(keepends))
```

<a id="sym-769263"></a>

## PXR_BOOST_NAMESPACE::python::str::startswith

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 379 · function

```
bool PXR_BOOST_NAMESPACE::python::str::startswith(T const & prefix) const
```

AST · строки 379–382

```
381 Возвращает base::startswith(object(prefix))
```

<a id="sym-769264"></a>

## PXR_BOOST_NAMESPACE::python::str::startswith

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 385 · function

```
bool PXR_BOOST_NAMESPACE::python::str::startswith(T1 const & prefix,T2 const & start) const
```

AST · строки 385–388

```
387 Возвращает base::startswith(object(prefix), object(start))
```

<a id="sym-769265"></a>

## PXR_BOOST_NAMESPACE::python::str::startswith

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 391 · function

```
bool PXR_BOOST_NAMESPACE::python::str::startswith(T1 const & prefix,T2 const & start,T3 const & end) const
```

AST · строки 391–394

```
393 Возвращает base::startswith(object(prefix), object(start), object(end))
```

<a id="sym-769266"></a>

## PXR_BOOST_NAMESPACE::python::str::translate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 397 · function

```
str PXR_BOOST_NAMESPACE::python::str::translate(T const & table) const
```

AST · строки 397–400

```
399 Возвращает base::translate(object(table))
```

<a id="sym-769267"></a>

## PXR_BOOST_NAMESPACE::python::str::translate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/str.hpp, строка 403 · function

```
str PXR_BOOST_NAMESPACE::python::str::translate(T1 const & table,T2 const & deletechars) const
```

AST · строки 403–406

```
405 Возвращает base::translate(object(table), object(deletechars))
```

<a id="sym-769268"></a>

## PXR_BOOST_NAMESPACE::python::container_utils::extend_container

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/container_utils.hpp, строка 28 · function

```
void PXR_BOOST_NAMESPACE::python::container_utils::extend_container(Container & container,object l)
```

AST · строки 28–59

```
30 Операция — typedef typename Container::value_type data_type;
33 Цикл — for (auto i = stl_input_iterator<object>(l), e = stl_input_iterator<object>(); i != e; ++i)
36   Объявляет — object elem(*i);
38   Объявляет — extract<data_type const&> x(elem);
40   Если (x.check())
42     Вызывает container.push_back(x())
44   Иначе
47     Объявляет — extract<data_type> x(elem);
48     Если (x.check())
50       Вызывает container.push_back(x())
52     Иначе
54       Вызывает PyErr_SetString(PyExc_TypeError, "Incompatible Data Type")
55       Вызывает throw_error_already_set()
```

<a id="sym-769269"></a>

## PXR_BOOST_NAMESPACE::python::detail::compare_proxy_index::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/detail/indexing_suite_detail.hpp, строка 42 · function

```
bool PXR_BOOST_NAMESPACE::python::detail::compare_proxy_index::operator ()(PyObject * prox,Index i) const
```

AST · строки 42–48

```
44 Операция — typedef typename Proxy::policies_type policies_type;
45 Объявляет — Proxy& proxy = extract<Proxy&>(prox)();
46 Возвращает policies_type:: compare_index(proxy.get_container(), proxy.get_index(), i)
```

<a id="sym-769270"></a>

## PXR_BOOST_NAMESPACE::python::detail::proxy_group::first_proxy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/detail/indexing_suite_detail.hpp, строка 71 · function

```
iterator PXR_BOOST_NAMESPACE::python::detail::proxy_group::first_proxy(index_type i)
```

AST · строки 71–77

```
74 Возвращает std::lower_bound( proxies.begin(), proxies.end(), i, compare_proxy_index<Proxy>())
```

<a id="sym-769271"></a>

## PXR_BOOST_NAMESPACE::python::detail::proxy_group::remove

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/detail/indexing_suite_detail.hpp, строка 80 · function

```
void PXR_BOOST_NAMESPACE::python::detail::proxy_group::remove(Proxy & proxy)
```

AST · строки 80–93

```
83 Цикл — for (iterator iter = first_proxy(proxy.get_index()); iter != proxies.end(); ++iter)
86   Если (&extract<Proxy&>(*iter)() == &proxy)
88     Вызывает proxies.erase(iter)
89     Выходит из ближайшего цикла или switch — break;
92 Операция — PXR_BOOST_PYTHON_INDEXING_CHECK_INVARIANT
```

<a id="sym-769272"></a>

## PXR_BOOST_NAMESPACE::python::detail::proxy_group::add

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/detail/indexing_suite_detail.hpp, строка 96 · function

```
void PXR_BOOST_NAMESPACE::python::detail::proxy_group::add(PyObject * prox)
```

AST · строки 96–103

```
98 Операция — PXR_BOOST_PYTHON_INDEXING_CHECK_INVARIANT
100 Вызывает proxies.insert( first_proxy(extract<Proxy&>(prox)().get_index()), prox)
102 Операция — PXR_BOOST_PYTHON_INDEXING_CHECK_INVARIANT
```

<a id="sym-769273"></a>

## PXR_BOOST_NAMESPACE::python::detail::proxy_group::erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/detail/indexing_suite_detail.hpp, строка 106 · function

```
void PXR_BOOST_NAMESPACE::python::detail::proxy_group::erase(index_type i,detail::mpl2::false_)
```

AST · строки 106–112

```
108 Операция — PXR_BOOST_PYTHON_INDEXING_CHECK_INVARIANT
110 Вызывает replace(i, i+1, 0)
111 Операция — PXR_BOOST_PYTHON_INDEXING_CHECK_INVARIANT
```

<a id="sym-769274"></a>

## PXR_BOOST_NAMESPACE::python::detail::proxy_group::erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/detail/indexing_suite_detail.hpp, строка 115 · function

```
void PXR_BOOST_NAMESPACE::python::detail::proxy_group::erase(index_type i,detail::mpl2::true_)
```

AST · строки 115–130

```
117 Операция — PXR_BOOST_PYTHON_INDEXING_CHECK_INVARIANT
120 Объявляет — iterator iter = first_proxy(i);
121 Объявляет — extract<Proxy&> p(*iter);
123 Если (iter != proxies.end() && p().get_index() == i)
125   Объявляет — extract<Proxy&> p(*iter);
126   Вызывает p().detach()
127   Вызывает proxies.erase(iter)
129 Операция — PXR_BOOST_PYTHON_INDEXING_CHECK_INVARIANT
```

<a id="sym-769275"></a>

## PXR_BOOST_NAMESPACE::python::detail::proxy_group::erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/detail/indexing_suite_detail.hpp, строка 133 · function

```
void PXR_BOOST_NAMESPACE::python::detail::proxy_group::erase(index_type from,index_type to)
```

AST · строки 133–141

```
137 Операция — PXR_BOOST_PYTHON_INDEXING_CHECK_INVARIANT
139 Вызывает replace(from, to, 0)
140 Операция — PXR_BOOST_PYTHON_INDEXING_CHECK_INVARIANT
```

<a id="sym-769276"></a>

## PXR_BOOST_NAMESPACE::python::detail::proxy_group::replace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/detail/indexing_suite_detail.hpp, строка 144 · function

```
void PXR_BOOST_NAMESPACE::python::detail::proxy_group::replace(index_type from,index_type to,typename std::vector<PyObject * >::size_type len)
```

AST · строки 144–190

```
151 Операция — PXR_BOOST_PYTHON_INDEXING_CHECK_INVARIANT
159 Объявляет — iterator left = first_proxy(from);
160 Объявляет — iterator right = proxies.end();
162 Цикл — for (iterator iter = left; iter != right; ++iter)
164   Если (extract<Proxy&>(*iter)().get_index() > to)
166     Записывает в right значение iter
167     Выходит из ближайшего цикла или switch — break;
169   Объявляет — extract<Proxy&> p(*iter);
170   Вызывает p().detach()
173 Объявляет — typename std::vector<PyObject*>::size_type offset = left-proxies.begin();
175 Вызывает proxies.erase(left, right)
176 Записывает в right значение proxies.begin()+offset
178 Цикл с условием — while (right != proxies.end())
180   Операция — typedef typename Proxy::container_type::difference_type difference_type;
181   Объявляет — extract<Proxy&> p(*right);
182   Вызывает p().set_index( extract<Proxy&>(*right)().get_index() - (difference_type(to) - from - len) )
187   Операция — ++right
189 Операция — PXR_BOOST_PYTHON_INDEXING_CHECK_INVARIANT
```

<a id="sym-769277"></a>

## PXR_BOOST_NAMESPACE::python::detail::proxy_group::find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/detail/indexing_suite_detail.hpp, строка 193 · function

```
PyObject * PXR_BOOST_NAMESPACE::python::detail::proxy_group::find(index_type i)
```

AST · строки 193–208

```
195 Операция — PXR_BOOST_PYTHON_INDEXING_CHECK_INVARIANT
199 Объявляет — iterator iter = first_proxy(i);
200 Если (iter != proxies.end() && extract<Proxy&>(*iter)().get_index() == i)
203   Операция — PXR_BOOST_PYTHON_INDEXING_CHECK_INVARIANT
204   Возвращает *iter
206 Операция — PXR_BOOST_PYTHON_INDEXING_CHECK_INVARIANT
207 Возвращает 0
```

<a id="sym-769278"></a>

## PXR_BOOST_NAMESPACE::python::detail::proxy_group::size

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/detail/indexing_suite_detail.hpp, строка 211 · function

```
std::vector<PyObject * >::size_type PXR_BOOST_NAMESPACE::python::detail::proxy_group::size() const
```

AST · строки 211–216

```
213 Операция — PXR_BOOST_PYTHON_INDEXING_CHECK_INVARIANT
215 Возвращает proxies.size()
```

<a id="sym-769279"></a>

## PXR_BOOST_NAMESPACE::python::detail::proxy_group::check_invariant

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/detail/indexing_suite_detail.hpp, строка 222 · function

```
void PXR_BOOST_NAMESPACE::python::detail::proxy_group::check_invariant() const
```

AST · строки 222–244

```
224 Цикл — for (const_iterator i = proxies.begin(); i != proxies.end(); ++i)
226   Если ((*i)->ob_refcnt <= 0)
228     Вызывает PyErr_SetString(PyExc_RuntimeError, "Invariant: Proxy vector in an inconsistent state")
230     Вызывает throw_error_already_set()
233   Если (i+1 != proxies.end())
235     Если (extract<Proxy&>(*(i+1))().get_index() == extract<Proxy&>(*(i))().get_index())
238       Вызывает PyErr_SetString(PyExc_RuntimeError, "Invariant: Proxy vector in an inconsistent state (duplicate proxy)")
240       Вызывает throw_error_already_set()
```

<a id="sym-769280"></a>

## PXR_BOOST_NAMESPACE::python::detail::proxy_links::remove

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/detail/indexing_suite_detail.hpp, строка 264 · function

```
void PXR_BOOST_NAMESPACE::python::detail::proxy_links::remove(Proxy & proxy)
```

AST · строки 264–274

```
267 Объявляет — typename links_t::iterator r = links.find(&proxy.get_container());
268 Если (r != links.end())
270   Вызывает r->second.remove(proxy)
271   Если (r->second.size() == 0)
272     Вызывает links.erase(r)
```

<a id="sym-769281"></a>

## PXR_BOOST_NAMESPACE::python::detail::proxy_links::add

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/detail/indexing_suite_detail.hpp, строка 277 · function

```
void PXR_BOOST_NAMESPACE::python::detail::proxy_links::add(PyObject * prox,Container & container)
```

AST · строки 277–281

```
280 Вызывает links[&container].add(prox)
```

<a id="sym-769282"></a>

## PXR_BOOST_NAMESPACE::python::detail::proxy_links::erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/detail/indexing_suite_detail.hpp, строка 284 · function

```
void PXR_BOOST_NAMESPACE::python::detail::proxy_links::erase(Container & container,index_type i,NoSlice no_slice)
```

AST · строки 284–294

```
287 Объявляет — typename links_t::iterator r = links.find(&container);
288 Если (r != links.end())
290   Вызывает r->second.erase(i, no_slice)
291   Если (r->second.size() == 0)
292     Вызывает links.erase(r)
```

<a id="sym-769283"></a>

## PXR_BOOST_NAMESPACE::python::detail::proxy_links::erase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/detail/indexing_suite_detail.hpp, строка 297 · function

```
void PXR_BOOST_NAMESPACE::python::detail::proxy_links::erase(Container & container,index_type from,index_type to)
```

AST · строки 297–307

```
300 Объявляет — typename links_t::iterator r = links.find(&container);
301 Если (r != links.end())
303   Вызывает r->second.erase(from, to)
304   Если (r->second.size() == 0)
305     Вызывает links.erase(r)
```

<a id="sym-769284"></a>

## PXR_BOOST_NAMESPACE::python::detail::proxy_links::replace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/detail/indexing_suite_detail.hpp, строка 310 · function

```
void PXR_BOOST_NAMESPACE::python::detail::proxy_links::replace(Container & container,index_type from,index_type to,index_type len)
```

AST · строки 310–328

```
321 Объявляет — typename links_t::iterator r = links.find(&container);
322 Если (r != links.end())
324   Вызывает r->second.replace(from, to, len)
325   Если (r->second.size() == 0)
326     Вызывает links.erase(r)
```

<a id="sym-769285"></a>

## PXR_BOOST_NAMESPACE::python::detail::proxy_links::find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/detail/indexing_suite_detail.hpp, строка 331 · function

```
PyObject * PXR_BOOST_NAMESPACE::python::detail::proxy_links::find(Container & container,index_type i)
```

AST · строки 331–340

```
336 Объявляет — typename links_t::iterator r = links.find(&container);
337 Если (r != links.end())
338   Возвращает r->second.find(i)
339 Возвращает 0
```

<a id="sym-769286"></a>

## PXR_BOOST_NAMESPACE::python::detail::container_element::container_element

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/detail/indexing_suite_detail.hpp, строка 370 · function

```
PXR_BOOST_NAMESPACE::python::detail::container_element::container_element(object container,Index index)
```

AST · строки 370–375

```
371 Инициализирует — : ptr() , container(container) , index(index)
374 Пустое тело функции.
```

<a id="sym-769287"></a>

## PXR_BOOST_NAMESPACE::python::detail::container_element::container_element

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/detail/indexing_suite_detail.hpp, строка 377 · function

```
PXR_BOOST_NAMESPACE::python::detail::container_element::container_element(container_element const & ce)
```

AST · строки 377–382

```
378 Инициализирует — : ptr(ce.ptr.get() == 0 ? 0 : new element_type(*ce.ptr.get())) , container(ce.container) , index(ce.index)
381 Пустое тело функции.
```

<a id="sym-769288"></a>

## PXR_BOOST_NAMESPACE::python::detail::container_element::~container_element

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/detail/indexing_suite_detail.hpp, строка 384 · function

```
PXR_BOOST_NAMESPACE::python::detail::container_element::~container_element()
```

AST · строки 384–388

```
386 Если (!is_detached())
387   Вызывает get_links().remove(*this)
```

<a id="sym-769289"></a>

## PXR_BOOST_NAMESPACE::python::detail::container_element::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/detail/indexing_suite_detail.hpp, строка 390 · function

```
element_type & PXR_BOOST_NAMESPACE::python::detail::container_element::operator *() const
```

Границы Ctags · строки 390–395

```
392 Если (is_detached())
393   Возвращает *ptr
394 Возвращает Policies::get_item(get_container(), index)
```

<a id="sym-769290"></a>

## PXR_BOOST_NAMESPACE::python::detail::container_element::get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/detail/indexing_suite_detail.hpp, строка 397 · function

```
element_type * PXR_BOOST_NAMESPACE::python::detail::container_element::get() const
```

AST · строки 397–402

```
399 Если (is_detached())
400   Возвращает ptr.get()
401 Возвращает &Policies::get_item(get_container(), index)
```

<a id="sym-769291"></a>

## PXR_BOOST_NAMESPACE::python::detail::container_element::detach

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/detail/indexing_suite_detail.hpp, строка 405 · function

```
void PXR_BOOST_NAMESPACE::python::detail::container_element::detach()
```

AST · строки 405–414

```
407 Если (!is_detached())
409   Вызывает ptr.reset( new element_type( Policies::get_item(get_container(), index)))
412   Записывает в container значение object()
```

<a id="sym-769292"></a>

## PXR_BOOST_NAMESPACE::python::detail::container_element::is_detached

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/detail/indexing_suite_detail.hpp, строка 417 · function

```
bool PXR_BOOST_NAMESPACE::python::detail::container_element::is_detached() const
```

AST · строки 417–420

```
419 Возвращает ptr.get() != 0
```

<a id="sym-769293"></a>

## PXR_BOOST_NAMESPACE::python::detail::container_element::get_container

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/detail/indexing_suite_detail.hpp, строка 423 · function

```
Container & PXR_BOOST_NAMESPACE::python::detail::container_element::get_container() const
```

AST · строки 423–426

```
425 Возвращает extract<Container&>(container)()
```

<a id="sym-769294"></a>

## PXR_BOOST_NAMESPACE::python::detail::container_element::get_index

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/detail/indexing_suite_detail.hpp, строка 429 · function

```
Index PXR_BOOST_NAMESPACE::python::detail::container_element::get_index() const
```

AST · строки 429–432

```
431 Возвращает index
```

<a id="sym-769295"></a>

## PXR_BOOST_NAMESPACE::python::detail::container_element::set_index

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/detail/indexing_suite_detail.hpp, строка 435 · function

```
void PXR_BOOST_NAMESPACE::python::detail::container_element::set_index(Index i)
```

Выполняет присваивание index из i. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 435–438

```
437 Записывает в index значение i
```

<a id="sym-769296"></a>

## PXR_BOOST_NAMESPACE::python::detail::container_element::get_links

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/detail/indexing_suite_detail.hpp, строка 441 · function

```
proxy_links<self_t,Container> & PXR_BOOST_NAMESPACE::python::detail::container_element::get_links()
```

AST · строки 441–449

```
447 Объявляет — static proxy_links<self_t, Container> links;
448 Возвращает links
```

<a id="sym-769297"></a>

## PXR_BOOST_NAMESPACE::python::detail::container_element::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/detail/indexing_suite_detail.hpp, строка 453 · prototype

```
container_element & PXR_BOOST_NAMESPACE::python::detail::container_element::operator =(container_element const & ce)
```

Реализация для этой записи пока не установлена.

<a id="sym-769298"></a>

## PXR_BOOST_NAMESPACE::python::detail::no_proxy_helper::register_container_element

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/detail/indexing_suite_detail.hpp, строка 469 · function

```
void PXR_BOOST_NAMESPACE::python::detail::no_proxy_helper::register_container_element()
```

AST · строки 469–471

```
470 Пустое тело функции.
```

<a id="sym-769299"></a>

## PXR_BOOST_NAMESPACE::python::detail::no_proxy_helper::base_get_item_helper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/detail/indexing_suite_detail.hpp, строка 475 · function

```
object PXR_BOOST_NAMESPACE::python::detail::no_proxy_helper::base_get_item_helper(DataType const & p,detail::true_)
```

AST · строки 475–478

```
477 Возвращает object(ptr(p))
```

<a id="sym-769300"></a>

## PXR_BOOST_NAMESPACE::python::detail::no_proxy_helper::base_get_item_helper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/detail/indexing_suite_detail.hpp, строка 482 · function

```
object PXR_BOOST_NAMESPACE::python::detail::no_proxy_helper::base_get_item_helper(DataType const & x,detail::false_)
```

Возвращает результат object с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 482–485

```
484 Возвращает object(x)
```

<a id="sym-769301"></a>

## PXR_BOOST_NAMESPACE::python::detail::no_proxy_helper::base_get_item_

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/detail/indexing_suite_detail.hpp, строка 488 · function

```
object PXR_BOOST_NAMESPACE::python::detail::no_proxy_helper::base_get_item_(back_reference<Container &> const & container,PyObject * i)
```

AST · строки 488–496

```
490 Возвращает base_get_item_helper( DerivedPolicies::get_item( container.get(), DerivedPolicies:: convert_index(container.get(), i)) , is_pointer<typename Container::value_type>() )
```

<a id="sym-769302"></a>

## PXR_BOOST_NAMESPACE::python::detail::no_proxy_helper::base_replace_indexes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/detail/indexing_suite_detail.hpp, строка 499 · function

```
void PXR_BOOST_NAMESPACE::python::detail::no_proxy_helper::base_replace_indexes(Container &,Index,Index,Index)
```

AST · строки 499–503

```
502 Пустое тело функции.
```

<a id="sym-769303"></a>

## PXR_BOOST_NAMESPACE::python::detail::no_proxy_helper::base_erase_index

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/detail/indexing_suite_detail.hpp, строка 507 · function

```
void PXR_BOOST_NAMESPACE::python::detail::no_proxy_helper::base_erase_index(Container &,Index,NoSlice)
```

AST · строки 507–510

```
509 Пустое тело функции.
```

<a id="sym-769304"></a>

## PXR_BOOST_NAMESPACE::python::detail::no_proxy_helper::base_erase_indexes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/detail/indexing_suite_detail.hpp, строка 513 · function

```
void PXR_BOOST_NAMESPACE::python::detail::no_proxy_helper::base_erase_indexes(Container &,Index,Index)
```

AST · строки 513–515

```
514 Пустое тело функции.
```

<a id="sym-769305"></a>

## PXR_BOOST_NAMESPACE::python::detail::proxy_helper::register_container_element

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/detail/indexing_suite_detail.hpp, строка 527 · function

```
void PXR_BOOST_NAMESPACE::python::detail::proxy_helper::register_container_element()
```

AST · строки 527–530

```
529 Вызывает register_ptr_to_python<ContainerElement>()
```

<a id="sym-769306"></a>

## PXR_BOOST_NAMESPACE::python::detail::proxy_helper::base_get_item_

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/detail/indexing_suite_detail.hpp, строка 533 · function

```
object PXR_BOOST_NAMESPACE::python::detail::proxy_helper::base_get_item_(back_reference<Container &> const & container,PyObject * i)
```

AST · строки 533–551

```
536 Объявляет — Index idx = DerivedPolicies::convert_index(container.get(), i);
538 Если (PyObject* shared = ContainerElement::get_links().find(container.get(), idx))
541   Объявляет — handle<> h(python::borrowed(shared));
542   Возвращает object(h)
544 Иначе
546   Объявляет — object prox(ContainerElement(container.source(), idx));
547   Вызывает ContainerElement:: get_links().add(prox.ptr(), container.get())
549   Возвращает prox
```

<a id="sym-769307"></a>

## PXR_BOOST_NAMESPACE::python::detail::proxy_helper::base_replace_indexes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/detail/indexing_suite_detail.hpp, строка 554 · function

```
void PXR_BOOST_NAMESPACE::python::detail::proxy_helper::base_replace_indexes(Container & container,Index from,Index to,Index n)
```

AST · строки 554–559

```
558 Вызывает ContainerElement::get_links().replace(container, from, to, n)
```

<a id="sym-769308"></a>

## PXR_BOOST_NAMESPACE::python::detail::proxy_helper::base_erase_index

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/detail/indexing_suite_detail.hpp, строка 563 · function

```
void PXR_BOOST_NAMESPACE::python::detail::proxy_helper::base_erase_index(Container & container,Index i,NoSlice no_slice)
```

AST · строки 563–567

```
566 Вызывает ContainerElement::get_links().erase(container, i, no_slice)
```

<a id="sym-769309"></a>

## PXR_BOOST_NAMESPACE::python::detail::proxy_helper::base_erase_indexes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/detail/indexing_suite_detail.hpp, строка 570 · function

```
void PXR_BOOST_NAMESPACE::python::detail::proxy_helper::base_erase_indexes(Container & container,Index from,Index to)
```

AST · строки 570–574

```
573 Вызывает ContainerElement::get_links().erase(container, from, to)
```

<a id="sym-769310"></a>

## PXR_BOOST_NAMESPACE::python::detail::slice_helper::base_get_slice

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/detail/indexing_suite_detail.hpp, строка 587 · function

```
object PXR_BOOST_NAMESPACE::python::detail::slice_helper::base_get_slice(Container & container,PySliceObject * slice)
```

AST · строки 587–592

```
589 Объявляет — Index from, to;
590 Вызывает base_get_slice_data(container, slice, from, to)
591 Возвращает DerivedPolicies::get_slice(container, from, to)
```

<a id="sym-769311"></a>

## PXR_BOOST_NAMESPACE::python::detail::slice_helper::base_get_slice_data

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/detail/indexing_suite_detail.hpp, строка 595 · function

```
void PXR_BOOST_NAMESPACE::python::detail::slice_helper::base_get_slice_data(Container & container,PySliceObject * slice,Index & from_,Index & to_)
```

AST · строки 595–633

```
598 Если (Py_None != slice->step)
599   Вызывает PyErr_SetString( PyExc_IndexError, "slice step size not supported.")
600   Вызывает throw_error_already_set()
603 Объявляет — Index min_index = DerivedPolicies::get_min_index(container);
604 Объявляет — Index max_index = DerivedPolicies::get_max_index(container);
606 Если (Py_None == slice->start)
607   Записывает в from_ значение min_index
609 Иначе
610   Объявляет — long from = extract<long>( slice->start);
611   Если (from < 0)
612     Обновляет from операцией += с max_index
613   Если (from < 0)
614     Записывает в from значение 0
615   Записывает в from_ значение integer_cast<Index>(from)
616   Если (from_ > max_index)
617     Записывает в from_ значение max_index
620 Если (Py_None == slice->stop)
621   Записывает в to_ значение max_index
623 Иначе
624   Объявляет — long to = extract<long>( slice->stop);
625   Если (to < 0)
626     Обновляет to операцией += с max_index
627   Если (to < 0)
628     Записывает в to значение 0
629   Записывает в to_ значение integer_cast<Index>(to)
630   Если (to_ > max_index)
631     Записывает в to_ значение max_index
```

<a id="sym-769312"></a>

## PXR_BOOST_NAMESPACE::python::detail::slice_helper::base_set_slice

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/detail/indexing_suite_detail.hpp, строка 636 · function

```
void PXR_BOOST_NAMESPACE::python::detail::slice_helper::base_set_slice(Container & container,PySliceObject * slice,PyObject * v)
```

AST · строки 636–696

```
638 Объявляет — Index from, to;
639 Вызывает base_get_slice_data(container, slice, from, to)
641 Объявляет — extract<Data&> elem(v);
643 Если (elem.check())
645   Вызывает ProxyHandler::base_replace_indexes(container, from, to, 1)
646   Вызывает DerivedPolicies::set_slice(container, from, to, elem())
648 Иначе
651   Объявляет — extract<Data> elem(v);
652   Если (elem.check())
654     Вызывает ProxyHandler::base_replace_indexes(container, from, to, 1)
655     Вызывает DerivedPolicies::set_slice(container, from, to, elem())
657   Иначе
660     Объявляет — handle<> l_(python::borrowed(v));
661     Объявляет — object l(l_);
663     Объявляет — std::vector<Data> temp;
664     Цикл — for (int i = 0; i < l.attr("__len__")(); i++)
666       Объявляет — object elem(l[i]);
667       Объявляет — extract<Data const&> x(elem);
669       Если (x.check())
671         Вызывает temp.push_back(x())
673       Иначе
676         Объявляет — extract<Data> x(elem);
677         Если (x.check())
679           Вызывает temp.push_back(x())
681         Иначе
683           Вызывает PyErr_SetString(PyExc_TypeError, "Invalid sequence element")
685           Вызывает throw_error_already_set()
690     Вызывает ProxyHandler::base_replace_indexes(container, from, to, temp.end()-temp.begin())
692     Вызывает DerivedPolicies::set_slice(container, from, to, temp.begin(), temp.end())
```

<a id="sym-769313"></a>

## PXR_BOOST_NAMESPACE::python::detail::slice_helper::base_delete_slice

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/detail/indexing_suite_detail.hpp, строка 699 · function

```
void PXR_BOOST_NAMESPACE::python::detail::slice_helper::base_delete_slice(Container & container,PySliceObject * slice)
```

AST · строки 699–705

```
701 Объявляет — Index from, to;
702 Вызывает base_get_slice_data(container, slice, from, to)
703 Вызывает ProxyHandler::base_erase_indexes(container, from, to)
704 Вызывает DerivedPolicies::delete_slice(container, from, to)
```

<a id="sym-769314"></a>

## PXR_BOOST_NAMESPACE::python::detail::no_slice_helper::slicing_not_suported

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/detail/indexing_suite_detail.hpp, строка 718 · function

```
void PXR_BOOST_NAMESPACE::python::detail::no_slice_helper::slicing_not_suported()
```

AST · строки 718–722

```
720 Вызывает PyErr_SetString(PyExc_RuntimeError, "Slicing not supported")
721 Вызывает throw_error_already_set()
```

<a id="sym-769315"></a>

## PXR_BOOST_NAMESPACE::python::detail::no_slice_helper::base_get_slice

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/detail/indexing_suite_detail.hpp, строка 725 · function

```
object PXR_BOOST_NAMESPACE::python::detail::no_slice_helper::base_get_slice(Container &,PySliceObject *)
```

AST · строки 725–729

```
727 Вызывает slicing_not_suported()
728 Возвращает object()
```

<a id="sym-769316"></a>

## PXR_BOOST_NAMESPACE::python::detail::no_slice_helper::base_set_slice

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/detail/indexing_suite_detail.hpp, строка 732 · function

```
void PXR_BOOST_NAMESPACE::python::detail::no_slice_helper::base_set_slice(Container &,PySliceObject *,PyObject *)
```

Передаёт управление slicing_not_suported без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 732–735

```
734 Вызывает slicing_not_suported()
```

<a id="sym-769317"></a>

## PXR_BOOST_NAMESPACE::python::detail::no_slice_helper::base_delete_slice

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/detail/indexing_suite_detail.hpp, строка 738 · function

```
void PXR_BOOST_NAMESPACE::python::detail::no_slice_helper::base_delete_slice(Container &,PySliceObject *)
```

Передаёт управление slicing_not_suported без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 738–741

```
740 Вызывает slicing_not_suported()
```

<a id="sym-769318"></a>

## PXR_BOOST_NAMESPACE::python::detail::get_pointer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/detail/indexing_suite_detail.hpp, строка 746 · function

```
Policies::data_type * PXR_BOOST_NAMESPACE::python::detail::get_pointer(python::detail::container_element<Container,Index,Policies> const & p)
```

Возвращает результат p.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 746–751

```
750 Возвращает p.get()
```

<a id="sym-769319"></a>

## PXR_BOOST_NAMESPACE::python::indexing_suite::visit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/indexing_suite.hpp, строка 183 · function

```
void PXR_BOOST_NAMESPACE::python::indexing_suite::visit(Class & cl) const
```

AST · строки 183–198

```
186 Вызывает proxy_handler::register_container_element()
188 Вызывает cl .def("__len__", base_size) .def("__setitem__", &base_set_item) .def("__delitem__", &base_delete_item) .def("__getitem__", &base_get_item) .def("__contains__", &base_contains) .def("__iter__", def_iterator())
197 Вызывает DerivedPolicies::extension_def(cl)
```

<a id="sym-769320"></a>

## PXR_BOOST_NAMESPACE::python::indexing_suite::extension_def

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/indexing_suite.hpp, строка 202 · function

```
void PXR_BOOST_NAMESPACE::python::indexing_suite::extension_def(Class & cl)
```

AST · строки 202–206

```
203 Пустое тело функции.
```

<a id="sym-769321"></a>

## PXR_BOOST_NAMESPACE::python::indexing_suite::base_get_item

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/indexing_suite.hpp, строка 211 · function

```
object PXR_BOOST_NAMESPACE::python::indexing_suite::base_get_item(back_reference<Container &> container,PyObject * i)
```

AST · строки 211–218

```
213 Если (PySlice_Check(i))
214   Возвращает slice_handler::base_get_slice( container.get(), static_cast<PySliceObject*>(static_cast<void*>(i)))
217 Возвращает proxy_handler::base_get_item_(container, i)
```

<a id="sym-769322"></a>

## PXR_BOOST_NAMESPACE::python::indexing_suite::base_set_item

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/indexing_suite.hpp, строка 221 · function

```
void PXR_BOOST_NAMESPACE::python::indexing_suite::base_set_item(Container & container,PyObject * i,PyObject * v)
```

AST · строки 221–257

```
223 Если (PySlice_Check(i))
225   Вызывает slice_handler::base_set_slice(container, static_cast<PySliceObject*>(static_cast<void*>(i)), v)
228 Иначе
230   Объявляет — extract<Data&> elem(v);
232   Если (elem.check())
234     Вызывает DerivedPolicies:: set_item(container, DerivedPolicies:: convert_index(container, i), elem())
239   Иначе
242     Объявляет — extract<Data> elem(v);
243     Если (elem.check())
245       Вызывает DerivedPolicies:: set_item(container, DerivedPolicies:: convert_index(container, i), elem())
250     Иначе
252       Вызывает PyErr_SetString(PyExc_TypeError, "Invalid assignment")
253       Вызывает throw_error_already_set()
```

<a id="sym-769323"></a>

## PXR_BOOST_NAMESPACE::python::indexing_suite::base_delete_item

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/indexing_suite.hpp, строка 260 · function

```
void PXR_BOOST_NAMESPACE::python::indexing_suite::base_delete_item(Container & container,PyObject * i)
```

AST · строки 260–272

```
262 Если (PySlice_Check(i))
264   Вызывает slice_handler::base_delete_slice( container, static_cast<PySliceObject*>(static_cast<void*>(i)))
266   Завершает вызов без значения
269 Объявляет — Index index = DerivedPolicies::convert_index(container, i);
270 Вызывает proxy_handler::base_erase_index(container, index, detail::mpl2::bool_<NoSlice>())
271 Вызывает DerivedPolicies::delete_item(container, index)
```

<a id="sym-769324"></a>

## PXR_BOOST_NAMESPACE::python::indexing_suite::base_size

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/indexing_suite.hpp, строка 275 · function

```
size_t PXR_BOOST_NAMESPACE::python::indexing_suite::base_size(Container & container)
```

Возвращает результат DerivedPolicies::size с аргументами container. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 275–278

```
277 Возвращает DerivedPolicies::size(container)
```

<a id="sym-769325"></a>

## PXR_BOOST_NAMESPACE::python::indexing_suite::base_contains

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/indexing_suite.hpp, строка 281 · function

```
bool PXR_BOOST_NAMESPACE::python::indexing_suite::base_contains(Container & container,PyObject * key)
```

AST · строки 281–298

```
283 Объявляет — extract<Key const&> x(key);
285 Если (x.check())
287   Возвращает DerivedPolicies::contains(container, x())
289 Иначе
292   Объявляет — extract<Key> x(key);
293   Если (x.check())
294     Возвращает DerivedPolicies::contains(container, x())
295   Иначе
296     Возвращает false
```

<a id="sym-769326"></a>

## PXR_BOOST_NAMESPACE::python::map_indexing_suite::extension_def

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/map_indexing_suite.hpp, строка 79 · function

```
void PXR_BOOST_NAMESPACE::python::map_indexing_suite::extension_def(Class & cl)
```

AST · строки 79–100

```
82 Объявляет — std::string elem_name = "map_indexing_suite_";
83 Объявляет — object class_name(cl.attr("__name__"));
84 Объявляет — extract<std::string> class_name_extractor(class_name);
85 Обновляет elem_name операцией += с class_name_extractor()
86 Обновляет elem_name операцией += с "_entry"
89 Операция — typedef typename detail::mpl2::if_< detail::mpl2::and_<std::is_class<data_type>, detail::mpl2::bool_<!NoProxy> > , return_internal_reference<> , default_call_policies >::type get_data_return_policy;
95 Вызывает class_<value_type>(elem_name.c_str()) .def("__repr__", &DerivedPolicies::print_elem) .def("data", &DerivedPolicies::get_data, get_data_return_policy()) .def("key", &DerivedPolicies::get_key)
```

<a id="sym-769327"></a>

## PXR_BOOST_NAMESPACE::python::map_indexing_suite::print_elem

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/map_indexing_suite.hpp, строка 103 · function

```
object PXR_BOOST_NAMESPACE::python::map_indexing_suite::print_elem(typename Container::value_type const & e)
```

AST · строки 103–106

```
105 Возвращает "(%s, %s)" % python::make_tuple(e.first, e.second)
```

<a id="sym-769328"></a>

## PXR_BOOST_NAMESPACE::python::map_indexing_suite::get_data

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/map_indexing_suite.hpp, строка 114 · function

```
PXR_BOOST_NAMESPACE::python::map_indexing_suite::get_data(typename Container::value_type & e)
```

AST · строки 114–117

```
116 Возвращает e.second
```

<a id="sym-769329"></a>

## PXR_BOOST_NAMESPACE::python::map_indexing_suite::get_key

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/map_indexing_suite.hpp, строка 120 · function

```
Container::key_type PXR_BOOST_NAMESPACE::python::map_indexing_suite::get_key(typename Container::value_type & e)
```

AST · строки 120–123

```
122 Возвращает e.first
```

<a id="sym-769330"></a>

## PXR_BOOST_NAMESPACE::python::map_indexing_suite::get_item

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/map_indexing_suite.hpp, строка 126 · function

```
data_type & PXR_BOOST_NAMESPACE::python::map_indexing_suite::get_item(Container & container,index_type i_)
```

AST · строки 126–135

```
128 Объявляет — typename Container::iterator i = container.find(i_);
129 Если (i == container.end())
131   Вызывает PyErr_SetString(PyExc_KeyError, "Invalid key")
132   Вызывает throw_error_already_set()
134 Возвращает i->second
```

<a id="sym-769331"></a>

## PXR_BOOST_NAMESPACE::python::map_indexing_suite::set_item

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/map_indexing_suite.hpp, строка 138 · function

```
void PXR_BOOST_NAMESPACE::python::map_indexing_suite::set_item(Container & container,index_type i,data_type const & v)
```

AST · строки 138–141

```
140 Записывает в container[i] значение v
```

<a id="sym-769332"></a>

## PXR_BOOST_NAMESPACE::python::map_indexing_suite::delete_item

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/map_indexing_suite.hpp, строка 144 · function

```
void PXR_BOOST_NAMESPACE::python::map_indexing_suite::delete_item(Container & container,index_type i)
```

Передаёт управление container.erase с аргументами i. Сам вызов записан как отдельная инструкция.

AST · строки 144–147

```
146 Вызывает container.erase(i)
```

<a id="sym-769333"></a>

## PXR_BOOST_NAMESPACE::python::map_indexing_suite::size

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/map_indexing_suite.hpp, строка 150 · function

```
size_t PXR_BOOST_NAMESPACE::python::map_indexing_suite::size(Container & container)
```

Возвращает результат container.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–153

```
152 Возвращает container.size()
```

<a id="sym-769334"></a>

## PXR_BOOST_NAMESPACE::python::map_indexing_suite::contains

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/map_indexing_suite.hpp, строка 156 · function

```
bool PXR_BOOST_NAMESPACE::python::map_indexing_suite::contains(Container & container,key_type const & key)
```

AST · строки 156–159

```
158 Возвращает container.find(key) != container.end()
```

<a id="sym-769335"></a>

## PXR_BOOST_NAMESPACE::python::map_indexing_suite::compare_index

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/map_indexing_suite.hpp, строка 162 · function

```
bool PXR_BOOST_NAMESPACE::python::map_indexing_suite::compare_index(Container & container,index_type a,index_type b)
```

AST · строки 162–165

```
164 Возвращает container.key_comp()(a, b)
```

<a id="sym-769336"></a>

## PXR_BOOST_NAMESPACE::python::map_indexing_suite::convert_index

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/map_indexing_suite.hpp, строка 168 · function

```
index_type PXR_BOOST_NAMESPACE::python::map_indexing_suite::convert_index(Container &,PyObject * i_)
```

AST · строки 168–185

```
170 Объявляет — extract<key_type const&> i(i_);
171 Если (i.check())
173   Возвращает i()
175 Иначе
177   Объявляет — extract<key_type> i(i_);
178   Если (i.check())
179     Возвращает i()
182 Вызывает PyErr_SetString(PyExc_TypeError, "Invalid index type")
183 Вызывает throw_error_already_set()
184 Возвращает index_type()
```

<a id="sym-769337"></a>

## PXR_BOOST_NAMESPACE::python::vector_indexing_suite::extension_def

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/vector_indexing_suite.hpp, строка 69 · function

```
void PXR_BOOST_NAMESPACE::python::vector_indexing_suite::extension_def(Class & cl)
```

AST · строки 69–75

```
71 Вызывает cl .def("append", &base_append) .def("extend", &base_extend)
```

<a id="sym-769338"></a>

## PXR_BOOST_NAMESPACE::python::vector_indexing_suite::get_item

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/vector_indexing_suite.hpp, строка 83 · function

```
detail::mpl2::if_<std::is_class<data_type>,data_type &,data_type>::type PXR_BOOST_NAMESPACE::python::vector_indexing_suite::get_item(Container & container,index_type i)
```

Возвращает результат индексирования container значением i. Проверка допустимости индекса внутри оператора [] зависит от типа container.

AST · строки 83–86

```
85 Возвращает container[i]
```

<a id="sym-769339"></a>

## PXR_BOOST_NAMESPACE::python::vector_indexing_suite::get_slice

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/vector_indexing_suite.hpp, строка 89 · function

```
object PXR_BOOST_NAMESPACE::python::vector_indexing_suite::get_slice(Container & container,index_type from,index_type to)
```

AST · строки 89–94

```
91 Если (from > to)
92   Возвращает object(Container())
93 Возвращает object(Container(container.begin()+from, container.begin()+to))
```

<a id="sym-769340"></a>

## PXR_BOOST_NAMESPACE::python::vector_indexing_suite::set_item

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/vector_indexing_suite.hpp, строка 97 · function

```
void PXR_BOOST_NAMESPACE::python::vector_indexing_suite::set_item(Container & container,index_type i,data_type const & v)
```

AST · строки 97–100

```
99 Записывает в container[i] значение v
```

<a id="sym-769341"></a>

## PXR_BOOST_NAMESPACE::python::vector_indexing_suite::set_slice

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/vector_indexing_suite.hpp, строка 103 · function

```
void PXR_BOOST_NAMESPACE::python::vector_indexing_suite::set_slice(Container & container,index_type from,index_type to,data_type const & v)
```

AST · строки 103–113

```
106 Если (from > to)
107   Завершает вызов без значения
109 Иначе
110   Вызывает container.erase(container.begin()+from, container.begin()+to)
111   Вызывает container.insert(container.begin()+from, v)
```

<a id="sym-769342"></a>

## PXR_BOOST_NAMESPACE::python::vector_indexing_suite::set_slice

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/vector_indexing_suite.hpp, строка 117 · function

```
void PXR_BOOST_NAMESPACE::python::vector_indexing_suite::set_slice(Container & container,index_type from,index_type to,Iter first,Iter last)
```

AST · строки 117–127

```
120 Если (from > to)
121   Вызывает container.insert(container.begin()+from, first, last)
123 Иначе
124   Вызывает container.erase(container.begin()+from, container.begin()+to)
125   Вызывает container.insert(container.begin()+from, first, last)
```

<a id="sym-769343"></a>

## PXR_BOOST_NAMESPACE::python::vector_indexing_suite::delete_item

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/vector_indexing_suite.hpp, строка 130 · function

```
void PXR_BOOST_NAMESPACE::python::vector_indexing_suite::delete_item(Container & container,index_type i)
```

AST · строки 130–133

```
132 Вызывает container.erase(container.begin()+i)
```

<a id="sym-769344"></a>

## PXR_BOOST_NAMESPACE::python::vector_indexing_suite::delete_slice

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/vector_indexing_suite.hpp, строка 136 · function

```
void PXR_BOOST_NAMESPACE::python::vector_indexing_suite::delete_slice(Container & container,index_type from,index_type to)
```

AST · строки 136–143

```
138 Если (from > to)
140   Завершает вызов без значения
142 Вызывает container.erase(container.begin()+from, container.begin()+to)
```

<a id="sym-769345"></a>

## PXR_BOOST_NAMESPACE::python::vector_indexing_suite::size

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/vector_indexing_suite.hpp, строка 146 · function

```
size_t PXR_BOOST_NAMESPACE::python::vector_indexing_suite::size(Container & container)
```

Возвращает результат container.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–149

```
148 Возвращает container.size()
```

<a id="sym-769346"></a>

## PXR_BOOST_NAMESPACE::python::vector_indexing_suite::contains

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/vector_indexing_suite.hpp, строка 152 · function

```
bool PXR_BOOST_NAMESPACE::python::vector_indexing_suite::contains(Container & container,key_type const & key)
```

AST · строки 152–156

```
154 Возвращает std::find(container.begin(), container.end(), key) != container.end()
```

<a id="sym-769347"></a>

## PXR_BOOST_NAMESPACE::python::vector_indexing_suite::get_min_index

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/vector_indexing_suite.hpp, строка 159 · function

```
index_type PXR_BOOST_NAMESPACE::python::vector_indexing_suite::get_min_index(Container &)
```

AST · строки 159–162

```
161 Возвращает 0
```

<a id="sym-769348"></a>

## PXR_BOOST_NAMESPACE::python::vector_indexing_suite::get_max_index

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/vector_indexing_suite.hpp, строка 165 · function

```
index_type PXR_BOOST_NAMESPACE::python::vector_indexing_suite::get_max_index(Container & container)
```

Возвращает результат container.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–168

```
167 Возвращает container.size()
```

<a id="sym-769349"></a>

## PXR_BOOST_NAMESPACE::python::vector_indexing_suite::compare_index

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/vector_indexing_suite.hpp, строка 171 · function

```
bool PXR_BOOST_NAMESPACE::python::vector_indexing_suite::compare_index(Container &,index_type a,index_type b)
```

Результат определяет оператор < для левого операнда a и правого операнда b.

AST · строки 171–174

```
173 Возвращает a < b
```

<a id="sym-769350"></a>

## PXR_BOOST_NAMESPACE::python::vector_indexing_suite::convert_index

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/vector_indexing_suite.hpp, строка 177 · function

```
index_type PXR_BOOST_NAMESPACE::python::vector_indexing_suite::convert_index(Container & container,PyObject * i_)
```

AST · строки 177–196

```
179 Объявляет — extract<long> i(i_);
180 Если (i.check())
182   Объявляет — long index = i();
183   Если (index < 0)
184     Обновляет index операцией += с DerivedPolicies::size(container)
185   Если (index >= long(container.size()) || index < 0)
187     Вызывает PyErr_SetString(PyExc_IndexError, "Index out of range")
188     Вызывает throw_error_already_set()
190   Возвращает index
193 Вызывает PyErr_SetString(PyExc_TypeError, "Invalid index type")
194 Вызывает throw_error_already_set()
195 Возвращает index_type()
```

<a id="sym-769351"></a>

## PXR_BOOST_NAMESPACE::python::vector_indexing_suite::append

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/vector_indexing_suite.hpp, строка 199 · function

```
void PXR_BOOST_NAMESPACE::python::vector_indexing_suite::append(Container & container,data_type const & v)
```

Передаёт управление container.push_back с аргументами v. Сам вызов записан как отдельная инструкция.

AST · строки 199–202

```
201 Вызывает container.push_back(v)
```

<a id="sym-769352"></a>

## PXR_BOOST_NAMESPACE::python::vector_indexing_suite::extend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/vector_indexing_suite.hpp, строка 206 · function

```
void PXR_BOOST_NAMESPACE::python::vector_indexing_suite::extend(Container & container,Iter first,Iter last)
```

AST · строки 206–209

```
208 Вызывает container.insert(container.end(), first, last)
```

<a id="sym-769353"></a>

## PXR_BOOST_NAMESPACE::python::vector_indexing_suite::base_append

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/vector_indexing_suite.hpp, строка 214 · function

```
void PXR_BOOST_NAMESPACE::python::vector_indexing_suite::base_append(Container & container,object v)
```

AST · строки 214–237

```
216 Объявляет — extract<data_type&> elem(v);
218 Если (elem.check())
220   Вызывает DerivedPolicies::append(container, elem())
222 Иначе
225   Объявляет — extract<data_type> elem(v);
226   Если (elem.check())
228     Вызывает DerivedPolicies::append(container, elem())
230   Иначе
232     Вызывает PyErr_SetString(PyExc_TypeError, "Attempting to append an invalid type")
234     Вызывает throw_error_already_set()
```

<a id="sym-769354"></a>

## PXR_BOOST_NAMESPACE::python::vector_indexing_suite::base_extend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/suite/indexing/vector_indexing_suite.hpp, строка 240 · function

```
void PXR_BOOST_NAMESPACE::python::vector_indexing_suite::base_extend(Container & container,object v)
```

AST · строки 240–245

```
242 Объявляет — std::vector<data_type> temp;
243 Вызывает container_utils::extend_container(temp, v)
244 Вызывает DerivedPolicies::extend(container, temp.begin(), temp.end())
```

<a id="sym-769355"></a>

## PXR_BOOST_NAMESPACE::python::to_python_converter::get_pytype_1

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/to_python_converter.hpp, строка 62 · function

```
PyTypeObject const * PXR_BOOST_NAMESPACE::python::to_python_converter::get_pytype_1(PXR_BOOST_NAMESPACE::python::detail::mpl2::true_ *)
```

Возвращает результат Conversion::get_pytype без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает Conversion::get_pytype()
```

<a id="sym-769356"></a>

## PXR_BOOST_NAMESPACE::python::to_python_converter::get_pytype_1

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/to_python_converter.hpp, строка 67 · function

```
PyTypeObject const * PXR_BOOST_NAMESPACE::python::to_python_converter::get_pytype_1(PXR_BOOST_NAMESPACE::python::detail::mpl2::false_ *)
```

AST · строки 67–70

```
69 Возвращает 0
```

<a id="sym-769357"></a>

## PXR_BOOST_NAMESPACE::python::to_python_converter::get_pytype_impl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/to_python_converter.hpp, строка 71 · function

```
PyTypeObject const * PXR_BOOST_NAMESPACE::python::to_python_converter::get_pytype_impl()
```

AST · строки 71–74

```
73 Возвращает get_pytype_1((HasGetPytype*)0)
```

<a id="sym-769358"></a>

## PXR_BOOST_NAMESPACE::python::to_python_converter::to_python_converter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/to_python_converter.hpp, строка 77 · prototype

```
PXR_BOOST_NAMESPACE::python::to_python_converter::to_python_converter()
```

[Разбор связанной реализации](symbols-0770.md#sym-769359)

<a id="sym-769359"></a>

## PXR_BOOST_NAMESPACE::python::to_python_converter::to_python_converter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/to_python_converter.hpp, строка 85 · function

```
PXR_BOOST_NAMESPACE::python::to_python_converter::to_python_converter()
```

AST с фрагментами · строки 85–98

```
87 Операция — typedef converter::as_to_python_function< T, Conversion > normalized;
91 Вызывает converter::registry::insert( &normalized::convert , type_id<T>() #ifndef PXR_BOOST_PYTHON_NO_PY_SIGNATURES , &get_pytype_impl #endif )
```

<a id="sym-769360"></a>

## PXR_BOOST_NAMESPACE::python::to_python_indirect::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/to_python_indirect.hpp, строка 40 · function

```
PyObject * PXR_BOOST_NAMESPACE::python::to_python_indirect::operator ()(U const & ref) const
```

AST · строки 40–43

```
42 Возвращает this->execute(const_cast<U&>(ref), detail::is_pointer<U>())
```

<a id="sym-769361"></a>

## PXR_BOOST_NAMESPACE::python::to_python_indirect::get_pytype

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/to_python_indirect.hpp, строка 46 · function

```
PyTypeObject const * PXR_BOOST_NAMESPACE::python::to_python_indirect::get_pytype() const
```

AST · строки 46–49

```
48 Возвращает converter::registered_pytype<T>::get_pytype()
```

<a id="sym-769362"></a>

## PXR_BOOST_NAMESPACE::python::to_python_indirect::execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/to_python_indirect.hpp, строка 53 · function

```
PyObject * PXR_BOOST_NAMESPACE::python::to_python_indirect::execute(U * ptr,detail::true_) const
```

AST · строки 53–60

```
56 Если (ptr == 0)
57   Возвращает python::detail::none()
58 Иначе
59   Возвращает this->execute(*ptr, detail::false_())
```

<a id="sym-769363"></a>

## PXR_BOOST_NAMESPACE::python::to_python_indirect::execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/to_python_indirect.hpp, строка 63 · function

```
PyObject * PXR_BOOST_NAMESPACE::python::to_python_indirect::execute(U const & x,detail::false_) const
```

AST · строки 63–72

```
65 Объявляет — U* const p = &const_cast<U&>(x);
66 Если (detail::is_polymorphic<U>::value)
68   Если (PyObject* o = detail::wrapper_base_::owner(p))
69     Возвращает incref(o)
71 Возвращает MakeHolder::execute(p)
```

<a id="sym-769364"></a>

## PXR_BOOST_NAMESPACE::python::detail::make_owning_holder::execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/to_python_indirect.hpp, строка 83 · function

```
PyObject * PXR_BOOST_NAMESPACE::python::detail::make_owning_holder::execute(T * p)
```

AST · строки 83–90

```
85 Операция — typedef std::unique_ptr<T> smart_pointer;
86 Операция — typedef objects::pointer_holder<smart_pointer, T> holder_t;
88 Объявляет — smart_pointer ptr(const_cast<T*>(p));
89 Возвращает objects::make_ptr_instance<T, holder_t>::execute(ptr)
```

<a id="sym-769365"></a>

## PXR_BOOST_NAMESPACE::python::detail::make_reference_holder::execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/to_python_indirect.hpp, строка 96 · function

```
PyObject * PXR_BOOST_NAMESPACE::python::detail::make_reference_holder::execute(T * p)
```

AST · строки 96–101

```
98 Операция — typedef objects::pointer_holder<T*, T> holder_t;
99 Объявляет — T* q = const_cast<T*>(p);
100 Возвращает objects::make_ptr_instance<T, holder_t>::execute(q)
```

<a id="sym-769366"></a>

## PXR_BOOST_NAMESPACE::python::detail::object_manager_get_pytype::get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/to_python_value.hpp, строка 47 · function

```
PyTypeObject const * PXR_BOOST_NAMESPACE::python::detail::object_manager_get_pytype::get(U & (*)()=0)
```

AST · строки 47–50

```
49 Возвращает converter::object_manager_traits<U>::get_pytype()
```

<a id="sym-769367"></a>

## PXR_BOOST_NAMESPACE::python::detail::object_manager_get_pytype::get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/to_python_value.hpp, строка 57 · function

```
PyTypeObject const * PXR_BOOST_NAMESPACE::python::detail::object_manager_get_pytype::get(U const & (*)()=0)
```

AST · строки 57–60

```
59 Возвращает converter::object_manager_traits<U>::get_pytype()
```

<a id="sym-769368"></a>

## PXR_BOOST_NAMESPACE::python::detail::object_manager_to_python_value::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/to_python_value.hpp, строка 70 · prototype

```
PyObject * PXR_BOOST_NAMESPACE::python::detail::object_manager_to_python_value::operator ()(argument_type) const
```

[Разбор связанной реализации](symbols-0770.md#sym-769381)

<a id="sym-769369"></a>

## PXR_BOOST_NAMESPACE::python::detail::object_manager_to_python_value::get_pytype

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/to_python_value.hpp, строка 74 · function

```
PyTypeObject const * PXR_BOOST_NAMESPACE::python::detail::object_manager_to_python_value::get_pytype() const
```

AST · строки 74–76

```
75 Возвращает get_pytype_aux((is_t_handle*)0)
```

<a id="sym-769370"></a>

## PXR_BOOST_NAMESPACE::python::detail::object_manager_to_python_value::get_pytype_aux

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/to_python_value.hpp, строка 78 · function

```
PyTypeObject const * PXR_BOOST_NAMESPACE::python::detail::object_manager_to_python_value::get_pytype_aux(detail::mpl2::true_ *)
```

AST · строки 78–78

```
78 Возвращает converter::object_manager_traits<T>::get_pytype()
```

<a id="sym-769371"></a>

## PXR_BOOST_NAMESPACE::python::detail::object_manager_to_python_value::get_pytype_aux

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/to_python_value.hpp, строка 80 · function

```
PyTypeObject const * PXR_BOOST_NAMESPACE::python::detail::object_manager_to_python_value::get_pytype_aux(detail::mpl2::false_ *)
```

AST · строки 80–83

```
82 Возвращает object_manager_get_pytype<is_t_const::value>::get((T(*)())0)
```

<a id="sym-769372"></a>

## PXR_BOOST_NAMESPACE::python::detail::registry_to_python_value::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/to_python_value.hpp, строка 99 · prototype

```
PyObject * PXR_BOOST_NAMESPACE::python::detail::registry_to_python_value::operator ()(argument_type) const
```

[Разбор связанной реализации](symbols-0770.md#sym-769380)

<a id="sym-769373"></a>

## PXR_BOOST_NAMESPACE::python::detail::registry_to_python_value::get_pytype

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/to_python_value.hpp, строка 101 · function

```
PyTypeObject const * PXR_BOOST_NAMESPACE::python::detail::registry_to_python_value::get_pytype() const
```

AST · строки 101–101

```
101 Возвращает converter::registered<T>::converters.to_python_target_type()
```

<a id="sym-769374"></a>

## PXR_BOOST_NAMESPACE::python::detail::shared_ptr_to_python_value::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/to_python_value.hpp, строка 115 · prototype

```
PyObject * PXR_BOOST_NAMESPACE::python::detail::shared_ptr_to_python_value::operator ()(argument_type) const
```

[Разбор связанной реализации](symbols-0770.md#sym-769382)

<a id="sym-769375"></a>

## PXR_BOOST_NAMESPACE::python::detail::shared_ptr_to_python_value::get_pytype

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/to_python_value.hpp, строка 117 · function

```
PyTypeObject const * PXR_BOOST_NAMESPACE::python::detail::shared_ptr_to_python_value::get_pytype() const
```

AST · строки 117–117

```
117 Возвращает get_pytype((type<argument_type>*)0)
```

<a id="sym-769376"></a>

## PXR_BOOST_NAMESPACE::python::detail::shared_ptr_to_python_value::get_pytype

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/to_python_value.hpp, строка 127 · function

```
PyTypeObject const * PXR_BOOST_NAMESPACE::python::detail::shared_ptr_to_python_value::get_pytype(type<boost::shared_ptr<U> &> *) const
```

AST · строки 127–127

```
127 Возвращает converter::registered<U>::converters.to_python_target_type()
```

<a id="sym-769377"></a>

## PXR_BOOST_NAMESPACE::python::detail::shared_ptr_to_python_value::get_pytype

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/to_python_value.hpp, строка 129 · function

```
PyTypeObject const * PXR_BOOST_NAMESPACE::python::detail::shared_ptr_to_python_value::get_pytype(type<const boost::shared_ptr<U> &> *) const
```

AST · строки 129–129

```
129 Возвращает converter::registered<U>::converters.to_python_target_type()
```

<a id="sym-769378"></a>

## PXR_BOOST_NAMESPACE::python::detail::shared_ptr_to_python_value::get_pytype

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/to_python_value.hpp, строка 132 · function

```
PyTypeObject const * PXR_BOOST_NAMESPACE::python::detail::shared_ptr_to_python_value::get_pytype(type<std::shared_ptr<U> &> *) const
```

AST · строки 132–132

```
132 Возвращает converter::registered<U>::converters.to_python_target_type()
```

<a id="sym-769379"></a>

## PXR_BOOST_NAMESPACE::python::detail::shared_ptr_to_python_value::get_pytype

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/to_python_value.hpp, строка 134 · function

```
PyTypeObject const * PXR_BOOST_NAMESPACE::python::detail::shared_ptr_to_python_value::get_pytype(type<const std::shared_ptr<U> &> *) const
```

AST · строки 134–134

```
134 Возвращает converter::registered<U>::converters.to_python_target_type()
```

<a id="sym-769380"></a>

## PXR_BOOST_NAMESPACE::python::detail::registry_to_python_value::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/to_python_value.hpp, строка 162 · function

```
PyObject * PXR_BOOST_NAMESPACE::python::detail::registry_to_python_value::operator ()(argument_type x) const
```

AST · строки 162–165

```
164 Возвращает converter::registered<argument_type>::converters.to_python(&x)
```

<a id="sym-769381"></a>

## PXR_BOOST_NAMESPACE::python::detail::object_manager_to_python_value::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/to_python_value.hpp, строка 168 · function

```
PyObject * PXR_BOOST_NAMESPACE::python::detail::object_manager_to_python_value::operator ()(argument_type x) const
```

AST · строки 168–174

```
170 Возвращает python::upcast<PyObject>( python::xincref( get_managed_object(x, tag)) )
```

<a id="sym-769382"></a>

## PXR_BOOST_NAMESPACE::python::detail::shared_ptr_to_python_value::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/to_python_value.hpp, строка 177 · function

```
PyObject * PXR_BOOST_NAMESPACE::python::detail::shared_ptr_to_python_value::operator ()(argument_type x) const
```

Возвращает результат converter::shared_ptr_to_python с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–180

```
179 Возвращает converter::shared_ptr_to_python(x)
```

<a id="sym-769383"></a>

## PXR_BOOST_NAMESPACE::python::detail::tuple_base::tuple_base

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/tuple.hpp, строка 30 · prototype

```
PXR_BOOST_NAMESPACE::python::detail::tuple_base::tuple_base()
```

Вхождение вызова · строки 30–30

```
30 В теле другой функции вызывается tuple_base(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-769384"></a>

## PXR_BOOST_NAMESPACE::python::detail::tuple_base::tuple_base

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/tuple.hpp, строка 31 · prototype

```
PXR_BOOST_NAMESPACE::python::detail::tuple_base::tuple_base(object_cref sequence)
```

Реализация для этой записи пока не установлена.

<a id="sym-769385"></a>

## PXR_BOOST_NAMESPACE::python::detail::tuple_base::call

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/tuple.hpp, строка 36 · prototype

```
detail::new_reference PXR_BOOST_NAMESPACE::python::detail::tuple_base::call(object const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-769386"></a>

## PXR_BOOST_NAMESPACE::python::tuple::tuple

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/tuple.hpp, строка 44 · function

```
PXR_BOOST_NAMESPACE::python::tuple::tuple()
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-769387"></a>

## PXR_BOOST_NAMESPACE::python::tuple::tuple

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/tuple.hpp, строка 47 · function

```
PXR_BOOST_NAMESPACE::python::tuple::tuple(T const & sequence)
```

AST · строки 47–50

```
48 Инициализирует — : base(object(sequence))
49 Пустое тело функции.
```

<a id="sym-769388"></a>

## PXR_BOOST_NAMESPACE::python::make_tuple

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/tuple.hpp, строка 70 · function

```
tuple PXR_BOOST_NAMESPACE::python::make_tuple()
```

Возвращает результат tuple без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–70

```
70 Возвращает tuple()
```

<a id="sym-769389"></a>

## PXR_BOOST_NAMESPACE::python::make_tuple

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/tuple.hpp, строка 74 · function

```
tuple PXR_BOOST_NAMESPACE::python::make_tuple(A const &...a)
```

AST · строки 74–88

```
76 Объявляет — size_t i = 0;
77 Объявляет — tuple result((detail::new_reference)::PyTuple_New(sizeof...(A)));
79 Операция — ([&](auto const& obj) { PyTuple_SET_ITEM( result.ptr() , i++ , python::incref(python::object(obj).ptr()) ); }(a), ...)
87 Возвращает result
```

<a id="sym-769390"></a>

## PXR_BOOST_NAMESPACE::python::make_tuple::__anon37e51c970102

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/tuple.hpp, строка 79 · function

```
PXR_BOOST_NAMESPACE::python::make_tuple::__anon37e51c970102(auto const& obj)
```

Лямбда AST · строки 79–85

```
79 Захват лямбды — [&]
80 Вызывает PyTuple_SET_ITEM( result.ptr() , i++ , python::incref(python::object(obj).ptr()) )
```

<a id="sym-769391"></a>

## PXR_BOOST_NAMESPACE::python::cxxabi_cxa_demangle_is_broken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/type_id.hpp, строка 47 · prototype

```
bool PXR_BOOST_NAMESPACE::python::cxxabi_cxa_demangle_is_broken()
```

Комментарий исходника

```
Runtime detection of broken cxxabi::__cxa_demangle versions,
to avoid #ifdef clutter.
```

<a id="sym-769392"></a>

## PXR_BOOST_NAMESPACE::python::type_info::type_info

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/type_id.hpp, строка 56 · prototype

```
PXR_BOOST_NAMESPACE::python::type_info::type_info(std::type_info const &=typeid (void))
```

Реализация для этой записи пока не установлена.

<a id="sym-769393"></a>

## PXR_BOOST_NAMESPACE::python::type_info::operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/type_id.hpp, строка 58 · prototype

```
bool PXR_BOOST_NAMESPACE::python::type_info::operator <(type_info const & rhs) const
```

[Разбор связанной реализации](symbols-0770.md#sym-769402)

<a id="sym-769394"></a>

## PXR_BOOST_NAMESPACE::python::type_info::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/type_id.hpp, строка 59 · prototype

```
bool PXR_BOOST_NAMESPACE::python::type_info::operator ==(type_info const & rhs) const
```

[Разбор связанной реализации](symbols-0770.md#sym-769403)

<a id="sym-769395"></a>

## PXR_BOOST_NAMESPACE::python::type_info::operator >

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/type_id.hpp, строка 61 · prototype

```
bool PXR_BOOST_NAMESPACE::python::type_info::operator >(type_info const & rhs) const
```

[Разбор связанной реализации](symbols-0770.md#sym-769404)

<a id="sym-769396"></a>

## PXR_BOOST_NAMESPACE::python::type_info::operator <=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/type_id.hpp, строка 62 · prototype

```
bool PXR_BOOST_NAMESPACE::python::type_info::operator <=(type_info const & rhs) const
```

[Разбор связанной реализации](symbols-0770.md#sym-769405)

<a id="sym-769397"></a>

## PXR_BOOST_NAMESPACE::python::type_info::operator >=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/type_id.hpp, строка 63 · prototype

```
bool PXR_BOOST_NAMESPACE::python::type_info::operator >=(type_info const & rhs) const
```

[Разбор связанной реализации](symbols-0770.md#sym-769406)

<a id="sym-769398"></a>

## PXR_BOOST_NAMESPACE::python::type_info::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/type_id.hpp, строка 64 · prototype

```
bool PXR_BOOST_NAMESPACE::python::type_info::operator !=(type_info const & rhs) const
```

[Разбор связанной реализации](symbols-0770.md#sym-769407)

<a id="sym-769399"></a>

## PXR_BOOST_NAMESPACE::python::type_info::name

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/type_id.hpp, строка 66 · prototype

```
char const * PXR_BOOST_NAMESPACE::python::type_info::name() const
```

[Разбор связанной реализации](symbols-0770.md#sym-769409)

<a id="sym-769400"></a>

## PXR_BOOST_NAMESPACE::python::type_id

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/type_id.hpp, строка 85 · function

```
type_info PXR_BOOST_NAMESPACE::python::type_id()
```

AST · строки 85–90

```
87 Возвращает type_info( typeid(T) )
```

<a id="sym-769401"></a>

## PXR_BOOST_NAMESPACE::python::PXR_BOOST_PYTHON_SIGNED_INTEGRAL_TYPE_ID

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/type_id.hpp, строка 108 · function

```
short PXR_BOOST_NAMESPACE::python::PXR_BOOST_PYTHON_SIGNED_INTEGRAL_TYPE_ID(int)
```

Границы Ctags · строки 108–128

```
127 Пустое тело функции.
```

<a id="sym-769402"></a>

## PXR_BOOST_NAMESPACE::python::type_info::operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/type_id.hpp, строка 130 · function

```
bool PXR_BOOST_NAMESPACE::python::type_info::operator <(type_info const & rhs) const
```

AST · строки 130–137

```
132 Ветка препроцессора — # ifdef PXR_BOOST_PYTHON_TYPE_ID_NAME
133   Возвращает std::strcmp(m_base_type, rhs.m_base_type) < 0
134   Ветка препроцессора — # else
135     Возвращает m_base_type->before(*rhs.m_base_type)
```

<a id="sym-769403"></a>

## PXR_BOOST_NAMESPACE::python::type_info::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/type_id.hpp, строка 139 · function

```
bool PXR_BOOST_NAMESPACE::python::type_info::operator ==(type_info const & rhs) const
```

AST · строки 139–146

```
141 Ветка препроцессора — # ifdef PXR_BOOST_PYTHON_TYPE_ID_NAME
142   Возвращает !std::strcmp(m_base_type, rhs.m_base_type)
143   Ветка препроцессора — # else
144     Возвращает *m_base_type == *rhs.m_base_type
```

<a id="sym-769404"></a>

## PXR_BOOST_NAMESPACE::python::type_info::operator >

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/type_id.hpp, строка 148 · function

```
bool PXR_BOOST_NAMESPACE::python::type_info::operator >(type_info const & rhs) const
```

AST · строки 148–151

```
150 Возвращает rhs < *this
```

<a id="sym-769405"></a>

## PXR_BOOST_NAMESPACE::python::type_info::operator <=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/type_id.hpp, строка 153 · function

```
bool PXR_BOOST_NAMESPACE::python::type_info::operator <=(type_info const & rhs) const
```

AST · строки 153–156

```
155 Возвращает !(rhs < *this)
```

<a id="sym-769406"></a>

## PXR_BOOST_NAMESPACE::python::type_info::operator >=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/type_id.hpp, строка 158 · function

```
bool PXR_BOOST_NAMESPACE::python::type_info::operator >=(type_info const & rhs) const
```

AST · строки 158–161

```
160 Возвращает !(*this < rhs)
```

<a id="sym-769407"></a>

## PXR_BOOST_NAMESPACE::python::type_info::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/type_id.hpp, строка 163 · function

```
bool PXR_BOOST_NAMESPACE::python::type_info::operator !=(type_info const & rhs) const
```

AST · строки 163–166

```
165 Возвращает !(*this == rhs)
```

<a id="sym-769408"></a>

## PXR_BOOST_NAMESPACE::python::detail::gcc_demangle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/type_id.hpp, строка 171 · prototype

```
PXR_BOOST_PYTHON_DECL char const * PXR_BOOST_NAMESPACE::python::detail::gcc_demangle(char const *)
```

Реализация для этой записи пока не установлена.

<a id="sym-769409"></a>

## PXR_BOOST_NAMESPACE::python::type_info::name

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/type_id.hpp, строка 175 · function

```
char const * PXR_BOOST_NAMESPACE::python::type_info::name() const
```

AST с фрагментами · строки 175–189

```
177 Объявляет — char const* raw_name = m_base_type # ifndef PXR_BOOST_PYTHON_TYPE_ID_NAME ->name() # endif ;
184 Ветка препроцессора — # ifdef PXR_BOOST_PYTHON_HAVE_GCC_CP_DEMANGLE
185   Возвращает detail::gcc_demangle(raw_name)
186   Ветка препроцессора — # else
187     Возвращает raw_name
```

<a id="sym-769410"></a>

## PXR_BOOST_NAMESPACE::python::operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/type_id.hpp, строка 192 · prototype

```
PXR_BOOST_PYTHON_DECL std::ostream & PXR_BOOST_NAMESPACE::python::operator <<(std::ostream &,type_info const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-769411"></a>

## PXR_BOOST_NAMESPACE::python::type_id

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/type_id.hpp, строка 195 · function

```
type_info PXR_BOOST_NAMESPACE::python::type_id()
```

AST с фрагментами · строки 195–198

```
197 Возвращает type_info (typeid (void *))
```

<a id="sym-769412"></a>

## PXR_BOOST_NAMESPACE::python::type_id

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/type_id.hpp, строка 200 · function

```
type_info PXR_BOOST_NAMESPACE::python::type_id()
```

AST с фрагментами · строки 200–203

```
202 Возвращает type_info (typeid (void *))
```

<a id="sym-769413"></a>

## PXR_BOOST_NAMESPACE::python::detail::get_prev::execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/with_custodian_and_ward.hpp, строка 30 · function

```
PyObject * PXR_BOOST_NAMESPACE::python::detail::get_prev::execute(ArgumentPackage const & args,PyObject * =0)
```

AST · строки 30–34

```
32 Объявляет — int const pre_n = static_cast<int>(N) - 1;
33 Возвращает detail::get(detail::mpl2::int_<pre_n>(), args)
```

<a id="sym-769414"></a>

## PXR_BOOST_NAMESPACE::python::detail::get_prev::execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/with_custodian_and_ward.hpp, строка 40 · function

```
PyObject * PXR_BOOST_NAMESPACE::python::detail::get_prev::execute(ArgumentPackage const &,PyObject * zeroth)
```

AST · строки 40–43

```
42 Возвращает zeroth
```

<a id="sym-769415"></a>

## PXR_BOOST_NAMESPACE::python::with_custodian_and_ward::precall

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/with_custodian_and_ward.hpp, строка 58 · function

```
bool PXR_BOOST_NAMESPACE::python::with_custodian_and_ward::precall(ArgumentPackage const & args_)
```

AST · строки 58–84

```
60 Объявляет — unsigned arity_ = detail::arity(args_);
61 Если (custodian > arity_ || ward > arity_)
63   Вызывает PyErr_SetString( PyExc_IndexError , "PXR_BOOST_NAMESPACE::python::with_custodian_and_ward: argument index out of range" )
67   Возвращает false
70 Объявляет — PyObject* patient = detail::get_prev<ward>::execute(args_);
71 Объявляет — PyObject* nurse = detail::get_prev<custodian>::execute(args_);
73 Объявляет — PyObject* life_support = python::objects::make_nurse_and_patient(nurse, patient);
74 Если (life_support == 0)
75   Возвращает false
77 Объявляет — bool result = BasePolicy_::precall(args_);
79 Если (!result)
80   Вызывает Py_DECREF(life_support)
83 Возвращает result
```

<a id="sym-769416"></a>

## PXR_BOOST_NAMESPACE::python::with_custodian_and_ward_postcall::postcall

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/with_custodian_and_ward.hpp, строка 93 · function

```
PyObject * PXR_BOOST_NAMESPACE::python::with_custodian_and_ward_postcall::postcall(ArgumentPackage const & args_,PyObject * result)
```

AST · строки 93–123

```
95 Объявляет — std::size_t arity_ = detail::arity(args_);
99 Если ( (std::max)(custodian, ward) > arity_ )
101   Вызывает PyErr_SetString( PyExc_IndexError , "PXR_BOOST_NAMESPACE::python::with_custodian_and_ward_postcall: argument index out of range" )
105   Возвращает 0
108 Объявляет — PyObject* patient = detail::get_prev<ward>::execute(args_, result);
109 Объявляет — PyObject* nurse = detail::get_prev<custodian>::execute(args_, result);
111 Если (nurse == 0)
111   Возвращает 0
113 Записывает в result значение BasePolicy_::postcall(args_, result)
114 Если (result == 0)
115   Возвращает 0
117 Если (python::objects::make_nurse_and_patient(nurse, patient) == 0)
119   Вызывает Py_XDECREF(result)
120   Возвращает 0
122 Возвращает result
```

<a id="sym-769417"></a>

## PXR_BOOST_NAMESPACE::python::wrapper::get_override

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/external/boost/python/wrapper.hpp, строка 30 · function

```
override PXR_BOOST_NAMESPACE::python::wrapper::get_override(char const * name) const
```

AST · строки 30–38

```
32 Операция — typedef detail::wrapper_base base;
33 Объявляет — converter::registration const& r = converter::registered<T>::converters;
35 Объявляет — PyTypeObject* type = r.get_class_object();
37 Возвращает this->base::get_override(name, type)
```

<a id="sym-769418"></a>

## CameraUtilConformedWindow

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/cameraUtil/conformWindow.h, строка 44 · prototype

```
CAMERAUTIL_API GfRange2d CameraUtilConformedWindow(const GfRange2d & window,CameraUtilConformWindowPolicy policy,double targetAspect)
```

Реализация для этой записи пока не установлена.

<a id="sym-769419"></a>

## CameraUtilConformedWindow

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/cameraUtil/conformWindow.h, строка 53 · prototype

```
CAMERAUTIL_API GfVec4d CameraUtilConformedWindow(const GfVec4d & window,CameraUtilConformWindowPolicy policy,double targetAspect)
```

Реализация для этой записи пока не установлена.

<a id="sym-769420"></a>

## CameraUtilConformedWindow

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/cameraUtil/conformWindow.h, строка 62 · prototype

```
CAMERAUTIL_API GfVec2d CameraUtilConformedWindow(const GfVec2d & window,CameraUtilConformWindowPolicy policy,double targetAspect)
```

Реализация для этой записи пока не установлена.

<a id="sym-769421"></a>

## CameraUtilConformedWindow

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/cameraUtil/conformWindow.h, строка 77 · prototype

```
CAMERAUTIL_API GfMatrix4d CameraUtilConformedWindow(const GfMatrix4d & projectionMatrix,CameraUtilConformWindowPolicy policy,double targetAspect)
```

Реализация для этой записи пока не установлена.

<a id="sym-769422"></a>

## CameraUtilConformWindow

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/cameraUtil/conformWindow.h, строка 85 · prototype

```
CAMERAUTIL_API void CameraUtilConformWindow(GfCamera * camera,CameraUtilConformWindowPolicy policy,double targetAspect)
```

Реализация для этой записи пока не установлена.

<a id="sym-769423"></a>

## CameraUtilConformWindow

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/cameraUtil/conformWindow.h, строка 93 · prototype

```
CAMERAUTIL_API void CameraUtilConformWindow(GfFrustum * frustum,CameraUtilConformWindowPolicy policy,double targetAspect)
```

Реализация для этой записи пока не установлена.

<a id="sym-769424"></a>

## CameraUtilFraming::CameraUtilFraming

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/cameraUtil/framing.h, строка 68 · prototype

```
CAMERAUTIL_API CameraUtilFraming::CameraUtilFraming()
```

Реализация для этой записи пока не установлена.

<a id="sym-769425"></a>

## CameraUtilFraming::CameraUtilFraming

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/cameraUtil/framing.h, строка 74 · prototype

```
CAMERAUTIL_API CameraUtilFraming::CameraUtilFraming(const GfRange2f & displayWindow,const GfRect2i & dataWindow,float pixelAspectRatio=1.0)
```

Реализация для этой записи пока не установлена.

<a id="sym-769426"></a>

## CameraUtilFraming::CameraUtilFraming

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/cameraUtil/framing.h, строка 83 · prototype

```
CAMERAUTIL_API CameraUtilFraming::CameraUtilFraming(const GfRect2i & dataWindow)
```

Реализация для этой записи пока не установлена.

<a id="sym-769427"></a>

## CameraUtilFraming::IsValid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/cameraUtil/framing.h, строка 88 · prototype

```
CAMERAUTIL_API bool CameraUtilFraming::IsValid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769428"></a>

## CameraUtilFraming::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/cameraUtil/framing.h, строка 91 · prototype

```
CAMERAUTIL_API bool CameraUtilFraming::operator ==(const CameraUtilFraming & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-769429"></a>

## CameraUtilFraming::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/cameraUtil/framing.h, строка 94 · prototype

```
CAMERAUTIL_API bool CameraUtilFraming::operator !=(const CameraUtilFraming & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-769430"></a>

## CameraUtilFraming::ComputeFilmbackWindow

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/cameraUtil/framing.h, строка 113 · prototype

```
CAMERAUTIL_API GfRange2f CameraUtilFraming::ComputeFilmbackWindow(float cameraAspectRatio,CameraUtilConformWindowPolicy windowPolicy) const
```

Реализация для этой записи пока не установлена.

<a id="sym-769431"></a>

## CameraUtilFraming::ApplyToProjectionMatrix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/cameraUtil/framing.h, строка 123 · prototype

```
CAMERAUTIL_API GfMatrix4d CameraUtilFraming::ApplyToProjectionMatrix(const GfMatrix4d & projectionMatrix,CameraUtilConformWindowPolicy windowPolicy) const
```

Реализация для этой записи пока не установлена.

<a id="sym-769432"></a>

## CameraUtilScreenWindowParameters::CameraUtilScreenWindowParameters

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/cameraUtil/screenWindowParameters.h, строка 28 · prototype

```
CAMERAUTIL_API CameraUtilScreenWindowParameters::CameraUtilScreenWindowParameters(const GfCamera & camera,GfCamera::FOVDirection fitDirection=GfCamera::FOVHorizontal)
```

Реализация для этой записи пока не установлена.

<a id="sym-769433"></a>

## CameraUtilScreenWindowParameters::GetScreenWindow

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/cameraUtil/screenWindowParameters.h, строка 35 · function

```
const GfVec4d & CameraUtilScreenWindowParameters::GetScreenWindow() const
```

Границы Ctags · строки 35–35

```
35 Возвращает _screenWindow
```

<a id="sym-769434"></a>

## CameraUtilScreenWindowParameters::GetFieldOfView

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/cameraUtil/screenWindowParameters.h, строка 42 · function

```
double CameraUtilScreenWindowParameters::GetFieldOfView() const
```

AST · строки 42–42

```
42 Возвращает _fieldOfView
```

<a id="sym-769435"></a>

## CameraUtilScreenWindowParameters::GetZFacingViewMatrix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/cameraUtil/screenWindowParameters.h, строка 48 · function

```
const GfMatrix4d & CameraUtilScreenWindowParameters::GetZFacingViewMatrix() const
```

Границы Ctags · строки 48–50

```
49 Возвращает _zFacingViewMatrix
```

<a id="sym-769436"></a>

## internal::GLApi::gluErrorString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/garch/glApi.h, строка 10710 · prototype

```
GARCH_API const GLubyte * internal::GLApi::gluErrorString(GLenum error)
```

Реализация для этой записи пока не установлена.

<a id="sym-769437"></a>

## internal::GLApi::GarchGLApiLoad

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/garch/glApi.h, строка 10713 · prototype

```
GARCH_API bool internal::GLApi::GarchGLApiLoad()
```

Реализация для этой записи пока не установлена.

<a id="sym-769438"></a>

## internal::GLApi::GarchGLApiUnload

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/garch/glApi.h, строка 10714 · prototype

```
GARCH_API void internal::GLApi::GarchGLApiUnload()
```

Реализация для этой записи пока не установлена.

<a id="sym-769439"></a>

## GarchGLDebugWindow::GarchGLDebugWindow

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/garch/glDebugWindow.h, строка 26 · prototype

```
GARCH_API GarchGLDebugWindow::GarchGLDebugWindow(const char * title,int width,int height)
```

Реализация для этой записи пока не установлена.

<a id="sym-769440"></a>

## GarchGLDebugWindow::~GarchGLDebugWindow

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/garch/glDebugWindow.h, строка 28 · prototype

```
GARCH_API GarchGLDebugWindow::~GarchGLDebugWindow()
```

Реализация для этой записи пока не установлена.

<a id="sym-769441"></a>

## GarchGLDebugWindow::Init

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/garch/glDebugWindow.h, строка 31 · prototype

```
GARCH_API void GarchGLDebugWindow::Init()
```

Реализация для этой записи пока не установлена.

<a id="sym-769442"></a>

## GarchGLDebugWindow::Run

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/garch/glDebugWindow.h, строка 33 · prototype

```
GARCH_API void GarchGLDebugWindow::Run()
```

Реализация для этой записи пока не установлена.

<a id="sym-769443"></a>

## GarchGLDebugWindow::ExitApp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/garch/glDebugWindow.h, строка 35 · prototype

```
GARCH_API void GarchGLDebugWindow::ExitApp()
```

Реализация для этой записи пока не установлена.

<a id="sym-769444"></a>

## GarchGLDebugWindow::GetWidth

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/garch/glDebugWindow.h, строка 37 · function

```
int GarchGLDebugWindow::GetWidth() const
```

AST · строки 37–37

```
37 Возвращает _width
```

<a id="sym-769445"></a>

## GarchGLDebugWindow::GetHeight

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/garch/glDebugWindow.h, строка 38 · function

```
int GarchGLDebugWindow::GetHeight() const
```

AST · строки 38–38

```
38 Возвращает _height
```

<a id="sym-769446"></a>

## GarchGLDebugWindow::OnInitializeGL

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/garch/glDebugWindow.h, строка 53 · prototype

```
GARCH_API void GarchGLDebugWindow::OnInitializeGL()
```

Реализация для этой записи пока не установлена.

<a id="sym-769447"></a>

## GarchGLDebugWindow::OnUninitializeGL

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/garch/glDebugWindow.h, строка 55 · prototype

```
GARCH_API void GarchGLDebugWindow::OnUninitializeGL()
```

Реализация для этой записи пока не установлена.

<a id="sym-769448"></a>

## GarchGLDebugWindow::OnResize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/garch/glDebugWindow.h, строка 57 · prototype

```
GARCH_API void GarchGLDebugWindow::OnResize(int w,int h)
```

Реализация для этой записи пока не установлена.

<a id="sym-769449"></a>

## GarchGLDebugWindow::OnIdle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/garch/glDebugWindow.h, строка 59 · prototype

```
GARCH_API void GarchGLDebugWindow::OnIdle()
```

Реализация для этой записи пока не установлена.

<a id="sym-769450"></a>

## GarchGLDebugWindow::OnPaintGL

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/garch/glDebugWindow.h, строка 61 · prototype

```
GARCH_API void GarchGLDebugWindow::OnPaintGL()
```

Реализация для этой записи пока не установлена.

<a id="sym-769451"></a>

## GarchGLDebugWindow::OnKeyRelease

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/garch/glDebugWindow.h, строка 63 · prototype

```
GARCH_API void GarchGLDebugWindow::OnKeyRelease(int key)
```

Реализация для этой записи пока не установлена.

<a id="sym-769452"></a>

## GarchGLDebugWindow::OnMousePress

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/garch/glDebugWindow.h, строка 65 · prototype

```
GARCH_API void GarchGLDebugWindow::OnMousePress(int button,int x,int y,int modKeys)
```

Реализация для этой записи пока не установлена.

<a id="sym-769453"></a>

## GarchGLDebugWindow::OnMouseRelease

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/garch/glDebugWindow.h, строка 67 · prototype

```
GARCH_API void GarchGLDebugWindow::OnMouseRelease(int button,int x,int y,int modKeys)
```

Реализация для этой записи пока не установлена.

<a id="sym-769454"></a>

## GarchGLDebugWindow::OnMouseMove

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/garch/glDebugWindow.h, строка 69 · prototype

```
GARCH_API void GarchGLDebugWindow::OnMouseMove(int x,int y,int modKeys)
```

Реализация для этой записи пока не установлена.

<a id="sym-769455"></a>

## GarchGetNullGLPlatformContextState

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/garch/glPlatformContext.h, строка 38 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE GARCH_API GarchGLPlatformContextState GarchGetNullGLPlatformContextState()
```

Реализация для этой записи пока не установлена.

<a id="sym-769456"></a>

## std::hash::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/garch/glPlatformContext.h, строка 47 · function

```
size_t std::hash::operator ()(const PXR_NS::GarchGLPlatformContextState & x) const
```

Возвращает результат x.GetHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает x.GetHash()
```

<a id="sym-769457"></a>

## GarchNSGLContextState::GarchNSGLContextState

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/garch/glPlatformContextDarwin.h, строка 19 · prototype

```
GarchNSGLContextState::GarchNSGLContextState()
```

Комментарий исходника

```
Construct with the current state.
```

<a id="sym-769458"></a>

## GarchNSGLContextState::GarchNSGLContextState

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/garch/glPlatformContextDarwin.h, строка 22 · prototype

```
GarchNSGLContextState::GarchNSGLContextState(NullState)
```

Вхождение вызова · строки 22–22

```
22 В теле другой функции вызывается GarchNSGLContextState(NullState). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-769459"></a>

## GarchNSGLContextState::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/garch/glPlatformContextDarwin.h, строка 25 · prototype

```
bool GarchNSGLContextState::operator ==(const GarchNSGLContextState & rhs) const
```

Комментарий исходника

```
Compare for equality.
```

<a id="sym-769460"></a>

## GarchNSGLContextState::GetHash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/garch/glPlatformContextDarwin.h, строка 28 · prototype

```
size_t GarchNSGLContextState::GetHash() const
```

Комментарий исходника

```
Returns a hash value for the state.
```

<a id="sym-769461"></a>

## GarchNSGLContextState::IsValid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/garch/glPlatformContextDarwin.h, строка 31 · prototype

```
bool GarchNSGLContextState::IsValid() const
```

Комментарий исходника

```
Returns \c true if the context state is valid.
```

<a id="sym-769462"></a>

## GarchNSGLContextState::MakeCurrent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/garch/glPlatformContextDarwin.h, строка 34 · prototype

```
void GarchNSGLContextState::MakeCurrent()
```

Комментарий исходника

```
Make the context current.
```

<a id="sym-769463"></a>

## GarchNSGLContextState::DoneCurrent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/garch/glPlatformContextDarwin.h, строка 37 · prototype

```
void GarchNSGLContextState::DoneCurrent()
```

Комментарий исходника

```
Make no context current.
```

<a id="sym-769464"></a>

## GarchWGLContextState::GarchWGLContextState

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/garch/glPlatformContextWindows.h, строка 21 · prototype

```
GARCH_API GarchWGLContextState::GarchWGLContextState()
```

Реализация для этой записи пока не установлена.

<a id="sym-769465"></a>

## GarchWGLContextState::GarchWGLContextState

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/garch/glPlatformContextWindows.h, строка 27 · prototype

```
GARCH_API GarchWGLContextState::GarchWGLContextState(NullState)
```

Реализация для этой записи пока не установлена.

<a id="sym-769466"></a>

## GarchWGLContextState::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/garch/glPlatformContextWindows.h, строка 31 · prototype

```
GARCH_API bool GarchWGLContextState::operator ==(const GarchWGLContextState & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-769467"></a>

## GarchWGLContextState::GetHash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/garch/glPlatformContextWindows.h, строка 35 · prototype

```
GARCH_API size_t GarchWGLContextState::GetHash() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769468"></a>

## GarchWGLContextState::IsValid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/garch/glPlatformContextWindows.h, строка 39 · prototype

```
GARCH_API bool GarchWGLContextState::IsValid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769469"></a>

## GarchWGLContextState::MakeCurrent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/garch/glPlatformContextWindows.h, строка 43 · prototype

```
GARCH_API void GarchWGLContextState::MakeCurrent()
```

Реализация для этой записи пока не установлена.

<a id="sym-769470"></a>

## GarchWGLContextState::DoneCurrent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/garch/glPlatformContextWindows.h, строка 47 · prototype

```
GARCH_API void GarchWGLContextState::DoneCurrent()
```

Реализация для этой записи пока не установлена.

<a id="sym-769471"></a>

## TF_DECLARE_WEAK_AND_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/garch/glPlatformDebugContext.h, строка 22 · prototype

```
TF_DECLARE_WEAK_AND_REF_PTRS(GarchGLPlatformDebugContext)
```

[Одноимённые определения макроса](macros.md#macro-1866)

<a id="sym-769472"></a>

## GarchGLPlatformDebugContext::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/garch/glPlatformDebugContext.h, строка 32 · function

```
GarchGLPlatformDebugContextRefPtr GarchGLPlatformDebugContext::New(int majorVersion,int minorVersion,bool coreProfile,bool directRenderering)
```

AST · строки 32–37

```
34 Возвращает TfCreateRefPtr( new GarchGLPlatformDebugContext( majorVersion, minorVersion, coreProfile, directRenderering))
```

<a id="sym-769473"></a>

## GarchGLPlatformDebugContext::~GarchGLPlatformDebugContext

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/garch/glPlatformDebugContext.h, строка 39 · prototype

```
GarchGLPlatformDebugContext::~GarchGLPlatformDebugContext()
```

Реализация для этой записи пока не установлена.

<a id="sym-769474"></a>

## GarchGLPlatformDebugContext::IsEnabledDebugOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/garch/glPlatformDebugContext.h, строка 42 · prototype

```
GARCH_API bool GarchGLPlatformDebugContext::IsEnabledDebugOutput()
```

Реализация для этой записи пока не установлена.

<a id="sym-769475"></a>

## GarchGLPlatformDebugContext::IsEnabledCoreProfile

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/garch/glPlatformDebugContext.h, строка 45 · prototype

```
GARCH_API bool GarchGLPlatformDebugContext::IsEnabledCoreProfile()
```

Реализация для этой записи пока не установлена.

<a id="sym-769476"></a>

## GarchGLPlatformDebugContext::makeCurrent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/garch/glPlatformDebugContext.h, строка 48 · prototype

```
GARCH_API void GarchGLPlatformDebugContext::makeCurrent()
```

Реализация для этой записи пока не установлена.

<a id="sym-769477"></a>

## GarchGLPlatformDebugContext::chooseMacVisual

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/garch/glPlatformDebugContext.h, строка 51 · prototype

```
GARCH_API void * GarchGLPlatformDebugContext::chooseMacVisual()
```

Реализация для этой записи пока не установлена.

<a id="sym-769478"></a>

## GarchGLPlatformDebugContext::GarchGLPlatformDebugContext

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/garch/glPlatformDebugContext.h, строка 59 · prototype

```
GARCH_API GarchGLPlatformDebugContext::GarchGLPlatformDebugContext(int majorVersion,int minorVersion,bool coreProfile,bool directRenderering)
```

Реализация для этой записи пока не установлена.

<a id="sym-769479"></a>

## GeomUtilCapsuleMeshGenerator::ComputeNumPoints

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/capsuleMeshGenerator.h, строка 76 · prototype

```
GEOMUTIL_API size_t GeomUtilCapsuleMeshGenerator::ComputeNumPoints(const size_t numRadial,const size_t numCapAxial,const bool closedSweep=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-769480"></a>

## GeomUtilCapsuleMeshGenerator::ComputeNumNormals

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/capsuleMeshGenerator.h, строка 81 · function

```
size_t GeomUtilCapsuleMeshGenerator::ComputeNumNormals(const size_t numRadial,const size_t numCapAxial,const bool closedSweep=true)
```

Возвращает результат ComputeNumPoints с аргументами numRadial, numCapAxial, closedSweep. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–88

```
87 Возвращает ComputeNumPoints(numRadial, numCapAxial, closedSweep)
```

<a id="sym-769481"></a>

## GeomUtilCapsuleMeshGenerator::GetNormalsInterpolation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/capsuleMeshGenerator.h, строка 90 · function

```
TfToken GeomUtilCapsuleMeshGenerator::GetNormalsInterpolation()
```

AST · строки 90–94

```
93 Возвращает GeomUtilInterpolationTokens->vertex
```

<a id="sym-769482"></a>

## GeomUtilCapsuleMeshGenerator::GenerateTopology

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/capsuleMeshGenerator.h, строка 97 · prototype

```
GEOMUTIL_API PxOsdMeshTopology GeomUtilCapsuleMeshGenerator::GenerateTopology(const size_t numRadial,const size_t numCapAxial,const bool closedSweep=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-769483"></a>

## GeomUtilCapsuleMeshGenerator::GeneratePoints

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/capsuleMeshGenerator.h, строка 106 · function

```
void GeomUtilCapsuleMeshGenerator::GeneratePoints(PointIterType iter,const size_t numRadial,const size_t numCapAxial,const ScalarType radius,const ScalarType height,const GfMatrix4d * framePtr=nullptr)
```

Передаёт управление GeneratePoints с аргументами iter, numRadial, numCapAxial, /* bottomRadius = */ radius, /* topRadius = */ radius, height, framePtr. Сам вызов записан как отдельная инструкция.

AST · строки 106–118

```
114 Вызывает GeneratePoints(iter, numRadial, numCapAxial, /* bottomRadius = */ radius, /* topRadius = */ radius, height, framePtr)
```

<a id="sym-769484"></a>

## GeomUtilCapsuleMeshGenerator::GeneratePoints

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/capsuleMeshGenerator.h, строка 124 · function

```
void GeomUtilCapsuleMeshGenerator::GeneratePoints(PointIterType iter,const size_t numRadial,const size_t numCapAxial,const ScalarType bottomRadius,const ScalarType topRadius,const ScalarType height,const GfMatrix4d * framePtr=nullptr)
```

AST · строки 124–138

```
133 Объявляет — constexpr ScalarType sweep = 360;
135 Вызывает GeneratePoints(iter, numRadial, numCapAxial, bottomRadius, topRadius, height, sweep, framePtr)
```

<a id="sym-769485"></a>

## GeomUtilCapsuleMeshGenerator::GeneratePoints

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/capsuleMeshGenerator.h, строка 144 · function

```
void GeomUtilCapsuleMeshGenerator::GeneratePoints(PointIterType iter,const size_t numRadial,const size_t numCapAxial,const ScalarType bottomRadius,const ScalarType topRadius,const ScalarType height,const ScalarType sweepDegrees,const GfMatrix4d * framePtr=nullptr)
```

AST · строки 144–161

```
154 Операция — using PointType = typename std::iterator_traits<PointIterType>::value_type;
157 Вызывает _GeneratePointsImpl(numRadial, numCapAxial, bottomRadius, topRadius, height, sweepDegrees, framePtr ? _PointWriter<PointType>(iter, framePtr) : _PointWriter<PointType>(iter))
```

<a id="sym-769486"></a>

## GeomUtilCapsuleMeshGenerator::GenerateNormals

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/capsuleMeshGenerator.h, строка 170 · function

```
void GeomUtilCapsuleMeshGenerator::GenerateNormals(PointIterType iter,const size_t numRadial,const size_t numCapAxial,const ScalarType radius,const ScalarType height,const GfMatrix4d * framePtr=nullptr)
```

Передаёт управление GenerateNormals с аргументами iter, numRadial, numCapAxial, /* bottomRadius = */ radius, /* topRadius = */ radius, height, framePtr. Сам вызов записан как отдельная инструкция.

AST · строки 170–182

```
178 Вызывает GenerateNormals(iter, numRadial, numCapAxial, /* bottomRadius = */ radius, /* topRadius = */ radius, height, framePtr)
```

<a id="sym-769487"></a>

## GeomUtilCapsuleMeshGenerator::GenerateNormals

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/capsuleMeshGenerator.h, строка 188 · function

```
void GeomUtilCapsuleMeshGenerator::GenerateNormals(PointIterType iter,const size_t numRadial,const size_t numCapAxial,const ScalarType bottomRadius,const ScalarType topRadius,const ScalarType height,const GfMatrix4d * framePtr=nullptr)
```

AST · строки 188–202

```
197 Объявляет — constexpr ScalarType sweep = 360;
199 Вызывает GenerateNormals(iter, numRadial, numCapAxial, bottomRadius, topRadius, height, sweep, framePtr)
```

<a id="sym-769488"></a>

## GeomUtilCapsuleMeshGenerator::GenerateNormals

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/capsuleMeshGenerator.h, строка 208 · function

```
void GeomUtilCapsuleMeshGenerator::GenerateNormals(PointIterType iter,const size_t numRadial,const size_t numCapAxial,const ScalarType bottomRadius,const ScalarType topRadius,const ScalarType height,const ScalarType sweepDegrees,const GfMatrix4d * framePtr=nullptr)
```

AST · строки 208–225

```
218 Операция — using PointType = typename std::iterator_traits<PointIterType>::value_type;
221 Вызывает _GenerateNormalsImpl(numRadial, numCapAxial, bottomRadius, topRadius, height, sweepDegrees, framePtr ? _PointWriter<PointType>(iter, framePtr) : _PointWriter<PointType>(iter))
```

<a id="sym-769489"></a>

## GeomUtilCapsuleMeshGenerator::_ComputeNumBottomCapAxial

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/capsuleMeshGenerator.h, строка 232 · prototype

```
size_t GeomUtilCapsuleMeshGenerator::_ComputeNumBottomCapAxial(const size_t numCapAxial,const ScalarType latitudeRange)
```

Реализация для этой записи пока не установлена.

<a id="sym-769490"></a>

## GeomUtilCapsuleMeshGenerator::_ComputeNumTopCapAxial

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/capsuleMeshGenerator.h, строка 236 · prototype

```
size_t GeomUtilCapsuleMeshGenerator::_ComputeNumTopCapAxial(const size_t numCapAxial,const size_t numBottomCapAxial)
```

Реализация для этой записи пока не установлена.

<a id="sym-769491"></a>

## GeomUtilCapsuleMeshGenerator::_GeneratePointsImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/capsuleMeshGenerator.h, строка 241 · prototype

```
void GeomUtilCapsuleMeshGenerator::_GeneratePointsImpl(const size_t numRadial,const size_t numCapAxial,const typename PointType::ScalarType bottomRadius,const typename PointType::ScalarType topRadius,const typename PointType::ScalarType height,const typename PointType::ScalarType sweep,const _PointWriter<PointType> & ptWriter)
```

Реализация для этой записи пока не установлена.

<a id="sym-769492"></a>

## GeomUtilCapsuleMeshGenerator::_GenerateNormalsImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/capsuleMeshGenerator.h, строка 251 · prototype

```
void GeomUtilCapsuleMeshGenerator::_GenerateNormalsImpl(const size_t numRadial,const size_t numCapAxial,const typename PointType::ScalarType bottomRadius,const typename PointType::ScalarType topRadius,const typename PointType::ScalarType height,const typename PointType::ScalarType sweep,const _PointWriter<PointType> & ptWriter)
```

Реализация для этой записи пока не установлена.

<a id="sym-769493"></a>

## GeomUtilConeMeshGenerator::ComputeNumPoints

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/coneMeshGenerator.h, строка 66 · prototype

```
GEOMUTIL_API size_t GeomUtilConeMeshGenerator::ComputeNumPoints(const size_t numRadial,const bool closedSweep=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-769494"></a>

## GeomUtilConeMeshGenerator::ComputeNumNormals

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/coneMeshGenerator.h, строка 70 · function

```
size_t GeomUtilConeMeshGenerator::ComputeNumNormals(const size_t numRadial,const bool closedSweep=true)
```

Возвращает результат ComputeNumPoints с аргументами numRadial, closedSweep. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–76

```
75 Возвращает ComputeNumPoints(numRadial, closedSweep)
```

<a id="sym-769495"></a>

## GeomUtilConeMeshGenerator::GetNormalsInterpolation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/coneMeshGenerator.h, строка 78 · function

```
TfToken GeomUtilConeMeshGenerator::GetNormalsInterpolation()
```

AST · строки 78–82

```
81 Возвращает GeomUtilInterpolationTokens->vertex
```

<a id="sym-769496"></a>

## GeomUtilConeMeshGenerator::GenerateTopology

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/coneMeshGenerator.h, строка 85 · prototype

```
GEOMUTIL_API PxOsdMeshTopology GeomUtilConeMeshGenerator::GenerateTopology(const size_t numRadial,const bool closedSweep=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-769497"></a>

## GeomUtilConeMeshGenerator::GeneratePoints

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/coneMeshGenerator.h, строка 93 · function

```
void GeomUtilConeMeshGenerator::GeneratePoints(PointIterType iter,const size_t numRadial,const ScalarType radius,const ScalarType height,const GfMatrix4d * framePtr=nullptr)
```

AST · строки 93–102

```
100 Объявляет — constexpr ScalarType sweep = 360;
101 Вызывает GeneratePoints(iter, numRadial, radius, height, sweep, framePtr)
```

<a id="sym-769498"></a>

## GeomUtilConeMeshGenerator::GeneratePoints

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/coneMeshGenerator.h, строка 108 · function

```
void GeomUtilConeMeshGenerator::GeneratePoints(PointIterType iter,const size_t numRadial,const ScalarType radius,const ScalarType height,const ScalarType sweepDegrees,const GfMatrix4d * framePtr=nullptr)
```

AST · строки 108–122

```
116 Операция — using PointType = typename std::iterator_traits<PointIterType>::value_type;
119 Вызывает _GeneratePointsImpl(numRadial, radius, height, sweepDegrees, framePtr ? _PointWriter<PointType>(iter, framePtr) : _PointWriter<PointType>(iter))
```

<a id="sym-769499"></a>

## GeomUtilConeMeshGenerator::GenerateNormals

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/coneMeshGenerator.h, строка 130 · function

```
void GeomUtilConeMeshGenerator::GenerateNormals(PointIterType iter,const size_t numRadial,const ScalarType radius,const ScalarType height,const GfMatrix4d * framePtr=nullptr)
```

AST · строки 130–139

```
137 Объявляет — constexpr ScalarType sweep = 360;
138 Вызывает GenerateNormals(iter, numRadial, radius, height, sweep, framePtr)
```

<a id="sym-769500"></a>

## GeomUtilConeMeshGenerator::GenerateNormals

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/coneMeshGenerator.h, строка 145 · function

```
void GeomUtilConeMeshGenerator::GenerateNormals(PointIterType iter,const size_t numRadial,const ScalarType radius,const ScalarType height,const ScalarType sweepDegrees,const GfMatrix4d * framePtr=nullptr)
```

AST · строки 145–159

```
153 Операция — using PointType = typename std::iterator_traits<PointIterType>::value_type;
156 Вызывает _GenerateNormalsImpl(numRadial, radius, height, sweepDegrees, framePtr ? _PointWriter<PointType>(iter, framePtr) : _PointWriter<PointType>(iter))
```

<a id="sym-769501"></a>

## GeomUtilConeMeshGenerator::_GeneratePointsImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/coneMeshGenerator.h, строка 166 · prototype

```
void GeomUtilConeMeshGenerator::_GeneratePointsImpl(const size_t numRadial,const typename PointType::ScalarType radius,const typename PointType::ScalarType height,const typename PointType::ScalarType sweepDegrees,const _PointWriter<PointType> & ptWriter)
```

Реализация для этой записи пока не установлена.

<a id="sym-769502"></a>

## GeomUtilConeMeshGenerator::_GenerateNormalsImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/coneMeshGenerator.h, строка 174 · prototype

```
void GeomUtilConeMeshGenerator::_GenerateNormalsImpl(const size_t numRadial,const typename PointType::ScalarType radius,const typename PointType::ScalarType height,const typename PointType::ScalarType sweepDegrees,const _PointWriter<PointType> & ptWriter)
```

Реализация для этой записи пока не установлена.

<a id="sym-769503"></a>

## GeomUtilCuboidMeshGenerator::ComputeNumPoints

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/cuboidMeshGenerator.h, строка 55 · prototype

```
GEOMUTIL_API size_t GeomUtilCuboidMeshGenerator::ComputeNumPoints()
```

Реализация для этой записи пока не установлена.

<a id="sym-769504"></a>

## GeomUtilCuboidMeshGenerator::ComputeNumNormals

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/cuboidMeshGenerator.h, строка 57 · function

```
size_t GeomUtilCuboidMeshGenerator::ComputeNumNormals()
```

AST · строки 57–61

```
60 Возвращает 6
```

<a id="sym-769505"></a>

## GeomUtilCuboidMeshGenerator::GetNormalsInterpolation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/cuboidMeshGenerator.h, строка 63 · function

```
TfToken GeomUtilCuboidMeshGenerator::GetNormalsInterpolation()
```

AST · строки 63–67

```
66 Возвращает GeomUtilInterpolationTokens->uniform
```

<a id="sym-769506"></a>

## GeomUtilCuboidMeshGenerator::GenerateTopology

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/cuboidMeshGenerator.h, строка 70 · prototype

```
GEOMUTIL_API PxOsdMeshTopology GeomUtilCuboidMeshGenerator::GenerateTopology()
```

Реализация для этой записи пока не установлена.

<a id="sym-769507"></a>

## GeomUtilCuboidMeshGenerator::GeneratePoints

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/cuboidMeshGenerator.h, строка 76 · function

```
void GeomUtilCuboidMeshGenerator::GeneratePoints(PointIterType iter,const ScalarType xLength,const ScalarType yLength,const ScalarType zLength,const GfMatrix4d * framePtr=nullptr)
```

AST · строки 76–89

```
83 Операция — using PointType = typename std::iterator_traits<PointIterType>::value_type;
86 Вызывает _GeneratePointsImpl(xLength, yLength, zLength, framePtr ? _PointWriter<PointType>(iter, framePtr) : _PointWriter<PointType>(iter))
```

<a id="sym-769508"></a>

## GeomUtilCuboidMeshGenerator::GenerateNormals

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/cuboidMeshGenerator.h, строка 96 · function

```
void GeomUtilCuboidMeshGenerator::GenerateNormals(PointIterType iter,const GfMatrix4d * framePtr=nullptr)
```

AST · строки 96–106

```
100 Операция — using PointType = typename std::iterator_traits<PointIterType>::value_type;
103 Вызывает _GenerateNormalsImpl( framePtr ? _PointWriter<PointType>(iter, framePtr) : _PointWriter<PointType>(iter))
```

<a id="sym-769509"></a>

## GeomUtilCuboidMeshGenerator::_GeneratePointsImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/cuboidMeshGenerator.h, строка 113 · prototype

```
void GeomUtilCuboidMeshGenerator::_GeneratePointsImpl(const typename PointType::ScalarType xLength,const typename PointType::ScalarType yLength,const typename PointType::ScalarType zLength,const _PointWriter<PointType> & ptWriter)
```

Реализация для этой записи пока не установлена.

<a id="sym-769510"></a>

## GeomUtilCuboidMeshGenerator::_GenerateNormalsImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/cuboidMeshGenerator.h, строка 120 · prototype

```
void GeomUtilCuboidMeshGenerator::_GenerateNormalsImpl(const _PointWriter<PointType> & ptWriter)
```

Реализация для этой записи пока не установлена.

<a id="sym-769511"></a>

## GeomUtilCylinderMeshGenerator::ComputeNumPoints

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/cylinderMeshGenerator.h, строка 70 · prototype

```
GEOMUTIL_API size_t GeomUtilCylinderMeshGenerator::ComputeNumPoints(const size_t numRadial,const bool closedSweep=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-769512"></a>

## GeomUtilCylinderMeshGenerator::ComputeNumNormals

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/cylinderMeshGenerator.h, строка 74 · function

```
size_t GeomUtilCylinderMeshGenerator::ComputeNumNormals(const size_t numRadial,const bool closedSweep=true)
```

Возвращает результат ComputeNumPoints с аргументами numRadial, closedSweep. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–80

```
79 Возвращает ComputeNumPoints(numRadial, closedSweep)
```

<a id="sym-769513"></a>

## GeomUtilCylinderMeshGenerator::GetNormalsInterpolation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/cylinderMeshGenerator.h, строка 82 · function

```
TfToken GeomUtilCylinderMeshGenerator::GetNormalsInterpolation()
```

AST · строки 82–86

```
85 Возвращает GeomUtilInterpolationTokens->vertex
```

<a id="sym-769514"></a>

## GeomUtilCylinderMeshGenerator::GenerateTopology

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/cylinderMeshGenerator.h, строка 89 · prototype

```
GEOMUTIL_API PxOsdMeshTopology GeomUtilCylinderMeshGenerator::GenerateTopology(const size_t numRadial,const bool closedSweep=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-769515"></a>

## GeomUtilCylinderMeshGenerator::GeneratePoints

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/cylinderMeshGenerator.h, строка 97 · function

```
void GeomUtilCylinderMeshGenerator::GeneratePoints(PointIterType iter,const size_t numRadial,const ScalarType radius,const ScalarType height,const GfMatrix4d * framePtr=nullptr)
```

Передаёт управление GeneratePoints с аргументами iter, numRadial, /* bottomRadius = */ radius, /* topRadius = */ radius, height, framePtr. Сам вызов записан как отдельная инструкция.

AST · строки 97–108

```
104 Вызывает GeneratePoints(iter, numRadial, /* bottomRadius = */ radius, /* topRadius = */ radius, height, framePtr)
```

<a id="sym-769516"></a>

## GeomUtilCylinderMeshGenerator::GeneratePoints

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/cylinderMeshGenerator.h, строка 114 · function

```
void GeomUtilCylinderMeshGenerator::GeneratePoints(PointIterType iter,const size_t numRadial,const ScalarType bottomRadius,const ScalarType topRadius,const ScalarType height,const GfMatrix4d * framePtr=nullptr)
```

AST · строки 114–127

```
122 Объявляет — constexpr ScalarType sweep = 360;
124 Вызывает GeneratePoints(iter, numRadial, bottomRadius, topRadius, height, sweep, framePtr)
```

<a id="sym-769517"></a>

## GeomUtilCylinderMeshGenerator::GeneratePoints

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/cylinderMeshGenerator.h, строка 133 · function

```
void GeomUtilCylinderMeshGenerator::GeneratePoints(PointIterType iter,const size_t numRadial,const ScalarType bottomRadius,const ScalarType topRadius,const ScalarType height,const ScalarType sweepDegrees,const GfMatrix4d * framePtr=nullptr)
```

AST · строки 133–149

```
142 Операция — using PointType = typename std::iterator_traits<PointIterType>::value_type;
145 Вызывает _GeneratePointsImpl(numRadial, bottomRadius, topRadius, height, sweepDegrees, framePtr ? _PointWriter<PointType>(iter, framePtr) : _PointWriter<PointType>(iter))
```

<a id="sym-769518"></a>

## GeomUtilCylinderMeshGenerator::GenerateNormals

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/cylinderMeshGenerator.h, строка 157 · function

```
void GeomUtilCylinderMeshGenerator::GenerateNormals(PointIterType iter,const size_t numRadial,const ScalarType radius,const ScalarType height,const GfMatrix4d * framePtr=nullptr)
```

Передаёт управление GenerateNormals с аргументами iter, numRadial, /* bottomRadius = */ radius, /* topRadius = */ radius, height, framePtr. Сам вызов записан как отдельная инструкция.

AST · строки 157–168

```
164 Вызывает GenerateNormals(iter, numRadial, /* bottomRadius = */ radius, /* topRadius = */ radius, height, framePtr)
```

<a id="sym-769519"></a>

## GeomUtilCylinderMeshGenerator::GenerateNormals

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/cylinderMeshGenerator.h, строка 174 · function

```
void GeomUtilCylinderMeshGenerator::GenerateNormals(PointIterType iter,const size_t numRadial,const ScalarType bottomRadius,const ScalarType topRadius,const ScalarType height,const GfMatrix4d * framePtr=nullptr)
```

AST · строки 174–186

```
182 Объявляет — constexpr ScalarType sweep = 360;
183 Вызывает GenerateNormals(iter, numRadial, bottomRadius, topRadius, height, sweep, framePtr)
```

<a id="sym-769520"></a>

## GeomUtilCylinderMeshGenerator::GenerateNormals

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/cylinderMeshGenerator.h, строка 192 · function

```
void GeomUtilCylinderMeshGenerator::GenerateNormals(PointIterType iter,const size_t numRadial,const ScalarType bottomRadius,const ScalarType topRadius,const ScalarType height,const ScalarType sweepDegrees,const GfMatrix4d * framePtr=nullptr)
```

AST · строки 192–208

```
201 Операция — using PointType = typename std::iterator_traits<PointIterType>::value_type;
204 Вызывает _GenerateNormalsImpl(numRadial, bottomRadius, topRadius, height, sweepDegrees, framePtr ? _PointWriter<PointType>(iter, framePtr) : _PointWriter<PointType>(iter))
```

<a id="sym-769521"></a>

## GeomUtilCylinderMeshGenerator::_GeneratePointsImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/cylinderMeshGenerator.h, строка 215 · prototype

```
void GeomUtilCylinderMeshGenerator::_GeneratePointsImpl(const size_t numRadial,const typename PointType::ScalarType bottomRadius,const typename PointType::ScalarType topRadius,const typename PointType::ScalarType height,const typename PointType::ScalarType sweepDegrees,const _PointWriter<PointType> & ptWriter)
```

Реализация для этой записи пока не установлена.

<a id="sym-769522"></a>

## GeomUtilCylinderMeshGenerator::_GenerateNormalsImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/cylinderMeshGenerator.h, строка 224 · prototype

```
void GeomUtilCylinderMeshGenerator::_GenerateNormalsImpl(const size_t numRadial,const typename PointType::ScalarType bottomRadius,const typename PointType::ScalarType topRadius,const typename PointType::ScalarType height,const typename PointType::ScalarType sweep,const _PointWriter<PointType> & ptWriter)
```

Реализация для этой записи пока не установлена.

<a id="sym-769523"></a>

## GeomUtilDiskMeshGenerator::ComputeNumPoints

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/diskMeshGenerator.h, строка 58 · prototype

```
GEOMUTIL_API size_t GeomUtilDiskMeshGenerator::ComputeNumPoints(const size_t numRadial,const bool closedSweep=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-769524"></a>

## GeomUtilDiskMeshGenerator::ComputeNumNormals

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/diskMeshGenerator.h, строка 62 · function

```
size_t GeomUtilDiskMeshGenerator::ComputeNumNormals()
```

AST · строки 62–66

```
65 Возвращает 1
```

<a id="sym-769525"></a>

## GeomUtilDiskMeshGenerator::GetNormalsInterpolation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/diskMeshGenerator.h, строка 68 · function

```
TfToken GeomUtilDiskMeshGenerator::GetNormalsInterpolation()
```

AST · строки 68–72

```
71 Возвращает GeomUtilInterpolationTokens->constant
```

<a id="sym-769526"></a>

## GeomUtilDiskMeshGenerator::GenerateTopology

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/diskMeshGenerator.h, строка 75 · prototype

```
GEOMUTIL_API PxOsdMeshTopology GeomUtilDiskMeshGenerator::GenerateTopology(const size_t numRadial,const bool closedSweep=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-769527"></a>

## GeomUtilDiskMeshGenerator::GeneratePoints

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/diskMeshGenerator.h, строка 83 · function

```
void GeomUtilDiskMeshGenerator::GeneratePoints(PointIterType iter,const size_t numRadial,const ScalarType radius,const GfMatrix4d * framePtr=nullptr)
```

AST · строки 83–93

```
89 Объявляет — constexpr ScalarType sweep = 360;
91 Вызывает GeneratePoints(iter, numRadial, radius, sweep, framePtr)
```

<a id="sym-769528"></a>

## GeomUtilDiskMeshGenerator::GeneratePoints

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/diskMeshGenerator.h, строка 99 · function

```
void GeomUtilDiskMeshGenerator::GeneratePoints(PointIterType iter,const size_t numRadial,const ScalarType radius,const ScalarType sweepDegrees,const GfMatrix4d * framePtr=nullptr)
```

AST · строки 99–112

```
106 Операция — using PointType = typename std::iterator_traits<PointIterType>::value_type;
109 Вызывает _GeneratePointsImpl(numRadial, radius, sweepDegrees, framePtr ? _PointWriter<PointType>(iter, framePtr) : _PointWriter<PointType>(iter))
```

<a id="sym-769529"></a>

## GeomUtilDiskMeshGenerator::GenerateNormals

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/diskMeshGenerator.h, строка 119 · function

```
void GeomUtilDiskMeshGenerator::GenerateNormals(PointIterType iter,const GfMatrix4d * framePtr=nullptr)
```

AST · строки 119–129

```
123 Операция — using PointType = typename std::iterator_traits<PointIterType>::value_type;
126 Вызывает _GenerateNormalsImpl( framePtr ? _PointWriter<PointType>(iter, framePtr) : _PointWriter<PointType>(iter))
```

<a id="sym-769530"></a>

## GeomUtilDiskMeshGenerator::_GeneratePointsImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/diskMeshGenerator.h, строка 136 · prototype

```
void GeomUtilDiskMeshGenerator::_GeneratePointsImpl(const size_t numRadial,const typename PointType::ScalarType radius,const typename PointType::ScalarType sweepDegrees,const _PointWriter<PointType> & ptWriter)
```

Реализация для этой записи пока не установлена.

<a id="sym-769531"></a>

## GeomUtilDiskMeshGenerator::_GenerateNormalsImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/diskMeshGenerator.h, строка 143 · prototype

```
void GeomUtilDiskMeshGenerator::_GenerateNormalsImpl(const _PointWriter<PointType> & ptWriter)
```

Реализация для этой записи пока не установлена.

<a id="sym-769532"></a>

## GeomUtilMeshGeneratorBase::GeomUtilMeshGeneratorBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/meshGeneratorBase.h, строка 68 · prototype

```
GeomUtilMeshGeneratorBase::GeomUtilMeshGeneratorBase()
```

Явное объявление · строки 68–68

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-769533"></a>

## GeomUtilMeshGeneratorBase::_PointWriter::_PointWriter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/meshGeneratorBase.h, строка 111 · function

```
GeomUtilMeshGeneratorBase::_PointWriter::_PointWriter(IterType & iter)
```

AST · строки 111–116

```
113 Инициализирует — : _writeFnPtr(&_PointWriter<PointType>::_WritePoint<IterType>) , _writeDirFnPtr(&_PointWriter<PointType>::_WriteDir<IterType>) , _untypedIterPtr(static_cast<void*>(&iter))
116 Пустое тело функции.
```

<a id="sym-769534"></a>

## GeomUtilMeshGeneratorBase::_PointWriter::_PointWriter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/meshGeneratorBase.h, строка 119 · function

```
GeomUtilMeshGeneratorBase::_PointWriter::_PointWriter(IterType & iter,const GfMatrix4d * const framePtr)
```

AST · строки 119–128

```
122 Инициализирует — : _writeFnPtr( &_PointWriter<PointType>::_TransformAndWritePoint<IterType>) , _writeDirFnPtr( &_PointWriter<PointType>::_TransformAndWriteDir<IterType>) , _untypedIterPtr(static_cast<void*>(&iter)) , _framePtr(framePtr)
128 Пустое тело функции.
```

<a id="sym-769535"></a>

## GeomUtilMeshGeneratorBase::_PointWriter::Write

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/meshGeneratorBase.h, строка 130 · function

```
void GeomUtilMeshGeneratorBase::_PointWriter::Write(const PointType & pt) const
```

AST с фрагментами · строки 130–134

```
133 Вызывает (this->*_writeFnPtr)(pt)
```

<a id="sym-769536"></a>

## GeomUtilMeshGeneratorBase::_PointWriter::WriteArc

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/meshGeneratorBase.h, строка 136 · function

```
void GeomUtilMeshGeneratorBase::_PointWriter::WriteArc(const typename PointType::ScalarType scaleXY,const std::vector<std::array<typename PointType::ScalarType,2>> & arcXY,const typename PointType::ScalarType arcZ) const
```

AST · строки 136–145

```
142 Перебор — for (const auto& xy : arcXY)
143   Вызывает Write(PointType(scaleXY * xy[0], scaleXY * xy[1], arcZ))
```

<a id="sym-769537"></a>

## GeomUtilMeshGeneratorBase::_PointWriter::WriteDir

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/meshGeneratorBase.h, строка 147 · function

```
void GeomUtilMeshGeneratorBase::_PointWriter::WriteDir(const PointType & dir) const
```

AST с фрагментами · строки 147–151

```
150 Вызывает (this->*_writeDirFnPtr)(dir)
```

<a id="sym-769538"></a>

## GeomUtilMeshGeneratorBase::_PointWriter::WriteArcDir

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/meshGeneratorBase.h, строка 153 · function

```
void GeomUtilMeshGeneratorBase::_PointWriter::WriteArcDir(const typename PointType::ScalarType scaleXY,const std::vector<std::array<typename PointType::ScalarType,2>> & arcXY,const typename PointType::ScalarType arcZ) const
```

AST · строки 153–162

```
159 Перебор — for (const auto& xy : arcXY)
160   Вызывает WriteDir(PointType(scaleXY * xy[0], scaleXY * xy[1], arcZ))
```

<a id="sym-769539"></a>

## GeomUtilMeshGeneratorBase::_PointWriter::_WritePoint

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/meshGeneratorBase.h, строка 166 · function

```
void GeomUtilMeshGeneratorBase::_PointWriter::_WritePoint(const PointType & pt) const
```

AST · строки 166–172

```
169 Объявляет — IterType& iter = *static_cast<IterType*>(_untypedIterPtr);
170 Записывает в *iter значение pt
171 Операция — ++iter
```

<a id="sym-769540"></a>

## GeomUtilMeshGeneratorBase::_PointWriter::_TransformAndWritePoint

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/meshGeneratorBase.h, строка 175 · function

```
void GeomUtilMeshGeneratorBase::_PointWriter::_TransformAndWritePoint(const PointType & pt) const
```

AST · строки 175–182

```
178 Объявляет — IterType& iter = *static_cast<IterType*>(_untypedIterPtr);
179 Операция — using OutType = typename std::remove_reference_t<decltype(*iter)>;
180 Записывает в *iter значение static_cast<OutType>(_framePtr->Transform(pt))
181 Операция — ++iter
```

<a id="sym-769541"></a>

## GeomUtilMeshGeneratorBase::_PointWriter::_WriteDir

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/meshGeneratorBase.h, строка 185 · function

```
void GeomUtilMeshGeneratorBase::_PointWriter::_WriteDir(const PointType & pt) const
```

AST · строки 185–191

```
188 Объявляет — IterType& iter = *static_cast<IterType*>(_untypedIterPtr);
189 Записывает в *iter значение pt
190 Операция — ++iter
```

<a id="sym-769542"></a>

## GeomUtilMeshGeneratorBase::_PointWriter::_TransformAndWriteDir

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/meshGeneratorBase.h, строка 194 · function

```
void GeomUtilMeshGeneratorBase::_PointWriter::_TransformAndWriteDir(const PointType & dir) const
```

AST · строки 194–201

```
197 Объявляет — IterType& iter = *static_cast<IterType*>(_untypedIterPtr);
198 Операция — using OutType = typename std::remove_reference_t<decltype(*iter)>;
199 Записывает в *iter значение static_cast<OutType>(_framePtr->TransformDir(dir))
200 Операция — ++iter
```

<a id="sym-769543"></a>

## GeomUtilMeshGeneratorBase::_GenerateCappedQuadTopology

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/meshGeneratorBase.h, строка 244 · prototype

```
PxOsdMeshTopology GeomUtilMeshGeneratorBase::_GenerateCappedQuadTopology(const size_t numRadial,const size_t numQuadStrips,const _CapStyle bottomCapStyle,const _CapStyle topCapStyle,const bool closedSweep)
```

Реализация для этой записи пока не установлена.

<a id="sym-769544"></a>

## GeomUtilMeshGeneratorBase::_ComputeNumRadialPoints

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/meshGeneratorBase.h, строка 256 · prototype

```
size_t GeomUtilMeshGeneratorBase::_ComputeNumRadialPoints(const size_t numRadial,const bool closedSweep)
```

Комментарий исходника

```
Subclasses that use the topology helper method above generate one or more
circular arcs during point generation.  The number of radial points on
each arc depends on the number of radial segments and whether the arc
is fully swept (i.e., a ring).
```

<a id="sym-769545"></a>

## GeomUtilMeshGeneratorBase::_ComputeNumCappedQuadTopologyPoints

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/meshGeneratorBase.h, строка 263 · prototype

```
size_t GeomUtilMeshGeneratorBase::_ComputeNumCappedQuadTopologyPoints(const size_t numRadial,const size_t numQuadStrips,const _CapStyle bottomCapStyle,const _CapStyle topCapStyle,const bool closedSweep)
```

Комментарий исходника

```
Subclasses that use the topology helper method above must generate points
forming circular arcs and this method will compute the total number of
points required for the topology generated using these same parameters.
```

<a id="sym-769546"></a>

## GeomUtilMeshGeneratorBase::_GenerateUnitArcXY

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/meshGeneratorBase.h, строка 274 · function

```
std::vector<std::array<ScalarType,2>> GeomUtilMeshGeneratorBase::_GenerateUnitArcXY(const size_t numRadial,const ScalarType sweepDegrees)
```

AST · строки 274–294

```
278 Объявляет — constexpr ScalarType twoPi = 2.0 * M_PI;
279 Объявляет — const ScalarType sweepRadians = GfDegreesToRadians(sweepDegrees);
280 Объявляет — const ScalarType sweep = GfClamp(sweepRadians, -twoPi, twoPi);
281 Объявляет — const bool closedSweep = GfIsClose(GfAbs(sweep), twoPi, 1e-6);
282 Объявляет — const size_t numPts = _ComputeNumRadialPoints(numRadial, closedSweep);
285 Объявляет — std::vector<std::array<ScalarType, 2>> result(numPts);
286 Цикл — for (size_t radIdx = 0; radIdx < numPts; ++radIdx)
288   Объявляет — const ScalarType longAngle = (ScalarType(radIdx) / ScalarType(numRadial)) * sweep;
290   Записывает в result[radIdx][0] значение cos(longAngle)
291   Записывает в result[radIdx][1] значение sin(longAngle)
293 Возвращает result
```

<a id="sym-769547"></a>

## GeomUtilMeshGeneratorBase::GeneratePoints

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/meshGeneratorBase.h, строка 308 · function

```
void GeomUtilMeshGeneratorBase::GeneratePoints(PointIterType iter,...)
```

AST · строки 308–314

```
311 Операция — static_assert(_IsGfVec3Iterator<PointIterType>::value, "This function only supports iterators to GfVec3f or GfVec3d " "objects.");
```

<a id="sym-769548"></a>

## GeomUtilMeshGeneratorBase::GenerateNormals

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/meshGeneratorBase.h, строка 326 · function

```
void GeomUtilMeshGeneratorBase::GenerateNormals(PointIterType iter,...)
```

AST · строки 326–332

```
329 Операция — static_assert(_IsGfVec3Iterator<PointIterType>::value, "This function only supports iterators to GfVec3f or GfVec3d " "objects.");
```

<a id="sym-769549"></a>

## GeomUtilPlaneMeshGenerator::ComputeNumPoints

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/planeMeshGenerator.h, строка 55 · prototype

```
GEOMUTIL_API size_t GeomUtilPlaneMeshGenerator::ComputeNumPoints()
```

Реализация для этой записи пока не установлена.

<a id="sym-769550"></a>

## GeomUtilPlaneMeshGenerator::ComputeNumNormals

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/planeMeshGenerator.h, строка 57 · function

```
size_t GeomUtilPlaneMeshGenerator::ComputeNumNormals()
```

AST · строки 57–61

```
60 Возвращает 1
```

<a id="sym-769551"></a>

## GeomUtilPlaneMeshGenerator::GetNormalsInterpolation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/planeMeshGenerator.h, строка 63 · function

```
TfToken GeomUtilPlaneMeshGenerator::GetNormalsInterpolation()
```

AST · строки 63–67

```
66 Возвращает GeomUtilInterpolationTokens->constant
```

<a id="sym-769552"></a>

## GeomUtilPlaneMeshGenerator::GenerateTopology

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/planeMeshGenerator.h, строка 70 · prototype

```
GEOMUTIL_API PxOsdMeshTopology GeomUtilPlaneMeshGenerator::GenerateTopology()
```

Реализация для этой записи пока не установлена.

<a id="sym-769553"></a>

## GeomUtilPlaneMeshGenerator::GeneratePoints

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/planeMeshGenerator.h, строка 76 · function

```
void GeomUtilPlaneMeshGenerator::GeneratePoints(PointIterType iter,const ScalarType xLength,const ScalarType yLength,const GfMatrix4d * framePtr=nullptr)
```

AST · строки 76–88

```
82 Операция — using PointType = typename std::iterator_traits<PointIterType>::value_type;
85 Вызывает _GeneratePointsImpl(xLength, yLength, framePtr ? _PointWriter<PointType>(iter, framePtr) : _PointWriter<PointType>(iter))
```

<a id="sym-769554"></a>

## GeomUtilPlaneMeshGenerator::GenerateNormals

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/planeMeshGenerator.h, строка 95 · function

```
void GeomUtilPlaneMeshGenerator::GenerateNormals(PointIterType iter,const GfMatrix4d * framePtr=nullptr)
```

AST · строки 95–105

```
99 Операция — using PointType = typename std::iterator_traits<PointIterType>::value_type;
102 Вызывает _GenerateNormalsImpl( framePtr ? _PointWriter<PointType>(iter, framePtr) : _PointWriter<PointType>(iter))
```

<a id="sym-769555"></a>

## GeomUtilPlaneMeshGenerator::_GeneratePointsImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/planeMeshGenerator.h, строка 112 · prototype

```
void GeomUtilPlaneMeshGenerator::_GeneratePointsImpl(const typename PointType::ScalarType xLength,const typename PointType::ScalarType yLength,const _PointWriter<PointType> & ptWriter)
```

Реализация для этой записи пока не установлена.

<a id="sym-769556"></a>

## GeomUtilPlaneMeshGenerator::_GenerateNormalsImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/planeMeshGenerator.h, строка 118 · prototype

```
void GeomUtilPlaneMeshGenerator::_GenerateNormalsImpl(const _PointWriter<PointType> & ptWriter)
```

Реализация для этой записи пока не установлена.

<a id="sym-769557"></a>

## GeomUtilSphereMeshGenerator::ComputeNumPoints

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/sphereMeshGenerator.h, строка 66 · prototype

```
GEOMUTIL_API size_t GeomUtilSphereMeshGenerator::ComputeNumPoints(const size_t numRadial,const size_t numAxial,const bool closedSweep=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-769558"></a>

## GeomUtilSphereMeshGenerator::ComputeNumNormals

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/sphereMeshGenerator.h, строка 71 · function

```
size_t GeomUtilSphereMeshGenerator::ComputeNumNormals(const size_t numRadial,const size_t numAxial,const bool closedSweep=true)
```

Возвращает результат ComputeNumPoints с аргументами numRadial, numAxial, closedSweep. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–78

```
77 Возвращает ComputeNumPoints(numRadial, numAxial, closedSweep)
```

<a id="sym-769559"></a>

## GeomUtilSphereMeshGenerator::GetNormalsInterpolation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/sphereMeshGenerator.h, строка 80 · function

```
TfToken GeomUtilSphereMeshGenerator::GetNormalsInterpolation()
```

AST · строки 80–84

```
83 Возвращает GeomUtilInterpolationTokens->vertex
```

<a id="sym-769560"></a>

## GeomUtilSphereMeshGenerator::GenerateTopology

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/sphereMeshGenerator.h, строка 87 · prototype

```
GEOMUTIL_API PxOsdMeshTopology GeomUtilSphereMeshGenerator::GenerateTopology(const size_t numRadial,const size_t numAxial,const bool closedSweep=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-769561"></a>

## GeomUtilSphereMeshGenerator::GeneratePoints

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/sphereMeshGenerator.h, строка 96 · function

```
void GeomUtilSphereMeshGenerator::GeneratePoints(PointIterType iter,const size_t numRadial,const size_t numAxial,const ScalarType radius,const GfMatrix4d * framePtr=nullptr)
```

AST · строки 96–105

```
103 Объявляет — constexpr ScalarType sweep = 360;
104 Вызывает GeneratePoints(iter, numRadial, numAxial, radius, sweep, framePtr)
```

<a id="sym-769562"></a>

## GeomUtilSphereMeshGenerator::GeneratePoints

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/sphereMeshGenerator.h, строка 111 · function

```
void GeomUtilSphereMeshGenerator::GeneratePoints(PointIterType iter,const size_t numRadial,const size_t numAxial,const ScalarType radius,const ScalarType sweepDegrees,const GfMatrix4d * framePtr=nullptr)
```

AST · строки 111–125

```
119 Операция — using PointType = typename std::iterator_traits<PointIterType>::value_type;
122 Вызывает _GeneratePointsImpl(numRadial, numAxial, radius, sweepDegrees, framePtr ? _PointWriter<PointType>(iter, framePtr) : _PointWriter<PointType>(iter))
```

<a id="sym-769563"></a>

## GeomUtilSphereMeshGenerator::GenerateNormals

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/sphereMeshGenerator.h, строка 132 · function

```
void GeomUtilSphereMeshGenerator::GenerateNormals(PointIterType iter,const size_t numRadial,const size_t numAxial,const GfMatrix4d * framePtr=nullptr)
```

AST · строки 132–143

```
138 Операция — using PointType = typename std::iterator_traits<PointIterType>::value_type;
141 Объявляет — constexpr typename PointType::ScalarType sweep = 360;
142 Вызывает GenerateNormals(iter, numRadial, numAxial, sweep, framePtr)
```

<a id="sym-769564"></a>

## GeomUtilSphereMeshGenerator::GenerateNormals

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/sphereMeshGenerator.h, строка 149 · function

```
void GeomUtilSphereMeshGenerator::GenerateNormals(PointIterType iter,const size_t numRadial,const size_t numAxial,const ScalarType sweepDegrees,const GfMatrix4d * framePtr=nullptr)
```

AST · строки 149–162

```
156 Операция — using PointType = typename std::iterator_traits<PointIterType>::value_type;
159 Вызывает _GenerateNormalsImpl(numRadial, numAxial, sweepDegrees, framePtr ? _PointWriter<PointType>(iter, framePtr) : _PointWriter<PointType>(iter))
```

<a id="sym-769565"></a>

## GeomUtilSphereMeshGenerator::_GeneratePointsImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/sphereMeshGenerator.h, строка 169 · prototype

```
void GeomUtilSphereMeshGenerator::_GeneratePointsImpl(const size_t numRadial,const size_t numAxial,const typename PointType::ScalarType radius,const typename PointType::ScalarType sweepDegrees,const _PointWriter<PointType> & ptWriter)
```

Реализация для этой записи пока не установлена.

<a id="sym-769566"></a>

## GeomUtilSphereMeshGenerator::_GenerateNormalsImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/sphereMeshGenerator.h, строка 177 · prototype

```
void GeomUtilSphereMeshGenerator::_GenerateNormalsImpl(const size_t numRadial,const size_t numAxial,const typename PointType::ScalarType sweepDegrees,const _PointWriter<PointType> & ptWriter)
```

Реализация для этой записи пока не установлена.

<a id="sym-769567"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/geomUtil/tokens.h, строка 24 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(GeomUtilInterpolationTokens,GEOMUTIL_API,GEOMUTIL_INTERPOLATION_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-769568"></a>

## GlfBindingMap::GlfBindingMap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/bindingMap.h, строка 29 · function

```
GlfBindingMap::GlfBindingMap()
```

AST · строки 29–32

```
30 Инициализирует — : _samplerBindingBaseIndex(0) , _uniformBindingBaseIndex(0)
32 Пустое тело функции.
```

<a id="sym-769569"></a>

## GlfBindingMap::GetSamplerUnit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/bindingMap.h, строка 35 · prototype

```
GLF_API int GlfBindingMap::GetSamplerUnit(std::string const & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-769570"></a>

## GlfBindingMap::GetSamplerUnit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/bindingMap.h, строка 37 · prototype

```
GLF_API int GlfBindingMap::GetSamplerUnit(TfToken const & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-769571"></a>

## GlfBindingMap::GetAttributeIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/bindingMap.h, строка 42 · prototype

```
GLF_API int GlfBindingMap::GetAttributeIndex(std::string const & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-769572"></a>

## GlfBindingMap::GetAttributeIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/bindingMap.h, строка 44 · prototype

```
GLF_API int GlfBindingMap::GetAttributeIndex(TfToken const & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-769573"></a>

## GlfBindingMap::GetUniformBinding

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/bindingMap.h, строка 47 · prototype

```
GLF_API int GlfBindingMap::GetUniformBinding(std::string const & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-769574"></a>

## GlfBindingMap::GetUniformBinding

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/bindingMap.h, строка 49 · prototype

```
GLF_API int GlfBindingMap::GetUniformBinding(TfToken const & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-769575"></a>

## GlfBindingMap::HasUniformBinding

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/bindingMap.h, строка 52 · prototype

```
GLF_API bool GlfBindingMap::HasUniformBinding(std::string const & name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-769576"></a>

## GlfBindingMap::HasUniformBinding

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/bindingMap.h, строка 54 · prototype

```
GLF_API bool GlfBindingMap::HasUniformBinding(TfToken const & name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-769577"></a>

## GlfBindingMap::GetNumSamplerBindings

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/bindingMap.h, строка 56 · function

```
int GlfBindingMap::GetNumSamplerBindings() const
```

AST · строки 56–58

```
57 Возвращает (int)_samplerBindings.size()
```

<a id="sym-769578"></a>

## GlfBindingMap::ClearAttribBindings

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/bindingMap.h, строка 60 · function

```
void GlfBindingMap::ClearAttribBindings()
```

Передаёт управление _attribBindings.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 60–62

```
61 Вызывает _attribBindings.clear()
```

<a id="sym-769579"></a>

## GlfBindingMap::ResetSamplerBindings

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/bindingMap.h, строка 74 · function

```
void GlfBindingMap::ResetSamplerBindings(int baseIndex)
```

AST · строки 74–77

```
75 Вызывает _samplerBindings.clear()
76 Записывает в _samplerBindingBaseIndex значение baseIndex
```

<a id="sym-769580"></a>

## GlfBindingMap::ResetUniformBindings

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/bindingMap.h, строка 79 · function

```
void GlfBindingMap::ResetUniformBindings(int baseIndex)
```

AST · строки 79–82

```
80 Вызывает _uniformBindings.clear()
81 Записывает в _uniformBindingBaseIndex значение baseIndex
```

<a id="sym-769581"></a>

## GlfBindingMap::AddAttribBinding

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/bindingMap.h, строка 86 · function

```
void GlfBindingMap::AddAttribBinding(TfToken const & name,int location)
```

AST · строки 86–88

```
87 Записывает в _attribBindings[name] значение location
```

<a id="sym-769582"></a>

## GlfBindingMap::GetAttributeBindings

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/bindingMap.h, строка 90 · function

```
BindingMap const & GlfBindingMap::GetAttributeBindings() const
```

Границы Ctags · строки 90–92

```
91 Возвращает _attribBindings
```

<a id="sym-769583"></a>

## GlfBindingMap::AssignSamplerUnitsToProgram

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/bindingMap.h, строка 95 · prototype

```
GLF_API void GlfBindingMap::AssignSamplerUnitsToProgram(GLuint program)
```

Реализация для этой записи пока не установлена.

<a id="sym-769584"></a>

## GlfBindingMap::AssignUniformBindingsToProgram

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/bindingMap.h, строка 98 · prototype

```
GLF_API void GlfBindingMap::AssignUniformBindingsToProgram(GLuint program)
```

Реализация для этой записи пока не установлена.

<a id="sym-769585"></a>

## GlfBindingMap::AddCustomBindings

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/bindingMap.h, строка 101 · prototype

```
GLF_API void GlfBindingMap::AddCustomBindings(GLuint program)
```

Реализация для этой записи пока не установлена.

<a id="sym-769586"></a>

## GlfBindingMap::Debug

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/bindingMap.h, строка 104 · prototype

```
GLF_API void GlfBindingMap::Debug() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769587"></a>

## GlfBindingMap::_AddActiveAttributeBindings

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/bindingMap.h, строка 107 · prototype

```
void GlfBindingMap::_AddActiveAttributeBindings(GLuint program)
```

Реализация для этой записи пока не установлена.

<a id="sym-769588"></a>

## GlfBindingMap::_AddActiveUniformBindings

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/bindingMap.h, строка 108 · prototype

```
void GlfBindingMap::_AddActiveUniformBindings(GLuint program)
```

Реализация для этой записи пока не установлена.

<a id="sym-769589"></a>

## GlfBindingMap::_AddActiveUniformBlockBindings

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/bindingMap.h, строка 109 · prototype

```
void GlfBindingMap::_AddActiveUniformBlockBindings(GLuint program)
```

Реализация для этой записи пока не установлена.

<a id="sym-769590"></a>

## GlfContextCaps::InitInstance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/contextCaps.h, строка 50 · prototype

```
GLF_API void GlfContextCaps::InitInstance()
```

Реализация для этой записи пока не установлена.

<a id="sym-769591"></a>

## GlfContextCaps::GetInstance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/contextCaps.h, строка 56 · prototype

```
GLF_API const GlfContextCaps & GlfContextCaps::GetInstance()
```

Реализация для этой записи пока не установлена.

<a id="sym-769592"></a>

## GlfContextCaps::_LoadCaps

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/contextCaps.h, строка 68 · prototype

```
void GlfContextCaps::_LoadCaps()
```

Реализация для этой записи пока не установлена.

<a id="sym-769593"></a>

## GlfContextCaps::GlfContextCaps

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/contextCaps.h, строка 69 · prototype

```
GlfContextCaps::GlfContextCaps()
```

Вхождение вызова · строки 69–69

```
69 В теле другой функции вызывается GlfContextCaps(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-769594"></a>

## GlfContextCaps::~GlfContextCaps

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/contextCaps.h, строка 70 · prototype

```
GlfContextCaps::~GlfContextCaps()
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-769595"></a>

## GlfContextCaps::GlfContextCaps

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/contextCaps.h, строка 73 · prototype

```
GlfContextCaps::GlfContextCaps(const GlfContextCaps &)
```

Явное объявление · строки 73–73

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-769596"></a>

## GlfContextCaps::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/contextCaps.h, строка 74 · prototype

```
GlfContextCaps & GlfContextCaps::operator =(const GlfContextCaps &)
```

Явное объявление · строки 74–74

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-769597"></a>

## GlfPostPendingGLErrors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/diagnostic.h, строка 31 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE GLF_API void GlfPostPendingGLErrors(std::string const & where=std::string (),int line=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-769598"></a>

## GlfRegisterDefaultDebugOutputMessageCallback

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/diagnostic.h, строка 36 · prototype

```
GLF_API void GlfRegisterDefaultDebugOutputMessageCallback()
```

Реализация для этой записи пока не установлена.

<a id="sym-769599"></a>

## GlfDefaultDebugOutputMessageCallback

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/diagnostic.h, строка 42 · prototype

```
GLF_API void GlfDefaultDebugOutputMessageCallback(GLenum source,GLenum type,GLuint id,GLenum severity,GLsizei length,char const * message,GLvoid const * userParam)
```

Реализация для этой записи пока не установлена.

<a id="sym-769600"></a>

## GlfDebugEnumToString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/diagnostic.h, строка 48 · prototype

```
GLF_API char const * GlfDebugEnumToString(GLenum debugEnum)
```

Реализация для этой записи пока не установлена.

<a id="sym-769601"></a>

## GlfDebugGroup::GlfDebugGroup

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/diagnostic.h, строка 71 · prototype

```
GLF_API GlfDebugGroup::GlfDebugGroup(char const * message)
```

Реализация для этой записи пока не установлена.

<a id="sym-769602"></a>

## GlfDebugGroup::~GlfDebugGroup

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/diagnostic.h, строка 75 · prototype

```
GLF_API GlfDebugGroup::~GlfDebugGroup()
```

Реализация для этой записи пока не установлена.

<a id="sym-769603"></a>

## GlfDebugGroup::GlfDebugGroup

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/diagnostic.h, строка 77 · prototype

```
GlfDebugGroup::GlfDebugGroup()
```

Явное объявление · строки 77–77

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-769604"></a>

## GlfDebugGroup::GlfDebugGroup

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/diagnostic.h, строка 78 · prototype

```
GlfDebugGroup::GlfDebugGroup(GlfDebugGroup const &)
```

Явное объявление · строки 78–78

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-769605"></a>

## GlfDebugGroup::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/diagnostic.h, строка 79 · prototype

```
GlfDebugGroup & GlfDebugGroup::operator =(GlfDebugGroup const &)
```

Явное объявление · строки 79–79

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-769606"></a>

## GlfDebugLabelBuffer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/diagnostic.h, строка 84 · prototype

```
GLF_API void GlfDebugLabelBuffer(GLuint id,char const * label)
```

Реализация для этой записи пока не установлена.

<a id="sym-769607"></a>

## GlfDebugLabelShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/diagnostic.h, строка 88 · prototype

```
GLF_API void GlfDebugLabelShader(GLuint id,char const * label)
```

Реализация для этой записи пока не установлена.

<a id="sym-769608"></a>

## GlfDebugLabelProgram

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/diagnostic.h, строка 92 · prototype

```
GLF_API void GlfDebugLabelProgram(GLuint id,char const * label)
```

Реализация для этой записи пока не установлена.

<a id="sym-769609"></a>

## GlfGLQueryObject::GlfGLQueryObject

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/diagnostic.h, строка 101 · prototype

```
GLF_API GlfGLQueryObject::GlfGLQueryObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-769610"></a>

## GlfGLQueryObject::~GlfGLQueryObject

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/diagnostic.h, строка 103 · prototype

```
GLF_API GlfGLQueryObject::~GlfGLQueryObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-769611"></a>

## GlfGLQueryObject::Begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/diagnostic.h, строка 112 · prototype

```
GLF_API void GlfGLQueryObject::Begin(GLenum target)
```

Реализация для этой записи пока не установлена.

<a id="sym-769612"></a>

## GlfGLQueryObject::BeginSamplesPassed

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/diagnostic.h, строка 118 · prototype

```
GLF_API void GlfGLQueryObject::BeginSamplesPassed()
```

Реализация для этой записи пока не установлена.

<a id="sym-769613"></a>

## GlfGLQueryObject::BeginPrimitivesGenerated

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/diagnostic.h, строка 124 · prototype

```
GLF_API void GlfGLQueryObject::BeginPrimitivesGenerated()
```

Реализация для этой записи пока не установлена.

<a id="sym-769614"></a>

## GlfGLQueryObject::BeginTimeElapsed

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/diagnostic.h, строка 130 · prototype

```
GLF_API void GlfGLQueryObject::BeginTimeElapsed()
```

Реализация для этой записи пока не установлена.

<a id="sym-769615"></a>

## GlfGLQueryObject::End

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/diagnostic.h, строка 134 · prototype

```
GLF_API void GlfGLQueryObject::End()
```

Реализация для этой записи пока не установлена.

<a id="sym-769616"></a>

## GlfGLQueryObject::GetResult

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/diagnostic.h, строка 139 · prototype

```
GLF_API int64_t GlfGLQueryObject::GetResult()
```

Реализация для этой записи пока не установлена.

<a id="sym-769617"></a>

## GlfGLQueryObject::GetResultNoWait

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/diagnostic.h, строка 144 · prototype

```
GLF_API int64_t GlfGLQueryObject::GetResultNoWait()
```

Реализация для этой записи пока не установлена.

<a id="sym-769618"></a>

## GlfGLQueryObject::GlfGLQueryObject

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/diagnostic.h, строка 146 · prototype

```
GlfGLQueryObject::GlfGLQueryObject(GlfGLQueryObject const &)
```

Явное объявление · строки 146–146

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-769619"></a>

## GlfGLQueryObject::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/diagnostic.h, строка 147 · prototype

```
GlfGLQueryObject & GlfGLQueryObject::operator =(GlfGLQueryObject const &)
```

Явное объявление · строки 147–147

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-769620"></a>

## TF_DECLARE_WEAK_AND_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/drawTarget.h, строка 32 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_WEAK_AND_REF_PTRS(GlfDrawTarget)
```

[Одноимённые определения макроса](macros.md#macro-1866)

<a id="sym-769621"></a>

## GlfDrawTarget::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/drawTarget.h, строка 58 · prototype

```
GLF_API GlfDrawTargetRefPtr GlfDrawTarget::New(GfVec2i const & size,bool requestMSAA=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-769622"></a>

## GlfDrawTarget::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/drawTarget.h, строка 70 · prototype

```
GLF_API GlfDrawTargetRefPtr GlfDrawTarget::New(GlfDrawTargetPtr const & drawtarget)
```

Реализация для этой записи пока не установлена.

<a id="sym-769623"></a>

## GlfDrawTarget::Attachment::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/drawTarget.h, строка 77 · prototype

```
GLF_API AttachmentRefPtr GlfDrawTarget::Attachment::New(int glIndex,GLenum format,GLenum type,GLenum internalFormat,GfVec2i size,unsigned int numSamples)
```

Реализация для этой записи пока не установлена.

<a id="sym-769624"></a>

## GlfDrawTarget::Attachment::~Attachment

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/drawTarget.h, строка 82 · prototype

```
GLF_API GlfDrawTarget::Attachment::~Attachment()
```

Реализация для этой записи пока не установлена.

<a id="sym-769625"></a>

## GlfDrawTarget::Attachment::GetGlTextureName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/drawTarget.h, строка 85 · prototype

```
GLuint GlfDrawTarget::Attachment::GetGlTextureName()
```

Комментарий исходника

```
Returns the GL texture index (can be used as any regular GL texture)
```

<a id="sym-769626"></a>

## GlfDrawTarget::Attachment::GetGlTextureMSName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/drawTarget.h, строка 88 · function

```
GLuint GlfDrawTarget::Attachment::GetGlTextureMSName() const
```

AST · строки 88–88

```
88 Возвращает _textureNameMS
```

<a id="sym-769627"></a>

## GlfDrawTarget::Attachment::GetFormat

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/drawTarget.h, строка 91 · function

```
GLenum GlfDrawTarget::Attachment::GetFormat() const
```

AST · строки 91–91

```
91 Возвращает _format
```

<a id="sym-769628"></a>

## GlfDrawTarget::Attachment::GetType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/drawTarget.h, строка 94 · function

```
GLenum GlfDrawTarget::Attachment::GetType() const
```

AST · строки 94–94

```
94 Возвращает _type
```

<a id="sym-769629"></a>

## GlfDrawTarget::Attachment::GetInternalFormat

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/drawTarget.h, строка 97 · function

```
GLenum GlfDrawTarget::Attachment::GetInternalFormat() const
```

AST · строки 97–97

```
97 Возвращает _internalFormat
```

<a id="sym-769630"></a>

## GlfDrawTarget::Attachment::GetAttach

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/drawTarget.h, строка 100 · function

```
int GlfDrawTarget::Attachment::GetAttach() const
```

AST · строки 100–100

```
100 Возвращает _glIndex
```

<a id="sym-769631"></a>

## GlfDrawTarget::Attachment::ResizeTexture

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/drawTarget.h, строка 104 · prototype

```
GLF_API void GlfDrawTarget::Attachment::ResizeTexture(const GfVec2i & size)
```

Реализация для этой записи пока не установлена.

<a id="sym-769632"></a>

## GlfDrawTarget::Attachment::GetBindings

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/drawTarget.h, строка 108 · prototype

```
GLF_API BindingVector GlfDrawTarget::Attachment::GetBindings(TfToken const & identifier,GLuint samplerName)
```

Реализация для этой записи пока не установлена.

<a id="sym-769633"></a>

## GlfDrawTarget::Attachment::GetTextureInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/drawTarget.h, строка 111 · prototype

```
GLF_API VtDictionary GlfDrawTarget::Attachment::GetTextureInfo(bool forceLoad)
```

Реализация для этой записи пока не установлена.

<a id="sym-769634"></a>

## GlfDrawTarget::Attachment::TouchContents

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/drawTarget.h, строка 117 · prototype

```
GLF_API void GlfDrawTarget::Attachment::TouchContents()
```

Реализация для этой записи пока не установлена.

<a id="sym-769635"></a>

## GlfDrawTarget::Attachment::Attachment

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/drawTarget.h, строка 120 · prototype

```
GlfDrawTarget::Attachment::Attachment(int glIndex,GLenum format,GLenum type,GLenum internalFormat,GfVec2i size,unsigned int numSamples)
```

Реализация для этой записи пока не установлена.

<a id="sym-769636"></a>

## GlfDrawTarget::Attachment::_GenTexture

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/drawTarget.h, строка 124 · prototype

```
void GlfDrawTarget::Attachment::_GenTexture()
```

Реализация для этой записи пока не установлена.

<a id="sym-769637"></a>

## GlfDrawTarget::Attachment::_DeleteTexture

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/drawTarget.h, строка 125 · prototype

```
void GlfDrawTarget::Attachment::_DeleteTexture()
```

Реализация для этой записи пока не установлена.

<a id="sym-769638"></a>

## GlfDrawTarget::AddAttachment

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/drawTarget.h, строка 147 · prototype

```
GLF_API void GlfDrawTarget::AddAttachment(std::string const & name,GLenum format,GLenum type,GLenum internalFormat)
```

Реализация для этой записи пока не установлена.

<a id="sym-769639"></a>

## GlfDrawTarget::DeleteAttachment

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/drawTarget.h, строка 152 · prototype

```
GLF_API void GlfDrawTarget::DeleteAttachment(std::string const & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-769640"></a>

## GlfDrawTarget::ClearAttachments

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/drawTarget.h, строка 156 · prototype

```
GLF_API void GlfDrawTarget::ClearAttachments()
```

Реализация для этой записи пока не установлена.

<a id="sym-769641"></a>

## GlfDrawTarget::CloneAttachments

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/drawTarget.h, строка 160 · prototype

```
GLF_API void GlfDrawTarget::CloneAttachments(GlfDrawTargetPtr const & drawtarget)
```

Реализация для этой записи пока не установлена.

<a id="sym-769642"></a>

## GlfDrawTarget::GetAttachments

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/drawTarget.h, строка 164 · prototype

```
GLF_API AttachmentsMap const & GlfDrawTarget::GetAttachments() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769643"></a>

## GlfDrawTarget::GetAttachment

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/drawTarget.h, строка 168 · prototype

```
GLF_API AttachmentRefPtr GlfDrawTarget::GetAttachment(std::string const & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-769644"></a>

## GlfDrawTarget::WriteToFile

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/drawTarget.h, строка 172 · prototype

```
GLF_API bool GlfDrawTarget::WriteToFile(std::string const & name,std::string const & filename,GfMatrix4d const & viewMatrix=GfMatrix4d (1),GfMatrix4d const & projectionMatrix=GfMatrix4d (1))
```

Реализация для этой записи пока не установлена.

<a id="sym-769645"></a>

## GlfDrawTarget::SetSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/drawTarget.h, строка 179 · prototype

```
GLF_API void GlfDrawTarget::SetSize(GfVec2i)
```

Реализация для этой записи пока не установлена.

<a id="sym-769646"></a>

## GlfDrawTarget::GetSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/drawTarget.h, строка 182 · function

```
GfVec2i const & GlfDrawTarget::GetSize() const
```

Границы Ctags · строки 182–182

```
182 Возвращает _size
```

<a id="sym-769647"></a>

## GlfDrawTarget::HasMSAA

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/drawTarget.h, строка 185 · function

```
bool GlfDrawTarget::HasMSAA() const
```

AST · строки 185–185

```
185 Возвращает (_numSamples > 1)
```

<a id="sym-769648"></a>

## GlfDrawTarget::GetFramebufferId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/drawTarget.h, строка 189 · prototype

```
GLF_API GLuint GlfDrawTarget::GetFramebufferId() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769649"></a>

## GlfDrawTarget::GetFramebufferMSId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/drawTarget.h, строка 193 · prototype

```
GLF_API GLuint GlfDrawTarget::GetFramebufferMSId() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769650"></a>

## GlfDrawTarget::Bind

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/drawTarget.h, строка 197 · prototype

```
GLF_API void GlfDrawTarget::Bind()
```

Реализация для этой записи пока не установлена.

<a id="sym-769651"></a>

## GlfDrawTarget::Unbind

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/drawTarget.h, строка 201 · prototype

```
GLF_API void GlfDrawTarget::Unbind()
```

Реализация для этой записи пока не установлена.

<a id="sym-769652"></a>

## GlfDrawTarget::IsBound

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/drawTarget.h, строка 205 · prototype

```
GLF_API bool GlfDrawTarget::IsBound() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769653"></a>

## GlfDrawTarget::Resolve

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/drawTarget.h, строка 210 · prototype

```
GLF_API void GlfDrawTarget::Resolve()
```

Реализация для этой записи пока не установлена.

<a id="sym-769654"></a>

## GlfDrawTarget::Resolve

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/drawTarget.h, строка 215 · prototype

```
GLF_API void GlfDrawTarget::Resolve(const std::vector<GlfDrawTarget * > & drawTargets)
```

Реализация для этой записи пока не установлена.

<a id="sym-769655"></a>

## GlfDrawTarget::TouchContents

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/drawTarget.h, строка 221 · prototype

```
GLF_API void GlfDrawTarget::TouchContents()
```

Реализация для этой записи пока не установлена.

<a id="sym-769656"></a>

## GlfDrawTarget::IsValid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/drawTarget.h, строка 227 · prototype

```
GLF_API bool GlfDrawTarget::IsValid(std::string * reason=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-769657"></a>

## GlfDrawTarget::GlfDrawTarget

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/drawTarget.h, строка 240 · prototype

```
GLF_API GlfDrawTarget::GlfDrawTarget(GfVec2i const & size,bool requestMSAA)
```

Реализация для этой записи пока не установлена.

<a id="sym-769658"></a>

## GlfDrawTarget::GlfDrawTarget

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/drawTarget.h, строка 243 · prototype

```
GLF_API GlfDrawTarget::GlfDrawTarget(GlfDrawTargetPtr const & drawtarget)
```

Реализация для этой записи пока не установлена.

<a id="sym-769659"></a>

## GlfDrawTarget::~GlfDrawTarget

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/drawTarget.h, строка 246 · prototype

```
GLF_API GlfDrawTarget::~GlfDrawTarget()
```

Реализация для этой записи пока не установлена.

<a id="sym-769660"></a>

## GlfDrawTarget::_GenFrameBuffer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/drawTarget.h, строка 249 · prototype

```
void GlfDrawTarget::_GenFrameBuffer()
```

Реализация для этой записи пока не установлена.

<a id="sym-769661"></a>

## GlfDrawTarget::_BindAttachment

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/drawTarget.h, строка 251 · prototype

```
void GlfDrawTarget::_BindAttachment(GlfDrawTarget::AttachmentRefPtr const & a)
```

Реализация для этой записи пока не установлена.

<a id="sym-769662"></a>

## GlfDrawTarget::_AllocAttachment

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/drawTarget.h, строка 253 · prototype

```
GLuint GlfDrawTarget::_AllocAttachment(GLenum format,GLenum type)
```

Реализация для этой записи пока не установлена.

<a id="sym-769663"></a>

## GlfDrawTarget::_GetAttachments

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/drawTarget.h, строка 255 · prototype

```
AttachmentsMap & GlfDrawTarget::_GetAttachments() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769664"></a>

## GlfDrawTarget::_DeleteAttachments

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/drawTarget.h, строка 257 · prototype

```
void GlfDrawTarget::_DeleteAttachments()
```

Реализация для этой записи пока не установлена.

<a id="sym-769665"></a>

## GlfDrawTarget::_AllocDepth

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/drawTarget.h, строка 259 · prototype

```
void GlfDrawTarget::_AllocDepth()
```

Реализация для этой записи пока не установлена.

<a id="sym-769666"></a>

## GlfDrawTarget::_Validate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/drawTarget.h, строка 261 · prototype

```
bool GlfDrawTarget::_Validate(std::string * reason=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-769667"></a>

## GlfDrawTarget::_SaveBindingState

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/drawTarget.h, строка 263 · prototype

```
void GlfDrawTarget::_SaveBindingState()
```

Реализация для этой записи пока не установлена.

<a id="sym-769668"></a>

## GlfDrawTarget::_RestoreBindingState

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/drawTarget.h, строка 265 · prototype

```
void GlfDrawTarget::_RestoreBindingState()
```

Реализация для этой записи пока не установлена.

<a id="sym-769669"></a>

## GlfDrawTarget::_Resolve

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/drawTarget.h, строка 267 · prototype

```
void GlfDrawTarget::_Resolve()
```

Реализация для этой записи пока не установлена.

<a id="sym-769670"></a>

## GlfGLContext::~GlfGLContext

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/glContext.h, строка 39 · prototype

```
GLF_API GlfGLContext::~GlfGLContext()
```

Реализация для этой записи пока не установлена.

<a id="sym-769671"></a>

## GlfGLContext::GlfGLContext

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/glContext.h, строка 42 · prototype

```
GlfGLContext::GlfGLContext(const GlfGLContext &)
```

Явное объявление · строки 42–42

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-769672"></a>

## GlfGLContext::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/glContext.h, строка 43 · prototype

```
GlfGLContext & GlfGLContext::operator =(const GlfGLContext &)
```

Явное объявление · строки 43–43

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-769673"></a>

## GlfGLContext::GetCurrentGLContext

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/glContext.h, строка 47 · prototype

```
GLF_API GlfGLContextSharedPtr GlfGLContext::GetCurrentGLContext()
```

Реализация для этой записи пока не установлена.

<a id="sym-769674"></a>

## GlfGLContext::GetSharedGLContext

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/glContext.h, строка 51 · prototype

```
GLF_API GlfGLContextSharedPtr GlfGLContext::GetSharedGLContext()
```

Реализация для этой записи пока не установлена.

<a id="sym-769675"></a>

## GlfGLContext::MakeCurrent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/glContext.h, строка 55 · prototype

```
GLF_API void GlfGLContext::MakeCurrent(const GlfGLContextSharedPtr & context)
```

Реализация для этой записи пока не установлена.

<a id="sym-769676"></a>

## GlfGLContext::AreSharing

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/glContext.h, строка 59 · prototype

```
GLF_API bool GlfGLContext::AreSharing(GlfGLContextSharedPtr const & context1,GlfGLContextSharedPtr const & context2)
```

Реализация для этой записи пока не установлена.

<a id="sym-769677"></a>

## GlfGLContext::IsInitialized

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/glContext.h, строка 64 · prototype

```
GLF_API bool GlfGLContext::IsInitialized()
```

Реализация для этой записи пока не установлена.

<a id="sym-769678"></a>

## GlfGLContext::IsCurrent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/glContext.h, строка 68 · prototype

```
GLF_API bool GlfGLContext::IsCurrent() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769679"></a>

## GlfGLContext::MakeCurrent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/glContext.h, строка 74 · prototype

```
void GlfGLContext::MakeCurrent()
```

Комментарий исходника

```
Makes this context current.

If the context is not valid this does nothing.
```

<a id="sym-769680"></a>

## GlfGLContext::DoneCurrent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/glContext.h, строка 79 · prototype

```
GLF_API void GlfGLContext::DoneCurrent()
```

Реализация для этой записи пока не установлена.

<a id="sym-769681"></a>

## GlfGLContext::IsSharing

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/glContext.h, строка 83 · prototype

```
GLF_API bool GlfGLContext::IsSharing(GlfGLContextSharedPtr const & otherContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-769682"></a>

## GlfGLContext::IsValid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/glContext.h, строка 86 · prototype

```
bool GlfGLContext::IsValid() const
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-769683"></a>

## GlfGLContext::CreateSharingContext

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/glContext.h, строка 99 · function

```
GlfGLContextSharedPtr GlfGLContext::CreateSharingContext()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 99–99

```
99 Возвращает nullptr
```

<a id="sym-769684"></a>

## GlfGLContext::GlfGLContext

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/glContext.h, строка 103 · prototype

```
GLF_API GlfGLContext::GlfGLContext()
```

Реализация для этой записи пока не установлена.

<a id="sym-769685"></a>

## GlfGLContext::_MakeCurrent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/glContext.h, строка 106 · prototype

```
void GlfGLContext::_MakeCurrent()
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-769686"></a>

## GlfGLContext::_IsSharing

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/glContext.h, строка 109 · prototype

```
bool GlfGLContext::_IsSharing(const GlfGLContextSharedPtr & rhs) const
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-769687"></a>

## GlfGLContext::_IsEqual

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/glContext.h, строка 112 · prototype

```
bool GlfGLContext::_IsEqual(const GlfGLContextSharedPtr & rhs) const
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-769688"></a>

## GlfGLContextScopeHolder::GlfGLContextScopeHolder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/glContext.h, строка 159 · prototype

```
GLF_API GlfGLContextScopeHolder::GlfGLContextScopeHolder(const GlfGLContextSharedPtr & newContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-769689"></a>

## GlfGLContextScopeHolder::~GlfGLContextScopeHolder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/glContext.h, строка 162 · prototype

```
GLF_API GlfGLContextScopeHolder::~GlfGLContextScopeHolder()
```

Реализация для этой записи пока не установлена.

<a id="sym-769690"></a>

## GlfGLContextScopeHolder::GlfGLContextScopeHolder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/glContext.h, строка 164 · prototype

```
GlfGLContextScopeHolder::GlfGLContextScopeHolder(const GlfGLContextScopeHolder &)
```

Явное объявление · строки 164–164

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-769691"></a>

## GlfGLContextScopeHolder::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/glContext.h, строка 165 · prototype

```
GlfGLContextScopeHolder & GlfGLContextScopeHolder::operator =(const GlfGLContextScopeHolder)
```

Явное объявление · строки 165–165

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-769692"></a>

## GlfGLContextScopeHolder::_MakeNewContextCurrent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/glContext.h, строка 169 · prototype

```
GLF_API void GlfGLContextScopeHolder::_MakeNewContextCurrent()
```

Реализация для этой записи пока не установлена.

<a id="sym-769693"></a>

## GlfGLContextScopeHolder::_RestoreOldContext

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/glContext.h, строка 171 · prototype

```
GLF_API void GlfGLContextScopeHolder::_RestoreOldContext()
```

Реализация для этой записи пока не установлена.

<a id="sym-769694"></a>

## GlfSharedGLContextScopeHolder::GlfSharedGLContextScopeHolder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/glContext.h, строка 222 · function

```
GlfSharedGLContextScopeHolder::GlfSharedGLContextScopeHolder()
```

AST · строки 222–226

```
222 Инициализирует — : GlfGLContextScopeHolder(_GetSharedContext())
224 Пустое тело функции.
```

<a id="sym-769695"></a>

## GlfSharedGLContextScopeHolder::_GetSharedContext

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/glContext.h, строка 229 · function

```
GlfGLContextSharedPtr GlfSharedGLContextScopeHolder::_GetSharedContext()
```

AST · строки 229–235

```
231 Если (GlfGLContext::IsInitialized() && ArchIsMainThread())
232   Возвращает GlfGLContext::GetSharedGLContext()
234 Возвращает GlfGLContextSharedPtr()
```

<a id="sym-769696"></a>

## GlfAnyGLContextScopeHolder::GlfAnyGLContextScopeHolder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/glContext.h, строка 289 · function

```
GlfAnyGLContextScopeHolder::GlfAnyGLContextScopeHolder()
```

AST · строки 289–293

```
289 Инициализирует — : GlfGLContextScopeHolder(_GetAnyContext())
291 Пустое тело функции.
```

<a id="sym-769697"></a>

## GlfAnyGLContextScopeHolder::_GetAnyContext

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/glContext.h, строка 296 · function

```
GlfGLContextSharedPtr GlfAnyGLContextScopeHolder::_GetAnyContext()
```

AST · строки 296–308

```
298 Если (GlfGLContext::IsInitialized() && ArchIsMainThread())
299   Объявляет — GlfGLContextSharedPtr const current = GlfGLContext::GetCurrentGLContext();
301   Если (!(current && current->IsValid() && current->IsSharing(GlfGLContext::GetSharedGLContext())))
304     Возвращает GlfGLContext::GetSharedGLContext()
307 Возвращает GlfGLContextSharedPtr()
```

<a id="sym-769698"></a>

## GlfGLContextRegistrationInterface::~GlfGLContextRegistrationInterface

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/glContext.h, строка 322 · prototype

```
GLF_API GlfGLContextRegistrationInterface::~GlfGLContextRegistrationInterface()
```

Реализация для этой записи пока не установлена.

<a id="sym-769699"></a>

## GlfGLContextRegistrationInterface::GlfGLContextRegistrationInterface

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/glContext.h, строка 325 · prototype

```
GlfGLContextRegistrationInterface::GlfGLContextRegistrationInterface(const GlfGLContextRegistrationInterface &)
```

Явное объявление · строки 325–325

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-769700"></a>

## GlfGLContextRegistrationInterface::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/glContext.h, строка 327 · prototype

```
GlfGLContextRegistrationInterface & GlfGLContextRegistrationInterface::operator =(const GlfGLContextRegistrationInterface &)
```

Явное объявление · строки 327–327

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-769701"></a>

## GlfGLContextRegistrationInterface::GetShared

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/glContext.h, строка 332 · prototype

```
GlfGLContextSharedPtr GlfGLContextRegistrationInterface::GetShared()
```

Явное объявление · строки 332–332

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-769702"></a>

## GlfGLContextRegistrationInterface::GetCurrent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/glContext.h, строка 339 · prototype

```
GlfGLContextSharedPtr GlfGLContextRegistrationInterface::GetCurrent()
```

Явное объявление · строки 339–339

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-769703"></a>

## GlfGLContextRegistrationInterface::GlfGLContextRegistrationInterface

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/glContext.h, строка 343 · prototype

```
GLF_API GlfGLContextRegistrationInterface::GlfGLContextRegistrationInterface()
```

Реализация для этой записи пока не установлена.

<a id="sym-769704"></a>

## GlfGLRawContext::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/glRawContext.h, строка 28 · prototype

```
GLF_API GlfGLRawContextSharedPtr GlfGLRawContext::New()
```

Реализация для этой записи пока не установлена.

<a id="sym-769705"></a>

## GlfGLRawContext::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/glRawContext.h, строка 32 · prototype

```
GLF_API GlfGLRawContextSharedPtr GlfGLRawContext::New(const GarchGLPlatformContextState &)
```

Реализация для этой записи пока не установлена.

<a id="sym-769706"></a>

## GlfGLRawContext::~GlfGLRawContext

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/glRawContext.h, строка 35 · prototype

```
GLF_API GlfGLRawContext::~GlfGLRawContext()
```

Реализация для этой записи пока не установлена.

<a id="sym-769707"></a>

## GlfGLRawContext::GetState

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/glRawContext.h, строка 38 · function

```
const GarchGLPlatformContextState & GlfGLRawContext::GetState() const
```

Границы Ctags · строки 38–38

```
38 Возвращает _state
```

<a id="sym-769708"></a>

## GlfGLRawContext::IsValid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/glRawContext.h, строка 42 · prototype

```
GLF_API bool GlfGLRawContext::IsValid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769709"></a>

## GlfGLRawContext::_MakeCurrent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/glRawContext.h, строка 47 · prototype

```
GLF_API void GlfGLRawContext::_MakeCurrent()
```

Реализация для этой записи пока не установлена.

<a id="sym-769710"></a>

## GlfGLRawContext::_IsSharing

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/glRawContext.h, строка 49 · prototype

```
GLF_API bool GlfGLRawContext::_IsSharing(const GlfGLContextSharedPtr & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-769711"></a>

## GlfGLRawContext::_IsEqual

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/glRawContext.h, строка 51 · prototype

```
GLF_API bool GlfGLRawContext::_IsEqual(const GlfGLContextSharedPtr & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-769712"></a>

## GlfGLRawContext::GlfGLRawContext

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/glRawContext.h, строка 54 · prototype

```
GlfGLRawContext::GlfGLRawContext(const GarchGLPlatformContextState &)
```

Реализация для этой записи пока не установлена.

<a id="sym-769713"></a>

## GlfHasExtensions

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/info.h, строка 24 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE GLF_API bool GlfHasExtensions(std::string const & extensions)
```

Реализация для этой записи пока не установлена.

<a id="sym-769714"></a>

## GlfSimpleLight::GlfSimpleLight

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLight.h, строка 32 · prototype

```
GLF_API GlfSimpleLight::GlfSimpleLight(GfVec4f const & position=GfVec4f (0.0,0.0,0.0,1.0))
```

Реализация для этой записи пока не установлена.

<a id="sym-769715"></a>

## GlfSimpleLight::~GlfSimpleLight

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLight.h, строка 34 · prototype

```
GLF_API GlfSimpleLight::~GlfSimpleLight()
```

Реализация для этой записи пока не установлена.

<a id="sym-769716"></a>

## GlfSimpleLight::GetTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLight.h, строка 37 · prototype

```
GLF_API GfMatrix4d const & GlfSimpleLight::GetTransform() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769717"></a>

## GlfSimpleLight::SetTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLight.h, строка 39 · prototype

```
GLF_API void GlfSimpleLight::SetTransform(GfMatrix4d const & mat)
```

Реализация для этой записи пока не установлена.

<a id="sym-769718"></a>

## GlfSimpleLight::GetAmbient

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLight.h, строка 43 · prototype

```
GLF_API GfVec4f const & GlfSimpleLight::GetAmbient() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769719"></a>

## GlfSimpleLight::SetAmbient

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLight.h, строка 45 · prototype

```
GLF_API void GlfSimpleLight::SetAmbient(GfVec4f const & ambient)
```

Реализация для этой записи пока не установлена.

<a id="sym-769720"></a>

## GlfSimpleLight::GetDiffuse

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLight.h, строка 49 · prototype

```
GLF_API GfVec4f const & GlfSimpleLight::GetDiffuse() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769721"></a>

## GlfSimpleLight::SetDiffuse

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLight.h, строка 51 · prototype

```
GLF_API void GlfSimpleLight::SetDiffuse(GfVec4f const & diffuse)
```

Реализация для этой записи пока не установлена.

<a id="sym-769722"></a>

## GlfSimpleLight::GetSpecular

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLight.h, строка 55 · prototype

```
GLF_API GfVec4f const & GlfSimpleLight::GetSpecular() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769723"></a>

## GlfSimpleLight::SetSpecular

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLight.h, строка 57 · prototype

```
GLF_API void GlfSimpleLight::SetSpecular(GfVec4f const & specular)
```

Реализация для этой записи пока не установлена.

<a id="sym-769724"></a>

## GlfSimpleLight::GetPosition

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLight.h, строка 60 · prototype

```
GLF_API GfVec4f const & GlfSimpleLight::GetPosition() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769725"></a>

## GlfSimpleLight::SetPosition

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLight.h, строка 62 · prototype

```
GLF_API void GlfSimpleLight::SetPosition(GfVec4f const & position)
```

Реализация для этой записи пока не установлена.

<a id="sym-769726"></a>

## GlfSimpleLight::GetSpotDirection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLight.h, строка 65 · prototype

```
GLF_API GfVec3f const & GlfSimpleLight::GetSpotDirection() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769727"></a>

## GlfSimpleLight::SetSpotDirection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLight.h, строка 67 · prototype

```
GLF_API void GlfSimpleLight::SetSpotDirection(GfVec3f const & spotDirection)
```

Реализация для этой записи пока не установлена.

<a id="sym-769728"></a>

## GlfSimpleLight::GetSpotCutoff

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLight.h, строка 70 · prototype

```
GLF_API float const & GlfSimpleLight::GetSpotCutoff() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769729"></a>

## GlfSimpleLight::SetSpotCutoff

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLight.h, строка 72 · prototype

```
GLF_API void GlfSimpleLight::SetSpotCutoff(float const & spotCutoff)
```

Реализация для этой записи пока не установлена.

<a id="sym-769730"></a>

## GlfSimpleLight::GetSpotFalloff

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLight.h, строка 75 · prototype

```
GLF_API float const & GlfSimpleLight::GetSpotFalloff() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769731"></a>

## GlfSimpleLight::SetSpotFalloff

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLight.h, строка 77 · prototype

```
GLF_API void GlfSimpleLight::SetSpotFalloff(float const & spotFalloff)
```

Реализация для этой записи пока не установлена.

<a id="sym-769732"></a>

## GlfSimpleLight::GetAttenuation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLight.h, строка 80 · prototype

```
GLF_API GfVec3f const & GlfSimpleLight::GetAttenuation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769733"></a>

## GlfSimpleLight::SetAttenuation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLight.h, строка 82 · prototype

```
GLF_API void GlfSimpleLight::SetAttenuation(GfVec3f const & attenuation)
```

Реализация для этой записи пока не установлена.

<a id="sym-769734"></a>

## GlfSimpleLight::GetShadowMatrices

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLight.h, строка 85 · prototype

```
GLF_API std::vector<GfMatrix4d> const & GlfSimpleLight::GetShadowMatrices() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769735"></a>

## GlfSimpleLight::SetShadowMatrices

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLight.h, строка 87 · prototype

```
GLF_API void GlfSimpleLight::SetShadowMatrices(std::vector<GfMatrix4d> const & matrix)
```

Реализация для этой записи пока не установлена.

<a id="sym-769736"></a>

## GlfSimpleLight::GetShadowResolution

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLight.h, строка 90 · prototype

```
GLF_API int GlfSimpleLight::GetShadowResolution() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769737"></a>

## GlfSimpleLight::SetShadowResolution

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLight.h, строка 92 · prototype

```
GLF_API void GlfSimpleLight::SetShadowResolution(int resolution)
```

Реализация для этой записи пока не установлена.

<a id="sym-769738"></a>

## GlfSimpleLight::GetShadowBias

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLight.h, строка 95 · prototype

```
GLF_API float GlfSimpleLight::GetShadowBias() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769739"></a>

## GlfSimpleLight::SetShadowBias

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLight.h, строка 97 · prototype

```
GLF_API void GlfSimpleLight::SetShadowBias(float bias)
```

Реализация для этой записи пока не установлена.

<a id="sym-769740"></a>

## GlfSimpleLight::GetShadowBlur

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLight.h, строка 100 · prototype

```
GLF_API float GlfSimpleLight::GetShadowBlur() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769741"></a>

## GlfSimpleLight::SetShadowBlur

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLight.h, строка 102 · prototype

```
GLF_API void GlfSimpleLight::SetShadowBlur(float blur)
```

Реализация для этой записи пока не установлена.

<a id="sym-769742"></a>

## GlfSimpleLight::GetShadowIndexStart

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLight.h, строка 105 · prototype

```
GLF_API int GlfSimpleLight::GetShadowIndexStart() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769743"></a>

## GlfSimpleLight::SetShadowIndexStart

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLight.h, строка 107 · prototype

```
GLF_API void GlfSimpleLight::SetShadowIndexStart(int shadowStart)
```

Реализация для этой записи пока не установлена.

<a id="sym-769744"></a>

## GlfSimpleLight::GetShadowIndexEnd

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLight.h, строка 110 · prototype

```
GLF_API int GlfSimpleLight::GetShadowIndexEnd() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769745"></a>

## GlfSimpleLight::SetShadowIndexEnd

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLight.h, строка 112 · prototype

```
GLF_API void GlfSimpleLight::SetShadowIndexEnd(int shadowEnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-769746"></a>

## GlfSimpleLight::HasShadow

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLight.h, строка 115 · prototype

```
GLF_API bool GlfSimpleLight::HasShadow() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769747"></a>

## GlfSimpleLight::SetHasShadow

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLight.h, строка 117 · prototype

```
GLF_API void GlfSimpleLight::SetHasShadow(bool hasShadow)
```

Реализация для этой записи пока не установлена.

<a id="sym-769748"></a>

## GlfSimpleLight::HasIntensity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLight.h, строка 120 · prototype

```
GLF_API bool GlfSimpleLight::HasIntensity() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769749"></a>

## GlfSimpleLight::SetHasIntensity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLight.h, строка 122 · prototype

```
GLF_API void GlfSimpleLight::SetHasIntensity(bool hasIntensity)
```

Реализация для этой записи пока не установлена.

<a id="sym-769750"></a>

## GlfSimpleLight::IsCameraSpaceLight

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLight.h, строка 125 · prototype

```
GLF_API bool GlfSimpleLight::IsCameraSpaceLight() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769751"></a>

## GlfSimpleLight::SetIsCameraSpaceLight

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLight.h, строка 128 · prototype

```
GLF_API void GlfSimpleLight::SetIsCameraSpaceLight(bool isCameraSpaceLight)
```

Реализация для этой записи пока не установлена.

<a id="sym-769752"></a>

## GlfSimpleLight::GetID

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLight.h, строка 130 · prototype

```
GLF_API SdfPath const & GlfSimpleLight::GetID() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769753"></a>

## GlfSimpleLight::SetID

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLight.h, строка 132 · prototype

```
GLF_API void GlfSimpleLight::SetID(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-769754"></a>

## GlfSimpleLight::IsDomeLight

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLight.h, строка 135 · prototype

```
GLF_API bool GlfSimpleLight::IsDomeLight() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769755"></a>

## GlfSimpleLight::SetIsDomeLight

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLight.h, строка 137 · prototype

```
GLF_API void GlfSimpleLight::SetIsDomeLight(bool isDomeLight)
```

Реализация для этой записи пока не установлена.

<a id="sym-769756"></a>

## GlfSimpleLight::GetDomeLightTextureFile

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLight.h, строка 144 · prototype

```
GLF_API const SdfAssetPath & GlfSimpleLight::GetDomeLightTextureFile() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769757"></a>

## GlfSimpleLight::SetDomeLightTextureFile

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLight.h, строка 146 · prototype

```
GLF_API void GlfSimpleLight::SetDomeLightTextureFile(const SdfAssetPath &)
```

Реализация для этой записи пока не установлена.

<a id="sym-769758"></a>

## GlfSimpleLight::GetPostSurfaceIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLight.h, строка 158 · prototype

```
GLF_API TfToken const & GlfSimpleLight::GetPostSurfaceIdentifier() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769759"></a>

## GlfSimpleLight::GetPostSurfaceShaderSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLight.h, строка 160 · prototype

```
GLF_API std::string const & GlfSimpleLight::GetPostSurfaceShaderSource() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769760"></a>

## GlfSimpleLight::GetPostSurfaceShaderParams

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLight.h, строка 162 · prototype

```
GLF_API VtUCharArray const & GlfSimpleLight::GetPostSurfaceShaderParams() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769761"></a>

## GlfSimpleLight::SetPostSurfaceParams

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLight.h, строка 165 · prototype

```
GLF_API void GlfSimpleLight::SetPostSurfaceParams(TfToken const & identifier,std::string const & shaderSource,VtUCharArray const & shaderParams)
```

Реализация для этой записи пока не установлена.

<a id="sym-769762"></a>

## GlfSimpleLight::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLight.h, строка 172 · prototype

```
GLF_API bool GlfSimpleLight::operator ==(GlfSimpleLight const & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-769763"></a>

## GlfSimpleLight::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLight.h, строка 174 · prototype

```
GLF_API bool GlfSimpleLight::operator !=(GlfSimpleLight const & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-769764"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLight.h, строка 215 · prototype

```
GLF_API std::ostream & operator <<(std::ostream & out,const GlfSimpleLight & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-769765"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLight.h, строка 221 · prototype

```
GLF_API std::ostream & operator <<(std::ostream & out,const GlfSimpleLightVector & pv)
```

Реализация для этой записи пока не установлена.

<a id="sym-769766"></a>

## TF_DECLARE_WEAK_AND_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLightingContext.h, строка 31 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_WEAK_AND_REF_PTRS(GlfBindingMap)
```

[Одноимённые определения макроса](macros.md#macro-1866)

<a id="sym-769767"></a>

## TF_DECLARE_WEAK_AND_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLightingContext.h, строка 32 · prototype

```
TF_DECLARE_WEAK_AND_REF_PTRS(GlfUniformBlock)
```

[Одноимённые определения макроса](macros.md#macro-1866)

<a id="sym-769768"></a>

## TF_DECLARE_WEAK_AND_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLightingContext.h, строка 33 · prototype

```
TF_DECLARE_WEAK_AND_REF_PTRS(GlfSimpleLightingContext)
```

[Одноимённые определения макроса](macros.md#macro-1866)

<a id="sym-769769"></a>

## TF_DECLARE_WEAK_AND_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLightingContext.h, строка 34 · prototype

```
TF_DECLARE_WEAK_AND_REF_PTRS(GlfSimpleShadowArray)
```

[Одноимённые определения макроса](macros.md#macro-1866)

<a id="sym-769770"></a>

## GlfSimpleLightingContext::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLightingContext.h, строка 41 · prototype

```
GLF_API GlfSimpleLightingContextRefPtr GlfSimpleLightingContext::New()
```

Реализация для этой записи пока не установлена.

<a id="sym-769771"></a>

## GlfSimpleLightingContext::SetLights

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLightingContext.h, строка 44 · prototype

```
GLF_API void GlfSimpleLightingContext::SetLights(GlfSimpleLightVector const & lights)
```

Реализация для этой записи пока не установлена.

<a id="sym-769772"></a>

## GlfSimpleLightingContext::GetLights

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLightingContext.h, строка 46 · prototype

```
GLF_API GlfSimpleLightVector const & GlfSimpleLightingContext::GetLights() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769773"></a>

## GlfSimpleLightingContext::GetNumLightsUsed

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLightingContext.h, строка 51 · prototype

```
GLF_API int GlfSimpleLightingContext::GetNumLightsUsed() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769774"></a>

## GlfSimpleLightingContext::ComputeNumShadowsUsed

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLightingContext.h, строка 56 · prototype

```
GLF_API int GlfSimpleLightingContext::ComputeNumShadowsUsed() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769775"></a>

## GlfSimpleLightingContext::SetShadows

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLightingContext.h, строка 59 · prototype

```
GLF_API void GlfSimpleLightingContext::SetShadows(GlfSimpleShadowArrayRefPtr const & shadows)
```

Реализация для этой записи пока не установлена.

<a id="sym-769776"></a>

## GlfSimpleLightingContext::GetShadows

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLightingContext.h, строка 61 · prototype

```
GLF_API GlfSimpleShadowArrayRefPtr const & GlfSimpleLightingContext::GetShadows() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769777"></a>

## GlfSimpleLightingContext::SetMaterial

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLightingContext.h, строка 64 · prototype

```
GLF_API void GlfSimpleLightingContext::SetMaterial(GlfSimpleMaterial const & material)
```

Реализация для этой записи пока не установлена.

<a id="sym-769778"></a>

## GlfSimpleLightingContext::GetMaterial

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLightingContext.h, строка 66 · prototype

```
GLF_API GlfSimpleMaterial const & GlfSimpleLightingContext::GetMaterial() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769779"></a>

## GlfSimpleLightingContext::SetSceneAmbient

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLightingContext.h, строка 69 · prototype

```
GLF_API void GlfSimpleLightingContext::SetSceneAmbient(GfVec4f const & sceneAmbient)
```

Реализация для этой записи пока не установлена.

<a id="sym-769780"></a>

## GlfSimpleLightingContext::GetSceneAmbient

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLightingContext.h, строка 71 · prototype

```
GLF_API GfVec4f const & GlfSimpleLightingContext::GetSceneAmbient() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769781"></a>

## GlfSimpleLightingContext::SetCamera

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLightingContext.h, строка 74 · prototype

```
GLF_API void GlfSimpleLightingContext::SetCamera(GfMatrix4d const & worldToViewMatrix,GfMatrix4d const & projectionMatrix)
```

Реализация для этой записи пока не установлена.

<a id="sym-769782"></a>

## GlfSimpleLightingContext::SetUseLighting

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLightingContext.h, строка 78 · prototype

```
GLF_API void GlfSimpleLightingContext::SetUseLighting(bool val)
```

Реализация для этой записи пока не установлена.

<a id="sym-769783"></a>

## GlfSimpleLightingContext::GetUseLighting

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLightingContext.h, строка 80 · prototype

```
GLF_API bool GlfSimpleLightingContext::GetUseLighting() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769784"></a>

## GlfSimpleLightingContext::GetUseShadows

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLightingContext.h, строка 84 · prototype

```
GLF_API bool GlfSimpleLightingContext::GetUseShadows() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769785"></a>

## GlfSimpleLightingContext::SetUseColorMaterialDiffuse

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLightingContext.h, строка 87 · prototype

```
GLF_API void GlfSimpleLightingContext::SetUseColorMaterialDiffuse(bool val)
```

Реализация для этой записи пока не установлена.

<a id="sym-769786"></a>

## GlfSimpleLightingContext::GetUseColorMaterialDiffuse

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLightingContext.h, строка 89 · prototype

```
GLF_API bool GlfSimpleLightingContext::GetUseColorMaterialDiffuse() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769787"></a>

## GlfSimpleLightingContext::InitUniformBlockBindings

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLightingContext.h, строка 92 · prototype

```
GLF_API void GlfSimpleLightingContext::InitUniformBlockBindings(GlfBindingMapPtr const & bindingMap) const
```

Реализация для этой записи пока не установлена.

<a id="sym-769788"></a>

## GlfSimpleLightingContext::InitSamplerUnitBindings

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLightingContext.h, строка 94 · prototype

```
GLF_API void GlfSimpleLightingContext::InitSamplerUnitBindings(GlfBindingMapPtr const & bindingMap) const
```

Реализация для этой записи пока не установлена.

<a id="sym-769789"></a>

## GlfSimpleLightingContext::BindUniformBlocks

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLightingContext.h, строка 97 · prototype

```
GLF_API void GlfSimpleLightingContext::BindUniformBlocks(GlfBindingMapPtr const & bindingMap)
```

Реализация для этой записи пока не установлена.

<a id="sym-769790"></a>

## GlfSimpleLightingContext::BindSamplers

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLightingContext.h, строка 99 · prototype

```
GLF_API void GlfSimpleLightingContext::BindSamplers(GlfBindingMapPtr const & bindingMap)
```

Реализация для этой записи пока не установлена.

<a id="sym-769791"></a>

## GlfSimpleLightingContext::UnbindSamplers

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLightingContext.h, строка 102 · prototype

```
GLF_API void GlfSimpleLightingContext::UnbindSamplers(GlfBindingMapPtr const & bindingMap)
```

Реализация для этой записи пока не установлена.

<a id="sym-769792"></a>

## GlfSimpleLightingContext::SetStateFromOpenGL

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLightingContext.h, строка 105 · prototype

```
GLF_API void GlfSimpleLightingContext::SetStateFromOpenGL()
```

Реализация для этой записи пока не установлена.

<a id="sym-769793"></a>

## GlfSimpleLightingContext::ComputeShaderSourceHash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLightingContext.h, строка 116 · prototype

```
GLF_API size_t GlfSimpleLightingContext::ComputeShaderSourceHash()
```

Реализация для этой записи пока не установлена.

<a id="sym-769794"></a>

## GlfSimpleLightingContext::ComputeShaderSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLightingContext.h, строка 119 · prototype

```
GLF_API std::string const & GlfSimpleLightingContext::ComputeShaderSource(TfToken const & shaderStageKey)
```

Реализация для этой записи пока не установлена.

<a id="sym-769795"></a>

## GlfSimpleLightingContext::GlfSimpleLightingContext

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLightingContext.h, строка 125 · prototype

```
GLF_API GlfSimpleLightingContext::GlfSimpleLightingContext()
```

Реализация для этой записи пока не установлена.

<a id="sym-769796"></a>

## GlfSimpleLightingContext::~GlfSimpleLightingContext

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLightingContext.h, строка 127 · prototype

```
GLF_API GlfSimpleLightingContext::~GlfSimpleLightingContext()
```

Реализация для этой записи пока не установлена.

<a id="sym-769797"></a>

## GlfSimpleLightingContext::_ComputePostSurfaceShaderState

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLightingContext.h, строка 129 · prototype

```
void GlfSimpleLightingContext::_ComputePostSurfaceShaderState()
```

Реализация для этой записи пока не установлена.

<a id="sym-769798"></a>

## GlfSimpleLightingContext::_BindPostSurfaceShaderParams

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleLightingContext.h, строка 130 · prototype

```
void GlfSimpleLightingContext::_BindPostSurfaceShaderParams(GlfBindingMapPtr const & bindingMap)
```

Реализация для этой записи пока не установлена.

<a id="sym-769799"></a>

## GlfSimpleMaterial::GlfSimpleMaterial

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleMaterial.h, строка 22 · prototype

```
GLF_API GlfSimpleMaterial::GlfSimpleMaterial()
```

Реализация для этой записи пока не установлена.

<a id="sym-769800"></a>

## GlfSimpleMaterial::~GlfSimpleMaterial

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleMaterial.h, строка 24 · prototype

```
GLF_API GlfSimpleMaterial::~GlfSimpleMaterial()
```

Реализация для этой записи пока не установлена.

<a id="sym-769801"></a>

## GlfSimpleMaterial::GetAmbient

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleMaterial.h, строка 27 · prototype

```
GLF_API GfVec4f const & GlfSimpleMaterial::GetAmbient() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769802"></a>

## GlfSimpleMaterial::SetAmbient

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleMaterial.h, строка 29 · prototype

```
GLF_API void GlfSimpleMaterial::SetAmbient(GfVec4f const & ambient)
```

Реализация для этой записи пока не установлена.

<a id="sym-769803"></a>

## GlfSimpleMaterial::GetDiffuse

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleMaterial.h, строка 32 · prototype

```
GLF_API GfVec4f const & GlfSimpleMaterial::GetDiffuse() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769804"></a>

## GlfSimpleMaterial::SetDiffuse

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleMaterial.h, строка 34 · prototype

```
GLF_API void GlfSimpleMaterial::SetDiffuse(GfVec4f const & diffuse)
```

Реализация для этой записи пока не установлена.

<a id="sym-769805"></a>

## GlfSimpleMaterial::GetSpecular

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleMaterial.h, строка 37 · prototype

```
GLF_API GfVec4f const & GlfSimpleMaterial::GetSpecular() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769806"></a>

## GlfSimpleMaterial::SetSpecular

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleMaterial.h, строка 39 · prototype

```
GLF_API void GlfSimpleMaterial::SetSpecular(GfVec4f const & specular)
```

Реализация для этой записи пока не установлена.

<a id="sym-769807"></a>

## GlfSimpleMaterial::GetEmission

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleMaterial.h, строка 42 · prototype

```
GLF_API GfVec4f const & GlfSimpleMaterial::GetEmission() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769808"></a>

## GlfSimpleMaterial::SetEmission

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleMaterial.h, строка 44 · prototype

```
GLF_API void GlfSimpleMaterial::SetEmission(GfVec4f const & specular)
```

Реализация для этой записи пока не установлена.

<a id="sym-769809"></a>

## GlfSimpleMaterial::GetShininess

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleMaterial.h, строка 47 · prototype

```
GLF_API double GlfSimpleMaterial::GetShininess() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769810"></a>

## GlfSimpleMaterial::SetShininess

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleMaterial.h, строка 49 · prototype

```
GLF_API void GlfSimpleMaterial::SetShininess(double specular)
```

Реализация для этой записи пока не установлена.

<a id="sym-769811"></a>

## GlfSimpleMaterial::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleMaterial.h, строка 52 · prototype

```
GLF_API bool GlfSimpleMaterial::operator ==(GlfSimpleMaterial const & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-769812"></a>

## GlfSimpleMaterial::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleMaterial.h, строка 54 · prototype

```
GLF_API bool GlfSimpleMaterial::operator !=(GlfSimpleMaterial const & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-769813"></a>

## GlfSimpleShadowArray::GlfSimpleShadowArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleShadowArray.h, строка 32 · prototype

```
GLF_API GlfSimpleShadowArray::GlfSimpleShadowArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-769814"></a>

## GlfSimpleShadowArray::~GlfSimpleShadowArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleShadowArray.h, строка 34 · prototype

```
GLF_API GlfSimpleShadowArray::~GlfSimpleShadowArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-769815"></a>

## GlfSimpleShadowArray::GlfSimpleShadowArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleShadowArray.h, строка 37 · prototype

```
GlfSimpleShadowArray::GlfSimpleShadowArray(const GlfSimpleShadowArray &)
```

Явное объявление · строки 37–37

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-769816"></a>

## GlfSimpleShadowArray::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleShadowArray.h, строка 38 · prototype

```
GlfSimpleShadowArray & GlfSimpleShadowArray::operator =(const GlfSimpleShadowArray &)
```

Явное объявление · строки 38–38

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-769817"></a>

## GlfSimpleShadowArray::GetShadowMapTexture

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleShadowArray.h, строка 42 · prototype

```
GLF_API GLuint GlfSimpleShadowArray::GetShadowMapTexture(int shadowIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-769818"></a>

## GlfSimpleShadowArray::GetShadowMapDepthSampler

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleShadowArray.h, строка 47 · prototype

```
GLF_API GLuint GlfSimpleShadowArray::GetShadowMapDepthSampler() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769819"></a>

## GlfSimpleShadowArray::GetShadowMapCompareSampler

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleShadowArray.h, строка 51 · prototype

```
GLF_API GLuint GlfSimpleShadowArray::GetShadowMapCompareSampler() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769820"></a>

## GlfSimpleShadowArray::SetShadowMapResolutions

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleShadowArray.h, строка 57 · prototype

```
GLF_API void GlfSimpleShadowArray::SetShadowMapResolutions(std::vector<GfVec2i> const & resolutions)
```

Реализация для этой записи пока не установлена.

<a id="sym-769821"></a>

## GlfSimpleShadowArray::GetNumShadowMapPasses

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleShadowArray.h, строка 62 · prototype

```
GLF_API size_t GlfSimpleShadowArray::GetNumShadowMapPasses() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769822"></a>

## GlfSimpleShadowArray::GetShadowMapSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleShadowArray.h, строка 67 · prototype

```
GLF_API GfVec2i GlfSimpleShadowArray::GetShadowMapSize(size_t pass) const
```

Реализация для этой записи пока не установлена.

<a id="sym-769823"></a>

## GlfSimpleShadowArray::GetViewMatrix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleShadowArray.h, строка 72 · prototype

```
GLF_API GfMatrix4d GlfSimpleShadowArray::GetViewMatrix(size_t index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-769824"></a>

## GlfSimpleShadowArray::SetViewMatrix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleShadowArray.h, строка 74 · prototype

```
GLF_API void GlfSimpleShadowArray::SetViewMatrix(size_t index,GfMatrix4d const & matrix)
```

Реализация для этой записи пока не установлена.

<a id="sym-769825"></a>

## GlfSimpleShadowArray::GetProjectionMatrix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleShadowArray.h, строка 79 · prototype

```
GLF_API GfMatrix4d GlfSimpleShadowArray::GetProjectionMatrix(size_t index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-769826"></a>

## GlfSimpleShadowArray::SetProjectionMatrix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleShadowArray.h, строка 81 · prototype

```
GLF_API void GlfSimpleShadowArray::SetProjectionMatrix(size_t index,GfMatrix4d const & matrix)
```

Реализация для этой записи пока не установлена.

<a id="sym-769827"></a>

## GlfSimpleShadowArray::GetWorldToShadowMatrix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleShadowArray.h, строка 84 · prototype

```
GLF_API GfMatrix4d GlfSimpleShadowArray::GetWorldToShadowMatrix(size_t index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-769828"></a>

## GlfSimpleShadowArray::BeginCapture

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleShadowArray.h, строка 88 · prototype

```
GLF_API void GlfSimpleShadowArray::BeginCapture(size_t index,bool clear)
```

Реализация для этой записи пока не установлена.

<a id="sym-769829"></a>

## GlfSimpleShadowArray::EndCapture

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleShadowArray.h, строка 92 · prototype

```
GLF_API void GlfSimpleShadowArray::EndCapture(size_t index)
```

Реализация для этой записи пока не установлена.

<a id="sym-769830"></a>

## GlfSimpleShadowArray::SetTextures

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleShadowArray.h, строка 97 · prototype

```
GLF_API void GlfSimpleShadowArray::SetTextures(std::vector<GLuint> textureIds)
```

Реализация для этой записи пока не установлена.

<a id="sym-769831"></a>

## GlfSimpleShadowArray::AllocSamplers

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleShadowArray.h, строка 101 · prototype

```
GLF_API void GlfSimpleShadowArray::AllocSamplers()
```

Реализация для этой записи пока не установлена.

<a id="sym-769832"></a>

## GlfSimpleShadowArray::_AllocResources

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleShadowArray.h, строка 104 · prototype

```
void GlfSimpleShadowArray::_AllocResources()
```

Реализация для этой записи пока не установлена.

<a id="sym-769833"></a>

## GlfSimpleShadowArray::_AllocTextures

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleShadowArray.h, строка 105 · prototype

```
void GlfSimpleShadowArray::_AllocTextures()
```

Реализация для этой записи пока не установлена.

<a id="sym-769834"></a>

## GlfSimpleShadowArray::_FreeResources

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleShadowArray.h, строка 106 · prototype

```
void GlfSimpleShadowArray::_FreeResources()
```

Реализация для этой записи пока не установлена.

<a id="sym-769835"></a>

## GlfSimpleShadowArray::_FreeTextures

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleShadowArray.h, строка 107 · prototype

```
void GlfSimpleShadowArray::_FreeTextures()
```

Реализация для этой записи пока не установлена.

<a id="sym-769836"></a>

## GlfSimpleShadowArray::_ShadowMapExists

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleShadowArray.h, строка 108 · prototype

```
bool GlfSimpleShadowArray::_ShadowMapExists() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769837"></a>

## GlfSimpleShadowArray::_BindFramebuffer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleShadowArray.h, строка 109 · prototype

```
void GlfSimpleShadowArray::_BindFramebuffer(size_t index)
```

Реализация для этой записи пока не установлена.

<a id="sym-769838"></a>

## GlfSimpleShadowArray::_UnbindFramebuffer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/simpleShadowArray.h, строка 110 · prototype

```
void GlfSimpleShadowArray::_UnbindFramebuffer()
```

Реализация для этой записи пока не установлена.

<a id="sym-769839"></a>

## GlfTestGLContext::RegisterGLContextCallbacks

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/testGLContext.h, строка 31 · prototype

```
GLF_API void GlfTestGLContext::RegisterGLContextCallbacks()
```

Реализация для этой записи пока не установлена.

<a id="sym-769840"></a>

## GlfTestGLContext::IsValid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/testGLContext.h, строка 35 · prototype

```
GLF_API bool GlfTestGLContext::IsValid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769841"></a>

## GlfTestGLContext::Create

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/testGLContext.h, строка 38 · prototype

```
GLF_API GlfTestGLContextSharedPtr GlfTestGLContext::Create(GlfTestGLContextSharedPtr const & share)
```

Реализация для этой записи пока не установлена.

<a id="sym-769842"></a>

## GlfTestGLContext::_MakeCurrent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/testGLContext.h, строка 43 · prototype

```
GLF_API void GlfTestGLContext::_MakeCurrent()
```

Реализация для этой записи пока не установлена.

<a id="sym-769843"></a>

## GlfTestGLContext::_IsSharing

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/testGLContext.h, строка 45 · prototype

```
GLF_API bool GlfTestGLContext::_IsSharing(const GlfGLContextSharedPtr & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-769844"></a>

## GlfTestGLContext::_IsEqual

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/testGLContext.h, строка 47 · prototype

```
GLF_API bool GlfTestGLContext::_IsEqual(const GlfGLContextSharedPtr & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-769845"></a>

## GlfTestGLContext::GlfTestGLContext

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/testGLContext.h, строка 50 · prototype

```
GlfTestGLContext::GlfTestGLContext(Glf_TestGLContextPrivate const * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-769846"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/texture.h, строка 34 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(GlfTextureTokens,GLF_API,GLF_TEXTURE_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-769847"></a>

## TF_DECLARE_WEAK_AND_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/texture.h, строка 36 · prototype

```
TF_DECLARE_WEAK_AND_REF_PTRS(GlfTexture)
```

[Одноимённые определения макроса](macros.md#macro-1866)

<a id="sym-769848"></a>

## GlfTexture::Binding::Binding

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/texture.h, строка 57 · function

```
GlfTexture::Binding::Binding(TfToken name,TfToken role,GLenum target,GLuint textureId,GLuint samplerId)
```

AST · строки 57–63

```
59 Инициализирует — : name(name) , role(role) , target(target) , textureId(textureId) , samplerId(samplerId)
63 Пустое тело функции.
```

<a id="sym-769849"></a>

## GlfTexture::~GlfTexture

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/texture.h, строка 74 · prototype

```
GLF_API GlfTexture::~GlfTexture()
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-769850"></a>

## GlfTexture::GlfTexture

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/texture.h, строка 77 · prototype

```
GlfTexture::GlfTexture(const GlfTexture &)
```

Явное объявление · строки 77–77

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-769851"></a>

## GlfTexture::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/texture.h, строка 78 · prototype

```
GlfTexture & GlfTexture::operator =(const GlfTexture &)
```

Явное объявление · строки 78–78

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-769852"></a>

## GlfTexture::GetBindings

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/texture.h, строка 83 · prototype

```
BindingVector GlfTexture::GetBindings(TfToken const & identifier,GLuint samplerId=0)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-769853"></a>

## GlfTexture::GetGlTextureName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/texture.h, строка 87 · prototype

```
GLuint GlfTexture::GetGlTextureName()
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-769854"></a>

## GlfTexture::GetMemoryUsed

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/texture.h, строка 91 · prototype

```
GLF_API size_t GlfTexture::GetMemoryUsed() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769855"></a>

## GlfTexture::GetMemoryRequested

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/texture.h, строка 95 · prototype

```
GLF_API size_t GlfTexture::GetMemoryRequested() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769856"></a>

## GlfTexture::SetMemoryRequested

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/texture.h, строка 99 · prototype

```
GLF_API void GlfTexture::SetMemoryRequested(size_t targetMemory)
```

Реализация для этой записи пока не установлена.

<a id="sym-769857"></a>

## GlfTexture::GetTextureInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/texture.h, строка 101 · prototype

```
VtDictionary GlfTexture::GetTextureInfo(bool forceLoad)
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-769858"></a>

## GlfTexture::IsMinFilterSupported

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/texture.h, строка 104 · prototype

```
GLF_API bool GlfTexture::IsMinFilterSupported(GLenum filter)
```

Реализация для этой записи пока не установлена.

<a id="sym-769859"></a>

## GlfTexture::IsMagFilterSupported

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/texture.h, строка 107 · prototype

```
GLF_API bool GlfTexture::IsMagFilterSupported(GLenum filter)
```

Реализация для этой записи пока не установлена.

<a id="sym-769860"></a>

## GlfTexture::GetTextureMemoryAllocated

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/texture.h, строка 111 · prototype

```
GLF_API size_t GlfTexture::GetTextureMemoryAllocated()
```

Реализация для этой записи пока не установлена.

<a id="sym-769861"></a>

## GlfTexture::GetContentsID

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/texture.h, строка 120 · prototype

```
GLF_API size_t GlfTexture::GetContentsID() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769862"></a>

## GlfTexture::GetOriginLocation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/texture.h, строка 123 · prototype

```
GLF_API HioImage::ImageOriginLocation GlfTexture::GetOriginLocation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769863"></a>

## GlfTexture::IsOriginLowerLeft

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/texture.h, строка 126 · prototype

```
GLF_API bool GlfTexture::IsOriginLowerLeft() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769864"></a>

## GlfTexture::GlfTexture

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/texture.h, строка 130 · prototype

```
GLF_API GlfTexture::GlfTexture()
```

Реализация для этой записи пока не установлена.

<a id="sym-769865"></a>

## GlfTexture::GlfTexture

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/texture.h, строка 133 · prototype

```
GLF_API GlfTexture::GlfTexture(HioImage::ImageOriginLocation originLocation)
```

Реализация для этой записи пока не установлена.

<a id="sym-769866"></a>

## GlfTexture::_SetMemoryUsed

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/texture.h, строка 136 · prototype

```
GLF_API void GlfTexture::_SetMemoryUsed(size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-769867"></a>

## GlfTexture::_OnMemoryRequestedDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/texture.h, строка 139 · prototype

```
GLF_API void GlfTexture::_OnMemoryRequestedDirty()
```

Реализация для этой записи пока не установлена.

<a id="sym-769868"></a>

## GlfTexture::_UpdateContentsID

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/texture.h, строка 142 · prototype

```
GLF_API void GlfTexture::_UpdateContentsID()
```

Реализация для этой записи пока не установлена.

<a id="sym-769869"></a>

## GlfTextureFactoryBase::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/texture.h, строка 153 · prototype

```
GlfTextureRefPtr GlfTextureFactoryBase::New(const TfToken & texturePath,HioImage::ImageOriginLocation originLocation) const
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-769870"></a>

## TF_DECLARE_WEAK_AND_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/uniformBlock.h, строка 23 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_WEAK_AND_REF_PTRS(GlfUniformBlock)
```

[Одноимённые определения макроса](macros.md#macro-1866)

<a id="sym-769871"></a>

## TF_DECLARE_WEAK_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/uniformBlock.h, строка 24 · prototype

```
TF_DECLARE_WEAK_PTRS(GlfBindingMap)
```

[Одноимённые определения макроса](macros.md#macro-1867)

<a id="sym-769872"></a>

## GlfUniformBlock::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/uniformBlock.h, строка 35 · prototype

```
GLF_API GlfUniformBlockRefPtr GlfUniformBlock::New(char const * label=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-769873"></a>

## GlfUniformBlock::~GlfUniformBlock

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/uniformBlock.h, строка 38 · prototype

```
GLF_API GlfUniformBlock::~GlfUniformBlock()
```

Реализация для этой записи пока не установлена.

<a id="sym-769874"></a>

## GlfUniformBlock::Bind

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/uniformBlock.h, строка 42 · prototype

```
GLF_API void GlfUniformBlock::Bind(GlfBindingMapPtr const & bindingMap,std::string const & identifier)
```

Реализация для этой записи пока не установлена.

<a id="sym-769875"></a>

## GlfUniformBlock::Update

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/uniformBlock.h, строка 48 · prototype

```
GLF_API void GlfUniformBlock::Update(const void * data,int size)
```

Реализация для этой записи пока не установлена.

<a id="sym-769876"></a>

## GlfUniformBlock::GlfUniformBlock

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/uniformBlock.h, строка 52 · prototype

```
GLF_API GlfUniformBlock::GlfUniformBlock(char const * label)
```

Реализация для этой записи пока не установлена.

<a id="sym-769877"></a>

## GlfGetNumElements

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/utils.h, строка 28 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE GLF_API int GlfGetNumElements(GLenum format)
```

Реализация для этой записи пока не установлена.

<a id="sym-769878"></a>

## GlfGetElementSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/utils.h, строка 37 · prototype

```
GLF_API int GlfGetElementSize(GLenum type)
```

Реализация для этой записи пока не установлена.

<a id="sym-769879"></a>

## GlfGetHioFormat

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/utils.h, строка 49 · prototype

```
GLF_API HioFormat GlfGetHioFormat(GLenum glFormat,GLenum glType,bool isSRGB)
```

Реализация для этой записи пока не установлена.

<a id="sym-769880"></a>

## GlfCheckGLFrameBufferStatus

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/glf/utils.h, строка 57 · prototype

```
GLF_API bool GlfCheckGLFrameBufferStatus(GLuint target,std::string * reason)
```

Реализация для этой записи пока не установлена.

<a id="sym-769881"></a>

## HdAovDescriptor::HdAovDescriptor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/aov.h, строка 31 · function

```
HdAovDescriptor::HdAovDescriptor()
```

AST · строки 31–33

```
32 Инициализирует — : format(HdFormatInvalid), multiSampled(false) , clearValue(), aovSettings()
33 Пустое тело функции.
```

<a id="sym-769882"></a>

## HdAovDescriptor::HdAovDescriptor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/aov.h, строка 34 · function

```
HdAovDescriptor::HdAovDescriptor(HdFormat f,bool ms,VtValue const & c)
```

AST · строки 34–35

```
35 Инициализирует — : format(f), multiSampled(ms), clearValue(c), aovSettings()
35 Пустое тело функции.
```

<a id="sym-769883"></a>

## HdRenderBufferDescriptor::HdRenderBufferDescriptor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/aov.h, строка 69 · function

```
HdRenderBufferDescriptor::HdRenderBufferDescriptor()
```

AST · строки 69–70

```
70 Инициализирует — : dimensions(0), format(HdFormatInvalid), multiSampled(false)
70 Пустое тело функции.
```

<a id="sym-769884"></a>

## HdRenderBufferDescriptor::HdRenderBufferDescriptor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/aov.h, строка 71 · function

```
HdRenderBufferDescriptor::HdRenderBufferDescriptor(GfVec3i const & _d,HdFormat _f,bool _ms)
```

AST · строки 71–72

```
72 Инициализирует — : dimensions(_d), format(_f), multiSampled(_ms)
72 Пустое тело функции.
```

<a id="sym-769885"></a>

## HdRenderBufferDescriptor::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/aov.h, строка 84 · function

```
bool HdRenderBufferDescriptor::operator ==(HdRenderBufferDescriptor const & rhs) const
```

AST · строки 84–87

```
85 Возвращает dimensions == rhs.dimensions && format == rhs.format && multiSampled == rhs.multiSampled
```

<a id="sym-769886"></a>

## HdRenderBufferDescriptor::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/aov.h, строка 88 · function

```
bool HdRenderBufferDescriptor::operator !=(HdRenderBufferDescriptor const & rhs) const
```

AST · строки 88–90

```
89 Возвращает !(*this == rhs)
```

<a id="sym-769887"></a>

## HdRenderPassAovBinding::HdRenderPassAovBinding

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/aov.h, строка 102 · function

```
HdRenderPassAovBinding::HdRenderPassAovBinding()
```

AST · строки 102–103

```
103 Инициализирует — : renderBuffer(nullptr)
103 Пустое тело функции.
```

<a id="sym-769888"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/aov.h, строка 141 · prototype

```
HD_API std::ostream & operator <<(std::ostream & out,const HdRenderPassAovBinding & desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-769889"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/aov.h, строка 144 · prototype

```
HD_API bool operator ==(const HdRenderPassAovBinding & lhs,const HdRenderPassAovBinding & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-769890"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/aov.h, строка 147 · prototype

```
HD_API bool operator !=(const HdRenderPassAovBinding & lhs,const HdRenderPassAovBinding & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-769891"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/aov.h, строка 151 · prototype

```
HD_API size_t hash_value(const HdRenderPassAovBinding & b)
```

Реализация для этой записи пока не установлена.

<a id="sym-769892"></a>

## HdAovHasDepthSemantic

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/aov.h, строка 155 · prototype

```
HD_API bool HdAovHasDepthSemantic(TfToken const & aovName)
```

Реализация для этой записи пока не установлена.

<a id="sym-769893"></a>

## HdAovHasDepthStencilSemantic

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/aov.h, строка 159 · prototype

```
HD_API bool HdAovHasDepthStencilSemantic(TfToken const & aovName)
```

Реализация для этой записи пока не установлена.

<a id="sym-769894"></a>

## HdParsedAovToken::HdParsedAovToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/aov.h, строка 167 · prototype

```
HD_API HdParsedAovToken::HdParsedAovToken()
```

Реализация для этой записи пока не установлена.

<a id="sym-769895"></a>

## HdParsedAovToken::HdParsedAovToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/aov.h, строка 169 · prototype

```
HD_API HdParsedAovToken::HdParsedAovToken(TfToken const & aovName)
```

Реализация для этой записи пока не установлена.

<a id="sym-769896"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/basisCurves.h, строка 23 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(HdBasisCurvesReprDescTokens,HD_API,HD_BASISCURVES_REPR_DESC_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-769897"></a>

## HdBasisCurvesReprDesc::HdBasisCurvesReprDesc

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/basisCurves.h, строка 32 · function

```
HdBasisCurvesReprDesc::HdBasisCurvesReprDesc(HdBasisCurvesGeomStyle geomStyle=HdBasisCurvesGeomStyleInvalid,TfToken shadingTerminal=HdBasisCurvesReprDescTokens->surfaceShader)
```

AST · строки 32–37

```
35 Инициализирует — : geomStyle(geomStyle), shadingTerminal(shadingTerminal)
37 Пустое тело функции.
```

<a id="sym-769898"></a>

## HdBasisCurvesReprDesc::IsEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/basisCurves.h, строка 39 · function

```
bool HdBasisCurvesReprDesc::IsEmpty() const
```

Результат определяет оператор == для левого операнда geomStyle и правого операнда HdBasisCurvesGeomStyleInvalid.

AST · строки 39–41

```
40 Возвращает geomStyle == HdBasisCurvesGeomStyleInvalid
```

<a id="sym-769899"></a>

## HdBasisCurves::~HdBasisCurves

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/basisCurves.h, строка 55 · prototype

```
HD_API HdBasisCurves::~HdBasisCurves()
```

Реализация для этой записи пока не установлена.

<a id="sym-769900"></a>

## HdBasisCurves::GetBasisCurvesTopology

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/basisCurves.h, строка 60 · prototype

```
HdBasisCurvesTopology HdBasisCurves::GetBasisCurvesTopology(HdSceneDelegate * delegate) const
```

[Разбор связанной реализации](symbols-0770.md#sym-769910)

Комментарий исходника

```

Topology
```

<a id="sym-769901"></a>

## HdBasisCurves::GetDisplayStyle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/basisCurves.h, строка 61 · prototype

```
HdDisplayStyle HdBasisCurves::GetDisplayStyle(HdSceneDelegate * delegate) const
```

[Разбор связанной реализации](symbols-0770.md#sym-769911)

<a id="sym-769902"></a>

## HdBasisCurves::GetBuiltinPrimvarNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/basisCurves.h, строка 64 · prototype

```
HD_API TfTokenVector const & HdBasisCurves::GetBuiltinPrimvarNames() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769903"></a>

## HdBasisCurves::ConfigureRepr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/basisCurves.h, строка 68 · prototype

```
HD_API void HdBasisCurves::ConfigureRepr(TfToken const & reprName,HdBasisCurvesReprDesc desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-769904"></a>

## HdBasisCurves::IsEnabledForceRefinedCurves

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/basisCurves.h, строка 73 · prototype

```
HD_API bool HdBasisCurves::IsEnabledForceRefinedCurves()
```

Реализация для этой записи пока не установлена.

<a id="sym-769905"></a>

## HdBasisCurves::HdBasisCurves

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/basisCurves.h, строка 77 · prototype

```
HD_API HdBasisCurves::HdBasisCurves(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-769906"></a>

## HdBasisCurves::_GetReprDesc

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/basisCurves.h, строка 83 · prototype

```
HD_API _BasisCurvesReprConfig::DescArray HdBasisCurves::_GetReprDesc(TfToken const & reprName)
```

Реализация для этой записи пока не установлена.

<a id="sym-769907"></a>

## HdBasisCurves::HdBasisCurves

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/basisCurves.h, строка 87 · prototype

```
HdBasisCurves::HdBasisCurves()
```

Явное объявление · строки 87–87

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-769908"></a>

## HdBasisCurves::HdBasisCurves

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/basisCurves.h, строка 88 · prototype

```
HdBasisCurves::HdBasisCurves(const HdBasisCurves &)
```

Явное объявление · строки 88–88

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-769909"></a>

## HdBasisCurves::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/basisCurves.h, строка 89 · prototype

```
HdBasisCurves & HdBasisCurves::operator =(const HdBasisCurves &)
```

Явное объявление · строки 89–89

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-769910"></a>

## HdBasisCurves::GetBasisCurvesTopology

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/basisCurves.h, строка 95 · function

```
HdBasisCurvesTopology HdBasisCurves::GetBasisCurvesTopology(HdSceneDelegate * delegate) const
```

AST · строки 95–98

```
97 Возвращает delegate->GetBasisCurvesTopology(GetId())
```

<a id="sym-769911"></a>

## HdBasisCurves::GetDisplayStyle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/basisCurves.h, строка 101 · function

```
HdDisplayStyle HdBasisCurves::GetDisplayStyle(HdSceneDelegate * delegate) const
```

AST · строки 101–104

```
103 Возвращает delegate->GetDisplayStyle(GetId())
```

<a id="sym-769912"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/basisCurvesSchema.h, строка 40 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(HdBasisCurvesSchemaTokens,HD_API,HD_BASIS_CURVES_SCHEMA_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-769913"></a>

## HdBasisCurvesSchema::HdBasisCurvesSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/basisCurvesSchema.h, строка 54 · function

```
HdBasisCurvesSchema::HdBasisCurvesSchema(HdContainerDataSourceHandle container)
```

AST · строки 54–55

```
55 Инициализирует — : HdSchema(container)
55 Пустое тело функции.
```

<a id="sym-769914"></a>

## HdBasisCurvesSchema::GetFromParent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/basisCurvesSchema.h, строка 63 · prototype

```
HD_API HdBasisCurvesSchema HdBasisCurvesSchema::GetFromParent(const HdContainerDataSourceHandle & fromParentContainer)
```

Реализация для этой записи пока не установлена.

<a id="sym-769915"></a>

## HdBasisCurvesSchema::GetTopology

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/basisCurvesSchema.h, строка 75 · prototype

```
HD_API HdBasisCurvesTopologySchema HdBasisCurvesSchema::GetTopology() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769916"></a>

## HdBasisCurvesSchema::GetSchemaToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/basisCurvesSchema.h, строка 85 · prototype

```
HD_API const TfToken & HdBasisCurvesSchema::GetSchemaToken()
```

Реализация для этой записи пока не установлена.

<a id="sym-769917"></a>

## HdBasisCurvesSchema::GetDefaultLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/basisCurvesSchema.h, строка 90 · prototype

```
HD_API const HdDataSourceLocator & HdBasisCurvesSchema::GetDefaultLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-769918"></a>

## HdBasisCurvesSchema::GetTopologyLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/basisCurvesSchema.h, строка 105 · prototype

```
HD_API const HdDataSourceLocator & HdBasisCurvesSchema::GetTopologyLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-769919"></a>

## HdBasisCurvesSchema::BuildRetained

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/basisCurvesSchema.h, строка 120 · prototype

```
HD_API HdContainerDataSourceHandle HdBasisCurvesSchema::BuildRetained(const HdContainerDataSourceHandle & topology)
```

Реализация для этой записи пока не установлена.

<a id="sym-769920"></a>

## HdBasisCurvesSchema::Builder::SetTopology

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/basisCurvesSchema.h, строка 134 · prototype

```
HD_API Builder & HdBasisCurvesSchema::Builder::SetTopology(const HdContainerDataSourceHandle & topology)
```

Реализация для этой записи пока не установлена.

<a id="sym-769921"></a>

## HdBasisCurvesSchema::Builder::Build

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/basisCurvesSchema.h, строка 139 · prototype

```
HD_API HdContainerDataSourceHandle HdBasisCurvesSchema::Builder::Build()
```

Реализация для этой записи пока не установлена.

<a id="sym-769922"></a>

## HdBasisCurvesTopology::HdBasisCurvesTopology

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/basisCurvesTopology.h, строка 63 · prototype

```
HD_API HdBasisCurvesTopology::HdBasisCurvesTopology()
```

Реализация для этой записи пока не установлена.

<a id="sym-769923"></a>

## HdBasisCurvesTopology::HdBasisCurvesTopology

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/basisCurvesTopology.h, строка 65 · prototype

```
HD_API HdBasisCurvesTopology::HdBasisCurvesTopology(const HdBasisCurvesTopology & src)
```

Реализация для этой записи пока не установлена.

<a id="sym-769924"></a>

## HdBasisCurvesTopology::HdBasisCurvesTopology

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/basisCurvesTopology.h, строка 68 · prototype

```
HD_API HdBasisCurvesTopology::HdBasisCurvesTopology(const TfToken & curveType,const TfToken & curveBasis,const TfToken & curveWrap,const VtIntArray & curveVertexCounts,const VtIntArray & curveIndices)
```

Реализация для этой записи пока не установлена.

<a id="sym-769925"></a>

## HdBasisCurvesTopology::~HdBasisCurvesTopology

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/basisCurvesTopology.h, строка 74 · prototype

```
HD_API HdBasisCurvesTopology::~HdBasisCurvesTopology()
```

Реализация для этой записи пока не установлена.

<a id="sym-769926"></a>

## HdBasisCurvesTopology::SetInvisiblePoints

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/basisCurvesTopology.h, строка 81 · function

```
HD_API void HdBasisCurvesTopology::SetInvisiblePoints(VtIntArray const & invisiblePoints)
```

Выполняет присваивание _invisiblePoints из invisiblePoints. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 81–83

```
82 Записывает в _invisiblePoints значение invisiblePoints
```

<a id="sym-769927"></a>

## HdBasisCurvesTopology::GetInvisiblePoints

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/basisCurvesTopology.h, строка 86 · function

```
HD_API VtIntArray const & HdBasisCurvesTopology::GetInvisiblePoints() const
```

Границы Ctags · строки 86–88

```
87 Возвращает _invisiblePoints
```

<a id="sym-769928"></a>

## HdBasisCurvesTopology::SetInvisibleCurves

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/basisCurvesTopology.h, строка 91 · function

```
HD_API void HdBasisCurvesTopology::SetInvisibleCurves(VtIntArray const & invisibleCurves)
```

Выполняет присваивание _invisibleCurves из invisibleCurves. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 91–93

```
92 Записывает в _invisibleCurves значение invisibleCurves
```

<a id="sym-769929"></a>

## HdBasisCurvesTopology::GetInvisibleCurves

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/basisCurvesTopology.h, строка 96 · function

```
HD_API VtIntArray const & HdBasisCurvesTopology::GetInvisibleCurves() const
```

Границы Ctags · строки 96–98

```
97 Возвращает _invisibleCurves
```

<a id="sym-769930"></a>

## HdBasisCurvesTopology::GetCurveVertexCounts

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/basisCurvesTopology.h, строка 102 · function

```
VtIntArray const & HdBasisCurvesTopology::GetCurveVertexCounts() const
```

Границы Ctags · строки 102–104

```
103 Возвращает _curveVertexCounts
```

<a id="sym-769931"></a>

## HdBasisCurvesTopology::GetCurveIndices

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/basisCurvesTopology.h, строка 107 · function

```
VtIntArray const & HdBasisCurvesTopology::GetCurveIndices() const
```

Границы Ctags · строки 107–109

```
108 Возвращает _curveIndices
```

<a id="sym-769932"></a>

## HdBasisCurvesTopology::GetNumCurves

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/basisCurvesTopology.h, строка 112 · function

```
size_t HdBasisCurvesTopology::GetNumCurves() const
```

Возвращает результат _curveVertexCounts.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–114

```
113 Возвращает _curveVertexCounts.size()
```

<a id="sym-769933"></a>

## HdBasisCurvesTopology::GetNumPoints

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/basisCurvesTopology.h, строка 118 · function

```
HD_API size_t HdBasisCurvesTopology::GetNumPoints() const
```

AST · строки 118–120

```
119 Возвращает _numPoints
```

<a id="sym-769934"></a>

## HdBasisCurvesTopology::GetCurveType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/basisCurvesTopology.h, строка 123 · function

```
TfToken HdBasisCurvesTopology::GetCurveType() const
```

AST · строки 123–123

```
123 Возвращает _curveType
```

<a id="sym-769935"></a>

## HdBasisCurvesTopology::GetCurveBasis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/basisCurvesTopology.h, строка 124 · function

```
TfToken HdBasisCurvesTopology::GetCurveBasis() const
```

AST · строки 124–124

```
124 Возвращает _curveBasis
```

<a id="sym-769936"></a>

## HdBasisCurvesTopology::GetCurveWrap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/basisCurvesTopology.h, строка 125 · function

```
TfToken HdBasisCurvesTopology::GetCurveWrap() const
```

AST · строки 125–125

```
125 Возвращает _curveWrap
```

<a id="sym-769937"></a>

## HdBasisCurvesTopology::HasIndices

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/basisCurvesTopology.h, строка 128 · function

```
bool HdBasisCurvesTopology::HasIndices() const
```

AST · строки 128–128

```
128 Возвращает !_curveIndices.empty()
```

<a id="sym-769938"></a>

## HdBasisCurvesTopology::ComputeHash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/basisCurvesTopology.h, строка 132 · prototype

```
HD_API ID HdBasisCurvesTopology::ComputeHash() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769939"></a>

## HdBasisCurvesTopology::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/basisCurvesTopology.h, строка 136 · prototype

```
HD_API bool HdBasisCurvesTopology::operator ==(HdBasisCurvesTopology const & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-769940"></a>

## HdBasisCurvesTopology::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/basisCurvesTopology.h, строка 138 · prototype

```
HD_API bool HdBasisCurvesTopology::operator !=(HdBasisCurvesTopology const & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-769941"></a>

## HdBasisCurvesTopology::CalculateNeededNumberOfControlPoints

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/basisCurvesTopology.h, строка 142 · prototype

```
HD_API size_t HdBasisCurvesTopology::CalculateNeededNumberOfControlPoints() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769942"></a>

## HdBasisCurvesTopology::CalculateNeededNumberOfVaryingControlPoints

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/basisCurvesTopology.h, строка 146 · prototype

```
HD_API size_t HdBasisCurvesTopology::CalculateNeededNumberOfVaryingControlPoints() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769943"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/basisCurvesTopology.h, строка 160 · prototype

```
HD_API std::ostream & operator <<(std::ostream & out,HdBasisCurvesTopology const & topo)
```

Реализация для этой записи пока не установлена.

<a id="sym-769944"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/basisCurvesTopologySchema.h, строка 43 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(HdBasisCurvesTopologySchemaTokens,HD_API,HD_BASIS_CURVES_TOPOLOGY_SCHEMA_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-769945"></a>

## HdBasisCurvesTopologySchema::HdBasisCurvesTopologySchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/basisCurvesTopologySchema.h, строка 57 · function

```
HdBasisCurvesTopologySchema::HdBasisCurvesTopologySchema(HdContainerDataSourceHandle container)
```

AST · строки 57–58

```
58 Инициализирует — : HdSchema(container)
58 Пустое тело функции.
```

<a id="sym-769946"></a>

## HdBasisCurvesTopologySchema::GetFromParent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/basisCurvesTopologySchema.h, строка 66 · prototype

```
HD_API HdBasisCurvesTopologySchema HdBasisCurvesTopologySchema::GetFromParent(const HdContainerDataSourceHandle & fromParentContainer)
```

Реализация для этой записи пока не установлена.

<a id="sym-769947"></a>

## HdBasisCurvesTopologySchema::GetCurveVertexCounts

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/basisCurvesTopologySchema.h, строка 78 · prototype

```
HD_API HdIntArrayDataSourceHandle HdBasisCurvesTopologySchema::GetCurveVertexCounts() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769948"></a>

## HdBasisCurvesTopologySchema::GetCurveIndices

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/basisCurvesTopologySchema.h, строка 81 · prototype

```
HD_API HdIntArrayDataSourceHandle HdBasisCurvesTopologySchema::GetCurveIndices() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769949"></a>

## HdBasisCurvesTopologySchema::GetBasis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/basisCurvesTopologySchema.h, строка 84 · prototype

```
HD_API HdTokenDataSourceHandle HdBasisCurvesTopologySchema::GetBasis() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769950"></a>

## HdBasisCurvesTopologySchema::GetType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/basisCurvesTopologySchema.h, строка 87 · prototype

```
HD_API HdTokenDataSourceHandle HdBasisCurvesTopologySchema::GetType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769951"></a>

## HdBasisCurvesTopologySchema::GetWrap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/basisCurvesTopologySchema.h, строка 90 · prototype

```
HD_API HdTokenDataSourceHandle HdBasisCurvesTopologySchema::GetWrap() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769952"></a>

## HdBasisCurvesTopologySchema::GetSchemaToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/basisCurvesTopologySchema.h, строка 100 · prototype

```
HD_API const TfToken & HdBasisCurvesTopologySchema::GetSchemaToken()
```

Реализация для этой записи пока не установлена.

<a id="sym-769953"></a>

## HdBasisCurvesTopologySchema::GetDefaultLocator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/basisCurvesTopologySchema.h, строка 105 · prototype

```
HD_API const HdDataSourceLocator & HdBasisCurvesTopologySchema::GetDefaultLocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-769954"></a>

## HdBasisCurvesTopologySchema::BuildRetained

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/basisCurvesTopologySchema.h, строка 121 · prototype

```
HD_API HdContainerDataSourceHandle HdBasisCurvesTopologySchema::BuildRetained(const HdIntArrayDataSourceHandle & curveVertexCounts,const HdIntArrayDataSourceHandle & curveIndices,const HdTokenDataSourceHandle & basis,const HdTokenDataSourceHandle & type,const HdTokenDataSourceHandle & wrap)
```

Реализация для этой записи пока не установлена.

<a id="sym-769955"></a>

## HdBasisCurvesTopologySchema::Builder::SetCurveVertexCounts

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/basisCurvesTopologySchema.h, строка 139 · prototype

```
HD_API Builder & HdBasisCurvesTopologySchema::Builder::SetCurveVertexCounts(const HdIntArrayDataSourceHandle & curveVertexCounts)
```

Реализация для этой записи пока не установлена.

<a id="sym-769956"></a>

## HdBasisCurvesTopologySchema::Builder::SetCurveIndices

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/basisCurvesTopologySchema.h, строка 142 · prototype

```
HD_API Builder & HdBasisCurvesTopologySchema::Builder::SetCurveIndices(const HdIntArrayDataSourceHandle & curveIndices)
```

Реализация для этой записи пока не установлена.

<a id="sym-769957"></a>

## HdBasisCurvesTopologySchema::Builder::SetBasis

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/basisCurvesTopologySchema.h, строка 145 · prototype

```
HD_API Builder & HdBasisCurvesTopologySchema::Builder::SetBasis(const HdTokenDataSourceHandle & basis)
```

Реализация для этой записи пока не установлена.

<a id="sym-769958"></a>

## HdBasisCurvesTopologySchema::Builder::SetType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/basisCurvesTopologySchema.h, строка 148 · prototype

```
HD_API Builder & HdBasisCurvesTopologySchema::Builder::SetType(const HdTokenDataSourceHandle & type)
```

Реализация для этой записи пока не установлена.

<a id="sym-769959"></a>

## HdBasisCurvesTopologySchema::Builder::SetWrap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/basisCurvesTopologySchema.h, строка 151 · prototype

```
HD_API Builder & HdBasisCurvesTopologySchema::Builder::SetWrap(const HdTokenDataSourceHandle & wrap)
```

Реализация для этой записи пока не установлена.

<a id="sym-769960"></a>

## HdBasisCurvesTopologySchema::Builder::Build

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/basisCurvesTopologySchema.h, строка 156 · prototype

```
HD_API HdContainerDataSourceHandle HdBasisCurvesTopologySchema::Builder::Build()
```

Реализация для этой записи пока не установлена.

<a id="sym-769961"></a>

## HdBprim::HdBprim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bprim.h, строка 43 · prototype

```
HD_API HdBprim::HdBprim(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-769962"></a>

## HdBprim::~HdBprim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bprim.h, строка 45 · prototype

```
HD_API HdBprim::~HdBprim()
```

Реализация для этой записи пока не установлена.

<a id="sym-769963"></a>

## HdBprim::GetId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bprim.h, строка 50 · function

```
SdfPath const & HdBprim::GetId() const
```

Границы Ctags · строки 50–50

```
50 Возвращает _id
```

<a id="sym-769964"></a>

## HdBprim::Sync

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bprim.h, строка 59 · prototype

```
void HdBprim::Sync(HdSceneDelegate * sceneDelegate,HdRenderParam * renderParam,HdDirtyBits * dirtyBits)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-769965"></a>

## HdBprim::Finalize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bprim.h, строка 67 · prototype

```
HD_API void HdBprim::Finalize(HdRenderParam * renderParam)
```

Реализация для этой записи пока не установлена.

<a id="sym-769966"></a>

## HdBprim::GetInitialDirtyBitsMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bprim.h, строка 72 · prototype

```
HdDirtyBits HdBprim::GetInitialDirtyBitsMask() const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-769967"></a>

## HdBufferArray::HdBufferArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferArray.h, строка 72 · prototype

```
HD_API HdBufferArray::HdBufferArray(TfToken const & role,TfToken const garbageCollectionPerfToken,HdBufferArrayUsageHint usageHint)
```

Реализация для этой записи пока не установлена.

<a id="sym-769968"></a>

## HdBufferArray::~HdBufferArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferArray.h, строка 77 · prototype

```
HD_API HdBufferArray::~HdBufferArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-769969"></a>

## HdBufferArray::GetRole

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferArray.h, строка 80 · function

```
TfToken const & HdBufferArray::GetRole() const
```

Границы Ctags · строки 80–80

```
80 Возвращает _role
```

<a id="sym-769970"></a>

## HdBufferArray::GetVersion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferArray.h, строка 84 · function

```
size_t HdBufferArray::GetVersion() const
```

AST · строки 84–86

```
85 Возвращает _version
```

<a id="sym-769971"></a>

## HdBufferArray::IncrementVersion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferArray.h, строка 90 · prototype

```
HD_API void HdBufferArray::IncrementVersion()
```

Реализация для этой записи пока не установлена.

<a id="sym-769972"></a>

## HdBufferArray::TryAssignRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferArray.h, строка 97 · prototype

```
HD_API bool HdBufferArray::TryAssignRange(HdBufferArrayRangeSharedPtr & range)
```

Реализация для этой записи пока не установлена.

<a id="sym-769973"></a>

## HdBufferArray::GarbageCollect

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferArray.h, строка 100 · prototype

```
bool HdBufferArray::GarbageCollect()
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-769974"></a>

## HdBufferArray::Reallocate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferArray.h, строка 106 · prototype

```
void HdBufferArray::Reallocate(std::vector<HdBufferArrayRangeSharedPtr> const & ranges,HdBufferArraySharedPtr const & curRangeOwner)
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-769975"></a>

## HdBufferArray::GetMaxNumElements

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferArray.h, строка 112 · prototype

```
HD_API size_t HdBufferArray::GetMaxNumElements() const
```

Реализация для этой записи пока не установлена.

<a id="sym-769976"></a>

## HdBufferArray::DebugDump

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferArray.h, строка 115 · prototype

```
void HdBufferArray::DebugDump(std::ostream & out) const
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-769977"></a>

## HdBufferArray::GetRangeCount

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferArray.h, строка 118 · function

```
size_t HdBufferArray::GetRangeCount() const
```

AST · строки 118–118

```
118 Возвращает _rangeCount
```

<a id="sym-769978"></a>

## HdBufferArray::GetRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferArray.h, строка 122 · prototype

```
HD_API HdBufferArrayRangePtr HdBufferArray::GetRange(size_t idx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-769979"></a>

## HdBufferArray::RemoveUnusedRanges

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferArray.h, строка 127 · prototype

```
HD_API void HdBufferArray::RemoveUnusedRanges()
```

Реализация для этой записи пока не установлена.

<a id="sym-769980"></a>

## HdBufferArray::NeedsReallocation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferArray.h, строка 130 · function

```
bool HdBufferArray::NeedsReallocation() const
```

AST · строки 130–132

```
131 Возвращает _needsReallocation
```

<a id="sym-769981"></a>

## HdBufferArray::IsImmutable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferArray.h, строка 135 · function

```
bool HdBufferArray::IsImmutable() const
```

AST · строки 135–137

```
136 Возвращает _usageHint & HdBufferArrayUsageHintBitsImmutable
```

<a id="sym-769982"></a>

## HdBufferArray::GetUsageHint

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferArray.h, строка 140 · function

```
HdBufferArrayUsageHint HdBufferArray::GetUsageHint() const
```

AST · строки 140–142

```
141 Возвращает _usageHint
```

<a id="sym-769983"></a>

## HdBufferArray::_SetMaxNumRanges

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferArray.h, строка 151 · function

```
void HdBufferArray::_SetMaxNumRanges(size_t max)
```

Выполняет присваивание _maxNumRanges из max. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 151–151

```
151 Записывает в _maxNumRanges значение max
```

<a id="sym-769984"></a>

## HdBufferArray::_SetRangeList

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferArray.h, строка 155 · prototype

```
HD_API void HdBufferArray::_SetRangeList(std::vector<HdBufferArrayRangeSharedPtr> const & ranges)
```

Реализация для этой записи пока не установлена.

<a id="sym-769985"></a>

## HdBufferArray::HdBufferArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferArray.h, строка 160 · prototype

```
HdBufferArray::HdBufferArray(const HdBufferArray &)
```

Явное объявление · строки 160–160

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-769986"></a>

## HdBufferArray::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferArray.h, строка 161 · prototype

```
HdBufferArray & HdBufferArray::operator =(const HdBufferArray &)
```

Явное объявление · строки 161–161

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-769987"></a>

## HdBufferArrayRange::HdBufferArrayRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferArrayRange.h, строка 39 · prototype

```
HD_API HdBufferArrayRange::HdBufferArrayRange()
```

Реализация для этой записи пока не установлена.

<a id="sym-769988"></a>

## HdBufferArrayRange::~HdBufferArrayRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferArrayRange.h, строка 47 · prototype

```
HD_API HdBufferArrayRange::~HdBufferArrayRange()
```

Реализация для этой записи пока не установлена.

<a id="sym-769989"></a>

## HdBufferArrayRange::IsValid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferArrayRange.h, строка 50 · prototype

```
bool HdBufferArrayRange::IsValid() const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-769990"></a>

## HdBufferArrayRange::IsAssigned

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferArrayRange.h, строка 53 · prototype

```
bool HdBufferArrayRange::IsAssigned() const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-769991"></a>

## HdBufferArrayRange::IsImmutable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferArrayRange.h, строка 56 · prototype

```
bool HdBufferArrayRange::IsImmutable() const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-769992"></a>

## HdBufferArrayRange::RequiresStaging

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferArrayRange.h, строка 59 · prototype

```
bool HdBufferArrayRange::RequiresStaging() const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-769993"></a>

## HdBufferArrayRange::Resize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferArrayRange.h, строка 63 · prototype

```
bool HdBufferArrayRange::Resize(int numElements)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-769994"></a>

## HdBufferArrayRange::CopyData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferArrayRange.h, строка 66 · prototype

```
void HdBufferArrayRange::CopyData(HdBufferSourceSharedPtr const & bufferSource)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-769995"></a>

## HdBufferArrayRange::ReadData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferArrayRange.h, строка 69 · prototype

```
VtValue HdBufferArrayRange::ReadData(TfToken const & name) const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-769996"></a>

## HdBufferArrayRange::GetElementOffset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferArrayRange.h, строка 73 · prototype

```
int HdBufferArrayRange::GetElementOffset() const
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-769997"></a>

## HdBufferArrayRange::GetByteOffset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferArrayRange.h, строка 77 · prototype

```
int HdBufferArrayRange::GetByteOffset(TfToken const & resourceName) const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-769998"></a>

## HdBufferArrayRange::GetNumElements

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferArrayRange.h, строка 80 · prototype

```
size_t HdBufferArrayRange::GetNumElements() const
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-769999"></a>

## HdBufferArrayRange::GetVersion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferArrayRange.h, строка 83 · prototype

```
size_t HdBufferArrayRange::GetVersion() const
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-770000"></a>

## HdBufferArrayRange::IncrementVersion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hd/bufferArrayRange.h, строка 87 · prototype

```
void HdBufferArrayRange::IncrementVersion()
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

