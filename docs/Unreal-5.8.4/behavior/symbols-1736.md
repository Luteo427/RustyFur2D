# Записи 1735001–1736000

[По модулям](README.md) · [Предыдущий том](symbols-1735.md) · [Следующий том](symbols-1737.md)

<a id="sym-1735001"></a>

## boost::python::detail::make_setter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/data_members.hpp, строка 233 · function

```
object boost::python::detail::make_setter(D & x,Policies const & policies,detail::false_,...)
```

AST · строки 233–236

```
235 Возвращает detail::make_setter(&x, policies, detail::false_(), 0L)
```

<a id="sym-1735002"></a>

## boost::python::make_getter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/data_members.hpp, строка 247 · function

```
object boost::python::make_getter(D & d,Policies const & policies)
```

AST · строки 247–250

```
249 Возвращает detail::make_getter(d, policies, detail::is_member_pointer<D>(), 0L)
```

<a id="sym-1735003"></a>

## boost::python::make_getter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/data_members.hpp, строка 253 · function

```
object boost::python::make_getter(D const & d,Policies const & policies)
```

AST · строки 253–256

```
255 Возвращает detail::make_getter(d, policies, detail::is_member_pointer<D>(), 0L)
```

<a id="sym-1735004"></a>

## boost::python::make_getter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/data_members.hpp, строка 259 · function

```
object boost::python::make_getter(D & x)
```

AST · строки 259–264

```
261 Объявляет — detail::not_specified policy = detail::not_specified();
263 Возвращает detail::make_getter(x, policy, detail::is_member_pointer<D>(), 0L)
```

<a id="sym-1735005"></a>

## boost::python::make_getter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/data_members.hpp, строка 268 · function

```
object boost::python::make_getter(D const & d)
```

AST · строки 268–273

```
270 Объявляет — detail::not_specified policy = detail::not_specified();
272 Возвращает detail::make_getter(d, policy, detail::is_member_pointer<D>(), 0L)
```

<a id="sym-1735006"></a>

## boost::python::make_setter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/data_members.hpp, строка 284 · function

```
object boost::python::make_setter(D & x,Policies const & policies)
```

AST · строки 284–287

```
286 Возвращает detail::make_setter(x, policies, detail::is_member_pointer<D>(), 0)
```

<a id="sym-1735007"></a>

## boost::python::make_setter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/data_members.hpp, строка 290 · function

```
object boost::python::make_setter(D const & x,Policies const & policies)
```

AST · строки 290–293

```
292 Возвращает detail::make_setter(x, policies, detail::is_member_pointer<D>(), 0)
```

<a id="sym-1735008"></a>

## boost::python::make_setter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/data_members.hpp, строка 296 · function

```
object boost::python::make_setter(D & x)
```

AST · строки 296–299

```
298 Возвращает detail::make_setter(x, default_call_policies(), detail::is_member_pointer<D>(), 0)
```

<a id="sym-1735009"></a>

## boost::python::make_setter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/data_members.hpp, строка 303 · function

```
object boost::python::make_setter(D const & x)
```

AST · строки 303–306

```
305 Возвращает detail::make_setter(x, default_call_policies(), detail::is_member_pointer<D>(), 0)
```

<a id="sym-1735010"></a>

## boost::python::detail::def_from_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/def.hpp, строка 34 · function

```
void boost::python::detail::def_from_helper(char const * name,F const & fn,Helper const & helper)
```

AST с фрагментами · строки 34–49

```
38 Операция — typedef typename error::multiple_functions_passed_to_def< Helper::has_default_implementation >::type assertion BOOST_ATTRIBUTE_UNUSED;
42 Вызывает detail::scope_setattr_doc( name, boost::python::make_function( fn , helper.policies() , helper.keywords()) , helper.doc() )
```

<a id="sym-1735011"></a>

## boost::python::detail::def_maybe_overloads

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/def.hpp, строка 59 · function

```
void boost::python::detail::def_maybe_overloads(char const * name,Fn fn,A1 const & a1,...)
```

AST · строки 59–66

```
65 Вызывает detail::def_from_helper(name, fn, def_helper<A1>(a1))
```

<a id="sym-1735012"></a>

## boost::python::detail::def_maybe_overloads

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/def.hpp, строка 69 · function

```
void boost::python::detail::def_maybe_overloads(char const * name,SigT sig,StubsT const & stubs,detail::overloads_base const *)
```

AST · строки 69–79

```
75 Объявляет — scope current;
77 Вызывает detail::define_with_defaults( name, stubs, current, detail::get_signature(sig))
```

<a id="sym-1735013"></a>

## boost::python::detail::make_function1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/def.hpp, строка 82 · function

```
object boost::python::detail::make_function1(T fn,...)
```

Возвращает результат make_function с аргументами fn. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–82

```
82 Возвращает make_function(fn)
```

<a id="sym-1735014"></a>

## boost::python::detail::make_function1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/def.hpp, строка 85 · function

```
object boost::python::detail::make_function1(object const & x,object const *)
```

AST · строки 85–85

```
85 Возвращает x
```

<a id="sym-1735015"></a>

## boost::python::def

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/def.hpp, строка 89 · function

```
void boost::python::def(char const * name,Fn fn)
```

AST · строки 89–92

```
91 Вызывает detail::scope_setattr_doc(name, detail::make_function1(fn, &fn), 0)
```

<a id="sym-1735016"></a>

## boost::python::def

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/def.hpp, строка 95 · function

```
void boost::python::def(char const * name,Arg1T arg1,Arg2T const & arg2)
```

Передаёт управление detail::def_maybe_overloads с аргументами name, arg1, arg2, &arg2. Сам вызов записан как отдельная инструкция.

AST · строки 95–98

```
97 Вызывает detail::def_maybe_overloads(name, arg1, arg2, &arg2)
```

<a id="sym-1735017"></a>

## boost::python::def

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/def.hpp, строка 101 · function

```
void boost::python::def(char const * name,F f,A1 const & a1,A2 const & a2)
```

AST · строки 101–104

```
103 Вызывает detail::def_from_helper(name, f, detail::def_helper<A1,A2>(a1,a2))
```

<a id="sym-1735018"></a>

## boost::python::def

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/def.hpp, строка 107 · function

```
void boost::python::def(char const * name,F f,A1 const & a1,A2 const & a2,A3 const & a3)
```

AST · строки 107–110

```
109 Вызывает detail::def_from_helper(name, f, detail::def_helper<A1,A2,A3>(a1,a2,a3))
```

<a id="sym-1735019"></a>

## boost::python::def_visitor_access::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/def_visitor.hpp, строка 29 · function

```
void boost::python::def_visitor_access::visit(V const & v,classT & c)
```

AST · строки 29–32

```
31 Вызывает v.derived_visitor().visit(c)
```

<a id="sym-1735020"></a>

## boost::python::def_visitor_access::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/def_visitor.hpp, строка 36 · function

```
void boost::python::def_visitor_access::visit(V const & v,classT & c,char const * name,OptionalArgs const & options)
```

AST · строки 36–44

```
43 Вызывает v.derived_visitor().visit(c, name, options)
```

<a id="sym-1735021"></a>

## boost::python::def_visitor::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/def_visitor.hpp, строка 65 · function

```
void boost::python::def_visitor::visit(classT & c) const
```

Передаёт управление def_visitor_access::visit с аргументами *this, c. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает def_visitor_access::visit(*this, c)
```

<a id="sym-1735022"></a>

## boost::python::def_visitor::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/def_visitor.hpp, строка 72 · function

```
void boost::python::def_visitor::visit(classT & c,char const * name,OptionalArgs const & options) const
```

Передаёт управление def_visitor_access::visit с аргументами *this, c, name, options. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает def_visitor_access::visit(*this, c, name, options)
```

<a id="sym-1735023"></a>

## boost::python::def_visitor::derived_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/def_visitor.hpp, строка 78 · function

```
DerivedVisitor const & boost::python::def_visitor::derived_visitor() const
```

Границы Ctags · строки 78–81

```
80 Возвращает static_cast<DerivedVisitor const&>(*this)
```

<a id="sym-1735024"></a>

## boost::python::default_call_policies::precall

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/default_call_policies.hpp, строка 37 · function

```
bool boost::python::default_call_policies::precall(ArgumentPackage const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 37–40

```
39 Возвращает true
```

<a id="sym-1735025"></a>

## boost::python::default_call_policies::postcall

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/default_call_policies.hpp, строка 44 · function

```
PyObject * boost::python::default_call_policies::postcall(ArgumentPackage const &,PyObject * result)
```

AST · строки 44–47

```
46 Возвращает result
```

<a id="sym-1735026"></a>

## boost::python::detail::aix_init_module

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/aix_init_module.hpp, строка 21 · prototype

```
void boost::python::detail::aix_init_module(so_load_function,char const * name,void (* init_module)())
```

Реализация для этой записи пока не установлена.

<a id="sym-1735027"></a>

## boost::python::detail::is_borrowed_ptr::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/borrowed_ptr.hpp, строка 24 · prototype

```
boost::python::detail::is_borrowed_ptr::BOOST_STATIC_CONSTANT(bool,value=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1735028"></a>

## boost::python::detail::is_borrowed_ptr::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/borrowed_ptr.hpp, строка 31 · prototype

```
boost::python::detail::is_borrowed_ptr::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1735029"></a>

## boost::python::detail::is_borrowed_ptr::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/borrowed_ptr.hpp, строка 37 · prototype

```
boost::python::detail::is_borrowed_ptr::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1735030"></a>

## boost::python::detail::is_borrowed_ptr::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/borrowed_ptr.hpp, строка 43 · prototype

```
boost::python::detail::is_borrowed_ptr::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1735031"></a>

## boost::python::detail::is_borrowed_ptr::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/borrowed_ptr.hpp, строка 49 · prototype

```
boost::python::detail::is_borrowed_ptr::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1735032"></a>

## boost::python::detail::is_borrowed::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/borrowed_ptr.hpp, строка 55 · prototype

```
boost::python::detail::is_borrowed::BOOST_STATIC_CONSTANT(bool,value=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1735033"></a>

## boost::python::detail::is_borrowed::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/borrowed_ptr.hpp, строка 60 · prototype

```
boost::python::detail::is_borrowed::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1735034"></a>

## boost::python::get_managed_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/borrowed_ptr.hpp, строка 73 · function

```
T * boost::python::get_managed_object(detail::borrowed<T> const volatile * p,tag_t)
```

AST · строки 73–76

```
75 Возвращает (T*)p
```

<a id="sym-1735035"></a>

## boost::python::detail::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/caller.hpp, строка 46 · function

```
PyObject * boost::python::detail::get(mpl::int_<N>,PyObject * const & args_)
```

Возвращает результат PyTuple_GET_ITEM с аргументами args_,N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает PyTuple_GET_ITEM(args_,N)
```

<a id="sym-1735036"></a>

## boost::python::detail::arity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/caller.hpp, строка 51 · function

```
Py_ssize_t boost::python::detail::arity(PyObject * const & args_)
```

Возвращает результат PyTuple_GET_SIZE с аргументами args_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает PyTuple_GET_SIZE(args_)
```

<a id="sym-1735037"></a>

## boost::python::detail::create_result_converter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/caller.hpp, строка 75 · function

```
ResultConverter boost::python::detail::create_result_converter(ArgPackage const & args_,ResultConverter *,converter::context_result_converter *)
```

Возвращает результат ResultConverter с аргументами args_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–82

```
81 Возвращает ResultConverter(args_)
```

<a id="sym-1735038"></a>

## boost::python::detail::create_result_converter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/caller.hpp, строка 85 · function

```
ResultConverter boost::python::detail::create_result_converter(ArgPackage const &,ResultConverter *,...)
```

Возвращает результат ResultConverter без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–92

```
91 Возвращает ResultConverter()
```

<a id="sym-1735039"></a>

## boost::python::detail::converter_target_type::get_pytype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/caller.hpp, строка 98 · function

```
PyTypeObject const * boost::python::detail::converter_target_type::get_pytype()
```

AST · строки 98–101

```
100 Возвращает create_result_converter((PyObject*)0, (ResultConverter *)0, (ResultConverter *)0).get_pytype()
```

<a id="sym-1735040"></a>

## boost::python::detail::converter_target_type::get_pytype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/caller.hpp, строка 107 · function

```
PyTypeObject const * boost::python::detail::converter_target_type::get_pytype()
```

AST · строки 107–110

```
109 Возвращает 0
```

<a id="sym-1735041"></a>

## boost::python::detail::get_ret

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/caller.hpp, строка 115 · function

```
const signature_element * boost::python::detail::get_ret()
```

AST с фрагментами · строки 115–127

```
117 Операция — typedef BOOST_DEDUCED_TYPENAME Policies::template extract_return_type<Sig>::type rtype;
118 Операция — typedef typename select_result_converter<Policies, rtype>::type result_converter;
120 Объявляет — static const signature_element ret = { (is_void<rtype>::value ? "void" : type_id<rtype>().name()) , &detail::converter_target_type<result_converter>::get_pytype , boost::detail::indirect_traits::is_reference_to_non_const<rtype>::value };
126 Возвращает &ret
```

<a id="sym-1735042"></a>

## boost::python::detail::caller::caller

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/caller.hpp, строка 191 · function

```
boost::python::detail::caller::caller(F f,CallPolicies p)
```

AST · строки 191–191

```
191 Инициализирует — : base(f,p)
191 Пустое тело функции.
```

<a id="sym-1735043"></a>

## caller_arity::impl::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/caller.hpp, строка 209 · function

```
caller_arity::impl::impl(F f,Policies p)
```

AST · строки 209–209

```
209 Инициализирует — : m_data(f,p)
209 Пустое тело функции.
```

<a id="sym-1735044"></a>

## caller_arity::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/caller.hpp, строка 211 · function

```
PyObject * caller_arity::impl::operator ()(PyObject * args_,PyObject *)
```

AST с фрагментами · строки 211–241

```
216 Операция — typedef typename mpl::begin<Sig>::type first;
217 Операция — typedef typename first::type result_t;
218 Операция — typedef typename select_result_converter<Policies, result_t>::type result_converter;
219 Операция — typedef typename Policies::argument_package argument_package;
221 Объявляет — argument_package inner_args(args_);
223 Ветка препроцессора — # if N
224   Операция — # define BOOST_PP_LOCAL_MACRO(i) BOOST_PYTHON_ARG_CONVERTER(i)
225   Операция — # define BOOST_PP_LOCAL_LIMITS (0, N-1)
226   Операция — # include BOOST_PP_LOCAL_ITERATE()
230 Если (!m_data.second().precall(inner_args))
231   Возвращает 0
233 Объявляет — PyObject* result = detail::invoke( detail::invoke_tag<result_t,F>() , create_result_converter(args_, (result_converter*)0, (result_converter*)0) , m_data.first() BOOST_PP_ENUM_TRAILING_PARAMS(N, c) );
240 Возвращает m_data.second().postcall(inner_args, result)
```

<a id="sym-1735045"></a>

## caller_arity::impl::min_arity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/caller.hpp, строка 243 · function

```
unsigned caller_arity::impl::min_arity()
```

AST · строки 243–243

```
243 Возвращает N
```

<a id="sym-1735046"></a>

## caller_arity::impl::signature

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/caller.hpp, строка 245 · function

```
py_func_sig_info caller_arity::impl::signature()
```

AST · строки 245–260

```
247 Объявляет — const signature_element * sig = detail::signature<Sig>::elements();
248 Ветка препроцессора — #ifndef BOOST_PYTHON_NO_PY_SIGNATURES
252   Объявляет — const signature_element * ret = detail::get_ret<Policies, Sig>();
254   Объявляет — py_func_sig_info res = {sig, ret };
255   Ветка препроцессора — #else
256     Объявляет — py_func_sig_info res = {sig, sig };
259 Возвращает res
```

<a id="sym-1735047"></a>

## boost::python::detail::construct_pointee

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/construct.hpp, строка 11 · function

```
void boost::python::detail::construct_pointee(void * storage,Arg & x,T const volatile *)
```

AST · строки 11–14

```
13 Операция — new (storage) T(x)
```

<a id="sym-1735048"></a>

## boost::python::detail::construct_referent_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/construct.hpp, строка 17 · function

```
void boost::python::detail::construct_referent_impl(void * storage,Arg & x,T & (*)())
```

AST · строки 17–20

```
19 Вызывает construct_pointee(storage, x, (T*)0)
```

<a id="sym-1735049"></a>

## boost::python::detail::construct_referent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/construct.hpp, строка 23 · function

```
void boost::python::detail::construct_referent(void * storage,Arg const & x,T (* tag)()=0)
```

Передаёт управление construct_referent_impl с аргументами storage, x, tag. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает construct_referent_impl(storage, x, tag)
```

<a id="sym-1735050"></a>

## boost::python::detail::construct_referent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/construct.hpp, строка 29 · function

```
void boost::python::detail::construct_referent(void * storage,Arg & x,T (* tag)()=0)
```

Передаёт управление construct_referent_impl с аргументами storage, x, tag. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает construct_referent_impl(storage, x, tag)
```

<a id="sym-1735051"></a>

## boost::python::detail::convertible::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/convertible.hpp, строка 24 · function

```
no_convertible boost::python::detail::convertible::check(...)
```

AST · строки 24–24

```
24 Возвращает 0
```

<a id="sym-1735052"></a>

## boost::python::detail::convertible::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/convertible.hpp, строка 25 · function

```
yes_convertible boost::python::detail::convertible::check(Target)
```

AST · строки 25–25

```
25 Возвращает 0
```

<a id="sym-1735053"></a>

## boost::python::detail::cv_tag::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/cv_category.hpp, строка 14 · prototype

```
boost::python::detail::cv_tag::BOOST_STATIC_CONSTANT(bool,is_const=is_const_)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1735054"></a>

## boost::python::detail::cv_tag::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/cv_category.hpp, строка 15 · prototype

```
boost::python::detail::cv_tag::BOOST_STATIC_CONSTANT(bool,is_volatile=is_volatile_)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1735055"></a>

## boost::python::detail::dealloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/dealloc.hpp, строка 11 · function

```
void boost::python::detail::dealloc(PyObject * self)
```

Передаёт управление PyObject_Del с аргументами self. Сам вызов записан как отдельная инструкция.

AST · строки 11–14

```
13 Вызывает PyObject_Del(self)
```

<a id="sym-1735056"></a>

## boost::python::detail::decorated_type_info::decorated_type_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/decorated_type_id.hpp, строка 18 · prototype

```
boost::python::detail::decorated_type_info::decorated_type_info(type_info,decoration=decoration ())
```

[Разбор связанной реализации](symbols-1736.md#sym-1735061)

<a id="sym-1735057"></a>

## boost::python::detail::decorated_type_info::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/decorated_type_id.hpp, строка 20 · prototype

```
bool boost::python::detail::decorated_type_info::operator <(decorated_type_info const & rhs) const
```

[Разбор связанной реализации](symbols-1736.md#sym-1735062)

<a id="sym-1735058"></a>

## boost::python::detail::decorated_type_info::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/decorated_type_id.hpp, строка 21 · prototype

```
bool boost::python::detail::decorated_type_info::operator ==(decorated_type_info const & rhs) const
```

[Разбор связанной реализации](symbols-1736.md#sym-1735063)

<a id="sym-1735059"></a>

## boost::python::detail::decorated_type_info::operator type_info const&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/decorated_type_id.hpp, строка 25 · prototype

```
boost::python::detail::decorated_type_info::operator type_info const&() const
```

[Разбор связанной реализации](symbols-1736.md#sym-1735064)

<a id="sym-1735060"></a>

## boost::python::detail::decorated_type_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/decorated_type_id.hpp, строка 35 · function

```
decorated_type_info boost::python::detail::decorated_type_id(boost::type<T> * =0)
```

Границы Ctags · строки 35–47

```
37 Возвращает decorated_type_info( type_id<T>() , decorated_type_info::decoration( (is_const<T>::value || indirect_traits::is_reference_to_const<T>::value ? decorated_type_info::const_ : 0) | (is_volatile<T>::value || indirect_traits::is_reference_to_volatile<T>::value ? decorated_type_info::volatile_ : 0) | (is_reference<T>::value ? decorated_type_info::reference : 0) ) )
```

<a id="sym-1735061"></a>

## boost::python::detail::decorated_type_info::decorated_type_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/decorated_type_id.hpp, строка 49 · function

```
boost::python::detail::decorated_type_info::decorated_type_info(type_info base_t,decoration decoration)
```

AST · строки 49–53

```
50 Инициализирует — : m_decoration(decoration) , m_base_type(base_t)
52 Пустое тело функции.
```

<a id="sym-1735062"></a>

## boost::python::detail::decorated_type_info::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/decorated_type_id.hpp, строка 55 · function

```
bool boost::python::detail::decorated_type_info::operator <(decorated_type_info const & rhs) const
```

AST · строки 55–60

```
57 Возвращает m_decoration < rhs.m_decoration || (m_decoration == rhs.m_decoration && m_base_type < rhs.m_base_type)
```

<a id="sym-1735063"></a>

## boost::python::detail::decorated_type_info::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/decorated_type_id.hpp, строка 62 · function

```
bool boost::python::detail::decorated_type_info::operator ==(decorated_type_info const & rhs) const
```

AST · строки 62–65

```
64 Возвращает m_decoration == rhs.m_decoration && m_base_type == rhs.m_base_type
```

<a id="sym-1735064"></a>

## boost::python::detail::decorated_type_info::operator type_info const&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/decorated_type_id.hpp, строка 67 · function

```
boost::python::detail::decorated_type_info::operator type_info const&() const
```

Границы Ctags · строки 67–70

```
69 Возвращает m_base_type
```

<a id="sym-1735065"></a>

## boost::python::detail::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/decorated_type_id.hpp, строка 72 · prototype

```
BOOST_PYTHON_DECL std::ostream & boost::python::detail::operator <<(std::ostream &,decorated_type_info const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735066"></a>

## boost::python::detail::decref_guard::decref_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/decref_guard.hpp, строка 12 · function

```
boost::python::detail::decref_guard::decref_guard(PyObject * o)
```

AST · строки 12–12

```
12 Инициализирует — : obj(o)
12 Пустое тело функции.
```

<a id="sym-1735067"></a>

## boost::python::detail::decref_guard::~decref_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/decref_guard.hpp, строка 13 · function

```
boost::python::detail::decref_guard::~decref_guard()
```

Передаёт управление Py_XDECREF с аргументами obj. Сам вызов записан как отдельная инструкция.

AST · строки 13–13

```
13 Вызывает Py_XDECREF(obj)
```

<a id="sym-1735068"></a>

## boost::python::detail::decref_guard::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/decref_guard.hpp, строка 14 · function

```
void boost::python::detail::decref_guard::cancel()
```

Выполняет присваивание obj из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 14–14

```
14 Записывает в obj значение 0
```

<a id="sym-1735069"></a>

## boost::python::detail::tuple_extract_impl::apply::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/def_helper.hpp, строка 43 · function

```
Tuple::head_type boost::python::detail::tuple_extract_impl::apply::extract(Tuple const & x)
```

Возвращает результат x.get_head без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает x.get_head()
```

<a id="sym-1735070"></a>

## boost::python::detail::tuple_extract_impl::apply::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/def_helper.hpp, строка 62 · function

```
result_type boost::python::detail::tuple_extract_impl::apply::extract(Tuple const & x)
```

AST · строки 62–65

```
64 Возвращает next::extract(x.get_tail())
```

<a id="sym-1735071"></a>

## boost::python::detail::tuple_extract_base_select::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/def_helper.hpp, строка 77 · prototype

```
boost::python::detail::tuple_extract_base_select::BOOST_STATIC_CONSTANT(bool,match=match_t::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1735072"></a>

## boost::python::detail::def_helper::def_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/def_helper.hpp, строка 165 · function

```
boost::python::detail::def_helper::def_helper(T1 const & a1)
```

AST · строки 165–165

```
165 Инициализирует — : m_all(a1,m_nil,m_nil,m_nil)
165 Пустое тело функции.
```

<a id="sym-1735073"></a>

## boost::python::detail::def_helper::def_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/def_helper.hpp, строка 166 · function

```
boost::python::detail::def_helper::def_helper(T1 const & a1,T2 const & a2)
```

AST · строки 166–166

```
166 Инициализирует — : m_all(a1,a2,m_nil,m_nil)
166 Пустое тело функции.
```

<a id="sym-1735074"></a>

## boost::python::detail::def_helper::def_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/def_helper.hpp, строка 167 · function

```
boost::python::detail::def_helper::def_helper(T1 const & a1,T2 const & a2,T3 const & a3)
```

AST · строки 167–167

```
167 Инициализирует — : m_all(a1,a2,a3,m_nil)
167 Пустое тело функции.
```

<a id="sym-1735075"></a>

## boost::python::detail::def_helper::def_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/def_helper.hpp, строка 168 · function

```
boost::python::detail::def_helper::def_helper(T1 const & a1,T2 const & a2,T3 const & a3,T4 const & a4)
```

AST · строки 168–168

```
168 Инициализирует — : m_all(a1,a2,a3,a4)
168 Пустое тело функции.
```

<a id="sym-1735076"></a>

## boost::python::detail::def_helper::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/def_helper.hpp, строка 177 · prototype

```
boost::python::detail::def_helper::BOOST_STATIC_CONSTANT(bool,has_default_implementation=(!is_same<default_implementation_t,void (not_specified::*)()>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

Комментарий исходника

```
Users must not supply a default implementation for non-class
methods.
```

<a id="sym-1735077"></a>

## boost::python::detail::def_helper::doc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/def_helper.hpp, строка 183 · function

```
char const * boost::python::detail::def_helper::doc() const
```

AST · строки 183–186

```
185 Возвращает doc_extract<all_t>::extract(m_all)
```

<a id="sym-1735078"></a>

## boost::python::detail::def_helper::keywords

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/def_helper.hpp, строка 188 · function

```
keyword_extract<all_t>::result_type boost::python::detail::def_helper::keywords() const
```

AST · строки 188–191

```
190 Возвращает keyword_extract<all_t>::extract(m_all)
```

<a id="sym-1735079"></a>

## boost::python::detail::def_helper::policies

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/def_helper.hpp, строка 193 · function

```
policy_extract<all_t>::result_type boost::python::detail::def_helper::policies() const
```

AST · строки 193–196

```
195 Возвращает policy_extract<all_t>::extract(m_all)
```

<a id="sym-1735080"></a>

## boost::python::detail::def_helper::default_implementation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/def_helper.hpp, строка 198 · function

```
default_implementation_t boost::python::detail::def_helper::default_implementation() const
```

AST · строки 198–201

```
200 Возвращает default_implementation_extract<all_t>::extract(m_all)
```

<a id="sym-1735081"></a>

## boost::python::detail::name_space_def

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/defaults_def.hpp, строка 47 · function

```
void boost::python::detail::name_space_def(NameSpaceT & name_space,char const * name,Func f,keyword_range const & kw,CallPolicies const & policies,char const * doc,objects::class_base *)
```

AST · строки 47–65

```
57 Операция — typedef typename NameSpaceT::wrapped_type wrapped_type;
59 Вызывает objects::add_to_namespace( name_space, name, detail::make_keyword_range_function( f, policies, kw, get_signature(f, (wrapped_type*)0)) , doc )
```

<a id="sym-1735082"></a>

## boost::python::detail::name_space_def

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/defaults_def.hpp, строка 68 · function

```
void boost::python::detail::name_space_def(object & name_space,char const * name,Func f,keyword_range const & kw,CallPolicies const & policies,char const * doc,...)
```

AST · строки 68–84

```
78 Объявляет — scope within(name_space);
80 Вызывает detail::scope_setattr_doc( name , detail::make_keyword_range_function(f, policies, kw) , doc)
```

<a id="sym-1735083"></a>

## boost::python::detail::name_space_def

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/defaults_def.hpp, строка 88 · function

```
void boost::python::detail::name_space_def(NameSpaceT & name_space,char const * name,Func f,keyword_range const & kw,CallPolicies const & policies,char const * doc,module *)
```

Передаёт управление name_space.def с аргументами name, f, policies, doc. Сам вызов записан как отдельная инструкция.

AST · строки 88–99

```
98 Вызывает name_space.def(name, f, policies, doc)
```

<a id="sym-1735084"></a>

## boost::python::detail::define_with_defaults_helper::def

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/defaults_def.hpp, строка 162 · function

```
void boost::python::detail::define_with_defaults_helper::def(char const * name,StubsT stubs,keyword_range kw,CallPolicies const & policies,NameSpaceT & name_space,char const * doc)
```

AST · строки 162–178

```
171 Вызывает define_stub_function<N>::define(name, stubs, kw, policies, name_space, doc)
173 Если (kw.second > kw.first)
174   Операция — --kw.second
177 Вызывает define_with_defaults_helper<N-1>::def(name, stubs, kw, policies, name_space, doc)
```

<a id="sym-1735085"></a>

## boost::python::detail::define_with_defaults_helper::def

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/defaults_def.hpp, строка 186 · function

```
void boost::python::detail::define_with_defaults_helper::def(char const * name,StubsT stubs,keyword_range const & kw,CallPolicies const & policies,NameSpaceT & name_space,char const * doc)
```

AST · строки 186–197

```
195 Вызывает define_stub_function<0>::define(name, stubs, kw, policies, name_space, doc)
```

<a id="sym-1735086"></a>

## boost::python::detail::define_with_defaults

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/defaults_def.hpp, строка 230 · function

```
void boost::python::detail::define_with_defaults(char const * name,OverloadsT const & overloads,NameSpaceT & name_space,SigT const &)
```

AST · строки 230–257

```
236 Операция — typedef typename mpl::front<SigT>::type return_type;
237 Операция — typedef typename OverloadsT::void_return_type void_return_type;
238 Операция — typedef typename OverloadsT::non_void_return_type non_void_return_type;
240 Операция — typedef typename mpl::if_c< is_same<void, return_type>::value , void_return_type , non_void_return_type >::type stubs_type;
246 Вызывает BOOST_STATIC_ASSERT( (stubs_type::max_args) <= mpl::size<SigT>::value)
249 Операция — typedef typename stubs_type::template gen<SigT> gen_type;
250 Вызывает define_with_defaults_helper<stubs_type::n_funcs-1>::def( name , gen_type() , overloads.keywords() , overloads.call_policies() , name_space , overloads.doc_string())
```

<a id="sym-1735087"></a>

## define_stub_function::define

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/defaults_def.hpp, строка 272 · function

```
void define_stub_function::define(char const * name,StubsT const &,keyword_range const & kw,CallPolicies const & policies,NameSpaceT & name_space,char const * doc)
```

AST · строки 272–288

```
280 Вызывает detail::name_space_def( name_space , name , &StubsT::BOOST_PP_CAT(func_, BOOST_PP_ITERATION()) , kw , policies , doc , &name_space)
```

<a id="sym-1735088"></a>

## boost::python::detail::overloads_base::overloads_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/defaults_gen.hpp, строка 39 · function

```
boost::python::detail::overloads_base::overloads_base(char const * doc_)
```

AST · строки 39–40

```
40 Инициализирует — : m_doc(doc_)
40 Пустое тело функции.
```

<a id="sym-1735089"></a>

## boost::python::detail::overloads_base::overloads_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/defaults_gen.hpp, строка 42 · function

```
boost::python::detail::overloads_base::overloads_base(char const * doc_,detail::keyword_range const & kw)
```

AST · строки 42–43

```
43 Инициализирует — : m_doc(doc_), m_keywords(kw)
43 Пустое тело функции.
```

<a id="sym-1735090"></a>

## boost::python::detail::overloads_base::doc_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/defaults_gen.hpp, строка 45 · function

```
char const * boost::python::detail::overloads_base::doc_string() const
```

AST · строки 45–48

```
47 Возвращает m_doc
```

<a id="sym-1735091"></a>

## boost::python::detail::overloads_base::keywords

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/defaults_gen.hpp, строка 50 · function

```
detail::keyword_range const & boost::python::detail::overloads_base::keywords() const
```

Границы Ctags · строки 50–53

```
52 Возвращает m_keywords
```

<a id="sym-1735092"></a>

## boost::python::detail::overloads_proxy::overloads_proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/defaults_gen.hpp, строка 69 · function

```
boost::python::detail::overloads_proxy::overloads_proxy(CallPoliciesT const & policies_,char const * doc,keyword_range const & kw)
```

AST · строки 69–76

```
74 Инициализирует — : overloads_base(doc, kw) , policies(policies_)
76 Пустое тело функции.
```

<a id="sym-1735093"></a>

## boost::python::detail::overloads_proxy::call_policies

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/defaults_gen.hpp, строка 79 · function

```
CallPoliciesT boost::python::detail::overloads_proxy::call_policies() const
```

AST · строки 79–82

```
81 Возвращает policies
```

<a id="sym-1735094"></a>

## boost::python::detail::overloads_common::overloads_common

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/defaults_gen.hpp, строка 95 · function

```
boost::python::detail::overloads_common::overloads_common(char const * doc)
```

AST · строки 95–96

```
96 Инициализирует — : overloads_base(doc)
96 Пустое тело функции.
```

<a id="sym-1735095"></a>

## boost::python::detail::overloads_common::overloads_common

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/defaults_gen.hpp, строка 98 · function

```
boost::python::detail::overloads_common::overloads_common(char const * doc,keyword_range const & kw)
```

AST · строки 98–99

```
99 Инициализирует — : overloads_base(doc, kw)
99 Пустое тело функции.
```

<a id="sym-1735096"></a>

## boost::python::detail::overloads_common::call_policies

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/defaults_gen.hpp, строка 102 · function

```
default_call_policies boost::python::detail::overloads_common::call_policies() const
```

Возвращает результат default_call_policies без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает default_call_policies()
```

<a id="sym-1735097"></a>

## boost::python::detail::overloads_common::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/defaults_gen.hpp, строка 109 · function

```
overloads_proxy<CallPoliciesT,DerivedT> boost::python::detail::overloads_common::operator [](CallPoliciesT const & policies) const
```

AST · строки 109–113

```
111 Возвращает overloads_proxy<CallPoliciesT, DerivedT>( policies, this->doc_string(), this->keywords())
```

<a id="sym-1735098"></a>

## boost::python::detail::value_destroyer::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/destroy.hpp, строка 18 · function

```
void boost::python::detail::value_destroyer::execute(T const volatile * p)
```

AST · строки 18–21

```
20 Вызывает p->~T()
```

<a id="sym-1735099"></a>

## boost::python::detail::value_destroyer::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/destroy.hpp, строка 28 · function

```
void boost::python::detail::value_destroyer::execute(A *,T const volatile * const first)
```

AST · строки 28–36

```
30 Цикл — for (T const volatile* p = first; p != first + sizeof(A)/sizeof(T); ++p)
32   Вызывает value_destroyer< is_array<T>::value >::execute(p)
```

<a id="sym-1735100"></a>

## boost::python::detail::value_destroyer::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/destroy.hpp, строка 39 · function

```
void boost::python::detail::value_destroyer::execute(T const volatile * p)
```

Передаёт управление execute с аргументами p, *p. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает execute(p, *p)
```

<a id="sym-1735101"></a>

## boost::python::detail::destroy_referent_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/destroy.hpp, строка 46 · function

```
void boost::python::detail::destroy_referent_impl(void * p,T & (*)())
```

AST · строки 46–53

```
50 Вызывает value_destroyer< (is_array<T>::value) >::execute((const volatile T*)p)
```

<a id="sym-1735102"></a>

## boost::python::detail::destroy_referent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/destroy.hpp, строка 56 · function

```
void boost::python::detail::destroy_referent(void * p,T (*)()=0)
```

AST · строки 56–59

```
58 Вызывает destroy_referent_impl(p, (T(*)())0)
```

<a id="sym-1735103"></a>

## boost::python::detail::exception_handler::exception_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/exception_handler.hpp, строка 23 · prototype

```
boost::python::detail::exception_handler::exception_handler(handler_function const & impl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735104"></a>

## boost::python::detail::exception_handler::handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/exception_handler.hpp, строка 25 · prototype

```
bool boost::python::detail::exception_handler::handle(function0<void> const & f) const
```

[Разбор связанной реализации](symbols-1736.md#sym-1735106)

<a id="sym-1735105"></a>

## boost::python::detail::exception_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/exception_handler.hpp, строка 27 · prototype

```
bool boost::python::detail::exception_handler::operator ()(function0<void> const & f) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735106"></a>

## boost::python::detail::exception_handler::handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/exception_handler.hpp, строка 39 · function

```
bool boost::python::detail::exception_handler::handle(function0<void> const & f) const
```

Возвращает результат this->m_impl с аргументами *this, f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает this->m_impl(*this, f)
```

<a id="sym-1735107"></a>

## boost::python::detail::register_exception_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/exception_handler.hpp, строка 44 · prototype

```
BOOST_PYTHON_DECL void boost::python::detail::register_exception_handler(handler_function const & f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735108"></a>

## boost::python::detail::force_instantiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/force_instantiate.hpp, строка 14 · function

```
void boost::python::detail::force_instantiate(T const &)
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-1735109"></a>

## boost::python::detail::is_wrapper_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/is_wrapper.hpp, строка 17 · prototype

```
is_not_wrapper boost::python::detail::is_wrapper_helper(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735110"></a>

## boost::python::detail::is_wrapper_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/is_wrapper.hpp, строка 19 · prototype

```
char boost::python::detail::is_wrapper_helper(wrapper<T> const volatile *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735111"></a>

## boost::python::detail::make_keyword_range_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/make_keyword_range_fn.hpp, строка 26 · function

```
object boost::python::detail::make_keyword_range_function(F f,Policies const & policies,keyword_range const & kw)
```

AST · строки 26–33

```
31 Возвращает detail::make_function_aux( f, policies, detail::get_signature(f), kw, mpl::int_<0>())
```

<a id="sym-1735112"></a>

## boost::python::detail::make_keyword_range_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/make_keyword_range_fn.hpp, строка 36 · function

```
object boost::python::detail::make_keyword_range_function(F f,Policies const & policies,keyword_range const & kw,Signature const & sig)
```

AST · строки 36–44

```
42 Возвращает detail::make_function_aux( f, policies, sig, kw, mpl::int_<0>())
```

<a id="sym-1735113"></a>

## boost::python::detail::make_keyword_range_constructor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/make_keyword_range_fn.hpp, строка 54 · function

```
object boost::python::detail::make_keyword_range_constructor(CallPolicies const & policies,detail::keyword_range const & kw,Holder * =0,ArgList * =0,Arity * =0)
```

AST с фрагментами · строки 54–68

```
60 Ветка препроцессора — #if !defined( BOOST_PYTHON_NO_PY_SIGNATURES) && defined( BOOST_PYTHON_PY_SIGNATURES_PROPER_INIT_SELF_TYPE)
61   Вызывает python_class<BOOST_DEDUCED_TYPENAME Holder::value_type>::register_()
63 Возвращает detail::make_keyword_range_function( objects::make_holder<Arity::value> ::template apply<Holder,ArgList>::execute , policies , kw)
```

<a id="sym-1735114"></a>

## boost::python::detail::map_entry::map_entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/map_entry.hpp, строка 15 · function

```
boost::python::detail::map_entry::map_entry()
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-1735115"></a>

## boost::python::detail::map_entry::map_entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/map_entry.hpp, строка 16 · function

```
boost::python::detail::map_entry::map_entry(Key k)
```

AST · строки 16–16

```
16 Инициализирует — : key(k), value()
16 Пустое тело функции.
```

<a id="sym-1735116"></a>

## boost::python::detail::map_entry::map_entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/map_entry.hpp, строка 17 · function

```
boost::python::detail::map_entry::map_entry(Key k,Value v)
```

AST · строки 17–17

```
17 Инициализирует — : key(k), value(v)
17 Пустое тело функции.
```

<a id="sym-1735117"></a>

## boost::python::detail::map_entry::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/map_entry.hpp, строка 19 · function

```
bool boost::python::detail::map_entry::operator <(map_entry const & rhs) const
```

Результат определяет оператор < для левого операнда this->key и правого операнда rhs.key.

AST · строки 19–22

```
21 Возвращает this->key < rhs.key
```

<a id="sym-1735118"></a>

## boost::python::detail::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/map_entry.hpp, строка 29 · function

```
bool boost::python::detail::operator <(map_entry<Key,Value> const & e,Key const & k)
```

Результат определяет оператор < для левого операнда e.key и правого операнда k.

AST · строки 29–32

```
31 Возвращает e.key < k
```

<a id="sym-1735119"></a>

## boost::python::detail::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/map_entry.hpp, строка 35 · function

```
bool boost::python::detail::operator <(Key const & k,map_entry<Key,Value> const & e)
```

Результат определяет оператор < для левого операнда k и правого операнда e.key.

AST · строки 35–38

```
37 Возвращает k < e.key
```

<a id="sym-1735120"></a>

## boost::python::detail::typeid_nonref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/msvc_typeinfo.hpp, строка 28 · function

```
typeinfo boost::python::detail::typeid_nonref(T const volatile *)
```

Возвращает результат typeid с аргументами T. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает typeid(T)
```

<a id="sym-1735121"></a>

## boost::python::detail::typeid_ref_1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/msvc_typeinfo.hpp, строка 31 · function

```
typeinfo boost::python::detail::typeid_ref_1(T & (*)())
```

AST · строки 31–34

```
33 Возвращает detail::typeid_nonref((T*)0)
```

<a id="sym-1735122"></a>

## boost::python::detail::typeid_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/msvc_typeinfo.hpp, строка 38 · function

```
typeinfo boost::python::detail::typeid_ref(type<T> *,T & (*)(type<T>))
```

AST · строки 38–41

```
40 Возвращает detail::typeid_nonref((T*)0)
```

<a id="sym-1735123"></a>

## boost::python::detail::typeid_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/msvc_typeinfo.hpp, строка 45 · function

```
typeinfo boost::python::detail::typeid_ref(type<T> *,...)
```

AST · строки 45–48

```
47 Возвращает detail::typeid_ref_1((T(*)())0)
```

<a id="sym-1735124"></a>

## boost::python::detail::is_ref_tester1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/msvc_typeinfo.hpp, строка 56 · function

```
T & (*)(type<T>) boost::python::detail::is_ref_tester1(type<T>)
```

Границы Ctags · строки 56–56

```
56 Возвращает 0
```

<a id="sym-1735125"></a>

## boost::python::detail::is_ref_tester1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/msvc_typeinfo.hpp, строка 57 · function

```
char BOOST_PYTT_DECL boost::python::detail::is_ref_tester1(...)
```

AST · строки 57–57

```
57 Возвращает 0
```

<a id="sym-1735126"></a>

## boost::python::detail::msvc_typeid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/msvc_typeinfo.hpp, строка 60 · function

```
typeinfo boost::python::detail::msvc_typeid(boost::type<T> *)
```

AST · строки 60–65

```
62 Возвращает detail::typeid_ref( (boost::type<T>*)0, detail::is_ref_tester1(type<T>()) )
```

<a id="sym-1735127"></a>

## boost::python::detail::msvc_typeid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/msvc_typeinfo.hpp, строка 68 · function

```
typeinfo boost::python::detail::msvc_typeid(boost::type<void> *)
```

Возвращает результат typeid с аргументами void. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST с фрагментами · строки 68–71

```
70 Возвращает typeid(void)
```

<a id="sym-1735128"></a>

## boost::python::detail::assert_array_typeid_compiles

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/msvc_typeinfo.hpp, строка 74 · function

```
typeinfo boost::python::detail::assert_array_typeid_compiles()
```

AST · строки 74–78

```
76 Возвращает msvc_typeid((boost::type<char const[3]>*)0) , msvc_typeid((boost::type<char[3]>*)0)
```

<a id="sym-1735129"></a>

## boost::python::detail::none

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/none.hpp, строка 16 · function

```
PyObject * boost::python::detail::none()
```

AST · строки 16–16

```
16 Вызывает Py_INCREF(Py_None)
16 Возвращает Py_None
```

<a id="sym-1735130"></a>

## boost::python::detail::nullary_function_adaptor::nullary_function_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/nullary_function_adaptor.hpp, строка 22 · function

```
boost::python::detail::nullary_function_adaptor::nullary_function_adaptor(NullaryFunction fn)
```

AST · строки 22–24

```
23 Инициализирует — : m_fn(fn)
24 Пустое тело функции.
```

<a id="sym-1735131"></a>

## boost::python::detail::nullary_function_adaptor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/nullary_function_adaptor.hpp, строка 26 · function

```
void boost::python::detail::nullary_function_adaptor::operator ()() const
```

Передаёт управление m_fn без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 26–26

```
26 Вызывает m_fn()
```

<a id="sym-1735132"></a>

## boost::python::detail::define_with_defaults

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/overloads_fwd.hpp, строка 14 · prototype

```
void boost::python::detail::define_with_defaults(char const * name,OverloadsT const &,NameSpaceT &,SigT const &)
```

[Разбор связанной реализации](symbols-1736.md#sym-1735086)

<a id="sym-1735133"></a>

## boost::python::detail::python_class::converter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/python_type.hpp, строка 19 · function

```
void * boost::python::detail::python_class::converter(PyObject * p)
```

AST · строки 19–21

```
20 Возвращает p
```

<a id="sym-1735134"></a>

## boost::python::detail::python_class::register_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/python_type.hpp, строка 23 · function

```
void boost::python::detail::python_class::register_()
```

AST · строки 23–31

```
25 Объявляет — static bool first_time = true;
27 Если ( !first_time )
27   Завершает вызов без значения
29 Записывает в first_time значение false
30 Вызывает converter::registry::insert(&converter, boost::python::type_id<this_type>(), &converter::registered_pytype_direct<T>::get_pytype)
```

<a id="sym-1735135"></a>

## boost::python::detail::referent_size::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/referent_storage.hpp, строка 31 · prototype

```
boost::python::detail::referent_size::BOOST_STATIC_CONSTANT(std::size_t,value=sizeof (T))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1735136"></a>

## boost::python::detail::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/result.hpp, строка 44 · function

```
boost::type<R> * boost::python::detail::result(R (T::*),int=0)
```

Границы Ctags · строки 44–44

```
44 Возвращает 0
```

<a id="sym-1735137"></a>

## boost::python::detail::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/result.hpp, строка 73 · function

```
result_result<X>::type boost::python::detail::result(X const &,short)
```

AST · строки 73–73

```
73 Возвращает 0
```

<a id="sym-1735138"></a>

## boost::python::detail::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/result.hpp, строка 78 · function

```
boost::type<typename X::result_type> * boost::python::detail::result(X const &,short=0)
```

AST · строки 78–78

```
78 Возвращает 0
```

<a id="sym-1735139"></a>

## R

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/result.hpp, строка 124 · function

```
boost::type<R> * result ((BOOST_PP_ENUM_PARAMS_Z (1,N,A))Q,int=0) R(T::*)
```

Границы Ctags · строки 124–127

```
126 Возвращает 0
```

<a id="sym-1735140"></a>

## boost::python::detail::scope_setattr_doc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/scope.hpp, строка 12 · prototype

```
void BOOST_PYTHON_DECL boost::python::detail::scope_setattr_doc(char const * name,object const & obj,char const * doc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735141"></a>

## signature_arity::impl::elements

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/signature.hpp, строка 75 · function

```
signature_element const * signature_arity::impl::elements()
```

AST с фрагментами · строки 75–100

```
77 Объявляет — static signature_element const result[N+2] = { #ifndef BOOST_PYTHON_NO_PY_SIGNATURES # define BOOST_PP_LOCAL_MACRO(i) \ { \ type_id<BOOST_DEDUCED_TYPENAME mpl::at_c<Sig,i>::type>().name() \ , &converter::expected_pytype_for_arg<BOOST_DEDUCED_TYPENAME mpl::at_c<Sig,i>::type>::get_pytype \ , indirect_traits::is_reference_to_non_const<BOOST_DEDUCED_TYPENAME mpl::at_c<Sig,i>::type>::value \ }, #else # define BOOST_PP_LOCAL_MACRO(i) \ { \ type_id<BOOST_DEDUCED_TYPENAME mpl::at_c<Sig,i>::type>().name() \ , 0 \ , indirect_traits::is_reference_to_non_const<BOOST_DEDUCED_TYPENAME mpl::at_c<Sig,i>::type>::value \ }, #endif # define BOOST_PP_LOCAL_LIMITS (0, N) # include BOOST_PP_LOCAL_ITERATE() {0,0,0} };
99 Возвращает result
```

<a id="sym-1735142"></a>

## boost::python::detail::target

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/target.hpp, строка 33 · function

```
T & (*)() boost::python::detail::target(R (T::*))
```

Границы Ctags · строки 33–33

```
33 Возвращает 0
```

<a id="sym-1735143"></a>

## BOOST_PP_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/target.hpp, строка 52 · function

```
BOOST_PP_IF(N,A0,void)
```

AST · строки 52–55

```
54 Возвращает 0
```

<a id="sym-1735144"></a>

## boost::python::detail::translate_exception::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/translate_exception.hpp, строка 39 · function

```
bool boost::python::detail::translate_exception::operator ()(exception_handler const & handler,function0<void> const & f,typename call_traits<Translate>::param_type translate) const
```

AST с фрагментами · строки 39–62

```
44 Фрагмент с неоднозначным синтаксисом — try { return handler(f); }
49 Ветка препроцессора — # if defined(__linux__) && defined(__GNUC__) \
54   Фрагмент с неоднозначным синтаксисом — catch(exception_non_ref& e)
55   Ветка препроцессора — # else
56   Фрагмент с неоднозначным синтаксисом — catch(exception_cref e)
59 Вызывает translate(e)
60 Возвращает true
```

<a id="sym-1735145"></a>

## boost::python::detail::unwind_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/unwind_type.hpp, строка 20 · prototype

```
Generator::result_type boost::python::detail::unwind_type(U const & p,Generator * =0)
```

[Разбор связанной реализации](symbols-1736.md#sym-1735154)

<a id="sym-1735146"></a>

## boost::python::detail::unwind_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/unwind_type.hpp, строка 25 · prototype

```
Generator::result_type boost::python::detail::unwind_type(boost::type<U> * p=0,Generator * =0)
```

[Разбор связанной реализации](symbols-1736.md#sym-1735159)

<a id="sym-1735147"></a>

## boost::python::detail::unwind_type_cv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/unwind_type.hpp, строка 30 · function

```
Generator::result_type boost::python::detail::unwind_type_cv(U * p,cv_unqualified,Generator * =0)
```

Возвращает результат Generator::execute с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает Generator::execute(p)
```

<a id="sym-1735148"></a>

## boost::python::detail::unwind_type_cv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/unwind_type.hpp, строка 37 · function

```
Generator::result_type boost::python::detail::unwind_type_cv(U const * p,const_,Generator * =0)
```

AST · строки 37–40

```
39 Возвращает unwind_type(const_cast<U*>(p), (Generator*)0)
```

<a id="sym-1735149"></a>

## boost::python::detail::unwind_type_cv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/unwind_type.hpp, строка 44 · function

```
Generator::result_type boost::python::detail::unwind_type_cv(U volatile * p,volatile_,Generator * =0)
```

AST · строки 44–47

```
46 Возвращает unwind_type(const_cast<U*>(p), (Generator*)0)
```

<a id="sym-1735150"></a>

## boost::python::detail::unwind_type_cv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/unwind_type.hpp, строка 51 · function

```
Generator::result_type boost::python::detail::unwind_type_cv(U const volatile * p,const_volatile_,Generator * =0)
```

AST · строки 51–54

```
53 Возвращает unwind_type(const_cast<U*>(p), (Generator*)0)
```

<a id="sym-1735151"></a>

## boost::python::detail::unwind_ptr_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/unwind_type.hpp, строка 58 · function

```
Generator::result_type boost::python::detail::unwind_ptr_type(U * p,Generator * =0)
```

AST · строки 58–62

```
60 Операция — typedef typename cv_category<U>::type tag;
61 Возвращает unwind_type_cv<Generator>(p, tag())
```

<a id="sym-1735152"></a>

## boost::python::detail::unwind_helper::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/unwind_type.hpp, строка 69 · function

```
Generator::result_type boost::python::detail::unwind_helper::execute(U p,Generator * =0)
```

AST · строки 69–72

```
71 Возвращает unwind_ptr_type(p, (Generator*)0)
```

<a id="sym-1735153"></a>

## boost::python::detail::unwind_helper::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/unwind_type.hpp, строка 80 · function

```
Generator::result_type boost::python::detail::unwind_helper::execute(U & p,Generator * =0)
```

AST · строки 80–83

```
82 Возвращает unwind_ptr_type(&p, (Generator*)0)
```

<a id="sym-1735154"></a>

## boost::python::detail::unwind_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/unwind_type.hpp, строка 89 · function

```
Generator::result_type boost::python::detail::unwind_type(U const & p,Generator *)
```

AST · строки 89–95

```
94 Возвращает unwind_helper<is_pointer<U>::value>::execute(p, (Generator*)0)
```

<a id="sym-1735155"></a>

## boost::python::detail::unwind_helper2::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/unwind_type.hpp, строка 105 · function

```
Generator::result_type boost::python::detail::unwind_helper2::execute(U (*)(),Generator * =0)
```

AST · строки 105–108

```
107 Возвращает unwind_ptr_type((U*)0, (Generator*)0)
```

<a id="sym-1735156"></a>

## boost::python::detail::unwind_helper2::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/unwind_type.hpp, строка 116 · function

```
Generator::result_type boost::python::detail::unwind_helper2::execute(U * (*)(),Generator * =0)
```

AST · строки 116–119

```
118 Возвращает unwind_ptr_type((U*)0, (Generator*)0)
```

<a id="sym-1735157"></a>

## boost::python::detail::unwind_helper2::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/unwind_type.hpp, строка 127 · function

```
Generator::result_type boost::python::detail::unwind_helper2::execute(U & (*)(),Generator * =0)
```

AST · строки 127–130

```
129 Возвращает unwind_ptr_type((U*)0, (Generator*)0)
```

<a id="sym-1735158"></a>

## boost::python::detail::unwind_helper2::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/unwind_type.hpp, строка 138 · function

```
Generator::result_type boost::python::detail::unwind_helper2::execute(U & (*)(),Generator * =0)
```

AST · строки 138–141

```
140 Возвращает unwind_ptr_type(U(0), (Generator*)0)
```

<a id="sym-1735159"></a>

## boost::python::detail::unwind_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/unwind_type.hpp, строка 154 · function

```
Generator::result_type boost::python::detail::unwind_type(boost::type<U> *,Generator *)
```

AST с фрагментами · строки 154–168

```
159 Фрагмент с неоднозначным синтаксисом — BOOST_STATIC_CONSTANT(int, indirection = (is_pointer<U>::value ? pointer_ : 0) + (indirect_traits::is_reference_to_pointer<U>::value ? reference_to_pointer_ : is_lvalue_reference<U>::value ? reference_ : 0))
165 Операция — ;
167 Возвращает unwind_helper2<indirection>::execute((U(*)())0,(Generator*)0)
```

<a id="sym-1735160"></a>

## boost::python::detail::unwrap_type_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/unwrap_type_id.hpp, строка 18 · function

```
type_info boost::python::detail::unwrap_type_id(T *,...)
```

AST · строки 18–21

```
20 Возвращает type_id<T>()
```

<a id="sym-1735161"></a>

## boost::python::detail::unwrap_type_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/unwrap_type_id.hpp, строка 24 · function

```
type_info boost::python::detail::unwrap_type_id(U *,wrapper<T> *)
```

AST · строки 24–27

```
26 Возвращает type_id<T>()
```

<a id="sym-1735162"></a>

## boost::python::detail::unwrap_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/unwrap_wrapper.hpp, строка 27 · function

```
unwrap_wrapper_<T>::type * boost::python::detail::unwrap_wrapper(T *)
```

AST · строки 27–30

```
29 Возвращает 0
```

<a id="sym-1735163"></a>

## boost::python::detail::void_ptr_to_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/void_ptr.hpp, строка 13 · function

```
U & boost::python::detail::void_ptr_to_reference(void const volatile * p,U & (*)())
```

Границы Ctags · строки 13–16

```
15 Возвращает *(U*)p
```

<a id="sym-1735164"></a>

## boost::python::detail::write_void_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/void_ptr.hpp, строка 19 · function

```
void boost::python::detail::write_void_ptr(void const volatile * storage,void * ptr,T *)
```

AST · строки 19–22

```
21 Записывает в *(T**)storage значение (T*)ptr
```

<a id="sym-1735165"></a>

## boost::python::detail::write_void_ptr_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/void_ptr.hpp, строка 26 · function

```
void boost::python::detail::write_void_ptr_reference(void const volatile * storage,void * ptr,U & (*)())
```

AST · строки 26–31

```
29 Операция — typedef typename remove_cv<U>::type u_stripped;
30 Вызывает write_void_ptr(storage, ptr, u_stripped(0))
```

<a id="sym-1735166"></a>

## boost::python::detail::void_return::void_return

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/void_return.hpp, строка 14 · function

```
boost::python::detail::void_return::void_return()
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-1735167"></a>

## boost::python::detail::void_return::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/void_return.hpp, строка 16 · prototype

```
void boost::python::detail::void_return::operator =(void_return const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735168"></a>

## boost::python::detail::wrapper_base_::get_owner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/wrapper_base.hpp, строка 20 · prototype

```
PyObject * boost::python::detail::wrapper_base_::get_owner(wrapper_base const volatile & w)
```

[Разбор связанной реализации](symbols-1736.md#sym-1735176)

<a id="sym-1735169"></a>

## boost::python::detail::wrapper_base_::owner_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/wrapper_base.hpp, строка 23 · function

```
PyObject * boost::python::detail::wrapper_base_::owner_impl(void const volatile *,detail::false_)
```

AST · строки 23–26

```
25 Возвращает 0
```

<a id="sym-1735170"></a>

## boost::python::detail::wrapper_base_::owner_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/wrapper_base.hpp, строка 30 · prototype

```
PyObject * boost::python::detail::wrapper_base_::owner_impl(T const volatile * x,detail::true_)
```

[Разбор связанной реализации](symbols-1736.md#sym-1735175)

<a id="sym-1735171"></a>

## boost::python::detail::wrapper_base_::owner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/wrapper_base.hpp, строка 34 · function

```
PyObject * boost::python::detail::wrapper_base_::owner(T const volatile * x)
```

AST · строки 34–37

```
36 Возвращает wrapper_base_::owner_impl(x,is_polymorphic<T>())
```

<a id="sym-1735172"></a>

## boost::python::detail::wrapper_base::wrapper_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/wrapper_base.hpp, строка 45 · function

```
boost::python::detail::wrapper_base::wrapper_base()
```

AST · строки 45–45

```
45 Инициализирует — : m_self(0)
45 Пустое тело функции.
```

<a id="sym-1735173"></a>

## boost::python::detail::wrapper_base::get_override

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/wrapper_base.hpp, строка 47 · prototype

```
override boost::python::detail::wrapper_base::get_override(char const * name,PyTypeObject * class_object) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735174"></a>

## boost::python::detail::wrapper_base::detach

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/wrapper_base.hpp, строка 51 · prototype

```
void boost::python::detail::wrapper_base::detach()
```

Реализация для этой записи пока не установлена.

<a id="sym-1735175"></a>

## boost::python::detail::wrapper_base_::owner_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/wrapper_base.hpp, строка 61 · function

```
PyObject * boost::python::detail::wrapper_base_::owner_impl(T const volatile * x,detail::true_)
```

AST · строки 61–68

```
63 Если (wrapper_base const volatile* w = dynamic_cast<wrapper_base const volatile*>(x))
65   Возвращает wrapper_base_::get_owner(*w)
67 Возвращает 0
```

<a id="sym-1735176"></a>

## boost::python::detail::wrapper_base_::get_owner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/wrapper_base.hpp, строка 70 · function

```
PyObject * boost::python::detail::wrapper_base_::get_owner(wrapper_base const volatile & w)
```

AST · строки 70–73

```
72 Возвращает w.m_self
```

<a id="sym-1735177"></a>

## boost::python::detail::initialize_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/wrapper_base.hpp, строка 76 · function

```
void boost::python::detail::initialize_wrapper(PyObject * self,wrapper_base * w)
```

Выполняет присваивание w->m_self из self. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 76–79

```
78 Записывает в w->m_self значение self
```

<a id="sym-1735178"></a>

## boost::python::detail::initialize_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/detail/wrapper_base.hpp, строка 81 · function

```
void boost::python::detail::initialize_wrapper(PyObject *,...)
```

AST · строки 81–81

```
81 Пустое тело функции.
```

<a id="sym-1735179"></a>

## boost::python::detail::dict_base::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/dict.hpp, строка 24 · prototype

```
void boost::python::detail::dict_base::clear()
```

Комментарий исходника

```
D.clear() -> None.  Remove all items from D.
```

<a id="sym-1735180"></a>

## boost::python::detail::dict_base::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/dict.hpp, строка 27 · prototype

```
dict boost::python::detail::dict_base::copy()
```

Комментарий исходника

```
D.copy() -> a shallow copy of D
```

<a id="sym-1735181"></a>

## boost::python::detail::dict_base::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/dict.hpp, строка 30 · prototype

```
object boost::python::detail::dict_base::get(object_cref k) const
```

Комментарий исходника

```
D.get(k[,d]) -> D[k] if D.has_key(k), else d.  d defaults to None.
```

<a id="sym-1735182"></a>

## boost::python::detail::dict_base::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/dict.hpp, строка 32 · prototype

```
object boost::python::detail::dict_base::get(object_cref k,object_cref d) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735183"></a>

## boost::python::detail::dict_base::has_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/dict.hpp, строка 35 · prototype

```
bool boost::python::detail::dict_base::has_key(object_cref k) const
```

Комментарий исходника

```
D.has_key(k) -> 1 if D has a key k, else 0
```

<a id="sym-1735184"></a>

## boost::python::detail::dict_base::items

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/dict.hpp, строка 38 · prototype

```
list boost::python::detail::dict_base::items() const
```

Комментарий исходника

```
D.items() -> list of D's (key, value) pairs, as 2-tuples
```

<a id="sym-1735185"></a>

## boost::python::detail::dict_base::iteritems

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/dict.hpp, строка 41 · prototype

```
object boost::python::detail::dict_base::iteritems() const
```

Комментарий исходника

```
D.iteritems() -> an iterator over the (key, value) items of D
```

<a id="sym-1735186"></a>

## boost::python::detail::dict_base::iterkeys

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/dict.hpp, строка 44 · prototype

```
object boost::python::detail::dict_base::iterkeys() const
```

Комментарий исходника

```
D.iterkeys() -> an iterator over the keys of D
```

<a id="sym-1735187"></a>

## boost::python::detail::dict_base::itervalues

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/dict.hpp, строка 47 · prototype

```
object boost::python::detail::dict_base::itervalues() const
```

Комментарий исходника

```
D.itervalues() -> an iterator over the values of D
```

<a id="sym-1735188"></a>

## boost::python::detail::dict_base::keys

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/dict.hpp, строка 50 · prototype

```
list boost::python::detail::dict_base::keys() const
```

Комментарий исходника

```
D.keys() -> list of D's keys
```

<a id="sym-1735189"></a>

## boost::python::detail::dict_base::popitem

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/dict.hpp, строка 54 · prototype

```
tuple boost::python::detail::dict_base::popitem()
```

Комментарий исходника

```
D.popitem() -> (k, v), remove and return some (key, value) pair as a
2-tuple; but raise KeyError if D is empty
```

<a id="sym-1735190"></a>

## boost::python::detail::dict_base::setdefault

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/dict.hpp, строка 57 · prototype

```
object boost::python::detail::dict_base::setdefault(object_cref k)
```

Комментарий исходника

```
D.setdefault(k[,d]) -> D.get(k,d), also set D[k]=d if not D.has_key(k)
```

<a id="sym-1735191"></a>

## boost::python::detail::dict_base::setdefault

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/dict.hpp, строка 59 · prototype

```
object boost::python::detail::dict_base::setdefault(object_cref k,object_cref d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735192"></a>

## boost::python::detail::dict_base::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/dict.hpp, строка 62 · prototype

```
void boost::python::detail::dict_base::update(object_cref E)
```

Комментарий исходника

```
D.update(E) -> None.  Update D from E: for k in E.keys(): D[k] = E[k]
```

<a id="sym-1735193"></a>

## boost::python::detail::dict_base::values

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/dict.hpp, строка 65 · prototype

```
list boost::python::detail::dict_base::values() const
```

Комментарий исходника

```
D.values() -> list of D's values
```

<a id="sym-1735194"></a>

## boost::python::detail::dict_base::dict_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/dict.hpp, строка 72 · prototype

```
boost::python::detail::dict_base::dict_base()
```

Комментарий исходника

```
dict() -> new empty dictionary.
dict(mapping) -> new dictionary initialized from a mapping object's
(key, value) pairs.
dict(seq) -> new dictionary initialized as if via:
```

<a id="sym-1735195"></a>

## boost::python::detail::dict_base::dict_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/dict.hpp, строка 73 · prototype

```
boost::python::detail::dict_base::dict_base(object_cref data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735196"></a>

## boost::python::detail::dict_base::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/dict.hpp, строка 77 · prototype

```
detail::new_reference boost::python::detail::dict_base::call(object const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735197"></a>

## boost::python::dict::dict

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/dict.hpp, строка 89 · function

```
boost::python::dict::dict()
```

AST · строки 89–89

```
89 Пустое тело функции.
```

<a id="sym-1735198"></a>

## boost::python::dict::dict

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/dict.hpp, строка 92 · function

```
boost::python::dict::dict(T const & data)
```

AST · строки 92–95

```
93 Инициализирует — : base(object(data))
94 Пустое тело функции.
```

<a id="sym-1735199"></a>

## boost::python::dict::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/dict.hpp, строка 98 · function

```
object boost::python::dict::get(T const & k) const
```

AST · строки 98–101

```
100 Возвращает base::get(object(k))
```

<a id="sym-1735200"></a>

## boost::python::dict::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/dict.hpp, строка 104 · function

```
object boost::python::dict::get(T1 const & k,T2 const & d) const
```

AST · строки 104–107

```
106 Возвращает base::get(object(k),object(d))
```

<a id="sym-1735201"></a>

## boost::python::dict::has_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/dict.hpp, строка 110 · function

```
bool boost::python::dict::has_key(T const & k) const
```

AST · строки 110–113

```
112 Возвращает base::has_key(object(k))
```

<a id="sym-1735202"></a>

## boost::python::dict::setdefault

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/dict.hpp, строка 116 · function

```
object boost::python::dict::setdefault(T const & k)
```

AST · строки 116–119

```
118 Возвращает base::setdefault(object(k))
```

<a id="sym-1735203"></a>

## boost::python::dict::setdefault

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/dict.hpp, строка 122 · function

```
object boost::python::dict::setdefault(T1 const & k,T2 const & d)
```

AST · строки 122–125

```
124 Возвращает base::setdefault(object(k),object(d))
```

<a id="sym-1735204"></a>

## boost::python::dict::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/dict.hpp, строка 128 · function

```
void boost::python::dict::update(T const & E)
```

AST · строки 128–131

```
130 Вызывает base::update(object(E))
```

<a id="sym-1735205"></a>

## boost::python::docstring_options::docstring_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/docstring_options.hpp, строка 17 · function

```
boost::python::docstring_options::docstring_options(bool show_all=true)
```

AST · строки 17–25

```
19 Записывает в previous_show_user_defined_ значение show_user_defined_
20 Записывает в previous_show_py_signatures_ значение show_py_signatures_
21 Записывает в previous_show_cpp_signatures_ значение show_cpp_signatures_
22 Записывает в show_user_defined_ значение show_all
23 Записывает в show_cpp_signatures_ значение show_all
24 Записывает в show_py_signatures_ значение show_all
```

<a id="sym-1735206"></a>

## boost::python::docstring_options::docstring_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/docstring_options.hpp, строка 27 · function

```
boost::python::docstring_options::docstring_options(bool show_user_defined,bool show_signatures)
```

AST · строки 27–35

```
29 Записывает в previous_show_user_defined_ значение show_user_defined_
30 Записывает в previous_show_cpp_signatures_ значение show_cpp_signatures_
31 Записывает в previous_show_py_signatures_ значение show_py_signatures_
32 Записывает в show_user_defined_ значение show_user_defined
33 Записывает в show_cpp_signatures_ значение show_signatures
34 Записывает в show_py_signatures_ значение show_signatures
```

<a id="sym-1735207"></a>

## boost::python::docstring_options::docstring_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/docstring_options.hpp, строка 37 · function

```
boost::python::docstring_options::docstring_options(bool show_user_defined,bool show_py_signatures,bool show_cpp_signatures)
```

AST · строки 37–45

```
39 Записывает в previous_show_user_defined_ значение show_user_defined_
40 Записывает в previous_show_cpp_signatures_ значение show_cpp_signatures_
41 Записывает в previous_show_py_signatures_ значение show_py_signatures_
42 Записывает в show_user_defined_ значение show_user_defined
43 Записывает в show_cpp_signatures_ значение show_cpp_signatures
44 Записывает в show_py_signatures_ значение show_py_signatures
```

<a id="sym-1735208"></a>

## boost::python::docstring_options::~docstring_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/docstring_options.hpp, строка 47 · function

```
boost::python::docstring_options::~docstring_options()
```

AST · строки 47–52

```
49 Записывает в show_user_defined_ значение previous_show_user_defined_
50 Записывает в show_cpp_signatures_ значение previous_show_cpp_signatures_
51 Записывает в show_py_signatures_ значение previous_show_py_signatures_
```

<a id="sym-1735209"></a>

## boost::python::docstring_options::disable_user_defined

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/docstring_options.hpp, строка 55 · function

```
void boost::python::docstring_options::disable_user_defined()
```

Выполняет присваивание show_user_defined_ из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 55–55

```
55 Записывает в show_user_defined_ значение false
```

<a id="sym-1735210"></a>

## boost::python::docstring_options::enable_user_defined

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/docstring_options.hpp, строка 58 · function

```
void boost::python::docstring_options::enable_user_defined()
```

Выполняет присваивание show_user_defined_ из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 58–58

```
58 Записывает в show_user_defined_ значение true
```

<a id="sym-1735211"></a>

## boost::python::docstring_options::disable_py_signatures

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/docstring_options.hpp, строка 61 · function

```
void boost::python::docstring_options::disable_py_signatures()
```

Выполняет присваивание show_py_signatures_ из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 61–64

```
63 Записывает в show_py_signatures_ значение false
```

<a id="sym-1735212"></a>

## boost::python::docstring_options::enable_py_signatures

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/docstring_options.hpp, строка 67 · function

```
void boost::python::docstring_options::enable_py_signatures()
```

Выполняет присваивание show_py_signatures_ из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 67–70

```
69 Записывает в show_py_signatures_ значение true
```

<a id="sym-1735213"></a>

## boost::python::docstring_options::disable_cpp_signatures

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/docstring_options.hpp, строка 73 · function

```
void boost::python::docstring_options::disable_cpp_signatures()
```

Выполняет присваивание show_cpp_signatures_ из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 73–76

```
75 Записывает в show_cpp_signatures_ значение false
```

<a id="sym-1735214"></a>

## boost::python::docstring_options::enable_cpp_signatures

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/docstring_options.hpp, строка 79 · function

```
void boost::python::docstring_options::enable_cpp_signatures()
```

Выполняет присваивание show_cpp_signatures_ из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 79–82

```
81 Записывает в show_cpp_signatures_ значение true
```

<a id="sym-1735215"></a>

## boost::python::docstring_options::disable_signatures

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/docstring_options.hpp, строка 85 · function

```
void boost::python::docstring_options::disable_signatures()
```

AST · строки 85–89

```
87 Записывает в show_cpp_signatures_ значение false
88 Записывает в show_py_signatures_ значение false
```

<a id="sym-1735216"></a>

## boost::python::docstring_options::enable_signatures

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/docstring_options.hpp, строка 92 · function

```
void boost::python::docstring_options::enable_signatures()
```

AST · строки 92–96

```
94 Записывает в show_cpp_signatures_ значение true
95 Записывает в show_py_signatures_ значение true
```

<a id="sym-1735217"></a>

## boost::python::docstring_options::disable_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/docstring_options.hpp, строка 99 · function

```
void boost::python::docstring_options::disable_all()
```

AST · строки 99–104

```
101 Записывает в show_user_defined_ значение false
102 Записывает в show_cpp_signatures_ значение false
103 Записывает в show_py_signatures_ значение false
```

<a id="sym-1735218"></a>

## boost::python::docstring_options::enable_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/docstring_options.hpp, строка 107 · function

```
void boost::python::docstring_options::enable_all()
```

AST · строки 107–112

```
109 Записывает в show_user_defined_ значение true
110 Записывает в show_cpp_signatures_ значение true
111 Записывает в show_py_signatures_ значение true
```

<a id="sym-1735219"></a>

## boost::python::enum_::enum_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/enum.hpp, строка 22 · prototype

```
boost::python::enum_::enum_(char const * name,char const * doc=0)
```

[Разбор связанной реализации](symbols-1736.md#sym-1735225)

Комментарий исходника

```
Declare a new enumeration type in the current scope()
```

<a id="sym-1735220"></a>

## boost::python::enum_::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/enum.hpp, строка 25 · prototype

```
enum_<T> & boost::python::enum_::value(char const * name,T)
```

[Разбор связанной реализации](symbols-1736.md#sym-1735229)

Комментарий исходника

```
Add a new enumeration value with the given name and value.
```

<a id="sym-1735221"></a>

## boost::python::enum_::export_values

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/enum.hpp, строка 29 · prototype

```
enum_<T> & boost::python::enum_::export_values()
```

[Разбор связанной реализации](symbols-1736.md#sym-1735230)

Комментарий исходника

```
Add all of the defined enumeration values to the current scope with the
same names used here.
```

<a id="sym-1735222"></a>

## boost::python::enum_::to_python

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/enum.hpp, строка 31 · prototype

```
PyObject * boost::python::enum_::to_python(void const * x)
```

[Разбор связанной реализации](symbols-1736.md#sym-1735226)

<a id="sym-1735223"></a>

## boost::python::enum_::convertible_from_python

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/enum.hpp, строка 32 · prototype

```
void * boost::python::enum_::convertible_from_python(PyObject * obj)
```

[Разбор связанной реализации](symbols-1736.md#sym-1735227)

<a id="sym-1735224"></a>

## boost::python::enum_::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/enum.hpp, строка 33 · prototype

```
void boost::python::enum_::construct(PyObject * obj,converter::rvalue_from_python_stage1_data * data)
```

[Разбор связанной реализации](symbols-1736.md#sym-1735228)

<a id="sym-1735225"></a>

## boost::python::enum_::enum_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/enum.hpp, строка 37 · function

```
boost::python::enum_::enum_(char const * name,char const * doc)
```

AST · строки 37–47

```
38 Инициализирует — : base( name , &enum_<T>::to_python , &enum_<T>::convertible_from_python , &enum_<T>::construct , type_id<T>() , doc )
46 Пустое тело функции.
```

<a id="sym-1735226"></a>

## boost::python::enum_::to_python

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/enum.hpp, строка 52 · function

```
PyObject * boost::python::enum_::to_python(void const * x)
```

AST · строки 52–57

```
54 Возвращает base::to_python( converter::registered<T>::converters.m_class_object , static_cast<long>(*(T const*)x))
```

<a id="sym-1735227"></a>

## boost::python::enum_::convertible_from_python

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/enum.hpp, строка 67 · function

```
void * boost::python::enum_::convertible_from_python(PyObject * obj)
```

AST · строки 67–75

```
69 Возвращает PyObject_IsInstance( obj , upcast<PyObject>( converter::registered<T>::converters.m_class_object)) ? obj : 0
```

<a id="sym-1735228"></a>

## boost::python::enum_::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/enum.hpp, строка 80 · function

```
void boost::python::enum_::construct(PyObject * obj,converter::rvalue_from_python_stage1_data * data)
```

AST · строки 80–90

```
82 Ветка препроцессора — #if PY_VERSION_HEX >= 0x03000000
83   Объявляет — T x = static_cast<T>(PyLong_AS_LONG(obj));
84   Ветка препроцессора — #else
85     Объявляет — T x = static_cast<T>(PyInt_AS_LONG(obj));
87 Объявляет — void* const storage = ((converter::rvalue_from_python_storage<T>*)data)->storage.bytes;
88 Операция — new (storage) T(x)
89 Записывает в data->convertible значение storage
```

<a id="sym-1735229"></a>

## boost::python::enum_::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/enum.hpp, строка 93 · function

```
enum_<T> & boost::python::enum_::value(char const * name,T x)
```

Границы Ctags · строки 93–97

```
95 Вызывает this->add_value(name, static_cast<long>(x))
96 Возвращает *this
```

<a id="sym-1735230"></a>

## boost::python::enum_::export_values

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/enum.hpp, строка 100 · function

```
enum_<T> & boost::python::enum_::export_values()
```

Границы Ctags · строки 100–104

```
102 Вызывает this->base::export_values()
103 Возвращает *this
```

<a id="sym-1735231"></a>

## boost::python::error_already_set::~error_already_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/errors.hpp, строка 19 · prototype

```
boost::python::error_already_set::~error_already_set()
```

Реализация для этой записи пока не установлена.

<a id="sym-1735232"></a>

## boost::python::handle_exception_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/errors.hpp, строка 24 · prototype

```
BOOST_PYTHON_DECL bool boost::python::handle_exception_impl(function0<void>)
```

Комментарий исходника

```
Handles exceptions caught just before returning to Python code.
Returns true iff an exception was caught.
```

<a id="sym-1735233"></a>

## boost::python::handle_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/errors.hpp, строка 27 · function

```
bool boost::python::handle_exception(T f)
```

AST · строки 27–30

```
29 Возвращает handle_exception_impl(function0<void>(boost::ref(f)))
```

<a id="sym-1735234"></a>

## boost::python::detail::rethrow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/errors.hpp, строка 32 · function

```
void boost::python::detail::rethrow()
```

AST · строки 32–32

```
32 Выбрасывает исключение — throw;
```

<a id="sym-1735235"></a>

## boost::python::handle_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/errors.hpp, строка 34 · function

```
void boost::python::handle_exception()
```

Передаёт управление handle_exception с аргументами detail::rethrow. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает handle_exception(detail::rethrow)
```

<a id="sym-1735236"></a>

## boost::python::throw_error_already_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/errors.hpp, строка 39 · prototype

```
BOOST_PYTHON_DECL void boost::python::throw_error_already_set()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 45](symbols-1736.md#sym-1735237) · [строка 21](symbols-1736.md#sym-1735523)

<a id="sym-1735237"></a>

## boost::python::expect_non_null

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/errors.hpp, строка 42 · function

```
T * boost::python::expect_non_null(T * x)
```

AST · строки 42–47

```
44 Если (x == 0)
45   Вызывает throw_error_already_set()
46 Возвращает x
```

<a id="sym-1735238"></a>

## boost::python::pytype_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/errors.hpp, строка 51 · prototype

```
BOOST_PYTHON_DECL PyObject * boost::python::pytype_check(PyTypeObject * pytype,PyObject * source)
```

Комментарий исходника

```
Return source if it is an instance of pytype; throw an appropriate
exception otherwise.
```

<a id="sym-1735239"></a>

## boost::python::register_exception_translator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/exception_translator.hpp, строка 19 · function

```
void boost::python::register_exception_translator(Translate translate,boost::type<ExceptionType> * =0)
```

AST · строки 19–25

```
21 Объявляет — using namespace boost::placeholders;
22 Вызывает detail::register_exception_handler( boost::bind<bool>(detail::translate_exception<ExceptionType,Translate>(), _1, _2, translate) )
```

<a id="sym-1735240"></a>

## boost::python::eval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/exec.hpp, строка 21 · prototype

```
object BOOST_PYTHON_DECL boost::python::eval(str string,object global=object (),object local=object ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1735241"></a>

## boost::python::eval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/exec.hpp, строка 25 · prototype

```
object BOOST_PYTHON_DECL boost::python::eval(char const * string,object global=object (),object local=object ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1735242"></a>

## boost::python::exec_statement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/exec.hpp, строка 32 · prototype

```
object BOOST_PYTHON_DECL boost::python::exec_statement(str string,object global=object (),object local=object ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1735243"></a>

## boost::python::exec_statement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/exec.hpp, строка 36 · prototype

```
object BOOST_PYTHON_DECL boost::python::exec_statement(char const * string,object global=object (),object local=object ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1735244"></a>

## boost::python::exec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/exec.hpp, строка 43 · prototype

```
object BOOST_PYTHON_DECL boost::python::exec(str string,object global=object (),object local=object ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1735245"></a>

## boost::python::exec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/exec.hpp, строка 47 · prototype

```
object BOOST_PYTHON_DECL boost::python::exec(char const * string,object global=object (),object local=object ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1735246"></a>

## boost::python::exec_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/exec.hpp, строка 54 · prototype

```
object BOOST_PYTHON_DECL boost::python::exec_file(str filename,object global=object (),object local=object ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1735247"></a>

## boost::python::exec_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/exec.hpp, строка 58 · prototype

```
object BOOST_PYTHON_DECL boost::python::exec_file(char const * filename,object global=object (),object local=object ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1735248"></a>

## boost::python::converter::extract_pointer::extract_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/extract.hpp, строка 43 · prototype

```
boost::python::converter::extract_pointer::extract_pointer(PyObject *)
```

[Разбор связанной реализации](symbols-1736.md#sym-1735274)

<a id="sym-1735249"></a>

## boost::python::converter::extract_pointer::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/extract.hpp, строка 45 · prototype

```
bool boost::python::converter::extract_pointer::check() const
```

[Разбор связанной реализации](symbols-1736.md#sym-1735275)

<a id="sym-1735250"></a>

## boost::python::converter::extract_pointer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/extract.hpp, строка 46 · prototype

```
Ptr boost::python::converter::extract_pointer::operator ()() const
```

[Разбор связанной реализации](symbols-1736.md#sym-1735276)

<a id="sym-1735251"></a>

## boost::python::converter::extract_reference::extract_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/extract.hpp, строка 57 · prototype

```
boost::python::converter::extract_reference::extract_reference(PyObject *)
```

[Разбор связанной реализации](symbols-1736.md#sym-1735271)

<a id="sym-1735252"></a>

## boost::python::converter::extract_reference::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/extract.hpp, строка 59 · prototype

```
bool boost::python::converter::extract_reference::check() const
```

[Разбор связанной реализации](symbols-1736.md#sym-1735272)

<a id="sym-1735253"></a>

## boost::python::converter::extract_reference::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/extract.hpp, строка 60 · prototype

```
Ref boost::python::converter::extract_reference::operator ()() const
```

[Разбор связанной реализации](symbols-1736.md#sym-1735273)

<a id="sym-1735254"></a>

## boost::python::converter::extract_rvalue::extract_rvalue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/extract.hpp, строка 76 · prototype

```
boost::python::converter::extract_rvalue::extract_rvalue(PyObject *)
```

[Разбор связанной реализации](symbols-1736.md#sym-1735268)

<a id="sym-1735255"></a>

## boost::python::converter::extract_rvalue::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/extract.hpp, строка 78 · prototype

```
bool boost::python::converter::extract_rvalue::check() const
```

[Разбор связанной реализации](symbols-1736.md#sym-1735269)

<a id="sym-1735256"></a>

## boost::python::converter::extract_rvalue::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/extract.hpp, строка 79 · prototype

```
result_type boost::python::converter::extract_rvalue::operator ()() const
```

[Разбор связанной реализации](symbols-1736.md#sym-1735270)

<a id="sym-1735257"></a>

## boost::python::converter::extract_object_manager::extract_object_manager

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/extract.hpp, строка 89 · prototype

```
boost::python::converter::extract_object_manager::extract_object_manager(PyObject *)
```

[Разбор связанной реализации](symbols-1736.md#sym-1735277)

<a id="sym-1735258"></a>

## boost::python::converter::extract_object_manager::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/extract.hpp, строка 91 · prototype

```
bool boost::python::converter::extract_object_manager::check() const
```

[Разбор связанной реализации](symbols-1736.md#sym-1735278)

<a id="sym-1735259"></a>

## boost::python::converter::extract_object_manager::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/extract.hpp, строка 92 · prototype

```
result_type boost::python::converter::extract_object_manager::operator ()() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735260"></a>

## boost::python::converter::select_extract::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/extract.hpp, строка 100 · prototype

```
boost::python::converter::select_extract::BOOST_STATIC_CONSTANT(bool,obj_mgr=is_object_manager<T>::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1735261"></a>

## boost::python::converter::select_extract::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/extract.hpp, строка 103 · prototype

```
boost::python::converter::select_extract::BOOST_STATIC_CONSTANT(bool,ptr=is_pointer<T>::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1735262"></a>

## boost::python::converter::select_extract::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/extract.hpp, строка 106 · prototype

```
boost::python::converter::select_extract::BOOST_STATIC_CONSTANT(bool,ref=is_reference<T>::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1735263"></a>

## boost::python::extract::operator result_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/extract.hpp, строка 134 · function

```
boost::python::extract::operator result_type() const
```

Границы Ctags · строки 134–137

```
136 Возвращает (*this)()
```

<a id="sym-1735264"></a>

## boost::python::extract::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/extract.hpp, строка 139 · prototype

```
boost::python::extract::extract(PyObject *)
```

[Разбор связанной реализации](symbols-1736.md#sym-1735266)

<a id="sym-1735265"></a>

## boost::python::extract::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/extract.hpp, строка 140 · prototype

```
boost::python::extract::extract(api::object const &)
```

[Разбор связанной реализации](symbols-1736.md#sym-1735267)

<a id="sym-1735266"></a>

## boost::python::extract::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/extract.hpp, строка 147 · function

```
boost::python::extract::extract(PyObject * o)
```

AST · строки 147–150

```
148 Инициализирует — : base(o)
149 Пустое тело функции.
```

<a id="sym-1735267"></a>

## boost::python::extract::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/extract.hpp, строка 153 · function

```
boost::python::extract::extract(api::object const & o)
```

AST · строки 153–156

```
154 Инициализирует — : base(o.ptr())
155 Пустое тело функции.
```

<a id="sym-1735268"></a>

## boost::python::converter::extract_rvalue::extract_rvalue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/extract.hpp, строка 161 · function

```
boost::python::converter::extract_rvalue::extract_rvalue(PyObject * x)
```

AST · строки 161–167

```
162 Инициализирует — : m_source(x) , m_data( (rvalue_from_python_stage1)(x, registered<T>::converters) )
166 Пустое тело функции.
```

<a id="sym-1735269"></a>

## boost::python::converter::extract_rvalue::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/extract.hpp, строка 171 · function

```
bool boost::python::converter::extract_rvalue::check() const
```

AST · строки 171–174

```
173 Возвращает m_data.stage1.convertible
```

<a id="sym-1735270"></a>

## boost::python::converter::extract_rvalue::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/extract.hpp, строка 178 · function

```
extract_rvalue<T>::result_type boost::python::converter::extract_rvalue::operator ()() const
```

AST · строки 178–186

```
180 Возвращает *(T*)( // Only do the stage2 conversion once m_data.stage1.convertible == m_data.storage.bytes ? m_data.storage.bytes : (rvalue_from_python_stage2)(m_source, m_data.stage1, registered<T>::converters) )
```

<a id="sym-1735271"></a>

## boost::python::converter::extract_reference::extract_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/extract.hpp, строка 189 · function

```
boost::python::converter::extract_reference::extract_reference(PyObject * obj)
```

AST · строки 189–195

```
190 Инициализирует — : m_source(obj) , m_result( (get_lvalue_from_python)(obj, registered<Ref>::converters) )
194 Пустое тело функции.
```

<a id="sym-1735272"></a>

## boost::python::converter::extract_reference::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/extract.hpp, строка 198 · function

```
bool boost::python::converter::extract_reference::check() const
```

Результат определяет оператор != для левого операнда m_result и правого операнда 0.

AST · строки 198–201

```
200 Возвращает m_result != 0
```

<a id="sym-1735273"></a>

## boost::python::converter::extract_reference::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/extract.hpp, строка 204 · function

```
Ref boost::python::converter::extract_reference::operator ()() const
```

AST · строки 204–210

```
206 Если (m_result == 0)
207   Вызывает (throw_no_reference_from_python)(m_source, registered<Ref>::converters)
209 Возвращает python::detail::void_ptr_to_reference(m_result, (Ref(*)())0)
```

<a id="sym-1735274"></a>

## boost::python::converter::extract_pointer::extract_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/extract.hpp, строка 213 · function

```
boost::python::converter::extract_pointer::extract_pointer(PyObject * obj)
```

AST · строки 213–219

```
214 Инициализирует — : m_source(obj) , m_result( obj == Py_None ? 0 : (get_lvalue_from_python)(obj, registered_pointee<Ptr>::converters) )
218 Пустое тело функции.
```

<a id="sym-1735275"></a>

## boost::python::converter::extract_pointer::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/extract.hpp, строка 222 · function

```
bool boost::python::converter::extract_pointer::check() const
```

AST · строки 222–225

```
224 Возвращает m_source == Py_None || m_result != 0
```

<a id="sym-1735276"></a>

## boost::python::converter::extract_pointer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/extract.hpp, строка 228 · function

```
Ptr boost::python::converter::extract_pointer::operator ()() const
```

AST · строки 228–234

```
230 Если (m_result == 0 && m_source != Py_None)
231   Вызывает (throw_no_pointer_from_python)(m_source, registered_pointee<Ptr>::converters)
233 Возвращает Ptr(m_result)
```

<a id="sym-1735277"></a>

## boost::python::converter::extract_object_manager::extract_object_manager

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/extract.hpp, строка 237 · function

```
boost::python::converter::extract_object_manager::extract_object_manager(PyObject * obj)
```

AST · строки 237–240

```
238 Инициализирует — : m_source(obj)
239 Пустое тело функции.
```

<a id="sym-1735278"></a>

## boost::python::converter::extract_object_manager::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/extract.hpp, строка 243 · function

```
bool boost::python::converter::extract_object_manager::check() const
```

AST · строки 243–246

```
245 Возвращает object_manager_traits<T>::check(m_source)
```

<a id="sym-1735279"></a>

## boost::python::converter::extract_object_manager::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/extract.hpp, строка 249 · function

```
T boost::python::converter::extract_object_manager::operator ()() const
```

AST · строки 249–254

```
251 Возвращает T( object_manager_traits<T>::adopt(python::incref(m_source)) )
```

<a id="sym-1735280"></a>

## boost::python::allow_null

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/handle.hpp, строка 23 · function

```
null_ok<T> * boost::python::allow_null(T * p)
```

AST · строки 23–26

```
25 Возвращает (null_ok<T>*)p
```

<a id="sym-1735281"></a>

## boost::python::detail::manage_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/handle.hpp, строка 31 · function

```
T * boost::python::detail::manage_ptr(detail::borrowed<null_ok<T>> * p,int)
```

AST · строки 31–34

```
33 Возвращает python::xincref((T*)p)
```

<a id="sym-1735282"></a>

## boost::python::detail::manage_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/handle.hpp, строка 37 · function

```
T * boost::python::detail::manage_ptr(null_ok<detail::borrowed<T>> * p,int)
```

AST · строки 37–40

```
39 Возвращает python::xincref((T*)p)
```

<a id="sym-1735283"></a>

## boost::python::detail::manage_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/handle.hpp, строка 43 · function

```
T * boost::python::detail::manage_ptr(detail::borrowed<T> * p,long)
```

AST · строки 43–46

```
45 Возвращает python::incref(expect_non_null((T*)p))
```

<a id="sym-1735284"></a>

## boost::python::detail::manage_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/handle.hpp, строка 49 · function

```
T * boost::python::detail::manage_ptr(null_ok<T> * p,long)
```

AST · строки 49–52

```
51 Возвращает (T*)p
```

<a id="sym-1735285"></a>

## boost::python::detail::manage_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/handle.hpp, строка 55 · function

```
T * boost::python::detail::manage_ptr(T * p,...)
```

Возвращает результат expect_non_null с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает expect_non_null(p)
```

<a id="sym-1735286"></a>

## boost::python::handle::handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/handle.hpp, строка 70 · prototype

```
boost::python::handle::handle()
```

[Разбор связанной реализации](symbols-1736.md#sym-1735304)

<a id="sym-1735287"></a>

## boost::python::handle::~handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/handle.hpp, строка 71 · prototype

```
boost::python::handle::~handle()
```

[Разбор связанной реализации](symbols-1736.md#sym-1735305)

<a id="sym-1735288"></a>

## boost::python::handle::handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/handle.hpp, строка 74 · function

```
boost::python::handle::handle(Y * p)
```

AST · строки 74–81

```
75 Инициализирует — : m_p( python::upcast<T>( detail::manage_ptr(p, 0) ) )
80 Пустое тело функции.
```

<a id="sym-1735289"></a>

## boost::python::handle::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/handle.hpp, строка 83 · function

```
handle & boost::python::handle::operator =(handle const & r)
```

Границы Ctags · строки 83–88

```
85 Вызывает python::xdecref(m_p)
86 Записывает в m_p значение python::xincref(r.m_p)
87 Возвращает *this
```

<a id="sym-1735290"></a>

## boost::python::handle::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/handle.hpp, строка 91 · function

```
handle & boost::python::handle::operator =(handle<Y> const & r)
```

Границы Ctags · строки 91–96

```
93 Вызывает python::xdecref(m_p)
94 Записывает в m_p значение python::xincref(python::upcast<T>(r.get()))
95 Возвращает *this
```

<a id="sym-1735291"></a>

## boost::python::handle::handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/handle.hpp, строка 99 · function

```
boost::python::handle::handle(handle<Y> const & r)
```

AST · строки 99–102

```
100 Инициализирует — : m_p(python::xincref(python::upcast<T>(r.get())))
101 Пустое тело функции.
```

<a id="sym-1735292"></a>

## boost::python::handle::handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/handle.hpp, строка 104 · function

```
boost::python::handle::handle(handle const & r)
```

AST · строки 104–107

```
105 Инициализирует — : m_p(python::xincref(r.m_p))
106 Пустое тело функции.
```

<a id="sym-1735293"></a>

## boost::python::handle::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/handle.hpp, строка 109 · prototype

```
T * boost::python::handle::operator ->() const
```

[Разбор связанной реализации](symbols-1736.md#sym-1735306)

<a id="sym-1735294"></a>

## boost::python::handle::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/handle.hpp, строка 110 · prototype

```
T & boost::python::handle::operator *() const
```

[Разбор связанной реализации](symbols-1736.md#sym-1735307)

<a id="sym-1735295"></a>

## boost::python::handle::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/handle.hpp, строка 111 · prototype

```
T * boost::python::handle::get() const
```

[Разбор связанной реализации](symbols-1736.md#sym-1735308)

<a id="sym-1735296"></a>

## boost::python::handle::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/handle.hpp, строка 112 · prototype

```
T * boost::python::handle::release()
```

[Разбор связанной реализации](symbols-1736.md#sym-1735310)

<a id="sym-1735297"></a>

## boost::python::handle::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/handle.hpp, строка 113 · prototype

```
void boost::python::handle::reset()
```

[Разбор связанной реализации](symbols-1736.md#sym-1735311)

<a id="sym-1735298"></a>

## boost::python::handle::operator bool_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/handle.hpp, строка 115 · function

```
boost::python::handle::operator bool_type() const
```

Границы Ctags · строки 115–118

```
117 Возвращает m_p ? &handle<T>::get : 0
```

<a id="sym-1735299"></a>

## boost::python::handle::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/handle.hpp, строка 119 · prototype

```
bool boost::python::handle::operator !() const
```

[Разбор связанной реализации](symbols-1736.md#sym-1735309)

<a id="sym-1735300"></a>

## boost::python::handle::handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/handle.hpp, строка 123 · function

```
boost::python::handle::handle(detail::borrowed_reference x)
```

AST · строки 123–129

```
124 Инициализирует — : m_p( python::incref( downcast<T>((PyObject*)x) ))
128 Пустое тело функции.
```

<a id="sym-1735301"></a>

## boost::get_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/handle.hpp, строка 139 · function

```
T * boost::get_pointer(python::handle<T> const & p)
```

Возвращает результат p.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–142

```
141 Возвращает p.get()
```

<a id="sym-1735302"></a>

## boost::python::is_handle::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/handle.hpp, строка 162 · prototype

```
boost::python::is_handle::BOOST_STATIC_CONSTANT(bool,value=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1735303"></a>

## boost::python::is_handle::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/handle.hpp, строка 169 · prototype

```
boost::python::is_handle::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1735304"></a>

## boost::python::handle::handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/handle.hpp, строка 176 · function

```
boost::python::handle::handle()
```

AST · строки 176–179

```
177 Инициализирует — : m_p(0)
178 Пустое тело функции.
```

<a id="sym-1735305"></a>

## boost::python::handle::~handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/handle.hpp, строка 182 · function

```
boost::python::handle::~handle()
```

Передаёт управление python::xdecref с аргументами m_p. Сам вызов записан как отдельная инструкция.

AST · строки 182–185

```
184 Вызывает python::xdecref(m_p)
```

<a id="sym-1735306"></a>

## boost::python::handle::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/handle.hpp, строка 188 · function

```
T * boost::python::handle::operator ->() const
```

AST · строки 188–191

```
190 Возвращает m_p
```

<a id="sym-1735307"></a>

## boost::python::handle::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/handle.hpp, строка 194 · function

```
T & boost::python::handle::operator *() const
```

Границы Ctags · строки 194–197

```
196 Возвращает *m_p
```

<a id="sym-1735308"></a>

## boost::python::handle::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/handle.hpp, строка 200 · function

```
T * boost::python::handle::get() const
```

AST · строки 200–203

```
202 Возвращает m_p
```

<a id="sym-1735309"></a>

## boost::python::handle::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/handle.hpp, строка 206 · function

```
bool boost::python::handle::operator !() const
```

Результат определяет оператор == для левого операнда m_p и правого операнда 0.

AST · строки 206–209

```
208 Возвращает m_p == 0
```

<a id="sym-1735310"></a>

## boost::python::handle::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/handle.hpp, строка 212 · function

```
T * boost::python::handle::release()
```

AST · строки 212–217

```
214 Объявляет — T* result = m_p;
215 Записывает в m_p значение 0
216 Возвращает result
```

<a id="sym-1735311"></a>

## boost::python::handle::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/handle.hpp, строка 220 · function

```
void boost::python::handle::reset()
```

AST · строки 220–224

```
222 Вызывает python::xdecref(m_p)
223 Записывает в m_p значение 0
```

<a id="sym-1735312"></a>

## boost::python::get_managed_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/handle.hpp, строка 229 · function

```
PyObject * boost::python::get_managed_object(handle<T> const & h,tag_t)
```

AST · строки 229–232

```
231 Возвращает h.get() ? python::upcast<PyObject>(h.get()) : Py_None
```

<a id="sym-1735313"></a>

## boost::python::implicitly_convertible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/implicit.hpp, строка 20 · function

```
void boost::python::implicitly_convertible(boost::type<Source> * =0,boost::type<Target> * =0)
```

Границы Ctags с фрагментами · строки 20–32

```
22 Операция — typedef converter::implicit<Source,Target> functions;
24 Вызывает converter::registry::push_back( &functions::convertible , &functions::construct , type_id<Target>() #ifndef BOOST_PYTHON_NO_PY_SIGNATURES , &converter::expected_from_python_type_direct<Source>::get_pytype #endif )
```

<a id="sym-1735314"></a>

## boost::python::import

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/import.hpp, строка 17 · prototype

```
object BOOST_PYTHON_DECL boost::python::import(str name)
```

Комментарий исходника

```
Import the named module and return a reference to it.
```

<a id="sym-1735315"></a>

## boost::python::init_base::init_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/init.hpp, строка 99 · function

```
boost::python::init_base::init_base(char const * doc_,detail::keyword_range const & keywords_)
```

AST · строки 99–101

```
100 Инициализирует — : m_doc(doc_), m_keywords(keywords_)
101 Пустое тело функции.
```

<a id="sym-1735316"></a>

## boost::python::init_base::init_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/init.hpp, строка 103 · function

```
boost::python::init_base::init_base(char const * doc_)
```

AST · строки 103–105

```
104 Инициализирует — : m_doc(doc_)
105 Пустое тело функции.
```

<a id="sym-1735317"></a>

## boost::python::init_base::derived

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/init.hpp, строка 107 · function

```
DerivedT const & boost::python::init_base::derived() const
```

Границы Ctags · строки 107–110

```
109 Возвращает *static_cast<DerivedT const*>(this)
```

<a id="sym-1735318"></a>

## boost::python::init_base::doc_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/init.hpp, строка 112 · function

```
char const * boost::python::init_base::doc_string() const
```

AST · строки 112–115

```
114 Возвращает m_doc
```

<a id="sym-1735319"></a>

## boost::python::init_base::keywords

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/init.hpp, строка 117 · function

```
detail::keyword_range const & boost::python::init_base::keywords() const
```

Границы Ctags · строки 117–120

```
119 Возвращает m_keywords
```

<a id="sym-1735320"></a>

## boost::python::init_base::call_policies

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/init.hpp, строка 122 · function

```
default_call_policies boost::python::init_base::call_policies()
```

Возвращает результат default_call_policies без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает default_call_policies()
```

<a id="sym-1735321"></a>

## boost::python::init_base::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/init.hpp, строка 143 · function

```
void boost::python::init_base::visit(classT & cl) const
```

AST · строки 143–156

```
145 Операция — typedef typename DerivedT::signature signature;
146 Операция — typedef typename DerivedT::n_arguments n_arguments;
147 Операция — typedef typename DerivedT::n_defaults n_defaults;
149 Вызывает detail::define_class_init_helper<n_defaults::value>::apply( cl , derived().call_policies() , signature() , n_arguments() , derived().doc_string() , derived().keywords())
```

<a id="sym-1735322"></a>

## boost::python::init_with_call_policies::init_with_call_policies

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/init.hpp, строка 175 · function

```
boost::python::init_with_call_policies::init_with_call_policies(CallPoliciesT const & policies_,char const * doc_,detail::keyword_range const & keywords)
```

AST · строки 175–182

```
180 Инициализирует — : base(doc_, keywords) , m_policies(policies_)
182 Пустое тело функции.
```

<a id="sym-1735323"></a>

## boost::python::init_with_call_policies::call_policies

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/init.hpp, строка 184 · function

```
CallPoliciesT const & boost::python::init_with_call_policies::call_policies() const
```

Границы Ctags · строки 184–187

```
186 Возвращает this->m_policies
```

<a id="sym-1735324"></a>

## boost::python::init::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/init.hpp, строка 216 · function

```
boost::python::init::init(char const * doc_=0)
```

AST · строки 216–219

```
217 Инициализирует — : base(doc_)
218 Пустое тело функции.
```

<a id="sym-1735325"></a>

## boost::python::init::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/init.hpp, строка 222 · function

```
boost::python::init::init(char const * doc_,detail::keywords<N> const & kw)
```

AST с фрагментами · строки 222–228

```
223 Инициализирует — : base(doc_, kw.range())
225 Операция — typedef typename detail::error::more_keywords_than_init_arguments< N, n_arguments::value + 1 >::too_many_keywords assertion BOOST_ATTRIBUTE_UNUSED;
```

<a id="sym-1735326"></a>

## boost::python::init::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/init.hpp, строка 231 · function

```
boost::python::init::init(detail::keywords<N> const & kw,char const * doc_=0)
```

AST с фрагментами · строки 231–237

```
232 Инициализирует — : base(doc_, kw.range())
234 Операция — typedef typename detail::error::more_keywords_than_init_arguments< N, n_arguments::value + 1 >::too_many_keywords assertion BOOST_ATTRIBUTE_UNUSED;
```

<a id="sym-1735327"></a>

## boost::python::init::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/init.hpp, строка 241 · function

```
init_with_call_policies<CallPoliciesT,self_t> boost::python::init::operator [](CallPoliciesT const & policies) const
```

AST · строки 241–245

```
243 Возвращает init_with_call_policies<CallPoliciesT, self_t>( policies, this->doc_string(), this->keywords())
```

<a id="sym-1735328"></a>

## boost::python::detail::def_init_aux

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/init.hpp, строка 299 · function

```
void boost::python::detail::def_init_aux(ClassT & cl,Signature const &,NArgs,CallPoliciesT const & policies,char const * doc,detail::keyword_range const & keywords_)
```

AST · строки 299–317

```
308 Вызывает cl.def( "__init__" , detail::make_keyword_range_constructor<Signature,NArgs>( policies , keywords_ , (typename ClassT::metadata::holder*)0 ) , doc )
```

<a id="sym-1735329"></a>

## boost::python::detail::define_class_init_helper::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/init.hpp, строка 336 · function

```
void boost::python::detail::define_class_init_helper::apply(ClassT & cl,CallPoliciesT const & policies,Signature const & args,NArgs,char const * doc,detail::keyword_range keywords)
```

AST · строки 336–352

```
344 Вызывает detail::def_init_aux(cl, args, NArgs(), policies, doc, keywords)
346 Если (keywords.second > keywords.first)
347   Операция — --keywords.second
349 Операция — typedef typename mpl::prior<NArgs>::type next_nargs;
350 Вызывает define_class_init_helper<NDefaults-1>::apply( cl, policies, Signature(), next_nargs(), doc, keywords)
```

<a id="sym-1735330"></a>

## boost::python::detail::define_class_init_helper::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/init.hpp, строка 369 · function

```
void boost::python::detail::define_class_init_helper::apply(ClassT & cl,CallPoliciesT const & policies,Signature const & args,NArgs,char const * doc,detail::keyword_range const & keywords)
```

AST · строки 369–378

```
377 Вызывает detail::def_init_aux(cl, args, NArgs(), policies, doc, keywords)
```

<a id="sym-1735331"></a>

## boost::python::instance_holder::instance_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/instance_holder.hpp, строка 20 · prototype

```
boost::python::instance_holder::instance_holder()
```

Вхождение вызова · строки 20–20

```
20 В теле другой функции вызывается instance_holder(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1735332"></a>

## boost::python::instance_holder::~instance_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/instance_holder.hpp, строка 21 · prototype

```
boost::python::instance_holder::~instance_holder()
```

Реализация для этой записи пока не установлена.

<a id="sym-1735333"></a>

## boost::python::instance_holder::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/instance_holder.hpp, строка 24 · prototype

```
instance_holder * boost::python::instance_holder::next() const
```

[Разбор связанной реализации](symbols-1736.md#sym-1735338)

Комментарий исходника

```
return the next holder in a chain
```

<a id="sym-1735334"></a>

## boost::python::instance_holder::holds

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/instance_holder.hpp, строка 32 · prototype

```
void * boost::python::instance_holder::holds(type_info,bool null_ptr_only)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1735335"></a>

## boost::python::instance_holder::install

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/instance_holder.hpp, строка 34 · prototype

```
void boost::python::instance_holder::install(PyObject * inst)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735336"></a>

## boost::python::instance_holder::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/instance_holder.hpp, строка 41 · prototype

```
void * boost::python::instance_holder::allocate(PyObject *,std::size_t offset,std::size_t size,std::size_t alignment=1)
```

Комментарий исходника

```
Allocate storage for an object of the given size at the given
offset in the Python instance<> object if bytes are available
there. Otherwise allocate size bytes of heap memory.
```

<a id="sym-1735337"></a>

## boost::python::instance_holder::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/instance_holder.hpp, строка 45 · prototype

```
void boost::python::instance_holder::deallocate(PyObject *,void * storage)
```

Комментарий исходника

```
Deallocate storage from the heap if it was not carved out of
the given Python object by allocate(), above.
```

<a id="sym-1735338"></a>

## boost::python::instance_holder::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/instance_holder.hpp, строка 56 · function

```
instance_holder * boost::python::instance_holder::next() const
```

AST · строки 56–59

```
58 Возвращает m_next
```

<a id="sym-1735339"></a>

## boost::python::detail::make_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/iterator.hpp, строка 36 · function

```
object boost::python::detail::make_iterator(Accessor1 get_start,Accessor2 get_finish,NextPolicies next_policies,Target & (*)())
```

AST · строки 36–49

```
43 Объявляет — using namespace boost::placeholders;
44 Возвращает objects::make_iterator_function<Target>( boost::protect(boost::bind(get_start, _1)) , boost::protect(boost::bind(get_finish, _1)) , next_policies )
```

<a id="sym-1735340"></a>

## boost::python::detail::iterators_impl::apply::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/iterator.hpp, строка 59 · function

```
iterator boost::python::detail::iterators_impl::apply::begin(T & x)
```

Возвращает результат x.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–59

```
59 Возвращает x.begin()
```

<a id="sym-1735341"></a>

## boost::python::detail::iterators_impl::apply::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/iterator.hpp, строка 60 · function

```
iterator boost::python::detail::iterators_impl::apply::end(T & x)
```

Возвращает результат x.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–60

```
60 Возвращает x.end()
```

<a id="sym-1735342"></a>

## boost::python::detail::iterators_impl::apply::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/iterator.hpp, строка 71 · function

```
iterator boost::python::detail::iterators_impl::apply::begin(T & x)
```

Возвращает результат x.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает x.begin()
```

<a id="sym-1735343"></a>

## boost::python::detail::iterators_impl::apply::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/iterator.hpp, строка 72 · function

```
iterator boost::python::detail::iterators_impl::apply::end(T & x)
```

Возвращает результат x.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–72

```
72 Возвращает x.end()
```

<a id="sym-1735344"></a>

## boost::python::range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/iterator.hpp, строка 91 · function

```
object boost::python::range(Accessor1 start,Accessor2 finish)
```

AST · строки 91–98

```
93 Возвращает detail::make_iterator( start, finish , objects::default_iterator_call_policies() , detail::target(start) )
```

<a id="sym-1735345"></a>

## boost::python::range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/iterator.hpp, строка 103 · function

```
object boost::python::range(Accessor1 start,Accessor2 finish,NextPolicies * =0)
```

AST · строки 103–106

```
105 Возвращает detail::make_iterator(start, finish, NextPolicies(), detail::target(start))
```

<a id="sym-1735346"></a>

## boost::python::range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/iterator.hpp, строка 111 · function

```
object boost::python::range(Accessor1 start,Accessor2 finish,NextPolicies * =0,boost::type<Target> * =0)
```

AST · строки 111–115

```
114 Возвращает detail::make_iterator(start, finish, NextPolicies(), (Target&(*)())0)
```

<a id="sym-1735347"></a>

## boost::python::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/iterator.hpp, строка 125 · function

```
boost::python::iterator::iterator()
```

AST · строки 125–131

```
126 Инициализирует — : object( python::range<NextPolicies>( &iterators<Container>::begin, &iterators<Container>::end ))
130 Пустое тело функции.
```

<a id="sym-1735348"></a>

## boost::python::detail::list_base::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/list.hpp, строка 20 · prototype

```
void boost::python::detail::list_base::append(object_cref)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735349"></a>

## boost::python::detail::list_base::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/list.hpp, строка 22 · prototype

```
ssize_t boost::python::detail::list_base::count(object_cref value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735350"></a>

## boost::python::detail::list_base::extend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/list.hpp, строка 24 · prototype

```
void boost::python::detail::list_base::extend(object_cref sequence)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735351"></a>

## boost::python::detail::list_base::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/list.hpp, строка 26 · prototype

```
long boost::python::detail::list_base::index(object_cref value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735352"></a>

## boost::python::detail::list_base::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/list.hpp, строка 28 · prototype

```
void boost::python::detail::list_base::insert(ssize_t index,object_cref)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735353"></a>

## boost::python::detail::list_base::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/list.hpp, строка 29 · prototype

```
void boost::python::detail::list_base::insert(object const & index,object_cref)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735354"></a>

## boost::python::detail::list_base::pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/list.hpp, строка 31 · prototype

```
object boost::python::detail::list_base::pop()
```

[Одноимённые определения макроса](macros.md#macro-2332)

<a id="sym-1735355"></a>

## boost::python::detail::list_base::pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/list.hpp, строка 32 · prototype

```
object boost::python::detail::list_base::pop(ssize_t index)
```

[Одноимённые определения макроса](macros.md#macro-2332)

<a id="sym-1735356"></a>

## boost::python::detail::list_base::pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/list.hpp, строка 33 · prototype

```
object boost::python::detail::list_base::pop(object const & index)
```

[Одноимённые определения макроса](macros.md#macro-2332)

<a id="sym-1735357"></a>

## boost::python::detail::list_base::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/list.hpp, строка 35 · prototype

```
void boost::python::detail::list_base::remove(object_cref value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735358"></a>

## boost::python::detail::list_base::reverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/list.hpp, строка 37 · prototype

```
void boost::python::detail::list_base::reverse()
```

Реализация для этой записи пока не установлена.

<a id="sym-1735359"></a>

## boost::python::detail::list_base::sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/list.hpp, строка 39 · prototype

```
void boost::python::detail::list_base::sort()
```

Реализация для этой записи пока не установлена.

<a id="sym-1735360"></a>

## boost::python::detail::list_base::sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/list.hpp, строка 41 · prototype

```
void boost::python::detail::list_base::sort(args_proxy const & args,kwds_proxy const & kwds)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735361"></a>

## boost::python::detail::list_base::sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/list.hpp, строка 44 · prototype

```
void boost::python::detail::list_base::sort(object_cref cmpfunc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735362"></a>

## boost::python::detail::list_base::list_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/list.hpp, строка 48 · prototype

```
boost::python::detail::list_base::list_base()
```

Вхождение вызова · строки 48–48

```
48 В теле другой функции вызывается list_base(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1735363"></a>

## boost::python::detail::list_base::list_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/list.hpp, строка 49 · prototype

```
boost::python::detail::list_base::list_base(object_cref sequence)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735364"></a>

## boost::python::detail::list_base::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/list.hpp, строка 53 · prototype

```
detail::new_non_null_reference boost::python::detail::list_base::call(object const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735365"></a>

## boost::python::list::list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/list.hpp, строка 61 · function

```
boost::python::list::list()
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-1735366"></a>

## boost::python::list::list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/list.hpp, строка 64 · function

```
boost::python::list::list(T const & sequence)
```

AST · строки 64–67

```
65 Инициализирует — : base(object(sequence))
66 Пустое тело функции.
```

<a id="sym-1735367"></a>

## boost::python::list::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/list.hpp, строка 70 · function

```
void boost::python::list::append(T const & x)
```

AST · строки 70–73

```
72 Вызывает base::append(object(x))
```

<a id="sym-1735368"></a>

## boost::python::list::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/list.hpp, строка 76 · function

```
ssize_t boost::python::list::count(T const & value) const
```

AST · строки 76–79

```
78 Возвращает base::count(object(value))
```

<a id="sym-1735369"></a>

## boost::python::list::extend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/list.hpp, строка 82 · function

```
void boost::python::list::extend(T const & x)
```

AST · строки 82–85

```
84 Вызывает base::extend(object(x))
```

<a id="sym-1735370"></a>

## boost::python::list::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/list.hpp, строка 88 · function

```
long boost::python::list::index(T const & x) const
```

AST · строки 88–91

```
90 Возвращает base::index(object(x))
```

<a id="sym-1735371"></a>

## boost::python::list::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/list.hpp, строка 94 · function

```
void boost::python::list::insert(ssize_t index,T const & x)
```

AST · строки 94–97

```
96 Вызывает base::insert(index, object(x))
```

<a id="sym-1735372"></a>

## boost::python::list::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/list.hpp, строка 100 · function

```
void boost::python::list::insert(object const & index,T const & x)
```

AST · строки 100–103

```
102 Вызывает base::insert(index, object(x))
```

<a id="sym-1735373"></a>

## boost::python::list::pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/list.hpp, строка 105 · function

```
object boost::python::list::pop()
```

Возвращает результат base::pop без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–105

```
105 Возвращает base::pop()
```

<a id="sym-1735374"></a>

## boost::python::list::pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/list.hpp, строка 106 · function

```
object boost::python::list::pop(ssize_t index)
```

Возвращает результат base::pop с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–106

```
106 Возвращает base::pop(index)
```

<a id="sym-1735375"></a>

## boost::python::list::pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/list.hpp, строка 109 · function

```
object boost::python::list::pop(T const & index)
```

AST · строки 109–112

```
111 Возвращает base::pop(object(index))
```

<a id="sym-1735376"></a>

## boost::python::list::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/list.hpp, строка 115 · function

```
void boost::python::list::remove(T const & value)
```

AST · строки 115–118

```
117 Вызывает base::remove(object(value))
```

<a id="sym-1735377"></a>

## boost::python::list::sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/list.hpp, строка 121 · function

```
void boost::python::list::sort()
```

Передаёт управление base::sort без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 121–121

```
121 Вызывает base::sort()
```

<a id="sym-1735378"></a>

## boost::python::list::sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/list.hpp, строка 124 · function

```
void boost::python::list::sort(T const & value)
```

AST · строки 124–127

```
126 Вызывает base::sort(object(value))
```

<a id="sym-1735379"></a>

## boost::python::detail::long_base::long_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/long.hpp, строка 20 · prototype

```
boost::python::detail::long_base::long_base()
```

Реализация для этой записи пока не установлена.

<a id="sym-1735380"></a>

## boost::python::detail::long_base::long_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/long.hpp, строка 21 · prototype

```
boost::python::detail::long_base::long_base(object_cref rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735381"></a>

## boost::python::detail::long_base::long_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/long.hpp, строка 22 · prototype

```
boost::python::detail::long_base::long_base(object_cref rhs,object_cref base)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735382"></a>

## boost::python::detail::long_base::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/long.hpp, строка 27 · prototype

```
detail::new_reference boost::python::detail::long_base::call(object const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735383"></a>

## boost::python::detail::long_base::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/long.hpp, строка 28 · prototype

```
detail::new_reference boost::python::detail::long_base::call(object const &,object const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735384"></a>

## boost::python::long_::long_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/long.hpp, строка 36 · function

```
boost::python::long_::long_()
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-1735385"></a>

## boost::python::long_::long_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/long.hpp, строка 39 · function

```
boost::python::long_::long_(T const & rhs)
```

AST · строки 39–42

```
40 Инициализирует — : detail::long_base(object(rhs))
41 Пустое тело функции.
```

<a id="sym-1735386"></a>

## boost::python::long_::long_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/long.hpp, строка 45 · function

```
boost::python::long_::long_(T const & rhs,U const & base)
```

AST · строки 45–48

```
46 Инициализирует — : detail::long_base(object(rhs), object(base))
47 Пустое тело функции.
```

<a id="sym-1735387"></a>

## boost::python::detail::extractor_type_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/lvalue_from_pytype.hpp, строка 25 · function

```
type_info boost::python::detail::extractor_type_id(T & (*)(U))
```

AST · строки 25–28

```
27 Возвращает type_id<T>()
```

<a id="sym-1735388"></a>

## boost::python::detail::normalized_extractor::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/lvalue_from_pytype.hpp, строка 37 · function

```
void * boost::python::detail::normalized_extractor::execute(PyObject * op)
```

AST · строки 37–44

```
39 Операция — typedef typename add_lvalue_reference<U>::type param;
40 Возвращает &Extractor::execute( boost::python::detail::void_ptr_to_reference( op, (param(*)())0 ) )
```

<a id="sym-1735389"></a>

## boost::python::detail::normalize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/lvalue_from_pytype.hpp, строка 54 · function

```
normalized_extractor<Extractor,U> boost::python::detail::normalize(T (*)(U),Extractor * =0)
```

AST · строки 54–57

```
56 Возвращает normalized_extractor<Extractor, U>()
```

<a id="sym-1735390"></a>

## boost::python::extract_member::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/lvalue_from_pytype.hpp, строка 65 · function

```
MemberType & boost::python::extract_member::execute(InstanceType & c)
```

Границы Ctags · строки 65–69

```
67 Операция — (void)Py_TYPE(&c)
68 Возвращает c.*member
```

<a id="sym-1735391"></a>

## boost::python::extract_identity::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/lvalue_from_pytype.hpp, строка 77 · function

```
InstanceType & boost::python::extract_identity::execute(InstanceType & c)
```

Границы Ctags · строки 77–81

```
79 Операция — (void)Py_TYPE(&c)
80 Возвращает c
```

<a id="sym-1735392"></a>

## boost::python::lvalue_from_pytype::lvalue_from_pytype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/lvalue_from_pytype.hpp, строка 90 · function

```
boost::python::lvalue_from_pytype::lvalue_from_pytype()
```

AST с фрагментами · строки 90–99

```
92 Вызывает converter::registry::insert ( &extract , detail::extractor_type_id(&Extractor::execute) #ifndef BOOST_PYTHON_NO_PY_SIGNATURES , &get_pytype #endif )
```

<a id="sym-1735393"></a>

## boost::python::lvalue_from_pytype::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/lvalue_from_pytype.hpp, строка 101 · function

```
void * boost::python::lvalue_from_pytype::extract(PyObject * op)
```

AST · строки 101–109

```
103 Возвращает PyObject_TypeCheck(op, const_cast<PyTypeObject*>(python_type)) ? const_cast<void*>( static_cast<void const volatile*>( detail::normalize<Extractor>(&Extractor::execute).execute(op))) : 0
```

<a id="sym-1735394"></a>

## boost::python::lvalue_from_pytype::get_pytype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/lvalue_from_pytype.hpp, строка 111 · function

```
PyTypeObject const * boost::python::lvalue_from_pytype::get_pytype()
```

AST · строки 111–111

```
111 Возвращает python_type
```

<a id="sym-1735395"></a>

## boost::python::detail::install_holder::install_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/make_constructor.hpp, строка 35 · function

```
boost::python::detail::install_holder::install_holder(PyObject * args_)
```

AST · строки 35–36

```
36 Инициализирует — : m_self(PyTuple_GetItem(args_, 0))
36 Пустое тело функции.
```

<a id="sym-1735396"></a>

## boost::python::detail::install_holder::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/make_constructor.hpp, строка 38 · function

```
PyObject * boost::python::detail::install_holder::operator ()(T x) const
```

AST · строки 38–42

```
40 Вызывает dispatch(x, is_pointer<T>())
41 Возвращает none()
```

<a id="sym-1735397"></a>

## boost::python::detail::install_holder::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/make_constructor.hpp, строка 46 · function

```
void boost::python::detail::install_holder::dispatch(U * x,detail::true_) const
```

AST · строки 46–55

```
48 Ветка препроцессора — #if defined(BOOST_NO_CXX11_SMART_PTR)
49   Объявляет — std::auto_ptr<U> owner(x);
50   Вызывает dispatch(owner, detail::false_())
51   Ветка препроцессора — #else
52     Объявляет — std::unique_ptr<U> owner(x);
53     Вызывает dispatch(std::move(owner), detail::false_())
```

<a id="sym-1735398"></a>

## boost::python::detail::install_holder::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/make_constructor.hpp, строка 58 · function

```
void boost::python::detail::install_holder::dispatch(Ptr x,detail::false_) const
```

AST · строки 58–77

```
60 Операция — typedef typename pointee<Ptr>::type value_type;
61 Операция — typedef objects::pointer_holder<Ptr,value_type> holder;
62 Операция — typedef objects::instance<holder> instance_t;
64 Объявляет — void* memory = holder::allocate(this->m_self, offsetof(instance_t, storage), sizeof(holder), boost::python::detail::alignment_of<holder>::value);
66 Защищённый блок — try
67   Ветка препроцессора — #if defined(BOOST_NO_CXX11_SMART_PTR)
68     Вызывает (new (memory) holder(x))->install(this->m_self)
69     Ветка препроцессора — #else
70       Вызывает (new (memory) holder(std::move(x)))->install(this->m_self)
73   Обработчик исключения — catch(...)
74     Вызывает holder::deallocate(this->m_self, memory)
75     Выбрасывает исключение — throw;
```

<a id="sym-1735399"></a>

## boost::python::detail::offset_args::offset_args

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/make_constructor.hpp, строка 94 · function

```
boost::python::detail::offset_args::offset_args(BaseArgs base_)
```

AST · строки 94–94

```
94 Инициализирует — : base(base_)
94 Пустое тело функции.
```

<a id="sym-1735400"></a>

## boost::python::detail::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/make_constructor.hpp, строка 99 · function

```
PyObject * boost::python::detail::get(mpl::int_<N>,offset_args<BaseArgs,Offset> const & args_)
```

AST · строки 99–102

```
101 Возвращает get(mpl::int_<(N+Offset::value)>(), args_.base)
```

<a id="sym-1735401"></a>

## boost::python::detail::arity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/make_constructor.hpp, строка 105 · function

```
unsigned boost::python::detail::arity(offset_args<BaseArgs,Offset> const & args_)
```

AST · строки 105–108

```
107 Возвращает arity(args_.base) - Offset::value
```

<a id="sym-1735402"></a>

## boost::python::detail::constructor_policy::constructor_policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/make_constructor.hpp, строка 113 · function

```
boost::python::detail::constructor_policy::constructor_policy(BasePolicy_ base)
```

AST · строки 113–113

```
113 Инициализирует — : BasePolicy_(base)
113 Пустое тело функции.
```

<a id="sym-1735403"></a>

## boost::python::detail::make_constructor_aux

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/make_constructor.hpp, строка 152 · function

```
object boost::python::detail::make_constructor_aux(F f,CallPolicies const & p,Sig const &)
```

AST · строки 152–168

```
158 Операция — typedef typename outer_constructor_signature<Sig>::type outer_signature;
160 Операция — typedef constructor_policy<CallPolicies> inner_policy;
162 Возвращает objects::function_object( objects::py_function( detail::caller<F,inner_policy,Sig>(f, inner_policy(p)) , outer_signature() ) )
```

<a id="sym-1735404"></a>

## boost::python::detail::make_constructor_aux

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/make_constructor.hpp, строка 175 · function

```
object boost::python::detail::make_constructor_aux(F f,CallPolicies const & p,Sig const &,detail::keyword_range const & kw,NumKeywords)
```

AST с фрагментами · строки 175–200

```
183 Операция — enum { arity = mpl::size<Sig>::value - 1 }
185 Операция — typedef typename detail::error::more_keywords_than_function_arguments< NumKeywords::value, arity >::too_many_keywords assertion BOOST_ATTRIBUTE_UNUSED;
189 Операция — typedef typename outer_constructor_signature<Sig>::type outer_signature;
191 Операция — typedef constructor_policy<CallPolicies> inner_policy;
193 Возвращает objects::function_object( objects::py_function( detail::caller<F,inner_policy,Sig>(f, inner_policy(p)) , outer_signature() ) , kw )
```

<a id="sym-1735405"></a>

## boost::python::detail::make_constructor_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/make_constructor.hpp, строка 211 · function

```
object boost::python::detail::make_constructor_dispatch(F f,CallPolicies const & policies,Keywords const & kw,mpl::true_)
```

AST · строки 211–220

```
213 Возвращает detail::make_constructor_aux( f , policies , detail::get_signature(f) , kw.range() , mpl::int_<Keywords::size>() )
```

<a id="sym-1735406"></a>

## boost::python::detail::make_constructor_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/make_constructor.hpp, строка 223 · function

```
object boost::python::detail::make_constructor_dispatch(F f,CallPolicies const & policies,Signature const & sig,mpl::false_)
```

Возвращает результат detail::make_constructor_aux с аргументами  f , policies , sig . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–230

```
225 Возвращает detail::make_constructor_aux( f , policies , sig )
```

<a id="sym-1735407"></a>

## boost::python::make_constructor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/make_constructor.hpp, строка 239 · function

```
object boost::python::make_constructor(F f)
```

AST · строки 239–243

```
241 Возвращает detail::make_constructor_aux( f,default_call_policies(), detail::get_signature(f))
```

<a id="sym-1735408"></a>

## boost::python::make_constructor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/make_constructor.hpp, строка 246 · function

```
object boost::python::make_constructor(F f,CallPolicies const & policies)
```

AST · строки 246–250

```
248 Возвращает detail::make_constructor_aux( f, policies, detail::get_signature(f))
```

<a id="sym-1735409"></a>

## boost::python::make_constructor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/make_constructor.hpp, строка 253 · function

```
object boost::python::make_constructor(F f,CallPolicies const & policies,KeywordsOrSignature const & keywords_or_signature)
```

AST · строки 253–268

```
258 Операция — typedef typename detail::is_reference_to_keywords<KeywordsOrSignature&>::type is_kw;
262 Возвращает detail::make_constructor_dispatch( f , policies , keywords_or_signature , is_kw() )
```

<a id="sym-1735410"></a>

## boost::python::make_constructor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/make_constructor.hpp, строка 271 · function

```
object boost::python::make_constructor(F f,CallPolicies const & policies,Keywords const & kw,Signature const & sig)
```

AST · строки 271–285

```
278 Возвращает detail::make_constructor_aux( f , policies , sig , kw.range() , mpl::int_<Keywords::size>() )
```

<a id="sym-1735411"></a>

## boost::python::detail::make_function_aux

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/make_function.hpp, строка 30 · function

```
object boost::python::detail::make_function_aux(F f,CallPolicies const & p,Sig const &)
```

AST · строки 30–39

```
36 Возвращает objects::function_object( detail::caller<F,CallPolicies,Sig>(f, p) )
```

<a id="sym-1735412"></a>

## boost::python::detail::make_function_aux

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/make_function.hpp, строка 46 · function

```
object boost::python::detail::make_function_aux(F f,CallPolicies const & p,Sig const &,detail::keyword_range const & kw,NumKeywords)
```

AST с фрагментами · строки 46–63

```
54 Операция — enum { arity = mpl::size<Sig>::value - 1 }
56 Операция — typedef typename detail::error::more_keywords_than_function_arguments< NumKeywords::value, arity >::too_many_keywords assertion BOOST_ATTRIBUTE_UNUSED;
60 Возвращает objects::function_object( detail::caller<F,CallPolicies,Sig>(f, p) , kw)
```

<a id="sym-1735413"></a>

## boost::python::detail::make_function_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/make_function.hpp, строка 71 · function

```
object boost::python::detail::make_function_dispatch(F f,CallPolicies const & policies,Keywords const & kw,mpl::true_)
```

AST · строки 71–80

```
73 Возвращает detail::make_function_aux( f , policies , detail::get_signature(f) , kw.range() , mpl::int_<Keywords::size>() )
```

<a id="sym-1735414"></a>

## boost::python::detail::make_function_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/make_function.hpp, строка 83 · function

```
object boost::python::detail::make_function_dispatch(F f,CallPolicies const & policies,Signature const & sig,mpl::false_)
```

Возвращает результат detail::make_function_aux с аргументами  f , policies , sig . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–90

```
85 Возвращает detail::make_function_aux( f , policies , sig )
```

<a id="sym-1735415"></a>

## boost::python::make_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/make_function.hpp, строка 101 · function

```
object boost::python::make_function(F f)
```

AST · строки 101–105

```
103 Возвращает detail::make_function_aux( f,default_call_policies(), detail::get_signature(f))
```

<a id="sym-1735416"></a>

## boost::python::make_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/make_function.hpp, строка 108 · function

```
object boost::python::make_function(F f,CallPolicies const & policies)
```

AST · строки 108–112

```
110 Возвращает detail::make_function_aux( f, policies, detail::get_signature(f))
```

<a id="sym-1735417"></a>

## boost::python::make_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/make_function.hpp, строка 115 · function

```
object boost::python::make_function(F f,CallPolicies const & policies,KeywordsOrSignature const & keywords_or_signature)
```

AST · строки 115–130

```
120 Операция — typedef typename detail::is_reference_to_keywords<KeywordsOrSignature&>::type is_kw;
124 Возвращает detail::make_function_dispatch( f , policies , keywords_or_signature , is_kw() )
```

<a id="sym-1735418"></a>

## boost::python::make_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/make_function.hpp, строка 133 · function

```
object boost::python::make_function(F f,CallPolicies const & policies,Keywords const & kw,Signature const & sig)
```

AST · строки 133–147

```
140 Возвращает detail::make_function_aux( f , policies , sig , kw.range() , mpl::int_<Keywords::size>() )
```

<a id="sym-1735419"></a>

## boost::python::detail::init_module

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/module_init.hpp, строка 18 · prototype

```
BOOST_PYTHON_DECL PyObject * boost::python::detail::init_module(PyModuleDef &,void (*)())
```

Реализация для этой записи пока не установлена.

<a id="sym-1735420"></a>

## boost::python::numpy::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy.hpp, строка 30 · prototype

```
BOOST_NUMPY_DECL void boost::python::numpy::initialize(bool register_scalar_converters=true)
```

Комментарий исходника

```
@brief Initialize the Numpy C-API

 This must be called before using anything in boost.numpy;
 It should probably be the first line inside BOOST_PYTHON_MODULE.

 @internal This just calls the Numpy C-API functions "import_array()"
           and "import_ufunc()", and then calls
           dtype::register_scalar_converters().
```

<a id="sym-1735421"></a>

## boost::python::numpy::dtype::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/dtype.hpp, строка 29 · prototype

```
python::detail::new_reference boost::python::numpy::dtype::convert(object::object_cref arg,bool align)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735422"></a>

## boost::python::numpy::dtype::dtype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/dtype.hpp, строка 34 · function

```
boost::python::numpy::dtype::dtype(T arg,bool align=false)
```

AST · строки 34–34

```
34 Инициализирует — : object(convert(arg, align))
34 Пустое тело функции.
```

<a id="sym-1735423"></a>

## boost::python::numpy::dtype::get_builtin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/dtype.hpp, строка 47 · prototype

```
dtype boost::python::numpy::dtype::get_builtin()
```

[Разбор связанной реализации](symbols-1736.md#sym-1735435)

Комментарий исходника

```
@brief Get the built-in numpy dtype associated with the given scalar template type.

 This is perhaps the most useful part of the numpy API: it returns the dtype object
 corresponding to a built-in C++ type.  This should work for any integer or floating point
 type supported by numpy, and will also work for std::complex if 
 sizeof(std::complex<T>) == 2*sizeof(T).

 It can also be useful for users to add explicit specializations for POD structs
 that return field-based dtypes.
```

<a id="sym-1735424"></a>

## boost::python::numpy::dtype::get_itemsize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/dtype.hpp, строка 50 · prototype

```
int boost::python::numpy::dtype::get_itemsize() const
```

Комментарий исходника

```
@brief Return the size of the data type in bytes.
```

<a id="sym-1735425"></a>

## boost::python::numpy::dtype::register_scalar_converters

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/dtype.hpp, строка 66 · prototype

```
void boost::python::numpy::dtype::register_scalar_converters()
```

Комментарий исходника

```
@brief Register from-Python converters for NumPy's built-in array scalar types.

 This is usually called automatically by initialize(), and shouldn't be called twice
 (doing so just adds unused converters to the Boost.Python registry).
```

<a id="sym-1735426"></a>

## boost::python::numpy::dtype::BOOST_PYTHON_FORWARD_OBJECT_CONSTRUCTORS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/dtype.hpp, строка 68 · prototype

```
boost::python::numpy::dtype::BOOST_PYTHON_FORWARD_OBJECT_CONSTRUCTORS(dtype,object)
```

[Одноимённые определения макроса](macros.md#macro-126)

<a id="sym-1735427"></a>

## boost::python::numpy::equivalent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/dtype.hpp, строка 72 · prototype

```
BOOST_NUMPY_DECL bool boost::python::numpy::equivalent(dtype const & a,dtype const & b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735428"></a>

## boost::python::numpy::detail::get_int_dtype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/dtype.hpp, строка 77 · prototype

```
dtype boost::python::numpy::detail::get_int_dtype()
```

Реализация для этой записи пока не установлена.

<a id="sym-1735429"></a>

## boost::python::numpy::detail::get_float_dtype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/dtype.hpp, строка 79 · prototype

```
dtype boost::python::numpy::detail::get_float_dtype()
```

Реализация для этой записи пока не установлена.

<a id="sym-1735430"></a>

## boost::python::numpy::detail::get_complex_dtype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/dtype.hpp, строка 81 · prototype

```
dtype boost::python::numpy::detail::get_complex_dtype()
```

Реализация для этой записи пока не установлена.

<a id="sym-1735431"></a>

## boost::python::numpy::detail::builtin_dtype::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/dtype.hpp, строка 88 · function

```
dtype boost::python::numpy::detail::builtin_dtype::get()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef boost_python_numpy_dtype_hpp_
```

AST · строки 88–88

```
88 Возвращает get_int_dtype< 8*sizeof(T), boost::is_unsigned<T>::value >()
```

<a id="sym-1735432"></a>

## boost::python::numpy::detail::builtin_dtype::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/dtype.hpp, строка 93 · prototype

```
dtype boost::python::numpy::detail::builtin_dtype::get()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1736.md#sym-1735431) · [вариант 2](symbols-1736.md#sym-1735433) · [вариант 3](symbols-1736.md#sym-1735434)

<a id="sym-1735433"></a>

## boost::python::numpy::detail::builtin_dtype::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/dtype.hpp, строка 98 · function

```
dtype boost::python::numpy::detail::builtin_dtype::get()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef boost_python_numpy_dtype_hpp_
```

AST · строки 98–98

```
98 Возвращает get_float_dtype< 8*sizeof(T) >()
```

<a id="sym-1735434"></a>

## boost::python::numpy::detail::builtin_dtype::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/dtype.hpp, строка 103 · function

```
dtype boost::python::numpy::detail::builtin_dtype::get()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef boost_python_numpy_dtype_hpp_
```

AST · строки 103–103

```
103 Возвращает get_complex_dtype< 16*sizeof(T) >()
```

<a id="sym-1735435"></a>

## boost::python::numpy::dtype::get_builtin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/dtype.hpp, строка 109 · function

```
dtype boost::python::numpy::dtype::get_builtin()
```

AST · строки 109–109

```
109 Возвращает detail::builtin_dtype<T>::get()
```

<a id="sym-1735436"></a>

## boost::python::converter::NUMPY_OBJECT_MANAGER_TRAITS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/dtype.hpp, строка 114 · prototype

```
boost::python::converter::NUMPY_OBJECT_MANAGER_TRAITS(numpy::dtype)
```

[Одноимённые определения макроса](macros.md#macro-1597)

<a id="sym-1735437"></a>

## boost::python::numpy::detail::dtype_template_invoker::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/invoke_matching.hpp, строка 40 · function

```
void boost::python::numpy::detail::dtype_template_invoker::operator ()(T *) const
```

AST · строки 40–47

```
42 Если (dtype::get_builtin<T>() == m_dtype)
44   Вызывает m_func.Function::template apply<T>()
45   Выбрасывает исключение — throw dtype_template_match_found();
```

<a id="sym-1735438"></a>

## boost::python::numpy::detail::dtype_template_invoker::dtype_template_invoker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/invoke_matching.hpp, строка 49 · function

```
boost::python::numpy::detail::dtype_template_invoker::dtype_template_invoker(dtype const & dtype_,Function func)
```

AST · строки 49–50

```
50 Инициализирует — : m_dtype(dtype_), m_func(func)
50 Пустое тело функции.
```

<a id="sym-1735439"></a>

## boost::python::numpy::detail::dtype_template_invoker::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/invoke_matching.hpp, строка 62 · function

```
void boost::python::numpy::detail::dtype_template_invoker::operator ()(T *) const
```

AST · строки 62–69

```
64 Если (dtype::get_builtin<T>() == m_dtype)
66   Вызывает m_func.Function::template apply<T>()
67   Выбрасывает исключение — throw dtype_template_match_found();
```

<a id="sym-1735440"></a>

## boost::python::numpy::detail::dtype_template_invoker::dtype_template_invoker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/invoke_matching.hpp, строка 71 · function

```
boost::python::numpy::detail::dtype_template_invoker::dtype_template_invoker(dtype const & dtype_,Function & func)
```

AST · строки 71–72

```
72 Инициализирует — : m_dtype(dtype_), m_func(func)
72 Пустое тело функции.
```

<a id="sym-1735441"></a>

## boost::python::numpy::detail::nd_template_invoker::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/invoke_matching.hpp, строка 83 · function

```
void boost::python::numpy::detail::nd_template_invoker::operator ()(boost::mpl::integral_c<int,N> *) const
```

AST · строки 83–90

```
85 Если (m_nd == N)
87   Вызывает m_func.Function::template apply<N>()
88   Выбрасывает исключение — throw nd_template_match_found();
```

<a id="sym-1735442"></a>

## boost::python::numpy::detail::nd_template_invoker::nd_template_invoker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/invoke_matching.hpp, строка 92 · function

```
boost::python::numpy::detail::nd_template_invoker::nd_template_invoker(int nd,Function func)
```

AST · строки 92–92

```
92 Инициализирует — : m_nd(nd), m_func(func)
92 Пустое тело функции.
```

<a id="sym-1735443"></a>

## boost::python::numpy::detail::nd_template_invoker::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/invoke_matching.hpp, строка 103 · function

```
void boost::python::numpy::detail::nd_template_invoker::operator ()(boost::mpl::integral_c<int,N> *) const
```

AST · строки 103–110

```
105 Если (m_nd == N)
107   Вызывает m_func.Function::template apply<N>()
108   Выбрасывает исключение — throw nd_template_match_found();
```

<a id="sym-1735444"></a>

## boost::python::numpy::detail::nd_template_invoker::nd_template_invoker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/invoke_matching.hpp, строка 112 · function

```
boost::python::numpy::detail::nd_template_invoker::nd_template_invoker(int nd,Function & func)
```

AST · строки 112–112

```
112 Инициализирует — : m_nd(nd), m_func(func)
112 Пустое тело функции.
```

<a id="sym-1735445"></a>

## boost::python::numpy::invoke_matching_nd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/invoke_matching.hpp, строка 122 · function

```
void boost::python::numpy::invoke_matching_nd(int nd,Function f)
```

AST · строки 122–129

```
124 Объявляет — detail::nd_template_invoker<Function> invoker(nd, f);
125 Защищённый блок — try
125   Вызывает boost::mpl::for_each< Sequence, detail::add_pointer_meta >(invoker)
126   Обработчик исключения — catch (detail::nd_template_match_found &)
126     Завершает вызов без значения
127 Вызывает PyErr_SetString(PyExc_TypeError, "number of dimensions not found in template list.")
128 Вызывает python::throw_error_already_set()
```

<a id="sym-1735446"></a>

## boost::python::numpy::invoke_matching_dtype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/invoke_matching.hpp, строка 132 · function

```
void boost::python::numpy::invoke_matching_dtype(dtype const & dtype_,Function f)
```

AST · строки 132–139

```
134 Объявляет — detail::dtype_template_invoker<Function> invoker(dtype_, f);
135 Защищённый блок — try
135   Вызывает boost::mpl::for_each< Sequence, detail::add_pointer_meta >(invoker)
136   Обработчик исключения — catch (detail::dtype_template_match_found &)
136     Завершает вызов без значения
137 Вызывает PyErr_SetString(PyExc_TypeError, "dtype not found in template list.")
138 Вызывает python::throw_error_already_set()
```

<a id="sym-1735447"></a>

## boost::python::numpy::detail::array_template_invoker_wrapper_2::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/invoke_matching.hpp, строка 148 · function

```
void boost::python::numpy::detail::array_template_invoker_wrapper_2::apply() const
```

AST · строки 148–148

```
148 Вызывает m_func.Function::template apply<T,N>()
```

<a id="sym-1735448"></a>

## boost::python::numpy::detail::array_template_invoker_wrapper_2::array_template_invoker_wrapper_2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/invoke_matching.hpp, строка 149 · function

```
boost::python::numpy::detail::array_template_invoker_wrapper_2::array_template_invoker_wrapper_2(Function & func)
```

AST · строки 149–149

```
149 Инициализирует — : m_func(func)
149 Пустое тело функции.
```

<a id="sym-1735449"></a>

## boost::python::numpy::detail::array_template_invoker_wrapper_1::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/invoke_matching.hpp, строка 159 · function

```
void boost::python::numpy::detail::array_template_invoker_wrapper_1::apply() const
```

AST · строки 159–159

```
159 Вызывает invoke_matching_nd<DimSequence>(m_nd, array_template_invoker_wrapper_2<T,Function>(m_func))
```

<a id="sym-1735450"></a>

## boost::python::numpy::detail::array_template_invoker_wrapper_1::array_template_invoker_wrapper_1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/invoke_matching.hpp, строка 160 · function

```
boost::python::numpy::detail::array_template_invoker_wrapper_1::array_template_invoker_wrapper_1(int nd,Function & func)
```

AST · строки 160–160

```
160 Инициализирует — : m_nd(nd), m_func(func)
160 Пустое тело функции.
```

<a id="sym-1735451"></a>

## boost::python::numpy::detail::array_template_invoker_wrapper_1::array_template_invoker_wrapper_1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/invoke_matching.hpp, строка 171 · function

```
boost::python::numpy::detail::array_template_invoker_wrapper_1::array_template_invoker_wrapper_1(int nd,Function & func)
```

AST · строки 171–172

```
172 Инициализирует — : array_template_invoker_wrapper_1< DimSequence, Function >(nd, func)
172 Пустое тело функции.
```

<a id="sym-1735452"></a>

## boost::python::numpy::invoke_matching_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/invoke_matching.hpp, строка 178 · function

```
void boost::python::numpy::invoke_matching_array(ndarray const & array_,Function f)
```

AST · строки 178–182

```
180 Объявляет — detail::array_template_invoker_wrapper_1<DimSequence,Function> wrapper(array_.get_nd(), f);
181 Вызывает invoke_matching_dtype<TypeSequence>(array_.get_dtype(), wrapper)
```

<a id="sym-1735453"></a>

## boost::python::numpy::matrix::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/matrix.hpp, строка 34 · prototype

```
object boost::python::numpy::matrix::construct(object_cref obj,dtype const & dt,bool copy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735454"></a>

## boost::python::numpy::matrix::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/matrix.hpp, строка 35 · prototype

```
object boost::python::numpy::matrix::construct(object_cref obj,bool copy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735455"></a>

## boost::python::numpy::matrix::BOOST_PYTHON_FORWARD_OBJECT_CONSTRUCTORS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/matrix.hpp, строка 38 · prototype

```
boost::python::numpy::matrix::BOOST_PYTHON_FORWARD_OBJECT_CONSTRUCTORS(matrix,ndarray)
```

[Одноимённые определения макроса](macros.md#macro-126)

<a id="sym-1735456"></a>

## boost::python::numpy::matrix::matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/matrix.hpp, строка 41 · function

```
boost::python::numpy::matrix::matrix(object const & obj,dtype const & dt,bool copy=true)
```

AST · строки 41–42

```
42 Инициализирует — : ndarray(extract<ndarray>(construct(obj, dt, copy)))
42 Пустое тело функции.
```

<a id="sym-1735457"></a>

## boost::python::numpy::matrix::matrix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/matrix.hpp, строка 45 · function

```
boost::python::numpy::matrix::matrix(object const & obj,bool copy=true)
```

AST · строки 45–46

```
46 Инициализирует — : ndarray(extract<ndarray>(construct(obj, copy)))
46 Пустое тело функции.
```

<a id="sym-1735458"></a>

## boost::python::numpy::matrix::view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/matrix.hpp, строка 49 · prototype

```
matrix boost::python::numpy::matrix::view(dtype const & dt) const
```

Комментарий исходника

```
\brief Return a view of the matrix with the given dtype.
```

<a id="sym-1735459"></a>

## boost::python::numpy::matrix::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/matrix.hpp, строка 52 · prototype

```
matrix boost::python::numpy::matrix::copy() const
```

Комментарий исходника

```
\brief Copy the scalar (deep for all non-object fields).
```

<a id="sym-1735460"></a>

## boost::python::numpy::matrix::transpose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/matrix.hpp, строка 55 · prototype

```
matrix boost::python::numpy::matrix::transpose() const
```

Комментарий исходника

```
\brief Transpose the matrix.
```

<a id="sym-1735461"></a>

## boost::python::numpy::as_matrix::postcall

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/matrix.hpp, строка 66 · function

```
PyObject * boost::python::numpy::as_matrix::postcall(PyObject *,PyObject * result)
```

AST · строки 66–72

```
68 Объявляет — object a = object(handle<>(result));
69 Объявляет — numpy::matrix m(a, false);
70 Вызывает Py_INCREF(m.ptr())
71 Возвращает m.ptr()
```

<a id="sym-1735462"></a>

## boost::python::converter::NUMPY_OBJECT_MANAGER_TRAITS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/matrix.hpp, строка 80 · prototype

```
boost::python::converter::NUMPY_OBJECT_MANAGER_TRAITS(numpy::matrix)
```

[Одноимённые определения макроса](macros.md#macro-1597)

<a id="sym-1735463"></a>

## boost::python::numpy::ndarray::get_struct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/ndarray.hpp, строка 55 · function

```
array_struct * boost::python::numpy::ndarray::get_struct() const
```

AST · строки 55–55

```
55 Возвращает reinterpret_cast<array_struct*>(this->ptr())
```

<a id="sym-1735464"></a>

## boost::python::numpy::ndarray::BOOST_PYTHON_FORWARD_OBJECT_CONSTRUCTORS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/ndarray.hpp, строка 78 · prototype

```
boost::python::numpy::ndarray::BOOST_PYTHON_FORWARD_OBJECT_CONSTRUCTORS(ndarray,object)
```

[Одноимённые определения макроса](macros.md#macro-126)

<a id="sym-1735465"></a>

## boost::python::numpy::ndarray::view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/ndarray.hpp, строка 81 · prototype

```
ndarray boost::python::numpy::ndarray::view(dtype const & dt) const
```

Комментарий исходника

```
@brief Return a view of the scalar with the given dtype.
```

<a id="sym-1735466"></a>

## boost::python::numpy::ndarray::astype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/ndarray.hpp, строка 84 · prototype

```
ndarray boost::python::numpy::ndarray::astype(dtype const & dt) const
```

Комментарий исходника

```
@brief Copy the array, cast to a specified type.
```

<a id="sym-1735467"></a>

## boost::python::numpy::ndarray::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/ndarray.hpp, строка 87 · prototype

```
ndarray boost::python::numpy::ndarray::copy() const
```

Комментарий исходника

```
@brief Copy the scalar (deep for all non-object fields).
```

<a id="sym-1735468"></a>

## boost::python::numpy::ndarray::shape

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/ndarray.hpp, строка 90 · prototype

```
Py_intptr_t boost::python::numpy::ndarray::shape(int n) const
```

Комментарий исходника

```
@brief Return the size of the nth dimension. raises IndexError if k not in [-get_nd() : get_nd()-1 ]
```

<a id="sym-1735469"></a>

## boost::python::numpy::ndarray::strides

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/ndarray.hpp, строка 93 · prototype

```
Py_intptr_t boost::python::numpy::ndarray::strides(int n) const
```

Комментарий исходника

```
@brief Return the stride of the nth dimension. raises IndexError if k not in [-get_nd() : get_nd()-1]
```

<a id="sym-1735470"></a>

## boost::python::numpy::ndarray::get_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/ndarray.hpp, строка 101 · function

```
char * boost::python::numpy::ndarray::get_data() const
```

AST · строки 101–101

```
101 Возвращает get_struct()->data
```

<a id="sym-1735471"></a>

## boost::python::numpy::ndarray::get_dtype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/ndarray.hpp, строка 104 · prototype

```
dtype boost::python::numpy::ndarray::get_dtype() const
```

Комментарий исходника

```
@brief Return the array's data-type descriptor object.
```

<a id="sym-1735472"></a>

## boost::python::numpy::ndarray::get_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/ndarray.hpp, строка 107 · prototype

```
object boost::python::numpy::ndarray::get_base() const
```

Комментарий исходника

```
@brief Return the object that owns the array's data, or None if the array owns its own data.
```

<a id="sym-1735473"></a>

## boost::python::numpy::ndarray::set_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/ndarray.hpp, строка 110 · prototype

```
void boost::python::numpy::ndarray::set_base(object const & base)
```

Комментарий исходника

```
@brief Set the object that owns the array's data.  Use with care.
```

<a id="sym-1735474"></a>

## boost::python::numpy::ndarray::get_shape

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/ndarray.hpp, строка 113 · function

```
Py_intptr_t const * boost::python::numpy::ndarray::get_shape() const
```

AST · строки 113–113

```
113 Возвращает get_struct()->shape
```

<a id="sym-1735475"></a>

## boost::python::numpy::ndarray::get_strides

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/ndarray.hpp, строка 116 · function

```
Py_intptr_t const * boost::python::numpy::ndarray::get_strides() const
```

AST · строки 116–116

```
116 Возвращает get_struct()->strides
```

<a id="sym-1735476"></a>

## boost::python::numpy::ndarray::get_nd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/ndarray.hpp, строка 119 · function

```
int boost::python::numpy::ndarray::get_nd() const
```

AST · строки 119–119

```
119 Возвращает get_struct()->nd
```

<a id="sym-1735477"></a>

## boost::python::numpy::ndarray::get_flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/ndarray.hpp, строка 122 · prototype

```
bitflag boost::python::numpy::ndarray::get_flags() const
```

Комментарий исходника

```
@brief Return the array flags.
```

<a id="sym-1735478"></a>

## boost::python::numpy::ndarray::transpose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/ndarray.hpp, строка 125 · prototype

```
ndarray boost::python::numpy::ndarray::transpose() const
```

Комментарий исходника

```
@brief Reverse the dimensions of the array.
```

<a id="sym-1735479"></a>

## boost::python::numpy::ndarray::squeeze

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/ndarray.hpp, строка 128 · prototype

```
ndarray boost::python::numpy::ndarray::squeeze() const
```

Комментарий исходника

```
@brief Eliminate any unit-sized dimensions.
```

<a id="sym-1735480"></a>

## boost::python::numpy::ndarray::reshape

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/ndarray.hpp, строка 131 · prototype

```
ndarray boost::python::numpy::ndarray::reshape(python::tuple const & shape) const
```

Комментарий исходника

```
@brief Equivalent to self.reshape(*shape) in Python.
```

<a id="sym-1735481"></a>

## boost::python::numpy::ndarray::scalarize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/ndarray.hpp, строка 139 · prototype

```
object boost::python::numpy::ndarray::scalarize() const
```

Комментарий исходника

```
@brief If the array contains only a single element, return it as an array scalar; otherwise return
        the array.

 @internal This is simply a call to PyArray_Return();
```

<a id="sym-1735482"></a>

## boost::python::numpy::zeros

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/ndarray.hpp, строка 145 · prototype

```
BOOST_NUMPY_DECL ndarray boost::python::numpy::zeros(python::tuple const & shape,dtype const & dt)
```

Комментарий исходника

```
@brief Construct a new array with the given shape and data type, with data initialized to zero.
```

<a id="sym-1735483"></a>

## boost::python::numpy::zeros

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/ndarray.hpp, строка 146 · prototype

```
BOOST_NUMPY_DECL ndarray boost::python::numpy::zeros(int nd,Py_intptr_t const * shape,dtype const & dt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735484"></a>

## boost::python::numpy::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/ndarray.hpp, строка 151 · prototype

```
BOOST_NUMPY_DECL ndarray boost::python::numpy::empty(python::tuple const & shape,dtype const & dt)
```

Комментарий исходника

```
@brief Construct a new array with the given shape and data type, with data left uninitialized.
```

<a id="sym-1735485"></a>

## boost::python::numpy::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/ndarray.hpp, строка 152 · prototype

```
BOOST_NUMPY_DECL ndarray boost::python::numpy::empty(int nd,Py_intptr_t const * shape,dtype const & dt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735486"></a>

## boost::python::numpy::array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/ndarray.hpp, строка 159 · prototype

```
BOOST_NUMPY_DECL ndarray boost::python::numpy::array(object const & obj)
```

Комментарий исходника

```
@brief Construct a new array from an arbitrary Python sequence.

 @todo This does't seem to handle ndarray subtypes the same way that "numpy.array" does in Python.
```

<a id="sym-1735487"></a>

## boost::python::numpy::array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/ndarray.hpp, строка 160 · prototype

```
BOOST_NUMPY_DECL ndarray boost::python::numpy::array(object const & obj,dtype const & dt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735488"></a>

## boost::python::numpy::detail::from_data_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/ndarray.hpp, строка 165 · prototype

```
BOOST_NUMPY_DECL ndarray boost::python::numpy::detail::from_data_impl(void * data,dtype const & dt,std::vector<Py_intptr_t> const & shape,std::vector<Py_intptr_t> const & strides,object const & owner,bool writeable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735489"></a>

## boost::python::numpy::detail::from_data_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/ndarray.hpp, строка 173 · function

```
ndarray boost::python::numpy::detail::from_data_impl(void * data,dtype const & dt,Container shape,Container strides,object const & owner,bool writeable,typename boost::enable_if<boost::python::detail::is_integral<typename Container::value_type>>::type * enabled=NULL)
```

AST · строки 173–184

```
181 Объявляет — std::vector<Py_intptr_t> shape_(shape.begin(),shape.end());
182 Объявляет — std::vector<Py_intptr_t> strides_(strides.begin(), strides.end());
183 Возвращает from_data_impl(data, dt, shape_, strides_, owner, writeable)
```

<a id="sym-1735490"></a>

## boost::python::numpy::detail::from_data_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/ndarray.hpp, строка 186 · prototype

```
BOOST_NUMPY_DECL ndarray boost::python::numpy::detail::from_data_impl(void * data,dtype const & dt,object const & shape,object const & strides,object const & owner,bool writeable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735491"></a>

## boost::python::numpy::from_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/ndarray.hpp, строка 209 · function

```
ndarray boost::python::numpy::from_data(void * data,dtype const & dt,Container shape,Container strides,python::object const & owner)
```

Возвращает результат numpy::detail::from_data_impl с аргументами data, dt, shape, strides, owner, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–216

```
215 Возвращает numpy::detail::from_data_impl(data, dt, shape, strides, owner, true)
```

<a id="sym-1735492"></a>

## boost::python::numpy::from_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/ndarray.hpp, строка 234 · function

```
ndarray boost::python::numpy::from_data(void const * data,dtype const & dt,Container shape,Container strides,python::object const & owner)
```

AST · строки 234–241

```
240 Возвращает numpy::detail::from_data_impl(const_cast<void*>(data), dt, shape, strides, owner, false)
```

<a id="sym-1735493"></a>

## boost::python::numpy::from_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/ndarray.hpp, строка 253 · prototype

```
BOOST_NUMPY_DECL ndarray boost::python::numpy::from_object(object const & obj,dtype const & dt,int nd_min,int nd_max,ndarray::bitflag flags=ndarray::NONE)
```

Комментарий исходника

```
@brief Transform an arbitrary object into a numpy array with the given requirements.

 @param[in] obj     An arbitrary python object to convert.  Arrays that meet the requirements
                    will be passed through directly.
 @param[in] dt      Data type descriptor.  Often retrieved with dtype::get_builtin().
 @param[in] nd_min  Minimum number of dimensions.
 @param[in] nd_max  Maximum number of dimensions.
 @param[in] flags   Bitwise OR of flags specifying additional requirements.
```

<a id="sym-1735494"></a>

## boost::python::numpy::from_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/ndarray.hpp, строка 259 · function

```
BOOST_NUMPY_DECL ndarray boost::python::numpy::from_object(object const & obj,dtype const & dt,int nd,ndarray::bitflag flags=ndarray::NONE)
```

Возвращает результат from_object с аргументами obj, dt, nd, nd, flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 259–265

```
264 Возвращает from_object(obj, dt, nd, nd, flags)
```

<a id="sym-1735495"></a>

## boost::python::numpy::from_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/ndarray.hpp, строка 267 · function

```
BOOST_NUMPY_DECL ndarray boost::python::numpy::from_object(object const & obj,dtype const & dt,ndarray::bitflag flags=ndarray::NONE)
```

Возвращает результат from_object с аргументами obj, dt, 0, 0, flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 267–272

```
271 Возвращает from_object(obj, dt, 0, 0, flags)
```

<a id="sym-1735496"></a>

## boost::python::numpy::from_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/ndarray.hpp, строка 274 · prototype

```
BOOST_NUMPY_DECL ndarray boost::python::numpy::from_object(object const & obj,int nd_min,int nd_max,ndarray::bitflag flags=ndarray::NONE)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735497"></a>

## boost::python::numpy::from_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/ndarray.hpp, строка 279 · function

```
BOOST_NUMPY_DECL ndarray boost::python::numpy::from_object(object const & obj,int nd,ndarray::bitflag flags=ndarray::NONE)
```

Возвращает результат from_object с аргументами obj, nd, nd, flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 279–284

```
283 Возвращает from_object(obj, nd, nd, flags)
```

<a id="sym-1735498"></a>

## boost::python::numpy::from_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/ndarray.hpp, строка 286 · function

```
BOOST_NUMPY_DECL ndarray boost::python::numpy::from_object(object const & obj,ndarray::bitflag flags=ndarray::NONE)
```

Возвращает результат from_object с аргументами obj, 0, 0, flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 286–290

```
289 Возвращает from_object(obj, 0, 0, flags)
```

<a id="sym-1735499"></a>

## boost::python::numpy::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/ndarray.hpp, строка 292 · function

```
BOOST_NUMPY_DECL ndarray::bitflag boost::python::numpy::operator |(ndarray::bitflag a,ndarray::bitflag b)
```

Границы Ctags · строки 292–296

```
295 Возвращает ndarray::bitflag(int(a) | int(b))
```

<a id="sym-1735500"></a>

## boost::python::numpy::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/ndarray.hpp, строка 298 · function

```
BOOST_NUMPY_DECL ndarray::bitflag boost::python::numpy::operator &(ndarray::bitflag a,ndarray::bitflag b)
```

Границы Ctags · строки 298–302

```
301 Возвращает ndarray::bitflag(int(a) & int(b))
```

<a id="sym-1735501"></a>

## boost::python::converter::NUMPY_OBJECT_MANAGER_TRAITS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/ndarray.hpp, строка 309 · prototype

```
boost::python::converter::NUMPY_OBJECT_MANAGER_TRAITS(numpy::ndarray)
```

[Одноимённые определения макроса](macros.md#macro-1597)

<a id="sym-1735502"></a>

## boost::python::numpy::void_::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/scalars.hpp, строка 27 · prototype

```
python::detail::new_reference boost::python::numpy::void_::convert(object_cref arg,bool align)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735503"></a>

## boost::python::numpy::void_::void_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/scalars.hpp, строка 39 · prototype

```
boost::python::numpy::void_::void_(Py_ssize_t size)
```

Комментарий исходника

```
@brief Construct a new array scalar with the given size and void dtype.

 Data is initialized to zero.  One can create a standalone scalar object
 with a certain dtype "dt" with:
 @code
 void_ scalar = void_(dt.get_itemsize()).view(dt);
 @endcode
```

<a id="sym-1735504"></a>

## boost::python::numpy::void_::BOOST_PYTHON_FORWARD_OBJECT_CONSTRUCTORS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/scalars.hpp, строка 41 · prototype

```
boost::python::numpy::void_::BOOST_PYTHON_FORWARD_OBJECT_CONSTRUCTORS(void_,object)
```

[Одноимённые определения макроса](macros.md#macro-126)

<a id="sym-1735505"></a>

## boost::python::numpy::void_::view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/scalars.hpp, строка 44 · prototype

```
void_ boost::python::numpy::void_::view(dtype const & dt) const
```

Комментарий исходника

```
@brief Return a view of the scalar with the given dtype.
```

<a id="sym-1735506"></a>

## boost::python::numpy::void_::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/scalars.hpp, строка 47 · prototype

```
void_ boost::python::numpy::void_::copy() const
```

Комментарий исходника

```
@brief Copy the scalar (deep for all non-object fields).
```

<a id="sym-1735507"></a>

## boost::python::converter::NUMPY_OBJECT_MANAGER_TRAITS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/scalars.hpp, строка 55 · prototype

```
boost::python::converter::NUMPY_OBJECT_MANAGER_TRAITS(numpy::void_)
```

[Одноимённые определения макроса](macros.md#macro-1597)

<a id="sym-1735508"></a>

## boost::python::numpy::multi_iter::BOOST_PYTHON_FORWARD_OBJECT_CONSTRUCTORS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/ufunc.hpp, строка 42 · prototype

```
boost::python::numpy::multi_iter::BOOST_PYTHON_FORWARD_OBJECT_CONSTRUCTORS(multi_iter,object)
```

[Одноимённые определения макроса](macros.md#macro-126)

<a id="sym-1735509"></a>

## boost::python::numpy::multi_iter::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/ufunc.hpp, строка 45 · prototype

```
void boost::python::numpy::multi_iter::next()
```

Комментарий исходника

```
@brief Increment the iterator.
```

<a id="sym-1735510"></a>

## boost::python::numpy::multi_iter::not_done

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/ufunc.hpp, строка 48 · prototype

```
bool boost::python::numpy::multi_iter::not_done() const
```

Комментарий исходника

```
@brief Check if the iterator is at its end.
```

<a id="sym-1735511"></a>

## boost::python::numpy::multi_iter::get_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/ufunc.hpp, строка 51 · prototype

```
char * boost::python::numpy::multi_iter::get_data(int n) const
```

Комментарий исходника

```
@brief Return a pointer to the element of the nth broadcasted array.
```

<a id="sym-1735512"></a>

## boost::python::numpy::multi_iter::get_nd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/ufunc.hpp, строка 54 · prototype

```
int boost::python::numpy::multi_iter::get_nd() const
```

Комментарий исходника

```
@brief Return the number of dimensions of the broadcasted array expression.
```

<a id="sym-1735513"></a>

## boost::python::numpy::multi_iter::get_shape

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/ufunc.hpp, строка 57 · prototype

```
Py_intptr_t const * boost::python::numpy::multi_iter::get_shape() const
```

Комментарий исходника

```
@brief Return the shape of the broadcasted array expression as an array of integers.
```

<a id="sym-1735514"></a>

## boost::python::numpy::multi_iter::shape

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/ufunc.hpp, строка 60 · prototype

```
Py_intptr_t boost::python::numpy::multi_iter::shape(int n) const
```

Комментарий исходника

```
@brief Return the shape of the broadcasted array expression in the nth dimension.
```

<a id="sym-1735515"></a>

## boost::python::numpy::make_multi_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/ufunc.hpp, строка 65 · prototype

```
BOOST_NUMPY_DECL multi_iter boost::python::numpy::make_multi_iter(object const & a1)
```

Комментарий исходника

```
@brief Construct a multi_iter over a single sequence or scalar object.
```

<a id="sym-1735516"></a>

## boost::python::numpy::make_multi_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/ufunc.hpp, строка 68 · prototype

```
BOOST_NUMPY_DECL multi_iter boost::python::numpy::make_multi_iter(object const & a1,object const & a2)
```

Комментарий исходника

```
@brief Construct a multi_iter by broadcasting two objects.
```

<a id="sym-1735517"></a>

## boost::python::numpy::make_multi_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/ufunc.hpp, строка 71 · prototype

```
BOOST_NUMPY_DECL multi_iter boost::python::numpy::make_multi_iter(object const & a1,object const & a2,object const & a3)
```

Комментарий исходника

```
@brief Construct a multi_iter by broadcasting three objects.
```

<a id="sym-1735518"></a>

## boost::python::numpy::unary_ufunc::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/ufunc.hpp, строка 104 · function

```
object boost::python::numpy::unary_ufunc::call(TUnaryFunctor & self,object const & input,object const & output)
```

AST · строки 104–121

```
106 Объявляет — dtype in_dtype = dtype::get_builtin<TArgument>();
107 Объявляет — dtype out_dtype = dtype::get_builtin<TResult>();
108 Объявляет — ndarray in_array = from_object(input, in_dtype, ndarray::ALIGNED);
109 Объявляет — ndarray out_array = ! output.is_none() ? from_object(output, out_dtype, ndarray::ALIGNED | ndarray::WRITEABLE) : zeros(in_array.get_nd(), in_array.get_shape(), out_dtype);
112 Объявляет — multi_iter iter = make_multi_iter(in_array, out_array);
113 Цикл с условием — while (iter.not_done())
115   Объявляет — TArgument * argument = reinterpret_cast<TArgument*>(iter.get_data(0));
116   Объявляет — TResult * result = reinterpret_cast<TResult*>(iter.get_data(1));
117   Записывает в *result значение self(*argument)
118   Вызывает iter.next()
120 Возвращает out_array.scalarize()
```

<a id="sym-1735519"></a>

## boost::python::numpy::unary_ufunc::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/ufunc.hpp, строка 129 · function

```
object boost::python::numpy::unary_ufunc::make()
```

AST · строки 129–132

```
131 Возвращает make_function(call, default_call_policies(), (arg("input"), arg("output")=object()))
```

<a id="sym-1735520"></a>

## boost::python::numpy::binary_ufunc::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/ufunc.hpp, строка 165 · function

```
object boost::python::numpy::binary_ufunc::call(TBinaryFunctor & self,object const & input1,object const & input2,object const & output)
```

AST · строки 165–187

```
168 Объявляет — dtype in1_dtype = dtype::get_builtin<TArgument1>();
169 Объявляет — dtype in2_dtype = dtype::get_builtin<TArgument2>();
170 Объявляет — dtype out_dtype = dtype::get_builtin<TResult>();
171 Объявляет — ndarray in1_array = from_object(input1, in1_dtype, ndarray::ALIGNED);
172 Объявляет — ndarray in2_array = from_object(input2, in2_dtype, ndarray::ALIGNED);
173 Объявляет — multi_iter iter = make_multi_iter(in1_array, in2_array);
174 Объявляет — ndarray out_array = !output.is_none() ? from_object(output, out_dtype, ndarray::ALIGNED | ndarray::WRITEABLE) : zeros(iter.get_nd(), iter.get_shape(), out_dtype);
177 Записывает в iter значение make_multi_iter(in1_array, in2_array, out_array)
178 Цикл с условием — while (iter.not_done())
180   Объявляет — TArgument1 * argument1 = reinterpret_cast<TArgument1*>(iter.get_data(0));
181   Объявляет — TArgument2 * argument2 = reinterpret_cast<TArgument2*>(iter.get_data(1));
182   Объявляет — TResult * result = reinterpret_cast<TResult*>(iter.get_data(2));
183   Записывает в *result значение self(*argument1, *argument2)
184   Вызывает iter.next()
186 Возвращает out_array.scalarize()
```

<a id="sym-1735521"></a>

## boost::python::numpy::binary_ufunc::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/ufunc.hpp, строка 189 · function

```
object boost::python::numpy::binary_ufunc::make()
```

AST · строки 189–193

```
191 Возвращает make_function(call, default_call_policies(), (arg("input1"), arg("input2"), arg("output")=object()))
```

<a id="sym-1735522"></a>

## boost::python::converter::NUMPY_OBJECT_MANAGER_TRAITS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/numpy/ufunc.hpp, строка 202 · prototype

```
boost::python::converter::NUMPY_OBJECT_MANAGER_TRAITS(numpy::multi_iter)
```

[Одноимённые определения макроса](macros.md#macro-1597)

<a id="sym-1735523"></a>

## boost::python::len

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object.hpp, строка 18 · function

```
ssize_t boost::python::len(object const & obj)
```

AST · строки 18–23

```
20 Объявляет — ssize_t result = PyObject_Length(obj.ptr());
21 Если (PyErr_Occurred())
21   Вызывает throw_error_already_set()
22 Возвращает result
```

<a id="sym-1735524"></a>

## boost::python::objects::add_to_namespace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/add_to_namespace.hpp, строка 15 · prototype

```
BOOST_PYTHON_DECL void boost::python::objects::add_to_namespace(object const & name_space,char const * name,object const & attribute)
```

Комментарий исходника

```

A setattr that's "smart" about function overloading (and docstrings).
```

<a id="sym-1735525"></a>

## boost::python::objects::add_to_namespace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/add_to_namespace.hpp, строка 18 · prototype

```
BOOST_PYTHON_DECL void boost::python::objects::add_to_namespace(object const & name_space,char const * name,object const & attribute,char const * doc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735526"></a>

## boost::python::objects::add_doc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/add_to_namespace.hpp, строка 21 · prototype

```
BOOST_PYTHON_DECL object const & boost::python::objects::add_doc(object const & attribute,char const * doc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735527"></a>

## boost::python::objects::class_base::class_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/class.hpp, строка 20 · prototype

```
boost::python::objects::class_base::class_base(char const * name,std::size_t num_types,type_info const * const types,char const * doc=0)
```

Комментарий исходника

```
constructor
```

<a id="sym-1735528"></a>

## boost::python::objects::class_base::enable_pickling_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/class.hpp, строка 33 · prototype

```
void boost::python::objects::class_base::enable_pickling_(bool getstate_manages_dict)
```

Комментарий исходника

```
Implementation detail. Hiding this in the private section would
require use of template friend declarations.
```

<a id="sym-1735529"></a>

## boost::python::objects::class_base::add_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/class.hpp, строка 36 · prototype

```
void boost::python::objects::class_base::add_property(char const * name,object const & fget,char const * docstr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735530"></a>

## boost::python::objects::class_base::add_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/class.hpp, строка 38 · prototype

```
void boost::python::objects::class_base::add_property(char const * name,object const & fget,object const & fset,char const * docstr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735531"></a>

## boost::python::objects::class_base::add_static_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/class.hpp, строка 41 · prototype

```
void boost::python::objects::class_base::add_static_property(char const * name,object const & fget)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735532"></a>

## boost::python::objects::class_base::add_static_property

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/class.hpp, строка 42 · prototype

```
void boost::python::objects::class_base::add_static_property(char const * name,object const & fget,object const & fset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735533"></a>

## boost::python::objects::class_base::setattr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/class.hpp, строка 45 · prototype

```
void boost::python::objects::class_base::setattr(char const * name,object const &)
```

Комментарий исходника

```
Retrieve the underlying object
```

<a id="sym-1735534"></a>

## boost::python::objects::class_base::set_instance_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/class.hpp, строка 50 · prototype

```
void boost::python::objects::class_base::set_instance_size(std::size_t bytes)
```

Комментарий исходника

```
Set a special attribute in the class which tells Boost.Python
to allocate extra bytes for embedded C++ objects in Python
instances.
```

<a id="sym-1735535"></a>

## boost::python::objects::class_base::def_no_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/class.hpp, строка 54 · prototype

```
void boost::python::objects::class_base::def_no_init()
```

Комментарий исходника

```
Set an __init__ function which throws an appropriate exception
for abstract classes.
```

<a id="sym-1735536"></a>

## boost::python::objects::class_base::make_method_static

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/class.hpp, строка 58 · prototype

```
void boost::python::objects::class_base::make_method_static(const char * method_name)
```

Комментарий исходника

```
Effects:
setattr(self, staticmethod(getattr(self, method_name)))
```

<a id="sym-1735537"></a>

## boost::python::objects::registered_class_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/class_detail.hpp, строка 13 · prototype

```
BOOST_PYTHON_DECL type_handle boost::python::objects::registered_class_object(type_info id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735538"></a>

## boost::python::objects::class_metatype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/class_detail.hpp, строка 14 · prototype

```
BOOST_PYTHON_DECL type_handle boost::python::objects::class_metatype()
```

Реализация для этой записи пока не установлена.

<a id="sym-1735539"></a>

## boost::python::objects::class_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/class_detail.hpp, строка 15 · prototype

```
BOOST_PYTHON_DECL type_handle boost::python::objects::class_type()
```

Реализация для этой записи пока не установлена.

<a id="sym-1735540"></a>

## boost::python::objects::copy_class_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/class_metadata.hpp, строка 42 · prototype

```
BOOST_PYTHON_DECL void boost::python::objects::copy_class_object(type_info const & src,type_info const & dst)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735541"></a>

## boost::python::objects::register_base_of::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/class_metadata.hpp, строка 51 · function

```
void boost::python::objects::register_base_of::operator ()(Base *) const
```

AST · строки 51–63

```
53 Вызывает BOOST_MPL_ASSERT_NOT((boost::python::detail::is_same<Base,Derived>))
56 Вызывает register_dynamic_id<Base>()
59 Вызывает register_conversion<Derived,Base>(false)
62 Вызывает this->register_downcast((Base*)0, boost::python::detail::is_polymorphic<Base>())
```

<a id="sym-1735542"></a>

## boost::python::objects::register_base_of::register_downcast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/class_metadata.hpp, строка 66 · function

```
void boost::python::objects::register_base_of::register_downcast(void *,boost::python::detail::false_)
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-1735543"></a>

## boost::python::objects::register_base_of::register_downcast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/class_metadata.hpp, строка 69 · function

```
void boost::python::objects::register_base_of::register_downcast(Base *,boost::python::detail::true_)
```

AST · строки 69–72

```
71 Вызывает register_conversion<Base, Derived>(true)
```

<a id="sym-1735544"></a>

## boost::python::objects::register_shared_ptr_from_python_and_casts

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/class_metadata.hpp, строка 82 · function

```
void boost::python::objects::register_shared_ptr_from_python_and_casts(T *,Bases)
```

AST · строки 82–96

```
85 Вызывает python::detail::force_instantiate(converter::shared_ptr_from_python<T, boost::shared_ptr>())
86 Ветка препроцессора — #if !defined(BOOST_NO_CXX11_SMART_PTR)
87   Вызывает python::detail::force_instantiate(converter::shared_ptr_from_python<T, std::shared_ptr>())
94 Вызывает register_dynamic_id<T>()
95 Вызывает mpl::for_each(register_base_of<T>(), (Bases*)0, (boost::python::detail::add_pointer<mpl::_>*)0)
```

<a id="sym-1735545"></a>

## boost::python::objects::class_metadata::register_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/class_metadata.hpp, строка 202 · function

```
void boost::python::objects::class_metadata::register_()
```

AST · строки 202–205

```
204 Вызывает class_metadata::register_aux((T*)0)
```

<a id="sym-1735546"></a>

## boost::python::objects::class_metadata::register_aux

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/class_metadata.hpp, строка 209 · function

```
void boost::python::objects::class_metadata::register_aux(python::wrapper<T2> *)
```

AST · строки 209–213

```
211 Операция — typedef typename mpl::not_<boost::python::detail::is_same<T2,wrapped> >::type use_callback;
212 Вызывает class_metadata::register_aux2((T2*)0, use_callback())
```

<a id="sym-1735547"></a>

## boost::python::objects::class_metadata::register_aux

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/class_metadata.hpp, строка 215 · function

```
void boost::python::objects::class_metadata::register_aux(void *)
```

AST · строки 215–219

```
217 Операция — typedef typename is_base_and_derived<T,wrapped>::type use_callback;
218 Вызывает class_metadata::register_aux2((T*)0, use_callback())
```

<a id="sym-1735548"></a>

## boost::python::objects::class_metadata::register_aux2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/class_metadata.hpp, строка 222 · function

```
void boost::python::objects::class_metadata::register_aux2(T2 *,Callback)
```

AST · строки 222–231

```
224 Вызывает objects::register_shared_ptr_from_python_and_casts((T2*)0, bases())
225 Вызывает class_metadata::maybe_register_callback_class((T2*)0, Callback())
227 Вызывает class_metadata::maybe_register_class_to_python((T2*)0, is_noncopyable())
229 Вызывает class_metadata::maybe_register_pointer_to_python( (T2*)0, (use_value_holder*)0, (use_back_reference*)0)
```

<a id="sym-1735549"></a>

## boost::python::objects::class_metadata::maybe_register_pointer_to_python

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/class_metadata.hpp, строка 237 · function

```
void boost::python::objects::class_metadata::maybe_register_pointer_to_python(...)
```

AST · строки 237–237

```
237 Пустое тело функции.
```

<a id="sym-1735550"></a>

## boost::python::objects::class_metadata::maybe_register_pointer_to_python

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/class_metadata.hpp, строка 240 · function

```
void boost::python::objects::class_metadata::maybe_register_pointer_to_python(void *,void *,mpl::true_ *)
```

AST · строки 240–244

```
242 Вызывает objects::copy_class_object(python::type_id<T>(), python::type_id<back_reference<T const &> >())
243 Вызывает objects::copy_class_object(python::type_id<T>(), python::type_id<back_reference<T &> >())
```

<a id="sym-1735551"></a>

## boost::python::objects::class_metadata::maybe_register_pointer_to_python

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/class_metadata.hpp, строка 248 · function

```
void boost::python::objects::class_metadata::maybe_register_pointer_to_python(T2 *,mpl::false_ *,mpl::false_ *)
```

AST · строки 248–260

```
250 Вызывает python::detail::force_instantiate( objects::class_value_wrapper< held_type , make_ptr_instance<T2, pointer_holder<held_type, T2> > >() )
256 Ветка препроцессора — #ifndef BOOST_PYTHON_NO_PY_SIGNATURES
258   Вызывает objects::copy_class_object(python::type_id<T2>(), python::type_id<held_type>())
```

<a id="sym-1735552"></a>

## boost::python::objects::class_metadata::maybe_register_class_to_python

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/class_metadata.hpp, строка 264 · function

```
void boost::python::objects::class_metadata::maybe_register_class_to_python(void *,mpl::true_)
```

AST · строки 264–264

```
264 Пустое тело функции.
```

<a id="sym-1735553"></a>

## boost::python::objects::class_metadata::maybe_register_class_to_python

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/class_metadata.hpp, строка 268 · function

```
void boost::python::objects::class_metadata::maybe_register_class_to_python(T2 *,mpl::false_)
```

AST · строки 268–275

```
270 Вызывает python::detail::force_instantiate(class_cref_wrapper<T2, make_instance<T2, holder> >())
271 Ветка препроцессора — #ifndef BOOST_PYTHON_NO_PY_SIGNATURES
273   Вызывает objects::copy_class_object(python::type_id<T2>(), python::type_id<held_type>())
```

<a id="sym-1735554"></a>

## boost::python::objects::class_metadata::maybe_register_callback_class

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/class_metadata.hpp, строка 280 · function

```
void boost::python::objects::class_metadata::maybe_register_callback_class(void *,mpl::false_)
```

AST · строки 280–280

```
280 Пустое тело функции.
```

<a id="sym-1735555"></a>

## boost::python::objects::class_metadata::maybe_register_callback_class

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/class_metadata.hpp, строка 283 · function

```
void boost::python::objects::class_metadata::maybe_register_callback_class(T2 *,mpl::true_)
```

AST · строки 283–289

```
285 Вызывает objects::register_shared_ptr_from_python_and_casts( (wrapped*)0, mpl::single_view<T2>())
288 Вызывает objects::copy_class_object(python::type_id<T2>(), python::type_id<wrapped>())
```

<a id="sym-1735556"></a>

## boost::python::objects::class_cref_wrapper::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/class_wrapper.hpp, строка 27 · function

```
PyObject * boost::python::objects::class_cref_wrapper::convert(Src const & x)
```

AST · строки 27–30

```
29 Возвращает MakeInstance::execute(boost::ref(x))
```

<a id="sym-1735557"></a>

## boost::python::objects::class_cref_wrapper::get_pytype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/class_wrapper.hpp, строка 32 · function

```
PyTypeObject const * boost::python::objects::class_cref_wrapper::get_pytype()
```

AST · строки 32–32

```
32 Возвращает converter::registered_pytype_direct<Src>::get_pytype()
```

<a id="sym-1735558"></a>

## boost::python::objects::class_value_wrapper::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/class_wrapper.hpp, строка 40 · function

```
PyObject * boost::python::objects::class_value_wrapper::convert(Src x)
```

Возвращает результат MakeInstance::execute с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает MakeInstance::execute(x)
```

<a id="sym-1735559"></a>

## boost::python::objects::class_value_wrapper::get_pytype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/class_wrapper.hpp, строка 45 · function

```
PyTypeObject const * boost::python::objects::class_value_wrapper::get_pytype()
```

Возвращает результат MakeInstance::get_pytype без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает MakeInstance::get_pytype()
```

<a id="sym-1735560"></a>

## boost::python::objects::enum_base::enum_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/enum_base.hpp, строка 19 · prototype

```
boost::python::objects::enum_base::enum_base(char const * name,converter::to_python_function_t,converter::convertible_function,converter::constructor_function,type_info,const char * doc=0)
```

Вхождение вызова · строки 19–26

```
19 В теле другой функции вызывается enum_base( char const* name , converter::to_python_function_t , converter::convertible_function , converter::constructor_function , type_info , const char *doc = 0 ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1735561"></a>

## boost::python::objects::enum_base::add_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/enum_base.hpp, строка 28 · prototype

```
void boost::python::objects::enum_base::add_value(char const * name,long value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735562"></a>

## boost::python::objects::enum_base::export_values

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/enum_base.hpp, строка 29 · prototype

```
void boost::python::objects::enum_base::export_values()
```

Реализация для этой записи пока не установлена.

<a id="sym-1735563"></a>

## boost::python::objects::enum_base::to_python

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/enum_base.hpp, строка 31 · prototype

```
PyObject * boost::python::objects::enum_base::to_python(PyTypeObject * type,long x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735564"></a>

## boost::python::objects::find_instance_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/find_instance.hpp, строка 17 · prototype

```
BOOST_PYTHON_DECL void * boost::python::objects::find_instance_impl(PyObject *,type_info,bool null_shared_ptr_only=false)
```

Комментарий исходника

```
Given a type_id, find the instance data which corresponds to it, or
return 0 in case no such type is held.  If null_shared_ptr_only is
true and the type being sought is a shared_ptr, only find an
instance if it turns out to be NULL.  Needed for shared_ptr rvalue
from_python support.
```

<a id="sym-1735565"></a>

## boost::python::objects::reference_to_value::reference_to_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/forward.hpp, строка 26 · function

```
boost::python::objects::reference_to_value::reference_to_value(reference x)
```

AST · строки 26–26

```
26 Инициализирует — : m_value(x)
26 Пустое тело функции.
```

<a id="sym-1735566"></a>

## boost::python::objects::reference_to_value::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/forward.hpp, строка 27 · function

```
reference boost::python::objects::reference_to_value::get() const
```

AST · строки 27–27

```
27 Возвращает m_value
```

<a id="sym-1735567"></a>

## boost::python::objects::do_unforward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/forward.hpp, строка 74 · function

```
reference_to_value<T>::reference boost::python::objects::do_unforward(reference_to_value<T> const & x,int)
```

Возвращает результат x.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает x.get()
```

<a id="sym-1735568"></a>

## boost::python::objects::do_unforward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/forward.hpp, строка 81 · function

```
reference_wrapper<T>::type & boost::python::objects::do_unforward(reference_wrapper<T> const & x,int)
```

Возвращает результат x.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает x.get()
```

<a id="sym-1735569"></a>

## boost::python::objects::do_unforward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/forward.hpp, строка 87 · function

```
T const & boost::python::objects::do_unforward(T const & x,...)
```

Границы Ctags · строки 87–90

```
89 Возвращает x
```

<a id="sym-1735570"></a>

## boost::python::objects::function::function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/function.hpp, строка 20 · prototype

```
boost::python::objects::function::function(py_function const &,python::detail::keyword const * names_and_defaults,unsigned num_keywords)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735571"></a>

## boost::python::objects::function::~function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/function.hpp, строка 25 · prototype

```
boost::python::objects::function::~function()
```

Реализация для этой записи пока не установлена.

<a id="sym-1735572"></a>

## boost::python::objects::function::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/function.hpp, строка 27 · prototype

```
PyObject * boost::python::objects::function::call(PyObject *,PyObject *) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735573"></a>

## boost::python::objects::function::add_to_namespace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/function.hpp, строка 32 · prototype

```
void boost::python::objects::function::add_to_namespace(object const & name_space,char const * name,object const & attribute)
```

Комментарий исходника

```
Add an attribute to the name_space with the given name. If it is
a function object (this class), and an existing function is
already there, add it as an overload.
```

<a id="sym-1735574"></a>

## boost::python::objects::function::add_to_namespace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/function.hpp, строка 35 · prototype

```
void boost::python::objects::function::add_to_namespace(object const & name_space,char const * name,object const & attribute,char const * doc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735575"></a>

## boost::python::objects::function::add_doc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/function.hpp, строка 38 · prototype

```
object const & boost::python::objects::function::add_doc(object const & attribute,char const * doc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735576"></a>

## boost::python::objects::function::doc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/function.hpp, строка 40 · prototype

```
object const & boost::python::objects::function::doc() const
```

[Разбор связанной реализации](symbols-1736.md#sym-1735585)

<a id="sym-1735577"></a>

## boost::python::objects::function::doc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/function.hpp, строка 41 · prototype

```
void boost::python::objects::function::doc(object const & x)
```

[Разбор связанной реализации](symbols-1736.md#sym-1735586)

<a id="sym-1735578"></a>

## boost::python::objects::function::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/function.hpp, строка 43 · prototype

```
object const & boost::python::objects::function::name() const
```

[Разбор связанной реализации](symbols-1736.md#sym-1735587)

<a id="sym-1735579"></a>

## boost::python::objects::function::get_namespace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/function.hpp, строка 45 · function

```
object const & boost::python::objects::function::get_namespace() const
```

Границы Ctags · строки 45–45

```
45 Возвращает m_namespace
```

<a id="sym-1735580"></a>

## boost::python::objects::function::get_module

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/function.hpp, строка 47 · function

```
object const & boost::python::objects::function::get_module() const
```

Границы Ctags · строки 47–47

```
47 Возвращает m_module
```

<a id="sym-1735581"></a>

## boost::python::objects::function::signature

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/function.hpp, строка 50 · prototype

```
object boost::python::objects::function::signature(bool show_return_type=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735582"></a>

## boost::python::objects::function::signatures

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/function.hpp, строка 51 · prototype

```
object boost::python::objects::function::signatures(bool show_return_type=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735583"></a>

## boost::python::objects::function::argument_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/function.hpp, строка 52 · prototype

```
void boost::python::objects::function::argument_error(PyObject * args,PyObject * keywords) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735584"></a>

## boost::python::objects::function::add_overload

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/function.hpp, строка 53 · prototype

```
void boost::python::objects::function::add_overload(handle<function> const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735585"></a>

## boost::python::objects::function::doc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/function.hpp, строка 70 · function

```
object const & boost::python::objects::function::doc() const
```

Границы Ctags · строки 70–73

```
72 Возвращает this->m_doc
```

<a id="sym-1735586"></a>

## boost::python::objects::function::doc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/function.hpp, строка 75 · function

```
void boost::python::objects::function::doc(object const & x)
```

Выполняет присваивание this->m_doc из x. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 75–78

```
77 Записывает в this->m_doc значение x
```

<a id="sym-1735587"></a>

## boost::python::objects::function::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/function.hpp, строка 80 · function

```
object const & boost::python::objects::function::name() const
```

Границы Ctags · строки 80–83

```
82 Возвращает this->m_name
```

<a id="sym-1735588"></a>

## boost::python::objects::function_doc_signature_generator::py_type_str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/function_doc_signature.hpp, строка 21 · prototype

```
str boost::python::objects::function_doc_signature_generator::py_type_str(const python::detail::signature_element & s,const object & current_module_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735589"></a>

## boost::python::objects::function_doc_signature_generator::arity_cmp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/function_doc_signature.hpp, строка 22 · prototype

```
bool boost::python::objects::function_doc_signature_generator::arity_cmp(function const * f1,function const * f2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735590"></a>

## boost::python::objects::function_doc_signature_generator::are_seq_overloads

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/function_doc_signature.hpp, строка 23 · prototype

```
bool boost::python::objects::function_doc_signature_generator::are_seq_overloads(function const * f1,function const * f2,bool check_docs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735591"></a>

## boost::python::objects::function_doc_signature_generator::flatten

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/function_doc_signature.hpp, строка 24 · prototype

```
std::vector<function const * > boost::python::objects::function_doc_signature_generator::flatten(function const * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735592"></a>

## boost::python::objects::function_doc_signature_generator::split_seq_overloads

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/function_doc_signature.hpp, строка 25 · prototype

```
std::vector<function const * > boost::python::objects::function_doc_signature_generator::split_seq_overloads(const std::vector<function const * > & funcs,bool split_on_doc_change)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735593"></a>

## boost::python::objects::function_doc_signature_generator::raw_function_pretty_signature

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/function_doc_signature.hpp, строка 26 · prototype

```
str boost::python::objects::function_doc_signature_generator::raw_function_pretty_signature(function const * f,size_t n_overloads,bool cpp_types=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735594"></a>

## boost::python::objects::function_doc_signature_generator::parameter_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/function_doc_signature.hpp, строка 27 · prototype

```
str boost::python::objects::function_doc_signature_generator::parameter_string(py_function const & f,size_t n,object arg_names,const object & module_name,bool cpp_types)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735595"></a>

## boost::python::objects::function_doc_signature_generator::pretty_signature

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/function_doc_signature.hpp, строка 28 · prototype

```
str boost::python::objects::function_doc_signature_generator::pretty_signature(function const * f,size_t n_overloads,bool cpp_types=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735596"></a>

## boost::python::objects::function_doc_signature_generator::function_doc_signatures

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/function_doc_signature.hpp, строка 31 · prototype

```
list boost::python::objects::function_doc_signature_generator::function_doc_signatures(function const * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735597"></a>

## boost::python::objects::function_handle_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/function_handle.hpp, строка 15 · prototype

```
BOOST_PYTHON_DECL handle<> boost::python::objects::function_handle_impl(py_function const & f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735598"></a>

## boost::python::objects::function_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/function_handle.hpp, строка 21 · function

```
handle<> boost::python::objects::function_handle(F const & f,Signature)
```

AST · строки 21–32

```
23 Операция — enum { n_arguments = mpl::size<Signature>::value - 1 }
25 Возвращает objects::function_handle_impl( python::detail::caller< F,default_call_policies,Signature >( f, default_call_policies() ) )
```

<a id="sym-1735599"></a>

## boost::python::objects::make_function_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/function_handle.hpp, строка 37 · function

```
handle<> boost::python::objects::make_function_handle(F f)
```

AST · строки 37–40

```
39 Возвращает objects::function_handle(f, python::detail::get_signature(f))
```

<a id="sym-1735600"></a>

## boost::python::objects::function_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/function_object.hpp, строка 17 · prototype

```
BOOST_PYTHON_DECL api::object boost::python::objects::function_object(py_function const & f,python::detail::keyword_range const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735601"></a>

## boost::python::objects::function_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/function_object.hpp, строка 21 · prototype

```
BOOST_PYTHON_DECL api::object boost::python::objects::function_object(py_function const & f,python::detail::keyword_range const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735602"></a>

## boost::python::objects::function_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/function_object.hpp, строка 25 · prototype

```
BOOST_PYTHON_DECL api::object boost::python::objects::function_object(py_function const & f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735603"></a>

## boost::python::objects::add_to_namespace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/function_object.hpp, строка 31 · prototype

```
BOOST_PYTHON_DECL void boost::python::objects::add_to_namespace(object const & name_space,char const * name,object const & attribute)
```

Комментарий исходника

```
Add an attribute to the name_space with the given name. If it is
a Boost.Python function object
(boost/python/object/function.hpp), and an existing function is
already there, add it as an overload.
```

<a id="sym-1735604"></a>

## boost::python::objects::add_to_namespace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/function_object.hpp, строка 34 · prototype

```
BOOST_PYTHON_DECL void boost::python::objects::add_to_namespace(object const & name_space,char const * name,object const & attribute,char const * doc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735605"></a>

## boost::python::objects::register_dynamic_id_aux

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/inheritance.hpp, строка 23 · prototype

```
BOOST_PYTHON_DECL void boost::python::objects::register_dynamic_id_aux(class_id static_id,dynamic_id_function get_dynamic_id)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1736.md#sym-1735609)

<a id="sym-1735606"></a>

## boost::python::objects::add_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/inheritance.hpp, строка 26 · prototype

```
BOOST_PYTHON_DECL void boost::python::objects::add_cast(class_id src_t,class_id dst_t,void * (* cast)(void *),bool is_downcast)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735607"></a>

## boost::python::objects::polymorphic_id_generator::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/inheritance.hpp, строка 39 · function

```
dynamic_id_t boost::python::objects::polymorphic_id_generator::execute(void * p_)
```

AST · строки 39–43

```
41 Объявляет — T* p = static_cast<T*>(p_);
42 Возвращает std::make_pair(dynamic_cast<void*>(p), class_id(typeid(*p)))
```

<a id="sym-1735608"></a>

## boost::python::objects::non_polymorphic_id_generator::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/inheritance.hpp, строка 50 · function

```
dynamic_id_t boost::python::objects::non_polymorphic_id_generator::execute(void * p_)
```

AST · строки 50–53

```
52 Возвращает std::make_pair(p_, python::type_id<T>())
```

<a id="sym-1735609"></a>

## boost::python::objects::register_dynamic_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/inheritance.hpp, строка 69 · function

```
void boost::python::objects::register_dynamic_id(T * =0)
```

Границы Ctags · строки 69–74

```
71 Операция — typedef typename dynamic_id_generator<T>::type generator;
72 Вызывает register_dynamic_id_aux( python::type_id<T>(), &generator::execute)
```

<a id="sym-1735610"></a>

## boost::python::objects::dynamic_cast_generator::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/inheritance.hpp, строка 85 · function

```
void * boost::python::objects::dynamic_cast_generator::execute(void * source)
```

AST · строки 85–89

```
87 Возвращает dynamic_cast<Target*>( static_cast<Source*>(source))
```

<a id="sym-1735611"></a>

## boost::python::objects::implicit_cast_generator::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/inheritance.hpp, строка 96 · function

```
void * boost::python::objects::implicit_cast_generator::execute(void * source)
```

AST · строки 96–100

```
98 Объявляет — Target* result = static_cast<Source*>(source);
99 Возвращает result
```

<a id="sym-1735612"></a>

## boost::python::objects::find_static_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/inheritance_query.hpp, строка 12 · prototype

```
BOOST_PYTHON_DECL void * boost::python::objects::find_static_type(void * p,type_info src,type_info dst)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735613"></a>

## boost::python::objects::find_dynamic_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/inheritance_query.hpp, строка 13 · prototype

```
BOOST_PYTHON_DECL void * boost::python::objects::find_dynamic_type(void * p,type_info src,type_info dst)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735614"></a>

## boost::python::objects::additional_instance_size::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/instance.hpp, строка 44 · prototype

```
boost::python::objects::additional_instance_size::BOOST_STATIC_CONSTANT(std::size_t,value=sizeof (instance_data)-BOOST_PYTHON_OFFSETOF (instance_char,storage)+boost::python::detail::alignment_of<Data>::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1735615"></a>

## boost::python::objects::iterator_range::iterator_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/iterator.hpp, строка 43 · prototype

```
boost::python::objects::iterator_range::iterator_range(object sequence,Iterator start,Iterator finish)
```

[Разбор связанной реализации](symbols-1736.md#sym-1735623)

<a id="sym-1735616"></a>

## boost::python::objects::iterator_range::next::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/iterator.hpp, строка 58 · function

```
result_type boost::python::objects::iterator_range::next::operator ()(iterator_range<NextPolicies,Iterator> & self)
```

AST · строки 58–63

```
60 Если (self.m_start == self.m_finish)
61   Вызывает stop_iteration_error()
62 Возвращает *self.m_start++
```

<a id="sym-1735617"></a>

## boost::python::objects::detail::demand_iterator_class

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/iterator.hpp, строка 84 · function

```
object boost::python::objects::detail::demand_iterator_class(char const * name,Iterator * =0,NextPolicies const & policies=NextPolicies ())
```

AST с фрагментами · строки 84–111

```
86 Операция — typedef iterator_range<NextPolicies,Iterator> range_;
89 Объявляет — handle<> class_obj( objects::registered_class_object(python::type_id<range_>()));
92 Если (class_obj.get() != 0)
93   Возвращает object(class_obj)
95 Операция — typedef typename range_::next_fn next_fn;
96 Операция — typedef typename next_fn::result_type result_type;
98 Возвращает class_<range_>(name, no_init) .def("__iter__", identity_function()) .def( #if PY_VERSION_HEX >= 0x03000000 "__next__" #else "next" #endif , make_function( next_fn() , policies , mpl::vector2<result_type,range_&>() ))
```

<a id="sym-1735618"></a>

## boost::python::objects::detail::py_iter_::py_iter_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/iterator.hpp, строка 123 · function

```
boost::python::objects::detail::py_iter_::py_iter_(Accessor1 const & get_start,Accessor2 const & get_finish)
```

AST · строки 123–126

```
124 Инициализирует — : m_get_start(get_start) , m_get_finish(get_finish)
126 Пустое тело функции.
```

<a id="sym-1735619"></a>

## boost::python::objects::detail::py_iter_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/iterator.hpp, строка 133 · function

```
iterator_range<NextPolicies,Iterator> boost::python::objects::detail::py_iter_::operator ()(back_reference<Target &> x) const
```

AST · строки 133–143

```
136 Вызывает detail::demand_iterator_class("iterator", (Iterator*)0, NextPolicies())
138 Возвращает iterator_range<NextPolicies,Iterator>( x.source() , m_get_start(x.get()) , m_get_finish(x.get()) )
```

<a id="sym-1735620"></a>

## boost::python::objects::detail::make_iterator_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/iterator.hpp, строка 150 · function

```
object boost::python::objects::detail::make_iterator_function(Accessor1 const & get_start,Accessor2 const & get_finish,NextPolicies const &,Iterator const & (*)(),boost::type<Target> *,int)
```

AST · строки 150–164

```
159 Возвращает make_function( py_iter_<Target,Iterator,Accessor1,Accessor2,NextPolicies>(get_start, get_finish) , default_call_policies() , mpl::vector2<iterator_range<NextPolicies,Iterator>, back_reference<Target&> >() )
```

<a id="sym-1735621"></a>

## boost::python::objects::detail::make_iterator_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/iterator.hpp, строка 167 · function

```
object boost::python::objects::detail::make_iterator_function(Accessor1 const & get_start,Accessor2 const & get_finish,NextPolicies const & next_policies,Iterator & (*)(),boost::type<Target> *,...)
```

AST · строки 167–183

```
175 Возвращает make_iterator_function( get_start , get_finish , next_policies , (Iterator const&(*)())0 , (boost::type<Target>*)0 , 0 )
```

<a id="sym-1735622"></a>

## boost::python::objects::make_iterator_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/iterator.hpp, строка 194 · function

```
object boost::python::objects::make_iterator_function(Accessor1 const & get_start,Accessor2 const & get_finish,NextPolicies const & next_policies,boost::type<Target> * =0)
```

AST · строки 194–213

```
201 Операция — typedef typename Accessor1::result_type iterator;
202 Операция — typedef typename boost::python::detail::add_const<iterator>::type iterator_const;
203 Операция — typedef typename boost::python::detail::add_lvalue_reference<iterator_const>::type iterator_cref;
205 Возвращает detail::make_iterator_function( get_start , get_finish , next_policies , (iterator_cref(*)())0 , (boost::type<Target>*)0 , 0 )
```

<a id="sym-1735623"></a>

## boost::python::objects::iterator_range::iterator_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/iterator.hpp, строка 219 · function

```
boost::python::objects::iterator_range::iterator_range(object sequence,Iterator start,Iterator finish)
```

AST · строки 219–223

```
221 Инициализирует — : m_sequence(sequence), m_start(start), m_finish(finish)
222 Пустое тело функции.
```

<a id="sym-1735624"></a>

## boost::python::objects::identity_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/iterator_core.hpp, строка 12 · prototype

```
BOOST_PYTHON_DECL object const & boost::python::objects::identity_function()
```

Реализация для этой записи пока не установлена.

<a id="sym-1735625"></a>

## boost::python::objects::stop_iteration_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/iterator_core.hpp, строка 13 · prototype

```
BOOST_PYTHON_DECL void boost::python::objects::stop_iteration_error()
```

Реализация для этой записи пока не установлена.

<a id="sym-1735626"></a>

## boost::python::objects::make_nurse_and_patient

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/life_support.hpp, строка 11 · prototype

```
BOOST_PYTHON_DECL PyObject * boost::python::objects::make_nurse_and_patient(PyObject * nurse,PyObject * patient)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735627"></a>

## make_holder::apply::Holder::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/make_holder.hpp, строка 100 · prototype

```
make_holder::apply::Holder::deallocate(p,memory)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735628"></a>

## boost::python::objects::make_instance_impl::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/make_instance.hpp, строка 25 · function

```
PyObject * boost::python::objects::make_instance_impl::execute(Arg & x)
```

AST · строки 25–59

```
27 Вызывает BOOST_MPL_ASSERT((mpl::or_<boost::python::detail::is_class<T>, boost::python::detail::is_union<T> >))
30 Объявляет — PyTypeObject* type = Derived::get_class_object(x);
32 Если (type == 0)
33   Возвращает python::detail::none()
35 Объявляет — PyObject* raw_result = type->tp_alloc( type, objects::additional_instance_size<Holder>::value);
38 Если (raw_result != 0)
40   Объявляет — python::detail::decref_guard protect(raw_result);
42   Объявляет — instance_t* instance = (instance_t*)raw_result;
46   Объявляет — Holder *holder =Derived::construct(instance->storage.bytes, (PyObject*)instance, x);
47   Вызывает holder->install(raw_result)
51   Объявляет — const size_t offset = reinterpret_cast<size_t>(holder) - reinterpret_cast<size_t>(instance->storage.bytes) + offsetof(instance_t, storage);
53   Вызывает Py_SET_SIZE(instance, offset)
56   Вызывает protect.cancel()
58 Возвращает raw_result
```

<a id="sym-1735629"></a>

## boost::python::objects::make_instance::get_class_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/make_instance.hpp, строка 68 · function

```
PyTypeObject * boost::python::objects::make_instance::get_class_object(U &)
```

AST · строки 68–71

```
70 Возвращает converter::registered<T>::converters.get_class_object()
```

<a id="sym-1735630"></a>

## boost::python::objects::make_instance::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/make_instance.hpp, строка 73 · function

```
Holder * boost::python::objects::make_instance::construct(void * storage,PyObject * instance,reference_wrapper<T const> x)
```

AST · строки 73–79

```
75 Объявляет — size_t allocated = objects::additional_instance_size<Holder>::value;
76 Объявляет — void* aligned_storage = ::boost::alignment::align(boost::python::detail::alignment_of<Holder>::value, sizeof(Holder), storage, allocated);
78 Возвращает new (aligned_storage) Holder(instance, x)
```

<a id="sym-1735631"></a>

## boost::python::objects::make_ptr_instance::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/make_ptr_instance.hpp, строка 22 · function

```
Holder * boost::python::objects::make_ptr_instance::construct(void * storage,PyObject *,Arg & x)
```

AST · строки 22–29

```
24 Ветка препроцессора — #if defined(BOOST_NO_CXX11_SMART_PTR)
25   Возвращает new (storage) Holder(x)
26   Ветка препроцессора — #else
27     Возвращает new (storage) Holder(std::move(x))
```

<a id="sym-1735632"></a>

## boost::python::objects::make_ptr_instance::get_class_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/make_ptr_instance.hpp, строка 32 · function

```
PyTypeObject * boost::python::objects::make_ptr_instance::get_class_object(Ptr const & x)
```

AST · строки 32–35

```
34 Возвращает get_class_object_impl(get_pointer(x))
```

<a id="sym-1735633"></a>

## boost::python::objects::make_ptr_instance::get_pytype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/make_ptr_instance.hpp, строка 37 · function

```
PyTypeObject const * boost::python::objects::make_ptr_instance::get_pytype()
```

AST · строки 37–40

```
39 Возвращает converter::registered<T>::converters.get_class_object()
```

<a id="sym-1735634"></a>

## boost::python::objects::make_ptr_instance::get_class_object_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/make_ptr_instance.hpp, строка 44 · function

```
PyTypeObject * boost::python::objects::make_ptr_instance::get_class_object_impl(U const volatile * p)
```

AST с фрагментами · строки 44–55

```
46 Если (p == 0)
47   Возвращает 0
49 Объявляет — PyTypeObject* derived = get_derived_class_object( BOOST_DEDUCED_TYPENAME boost::python::detail::is_polymorphic<U>::type(), p);
52 Если (derived)
53   Возвращает derived
54 Возвращает converter::registered<T>::converters.get_class_object()
```

<a id="sym-1735635"></a>

## boost::python::objects::make_ptr_instance::get_derived_class_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/make_ptr_instance.hpp, строка 58 · function

```
PyTypeObject * boost::python::objects::make_ptr_instance::get_derived_class_object(boost::python::detail::true_,U const volatile * x)
```

AST · строки 58–64

```
60 Объявляет — converter::registration const* r = converter::registry::query( type_info(typeid(*x)) );
63 Возвращает r ? r->m_class_object : 0
```

<a id="sym-1735636"></a>

## boost::python::objects::make_ptr_instance::get_derived_class_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/make_ptr_instance.hpp, строка 67 · function

```
PyTypeObject * boost::python::objects::make_ptr_instance::get_derived_class_object(boost::python::detail::false_,U *)
```

AST · строки 67–70

```
69 Возвращает 0
```

<a id="sym-1735637"></a>

## boost::python::make_instance_reduce_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/pickle_support.hpp, строка 19 · prototype

```
BOOST_PYTHON_DECL object const & boost::python::make_instance_reduce_function()
```

Реализация для этой записи пока не установлена.

<a id="sym-1735638"></a>

## boost::python::error_messages::must_be_derived_from_pickle_suite

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/pickle_support.hpp, строка 28 · function

```
void boost::python::error_messages::must_be_derived_from_pickle_suite(pickle_suite const &)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-1735639"></a>

## boost::python::pickle_suite::getinitargs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/pickle_support.hpp, строка 39 · function

```
inaccessible * boost::python::pickle_suite::getinitargs()
```

AST · строки 39–39

```
39 Возвращает 0
```

<a id="sym-1735640"></a>

## boost::python::pickle_suite::getstate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/pickle_support.hpp, строка 40 · function

```
inaccessible * boost::python::pickle_suite::getstate()
```

AST · строки 40–40

```
40 Возвращает 0
```

<a id="sym-1735641"></a>

## boost::python::pickle_suite::setstate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/pickle_support.hpp, строка 41 · function

```
inaccessible * boost::python::pickle_suite::setstate()
```

AST · строки 41–41

```
41 Возвращает 0
```

<a id="sym-1735642"></a>

## boost::python::pickle_suite::getstate_manages_dict

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/pickle_support.hpp, строка 42 · function

```
bool boost::python::pickle_suite::getstate_manages_dict()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 42–42

```
42 Возвращает false
```

<a id="sym-1735643"></a>

## boost::python::detail::pickle_suite_registration::register_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/pickle_support.hpp, строка 54 · function

```
void boost::python::detail::pickle_suite_registration::register_(Class_ & cl,tuple (* getinitargs_fn)(Tgetinitargs),inaccessible * (*)(),inaccessible * (*)(),bool)
```

AST · строки 54–63

```
61 Вызывает cl.enable_pickling_(false)
62 Вызывает cl.def("__getinitargs__", getinitargs_fn)
```

<a id="sym-1735644"></a>

## boost::python::detail::pickle_suite_registration::register_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/pickle_support.hpp, строка 70 · function

```
void boost::python::detail::pickle_suite_registration::register_(Class_ & cl,inaccessible * (*)(),Rgetstate (* getstate_fn)(Tgetstate),void (* setstate_fn)(Tsetstate,Ttuple),bool getstate_manages_dict)
```

AST · строки 70–80

```
77 Вызывает cl.enable_pickling_(getstate_manages_dict)
78 Вызывает cl.def("__getstate__", getstate_fn)
79 Вызывает cl.def("__setstate__", setstate_fn)
```

<a id="sym-1735645"></a>

## boost::python::detail::pickle_suite_registration::register_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/pickle_support.hpp, строка 88 · function

```
void boost::python::detail::pickle_suite_registration::register_(Class_ & cl,tuple (* getinitargs_fn)(Tgetinitargs),Rgetstate (* getstate_fn)(Tgetstate),void (* setstate_fn)(Tsetstate,Ttuple),bool getstate_manages_dict)
```

AST · строки 88–99

```
95 Вызывает cl.enable_pickling_(getstate_manages_dict)
96 Вызывает cl.def("__getinitargs__", getinitargs_fn)
97 Вызывает cl.def("__getstate__", getstate_fn)
98 Вызывает cl.def("__setstate__", setstate_fn)
```

<a id="sym-1735646"></a>

## boost::python::detail::pickle_suite_registration::register_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/pickle_support.hpp, строка 104 · function

```
void boost::python::detail::pickle_suite_registration::register_(Class_ &,...)
```

AST с фрагментами · строки 104–111

```
108 Операция — typedef typename error_messages::missing_pickle_suite_function_or_incorrect_signature< Class_>::error_type error_type BOOST_ATTRIBUTE_UNUSED;
```

<a id="sym-1735647"></a>

## boost::python::objects::pointer_holder::pointer_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/pointer_holder.hpp, строка 55 · prototype

```
boost::python::objects::pointer_holder::pointer_holder(Pointer)
```

[Разбор связанной реализации](symbols-1736.md#sym-1735653)

<a id="sym-1735648"></a>

## boost::python::objects::pointer_holder::holds

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/pointer_holder.hpp, строка 65 · prototype

```
void * boost::python::objects::pointer_holder::holds(type_info,bool null_ptr_only)
```

[Разбор связанной реализации](symbols-1736.md#sym-1735655)

<a id="sym-1735649"></a>

## boost::python::objects::pointer_holder::holds_wrapped

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/pointer_holder.hpp, строка 68 · function

```
void * boost::python::objects::pointer_holder::holds_wrapped(type_info dst_t,wrapper<T> *,T * p)
```

AST · строки 68–71

```
70 Возвращает python::type_id<T>() == dst_t ? p : 0
```

<a id="sym-1735650"></a>

## boost::python::objects::pointer_holder::holds_wrapped

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/pointer_holder.hpp, строка 73 · function

```
void * boost::python::objects::pointer_holder::holds_wrapped(type_info,...)
```

AST · строки 73–76

```
75 Возвращает 0
```

<a id="sym-1735651"></a>

## boost::python::objects::pointer_holder_back_reference::pointer_holder_back_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/pointer_holder.hpp, строка 92 · prototype

```
boost::python::objects::pointer_holder_back_reference::pointer_holder_back_reference(Pointer)
```

[Разбор связанной реализации](symbols-1736.md#sym-1735654)

Комментарий исходника

```
Not sure about this one -- can it work? The source object
undoubtedly does not carry the correct back reference pointer.
```

<a id="sym-1735652"></a>

## boost::python::objects::pointer_holder_back_reference::holds

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/pointer_holder.hpp, строка 99 · prototype

```
void * boost::python::objects::pointer_holder_back_reference::holds(type_info,bool null_ptr_only)
```

[Разбор связанной реализации](symbols-1736.md#sym-1735656)

<a id="sym-1735653"></a>

## boost::python::objects::pointer_holder::pointer_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/pointer_holder.hpp, строка 108 · function

```
boost::python::objects::pointer_holder::pointer_holder(Pointer p)
```

Границы Ctags · строки 108–115

```
114 Пустое тело функции.
```

<a id="sym-1735654"></a>

## boost::python::objects::pointer_holder_back_reference::pointer_holder_back_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/pointer_holder.hpp, строка 118 · function

```
boost::python::objects::pointer_holder_back_reference::pointer_holder_back_reference(Pointer p)
```

Границы Ctags · строки 118–125

```
124 Пустое тело функции.
```

<a id="sym-1735655"></a>

## boost::python::objects::pointer_holder::holds

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/pointer_holder.hpp, строка 128 · function

```
void * boost::python::objects::pointer_holder::holds(type_info dst_t,bool null_ptr_only)
```

AST с фрагментами · строки 128–154

```
130 Операция — typedef typename boost::python::detail::remove_const< Value >::type non_const_value;
132 Если (dst_t == python::type_id<Pointer>() && !(null_ptr_only && get_pointer(this->m_p)) )
135   Возвращает &this->m_p
137 Операция — Value* p0
138 Ветка препроцессора — # if BOOST_WORKAROUND(__SUNPRO_CC, BOOST_TESTED_AT(0x590))
139   Фрагмент с неоднозначным синтаксисом — = static_cast<Value*>( get_pointer(this->m_p) ) # else = get_pointer(this->m_p)
143 Операция — ;
144 Объявляет — non_const_value* p = const_cast<non_const_value*>( p0 );
146 Если (p == 0)
147   Возвращает 0
149 Если (void* wrapped = holds_wrapped(dst_t, p, p))
150   Возвращает wrapped
152 Объявляет — type_info src_t = python::type_id<non_const_value>();
153 Возвращает src_t == dst_t ? p : find_dynamic_type(p, src_t, dst_t)
```

<a id="sym-1735656"></a>

## boost::python::objects::pointer_holder_back_reference::holds

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/pointer_holder.hpp, строка 157 · function

```
void * boost::python::objects::pointer_holder_back_reference::holds(type_info dst_t,bool null_ptr_only)
```

AST · строки 157–174

```
159 Если (dst_t == python::type_id<Pointer>() && !(null_ptr_only && get_pointer(this->m_p)) )
162   Возвращает &this->m_p
164 Если (!get_pointer(this->m_p))
165   Возвращает 0
167 Объявляет — Value* p = get_pointer(m_p);
169 Если (dst_t == python::type_id<held_type>())
170   Возвращает p
172 Объявляет — type_info src_t = python::type_id<Value>();
173 Возвращает src_t == dst_t ? p : find_dynamic_type(p, src_t, dst_t)
```

<a id="sym-1735657"></a>

## boost::python::objects::py_function_impl_base::~py_function_impl_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/py_function.hpp, строка 22 · prototype

```
boost::python::objects::py_function_impl_base::~py_function_impl_base()
```

Реализация для этой записи пока не установлена.

<a id="sym-1735658"></a>

## boost::python::objects::py_function_impl_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/py_function.hpp, строка 23 · prototype

```
PyObject * boost::python::objects::py_function_impl_base::operator ()(PyObject *,PyObject *)
```

Явное объявление · строки 23–23

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-1735659"></a>

## boost::python::objects::py_function_impl_base::min_arity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/py_function.hpp, строка 24 · prototype

```
unsigned boost::python::objects::py_function_impl_base::min_arity() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1735660"></a>

## boost::python::objects::py_function_impl_base::max_arity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/py_function.hpp, строка 25 · prototype

```
unsigned boost::python::objects::py_function_impl_base::max_arity() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735661"></a>

## boost::python::objects::py_function_impl_base::signature

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/py_function.hpp, строка 26 · prototype

```
python::detail::py_func_sig_info boost::python::objects::py_function_impl_base::signature() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1735662"></a>

## boost::python::objects::caller_py_function_impl::caller_py_function_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/py_function.hpp, строка 32 · function

```
boost::python::objects::caller_py_function_impl::caller_py_function_impl(Caller const & caller)
```

AST · строки 32–34

```
33 Инициализирует — : m_caller(caller)
34 Пустое тело функции.
```

<a id="sym-1735663"></a>

## boost::python::objects::caller_py_function_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/py_function.hpp, строка 36 · function

```
PyObject * boost::python::objects::caller_py_function_impl::operator ()(PyObject * args,PyObject * kw)
```

Возвращает результат m_caller с аргументами args, kw. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает m_caller(args, kw)
```

<a id="sym-1735664"></a>

## boost::python::objects::caller_py_function_impl::min_arity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/py_function.hpp, строка 41 · function

```
unsigned boost::python::objects::caller_py_function_impl::min_arity() const
```

Возвращает результат m_caller.min_arity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает m_caller.min_arity()
```

<a id="sym-1735665"></a>

## boost::python::objects::caller_py_function_impl::signature

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/py_function.hpp, строка 46 · function

```
python::detail::py_func_sig_info boost::python::objects::caller_py_function_impl::signature() const
```

Возвращает результат m_caller.signature без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает m_caller.signature()
```

<a id="sym-1735666"></a>

## boost::python::objects::signature_py_function_impl::signature_py_function_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/py_function.hpp, строка 58 · function

```
boost::python::objects::signature_py_function_impl::signature_py_function_impl(Caller const & caller)
```

AST · строки 58–60

```
59 Инициализирует — : m_caller(caller)
60 Пустое тело функции.
```

<a id="sym-1735667"></a>

## boost::python::objects::signature_py_function_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/py_function.hpp, строка 62 · function

```
PyObject * boost::python::objects::signature_py_function_impl::operator ()(PyObject * args,PyObject * kw)
```

Возвращает результат m_caller с аргументами args, kw. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает m_caller(args, kw)
```

<a id="sym-1735668"></a>

## boost::python::objects::signature_py_function_impl::min_arity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/py_function.hpp, строка 67 · function

```
unsigned boost::python::objects::signature_py_function_impl::min_arity() const
```

AST · строки 67–70

```
69 Возвращает mpl::size<Sig>::value - 1
```

<a id="sym-1735669"></a>

## boost::python::objects::signature_py_function_impl::signature

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/py_function.hpp, строка 72 · function

```
python::detail::py_func_sig_info boost::python::objects::signature_py_function_impl::signature() const
```

AST · строки 72–77

```
74 Объявляет — python::detail::signature_element const* sig = python::detail::signature<Sig>::elements();
75 Объявляет — python::detail::py_func_sig_info res = {sig, sig};
76 Возвращает res
```

<a id="sym-1735670"></a>

## boost::python::objects::full_py_function_impl::full_py_function_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/py_function.hpp, строка 86 · function

```
boost::python::objects::full_py_function_impl::full_py_function_impl(Caller const & caller,unsigned min_arity,unsigned max_arity)
```

AST · строки 86–90

```
87 Инициализирует — : m_caller(caller) , m_min_arity(min_arity) , m_max_arity(max_arity > min_arity ? max_arity : min_arity)
90 Пустое тело функции.
```

<a id="sym-1735671"></a>

## boost::python::objects::full_py_function_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/py_function.hpp, строка 92 · function

```
PyObject * boost::python::objects::full_py_function_impl::operator ()(PyObject * args,PyObject * kw)
```

Возвращает результат m_caller с аргументами args, kw. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает m_caller(args, kw)
```

<a id="sym-1735672"></a>

## boost::python::objects::full_py_function_impl::min_arity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/py_function.hpp, строка 97 · function

```
unsigned boost::python::objects::full_py_function_impl::min_arity() const
```

AST · строки 97–100

```
99 Возвращает m_min_arity
```

<a id="sym-1735673"></a>

## boost::python::objects::full_py_function_impl::max_arity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/py_function.hpp, строка 102 · function

```
unsigned boost::python::objects::full_py_function_impl::max_arity() const
```

AST · строки 102–105

```
104 Возвращает m_max_arity
```

<a id="sym-1735674"></a>

## boost::python::objects::full_py_function_impl::signature

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/py_function.hpp, строка 107 · function

```
python::detail::py_func_sig_info boost::python::objects::full_py_function_impl::signature() const
```

AST · строки 107–112

```
109 Объявляет — python::detail::signature_element const* sig = python::detail::signature<Sig>::elements();
110 Объявляет — python::detail::py_func_sig_info res = {sig, sig};
111 Возвращает res
```

<a id="sym-1735675"></a>

## boost::python::objects::py_function::py_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/py_function.hpp, строка 123 · function

```
boost::python::objects::py_function::py_function(Caller const & caller)
```

AST · строки 123–125

```
124 Инициализирует — : m_impl(new caller_py_function_impl<Caller>(caller))
125 Пустое тело функции.
```

<a id="sym-1735676"></a>

## boost::python::objects::py_function::py_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/py_function.hpp, строка 128 · function

```
boost::python::objects::py_function::py_function(Caller const & caller,Sig)
```

AST · строки 128–130

```
129 Инициализирует — : m_impl(new signature_py_function_impl<Caller, Sig>(caller))
130 Пустое тело функции.
```

<a id="sym-1735677"></a>

## boost::python::objects::py_function::py_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/py_function.hpp, строка 133 · function

```
boost::python::objects::py_function::py_function(Caller const & caller,Sig,int min_arity,int max_arity=0)
```

AST · строки 133–135

```
134 Инициализирует — : m_impl(new full_py_function_impl<Caller, Sig>(caller, min_arity, max_arity))
135 Пустое тело функции.
```

<a id="sym-1735678"></a>

## boost::python::objects::py_function::py_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/py_function.hpp, строка 137 · function

```
boost::python::objects::py_function::py_function(py_function const & rhs)
```

Границы Ctags · строки 137–143

```
143 Пустое тело функции.
```

<a id="sym-1735679"></a>

## boost::python::objects::py_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/py_function.hpp, строка 145 · function

```
PyObject * boost::python::objects::py_function::operator ()(PyObject * args,PyObject * kw) const
```

AST · строки 145–148

```
147 Возвращает (*m_impl)(args, kw)
```

<a id="sym-1735680"></a>

## boost::python::objects::py_function::min_arity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/py_function.hpp, строка 150 · function

```
unsigned boost::python::objects::py_function::min_arity() const
```

Возвращает результат m_impl->min_arity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–153

```
152 Возвращает m_impl->min_arity()
```

<a id="sym-1735681"></a>

## boost::python::objects::py_function::max_arity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/py_function.hpp, строка 155 · function

```
unsigned boost::python::objects::py_function::max_arity() const
```

Возвращает результат m_impl->max_arity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–158

```
157 Возвращает m_impl->max_arity()
```

<a id="sym-1735682"></a>

## boost::python::objects::py_function::signature

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/py_function.hpp, строка 160 · function

```
python::detail::signature_element const * boost::python::objects::py_function::signature() const
```

AST · строки 160–163

```
162 Возвращает m_impl->signature().signature
```

<a id="sym-1735683"></a>

## boost::python::objects::py_function::get_return_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/py_function.hpp, строка 165 · function

```
python::detail::signature_element const & boost::python::objects::py_function::get_return_type() const
```

Границы Ctags · строки 165–168

```
167 Возвращает *m_impl->signature().ret
```

<a id="sym-1735684"></a>

## boost::python::objects::stl_input_iterator_impl::stl_input_iterator_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/stl_iterator_core.hpp, строка 15 · prototype

```
boost::python::objects::stl_input_iterator_impl::stl_input_iterator_impl()
```

Вхождение вызова · строки 15–15

```
15 В теле другой функции вызывается stl_input_iterator_impl(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1735685"></a>

## boost::python::objects::stl_input_iterator_impl::stl_input_iterator_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/stl_iterator_core.hpp, строка 16 · prototype

```
boost::python::objects::stl_input_iterator_impl::stl_input_iterator_impl(boost::python::object const & ob)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735686"></a>

## boost::python::objects::stl_input_iterator_impl::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/stl_iterator_core.hpp, строка 17 · prototype

```
void boost::python::objects::stl_input_iterator_impl::increment()
```

Реализация для этой записи пока не установлена.

<a id="sym-1735687"></a>

## boost::python::objects::stl_input_iterator_impl::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/stl_iterator_core.hpp, строка 18 · prototype

```
bool boost::python::objects::stl_input_iterator_impl::equal(stl_input_iterator_impl const & that) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735688"></a>

## boost::python::objects::stl_input_iterator_impl::current

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/stl_iterator_core.hpp, строка 19 · prototype

```
boost::python::handle<> const & boost::python::objects::stl_input_iterator_impl::current() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735689"></a>

## boost::python::objects::value_holder::holds

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/value_holder.hpp, строка 49 · prototype

```
void * boost::python::objects::value_holder::holds(type_info,bool null_ptr_only)
```

[Разбор связанной реализации](symbols-1736.md#sym-1735693)

<a id="sym-1735690"></a>

## boost::python::objects::value_holder::holds_wrapped

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/value_holder.hpp, строка 52 · function

```
void * boost::python::objects::value_holder::holds_wrapped(type_info dst_t,wrapper<T> *,T * p)
```

AST · строки 52–55

```
54 Возвращает python::type_id<T>() == dst_t ? p : 0
```

<a id="sym-1735691"></a>

## boost::python::objects::value_holder::holds_wrapped

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/value_holder.hpp, строка 57 · function

```
void * boost::python::objects::value_holder::holds_wrapped(type_info,...)
```

AST · строки 57–60

```
59 Возвращает 0
```

<a id="sym-1735692"></a>

## boost::python::objects::value_holder_back_reference::holds

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/value_holder.hpp, строка 76 · prototype

```
void * boost::python::objects::value_holder_back_reference::holds(type_info,bool null_ptr_only)
```

[Разбор связанной реализации](symbols-1736.md#sym-1735694)

<a id="sym-1735693"></a>

## boost::python::objects::value_holder::holds

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/value_holder.hpp, строка 85 · function

```
void * boost::python::objects::value_holder::holds(type_info dst_t,bool)
```

AST · строки 85–93

```
87 Если (void* wrapped = holds_wrapped(dst_t, boost::addressof(m_held), boost::addressof(m_held)))
88   Возвращает wrapped
90 Объявляет — type_info src_t = python::type_id<Value>();
91 Возвращает src_t == dst_t ? boost::addressof(m_held) : find_static_type(boost::addressof(m_held), src_t, dst_t)
```

<a id="sym-1735694"></a>

## boost::python::objects::value_holder_back_reference::holds

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object/value_holder.hpp, строка 96 · function

```
void * boost::python::objects::value_holder_back_reference::holds(type_info dst_t,bool)
```

AST · строки 96–108

```
99 Объявляет — type_info src_t = python::type_id<Value>();
100 Объявляет — Value* x = &m_held;
102 Если (dst_t == src_t)
103   Возвращает x
104 Иначе
104   Если (dst_t == python::type_id<Held>())
105     Возвращает &m_held
106   Иначе
107     Возвращает find_static_type(x, src_t, dst_t)
```

<a id="sym-1735695"></a>

## boost::python::api::const_attribute_policies::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_attributes.hpp, строка 19 · prototype

```
object boost::python::api::const_attribute_policies::get(object const & target,char const * key)
```

[Разбор связанной реализации](symbols-1736.md#sym-1735706)

<a id="sym-1735696"></a>

## boost::python::api::const_attribute_policies::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_attributes.hpp, строка 20 · prototype

```
object boost::python::api::const_attribute_policies::get(object const & target,object const & key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735697"></a>

## boost::python::api::attribute_policies::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_attributes.hpp, строка 25 · prototype

```
object const & boost::python::api::attribute_policies::set(object const & target,char const * key,object const & value)
```

[Разбор связанной реализации](symbols-1736.md#sym-1735708)

<a id="sym-1735698"></a>

## boost::python::api::attribute_policies::del

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_attributes.hpp, строка 26 · prototype

```
void boost::python::api::attribute_policies::del(object const & target,char const * key)
```

[Разбор связанной реализации](symbols-1736.md#sym-1735710)

<a id="sym-1735699"></a>

## boost::python::api::const_objattribute_policies::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_attributes.hpp, строка 32 · prototype

```
object boost::python::api::const_objattribute_policies::get(object const & target,object const & key)
```

[Разбор связанной реализации](symbols-1736.md#sym-1735707)

<a id="sym-1735700"></a>

## boost::python::api::objattribute_policies::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_attributes.hpp, строка 37 · prototype

```
object const & boost::python::api::objattribute_policies::set(object const & target,object const & key,object const & value)
```

[Разбор связанной реализации](symbols-1736.md#sym-1735709)

<a id="sym-1735701"></a>

## boost::python::api::objattribute_policies::del

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_attributes.hpp, строка 38 · prototype

```
void boost::python::api::objattribute_policies::del(object const & target,object const & key)
```

[Разбор связанной реализации](symbols-1736.md#sym-1735711)

<a id="sym-1735702"></a>

## boost::python::api::object_operators::attr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_attributes.hpp, строка 45 · function

```
object_attribute boost::python::api::object_operators::attr(char const * name)
```

AST · строки 45–49

```
47 Объявляет — object_cref2 x = *static_cast<U*>(this);
48 Возвращает object_attribute(x, name)
```

<a id="sym-1735703"></a>

## boost::python::api::object_operators::attr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_attributes.hpp, строка 52 · function

```
const_object_attribute boost::python::api::object_operators::attr(char const * name) const
```

AST · строки 52–56

```
54 Объявляет — object_cref2 x = *static_cast<U const*>(this);
55 Возвращает const_object_attribute(x, name)
```

<a id="sym-1735704"></a>

## boost::python::api::object_operators::attr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_attributes.hpp, строка 59 · function

```
object_objattribute boost::python::api::object_operators::attr(object const & name)
```

AST · строки 59–63

```
61 Объявляет — object_cref2 x = *static_cast<U*>(this);
62 Возвращает object_objattribute(x, name)
```

<a id="sym-1735705"></a>

## boost::python::api::object_operators::attr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_attributes.hpp, строка 66 · function

```
const_object_objattribute boost::python::api::object_operators::attr(object const & name) const
```

AST · строки 66–70

```
68 Объявляет — object_cref2 x = *static_cast<U const*>(this);
69 Возвращает const_object_objattribute(x, name)
```

<a id="sym-1735706"></a>

## boost::python::api::const_attribute_policies::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_attributes.hpp, строка 72 · function

```
object boost::python::api::const_attribute_policies::get(object const & target,char const * key)
```

Возвращает результат python::getattr с аргументами target, key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает python::getattr(target, key)
```

<a id="sym-1735707"></a>

## boost::python::api::const_objattribute_policies::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_attributes.hpp, строка 77 · function

```
object boost::python::api::const_objattribute_policies::get(object const & target,object const & key)
```

Возвращает результат python::getattr с аргументами target, key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает python::getattr(target, key)
```

<a id="sym-1735708"></a>

## boost::python::api::attribute_policies::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_attributes.hpp, строка 82 · function

```
object const & boost::python::api::attribute_policies::set(object const & target,char const * key,object const & value)
```

Границы Ctags · строки 82–89

```
87 Вызывает python::setattr(target, key, value)
88 Возвращает value
```

<a id="sym-1735709"></a>

## boost::python::api::objattribute_policies::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_attributes.hpp, строка 91 · function

```
object const & boost::python::api::objattribute_policies::set(object const & target,object const & key,object const & value)
```

Границы Ctags · строки 91–98

```
96 Вызывает python::setattr(target, key, value)
97 Возвращает value
```

<a id="sym-1735710"></a>

## boost::python::api::attribute_policies::del

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_attributes.hpp, строка 100 · function

```
void boost::python::api::attribute_policies::del(object const & target,char const * key)
```

Передаёт управление python::delattr с аргументами target, key. Сам вызов записан как отдельная инструкция.

AST · строки 100–105

```
104 Вызывает python::delattr(target, key)
```

<a id="sym-1735711"></a>

## boost::python::api::objattribute_policies::del

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_attributes.hpp, строка 107 · function

```
void boost::python::api::objattribute_policies::del(object const & target,object const & key)
```

Передаёт управление python::delattr с аргументами target, key. Сам вызов записан как отдельная инструкция.

AST · строки 107–112

```
111 Вызывает python::delattr(target, key)
```

<a id="sym-1735712"></a>

## boost::python::api::object_operators::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 96 · prototype

```
object boost::python::api::object_operators::operator ()() const
```

[Разбор связанной реализации](symbols-1736.md#sym-1735793)

Комментарий исходника

```
function call
```

<a id="sym-1735713"></a>

## boost::python::api::object_operators::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 101 · prototype

```
detail::args_proxy boost::python::api::object_operators::operator *() const
```

[Разбор связанной реализации](symbols-1736.md#sym-1735761)

<a id="sym-1735714"></a>

## boost::python::api::object_operators::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 102 · prototype

```
object boost::python::api::object_operators::operator ()(detail::args_proxy const & args) const
```

[Разбор связанной реализации](symbols-1736.md#sym-1735762)

<a id="sym-1735715"></a>

## boost::python::api::object_operators::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 103 · prototype

```
object boost::python::api::object_operators::operator ()(detail::args_proxy const & args,detail::kwds_proxy const & kwds) const
```

[Разбор связанной реализации](symbols-1736.md#sym-1735763)

<a id="sym-1735716"></a>

## boost::python::api::object_operators::operator bool_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 108 · prototype

```
boost::python::api::object_operators::operator bool_type() const
```

[Разбор связанной реализации](symbols-1736.md#sym-1735794)

Комментарий исходника

```
truth value testing
```

<a id="sym-1735717"></a>

## boost::python::api::object_operators::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 109 · prototype

```
bool boost::python::api::object_operators::operator !() const
```

[Разбор связанной реализации](symbols-1736.md#sym-1735795)

<a id="sym-1735718"></a>

## boost::python::api::object_operators::attr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 113 · prototype

```
const_object_attribute boost::python::api::object_operators::attr(char const *) const
```

[Разбор связанной реализации](symbols-1736.md#sym-1735703)

Комментарий исходника

```
Attribute access
```

<a id="sym-1735719"></a>

## boost::python::api::object_operators::attr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 114 · prototype

```
object_attribute boost::python::api::object_operators::attr(char const *)
```

[Разбор связанной реализации](symbols-1736.md#sym-1735702)

<a id="sym-1735720"></a>

## boost::python::api::object_operators::attr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 115 · prototype

```
const_object_objattribute boost::python::api::object_operators::attr(object const &) const
```

[Разбор связанной реализации](symbols-1736.md#sym-1735705)

<a id="sym-1735721"></a>

## boost::python::api::object_operators::attr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 116 · prototype

```
object_objattribute boost::python::api::object_operators::attr(object const &)
```

[Разбор связанной реализации](symbols-1736.md#sym-1735704)

<a id="sym-1735722"></a>

## boost::python::api::object_operators::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 120 · prototype

```
object boost::python::api::object_operators::contains(T const & key) const
```

[Разбор связанной реализации](symbols-1736.md#sym-1735764)

Комментарий исходника

```
Wrap 'in' operator (aka. __contains__)
```

<a id="sym-1735723"></a>

## boost::python::api::object_operators::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 124 · prototype

```
const_object_item boost::python::api::object_operators::operator [](object_cref) const
```

[Разбор связанной реализации](symbols-1736.md#sym-1735784)

Комментарий исходника

```
item access
```

<a id="sym-1735724"></a>

## boost::python::api::object_operators::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 125 · prototype

```
object_item boost::python::api::object_operators::operator [](object_cref)
```

[Разбор связанной реализации](symbols-1736.md#sym-1735783)

<a id="sym-1735725"></a>

## boost::python::api::object_operators::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 129 · prototype

```
const_object_item boost::python::api::object_operators::operator [](T const & key) const
```

[Разбор связанной реализации](symbols-1736.md#sym-1735785)

<a id="sym-1735726"></a>

## boost::python::api::object_operators::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 133 · prototype

```
object_item boost::python::api::object_operators::operator [](T const & key)
```

[Разбор связанной реализации](symbols-1736.md#sym-1735786)

<a id="sym-1735727"></a>

## boost::python::api::object_operators::slice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 137 · prototype

```
const_object_slice boost::python::api::object_operators::slice(object_cref,object_cref) const
```

[Разбор связанной реализации](symbols-1736.md#sym-1735825)

Комментарий исходника

```
slicing
```

<a id="sym-1735728"></a>

## boost::python::api::object_operators::slice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 138 · prototype

```
object_slice boost::python::api::object_operators::slice(object_cref,object_cref)
```

[Разбор связанной реализации](symbols-1736.md#sym-1735824)

<a id="sym-1735729"></a>

## boost::python::api::object_operators::slice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 140 · prototype

```
const_object_slice boost::python::api::object_operators::slice(slice_nil,object_cref) const
```

[Разбор связанной реализации](symbols-1736.md#sym-1735827)

<a id="sym-1735730"></a>

## boost::python::api::object_operators::slice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 141 · prototype

```
object_slice boost::python::api::object_operators::slice(slice_nil,object_cref)
```

[Разбор связанной реализации](symbols-1736.md#sym-1735826)

<a id="sym-1735731"></a>

## boost::python::api::object_operators::slice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 143 · prototype

```
const_object_slice boost::python::api::object_operators::slice(object_cref,slice_nil) const
```

[Разбор связанной реализации](symbols-1736.md#sym-1735831)

<a id="sym-1735732"></a>

## boost::python::api::object_operators::slice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 144 · prototype

```
object_slice boost::python::api::object_operators::slice(object_cref,slice_nil)
```

[Разбор связанной реализации](symbols-1736.md#sym-1735830)

<a id="sym-1735733"></a>

## boost::python::api::object_operators::slice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 146 · prototype

```
const_object_slice boost::python::api::object_operators::slice(slice_nil,slice_nil) const
```

[Разбор связанной реализации](symbols-1736.md#sym-1735829)

<a id="sym-1735734"></a>

## boost::python::api::object_operators::slice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 147 · prototype

```
object_slice boost::python::api::object_operators::slice(slice_nil,slice_nil)
```

[Разбор связанной реализации](symbols-1736.md#sym-1735828)

<a id="sym-1735735"></a>

## boost::python::api::object_operators::slice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 151 · prototype

```
const_object_slice boost::python::api::object_operators::slice(T const & start,V const & end) const
```

[Разбор связанной реализации](symbols-1736.md#sym-1735832)

<a id="sym-1735736"></a>

## boost::python::api::object_operators::slice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 155 · prototype

```
object_slice boost::python::api::object_operators::slice(T const & start,V const & end)
```

[Разбор связанной реализации](symbols-1736.md#sym-1735833)

<a id="sym-1735737"></a>

## boost::python::api::object_operators::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 160 · function

```
void boost::python::api::object_operators::visit(ClassT & cl,char const * name,python::detail::def_helper<DocStringT> const & helper) const
```

AST · строки 160–169

```
164 Вызывает BOOST_STATIC_ASSERT( (detail::is_same<char const*,DocStringT>::value || detail::is_string_literal<DocStringT const>::value))
168 Вызывает objects::add_to_namespace(cl, name, this->derived_visitor(), helper.doc())
```

<a id="sym-1735738"></a>

## boost::python::api::object_base::object_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 191 · prototype

```
boost::python::api::object_base::object_base(object_base const &)
```

[Разбор связанной реализации](symbols-1736.md#sym-1735766)

Комментарий исходника

```
copy constructor without NULL checking, for efficiency.
```

<a id="sym-1735739"></a>

## boost::python::api::object_base::object_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 192 · prototype

```
boost::python::api::object_base::object_base(PyObject * ptr)
```

[Разбор связанной реализации](symbols-1736.md#sym-1735767)

<a id="sym-1735740"></a>

## boost::python::api::object_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 194 · prototype

```
object_base & boost::python::api::object_base::operator =(object_base const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735741"></a>

## boost::python::api::object_base::~object_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 195 · prototype

```
boost::python::api::object_base::~object_base()
```

[Разбор связанной реализации](symbols-1736.md#sym-1735769)

<a id="sym-1735742"></a>

## boost::python::api::object_base::ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 198 · prototype

```
PyObject * boost::python::api::object_base::ptr() const
```

[Разбор связанной реализации](symbols-1736.md#sym-1735773)

Комментарий исходника

```
Underlying object access -- returns a borrowed reference
```

<a id="sym-1735743"></a>

## boost::python::api::object_base::is_none

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 200 · prototype

```
bool boost::python::api::object_base::is_none() const
```

[Разбор связанной реализации](symbols-1736.md#sym-1735774)

<a id="sym-1735744"></a>

## boost::python::api::do_unforward_cref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 215 · function

```
objects::unforward_cref<T>::type boost::python::api::do_unforward_cref(T const & x)
```

AST · строки 215–218

```
217 Возвращает x
```

<a id="sym-1735745"></a>

## boost::python::api::object_base_initializer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 223 · function

```
PyObject * boost::python::api::object_base_initializer(T const & x)
```

AST с фрагментами · строки 223–236

```
225 Операция — typedef typename is_derived< BOOST_DEDUCED_TYPENAME objects::unforward_cref<T>::type , object >::type is_obj;
230 Возвращает object_initializer< BOOST_DEDUCED_TYPENAME unwrap_reference<T>::type >::get( x , is_obj() )
```

<a id="sym-1735746"></a>

## boost::python::api::object::object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 242 · prototype

```
boost::python::api::object::object()
```

Комментарий исходника

```
default constructor creates a None object
```

<a id="sym-1735747"></a>

## boost::python::api::object::object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 246 · function

```
boost::python::api::object::object(T const & x)
```

AST · строки 246–249

```
247 Инициализирует — : object_base(object_base_initializer(x))
248 Пустое тело функции.
```

<a id="sym-1735748"></a>

## boost::python::api::object::object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 252 · prototype

```
BOOST_PYTHON_DECL boost::python::api::object::object(handle<> const &)
```

Комментарий исходника

```
Throw error_already_set() if the handle is null.
```

<a id="sym-1735749"></a>

## boost::python::api::object::object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 256 · prototype

```
boost::python::api::object::object(detail::borrowed_reference)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735750"></a>

## boost::python::api::object::object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 257 · prototype

```
boost::python::api::object::object(detail::new_reference)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735751"></a>

## boost::python::api::object::object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 258 · prototype

```
boost::python::api::object::object(detail::new_non_null_reference)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735752"></a>

## boost::python::api::object_initializer_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 280 · function

```
PyObject * boost::python::api::object_initializer_impl::get(object const & x,detail::true_)
```

AST · строки 280–283

```
282 Возвращает python::incref(x.ptr())
```

<a id="sym-1735753"></a>

## boost::python::api::object_initializer_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 287 · function

```
PyObject * boost::python::api::object_initializer_impl::get(T const & x,detail::false_)
```

AST · строки 287–290

```
289 Возвращает python::incref(converter::arg_to_python<T>(x).get())
```

<a id="sym-1735754"></a>

## boost::python::api::object_initializer_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 298 · function

```
PyObject * boost::python::api::object_initializer_impl::get(proxy<Policies> const & x,detail::false_)
```

AST с фрагментами · строки 298–301

```
300 Возвращает python::incref(x.operator object().ptr())
```

<a id="sym-1735755"></a>

## boost::python::api::object_initializer_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 309 · function

```
PyObject * boost::python::api::object_initializer_impl::get(T const & x,U)
```

AST · строки 309–312

```
311 Возвращает python::incref(get_managed_object(x, boost::python::tag))
```

<a id="sym-1735756"></a>

## boost::python::detail::call_proxy::call_proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 340 · function

```
boost::python::detail::call_proxy::call_proxy(object target)
```

AST · строки 340–340

```
340 Инициализирует — : m_target(target)
340 Пустое тело функции.
```

<a id="sym-1735757"></a>

## boost::python::detail::call_proxy::operator object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 341 · function

```
boost::python::detail::call_proxy::operator object() const
```

Границы Ctags · строки 341–341

```
341 Возвращает m_target
```

<a id="sym-1735758"></a>

## boost::python::detail::kwds_proxy::kwds_proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 350 · function

```
boost::python::detail::kwds_proxy::kwds_proxy(object o=object ())
```

AST · строки 350–350

```
350 Инициализирует — : call_proxy(o)
350 Пустое тело функции.
```

<a id="sym-1735759"></a>

## boost::python::detail::args_proxy::args_proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 355 · function

```
boost::python::detail::args_proxy::args_proxy(object o)
```

AST · строки 355–355

```
355 Инициализирует — : call_proxy(o)
355 Пустое тело функции.
```

<a id="sym-1735760"></a>

## boost::python::detail::args_proxy::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 356 · function

```
kwds_proxy boost::python::detail::args_proxy::operator *() const
```

Возвращает результат kwds_proxy с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 356–356

```
356 Возвращает kwds_proxy(*this)
```

<a id="sym-1735761"></a>

## boost::python::api::object_operators::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 361 · function

```
detail::args_proxy boost::python::api::object_operators::operator *() const
```

Границы Ctags · строки 361–365

```
363 Объявляет — object_cref2 x = *static_cast<U const*>(this);
364 Возвращает boost::python::detail::args_proxy(x)
```

<a id="sym-1735762"></a>

## boost::python::api::object_operators::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 368 · function

```
object boost::python::api::object_operators::operator ()(detail::args_proxy const & args) const
```

Границы Ctags с фрагментами · строки 368–376

```
370 Объявляет — U const& self = *static_cast<U const*>(this);
371 Объявляет — PyObject *result = PyObject_Call(get_managed_object(self, boost::python::tag), args.operator object().ptr(), 0);
374 Возвращает object(boost::python::detail::new_reference(result))
```

<a id="sym-1735763"></a>

## boost::python::api::object_operators::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 379 · function

```
object boost::python::api::object_operators::operator ()(detail::args_proxy const & args,detail::kwds_proxy const & kwds) const
```

Границы Ctags с фрагментами · строки 379–388

```
382 Объявляет — U const& self = *static_cast<U const*>(this);
383 Объявляет — PyObject *result = PyObject_Call(get_managed_object(self, boost::python::tag), args.operator object().ptr(), kwds.operator object().ptr());
386 Возвращает object(boost::python::detail::new_reference(result))
```

<a id="sym-1735764"></a>

## boost::python::api::object_operators::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 393 · function

```
object boost::python::api::object_operators::contains(T const & key) const
```

Границы Ctags · строки 393–396

```
395 Возвращает this->attr("__contains__")(object(key))
```

<a id="sym-1735765"></a>

## boost::python::object::object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 399 · function

```
boost::python::object::object()
```

AST · строки 399–401

```
400 Инициализирует — : object_base(python::incref(Py_None))
401 Пустое тело функции.
```

<a id="sym-1735766"></a>

## boost::python::api::object_base::object_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 404 · function

```
boost::python::api::object_base::object_base(object_base const & rhs)
```

Границы Ctags · строки 404–406

```
406 Пустое тело функции.
```

<a id="sym-1735767"></a>

## boost::python::api::object_base::object_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 408 · function

```
boost::python::api::object_base::object_base(PyObject * p)
```

Границы Ctags · строки 408–410

```
410 Пустое тело функции.
```

<a id="sym-1735768"></a>

## boost::python::api::object_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 412 · function

```
api::object_base & boost::python::api::object_base::operator =(api::object_base const & rhs)
```

Границы Ctags · строки 412–418

```
414 Вызывает Py_INCREF(rhs.m_ptr)
415 Вызывает Py_DECREF(this->m_ptr)
416 Записывает в this->m_ptr значение rhs.m_ptr
417 Возвращает *this
```

<a id="sym-1735769"></a>

## boost::python::api::object_base::~object_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 420 · function

```
boost::python::api::object_base::~object_base()
```

Границы Ctags · строки 420–424

```
422 Вызывает assert( Py_REFCNT(m_ptr) > 0 )
423 Вызывает Py_DECREF(m_ptr)
```

<a id="sym-1735770"></a>

## boost::python::object::object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 426 · function

```
boost::python::object::object(detail::borrowed_reference p)
```

AST · строки 426–428

```
427 Инициализирует — : object_base(python::incref((PyObject*)p))
428 Пустое тело функции.
```

<a id="sym-1735771"></a>

## boost::python::object::object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 430 · function

```
boost::python::object::object(detail::new_reference p)
```

AST · строки 430–432

```
431 Инициализирует — : object_base(expect_non_null((PyObject*)p))
432 Пустое тело функции.
```

<a id="sym-1735772"></a>

## boost::python::object::object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 434 · function

```
boost::python::object::object(detail::new_non_null_reference p)
```

AST · строки 434–436

```
435 Инициализирует — : object_base((PyObject*)p)
436 Пустое тело функции.
```

<a id="sym-1735773"></a>

## boost::python::api::object_base::ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 438 · function

```
PyObject * boost::python::api::object_base::ptr() const
```

Границы Ctags · строки 438–441

```
440 Возвращает m_ptr
```

<a id="sym-1735774"></a>

## boost::python::api::object_base::is_none

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 443 · function

```
bool boost::python::api::object_base::is_none() const
```

Границы Ctags · строки 443–446

```
445 Возвращает (m_ptr == Py_None)
```

<a id="sym-1735775"></a>

## boost::python::converter::object_manager_traits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 458 · prototype

```
boost::python::converter::object_manager_traits::BOOST_STATIC_CONSTANT(bool,is_specialized=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1735776"></a>

## boost::python::converter::object_manager_traits::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 459 · function

```
bool boost::python::converter::object_manager_traits::check(PyObject *)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 459–459

```
459 Возвращает true
```

<a id="sym-1735777"></a>

## boost::python::converter::object_manager_traits::adopt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 461 · function

```
python::detail::new_non_null_reference boost::python::converter::object_manager_traits::adopt(PyObject * x)
```

Возвращает результат python::detail::new_non_null_reference с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 461–464

```
463 Возвращает python::detail::new_non_null_reference(x)
```

<a id="sym-1735778"></a>

## boost::python::converter::object_manager_traits::get_pytype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 466 · function

```
PyTypeObject const * boost::python::converter::object_manager_traits::get_pytype()
```

AST · строки 466–466

```
466 Возвращает 0
```

<a id="sym-1735779"></a>

## boost::python::get_managed_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_core.hpp, строка 471 · function

```
PyObject * boost::python::get_managed_object(object const & x,tag_t)
```

Возвращает результат x.ptr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 471–474

```
473 Возвращает x.ptr()
```

<a id="sym-1735780"></a>

## boost::python::api::const_item_policies::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_items.hpp, строка 19 · prototype

```
object boost::python::api::const_item_policies::get(object const & target,object const & key)
```

[Разбор связанной реализации](symbols-1736.md#sym-1735787)

<a id="sym-1735781"></a>

## boost::python::api::item_policies::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_items.hpp, строка 24 · prototype

```
object const & boost::python::api::item_policies::set(object const & target,object const & key,object const & value)
```

[Разбор связанной реализации](symbols-1736.md#sym-1735788)

<a id="sym-1735782"></a>

## boost::python::api::item_policies::del

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_items.hpp, строка 25 · prototype

```
void boost::python::api::item_policies::del(object const & target,object const & key)
```

[Разбор связанной реализации](symbols-1736.md#sym-1735789)

<a id="sym-1735783"></a>

## boost::python::api::object_operators::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_items.hpp, строка 33 · function

```
object_item boost::python::api::object_operators::operator [](object_cref key)
```

AST · строки 33–37

```
35 Объявляет — object_cref2 x = *static_cast<U*>(this);
36 Возвращает object_item(x, key)
```

<a id="sym-1735784"></a>

## boost::python::api::object_operators::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_items.hpp, строка 41 · function

```
const_object_item boost::python::api::object_operators::operator [](object_cref key) const
```

AST · строки 41–45

```
43 Объявляет — object_cref2 x = *static_cast<U const*>(this);
44 Возвращает const_object_item(x, key)
```

<a id="sym-1735785"></a>

## boost::python::api::object_operators::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_items.hpp, строка 50 · function

```
const_object_item boost::python::api::object_operators::operator [](T const & key) const
```

AST · строки 50–53

```
52 Возвращает (*this)[object(key)]
```

<a id="sym-1735786"></a>

## boost::python::api::object_operators::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_items.hpp, строка 58 · function

```
object_item boost::python::api::object_operators::operator [](T const & key)
```

AST · строки 58–61

```
60 Возвращает (*this)[object(key)]
```

<a id="sym-1735787"></a>

## boost::python::api::const_item_policies::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_items.hpp, строка 63 · function

```
object boost::python::api::const_item_policies::get(object const & target,object const & key)
```

Возвращает результат getitem с аргументами target, key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает getitem(target, key)
```

<a id="sym-1735788"></a>

## boost::python::api::item_policies::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_items.hpp, строка 68 · function

```
object const & boost::python::api::item_policies::set(object const & target,object const & key,object const & value)
```

Границы Ctags · строки 68–75

```
73 Вызывает setitem(target, key, value)
74 Возвращает value
```

<a id="sym-1735789"></a>

## boost::python::api::item_policies::del

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_items.hpp, строка 77 · function

```
void boost::python::api::item_policies::del(object const & target,object const & key)
```

Передаёт управление delitem с аргументами target, key. Сам вызов записан как отдельная инструкция.

AST · строки 77–82

```
81 Вызывает delitem(target, key)
```

<a id="sym-1735790"></a>

## boost::python::api::is_object_operators_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_operators.hpp, строка 20 · prototype

```
char boost::python::api::is_object_operators_helper(object_operators<X> const *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735791"></a>

## boost::python::api::is_object_operators_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_operators.hpp, строка 23 · prototype

```
no_type boost::python::api::is_object_operators_helper(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735792"></a>

## boost::python::api::make_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_operators.hpp, строка 25 · prototype

```
X * boost::python::api::make_ptr()
```

Реализация для этой записи пока не установлена.

<a id="sym-1735793"></a>

## boost::python::api::object_operators::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_operators.hpp, строка 51 · function

```
object boost::python::api::object_operators::operator ()() const
```

AST · строки 51–55

```
53 Объявляет — object_cref2 f = *static_cast<U const*>(this);
54 Возвращает call<object>(f.ptr())
```

<a id="sym-1735794"></a>

## boost::python::api::object_operators::operator bool_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_operators.hpp, строка 60 · function

```
boost::python::api::object_operators::operator bool_type() const
```

Границы Ctags · строки 60–66

```
62 Объявляет — object_cref2 x = *static_cast<U const*>(this);
63 Объявляет — int is_true = PyObject_IsTrue(x.ptr());
64 Если (is_true < 0)
64   Вызывает throw_error_already_set()
65 Возвращает is_true ? &object::ptr : 0
```

<a id="sym-1735795"></a>

## boost::python::api::object_operators::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_operators.hpp, строка 70 · function

```
bool boost::python::api::object_operators::operator !() const
```

AST · строки 70–76

```
72 Объявляет — object_cref2 x = *static_cast<U const*>(this);
73 Объявляет — int is_true = PyObject_IsTrue(x.ptr());
74 Если (is_true < 0)
74   Вызывает throw_error_already_set()
75 Возвращает !is_true
```

<a id="sym-1735796"></a>

## boost::python::api::getattr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_protocol.hpp, строка 27 · function

```
object boost::python::api::getattr(Target const & target,Key const & key BOOST_PYTHON_NO_ARRAY_ARG (Key))
```

AST · строки 27–30

```
29 Возвращает getattr(object(target), object(key))
```

<a id="sym-1735797"></a>

## boost::python::api::getattr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_protocol.hpp, строка 33 · function

```
object boost::python::api::getattr(Target const & target,Key const & key,Default const & default_ BOOST_PYTHON_NO_ARRAY_ARG (Key))
```

AST · строки 33–36

```
35 Возвращает getattr(object(target), object(key), object(default_))
```

<a id="sym-1735798"></a>

## boost::python::api::setattr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_protocol.hpp, строка 40 · function

```
void boost::python::api::setattr(object const & target,Key const & key,Value const & value BOOST_PYTHON_NO_ARRAY_ARG (Key))
```

AST · строки 40–43

```
42 Вызывает setattr(target, object(key), object(value))
```

<a id="sym-1735799"></a>

## boost::python::api::delattr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_protocol.hpp, строка 46 · function

```
void boost::python::api::delattr(object const & target,Key const & key BOOST_PYTHON_NO_ARRAY_ARG (Key))
```

AST · строки 46–49

```
48 Вызывает delattr(target, object(key))
```

<a id="sym-1735800"></a>

## boost::python::api::getitem

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_protocol.hpp, строка 52 · function

```
object boost::python::api::getitem(Target const & target,Key const & key BOOST_PYTHON_NO_ARRAY_ARG (Key))
```

AST · строки 52–55

```
54 Возвращает getitem(object(target), object(key))
```

<a id="sym-1735801"></a>

## boost::python::api::setitem

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_protocol.hpp, строка 59 · function

```
void boost::python::api::setitem(object const & target,Key const & key,Value const & value BOOST_PYTHON_NO_ARRAY_ARG (Key))
```

AST · строки 59–62

```
61 Вызывает setitem(target, object(key), object(value))
```

<a id="sym-1735802"></a>

## boost::python::api::delitem

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_protocol.hpp, строка 65 · function

```
void boost::python::api::delitem(object const & target,Key const & key BOOST_PYTHON_NO_ARRAY_ARG (Key))
```

AST · строки 65–68

```
67 Вызывает delitem(target, object(key))
```

<a id="sym-1735803"></a>

## boost::python::api::getslice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_protocol.hpp, строка 71 · function

```
object boost::python::api::getslice(Target const & target,Begin const & begin,End const & end)
```

AST · строки 71–74

```
73 Возвращает getslice(object(target), object(begin), object(end))
```

<a id="sym-1735804"></a>

## boost::python::api::setslice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_protocol.hpp, строка 77 · function

```
void boost::python::api::setslice(object const & target,Begin const & begin,End const & end,Value const & value)
```

AST · строки 77–80

```
79 Вызывает setslice(target, object(begin), object(end), object(value))
```

<a id="sym-1735805"></a>

## boost::python::api::delslice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_protocol.hpp, строка 83 · function

```
void boost::python::api::delslice(object const & target,Begin const & begin,End const & end)
```

AST · строки 83–86

```
85 Вызывает delslice(target, object(begin), object(end))
```

<a id="sym-1735806"></a>

## boost::python::api::getattr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_protocol_core.hpp, строка 18 · prototype

```
BOOST_PYTHON_DECL object boost::python::api::getattr(object const & target,object const & key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735807"></a>

## boost::python::api::getattr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_protocol_core.hpp, строка 19 · prototype

```
BOOST_PYTHON_DECL object boost::python::api::getattr(object const & target,object const & key,object const & default_)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735808"></a>

## boost::python::api::setattr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_protocol_core.hpp, строка 20 · prototype

```
BOOST_PYTHON_DECL void boost::python::api::setattr(object const & target,object const & key,object const & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735809"></a>

## boost::python::api::delattr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_protocol_core.hpp, строка 21 · prototype

```
BOOST_PYTHON_DECL void boost::python::api::delattr(object const & target,object const & key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735810"></a>

## boost::python::api::getattr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_protocol_core.hpp, строка 25 · prototype

```
BOOST_PYTHON_DECL object boost::python::api::getattr(object const & target,char const * key)
```

Комментарий исходника

```
These are defined for efficiency, since attributes are commonly
accessed through literal strings.
```

<a id="sym-1735811"></a>

## boost::python::api::getattr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_protocol_core.hpp, строка 26 · prototype

```
BOOST_PYTHON_DECL object boost::python::api::getattr(object const & target,char const * key,object const & default_)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735812"></a>

## boost::python::api::setattr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_protocol_core.hpp, строка 27 · prototype

```
BOOST_PYTHON_DECL void boost::python::api::setattr(object const & target,char const * key,object const & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735813"></a>

## boost::python::api::delattr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_protocol_core.hpp, строка 28 · prototype

```
BOOST_PYTHON_DECL void boost::python::api::delattr(object const & target,char const * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735814"></a>

## boost::python::api::getitem

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_protocol_core.hpp, строка 30 · prototype

```
BOOST_PYTHON_DECL object boost::python::api::getitem(object const & target,object const & key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735815"></a>

## boost::python::api::setitem

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_protocol_core.hpp, строка 31 · prototype

```
BOOST_PYTHON_DECL void boost::python::api::setitem(object const & target,object const & key,object const & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735816"></a>

## boost::python::api::delitem

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_protocol_core.hpp, строка 32 · prototype

```
BOOST_PYTHON_DECL void boost::python::api::delitem(object const & target,object const & key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735817"></a>

## boost::python::api::getslice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_protocol_core.hpp, строка 34 · prototype

```
BOOST_PYTHON_DECL object boost::python::api::getslice(object const & target,handle<> const & begin,handle<> const & end)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735818"></a>

## boost::python::api::setslice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_protocol_core.hpp, строка 35 · prototype

```
BOOST_PYTHON_DECL void boost::python::api::setslice(object const & target,handle<> const & begin,handle<> const & end,object const & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735819"></a>

## boost::python::api::delslice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_protocol_core.hpp, строка 36 · prototype

```
BOOST_PYTHON_DECL void boost::python::api::delslice(object const & target,handle<> const & begin,handle<> const & end)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735820"></a>

## boost::python::api::const_slice_policies::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_slices.hpp, строка 21 · prototype

```
object boost::python::api::const_slice_policies::get(object const & target,key_type const & key)
```

[Разбор связанной реализации](symbols-1736.md#sym-1735834)

<a id="sym-1735821"></a>

## boost::python::api::slice_policies::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_slices.hpp, строка 26 · prototype

```
object const & boost::python::api::slice_policies::set(object const & target,key_type const & key,object const & value)
```

[Разбор связанной реализации](symbols-1736.md#sym-1735835)

<a id="sym-1735822"></a>

## boost::python::api::slice_policies::del

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_slices.hpp, строка 27 · prototype

```
void boost::python::api::slice_policies::del(object const & target,key_type const & key)
```

[Разбор связанной реализации](symbols-1736.md#sym-1735836)

<a id="sym-1735823"></a>

## boost::python::api::slice_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_slices.hpp, строка 31 · function

```
slice_policies::key_type boost::python::api::slice_key(T x,U y)
```

AST · строки 31–34

```
33 Возвращает slice_policies::key_type(handle<>(x), handle<>(y))
```

<a id="sym-1735824"></a>

## boost::python::api::object_operators::slice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_slices.hpp, строка 41 · function

```
object_slice boost::python::api::object_operators::slice(object_cref start,object_cref finish)
```

AST · строки 41–45

```
43 Объявляет — object_cref2 x = *static_cast<U*>(this);
44 Возвращает object_slice(x, api::slice_key(borrowed(start.ptr()), borrowed(finish.ptr())))
```

<a id="sym-1735825"></a>

## boost::python::api::object_operators::slice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_slices.hpp, строка 49 · function

```
const_object_slice boost::python::api::object_operators::slice(object_cref start,object_cref finish) const
```

AST · строки 49–53

```
51 Объявляет — object_cref2 x = *static_cast<U const*>(this);
52 Возвращает const_object_slice(x, api::slice_key(borrowed(start.ptr()), borrowed(finish.ptr())))
```

<a id="sym-1735826"></a>

## boost::python::api::object_operators::slice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_slices.hpp, строка 57 · function

```
object_slice boost::python::api::object_operators::slice(slice_nil,object_cref finish)
```

AST · строки 57–61

```
59 Объявляет — object_cref2 x = *static_cast<U*>(this);
60 Возвращает object_slice(x, api::slice_key(allow_null((PyObject*)0), borrowed(finish.ptr())))
```

<a id="sym-1735827"></a>

## boost::python::api::object_operators::slice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_slices.hpp, строка 65 · function

```
const_object_slice boost::python::api::object_operators::slice(slice_nil,object_cref finish) const
```

AST · строки 65–69

```
67 Объявляет — object_cref2 x = *static_cast<U const*>(this);
68 Возвращает const_object_slice(x, api::slice_key(allow_null((PyObject*)0), borrowed(finish.ptr())))
```

<a id="sym-1735828"></a>

## boost::python::api::object_operators::slice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_slices.hpp, строка 73 · function

```
object_slice boost::python::api::object_operators::slice(slice_nil,slice_nil)
```

AST · строки 73–77

```
75 Объявляет — object_cref2 x = *static_cast<U*>(this);
76 Возвращает object_slice(x, api::slice_key(allow_null((PyObject*)0), allow_null((PyObject*)0)))
```

<a id="sym-1735829"></a>

## boost::python::api::object_operators::slice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_slices.hpp, строка 81 · function

```
const_object_slice boost::python::api::object_operators::slice(slice_nil,slice_nil) const
```

AST · строки 81–85

```
83 Объявляет — object_cref2 x = *static_cast<U const*>(this);
84 Возвращает const_object_slice(x, api::slice_key(allow_null((PyObject*)0), allow_null((PyObject*)0)))
```

<a id="sym-1735830"></a>

## boost::python::api::object_operators::slice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_slices.hpp, строка 89 · function

```
object_slice boost::python::api::object_operators::slice(object_cref start,slice_nil)
```

AST · строки 89–93

```
91 Объявляет — object_cref2 x = *static_cast<U*>(this);
92 Возвращает object_slice(x, api::slice_key(borrowed(start.ptr()), allow_null((PyObject*)0)))
```

<a id="sym-1735831"></a>

## boost::python::api::object_operators::slice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_slices.hpp, строка 97 · function

```
const_object_slice boost::python::api::object_operators::slice(object_cref start,slice_nil) const
```

AST · строки 97–101

```
99 Объявляет — object_cref2 x = *static_cast<U const*>(this);
100 Возвращает const_object_slice(x, api::slice_key(borrowed(start.ptr()), allow_null((PyObject*)0)))
```

<a id="sym-1735832"></a>

## boost::python::api::object_operators::slice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_slices.hpp, строка 106 · function

```
const_object_slice boost::python::api::object_operators::slice(T const & start,V const & end) const
```

AST с фрагментами · строки 106–111

```
108 Возвращает this->slice( typename slice_bound<T>::type(start) , typename slice_bound<V>::type(end))
```

<a id="sym-1735833"></a>

## boost::python::api::object_operators::slice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_slices.hpp, строка 116 · function

```
object_slice boost::python::api::object_operators::slice(T const & start,V const & end)
```

AST с фрагментами · строки 116–121

```
118 Возвращает this->slice( typename slice_bound<T>::type(start) , typename slice_bound<V>::type(end))
```

<a id="sym-1735834"></a>

## boost::python::api::const_slice_policies::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_slices.hpp, строка 123 · function

```
object boost::python::api::const_slice_policies::get(object const & target,key_type const & key)
```

Возвращает результат getslice с аргументами target, key.first, key.second. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает getslice(target, key.first, key.second)
```

<a id="sym-1735835"></a>

## boost::python::api::slice_policies::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_slices.hpp, строка 128 · function

```
object const & boost::python::api::slice_policies::set(object const & target,key_type const & key,object const & value)
```

Границы Ctags · строки 128–135

```
133 Вызывает setslice(target, key.first, key.second, value)
134 Возвращает value
```

<a id="sym-1735836"></a>

## boost::python::api::slice_policies::del

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/object_slices.hpp, строка 137 · function

```
void boost::python::api::slice_policies::del(object const & target,key_type const & key)
```

Передаёт управление delslice с аргументами target, key.first, key.second. Сам вызов записан как отдельная инструкция.

AST · строки 137–142

```
141 Вызывает delslice(target, key.first, key.second)
```

<a id="sym-1735837"></a>

## boost::python::opaque::opaque

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/opaque_pointer_converter.hpp, строка 43 · function

```
boost::python::opaque::opaque()
```

AST · строки 43–55

```
45 Если (type_object.tp_name == 0)
47   Записывает в type_object.tp_name значение const_cast<char*>(type_id<Pointee*>().name())
48   Если (PyType_Ready (&type_object) < 0)
50     Выбрасывает исключение — throw error_already_set();
53   Вызывает this->register_self()
```

<a id="sym-1735838"></a>

## boost::python::opaque::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/opaque_pointer_converter.hpp, строка 60 · function

```
void * boost::python::opaque::extract(PyObject * op)
```

AST · строки 60–66

```
62 Возвращает PyObject_TypeCheck(op, &type_object) ? static_cast<python_instance*>(implicit_cast<void*>(op))->x : 0
```

<a id="sym-1735839"></a>

## boost::python::opaque::wrap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/opaque_pointer_converter.hpp, строка 68 · function

```
PyObject * boost::python::opaque::wrap(void const * px)
```

AST · строки 68–84

```
70 Объявляет — Pointee* x = *static_cast<Pointee*const*>(px);
72 Если (x == 0)
73   Возвращает detail::none()
75 Если ( python_instance *o = PyObject_New(python_instance, &type_object) )
77   Записывает в o->x значение x
78   Возвращает static_cast<PyObject*>(implicit_cast<void*>(o))
80 Иначе
82   Выбрасывает исключение — throw error_already_set();
```

<a id="sym-1735840"></a>

## boost::python::opaque::register_self

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/opaque_pointer_converter.hpp, строка 86 · function

```
void boost::python::opaque::register_self()
```

AST · строки 86–101

```
88 Объявляет — converter::registration const *existing = converter::registry::query (type_id<Pointee*>());
91 Если ((existing == 0) || (existing->m_to_python == 0))
93   Ветка препроцессора — #ifndef BOOST_PYTHON_NO_PY_SIGNATURES
94     Вызывает converter::registry::insert(&extract, type_id<Pointee>(), &get_pytype)
95     Вызывает converter::registry::insert(&wrap, type_id<Pointee*>(), &get_pytype)
96     Ветка препроцессора — #else
97       Вызывает converter::registry::insert(&extract, type_id<Pointee>())
98       Вызывает converter::registry::insert(&wrap, type_id<Pointee*>())
```

<a id="sym-1735841"></a>

## boost::python::opaque::get_pytype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/opaque_pointer_converter.hpp, строка 111 · function

```
PyTypeObject const * boost::python::opaque::get_pytype()
```

Применяет унарный оператор & к type_object и возвращает результат.

AST · строки 111–111

```
111 Возвращает &type_object
```

<a id="sym-1735842"></a>

## boost::python::detail::convert_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/operators.hpp, строка 32 · function

```
PyObject * boost::python::detail::convert_result(T const & x)
```

AST · строки 32–35

```
34 Возвращает converter::arg_to_python<T>(x).release()
```

<a id="sym-1735843"></a>

## boost::python::detail::operator_::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/operators.hpp, строка 130 · function

```
void boost::python::detail::operator_::visit(ClassT & cl) const
```

AST с фрагментами · строки 130–158

```
132 Операция — typedef typename mpl::eval_if< is_same<L,self_t> , mpl::if_< is_same<R,self_t> , binary_op<id> , binary_op_l< id , BOOST_DEDUCED_TYPENAME unwrap_other<R>::type > > , mpl::if_< is_same<L,not_specified> , unary_op<id> , binary_op_r< id , BOOST_DEDUCED_TYPENAME unwrap_other<L>::type > > >::type generator;
152 Вызывает cl.def( generator::name() , &generator::template apply< BOOST_DEDUCED_TYPENAME ClassT::wrapped_type >::execute )
```

<a id="sym-1735844"></a>

## boost::python::self_ns::pow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/operators.hpp, строка 243 · function

```
detail::operator_<detail::op_pow,L,R> boost::python::self_ns::pow(L const &,R const &)
```

AST · строки 243–246

```
245 Возвращает detail::operator_<detail::op_pow,L,R>()
```

<a id="sym-1735845"></a>

## boost::python::detail::is_other::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/other.hpp, строка 25 · prototype

```
boost::python::detail::is_other::BOOST_STATIC_CONSTANT(bool,value=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1735846"></a>

## boost::python::detail::is_other::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/other.hpp, строка 32 · prototype

```
boost::python::detail::is_other::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1735847"></a>

## boost::python::detail::method_result::method_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/override.hpp, строка 37 · function

```
boost::python::detail::method_result::method_result(PyObject * x)
```

AST · строки 37–39

```
38 Инициализирует — : m_obj(x)
39 Пустое тело функции.
```

<a id="sym-1735848"></a>

## boost::python::detail::method_result::operator T

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/override.hpp, строка 43 · function

```
boost::python::detail::method_result::operator T()
```

Границы Ctags · строки 43–47

```
45 Объявляет — converter::return_from_python<T> converter;
46 Возвращает converter(m_obj.release())
```

<a id="sym-1735849"></a>

## boost::python::detail::method_result::operator T*

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/override.hpp, строка 51 · function

```
boost::python::detail::method_result::operator T*()
```

Границы Ctags · строки 51–55

```
53 Объявляет — converter::return_from_python<T*> converter;
54 Возвращает converter(m_obj.release())
```

<a id="sym-1735850"></a>

## boost::python::detail::method_result::operator T&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/override.hpp, строка 63 · function

```
boost::python::detail::method_result::operator T&() const
```

Границы Ctags · строки 63–67

```
65 Объявляет — converter::return_from_python<T&> converter;
66 Возвращает converter(const_cast<handle<>&>(m_obj).release())
```

<a id="sym-1735851"></a>

## boost::python::detail::method_result::as

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/override.hpp, строка 71 · function

```
T boost::python::detail::method_result::as(type<T> * =0)
```

Границы Ctags · строки 71–75

```
73 Объявляет — converter::return_from_python<T> converter;
74 Возвращает converter(m_obj.release())
```

<a id="sym-1735852"></a>

## boost::python::detail::method_result::unchecked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/override.hpp, строка 78 · function

```
T boost::python::detail::method_result::unchecked(type<T> * =0)
```

Границы Ctags · строки 78–81

```
80 Возвращает extract<T>(m_obj.get())()
```

<a id="sym-1735853"></a>

## boost::python::override::override

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/override.hpp, строка 91 · function

```
boost::python::override::override(handle<> x)
```

AST · строки 91–93

```
92 Инициализирует — : object(x)
93 Пустое тело функции.
```

<a id="sym-1735854"></a>

## boost::python::override::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/override.hpp, строка 97 · function

```
detail::method_result boost::python::override::operator ()() const
```

AST · строки 97–105

```
99 Объявляет — detail::method_result x( PyObject_CallFunction( this->ptr() , const_cast<char*>("()") ));
104 Возвращает x
```

<a id="sym-1735855"></a>

## boost::python::api::proxy::proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/proxy.hpp, строка 20 · prototype

```
boost::python::api::proxy::proxy(object const & target,key_type const & key)
```

[Разбор связанной реализации](symbols-1736.md#sym-1735861)

<a id="sym-1735856"></a>

## boost::python::api::proxy::operator object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/proxy.hpp, строка 21 · prototype

```
boost::python::api::proxy::operator object() const
```

[Разбор связанной реализации](symbols-1736.md#sym-1735862)

<a id="sym-1735857"></a>

## boost::python::api::proxy::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/proxy.hpp, строка 24 · prototype

```
proxy const & boost::python::api::proxy::operator =(assignment_self) const
```

Комментарий исходника

```
to support a[b] = c[d]
```

<a id="sym-1735858"></a>

## boost::python::api::proxy::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/proxy.hpp, строка 27 · function

```
proxy const & boost::python::api::proxy::operator =(T const & rhs) const
```

Границы Ctags · строки 27–31

```
29 Вызывает Policies::set(m_target, m_key, object(rhs))
30 Возвращает *this
```

<a id="sym-1735859"></a>

## boost::python::api::proxy::del

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/proxy.hpp, строка 34 · prototype

```
void boost::python::api::proxy::del() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735860"></a>

## boost::python::api::del

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/proxy.hpp, строка 43 · function

```
void boost::python::api::del(proxy<T> const & x)
```

Передаёт управление x.del без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает x.del()
```

<a id="sym-1735861"></a>

## boost::python::api::proxy::proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/proxy.hpp, строка 53 · function

```
boost::python::api::proxy::proxy(object const & target,key_type const & key)
```

AST · строки 53–55

```
54 Инициализирует — : m_target(target), m_key(key)
55 Пустое тело функции.
```

<a id="sym-1735862"></a>

## boost::python::api::proxy::operator object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/proxy.hpp, строка 58 · function

```
boost::python::api::proxy::operator object() const
```

Возвращает результат Policies::get с аргументами m_target, m_key. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 58–61

```
60 Возвращает Policies::get(m_target, m_key)
```

<a id="sym-1735863"></a>

## boost::python::api::proxy::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/proxy.hpp, строка 65 · function

```
proxy<Policies> const & boost::python::api::proxy::operator =(typename proxy::assignment_self rhs) const
```

Границы Ctags · строки 65–68

```
67 Возвращает *this = python::object(rhs)
```

<a id="sym-1735864"></a>

## boost::python::api::proxy::del

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/proxy.hpp, строка 90 · function

```
boost::python::api::proxy::del() const
```

Передаёт управление Policies::del с аргументами m_target, m_key. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает Policies::del(m_target, m_key)
```

<a id="sym-1735865"></a>

## boost::python::pointer_wrapper::pointer_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/ptr.hpp, строка 24 · function

```
boost::python::pointer_wrapper::pointer_wrapper(Ptr x)
```

AST · строки 24–24

```
24 Инициализирует — : p_(x)
24 Пустое тело функции.
```

<a id="sym-1735866"></a>

## boost::python::pointer_wrapper::operator Ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/ptr.hpp, строка 25 · function

```
boost::python::pointer_wrapper::operator Ptr() const
```

Границы Ctags · строки 25–25

```
25 Возвращает p_
```

<a id="sym-1735867"></a>

## boost::python::pointer_wrapper::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/ptr.hpp, строка 26 · function

```
Ptr boost::python::pointer_wrapper::get() const
```

AST · строки 26–26

```
26 Возвращает p_
```

<a id="sym-1735868"></a>

## boost::python::ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/ptr.hpp, строка 32 · function

```
pointer_wrapper<T> boost::python::ptr(T t)
```

AST · строки 32–35

```
34 Возвращает pointer_wrapper<T>(t)
```

<a id="sym-1735869"></a>

## boost::python::detail::pure_virtual_called

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/pure_virtual.hpp, строка 25 · prototype

```
void BOOST_PYTHON_DECL boost::python::detail::pure_virtual_called()
```

Комментарий исходника

```
Raises a Python RuntimeError reporting that a pure virtual
function was called.
```

<a id="sym-1735870"></a>

## boost::python::detail::error_signature

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/pure_virtual.hpp, строка 50 · function

```
replace_front2<S,void,C &>::type boost::python::detail::error_signature(S)
```

AST · строки 50–54

```
52 Операция — typedef typename replace_front2<S,void,C&>::type r;
53 Возвращает r()
```

<a id="sym-1735871"></a>

## boost::python::detail::pure_virtual_visitor::pure_virtual_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/pure_virtual.hpp, строка 69 · function

```
boost::python::detail::pure_virtual_visitor::pure_virtual_visitor(PointerToMemberFunction pmf)
```

AST · строки 69–71

```
70 Инициализирует — : m_pmf(pmf)
71 Пустое тело функции.
```

<a id="sym-1735872"></a>

## boost::python::detail::pure_virtual_visitor::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/pure_virtual.hpp, строка 77 · function

```
void boost::python::detail::pure_virtual_visitor::visit(C_ & c,char const * name,Options & options) const
```

AST с фрагментами · строки 77–103

```
80 Вызывает BOOST_STATIC_ASSERT(!Options::has_default_implementation)
83 Вызывает c.def( name , m_pmf , options.doc() , options.keywords() , options.policies() )
91 Операция — typedef BOOST_DEDUCED_TYPENAME C_::metadata::held_type held_type;
94 Вызывает c.def( name , make_function( detail::nullary_function_adaptor<void(*)()>(pure_virtual_called) , default_call_policies() , options.keywords() , detail::error_signature<held_type>(detail::get_signature(m_pmf)) ) )
```

<a id="sym-1735873"></a>

## boost::python::pure_virtual

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/pure_virtual.hpp, строка 118 · function

```
detail::pure_virtual_visitor<PointerToMemberFunction> boost::python::pure_virtual(PointerToMemberFunction pmf)
```

AST · строки 118–121

```
120 Возвращает detail::pure_virtual_visitor<PointerToMemberFunction>(pmf)
```

<a id="sym-1735874"></a>

## boost::python::detail::raw_dispatcher::raw_dispatcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/raw_function.hpp, строка 25 · function

```
boost::python::detail::raw_dispatcher::raw_dispatcher(F f)
```

AST · строки 25–25

```
25 Инициализирует — : f(f)
25 Пустое тело функции.
```

<a id="sym-1735875"></a>

## boost::python::detail::raw_dispatcher::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/raw_function.hpp, строка 27 · function

```
PyObject * boost::python::detail::raw_dispatcher::operator ()(PyObject * args,PyObject * keywords)
```

AST · строки 27–37

```
29 Возвращает incref( object( f( tuple(borrowed_reference(args)) , keywords ? dict(borrowed_reference(keywords)) : dict() ) ).ptr() )
```

<a id="sym-1735876"></a>

## boost::python::detail::make_raw_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/raw_function.hpp, строка 43 · prototype

```
object BOOST_PYTHON_DECL boost::python::detail::make_raw_function(objects::py_function)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735877"></a>

## boost::python::raw_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/raw_function.hpp, строка 47 · function

```
object boost::python::raw_function(F f,std::size_t min_args=0)
```

AST · строки 47–57

```
49 Возвращает detail::make_raw_function( objects::py_function( detail::raw_dispatcher<F>(f) , mpl::vector1<PyObject*>() , min_args , (std::numeric_limits<unsigned>::max)() ) )
```

<a id="sym-1735878"></a>

## boost::python::incref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/refcount.hpp, строка 14 · function

```
T * boost::python::incref(T * p)
```

AST · строки 14–18

```
16 Вызывает Py_INCREF(python::upcast<PyObject>(p))
17 Возвращает p
```

<a id="sym-1735879"></a>

## boost::python::xincref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/refcount.hpp, строка 21 · function

```
T * boost::python::xincref(T * p)
```

AST · строки 21–25

```
23 Вызывает Py_XINCREF(python::upcast<PyObject>(p))
24 Возвращает p
```

<a id="sym-1735880"></a>

## boost::python::decref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/refcount.hpp, строка 28 · function

```
void boost::python::decref(T * p)
```

AST · строки 28–32

```
30 Вызывает assert( Py_REFCNT(python::upcast<PyObject>(p)) > 0 )
31 Вызывает Py_DECREF(python::upcast<PyObject>(p))
```

<a id="sym-1735881"></a>

## boost::python::xdecref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/refcount.hpp, строка 35 · function

```
void boost::python::xdecref(T * p)
```

AST · строки 35–39

```
37 Вызывает assert( !p || Py_REFCNT(python::upcast<PyObject>(p)) > 0 )
38 Вызывает Py_XDECREF(python::upcast<PyObject>(p))
```

<a id="sym-1735882"></a>

## boost::python::reference_existing_object::apply::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/reference_existing_object.hpp, строка 33 · prototype

```
boost::python::reference_existing_object::apply::BOOST_STATIC_CONSTANT(bool,ok=detail::is_pointer<T>::value||detail::is_reference<T>::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1735883"></a>

## boost::python::register_ptr_to_python

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/register_ptr_to_python.hpp, строка 15 · function

```
void boost::python::register_ptr_to_python()
```

AST · строки 15–25

```
17 Операция — typedef typename boost::python::pointee<P>::type X;
18 Вызывает objects::class_value_wrapper< P , objects::make_ptr_instance< X , objects::pointer_holder<P,X> > >()
```

<a id="sym-1735884"></a>

## boost::python::detail::return_none::apply::type::convertible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/return_arg.hpp, строка 42 · function

```
bool boost::python::detail::return_none::apply::type::convertible()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 42–45

```
44 Возвращает true
```

<a id="sym-1735885"></a>

## boost::python::detail::return_none::apply::type::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/return_arg.hpp, строка 47 · function

```
PyObject * boost::python::detail::return_none::apply::type::operator ()(typename value_arg<T>::type) const
```

Возвращает результат none без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает none()
```

<a id="sym-1735886"></a>

## boost::python::detail::return_none::apply::type::get_pytype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/return_arg.hpp, строка 52 · function

```
PyTypeObject const * boost::python::detail::return_none::apply::type::get_pytype() const
```

AST · строки 52–52

```
52 Возвращает converter::expected_pytype_for_arg<T>::get_pytype()
```

<a id="sym-1735887"></a>

## boost::python::return_arg::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/return_arg.hpp, строка 66 · prototype

```
boost::python::return_arg::BOOST_STATIC_CONSTANT(bool,legal=arg_pos>0)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1735888"></a>

## boost::python::return_arg::postcall

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/return_arg.hpp, строка 80 · function

```
PyObject * boost::python::return_arg::postcall(ArgumentPackage const & args,PyObject * result)
```

AST · строки 80–91

```
84 Вызывает BOOST_STATIC_ASSERT(arg_pos > 0)
86 Записывает в result значение Base::postcall(args,result)
87 Если (!result)
88   Возвращает 0
89 Вызывает Py_DECREF(result)
90 Возвращает incref( detail::get(mpl::int_<arg_pos-1>(),args) )
```

<a id="sym-1735889"></a>

## boost::python::return_internal_reference::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/return_internal_reference.hpp, строка 32 · prototype

```
boost::python::return_internal_reference::BOOST_STATIC_CONSTANT(bool,legal=owner_arg>0)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1735890"></a>

## boost::python::detail::opaque_pointee

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/return_opaque_pointer.hpp, строка 23 · function

```
void boost::python::detail::opaque_pointee(Pointee const volatile *)
```

Передаёт управление force_instantiate с аргументами opaque<Pointee>::instance. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает force_instantiate(opaque<Pointee>::instance)
```

<a id="sym-1735891"></a>

## boost::python::return_opaque_pointer::apply::type::type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/return_opaque_pointer.hpp, строка 41 · function

```
boost::python::return_opaque_pointer::apply::type::type()
```

AST · строки 41–41

```
41 Вызывает detail::opaque_pointee(R())
```

<a id="sym-1735892"></a>

## boost::python::scope::scope

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/scope.hpp, строка 25 · prototype

```
boost::python::scope::scope(scope const &)
```

[Разбор связанной реализации](symbols-1736.md#sym-1735900)

<a id="sym-1735893"></a>

## boost::python::scope::scope

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/scope.hpp, строка 26 · prototype

```
boost::python::scope::scope(object const &)
```

[Разбор связанной реализации](symbols-1736.md#sym-1735897)

<a id="sym-1735894"></a>

## boost::python::scope::scope

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/scope.hpp, строка 27 · prototype

```
boost::python::scope::scope()
```

[Разбор связанной реализации](symbols-1736.md#sym-1735898)

<a id="sym-1735895"></a>

## boost::python::scope::~scope

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/scope.hpp, строка 28 · prototype

```
boost::python::scope::~scope()
```

[Разбор связанной реализации](symbols-1736.md#sym-1735899)

<a id="sym-1735896"></a>

## boost::python::scope::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/scope.hpp, строка 34 · prototype

```
void boost::python::scope::operator =(scope const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735897"></a>

## boost::python::scope::scope

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/scope.hpp, строка 37 · function

```
boost::python::scope::scope(object const & new_scope)
```

AST · строки 37–42

```
38 Инициализирует — : object(new_scope) , m_previous_scope(detail::current_scope)
41 Записывает в detail::current_scope значение python::incref(new_scope.ptr())
```

<a id="sym-1735898"></a>

## boost::python::scope::scope

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/scope.hpp, строка 44 · function

```
boost::python::scope::scope()
```

AST · строки 44–50

```
45 Инициализирует — : object(detail::borrowed_reference( detail::current_scope ? detail::current_scope : Py_None )) , m_previous_scope(python::xincref(detail::current_scope))
49 Пустое тело функции.
```

<a id="sym-1735899"></a>

## boost::python::scope::~scope

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/scope.hpp, строка 52 · function

```
boost::python::scope::~scope()
```

AST · строки 52–56

```
54 Вызывает python::xdecref(detail::current_scope)
55 Записывает в detail::current_scope значение m_previous_scope
```

<a id="sym-1735900"></a>

## boost::python::scope::scope

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/scope.hpp, строка 68 · function

```
boost::python::scope::scope(scope const & new_scope)
```

AST · строки 68–73

```
69 Инициализирует — : object(new_scope) , m_previous_scope(detail::current_scope)
72 Записывает в detail::current_scope значение python::incref(new_scope.ptr())
```

<a id="sym-1735901"></a>

## BOOST_PYTHON_LIST_INC

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/signature.hpp, строка 192 · function

```
BOOST_PYTHON_LIST_INC(N)
```

Границы Ctags с фрагментами · строки 192–199

```
196 Возвращает BOOST_PYTHON_LIST_INC(N)< RT BOOST_PP_ENUM_TRAILING_PARAMS_Z(1, N, T) >()
```

<a id="sym-1735902"></a>

## BOOST_PYTHON_LIST_INC

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/signature.hpp, строка 216 · function

```
BOOST_PYTHON_LIST_INC(BOOST_PP_INC (N))
```

Границы Ctags с фрагментами · строки 216–223

```
220 Возвращает BOOST_PYTHON_LIST_INC(BOOST_PP_INC(N))< RT, ClassT& BOOST_PP_ENUM_TRAILING_PARAMS_Z(1, N, T) >()
```

<a id="sym-1735903"></a>

## BOOST_PYTHON_LIST_INC

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/signature.hpp, строка 231 · function

```
BOOST_PYTHON_LIST_INC(BOOST_PP_INC (N))
```

Границы Ctags с фрагментами · строки 231–246

```
241 Возвращает BOOST_PYTHON_LIST_INC(BOOST_PP_INC(N))< RT , BOOST_DEDUCED_TYPENAME most_derived<Target, ClassT>::type& BOOST_PP_ENUM_TRAILING_PARAMS_Z(1, N, T) >()
```

<a id="sym-1735904"></a>

## boost::python::detail::slice_base::start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/slice.hpp, строка 34 · prototype

```
object boost::python::detail::slice_base::start() const
```

Комментарий исходника

```
Get the Python objects associated with the slice.  In principle, these
may be any arbitrary Python type, but in practice they are usually
integers.  If one or more parameter is ommited in the Python expression
that created this slice, than that parameter is None here, and compares
equal to a default-constructed boost::python::object.
If a user-defined type wishes to support slicing, then support for the
special meaning associated with negative indices is up to the user.
```

<a id="sym-1735905"></a>

## boost::python::detail::slice_base::stop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/slice.hpp, строка 35 · prototype

```
object boost::python::detail::slice_base::stop() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735906"></a>

## boost::python::detail::slice_base::step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/slice.hpp, строка 36 · prototype

```
object boost::python::detail::slice_base::step() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735907"></a>

## boost::python::detail::slice_base::slice_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/slice.hpp, строка 39 · prototype

```
boost::python::detail::slice_base::slice_base(PyObject *,PyObject *,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735908"></a>

## boost::python::slice::slice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/slice.hpp, строка 50 · function

```
boost::python::slice::slice()
```

AST · строки 50–50

```
50 Инициализирует — : base(0,0,0)
50 Пустое тело функции.
```

<a id="sym-1735909"></a>

## boost::python::slice::slice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/slice.hpp, строка 55 · function

```
boost::python::slice::slice(Integer1 start,Integer2 stop)
```

AST · строки 55–57

```
56 Инициализирует — : base( object(start).ptr(), object(stop).ptr(), 0 )
57 Пустое тело функции.
```

<a id="sym-1735910"></a>

## boost::python::slice::slice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/slice.hpp, строка 60 · function

```
boost::python::slice::slice(Integer1 start,Integer2 stop,Integer3 stride)
```

AST · строки 60–62

```
61 Инициализирует — : base( object(start).ptr(), object(stop).ptr(), object(stride).ptr() )
62 Пустое тело функции.
```

<a id="sym-1735911"></a>

## boost::python::slice::get_indices

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/slice.hpp, строка 113 · function

```
slice::range<RandomAccessIterator> boost::python::slice::get_indices(const RandomAccessIterator & begin,const RandomAccessIterator & end) const
```

AST с фрагментами · строки 113–242

```
119 Объявляет — slice::range<RandomAccessIterator> ret;
121 Операция — typedef typename iterator_difference<RandomAccessIterator>::type difference_type;
122 Объявляет — difference_type max_dist = std::distance(begin, end);
124 Объявляет — object slice_start = this->start();
125 Объявляет — object slice_stop = this->stop();
126 Объявляет — object slice_step = this->step();
129 Если (slice_step == object())
130   Записывает в ret.step значение 1
132 Иначе
133   Записывает в ret.step значение extract<long>( slice_step)
134   Если (ret.step == 0)
135     Вызывает PyErr_SetString( PyExc_IndexError, "step size cannot be zero.")
136     Вызывает throw_error_already_set()
141 Если (slice_start == object())
142   Если (ret.step < 0)
143     Записывает в ret.start значение end
144     Операция — --ret.start
146   Иначе
147     Записывает в ret.start значение begin
149 Иначе
150   Объявляет — difference_type i = extract<long>( slice_start);
151   Если (i >= max_dist && ret.step > 0)
152     Выбрасывает исключение — throw std::invalid_argument( "Zero-length slice");
153   Если (i >= 0)
154     Записывает в ret.start значение begin
155     Вызывает BOOST_USING_STD_MIN()
156     Вызывает std::advance( ret.start, min BOOST_PREVENT_MACRO_SUBSTITUTION(i, max_dist-1))
158   Иначе
159     Если (i < -max_dist && ret.step < 0)
160       Выбрасывает исключение — throw std::invalid_argument( "Zero-length slice");
161     Записывает в ret.start значение end
163     Вызывает std::advance( ret.start, (-i < max_dist) ? i : -max_dist )
169 Если (slice_stop == object())
170   Если (ret.step < 0)
171     Записывает в ret.stop значение begin
173   Иначе
174     Записывает в ret.stop значение end
175     Вызывает std::advance( ret.stop, -1)
178 Иначе
179   Объявляет — difference_type i = extract<long>(slice_stop);
181   Если (ret.step < 0)
182     Если (i+1 >= max_dist || i == -1)
183       Выбрасывает исключение — throw std::invalid_argument( "Zero-length slice");
185     Если (i >= 0)
186       Записывает в ret.stop значение begin
187       Вызывает std::advance( ret.stop, i+1)
189     Иначе
190       Записывает в ret.stop значение end
191       Вызывает std::advance( ret.stop, (-i < max_dist) ? i : -max_dist)
194   Иначе
195     Если (i == 0 || -i >= max_dist)
196       Выбрасывает исключение — throw std::invalid_argument( "Zero-length slice");
198     Если (i > 0)
199       Записывает в ret.stop значение begin
200       Вызывает std::advance( ret.stop, (std::min)( i-1, max_dist-1))
202     Иначе
203       Записывает в ret.stop значение end
204       Вызывает std::advance( ret.stop, i-1)
214 Объявляет — typename iterator_difference<RandomAccessIterator>::type final_dist = std::distance( ret.start, ret.stop);
219 Если (final_dist == 0)
220   Возвращает ret
225 Если ((final_dist > 0) != (ret.step > 0))
226   Выбрасывает исключение — throw std::invalid_argument( "Zero-length slice.");
232 Если (final_dist < 0)
233   Объявляет — difference_type remainder = -final_dist % -ret.step;
234   Вызывает std::advance( ret.stop, remainder)
236 Иначе
237   Объявляет — difference_type remainder = final_dist % ret.step;
238   Вызывает std::advance( ret.stop, -remainder)
241 Возвращает ret
```

<a id="sym-1735912"></a>

## boost::python::slice::get_indicies

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/slice.hpp, строка 248 · function

```
slice::range<RandomAccessIterator> boost::python::slice::get_indicies(const RandomAccessIterator & begin,const RandomAccessIterator & end) const
```

Возвращает результат get_indices с аргументами begin, end. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 248–252

```
251 Возвращает get_indices(begin, end)
```

<a id="sym-1735913"></a>

## boost::python::api::slice_nil::slice_nil

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/slice_nil.hpp, строка 16 · function

```
boost::python::api::slice_nil::slice_nil()
```

AST · строки 16–16

```
16 Инициализирует — : object()
16 Пустое тело функции.
```

<a id="sym-1735914"></a>

## boost::python::stl_input_iterator::stl_input_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/stl_iterator.hpp, строка 27 · function

```
boost::python::stl_input_iterator::stl_input_iterator()
```

AST · строки 27–30

```
28 Инициализирует — : impl_()
29 Пустое тело функции.
```

<a id="sym-1735915"></a>

## boost::python::stl_input_iterator::stl_input_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/stl_iterator.hpp, строка 33 · function

```
boost::python::stl_input_iterator::stl_input_iterator(boost::python::object const & ob)
```

AST · строки 33–36

```
34 Инициализирует — : impl_(ob)
35 Пустое тело функции.
```

<a id="sym-1735916"></a>

## boost::python::stl_input_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/stl_iterator.hpp, строка 41 · function

```
void boost::python::stl_input_iterator::increment()
```

Передаёт управление this->impl_.increment без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает this->impl_.increment()
```

<a id="sym-1735917"></a>

## boost::python::stl_input_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/stl_iterator.hpp, строка 46 · function

```
ValueT boost::python::stl_input_iterator::dereference() const
```

AST · строки 46–49

```
48 Возвращает extract<ValueT>(this->impl_.current().get())()
```

<a id="sym-1735918"></a>

## boost::python::stl_input_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/stl_iterator.hpp, строка 51 · function

```
bool boost::python::stl_input_iterator::equal(stl_input_iterator<ValueT> const & that) const
```

Возвращает результат this->impl_.equal с аргументами that.impl_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает this->impl_.equal(that.impl_)
```

<a id="sym-1735919"></a>

## boost::python::detail::str_base::capitalize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 30 · prototype

```
str boost::python::detail::str_base::capitalize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735920"></a>

## boost::python::detail::str_base::center

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 32 · prototype

```
str boost::python::detail::str_base::center(object_cref width) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735921"></a>

## boost::python::detail::str_base::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 34 · prototype

```
long boost::python::detail::str_base::count(object_cref sub) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735922"></a>

## boost::python::detail::str_base::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 36 · prototype

```
long boost::python::detail::str_base::count(object_cref sub,object_cref start) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735923"></a>

## boost::python::detail::str_base::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 38 · prototype

```
long boost::python::detail::str_base::count(object_cref sub,object_cref start,object_cref end) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735924"></a>

## boost::python::detail::str_base::decode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 41 · prototype

```
object boost::python::detail::str_base::decode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735925"></a>

## boost::python::detail::str_base::decode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 42 · prototype

```
object boost::python::detail::str_base::decode(object_cref encoding) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735926"></a>

## boost::python::detail::str_base::decode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 44 · prototype

```
object boost::python::detail::str_base::decode(object_cref encoding,object_cref errors) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735927"></a>

## boost::python::detail::str_base::encode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 47 · prototype

```
object boost::python::detail::str_base::encode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735928"></a>

## boost::python::detail::str_base::encode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 48 · prototype

```
object boost::python::detail::str_base::encode(object_cref encoding) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735929"></a>

## boost::python::detail::str_base::encode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 49 · prototype

```
object boost::python::detail::str_base::encode(object_cref encoding,object_cref errors) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735930"></a>

## boost::python::detail::str_base::endswith

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 51 · prototype

```
bool boost::python::detail::str_base::endswith(object_cref suffix) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735931"></a>

## boost::python::detail::str_base::endswith

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 53 · prototype

```
bool boost::python::detail::str_base::endswith(object_cref suffix,object_cref start) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735932"></a>

## boost::python::detail::str_base::endswith

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 54 · prototype

```
bool boost::python::detail::str_base::endswith(object_cref suffix,object_cref start,object_cref end) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735933"></a>

## boost::python::detail::str_base::expandtabs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 56 · prototype

```
str boost::python::detail::str_base::expandtabs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735934"></a>

## boost::python::detail::str_base::expandtabs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 57 · prototype

```
str boost::python::detail::str_base::expandtabs(object_cref tabsize) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735935"></a>

## boost::python::detail::str_base::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 59 · prototype

```
long boost::python::detail::str_base::find(object_cref sub) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735936"></a>

## boost::python::detail::str_base::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 60 · prototype

```
long boost::python::detail::str_base::find(object_cref sub,object_cref start) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735937"></a>

## boost::python::detail::str_base::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 62 · prototype

```
long boost::python::detail::str_base::find(object_cref sub,object_cref start,object_cref end) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735938"></a>

## boost::python::detail::str_base::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 64 · prototype

```
long boost::python::detail::str_base::index(object_cref sub) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735939"></a>

## boost::python::detail::str_base::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 66 · prototype

```
long boost::python::detail::str_base::index(object_cref sub,object_cref start) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735940"></a>

## boost::python::detail::str_base::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 67 · prototype

```
long boost::python::detail::str_base::index(object_cref sub,object_cref start,object_cref end) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735941"></a>

## boost::python::detail::str_base::isalnum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 69 · prototype

```
bool boost::python::detail::str_base::isalnum() const
```

[Одноимённые определения макроса](macros.md#macro-2314)

<a id="sym-1735942"></a>

## boost::python::detail::str_base::isalpha

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 70 · prototype

```
bool boost::python::detail::str_base::isalpha() const
```

[Одноимённые определения макроса](macros.md#macro-2315)

<a id="sym-1735943"></a>

## boost::python::detail::str_base::isdigit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 71 · prototype

```
bool boost::python::detail::str_base::isdigit() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735944"></a>

## boost::python::detail::str_base::islower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 72 · prototype

```
bool boost::python::detail::str_base::islower() const
```

[Одноимённые определения макроса](macros.md#macro-2316)

<a id="sym-1735945"></a>

## boost::python::detail::str_base::isspace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 73 · prototype

```
bool boost::python::detail::str_base::isspace() const
```

[Одноимённые определения макроса](macros.md#macro-2317)

<a id="sym-1735946"></a>

## boost::python::detail::str_base::istitle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 74 · prototype

```
bool boost::python::detail::str_base::istitle() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735947"></a>

## boost::python::detail::str_base::isupper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 75 · prototype

```
bool boost::python::detail::str_base::isupper() const
```

[Одноимённые определения макроса](macros.md#macro-2318)

<a id="sym-1735948"></a>

## boost::python::detail::str_base::join

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 77 · prototype

```
str boost::python::detail::str_base::join(object_cref sequence) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735949"></a>

## boost::python::detail::str_base::ljust

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 79 · prototype

```
str boost::python::detail::str_base::ljust(object_cref width) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735950"></a>

## boost::python::detail::str_base::lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 80 · prototype

```
str boost::python::detail::str_base::lower() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735951"></a>

## boost::python::detail::str_base::lstrip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 81 · prototype

```
str boost::python::detail::str_base::lstrip() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735952"></a>

## boost::python::detail::str_base::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 83 · prototype

```
str boost::python::detail::str_base::replace(object_cref old,object_cref new_) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735953"></a>

## boost::python::detail::str_base::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 84 · prototype

```
str boost::python::detail::str_base::replace(object_cref old,object_cref new_,object_cref maxsplit) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735954"></a>

## boost::python::detail::str_base::rfind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 85 · prototype

```
long boost::python::detail::str_base::rfind(object_cref sub) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735955"></a>

## boost::python::detail::str_base::rfind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 87 · prototype

```
long boost::python::detail::str_base::rfind(object_cref sub,object_cref start) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735956"></a>

## boost::python::detail::str_base::rfind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 89 · prototype

```
long boost::python::detail::str_base::rfind(object_cref sub,object_cref start,object_cref end) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735957"></a>

## boost::python::detail::str_base::rindex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 90 · prototype

```
long boost::python::detail::str_base::rindex(object_cref sub) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735958"></a>

## boost::python::detail::str_base::rindex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 91 · prototype

```
long boost::python::detail::str_base::rindex(object_cref sub,object_cref start) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735959"></a>

## boost::python::detail::str_base::rindex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 94 · prototype

```
long boost::python::detail::str_base::rindex(object_cref sub,object_cref start,object_cref end) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735960"></a>

## boost::python::detail::str_base::rjust

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 96 · prototype

```
str boost::python::detail::str_base::rjust(object_cref width) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735961"></a>

## boost::python::detail::str_base::rstrip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 98 · prototype

```
str boost::python::detail::str_base::rstrip() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735962"></a>

## boost::python::detail::str_base::split

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 100 · prototype

```
list boost::python::detail::str_base::split() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735963"></a>

## boost::python::detail::str_base::split

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 101 · prototype

```
list boost::python::detail::str_base::split(object_cref sep) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735964"></a>

## boost::python::detail::str_base::split

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 103 · prototype

```
list boost::python::detail::str_base::split(object_cref sep,object_cref maxsplit) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735965"></a>

## boost::python::detail::str_base::splitlines

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 106 · prototype

```
list boost::python::detail::str_base::splitlines() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735966"></a>

## boost::python::detail::str_base::splitlines

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 107 · prototype

```
list boost::python::detail::str_base::splitlines(object_cref keepends) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735967"></a>

## boost::python::detail::str_base::startswith

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 109 · prototype

```
bool boost::python::detail::str_base::startswith(object_cref prefix) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735968"></a>

## boost::python::detail::str_base::startswith

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 112 · prototype

```
bool boost::python::detail::str_base::startswith(object_cref prefix,object_cref start) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735969"></a>

## boost::python::detail::str_base::startswith

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 113 · prototype

```
bool boost::python::detail::str_base::startswith(object_cref prefix,object_cref start,object_cref end) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735970"></a>

## boost::python::detail::str_base::strip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 115 · prototype

```
str boost::python::detail::str_base::strip() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735971"></a>

## boost::python::detail::str_base::swapcase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 116 · prototype

```
str boost::python::detail::str_base::swapcase() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735972"></a>

## boost::python::detail::str_base::title

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 117 · prototype

```
str boost::python::detail::str_base::title() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735973"></a>

## boost::python::detail::str_base::translate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 119 · prototype

```
str boost::python::detail::str_base::translate(object_cref table) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735974"></a>

## boost::python::detail::str_base::translate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 121 · prototype

```
str boost::python::detail::str_base::translate(object_cref table,object_cref deletechars) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735975"></a>

## boost::python::detail::str_base::upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 124 · prototype

```
str boost::python::detail::str_base::upper() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1735976"></a>

## boost::python::detail::str_base::str_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 127 · prototype

```
boost::python::detail::str_base::str_base()
```

Вхождение вызова · строки 127–127

```
127 В теле другой функции вызывается str_base(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1735977"></a>

## boost::python::detail::str_base::str_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 129 · prototype

```
boost::python::detail::str_base::str_base(const char * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735978"></a>

## boost::python::detail::str_base::str_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 131 · prototype

```
boost::python::detail::str_base::str_base(char const * start,char const * finish)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735979"></a>

## boost::python::detail::str_base::str_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 133 · prototype

```
boost::python::detail::str_base::str_base(char const * start,std::size_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735980"></a>

## boost::python::detail::str_base::str_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 135 · prototype

```
boost::python::detail::str_base::str_base(object_cref other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735981"></a>

## boost::python::detail::str_base::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 139 · prototype

```
new_reference boost::python::detail::str_base::call(object const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1735982"></a>

## boost::python::str::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 148 · function

```
boost::python::str::str()
```

AST · строки 148–148

```
148 Пустое тело функции.
```

<a id="sym-1735983"></a>

## boost::python::str::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 150 · function

```
boost::python::str::str(const char * s)
```

AST · строки 150–150

```
150 Инициализирует — : base(s)
150 Пустое тело функции.
```

<a id="sym-1735984"></a>

## boost::python::str::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 152 · function

```
boost::python::str::str(char const * start,char const * finish)
```

AST · строки 152–154

```
153 Инициализирует — : base(start, finish)
154 Пустое тело функции.
```

<a id="sym-1735985"></a>

## boost::python::str::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 156 · function

```
boost::python::str::str(char const * start,std::size_t length)
```

AST · строки 156–158

```
157 Инициализирует — : base(start, length)
158 Пустое тело функции.
```

<a id="sym-1735986"></a>

## boost::python::str::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 161 · function

```
boost::python::str::str(T const & other)
```

AST · строки 161–164

```
162 Инициализирует — : base(object(other))
163 Пустое тело функции.
```

<a id="sym-1735987"></a>

## boost::python::str::center

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 167 · function

```
str boost::python::str::center(T const & width) const
```

AST · строки 167–170

```
169 Возвращает base::center(object(width))
```

<a id="sym-1735988"></a>

## boost::python::str::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 173 · function

```
long boost::python::str::count(T const & sub) const
```

AST · строки 173–176

```
175 Возвращает base::count(object(sub))
```

<a id="sym-1735989"></a>

## boost::python::str::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 179 · function

```
long boost::python::str::count(T1 const & sub,T2 const & start) const
```

AST · строки 179–182

```
181 Возвращает base::count(object(sub), object(start))
```

<a id="sym-1735990"></a>

## boost::python::str::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 185 · function

```
long boost::python::str::count(T1 const & sub,T2 const & start,T3 const & end) const
```

AST · строки 185–188

```
187 Возвращает base::count(object(sub), object(start), object(end))
```

<a id="sym-1735991"></a>

## boost::python::str::decode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 191 · function

```
object boost::python::str::decode() const
```

Возвращает результат base::decode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–191

```
191 Возвращает base::decode()
```

<a id="sym-1735992"></a>

## boost::python::str::decode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 194 · function

```
object boost::python::str::decode(T const & encoding) const
```

AST · строки 194–197

```
196 Возвращает base::decode(object(encoding))
```

<a id="sym-1735993"></a>

## boost::python::str::decode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 200 · function

```
object boost::python::str::decode(T1 const & encoding,T2 const & errors) const
```

AST · строки 200–203

```
202 Возвращает base::decode(object(encoding),object(errors))
```

<a id="sym-1735994"></a>

## boost::python::str::encode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 206 · function

```
object boost::python::str::encode() const
```

Возвращает результат base::encode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–206

```
206 Возвращает base::encode()
```

<a id="sym-1735995"></a>

## boost::python::str::encode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 209 · function

```
object boost::python::str::encode(T const & encoding) const
```

AST · строки 209–212

```
211 Возвращает base::encode(object(encoding))
```

<a id="sym-1735996"></a>

## boost::python::str::encode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 215 · function

```
object boost::python::str::encode(T1 const & encoding,T2 const & errors) const
```

AST · строки 215–218

```
217 Возвращает base::encode(object(encoding),object(errors))
```

<a id="sym-1735997"></a>

## boost::python::str::endswith

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 221 · function

```
bool boost::python::str::endswith(T const & suffix) const
```

AST · строки 221–224

```
223 Возвращает base::endswith(object(suffix))
```

<a id="sym-1735998"></a>

## boost::python::str::endswith

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 227 · function

```
bool boost::python::str::endswith(T1 const & suffix,T2 const & start) const
```

AST · строки 227–230

```
229 Возвращает base::endswith(object(suffix), object(start))
```

<a id="sym-1735999"></a>

## boost::python::str::endswith

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 233 · function

```
bool boost::python::str::endswith(T1 const & suffix,T2 const & start,T3 const & end) const
```

AST · строки 233–236

```
235 Возвращает base::endswith(object(suffix), object(start), object(end))
```

<a id="sym-1736000"></a>

## boost::python::str::expandtabs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/python/str.hpp, строка 238 · function

```
str boost::python::str::expandtabs() const
```

Возвращает результат base::expandtabs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–238

```
238 Возвращает base::expandtabs()
```

