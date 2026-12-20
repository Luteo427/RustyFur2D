# Записи 1681001–1682000

[По модулям](README.md) · [Предыдущий том](symbols-1681.md) · [Следующий том](symbols-1683.md)

<a id="sym-1681001"></a>

## boost::lambda::constructor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/construct.hpp, строка 87 · function

```
T boost::lambda::constructor::operator ()(A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6,A7 & a7,A8 & a8,A9 & a9) const
```

Возвращает результат T с аргументами a1, a2, a3, a4, a5, a6, a7, a8, a9. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–89

```
88 Возвращает T(a1, a2, a3, a4, a5, a6, a7, a8, a9)
```

<a id="sym-1681002"></a>

## boost::lambda::constructor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/construct.hpp, строка 92 · function

```
T boost::lambda::constructor::operator ()(A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6,A7 & a7,A8 & a8,A9 & a9,A10 & a10) const
```

Возвращает результат T с аргументами a1, a2, a3, a4, a5, a6, a7, a8, a9, a10. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–94

```
93 Возвращает T(a1, a2, a3, a4, a5, a6, a7, a8, a9, a10)
```

<a id="sym-1681003"></a>

## boost::lambda::detail::destructor_helper::exec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/construct.hpp, строка 111 · function

```
void boost::lambda::detail::destructor_helper::exec(A1 & a1)
```

AST · строки 111–115

```
113 Операция — typedef typename boost::remove_cv<A1>::type plainA1;
114 Вызывает a1.~plainA1()
```

<a id="sym-1681004"></a>

## boost::lambda::detail::destructor_helper::exec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/construct.hpp, строка 122 · function

```
void boost::lambda::detail::destructor_helper::exec(A1 * a1)
```

AST · строки 122–125

```
123 Операция — typedef typename boost::remove_cv<A1>::type plainA1;
124 Вызывает (*a1).~plainA1()
```

<a id="sym-1681005"></a>

## boost::lambda::destructor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/construct.hpp, строка 136 · function

```
void boost::lambda::destructor::operator ()(A1 & a1) const
```

AST · строки 136–139

```
137 Операция — typedef typename boost::remove_cv<A1>::type plainA1;
138 Вызывает detail::destructor_helper<boost::is_pointer<plainA1>::value>::exec(a1)
```

<a id="sym-1681006"></a>

## boost::lambda::new_ptr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/construct.hpp, строка 154 · function

```
T * boost::lambda::new_ptr::operator ()(Args &&...args) const
```

AST · строки 154–156

```
155 Возвращает new T(std::forward<Args>(args)...)
```

<a id="sym-1681007"></a>

## boost::lambda::new_ptr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/construct.hpp, строка 158 · function

```
T * boost::lambda::new_ptr::operator ()() const
```

AST · строки 158–160

```
159 Возвращает new T()
```

<a id="sym-1681008"></a>

## boost::lambda::new_ptr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/construct.hpp, строка 163 · function

```
T * boost::lambda::new_ptr::operator ()(A1 & a1) const
```

AST · строки 163–165

```
164 Возвращает new T(a1)
```

<a id="sym-1681009"></a>

## boost::lambda::new_ptr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/construct.hpp, строка 168 · function

```
T * boost::lambda::new_ptr::operator ()(A1 & a1,A2 & a2) const
```

AST · строки 168–170

```
169 Возвращает new T(a1, a2)
```

<a id="sym-1681010"></a>

## boost::lambda::new_ptr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/construct.hpp, строка 173 · function

```
T * boost::lambda::new_ptr::operator ()(A1 & a1,A2 & a2,A3 & a3) const
```

AST · строки 173–175

```
174 Возвращает new T(a1, a2, a3)
```

<a id="sym-1681011"></a>

## boost::lambda::new_ptr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/construct.hpp, строка 178 · function

```
T * boost::lambda::new_ptr::operator ()(A1 & a1,A2 & a2,A3 & a3,A4 & a4) const
```

AST · строки 178–180

```
179 Возвращает new T(a1, a2, a3, a4)
```

<a id="sym-1681012"></a>

## boost::lambda::new_ptr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/construct.hpp, строка 183 · function

```
T * boost::lambda::new_ptr::operator ()(A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5) const
```

AST · строки 183–185

```
184 Возвращает new T(a1, a2, a3, a4, a5)
```

<a id="sym-1681013"></a>

## boost::lambda::new_ptr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/construct.hpp, строка 188 · function

```
T * boost::lambda::new_ptr::operator ()(A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6) const
```

AST · строки 188–190

```
189 Возвращает new T(a1, a2, a3, a4, a5, a6)
```

<a id="sym-1681014"></a>

## boost::lambda::new_ptr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/construct.hpp, строка 193 · function

```
T * boost::lambda::new_ptr::operator ()(A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6,A7 & a7) const
```

AST · строки 193–195

```
194 Возвращает new T(a1, a2, a3, a4, a5, a6, a7)
```

<a id="sym-1681015"></a>

## boost::lambda::new_ptr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/construct.hpp, строка 198 · function

```
T * boost::lambda::new_ptr::operator ()(A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6,A7 & a7,A8 & a8) const
```

AST · строки 198–200

```
199 Возвращает new T(a1, a2, a3, a4, a5, a6, a7, a8)
```

<a id="sym-1681016"></a>

## boost::lambda::new_ptr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/construct.hpp, строка 203 · function

```
T * boost::lambda::new_ptr::operator ()(A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6,A7 & a7,A8 & a8,A9 & a9) const
```

AST · строки 203–205

```
204 Возвращает new T(a1, a2, a3, a4, a5, a6, a7, a8, a9)
```

<a id="sym-1681017"></a>

## boost::lambda::new_ptr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/construct.hpp, строка 208 · function

```
T * boost::lambda::new_ptr::operator ()(A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6,A7 & a7,A8 & a8,A9 & a9,A10 & a10) const
```

AST · строки 208–210

```
209 Возвращает new T(a1, a2, a3, a4, a5, a6, a7, a8, a9, a10)
```

<a id="sym-1681018"></a>

## boost::lambda::delete_ptr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/construct.hpp, строка 222 · function

```
void boost::lambda::delete_ptr::operator ()(A1 & a1) const
```

AST · строки 222–224

```
223 Операция — delete a1
```

<a id="sym-1681019"></a>

## boost::lambda::new_array::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/construct.hpp, строка 235 · function

```
T * boost::lambda::new_array::operator ()(int size) const
```

AST · строки 235–237

```
236 Возвращает new T[size]
```

<a id="sym-1681020"></a>

## boost::lambda::delete_array::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/construct.hpp, строка 248 · function

```
void boost::lambda::delete_array::operator ()(A1 & a1) const
```

AST · строки 248–250

```
249 Операция — delete[] a1
```

<a id="sym-1681021"></a>

## boost::lambda::is_protectable::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/actions.hpp, строка 45 · prototype

```
boost::lambda::is_protectable::BOOST_STATIC_CONSTANT(bool,value=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681022"></a>

## boost::lambda::is_protectable::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/actions.hpp, строка 52 · prototype

```
boost::lambda::is_protectable::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681023"></a>

## boost::lambda::function_action::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/actions.hpp, строка 76 · function

```
RET boost::lambda::function_action::apply(A1 & a1)
```

AST · строки 76–79

```
77 Возвращает function_adaptor<typename boost::remove_cv<A1>::type>:: template apply<RET>(a1)
```

<a id="sym-1681024"></a>

## boost::lambda::function_action::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/actions.hpp, строка 85 · function

```
RET boost::lambda::function_action::apply(A1 & a1,A2 & a2)
```

AST · строки 85–88

```
86 Возвращает function_adaptor<typename boost::remove_cv<A1>::type>:: template apply<RET>(a1, a2)
```

<a id="sym-1681025"></a>

## boost::lambda::function_action::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/actions.hpp, строка 94 · function

```
RET boost::lambda::function_action::apply(A1 & a1,A2 & a2,A3 & a3)
```

AST · строки 94–97

```
95 Возвращает function_adaptor<typename boost::remove_cv<A1>::type>:: template apply<RET>(a1, a2, a3)
```

<a id="sym-1681026"></a>

## boost::lambda::function_action::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/actions.hpp, строка 103 · function

```
RET boost::lambda::function_action::apply(A1 & a1,A2 & a2,A3 & a3,A4 & a4)
```

AST · строки 103–106

```
104 Возвращает function_adaptor<typename boost::remove_cv<A1>::type>:: template apply<RET>(a1, a2, a3, a4)
```

<a id="sym-1681027"></a>

## boost::lambda::function_action::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/actions.hpp, строка 112 · function

```
RET boost::lambda::function_action::apply(A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5)
```

AST · строки 112–115

```
113 Возвращает function_adaptor<typename boost::remove_cv<A1>::type>:: template apply<RET>(a1, a2, a3, a4, a5)
```

<a id="sym-1681028"></a>

## boost::lambda::function_action::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/actions.hpp, строка 122 · function

```
RET boost::lambda::function_action::apply(A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6)
```

AST · строки 122–125

```
123 Возвращает function_adaptor<typename boost::remove_cv<A1>::type>:: template apply<RET>(a1, a2, a3, a4, a5, a6)
```

<a id="sym-1681029"></a>

## boost::lambda::function_action::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/actions.hpp, строка 132 · function

```
RET boost::lambda::function_action::apply(A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6,A7 & a7)
```

AST · строки 132–135

```
133 Возвращает function_adaptor<typename boost::remove_cv<A1>::type>:: template apply<RET>(a1, a2, a3, a4, a5, a6, a7)
```

<a id="sym-1681030"></a>

## boost::lambda::function_action::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/actions.hpp, строка 142 · function

```
RET boost::lambda::function_action::apply(A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6,A7 & a7,A8 & a8)
```

AST · строки 142–146

```
144 Возвращает function_adaptor<typename boost::remove_cv<A1>::type>:: template apply<RET>(a1, a2, a3, a4, a5, a6, a7, a8)
```

<a id="sym-1681031"></a>

## boost::lambda::function_action::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/actions.hpp, строка 153 · function

```
RET boost::lambda::function_action::apply(A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6,A7 & a7,A8 & a8,A9 & a9)
```

AST · строки 153–157

```
155 Возвращает function_adaptor<typename boost::remove_cv<A1>::type>:: template apply<RET>(a1, a2, a3, a4, a5, a6, a7, a8, a9)
```

<a id="sym-1681032"></a>

## boost::lambda::function_action::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/actions.hpp, строка 164 · function

```
RET boost::lambda::function_action::apply(A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6,A7 & a7,A8 & a8,A9 & a9,A10 & a10)
```

AST · строки 164–168

```
166 Возвращает function_adaptor<typename boost::remove_cv<A1>::type>:: template apply<RET>(a1, a2, a3, a4, a5, a6, a7, a8, a9, a10)
```

<a id="sym-1681033"></a>

## boost::lambda::get_arity::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/arity_code.hpp, строка 49 · prototype

```
boost::lambda::get_arity::BOOST_STATIC_CONSTANT(int,value=detail::get_arity_<typename boost::remove_cv<typename boost::remove_reference<T>::type>::type>::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681034"></a>

## boost::lambda::detail::get_arity_::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/arity_code.hpp, строка 57 · prototype

```
boost::lambda::detail::get_arity_::BOOST_STATIC_CONSTANT(int,value=0)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681035"></a>

## boost::lambda::detail::get_arity_::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/arity_code.hpp, строка 62 · prototype

```
boost::lambda::detail::get_arity_::BOOST_STATIC_CONSTANT(int,value=get_arity<T>::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681036"></a>

## boost::lambda::detail::get_arity_::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/arity_code.hpp, строка 67 · prototype

```
boost::lambda::detail::get_arity_::BOOST_STATIC_CONSTANT(int,value=get_tuple_arity<Args>::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681037"></a>

## boost::lambda::detail::get_arity_::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/arity_code.hpp, строка 72 · prototype

```
boost::lambda::detail::get_arity_::BOOST_STATIC_CONSTANT(int,value=I)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681038"></a>

## boost::lambda::get_tuple_arity::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/arity_code.hpp, строка 79 · prototype

```
boost::lambda::get_tuple_arity::BOOST_STATIC_CONSTANT(int,value=get_arity<typename T::head_type>::value|get_tuple_arity<typename T::tail_type>::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681039"></a>

## boost::lambda::get_tuple_arity::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/arity_code.hpp, строка 85 · prototype

```
boost::lambda::get_tuple_arity::BOOST_STATIC_CONSTANT(int,value=0)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681040"></a>

## boost::lambda::has_placeholder::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/arity_code.hpp, строка 93 · prototype

```
boost::lambda::has_placeholder::BOOST_STATIC_CONSTANT(bool,value=(get_arity<T>::value & I)!=0)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681041"></a>

## boost::lambda::includes_placeholder::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/arity_code.hpp, строка 98 · prototype

```
boost::lambda::includes_placeholder::BOOST_STATIC_CONSTANT(bool,value=(J & I)!=0)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681042"></a>

## boost::lambda::lacks_placeholder::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/arity_code.hpp, строка 103 · prototype

```
boost::lambda::lacks_placeholder::BOOST_STATIC_CONSTANT(bool,value=((J & I)==0))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681043"></a>

## boost::lambda::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/bind_functions.hpp, строка 49 · function

```
const lambda_functor<lambda_functor_base<action<1,function_action<1,Result>>,typename detail::bind_tuple_mapper<Result (&)()>::type>> boost::lambda::bind(Result (& a1)())
```

AST с фрагментами · строки 49–58

```
50 Возвращает lambda_functor_base< action<1, function_action<1, Result> >, typename detail::bind_tuple_mapper<Result(&)()>::type > ( typename detail::bind_tuple_mapper<Result(&)()>::type (a1) )
```

<a id="sym-1681044"></a>

## boost::lambda::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/bind_functions.hpp, строка 71 · function

```
const lambda_functor<lambda_functor_base<action<1,function_action<1>>,typename detail::bind_tuple_mapper<const Arg1>::type>> boost::lambda::bind(const Arg1 & a1)
```

AST с фрагментами · строки 71–80

```
72 Возвращает lambda_functor_base< action<1, function_action<1> >, typename detail::bind_tuple_mapper<const Arg1>::type > ( typename detail::bind_tuple_mapper<const Arg1>::type (a1) )
```

<a id="sym-1681045"></a>

## boost::lambda::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/bind_functions.hpp, строка 91 · function

```
const lambda_functor<lambda_functor_base<action<1,function_action<1,Result>>,typename detail::bind_tuple_mapper<const Arg1>::type>> boost::lambda::bind(const Arg1 & a1)
```

AST с фрагментами · строки 91–100

```
92 Возвращает lambda_functor_base< action<1, function_action<1, Result> >, typename detail::bind_tuple_mapper<const Arg1>::type > ( typename detail::bind_tuple_mapper<const Arg1>::type (a1) )
```

<a id="sym-1681046"></a>

## boost::lambda::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/bind_functions.hpp, строка 115 · function

```
boost::lambda::bind(const Arg1 & a1)
```

AST с фрагментами · строки 115–128

```
116 Возвращает lambda_functor_base< action<1, function_action<1> >, typename detail::bind_tuple_mapper< typename detail::constify_non_funcs<Arg1>::type >::type > ( typename detail::bind_tuple_mapper< typename detail::constify_non_funcs<Arg1>::type >::type (a1) )
```

<a id="sym-1681047"></a>

## boost::lambda::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/bind_functions.hpp, строка 141 · function

```
boost::lambda::bind(const Arg1 & a1)
```

AST с фрагментами · строки 141–154

```
142 Возвращает lambda_functor_base< action<1, function_action<1, Result> >, typename detail::bind_tuple_mapper< typename detail::constify_non_funcs<Arg1>::type >::type > ( typename detail::bind_tuple_mapper< typename detail::constify_non_funcs<Arg1>::type >::type (a1) )
```

<a id="sym-1681048"></a>

## boost::lambda::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/bind_functions.hpp, строка 165 · function

```
const lambda_functor<lambda_functor_base<action<1,function_action<1,Result>>,typename detail::bind_tuple_mapper<Result (*)()>::type>> boost::lambda::bind(Result (* const & a1)())
```

AST с фрагментами · строки 165–174

```
166 Возвращает lambda_functor_base< action<1, function_action<1, Result> >, typename detail::bind_tuple_mapper<Result(*)()>::type > ( typename detail::bind_tuple_mapper<Result(*)()>::type (a1) )
```

<a id="sym-1681049"></a>

## boost::lambda::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/bind_functions.hpp, строка 190 · function

```
boost::lambda::bind(Result (& a1)(Par1),const Arg2 & a2)
```

AST с фрагментами · строки 190–199

```
191 Возвращает lambda_functor_base< action<2, function_action<2, Result> >, typename detail::bind_tuple_mapper<Result(&)(Par1), const Arg2>::type > ( typename detail::bind_tuple_mapper<Result(&)(Par1), const Arg2>::type (a1, a2) )
```

<a id="sym-1681050"></a>

## boost::lambda::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/bind_functions.hpp, строка 212 · function

```
const lambda_functor<lambda_functor_base<action<2,function_action<2>>,typename detail::bind_tuple_mapper<const Arg1,const Arg2>::type>> boost::lambda::bind(const Arg1 & a1,const Arg2 & a2)
```

AST с фрагментами · строки 212–221

```
213 Возвращает lambda_functor_base< action<2, function_action<2> >, typename detail::bind_tuple_mapper<const Arg1, const Arg2>::type > ( typename detail::bind_tuple_mapper<const Arg1, const Arg2>::type (a1, a2) )
```

<a id="sym-1681051"></a>

## boost::lambda::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/bind_functions.hpp, строка 232 · function

```
boost::lambda::bind(const Arg1 & a1,const Arg2 & a2)
```

AST с фрагментами · строки 232–241

```
233 Возвращает lambda_functor_base< action<2, function_action<2, Result> >, typename detail::bind_tuple_mapper<const Arg1, const Arg2>::type > ( typename detail::bind_tuple_mapper<const Arg1, const Arg2>::type (a1, a2) )
```

<a id="sym-1681052"></a>

## boost::lambda::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/bind_functions.hpp, строка 256 · function

```
boost::lambda::bind(const Arg1 & a1,const Arg2 & a2)
```

AST с фрагментами · строки 256–269

```
257 Возвращает lambda_functor_base< action<2, function_action<2> >, typename detail::bind_tuple_mapper< typename detail::constify_non_funcs<Arg1>::type, const Arg2 >::type > ( typename detail::bind_tuple_mapper< typename detail::constify_non_funcs<Arg1>::type, const Arg2 >::type (a1, a2) )
```

<a id="sym-1681053"></a>

## boost::lambda::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/bind_functions.hpp, строка 282 · function

```
boost::lambda::bind(const Arg1 & a1,const Arg2 & a2)
```

AST с фрагментами · строки 282–295

```
283 Возвращает lambda_functor_base< action<2, function_action<2, Result> >, typename detail::bind_tuple_mapper< typename detail::constify_non_funcs<Arg1>::type, const Arg2 >::type > ( typename detail::bind_tuple_mapper< typename detail::constify_non_funcs<Arg1>::type, const Arg2 >::type (a1, a2) )
```

<a id="sym-1681054"></a>

## boost::lambda::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/bind_functions.hpp, строка 306 · function

```
boost::lambda::bind(Result (* const & a1)(Par1),const Arg2 & a2)
```

AST с фрагментами · строки 306–315

```
307 Возвращает lambda_functor_base< action<2, function_action<2, Result> >, typename detail::bind_tuple_mapper<Result(*)(Par1), const Arg2>::type > ( typename detail::bind_tuple_mapper<Result(*)(Par1), const Arg2>::type (a1, a2) )
```

<a id="sym-1681055"></a>

## boost::lambda::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/bind_functions.hpp, строка 333 · function

```
boost::lambda::bind(Result (& a1)(Par1,Par2),const Arg2 & a2,const Arg3 & a3)
```

AST с фрагментами · строки 333–346

```
334 Возвращает lambda_functor_base< action<3, function_action<3, Result> >, typename detail::bind_tuple_mapper< Result(&)(Par1, Par2), const Arg2, const Arg3 >::type > ( typename detail::bind_tuple_mapper< Result(&)(Par1, Par2), const Arg2, const Arg3 >::type (a1, a2, a3) )
```

<a id="sym-1681056"></a>

## boost::lambda::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/bind_functions.hpp, строка 361 · function

```
boost::lambda::bind(const Arg1 & a1,const Arg2 & a2,const Arg3 & a3)
```

AST с фрагментами · строки 361–374

```
362 Возвращает lambda_functor_base< action<3, function_action<3> >, typename detail::bind_tuple_mapper< const Arg1, const Arg2, const Arg3 >::type > ( typename detail::bind_tuple_mapper< const Arg1, const Arg2, const Arg3 >::type (a1, a2, a3) )
```

<a id="sym-1681057"></a>

## boost::lambda::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/bind_functions.hpp, строка 387 · function

```
boost::lambda::bind(const Arg1 & a1,const Arg2 & a2,const Arg3 & a3)
```

AST с фрагментами · строки 387–400

```
388 Возвращает lambda_functor_base< action<3, function_action<3, Result> >, typename detail::bind_tuple_mapper< const Arg1, const Arg2, const Arg3 >::type > ( typename detail::bind_tuple_mapper< const Arg1, const Arg2, const Arg3 >::type (a1, a2, a3) )
```

<a id="sym-1681058"></a>

## boost::lambda::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/bind_functions.hpp, строка 415 · function

```
boost::lambda::bind(const Arg1 & a1,const Arg2 & a2,const Arg3 & a3)
```

AST с фрагментами · строки 415–430

```
416 Возвращает lambda_functor_base< action<3, function_action<3> >, typename detail::bind_tuple_mapper< typename detail::constify_non_funcs<Arg1>::type, const Arg2, const Arg3 >::type > ( typename detail::bind_tuple_mapper< typename detail::constify_non_funcs<Arg1>::type, const Arg2, const Arg3 >::type (a1, a2, a3) )
```

<a id="sym-1681059"></a>

## boost::lambda::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/bind_functions.hpp, строка 443 · function

```
boost::lambda::bind(const Arg1 & a1,const Arg2 & a2,const Arg3 & a3)
```

AST с фрагментами · строки 443–458

```
444 Возвращает lambda_functor_base< action<3, function_action<3, Result> >, typename detail::bind_tuple_mapper< typename detail::constify_non_funcs<Arg1>::type, const Arg2, const Arg3 >::type > ( typename detail::bind_tuple_mapper< typename detail::constify_non_funcs<Arg1>::type, const Arg2, const Arg3 >::type (a1, a2, a3) )
```

<a id="sym-1681060"></a>

## boost::lambda::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/bind_functions.hpp, строка 471 · function

```
boost::lambda::bind(Result (* const & a1)(Par1,Par2),const Arg2 & a2,const Arg3 & a3)
```

AST с фрагментами · строки 471–484

```
472 Возвращает lambda_functor_base< action<3, function_action<3, Result> >, typename detail::bind_tuple_mapper< Result(*)(Par1, Par2), const Arg2, const Arg3 >::type > ( typename detail::bind_tuple_mapper< Result(*)(Par1, Par2), const Arg2, const Arg3 >::type (a1, a2, a3) )
```

<a id="sym-1681061"></a>

## boost::lambda::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/bind_functions.hpp, строка 503 · function

```
boost::lambda::bind(Result (& a1)(Par1,Par2,Par3),const Arg2 & a2,const Arg3 & a3,const Arg4 & a4)
```

AST с фрагментами · строки 503–517

```
505 Возвращает lambda_functor_base< action<4, function_action<4, Result> >, typename detail::bind_tuple_mapper< Result(&)(Par1, Par2, Par3), const Arg2, const Arg3, const Arg4 >::type > ( typename detail::bind_tuple_mapper< Result(&)(Par1, Par2, Par3), const Arg2, const Arg3, const Arg4 >::type (a1, a2, a3, a4) )
```

<a id="sym-1681062"></a>

## boost::lambda::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/bind_functions.hpp, строка 532 · function

```
boost::lambda::bind(const Arg1 & a1,const Arg2 & a2,const Arg3 & a3,const Arg4 & a4)
```

AST с фрагментами · строки 532–545

```
533 Возвращает lambda_functor_base< action<4, function_action<4> >, typename detail::bind_tuple_mapper< const Arg1, const Arg2, const Arg3, const Arg4 >::type > ( typename detail::bind_tuple_mapper< const Arg1, const Arg2, const Arg3, const Arg4 >::type (a1, a2, a3, a4) )
```

<a id="sym-1681063"></a>

## boost::lambda::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/bind_functions.hpp, строка 558 · function

```
boost::lambda::bind(const Arg1 & a1,const Arg2 & a2,const Arg3 & a3,const Arg4 & a4)
```

AST с фрагментами · строки 558–571

```
559 Возвращает lambda_functor_base< action<4, function_action<4, Result> >, typename detail::bind_tuple_mapper< const Arg1, const Arg2, const Arg3, const Arg4 >::type > ( typename detail::bind_tuple_mapper< const Arg1, const Arg2, const Arg3, const Arg4 >::type (a1, a2, a3, a4) )
```

<a id="sym-1681064"></a>

## boost::lambda::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/bind_functions.hpp, строка 587 · function

```
boost::lambda::bind(const Arg1 & a1,const Arg2 & a2,const Arg3 & a3,const Arg4 & a4)
```

AST с фрагментами · строки 587–602

```
588 Возвращает lambda_functor_base< action<4, function_action<4> >, typename detail::bind_tuple_mapper< typename detail::constify_non_funcs<Arg1>::type, const Arg2, const Arg3, const Arg4 >::type > ( typename detail::bind_tuple_mapper< typename detail::constify_non_funcs<Arg1>::type, const Arg2, const Arg3, const Arg4 >::type (a1, a2, a3, a4) )
```

<a id="sym-1681065"></a>

## boost::lambda::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/bind_functions.hpp, строка 616 · function

```
boost::lambda::bind(const Arg1 & a1,const Arg2 & a2,const Arg3 & a3,const Arg4 & a4)
```

AST с фрагментами · строки 616–631

```
617 Возвращает lambda_functor_base< action<4, function_action<4, Result> >, typename detail::bind_tuple_mapper< typename detail::constify_non_funcs<Arg1>::type, const Arg2, const Arg3, const Arg4 >::type > ( typename detail::bind_tuple_mapper< typename detail::constify_non_funcs<Arg1>::type, const Arg2, const Arg3, const Arg4 >::type (a1, a2, a3, a4) )
```

<a id="sym-1681066"></a>

## boost::lambda::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/bind_functions.hpp, строка 645 · function

```
boost::lambda::bind(Result (* const & a1)(Par1,Par2,Par3),const Arg2 & a2,const Arg3 & a3,const Arg4 & a4)
```

AST с фрагментами · строки 645–659

```
647 Возвращает lambda_functor_base< action<4, function_action<4, Result> >, typename detail::bind_tuple_mapper< Result(*)(Par1, Par2, Par3), const Arg2, const Arg3, const Arg4 >::type > ( typename detail::bind_tuple_mapper< Result(*)(Par1, Par2, Par3), const Arg2, const Arg3, const Arg4 >::type (a1, a2, a3, a4) )
```

<a id="sym-1681067"></a>

## boost::lambda::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/bind_functions.hpp, строка 679 · function

```
boost::lambda::bind(Result (& a1)(Par1,Par2,Par3,Par4),const Arg2 & a2,const Arg3 & a3,const Arg4 & a4,const Arg5 & a5)
```

AST с фрагментами · строки 679–695

```
681 Возвращает lambda_functor_base< action<5, function_action<5, Result> >, typename detail::bind_tuple_mapper< Result(&)(Par1, Par2, Par3, Par4), const Arg2, const Arg3, const Arg4, const Arg5 >::type > ( typename detail::bind_tuple_mapper< Result(&)(Par1, Par2, Par3, Par4), const Arg2, const Arg3, const Arg4, const Arg5 >::type (a1, a2, a3, a4, a5) )
```

<a id="sym-1681068"></a>

## boost::lambda::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/bind_functions.hpp, строка 710 · function

```
boost::lambda::bind(const Arg1 & a1,const Arg2 & a2,const Arg3 & a3,const Arg4 & a4,const Arg5 & a5)
```

AST с фрагментами · строки 710–724

```
712 Возвращает lambda_functor_base< action<5, function_action<5> >, typename detail::bind_tuple_mapper< const Arg1, const Arg2, const Arg3, const Arg4, const Arg5 >::type > ( typename detail::bind_tuple_mapper< const Arg1, const Arg2, const Arg3, const Arg4, const Arg5 >::type (a1, a2, a3, a4, a5) )
```

<a id="sym-1681069"></a>

## boost::lambda::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/bind_functions.hpp, строка 738 · function

```
boost::lambda::bind(const Arg1 & a1,const Arg2 & a2,const Arg3 & a3,const Arg4 & a4,const Arg5 & a5)
```

AST с фрагментами · строки 738–752

```
740 Возвращает lambda_functor_base< action<5, function_action<5, Result> >, typename detail::bind_tuple_mapper< const Arg1, const Arg2, const Arg3, const Arg4, const Arg5 >::type > ( typename detail::bind_tuple_mapper< const Arg1, const Arg2, const Arg3, const Arg4, const Arg5 >::type (a1, a2, a3, a4, a5) )
```

<a id="sym-1681070"></a>

## boost::lambda::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/bind_functions.hpp, строка 768 · function

```
boost::lambda::bind(const Arg1 & a1,const Arg2 & a2,const Arg3 & a3,const Arg4 & a4,const Arg5 & a5)
```

AST с фрагментами · строки 768–784

```
770 Возвращает lambda_functor_base< action<5, function_action<5> >, typename detail::bind_tuple_mapper< typename detail::constify_non_funcs<Arg1>::type, const Arg2, const Arg3, const Arg4, const Arg5 >::type > ( typename detail::bind_tuple_mapper< typename detail::constify_non_funcs<Arg1>::type, const Arg2, const Arg3, const Arg4, const Arg5 >::type (a1, a2, a3, a4, a5) )
```

<a id="sym-1681071"></a>

## boost::lambda::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/bind_functions.hpp, строка 799 · function

```
boost::lambda::bind(const Arg1 & a1,const Arg2 & a2,const Arg3 & a3,const Arg4 & a4,const Arg5 & a5)
```

AST с фрагментами · строки 799–815

```
801 Возвращает lambda_functor_base< action<5, function_action<5, Result> >, typename detail::bind_tuple_mapper< typename detail::constify_non_funcs<Arg1>::type, const Arg2, const Arg3, const Arg4, const Arg5 >::type > ( typename detail::bind_tuple_mapper< typename detail::constify_non_funcs<Arg1>::type, const Arg2, const Arg3, const Arg4, const Arg5 >::type (a1, a2, a3, a4, a5) )
```

<a id="sym-1681072"></a>

## boost::lambda::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/bind_functions.hpp, строка 830 · function

```
boost::lambda::bind(Result (* const & a1)(Par1,Par2,Par3,Par4),const Arg2 & a2,const Arg3 & a3,const Arg4 & a4,const Arg5 & a5)
```

AST с фрагментами · строки 830–846

```
832 Возвращает lambda_functor_base< action<5, function_action<5, Result> >, typename detail::bind_tuple_mapper< Result(*)(Par1, Par2, Par3, Par4), const Arg2, const Arg3, const Arg4, const Arg5 >::type > ( typename detail::bind_tuple_mapper< Result(*)(Par1, Par2, Par3, Par4), const Arg2, const Arg3, const Arg4, const Arg5 >::type (a1, a2, a3, a4, a5) )
```

<a id="sym-1681073"></a>

## boost::lambda::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/bind_functions.hpp, строка 867 · function

```
boost::lambda::bind(Result (& a1)(Par1,Par2,Par3,Par4,Par5),const Arg2 & a2,const Arg3 & a3,const Arg4 & a4,const Arg5 & a5,const Arg6 & a6)
```

AST с фрагментами · строки 867–883

```
869 Возвращает lambda_functor_base< action<6, function_action<6, Result> >, typename detail::bind_tuple_mapper< Result(&)(Par1, Par2, Par3, Par4, Par5), const Arg2, const Arg3, const Arg4, const Arg5, const Arg6 >::type > ( typename detail::bind_tuple_mapper< Result(&)(Par1, Par2, Par3, Par4, Par5), const Arg2, const Arg3, const Arg4, const Arg5, const Arg6 >::type (a1, a2, a3, a4, a5, a6) )
```

<a id="sym-1681074"></a>

## boost::lambda::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/bind_functions.hpp, строка 899 · function

```
boost::lambda::bind(const Arg1 & a1,const Arg2 & a2,const Arg3 & a3,const Arg4 & a4,const Arg5 & a5,const Arg6 & a6)
```

AST с фрагментами · строки 899–913

```
901 Возвращает lambda_functor_base< action<6, function_action<6> >, typename detail::bind_tuple_mapper< const Arg1, const Arg2, const Arg3, const Arg4, const Arg5, const Arg6 >::type > ( typename detail::bind_tuple_mapper< const Arg1, const Arg2, const Arg3, const Arg4, const Arg5, const Arg6 >::type (a1, a2, a3, a4, a5, a6) )
```

<a id="sym-1681075"></a>

## boost::lambda::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/bind_functions.hpp, строка 927 · function

```
boost::lambda::bind(const Arg1 & a1,const Arg2 & a2,const Arg3 & a3,const Arg4 & a4,const Arg5 & a5,const Arg6 & a6)
```

AST с фрагментами · строки 927–941

```
929 Возвращает lambda_functor_base< action<6, function_action<6, Result> >, typename detail::bind_tuple_mapper< const Arg1, const Arg2, const Arg3, const Arg4, const Arg5, const Arg6 >::type > ( typename detail::bind_tuple_mapper< const Arg1, const Arg2, const Arg3, const Arg4, const Arg5, const Arg6 >::type (a1, a2, a3, a4, a5, a6) )
```

<a id="sym-1681076"></a>

## boost::lambda::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/bind_functions.hpp, строка 958 · function

```
boost::lambda::bind(const Arg1 & a1,const Arg2 & a2,const Arg3 & a3,const Arg4 & a4,const Arg5 & a5,const Arg6 & a6)
```

AST с фрагментами · строки 958–974

```
960 Возвращает lambda_functor_base< action<6, function_action<6> >, typename detail::bind_tuple_mapper< typename detail::constify_non_funcs<Arg1>::type, const Arg2, const Arg3, const Arg4, const Arg5, const Arg6 >::type > ( typename detail::bind_tuple_mapper< typename detail::constify_non_funcs<Arg1>::type, const Arg2, const Arg3, const Arg4, const Arg5, const Arg6 >::type (a1, a2, a3, a4, a5, a6) )
```

<a id="sym-1681077"></a>

## boost::lambda::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/bind_functions.hpp, строка 989 · function

```
boost::lambda::bind(const Arg1 & a1,const Arg2 & a2,const Arg3 & a3,const Arg4 & a4,const Arg5 & a5,const Arg6 & a6)
```

AST с фрагментами · строки 989–1005

```
991 Возвращает lambda_functor_base< action<6, function_action<6, Result> >, typename detail::bind_tuple_mapper< typename detail::constify_non_funcs<Arg1>::type, const Arg2, const Arg3, const Arg4, const Arg5, const Arg6 >::type > ( typename detail::bind_tuple_mapper< typename detail::constify_non_funcs<Arg1>::type, const Arg2, const Arg3, const Arg4, const Arg5, const Arg6 >::type (a1, a2, a3, a4, a5, a6) )
```

<a id="sym-1681078"></a>

## boost::lambda::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/bind_functions.hpp, строка 1021 · function

```
boost::lambda::bind(Result (* const & a1)(Par1,Par2,Par3,Par4,Par5),const Arg2 & a2,const Arg3 & a3,const Arg4 & a4,const Arg5 & a5,const Arg6 & a6)
```

AST с фрагментами · строки 1021–1037

```
1023 Возвращает lambda_functor_base< action<6, function_action<6, Result> >, typename detail::bind_tuple_mapper< Result(*)(Par1, Par2, Par3, Par4, Par5), const Arg2, const Arg3, const Arg4, const Arg5, const Arg6 >::type > ( typename detail::bind_tuple_mapper< Result(*)(Par1, Par2, Par3, Par4, Par5), const Arg2, const Arg3, const Arg4, const Arg5, const Arg6 >::type (a1, a2, a3, a4, a5, a6) )
```

<a id="sym-1681079"></a>

## boost::lambda::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/bind_functions.hpp, строка 1058 · function

```
boost::lambda::bind(Result (& a1)(Par1,Par2,Par3,Par4,Par5,Par6),const Arg2 & a2,const Arg3 & a3,const Arg4 & a4,const Arg5 & a5,const Arg6 & a6,const Arg7 & a7)
```

AST с фрагментами · строки 1058–1075

```
1061 Возвращает lambda_functor_base< action<7, function_action<7, Result> >, typename detail::bind_tuple_mapper< Result(&)(Par1, Par2, Par3, Par4, Par5, Par6), const Arg2, const Arg3, const Arg4, const Arg5, const Arg6, const Arg7 >::type > ( typename detail::bind_tuple_mapper< Result(&)(Par1, Par2, Par3, Par4, Par5, Par6), const Arg2, const Arg3, const Arg4, const Arg5, const Arg6, const Arg7 >::type (a1, a2, a3, a4, a5, a6, a7) )
```

<a id="sym-1681080"></a>

## boost::lambda::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/bind_functions.hpp, строка 1092 · function

```
boost::lambda::bind(const Arg1 & a1,const Arg2 & a2,const Arg3 & a3,const Arg4 & a4,const Arg5 & a5,const Arg6 & a6,const Arg7 & a7)
```

AST с фрагментами · строки 1092–1108

```
1094 Возвращает lambda_functor_base< action<7, function_action<7> >, typename detail::bind_tuple_mapper< const Arg1, const Arg2, const Arg3, const Arg4, const Arg5, const Arg6, const Arg7 >::type > ( typename detail::bind_tuple_mapper< const Arg1, const Arg2, const Arg3, const Arg4, const Arg5, const Arg6, const Arg7 >::type (a1, a2, a3, a4, a5, a6, a7) )
```

<a id="sym-1681081"></a>

## boost::lambda::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/bind_functions.hpp, строка 1123 · function

```
boost::lambda::bind(const Arg1 & a1,const Arg2 & a2,const Arg3 & a3,const Arg4 & a4,const Arg5 & a5,const Arg6 & a6,const Arg7 & a7)
```

AST с фрагментами · строки 1123–1139

```
1125 Возвращает lambda_functor_base< action<7, function_action<7, Result> >, typename detail::bind_tuple_mapper< const Arg1, const Arg2, const Arg3, const Arg4, const Arg5, const Arg6, const Arg7 >::type > ( typename detail::bind_tuple_mapper< const Arg1, const Arg2, const Arg3, const Arg4, const Arg5, const Arg6, const Arg7 >::type (a1, a2, a3, a4, a5, a6, a7) )
```

<a id="sym-1681082"></a>

## boost::lambda::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/bind_functions.hpp, строка 1156 · function

```
boost::lambda::bind(const Arg1 & a1,const Arg2 & a2,const Arg3 & a3,const Arg4 & a4,const Arg5 & a5,const Arg6 & a6,const Arg7 & a7)
```

AST с фрагментами · строки 1156–1172

```
1158 Возвращает lambda_functor_base< action<7, function_action<7> >, typename detail::bind_tuple_mapper< typename detail::constify_non_funcs<Arg1>::type, const Arg2, const Arg3, const Arg4, const Arg5, const Arg6, const Arg7 >::type > ( typename detail::bind_tuple_mapper< typename detail::constify_non_funcs<Arg1>::type, const Arg2, const Arg3, const Arg4, const Arg5, const Arg6, const Arg7 >::type (a1, a2, a3, a4, a5, a6, a7) )
```

<a id="sym-1681083"></a>

## boost::lambda::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/bind_functions.hpp, строка 1187 · function

```
boost::lambda::bind(const Arg1 & a1,const Arg2 & a2,const Arg3 & a3,const Arg4 & a4,const Arg5 & a5,const Arg6 & a6,const Arg7 & a7)
```

AST с фрагментами · строки 1187–1203

```
1189 Возвращает lambda_functor_base< action<7, function_action<7, Result> >, typename detail::bind_tuple_mapper< typename detail::constify_non_funcs<Arg1>::type, const Arg2, const Arg3, const Arg4, const Arg5, const Arg6, const Arg7 >::type > ( typename detail::bind_tuple_mapper< typename detail::constify_non_funcs<Arg1>::type, const Arg2, const Arg3, const Arg4, const Arg5, const Arg6, const Arg7 >::type (a1, a2, a3, a4, a5, a6, a7) )
```

<a id="sym-1681084"></a>

## boost::lambda::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/bind_functions.hpp, строка 1219 · function

```
boost::lambda::bind(Result (* const & a1)(Par1,Par2,Par3,Par4,Par5,Par6),const Arg2 & a2,const Arg3 & a3,const Arg4 & a4,const Arg5 & a5,const Arg6 & a6,const Arg7 & a7)
```

AST с фрагментами · строки 1219–1236

```
1222 Возвращает lambda_functor_base< action<7, function_action<7, Result> >, typename detail::bind_tuple_mapper< Result(*)(Par1, Par2, Par3, Par4, Par5, Par6), const Arg2, const Arg3, const Arg4, const Arg5, const Arg6, const Arg7 >::type > ( typename detail::bind_tuple_mapper< Result(*)(Par1, Par2, Par3, Par4, Par5, Par6), const Arg2, const Arg3, const Arg4, const Arg5, const Arg6, const Arg7 >::type (a1, a2, a3, a4, a5, a6, a7) )
```

<a id="sym-1681085"></a>

## boost::lambda::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/bind_functions.hpp, строка 1257 · function

```
boost::lambda::bind(Result (& a1)(Par1,Par2,Par3,Par4,Par5,Par6,Par7),const Arg2 & a2,const Arg3 & a3,const Arg4 & a4,const Arg5 & a5,const Arg6 & a6,const Arg7 & a7,const Arg8 & a8)
```

AST с фрагментами · строки 1257–1274

```
1260 Возвращает lambda_functor_base< action<8, function_action<8, Result> >, typename detail::bind_tuple_mapper< Result(&)(Par1, Par2, Par3, Par4, Par5, Par6, Par7), const Arg2, const Arg3, const Arg4, const Arg5, const Arg6, const Arg7, const Arg8 >::type > ( typename detail::bind_tuple_mapper< Result(&)(Par1, Par2, Par3, Par4, Par5, Par6, Par7), const Arg2, const Arg3, const Arg4, const Arg5, const Arg6, const Arg7, const Arg8 >::type (a1, a2, a3, a4, a5, a6, a7, a8) )
```

<a id="sym-1681086"></a>

## boost::lambda::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/bind_functions.hpp, строка 1291 · function

```
boost::lambda::bind(const Arg1 & a1,const Arg2 & a2,const Arg3 & a3,const Arg4 & a4,const Arg5 & a5,const Arg6 & a6,const Arg7 & a7,const Arg8 & a8)
```

AST с фрагментами · строки 1291–1307

```
1293 Возвращает lambda_functor_base< action<8, function_action<8> >, typename detail::bind_tuple_mapper< const Arg1, const Arg2, const Arg3, const Arg4, const Arg5, const Arg6, const Arg7, const Arg8 >::type > ( typename detail::bind_tuple_mapper< const Arg1, const Arg2, const Arg3, const Arg4, const Arg5, const Arg6, const Arg7, const Arg8 >::type (a1, a2, a3, a4, a5, a6, a7, a8) )
```

<a id="sym-1681087"></a>

## boost::lambda::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/bind_functions.hpp, строка 1322 · function

```
boost::lambda::bind(const Arg1 & a1,const Arg2 & a2,const Arg3 & a3,const Arg4 & a4,const Arg5 & a5,const Arg6 & a6,const Arg7 & a7,const Arg8 & a8)
```

AST с фрагментами · строки 1322–1338

```
1324 Возвращает lambda_functor_base< action<8, function_action<8, Result> >, typename detail::bind_tuple_mapper< const Arg1, const Arg2, const Arg3, const Arg4, const Arg5, const Arg6, const Arg7, const Arg8 >::type > ( typename detail::bind_tuple_mapper< const Arg1, const Arg2, const Arg3, const Arg4, const Arg5, const Arg6, const Arg7, const Arg8 >::type (a1, a2, a3, a4, a5, a6, a7, a8) )
```

<a id="sym-1681088"></a>

## boost::lambda::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/bind_functions.hpp, строка 1355 · function

```
boost::lambda::bind(const Arg1 & a1,const Arg2 & a2,const Arg3 & a3,const Arg4 & a4,const Arg5 & a5,const Arg6 & a6,const Arg7 & a7,const Arg8 & a8)
```

AST с фрагментами · строки 1355–1371

```
1357 Возвращает lambda_functor_base< action<8, function_action<8> >, typename detail::bind_tuple_mapper< typename detail::constify_non_funcs<Arg1>::type, const Arg2, const Arg3, const Arg4, const Arg5, const Arg6, const Arg7, const Arg8 >::type > ( typename detail::bind_tuple_mapper< typename detail::constify_non_funcs<Arg1>::type, const Arg2, const Arg3, const Arg4, const Arg5, const Arg6, const Arg7, const Arg8 >::type (a1, a2, a3, a4, a5, a6, a7, a8) )
```

<a id="sym-1681089"></a>

## boost::lambda::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/bind_functions.hpp, строка 1386 · function

```
boost::lambda::bind(const Arg1 & a1,const Arg2 & a2,const Arg3 & a3,const Arg4 & a4,const Arg5 & a5,const Arg6 & a6,const Arg7 & a7,const Arg8 & a8)
```

AST с фрагментами · строки 1386–1402

```
1388 Возвращает lambda_functor_base< action<8, function_action<8, Result> >, typename detail::bind_tuple_mapper< typename detail::constify_non_funcs<Arg1>::type, const Arg2, const Arg3, const Arg4, const Arg5, const Arg6, const Arg7, const Arg8 >::type > ( typename detail::bind_tuple_mapper< typename detail::constify_non_funcs<Arg1>::type, const Arg2, const Arg3, const Arg4, const Arg5, const Arg6, const Arg7, const Arg8 >::type (a1, a2, a3, a4, a5, a6, a7, a8) )
```

<a id="sym-1681090"></a>

## boost::lambda::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/bind_functions.hpp, строка 1418 · function

```
boost::lambda::bind(Result (* const & a1)(Par1,Par2,Par3,Par4,Par5,Par6,Par7),const Arg2 & a2,const Arg3 & a3,const Arg4 & a4,const Arg5 & a5,const Arg6 & a6,const Arg7 & a7,const Arg8 & a8)
```

AST с фрагментами · строки 1418–1435

```
1421 Возвращает lambda_functor_base< action<8, function_action<8, Result> >, typename detail::bind_tuple_mapper< Result(*)(Par1, Par2, Par3, Par4, Par5, Par6, Par7), const Arg2, const Arg3, const Arg4, const Arg5, const Arg6, const Arg7, const Arg8 >::type > ( typename detail::bind_tuple_mapper< Result(*)(Par1, Par2, Par3, Par4, Par5, Par6, Par7), const Arg2, const Arg3, const Arg4, const Arg5, const Arg6, const Arg7, const Arg8 >::type (a1, a2, a3, a4, a5, a6, a7, a8) )
```

<a id="sym-1681091"></a>

## boost::lambda::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/bind_functions.hpp, строка 1458 · function

```
boost::lambda::bind(Result (& a1)(Par1,Par2,Par3,Par4,Par5,Par6,Par7,Par8),const Arg2 & a2,const Arg3 & a3,const Arg4 & a4,const Arg5 & a5,const Arg6 & a6,const Arg7 & a7,const Arg8 & a8,const Arg9 & a9)
```

AST с фрагментами · строки 1458–1477

```
1461 Возвращает lambda_functor_base< action<9, function_action<9, Result> >, typename detail::bind_tuple_mapper< Result(&)(Par1, Par2, Par3, Par4, Par5, Par6, Par7, Par8), const Arg2, const Arg3, const Arg4, const Arg5, const Arg6, const Arg7, const Arg8, const Arg9 >::type > ( typename detail::bind_tuple_mapper< Result(&)(Par1, Par2, Par3, Par4, Par5, Par6, Par7, Par8), const Arg2, const Arg3, const Arg4, const Arg5, const Arg6, const Arg7, const Arg8, const Arg9 >::type (a1, a2, a3, a4, a5, a6, a7, a8, a9) )
```

<a id="sym-1681092"></a>

## boost::lambda::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/bind_functions.hpp, строка 1494 · function

```
boost::lambda::bind(const Arg1 & a1,const Arg2 & a2,const Arg3 & a3,const Arg4 & a4,const Arg5 & a5,const Arg6 & a6,const Arg7 & a7,const Arg8 & a8,const Arg9 & a9)
```

AST с фрагментами · строки 1494–1511

```
1497 Возвращает lambda_functor_base< action<9, function_action<9> >, typename detail::bind_tuple_mapper< const Arg1, const Arg2, const Arg3, const Arg4, const Arg5, const Arg6, const Arg7, const Arg8, const Arg9 >::type > ( typename detail::bind_tuple_mapper< const Arg1, const Arg2, const Arg3, const Arg4, const Arg5, const Arg6, const Arg7, const Arg8, const Arg9 >::type (a1, a2, a3, a4, a5, a6, a7, a8, a9) )
```

<a id="sym-1681093"></a>

## boost::lambda::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/bind_functions.hpp, строка 1526 · function

```
boost::lambda::bind(const Arg1 & a1,const Arg2 & a2,const Arg3 & a3,const Arg4 & a4,const Arg5 & a5,const Arg6 & a6,const Arg7 & a7,const Arg8 & a8,const Arg9 & a9)
```

AST с фрагментами · строки 1526–1543

```
1529 Возвращает lambda_functor_base< action<9, function_action<9, Result> >, typename detail::bind_tuple_mapper< const Arg1, const Arg2, const Arg3, const Arg4, const Arg5, const Arg6, const Arg7, const Arg8, const Arg9 >::type > ( typename detail::bind_tuple_mapper< const Arg1, const Arg2, const Arg3, const Arg4, const Arg5, const Arg6, const Arg7, const Arg8, const Arg9 >::type (a1, a2, a3, a4, a5, a6, a7, a8, a9) )
```

<a id="sym-1681094"></a>

## boost::lambda::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/bind_functions.hpp, строка 1560 · function

```
boost::lambda::bind(const Arg1 & a1,const Arg2 & a2,const Arg3 & a3,const Arg4 & a4,const Arg5 & a5,const Arg6 & a6,const Arg7 & a7,const Arg8 & a8,const Arg9 & a9)
```

AST с фрагментами · строки 1560–1579

```
1563 Возвращает lambda_functor_base< action<9, function_action<9> >, typename detail::bind_tuple_mapper< typename detail::constify_non_funcs<Arg1>::type, const Arg2, const Arg3, const Arg4, const Arg5, const Arg6, const Arg7, const Arg8, const Arg9 >::type > ( typename detail::bind_tuple_mapper< typename detail::constify_non_funcs<Arg1>::type, const Arg2, const Arg3, const Arg4, const Arg5, const Arg6, const Arg7, const Arg8, const Arg9 >::type (a1, a2, a3, a4, a5, a6, a7, a8, a9) )
```

<a id="sym-1681095"></a>

## boost::lambda::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/bind_functions.hpp, строка 1594 · function

```
boost::lambda::bind(const Arg1 & a1,const Arg2 & a2,const Arg3 & a3,const Arg4 & a4,const Arg5 & a5,const Arg6 & a6,const Arg7 & a7,const Arg8 & a8,const Arg9 & a9)
```

AST с фрагментами · строки 1594–1613

```
1597 Возвращает lambda_functor_base< action<9, function_action<9, Result> >, typename detail::bind_tuple_mapper< typename detail::constify_non_funcs<Arg1>::type, const Arg2, const Arg3, const Arg4, const Arg5, const Arg6, const Arg7, const Arg8, const Arg9 >::type > ( typename detail::bind_tuple_mapper< typename detail::constify_non_funcs<Arg1>::type, const Arg2, const Arg3, const Arg4, const Arg5, const Arg6, const Arg7, const Arg8, const Arg9 >::type (a1, a2, a3, a4, a5, a6, a7, a8, a9) )
```

<a id="sym-1681096"></a>

## boost::lambda::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/bind_functions.hpp, строка 1631 · function

```
boost::lambda::bind(Result (* const & a1)(Par1,Par2,Par3,Par4,Par5,Par6,Par7,Par8),const Arg2 & a2,const Arg3 & a3,const Arg4 & a4,const Arg5 & a5,const Arg6 & a6,const Arg7 & a7,const Arg8 & a8,const Arg9 & a9)
```

AST с фрагментами · строки 1631–1650

```
1634 Возвращает lambda_functor_base< action<9, function_action<9, Result> >, typename detail::bind_tuple_mapper< Result(*)(Par1, Par2, Par3, Par4, Par5, Par6, Par7, Par8), const Arg2, const Arg3, const Arg4, const Arg5, const Arg6, const Arg7, const Arg8, const Arg9 >::type > ( typename detail::bind_tuple_mapper< Result(*)(Par1, Par2, Par3, Par4, Par5, Par6, Par7, Par8), const Arg2, const Arg3, const Arg4, const Arg5, const Arg6, const Arg7, const Arg8, const Arg9 >::type (a1, a2, a3, a4, a5, a6, a7, a8, a9) )
```

<a id="sym-1681097"></a>

## boost::lambda::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/bind_functions.hpp, строка 1673 · function

```
boost::lambda::bind(Result (& a1)(Par1,Par2,Par3,Par4,Par5,Par6,Par7,Par8,Par9),const Arg2 & a2,const Arg3 & a3,const Arg4 & a4,const Arg5 & a5,const Arg6 & a6,const Arg7 & a7,const Arg8 & a8,const Arg9 & a9,const Arg10 & a10)
```

AST с фрагментами · строки 1673–1693

```
1677 Возвращает lambda_functor_base< action<10, function_action<10, Result> >, typename detail::bind_tuple_mapper< Result(&)(Par1, Par2, Par3, Par4, Par5, Par6, Par7, Par8, Par9), const Arg2, const Arg3, const Arg4, const Arg5, const Arg6, const Arg7, const Arg8, const Arg9, const Arg10 >::type > ( typename detail::bind_tuple_mapper< Result(&)(Par1, Par2, Par3, Par4, Par5, Par6, Par7, Par8, Par9), const Arg2, const Arg3, const Arg4, const Arg5, const Arg6, const Arg7, const Arg8, const Arg9, const Arg10 >::type (a1, a2, a3, a4, a5, a6, a7, a8, a9, a10) )
```

<a id="sym-1681098"></a>

## boost::lambda::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/bind_functions.hpp, строка 1710 · function

```
boost::lambda::bind(const Arg1 & a1,const Arg2 & a2,const Arg3 & a3,const Arg4 & a4,const Arg5 & a5,const Arg6 & a6,const Arg7 & a7,const Arg8 & a8,const Arg9 & a9,const Arg10 & a10)
```

AST с фрагментами · строки 1710–1727

```
1713 Возвращает lambda_functor_base< action<10, function_action<10> >, typename detail::bind_tuple_mapper< const Arg1, const Arg2, const Arg3, const Arg4, const Arg5, const Arg6, const Arg7, const Arg8, const Arg9, const Arg10 >::type > ( typename detail::bind_tuple_mapper< const Arg1, const Arg2, const Arg3, const Arg4, const Arg5, const Arg6, const Arg7, const Arg8, const Arg9, const Arg10 >::type (a1, a2, a3, a4, a5, a6, a7, a8, a9, a10) )
```

<a id="sym-1681099"></a>

## boost::lambda::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/bind_functions.hpp, строка 1743 · function

```
boost::lambda::bind(const Arg1 & a1,const Arg2 & a2,const Arg3 & a3,const Arg4 & a4,const Arg5 & a5,const Arg6 & a6,const Arg7 & a7,const Arg8 & a8,const Arg9 & a9,const Arg10 & a10)
```

AST с фрагментами · строки 1743–1760

```
1746 Возвращает lambda_functor_base< action<10, function_action<10, Result> >, typename detail::bind_tuple_mapper< const Arg1, const Arg2, const Arg3, const Arg4, const Arg5, const Arg6, const Arg7, const Arg8, const Arg9, const Arg10 >::type > ( typename detail::bind_tuple_mapper< const Arg1, const Arg2, const Arg3, const Arg4, const Arg5, const Arg6, const Arg7, const Arg8, const Arg9, const Arg10 >::type (a1, a2, a3, a4, a5, a6, a7, a8, a9, a10) )
```

<a id="sym-1681100"></a>

## boost::lambda::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/bind_functions.hpp, строка 1778 · function

```
boost::lambda::bind(const Arg1 & a1,const Arg2 & a2,const Arg3 & a3,const Arg4 & a4,const Arg5 & a5,const Arg6 & a6,const Arg7 & a7,const Arg8 & a8,const Arg9 & a9,const Arg10 & a10)
```

AST с фрагментами · строки 1778–1797

```
1781 Возвращает lambda_functor_base< action<10, function_action<10> >, typename detail::bind_tuple_mapper< typename detail::constify_non_funcs<Arg1>::type, const Arg2, const Arg3, const Arg4, const Arg5, const Arg6, const Arg7, const Arg8, const Arg9, const Arg10 >::type > ( typename detail::bind_tuple_mapper< typename detail::constify_non_funcs<Arg1>::type, const Arg2, const Arg3, const Arg4, const Arg5, const Arg6, const Arg7, const Arg8, const Arg9, const Arg10 >::type (a1, a2, a3, a4, a5, a6, a7, a8, a9, a10) )
```

<a id="sym-1681101"></a>

## boost::lambda::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/bind_functions.hpp, строка 1814 · function

```
boost::lambda::bind(const Arg1 & a1,const Arg2 & a2,const Arg3 & a3,const Arg4 & a4,const Arg5 & a5,const Arg6 & a6,const Arg7 & a7,const Arg8 & a8,const Arg9 & a9,const Arg10 & a10)
```

AST с фрагментами · строки 1814–1833

```
1817 Возвращает lambda_functor_base< action<10, function_action<10, Result> >, typename detail::bind_tuple_mapper< typename detail::constify_non_funcs<Arg1>::type, const Arg2, const Arg3, const Arg4, const Arg5, const Arg6, const Arg7, const Arg8, const Arg9, const Arg10 >::type > ( typename detail::bind_tuple_mapper< typename detail::constify_non_funcs<Arg1>::type, const Arg2, const Arg3, const Arg4, const Arg5, const Arg6, const Arg7, const Arg8, const Arg9, const Arg10 >::type (a1, a2, a3, a4, a5, a6, a7, a8, a9, a10) )
```

<a id="sym-1681102"></a>

## boost::lambda::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/bind_functions.hpp, строка 1851 · function

```
boost::lambda::bind(Result (* const & a1)(Par1,Par2,Par3,Par4,Par5,Par6,Par7,Par8,Par9),const Arg2 & a2,const Arg3 & a3,const Arg4 & a4,const Arg5 & a5,const Arg6 & a6,const Arg7 & a7,const Arg8 & a8,const Arg9 & a9,const Arg10 & a10)
```

AST с фрагментами · строки 1851–1871

```
1855 Возвращает lambda_functor_base< action<10, function_action<10, Result> >, typename detail::bind_tuple_mapper< Result(*)(Par1, Par2, Par3, Par4, Par5, Par6, Par7, Par8, Par9), const Arg2, const Arg3, const Arg4, const Arg5, const Arg6, const Arg7, const Arg8, const Arg9, const Arg10 >::type > ( typename detail::bind_tuple_mapper< Result(*)(Par1, Par2, Par3, Par4, Par5, Par6, Par7, Par8, Par9), const Arg2, const Arg3, const Arg4, const Arg5, const Arg6, const Arg7, const Arg8, const Arg9, const Arg10 >::type (a1, a2, a3, a4, a5, a6, a7, a8, a9, a10) )
```

<a id="sym-1681103"></a>

## boost::lambda::tagged_lambda_functor::tagged_lambda_functor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/control_constructs_common.hpp, строка 31 · function

```
boost::lambda::tagged_lambda_functor::tagged_lambda_functor(const Args & a)
```

AST · строки 31–31

```
31 Инициализирует — : lambda_functor<Args>(a)
31 Пустое тело функции.
```

<a id="sym-1681104"></a>

## boost::lambda::tagged_lambda_functor::tagged_lambda_functor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/control_constructs_common.hpp, строка 33 · function

```
boost::lambda::tagged_lambda_functor::tagged_lambda_functor(const lambda_functor<Args> & a)
```

AST · строки 33–34

```
34 Инициализирует — : lambda_functor<Args>(a)
34 Пустое тело функции.
```

<a id="sym-1681105"></a>

## boost::lambda::tagged_lambda_functor::tagged_lambda_functor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/control_constructs_common.hpp, строка 37 · function

```
boost::lambda::tagged_lambda_functor::tagged_lambda_functor()
```

AST · строки 37–37

```
37 Инициализирует — : lambda_functor<Args>()
37 Пустое тело функции.
```

<a id="sym-1681106"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 181 · function

```
RET boost::lambda::function_adaptor::apply(A1 & a1)
```

Возвращает результат a1 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–183

```
182 Возвращает a1()
```

<a id="sym-1681107"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 185 · function

```
RET boost::lambda::function_adaptor::apply(A1 & a1,A2 & a2)
```

Возвращает результат a1 с аргументами a2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–187

```
186 Возвращает a1(a2)
```

<a id="sym-1681108"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 189 · function

```
RET boost::lambda::function_adaptor::apply(A1 & a1,A2 & a2,A3 & a3)
```

Возвращает результат a1 с аргументами a2, a3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–191

```
190 Возвращает a1(a2, a3)
```

<a id="sym-1681109"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 193 · function

```
RET boost::lambda::function_adaptor::apply(A1 & a1,A2 & a2,A3 & a3,A4 & a4)
```

Возвращает результат a1 с аргументами a2, a3, a4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–195

```
194 Возвращает a1(a2, a3, a4)
```

<a id="sym-1681110"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 197 · function

```
RET boost::lambda::function_adaptor::apply(A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5)
```

Возвращает результат a1 с аргументами a2, a3, a4, a5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–199

```
198 Возвращает a1(a2, a3, a4, a5)
```

<a id="sym-1681111"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 201 · function

```
RET boost::lambda::function_adaptor::apply(A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6)
```

Возвращает результат a1 с аргументами a2, a3, a4, a5, a6. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201–203

```
202 Возвращает a1(a2, a3, a4, a5, a6)
```

<a id="sym-1681112"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 206 · function

```
RET boost::lambda::function_adaptor::apply(A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6,A7 & a7)
```

Возвращает результат a1 с аргументами a2, a3, a4, a5, a6, a7. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–209

```
208 Возвращает a1(a2, a3, a4, a5, a6, a7)
```

<a id="sym-1681113"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 212 · function

```
RET boost::lambda::function_adaptor::apply(A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6,A7 & a7,A8 & a8)
```

Возвращает результат a1 с аргументами a2, a3, a4, a5, a6, a7, a8. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–215

```
214 Возвращает a1(a2, a3, a4, a5, a6, a7, a8)
```

<a id="sym-1681114"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 218 · function

```
RET boost::lambda::function_adaptor::apply(A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6,A7 & a7,A8 & a8,A9 & a9)
```

Возвращает результат a1 с аргументами a2, a3, a4, a5, a6, a7, a8, a9. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–221

```
220 Возвращает a1(a2, a3, a4, a5, a6, a7, a8, a9)
```

<a id="sym-1681115"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 224 · function

```
RET boost::lambda::function_adaptor::apply(A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6,A7 & a7,A8 & a8,A9 & a9,A10 & a10)
```

Возвращает результат a1 с аргументами a2, a3, a4, a5, a6, a7, a8, a9, a10. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–227

```
226 Возвращает a1(a2, a3, a4, a5, a6, a7, a8, a9, a10)
```

<a id="sym-1681116"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 266 · function

```
RET boost::lambda::function_adaptor::apply(T Object::* data,Object & o)
```

AST · строки 266–268

```
267 Возвращает o.*data
```

<a id="sym-1681117"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 270 · function

```
RET boost::lambda::function_adaptor::apply(T Object::* data,const Object & o)
```

AST · строки 270–272

```
271 Возвращает o.*data
```

<a id="sym-1681118"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 274 · function

```
RET boost::lambda::function_adaptor::apply(T Object::* data,volatile Object & o)
```

AST · строки 274–276

```
275 Возвращает o.*data
```

<a id="sym-1681119"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 278 · function

```
RET boost::lambda::function_adaptor::apply(T Object::* data,const volatile Object & o)
```

AST · строки 278–280

```
279 Возвращает o.*data
```

<a id="sym-1681120"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 282 · function

```
RET boost::lambda::function_adaptor::apply(T Object::* data,Object * o)
```

AST с фрагментами · строки 282–284

```
283 Возвращает o->*data
```

<a id="sym-1681121"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 286 · function

```
RET boost::lambda::function_adaptor::apply(T Object::* data,const Object * o)
```

AST с фрагментами · строки 286–288

```
287 Возвращает o->*data
```

<a id="sym-1681122"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 290 · function

```
RET boost::lambda::function_adaptor::apply(T Object::* data,volatile Object * o)
```

AST с фрагментами · строки 290–292

```
291 Возвращает o->*data
```

<a id="sym-1681123"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 294 · function

```
RET boost::lambda::function_adaptor::apply(T Object::* data,const volatile Object * o)
```

AST с фрагментами · строки 294–296

```
295 Возвращает o->*data
```

<a id="sym-1681124"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 306 · function

```
Result boost::lambda::function_adaptor::apply(Result (* func)())
```

Возвращает результат func без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 306–308

```
307 Возвращает func()
```

<a id="sym-1681125"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 316 · function

```
Result boost::lambda::function_adaptor::apply(Result (* func)())
```

Возвращает результат func без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 316–318

```
317 Возвращает func()
```

<a id="sym-1681126"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 328 · function

```
Result boost::lambda::function_adaptor::apply(Result (Object::* func)()const,const Object * o)
```

AST с фрагментами · строки 328–330

```
329 Возвращает (o->*func)()
```

<a id="sym-1681127"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 332 · function

```
Result boost::lambda::function_adaptor::apply(Result (Object::* func)()const,const Object & o)
```

AST · строки 332–334

```
333 Возвращает (o.*func)()
```

<a id="sym-1681128"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 342 · function

```
Result boost::lambda::function_adaptor::apply(Result (Object::* func)(),Object * o)
```

AST с фрагментами · строки 342–344

```
343 Возвращает (o->*func)()
```

<a id="sym-1681129"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 346 · function

```
Result boost::lambda::function_adaptor::apply(Result (Object::* func)(),Object & o)
```

AST · строки 346–348

```
347 Возвращает (o.*func)()
```

<a id="sym-1681130"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 356 · function

```
Result boost::lambda::function_adaptor::apply(Result (* func)(Arg1),A1 & a1)
```

Возвращает результат func с аргументами a1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 356–358

```
357 Возвращает func(a1)
```

<a id="sym-1681131"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 366 · function

```
Result boost::lambda::function_adaptor::apply(Result (* func)(Arg1),A1 & a1)
```

Возвращает результат func с аргументами a1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 366–368

```
367 Возвращает func(a1)
```

<a id="sym-1681132"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 378 · function

```
Result boost::lambda::function_adaptor::apply(Result (Object::* func)(Arg1)const,const Object * o,A1 & a1)
```

AST с фрагментами · строки 378–381

```
380 Возвращает (o->*func)(a1)
```

<a id="sym-1681133"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 383 · function

```
Result boost::lambda::function_adaptor::apply(Result (Object::* func)(Arg1)const,const Object & o,A1 & a1)
```

AST · строки 383–386

```
385 Возвращает (o.*func)(a1)
```

<a id="sym-1681134"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 394 · function

```
Result boost::lambda::function_adaptor::apply(Result (Object::* func)(Arg1),Object * o,A1 & a1)
```

AST с фрагментами · строки 394–396

```
395 Возвращает (o->*func)(a1)
```

<a id="sym-1681135"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 398 · function

```
Result boost::lambda::function_adaptor::apply(Result (Object::* func)(Arg1),Object & o,A1 & a1)
```

AST · строки 398–400

```
399 Возвращает (o.*func)(a1)
```

<a id="sym-1681136"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 408 · function

```
Result boost::lambda::function_adaptor::apply(Result (* func)(Arg1,Arg2),A1 & a1,A2 & a2)
```

Возвращает результат func с аргументами a1, a2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 408–410

```
409 Возвращает func(a1, a2)
```

<a id="sym-1681137"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 418 · function

```
Result boost::lambda::function_adaptor::apply(Result (* func)(Arg1,Arg2),A1 & a1,A2 & a2)
```

Возвращает результат func с аргументами a1, a2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 418–420

```
419 Возвращает func(a1, a2)
```

<a id="sym-1681138"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 430 · function

```
Result boost::lambda::function_adaptor::apply(Result (Object::* func)(Arg1,Arg2)const,const Object * o,A1 & a1,A2 & a2)
```

AST с фрагментами · строки 430–432

```
431 Возвращает (o->*func)(a1, a2)
```

<a id="sym-1681139"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 434 · function

```
Result boost::lambda::function_adaptor::apply(Result (Object::* func)(Arg1,Arg2)const,const Object & o,A1 & a1,A2 & a2)
```

AST · строки 434–436

```
435 Возвращает (o.*func)(a1, a2)
```

<a id="sym-1681140"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 444 · function

```
Result boost::lambda::function_adaptor::apply(Result (Object::* func)(Arg1,Arg2),Object * o,A1 & a1,A2 & a2)
```

AST с фрагментами · строки 444–446

```
445 Возвращает (o->*func)(a1, a2)
```

<a id="sym-1681141"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 448 · function

```
Result boost::lambda::function_adaptor::apply(Result (Object::* func)(Arg1,Arg2),Object & o,A1 & a1,A2 & a2)
```

AST · строки 448–450

```
449 Возвращает (o.*func)(a1, a2)
```

<a id="sym-1681142"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 458 · function

```
Result boost::lambda::function_adaptor::apply(Result (* func)(Arg1,Arg2,Arg3),A1 & a1,A2 & a2,A3 & a3)
```

Возвращает результат func с аргументами a1, a2, a3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 458–460

```
459 Возвращает func(a1, a2, a3)
```

<a id="sym-1681143"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 468 · function

```
Result boost::lambda::function_adaptor::apply(Result (* func)(Arg1,Arg2,Arg3),A1 & a1,A2 & a2,A3 & a3)
```

Возвращает результат func с аргументами a1, a2, a3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 468–470

```
469 Возвращает func(a1, a2, a3)
```

<a id="sym-1681144"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 480 · function

```
Result boost::lambda::function_adaptor::apply(Result (Object::* func)(Arg1,Arg2,Arg3)const,const Object * o,A1 & a1,A2 & a2,A3 & a3)
```

AST с фрагментами · строки 480–482

```
481 Возвращает (o->*func)(a1, a2, a3)
```

<a id="sym-1681145"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 484 · function

```
Result boost::lambda::function_adaptor::apply(Result (Object::* func)(Arg1,Arg2,Arg3)const,const Object & o,A1 & a1,A2 & a2,A3 & a3)
```

AST · строки 484–486

```
485 Возвращает (o.*func)(a1, a2, a3)
```

<a id="sym-1681146"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 494 · function

```
Result boost::lambda::function_adaptor::apply(Result (Object::* func)(Arg1,Arg2,Arg3),Object * o,A1 & a1,A2 & a2,A3 & a3)
```

AST с фрагментами · строки 494–496

```
495 Возвращает (o->*func)(a1, a2, a3)
```

<a id="sym-1681147"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 498 · function

```
Result boost::lambda::function_adaptor::apply(Result (Object::* func)(Arg1,Arg2,Arg3),Object & o,A1 & a1,A2 & a2,A3 & a3)
```

AST · строки 498–500

```
499 Возвращает (o.*func)(a1, a2, a3)
```

<a id="sym-1681148"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 508 · function

```
Result boost::lambda::function_adaptor::apply(Result (* func)(Arg1,Arg2,Arg3,Arg4),A1 & a1,A2 & a2,A3 & a3,A4 & a4)
```

Возвращает результат func с аргументами a1, a2, a3, a4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 508–510

```
509 Возвращает func(a1, a2, a3, a4)
```

<a id="sym-1681149"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 518 · function

```
Result boost::lambda::function_adaptor::apply(Result (* func)(Arg1,Arg2,Arg3,Arg4),A1 & a1,A2 & a2,A3 & a3,A4 & a4)
```

Возвращает результат func с аргументами a1, a2, a3, a4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 518–520

```
519 Возвращает func(a1, a2, a3, a4)
```

<a id="sym-1681150"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 530 · function

```
Result boost::lambda::function_adaptor::apply(Result (Object::* func)(Arg1,Arg2,Arg3,Arg4)const,const Object * o,A1 & a1,A2 & a2,A3 & a3,A4 & a4)
```

AST с фрагментами · строки 530–532

```
531 Возвращает (o->*func)(a1, a2, a3, a4)
```

<a id="sym-1681151"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 534 · function

```
Result boost::lambda::function_adaptor::apply(Result (Object::* func)(Arg1,Arg2,Arg3,Arg4)const,const Object & o,A1 & a1,A2 & a2,A3 & a3,A4 & a4)
```

AST · строки 534–536

```
535 Возвращает (o.*func)(a1, a2, a3, a4)
```

<a id="sym-1681152"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 544 · function

```
Result boost::lambda::function_adaptor::apply(Result (Object::* func)(Arg1,Arg2,Arg3,Arg4),Object * o,A1 & a1,A2 & a2,A3 & a3,A4 & a4)
```

AST с фрагментами · строки 544–546

```
545 Возвращает (o->*func)(a1, a2, a3, a4)
```

<a id="sym-1681153"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 548 · function

```
Result boost::lambda::function_adaptor::apply(Result (Object::* func)(Arg1,Arg2,Arg3,Arg4),Object & o,A1 & a1,A2 & a2,A3 & a3,A4 & a4)
```

AST · строки 548–550

```
549 Возвращает (o.*func)(a1, a2, a3, a4)
```

<a id="sym-1681154"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 558 · function

```
Result boost::lambda::function_adaptor::apply(Result (* func)(Arg1,Arg2,Arg3,Arg4,Arg5),A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5)
```

Возвращает результат func с аргументами a1, a2, a3, a4, a5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 558–560

```
559 Возвращает func(a1, a2, a3, a4, a5)
```

<a id="sym-1681155"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 568 · function

```
Result boost::lambda::function_adaptor::apply(Result (* func)(Arg1,Arg2,Arg3,Arg4,Arg5),A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5)
```

Возвращает результат func с аргументами a1, a2, a3, a4, a5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 568–570

```
569 Возвращает func(a1, a2, a3, a4, a5)
```

<a id="sym-1681156"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 580 · function

```
Result boost::lambda::function_adaptor::apply(Result (Object::* func)(Arg1,Arg2,Arg3,Arg4,Arg5)const,const Object * o,A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5)
```

AST с фрагментами · строки 580–582

```
581 Возвращает (o->*func)(a1, a2, a3, a4, a5)
```

<a id="sym-1681157"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 584 · function

```
Result boost::lambda::function_adaptor::apply(Result (Object::* func)(Arg1,Arg2,Arg3,Arg4,Arg5)const,const Object & o,A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5)
```

AST · строки 584–586

```
585 Возвращает (o.*func)(a1, a2, a3, a4, a5)
```

<a id="sym-1681158"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 594 · function

```
Result boost::lambda::function_adaptor::apply(Result (Object::* func)(Arg1,Arg2,Arg3,Arg4,Arg5),Object * o,A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5)
```

AST с фрагментами · строки 594–596

```
595 Возвращает (o->*func)(a1, a2, a3, a4, a5)
```

<a id="sym-1681159"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 598 · function

```
Result boost::lambda::function_adaptor::apply(Result (Object::* func)(Arg1,Arg2,Arg3,Arg4,Arg5),Object & o,A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5)
```

AST · строки 598–600

```
599 Возвращает (o.*func)(a1, a2, a3, a4, a5)
```

<a id="sym-1681160"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 608 · function

```
Result boost::lambda::function_adaptor::apply(Result (* func)(Arg1,Arg2,Arg3,Arg4,Arg5,Arg6),A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6)
```

Возвращает результат func с аргументами a1, a2, a3, a4, a5, a6. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 608–610

```
609 Возвращает func(a1, a2, a3, a4, a5, a6)
```

<a id="sym-1681161"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 618 · function

```
Result boost::lambda::function_adaptor::apply(Result (* func)(Arg1,Arg2,Arg3,Arg4,Arg5,Arg6),A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6)
```

Возвращает результат func с аргументами a1, a2, a3, a4, a5, a6. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 618–620

```
619 Возвращает func(a1, a2, a3, a4, a5, a6)
```

<a id="sym-1681162"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 630 · function

```
Result boost::lambda::function_adaptor::apply(Result (Object::* func)(Arg1,Arg2,Arg3,Arg4,Arg5,Arg6)const,const Object * o,A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6)
```

AST с фрагментами · строки 630–632

```
631 Возвращает (o->*func)(a1, a2, a3, a4, a5, a6)
```

<a id="sym-1681163"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 634 · function

```
Result boost::lambda::function_adaptor::apply(Result (Object::* func)(Arg1,Arg2,Arg3,Arg4,Arg5,Arg6)const,const Object & o,A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6)
```

AST · строки 634–636

```
635 Возвращает (o.*func)(a1, a2, a3, a4, a5, a6)
```

<a id="sym-1681164"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 644 · function

```
Result boost::lambda::function_adaptor::apply(Result (Object::* func)(Arg1,Arg2,Arg3,Arg4,Arg5,Arg6),Object * o,A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6)
```

AST с фрагментами · строки 644–646

```
645 Возвращает (o->*func)(a1, a2, a3, a4, a5, a6)
```

<a id="sym-1681165"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 648 · function

```
Result boost::lambda::function_adaptor::apply(Result (Object::* func)(Arg1,Arg2,Arg3,Arg4,Arg5,Arg6),Object & o,A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6)
```

AST · строки 648–650

```
649 Возвращает (o.*func)(a1, a2, a3, a4, a5, a6)
```

<a id="sym-1681166"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 658 · function

```
Result boost::lambda::function_adaptor::apply(Result (* func)(Arg1,Arg2,Arg3,Arg4,Arg5,Arg6,Arg7),A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6,A7 & a7)
```

Возвращает результат func с аргументами a1, a2, a3, a4, a5, a6, a7. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 658–660

```
659 Возвращает func(a1, a2, a3, a4, a5, a6, a7)
```

<a id="sym-1681167"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 668 · function

```
Result boost::lambda::function_adaptor::apply(Result (* func)(Arg1,Arg2,Arg3,Arg4,Arg5,Arg6,Arg7),A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6,A7 & a7)
```

Возвращает результат func с аргументами a1, a2, a3, a4, a5, a6, a7. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 668–670

```
669 Возвращает func(a1, a2, a3, a4, a5, a6, a7)
```

<a id="sym-1681168"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 680 · function

```
Result boost::lambda::function_adaptor::apply(Result (Object::* func)(Arg1,Arg2,Arg3,Arg4,Arg5,Arg6,Arg7)const,const Object * o,A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6,A7 & a7)
```

AST с фрагментами · строки 680–682

```
681 Возвращает (o->*func)(a1, a2, a3, a4, a5, a6, a7)
```

<a id="sym-1681169"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 684 · function

```
Result boost::lambda::function_adaptor::apply(Result (Object::* func)(Arg1,Arg2,Arg3,Arg4,Arg5,Arg6,Arg7)const,const Object & o,A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6,A7 & a7)
```

AST · строки 684–686

```
685 Возвращает (o.*func)(a1, a2, a3, a4, a5, a6, a7)
```

<a id="sym-1681170"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 694 · function

```
Result boost::lambda::function_adaptor::apply(Result (Object::* func)(Arg1,Arg2,Arg3,Arg4,Arg5,Arg6,Arg7),Object * o,A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6,A7 & a7)
```

AST с фрагментами · строки 694–696

```
695 Возвращает (o->*func)(a1, a2, a3, a4, a5, a6, a7)
```

<a id="sym-1681171"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 698 · function

```
Result boost::lambda::function_adaptor::apply(Result (Object::* func)(Arg1,Arg2,Arg3,Arg4,Arg5,Arg6,Arg7),Object & o,A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6,A7 & a7)
```

AST · строки 698–700

```
699 Возвращает (o.*func)(a1, a2, a3, a4, a5, a6, a7)
```

<a id="sym-1681172"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 708 · function

```
Result boost::lambda::function_adaptor::apply(Result (* func)(Arg1,Arg2,Arg3,Arg4,Arg5,Arg6,Arg7,Arg8),A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6,A7 & a7,A8 & a8)
```

Возвращает результат func с аргументами a1, a2, a3, a4, a5, a6, a7, a8. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 708–710

```
709 Возвращает func(a1, a2, a3, a4, a5, a6, a7, a8)
```

<a id="sym-1681173"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 718 · function

```
Result boost::lambda::function_adaptor::apply(Result (* func)(Arg1,Arg2,Arg3,Arg4,Arg5,Arg6,Arg7,Arg8),A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6,A7 & a7,A8 & a8)
```

Возвращает результат func с аргументами a1, a2, a3, a4, a5, a6, a7, a8. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 718–720

```
719 Возвращает func(a1, a2, a3, a4, a5, a6, a7, a8)
```

<a id="sym-1681174"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 730 · function

```
Result boost::lambda::function_adaptor::apply(Result (Object::* func)(Arg1,Arg2,Arg3,Arg4,Arg5,Arg6,Arg7,Arg8)const,const Object * o,A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6,A7 & a7,A8 & a8)
```

AST с фрагментами · строки 730–732

```
731 Возвращает (o->*func)(a1, a2, a3, a4, a5, a6, a7, a8)
```

<a id="sym-1681175"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 734 · function

```
Result boost::lambda::function_adaptor::apply(Result (Object::* func)(Arg1,Arg2,Arg3,Arg4,Arg5,Arg6,Arg7,Arg8)const,const Object & o,A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6,A7 & a7,A8 & a8)
```

AST · строки 734–736

```
735 Возвращает (o.*func)(a1, a2, a3, a4, a5, a6, a7, a8)
```

<a id="sym-1681176"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 744 · function

```
Result boost::lambda::function_adaptor::apply(Result (Object::* func)(Arg1,Arg2,Arg3,Arg4,Arg5,Arg6,Arg7,Arg8),Object * o,A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6,A7 & a7,A8 & a8)
```

AST с фрагментами · строки 744–746

```
745 Возвращает (o->*func)(a1, a2, a3, a4, a5, a6, a7, a8)
```

<a id="sym-1681177"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 748 · function

```
Result boost::lambda::function_adaptor::apply(Result (Object::* func)(Arg1,Arg2,Arg3,Arg4,Arg5,Arg6,Arg7,Arg8),Object & o,A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6,A7 & a7,A8 & a8)
```

AST · строки 748–750

```
749 Возвращает (o.*func)(a1, a2, a3, a4, a5, a6, a7, a8)
```

<a id="sym-1681178"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 758 · function

```
Result boost::lambda::function_adaptor::apply(Result (* func)(Arg1,Arg2,Arg3,Arg4,Arg5,Arg6,Arg7,Arg8,Arg9),A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6,A7 & a7,A8 & a8,A9 & a9)
```

Возвращает результат func с аргументами a1, a2, a3, a4, a5, a6, a7, a8, a9. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 758–760

```
759 Возвращает func(a1, a2, a3, a4, a5, a6, a7, a8, a9)
```

<a id="sym-1681179"></a>

## boost::lambda::function_adaptor::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/function_adaptors.hpp, строка 768 · function

```
Result boost::lambda::function_adaptor::apply(Result (* func)(Arg1,Arg2,Arg3,Arg4,Arg5,Arg6,Arg7,Arg8,Arg9),A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6,A7 & a7,A8 & a8,A9 & a9)
```

Возвращает результат func с аргументами a1, a2, a3, a4, a5, a6, a7, a8, a9. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 768–770

```
769 Возвращает func(a1, a2, a3, a4, a5, a6, a7, a8, a9)
```

<a id="sym-1681180"></a>

## boost::lambda::identity::identity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/lambda_functor_base.hpp, строка 46 · function

```
boost::lambda::identity::identity(par_t t)
```

AST · строки 46–46

```
46 Инициализирует — : elem(t)
46 Пустое тело функции.
```

<a id="sym-1681181"></a>

## boost::lambda::identity::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/lambda_functor_base.hpp, строка 52 · function

```
RET boost::lambda::identity::call(CALL_FORMAL_ARGS) const
```

AST · строки 52–52

```
52 Операция — CALL_USE_ARGS
52 Возвращает elem
```

<a id="sym-1681182"></a>

## boost::lambda::var

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/lambda_functor_base.hpp, строка 60 · function

```
lambda_functor<identity<T &>> boost::lambda::var(T & t)
```

AST · строки 60–60

```
60 Возвращает identity<T&>(t)
```

<a id="sym-1681183"></a>

## boost::lambda::var

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/lambda_functor_base.hpp, строка 66 · function

```
lambda_functor<T> boost::lambda::var(const lambda_functor<T> & t)
```

AST · строки 66–66

```
66 Возвращает t
```

<a id="sym-1681184"></a>

## boost::lambda::constant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/lambda_functor_base.hpp, строка 76 · function

```
lambda_functor<identity<typename bound_argument_conversion<const T>::type>> boost::lambda::constant(const T & t)
```

AST · строки 76–78

```
77 Возвращает identity<typename bound_argument_conversion<const T>::type>(t)
```

<a id="sym-1681185"></a>

## boost::lambda::constant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/lambda_functor_base.hpp, строка 80 · function

```
lambda_functor<T> boost::lambda::constant(const lambda_functor<T> & t)
```

AST · строки 80–80

```
80 Возвращает t
```

<a id="sym-1681186"></a>

## boost::lambda::constant_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/lambda_functor_base.hpp, строка 92 · function

```
lambda_functor<identity<const T &>> boost::lambda::constant_ref(const T & t)
```

AST · строки 92–94

```
93 Возвращает identity<const T&>(t)
```

<a id="sym-1681187"></a>

## boost::lambda::constant_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/lambda_functor_base.hpp, строка 96 · function

```
lambda_functor<T> boost::lambda::constant_ref(const lambda_functor<T> & t)
```

AST · строки 96–96

```
96 Возвращает t
```

<a id="sym-1681188"></a>

## boost::lambda::to_lambda_functor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/lambda_functor_base.hpp, строка 124 · function

```
lambda_functor<identity<typename bound_argument_conversion<const T>::type>> boost::lambda::to_lambda_functor(const T & t)
```

AST · строки 124–126

```
125 Возвращает identity<typename bound_argument_conversion<const T>::type>(t)
```

<a id="sym-1681189"></a>

## boost::lambda::to_lambda_functor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/lambda_functor_base.hpp, строка 130 · function

```
lambda_functor<T> boost::lambda::to_lambda_functor(const lambda_functor<T> & t)
```

AST · строки 130–132

```
131 Возвращает t
```

<a id="sym-1681190"></a>

## boost::lambda::detail::constify_rvals::go

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/lambda_functor_base.hpp, строка 146 · function

```
const U & boost::lambda::detail::constify_rvals::go(const U & u)
```

Границы Ctags · строки 146–146

```
146 Возвращает u
```

<a id="sym-1681191"></a>

## boost::lambda::detail::constify_rvals::go

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/lambda_functor_base.hpp, строка 151 · function

```
U & boost::lambda::detail::constify_rvals::go(U & u)
```

Границы Ctags · строки 151–151

```
151 Возвращает u
```

<a id="sym-1681192"></a>

## boost::lambda::detail::is_null_type::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/lambda_functor_base.hpp, строка 159 · prototype

```
boost::lambda::detail::is_null_type::BOOST_STATIC_CONSTANT(bool,value=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

Комментарий исходника

```
check whether one of the elements of a tuple (cons list) is of type
null_type. Needed, because the compiler goes ahead and instantiates
sig template for nullary case even if the nullary operator() is not
called
```

<a id="sym-1681193"></a>

## boost::lambda::detail::is_null_type::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/lambda_functor_base.hpp, строка 162 · prototype

```
boost::lambda::detail::is_null_type::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681194"></a>

## boost::lambda::detail::has_null_type::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/lambda_functor_base.hpp, строка 165 · prototype

```
boost::lambda::detail::has_null_type::BOOST_STATIC_CONSTANT(bool,value=(is_null_type<typename Tuple::head_type>::value||has_null_type<typename Tuple::tail_type>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681195"></a>

## boost::lambda::detail::has_null_type::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/lambda_functor_base.hpp, строка 168 · prototype

```
boost::lambda::detail::has_null_type::BOOST_STATIC_CONSTANT(bool,value=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681196"></a>

## boost::lambda::lambda_functor_base::lambda_functor_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/lambda_functor_base.hpp, строка 281 · function

```
boost::lambda::lambda_functor_base::lambda_functor_base(const Args & a)
```

AST · строки 281–281

```
281 Инициализирует — : args(a)
281 Пустое тело функции.
```

<a id="sym-1681197"></a>

## boost::lambda::lambda_functor_base::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/lambda_functor_base.hpp, строка 286 · function

```
RET boost::lambda::lambda_functor_base::call(CALL_FORMAL_ARGS) const
```

AST · строки 286–290

```
288 Возвращает detail::constify_rvals<RET>::go( detail::r_select<RET>::go(boost::tuples::get<0>(args), CALL_ACTUAL_ARGS))
```

<a id="sym-1681198"></a>

## boost::lambda::lambda_functor_base::lambda_functor_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/lambda_functor_base.hpp, строка 301 · function

```
boost::lambda::lambda_functor_base::lambda_functor_base(const Args & a)
```

AST · строки 301–301

```
301 Инициализирует — : args(a)
301 Пустое тело функции.
```

<a id="sym-1681199"></a>

## boost::lambda::lambda_functor_base::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/lambda_functor_base.hpp, строка 305 · function

```
RET boost::lambda::lambda_functor_base::call(CALL_FORMAL_ARGS) const
```

AST · строки 305–309

```
307 Операция — CALL_USE_ARGS
308 Возвращает boost::tuples::get<0>(args)
```

<a id="sym-1681200"></a>

## boost::lambda::lambda_functor_base::lambda_functor_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/lambda_functor_base.hpp, строка 325 · function

```
boost::lambda::lambda_functor_base::lambda_functor_base()
```

AST · строки 325–325

```
325 Пустое тело функции.
```

<a id="sym-1681201"></a>

## boost::lambda::lambda_functor_base::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/lambda_functor_base.hpp, строка 328 · function

```
RET boost::lambda::lambda_functor_base::call(CALL_FORMAL_ARGS) const
```

AST · строки 328–330

```
329 Возвращает CALL_USE_ARGS
```

<a id="sym-1681202"></a>

## boost::lambda::lambda_functor_base::lambda_functor_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/lambda_functor_base.hpp, строка 356 · function

```
boost::lambda::lambda_functor_base::lambda_functor_base(const Args &)
```

AST · строки 356–356

```
356 Пустое тело функции.
```

<a id="sym-1681203"></a>

## boost::lambda::lambda_functor_base::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/lambda_functor_base.hpp, строка 363 · function

```
RET boost::lambda::lambda_functor_base::call(CALL_FORMAL_ARGS) const
```

AST · строки 363–366

```
364 Операция — CALL_USE_ARGS
365 Возвращает Act::template apply<RET>()
```

<a id="sym-1681204"></a>

## boost::lambda::placeholder::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/lambda_functors.hpp, строка 84 · function

```
RET boost::lambda::placeholder::call(CALL_FORMAL_ARGS) const
```

AST · строки 84–88

```
85 Вызывает BOOST_STATIC_ASSERT(boost::is_reference<RET>::value)
86 Операция — CALL_USE_ARGS
87 Возвращает a
```

<a id="sym-1681205"></a>

## boost::lambda::placeholder::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/lambda_functors.hpp, строка 98 · function

```
RET boost::lambda::placeholder::call(CALL_FORMAL_ARGS) const
```

AST · строки 98–98

```
98 Операция — CALL_USE_ARGS
98 Возвращает b
```

<a id="sym-1681206"></a>

## boost::lambda::placeholder::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/lambda_functors.hpp, строка 108 · function

```
RET boost::lambda::placeholder::call(CALL_FORMAL_ARGS) const
```

AST · строки 108–108

```
108 Операция — CALL_USE_ARGS
108 Возвращает c
```

<a id="sym-1681207"></a>

## boost::lambda::placeholder::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/lambda_functors.hpp, строка 118 · function

```
RET boost::lambda::placeholder::call(CALL_FORMAL_ARGS) const
```

AST · строки 118–118

```
118 Операция — CALL_USE_ARGS
118 Возвращает env
```

<a id="sym-1681208"></a>

## boost::lambda::lambda_functor::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/lambda_functors.hpp, строка 143 · prototype

```
boost::lambda::lambda_functor::BOOST_STATIC_CONSTANT(int,arity_bits=get_arity<T>::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681209"></a>

## boost::lambda::lambda_functor::lambda_functor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/lambda_functors.hpp, строка 148 · function

```
boost::lambda::lambda_functor::lambda_functor()
```

AST · строки 148–148

```
148 Пустое тело функции.
```

<a id="sym-1681210"></a>

## boost::lambda::lambda_functor::lambda_functor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/lambda_functors.hpp, строка 149 · function

```
boost::lambda::lambda_functor::lambda_functor(const lambda_functor & l)
```

AST · строки 149–149

```
149 Инициализирует — : inherited(l)
149 Пустое тело функции.
```

<a id="sym-1681211"></a>

## boost::lambda::lambda_functor::lambda_functor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/lambda_functors.hpp, строка 151 · function

```
boost::lambda::lambda_functor::lambda_functor(const T & t)
```

AST · строки 151–151

```
151 Инициализирует — : inherited(t)
151 Пустое тело функции.
```

<a id="sym-1681212"></a>

## boost::lambda::lambda_functor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/lambda_functors.hpp, строка 184 · function

```
nullary_return_type boost::lambda::lambda_functor::operator ()() const
```

AST · строки 184–188

```
185 Возвращает inherited::template call<nullary_return_type> (cnull_type(), cnull_type(), cnull_type(), cnull_type())
```

<a id="sym-1681213"></a>

## boost::lambda::lambda_functor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/lambda_functors.hpp, строка 192 · function

```
inherited::sig::type boost::lambda::lambda_functor::operator ()(A & a) const
```

AST · строки 192–196

```
193 Возвращает inherited::template call< typename inherited::template sig<tuple<A&> >::type >(a, cnull_type(), cnull_type(), cnull_type())
```

<a id="sym-1681214"></a>

## boost::lambda::lambda_functor::BOOST_LAMBDA_DISABLE_IF_ARRAY1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/lambda_functors.hpp, строка 199 · function

```
boost::lambda::lambda_functor::BOOST_LAMBDA_DISABLE_IF_ARRAY1(A,inherited::template sig<tuple<A const &>>)
```

Границы Ctags · строки 199–204

```
201 Возвращает inherited::template call< typename inherited::template sig<tuple<A const&> >::type >(a, cnull_type(), cnull_type(), cnull_type())
```

<a id="sym-1681215"></a>

## boost::lambda::lambda_functor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/lambda_functors.hpp, строка 208 · function

```
inherited::sig::type boost::lambda::lambda_functor::operator ()(A & a,B & b) const
```

AST · строки 208–212

```
209 Возвращает inherited::template call< typename inherited::template sig<tuple<A&, B&> >::type >(a, b, cnull_type(), cnull_type())
```

<a id="sym-1681216"></a>

## boost::lambda::lambda_functor::BOOST_LAMBDA_DISABLE_IF_ARRAY2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/lambda_functors.hpp, строка 215 · function

```
boost::lambda::lambda_functor::BOOST_LAMBDA_DISABLE_IF_ARRAY2(A,B,inherited::template sig<tuple<A const &,B &>>)
```

Границы Ctags · строки 215–220

```
217 Возвращает inherited::template call< typename inherited::template sig<tuple<A const&, B&> >::type >(a, b, cnull_type(), cnull_type())
```

<a id="sym-1681217"></a>

## boost::lambda::lambda_functor::BOOST_LAMBDA_DISABLE_IF_ARRAY2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/lambda_functors.hpp, строка 223 · function

```
boost::lambda::lambda_functor::BOOST_LAMBDA_DISABLE_IF_ARRAY2(A,B,inherited::template sig<tuple<A &,B const &>>)
```

Границы Ctags · строки 223–228

```
225 Возвращает inherited::template call< typename inherited::template sig<tuple<A&, B const&> >::type >(a, b, cnull_type(), cnull_type())
```

<a id="sym-1681218"></a>

## boost::lambda::lambda_functor::BOOST_LAMBDA_DISABLE_IF_ARRAY2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/lambda_functors.hpp, строка 231 · function

```
boost::lambda::lambda_functor::BOOST_LAMBDA_DISABLE_IF_ARRAY2(A,B,inherited::template sig<tuple<A const &,B const &>>)
```

Границы Ctags · строки 231–236

```
233 Возвращает inherited::template call< typename inherited::template sig<tuple<A const&, B const&> >::type >(a, b, cnull_type(), cnull_type())
```

<a id="sym-1681219"></a>

## boost::lambda::lambda_functor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/lambda_functors.hpp, строка 240 · function

```
inherited::sig::type boost::lambda::lambda_functor::operator ()(A & a,B & b,C & c) const
```

AST · строки 240–245

```
242 Возвращает inherited::template call< typename inherited::template sig<tuple<A&, B&, C&> >::type >(a, b, c, cnull_type())
```

<a id="sym-1681220"></a>

## boost::lambda::lambda_functor::BOOST_LAMBDA_DISABLE_IF_ARRAY3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/lambda_functors.hpp, строка 248 · function

```
boost::lambda::lambda_functor::BOOST_LAMBDA_DISABLE_IF_ARRAY3(A,B,C,inherited::template sig<tuple<A const &,B const &,C const &>>)
```

Границы Ctags · строки 248–254

```
251 Возвращает inherited::template call< typename inherited::template sig<tuple<A const&, B const&, C const&> >::type >(a, b, c, cnull_type())
```

<a id="sym-1681221"></a>

## boost::lambda::lambda_functor::internal_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/lambda_functors.hpp, строка 259 · function

```
inherited::sig::type boost::lambda::lambda_functor::internal_call(CALL_FORMAL_ARGS) const
```

AST · строки 259–263

```
260 Возвращает inherited::template call<typename inherited::template sig<tuple<CALL_REFERENCE_TYPES> >::type>(CALL_ACTUAL_ARGS)
```

<a id="sym-1681222"></a>

## boost::lambda::lambda_functor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/lambda_functors.hpp, строка 270 · function

```
const lambda_functor<lambda_functor_base<other_action<assignment_action>,boost::tuple<lambda_functor,typename const_copy_argument<const A>::type>>> boost::lambda::lambda_functor::operator =(const A & a) const
```

AST · строки 270–277

```
271 Возвращает lambda_functor_base< other_action<assignment_action>, boost::tuple<lambda_functor, typename const_copy_argument <const A>::type> > ( boost::tuple<lambda_functor, typename const_copy_argument <const A>::type>(*this, a) )
```

<a id="sym-1681223"></a>

## boost::lambda::lambda_functor::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/lambda_functors.hpp, строка 284 · function

```
const lambda_functor<lambda_functor_base<other_action<subscript_action>,boost::tuple<lambda_functor,typename const_copy_argument<const A>::type>>> boost::lambda::lambda_functor::operator [](const A & a) const
```

AST · строки 284–291

```
285 Возвращает lambda_functor_base< other_action<subscript_action>, boost::tuple<lambda_functor, typename const_copy_argument <const A>::type> > ( boost::tuple<lambda_functor, typename const_copy_argument <const A>::type>(*this, a ) )
```

<a id="sym-1681224"></a>

## boost::lambda::detail::do_nothing

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/lambda_fwd.hpp, строка 62 · function

```
void boost::lambda::detail::do_nothing(A1 &,A2 &,A3 &,A4 &)
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-1681225"></a>

## boost::lambda::detail::IF_value_::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/lambda_traits.hpp, строка 68 · prototype

```
boost::lambda::detail::IF_value_::BOOST_STATIC_CONSTANT(int,value=T::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681226"></a>

## boost::lambda::detail::IF_value::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/lambda_traits.hpp, строка 75 · prototype

```
boost::lambda::detail::IF_value::BOOST_STATIC_CONSTANT(int,value=(IF_value_<typename IF<C,T,E>::RET>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681227"></a>

## boost::lambda::detail::is_lambda_functor_::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/lambda_traits.hpp, строка 123 · prototype

```
boost::lambda::detail::is_lambda_functor_::BOOST_STATIC_CONSTANT(bool,value=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681228"></a>

## boost::lambda::detail::is_lambda_functor_::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/lambda_traits.hpp, строка 127 · prototype

```
boost::lambda::detail::is_lambda_functor_::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681229"></a>

## boost::lambda::is_lambda_functor::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/lambda_traits.hpp, строка 134 · prototype

```
boost::lambda::is_lambda_functor::BOOST_STATIC_CONSTANT(bool,value=detail::is_lambda_functor_<typename detail::remove_reference_and_cv<T>::type>::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681230"></a>

## boost::lambda::detail::bind_type_generator::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/lambda_traits.hpp, строка 552 · prototype

```
boost::lambda::detail::bind_type_generator::BOOST_STATIC_CONSTANT(int,nof_elems=boost::tuples::length<args_t>::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681231"></a>

## boost::lambda::make_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/lambda_traits.hpp, строка 575 · function

```
const T & boost::lambda::make_const(const T & t)
```

Границы Ctags · строки 575–575

```
575 Возвращает t
```

<a id="sym-1681232"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 33 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_data_member=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681233"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 34 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_function_member=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681234"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 42 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_data_member=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681235"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 43 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_function_member=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681236"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 51 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_data_member=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681237"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 52 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_function_member=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681238"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 60 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_data_member=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681239"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 61 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_function_member=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681240"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 69 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_data_member=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681241"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 70 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_function_member=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681242"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 79 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_data_member=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681243"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 80 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_function_member=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681244"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 87 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_data_member=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681245"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 88 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_function_member=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681246"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 95 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_data_member=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681247"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 96 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_function_member=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681248"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 103 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_data_member=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681249"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 104 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_function_member=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681250"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 111 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_data_member=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681251"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 112 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_function_member=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681252"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 119 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_data_member=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681253"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 120 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_function_member=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681254"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 128 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_data_member=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681255"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 129 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_function_member=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681256"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 137 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_data_member=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681257"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 138 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_function_member=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681258"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 146 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_data_member=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681259"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 147 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_function_member=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681260"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 155 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_data_member=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681261"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 156 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_function_member=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681262"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 164 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_data_member=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681263"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 165 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_function_member=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681264"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 172 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_data_member=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681265"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 173 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_function_member=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681266"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 180 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_data_member=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681267"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 181 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_function_member=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681268"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 188 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_data_member=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681269"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 189 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_function_member=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681270"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 196 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_data_member=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681271"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 197 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_function_member=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681272"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 204 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_data_member=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681273"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 205 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_function_member=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681274"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 213 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_data_member=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681275"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 214 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_function_member=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681276"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 222 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_data_member=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681277"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 223 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_function_member=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681278"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 231 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_data_member=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681279"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 232 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_function_member=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681280"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 240 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_data_member=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681281"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 241 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_function_member=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681282"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 249 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_data_member=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681283"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 250 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_function_member=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681284"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 257 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_data_member=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681285"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 258 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_function_member=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681286"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 265 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_data_member=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681287"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 266 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_function_member=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681288"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 273 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_data_member=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681289"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 274 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_function_member=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681290"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 281 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_data_member=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681291"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 282 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_function_member=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681292"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 289 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_data_member=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681293"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 290 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_function_member=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681294"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 298 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_data_member=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681295"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 299 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_function_member=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681296"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 307 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_data_member=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681297"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 308 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_function_member=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681298"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 316 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_data_member=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681299"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 317 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_function_member=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681300"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 325 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_data_member=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681301"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 326 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_function_member=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681302"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 334 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_data_member=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681303"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 335 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_function_member=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681304"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 342 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_data_member=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681305"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 343 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_function_member=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681306"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 350 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_data_member=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681307"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 351 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_function_member=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681308"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 358 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_data_member=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681309"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 359 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_function_member=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681310"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 372 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_data_member=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681311"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 373 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_function_member=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681312"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 381 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_data_member=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681313"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 382 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_function_member=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681314"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 390 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_data_member=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681315"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 391 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_function_member=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681316"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 399 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_data_member=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681317"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 400 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_function_member=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681318"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 408 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_data_member=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681319"></a>

## boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 409 · prototype

```
boost::lambda::detail::member_pointer::BOOST_STATIC_CONSTANT(bool,is_function_member=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681320"></a>

## boost::lambda::detail::member_pointer_caller::member_pointer_caller

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 437 · function

```
boost::lambda::detail::member_pointer_caller::member_pointer_caller(const A & aa,const B & bb)
```

AST · строки 437–437

```
437 Инициализирует — : a(aa), b(bb)
437 Пустое тело функции.
```

<a id="sym-1681321"></a>

## boost::lambda::detail::member_pointer_caller::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 439 · function

```
RET boost::lambda::detail::member_pointer_caller::operator ()() const
```

AST с фрагментами · строки 439–439

```
439 Возвращает (a->*b)()
```

<a id="sym-1681322"></a>

## boost::lambda::detail::member_pointer_caller::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 442 · function

```
RET boost::lambda::detail::member_pointer_caller::operator ()(const A1 & a1) const
```

AST с фрагментами · строки 442–442

```
442 Возвращает (a->*b)(a1)
```

<a id="sym-1681323"></a>

## boost::lambda::detail::member_pointer_caller::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 445 · function

```
RET boost::lambda::detail::member_pointer_caller::operator ()(const A1 & a1,const A2 & a2) const
```

AST с фрагментами · строки 445–445

```
445 Возвращает (a->*b)(a1, a2)
```

<a id="sym-1681324"></a>

## boost::lambda::detail::member_pointer_caller::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 448 · function

```
RET boost::lambda::detail::member_pointer_caller::operator ()(const A1 & a1,const A2 & a2,const A3 & a3) const
```

AST с фрагментами · строки 448–450

```
449 Возвращает (a->*b)(a1, a2, a3)
```

<a id="sym-1681325"></a>

## boost::lambda::detail::member_pointer_caller::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 453 · function

```
RET boost::lambda::detail::member_pointer_caller::operator ()(const A1 & a1,const A2 & a2,const A3 & a3,const A4 & a4) const
```

AST с фрагментами · строки 453–456

```
455 Возвращает (a->*b)(a1, a2, a3, a4)
```

<a id="sym-1681326"></a>

## boost::lambda::detail::member_pointer_caller::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 459 · function

```
RET boost::lambda::detail::member_pointer_caller::operator ()(const A1 & a1,const A2 & a2,const A3 & a3,const A4 & a4,const A5 & a5) const
```

AST с фрагментами · строки 459–462

```
461 Возвращает (a->*b)(a1, a2, a3, a4, a5)
```

<a id="sym-1681327"></a>

## boost::lambda::detail::member_pointer_caller::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 465 · function

```
RET boost::lambda::detail::member_pointer_caller::operator ()(const A1 & a1,const A2 & a2,const A3 & a3,const A4 & a4,const A5 & a5,const A6 & a6) const
```

AST с фрагментами · строки 465–468

```
467 Возвращает (a->*b)(a1, a2, a3, a4, a5, a6)
```

<a id="sym-1681328"></a>

## boost::lambda::detail::member_pointer_caller::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 472 · function

```
RET boost::lambda::detail::member_pointer_caller::operator ()(const A1 & a1,const A2 & a2,const A3 & a3,const A4 & a4,const A5 & a5,const A6 & a6,const A7 & a7) const
```

AST с фрагментами · строки 472–475

```
474 Возвращает (a->*b)(a1, a2, a3, a4, a5, a6, a7)
```

<a id="sym-1681329"></a>

## boost::lambda::detail::member_pointer_caller::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 479 · function

```
RET boost::lambda::detail::member_pointer_caller::operator ()(const A1 & a1,const A2 & a2,const A3 & a3,const A4 & a4,const A5 & a5,const A6 & a6,const A7 & a7,const A8 & a8) const
```

AST с фрагментами · строки 479–483

```
482 Возвращает (a->*b)(a1, a2, a3, a4, a5, a6, a7, a8)
```

<a id="sym-1681330"></a>

## boost::lambda::detail::member_pointer_caller::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 487 · function

```
RET boost::lambda::detail::member_pointer_caller::operator ()(const A1 & a1,const A2 & a2,const A3 & a3,const A4 & a4,const A5 & a5,const A6 & a6,const A7 & a7,const A8 & a8,const A9 & a9) const
```

AST с фрагментами · строки 487–491

```
490 Возвращает (a->*b)(a1, a2, a3, a4, a5, a6, a7, a8, a9)
```

<a id="sym-1681331"></a>

## boost::lambda::detail::member_pointer_action_helper::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 511 · function

```
RET boost::lambda::detail::member_pointer_action_helper::apply(A & a,B & b)
```

AST с фрагментами · строки 511–513

```
512 Возвращает a->*b
```

<a id="sym-1681332"></a>

## boost::lambda::detail::member_pointer_action_helper::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 557 · function

```
RET boost::lambda::detail::member_pointer_action_helper::apply(A & a,B & b)
```

AST с фрагментами · строки 557–560

```
559 Возвращает a->*b
```

<a id="sym-1681333"></a>

## boost::lambda::detail::member_pointer_action_helper::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 586 · function

```
RET boost::lambda::detail::member_pointer_action_helper::apply(A & a,B & b)
```

AST · строки 586–596

```
587 Операция — typedef typename ::boost::remove_cv<B>::type plainB;
588 Операция — typedef typename detail::member_pointer<plainB>::type ret_t;
589 Операция — typedef typename ::boost::remove_cv<A>::type plainA;
595 Возвращает detail::member_pointer_caller<ret_t, plainA, plainB>(a, b)
```

<a id="sym-1681334"></a>

## boost::lambda::other_action::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 613 · function

```
RET boost::lambda::other_action::apply(A & a,B & b)
```

AST · строки 613–623

```
614 Операция — typedef typename ::boost::remove_cv<B>::type plainB;
617 Возвращает detail::member_pointer_action_helper< boost::is_pointer<A>::value && detail::member_pointer<plainB>::is_data_member, boost::is_pointer<A>::value && detail::member_pointer<plainB>::is_function_member >::template apply<RET>(a, b)
```

<a id="sym-1681335"></a>

## boost::lambda::operator ->*

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 678 · function

```
boost::lambda::operator ->*(const lambda_functor<Arg1> & a1,const Arg2 & a2)
```

AST · строки 678–687

```
680 Возвращает lambda_functor_base< action<2, other_action<member_pointer_action> >, tuple<lambda_functor<Arg1>, typename const_copy_argument<Arg2>::type> > (tuple<lambda_functor<Arg1>, typename const_copy_argument<Arg2>::type>(a1, a2))
```

<a id="sym-1681336"></a>

## boost::lambda::operator ->*

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 697 · function

```
const lambda_functor<lambda_functor_base<action<2,other_action<member_pointer_action>>,tuple<lambda_functor<Arg1>,lambda_functor<Arg2>>>> boost::lambda::operator ->*(const lambda_functor<Arg1> & a1,const lambda_functor<Arg2> & a2)
```

AST · строки 697–705

```
699 Возвращает lambda_functor_base< action<2, other_action<member_pointer_action> >, tuple<lambda_functor<Arg1>, lambda_functor<Arg2> > > (tuple<lambda_functor<Arg1>, lambda_functor<Arg2> >(a1, a2))
```

<a id="sym-1681337"></a>

## boost::lambda::operator ->*

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/member_ptr.hpp, строка 715 · function

```
boost::lambda::operator ->*(const Arg1 & a1,const lambda_functor<Arg2> & a2)
```

AST · строки 715–724

```
717 Возвращает lambda_functor_base< action<2, other_action<member_pointer_action> >, tuple<typename const_copy_argument<Arg1>::type, lambda_functor<Arg2> > > (tuple<typename const_copy_argument<Arg1>::type, lambda_functor<Arg2> >(a1, a2))
```

<a id="sym-1681338"></a>

## boost::lambda::is_protectable::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/operator_actions.hpp, строка 81 · prototype

```
boost::lambda::is_protectable::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681339"></a>

## boost::lambda::is_protectable::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/operator_actions.hpp, строка 84 · prototype

```
boost::lambda::is_protectable::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681340"></a>

## boost::lambda::is_protectable::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/operator_actions.hpp, строка 87 · prototype

```
boost::lambda::is_protectable::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681341"></a>

## boost::lambda::is_protectable::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/operator_actions.hpp, строка 90 · prototype

```
boost::lambda::is_protectable::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681342"></a>

## boost::lambda::is_protectable::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/operator_actions.hpp, строка 94 · prototype

```
boost::lambda::is_protectable::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681343"></a>

## boost::lambda::is_protectable::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/operator_actions.hpp, строка 97 · prototype

```
boost::lambda::is_protectable::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681344"></a>

## boost::lambda::is_protectable::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/operator_actions.hpp, строка 100 · prototype

```
boost::lambda::is_protectable::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681345"></a>

## boost::lambda::is_protectable::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/operator_actions.hpp, строка 104 · prototype

```
boost::lambda::is_protectable::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681346"></a>

## boost::lambda::is_protectable::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/operator_actions.hpp, строка 108 · prototype

```
boost::lambda::is_protectable::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681347"></a>

## boost::lambda::is_protectable::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/operator_actions.hpp, строка 112 · prototype

```
boost::lambda::is_protectable::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681348"></a>

## boost::lambda::is_protectable::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/operator_actions.hpp, строка 115 · prototype

```
boost::lambda::is_protectable::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681349"></a>

## boost::lambda::is_protectable::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/operator_actions.hpp, строка 119 · prototype

```
boost::lambda::is_protectable::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681350"></a>

## boost::lambda::is_protectable::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/operator_actions.hpp, строка 122 · prototype

```
boost::lambda::is_protectable::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681351"></a>

## boost::lambda::lambda_functor_base::lambda_functor_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/operator_lambda_func_base.hpp, строка 30 · function

```
boost::lambda::lambda_functor_base::lambda_functor_base(const Args & a)
```

AST · строки 30–30

```
30 Инициализирует — : args(a)
30 Пустое тело функции.
```

<a id="sym-1681352"></a>

## boost::lambda::lambda_functor_base::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/operator_lambda_func_base.hpp, строка 33 · function

```
RET boost::lambda::lambda_functor_base::call(CALL_FORMAL_ARGS) const
```

AST · строки 33–36

```
34 Возвращает detail::select(boost::tuples::get<0>(args), CALL_ACTUAL_ARGS), detail::select(boost::tuples::get<1>(args), CALL_ACTUAL_ARGS)
```

<a id="sym-1681353"></a>

## boost::lambda::lambda_functor_base::lambda_functor_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/operator_lambda_func_base.hpp, строка 92 · function

```
boost::lambda::lambda_functor_base::lambda_functor_base(const Args & a)
```

AST · строки 92–92

```
92 Инициализирует — : args(a)
92 Пустое тело функции.
```

<a id="sym-1681354"></a>

## boost::lambda::lambda_functor_base::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/operator_lambda_func_base.hpp, строка 95 · function

```
RET boost::lambda::lambda_functor_base::call(CALL_FORMAL_ARGS) const
```

AST · строки 95–98

```
96 Возвращает detail::select(boost::tuples::get<0>(args), CALL_ACTUAL_ARGS) && detail::select(boost::tuples::get<1>(args), CALL_ACTUAL_ARGS)
```

<a id="sym-1681355"></a>

## boost::lambda::lambda_functor_base::lambda_functor_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/operator_lambda_func_base.hpp, строка 112 · function

```
boost::lambda::lambda_functor_base::lambda_functor_base(const Args & a)
```

AST · строки 112–112

```
112 Инициализирует — : args(a)
112 Пустое тело функции.
```

<a id="sym-1681356"></a>

## boost::lambda::lambda_functor_base::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/operator_lambda_func_base.hpp, строка 115 · function

```
RET boost::lambda::lambda_functor_base::call(CALL_FORMAL_ARGS) const
```

AST · строки 115–118

```
116 Возвращает detail::select(boost::tuples::get<0>(args), CALL_ACTUAL_ARGS) || detail::select(boost::tuples::get<1>(args), CALL_ACTUAL_ARGS)
```

<a id="sym-1681357"></a>

## boost::lambda::lambda_functor_base::lambda_functor_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/operator_lambda_func_base.hpp, строка 132 · function

```
boost::lambda::lambda_functor_base::lambda_functor_base(const Args & a)
```

AST · строки 132–132

```
132 Инициализирует — : args(a)
132 Пустое тело функции.
```

<a id="sym-1681358"></a>

## boost::lambda::lambda_functor_base::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/operator_lambda_func_base.hpp, строка 135 · function

```
RET boost::lambda::lambda_functor_base::call(CALL_FORMAL_ARGS) const
```

AST · строки 135–138

```
136 Возвращает detail::select(boost::tuples::get<0>(args), CALL_ACTUAL_ARGS) [detail::select(boost::tuples::get<1>(args), CALL_ACTUAL_ARGS)]
```

<a id="sym-1681359"></a>

## boost::lambda::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/operators.hpp, строка 204 · function

```
boost::lambda::operator <<(const lambda_functor<Arg> & a,Ret (& b)(ManipArg))
```

AST · строки 204–212

```
206 Возвращает lambda_functor_base< bitwise_action<leftshift_action>, tuple<lambda_functor<Arg>, Ret(&)(ManipArg)> > ( tuple<lambda_functor<Arg>, Ret(&)(ManipArg)>(a, b) )
```

<a id="sym-1681360"></a>

## boost::lambda::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/operators.hpp, строка 222 · function

```
const lambda_functor<lambda_functor_base<bitwise_action<rightshift_action>,tuple<lambda_functor<Arg>,Ret (&)(ManipArg)>>> boost::lambda::operator >>(const lambda_functor<Arg> & a,Ret (& b)(ManipArg))
```

AST · строки 222–230

```
224 Возвращает lambda_functor_base< bitwise_action<rightshift_action>, tuple<lambda_functor<Arg>, Ret(&)(ManipArg)> > ( tuple<lambda_functor<Arg>, Ret(&)(ManipArg)>(a, b) )
```

<a id="sym-1681361"></a>

## boost::lambda::ret

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/ret.hpp, строка 46 · function

```
const lambda_functor<lambda_functor_base<explicit_return_type_action<RET>,tuple<lambda_functor<Arg>>>> boost::lambda::ret(const lambda_functor<Arg> & a1)
```

AST · строки 46–54

```
48 Возвращает lambda_functor_base< explicit_return_type_action<RET>, tuple<lambda_functor<Arg> > > (tuple<lambda_functor<Arg> >(a1))
```

<a id="sym-1681362"></a>

## boost::lambda::protect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/ret.hpp, строка 60 · function

```
const T & boost::lambda::protect(const T & t)
```

Границы Ctags · строки 60–60

```
60 Возвращает t
```

<a id="sym-1681363"></a>

## boost::lambda::protect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/ret.hpp, строка 70 · function

```
const lambda_functor<lambda_functor_base<protect_action,tuple<lambda_functor<Arg>>>> boost::lambda::protect(const lambda_functor<Arg> & a1)
```

AST · строки 70–78

```
72 Возвращает lambda_functor_base< protect_action, tuple<lambda_functor<Arg> > > (tuple<lambda_functor<Arg> >(a1))
```

<a id="sym-1681364"></a>

## boost::lambda::non_lambda_functor::non_lambda_functor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/ret.hpp, строка 105 · function

```
boost::lambda::non_lambda_functor::non_lambda_functor(const LambdaFunctor & a)
```

AST · строки 105–105

```
105 Инициализирует — : lf(a)
105 Пустое тело функции.
```

<a id="sym-1681365"></a>

## boost::lambda::non_lambda_functor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/ret.hpp, строка 108 · function

```
LambdaFunctor::nullary_return_type boost::lambda::non_lambda_functor::operator ()() const
```

AST · строки 108–112

```
109 Возвращает lf.template call<typename LambdaFunctor::nullary_return_type> (cnull_type(), cnull_type(), cnull_type(), cnull_type())
```

<a id="sym-1681366"></a>

## boost::lambda::non_lambda_functor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/ret.hpp, строка 116 · function

```
sig<tuple<const non_lambda_functor,A &>>::type boost::lambda::non_lambda_functor::operator ()(A & a) const
```

AST · строки 116–118

```
117 Возвращает lf.template call<typename sig<tuple<const non_lambda_functor, A&> >::type >(a, cnull_type(), cnull_type(), cnull_type())
```

<a id="sym-1681367"></a>

## boost::lambda::non_lambda_functor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/ret.hpp, строка 122 · function

```
sig<tuple<const non_lambda_functor,A &,B &>>::type boost::lambda::non_lambda_functor::operator ()(A & a,B & b) const
```

AST · строки 122–124

```
123 Возвращает lf.template call<typename sig<tuple<const non_lambda_functor, A&, B&> >::type >(a, b, cnull_type(), cnull_type())
```

<a id="sym-1681368"></a>

## boost::lambda::non_lambda_functor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/ret.hpp, строка 128 · function

```
sig<tuple<const non_lambda_functor,A &,B &,C &>>::type boost::lambda::non_lambda_functor::operator ()(A & a,B & b,C & c) const
```

AST · строки 128–130

```
129 Возвращает lf.template call<typename sig<tuple<const non_lambda_functor, A&, B&, C&> >::type>(a, b, c, cnull_type())
```

<a id="sym-1681369"></a>

## boost::lambda::unlambda

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/ret.hpp, строка 134 · function

```
const Arg & boost::lambda::unlambda(const Arg & a)
```

Границы Ctags · строки 134–134

```
134 Возвращает a
```

<a id="sym-1681370"></a>

## boost::lambda::unlambda

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/ret.hpp, строка 138 · function

```
const non_lambda_functor<lambda_functor<Arg>> boost::lambda::unlambda(const lambda_functor<Arg> & a)
```

AST · строки 138–141

```
140 Возвращает non_lambda_functor<lambda_functor<Arg> >(a)
```

<a id="sym-1681371"></a>

## boost::lambda::const_incorrect_lambda_functor::const_incorrect_lambda_functor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/ret.hpp, строка 160 · function

```
boost::lambda::const_incorrect_lambda_functor::const_incorrect_lambda_functor(const LambdaFunctor & a)
```

AST · строки 160–160

```
160 Инициализирует — : lf(a)
160 Пустое тело функции.
```

<a id="sym-1681372"></a>

## boost::lambda::const_incorrect_lambda_functor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/ret.hpp, строка 172 · function

```
sig<tuple<const const_incorrect_lambda_functor,A &>>::type boost::lambda::const_incorrect_lambda_functor::operator ()(const A & a) const
```

AST · строки 172–174

```
173 Возвращает lf.template call<typename sig<tuple<const const_incorrect_lambda_functor, A&> >::type >(const_cast<A&>(a), cnull_type(), cnull_type(), cnull_type())
```

<a id="sym-1681373"></a>

## boost::lambda::const_incorrect_lambda_functor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/ret.hpp, строка 178 · function

```
sig<tuple<const const_incorrect_lambda_functor,A &,B &>>::type boost::lambda::const_incorrect_lambda_functor::operator ()(const A & a,const B & b) const
```

AST · строки 178–180

```
179 Возвращает lf.template call<typename sig<tuple<const const_incorrect_lambda_functor, A&, B&> >::type >(const_cast<A&>(a), const_cast<B&>(b), cnull_type(), cnull_type())
```

<a id="sym-1681374"></a>

## boost::lambda::const_incorrect_lambda_functor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/ret.hpp, строка 184 · function

```
sig<tuple<const const_incorrect_lambda_functor,A &,B &,C &>>::type boost::lambda::const_incorrect_lambda_functor::operator ()(const A & a,const B & b,const C & c) const
```

AST · строки 184–186

```
185 Возвращает lf.template call<typename sig<tuple<const const_incorrect_lambda_functor, A&, B&, C&> >::type>(const_cast<A&>(a), const_cast<B&>(b), const_cast<C&>(c), cnull_type())
```

<a id="sym-1681375"></a>

## boost::lambda::const_parameter_lambda_functor::const_parameter_lambda_functor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/ret.hpp, строка 201 · function

```
boost::lambda::const_parameter_lambda_functor::const_parameter_lambda_functor(const LambdaFunctor & a)
```

AST · строки 201–201

```
201 Инициализирует — : lf(a)
201 Пустое тело функции.
```

<a id="sym-1681376"></a>

## boost::lambda::const_parameter_lambda_functor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/ret.hpp, строка 213 · function

```
sig<tuple<const const_parameter_lambda_functor,const A &>>::type boost::lambda::const_parameter_lambda_functor::operator ()(const A & a) const
```

AST · строки 213–215

```
214 Возвращает lf.template call<typename sig<tuple<const const_parameter_lambda_functor, const A&> >::type >(a, cnull_type(), cnull_type(), cnull_type())
```

<a id="sym-1681377"></a>

## boost::lambda::const_parameter_lambda_functor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/ret.hpp, строка 219 · function

```
sig<tuple<const const_parameter_lambda_functor,const A &,const B &>>::type boost::lambda::const_parameter_lambda_functor::operator ()(const A & a,const B & b) const
```

AST · строки 219–221

```
220 Возвращает lf.template call<typename sig<tuple<const const_parameter_lambda_functor, const A&, const B&> >::type >(a, b, cnull_type(), cnull_type())
```

<a id="sym-1681378"></a>

## boost::lambda::const_parameter_lambda_functor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/ret.hpp, строка 226 · function

```
sig<tuple<const const_parameter_lambda_functor,const A &,const B &,const C &>>::type boost::lambda::const_parameter_lambda_functor::operator ()(const A & a,const B & b,const C & c) const
```

AST · строки 226–228

```
227 Возвращает lf.template call<typename sig<tuple<const const_parameter_lambda_functor, const A&, const B&, const C&> >::type>(a, b, c, cnull_type())
```

<a id="sym-1681379"></a>

## boost::lambda::break_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/ret.hpp, строка 233 · function

```
const const_incorrect_lambda_functor<lambda_functor<Arg>> boost::lambda::break_const(const lambda_functor<Arg> & lf)
```

AST · строки 233–236

```
235 Возвращает const_incorrect_lambda_functor<lambda_functor<Arg> >(lf)
```

<a id="sym-1681380"></a>

## boost::lambda::const_parameters

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/ret.hpp, строка 241 · function

```
const const_parameter_lambda_functor<lambda_functor<Arg>> boost::lambda::const_parameters(const lambda_functor<Arg> & lf)
```

AST · строки 241–244

```
243 Возвращает const_parameter_lambda_functor<lambda_functor<Arg> >(lf)
```

<a id="sym-1681381"></a>

## boost::lambda::voidifier_action::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/ret.hpp, строка 255 · function

```
void boost::lambda::voidifier_action::apply(A &)
```

AST · строки 255–255

```
255 Пустое тело функции.
```

<a id="sym-1681382"></a>

## boost::lambda::make_void

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/ret.hpp, строка 270 · function

```
const lambda_functor<lambda_functor_base<action<1,voidifier_action>,tuple<lambda_functor<Arg1>>>> boost::lambda::make_void(const lambda_functor<Arg1> & a1)
```

AST · строки 270–277

```
271 Возвращает lambda_functor_base< action<1, voidifier_action>, tuple<lambda_functor<Arg1> > > (tuple<lambda_functor<Arg1> > (a1))
```

<a id="sym-1681383"></a>

## boost::lambda::make_void

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/ret.hpp, строка 287 · function

```
const lambda_functor<lambda_functor_base<do_nothing_action,null_type>> boost::lambda::make_void(const Arg1 &)
```

AST · строки 287–290

```
288 Возвращает lambda_functor_base<do_nothing_action, null_type>()
```

<a id="sym-1681384"></a>

## boost::lambda::result_type_to_sig::result_type_to_sig

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/ret.hpp, строка 308 · function

```
boost::lambda::result_type_to_sig::result_type_to_sig(const T & t)
```

AST · строки 308–308

```
308 Инициализирует — : T(t)
308 Пустое тело функции.
```

<a id="sym-1681385"></a>

## boost::lambda::std_functor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/ret.hpp, строка 312 · function

```
result_type_to_sig<F> boost::lambda::std_functor(const F & f)
```

AST · строки 312–312

```
312 Возвращает f
```

<a id="sym-1681386"></a>

## boost::lambda::detail::select

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/select_functions.hpp, строка 22 · function

```
Any & boost::lambda::detail::select(Any & any,CALL_FORMAL_ARGS)
```

Границы Ctags · строки 22–22

```
22 Операция — CALL_USE_ARGS
22 Возвращает any
```

<a id="sym-1681387"></a>

## boost::lambda::detail::select

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/select_functions.hpp, строка 27 · function

```
Arg::sig::type boost::lambda::detail::select(const lambda_functor<Arg> & op,CALL_FORMAL_ARGS)
```

AST · строки 27–31

```
28 Возвращает op.template call< typename Arg::template sig<tuple<CALL_REFERENCE_TYPES> >::type >(CALL_ACTUAL_ARGS)
```

<a id="sym-1681388"></a>

## boost::lambda::detail::select

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/select_functions.hpp, строка 34 · function

```
Arg::sig::type boost::lambda::detail::select(lambda_functor<Arg> & op,CALL_FORMAL_ARGS)
```

AST · строки 34–38

```
35 Возвращает op.template call< typename Arg::template sig<tuple<CALL_REFERENCE_TYPES> >::type >(CALL_ACTUAL_ARGS)
```

<a id="sym-1681389"></a>

## boost::lambda::detail::r_select::go

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/select_functions.hpp, строка 55 · function

```
RET boost::lambda::detail::r_select::go(Any & any,CALL_FORMAL_ARGS)
```

AST · строки 55–55

```
55 Операция — CALL_USE_ARGS
55 Возвращает any
```

<a id="sym-1681390"></a>

## boost::lambda::detail::r_select::go

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/select_functions.hpp, строка 60 · function

```
RET boost::lambda::detail::r_select::go(const lambda_functor<Arg> & op,CALL_FORMAL_ARGS)
```

AST · строки 60–62

```
61 Возвращает op.template call<RET>(CALL_ACTUAL_ARGS)
```

<a id="sym-1681391"></a>

## boost::lambda::detail::r_select::go

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/select_functions.hpp, строка 65 · function

```
RET boost::lambda::detail::r_select::go(lambda_functor<Arg> & op,CALL_FORMAL_ARGS)
```

AST · строки 65–67

```
66 Возвращает op.template call<RET>(CALL_ACTUAL_ARGS)
```

<a id="sym-1681392"></a>

## boost::lambda::detail::suppress_unused_variable_warnings

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/detail/suppress_unused.hpp, строка 21 · function

```
void boost::lambda::detail::suppress_unused_variable_warnings(const T &)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-1681393"></a>

## boost::lambda::throw_action::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/exceptions.hpp, строка 57 · function

```
RET boost::lambda::throw_action::apply()
```

AST · строки 57–59

```
58 Выбрасывает исключение — throw;
```

<a id="sym-1681394"></a>

## boost::lambda::throw_action::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/exceptions.hpp, строка 64 · function

```
RET boost::lambda::throw_action::apply(T & t)
```

AST · строки 64–66

```
65 Выбрасывает исключение — throw t;
```

<a id="sym-1681395"></a>

## boost::lambda::detail::return_or_throw_phase2::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/exceptions.hpp, строка 185 · function

```
RET boost::lambda::detail::return_or_throw_phase2::call(Arg & arg,CALL_FORMAL_ARGS)
```

AST · строки 185–191

```
186 Вызывает BOOST_STATIC_ASSERT(throws_for_sure<Arg>::value)
187 Вызывает detail::select(arg, CALL_ACTUAL_ARGS)
188 Выбрасывает исключение — throw 1;
```

<a id="sym-1681396"></a>

## boost::lambda::detail::return_or_throw_phase2::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/exceptions.hpp, строка 198 · function

```
RET boost::lambda::detail::return_or_throw_phase2::call(Arg & arg,CALL_FORMAL_ARGS)
```

Возвращает результат detail::select с аргументами arg, CALL_ACTUAL_ARGS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–200

```
199 Возвращает detail::select(arg, CALL_ACTUAL_ARGS)
```

<a id="sym-1681397"></a>

## boost::lambda::detail::return_or_throw::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/exceptions.hpp, строка 212 · function

```
RET boost::lambda::detail::return_or_throw::call(Arg & arg,CALL_FORMAL_ARGS)
```

AST · строки 212–223

```
215 Операция — typedef typename as_lambda_functor<ARG>::type lf_type;
216 Операция — typedef typename lf_type::inherited::template sig<tuple<CALL_REFERENCE_TYPES> >::type RT;
219 Возвращает return_or_throw_phase2< ::boost::is_convertible<RT, RET>::value >::template call<RET>(arg, CALL_ACTUAL_ARGS)
```

<a id="sym-1681398"></a>

## boost::lambda::detail::return_or_throw::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/exceptions.hpp, строка 230 · function

```
void boost::lambda::detail::return_or_throw::call(Arg & arg,CALL_FORMAL_ARGS)
```

Передаёт управление detail::select с аргументами arg, CALL_ACTUAL_ARGS. Сам вызов записан как отдельная инструкция.

AST · строки 230–230

```
230 Вызывает detail::select(arg, CALL_ACTUAL_ARGS)
```

<a id="sym-1681399"></a>

## boost::lambda::rethrow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/exceptions.hpp, строка 262 · function

```
const lambda_functor<lambda_functor_base<action<0,throw_action<rethrow_action>>,null_type>> boost::lambda::rethrow()
```

AST · строки 262–269

```
263 Возвращает lambda_functor_base< action<0, throw_action<rethrow_action> >, null_type > ( null_type() )
```

<a id="sym-1681400"></a>

## boost::lambda::throw_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/exceptions.hpp, строка 279 · function

```
const lambda_functor<lambda_functor_base<action<1,throw_action<throw_new_action>>,tuple<typename const_copy_argument<const Arg1>::type>>> boost::lambda::throw_exception(const Arg1 & a1)
```

AST · строки 279–286

```
280 Возвращает lambda_functor_base< action<1, throw_action<throw_new_action> >, tuple<typename const_copy_argument<const Arg1>::type> > ( tuple<typename const_copy_argument<const Arg1>::type>(a1))
```

<a id="sym-1681401"></a>

## boost::lambda::catch_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/exceptions.hpp, строка 295 · function

```
const tagged_lambda_functor<detail::exception_catch_tag<detail::catch_block<CatchType>>,lambda_functor<Arg>> boost::lambda::catch_exception(const lambda_functor<Arg> & a)
```

AST · строки 295–303

```
298 Возвращает tagged_lambda_functor< detail::exception_catch_tag<detail::catch_block<CatchType> >, lambda_functor<Arg> > (a)
```

<a id="sym-1681402"></a>

## boost::lambda::catch_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/exceptions.hpp, строка 317 · function

```
const tagged_lambda_functor<detail::exception_catch_tag<detail::catch_block<CatchType>>,lambda_functor<lambda_functor_base<do_nothing_action,null_type>>> boost::lambda::catch_exception()
```

AST · строки 317–328

```
318 Возвращает tagged_lambda_functor< detail::exception_catch_tag<detail::catch_block<CatchType> >, lambda_functor< lambda_functor_base< do_nothing_action, null_type > > > ()
```

<a id="sym-1681403"></a>

## boost::lambda::catch_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/exceptions.hpp, строка 337 · function

```
const tagged_lambda_functor<detail::exception_catch_tag<detail::catch_all_block>,lambda_functor<Arg>> boost::lambda::catch_all(const lambda_functor<Arg> & a)
```

AST · строки 337–345

```
339 Вызывает BOOST_STATIC_ASSERT((!has_placeholder<Arg, THIRD>::value))
340 Возвращает tagged_lambda_functor< detail::exception_catch_tag<detail::catch_all_block>, lambda_functor<Arg> > (a)
```

<a id="sym-1681404"></a>

## boost::lambda::catch_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/exceptions.hpp, строка 358 · function

```
const tagged_lambda_functor<detail::exception_catch_tag<detail::catch_all_block>,lambda_functor<lambda_functor_base<do_nothing_action,null_type>>> boost::lambda::catch_all()
```

AST · строки 358–369

```
359 Возвращает tagged_lambda_functor< detail::exception_catch_tag<detail::catch_all_block>, lambda_functor< lambda_functor_base< do_nothing_action, null_type > > > ()
```

<a id="sym-1681405"></a>

## boost::lambda::try_catch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/exceptions.hpp, строка 381 · function

```
const lambda_functor<lambda_functor_base<action<2,try_catch_action<catch_action<Catch1>>>,tuple<lambda_functor<TryArg>,LF1>>> boost::lambda::try_catch(const lambda_functor<TryArg> & a1,const tagged_lambda_functor<detail::exception_catch_tag<Catch1>,LF1> & a2)
```

AST · строки 381–391

```
385 Возвращает lambda_functor_base< action<2, try_catch_action<catch_action<Catch1> > >, tuple<lambda_functor<TryArg>, LF1> > ( tuple< lambda_functor<TryArg>, LF1>(a1, a2))
```

<a id="sym-1681406"></a>

## boost::lambda::try_catch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/exceptions.hpp, строка 402 · function

```
boost::lambda::try_catch(const lambda_functor<TryArg> & a1,const tagged_lambda_functor<detail::exception_catch_tag<detail::catch_block<Catch1>>,LF1> & a2,const tagged_lambda_functor<detail::exception_catch_tag<Catch2>,LF2> & a3)
```

AST · строки 402–413

```
407 Возвращает lambda_functor_base< action<3, try_catch_action<catch_action<detail::catch_block<Catch1>, Catch2> > >, tuple<lambda_functor<TryArg>, LF1, LF2> > ( tuple<lambda_functor<TryArg>, LF1, LF2>(a1, a2, a3))
```

<a id="sym-1681407"></a>

## boost::lambda::try_catch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/exceptions.hpp, строка 424 · function

```
boost::lambda::try_catch(const lambda_functor<TryArg> & a1,const tagged_lambda_functor<detail::exception_catch_tag<detail::catch_block<Catch1>>,LF1> & a2,const tagged_lambda_functor<detail::exception_catch_tag<detail::catch_block<Catch2>>,LF2> & a3,const tagged_lambda_functor<detail::exception_catch_tag<Catch3>,LF3> & a4)
```

AST · строки 424–436

```
430 Возвращает lambda_functor_base< action<4, try_catch_action<catch_action<detail::catch_block<Catch1>, detail::catch_block<Catch2>, Catch3> > >, tuple<lambda_functor<TryArg>, LF1, LF2, LF3> > ( tuple<lambda_functor<TryArg>, LF1, LF2, LF3>(a1, a2, a3, a4))
```

<a id="sym-1681408"></a>

## boost::lambda::try_catch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/exceptions.hpp, строка 454 · function

```
boost::lambda::try_catch(const lambda_functor<TryArg> & a1,const tagged_lambda_functor<detail::exception_catch_tag<detail::catch_block<Catch1>>,LF1> & a2,const tagged_lambda_functor<detail::exception_catch_tag<detail::catch_block<Catch2>>,LF2> & a3,const tagged_lambda_functor<detail::exception_catch_tag<detail::catch_block<Catch3>>,LF3> & a4,const tagged_lambda_functor<detail::exception_catch_tag<Catch4>,LF4> & a5)
```

AST · строки 454–470

```
461 Возвращает lambda_functor_base< action< 5, try_catch_action<catch_action<detail::catch_block<Catch1>, detail::catch_block<Catch2>, detail::catch_block<Catch3>, Catch4> > >, tuple<lambda_functor<TryArg>, LF1, LF2, LF3, LF4> > ( tuple<lambda_functor<TryArg>, LF1, LF2, LF3, LF4>(a1, a2, a3, a4, a5))
```

<a id="sym-1681409"></a>

## boost::lambda::try_catch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/exceptions.hpp, строка 487 · function

```
boost::lambda::try_catch(const lambda_functor<TryArg> & a1,const tagged_lambda_functor<detail::exception_catch_tag<detail::catch_block<Catch1>>,LF1> & a2,const tagged_lambda_functor<detail::exception_catch_tag<detail::catch_block<Catch2>>,LF2> & a3,const tagged_lambda_functor<detail::exception_catch_tag<detail::catch_block<Catch3>>,LF3> & a4,const tagged_lambda_functor<detail::exception_catch_tag<detail::catch_block<Catch4>>,LF4> & a5,const tagged_lambda_functor<detail::exception_catch_tag<Catch5>,LF5> & a6)
```

AST · строки 487–508

```
495 Возвращает lambda_functor_base< action< 6, try_catch_action< catch_action<detail::catch_block<Catch1>, detail::catch_block<Catch2>, detail::catch_block<Catch3>, detail::catch_block<Catch4>, Catch5> > >, tuple<lambda_functor<TryArg>, LF1, LF2, LF3, LF4, LF5> > ( tuple<lambda_functor<TryArg>, LF1, LF2, LF3, LF4, LF5> (a1, a2, a3, a4, a5, a6) )
```

<a id="sym-1681410"></a>

## boost::lambda::try_catch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/exceptions.hpp, строка 528 · function

```
boost::lambda::try_catch(const lambda_functor<TryArg> & a1,const tagged_lambda_functor<detail::exception_catch_tag<detail::catch_block<Catch1>>,LF1> & a2,const tagged_lambda_functor<detail::exception_catch_tag<detail::catch_block<Catch2>>,LF2> & a3,const tagged_lambda_functor<detail::exception_catch_tag<detail::catch_block<Catch3>>,LF3> & a4,const tagged_lambda_functor<detail::exception_catch_tag<detail::catch_block<Catch4>>,LF4> & a5,const tagged_lambda_functor<detail::exception_catch_tag<detail::catch_block<Catch5>>,LF5> & a6,const tagged_lambda_functor<detail::exception_catch_tag<Catch6>,LF6> & a7)
```

AST с фрагментами · строки 528–549

```
537 Возвращает lambda_functor_base< action< 7, try_catch_action< catch_action<detail::catch_block<Catch1>, detail::catch_block<Catch2>, detail::catch_block<Catch3>, detail::catch_block<Catch4>, detail::catch_block<Catch5>,Catch6> > >, tuple<lambda_functor<TryArg>, LF1, LF2, LF3, LF4, LF5, LF6> > ( tuple<lambda_functor<TryArg>, LF1, LF2, LF3, LF4, LF5, LF6> (a1, a2, a3, a4, a5, a6, a7))
```

<a id="sym-1681411"></a>

## boost::lambda::try_catch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/exceptions.hpp, строка 570 · function

```
boost::lambda::try_catch(const lambda_functor<TryArg> & a1,const tagged_lambda_functor<detail::exception_catch_tag<detail::catch_block<Catch1>>,LF1> & a2,const tagged_lambda_functor<detail::exception_catch_tag<detail::catch_block<Catch2>>,LF2> & a3,const tagged_lambda_functor<detail::exception_catch_tag<detail::catch_block<Catch3>>,LF3> & a4,const tagged_lambda_functor<detail::exception_catch_tag<detail::catch_block<Catch4>>,LF4> & a5,const tagged_lambda_functor<detail::exception_catch_tag<detail::catch_block<Catch5>>,LF5> & a6,const tagged_lambda_functor<detail::exception_catch_tag<detail::catch_block<Catch6>>,LF6> & a7,const tagged_lambda_functor<detail::exception_catch_tag<Catch7>,LF7> & a8)
```

AST с фрагментами · строки 570–594

```
580 Возвращает lambda_functor_base< action< 8, try_catch_action< catch_action< detail::catch_block<Catch1>, detail::catch_block<Catch2>, detail::catch_block<Catch3>, detail::catch_block<Catch4>, detail::catch_block<Catch5>, detail::catch_block<Catch6>, Catch7 > > >, tuple<lambda_functor<TryArg>, LF1, LF2, LF3, LF4, LF5, LF6, LF7> > ( tuple<lambda_functor<TryArg>, LF1, LF2, LF3, LF4, LF5, LF6, LF7> (a1, a2, a3, a4, a5, a6, a7, a8))
```

<a id="sym-1681412"></a>

## boost::lambda::try_catch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/exceptions.hpp, строка 618 · function

```
boost::lambda::try_catch(const lambda_functor<TryArg> & a1,const tagged_lambda_functor<detail::exception_catch_tag<detail::catch_block<Catch1>>,LF1> & a2,const tagged_lambda_functor<detail::exception_catch_tag<detail::catch_block<Catch2>>,LF2> & a3,const tagged_lambda_functor<detail::exception_catch_tag<detail::catch_block<Catch3>>,LF3> & a4,const tagged_lambda_functor<detail::exception_catch_tag<detail::catch_block<Catch4>>,LF4> & a5,const tagged_lambda_functor<detail::exception_catch_tag<detail::catch_block<Catch5>>,LF5> & a6,const tagged_lambda_functor<detail::exception_catch_tag<detail::catch_block<Catch6>>,LF6> & a7,const tagged_lambda_functor<detail::exception_catch_tag<detail::catch_block<Catch7>>,LF7> & a8,const tagged_lambda_functor<detail::exception_catch_tag<Catch8>,LF8> & a9)
```

AST с фрагментами · строки 618–643

```
629 Возвращает lambda_functor_base< action< 9, try_catch_action< catch_action< detail::catch_block<Catch1>, detail::catch_block<Catch2>, detail::catch_block<Catch3>, detail::catch_block<Catch4>, detail::catch_block<Catch5>, detail::catch_block<Catch6>, detail::catch_block<Catch7>, Catch8 > > >, tuple<lambda_functor<TryArg>, LF1, LF2, LF3, LF4, LF5, LF6, LF7, LF8> > ( tuple<lambda_functor<TryArg>, LF1, LF2, LF3, LF4, LF5, LF6, LF7, LF8> (a1, a2, a3, a4, a5, a6, a7, a8, a9))
```

<a id="sym-1681413"></a>

## boost::lambda::try_catch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/exceptions.hpp, строка 671 · function

```
boost::lambda::try_catch(const lambda_functor<TryArg> & a1,const tagged_lambda_functor<detail::exception_catch_tag<detail::catch_block<Catch1>>,LF1> & a2,const tagged_lambda_functor<detail::exception_catch_tag<detail::catch_block<Catch2>>,LF2> & a3,const tagged_lambda_functor<detail::exception_catch_tag<detail::catch_block<Catch3>>,LF3> & a4,const tagged_lambda_functor<detail::exception_catch_tag<detail::catch_block<Catch4>>,LF4> & a5,const tagged_lambda_functor<detail::exception_catch_tag<detail::catch_block<Catch5>>,LF5> & a6,const tagged_lambda_functor<detail::exception_catch_tag<detail::catch_block<Catch6>>,LF6> & a7,const tagged_lambda_functor<detail::exception_catch_tag<detail::catch_block<Catch7>>,LF7> & a8,const tagged_lambda_functor<detail::exception_catch_tag<detail::catch_block<Catch8>>,LF8> & a9,const tagged_lambda_functor<detail::exception_catch_tag<Catch9>,LF9> & a10)
```

AST с фрагментами · строки 671–701

```
683 Возвращает lambda_functor_base< action< 10, try_catch_action< catch_action< detail::catch_block<Catch1>, detail::catch_block<Catch2>, detail::catch_block<Catch3>, detail::catch_block<Catch4>, detail::catch_block<Catch5>, detail::catch_block<Catch6>, detail::catch_block<Catch7>, detail::catch_block<Catch8>, Catch9 > > >, tuple< lambda_functor<TryArg>, LF1, LF2, LF3, LF4, LF5, LF6, LF7, LF8, LF9 > > ( tuple< lambda_functor<TryArg>, LF1, LF2, LF3, LF4, LF5, LF6, LF7, LF8, LF9 >(a1, a2, a3, a4, a5, a6, a7, a8, a9, a10))
```

<a id="sym-1681414"></a>

## boost::lambda::lambda_functor_base::lambda_functor_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/exceptions.hpp, строка 718 · function

```
boost::lambda::lambda_functor_base::lambda_functor_base(const Args & a)
```

AST · строки 718–718

```
718 Инициализирует — : args(a)
718 Пустое тело функции.
```

<a id="sym-1681415"></a>

## boost::lambda::lambda_functor_base::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/exceptions.hpp, строка 734 · function

```
RET boost::lambda::lambda_functor_base::call(CALL_FORMAL_ARGS) const
```

AST · строки 734–745

```
735 Защищённый блок — try
737   Возвращает detail::select(::boost::tuples::get<0>(args), CALL_ACTUAL_ARGS)
739   Обработчик исключения — catch (Catch1& e)
741     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<1, Args>::type> ::call(::boost::tuples::get<1>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
```

<a id="sym-1681416"></a>

## boost::lambda::lambda_functor_base::lambda_functor_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/exceptions.hpp, строка 755 · function

```
boost::lambda::lambda_functor_base::lambda_functor_base(const Args & a)
```

AST · строки 755–755

```
755 Инициализирует — : args(a)
755 Пустое тело функции.
```

<a id="sym-1681417"></a>

## boost::lambda::lambda_functor_base::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/exceptions.hpp, строка 767 · function

```
RET boost::lambda::lambda_functor_base::call(CALL_FORMAL_ARGS) const
```

AST · строки 767–778

```
768 Защищённый блок — try
770   Возвращает detail::select(::boost::tuples::get<0>(args), CALL_ACTUAL_ARGS)
772   Обработчик исключения — catch (...)
774     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<1, Args>::type> ::call(::boost::tuples::get<1>(args), CALL_ACTUAL_ARGS)
```

<a id="sym-1681418"></a>

## boost::lambda::lambda_functor_base::lambda_functor_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/exceptions.hpp, строка 788 · function

```
boost::lambda::lambda_functor_base::lambda_functor_base(const Args & a)
```

AST · строки 788–788

```
788 Инициализирует — : args(a)
788 Пустое тело функции.
```

<a id="sym-1681419"></a>

## boost::lambda::lambda_functor_base::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/exceptions.hpp, строка 800 · function

```
RET boost::lambda::lambda_functor_base::call(CALL_FORMAL_ARGS) const
```

AST · строки 800–817

```
801 Защищённый блок — try
803   Возвращает detail::select(::boost::tuples::get<0>(args), CALL_ACTUAL_ARGS)
805   Обработчик исключения — catch (Catch1& e)
807     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<1, Args>::type> ::call(::boost::tuples::get<1>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
811   Обработчик исключения — catch (Catch2& e)
813     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<2, Args>::type> ::call(::boost::tuples::get<2>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
```

<a id="sym-1681420"></a>

## boost::lambda::lambda_functor_base::lambda_functor_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/exceptions.hpp, строка 825 · function

```
boost::lambda::lambda_functor_base::lambda_functor_base(const Args & a)
```

AST · строки 825–825

```
825 Инициализирует — : args(a)
825 Пустое тело функции.
```

<a id="sym-1681421"></a>

## boost::lambda::lambda_functor_base::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/exceptions.hpp, строка 837 · function

```
RET boost::lambda::lambda_functor_base::call(CALL_FORMAL_ARGS) const
```

AST · строки 837–854

```
838 Защищённый блок — try
840   Возвращает detail::select(::boost::tuples::get<0>(args), CALL_ACTUAL_ARGS)
842   Обработчик исключения — catch (Catch1& e)
844     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<1, Args>::type> ::call(::boost::tuples::get<1>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
848   Обработчик исключения — catch (...)
850     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<2, Args>::type> ::call(::boost::tuples::get<2>(args), CALL_ACTUAL_ARGS)
```

<a id="sym-1681422"></a>

## boost::lambda::lambda_functor_base::lambda_functor_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/exceptions.hpp, строка 863 · function

```
boost::lambda::lambda_functor_base::lambda_functor_base(const Args & a)
```

AST · строки 863–863

```
863 Инициализирует — : args(a)
863 Пустое тело функции.
```

<a id="sym-1681423"></a>

## boost::lambda::lambda_functor_base::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/exceptions.hpp, строка 875 · function

```
RET boost::lambda::lambda_functor_base::call(CALL_FORMAL_ARGS) const
```

AST · строки 875–900

```
876 Защищённый блок — try
878   Возвращает detail::select(::boost::tuples::get<0>(args), CALL_ACTUAL_ARGS)
880   Обработчик исключения — catch (Catch1& e)
882     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<1, Args>::type> ::call(::boost::tuples::get<1>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
887   Обработчик исключения — catch (Catch2& e)
889     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<2, Args>::type> ::call(::boost::tuples::get<2>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
894   Обработчик исключения — catch (Catch3& e)
896     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<3, Args>::type> ::call(::boost::tuples::get<3>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
```

<a id="sym-1681424"></a>

## boost::lambda::lambda_functor_base::lambda_functor_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/exceptions.hpp, строка 908 · function

```
boost::lambda::lambda_functor_base::lambda_functor_base(const Args & a)
```

AST · строки 908–908

```
908 Инициализирует — : args(a)
908 Пустое тело функции.
```

<a id="sym-1681425"></a>

## boost::lambda::lambda_functor_base::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/exceptions.hpp, строка 920 · function

```
RET boost::lambda::lambda_functor_base::call(CALL_FORMAL_ARGS) const
```

AST · строки 920–943

```
921 Защищённый блок — try
923   Возвращает detail::select(::boost::tuples::get<0>(args), CALL_ACTUAL_ARGS)
925   Обработчик исключения — catch (Catch1& e)
927     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<1, Args>::type> ::call(::boost::tuples::get<1>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
931   Обработчик исключения — catch (Catch2& e)
933     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<2, Args>::type> ::call(::boost::tuples::get<2>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
937   Обработчик исключения — catch (...)
939     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<3, Args>::type> ::call(::boost::tuples::get<3>(args), CALL_ACTUAL_ARGS)
```

<a id="sym-1681426"></a>

## boost::lambda::lambda_functor_base::lambda_functor_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/exceptions.hpp, строка 952 · function

```
boost::lambda::lambda_functor_base::lambda_functor_base(const Args & a)
```

AST · строки 952–952

```
952 Инициализирует — : args(a)
952 Пустое тело функции.
```

<a id="sym-1681427"></a>

## boost::lambda::lambda_functor_base::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/exceptions.hpp, строка 964 · function

```
RET boost::lambda::lambda_functor_base::call(CALL_FORMAL_ARGS) const
```

AST · строки 964–993

```
965 Защищённый блок — try
967   Возвращает detail::select(::boost::tuples::get<0>(args), CALL_ACTUAL_ARGS)
969   Обработчик исключения — catch (Catch1& e)
971     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<1, Args>::type> ::call(::boost::tuples::get<1>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
975   Обработчик исключения — catch (Catch2& e)
977     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<2, Args>::type> ::call(::boost::tuples::get<2>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
981   Обработчик исключения — catch (Catch3& e)
983     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<3, Args>::type> ::call(::boost::tuples::get<3>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
987   Обработчик исключения — catch (Catch4& e)
989     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<4, Args>::type> ::call(::boost::tuples::get<4>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
```

<a id="sym-1681428"></a>

## boost::lambda::lambda_functor_base::lambda_functor_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/exceptions.hpp, строка 1001 · function

```
boost::lambda::lambda_functor_base::lambda_functor_base(const Args & a)
```

AST · строки 1001–1001

```
1001 Инициализирует — : args(a)
1001 Пустое тело функции.
```

<a id="sym-1681429"></a>

## boost::lambda::lambda_functor_base::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/exceptions.hpp, строка 1013 · function

```
RET boost::lambda::lambda_functor_base::call(CALL_FORMAL_ARGS) const
```

AST · строки 1013–1042

```
1014 Защищённый блок — try
1016   Возвращает detail::select(::boost::tuples::get<0>(args), CALL_ACTUAL_ARGS)
1018   Обработчик исключения — catch (Catch1& e)
1020     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<1, Args>::type> ::call(::boost::tuples::get<1>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
1024   Обработчик исключения — catch (Catch2& e)
1026     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<2, Args>::type> ::call(::boost::tuples::get<2>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
1030   Обработчик исключения — catch (Catch3& e)
1032     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<3, Args>::type> ::call(::boost::tuples::get<3>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
1036   Обработчик исключения — catch (...)
1038     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<4, Args>::type> ::call(::boost::tuples::get<4>(args), CALL_ACTUAL_ARGS)
```

<a id="sym-1681430"></a>

## boost::lambda::lambda_functor_base::lambda_functor_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/exceptions.hpp, строка 1051 · function

```
boost::lambda::lambda_functor_base::lambda_functor_base(const Args & a)
```

AST · строки 1051–1051

```
1051 Инициализирует — : args(a)
1051 Пустое тело функции.
```

<a id="sym-1681431"></a>

## boost::lambda::lambda_functor_base::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/exceptions.hpp, строка 1063 · function

```
RET boost::lambda::lambda_functor_base::call(CALL_FORMAL_ARGS) const
```

AST · строки 1063–1098

```
1064 Защищённый блок — try
1066   Возвращает detail::select(::boost::tuples::get<0>(args), CALL_ACTUAL_ARGS)
1068   Обработчик исключения — catch (Catch1& e)
1070     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<1, Args>::type> ::call(::boost::tuples::get<1>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
1074   Обработчик исключения — catch (Catch2& e)
1076     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<2, Args>::type> ::call(::boost::tuples::get<2>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
1080   Обработчик исключения — catch (Catch3& e)
1082     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<3, Args>::type> ::call(::boost::tuples::get<3>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
1086   Обработчик исключения — catch (Catch4& e)
1088     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<4, Args>::type> ::call(::boost::tuples::get<4>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
1092   Обработчик исключения — catch (Catch5& e)
1094     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<4, Args>::type> ::call(::boost::tuples::get<5>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
```

<a id="sym-1681432"></a>

## boost::lambda::lambda_functor_base::lambda_functor_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/exceptions.hpp, строка 1106 · function

```
boost::lambda::lambda_functor_base::lambda_functor_base(const Args & a)
```

AST · строки 1106–1106

```
1106 Инициализирует — : args(a)
1106 Пустое тело функции.
```

<a id="sym-1681433"></a>

## boost::lambda::lambda_functor_base::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/exceptions.hpp, строка 1118 · function

```
RET boost::lambda::lambda_functor_base::call(CALL_FORMAL_ARGS) const
```

AST · строки 1118–1153

```
1119 Защищённый блок — try
1121   Возвращает detail::select(::boost::tuples::get<0>(args), CALL_ACTUAL_ARGS)
1123   Обработчик исключения — catch (Catch1& e)
1125     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<1, Args>::type> ::call(::boost::tuples::get<1>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
1129   Обработчик исключения — catch (Catch2& e)
1131     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<2, Args>::type> ::call(::boost::tuples::get<2>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
1135   Обработчик исключения — catch (Catch3& e)
1137     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<3, Args>::type> ::call(::boost::tuples::get<3>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
1141   Обработчик исключения — catch (Catch4& e)
1143     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<4, Args>::type> ::call(::boost::tuples::get<4>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
1147   Обработчик исключения — catch (...)
1149     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<5, Args>::type> ::call(::boost::tuples::get<5>(args), CALL_ACTUAL_ARGS)
```

<a id="sym-1681434"></a>

## boost::lambda::lambda_functor_base::lambda_functor_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/exceptions.hpp, строка 1162 · function

```
boost::lambda::lambda_functor_base::lambda_functor_base(const Args & a)
```

AST · строки 1162–1162

```
1162 Инициализирует — : args(a)
1162 Пустое тело функции.
```

<a id="sym-1681435"></a>

## boost::lambda::lambda_functor_base::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/exceptions.hpp, строка 1174 · function

```
RET boost::lambda::lambda_functor_base::call(CALL_FORMAL_ARGS) const
```

AST · строки 1174–1215

```
1175 Защищённый блок — try
1177   Возвращает detail::select(::boost::tuples::get<0>(args), CALL_ACTUAL_ARGS)
1179   Обработчик исключения — catch (Catch1& e)
1181     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<1, Args>::type> ::call(::boost::tuples::get<1>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
1185   Обработчик исключения — catch (Catch2& e)
1187     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<2, Args>::type> ::call(::boost::tuples::get<2>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
1191   Обработчик исключения — catch (Catch3& e)
1193     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<3, Args>::type> ::call(::boost::tuples::get<3>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
1197   Обработчик исключения — catch (Catch4& e)
1199     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<4, Args>::type> ::call(::boost::tuples::get<4>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
1203   Обработчик исключения — catch (Catch5& e)
1205     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<5, Args>::type> ::call(::boost::tuples::get<5>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
1209   Обработчик исключения — catch (Catch6& e)
1211     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<6, Args>::type> ::call(::boost::tuples::get<6>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
```

<a id="sym-1681436"></a>

## boost::lambda::lambda_functor_base::lambda_functor_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/exceptions.hpp, строка 1223 · function

```
boost::lambda::lambda_functor_base::lambda_functor_base(const Args & a)
```

AST · строки 1223–1223

```
1223 Инициализирует — : args(a)
1223 Пустое тело функции.
```

<a id="sym-1681437"></a>

## boost::lambda::lambda_functor_base::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/exceptions.hpp, строка 1235 · function

```
RET boost::lambda::lambda_functor_base::call(CALL_FORMAL_ARGS) const
```

AST · строки 1235–1276

```
1236 Защищённый блок — try
1238   Возвращает detail::select(::boost::tuples::get<0>(args), CALL_ACTUAL_ARGS)
1240   Обработчик исключения — catch (Catch1& e)
1242     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<1, Args>::type> ::call(::boost::tuples::get<1>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
1246   Обработчик исключения — catch (Catch2& e)
1248     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<2, Args>::type> ::call(::boost::tuples::get<2>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
1252   Обработчик исключения — catch (Catch3& e)
1254     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<3, Args>::type> ::call(::boost::tuples::get<3>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
1258   Обработчик исключения — catch (Catch4& e)
1260     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<4, Args>::type> ::call(::boost::tuples::get<4>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
1264   Обработчик исключения — catch (Catch5& e)
1266     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<5, Args>::type> ::call(::boost::tuples::get<5>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
1270   Обработчик исключения — catch (...)
1272     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<6, Args>::type> ::call(::boost::tuples::get<6>(args), CALL_ACTUAL_ARGS)
```

<a id="sym-1681438"></a>

## boost::lambda::lambda_functor_base::lambda_functor_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/exceptions.hpp, строка 1286 · function

```
boost::lambda::lambda_functor_base::lambda_functor_base(const Args & a)
```

AST · строки 1286–1286

```
1286 Инициализирует — : args(a)
1286 Пустое тело функции.
```

<a id="sym-1681439"></a>

## boost::lambda::lambda_functor_base::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/exceptions.hpp, строка 1298 · function

```
RET boost::lambda::lambda_functor_base::call(CALL_FORMAL_ARGS) const
```

AST · строки 1298–1345

```
1299 Защищённый блок — try
1301   Возвращает detail::select(::boost::tuples::get<0>(args), CALL_ACTUAL_ARGS)
1303   Обработчик исключения — catch (Catch1& e)
1305     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<1, Args>::type> ::call(::boost::tuples::get<1>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
1309   Обработчик исключения — catch (Catch2& e)
1311     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<2, Args>::type> ::call(::boost::tuples::get<2>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
1315   Обработчик исключения — catch (Catch3& e)
1317     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<3, Args>::type> ::call(::boost::tuples::get<3>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
1321   Обработчик исключения — catch (Catch4& e)
1323     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<4, Args>::type> ::call(::boost::tuples::get<4>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
1327   Обработчик исключения — catch (Catch5& e)
1329     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<5, Args>::type> ::call(::boost::tuples::get<5>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
1333   Обработчик исключения — catch (Catch6& e)
1335     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<6, Args>::type> ::call(::boost::tuples::get<6>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
1339   Обработчик исключения — catch (Catch7& e)
1341     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<7, Args>::type> ::call(::boost::tuples::get<7>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
```

<a id="sym-1681440"></a>

## boost::lambda::lambda_functor_base::lambda_functor_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/exceptions.hpp, строка 1354 · function

```
boost::lambda::lambda_functor_base::lambda_functor_base(const Args & a)
```

AST · строки 1354–1354

```
1354 Инициализирует — : args(a)
1354 Пустое тело функции.
```

<a id="sym-1681441"></a>

## boost::lambda::lambda_functor_base::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/exceptions.hpp, строка 1366 · function

```
RET boost::lambda::lambda_functor_base::call(CALL_FORMAL_ARGS) const
```

AST · строки 1366–1413

```
1367 Защищённый блок — try
1369   Возвращает detail::select(::boost::tuples::get<0>(args), CALL_ACTUAL_ARGS)
1371   Обработчик исключения — catch (Catch1& e)
1373     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<1, Args>::type> ::call(::boost::tuples::get<1>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
1377   Обработчик исключения — catch (Catch2& e)
1379     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<2, Args>::type> ::call(::boost::tuples::get<2>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
1383   Обработчик исключения — catch (Catch3& e)
1385     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<3, Args>::type> ::call(::boost::tuples::get<3>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
1389   Обработчик исключения — catch (Catch4& e)
1391     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<4, Args>::type> ::call(::boost::tuples::get<4>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
1395   Обработчик исключения — catch (Catch5& e)
1397     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<5, Args>::type> ::call(::boost::tuples::get<5>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
1401   Обработчик исключения — catch (Catch6& e)
1403     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<6, Args>::type> ::call(::boost::tuples::get<6>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
1407   Обработчик исключения — catch (...)
1409     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<7, Args>::type> ::call(::boost::tuples::get<7>(args), CALL_ACTUAL_ARGS)
```

<a id="sym-1681442"></a>

## boost::lambda::lambda_functor_base::lambda_functor_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/exceptions.hpp, строка 1424 · function

```
boost::lambda::lambda_functor_base::lambda_functor_base(const Args & a)
```

AST · строки 1424–1424

```
1424 Инициализирует — : args(a)
1424 Пустое тело функции.
```

<a id="sym-1681443"></a>

## boost::lambda::lambda_functor_base::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/exceptions.hpp, строка 1436 · function

```
RET boost::lambda::lambda_functor_base::call(CALL_FORMAL_ARGS) const
```

AST · строки 1436–1489

```
1437 Защищённый блок — try
1439   Возвращает detail::select(::boost::tuples::get<0>(args), CALL_ACTUAL_ARGS)
1441   Обработчик исключения — catch (Catch1& e)
1443     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<1, Args>::type> ::call(::boost::tuples::get<1>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
1447   Обработчик исключения — catch (Catch2& e)
1449     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<2, Args>::type> ::call(::boost::tuples::get<2>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
1453   Обработчик исключения — catch (Catch3& e)
1455     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<3, Args>::type> ::call(::boost::tuples::get<3>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
1459   Обработчик исключения — catch (Catch4& e)
1461     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<4, Args>::type> ::call(::boost::tuples::get<4>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
1465   Обработчик исключения — catch (Catch5& e)
1467     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<5, Args>::type> ::call(::boost::tuples::get<5>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
1471   Обработчик исключения — catch (Catch6& e)
1473     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<6, Args>::type> ::call(::boost::tuples::get<6>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
1477   Обработчик исключения — catch (Catch7& e)
1479     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<7, Args>::type> ::call(::boost::tuples::get<7>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
1483   Обработчик исключения — catch (Catch8& e)
1485     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<8, Args>::type> ::call(::boost::tuples::get<8>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
```

<a id="sym-1681444"></a>

## boost::lambda::lambda_functor_base::lambda_functor_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/exceptions.hpp, строка 1499 · function

```
boost::lambda::lambda_functor_base::lambda_functor_base(const Args & a)
```

AST · строки 1499–1499

```
1499 Инициализирует — : args(a)
1499 Пустое тело функции.
```

<a id="sym-1681445"></a>

## boost::lambda::lambda_functor_base::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/exceptions.hpp, строка 1511 · function

```
RET boost::lambda::lambda_functor_base::call(CALL_FORMAL_ARGS) const
```

AST · строки 1511–1564

```
1512 Защищённый блок — try
1514   Возвращает detail::select(::boost::tuples::get<0>(args), CALL_ACTUAL_ARGS)
1516   Обработчик исключения — catch (Catch1& e)
1518     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<1, Args>::type> ::call(::boost::tuples::get<1>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
1522   Обработчик исключения — catch (Catch2& e)
1524     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<2, Args>::type> ::call(::boost::tuples::get<2>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
1528   Обработчик исключения — catch (Catch3& e)
1530     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<3, Args>::type> ::call(::boost::tuples::get<3>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
1534   Обработчик исключения — catch (Catch4& e)
1536     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<4, Args>::type> ::call(::boost::tuples::get<4>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
1540   Обработчик исключения — catch (Catch5& e)
1542     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<5, Args>::type> ::call(::boost::tuples::get<5>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
1546   Обработчик исключения — catch (Catch6& e)
1548     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<6, Args>::type> ::call(::boost::tuples::get<6>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
1552   Обработчик исключения — catch (Catch7& e)
1554     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<7, Args>::type> ::call(::boost::tuples::get<7>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
1558   Обработчик исключения — catch (...)
1560     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<8, Args>::type> ::call(::boost::tuples::get<8>(args), CALL_ACTUAL_ARGS)
```

<a id="sym-1681446"></a>

## boost::lambda::lambda_functor_base::lambda_functor_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/exceptions.hpp, строка 1575 · function

```
boost::lambda::lambda_functor_base::lambda_functor_base(const Args & a)
```

AST · строки 1575–1575

```
1575 Инициализирует — : args(a)
1575 Пустое тело функции.
```

<a id="sym-1681447"></a>

## boost::lambda::lambda_functor_base::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/exceptions.hpp, строка 1587 · function

```
RET boost::lambda::lambda_functor_base::call(CALL_FORMAL_ARGS) const
```

AST · строки 1587–1646

```
1588 Защищённый блок — try
1590   Возвращает detail::select(::boost::tuples::get<0>(args), CALL_ACTUAL_ARGS)
1592   Обработчик исключения — catch (Catch1& e)
1594     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<1, Args>::type> ::call(::boost::tuples::get<1>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
1598   Обработчик исключения — catch (Catch2& e)
1600     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<2, Args>::type> ::call(::boost::tuples::get<2>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
1604   Обработчик исключения — catch (Catch3& e)
1606     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<3, Args>::type> ::call(::boost::tuples::get<3>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
1610   Обработчик исключения — catch (Catch4& e)
1612     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<4, Args>::type> ::call(::boost::tuples::get<4>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
1616   Обработчик исключения — catch (Catch5& e)
1618     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<5, Args>::type> ::call(::boost::tuples::get<5>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
1622   Обработчик исключения — catch (Catch6& e)
1624     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<6, Args>::type> ::call(::boost::tuples::get<6>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
1628   Обработчик исключения — catch (Catch7& e)
1630     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<7, Args>::type> ::call(::boost::tuples::get<7>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
1634   Обработчик исключения — catch (Catch8& e)
1636     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<8, Args>::type> ::call(::boost::tuples::get<8>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
1640   Обработчик исключения — catch (Catch9& e)
1642     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<9, Args>::type> ::call(::boost::tuples::get<9>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
```

<a id="sym-1681448"></a>

## boost::lambda::lambda_functor_base::lambda_functor_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/exceptions.hpp, строка 1656 · function

```
boost::lambda::lambda_functor_base::lambda_functor_base(const Args & a)
```

AST · строки 1656–1656

```
1656 Инициализирует — : args(a)
1656 Пустое тело функции.
```

<a id="sym-1681449"></a>

## boost::lambda::lambda_functor_base::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/exceptions.hpp, строка 1668 · function

```
RET boost::lambda::lambda_functor_base::call(CALL_FORMAL_ARGS) const
```

AST · строки 1668–1727

```
1669 Защищённый блок — try
1671   Возвращает detail::select(::boost::tuples::get<0>(args), CALL_ACTUAL_ARGS)
1673   Обработчик исключения — catch (Catch1& e)
1675     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<1, Args>::type> ::call(::boost::tuples::get<1>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
1679   Обработчик исключения — catch (Catch2& e)
1681     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<2, Args>::type> ::call(::boost::tuples::get<2>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
1685   Обработчик исключения — catch (Catch3& e)
1687     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<3, Args>::type> ::call(::boost::tuples::get<3>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
1691   Обработчик исключения — catch (Catch4& e)
1693     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<4, Args>::type> ::call(::boost::tuples::get<4>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
1697   Обработчик исключения — catch (Catch5& e)
1699     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<5, Args>::type> ::call(::boost::tuples::get<5>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
1703   Обработчик исключения — catch (Catch6& e)
1705     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<6, Args>::type> ::call(::boost::tuples::get<6>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
1709   Обработчик исключения — catch (Catch7& e)
1711     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<7, Args>::type> ::call(::boost::tuples::get<7>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
1715   Обработчик исключения — catch (Catch8& e)
1717     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<8, Args>::type> ::call(::boost::tuples::get<8>(args), CALL_ACTUAL_ARGS_NO_ENV, e)
1721   Обработчик исключения — catch (...)
1723     Возвращает detail::return_or_throw<RET, typename ::boost::tuples::element<9, Args>::type> ::call(::boost::tuples::get<9>(args), CALL_ACTUAL_ARGS)
```

<a id="sym-1681450"></a>

## boost::lambda::lambda_functor_base::lambda_functor_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/if.hpp, строка 41 · function

```
boost::lambda::lambda_functor_base::lambda_functor_base(const Args & a)
```

AST · строки 41–41

```
41 Инициализирует — : args(a)
41 Пустое тело функции.
```

<a id="sym-1681451"></a>

## boost::lambda::lambda_functor_base::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/if.hpp, строка 44 · function

```
RET boost::lambda::lambda_functor_base::call(CALL_FORMAL_ARGS) const
```

AST · строки 44–47

```
45 Если (detail::select(boost::tuples::get<0>(args), CALL_ACTUAL_ARGS))
46   Вызывает detail::select(boost::tuples::get<1>(args), CALL_ACTUAL_ARGS)
```

<a id="sym-1681452"></a>

## boost::lambda::if_then

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/if.hpp, строка 59 · function

```
const lambda_functor<lambda_functor_base<ifthen_action,tuple<lambda_functor<Arg1>,lambda_functor<Arg2>>>> boost::lambda::if_then(const lambda_functor<Arg1> & a1,const lambda_functor<Arg2> & a2)
```

AST · строки 59–66

```
60 Возвращает lambda_functor_base< ifthen_action, tuple<lambda_functor<Arg1>, lambda_functor<Arg2> > > ( tuple<lambda_functor<Arg1>, lambda_functor<Arg2> >(a1, a2) )
```

<a id="sym-1681453"></a>

## boost::lambda::lambda_functor_base::lambda_functor_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/if.hpp, строка 77 · function

```
boost::lambda::lambda_functor_base::lambda_functor_base(const Args & a)
```

AST · строки 77–77

```
77 Инициализирует — : args(a)
77 Пустое тело функции.
```

<a id="sym-1681454"></a>

## boost::lambda::lambda_functor_base::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/if.hpp, строка 80 · function

```
RET boost::lambda::lambda_functor_base::call(CALL_FORMAL_ARGS) const
```

AST · строки 80–85

```
81 Если (detail::select(boost::tuples::get<0>(args), CALL_ACTUAL_ARGS))
82   Вызывает detail::select(boost::tuples::get<1>(args), CALL_ACTUAL_ARGS)
83 Иначе
84   Вызывает detail::select(boost::tuples::get<2>(args), CALL_ACTUAL_ARGS)
```

<a id="sym-1681455"></a>

## boost::lambda::if_then_else

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/if.hpp, строка 100 · function

```
const lambda_functor<lambda_functor_base<ifthenelse_action,tuple<lambda_functor<Arg1>,lambda_functor<Arg2>,lambda_functor<Arg3>>>> boost::lambda::if_then_else(const lambda_functor<Arg1> & a1,const lambda_functor<Arg2> & a2,const lambda_functor<Arg3> & a3)
```

AST · строки 100–109

```
102 Возвращает lambda_functor_base< ifthenelse_action, tuple<lambda_functor<Arg1>, lambda_functor<Arg2>, lambda_functor<Arg3> > > (tuple<lambda_functor<Arg1>, lambda_functor<Arg2>, lambda_functor<Arg3> > (a1, a2, a3) )
```

<a id="sym-1681456"></a>

## boost::lambda::if_then_else_return

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/if.hpp, строка 123 · function

```
boost::lambda::if_then_else_return(const lambda_functor<Arg1> & a1,const Arg2 & a2,const Arg3 & a3)
```

AST · строки 123–135

```
126 Возвращает lambda_functor_base< other_action<ifthenelsereturn_action>, tuple<lambda_functor<Arg1>, typename const_copy_argument<Arg2>::type, typename const_copy_argument<Arg3>::type> > ( tuple<lambda_functor<Arg1>, typename const_copy_argument<Arg2>::type, typename const_copy_argument<Arg3>::type> (a1, a2, a3) )
```

<a id="sym-1681457"></a>

## boost::lambda::lambda_functor_base::lambda_functor_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/if.hpp, строка 308 · function

```
boost::lambda::lambda_functor_base::lambda_functor_base(const Args & a)
```

AST · строки 308–308

```
308 Инициализирует — : args(a)
308 Пустое тело функции.
```

<a id="sym-1681458"></a>

## boost::lambda::lambda_functor_base::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/if.hpp, строка 311 · function

```
RET boost::lambda::lambda_functor_base::call(CALL_FORMAL_ARGS) const
```

AST · строки 311–316

```
312 Возвращает (detail::select(boost::tuples::get<0>(args), CALL_ACTUAL_ARGS)) ? detail::select(boost::tuples::get<1>(args), CALL_ACTUAL_ARGS) : detail::select(boost::tuples::get<2>(args), CALL_ACTUAL_ARGS)
```

<a id="sym-1681459"></a>

## boost::lambda::if_then_else_composite::if_then_else_composite

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/if.hpp, строка 360 · function

```
boost::lambda::if_then_else_composite::if_then_else_composite(CondT const & cond_,ThenT const & then_,ElseT const & else__)
```

AST · строки 360–364

```
364 Инициализирует — : cond(cond_), then(then_), else_(else__)
364 Пустое тело функции.
```

<a id="sym-1681460"></a>

## boost::lambda::if_then_else_composite::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/if.hpp, строка 367 · function

```
Ret boost::lambda::if_then_else_composite::call(CALL_FORMAL_ARGS) const
```

AST · строки 367–373

```
369 Если (cond.internal_call(CALL_ACTUAL_ARGS))
370   Вызывает then.internal_call(CALL_ACTUAL_ARGS)
371 Иначе
372   Вызывает else_.internal_call(CALL_ACTUAL_ARGS)
```

<a id="sym-1681461"></a>

## boost::lambda::else_gen::else_gen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/if.hpp, строка 382 · function

```
boost::lambda::else_gen::else_gen(CondT const & cond_,ThenT const & then_)
```

AST · строки 382–383

```
383 Инициализирует — : cond(cond_), then(then_)
383 Пустое тело функции.
```

<a id="sym-1681462"></a>

## boost::lambda::else_gen::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/if.hpp, строка 388 · function

```
lambda_functor<if_then_else_composite<CondT,ThenT,typename as_lambda_functor<ElseT>::type>> boost::lambda::else_gen::operator [](ElseT const & else_)
```

AST · строки 388–395

```
390 Операция — typedef if_then_else_composite<CondT, ThenT, typename as_lambda_functor<ElseT>::type> result;
394 Возвращает result(cond, then, to_lambda_functor(else_))
```

<a id="sym-1681463"></a>

## boost::lambda::if_then_composite::if_then_composite

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/if.hpp, строка 407 · function

```
boost::lambda::if_then_composite::if_then_composite(CondT const & cond_,ThenT const & then_)
```

AST · строки 407–408

```
408 Инициализирует — : cond(cond_), then(then_), else_(cond, then)
408 Пустое тело функции.
```

<a id="sym-1681464"></a>

## boost::lambda::if_then_composite::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/if.hpp, строка 411 · function

```
Ret boost::lambda::if_then_composite::call(CALL_FORMAL_ARGS) const
```

AST · строки 411–415

```
413 Если (cond.internal_call(CALL_ACTUAL_ARGS))
414   Вызывает then.internal_call(CALL_ACTUAL_ARGS)
```

<a id="sym-1681465"></a>

## boost::lambda::if_gen::if_gen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/if.hpp, строка 425 · function

```
boost::lambda::if_gen::if_gen(CondT const & cond_)
```

AST · строки 425–426

```
426 Инициализирует — : cond(cond_)
426 Пустое тело функции.
```

<a id="sym-1681466"></a>

## boost::lambda::if_gen::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/if.hpp, строка 432 · function

```
lambda_functor<if_then_composite<typename as_lambda_functor<CondT>::type,typename as_lambda_functor<ThenT>::type>> boost::lambda::if_gen::operator [](ThenT const & then) const
```

AST · строки 432–442

```
434 Операция — typedef if_then_composite< typename as_lambda_functor<CondT>::type, typename as_lambda_functor<ThenT>::type> result;
439 Возвращает result( to_lambda_functor(cond), to_lambda_functor(then))
```

<a id="sym-1681467"></a>

## boost::lambda::if_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/if.hpp, строка 450 · function

```
if_gen<CondT> boost::lambda::if_(CondT const & cond)
```

AST · строки 450–453

```
452 Возвращает if_gen<CondT>(cond)
```

<a id="sym-1681468"></a>

## boost::lambda::for_loop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/loops.hpp, строка 43 · function

```
boost::lambda::for_loop(const lambda_functor<Arg1> & a1,const lambda_functor<Arg2> & a2,const lambda_functor<Arg3> & a3,const lambda_functor<Arg4> & a4)
```

AST · строки 43–54

```
45 Возвращает lambda_functor_base< forloop_action, tuple<lambda_functor<Arg1>, lambda_functor<Arg2>, lambda_functor<Arg3>, lambda_functor<Arg4> > > ( tuple<lambda_functor<Arg1>, lambda_functor<Arg2>, lambda_functor<Arg3>, lambda_functor<Arg4> >(a1, a2, a3, a4) )
```

<a id="sym-1681469"></a>

## boost::lambda::for_loop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/loops.hpp, строка 65 · function

```
const lambda_functor<lambda_functor_base<forloop_no_body_action,tuple<lambda_functor<Arg1>,lambda_functor<Arg2>,lambda_functor<Arg3>>>> boost::lambda::for_loop(const lambda_functor<Arg1> & a1,const lambda_functor<Arg2> & a2,const lambda_functor<Arg3> & a3)
```

AST · строки 65–75

```
67 Возвращает lambda_functor_base< forloop_no_body_action, tuple<lambda_functor<Arg1>, lambda_functor<Arg2>, lambda_functor<Arg3> > > ( tuple<lambda_functor<Arg1>, lambda_functor<Arg2>, lambda_functor<Arg3> >(a1, a2, a3) )
```

<a id="sym-1681470"></a>

## boost::lambda::while_loop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/loops.hpp, строка 86 · function

```
const lambda_functor<lambda_functor_base<whileloop_action,tuple<lambda_functor<Arg1>,lambda_functor<Arg2>>>> boost::lambda::while_loop(const lambda_functor<Arg1> & a1,const lambda_functor<Arg2> & a2)
```

AST · строки 86–93

```
87 Возвращает lambda_functor_base< whileloop_action, tuple<lambda_functor<Arg1>, lambda_functor<Arg2> > > ( tuple<lambda_functor<Arg1>, lambda_functor<Arg2> >(a1, a2))
```

<a id="sym-1681471"></a>

## boost::lambda::while_loop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/loops.hpp, строка 104 · function

```
const lambda_functor<lambda_functor_base<whileloop_no_body_action,tuple<lambda_functor<Arg1>>>> boost::lambda::while_loop(const lambda_functor<Arg1> & a1)
```

AST · строки 104–111

```
105 Возвращает lambda_functor_base< whileloop_no_body_action, tuple<lambda_functor<Arg1> > > ( tuple<lambda_functor<Arg1> >(a1) )
```

<a id="sym-1681472"></a>

## boost::lambda::do_while_loop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/loops.hpp, строка 123 · function

```
const lambda_functor<lambda_functor_base<dowhileloop_action,tuple<lambda_functor<Arg1>,lambda_functor<Arg2>>>> boost::lambda::do_while_loop(const lambda_functor<Arg1> & a1,const lambda_functor<Arg2> & a2)
```

AST · строки 123–130

```
124 Возвращает lambda_functor_base< dowhileloop_action, tuple<lambda_functor<Arg1>, lambda_functor<Arg2> > > ( tuple<lambda_functor<Arg1>, lambda_functor<Arg2> >(a1, a2))
```

<a id="sym-1681473"></a>

## boost::lambda::do_while_loop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/loops.hpp, строка 141 · function

```
const lambda_functor<lambda_functor_base<dowhileloop_no_body_action,tuple<lambda_functor<Arg1>>>> boost::lambda::do_while_loop(const lambda_functor<Arg1> & a1)
```

AST · строки 141–148

```
142 Возвращает lambda_functor_base< dowhileloop_no_body_action, tuple<lambda_functor<Arg1> > > ( tuple<lambda_functor<Arg1> >(a1))
```

<a id="sym-1681474"></a>

## boost::lambda::lambda_functor_base::lambda_functor_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/loops.hpp, строка 161 · function

```
boost::lambda::lambda_functor_base::lambda_functor_base(const Args & a)
```

AST · строки 161–161

```
161 Инициализирует — : args(a)
161 Пустое тело функции.
```

<a id="sym-1681475"></a>

## boost::lambda::lambda_functor_base::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/loops.hpp, строка 164 · function

```
RET boost::lambda::lambda_functor_base::call(CALL_FORMAL_ARGS) const
```

AST · строки 164–170

```
165 Цикл — for(detail::select(boost::tuples::get<0>(args), CALL_ACTUAL_ARGS); detail::select(boost::tuples::get<1>(args), CALL_ACTUAL_ARGS); detail::select(boost::tuples::get<2>(args), CALL_ACTUAL_ARGS))
169   Вызывает detail::select(boost::tuples::get<3>(args), CALL_ACTUAL_ARGS)
```

<a id="sym-1681476"></a>

## boost::lambda::lambda_functor_base::lambda_functor_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/loops.hpp, строка 181 · function

```
boost::lambda::lambda_functor_base::lambda_functor_base(const Args & a)
```

AST · строки 181–181

```
181 Инициализирует — : args(a)
181 Пустое тело функции.
```

<a id="sym-1681477"></a>

## boost::lambda::lambda_functor_base::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/loops.hpp, строка 184 · function

```
RET boost::lambda::lambda_functor_base::call(CALL_FORMAL_ARGS) const
```

AST · строки 184–188

```
185 Цикл — for(detail::select(boost::tuples::get<0>(args), CALL_ACTUAL_ARGS); detail::select(boost::tuples::get<1>(args), CALL_ACTUAL_ARGS); detail::select(boost::tuples::get<2>(args), CALL_ACTUAL_ARGS))
```

<a id="sym-1681478"></a>

## boost::lambda::lambda_functor_base::lambda_functor_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/loops.hpp, строка 200 · function

```
boost::lambda::lambda_functor_base::lambda_functor_base(const Args & a)
```

AST · строки 200–200

```
200 Инициализирует — : args(a)
200 Пустое тело функции.
```

<a id="sym-1681479"></a>

## boost::lambda::lambda_functor_base::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/loops.hpp, строка 203 · function

```
RET boost::lambda::lambda_functor_base::call(CALL_FORMAL_ARGS) const
```

AST · строки 203–207

```
204 Цикл с условием — while(detail::select(boost::tuples::get<0>(args), CALL_ACTUAL_ARGS))
206   Вызывает detail::select(boost::tuples::get<1>(args), CALL_ACTUAL_ARGS)
```

<a id="sym-1681480"></a>

## boost::lambda::lambda_functor_base::lambda_functor_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/loops.hpp, строка 218 · function

```
boost::lambda::lambda_functor_base::lambda_functor_base(const Args & a)
```

AST · строки 218–218

```
218 Инициализирует — : args(a)
218 Пустое тело функции.
```

<a id="sym-1681481"></a>

## boost::lambda::lambda_functor_base::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/loops.hpp, строка 221 · function

```
RET boost::lambda::lambda_functor_base::call(CALL_FORMAL_ARGS) const
```

AST · строки 221–223

```
222 Цикл с условием — while(detail::select(boost::tuples::get<0>(args), CALL_ACTUAL_ARGS))
```

<a id="sym-1681482"></a>

## boost::lambda::lambda_functor_base::lambda_functor_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/loops.hpp, строка 235 · function

```
boost::lambda::lambda_functor_base::lambda_functor_base(const Args & a)
```

AST · строки 235–235

```
235 Инициализирует — : args(a)
235 Пустое тело функции.
```

<a id="sym-1681483"></a>

## boost::lambda::lambda_functor_base::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/loops.hpp, строка 238 · function

```
RET boost::lambda::lambda_functor_base::call(CALL_FORMAL_ARGS) const
```

AST · строки 238–242

```
239 Тело цикла — do
240   Вызывает detail::select(boost::tuples::get<1>(args), CALL_ACTUAL_ARGS)
239 Условие продолжения — (detail::select(boost::tuples::get<0>(args), CALL_ACTUAL_ARGS) )
```

<a id="sym-1681484"></a>

## boost::lambda::lambda_functor_base::lambda_functor_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/loops.hpp, строка 253 · function

```
boost::lambda::lambda_functor_base::lambda_functor_base(const Args & a)
```

AST · строки 253–253

```
253 Инициализирует — : args(a)
253 Пустое тело функции.
```

<a id="sym-1681485"></a>

## boost::lambda::lambda_functor_base::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/loops.hpp, строка 256 · function

```
RET boost::lambda::lambda_functor_base::call(CALL_FORMAL_ARGS) const
```

AST · строки 256–258

```
257 Тело цикла — do
257 Условие продолжения — (detail::select(boost::tuples::get<0>(args), CALL_ACTUAL_ARGS) )
```

<a id="sym-1681486"></a>

## boost::lambda::while_composite::while_composite

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/loops.hpp, строка 288 · function

```
boost::lambda::while_composite::while_composite(CondT const & cond_,DoT const & do__)
```

AST · строки 288–289

```
289 Инициализирует — : cond(cond_), do_(do__)
289 Пустое тело функции.
```

<a id="sym-1681487"></a>

## boost::lambda::while_composite::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/loops.hpp, строка 292 · function

```
Ret boost::lambda::while_composite::call(CALL_FORMAL_ARGS) const
```

AST · строки 292–296

```
294 Цикл с условием — while (cond.internal_call(CALL_ACTUAL_ARGS))
295   Вызывает do_.internal_call(CALL_ACTUAL_ARGS)
```

<a id="sym-1681488"></a>

## boost::lambda::while_gen::while_gen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/loops.hpp, строка 306 · function

```
boost::lambda::while_gen::while_gen(CondT const & cond_)
```

AST · строки 306–307

```
307 Инициализирует — : cond(cond_)
307 Пустое тело функции.
```

<a id="sym-1681489"></a>

## boost::lambda::while_gen::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/loops.hpp, строка 313 · function

```
lambda_functor<while_composite<typename as_lambda_functor<CondT>::type,typename as_lambda_functor<DoT>::type>> boost::lambda::while_gen::operator [](DoT const & do_) const
```

AST · строки 313–323

```
315 Операция — typedef while_composite< typename as_lambda_functor<CondT>::type, typename as_lambda_functor<DoT>::type> result;
320 Возвращает result( to_lambda_functor(cond), to_lambda_functor(do_))
```

<a id="sym-1681490"></a>

## boost::lambda::while_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/loops.hpp, строка 331 · function

```
while_gen<CondT> boost::lambda::while_(CondT const & cond)
```

AST · строки 331–334

```
333 Возвращает while_gen<CondT>(cond)
```

<a id="sym-1681491"></a>

## boost::lambda::do_composite::do_composite

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/loops.hpp, строка 363 · function

```
boost::lambda::do_composite::do_composite(DoT const & do__,CondT const & cond_)
```

AST · строки 363–364

```
364 Инициализирует — : do_(do__), cond(cond_)
364 Пустое тело функции.
```

<a id="sym-1681492"></a>

## boost::lambda::do_composite::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/loops.hpp, строка 367 · function

```
Ret boost::lambda::do_composite::call(CALL_FORMAL_ARGS) const
```

AST · строки 367–372

```
369 Тело цикла — do
370   Вызывает do_.internal_call(CALL_ACTUAL_ARGS)
369 Условие продолжения — (cond.internal_call(CALL_ACTUAL_ARGS))
```

<a id="sym-1681493"></a>

## boost::lambda::do_gen2::do_gen2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/loops.hpp, строка 382 · function

```
boost::lambda::do_gen2::do_gen2(DoT const & do__)
```

AST · строки 382–383

```
383 Инициализирует — : do_(do__)
383 Пустое тело функции.
```

<a id="sym-1681494"></a>

## boost::lambda::do_gen2::while_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/loops.hpp, строка 389 · function

```
lambda_functor<do_composite<typename as_lambda_functor<DoT>::type,typename as_lambda_functor<CondT>::type>> boost::lambda::do_gen2::while_(CondT const & cond) const
```

AST · строки 389–399

```
391 Операция — typedef do_composite< typename as_lambda_functor<DoT>::type, typename as_lambda_functor<CondT>::type> result;
396 Возвращает result( to_lambda_functor(do_), to_lambda_functor(cond))
```

<a id="sym-1681495"></a>

## boost::lambda::do_gen::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/loops.hpp, строка 409 · function

```
do_gen2<DoT> boost::lambda::do_gen::operator [](DoT const & do_) const
```

AST · строки 409–412

```
411 Возвращает do_gen2<DoT>(do_)
```

<a id="sym-1681496"></a>

## boost::lambda::for_composite::for_composite

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/loops.hpp, строка 441 · function

```
boost::lambda::for_composite::for_composite(InitT const & init_,CondT const & cond_,StepT const & step_,DoT const & do__)
```

AST · строки 441–446

```
446 Инициализирует — : init(init_), cond(cond_), step(step_), do_(do__)
446 Пустое тело функции.
```

<a id="sym-1681497"></a>

## boost::lambda::for_composite::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/loops.hpp, строка 450 · function

```
Ret boost::lambda::for_composite::call(CALL_FORMAL_ARGS) const
```

AST · строки 450–454

```
452 Цикл — for (init.internal_call(CALL_ACTUAL_ARGS); cond.internal_call(CALL_ACTUAL_ARGS); step.internal_call(CALL_ACTUAL_ARGS))
453   Вызывает do_.internal_call(CALL_ACTUAL_ARGS)
```

<a id="sym-1681498"></a>

## boost::lambda::for_gen::for_gen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/loops.hpp, строка 463 · function

```
boost::lambda::for_gen::for_gen(InitT const & init_,CondT const & cond_,StepT const & step_)
```

AST · строки 463–467

```
467 Инициализирует — : init(init_), cond(cond_), step(step_)
467 Пустое тело функции.
```

<a id="sym-1681499"></a>

## boost::lambda::for_gen::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/loops.hpp, строка 475 · function

```
boost::lambda::for_gen::operator [](DoT const & do_) const
```

AST · строки 475–489

```
477 Операция — typedef for_composite< typename as_lambda_functor<InitT>::type, typename as_lambda_functor<CondT>::type, typename as_lambda_functor<StepT>::type, typename as_lambda_functor<DoT>::type> result;
484 Возвращает result( to_lambda_functor(init), to_lambda_functor(cond), to_lambda_functor(step), to_lambda_functor(do_))
```

<a id="sym-1681500"></a>

## boost::lambda::for_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/loops.hpp, строка 497 · function

```
for_gen<InitT,CondT,StepT> boost::lambda::for_(InitT const & init,CondT const & cond,StepT const & step)
```

AST · строки 497–500

```
499 Возвращает for_gen<InitT, CondT, StepT>(init, cond, step)
```

<a id="sym-1681501"></a>

## boost::lambda::ll::accumulate::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/numeric.hpp, строка 36 · function

```
C boost::lambda::ll::accumulate::operator ()(A a,B b,C c) const
```

AST · строки 36–37

```
37 Возвращает ::std::accumulate(a, b, c)
```

<a id="sym-1681502"></a>

## boost::lambda::ll::accumulate::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/numeric.hpp, строка 41 · function

```
C boost::lambda::ll::accumulate::operator ()(A a,B b,C c,D d) const
```

AST · строки 41–42

```
42 Возвращает ::std::accumulate(a, b, c, d)
```

<a id="sym-1681503"></a>

## boost::lambda::ll::inner_product::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/numeric.hpp, строка 58 · function

```
D boost::lambda::ll::inner_product::operator ()(A a,B b,C c,D d) const
```

AST · строки 58–59

```
59 Возвращает ::std::inner_product(a, b, c, d)
```

<a id="sym-1681504"></a>

## boost::lambda::ll::inner_product::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/numeric.hpp, строка 63 · function

```
D boost::lambda::ll::inner_product::operator ()(A a,B b,C c,D d,E e,F f) const
```

AST · строки 63–64

```
64 Возвращает ::std::inner_product(a, b, c, d, e, f)
```

<a id="sym-1681505"></a>

## boost::lambda::ll::partial_sum::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/numeric.hpp, строка 81 · function

```
C boost::lambda::ll::partial_sum::operator ()(A a,B b,C c) const
```

AST · строки 81–82

```
82 Возвращает ::std::partial_sum(a, b, c)
```

<a id="sym-1681506"></a>

## boost::lambda::ll::partial_sum::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/numeric.hpp, строка 86 · function

```
C boost::lambda::ll::partial_sum::operator ()(A a,B b,C c,D d) const
```

AST · строки 86–87

```
87 Возвращает ::std::partial_sum(a, b, c, d)
```

<a id="sym-1681507"></a>

## boost::lambda::ll::adjacent_difference::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/numeric.hpp, строка 103 · function

```
C boost::lambda::ll::adjacent_difference::operator ()(A a,B b,C c) const
```

AST · строки 103–104

```
104 Возвращает ::std::adjacent_difference(a, b, c)
```

<a id="sym-1681508"></a>

## boost::lambda::ll::adjacent_difference::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/numeric.hpp, строка 108 · function

```
C boost::lambda::ll::adjacent_difference::operator ()(A a,B b,C c,D d) const
```

AST · строки 108–109

```
109 Возвращает ::std::adjacent_difference(a, b, c, d)
```

<a id="sym-1681509"></a>

## boost::lambda::case_statement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/switch.hpp, строка 63 · function

```
const tagged_lambda_functor<detail::switch_case_tag<detail::case_label<CaseValue>>,lambda_functor<Arg>> boost::lambda::case_statement(const lambda_functor<Arg> & a)
```

AST · строки 63–69

```
64 Возвращает tagged_lambda_functor< detail::switch_case_tag<detail::case_label<CaseValue> >, lambda_functor<Arg> >(a)
```

<a id="sym-1681510"></a>

## boost::lambda::case_statement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/switch.hpp, строка 83 · function

```
const tagged_lambda_functor<detail::switch_case_tag<detail::case_label<CaseValue>>,lambda_functor<lambda_functor_base<do_nothing_action,null_type>>> boost::lambda::case_statement()
```

AST · строки 83–94

```
84 Возвращает tagged_lambda_functor< detail::switch_case_tag<detail::case_label<CaseValue> >, lambda_functor< lambda_functor_base< do_nothing_action, null_type > > > ()
```

<a id="sym-1681511"></a>

## boost::lambda::default_statement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/switch.hpp, строка 103 · function

```
const tagged_lambda_functor<detail::switch_case_tag<detail::default_label>,lambda_functor<Arg>> boost::lambda::default_statement(const lambda_functor<Arg> & a)
```

AST · строки 103–109

```
104 Возвращает tagged_lambda_functor< detail::switch_case_tag<detail::default_label>, lambda_functor<Arg> >(a)
```

<a id="sym-1681512"></a>

## boost::lambda::default_statement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/switch.hpp, строка 122 · function

```
const tagged_lambda_functor<detail::switch_case_tag<detail::default_label>,lambda_functor<lambda_functor_base<do_nothing_action,null_type>>> boost::lambda::default_statement()
```

AST · строки 122–128

```
123 Возвращает lambda_functor_base< do_nothing_action, null_type > ()
```

<a id="sym-1681513"></a>

## boost::lambda::lambda_functor_base::lambda_functor_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/switch.hpp, строка 146 · function

```
boost::lambda::lambda_functor_base::lambda_functor_base(const Args & a)
```

AST · строки 146–146

```
146 Инициализирует — : args(a)
146 Пустое тело функции.
```

<a id="sym-1681514"></a>

## boost::lambda::lambda_functor_base::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/switch.hpp, строка 149 · function

```
RET boost::lambda::lambda_functor_base::call(CALL_FORMAL_ARGS) const
```

AST · строки 149–151

```
150 Вызывает detail::select(::boost::tuples::get<1>(args), CALL_ACTUAL_ARGS)
```

<a id="sym-1681515"></a>

## boost::lambda::switch_statement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/switch.hpp, строка 384 · function

```
const lambda_functor<lambda_functor_base<do_nothing_action,null_type>> boost::lambda::switch_statement()
```

AST · строки 384–391

```
385 Возвращает lambda_functor_base< do_nothing_action, null_type > ()
```

<a id="sym-1681516"></a>

## boost::lambda::switch_statement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda/switch.hpp, строка 402 · function

```
const lambda_functor<lambda_functor_base<switch_action<1>,tuple<lambda_functor<TestArg>>>> boost::lambda::switch_statement(const lambda_functor<TestArg> & a1)
```

AST · строки 402–409

```
403 Возвращает lambda_functor_base< switch_action<1>, tuple< lambda_functor<TestArg> > > ( tuple<lambda_functor<TestArg> >(a1))
```

<a id="sym-1681517"></a>

## boost::lambda2::lambda2_detail::subscript::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda2/lambda2.hpp, строка 29 · function

```
decltype(auto) boost::lambda2::lambda2_detail::subscript::operator ()(T1 && t1,T2 && t2) const
```

AST · строки 29–32

```
31 Возвращает std::forward<T1>(t1)[ std::forward<T2>(t2) ]
```

<a id="sym-1681518"></a>

## boost::lambda2::lambda2_detail::get::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda2/lambda2.hpp, строка 37 · function

```
decltype(auto) boost::lambda2::lambda2_detail::get::operator ()(T && t) const
```

AST · строки 37–40

```
39 Возвращает std::get<I>( std::forward<T>(t) )
```

<a id="sym-1681519"></a>

## boost::lambda2::lambda2_arg::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda2/lambda2.hpp, строка 49 · function

```
decltype(auto) boost::lambda2::lambda2_arg::operator ()(A &&...a) const
```

AST · строки 49–52

```
51 Возвращает std::get<std::size_t{I-1}>( std::tuple<A&&...>( std::forward<A>(a)... ) )
```

<a id="sym-1681520"></a>

## boost::lambda2::lambda2_arg::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda2/lambda2.hpp, строка 54 · function

```
auto boost::lambda2::lambda2_arg::operator [](T && t) const
```

AST · строки 54–57

```
56 Возвращает std::bind( lambda2_detail::subscript(), *this, std::forward<T>( t ) )
```

<a id="sym-1681521"></a>

## boost::lambda2::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda2/lambda2.hpp, строка 246 · function

```
boost::lambda2::operator <<(A && a,B && b)
```

AST · строки 246–249

```
248 Возвращает std::bind( lambda2_detail::left_shift(), std::forward<A>(a), std::forward<B>(b) )
```

<a id="sym-1681522"></a>

## boost::lambda2::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda2/lambda2.hpp, строка 253 · function

```
auto boost::lambda2::operator <<(A & a,B && b)
```

AST · строки 253–256

```
255 Возвращает std::bind( lambda2_detail::left_shift(), std::ref(a), std::forward<B>(b) )
```

<a id="sym-1681523"></a>

## boost::lambda2::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda2/lambda2.hpp, строка 262 · function

```
auto boost::lambda2::operator >>(A && a,B && b)
```

AST · строки 262–265

```
264 Возвращает std::bind( lambda2_detail::right_shift(), std::forward<A>(a), std::forward<B>(b) )
```

<a id="sym-1681524"></a>

## boost::lambda2::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda2/lambda2.hpp, строка 269 · function

```
auto boost::lambda2::operator >>(A & a,B && b)
```

AST · строки 269–272

```
271 Возвращает std::bind( lambda2_detail::right_shift(), std::ref(a), std::forward<B>(b) )
```

<a id="sym-1681525"></a>

## boost::lambda2::operator ->*

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lambda2/lambda2.hpp, строка 277 · function

```
auto boost::lambda2::operator ->*(A && a,B && b)
```

AST · строки 277–280

```
279 Возвращает std::bind( std::forward<B>(b), std::forward<A>(a) )
```

<a id="sym-1681526"></a>

## boost::leaf::e_file_name::e_file_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/common.hpp, строка 46 · function

```
BOOST_LEAF_CONSTEXPR boost::leaf::e_file_name::e_file_name(char const *)
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-1681527"></a>

## boost::leaf::e_errno::e_errno

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/common.hpp, строка 55 · function

```
boost::leaf::e_errno::e_errno(int val=errno)
```

AST · строки 55–55

```
55 Инициализирует — : value(val)
55 Пустое тело функции.
```

<a id="sym-1681528"></a>

## boost::leaf::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/common.hpp, строка 58 · function

```
std::ostream & boost::leaf::operator <<(std::basic_ostream<CharT,Traits> & os,e_errno const & err)
```

Границы Ctags · строки 58–61

```
60 Возвращает os << err.value << ", \"" << std::strerror(err.value) << '"'
```

<a id="sym-1681529"></a>

## boost::leaf::windows::e_LastError::e_LastError

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/common.hpp, строка 74 · function

```
boost::leaf::windows::e_LastError::e_LastError(unsigned val)
```

AST · строки 74–74

```
74 Инициализирует — : value(val)
74 Пустое тело функции.
```

<a id="sym-1681530"></a>

## boost::leaf::windows::e_LastError::e_LastError

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/common.hpp, строка 77 · function

```
boost::leaf::windows::e_LastError::e_LastError()
```

AST · строки 77–77

```
77 Инициализирует — : value(GetLastError())
77 Пустое тело функции.
```

<a id="sym-1681531"></a>

## boost::leaf::windows::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/common.hpp, строка 80 · function

```
std::ostream & boost::leaf::windows::operator <<(std::basic_ostream<CharT,Traits> & os,e_LastError const & err)
```

Границы Ctags · строки 80–107

```
82 Операция — struct msg_buf { LPVOID * p; msg_buf(): p(nullptr) { } ~msg_buf() noexcept { if(p) LocalFree(p); } }
88 Объявляет — msg_buf mb;
89 Если ( FormatMessageA( FORMAT_MESSAGE_ALLOCATE_BUFFER|FORMAT_MESSAGE_FROM_SYSTEM|FORMAT_MESSAGE_IGNORE_INSERTS, nullptr, err.value, MAKELANGID(LANG_NEUTRAL,SUBLANG_DEFAULT), (LPSTR)&mb.p, 0, nullptr) )
98   Вызывает BOOST_LEAF_ASSERT(mb.p != nullptr)
99   Объявляет — char * z = std::strchr((LPSTR)mb.p,0);
100   Если ( z[-1] == '\n' )
101     Записывает в *--z значение 0
102   Если ( z[-1] == '\r' )
103     Записывает в *--z значение 0
104   Возвращает os << err.value << ", \"" << (LPCSTR)mb.p << '"'
106 Возвращает os
```

<a id="sym-1681532"></a>

## boost::leaf::windows::e_LastError::operator <<::msg_buf::msg_buf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/common.hpp, строка 85 · function

```
boost::leaf::windows::e_LastError::operator <<::msg_buf::msg_buf()
```

AST · строки 85–85

```
85 Инициализирует — : p(nullptr)
85 Пустое тело функции.
```

<a id="sym-1681533"></a>

## boost::leaf::windows::e_LastError::operator <<::msg_buf::~msg_buf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/common.hpp, строка 86 · function

```
boost::leaf::windows::e_LastError::operator <<::msg_buf::~msg_buf()
```

AST · строки 86–86

```
86 Если (p)
86   Вызывает LocalFree(p)
```

<a id="sym-1681534"></a>

## boost::leaf::tls::read_void_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/config/tls_array.hpp, строка 21 · prototype

```
void * boost::leaf::tls::read_void_ptr(int tls_index)
```

[Разбор связанной реализации](symbols-1682.md#sym-1681546)

Комментарий исходника

```
The TLS support defined in this header requires the following two
functions to be defined elsewhere:
```

<a id="sym-1681535"></a>

## boost::leaf::tls::write_void_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/config/tls_array.hpp, строка 22 · prototype

```
void boost::leaf::tls::write_void_ptr(int tls_index,void *)
```

[Разбор связанной реализации](symbols-1682.md#sym-1681547)

<a id="sym-1681536"></a>

## boost::leaf::tls::index_counter::next_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/config/tls_array.hpp, строка 68 · function

```
BOOST_LEAF_CFG_TLS_INDEX_TYPE boost::leaf::tls::index_counter::next_()
```

AST · строки 68–74

```
70 Объявляет — int idx = ++c_;
71 Вызывает BOOST_LEAF_ASSERT(idx > (BOOST_LEAF_CFG_TLS_ARRAY_START_INDEX))
72 Вызывает BOOST_LEAF_ASSERT(idx < (BOOST_LEAF_CFG_TLS_ARRAY_SIZE))
73 Возвращает idx
```

<a id="sym-1681537"></a>

## boost::leaf::tls::index_counter::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/config/tls_array.hpp, строка 79 · function

```
BOOST_LEAF_CFG_TLS_INDEX_TYPE boost::leaf::tls::index_counter::next()
```

Возвращает результат next_ без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает next_()
```

<a id="sym-1681538"></a>

## boost::leaf::tls::read_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/config/tls_array.hpp, строка 109 · function

```
T * boost::leaf::tls::read_ptr()
```

AST · строки 109–116

```
111 Объявляет — int tls_idx = tls_index<T>::idx;
112 Если ( tls_idx == (BOOST_LEAF_CFG_TLS_ARRAY_START_INDEX) )
113   Возвращает nullptr
114 Операция — --tls_idx
115 Возвращает reinterpret_cast<T *>(read_void_ptr(tls_idx))
```

<a id="sym-1681539"></a>

## boost::leaf::tls::write_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/config/tls_array.hpp, строка 119 · function

```
void boost::leaf::tls::write_ptr(T * p)
```

AST · строки 119–125

```
121 Объявляет — int tls_idx = alloc_tls_index<T>::idx;
122 Операция — --tls_idx
123 Вызывает write_void_ptr(tls_idx, p)
124 Вызывает BOOST_LEAF_ASSERT(read_void_ptr(tls_idx) == p)
```

<a id="sym-1681540"></a>

## boost::leaf::tls::read_uint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/config/tls_array.hpp, строка 130 · function

```
unsigned boost::leaf::tls::read_uint()
```

AST · строки 130–134

```
132 Операция — static_assert(sizeof(std::intptr_t) >= sizeof(unsigned), "Incompatible tls_array implementation");
133 Возвращает (unsigned) (std::intptr_t) (void *) read_ptr<Tag>()
```

<a id="sym-1681541"></a>

## boost::leaf::tls::write_uint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/config/tls_array.hpp, строка 137 · function

```
void boost::leaf::tls::write_uint(unsigned x)
```

AST · строки 137–141

```
139 Операция — static_assert(sizeof(std::intptr_t) >= sizeof(unsigned), "Incompatible tls_array implementation");
140 Вызывает write_ptr<Tag>((Tag *) (void *) (std::intptr_t) x)
```

<a id="sym-1681542"></a>

## boost::leaf::tls::read_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/config/tls_cpp11.hpp, строка 35 · function

```
T * boost::leaf::tls::read_ptr()
```

AST · строки 35–38

```
37 Возвращает ptr<T>::p
```

<a id="sym-1681543"></a>

## boost::leaf::tls::write_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/config/tls_cpp11.hpp, строка 41 · function

```
void boost::leaf::tls::write_ptr(T * p)
```

AST · строки 41–44

```
43 Записывает в ptr<T>::p значение p
```

<a id="sym-1681544"></a>

## boost::leaf::tls::read_uint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/config/tls_cpp11.hpp, строка 58 · function

```
unsigned boost::leaf::tls::read_uint()
```

AST · строки 58–61

```
60 Возвращает tagged_uint<Tag>::x
```

<a id="sym-1681545"></a>

## boost::leaf::tls::write_uint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/config/tls_cpp11.hpp, строка 64 · function

```
void boost::leaf::tls::write_uint(unsigned x)
```

AST · строки 64–67

```
66 Записывает в tagged_uint<Tag>::x значение x
```

<a id="sym-1681546"></a>

## boost::leaf::tls::read_void_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/config/tls_freertos.hpp, строка 34 · function

```
void * boost::leaf::tls::read_void_ptr(int tls_index)
```

Возвращает результат pvTaskGetThreadLocalStoragePointer с аргументами 0, tls_index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает pvTaskGetThreadLocalStoragePointer(0, tls_index)
```

<a id="sym-1681547"></a>

## boost::leaf::tls::write_void_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/config/tls_freertos.hpp, строка 39 · function

```
void boost::leaf::tls::write_void_ptr(int tls_index,void * p)
```

Передаёт управление vTaskSetThreadLocalStoragePointer с аргументами 0, tls_index, p. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает vTaskSetThreadLocalStoragePointer(0, tls_index, p)
```

<a id="sym-1681548"></a>

## boost::leaf::tls::read_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/config/tls_globals.hpp, строка 34 · function

```
T * boost::leaf::tls::read_ptr()
```

AST · строки 34–37

```
36 Возвращает ptr<T>::p
```

<a id="sym-1681549"></a>

## boost::leaf::tls::write_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/config/tls_globals.hpp, строка 40 · function

```
void boost::leaf::tls::write_ptr(T * p)
```

AST · строки 40–43

```
42 Записывает в ptr<T>::p значение p
```

<a id="sym-1681550"></a>

## boost::leaf::tls::read_uint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/config/tls_globals.hpp, строка 57 · function

```
unsigned boost::leaf::tls::read_uint()
```

AST · строки 57–60

```
59 Возвращает tagged_uint<Tag>::x
```

<a id="sym-1681551"></a>

## boost::leaf::tls::write_uint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/config/tls_globals.hpp, строка 63 · function

```
void boost::leaf::tls::write_uint(unsigned x)
```

AST · строки 63–66

```
65 Записывает в tagged_uint<Tag>::x значение x
```

<a id="sym-1681552"></a>

## boost::leaf::detail::handler_argument_traits_defaults::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/context.hpp, строка 47 · prototype

```
BOOST_LEAF_CONSTEXPR error_type const * boost::leaf::detail::handler_argument_traits_defaults::check(Tup const &,error_info const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1681553"></a>

## boost::leaf::detail::handler_argument_traits_defaults::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/context.hpp, строка 50 · prototype

```
BOOST_LEAF_CONSTEXPR error_type * boost::leaf::detail::handler_argument_traits_defaults::check(Tup &,error_info const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1681554"></a>

## boost::leaf::detail::handler_argument_traits_defaults::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/context.hpp, строка 53 · function

```
BOOST_LEAF_CONSTEXPR E boost::leaf::detail::handler_argument_traits_defaults::get(Tup & tup,error_info const & ei)
```

AST · строки 53–56

```
55 Возвращает *check(tup, ei)
```

<a id="sym-1681555"></a>

## boost::leaf::detail::handler_argument_traits_defaults::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/context.hpp, строка 71 · function

```
BOOST_LEAF_CONSTEXPR bool boost::leaf::detail::handler_argument_traits_defaults::check(Tup const & tup,error_info const & ei)
```

AST · строки 71–75

```
73 Объявляет — auto e = base::check(tup, ei);
74 Возвращает e && Pred::evaluate(*e)
```

<a id="sym-1681556"></a>

## boost::leaf::detail::handler_argument_traits_defaults::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/context.hpp, строка 78 · function

```
BOOST_LEAF_CONSTEXPR Pred boost::leaf::detail::handler_argument_traits_defaults::get(Tup const & tup,error_info const & ei)
```

AST · строки 78–81

```
80 Возвращает Pred{*base::check(tup, ei)}
```

<a id="sym-1681557"></a>

## boost::leaf::detail::handler_argument_always_available::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/context.hpp, строка 91 · function

```
BOOST_LEAF_CONSTEXPR bool boost::leaf::detail::handler_argument_always_available::check(Tup &,error_info const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 91–94

```
93 Возвращает true
```

<a id="sym-1681558"></a>

## boost::leaf::detail::handler_argument_traits::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/context.hpp, строка 109 · prototype

```
BOOST_LEAF_CONSTEXPR std::exception const * boost::leaf::detail::handler_argument_traits::check(Tup const &,error_info const &)
```

[Разбор связанной реализации](symbols-1682.md#sym-1681812)

<a id="sym-1681559"></a>

## boost::leaf::detail::handler_argument_traits::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/context.hpp, строка 122 · function

```
BOOST_LEAF_CONSTEXPR E * boost::leaf::detail::handler_argument_traits::get(Tup & tup,error_info const & ei)
```

AST · строки 122–125

```
124 Возвращает handler_argument_traits_defaults<E>::check(tup, ei)
```

<a id="sym-1681560"></a>

## boost::leaf::detail::get_dispatch::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/context.hpp, строка 142 · function

```
BOOST_LEAF_CONSTEXPR T const * boost::leaf::detail::get_dispatch::get(T const * x)
```

AST · строки 142–145

```
144 Возвращает x
```

<a id="sym-1681561"></a>

## boost::leaf::detail::get_dispatch::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/context.hpp, строка 146 · function

```
BOOST_LEAF_CONSTEXPR T const * boost::leaf::detail::get_dispatch::get(void const *)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 146–149

```
148 Возвращает nullptr
```

<a id="sym-1681562"></a>

## boost::leaf::detail::find_in_tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/context.hpp, строка 153 · function

```
BOOST_LEAF_CONSTEXPR T * boost::leaf::detail::find_in_tuple(std::tuple<> const &)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 153–156

```
155 Возвращает nullptr
```

<a id="sym-1681563"></a>

## boost::leaf::detail::find_in_tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/context.hpp, строка 160 · function

```
BOOST_LEAF_CONSTEXPR typename std::enable_if<I==sizeof...(Tp)-1,T>::type const * boost::leaf::detail::find_in_tuple(std::tuple<Tp...> const & t)
```

AST · строки 160–163

```
162 Возвращает get_dispatch<T>::get(&std::get<I>(t))
```

<a id="sym-1681564"></a>

## boost::leaf::detail::tuple_for_each::activate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/context.hpp, строка 183 · function

```
BOOST_LEAF_CONSTEXPR void boost::leaf::detail::tuple_for_each::activate(Tup & tup)
```

AST · строки 183–188

```
185 Операция — static_assert(!std::is_same<error_info, typename std::decay<decltype(std::get<I-1>(tup))>::type>::value, "Bug in LEAF: context type deduction");
186 Вызывает tuple_for_each<I-1,Tup>::activate(tup)
187 Вызывает std::get<I-1>(tup).activate()
```

<a id="sym-1681565"></a>

## boost::leaf::detail::tuple_for_each::deactivate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/context.hpp, строка 190 · function

```
BOOST_LEAF_CONSTEXPR void boost::leaf::detail::tuple_for_each::deactivate(Tup & tup)
```

AST · строки 190–195

```
192 Операция — static_assert(!std::is_same<error_info, typename std::decay<decltype(std::get<I-1>(tup))>::type>::value, "Bug in LEAF: context type deduction");
193 Вызывает std::get<I-1>(tup).deactivate()
194 Вызывает tuple_for_each<I-1,Tup>::deactivate(tup)
```

<a id="sym-1681566"></a>

## boost::leaf::detail::tuple_for_each::unload

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/context.hpp, строка 197 · function

```
BOOST_LEAF_CONSTEXPR void boost::leaf::detail::tuple_for_each::unload(Tup & tup,int err_id)
```

AST · строки 197–204

```
199 Операция — static_assert(!std::is_same<error_info, typename std::decay<decltype(std::get<I-1>(tup))>::type>::value, "Bug in LEAF: context type deduction");
200 Вызывает BOOST_LEAF_ASSERT(err_id != 0)
201 Объявляет — auto & sl = std::get<I-1>(tup);
202 Вызывает sl.unload(err_id)
203 Вызывает tuple_for_each<I-1,Tup>::unload(tup, err_id)
```

<a id="sym-1681567"></a>

## boost::leaf::detail::tuple_for_each::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/context.hpp, строка 207 · function

```
void boost::leaf::detail::tuple_for_each::print(std::basic_ostream<CharT,Traits> & os,void const * tup,error_id to_print,char const * & prefix)
```

AST · строки 207–212

```
209 Вызывает BOOST_LEAF_ASSERT(tup != nullptr)
210 Вызывает tuple_for_each<I-1,Tup>::print(os, tup, to_print, prefix)
211 Вызывает std::get<I-1>(*static_cast<Tup const *>(tup)).print(os, to_print, prefix)
```

<a id="sym-1681568"></a>

## boost::leaf::detail::tuple_for_each::activate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/context.hpp, строка 218 · function

```
BOOST_LEAF_CONSTEXPR void boost::leaf::detail::tuple_for_each::activate(Tup &)
```

AST · строки 218–218

```
218 Пустое тело функции.
```

<a id="sym-1681569"></a>

## boost::leaf::detail::tuple_for_each::deactivate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/context.hpp, строка 219 · function

```
BOOST_LEAF_CONSTEXPR void boost::leaf::detail::tuple_for_each::deactivate(Tup &)
```

AST · строки 219–219

```
219 Пустое тело функции.
```

<a id="sym-1681570"></a>

## boost::leaf::detail::tuple_for_each::unload

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/context.hpp, строка 220 · function

```
BOOST_LEAF_CONSTEXPR void boost::leaf::detail::tuple_for_each::unload(Tup &,int)
```

AST · строки 220–220

```
220 Пустое тело функции.
```

<a id="sym-1681571"></a>

## boost::leaf::detail::tuple_for_each::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/context.hpp, строка 222 · function

```
BOOST_LEAF_CONSTEXPR void boost::leaf::detail::tuple_for_each::print(std::basic_ostream<CharT,Traits> &,void const *,error_id,char const * &)
```

AST · строки 222–222

```
222 Пустое тело функции.
```

<a id="sym-1681572"></a>

## boost::leaf::detail::print_tuple_contents

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/context.hpp, строка 226 · function

```
BOOST_LEAF_CONSTEXPR void boost::leaf::detail::print_tuple_contents(std::basic_ostream<CharT,Traits> & os,void const * tup,error_id to_print,char const * & prefix)
```

AST · строки 226–229

```
228 Вызывает tuple_for_each<std::tuple_size<Tup>::value, Tup>::print(os, tup, to_print, prefix)
```

<a id="sym-1681573"></a>

## boost::leaf::context::context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/context.hpp, строка 272 · prototype

```
boost::leaf::context::context(context const &)
```

Явное объявление · строки 272–272

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1681574"></a>

## boost::leaf::context::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/context.hpp, строка 273 · prototype

```
context & boost::leaf::context::operator =(context const &)
```

Явное объявление · строки 273–273

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1681575"></a>

## boost::leaf::context::raii_deactivator::raii_deactivator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/context.hpp, строка 285 · prototype

```
boost::leaf::context::raii_deactivator::raii_deactivator(raii_deactivator const &)
```

Явное объявление · строки 285–285

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1681576"></a>

## boost::leaf::context::raii_deactivator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/context.hpp, строка 286 · prototype

```
raii_deactivator & boost::leaf::context::raii_deactivator::operator =(raii_deactivator const &)
```

Явное объявление · строки 286–286

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1681577"></a>

## boost::leaf::context::raii_deactivator::raii_deactivator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/context.hpp, строка 289 · function

```
BOOST_LEAF_CONSTEXPR BOOST_LEAF_ALWAYS_INLINE boost::leaf::context::raii_deactivator::raii_deactivator(context & ctx)
```

AST · строки 289–294

```
289 Инициализирует — : ctx_(ctx.is_active() ? nullptr : &ctx)
292 Если ( ctx_ )
293   Вызывает ctx_->activate()
```

<a id="sym-1681578"></a>

## boost::leaf::context::raii_deactivator::raii_deactivator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/context.hpp, строка 295 · function

```
BOOST_LEAF_CONSTEXPR BOOST_LEAF_ALWAYS_INLINE boost::leaf::context::raii_deactivator::raii_deactivator(raii_deactivator && x)
```

Выполняет присваивание x.ctx_ из nullptr. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 295–299

```
298 Записывает в x.ctx_ значение nullptr
```

<a id="sym-1681579"></a>

## boost::leaf::context::raii_deactivator::~raii_deactivator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/context.hpp, строка 300 · function

```
BOOST_LEAF_ALWAYS_INLINE boost::leaf::context::raii_deactivator::~raii_deactivator()
```

AST · строки 300–304

```
302 Если ( ctx_ && ctx_->is_active() )
303   Вызывает ctx_->deactivate()
```

<a id="sym-1681580"></a>

## boost::leaf::context::context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/context.hpp, строка 309 · function

```
BOOST_LEAF_CONSTEXPR boost::leaf::context::context(context && x)
```

Границы Ctags · строки 309–314

```
313 Вызывает BOOST_LEAF_ASSERT(!x.is_active())
```

<a id="sym-1681581"></a>

## boost::leaf::context::context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/context.hpp, строка 316 · function

```
BOOST_LEAF_CONSTEXPR boost::leaf::context::context()
```

Границы Ctags · строки 316–319

```
318 Пустое тело функции.
```

<a id="sym-1681582"></a>

## boost::leaf::context::~context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/context.hpp, строка 321 · function

```
boost::leaf::context::~context()
```

AST · строки 321–324

```
323 Вызывает BOOST_LEAF_ASSERT(!is_active())
```

<a id="sym-1681583"></a>

## boost::leaf::context::tup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/context.hpp, строка 326 · function

```
BOOST_LEAF_CONSTEXPR Tup const & boost::leaf::context::tup() const
```

Границы Ctags · строки 326–329

```
328 Возвращает tup_
```

<a id="sym-1681584"></a>

## boost::leaf::context::tup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/context.hpp, строка 331 · function

```
BOOST_LEAF_CONSTEXPR Tup & boost::leaf::context::tup()
```

Границы Ctags · строки 331–334

```
333 Возвращает tup_
```

<a id="sym-1681585"></a>

## boost::leaf::context::activate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/context.hpp, строка 336 · function

```
BOOST_LEAF_CONSTEXPR void boost::leaf::context::activate()
```

AST · строки 336–345

```
338 Объявляет — using namespace detail;
339 Вызывает BOOST_LEAF_ASSERT(!is_active())
340 Вызывает tuple_for_each<std::tuple_size<Tup>::value,Tup>::activate(tup_)
341 Ветка препроцессора — #if !defined(BOOST_LEAF_NO_THREADS) && !defined(NDEBUG)
342   Записывает в thread_id_ значение std::this_thread::get_id()
344 Записывает в is_active_ значение true
```

<a id="sym-1681586"></a>

## boost::leaf::context::deactivate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/context.hpp, строка 347 · function

```
BOOST_LEAF_CONSTEXPR void boost::leaf::context::deactivate()
```

AST · строки 347–357

```
349 Объявляет — using namespace detail;
350 Вызывает BOOST_LEAF_ASSERT(is_active())
351 Записывает в is_active_ значение false
352 Ветка препроцессора — #if !defined(BOOST_LEAF_NO_THREADS) && !defined(NDEBUG)
353   Вызывает BOOST_LEAF_ASSERT(std::this_thread::get_id() == thread_id_)
354   Записывает в thread_id_ значение std::thread::id()
356 Вызывает tuple_for_each<std::tuple_size<Tup>::value,Tup>::deactivate(tup_)
```

<a id="sym-1681587"></a>

## boost::leaf::context::unload

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/context.hpp, строка 359 · function

```
BOOST_LEAF_CONSTEXPR void boost::leaf::context::unload(error_id id)
```

AST · строки 359–363

```
361 Вызывает BOOST_LEAF_ASSERT(!is_active())
362 Вызывает detail::tuple_for_each<std::tuple_size<Tup>::value,Tup>::unload(tup_, id.value())
```

<a id="sym-1681588"></a>

## boost::leaf::context::is_active

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/context.hpp, строка 365 · function

```
BOOST_LEAF_CONSTEXPR bool boost::leaf::context::is_active() const
```

AST · строки 365–368

```
367 Возвращает is_active_
```

<a id="sym-1681589"></a>

## boost::leaf::context::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/context.hpp, строка 371 · function

```
void boost::leaf::context::print(std::basic_ostream<CharT,Traits> & os) const
```

AST · строки 371–375

```
373 Объявляет — char const * prefix = "Contents:";
374 Вызывает detail::print_tuple_contents<Tup>(os, &tup_, error_id(), prefix)
```

<a id="sym-1681590"></a>

## boost::leaf::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/context.hpp, строка 378 · function

```
std::ostream & boost::leaf::operator <<(std::basic_ostream<CharT,Traits> & os,context const & ctx)
```

Границы Ctags · строки 378–382

```
380 Вызывает ctx.print(os)
381 Возвращает os << '\n'
```

<a id="sym-1681591"></a>

## boost::leaf::context::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/context.hpp, строка 385 · function

```
BOOST_LEAF_CONSTEXPR T const * boost::leaf::context::get(error_id err) const
```

AST · строки 385–389

```
387 Объявляет — detail::slot<T> const * e = detail::find_in_tuple<detail::slot<T>>(tup_);
388 Возвращает e ? e->has_value(err.value()) : nullptr
```

<a id="sym-1681592"></a>

## boost::leaf::context::handle_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/context.hpp, строка 392 · prototype

```
BOOST_LEAF_CONSTEXPR R boost::leaf::context::handle_error(error_id,H &&...) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1681593"></a>

## boost::leaf::context::handle_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/context.hpp, строка 395 · prototype

```
BOOST_LEAF_CONSTEXPR R boost::leaf::context::handle_error(error_id,H &&...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1681594"></a>

## boost::leaf::activate_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/context.hpp, строка 397 · function

```
BOOST_LEAF_CONSTEXPR BOOST_LEAF_ALWAYS_INLINE raii_deactivator boost::leaf::activate_context(context & ctx)
```

Возвращает результат raii_deactivator с аргументами ctx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 397–400

```
399 Возвращает raii_deactivator(ctx)
```

<a id="sym-1681595"></a>

## boost::leaf::make_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/context.hpp, строка 450 · function

```
BOOST_LEAF_CONSTEXPR context_type_from_handlers<H...> boost::leaf::make_context()
```

AST · строки 450–453

```
452 Возвращает { }
```

<a id="sym-1681596"></a>

## boost::leaf::make_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/context.hpp, строка 456 · function

```
BOOST_LEAF_CONSTEXPR context_type_from_handlers<H...> boost::leaf::make_context(H &&...)
```

AST · строки 456–459

```
458 Возвращает { }
```

<a id="sym-1681597"></a>

## boost::leaf::detail::capture_list::capture_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/detail/capture_list.hpp, строка 25 · prototype

```
boost::leaf::detail::capture_list::capture_list(capture_list const &)
```

Явное объявление · строки 25–25

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1681598"></a>

## boost::leaf::detail::capture_list::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/detail/capture_list.hpp, строка 26 · prototype

```
capture_list & boost::leaf::detail::capture_list::operator =(capture_list const &)
```

Явное объявление · строки 26–26

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1681599"></a>

## boost::leaf::detail::capture_list::node::unload

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/detail/capture_list.hpp, строка 34 · prototype

```
void boost::leaf::detail::capture_list::node::unload(int err_id)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1681600"></a>

## boost::leaf::detail::capture_list::node::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/detail/capture_list.hpp, строка 36 · prototype

```
void boost::leaf::detail::capture_list::node::print(std::ostream &,error_id const & to_print,char const * & prefix) const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1681601"></a>

## boost::leaf::detail::capture_list::node::~node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/detail/capture_list.hpp, строка 41 · function

```
boost::leaf::detail::capture_list::node::~node()
```

AST · строки 41–43

```
42 Пустое тело функции.
```

<a id="sym-1681602"></a>

## boost::leaf::detail::capture_list::node::node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/detail/capture_list.hpp, строка 47 · function

```
BOOST_LEAF_CONSTEXPR boost::leaf::detail::capture_list::node::node(node ** & last)
```

Границы Ctags · строки 47–53

```
50 Вызывает BOOST_LEAF_ASSERT(last != nullptr)
51 Записывает в *last значение this
52 Записывает в last значение &next_
```

<a id="sym-1681603"></a>

## boost::leaf::detail::capture_list::for_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/detail/capture_list.hpp, строка 57 · function

```
BOOST_LEAF_CONSTEXPR void boost::leaf::detail::capture_list::for_each(F f) const
```

AST · строки 57–61

```
59 Цикл — for( node * p=first_; p; p=p->next_ )
60   Вызывает f(*p)
```

<a id="sym-1681604"></a>

## boost::leaf::detail::capture_list::capture_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/detail/capture_list.hpp, строка 65 · function

```
BOOST_LEAF_CONSTEXPR boost::leaf::detail::capture_list::capture_list(node * first)
```

Границы Ctags · строки 65–68

```
67 Пустое тело функции.
```

<a id="sym-1681605"></a>

## boost::leaf::detail::capture_list::capture_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/detail/capture_list.hpp, строка 70 · function

```
BOOST_LEAF_CONSTEXPR boost::leaf::detail::capture_list::capture_list(capture_list && other)
```

Выполняет присваивание other.first_ из nullptr. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 70–74

```
73 Записывает в other.first_ значение nullptr
```

<a id="sym-1681606"></a>

## boost::leaf::detail::capture_list::~capture_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/detail/capture_list.hpp, строка 76 · function

```
boost::leaf::detail::capture_list::~capture_list()
```

AST · строки 76–84

```
78 Цикл — for( node const * p = first_; p; )
80   Объявляет — node const * n = p -> next_;
81   Операция — delete p
82   Записывает в p значение n
```

<a id="sym-1681607"></a>

## boost::leaf::detail::capture_list::unload

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/detail/capture_list.hpp, строка 86 · function

```
void boost::leaf::detail::capture_list::unload(int const err_id)
```

AST · строки 86–96

```
88 Объявляет — capture_list moved(first_);
89 Записывает в first_ значение nullptr
90 Вызывает tls::write_uint<detail::tls_tag_id_factory_current_id>(unsigned(err_id))
91 Вызывает moved.for_each( [err_id]( node & n ) { n.unload(err_id); // last node may throw } )
```

<a id="sym-1681608"></a>

## boost::leaf::detail::capture_list::unload::__anonaaef5a380102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/detail/capture_list.hpp, строка 93 · function

```
boost::leaf::detail::capture_list::unload::__anonaaef5a380102( node & n )
```

Лямбда AST · строки 93–95

```
92 Захват лямбды — [err_id]
94 Вызывает n.unload(err_id)
```

<a id="sym-1681609"></a>

## boost::leaf::detail::capture_list::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/detail/capture_list.hpp, строка 99 · function

```
void boost::leaf::detail::capture_list::print(std::basic_ostream<CharT,Traits> & os,error_id const & to_print,char const * & prefix) const
```

AST · строки 99–115

```
101 Ветка препроцессора — #if BOOST_LEAF_CFG_DIAGNOSTICS
102   Если ( first_ )
104     Вызывает for_each( [&os, &to_print, &prefix]( node const & n ) { n.print(os, to_print, prefix); } )
110   Ветка препроцессора — #else
111     Операция — (void) os
112     Операция — (void) prefix
113     Операция — (void) to_print
```

<a id="sym-1681610"></a>

## boost::leaf::detail::capture_list::print::__anonaaef5a380202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/detail/capture_list.hpp, строка 106 · function

```
boost::leaf::detail::capture_list::print::__anonaaef5a380202( node const & n )
```

Лямбда AST · строки 106–108

```
105 Захват лямбды — [&os, &to_print, &prefix]
107 Вызывает n.print(os, to_print, prefix)
```

<a id="sym-1681611"></a>

## boost::leaf::detail::cpp11_prefix::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/detail/demangle.hpp, строка 56 · function

```
BOOST_LEAF_ALWAYS_INLINE bool boost::leaf::detail::cpp11_prefix::check(char const (&)[S1],char const (&)[S2])
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 56–59

```
58 Возвращает false
```

<a id="sym-1681612"></a>

## boost::leaf::detail::cpp11_prefix::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/detail/demangle.hpp, строка 64 · function

```
BOOST_LEAF_ALWAYS_INLINE bool boost::leaf::detail::cpp11_prefix::check(char const (& str)[S1],char const (& prefix)[S2])
```

AST · строки 64–67

```
66 Возвращает str[I] == prefix[I] && cpp11_prefix<S1, S2, I - 1>::check(str, prefix)
```

<a id="sym-1681613"></a>

## boost::leaf::detail::cpp11_prefix::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/detail/demangle.hpp, строка 72 · function

```
BOOST_LEAF_ALWAYS_INLINE bool boost::leaf::detail::cpp11_prefix::check(char const (& str)[S1],char const (& prefix)[S2])
```

AST · строки 72–75

```
74 Возвращает str[0] == prefix[0]
```

<a id="sym-1681614"></a>

## boost::leaf::detail::check_prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/detail/demangle.hpp, строка 78 · function

```
BOOST_LEAF_ALWAYS_INLINE int boost::leaf::detail::check_prefix(char const (& str)[S1],char const (& prefix)[S2])
```

AST · строки 78–81

```
80 Возвращает cpp11_prefix<S1, S2, S2 - 2>::check(str, prefix) ? S2 - 1 : 0
```

<a id="sym-1681615"></a>

## boost::leaf::detail::cpp11_suffix::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/detail/demangle.hpp, строка 88 · function

```
BOOST_LEAF_ALWAYS_INLINE bool boost::leaf::detail::cpp11_suffix::check(char const (&)[S1],char const (&)[S2])
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 88–91

```
90 Возвращает false
```

<a id="sym-1681616"></a>

## boost::leaf::detail::cpp11_suffix::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/detail/demangle.hpp, строка 96 · function

```
BOOST_LEAF_ALWAYS_INLINE bool boost::leaf::detail::cpp11_suffix::check(char const (& str)[S1],char const (& suffix)[S2])
```

AST · строки 96–99

```
98 Возвращает str[I1] == suffix[I2] && cpp11_suffix<S1, S2, I1 - 1, I2 - 1>::check(str, suffix)
```

<a id="sym-1681617"></a>

## boost::leaf::detail::cpp11_suffix::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/detail/demangle.hpp, строка 104 · function

```
BOOST_LEAF_ALWAYS_INLINE bool boost::leaf::detail::cpp11_suffix::check(char const (& str)[S1],char const (& suffix)[S2])
```

AST · строки 104–107

```
106 Возвращает str[I1] == suffix[0]
```

<a id="sym-1681618"></a>

## boost::leaf::detail::check_suffix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/detail/demangle.hpp, строка 110 · function

```
BOOST_LEAF_ALWAYS_INLINE int boost::leaf::detail::check_suffix(char const (& str)[S1],char const (& suffix)[S2])
```

AST · строки 110–113

```
112 Возвращает cpp11_suffix<S1, S2, S1 - 2, S2 - 2>::check(str, suffix) ? S1 - S2 : 0
```

<a id="sym-1681619"></a>

## boost::leaf::n::r::r

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/detail/demangle.hpp, строка 122 · function

```
boost::leaf::n::r::r(char const * name,int len)
```

AST · строки 122–126

```
122 Инициализирует — : name(name), len(len)
125 Пустое тело функции.
```

<a id="sym-1681620"></a>

## boost::leaf::n::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/detail/demangle.hpp, строка 128 · function

```
std::ostream & boost::leaf::n::operator <<(std::basic_ostream<CharT,Traits> & os,r const & pn)
```

Возвращает результат os.write с аргументами pn.name, pn.len. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 128–131

```
130 Возвращает os.write(pn.name, pn.len)
```

<a id="sym-1681621"></a>

## boost::leaf::n::p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/detail/demangle.hpp, строка 135 · function

```
BOOST_LEAF_ALWAYS_INLINE r boost::leaf::n::p()
```

AST · строки 135–207

```
147 Операция — #define BOOST_LEAF_P(P) (sizeof(char[1 + detail::check_prefix(BOOST_LEAF_PRETTY_FUNCTION, P)]) - 1)
149 Объявляет — int const p01 = BOOST_LEAF_P("r boost::leaf::n::p() [T = ");
150 Объявляет — int const p02 = BOOST_LEAF_P("r __cdecl boost::leaf::n::p(void) [T = ");
151 Объявляет — int const p03 = BOOST_LEAF_P("r __stdcall boost::leaf::n::p(void) [T = ");
152 Объявляет — int const p04 = BOOST_LEAF_P("r __fastcall boost::leaf::n::p(void) [T = ");
154 Объявляет — int const p05 = BOOST_LEAF_P("boost::leaf::n::r boost::leaf::n::p() [T = ");
155 Объявляет — int const p06 = BOOST_LEAF_P("boost::leaf::n::r __cdecl boost::leaf::n::p(void) [T = ");
156 Объявляет — int const p07 = BOOST_LEAF_P("boost::leaf::n::r __stdcall boost::leaf::n::p(void) [T = ");
157 Объявляет — int const p08 = BOOST_LEAF_P("boost::leaf::n::r __fastcall boost::leaf::n::p(void) [T = ");
159 Объявляет — int const p09 = BOOST_LEAF_P("boost::leaf::n::r boost::leaf::n::p() [with T = ");
160 Объявляет — int const p10 = BOOST_LEAF_P("boost::leaf::n::r __cdecl boost::leaf::n::p() [with T = ");
161 Объявляет — int const p11 = BOOST_LEAF_P("boost::leaf::n::r __stdcall boost::leaf::n::p() [with T = ");
162 Объявляет — int const p12 = BOOST_LEAF_P("boost::leaf::n::r __fastcall boost::leaf::n::p() [with T = ");
164 Объявляет — int const p13 = BOOST_LEAF_P("struct boost::leaf::n::r __cdecl boost::leaf::n::p<struct ");
165 Объявляет — int const p14 = BOOST_LEAF_P("struct boost::leaf::n::r __stdcall boost::leaf::n::p<struct ");
166 Объявляет — int const p15 = BOOST_LEAF_P("struct boost::leaf::n::r __fastcall boost::leaf::n::p<struct ");
168 Объявляет — int const p16 = BOOST_LEAF_P("struct boost::leaf::n::r __cdecl boost::leaf::n::p<class ");
169 Объявляет — int const p17 = BOOST_LEAF_P("struct boost::leaf::n::r __stdcall boost::leaf::n::p<class ");
170 Объявляет — int const p18 = BOOST_LEAF_P("struct boost::leaf::n::r __fastcall boost::leaf::n::p<class ");
172 Объявляет — int const p19 = BOOST_LEAF_P("struct boost::leaf::n::r __cdecl boost::leaf::n::p<enum ");
173 Объявляет — int const p20 = BOOST_LEAF_P("struct boost::leaf::n::r __stdcall boost::leaf::n::p<enum ");
174 Объявляет — int const p21 = BOOST_LEAF_P("struct boost::leaf::n::r __fastcall boost::leaf::n::p<enum ");
176 Объявляет — int const p22 = BOOST_LEAF_P("struct boost::leaf::n::r __cdecl boost::leaf::n::p<");
177 Объявляет — int const p23 = BOOST_LEAF_P("struct boost::leaf::n::r __stdcall boost::leaf::n::p<");
178 Объявляет — int const p24 = BOOST_LEAF_P("struct boost::leaf::n::r __fastcall boost::leaf::n::p<");
179 Операция — #undef BOOST_LEAF_P
181 Операция — #define BOOST_LEAF_S(S) (sizeof(char[1 + detail::check_suffix(BOOST_LEAF_PRETTY_FUNCTION, S)]) - 1)
183 Объявляет — int const s01 = BOOST_LEAF_S("]");
185 Объявляет — int const s02 = BOOST_LEAF_S(">(void)");
186 Операция — #undef BOOST_LEAF_S
188 Объявляет — char static_assert_unrecognized_pretty_function_format_please_file_github_issue[sizeof( char[ (s01 && (1 == (!!p01 + !!p02 + !!p03 + !!p04 + !!p05 + !!p06 + !!p07 + !!p08 + !!p09 + !!p10 + !!p11 + !!p12))) || (s02 && (1 == (!!p13 + !!p14 + !!p15 + !!p16 + !!p17 + !!p18 + !!p19 + !!p20 + !!p21))) || (s02 && (1 == (!!p22 + !!p23 + !!p24))) ] ) * 2 - 1];
197 Операция — (void) static_assert_unrecognized_pretty_function_format_please_file_github_issue
199 Если ( int const p = sizeof(char[1 + !!s01 * (p01 + p02 + p03 + p04 + p05 + p06 + p07 + p08 + p09 + p10 + p11 + p12)]) - 1 )
200   Возвращает { BOOST_LEAF_PRETTY_FUNCTION + p, s01 - p }
202 Если ( int const p = sizeof(char[1 + !!s02 * (p13 + p14 + p15 + p16 + p17 + p18 + p19 + p20 + p21)]) - 1 )
203   Возвращает { BOOST_LEAF_PRETTY_FUNCTION + p, s02 - p }
205 Объявляет — int const p = sizeof(char[1 + !!s02 * (p22 + p23 + p24)]) - 1;
206 Возвращает { BOOST_LEAF_PRETTY_FUNCTION + p, s02 - p }
```

<a id="sym-1681622"></a>

## boost::leaf::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/detail/demangle.hpp, строка 213 · function

```
parsed boost::leaf::parse()
```

AST · строки 213–216

```
215 Возвращает n::p<T>()
```

<a id="sym-1681623"></a>

## boost::leaf::detail::demangle_and_print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/detail/demangle.hpp, строка 227 · function

```
std::ostream & boost::leaf::detail::demangle_and_print(std::basic_ostream<CharT,Traits> & os,char const * mangled_name)
```

Границы Ctags · строки 227–248

```
229 Вызывает BOOST_LEAF_ASSERT(mangled_name)
230 Ветка препроцессора — #if defined(BOOST_LEAF_CFG_DIAGNOSTICS) && defined(BOOST_LEAF_HAS_CXXABI_H)
231   Объявляет — struct raii { char * demangled_name; raii(char const * mangled_name) noexcept { int status = 0; demangled_name = abi::__cxa_demangle(mangled_name, nullptr, nullptr, &status); } ~raii() noexcept { std::free(demangled_name); } } d(mangled_name);
244   Если ( d.demangled_name )
245     Возвращает os << d.demangled_name
247 Возвращает os << mangled_name
```

<a id="sym-1681624"></a>

## boost::leaf::detail::demangle_and_print::raii::raii

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/detail/demangle.hpp, строка 234 · function

```
boost::leaf::detail::demangle_and_print::raii::raii(char const * mangled_name)
```

AST · строки 234–238

```
236 Объявляет — int status = 0;
237 Записывает в demangled_name значение abi::__cxa_demangle(mangled_name, nullptr, nullptr, &status)
```

<a id="sym-1681625"></a>

## boost::leaf::detail::demangle_and_print::raii::~raii

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/detail/demangle.hpp, строка 239 · function

```
boost::leaf::detail::demangle_and_print::raii::~raii()
```

Передаёт управление std::free с аргументами demangled_name. Сам вызов записан как отдельная инструкция.

AST · строки 239–242

```
241 Вызывает std::free(demangled_name)
```

<a id="sym-1681626"></a>

## boost::leaf::leaf_detail_mp11::detail::mp_valid_impl::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/detail/mp11.hpp, строка 291 · prototype

```
mp_true boost::leaf::leaf_detail_mp11::detail::mp_valid_impl::check(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1681627"></a>

## boost::leaf::leaf_detail_mp11::detail::mp_valid_impl::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/detail/mp11.hpp, строка 292 · prototype

```
mp_false boost::leaf::leaf_detail_mp11::detail::mp_valid_impl::check(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1681628"></a>

## boost::leaf::detail::optional::optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/detail/optional.hpp, строка 27 · function

```
BOOST_LEAF_CONSTEXPR boost::leaf::detail::optional::optional()
```

Границы Ctags · строки 27–30

```
29 Пустое тело функции.
```

<a id="sym-1681629"></a>

## boost::leaf::detail::optional::optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/detail/optional.hpp, строка 32 · function

```
BOOST_LEAF_CONSTEXPR boost::leaf::detail::optional::optional(optional const & x)
```

Границы Ctags · строки 32–37

```
35 Если ( x.key_ )
36   Операция — (void) new (&value_) T( x.value_ )
```

<a id="sym-1681630"></a>

## boost::leaf::detail::optional::optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/detail/optional.hpp, строка 39 · function

```
BOOST_LEAF_CONSTEXPR boost::leaf::detail::optional::optional(optional && x)
```

Границы Ctags · строки 39–47

```
42 Если ( x.key_ )
44   Операция — (void) new (&value_) T( std::move(x.value_) )
45   Вызывает x.reset()
```

<a id="sym-1681631"></a>

## boost::leaf::detail::optional::optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/detail/optional.hpp, строка 49 · function

```
BOOST_LEAF_CONSTEXPR boost::leaf::detail::optional::optional(int key,T const & v)
```

Границы Ctags · строки 49–54

```
53 Вызывает BOOST_LEAF_ASSERT(!empty())
```

<a id="sym-1681632"></a>

## boost::leaf::detail::optional::optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/detail/optional.hpp, строка 56 · function

```
BOOST_LEAF_CONSTEXPR boost::leaf::detail::optional::optional(int key,T && v)
```

Границы Ctags · строки 56–61

```
60 Вызывает BOOST_LEAF_ASSERT(!empty())
```

<a id="sym-1681633"></a>

## boost::leaf::detail::optional::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/detail/optional.hpp, строка 63 · function

```
BOOST_LEAF_CONSTEXPR optional & boost::leaf::detail::optional::operator =(optional const & x)
```

Границы Ctags · строки 63–72

```
65 Вызывает reset()
66 Если ( int key = x.key() )
68   Вызывает load(key, x.value_)
69   Записывает в key_ значение key
71 Возвращает *this
```

<a id="sym-1681634"></a>

## boost::leaf::detail::optional::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/detail/optional.hpp, строка 74 · function

```
BOOST_LEAF_CONSTEXPR optional & boost::leaf::detail::optional::operator =(optional && x)
```

Границы Ctags · строки 74–83

```
76 Вызывает reset()
77 Если ( int key = x.key() )
79   Вызывает load(key, std::move(x.value_))
80   Вызывает x.reset()
82 Возвращает *this
```

<a id="sym-1681635"></a>

## boost::leaf::detail::optional::~optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/detail/optional.hpp, строка 85 · function

```
boost::leaf::detail::optional::~optional()
```

Передаёт управление reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 85–88

```
87 Вызывает reset()
```

<a id="sym-1681636"></a>

## boost::leaf::detail::optional::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/detail/optional.hpp, строка 90 · function

```
BOOST_LEAF_CONSTEXPR bool boost::leaf::detail::optional::empty() const
```

Результат определяет оператор == для левого операнда key_ и правого операнда 0.

AST · строки 90–93

```
92 Возвращает key_ == 0
```

<a id="sym-1681637"></a>

## boost::leaf::detail::optional::key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/detail/optional.hpp, строка 95 · function

```
BOOST_LEAF_CONSTEXPR int boost::leaf::detail::optional::key() const
```

AST · строки 95–98

```
97 Возвращает key_
```

<a id="sym-1681638"></a>

## boost::leaf::detail::optional::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/detail/optional.hpp, строка 100 · function

```
BOOST_LEAF_CONSTEXPR void boost::leaf::detail::optional::reset()
```

AST · строки 100–107

```
102 Если ( key_ )
104   Вызывает value_.~T()
105   Записывает в key_ значение 0
```

<a id="sym-1681639"></a>

## boost::leaf::detail::optional::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/detail/optional.hpp, строка 109 · function

```
BOOST_LEAF_CONSTEXPR T & boost::leaf::detail::optional::load(int key)
```

Границы Ctags · строки 109–116

```
111 Вызывает BOOST_LEAF_ASSERT(key)
112 Вызывает reset()
113 Операция — (void) new(&value_) T
114 Записывает в key_ значение key
115 Возвращает value_
```

<a id="sym-1681640"></a>

## boost::leaf::detail::optional::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/detail/optional.hpp, строка 118 · function

```
BOOST_LEAF_CONSTEXPR T & boost::leaf::detail::optional::load(int key,T const & v)
```

Границы Ctags · строки 118–125

```
120 Вызывает BOOST_LEAF_ASSERT(key)
121 Вызывает reset()
122 Операция — (void) new(&value_) T(v)
123 Записывает в key_ значение key
124 Возвращает value_
```

<a id="sym-1681641"></a>

## boost::leaf::detail::optional::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/detail/optional.hpp, строка 127 · function

```
BOOST_LEAF_CONSTEXPR T & boost::leaf::detail::optional::load(int key,T && v)
```

Границы Ctags · строки 127–134

```
129 Вызывает BOOST_LEAF_ASSERT(key)
130 Вызывает reset()
131 Операция — (void) new(&value_) T(std::move(v))
132 Записывает в key_ значение key
133 Возвращает value_
```

<a id="sym-1681642"></a>

## boost::leaf::detail::optional::has_value_any_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/detail/optional.hpp, строка 136 · function

```
BOOST_LEAF_CONSTEXPR T const * boost::leaf::detail::optional::has_value_any_key() const
```

AST · строки 136–139

```
138 Возвращает key_ ? &value_ : nullptr
```

<a id="sym-1681643"></a>

## boost::leaf::detail::optional::has_value_any_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/detail/optional.hpp, строка 141 · function

```
BOOST_LEAF_CONSTEXPR T * boost::leaf::detail::optional::has_value_any_key()
```

AST · строки 141–144

```
143 Возвращает key_ ? &value_ : nullptr
```

<a id="sym-1681644"></a>

## boost::leaf::detail::optional::has_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/detail/optional.hpp, строка 146 · function

```
BOOST_LEAF_CONSTEXPR T const * boost::leaf::detail::optional::has_value(int key) const
```

AST · строки 146–150

```
148 Вызывает BOOST_LEAF_ASSERT(key)
149 Возвращает key_ == key ? &value_ : nullptr
```

<a id="sym-1681645"></a>

## boost::leaf::detail::optional::has_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/detail/optional.hpp, строка 152 · function

```
BOOST_LEAF_CONSTEXPR T * boost::leaf::detail::optional::has_value(int key)
```

AST · строки 152–156

```
154 Вызывает BOOST_LEAF_ASSERT(key)
155 Возвращает key_ == key ? &value_ : nullptr
```

<a id="sym-1681646"></a>

## boost::leaf::detail::optional::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/detail/optional.hpp, строка 158 · function

```
BOOST_LEAF_CONSTEXPR T const & boost::leaf::detail::optional::value(int key) const
```

Границы Ctags · строки 158–163

```
160 Вызывает BOOST_LEAF_ASSERT(has_value(key) != 0)
161 Операция — (void) key
162 Возвращает value_
```

<a id="sym-1681647"></a>

## boost::leaf::detail::optional::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/detail/optional.hpp, строка 165 · function

```
BOOST_LEAF_CONSTEXPR T & boost::leaf::detail::optional::value(int key)
```

Границы Ctags · строки 165–170

```
167 Вызывает BOOST_LEAF_ASSERT(has_value(key) != 0)
168 Операция — (void) key
169 Возвращает value_
```

<a id="sym-1681648"></a>

## boost::leaf::detail::optional::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/detail/optional.hpp, строка 172 · function

```
BOOST_LEAF_CONSTEXPR T const && boost::leaf::detail::optional::value(int key) const
```

Границы Ctags · строки 172–177

```
174 Вызывает BOOST_LEAF_ASSERT(has_value(key) != 0)
175 Операция — (void) key
176 Возвращает value_
```

<a id="sym-1681649"></a>

## boost::leaf::detail::optional::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/detail/optional.hpp, строка 179 · function

```
BOOST_LEAF_CONSTEXPR T boost::leaf::detail::optional::value(int key)
```

AST · строки 179–186

```
181 Вызывает BOOST_LEAF_ASSERT(has_value(key) != 0)
182 Операция — (void) key
183 Объявляет — T tmp(std::move(value_));
184 Вызывает reset()
185 Возвращает tmp
```

<a id="sym-1681650"></a>

## boost::leaf::detail::optional::value_or_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/detail/optional.hpp, строка 188 · function

```
BOOST_LEAF_CONSTEXPR T & boost::leaf::detail::optional::value_or_default(int key)
```

Границы Ctags · строки 188–194

```
190 Если ( T * v = has_value(key) )
191   Возвращает *v
192 Иначе
193   Возвращает load(key)
```

<a id="sym-1681651"></a>

## boost::leaf::detail::print_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/detail/print.hpp, строка 50 · function

```
void boost::leaf::detail::print_name(std::basic_ostream<CharT,Traits> & os,char const * & prefix,char const * delimiter)
```

AST · строки 50–57

```
52 Операция — static_assert(show_in_diagnostics<T>::value, "show_in_diagnostics violation");
53 Вызывает BOOST_LEAF_ASSERT(delimiter)
54 Объявляет — char const * p = prefix;
55 Записывает в prefix значение nullptr
56 Операция — os << (p ? p : delimiter) << parse<T>()
```

<a id="sym-1681652"></a>

## boost::leaf::detail::print_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/detail/print.hpp, строка 60 · function

```
bool boost::leaf::detail::print_impl(std::basic_ostream<CharT,Traits> & os,char const * & prefix,char const * delimiter,char const * mid,PrintableInfo const & x)
```

AST · строки 60–66

```
62 Вызывает print_name<T>(os, prefix, delimiter)
63 Если ( mid )
64   Операция — os << mid << x
65 Возвращает true
```

<a id="sym-1681653"></a>

## boost::leaf::detail::print_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/detail/print.hpp, строка 69 · function

```
bool boost::leaf::detail::print_impl(std::basic_ostream<CharT,Traits> & os,char const * & prefix,char const * delimiter,char const * mid,PrintableInfo const * x)
```

AST · строки 69–81

```
71 Вызывает print_name<T>(os, prefix, delimiter)
72 Если ( mid )
74   Операция — os << mid
75   Если ( x )
76     Операция — os << x
77   Иначе
78     Операция — os << "<nullptr>"
80 Возвращает true
```

<a id="sym-1681654"></a>

## boost::leaf::detail::diagnostic::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/detail/print.hpp, строка 98 · function

```
bool boost::leaf::detail::diagnostic::print(std::basic_ostream<CharT,Traits> &,char const * &,char const *,Wrapper const & x)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 98–101

```
100 Возвращает false
```

<a id="sym-1681655"></a>

## boost::leaf::detail::diagnostic::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/detail/print.hpp, строка 108 · function

```
bool boost::leaf::detail::diagnostic::print(std::basic_ostream<CharT,Traits> & os,char const * & prefix,char const * delimiter,Wrapper const & x)
```

AST · строки 108–111

```
110 Возвращает print_impl<Wrapper>(os, prefix, delimiter, ": ", x)
```

<a id="sym-1681656"></a>

## boost::leaf::detail::diagnostic::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/detail/print.hpp, строка 118 · function

```
bool boost::leaf::detail::diagnostic::print(std::basic_ostream<CharT,Traits> & os,char const * & prefix,char const * delimiter,Wrapper const & x)
```

AST · строки 118–121

```
120 Возвращает print_impl<Wrapper>(os, prefix, delimiter, ": ", x.value)
```

<a id="sym-1681657"></a>

## boost::leaf::detail::diagnostic::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/detail/print.hpp, строка 128 · function

```
bool boost::leaf::detail::diagnostic::print(std::basic_ostream<CharT,Traits> & os,char const * & prefix,char const * delimiter,Exception const & ex)
```

AST · строки 128–136

```
130 Если ( print_impl<Exception>(os, prefix, delimiter, ": \"", static_cast<std::exception const &>(ex).what()) )
132   Операция — os << '"'
133   Возвращает true
135 Возвращает false
```

<a id="sym-1681658"></a>

## boost::leaf::detail::diagnostic::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/detail/print.hpp, строка 143 · function

```
bool boost::leaf::detail::diagnostic::print(std::basic_ostream<CharT,Traits> & os,char const * & prefix,char const * delimiter,Wrapper const &)
```

AST · строки 143–146

```
145 Возвращает print_impl<Wrapper>(os, prefix, delimiter, nullptr, 0)
```

<a id="sym-1681659"></a>

## boost::leaf::detail::diagnostic::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/detail/print.hpp, строка 153 · function

```
bool boost::leaf::detail::diagnostic::print(std::basic_ostream<CharT,Traits> & os,char const * & prefix,char const * delimiter,Enum const & enum_)
```

AST · строки 153–156

```
155 Возвращает print_impl<Enum>(os, prefix, delimiter, ": ", static_cast<typename std::underlying_type<Enum>::type>(enum_))
```

<a id="sym-1681660"></a>

## boost::leaf::diagnostic_info::diagnostic_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/diagnostics.hpp, строка 23 · prototype

```
boost::leaf::diagnostic_info::diagnostic_info(diagnostic_info const &)
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1681661"></a>

## boost::leaf::diagnostic_info::diagnostic_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/diagnostics.hpp, строка 26 · function

```
BOOST_LEAF_CONSTEXPR boost::leaf::diagnostic_info::diagnostic_info(error_info const & ei,Tup const & tup)
```

Границы Ctags · строки 26–31

```
30 Пустое тело функции.
```

<a id="sym-1681662"></a>

## boost::leaf::diagnostic_info::print_diagnostic_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/diagnostics.hpp, строка 34 · function

```
void boost::leaf::diagnostic_info::print_diagnostic_info(std::basic_ostream<CharT,Traits> & os) const
```

AST с фрагментами · строки 34–39

```
36 Вызывает print_error_info(os)
37 Объявляет — char const * prefix = exception() ? nullptr : "\nCaught:"
37 Операция — BOOST_LEAF_CFG_DIAGNOSTICS_FIRST_DELIMITER
38 Вызывает print_tuple_contents_(os, tup_, error(), prefix)
```

<a id="sym-1681663"></a>

## boost::leaf::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/diagnostics.hpp, строка 42 · function

```
std::ostream & boost::leaf::operator <<(std::basic_ostream<CharT,Traits> & os,diagnostic_info const & x)
```

Границы Ctags · строки 42–46

```
44 Вызывает x.print_diagnostic_info(os)
45 Возвращает os << '\n'
```

<a id="sym-1681664"></a>

## boost::leaf::detail::diagnostic_info_::diagnostic_info_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/diagnostics.hpp, строка 54 · function

```
BOOST_LEAF_CONSTEXPR boost::leaf::detail::diagnostic_info_::diagnostic_info_(error_info const & ei,Tup const & tup)
```

Границы Ctags · строки 54–57

```
56 Пустое тело функции.
```

<a id="sym-1681665"></a>

## boost::leaf::detail::handler_argument_traits::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/diagnostics.hpp, строка 64 · function

```
BOOST_LEAF_CONSTEXPR diagnostic_info_ boost::leaf::detail::handler_argument_traits::get(Tup const & tup,error_info const & ei)
```

Возвращает результат diagnostic_info_ с аргументами ei, tup. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает diagnostic_info_(ei, tup)
```

<a id="sym-1681666"></a>

## boost::leaf::diagnostic_details::diagnostic_details

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/diagnostics.hpp, строка 134 · prototype

```
boost::leaf::diagnostic_details::diagnostic_details(diagnostic_details const &)
```

Явное объявление · строки 134–134

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1681667"></a>

## boost::leaf::diagnostic_details::diagnostic_details

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/diagnostics.hpp, строка 137 · function

```
BOOST_LEAF_CONSTEXPR boost::leaf::diagnostic_details::diagnostic_details(error_info const & ei,Tup const & tup,detail::dynamic_allocator const * da)
```

Границы Ctags · строки 137–141

```
140 Пустое тело функции.
```

<a id="sym-1681668"></a>

## boost::leaf::diagnostic_details::print_diagnostic_details

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/diagnostics.hpp, строка 144 · function

```
void boost::leaf::diagnostic_details::print_diagnostic_details(std::basic_ostream<CharT,Traits> & os) const
```

AST с фрагментами · строки 144–152

```
146 Вызывает print_diagnostic_info(os)
147 Если ( da_ )
149   Объявляет — char const * prefix = "\nDiagnostic details:"
149   Операция — BOOST_LEAF_CFG_DIAGNOSTICS_FIRST_DELIMITER
150   Вызывает da_->print(os, error(), prefix)
```

<a id="sym-1681669"></a>

## boost::leaf::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/diagnostics.hpp, строка 155 · function

```
std::ostream & boost::leaf::operator <<(std::basic_ostream<CharT,Traits> & os,diagnostic_details const & x)
```

Границы Ctags · строки 155–159

```
157 Вызывает x.print_diagnostic_details(os)
158 Возвращает os << '\n'
```

<a id="sym-1681670"></a>

## boost::leaf::detail::diagnostic_details_::diagnostic_details_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/diagnostics.hpp, строка 167 · function

```
BOOST_LEAF_CONSTEXPR boost::leaf::detail::diagnostic_details_::diagnostic_details_(error_info const & ei,Tup const & tup,dynamic_allocator const * da)
```

Границы Ctags · строки 167–170

```
169 Пустое тело функции.
```

<a id="sym-1681671"></a>

## boost::leaf::detail::handler_argument_traits::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/diagnostics.hpp, строка 177 · function

```
BOOST_LEAF_CONSTEXPR diagnostic_details_ boost::leaf::detail::handler_argument_traits::get(Tup const & tup,error_info const & ei)
```

AST · строки 177–181

```
179 Объявляет — slot<dynamic_allocator> const * da = find_in_tuple<slot<dynamic_allocator>>(tup);
180 Возвращает diagnostic_details_(ei, tup, da ? da->has_value_any_key() : nullptr )
```

<a id="sym-1681672"></a>

## boost::leaf::diagnostic_details::diagnostic_details

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/diagnostics.hpp, строка 191 · prototype

```
boost::leaf::diagnostic_details::diagnostic_details(diagnostic_details const &)
```

Явное объявление · строки 191–191

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1681673"></a>

## boost::leaf::diagnostic_details::diagnostic_details

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/diagnostics.hpp, строка 194 · function

```
BOOST_LEAF_CONSTEXPR boost::leaf::diagnostic_details::diagnostic_details(error_info const & ei,Tup const & tup)
```

Границы Ctags · строки 194–197

```
196 Пустое тело функции.
```

<a id="sym-1681674"></a>

## boost::leaf::diagnostic_details::print_diagnostic_details

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/diagnostics.hpp, строка 200 · function

```
void boost::leaf::diagnostic_details::print_diagnostic_details(std::basic_ostream<CharT,Traits> & os) const
```

AST · строки 200–204

```
202 Вызывает print_diagnostic_info(os)
203 Операция — os << "\nboost::leaf::diagnostic_details N/A due to BOOST_LEAF_CFG_CAPTURE=0"
```

<a id="sym-1681675"></a>

## boost::leaf::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/diagnostics.hpp, строка 207 · function

```
std::ostream & boost::leaf::operator <<(std::basic_ostream<CharT,Traits> & os,diagnostic_details const & x)
```

Границы Ctags · строки 207–211

```
209 Вызывает x.print_diagnostic_details(os)
210 Возвращает os << "\n"
```

<a id="sym-1681676"></a>

## boost::leaf::detail::diagnostic_details_::diagnostic_details_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/diagnostics.hpp, строка 219 · function

```
BOOST_LEAF_CONSTEXPR boost::leaf::detail::diagnostic_details_::diagnostic_details_(error_info const & ei,Tup const & tup)
```

Границы Ctags · строки 219–222

```
221 Пустое тело функции.
```

<a id="sym-1681677"></a>

## boost::leaf::detail::handler_argument_traits::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/diagnostics.hpp, строка 229 · function

```
BOOST_LEAF_CONSTEXPR diagnostic_details_ boost::leaf::detail::handler_argument_traits::get(Tup const & tup,error_info const & ei)
```

Возвращает результат diagnostic_details_ с аргументами ei, tup. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–232

```
231 Возвращает diagnostic_details_(ei, tup)
```

<a id="sym-1681678"></a>

## boost::leaf::diagnostic_details::diagnostic_details

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/diagnostics.hpp, строка 244 · prototype

```
boost::leaf::diagnostic_details::diagnostic_details(diagnostic_details const &)
```

Явное объявление · строки 244–244

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1681679"></a>

## boost::leaf::diagnostic_details::diagnostic_details

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/diagnostics.hpp, строка 246 · function

```
BOOST_LEAF_CONSTEXPR boost::leaf::diagnostic_details::diagnostic_details(error_info const & ei)
```

Границы Ctags · строки 246–249

```
248 Пустое тело функции.
```

<a id="sym-1681680"></a>

## boost::leaf::diagnostic_details::print_diagnostic_details

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/diagnostics.hpp, строка 252 · function

```
void boost::leaf::diagnostic_details::print_diagnostic_details(std::basic_ostream<CharT,Traits> & os) const
```

AST · строки 252–256

```
254 Вызывает print_error_info(os)
255 Операция — os << "\nboost::leaf::diagnostic_details N/A due to BOOST_LEAF_CFG_DIAGNOSTICS=0"
```

<a id="sym-1681681"></a>

## boost::leaf::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/diagnostics.hpp, строка 259 · function

```
std::ostream & boost::leaf::operator <<(std::basic_ostream<CharT,Traits> & os,diagnostic_details const & x)
```

Границы Ctags · строки 259–263

```
261 Вызывает x.print_diagnostic_details(os)
262 Возвращает os << "\n"
```

<a id="sym-1681682"></a>

## boost::leaf::detail::diagnostic_details_::diagnostic_details_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/diagnostics.hpp, строка 270 · function

```
BOOST_LEAF_CONSTEXPR boost::leaf::detail::diagnostic_details_::diagnostic_details_(error_info const & ei)
```

Границы Ctags · строки 270–273

```
272 Пустое тело функции.
```

<a id="sym-1681683"></a>

## boost::leaf::detail::handler_argument_traits::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/diagnostics.hpp, строка 280 · function

```
BOOST_LEAF_CONSTEXPR diagnostic_details_ boost::leaf::detail::handler_argument_traits::get(Tup const &,error_info const & ei)
```

Возвращает результат diagnostic_details_ с аргументами ei. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 280–283

```
282 Возвращает diagnostic_details_(ei)
```

<a id="sym-1681684"></a>

## boost::leaf::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 72 · function

```
std::ostream & boost::leaf::operator <<(std::basic_ostream<CharT,Traits> & os,e_source_location const & x)
```

Границы Ctags · строки 72–75

```
74 Возвращает os << x.file << '(' << x.line << ") in function " << x.function
```

<a id="sym-1681685"></a>

## boost::leaf::detail::exception_base::get_error_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 92 · prototype

```
error_id boost::leaf::detail::exception_base::get_error_id() const
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1681686"></a>

## boost::leaf::detail::exception_base::print_type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 94 · prototype

```
void boost::leaf::detail::exception_base::print_type_name(std::ostream &) const
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1681687"></a>

## boost::leaf::detail::exception_base::exception_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 97 · function

```
boost::leaf::detail::exception_base::exception_base()
```

AST · строки 97–97

```
97 Пустое тело функции.
```

<a id="sym-1681688"></a>

## boost::leaf::detail::exception_base::~exception_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 98 · function

```
boost::leaf::detail::exception_base::~exception_base()
```

AST · строки 98–98

```
98 Пустое тело функции.
```

<a id="sym-1681689"></a>

## boost::leaf::detail::slot::slot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 110 · prototype

```
boost::leaf::detail::slot::slot(slot const &)
```

Явное объявление · строки 110–110

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1681690"></a>

## boost::leaf::detail::slot::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 111 · prototype

```
slot & boost::leaf::detail::slot::operator =(slot const &)
```

Явное объявление · строки 111–111

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1681691"></a>

## boost::leaf::detail::slot::slot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 118 · function

```
BOOST_LEAF_CONSTEXPR boost::leaf::detail::slot::slot()
```

Границы Ctags · строки 118–121

```
120 Пустое тело функции.
```

<a id="sym-1681692"></a>

## boost::leaf::detail::slot::slot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 123 · function

```
BOOST_LEAF_CONSTEXPR boost::leaf::detail::slot::slot(slot && x)
```

Передаёт управление BOOST_LEAF_ASSERT с аргументами x.prev_ == nullptr. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 123–128

```
127 Вызывает BOOST_LEAF_ASSERT(x.prev_ == nullptr)
```

<a id="sym-1681693"></a>

## boost::leaf::detail::slot::~slot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 130 · function

```
boost::leaf::detail::slot::~slot()
```

AST · строки 130–133

```
132 Вызывает BOOST_LEAF_ASSERT(tls::read_ptr<slot<E>>() != this)
```

<a id="sym-1681694"></a>

## boost::leaf::detail::slot::activate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 135 · function

```
void boost::leaf::detail::slot::activate()
```

AST · строки 135–139

```
137 Записывает в prev_ значение tls::read_ptr<slot<E>>()
138 Вызывает tls::write_ptr<slot<E>>(this)
```

<a id="sym-1681695"></a>

## boost::leaf::detail::slot::deactivate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 141 · function

```
void boost::leaf::detail::slot::deactivate() const
```

AST · строки 141–144

```
143 Вызывает tls::write_ptr<slot<E>>(prev_)
```

<a id="sym-1681696"></a>

## boost::leaf::detail::slot::unload

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 146 · prototype

```
void boost::leaf::detail::slot::unload(int err_id)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1682.md#sym-1681721) · [вариант 2](symbols-1682.md#sym-1681726)

<a id="sym-1681697"></a>

## boost::leaf::detail::slot::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 149 · function

```
void boost::leaf::detail::slot::print(std::basic_ostream<CharT,Traits> & os,ErrorID to_print,char const * & prefix) const
```

AST · строки 149–158

```
151 Если ( int k = this->key() )
153   Если ( to_print && to_print.value() != k )
154     Завершает вызов без значения
155   Если ( diagnostic<E>::print(os, prefix, BOOST_LEAF_CFG_DIAGNOSTICS_DELIMITER, value(k)) && !to_print )
156     Операция — os << '(' << k/4 << ')'
```

<a id="sym-1681698"></a>

## boost::leaf::detail::dynamic_allocator::dynamic_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 177 · prototype

```
boost::leaf::detail::dynamic_allocator::dynamic_allocator(dynamic_allocator const &)
```

Явное объявление · строки 177–177

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1681699"></a>

## boost::leaf::detail::dynamic_allocator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 178 · prototype

```
dynamic_allocator & boost::leaf::detail::dynamic_allocator::operator =(dynamic_allocator const &)
```

Явное объявление · строки 178–178

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1681700"></a>

## boost::leaf::detail::dynamic_allocator::capturing_node::capturing_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 184 · function

```
BOOST_LEAF_CONSTEXPR boost::leaf::detail::dynamic_allocator::capturing_node::capturing_node(capture_list::node ** & last)
```

Границы Ctags · строки 184–189

```
187 Вызывает BOOST_LEAF_ASSERT(last == &next_)
188 Вызывает BOOST_LEAF_ASSERT(next_ == nullptr)
```

<a id="sym-1681701"></a>

## boost::leaf::detail::dynamic_allocator::capturing_node::deactivate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 191 · prototype

```
void boost::leaf::detail::dynamic_allocator::capturing_node::deactivate() const
```

Явное объявление · строки 191–191

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1681702"></a>

## boost::leaf::detail::dynamic_allocator::capturing_slot_node::capturing_slot_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 200 · prototype

```
boost::leaf::detail::dynamic_allocator::capturing_slot_node::capturing_slot_node(capturing_slot_node const &)
```

Явное объявление · строки 200–200

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1681703"></a>

## boost::leaf::detail::dynamic_allocator::capturing_slot_node::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 201 · prototype

```
capturing_slot_node & boost::leaf::detail::dynamic_allocator::capturing_slot_node::operator =(capturing_slot_node const &)
```

Явное объявление · строки 201–201

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1681704"></a>

## boost::leaf::detail::dynamic_allocator::capturing_slot_node::deactivate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 202 · function

```
void boost::leaf::detail::dynamic_allocator::capturing_slot_node::deactivate() const
```

Передаёт управление impl::deactivate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 202–205

```
204 Вызывает impl::deactivate()
```

<a id="sym-1681705"></a>

## boost::leaf::detail::dynamic_allocator::capturing_slot_node::unload

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 206 · function

```
void boost::leaf::detail::dynamic_allocator::capturing_slot_node::unload(int err_id)
```

Передаёт управление impl::unload с аргументами err_id. Сам вызов записан как отдельная инструкция.

AST · строки 206–209

```
208 Вызывает impl::unload(err_id)
```

<a id="sym-1681706"></a>

## boost::leaf::detail::dynamic_allocator::capturing_slot_node::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 211 · function

```
void boost::leaf::detail::dynamic_allocator::capturing_slot_node::print(std::ostream & os,error_id const & to_print,char const * & prefix) const
```

Передаёт управление impl::print с аргументами os, to_print, prefix. Сам вызов записан как отдельная инструкция.

AST · строки 211–214

```
213 Вызывает impl::print(os, to_print, prefix)
```

<a id="sym-1681707"></a>

## boost::leaf::detail::dynamic_allocator::capturing_slot_node::capturing_slot_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 218 · function

```
BOOST_LEAF_CONSTEXPR boost::leaf::detail::dynamic_allocator::capturing_slot_node::capturing_slot_node(capture_list::node ** & last,int err_id,T && e)
```

Границы Ctags · строки 218–224

```
221 Вызывает BOOST_LEAF_ASSERT(last == &next_)
222 Вызывает BOOST_LEAF_ASSERT(next_ == nullptr)
223 Вызывает impl::load(err_id, std::forward<T>(e))
```

<a id="sym-1681708"></a>

## boost::leaf::detail::dynamic_allocator::capturing_exception_node::capturing_exception_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 231 · prototype

```
boost::leaf::detail::dynamic_allocator::capturing_exception_node::capturing_exception_node(capturing_exception_node const &)
```

Явное объявление · строки 231–231

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1681709"></a>

## boost::leaf::detail::dynamic_allocator::capturing_exception_node::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 232 · prototype

```
capturing_exception_node & boost::leaf::detail::dynamic_allocator::capturing_exception_node::operator =(capturing_exception_node const &)
```

Явное объявление · строки 232–232

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1681710"></a>

## boost::leaf::detail::dynamic_allocator::capturing_exception_node::deactivate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 233 · function

```
void boost::leaf::detail::dynamic_allocator::capturing_exception_node::deactivate() const
```

Передаёт управление BOOST_LEAF_ASSERT с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 233–236

```
235 Вызывает BOOST_LEAF_ASSERT(0)
```

<a id="sym-1681711"></a>

## boost::leaf::detail::dynamic_allocator::capturing_exception_node::unload

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 237 · function

```
void boost::leaf::detail::dynamic_allocator::capturing_exception_node::unload(int)
```

Передаёт управление std::rethrow_exception с аргументами ex_. Сам вызов записан как отдельная инструкция.

AST · строки 237–240

```
239 Вызывает std::rethrow_exception(ex_)
```

<a id="sym-1681712"></a>

## boost::leaf::detail::dynamic_allocator::capturing_exception_node::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 242 · function

```
void boost::leaf::detail::dynamic_allocator::capturing_exception_node::print(std::ostream &,error_id const &,char const * &) const
```

AST · строки 242–244

```
243 Пустое тело функции.
```

<a id="sym-1681713"></a>

## boost::leaf::detail::dynamic_allocator::capturing_exception_node::capturing_exception_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 248 · function

```
boost::leaf::detail::dynamic_allocator::capturing_exception_node::capturing_exception_node(capture_list::node ** & last,std::exception_ptr && ex)
```

AST · строки 248–254

```
248 Инициализирует — : capturing_node(last), ex_(std::move(ex))
252 Вызывает BOOST_LEAF_ASSERT(last == &next_)
253 Вызывает BOOST_LEAF_ASSERT(ex_)
```

<a id="sym-1681714"></a>

## boost::leaf::detail::dynamic_allocator::dynamic_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 262 · function

```
boost::leaf::detail::dynamic_allocator::dynamic_allocator()
```

AST · строки 262–267

```
262 Инициализирует — : capture_list(nullptr), last_(&first_)
266 Вызывает BOOST_LEAF_ASSERT(first_ == nullptr)
```

<a id="sym-1681715"></a>

## boost::leaf::detail::dynamic_allocator::dynamic_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 269 · function

```
boost::leaf::detail::dynamic_allocator::dynamic_allocator(dynamic_allocator && other)
```

AST · строки 269–277

```
269 Инициализирует — : capture_list(std::move(other)), last_(other.last_ == &other.first_? &first_ : other.last_)
273 Вызывает BOOST_LEAF_ASSERT(last_ != nullptr)
274 Вызывает BOOST_LEAF_ASSERT(*last_ == nullptr)
275 Вызывает BOOST_LEAF_ASSERT(other.first_ == nullptr)
276 Записывает в other.last_ значение &other.first_
```

<a id="sym-1681716"></a>

## boost::leaf::detail::dynamic_allocator::dynamic_load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 280 · function

```
std::decay<E>::type & boost::leaf::detail::dynamic_allocator::dynamic_load(int err_id,E && e)
```

Границы Ctags · строки 280–289

```
282 Операция — using T = typename std::decay<E>::type;
283 Вызывает BOOST_LEAF_ASSERT(last_ != nullptr)
284 Вызывает BOOST_LEAF_ASSERT(*last_ == nullptr)
285 Вызывает BOOST_LEAF_ASSERT(tls::read_ptr<slot<T>>() == nullptr)
286 Объявляет — capturing_slot_node<T> * csn = new capturing_slot_node<T>(last_, err_id, std::forward<E>(e));
287 Вызывает csn->activate()
288 Возвращает csn->value(err_id)
```

<a id="sym-1681717"></a>

## boost::leaf::detail::dynamic_allocator::deactivate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 291 · function

```
void boost::leaf::detail::dynamic_allocator::deactivate() const
```

AST · строки 291–298

```
293 Вызывает for_each( []( capture_list::node const & n ) { static_cast<capturing_node const &>(n).deactivate(); } )
```

<a id="sym-1681718"></a>

## boost::leaf::detail::dynamic_allocator::deactivate::__anon31138cd10102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 295 · function

```
boost::leaf::detail::dynamic_allocator::deactivate::__anon31138cd10102( capture_list::node const & n )
```

Лямбда AST · строки 295–297

```
294 Захват лямбды — []
296 Вызывает static_cast<capturing_node const &>(n).deactivate()
```

<a id="sym-1681719"></a>

## boost::leaf::detail::dynamic_allocator::extract_capture_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 301 · function

```
LeafResult boost::leaf::detail::dynamic_allocator::extract_capture_list(int err_id)
```

AST · строки 301–311

```
303 Ветка препроцессора — #ifndef BOOST_LEAF_NO_EXCEPTIONS
304   Если ( std::exception_ptr ex = std::current_exception() )
305     Операция — (void) new capturing_exception_node(last_, std::move(ex))
307 Объявляет — detail::capture_list::node * const f = first_;
308 Записывает в first_ значение nullptr
309 Записывает в last_ значение &first_
310 Возвращает { err_id, capture_list(f) }
```

<a id="sym-1681720"></a>

## boost::leaf::detail::slot::deactivate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 318 · function

```
void boost::leaf::detail::slot::deactivate() const
```

AST · строки 318–323

```
320 Если ( dynamic_allocator const * c = this->has_value_any_key() )
321   Вызывает c->deactivate()
322 Вызывает tls::write_ptr<slot<dynamic_allocator>>(prev_)
```

<a id="sym-1681721"></a>

## boost::leaf::detail::slot::unload

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 326 · function

```
void boost::leaf::detail::slot::unload(int err_id)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_LEAF_ERROR_HPP_INCLUDED
#if BOOST_LEAF_CFG_CAPTURE
```

AST · строки 326–331

```
328 Вызывает BOOST_LEAF_ASSERT(err_id)
329 Если ( dynamic_allocator * da1 = this->has_value_any_key() )
330   Вызывает da1->unload(err_id)
```

<a id="sym-1681722"></a>

## boost::leaf::detail::dynamic_load_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 334 · function

```
void boost::leaf::detail::dynamic_load_(int err_id,E && e)
```

AST · строки 334–343

```
336 Если ( slot<dynamic_allocator> * sl = tls::read_ptr<slot<dynamic_allocator>>() )
338   Если ( dynamic_allocator * c = sl->has_value_any_key() )
339     Вызывает c->dynamic_load(err_id, std::forward<E>(e))
340   Иначе
341     Вызывает sl->load(err_id).dynamic_load(err_id, std::forward<E>(e))
```

<a id="sym-1681723"></a>

## boost::leaf::detail::dynamic_accumulate_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 346 · function

```
void boost::leaf::detail::dynamic_accumulate_(int err_id,F && f)
```

AST · строки 346–355

```
348 Если ( slot<dynamic_allocator> * sl = tls::read_ptr<slot<dynamic_allocator>>() )
350   Если ( dynamic_allocator * c = sl->has_value(err_id) )
351     Операция — (void) std::forward<F>(f)(c->dynamic_load(err_id, E{}))
352   Иначе
353     Операция — (void) std::forward<F>(f)(sl->load(err_id).dynamic_load(err_id, E{}))
```

<a id="sym-1681724"></a>

## boost::leaf::detail::dynamic_load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 358 · function

```
void boost::leaf::detail::dynamic_load(int err_id,E && e)
```

AST с фрагментами · строки 358–376

```
360 Если ( OnError )
362   Ветка препроцессора — #ifndef BOOST_LEAF_NO_EXCEPTIONS
363     Защищённый блок — try
365       Операция — #endif
366       Вызывает dynamic_load_(err_id, std::forward<E>(e))
367       Ветка препроцессора — #ifndef BOOST_LEAF_NO_EXCEPTIONS
369       Обработчик исключения — catch(...)
374 Иначе
375   Вызывает dynamic_load_(err_id, std::forward<E>(e))
```

<a id="sym-1681725"></a>

## boost::leaf::detail::dynamic_load_accumulate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 379 · function

```
void boost::leaf::detail::dynamic_load_accumulate(int err_id,F && f)
```

AST с фрагментами · строки 379–397

```
381 Если ( OnError )
383   Ветка препроцессора — #ifndef BOOST_LEAF_NO_EXCEPTIONS
384     Защищённый блок — try
386       Операция — #endif
387       Вызывает dynamic_accumulate_<E>(err_id, std::forward<F>(f))
388       Ветка препроцессора — #ifndef BOOST_LEAF_NO_EXCEPTIONS
390       Обработчик исключения — catch(...)
395 Иначе
396   Вызывает dynamic_accumulate_<E>(err_id, std::forward<F>(f))
```

<a id="sym-1681726"></a>

## boost::leaf::detail::slot::unload

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 412 · function

```
void boost::leaf::detail::slot::unload(int err_id)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_LEAF_ERROR_HPP_INCLUDED
```

AST · строки 412–426

```
414 Вызывает BOOST_LEAF_ASSERT(err_id)
415 Если ( this->key() != err_id )
416   Завершает вызов без значения
417 Если ( impl * p = tls::read_ptr<slot<E>>() )
419   Если ( !p->has_value(err_id) )
420     Записывает в *p значение std::move(*this)
422 Ветка препроцессора — #if BOOST_LEAF_CFG_CAPTURE
423   Объявляет — else dynamic_load<false>(err_id, std::move(*this).value(err_id));
```

<a id="sym-1681727"></a>

## boost::leaf::detail::load_slot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 429 · function

```
BOOST_LEAF_CONSTEXPR int boost::leaf::detail::load_slot(int err_id,E && e)
```

AST · строки 429–445

```
431 Операция — using T = typename std::decay<E>::type;
432 Операция — static_assert(!std::is_pointer<E>::value, "Error objects of pointer types are not allowed");
433 Операция — static_assert(!std::is_same<T, error_id>::value, "Error objects of type error_id are not allowed");
434 Вызывает BOOST_LEAF_ASSERT((err_id&3) == 1)
435 Если ( slot<T> * p = tls::read_ptr<slot<T>>() )
437   Если ( !OnError || !p->has_value(err_id) )
438     Операция — (void) p->load(err_id, std::forward<E>(e))
440 Ветка препроцессора — #if BOOST_LEAF_CFG_CAPTURE
441   Объявляет — else dynamic_load<OnError>(err_id, std::forward<E>(e));
444 Возвращает 0
```

<a id="sym-1681728"></a>

## boost::leaf::detail::load_slot_deferred

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 448 · function

```
BOOST_LEAF_CONSTEXPR int boost::leaf::detail::load_slot_deferred(int err_id,F && f)
```

AST · строки 448–465

```
450 Операция — using E = typename function_traits<F>::return_type;
451 Операция — using T = typename std::decay<E>::type;
452 Операция — static_assert(!std::is_pointer<E>::value, "Error objects of pointer types are not allowed");
453 Операция — static_assert(!std::is_same<T, error_id>::value, "Error objects of type error_id are not allowed");
454 Вызывает BOOST_LEAF_ASSERT((err_id&3) == 1)
455 Если ( slot<T> * p = tls::read_ptr<slot<T>>() )
457   Если ( !OnError || !p->has_value(err_id) )
458     Операция — (void) p->load(err_id, std::forward<F>(f)())
460 Ветка препроцессора — #if BOOST_LEAF_CFG_CAPTURE
461   Объявляет — else dynamic_load<OnError>(err_id, std::forward<F>(f)());
464 Возвращает 0
```

<a id="sym-1681729"></a>

## boost::leaf::detail::load_slot_accumulate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 468 · function

```
BOOST_LEAF_CONSTEXPR int boost::leaf::detail::load_slot_accumulate(int err_id,F && f)
```

AST · строки 468–486

```
470 Операция — static_assert(function_traits<F>::arity == 1, "Lambdas passed to accumulate must take a single e-type argument by reference");
471 Операция — using E = typename std::decay<fn_arg_type<F,0>>::type;
472 Операция — static_assert(!std::is_pointer<E>::value, "Error objects of pointer types are not allowed");
473 Вызывает BOOST_LEAF_ASSERT((err_id&3) == 1)
474 Если ( auto sl = tls::read_ptr<slot<E>>() )
476   Если ( auto v = sl->has_value(err_id) )
477     Операция — (void) std::forward<F>(f)(*v)
478   Иначе
479     Операция — (void) std::forward<F>(f)(sl->load(err_id,E()))
481 Ветка препроцессора — #if BOOST_LEAF_CFG_CAPTURE
482   Объявляет — else dynamic_load_accumulate<OnError, E>(err_id, std::forward<F>(f));
485 Возвращает 0
```

<a id="sym-1681730"></a>

## boost::leaf::detail::load_item::load_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 502 · function

```
BOOST_LEAF_CONSTEXPR int boost::leaf::detail::load_item::load_(int err_id,E && e)
```

AST · строки 502–505

```
504 Возвращает load_slot<false>(err_id, std::forward<E>(e))
```

<a id="sym-1681731"></a>

## boost::leaf::detail::load_item::load_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 511 · function

```
BOOST_LEAF_CONSTEXPR int boost::leaf::detail::load_item::load_(int err_id,F && f)
```

AST · строки 511–514

```
513 Возвращает load_slot_deferred<false>(err_id, std::forward<F>(f))
```

<a id="sym-1681732"></a>

## boost::leaf::detail::load_item::load_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 520 · function

```
BOOST_LEAF_CONSTEXPR int boost::leaf::detail::load_item::load_(int err_id,F && f)
```

AST · строки 520–523

```
522 Возвращает load_slot_accumulate<false>(err_id, std::forward<F>(f))
```

<a id="sym-1681733"></a>

## boost::leaf::detail::id_factory::generate_next_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 538 · function

```
BOOST_LEAF_CONSTEXPR unsigned boost::leaf::detail::id_factory::generate_next_id()
```

AST · строки 538–543

```
540 Объявляет — auto id = (counter+=4);
541 Вызывает BOOST_LEAF_ASSERT((id&3) == 1)
542 Возвращает id
```

<a id="sym-1681734"></a>

## boost::leaf::detail::current_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 549 · function

```
int boost::leaf::detail::current_id()
```

AST · строки 549–554

```
551 Объявляет — unsigned id = tls::read_uint<tls_tag_id_factory_current_id>();
552 Вызывает BOOST_LEAF_ASSERT(id == 0 || (id&3) == 1)
553 Возвращает int(id)
```

<a id="sym-1681735"></a>

## boost::leaf::detail::new_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 556 · function

```
int boost::leaf::detail::new_id()
```

AST · строки 556–561

```
558 Объявляет — unsigned id = id_factory<>::generate_next_id();
559 Вызывает tls::write_uint<tls_tag_id_factory_current_id>(id)
560 Возвращает int(id)
```

<a id="sym-1681736"></a>

## boost::leaf::detail::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 570 · function

```
T boost::leaf::detail::operator +(inject_loc loc,T && x)
```

AST · строки 570–574

```
572 Вызывает x.load_source_location_(loc.file, loc.line, loc.fn)
573 Возвращает std::move(x)
```

<a id="sym-1681737"></a>

## boost::leaf::detail::leaf_error_category::equivalent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 584 · function

```
bool boost::leaf::detail::leaf_error_category::equivalent(int,std::error_condition const &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 584–584

```
584 Возвращает false
```

<a id="sym-1681738"></a>

## boost::leaf::detail::leaf_error_category::equivalent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 585 · function

```
bool boost::leaf::detail::leaf_error_category::equivalent(std::error_code const &,int) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 585–585

```
585 Возвращает false
```

<a id="sym-1681739"></a>

## boost::leaf::detail::leaf_error_category::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 586 · function

```
char const * boost::leaf::detail::leaf_error_category::name() const
```

AST · строки 586–586

```
586 Возвращает "LEAF error"
```

<a id="sym-1681740"></a>

## boost::leaf::detail::leaf_error_category::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 587 · function

```
std::string boost::leaf::detail::leaf_error_category::message(int) const
```

Возвращает результат name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 587–587

```
587 Возвращает name()
```

<a id="sym-1681741"></a>

## boost::leaf::detail::leaf_error_category::~leaf_error_category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 589 · function

```
boost::leaf::detail::leaf_error_category::~leaf_error_category()
```

AST · строки 589–589

```
589 Пустое тело функции.
```

<a id="sym-1681742"></a>

## boost::leaf::detail::import_error_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 601 · function

```
int boost::leaf::detail::import_error_code(std::error_code const & ec)
```

AST · строки 601–620

```
603 Если ( int err_id = ec.value() )
605   Объявляет — std::error_category const & cat = get_leaf_error_category<>::cat;
606   Если ( &ec.category() == &cat )
608     Вызывает BOOST_LEAF_ASSERT((err_id&3) == 1)
609     Возвращает (err_id&~3)|1
611   Иначе
613     Записывает в err_id значение new_id()
614     Операция — (void) load_slot<false>(err_id, ec)
615     Возвращает (err_id&~3)|1
618 Иначе
619   Возвращает 0
```

<a id="sym-1681743"></a>

## boost::leaf::is_error_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 623 · function

```
bool boost::leaf::is_error_id(std::error_code const & ec)
```

AST · строки 623–628

```
625 Объявляет — bool res = (&ec.category() == &detail::get_leaf_error_category<>::cat);
626 Вызывает BOOST_LEAF_ASSERT(!res || !ec.value() || ((ec.value()&3) == 1))
627 Возвращает res
```

<a id="sym-1681744"></a>

## boost::leaf::detail::make_error_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 636 · prototype

```
BOOST_LEAF_CONSTEXPR error_id boost::leaf::detail::make_error_id(int)
```

[Разбор связанной реализации](symbols-1682.md#sym-1681760)

<a id="sym-1681745"></a>

## boost::leaf::error_id::error_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 645 · function

```
BOOST_LEAF_CONSTEXPR boost::leaf::error_id::error_id(int value)
```

Границы Ctags · строки 645–649

```
648 Вызывает BOOST_LEAF_ASSERT(value_ == 0 || ((value_&3) == 1))
```

<a id="sym-1681746"></a>

## boost::leaf::error_id::error_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 653 · function

```
BOOST_LEAF_CONSTEXPR boost::leaf::error_id::error_id()
```

Границы Ctags · строки 653–656

```
655 Пустое тело функции.
```

<a id="sym-1681747"></a>

## boost::leaf::error_id::error_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 659 · function

```
boost::leaf::error_id::error_id(std::error_code const & ec)
```

AST · строки 659–663

```
659 Инициализирует — : value_(detail::import_error_code(std::error_code(ec)))
662 Вызывает BOOST_LEAF_ASSERT(!value_ || ((value_&3) == 1))
```

<a id="sym-1681748"></a>

## boost::leaf::error_id::error_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 666 · function

```
boost::leaf::error_id::error_id(Enum e,typename std::enable_if<std::is_error_code_enum<Enum>::value,int>::type=0)
```

AST · строки 666–669

```
666 Инициализирует — : value_(detail::import_error_code(e))
668 Пустое тело функции.
```

<a id="sym-1681749"></a>

## boost::leaf::error_id::operator T

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 672 · function

```
boost::leaf::error_id::operator T() const
```

Возвращает результат std::error_code с аргументами value_, detail::get_leaf_error_category<>::cat. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 672–675

```
674 Возвращает std::error_code(value_, detail::get_leaf_error_category<>::cat)
```

<a id="sym-1681750"></a>

## boost::leaf::error_id::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 678 · function

```
BOOST_LEAF_CONSTEXPR error_id boost::leaf::error_id::load() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 678–681

```
680 Возвращает *this
```

<a id="sym-1681751"></a>

## boost::leaf::error_id::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 684 · function

```
BOOST_LEAF_CONSTEXPR error_id boost::leaf::error_id::load(Item && item) const
```

AST · строки 684–692

```
686 Если (int err_id = value())
688   Объявляет — int const unused[] = { 42, detail::load_item<Item>::load_(err_id, std::forward<Item>(item)) };
689   Операция — (void)unused
691 Возвращает *this
```

<a id="sym-1681752"></a>

## boost::leaf::error_id::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 695 · function

```
BOOST_LEAF_CONSTEXPR error_id boost::leaf::error_id::load(Item &&...item) const
```

AST · строки 695–703

```
697 Если ( int err_id = value() )
699   Объявляет — int const unused[] = { 42, detail::load_item<Item>::load_(err_id, std::forward<Item>(item))... };
700   Операция — (void) unused
702 Возвращает *this
```

<a id="sym-1681753"></a>

## boost::leaf::error_id::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 705 · function

```
BOOST_LEAF_CONSTEXPR int boost::leaf::error_id::value() const
```

AST · строки 705–709

```
707 Вызывает BOOST_LEAF_ASSERT(value_ == 0 || ((value_&3) == 1))
708 Возвращает value_
```

<a id="sym-1681754"></a>

## boost::leaf::error_id::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 711 · function

```
BOOST_LEAF_CONSTEXPR boost::leaf::error_id::operator bool() const
```

Результат определяет оператор != для левого операнда value_ и правого операнда 0.

Границы Ctags · строки 711–714

```
713 Возвращает value_ != 0
```

<a id="sym-1681755"></a>

## boost::leaf::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 716 · function

```
BOOST_LEAF_CONSTEXPR bool boost::leaf::operator ==(error_id a,error_id b)
```

Результат определяет оператор == для левого операнда a.value_ и правого операнда b.value_.

AST · строки 716–719

```
718 Возвращает a.value_ == b.value_
```

<a id="sym-1681756"></a>

## boost::leaf::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 721 · function

```
BOOST_LEAF_CONSTEXPR bool boost::leaf::operator !=(error_id a,error_id b)
```

AST · строки 721–724

```
723 Возвращает !(a == b)
```

<a id="sym-1681757"></a>

## boost::leaf::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 726 · function

```
BOOST_LEAF_CONSTEXPR bool boost::leaf::operator <(error_id a,error_id b)
```

Результат определяет оператор < для левого операнда a.value_ и правого операнда b.value_.

AST · строки 726–729

```
728 Возвращает a.value_ < b.value_
```

<a id="sym-1681758"></a>

## boost::leaf::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 732 · function

```
std::ostream & boost::leaf::operator <<(std::basic_ostream<CharT,Traits> & os,error_id x)
```

Границы Ctags · строки 732–735

```
734 Возвращает os << (x.value_ / 4)
```

<a id="sym-1681759"></a>

## boost::leaf::error_id::load_source_location_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 737 · function

```
BOOST_LEAF_CONSTEXPR void boost::leaf::error_id::load_source_location_(char const * file,int line,char const * function) const
```

AST · строки 737–744

```
739 Вызывает BOOST_LEAF_ASSERT(file&&*file)
740 Вызывает BOOST_LEAF_ASSERT(line>0)
741 Вызывает BOOST_LEAF_ASSERT(function&&*function)
742 Вызывает BOOST_LEAF_ASSERT(value_)
743 Операция — (void) load(e_source_location {file,line,function})
```

<a id="sym-1681760"></a>

## boost::leaf::detail::make_error_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 749 · function

```
BOOST_LEAF_CONSTEXPR error_id boost::leaf::detail::make_error_id(int err_id)
```

AST · строки 749–753

```
751 Вызывает BOOST_LEAF_ASSERT(err_id == 0 || (err_id&3) == 1)
752 Возвращает error_id((err_id&~3)|1)
```

<a id="sym-1681761"></a>

## boost::leaf::new_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 756 · function

```
error_id boost::leaf::new_error()
```

AST · строки 756–759

```
758 Возвращает detail::make_error_id(detail::new_id())
```

<a id="sym-1681762"></a>

## boost::leaf::new_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 762 · function

```
error_id boost::leaf::new_error(Item &&...item)
```

AST · строки 762–765

```
764 Возвращает detail::make_error_id(detail::new_id()).load(std::forward<Item>(item)...)
```

<a id="sym-1681763"></a>

## boost::leaf::current_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/error.hpp, строка 767 · function

```
error_id boost::leaf::current_error()
```

AST · строки 767–770

```
769 Возвращает detail::make_error_id(detail::current_id())
```

<a id="sym-1681764"></a>

## boost::throw_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/exception.hpp, строка 17 · prototype

```
void boost::throw_exception(std::exception const &)
```

[Разбор связанной реализации](symbols-1756.md#sym-1755319)

<a id="sym-1681765"></a>

## boost::leaf::detail::throw_exception_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/exception.hpp, строка 25 · function

```
void boost::leaf::detail::throw_exception_impl(T && e)
```

AST · строки 25–28

```
27 Вызывает ::boost::throw_exception(std::move(e))
```

<a id="sym-1681766"></a>

## boost::leaf::detail::throw_exception_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/exception.hpp, строка 40 · function

```
void boost::leaf::detail::throw_exception_impl(T && e)
```

AST · строки 40–43

```
42 Выбрасывает исключение — throw std::move(e);
```

<a id="sym-1681767"></a>

## boost::leaf::detail::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/exception.hpp, строка 65 · function

```
void boost::leaf::detail::operator +(throw_with_loc loc,Ex && ex)
```

AST · строки 65–69

```
67 Вызывает ex.load_source_location_(loc.file, loc.line, loc.fn)
68 Вызывает ::boost::leaf::detail::throw_exception_impl(std::move(ex))
```

<a id="sym-1681768"></a>

## boost::leaf::detail::enforce_std_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/exception.hpp, строка 77 · function

```
void boost::leaf::detail::enforce_std_exception(std::exception const &)
```

AST · строки 77–77

```
77 Пустое тело функции.
```

<a id="sym-1681769"></a>

## boost::leaf::detail::exception::is_current_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/exception.hpp, строка 87 · function

```
bool boost::leaf::detail::exception::is_current_exception() const
```

AST · строки 87–90

```
89 Возвращает tls::read_uint<detail::tls_tag_id_factory_current_id>() == unsigned(error_id::value())
```

<a id="sym-1681770"></a>

## boost::leaf::detail::exception::get_error_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/exception.hpp, строка 92 · function

```
error_id boost::leaf::detail::exception::get_error_id() const
```

AST · строки 92–96

```
94 Записывает в clear_current_error_ значение false
95 Возвращает *this
```

<a id="sym-1681771"></a>

## boost::leaf::detail::exception::print_type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/exception.hpp, строка 99 · function

```
void boost::leaf::detail::exception::print_type_name(std::ostream & os) const
```

AST · строки 99–102

```
101 Вызывает detail::demangle_and_print(os, typeid(Ex).name())
```

<a id="sym-1681772"></a>

## boost::leaf::detail::exception::exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/exception.hpp, строка 107 · function

```
boost::leaf::detail::exception::exception(exception const & other)
```

AST · строки 107–114

```
107 Инициализирует — : Ex(other), exception_base(other), error_id(other), clear_current_error_(other.clear_current_error_)
113 Записывает в other.clear_current_error_ значение false
```

<a id="sym-1681773"></a>

## boost::leaf::detail::exception::exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/exception.hpp, строка 116 · function

```
boost::leaf::detail::exception::exception(exception && other)
```

AST · строки 116–123

```
116 Инициализирует — : Ex(std::move(other)), exception_base(std::move(other)), error_id(std::move(other)), clear_current_error_(std::move(other.clear_current_error_))
122 Записывает в other.clear_current_error_ значение false
```

<a id="sym-1681774"></a>

## boost::leaf::detail::exception::exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/exception.hpp, строка 125 · function

```
boost::leaf::detail::exception::exception(error_id id,Ex const & ex)
```

AST · строки 125–131

```
125 Инициализирует — : Ex(ex), error_id(id), clear_current_error_(true)
130 Вызывает enforce_std_exception(*this)
```

<a id="sym-1681775"></a>

## boost::leaf::detail::exception::exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/exception.hpp, строка 133 · function

```
boost::leaf::detail::exception::exception(error_id id,Ex && ex)
```

AST · строки 133–139

```
133 Инициализирует — : Ex(std::move(ex)), error_id(id), clear_current_error_(true)
138 Вызывает enforce_std_exception(*this)
```

<a id="sym-1681776"></a>

## boost::leaf::detail::exception::exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/exception.hpp, строка 141 · function

```
boost::leaf::detail::exception::exception(error_id id)
```

AST · строки 141–146

```
141 Инициализирует — : error_id(id), clear_current_error_(true)
145 Вызывает enforce_std_exception(*this)
```

<a id="sym-1681777"></a>

## boost::leaf::detail::exception::~exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/exception.hpp, строка 148 · function

```
boost::leaf::detail::exception::~exception()
```

AST · строки 148–152

```
150 Если ( clear_current_error_ && is_current_exception() )
151   Вызывает tls::write_uint<detail::tls_tag_id_factory_current_id>(0)
```

<a id="sym-1681778"></a>

## boost::leaf::detail::make_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/exception.hpp, строка 170 · function

```
boost::leaf::detail::make_exception(error_id err,Ex && ex,E &&...e)
```

AST · строки 170–174

```
172 Операция — static_assert(!at_least_one_derives_from_std_exception<E...>::value, "Error objects passed to leaf::exception may not derive from std::exception");
173 Возвращает exception<typename std::remove_reference<Ex>::type>( err.load(std::forward<E>(e)...), std::forward<Ex>(ex) )
```

<a id="sym-1681779"></a>

## boost::leaf::detail::make_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/exception.hpp, строка 179 · function

```
boost::leaf::detail::make_exception(error_id err,E1 && car,E &&...cdr)
```

AST · строки 179–183

```
181 Операция — static_assert(!at_least_one_derives_from_std_exception<E...>::value, "Error objects passed to leaf::exception may not derive from std::exception");
182 Возвращает exception<std::exception>( err.load(std::forward<E1>(car), std::forward<E>(cdr)...) )
```

<a id="sym-1681780"></a>

## boost::leaf::detail::make_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/exception.hpp, строка 185 · function

```
exception<std::exception> boost::leaf::detail::make_exception(error_id err)
```

AST · строки 185–188

```
187 Возвращает exception<std::exception>(err)
```

<a id="sym-1681781"></a>

## boost::leaf::detail::make_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/exception.hpp, строка 193 · function

```
boost::leaf::detail::make_exception(Ex && ex,E &&...e)
```

AST · строки 193–197

```
195 Операция — static_assert(!at_least_one_derives_from_std_exception<E...>::value, "Error objects passed to leaf::exception may not derive from std::exception");
196 Возвращает exception<typename std::remove_reference<Ex>::type>( new_error().load(std::forward<E>(e)...), std::forward<Ex>(ex) )
```

<a id="sym-1681782"></a>

## boost::leaf::detail::make_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/exception.hpp, строка 202 · function

```
boost::leaf::detail::make_exception(E1 && car,E &&...cdr)
```

AST · строки 202–206

```
204 Операция — static_assert(!at_least_one_derives_from_std_exception<E...>::value, "Error objects passed to leaf::exception may not derive from std::exception");
205 Возвращает exception<std::exception>( new_error().load(std::forward<E1>(car), std::forward<E>(cdr)...) )
```

<a id="sym-1681783"></a>

## boost::leaf::detail::make_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/exception.hpp, строка 208 · function

```
exception<std::exception> boost::leaf::detail::make_exception()
```

AST · строки 208–211

```
210 Возвращает exception<std::exception>(leaf::new_error())
```

<a id="sym-1681784"></a>

## boost::leaf::throw_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/exception.hpp, строка 215 · function

```
void boost::leaf::throw_exception(E &&...e)
```

AST · строки 215–222

```
221 Вызывает detail::throw_exception_impl(detail::make_exception(std::forward<E>(e)...))
```

<a id="sym-1681785"></a>

## boost::leaf::detail::catch_exceptions_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/exception.hpp, строка 233 · function

```
error_id boost::leaf::detail::catch_exceptions_helper(std::exception const &,leaf_detail_mp11::mp_list<>)
```

AST · строки 233–236

```
235 Возвращает leaf::new_error(std::current_exception())
```

<a id="sym-1681786"></a>

## boost::leaf::detail::catch_exceptions_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/exception.hpp, строка 239 · function

```
error_id boost::leaf::detail::catch_exceptions_helper(std::exception const & ex,leaf_detail_mp11::mp_list<Ex1,Ex...>)
```

AST · строки 239–245

```
241 Если ( Ex1 const * p = dynamic_cast<Ex1 const *>(&ex) )
242   Возвращает catch_exceptions_helper(ex, leaf_detail_mp11::mp_list<Ex...>{ }).load(*p)
243 Иначе
244   Возвращает catch_exceptions_helper(ex, leaf_detail_mp11::mp_list<Ex...>{ })
```

<a id="sym-1681787"></a>

## boost::leaf::exception_to_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/exception.hpp, строка 266 · function

```
detail::deduce_exception_to_result_return_type<detail::fn_return_type<F>> boost::leaf::exception_to_result(F && f)
```

AST · строки 266–280

```
268 Защищённый блок — try
270   Возвращает std::forward<F>(f)()
272   Обработчик исключения — catch( std::exception const & ex )
274     Возвращает detail::catch_exceptions_helper(ex, leaf_detail_mp11::mp_list<Ex...>())
276   Обработчик исключения — catch(...)
278     Возвращает leaf::new_error(std::current_exception())
```

<a id="sym-1681788"></a>

## boost::leaf::detail::unpack_error_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/handle_errors.hpp, строка 23 · function

```
error_id boost::leaf::detail::unpack_error_id(std::exception const & ex)
```

AST · строки 23–30

```
25 Если ( detail::exception_base const * eb = dynamic_cast<detail::exception_base const *>(&ex) )
26   Возвращает eb->get_error_id()
27 Если ( error_id const * err_id = dynamic_cast<error_id const *>(&ex) )
28   Возвращает *err_id
29 Возвращает current_error()
```

<a id="sym-1681789"></a>

## boost::leaf::error_info::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/handle_errors.hpp, строка 39 · prototype

```
error_info & boost::leaf::error_info::operator =(error_info const &)
```

Явное объявление · строки 39–39

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1681790"></a>

## boost::leaf::error_info::error_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/handle_errors.hpp, строка 49 · prototype

```
boost::leaf::error_info::error_info(error_info const &)
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1681791"></a>

## boost::leaf::error_info::error_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/handle_errors.hpp, строка 53 · function

```
BOOST_LEAF_CONSTEXPR boost::leaf::error_info::error_info(error_id id,std::exception * ex,e_source_location const * loc)
```

Границы Ctags · строки 53–61

```
60 Операция — (void) ex
```

<a id="sym-1681792"></a>

## boost::leaf::error_info::error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/handle_errors.hpp, строка 63 · function

```
BOOST_LEAF_CONSTEXPR error_id boost::leaf::error_info::error() const
```

AST · строки 63–66

```
65 Возвращает err_id_
```

<a id="sym-1681793"></a>

## boost::leaf::error_info::exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/handle_errors.hpp, строка 68 · function

```
BOOST_LEAF_CONSTEXPR std::exception * boost::leaf::error_info::exception() const
```

AST · строки 68–75

```
70 Ветка препроцессора — #ifdef BOOST_LEAF_NO_EXCEPTIONS
71   Возвращает nullptr
72   Ветка препроцессора — #else
73     Возвращает ex_
```

<a id="sym-1681794"></a>

## boost::leaf::error_info::source_location

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/handle_errors.hpp, строка 77 · function

```
BOOST_LEAF_CONSTEXPR e_source_location const * boost::leaf::error_info::source_location() const
```

AST · строки 77–80

```
79 Возвращает loc_
```

<a id="sym-1681795"></a>

## boost::leaf::error_info::print_error_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/handle_errors.hpp, строка 83 · function

```
void boost::leaf::error_info::print_error_info(std::basic_ostream<CharT,Traits> & os) const
```

AST с фрагментами · строки 83–101

```
85 Операция — os << "Error with serial #" << err_id_
86 Если ( loc_ )
87   Операция — os << " reported at " << *loc_
88 Ветка препроцессора — #ifndef BOOST_LEAF_NO_EXCEPTIONS
89   Если ( ex_ )
91     Операция — os << "\nCaught:"
91     Операция — BOOST_LEAF_CFG_DIAGNOSTICS_FIRST_DELIMITER
92     Ветка препроцессора — #if BOOST_LEAF_CFG_DIAGNOSTICS
93       Если ( auto eb = dynamic_cast<detail::exception_base const *>(ex_) )
94         Вызывает eb->print_type_name(os)
95       Фрагмент с неоднозначным синтаксисом — else
97     Вызывает detail::demangle_and_print(os, typeid(*ex_).name())
98     Операция — os << ": \"" << ex_->what() << '"'
```

<a id="sym-1681796"></a>

## boost::leaf::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/handle_errors.hpp, строка 104 · function

```
std::ostream & boost::leaf::operator <<(std::basic_ostream<CharT,Traits> & os,error_info const & x)
```

Границы Ctags · строки 104–108

```
106 Вызывает x.print_error_info(os)
107 Возвращает os << '\n'
```

<a id="sym-1681797"></a>

## boost::leaf::detail::handler_argument_traits::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/handle_errors.hpp, строка 117 · function

```
BOOST_LEAF_CONSTEXPR error_info const & boost::leaf::detail::handler_argument_traits::get(Tup const &,error_info const & ei)
```

Границы Ctags · строки 117–120

```
119 Возвращает ei
```

<a id="sym-1681798"></a>

## boost::leaf::detail::peek_exception::peek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/handle_errors.hpp, строка 160 · function

```
BOOST_LEAF_CONSTEXPR std::exception const * boost::leaf::detail::peek_exception::peek(error_info const & ei)
```

Возвращает результат ei.exception без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–163

```
162 Возвращает ei.exception()
```

<a id="sym-1681799"></a>

## boost::leaf::detail::peek_exception::peek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/handle_errors.hpp, строка 169 · function

```
BOOST_LEAF_CONSTEXPR std::exception * boost::leaf::detail::peek_exception::peek(error_info const & ei)
```

Возвращает результат ei.exception без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–172

```
171 Возвращает ei.exception()
```

<a id="sym-1681800"></a>

## boost::leaf::detail::peek_exception::peek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/handle_errors.hpp, строка 179 · function

```
std::error_code const * boost::leaf::detail::peek_exception::peek(error_info const & ei)
```

AST · строки 179–188

```
181 Объявляет — auto const ex = ei.exception();
182 Если ( std::system_error * se = dynamic_cast<std::system_error *>(ex) )
183   Возвращает &se->code()
184 Иначе
184   Если ( std::error_code * ec = dynamic_cast<std::error_code *>(ex) )
185     Возвращает ec
186   Иначе
187     Возвращает nullptr
```

<a id="sym-1681801"></a>

## boost::leaf::detail::peek_exception::peek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/handle_errors.hpp, строка 194 · function

```
std::error_code * boost::leaf::detail::peek_exception::peek(error_info const & ei)
```

AST · строки 194–203

```
196 Объявляет — auto const ex = ei.exception();
197 Если ( std::system_error * se = dynamic_cast<std::system_error *>(ex) )
198   Возвращает const_cast<std::error_code *>(&se->code())
199 Иначе
199   Если ( std::error_code * ec = dynamic_cast<std::error_code *>(ex) )
200     Возвращает ec
201   Иначе
202     Возвращает nullptr
```

<a id="sym-1681802"></a>

## boost::leaf::detail::peek_exception::peek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/handle_errors.hpp, строка 210 · function

```
E * boost::leaf::detail::peek_exception::peek(error_info const & ei)
```

AST · строки 210–213

```
212 Возвращает dynamic_cast<E *>(ei.exception())
```

<a id="sym-1681803"></a>

## boost::leaf::detail::peek_exception::peek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/handle_errors.hpp, строка 219 · function

```
BOOST_LEAF_CONSTEXPR E * boost::leaf::detail::peek_exception::peek(error_info const &)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 219–222

```
221 Возвращает nullptr
```

<a id="sym-1681804"></a>

## boost::leaf::detail::peek_tuple::peek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/handle_errors.hpp, строка 234 · function

```
BOOST_LEAF_CONSTEXPR E const * boost::leaf::detail::peek_tuple::peek(SlotsTuple const &,error_id const &)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 234–237

```
236 Возвращает nullptr
```

<a id="sym-1681805"></a>

## boost::leaf::detail::peek_tuple::peek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/handle_errors.hpp, строка 240 · function

```
BOOST_LEAF_CONSTEXPR E * boost::leaf::detail::peek_tuple::peek(SlotsTuple &,error_id const &)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 240–243

```
242 Возвращает nullptr
```

<a id="sym-1681806"></a>

## boost::leaf::detail::peek_tuple::peek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/handle_errors.hpp, строка 250 · function

```
BOOST_LEAF_CONSTEXPR E const * boost::leaf::detail::peek_tuple::peek(SlotsTuple const & tup,error_id const & err)
```

AST · строки 250–253

```
252 Возвращает std::get<tuple_type_index<slot<E>,SlotsTuple>::value>(tup).has_value(err.value())
```

<a id="sym-1681807"></a>

## boost::leaf::detail::peek_tuple::peek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/handle_errors.hpp, строка 256 · function

```
BOOST_LEAF_CONSTEXPR E * boost::leaf::detail::peek_tuple::peek(SlotsTuple & tup,error_id const & err)
```

AST · строки 256–259

```
258 Возвращает std::get<tuple_type_index<slot<E>,SlotsTuple>::value>(tup).has_value(err.value())
```

<a id="sym-1681808"></a>

## boost::leaf::detail::peek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/handle_errors.hpp, строка 265 · function

```
BOOST_LEAF_CONSTEXPR E const * boost::leaf::detail::peek(SlotsTuple const & tup,error_info const & ei)
```

AST с фрагментами · строки 265–277

```
267 Если ( error_id err = ei.error() )
269   Если ( E const * e = peek_tuple<E>::peek(tup, err) )
270     Возвращает e
271   Ветка препроцессора — #ifndef BOOST_LEAF_NO_EXCEPTIONS
272     Объявляет — else return peek_exception<E const>::peek(ei);
276 Возвращает nullptr
```

<a id="sym-1681809"></a>

## boost::leaf::detail::peek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/handle_errors.hpp, строка 282 · function

```
BOOST_LEAF_CONSTEXPR E * boost::leaf::detail::peek(SlotsTuple & tup,error_info const & ei)
```

AST с фрагментами · строки 282–294

```
284 Если ( error_id err = ei.error() )
286   Если ( E * e = peek_tuple<E>::peek(tup, err) )
287     Возвращает e
288   Ветка препроцессора — #ifndef BOOST_LEAF_NO_EXCEPTIONS
289     Объявляет — else return peek_exception<E>::peek(ei);
293 Возвращает nullptr
```

<a id="sym-1681810"></a>

## boost::leaf::detail::handler_argument_traits_defaults::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/handle_errors.hpp, строка 306 · function

```
BOOST_LEAF_CONSTEXPR typename handler_argument_traits_defaults<A,false>::error_type const * boost::leaf::detail::handler_argument_traits_defaults::check(Tup const & tup,error_info const & ei)
```

AST · строки 306–309

```
308 Возвращает peek<typename std::decay<A>::type>(tup, ei)
```

<a id="sym-1681811"></a>

## boost::leaf::detail::handler_argument_traits_defaults::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/handle_errors.hpp, строка 316 · function

```
BOOST_LEAF_CONSTEXPR typename handler_argument_traits_defaults<A,false>::error_type * boost::leaf::detail::handler_argument_traits_defaults::check(Tup & tup,error_info const & ei)
```

AST · строки 316–319

```
318 Возвращает peek<typename std::decay<A>::type>(tup, ei)
```

<a id="sym-1681812"></a>

## boost::leaf::detail::handler_argument_traits::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/handle_errors.hpp, строка 325 · function

```
BOOST_LEAF_CONSTEXPR std::exception const * boost::leaf::detail::handler_argument_traits::check(Tup const &,error_info const & ei)
```

Возвращает результат ei.exception без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 325–328

```
327 Возвращает ei.exception()
```

<a id="sym-1681813"></a>

## boost::leaf::detail::check_arguments::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/handle_errors.hpp, строка 336 · function

```
BOOST_LEAF_CONSTEXPR bool boost::leaf::detail::check_arguments::check(Tup const &,error_info const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 336–339

```
338 Возвращает true
```

<a id="sym-1681814"></a>

## boost::leaf::detail::check_arguments::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/handle_errors.hpp, строка 345 · function

```
BOOST_LEAF_CONSTEXPR bool boost::leaf::detail::check_arguments::check(Tup & tup,error_info const & ei)
```

AST · строки 345–348

```
347 Возвращает handler_argument_traits<Car>::check(tup, ei) && check_arguments<Tup, Cdr...>::check(tup, ei)
```

<a id="sym-1681815"></a>

## boost::leaf::detail::check_handler_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/handle_errors.hpp, строка 378 · function

```
BOOST_LEAF_CONSTEXPR bool boost::leaf::detail::check_handler_(Tup & tup,error_info const & ei,leaf_detail_mp11::mp_list<A...>)
```

AST · строки 378–381

```
380 Возвращает check_arguments<Tup, A...>::check(tup, ei)
```

<a id="sym-1681816"></a>

## boost::leaf::detail::handler_caller::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/handle_errors.hpp, строка 387 · function

```
BOOST_LEAF_CONSTEXPR R boost::leaf::detail::handler_caller::call(Tup & tup,error_info const & ei,F && f,leaf_detail_mp11::mp_list<A...>)
```

AST · строки 387–390

```
389 Возвращает std::forward<F>(f)( handler_argument_traits<A>::get(tup, ei)... )
```

<a id="sym-1681817"></a>

## boost::leaf::detail::handler_caller::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/handle_errors.hpp, строка 399 · function

```
BOOST_LEAF_CONSTEXPR R boost::leaf::detail::handler_caller::call(Tup & tup,error_info const & ei,F && f,leaf_detail_mp11::mp_list<A...>)
```

AST · строки 399–403

```
401 Вызывает std::forward<F>(f)( handler_argument_traits<A>::get(tup, ei)... )
402 Возвращает { }
```

<a id="sym-1681818"></a>

## boost::leaf::detail::handle_error_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/handle_errors.hpp, строка 418 · function

```
BOOST_LEAF_CONSTEXPR typename std::enable_if<!is_tuple<typename std::decay<H>::type>::value,R>::type boost::leaf::detail::handle_error_(Tup & tup,error_info const & ei,H && h)
```

AST · строки 418–422

```
420 Операция — static_assert( handler_matches_any_error<fn_mp_args<H>>::value, "The last handler passed to handle_all must match any error." );
421 Возвращает handler_caller<R, H>::call( tup, ei, std::forward<H>(h), fn_mp_args<H>{ } )
```

<a id="sym-1681819"></a>

## boost::leaf::detail::handle_error_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/handle_errors.hpp, строка 427 · function

```
BOOST_LEAF_CONSTEXPR typename std::enable_if<!is_tuple<typename std::decay<Car>::type>::value,R>::type boost::leaf::detail::handle_error_(Tup & tup,error_info const & ei,Car && car,Cdr &&...cdr)
```

AST · строки 427–433

```
429 Если ( handler_matches_any_error<fn_mp_args<Car>>::value || check_handler_( tup, ei, fn_mp_args<Car>{ } ) )
430   Возвращает handler_caller<R, Car>::call( tup, ei, std::forward<Car>(car), fn_mp_args<Car>{ } )
431 Иначе
432   Возвращает handle_error_<R>( tup, ei, std::forward<Cdr>(cdr)...)
```

<a id="sym-1681820"></a>

## boost::leaf::detail::handle_error_tuple_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/handle_errors.hpp, строка 438 · function

```
BOOST_LEAF_CONSTEXPR R boost::leaf::detail::handle_error_tuple_(Tup & tup,error_info const & ei,leaf_detail_mp11::index_sequence<I...>,HTup && htup)
```

AST · строки 438–441

```
440 Возвращает handle_error_<R>(tup, ei, std::get<I>(std::forward<HTup>(htup))...)
```

<a id="sym-1681821"></a>

## boost::leaf::detail::handle_error_tuple_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/handle_errors.hpp, строка 446 · function

```
BOOST_LEAF_CONSTEXPR R boost::leaf::detail::handle_error_tuple_(Tup & tup,error_info const & ei,leaf_detail_mp11::index_sequence<I...>,HTup && htup,Cdr &&...cdr)
```

AST · строки 446–449

```
448 Возвращает handle_error_<R>(tup, ei, std::get<I>(std::forward<HTup>(htup))..., std::forward<Cdr>(cdr)...)
```

<a id="sym-1681822"></a>

## boost::leaf::detail::handle_error_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/handle_errors.hpp, строка 454 · function

```
BOOST_LEAF_CONSTEXPR typename std::enable_if<is_tuple<typename std::decay<H>::type>::value,R>::type boost::leaf::detail::handle_error_(Tup & tup,error_info const & ei,H && h)
```

AST · строки 454–461

```
456 Возвращает handle_error_tuple_<R>( tup, ei, leaf_detail_mp11::make_index_sequence<std::tuple_size<typename std::decay<H>::type>::value>(), std::forward<H>(h))
```

<a id="sym-1681823"></a>

## boost::leaf::detail::handle_error_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/handle_errors.hpp, строка 466 · function

```
BOOST_LEAF_CONSTEXPR typename std::enable_if<is_tuple<typename std::decay<Car>::type>::value,R>::type boost::leaf::detail::handle_error_(Tup & tup,error_info const & ei,Car && car,Cdr &&...cdr)
```

AST · строки 466–474

```
468 Возвращает handle_error_tuple_<R>( tup, ei, leaf_detail_mp11::make_index_sequence<std::tuple_size<typename std::decay<Car>::type>::value>(), std::forward<Car>(car), std::forward<Cdr>(cdr)...)
```

<a id="sym-1681824"></a>

## boost::leaf::context::handle_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/handle_errors.hpp, строка 484 · function

```
BOOST_LEAF_CONSTEXPR BOOST_LEAF_ALWAYS_INLINE R boost::leaf::context::handle_error(error_id id,H &&...h) const
```

AST · строки 484–488

```
486 Вызывает BOOST_LEAF_ASSERT(!is_active())
487 Возвращает detail::handle_error_<R>(tup(), error_info(id, nullptr, this->get<e_source_location>(id)), std::forward<H>(h)...)
```

<a id="sym-1681825"></a>

## boost::leaf::context::handle_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/handle_errors.hpp, строка 495 · function

```
BOOST_LEAF_CONSTEXPR BOOST_LEAF_ALWAYS_INLINE R boost::leaf::context::handle_error(error_id id,H &&...h)
```

AST · строки 495–499

```
497 Вызывает BOOST_LEAF_ASSERT(!is_active())
498 Возвращает detail::handle_error_<R>(tup(), error_info(id, nullptr, this->get<e_source_location>(id)), std::forward<H>(h)...)
```

<a id="sym-1681826"></a>

## boost::leaf::detail::unload_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/handle_errors.hpp, строка 506 · function

```
void boost::leaf::detail::unload_result(result<T> * r)
```

AST · строки 506–509

```
508 Операция — (void) r->unload()
```

<a id="sym-1681827"></a>

## boost::leaf::detail::unload_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/handle_errors.hpp, строка 511 · function

```
void boost::leaf::detail::unload_result(void *)
```

AST · строки 511–513

```
512 Пустое тело функции.
```

<a id="sym-1681828"></a>

## boost::leaf::try_handle_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/handle_errors.hpp, строка 523 · function

```
BOOST_LEAF_CONSTEXPR typename std::decay<decltype(std::declval<TryBlock> ()().value ()) >::type boost::leaf::try_handle_all(TryBlock && try_block,H &&...h)
```

AST · строки 523–538

```
525 Операция — static_assert(is_result_type<decltype(std::declval<TryBlock>()())>::value, "The return type of the try_block passed to a try_handle_all function must be registered with leaf::is_result_type");
526 Объявляет — context_type_from_handlers<H...> ctx;
527 Объявляет — auto active_context = activate_context(ctx);
528 Если ( auto r = std::forward<TryBlock>(try_block)() )
529   Возвращает std::move(r).value()
530 Иначе
532   Вызывает detail::unload_result(&r)
533   Объявляет — error_id id(r.error());
534   Вызывает ctx.deactivate()
535   Операция — using R = typename std::decay<decltype(std::declval<TryBlock>()().value())>::type;
536   Возвращает ctx.template handle_error<R>(std::move(id), std::forward<H>(h)...)
```

<a id="sym-1681829"></a>

## boost::leaf::try_handle_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/handle_errors.hpp, строка 543 · function

```
BOOST_LEAF_ATTRIBUTE_NODISCARD BOOST_LEAF_CONSTEXPR typename std::decay<decltype(std::declval<TryBlock> ()()) >::type boost::leaf::try_handle_some(TryBlock && try_block,H &&...h)
```

AST · строки 543–561

```
545 Операция — static_assert(is_result_type<decltype(std::declval<TryBlock>()())>::value, "The return type of the try_block passed to a try_handle_some function must be registered with leaf::is_result_type");
546 Объявляет — context_type_from_handlers<H...> ctx;
547 Объявляет — auto active_context = activate_context(ctx);
548 Если ( auto r = std::forward<TryBlock>(try_block)() )
549   Возвращает r
550 Иначе
552   Вызывает detail::unload_result(&r)
553   Объявляет — error_id id(r.error());
554   Вызывает ctx.deactivate()
555   Операция — using R = typename std::decay<decltype(std::declval<TryBlock>()())>::type;
556   Объявляет — auto rr = ctx.template handle_error<R>(std::move(id), std::forward<H>(h)..., [&r]()->R { return std::move(r); });
557   Если ( !rr )
558     Вызывает ctx.unload(error_id(rr.error()))
559   Возвращает rr
```

<a id="sym-1681830"></a>

## boost::leaf::try_handle_some::__anone7e81c4f0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/handle_errors.hpp, строка 556 · function

```
R boost::leaf::try_handle_some::__anone7e81c4f0102()
```

Лямбда AST · строки 556–556

```
556 Захват лямбды — [&r]
556 Возвращает std::move(r)
```

<a id="sym-1681831"></a>

## boost::leaf::try_catch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/handle_errors.hpp, строка 566 · function

```
BOOST_LEAF_CONSTEXPR decltype(std::declval<TryBlock> ()()) boost::leaf::try_catch(TryBlock && try_block,H &&...)
```

AST · строки 566–571

```
568 Операция — static_assert(sizeof(context_type_from_handlers<H...>) > 0, "When exceptions are disabled, try_catch can't fail and has no use for the handlers, but this ensures that the supplied H... types are compatible.");
570 Возвращает std::forward<TryBlock>(try_block)()
```

<a id="sym-1681832"></a>

## boost::leaf::detail::try_catch_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/handle_errors.hpp, строка 579 · function

```
decltype(std::declval<TryBlock> ()()) boost::leaf::detail::try_catch_(Ctx & ctx,TryBlock && try_block,H &&...h)
```

AST · строки 579–612

```
581 Объявляет — using namespace detail;
582 Вызывает BOOST_LEAF_ASSERT(ctx.is_active())
583 Операция — using R = decltype(std::declval<TryBlock>()());
584 Защищённый блок — try
586   Объявляет — auto r = std::forward<TryBlock>(try_block)();
587   Вызывает unload_result(&r)
588   Возвращает r
590   Обработчик исключения — catch( std::exception & ex )
592     Вызывает ctx.deactivate()
593     Объявляет — error_id id = detail::unpack_error_id(ex);
594     Возвращает handle_error_<R>(ctx.tup(), error_info(id, &ex, ctx.template get<e_source_location>(id)), std::forward<H>(h)..., [&]() -> R { ctx.unload(id); throw; } )
601   Обработчик исключения — catch(...)
603     Вызывает ctx.deactivate()
604     Объявляет — error_id id = current_error();
605     Возвращает handle_error_<R>(ctx.tup(), error_info(id, nullptr, ctx.template get<e_source_location>(id)), std::forward<H>(h)..., [&]() -> R { ctx.unload(id); throw; } )
```

<a id="sym-1681833"></a>

## boost::leaf::detail::try_catch_::__anone7e81c4f0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/handle_errors.hpp, строка 596 · function

```
R boost::leaf::detail::try_catch_::__anone7e81c4f0202()
```

Лямбда AST · строки 596–599

```
595 Захват лямбды — [&]
597 Вызывает ctx.unload(id)
598 Выбрасывает исключение — throw;
```

<a id="sym-1681834"></a>

## boost::leaf::detail::try_catch_::__anone7e81c4f0302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/handle_errors.hpp, строка 607 · function

```
R boost::leaf::detail::try_catch_::__anone7e81c4f0302()
```

Лямбда AST · строки 607–610

```
606 Захват лямбды — [&]
608 Вызывает ctx.unload(id)
609 Выбрасывает исключение — throw;
```

<a id="sym-1681835"></a>

## boost::leaf::try_handle_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/handle_errors.hpp, строка 618 · function

```
std::decay<decltype(std::declval<TryBlock> ()().value ()) >::type boost::leaf::try_handle_all(TryBlock && try_block,H &&...h)
```

AST · строки 618–634

```
620 Операция — static_assert(is_result_type<decltype(std::declval<TryBlock>()())>::value, "The return type of the try_block passed to try_handle_all must be registered with leaf::is_result_type");
621 Объявляет — context_type_from_handlers<H...> ctx;
622 Объявляет — auto active_context = activate_context(ctx);
623 Если ( auto r = detail::try_catch_(ctx, std::forward<TryBlock>(try_block), std::forward<H>(h)...) )
624   Возвращает std::move(r).value()
625 Иначе
627   Вызывает BOOST_LEAF_ASSERT(ctx.is_active())
628   Вызывает detail::unload_result(&r)
629   Объявляет — error_id id(r.error());
630   Вызывает ctx.deactivate()
631   Операция — using R = typename std::decay<decltype(std::declval<TryBlock>()().value())>::type;
632   Возвращает ctx.template handle_error<R>(std::move(id), std::forward<H>(h)...)
```

<a id="sym-1681836"></a>

## boost::leaf::try_handle_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/handle_errors.hpp, строка 639 · function

```
BOOST_LEAF_ATTRIBUTE_NODISCARD typename std::decay<decltype(std::declval<TryBlock> ()()) >::type boost::leaf::try_handle_some(TryBlock && try_block,H &&...h)
```

AST · строки 639–666

```
641 Операция — static_assert(is_result_type<decltype(std::declval<TryBlock>()())>::value, "The return type of the try_block passed to try_handle_some must be registered with leaf::is_result_type");
642 Объявляет — context_type_from_handlers<H...> ctx;
643 Объявляет — auto active_context = activate_context(ctx);
644 Если ( auto r = detail::try_catch_(ctx, std::forward<TryBlock>(try_block), std::forward<H>(h)...) )
645   Возвращает r
646 Иначе
646   Если ( ctx.is_active() )
648     Вызывает detail::unload_result(&r)
649     Объявляет — error_id id(r.error());
650     Вызывает ctx.deactivate()
651     Операция — using R = typename std::decay<decltype(std::declval<TryBlock>()())>::type;
652     Объявляет — auto rr = ctx.template handle_error<R>(std::move(id), std::forward<H>(h)..., [&r]()->R { return std::move(r); });
657     Если ( !rr )
658       Вызывает ctx.unload(error_id(rr.error()))
659     Возвращает rr
661   Иначе
663     Вызывает ctx.unload(error_id(r.error()))
664     Возвращает r
```

<a id="sym-1681837"></a>

## boost::leaf::try_handle_some::__anone7e81c4f0402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/handle_errors.hpp, строка 654 · function

```
R boost::leaf::try_handle_some::__anone7e81c4f0402()
```

Лямбда AST · строки 654–656

```
653 Захват лямбды — [&r]
655 Возвращает std::move(r)
```

<a id="sym-1681838"></a>

## boost::leaf::try_catch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/handle_errors.hpp, строка 671 · function

```
decltype(std::declval<TryBlock> ()()) boost::leaf::try_catch(TryBlock && try_block,H &&...h)
```

AST · строки 671–702

```
673 Объявляет — context_type_from_handlers<H...> ctx;
674 Объявляет — auto active_context = activate_context(ctx);
675 Операция — using R = decltype(std::declval<TryBlock>()());
676 Защищённый блок — try
678   Возвращает std::forward<TryBlock>(try_block)()
680   Обработчик исключения — catch( std::exception & ex )
682     Вызывает ctx.deactivate()
683     Объявляет — error_id id = detail::unpack_error_id(ex);
684     Возвращает detail::handle_error_<R>(ctx.tup(), error_info(id, &ex, ctx.template get<e_source_location>(id)), std::forward<H>(h)..., [&]() -> R { ctx.unload(id); throw; } )
691   Обработчик исключения — catch(...)
693     Вызывает ctx.deactivate()
694     Объявляет — error_id id = current_error();
695     Возвращает detail::handle_error_<R>(ctx.tup(), error_info(id, nullptr, ctx.template get<e_source_location>(id)), std::forward<H>(h)..., [&]() -> R { ctx.unload(id); throw; } )
```

<a id="sym-1681839"></a>

## boost::leaf::try_catch::__anone7e81c4f0502

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/handle_errors.hpp, строка 686 · function

```
R boost::leaf::try_catch::__anone7e81c4f0502()
```

Лямбда AST · строки 686–689

```
685 Захват лямбды — [&]
687 Вызывает ctx.unload(id)
688 Выбрасывает исключение — throw;
```

<a id="sym-1681840"></a>

## boost::leaf::try_catch::__anone7e81c4f0602

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/handle_errors.hpp, строка 697 · function

```
R boost::leaf::try_catch::__anone7e81c4f0602()
```

Лямбда AST · строки 697–700

```
696 Захват лямбды — [&]
698 Вызывает ctx.unload(id)
699 Выбрасывает исключение — throw;
```

<a id="sym-1681841"></a>

## boost::leaf::detail::try_capture_all_dispatch_non_void::try_capture_all_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/handle_errors.hpp, строка 719 · function

```
leaf_result boost::leaf::detail::try_capture_all_dispatch_non_void::try_capture_all_(TryBlock && try_block)
```

AST с фрагментами · строки 719–753

```
721 Объявляет — detail::slot<detail::dynamic_allocator> sl;
722 Вызывает sl.activate()
723 Ветка препроцессора — #ifndef BOOST_LEAF_NO_EXCEPTIONS
724   Фрагмент с неоднозначным синтаксисом — try
727 Если ( leaf_result r = std::forward<TryBlock>(try_block)() )
729   Вызывает sl.deactivate()
730   Возвращает r
732 Иначе
734   Вызывает sl.deactivate()
735   Объявляет — int const err_id = error_id(r.error()).value();
736   Возвращает leaf_result(sl.value_or_default(err_id).template extract_capture_list<leaf_result>(err_id))
739 Ветка препроцессора — #ifndef BOOST_LEAF_NO_EXCEPTIONS
740   Вложенное определение — catch( std::exception & ex )
746   Вложенное определение — catch(...)
```

<a id="sym-1681842"></a>

## boost::leaf::detail::try_capture_all_dispatch::try_capture_all_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/handle_errors.hpp, строка 780 · function

```
leaf_result boost::leaf::detail::try_capture_all_dispatch::try_capture_all_(TryBlock && try_block)
```

AST с фрагментами · строки 780–805

```
782 Объявляет — detail::slot<detail::dynamic_allocator> sl;
783 Вызывает sl.activate()
784 Ветка препроцессора — #ifndef BOOST_LEAF_NO_EXCEPTIONS
785   Фрагмент с неоднозначным синтаксисом — try
788 Вызывает std::forward<TryBlock>(try_block)()
789 Возвращает {}
791 Ветка препроцессора — #ifndef BOOST_LEAF_NO_EXCEPTIONS
792   Вложенное определение — catch( std::exception & ex )
798   Вложенное определение — catch(...)
```

<a id="sym-1681843"></a>

## boost::leaf::try_capture_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/handle_errors.hpp, строка 812 · function

```
detail::try_capture_all_dispatch<decltype(std::declval<TryBlock> ()()) >::leaf_result boost::leaf::try_capture_all(TryBlock && try_block)
```

AST · строки 812–815

```
814 Возвращает detail::try_capture_all_dispatch<decltype(std::declval<TryBlock>()())>::try_capture_all_(std::forward<TryBlock>(try_block))
```

<a id="sym-1681844"></a>

## boost::leaf::detail::get_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/handle_errors.hpp, строка 840 · function

```
BOOST_LEAF_CONSTEXPR Ex * boost::leaf::detail::get_exception(error_info const & ei)
```

AST · строки 840–843

```
842 Возвращает dynamic_cast<Ex *>(ei.exception())
```

<a id="sym-1681845"></a>

## boost::leaf::detail::handler_argument_traits::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/handle_errors.hpp, строка 858 · function

```
BOOST_LEAF_CONSTEXPR T * boost::leaf::detail::handler_argument_traits::check(Tup &,error_info const & ei)
```

AST · строки 858–865

```
860 Операция — using boost_exception = dependent_type_t<T, boost::exception>;
861 Если ( auto * be = get_exception<boost_exception>(ei) )
862   Возвращает exception_detail::get_info<boost::error_info<Tag, T>>::get(*be)
863 Иначе
864   Возвращает nullptr
```

<a id="sym-1681846"></a>

## boost::leaf::detail::handler_argument_traits::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/handle_errors.hpp, строка 868 · function

```
BOOST_LEAF_CONSTEXPR boost::error_info<Tag,T> boost::leaf::detail::handler_argument_traits::get(Tup const & tup,error_info const & ei)
```

Границы Ctags · строки 868–871

```
870 Возвращает boost::error_info<Tag, T>(*check(tup, ei))
```

<a id="sym-1681847"></a>

## boost::leaf::error_monitor::error_monitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/on_error.hpp, строка 22 · function

```
boost::leaf::error_monitor::error_monitor()
```

Границы Ctags · строки 22–28

```
27 Пустое тело функции.
```

<a id="sym-1681848"></a>

## boost::leaf::error_monitor::check_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/on_error.hpp, строка 30 · function

```
int boost::leaf::error_monitor::check_id() const
```

AST с фрагментами · строки 30–47

```
32 Объявляет — int err_id = detail::current_id();
33 Если ( err_id != err_id_ )
34   Возвращает err_id
35 Иначе
37   Ветка препроцессора — #ifndef BOOST_LEAF_NO_EXCEPTIONS
38     Ветка препроцессора — # if BOOST_LEAF_STD_UNCAUGHT_EXCEPTIONS
39       Если ( std::uncaught_exceptions() > uncaught_exceptions_ )
41         Если ( std::uncaught_exception() )
41           Операция — 
43     Возвращает detail::new_id()
45   Возвращает 0
```

<a id="sym-1681849"></a>

## boost::leaf::error_monitor::get_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/on_error.hpp, строка 49 · function

```
int boost::leaf::error_monitor::get_id() const
```

AST · строки 49–56

```
51 Объявляет — int err_id = detail::current_id();
52 Если ( err_id != err_id_ )
53   Возвращает err_id
54 Иначе
55   Возвращает detail::new_id()
```

<a id="sym-1681850"></a>

## boost::leaf::error_monitor::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/on_error.hpp, строка 58 · function

```
error_id boost::leaf::error_monitor::check() const
```

AST · строки 58–61

```
60 Возвращает detail::make_error_id(check_id())
```

<a id="sym-1681851"></a>

## boost::leaf::error_monitor::assigned_error_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/on_error.hpp, строка 63 · function

```
error_id boost::leaf::error_monitor::assigned_error_id() const
```

AST · строки 63–66

```
65 Возвращает detail::make_error_id(get_id())
```

<a id="sym-1681852"></a>

## boost::leaf::detail::tuple_for_each_preload::trigger

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/on_error.hpp, строка 76 · function

```
BOOST_LEAF_CONSTEXPR void boost::leaf::detail::tuple_for_each_preload::trigger(Tup & tup,int err_id)
```

AST · строки 76–81

```
78 Вызывает BOOST_LEAF_ASSERT((err_id&3) == 1)
79 Вызывает tuple_for_each_preload<I-1,Tup>::trigger(tup,err_id)
80 Вызывает std::get<I-1>(tup).trigger(err_id)
```

<a id="sym-1681853"></a>

## boost::leaf::detail::tuple_for_each_preload::trigger

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/on_error.hpp, строка 87 · function

```
BOOST_LEAF_CONSTEXPR void boost::leaf::detail::tuple_for_each_preload::trigger(Tup const &,int)
```

AST · строки 87–87

```
87 Пустое тело функции.
```

<a id="sym-1681854"></a>

## boost::leaf::detail::preloaded_item::preloaded_item

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/on_error.hpp, строка 98 · function

```
BOOST_LEAF_CONSTEXPR boost::leaf::detail::preloaded_item::preloaded_item(E && e)
```

Границы Ctags · строки 98–101

```
100 Пустое тело функции.
```

<a id="sym-1681855"></a>

## boost::leaf::detail::preloaded_item::trigger

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/on_error.hpp, строка 103 · function

```
BOOST_LEAF_CONSTEXPR void boost::leaf::detail::preloaded_item::trigger(int err_id)
```

AST · строки 103–106

```
105 Операция — (void) load_slot<true>(err_id, std::move(e_))
```

<a id="sym-1681856"></a>

## boost::leaf::detail::deferred_item::deferred_item

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/on_error.hpp, строка 116 · function

```
BOOST_LEAF_CONSTEXPR boost::leaf::detail::deferred_item::deferred_item(F && f)
```

Границы Ctags · строки 116–119

```
118 Пустое тело функции.
```

<a id="sym-1681857"></a>

## boost::leaf::detail::deferred_item::trigger

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/on_error.hpp, строка 121 · function

```
BOOST_LEAF_CONSTEXPR void boost::leaf::detail::deferred_item::trigger(int err_id)
```

AST · строки 121–124

```
123 Операция — (void) load_slot_deferred<true>(err_id, f_)
```

<a id="sym-1681858"></a>

## boost::leaf::detail::deferred_item::deferred_item

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/on_error.hpp, строка 134 · function

```
BOOST_LEAF_CONSTEXPR boost::leaf::detail::deferred_item::deferred_item(F && f)
```

Границы Ctags · строки 134–137

```
136 Пустое тело функции.
```

<a id="sym-1681859"></a>

## boost::leaf::detail::deferred_item::trigger

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/on_error.hpp, строка 139 · function

```
BOOST_LEAF_CONSTEXPR void boost::leaf::detail::deferred_item::trigger(int)
```

Передаёт управление f_ без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 139–142

```
141 Вызывает f_()
```

<a id="sym-1681860"></a>

## boost::leaf::detail::accumulating_item::accumulating_item

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/on_error.hpp, строка 155 · function

```
BOOST_LEAF_CONSTEXPR boost::leaf::detail::accumulating_item::accumulating_item(F && f)
```

Границы Ctags · строки 155–158

```
157 Пустое тело функции.
```

<a id="sym-1681861"></a>

## boost::leaf::detail::accumulating_item::trigger

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/on_error.hpp, строка 160 · function

```
BOOST_LEAF_CONSTEXPR void boost::leaf::detail::accumulating_item::trigger(int err_id)
```

AST · строки 160–163

```
162 Вызывает load_slot_accumulate<true>(err_id, std::move(f_))
```

<a id="sym-1681862"></a>

## boost::leaf::detail::preloaded::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/on_error.hpp, строка 169 · prototype

```
preloaded & boost::leaf::detail::preloaded::operator =(preloaded const &)
```

Явное объявление · строки 169–169

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1681863"></a>

## boost::leaf::detail::preloaded::preloaded

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/on_error.hpp, строка 177 · function

```
BOOST_LEAF_CONSTEXPR boost::leaf::detail::preloaded::preloaded(Item &&...i)
```

Границы Ctags · строки 177–181

```
180 Пустое тело функции.
```

<a id="sym-1681864"></a>

## boost::leaf::detail::preloaded::preloaded

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/on_error.hpp, строка 183 · function

```
BOOST_LEAF_CONSTEXPR boost::leaf::detail::preloaded::preloaded(preloaded && x)
```

Выполняет присваивание x.moved_ из true. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 183–189

```
188 Записывает в x.moved_ значение true
```

<a id="sym-1681865"></a>

## boost::leaf::detail::preloaded::~preloaded

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/on_error.hpp, строка 191 · function

```
boost::leaf::detail::preloaded::~preloaded()
```

AST · строки 191–197

```
193 Если ( moved_ )
194   Завершает вызов без значения
195 Если ( auto id = id_.check_id() )
196   Вызывает tuple_for_each_preload<sizeof...(Item),decltype(p_)>::trigger(p_,id)
```

<a id="sym-1681866"></a>

## boost::leaf::on_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/on_error.hpp, строка 225 · function

```
BOOST_LEAF_ATTRIBUTE_NODISCARD BOOST_LEAF_CONSTEXPR detail::preloaded<typename detail::deduce_item_type<Item>::type...> boost::leaf::on_error(Item &&...i)
```

AST · строки 225–228

```
227 Возвращает detail::preloaded<typename detail::deduce_item_type<Item>::type...>(std::forward<Item>(i)...)
```

<a id="sym-1681867"></a>

## boost::leaf::detail::cmp_value_pack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/pred.hpp, строка 24 · function

```
BOOST_LEAF_CONSTEXPR BOOST_LEAF_ALWAYS_INLINE bool boost::leaf::detail::cmp_value_pack(MatchType const & e,bool (* P)(T)noexcept)
```

AST · строки 24–28

```
26 Вызывает BOOST_LEAF_ASSERT(P != nullptr)
27 Возвращает P(e)
```

<a id="sym-1681868"></a>

## boost::leaf::detail::cmp_value_pack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/pred.hpp, строка 31 · function

```
BOOST_LEAF_CONSTEXPR BOOST_LEAF_ALWAYS_INLINE bool boost::leaf::detail::cmp_value_pack(MatchType const & e,bool (* P)(T))
```

AST · строки 31–35

```
33 Вызывает BOOST_LEAF_ASSERT(P != nullptr)
34 Возвращает P(e)
```

<a id="sym-1681869"></a>

## boost::leaf::detail::cmp_value_pack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/pred.hpp, строка 39 · function

```
BOOST_LEAF_CONSTEXPR BOOST_LEAF_ALWAYS_INLINE bool boost::leaf::detail::cmp_value_pack(MatchType const & e,V v)
```

Результат определяет оператор == для левого операнда e и правого операнда v.

AST · строки 39–42

```
41 Возвращает e == v
```

<a id="sym-1681870"></a>

## boost::leaf::detail::cmp_value_pack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/pred.hpp, строка 45 · function

```
BOOST_LEAF_CONSTEXPR BOOST_LEAF_ALWAYS_INLINE bool boost::leaf::detail::cmp_value_pack(MatchType const & e,VCar car,VCdr...cdr)
```

AST · строки 45–48

```
47 Возвращает cmp_value_pack(e, car) || cmp_value_pack(e, cdr...)
```

<a id="sym-1681871"></a>

## boost::leaf::category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/pred.hpp, строка 68 · function

```
BOOST_LEAF_CONSTEXPR bool boost::leaf::category(std::error_code const & ec)
```

AST · строки 68–72

```
70 Операция — static_assert(std::is_error_code_enum<ErrorCodeEnum>::value, "leaf::category requires an error code enum");
71 Возвращает &ec.category() == &std::error_code(ErrorCodeEnum{}).category()
```

<a id="sym-1681872"></a>

## boost::leaf::match::evaluate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/pred.hpp, строка 108 · function

```
BOOST_LEAF_CONSTEXPR bool boost::leaf::match::evaluate(T && x)
```

AST · строки 108–111

```
110 Возвращает detail::cmp_value_pack(std::forward<T>(x), V1, V...)
```

<a id="sym-1681873"></a>

## boost::leaf::match::evaluate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/pred.hpp, строка 121 · function

```
BOOST_LEAF_CONSTEXPR bool boost::leaf::match::evaluate(std::error_code const & e)
```

Возвращает результат detail::cmp_value_pack с аргументами e, V1, V.... Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает detail::cmp_value_pack(e, V1, V...)
```

<a id="sym-1681874"></a>

## boost::leaf::match_value::evaluate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/pred.hpp, строка 164 · function

```
BOOST_LEAF_CONSTEXPR bool boost::leaf::match_value::evaluate(E const & e)
```

Возвращает результат detail::cmp_value_pack с аргументами e.value, V1, V.... Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–167

```
166 Возвращает detail::cmp_value_pack(e.value, V1, V...)
```

<a id="sym-1681875"></a>

## boost::leaf::match_value::evaluate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/pred.hpp, строка 177 · function

```
BOOST_LEAF_CONSTEXPR bool boost::leaf::match_value::evaluate(E const & e)
```

Возвращает результат detail::cmp_value_pack с аргументами e.value, V1, V.... Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–180

```
179 Возвращает detail::cmp_value_pack(e.value, V1, V...)
```

<a id="sym-1681876"></a>

## boost::leaf::match_member::evaluate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/pred.hpp, строка 201 · function

```
BOOST_LEAF_CONSTEXPR bool boost::leaf::match_member::evaluate(E const & e)
```

Возвращает результат detail::cmp_value_pack с аргументами e.*P, V1, V.... Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201–204

```
203 Возвращает detail::cmp_value_pack(e.*P, V1, V...)
```

<a id="sym-1681877"></a>

## boost::leaf::if_not::evaluate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/pred.hpp, строка 222 · function

```
BOOST_LEAF_CONSTEXPR bool boost::leaf::if_not::evaluate(E && e)
```

AST · строки 222–225

```
224 Возвращает !P::evaluate(std::forward<E>(e))
```

<a id="sym-1681878"></a>

## boost::leaf::detail::check_exception_pack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/pred.hpp, строка 241 · function

```
BOOST_LEAF_CONSTEXPR bool boost::leaf::detail::check_exception_pack(std::exception const & ex,Ex const *)
```

AST · строки 241–244

```
243 Возвращает dynamic_cast<Ex const *>(&ex) != nullptr
```

<a id="sym-1681879"></a>

## boost::leaf::detail::check_exception_pack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/pred.hpp, строка 247 · function

```
BOOST_LEAF_CONSTEXPR bool boost::leaf::detail::check_exception_pack(std::exception const & ex,Ex const *,ExRest const * ...ex_rest)
```

AST · строки 247–250

```
249 Возвращает dynamic_cast<Ex const *>(&ex) != nullptr || check_exception_pack(ex, ex_rest...)
```

<a id="sym-1681880"></a>

## boost::leaf::detail::check_exception_pack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/pred.hpp, строка 252 · function

```
BOOST_LEAF_CONSTEXPR bool boost::leaf::detail::check_exception_pack(std::exception const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 252–255

```
254 Возвращает true
```

<a id="sym-1681881"></a>

## boost::leaf::catch_::evaluate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/pred.hpp, строка 264 · function

```
BOOST_LEAF_CONSTEXPR bool boost::leaf::catch_::evaluate(std::exception const & ex)
```

AST · строки 264–267

```
266 Возвращает detail::check_exception_pack(ex, static_cast<Ex const *>(nullptr)...)
```

<a id="sym-1681882"></a>

## boost::leaf::catch_::evaluate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/pred.hpp, строка 276 · function

```
BOOST_LEAF_CONSTEXPR Ex const * boost::leaf::catch_::evaluate(std::exception const & ex)
```

AST · строки 276–279

```
278 Возвращает dynamic_cast<Ex const *>(&ex)
```

<a id="sym-1681883"></a>

## boost::leaf::catch_::catch_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/pred.hpp, строка 281 · function

```
boost::leaf::catch_::catch_(std::exception const & ex)
```

AST · строки 281–284

```
281 Инициализирует — : matched(*dynamic_cast<Ex const *>(&ex))
283 Пустое тело функции.
```

<a id="sym-1681884"></a>

## boost::leaf::bad_result::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 25 · function

```
char const * boost::leaf::bad_result::what() const
```

AST · строки 25–28

```
27 Возвращает "boost::leaf::bad_result"
```

<a id="sym-1681885"></a>

## boost::leaf::detail::result_value_printer::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 42 · function

```
void boost::leaf::detail::result_value_printer::print(std::basic_ostream<CharT,Traits> & s,T const & x)
```

AST · строки 42–45

```
44 Операция — (void) (s << x)
```

<a id="sym-1681886"></a>

## boost::leaf::detail::result_value_printer::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 52 · function

```
void boost::leaf::detail::result_value_printer::print(std::basic_ostream<CharT,Traits> & s,T const &)
```

AST · строки 52–55

```
54 Операция — (void) (s << "{not printable}")
```

<a id="sym-1681887"></a>

## boost::leaf::detail::print_result_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 59 · function

```
void boost::leaf::detail::print_result_value(std::basic_ostream<CharT,Traits> & s,T const & x)
```

AST · строки 59–62

```
61 Вызывает result_value_printer<T>::print(s, x)
```

<a id="sym-1681888"></a>

## boost::leaf::detail::stored::cptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 80 · function

```
value_no_ref_const * boost::leaf::detail::stored::cptr(type const & v)
```

Применяет унарный оператор & к v и возвращает результат.

AST · строки 80–83

```
82 Возвращает &v
```

<a id="sym-1681889"></a>

## boost::leaf::detail::stored::ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 85 · function

```
value_no_ref * boost::leaf::detail::stored::ptr(type & v)
```

Применяет унарный оператор & к v и возвращает результат.

AST · строки 85–88

```
87 Возвращает &v
```

<a id="sym-1681890"></a>

## boost::leaf::detail::stored::cptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 102 · function

```
value_no_ref_const * boost::leaf::detail::stored::cptr(type const & v)
```

AST · строки 102–105

```
104 Возвращает &v.get()
```

<a id="sym-1681891"></a>

## boost::leaf::detail::stored::ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 107 · function

```
value_no_ref * boost::leaf::detail::stored::ptr(type const & v)
```

AST · строки 107–110

```
109 Возвращает &v.get()
```

<a id="sym-1681892"></a>

## boost::leaf::detail::result_discriminant::result_discriminant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 127 · function

```
boost::leaf::detail::result_discriminant::result_discriminant(error_id id)
```

AST · строки 127–132

```
127 Инициализирует — : state_(id.value())
130 Вызывает BOOST_LEAF_ASSERT(state_ == 0 || (state_&3) == 1)
131 Вызывает BOOST_LEAF_ASSERT(kind() == err_id_zero || kind() == err_id)
```

<a id="sym-1681893"></a>

## boost::leaf::detail::result_discriminant::result_discriminant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 135 · function

```
boost::leaf::detail::result_discriminant::result_discriminant(int err_id,detail::capture_list const &)
```

AST · строки 135–140

```
135 Инициализирует — : state_((err_id&~3) | 2)
138 Вызывает BOOST_LEAF_ASSERT((err_id&3) == 1)
139 Вызывает BOOST_LEAF_ASSERT(kind() == err_id_capture_list)
```

<a id="sym-1681894"></a>

## boost::leaf::detail::result_discriminant::result_discriminant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 144 · function

```
boost::leaf::detail::result_discriminant::result_discriminant(kind_val)
```

AST · строки 144–149

```
144 Инициализирует — : state_(val)
147 Вызывает BOOST_LEAF_ASSERT((state_&3) == 3)
148 Вызывает BOOST_LEAF_ASSERT(kind() == val)
```

<a id="sym-1681895"></a>

## boost::leaf::detail::result_discriminant::kind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 151 · function

```
kind_t boost::leaf::detail::result_discriminant::kind() const
```

Возвращает результат kind_t с аргументами state_&3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–154

```
153 Возвращает kind_t(state_&3)
```

<a id="sym-1681896"></a>

## boost::leaf::detail::result_discriminant::get_error_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 156 · function

```
error_id boost::leaf::detail::result_discriminant::get_error_id() const
```

AST · строки 156–160

```
158 Вызывает BOOST_LEAF_ASSERT(kind() == err_id_zero || kind() == err_id || kind() == err_id_capture_list)
159 Возвращает make_error_id(int((state_&~3)|1))
```

<a id="sym-1681897"></a>

## boost::leaf::result::error_result::error_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 199 · prototype

```
boost::leaf::result::error_result::error_result(error_result &&)
```

Явное объявление · строки 199–199

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1681898"></a>

## boost::leaf::result::error_result::error_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 200 · prototype

```
boost::leaf::result::error_result::error_result(error_result const &)
```

Явное объявление · строки 200–200

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1681899"></a>

## boost::leaf::result::error_result::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 201 · prototype

```
error_result & boost::leaf::result::error_result::operator =(error_result const &)
```

Явное объявление · строки 201–201

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1681900"></a>

## boost::leaf::result::error_result::error_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 205 · function

```
boost::leaf::result::error_result::error_result(result & r)
```

AST · строки 205–208

```
205 Инициализирует — : r_(r)
207 Пустое тело функции.
```

<a id="sym-1681901"></a>

## boost::leaf::result::error_result::operator result<U>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 211 · function

```
boost::leaf::result::error_result::operator result<U>()
```

Границы Ctags · строки 211–229

```
213 Объявляет — result_discriminant const what = r_.what_;
214 Выбор ветви — switch(auto k = what.kind())
216   Ветка result_discriminant::val
217     Возвращает result<U>(error_id())
218   Ветка result_discriminant::err_id_capture_list
219   Ветка препроцессора — #if BOOST_LEAF_CFG_CAPTURE
220     Возвращает result<U>(what.get_error_id().value(), std::move(r_.cap_))
221     Ветка препроцессора — #else
222       Вызывает BOOST_LEAF_ASSERT(0)
224   Ветка default
225     Вызывает BOOST_LEAF_ASSERT(k == result_discriminant::err_id)
226   Ветка result_discriminant::err_id_zero
227     Возвращает result<U>(what.get_error_id())
```

<a id="sym-1681902"></a>

## boost::leaf::result::error_result::operator error_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 231 · function

```
boost::leaf::result::error_result::operator error_id() const
```

Границы Ctags · строки 231–237

```
233 Объявляет — result_discriminant const what = r_.what_;
234 Возвращает what.kind() == result_discriminant::val? error_id() : what.get_error_id()
```

<a id="sym-1681903"></a>

## boost::leaf::result::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 240 · function

```
void boost::leaf::result::destroy() const
```

AST · строки 240–258

```
242 Выбор ветви — switch(auto k = this->what_.kind())
244   Ветка default
245     Вызывает BOOST_LEAF_ASSERT(k == result_discriminant::err_id)
246   Ветка result_discriminant::err_id_zero
247     Выходит из ближайшего цикла или switch — break;
248   Ветка result_discriminant::err_id_capture_list
249   Ветка препроцессора — #if BOOST_LEAF_CFG_CAPTURE
250     Вызывает cap_.~capture_list()
251     Ветка препроцессора — #else
252       Вызывает BOOST_LEAF_ASSERT(0)
254   Выходит из ближайшего цикла или switch — break;
255   Ветка result_discriminant::val
256     Вызывает stored_.~stored_type()
```

<a id="sym-1681904"></a>

## boost::leaf::result::move_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 261 · function

```
result_discriminant boost::leaf::result::move_from(result<U> && x)
```

AST · строки 261–281

```
263 Объявляет — auto x_what = x.what_;
264 Выбор ветви — switch(auto k = x_what.kind())
266   Ветка default
267     Вызывает BOOST_LEAF_ASSERT(k == result_discriminant::err_id)
268   Ветка result_discriminant::err_id_zero
269     Выходит из ближайшего цикла или switch — break;
270   Ветка result_discriminant::err_id_capture_list
271   Ветка препроцессора — #if BOOST_LEAF_CFG_CAPTURE
272     Операция — (void) new(&cap_) capture_list(std::move(x.cap_))
273     Ветка препроцессора — #else
274       Вызывает BOOST_LEAF_ASSERT(0)
276   Выходит из ближайшего цикла или switch — break;
277   Ветка result_discriminant::val
278     Операция — (void) new(&stored_) stored_type(std::move(x.stored_))
280 Возвращает x_what
```

<a id="sym-1681905"></a>

## boost::leaf::result::get_error_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 283 · function

```
error_id boost::leaf::result::get_error_id() const
```

AST · строки 283–287

```
285 Вызывает BOOST_LEAF_ASSERT(what_.kind() != result_discriminant::val)
286 Возвращает what_.get_error_id()
```

<a id="sym-1681906"></a>

## boost::leaf::result::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 289 · function

```
stored_type const * boost::leaf::result::get() const
```

AST · строки 289–292

```
291 Возвращает has_value() ? &stored_ : nullptr
```

<a id="sym-1681907"></a>

## boost::leaf::result::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 294 · function

```
stored_type * boost::leaf::result::get()
```

AST · строки 294–297

```
296 Возвращает has_value() ? &stored_ : nullptr
```

<a id="sym-1681908"></a>

## boost::leaf::result::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 302 · function

```
boost::leaf::result::result(int err_id,detail::capture_list && cap)
```

AST · строки 302–306

```
302 Инициализирует — : cap_(std::move(cap)), what_(err_id, cap)
305 Пустое тело функции.
```

<a id="sym-1681909"></a>

## boost::leaf::result::enforce_value_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 309 · function

```
void boost::leaf::result::enforce_value_state() const
```

AST · строки 309–325

```
311 Выбор ветви — switch( what_.kind() )
313   Ветка result_discriminant::err_id_capture_list
314   Ветка препроцессора — #if BOOST_LEAF_CFG_CAPTURE
315     Вызывает cap_.unload(what_.get_error_id().value())
316     Ветка препроцессора — #else
317       Вызывает BOOST_LEAF_ASSERT(0)
319   Ветка result_discriminant::err_id_zero
320   Ветка result_discriminant::err_id
321     Вызывает throw_exception(get_error_id(), bad_result{})
322   Ветка result_discriminant::val
323     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1681910"></a>

## boost::leaf::result::move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 328 · function

```
void boost::leaf::result::move_assign(result<U> && x)
```

AST · строки 328–332

```
330 Вызывает destroy()
331 Записывает в what_ значение move_from(std::move(x))
```

<a id="sym-1681911"></a>

## boost::leaf::result::print_error_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 335 · function

```
void boost::leaf::result::print_error_result(std::basic_ostream<CharT,Traits> & os) const
```

AST · строки 335–351

```
337 Объявляет — result_discriminant const what = what_;
338 Вызывает BOOST_LEAF_ASSERT(what.kind() != result_discriminant::val)
339 Объявляет — error_id const err_id = what.get_error_id();
340 Операция — os << "Error serial #" << err_id
341 Если ( what.kind() == result_discriminant::err_id_capture_list )
343   Ветка препроцессора — #if BOOST_LEAF_CFG_CAPTURE
344     Объявляет — char const * prefix = "\nCaptured:";
345     Вызывает cap_.print(os, err_id, prefix)
346     Операция — os << "\n"
347     Ветка препроцессора — #else
348       Вызывает BOOST_LEAF_ASSERT(0)
```

<a id="sym-1681912"></a>

## boost::leaf::result::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 359 · function

```
boost::leaf::result::result(result && x)
```

AST · строки 359–362

```
359 Инициализирует — : what_(move_from(std::move(x)))
361 Пустое тело функции.
```

<a id="sym-1681913"></a>

## boost::leaf::result::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 365 · function

```
boost::leaf::result::result(result<U> && x)
```

AST · строки 365–368

```
365 Инициализирует — : what_(move_from(std::move(x)))
367 Пустое тело функции.
```

<a id="sym-1681914"></a>

## boost::leaf::result::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 370 · function

```
boost::leaf::result::result()
```

AST · строки 370–374

```
370 Инициализирует — : stored_(stored_type()), what_(result_discriminant::kind_val{})
373 Пустое тело функции.
```

<a id="sym-1681915"></a>

## boost::leaf::result::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 376 · function

```
boost::leaf::result::result(value_no_ref && v)
```

AST · строки 376–380

```
376 Инициализирует — : stored_(std::forward<value_no_ref>(v)), what_(result_discriminant::kind_val{})
379 Пустое тело функции.
```

<a id="sym-1681916"></a>

## boost::leaf::result::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 382 · function

```
boost::leaf::result::result(value_no_ref const & v)
```

AST · строки 382–386

```
382 Инициализирует — : stored_(v), what_(result_discriminant::kind_val{})
385 Пустое тело функции.
```

<a id="sym-1681917"></a>

## boost::leaf::result::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 389 · function

```
::type> boost::leaf::result::result(A &&...a)
```

AST · строки 389–393

```
389 Инициализирует — : stored_(std::forward<A>(a)...), what_(result_discriminant::kind_val{})
392 Пустое тело функции.
```

<a id="sym-1681918"></a>

## boost::leaf::result::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 395 · function

```
boost::leaf::result::result(error_id err)
```

AST · строки 395–398

```
395 Инициализирует — : what_(err)
397 Пустое тело функции.
```

<a id="sym-1681919"></a>

## boost::leaf::result::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 409 · function

```
boost::leaf::result::result(A && a)
```

AST · строки 409–413

```
409 Инициализирует — : stored_(std::forward<A>(a)), what_(result_discriminant::kind_val{})
412 Пустое тело функции.
```

<a id="sym-1681920"></a>

## boost::leaf::result::init_T_with_A

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 418 · prototype

```
int boost::leaf::result::init_T_with_A(T &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1681921"></a>

## boost::leaf::result::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 423 · function

```
boost::leaf::result::result(A && a,decltype(init_T_with_A (std::forward<A> (a))) * =nullptr)
```

AST · строки 423–427

```
423 Инициализирует — : stored_(std::forward<A>(a)), what_(result_discriminant::kind_val{})
426 Пустое тело функции.
```

<a id="sym-1681922"></a>

## boost::leaf::result::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 432 · function

```
boost::leaf::result::result(std::error_code const & ec)
```

AST · строки 432–435

```
432 Инициализирует — : what_(error_id(ec))
434 Пустое тело функции.
```

<a id="sym-1681923"></a>

## boost::leaf::result::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 438 · function

```
boost::leaf::result::result(Enum e)
```

AST · строки 438–441

```
438 Инициализирует — : what_(error_id(e))
440 Пустое тело функции.
```

<a id="sym-1681924"></a>

## boost::leaf::result::~result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 444 · function

```
boost::leaf::result::~result()
```

Передаёт управление destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 444–447

```
446 Вызывает destroy()
```

<a id="sym-1681925"></a>

## boost::leaf::result::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 451 · function

```
result & boost::leaf::result::operator =(result && x)
```

Границы Ctags · строки 451–455

```
453 Вызывает move_assign(std::move(x))
454 Возвращает *this
```

<a id="sym-1681926"></a>

## boost::leaf::result::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 458 · function

```
result & boost::leaf::result::operator =(result<U> && x)
```

Границы Ctags · строки 458–462

```
460 Вызывает move_assign(std::move(x))
461 Возвращает *this
```

<a id="sym-1681927"></a>

## boost::leaf::result::has_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 464 · function

```
bool boost::leaf::result::has_value() const
```

AST · строки 464–467

```
466 Возвращает what_.kind() == result_discriminant::val
```

<a id="sym-1681928"></a>

## boost::leaf::result::has_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 469 · function

```
bool boost::leaf::result::has_error() const
```

AST · строки 469–472

```
471 Возвращает !has_value()
```

<a id="sym-1681929"></a>

## boost::leaf::result::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 474 · function

```
boost::leaf::result::operator bool() const
```

Возвращает результат has_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 474–477

```
476 Возвращает has_value()
```

<a id="sym-1681930"></a>

## boost::leaf::result::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 481 · function

```
value_cref boost::leaf::result::value() const
```

AST · строки 481–485

```
483 Вызывает enforce_value_state()
484 Возвращает stored_
```

<a id="sym-1681931"></a>

## boost::leaf::result::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 487 · function

```
value_ref boost::leaf::result::value()
```

AST · строки 487–491

```
489 Вызывает enforce_value_state()
490 Возвращает stored_
```

<a id="sym-1681932"></a>

## boost::leaf::result::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 495 · function

```
value_cref boost::leaf::result::value() const
```

AST · строки 495–499

```
497 Вызывает enforce_value_state()
498 Возвращает stored_
```

<a id="sym-1681933"></a>

## boost::leaf::result::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 501 · function

```
value_ref boost::leaf::result::value()
```

AST · строки 501–505

```
503 Вызывает enforce_value_state()
504 Возвращает stored_
```

<a id="sym-1681934"></a>

## boost::leaf::result::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 507 · function

```
value_rv_cref boost::leaf::result::value() const
```

AST · строки 507–511

```
509 Вызывает enforce_value_state()
510 Возвращает std::move(stored_)
```

<a id="sym-1681935"></a>

## boost::leaf::result::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 513 · function

```
value_rv_ref boost::leaf::result::value()
```

AST · строки 513–517

```
515 Вызывает enforce_value_state()
516 Возвращает std::move(stored_)
```

<a id="sym-1681936"></a>

## boost::leaf::result::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 521 · function

```
value_no_ref_const * boost::leaf::result::operator ->() const
```

AST · строки 521–524

```
523 Возвращает has_value() ? detail::stored<T>::cptr(stored_) : nullptr
```

<a id="sym-1681937"></a>

## boost::leaf::result::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 526 · function

```
value_no_ref * boost::leaf::result::operator ->()
```

AST · строки 526–529

```
528 Возвращает has_value() ? detail::stored<T>::ptr(stored_) : nullptr
```

<a id="sym-1681938"></a>

## boost::leaf::result::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 533 · function

```
value_cref boost::leaf::result::operator *() const
```

AST · строки 533–538

```
535 Объявляет — auto p = get();
536 Вызывает BOOST_LEAF_ASSERT(p != nullptr)
537 Возвращает *p
```

<a id="sym-1681939"></a>

## boost::leaf::result::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 540 · function

```
value_ref boost::leaf::result::operator *()
```

AST · строки 540–545

```
542 Объявляет — auto p = get();
543 Вызывает BOOST_LEAF_ASSERT(p != nullptr)
544 Возвращает *p
```

<a id="sym-1681940"></a>

## boost::leaf::result::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 549 · function

```
value_cref boost::leaf::result::operator *() const
```

AST · строки 549–554

```
551 Объявляет — auto p = get();
552 Вызывает BOOST_LEAF_ASSERT(p != nullptr)
553 Возвращает *p
```

<a id="sym-1681941"></a>

## boost::leaf::result::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 556 · function

```
value_ref boost::leaf::result::operator *()
```

AST · строки 556–561

```
558 Объявляет — auto p = get();
559 Вызывает BOOST_LEAF_ASSERT(p != nullptr)
560 Возвращает *p
```

<a id="sym-1681942"></a>

## boost::leaf::result::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 563 · function

```
value_rv_cref boost::leaf::result::operator *() const
```

AST · строки 563–568

```
565 Объявляет — auto p = get();
566 Вызывает BOOST_LEAF_ASSERT(p != nullptr)
567 Возвращает std::move(*p)
```

<a id="sym-1681943"></a>

## boost::leaf::result::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 570 · function

```
value_rv_ref boost::leaf::result::operator *()
```

AST · строки 570–575

```
572 Объявляет — auto p = get();
573 Вызывает BOOST_LEAF_ASSERT(p != nullptr)
574 Возвращает std::move(*p)
```

<a id="sym-1681944"></a>

## boost::leaf::result::error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 579 · function

```
error_result boost::leaf::result::error()
```

AST · строки 579–582

```
581 Возвращает error_result{*this}
```

<a id="sym-1681945"></a>

## boost::leaf::result::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 585 · function

```
error_id boost::leaf::result::load(Item &&...item)
```

AST · строки 585–588

```
587 Возвращает error_id(error()).load(std::forward<Item>(item)...)
```

<a id="sym-1681946"></a>

## boost::leaf::result::unload

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 590 · function

```
void boost::leaf::result::unload()
```

AST · строки 590–596

```
592 Ветка препроцессора — #if BOOST_LEAF_CFG_CAPTURE
593   Если ( what_.kind() == result_discriminant::err_id_capture_list )
594     Вызывает cap_.unload(what_.get_error_id().value())
```

<a id="sym-1681947"></a>

## boost::leaf::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 599 · function

```
std::ostream & boost::leaf::operator <<(std::basic_ostream<CharT,Traits> & os,result const & r)
```

Границы Ctags · строки 599–606

```
601 Если ( r.what_.kind() == result_discriminant::val )
602   Вызывает detail::print_result_value(os, r.value())
603 Иначе
604   Вызывает r.print_error_result(os)
605 Возвращает os
```

<a id="sym-1681948"></a>

## boost::leaf::result::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 630 · function

```
boost::leaf::result::result(int err_id,detail::capture_list && cap)
```

AST · строки 630–633

```
630 Инициализирует — : base(err_id, std::move(cap))
632 Пустое тело функции.
```

<a id="sym-1681949"></a>

## boost::leaf::result::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 641 · function

```
boost::leaf::result::result(result && x)
```

AST · строки 641–644

```
641 Инициализирует — : base(std::move(x))
643 Пустое тело функции.
```

<a id="sym-1681950"></a>

## boost::leaf::result::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 646 · function

```
boost::leaf::result::result()
```

AST · строки 646–648

```
647 Пустое тело функции.
```

<a id="sym-1681951"></a>

## boost::leaf::result::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 650 · function

```
boost::leaf::result::result(error_id err)
```

AST · строки 650–653

```
650 Инициализирует — : base(err)
652 Пустое тело функции.
```

<a id="sym-1681952"></a>

## boost::leaf::result::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 656 · function

```
boost::leaf::result::result(std::error_code const & ec)
```

AST · строки 656–659

```
656 Инициализирует — : base(ec)
658 Пустое тело функции.
```

<a id="sym-1681953"></a>

## boost::leaf::result::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 662 · function

```
boost::leaf::result::result(Enum e)
```

AST · строки 662–665

```
662 Инициализирует — : base(e)
664 Пустое тело функции.
```

<a id="sym-1681954"></a>

## boost::leaf::result::~result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 668 · function

```
boost::leaf::result::~result()
```

AST · строки 668–670

```
669 Пустое тело функции.
```

<a id="sym-1681955"></a>

## boost::leaf::result::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 673 · function

```
result & boost::leaf::result::operator =(result && x)
```

Границы Ctags · строки 673–677

```
675 Вызывает base::move_assign(std::move(x))
676 Возвращает *this
```

<a id="sym-1681956"></a>

## boost::leaf::result::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 679 · function

```
void boost::leaf::result::value() const
```

Передаёт управление base::enforce_value_state без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 679–682

```
681 Вызывает base::enforce_value_state()
```

<a id="sym-1681957"></a>

## boost::leaf::result::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 684 · function

```
void const * boost::leaf::result::operator ->() const
```

AST · строки 684–687

```
686 Возвращает base::operator->()
```

<a id="sym-1681958"></a>

## boost::leaf::result::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 689 · function

```
void * boost::leaf::result::operator ->()
```

AST · строки 689–692

```
691 Возвращает base::operator->()
```

<a id="sym-1681959"></a>

## boost::leaf::result::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 694 · function

```
void boost::leaf::result::operator *() const
```

AST · строки 694–697

```
696 Вызывает BOOST_LEAF_ASSERT(has_value())
```

<a id="sym-1681960"></a>

## boost::leaf::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/result.hpp, строка 700 · function

```
std::ostream & boost::leaf::operator <<(std::basic_ostream<CharT,Traits> & os,result const & r)
```

Границы Ctags · строки 700–707

```
702 Если ( r )
703   Операция — os << "No error"
704 Иначе
705   Вызывает r.print_error_result(os)
706 Возвращает os
```

<a id="sym-1681961"></a>

## boost::leaf::to_variant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/to_variant.hpp, строка 21 · function

```
std::variant<typename std::decay<decltype(std::declval<TryBlock> ()().value ()) >::type,std::tuple<std::optional<E>...>> boost::leaf::to_variant(TryBlock && try_block)
```

AST с фрагментами · строки 21–43

```
23 Операция — static_assert(is_result_type<decltype(std::declval<TryBlock>()())>::value, "The return type of the try_block passed to a to_variant function must be registered with leaf::is_result_type");
24 Операция — using T = typename std::decay<decltype(std::declval<TryBlock>()().value())>::type;
25 Операция — using error_tuple_type = std::tuple<std::optional<E>...>;
26 Операция — using variant_type = std::variant<T, error_tuple_type>;
27 Возвращает try_handle_all( [&]() -> result<variant_type> { if( auto r = std::forward<TryBlock>(try_block)() ) return *std::move(r); else return r.error(); }, []( E const * ... e ) -> variant_type { return error_tuple_type { e ? std::optional<E>(*e) : std::optional<E>{}... }; }, []() -> variant_type { return error_tuple_type { }; } )
```

<a id="sym-1681962"></a>

## boost::leaf::to_variant::__anonf666f47e0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/to_variant.hpp, строка 29 · function

```
result<variant_type> boost::leaf::to_variant::__anonf666f47e0102()
```

Лямбда AST · строки 29–34

```
28 Захват лямбды — [&]
30 Если ( auto r = std::forward<TryBlock>(try_block)() )
31   Возвращает *std::move(r)
32 Иначе
33   Возвращает r.error()
```

<a id="sym-1681963"></a>

## boost::leaf::to_variant::__anonf666f47e0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/to_variant.hpp, строка 36 · function

```
variant_type boost::leaf::to_variant::__anonf666f47e0202( E const * ... e )
```

Лямбда AST · строки 36–38

```
35 Захват лямбды — []
37 Возвращает error_tuple_type { e ? std::optional<E>(*e) : std::optional<E>{}... }
```

<a id="sym-1681964"></a>

## boost::leaf::to_variant::__anonf666f47e0302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/leaf/to_variant.hpp, строка 40 · function

```
variant_type boost::leaf::to_variant::__anonf666f47e0302()
```

Лямбда AST · строки 40–42

```
39 Захват лямбды — []
41 Возвращает error_tuple_type { }
```

<a id="sym-1681965"></a>

## boost::lexical_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast.hpp, строка 38 · function

```
Target boost::lexical_cast(const Source & arg)
```

AST · строки 38–47

```
40 Объявляет — Target result = Target();
42 Если (!boost::conversion::detail::try_lexical_convert(arg, result))
43   Вызывает boost::conversion::detail::throw_bad_cast<Source, Target>()
46 Возвращает result
```

<a id="sym-1681966"></a>

## boost::lexical_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast.hpp, строка 50 · function

```
Target boost::lexical_cast(const char * chars,std::size_t count)
```

AST · строки 50–55

```
52 Возвращает ::boost::lexical_cast<Target>( ::boost::conversion::detail::make_buffer_view(chars, chars + count) )
```

<a id="sym-1681967"></a>

## boost::lexical_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast.hpp, строка 58 · function

```
Target boost::lexical_cast(const unsigned char * chars,std::size_t count)
```

AST · строки 58–63

```
60 Возвращает ::boost::lexical_cast<Target>( ::boost::conversion::detail::make_buffer_view(chars, chars + count) )
```

<a id="sym-1681968"></a>

## boost::lexical_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast.hpp, строка 66 · function

```
Target boost::lexical_cast(const signed char * chars,std::size_t count)
```

AST · строки 66–71

```
68 Возвращает ::boost::lexical_cast<Target>( ::boost::conversion::detail::make_buffer_view(chars, chars + count) )
```

<a id="sym-1681969"></a>

## boost::lexical_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast.hpp, строка 75 · function

```
Target boost::lexical_cast(const wchar_t * chars,std::size_t count)
```

AST · строки 75–80

```
77 Возвращает ::boost::lexical_cast<Target>( ::boost::conversion::detail::make_buffer_view(chars, chars + count) )
```

<a id="sym-1681970"></a>

## boost::lexical_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast.hpp, строка 83 · function

```
Target boost::lexical_cast(const char16_t * chars,std::size_t count)
```

AST · строки 83–88

```
85 Возвращает ::boost::lexical_cast<Target>( ::boost::conversion::detail::make_buffer_view(chars, chars + count) )
```

<a id="sym-1681971"></a>

## boost::lexical_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast.hpp, строка 90 · function

```
Target boost::lexical_cast(const char32_t * chars,std::size_t count)
```

AST · строки 90–95

```
92 Возвращает ::boost::lexical_cast<Target>( ::boost::conversion::detail::make_buffer_view(chars, chars + count) )
```

<a id="sym-1681972"></a>

## boost::bad_lexical_cast::bad_lexical_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/bad_lexical_cast.hpp, строка 42 · function

```
boost::bad_lexical_cast::bad_lexical_cast()
```

Границы Ctags · строки 42–46

```
46 Пустое тело функции.
```

<a id="sym-1681973"></a>

## boost::bad_lexical_cast::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/bad_lexical_cast.hpp, строка 48 · function

```
const char * boost::bad_lexical_cast::what() const
```

Границы Ctags · строки 48–51

```
49 Возвращает "bad lexical cast: " "source type value could not be interpreted as target"
```

<a id="sym-1681974"></a>

## boost::bad_lexical_cast::bad_lexical_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/bad_lexical_cast.hpp, строка 53 · prototype

```
boost::bad_lexical_cast::bad_lexical_cast(const bad_lexical_cast &)
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1681975"></a>

## boost::bad_lexical_cast::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/bad_lexical_cast.hpp, строка 54 · prototype

```
bad_lexical_cast & boost::bad_lexical_cast::operator =(const bad_lexical_cast &)
```

Явное объявление · строки 54–54

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1681976"></a>

## boost::bad_lexical_cast::bad_lexical_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/bad_lexical_cast.hpp, строка 64 · function

```
boost::bad_lexical_cast::bad_lexical_cast(const type_info_t & source_type_arg,const type_info_t & target_type_arg)
```

AST · строки 64–68

```
67 Инициализирует — : source(&source_type_arg), target(&target_type_arg)
68 Пустое тело функции.
```

<a id="sym-1681977"></a>

## boost::bad_lexical_cast::source_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/bad_lexical_cast.hpp, строка 70 · function

```
const type_info_t & boost::bad_lexical_cast::source_type() const
```

Границы Ctags · строки 70–72

```
71 Возвращает *source
```

<a id="sym-1681978"></a>

## boost::bad_lexical_cast::target_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/bad_lexical_cast.hpp, строка 74 · function

```
const type_info_t & boost::bad_lexical_cast::target_type() const
```

Границы Ctags · строки 74–76

```
75 Возвращает *target
```

<a id="sym-1681979"></a>

## boost::conversion::detail::throw_bad_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/bad_lexical_cast.hpp, строка 87 · function

```
void boost::conversion::detail::throw_bad_cast()
```

AST · строки 87–89

```
88 Вызывает boost::throw_exception(bad_lexical_cast())
```

<a id="sym-1681980"></a>

## boost::conversion::detail::make_buffer_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/buffer_view.hpp, строка 26 · function

```
buffer_view<CharT> boost::conversion::detail::make_buffer_view(const CharT * begin,const CharT * end)
```

AST · строки 26–28

```
27 Возвращает buffer_view<CharT>{begin, end}
```

<a id="sym-1681981"></a>

## boost::conversion::detail::make_buffer_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/buffer_view.hpp, строка 30 · function

```
buffer_view<char> boost::conversion::detail::make_buffer_view(const signed char * begin,const signed char * end)
```

AST · строки 30–35

```
31 Возвращает buffer_view<char>{ reinterpret_cast<const char*>(begin), reinterpret_cast<const char*>(end) }
```

<a id="sym-1681982"></a>

## boost::conversion::detail::make_buffer_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/buffer_view.hpp, строка 37 · function

```
buffer_view<char> boost::conversion::detail::make_buffer_view(const unsigned char * begin,const unsigned char * end)
```

AST · строки 37–42

```
38 Возвращает buffer_view<char>{ reinterpret_cast<const char*>(begin), reinterpret_cast<const char*>(end) }
```

<a id="sym-1681983"></a>

## boost::conversion::detail::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/buffer_view.hpp, строка 45 · function

```
std::basic_ostream<Elem,Traits> & boost::conversion::detail::operator <<(std::basic_ostream<Elem,Traits> & os,buffer_view<CharT> r)
```

Границы Ctags · строки 45–54

```
49 Цикл с условием — while (r.begin != r.end)
50   Операция — os << r.begin[0]
51   Операция — ++r.begin
53 Возвращает os
```

<a id="sym-1681984"></a>

## boost::detail::deduce_source_char_impl::left_shift_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical.hpp, строка 226 · prototype

```
decltype(std::declval<std::basic_ostream<char> &> ()<<std::declval<const U &> (),char{}) boost::detail::deduce_source_char_impl::left_shift_type(long)
```

Реализация для этой записи пока не установлена.

<a id="sym-1681985"></a>

## boost::detail::deduce_source_char_impl::left_shift_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical.hpp, строка 231 · prototype

```
decltype(std::declval<std::basic_ostream<wchar_t> &> ()<<std::declval<const U &> (),wchar_t{}) boost::detail::deduce_source_char_impl::left_shift_type(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1681986"></a>

## boost::detail::deduce_source_char_impl::left_shift_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical.hpp, строка 236 · prototype

```
void boost::detail::deduce_source_char_impl::left_shift_type(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1681987"></a>

## boost::detail::deduce_target_char_impl::right_shift_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical.hpp, строка 268 · prototype

```
decltype(std::declval<std::basic_istream<char> &> ()>> std::declval<U &> (),char{}) boost::detail::deduce_target_char_impl::right_shift_type(long)
```

Реализация для этой записи пока не установлена.

<a id="sym-1681988"></a>

## boost::detail::deduce_target_char_impl::right_shift_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical.hpp, строка 273 · prototype

```
decltype(std::declval<std::basic_istream<wchar_t> &> ()>> std::declval<U &> (),wchar_t{}) boost::detail::deduce_target_char_impl::right_shift_type(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1681989"></a>

## boost::detail::deduce_target_char_impl::right_shift_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical.hpp, строка 278 · prototype

```
void boost::detail::deduce_target_char_impl::right_shift_type(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1681990"></a>

## boost::detail::lcast_src_length::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical.hpp, строка 348 · prototype

```
boost::detail::lcast_src_length::BOOST_STATIC_CONSTANT(std::size_t,value=1)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681991"></a>

## boost::detail::lcast_src_length::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical.hpp, строка 369 · prototype

```
boost::detail::lcast_src_length::BOOST_STATIC_CONSTANT(std::size_t,value=std::numeric_limits<Source>::is_signed+std::numeric_limits<Source>::is_specialized+std::numeric_limits<Source>::digits10 * 2)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681992"></a>

## boost::detail::lcast_src_length::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical.hpp, строка 396 · prototype

```
boost::detail::lcast_src_length::BOOST_STATIC_CONSTANT(std::size_t,value=5+lcast_precision<Source>::value+6)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1681993"></a>

## boost::detail::lexical_converter_impl::detect_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical.hpp, строка 448 · prototype

```
decltype(std::declval<optimized_src_stream &> ().stream_in (std::declval<lcast::exact<T>> ()),optimized_src_stream{}) boost::detail::lexical_converter_impl::detect_type(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1681994"></a>

## boost::detail::lexical_converter_impl::detect_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical.hpp, строка 452 · prototype

```
lcast::ios_src_stream<typename stream_trait::char_type,typename stream_trait::traits> boost::detail::lexical_converter_impl::detect_type(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1681995"></a>

## boost::detail::lexical_converter_impl::try_convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical.hpp, строка 461 · function

```
bool boost::detail::lexical_converter_impl::try_convert(const Source & arg,Target & result)
```

AST · строки 461–471

```
462 Объявляет — from_src_stream src_stream;
463 Если (!src_stream.stream_in(lcast::exact<Source>{arg}))
464   Возвращает false
466 Объявляет — to_target_stream out(src_stream.cbegin(), src_stream.cend());
467 Если (!out.stream_out(result))
468   Возвращает false
470 Возвращает true
```

<a id="sym-1681996"></a>

## boost::detail::lcast::optimized_src_stream::optimized_src_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 118 · prototype

```
boost::detail::lcast::optimized_src_stream::optimized_src_stream(optimized_src_stream &&)
```

Явное объявление · строки 118–118

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1681997"></a>

## boost::detail::lcast::optimized_src_stream::optimized_src_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 119 · prototype

```
boost::detail::lcast::optimized_src_stream::optimized_src_stream(const optimized_src_stream &)
```

Явное объявление · строки 119–119

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1681998"></a>

## boost::detail::lcast::optimized_src_stream::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 120 · prototype

```
optimized_src_stream & boost::detail::lcast::optimized_src_stream::operator =(optimized_src_stream &&)
```

Явное объявление · строки 120–120

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1681999"></a>

## boost::detail::lcast::optimized_src_stream::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 121 · prototype

```
optimized_src_stream & boost::detail::lcast::optimized_src_stream::operator =(const optimized_src_stream &)
```

Явное объявление · строки 121–121

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1682000"></a>

## boost::detail::lcast::optimized_src_stream::optimized_src_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/lexical_cast/detail/converter_lexical_streams.hpp, строка 123 · function

```
boost::detail::lcast::optimized_src_stream::optimized_src_stream()
```

AST · строки 123–126

```
124 Инициализирует — : start(buffer) , finish(buffer + CharacterBufferSize)
126 Пустое тело функции.
```

