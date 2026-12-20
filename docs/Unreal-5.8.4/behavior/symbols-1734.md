# Записи 1733001–1734000

[По модулям](README.md) · [Предыдущий том](symbols-1733.md) · [Следующий том](symbols-1735.md)

<a id="sym-1733001"></a>

## BOOST_PP_CAT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/deduce_domain_n.hpp, строка 53 · function

```
meta:struct BOOST_PP_CAT(deduce_domain,N)
```

Границы Ctags · строки 53–60

```
60 Пустое тело функции.
```

<a id="sym-1733002"></a>

## deep_copy_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/deep_copy.hpp, строка 67 · function

```
result_type deep_copy_impl::operator ()(Expr2 const & e,S const &,D const &) const
```

AST с фрагментами · строки 67–74

```
69 Объявляет — expr_type const that = { BOOST_PP_ENUM(N, BOOST_PROTO_DEFINE_DEEP_COPY_FUN, ~) };
73 Возвращает proto_generator()(that)
```

<a id="sym-1733003"></a>

## boost::proto::detail::dont_care::dont_care

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/dont_care.hpp, строка 25 · prototype

```
BOOST_FORCEINLINE boost::proto::detail::dont_care::dont_care(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1733004"></a>

## expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/expr.hpp, строка 144 · function

```
expr::proto_base() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 144–147

```
146 Возвращает *this
```

<a id="sym-1733005"></a>

## expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/expr.hpp, строка 152 · function

```
BOOST_FORCEINLINE expr & expr::proto_base()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 152–155

```
154 Возвращает *this
```

<a id="sym-1733006"></a>

## expr::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/expr.hpp, строка 163 · function

```
BOOST_FORCEINLINE expr const expr::make(A0 & a0)
```

AST · строки 163–166

```
165 Возвращает detail::make_terminal(a0, static_cast<expr *>(0), static_cast<proto_args *>(0))
```

<a id="sym-1733007"></a>

## expr::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/expr.hpp, строка 172 · function

```
BOOST_FORCEINLINE expr const expr::make(A0 const & a0)
```

AST · строки 172–175

```
174 Возвращает detail::make_terminal(a0, static_cast<expr *>(0), static_cast<proto_args *>(0))
```

<a id="sym-1733008"></a>

## expr::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/expr.hpp, строка 182 · function

```
BOOST_FORCEINLINE expr const expr::make(BOOST_PP_ENUM_BINARY_PARAMS (ARG_COUNT,A,const & a))
```

Границы Ctags · строки 182–186

```
184 Объявляет — expr that = {BOOST_PP_ENUM_PARAMS(ARG_COUNT, a)};
185 Возвращает that
```

<a id="sym-1733009"></a>

## expr::operator address_of_hack_type_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/expr.hpp, строка 203 · function

```
BOOST_FORCEINLINE expr::operator address_of_hack_type_() const
```

Возвращает результат boost::addressof с аргументами this->child0. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 203–206

```
205 Возвращает boost::addressof(this->child0)
```

<a id="sym-1733010"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/expr.hpp, строка 223 · function

```
BOOST_FORCEINLINE proto::expr<proto::tag::assign,list2<expr &,expr const &>,2> const expr::operator =(expr const & a)
```

AST · строки 223–231

```
225 Объявляет — proto::expr< proto::tag::assign , list2<expr &, expr const &> , 2 > that = {*this, a};
230 Возвращает that
```

<a id="sym-1733011"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/expr.hpp, строка 244 · function

```
expr::operator =(A & a) const
```

AST · строки 244–252

```
246 Объявляет — proto::expr< proto::tag::assign , list2<expr const &, typename result_of::as_child<A>::type> , 2 > that = {*this, proto::as_child(a)};
251 Возвращает that
```

<a id="sym-1733012"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/expr.hpp, строка 263 · function

```
expr::operator =(A const & a) const
```

AST · строки 263–271

```
265 Объявляет — proto::expr< proto::tag::assign , list2<expr const &, typename result_of::as_child<A const>::type> , 2 > that = {*this, proto::as_child(a)};
270 Возвращает that
```

<a id="sym-1733013"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/expr.hpp, строка 283 · function

```
BOOST_FORCEINLINE proto::expr<proto::tag::assign,list2<expr &,typename result_of::as_child<A>::type>,2> const expr::operator =(A & a)
```

AST · строки 283–291

```
285 Объявляет — proto::expr< proto::tag::assign , list2<expr &, typename result_of::as_child<A>::type> , 2 > that = {*this, proto::as_child(a)};
290 Возвращает that
```

<a id="sym-1733014"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/expr.hpp, строка 302 · function

```
expr::operator =(A const & a)
```

AST · строки 302–310

```
304 Объявляет — proto::expr< proto::tag::assign , list2<expr &, typename result_of::as_child<A const>::type> , 2 > that = {*this, proto::as_child(a)};
309 Возвращает that
```

<a id="sym-1733015"></a>

## expr::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/expr.hpp, строка 324 · function

```
expr::operator [](A & a) const
```

AST · строки 324–332

```
326 Объявляет — proto::expr< proto::tag::subscript , list2<expr const &, typename result_of::as_child<A>::type> , 2 > that = {*this, proto::as_child(a)};
331 Возвращает that
```

<a id="sym-1733016"></a>

## expr::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/expr.hpp, строка 343 · function

```
expr::operator [](A const & a) const
```

AST · строки 343–351

```
345 Объявляет — proto::expr< proto::tag::subscript , list2<expr const &, typename result_of::as_child<A const>::type> , 2 > that = {*this, proto::as_child(a)};
350 Возвращает that
```

<a id="sym-1733017"></a>

## expr::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/expr.hpp, строка 363 · function

```
BOOST_FORCEINLINE proto::expr<proto::tag::subscript,list2<expr &,typename result_of::as_child<A>::type>,2> const expr::operator [](A & a)
```

AST · строки 363–371

```
365 Объявляет — proto::expr< proto::tag::subscript , list2<expr &, typename result_of::as_child<A>::type> , 2 > that = {*this, proto::as_child(a)};
370 Возвращает that
```

<a id="sym-1733018"></a>

## expr::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/expr.hpp, строка 382 · function

```
expr::operator [](A const & a)
```

AST · строки 382–390

```
384 Объявляет — proto::expr< proto::tag::subscript , list2<expr &, typename result_of::as_child<A const>::type> , 2 > that = {*this, proto::as_child(a)};
389 Возвращает that
```

<a id="sym-1733019"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/expr.hpp, строка 411 · function

```
BOOST_FORCEINLINE typename result_of::funop<expr const (A const &...),expr,default_domain>::type const expr::operator ()(A const &...a) const
```

AST · строки 411–418

```
413 Возвращает result_of::funop< expr const(A const &...) , expr , default_domain >::call(*this, a...)
```

<a id="sym-1733020"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/expr.hpp, строка 430 · function

```
BOOST_FORCEINLINE typename result_of::funop<expr (A const &...),expr,default_domain>::type const expr::operator ()(A const &...a)
```

AST · строки 430–437

```
432 Возвращает result_of::funop< expr(A const &...) , expr , default_domain >::call(*this, a...)
```

<a id="sym-1733021"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/expr.hpp, строка 447 · function

```
BOOST_FORCEINLINE proto::expr<proto::tag::function,list1<expr const &>,1> const expr::operator ()() const
```

AST · строки 447–451

```
449 Объявляет — proto::expr<proto::tag::function, list1<expr const &>, 1> that = {*this};
450 Возвращает that
```

<a id="sym-1733022"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/expr.hpp, строка 458 · function

```
BOOST_FORCEINLINE proto::expr<proto::tag::function,list1<expr &>,1> const expr::operator ()()
```

AST · строки 458–462

```
460 Объявляет — proto::expr<proto::tag::function, list1<expr &>, 1> that = {*this};
461 Возвращает that
```

<a id="sym-1733023"></a>

## result_of::BOOST_PP_CAT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/expr_funop.hpp, строка 15 · function

```
BOOST_FORCEINLINE typename result_of::BOOST_PP_CAT(funop,N)
```

Границы Ctags с фрагментами · строки 15–25

```
21 Возвращает result_of::BOOST_PP_CAT(funop, N)< expr const , default_domain BOOST_PP_ENUM_TRAILING_PARAMS(N, const A) >::call(*this BOOST_PP_ENUM_TRAILING_PARAMS(N, a))
```

<a id="sym-1733024"></a>

## result_of::BOOST_PP_CAT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/expr_funop.hpp, строка 32 · function

```
BOOST_FORCEINLINE typename result_of::BOOST_PP_CAT(funop,N)
```

Границы Ctags с фрагментами · строки 32–42

```
38 Возвращает result_of::BOOST_PP_CAT(funop, N)< expr , default_domain BOOST_PP_ENUM_TRAILING_PARAMS(N, const A) >::call(*this BOOST_PP_ENUM_TRAILING_PARAMS(N, a))
```

<a id="sym-1733025"></a>

## BOOST_PP_CAT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/funop.hpp, строка 47 · function

```
meta:struct BOOST_PP_CAT(funop,BOOST_PP_ITERATION ())
```

Границы Ctags с фрагментами · строки 47–70

```
49 Операция — typedef typename proto::base_expr< Domain , tag::function , BOOST_PP_CAT(list, BOOST_PP_INC(BOOST_PP_ITERATION()))< Expr & BOOST_PP_ENUM_TRAILING(BOOST_PP_ITERATION(), BOOST_PROTO_AS_CHILD_TYPE, ~) > >::type type;
58 Объявляет — BOOST_FORCEINLINE static type const call( Expr &e BOOST_PP_ENUM_TRAILING_BINARY_PARAMS(BOOST_PP_ITERATION(), A, &a) )
64 Объявляет — type that = { e BOOST_PP_ENUM_TRAILING(BOOST_PP_ITERATION(), BOOST_PROTO_AS_CHILD, ~) };
68 Возвращает that
```

<a id="sym-1733026"></a>

## by_value_generator_::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/generate_by_value.hpp, строка 54 · function

```
BOOST_FORCEINLINE type const by_value_generator_::call(src_type const & e)
```

AST · строки 54–60

```
56 Объявляет — type that = { BOOST_PP_ENUM_PARAMS(N, e.child) };
59 Возвращает that
```

<a id="sym-1733027"></a>

## by_value_generator_::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/generate_by_value.hpp, строка 82 · function

```
BOOST_FORCEINLINE type const by_value_generator_::call(src_type const & e)
```

AST · строки 82–88

```
84 Объявляет — type that = { BOOST_PP_ENUM_PARAMS(N, e.child) };
87 Возвращает that
```

<a id="sym-1733028"></a>

## boost::proto::detail::ignore_unused

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/ignore_unused.hpp, строка 25 · function

```
BOOST_FORCEINLINE void boost::proto::detail::ignore_unused(T const &)
```

AST · строки 25–26

```
26 Пустое тело функции.
```

<a id="sym-1733029"></a>

## boost::proto::detail::check_is_iostream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/is_noncopyable.hpp, строка 26 · prototype

```
yes_type boost::proto::detail::check_is_iostream(typename T::failure *,typename T::Init *,typename T::fmtflags *,typename T::iostate *,typename T::openmode *,typename T::seekdir *)
```

Комментарий исходника

```
All classes derived from std::ios_base have these public nested types,
and are non-copyable. This is an imperfect test, but it's the best we
we can do.
```

<a id="sym-1733030"></a>

## boost::proto::detail::check_is_iostream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/is_noncopyable.hpp, строка 36 · prototype

```
no_type boost::proto::detail::check_is_iostream(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1733031"></a>

## make_expr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/make_expr.hpp, строка 46 · function

```
BOOST_FORCEINLINE typename lazy_disable_if<is_domain<A0>,result_of::make_expr<Tag BOOST_PP_ENUM_TRAILING_PARAMS (N,const A)>>::type const make_expr(BOOST_PP_ENUM_BINARY_PARAMS (N,const A,& a))
```

AST с фрагментами · строки 46–53

```
48 Возвращает proto::detail::make_expr_< Tag , deduce_domain BOOST_PP_ENUM_TRAILING_PARAMS(N, const A) >()(BOOST_PP_ENUM_PARAMS(N, a))
```

<a id="sym-1733032"></a>

## make_expr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/make_expr.hpp, строка 64 · function

```
BOOST_FORCEINLINE typename result_of::make_expr<Tag,Domain BOOST_PP_ENUM_TRAILING_PARAMS (N,const C)>::type const make_expr(BOOST_PP_ENUM_BINARY_PARAMS (N,const C,& c))
```

AST с фрагментами · строки 64–71

```
66 Возвращает proto::detail::make_expr_< Tag , Domain BOOST_PP_ENUM_TRAILING_PARAMS(N, const C) >()(BOOST_PP_ENUM_PARAMS(N, c))
```

<a id="sym-1733033"></a>

## make_expr_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/make_expr_.hpp, строка 43 · function

```
BOOST_FORCEINLINE result_type make_expr_::operator ()(typename add_reference<A>::type a) const
```

AST · строки 43–46

```
45 Возвращает proto::detail::protoify<A, Domain>()(a)
```

<a id="sym-1733034"></a>

## make_expr_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/make_expr_.hpp, строка 83 · function

```
BOOST_FORCEINLINE result_type make_expr_::operator ()(BOOST_PP_ENUM_BINARY_PARAMS (N,typename add_reference<A,>::type a)) const
```

AST · строки 83–89

```
85 Объявляет — expr_type const that = { BOOST_PP_ENUM(N, BOOST_PROTO_AS_CHILD, (A, a, Domain)) };
88 Возвращает proto_generator()(that)
```

<a id="sym-1733035"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/make_expr_funop.hpp, строка 56 · function

```
BOOST_FORCEINLINE typename result_of::make_expr<Tag,Domain BOOST_PP_ENUM_TRAILING_PARAMS (N,const A)>::type const operator ()(BOOST_PP_ENUM_BINARY_PARAMS (N,const A,& a)) const
```

AST с фрагментами · строки 56–63

```
58 Возвращает proto::detail::make_expr_< Tag , Domain BOOST_PP_ENUM_TRAILING_PARAMS(N, const A) >()(BOOST_PP_ENUM_PARAMS(N, a))
```

<a id="sym-1733036"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/memfun_funop.hpp, строка 37 · function

```
BOOST_FORCEINLINE result_type operator ()(BOOST_PP_ENUM_BINARY_PARAMS (N,A,const & a)) const
```

Границы Ctags с фрагментами · строки 37–41

```
39 Вызывает BOOST_PROTO_USE_GET_POINTER()
40 Возвращает (BOOST_PROTO_GET_POINTER(V, obj) ->* pmf)(BOOST_PP_ENUM_PARAMS(N, a))
```

<a id="sym-1733037"></a>

## BOOST_PP_CAT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/or_n.hpp, строка 36 · function

```
meta:struct BOOST_PP_CAT(or_,N)
```

Границы Ctags · строки 36–41

```
40 Операция — typedef G1 which;
```

<a id="sym-1733038"></a>

## BOOST_PP_CAT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/or_n.hpp, строка 51 · function

```
meta:struct BOOST_PP_CAT(or_,N)
```

Границы Ctags · строки 51–55

```
54 Операция — typedef G0 which;
```

<a id="sym-1733039"></a>

## boost::proto::detail::arg::arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/poly_function.hpp, строка 100 · function

```
boost::proto::detail::arg::arg(type t)
```

AST · строки 100–102

```
101 Инициализирует — : value(t)
102 Пустое тело функции.
```

<a id="sym-1733040"></a>

## boost::proto::detail::arg::operator type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/poly_function.hpp, строка 104 · function

```
boost::proto::detail::arg::operator type() const
```

Границы Ctags · строки 104–107

```
106 Возвращает this->value
```

<a id="sym-1733041"></a>

## boost::proto::detail::arg::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/poly_function.hpp, строка 109 · function

```
type boost::proto::detail::arg::operator ()() const
```

AST · строки 109–112

```
111 Возвращает this->value
```

<a id="sym-1733042"></a>

## boost::proto::detail::arg::arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/poly_function.hpp, строка 124 · function

```
boost::proto::detail::arg::arg(type t)
```

AST · строки 124–126

```
125 Инициализирует — : value(t)
126 Пустое тело функции.
```

<a id="sym-1733043"></a>

## boost::proto::detail::arg::operator type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/poly_function.hpp, строка 128 · function

```
boost::proto::detail::arg::operator type() const
```

Границы Ctags · строки 128–131

```
130 Возвращает this->value
```

<a id="sym-1733044"></a>

## boost::proto::detail::arg::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/poly_function.hpp, строка 133 · function

```
type boost::proto::detail::arg::operator ()() const
```

AST · строки 133–136

```
135 Возвращает this->value
```

<a id="sym-1733045"></a>

## boost::proto::detail::poly_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/poly_function.hpp, строка 181 · function

```
NullaryResult boost::proto::detail::poly_function::operator ()() const
```

AST · строки 181–185

```
183 Объявляет — result<Derived const()> impl;
184 Возвращает impl()
```

<a id="sym-1733046"></a>

## boost::proto::detail::test_poly_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/poly_function.hpp, строка 197 · prototype

```
poly_function_t boost::proto::detail::test_poly_function(T *,wrap_t<typename T::is_poly_function_base_> * =0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1733047"></a>

## boost::proto::detail::test_poly_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/poly_function.hpp, строка 198 · prototype

```
mono_function_t boost::proto::detail::test_poly_function(T *,wrap_t<typename T::result_type> * =0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1733048"></a>

## boost::proto::detail::test_poly_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/poly_function.hpp, строка 199 · prototype

```
unknown_function_t boost::proto::detail::test_poly_function(T *,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1733049"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/poly_function_funop.hpp, строка 61 · function

```
result<Derived const (BOOST_PP_ENUM_BINARY_PARAMS (N,A,const & BOOST_PP_INTERCEPT))>::type operator ()(BOOST_PP_ENUM_BINARY_PARAMS (N,A,const & a)) const
```

AST с фрагментами · строки 61–70

```
63 Объявляет — result< Derived const( BOOST_PP_ENUM_BINARY_PARAMS(N, A, const & BOOST_PP_INTERCEPT) ) > impl;
69 Возвращает impl(BOOST_PP_ENUM(N, BOOST_PROTO_NORMALIZE_ARG, ~))
```

<a id="sym-1733050"></a>

## _and_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/and_n.hpp, строка 25 · function

```
result_type _and_impl::operator ()(typename _and_impl::expr_param e,typename _and_impl::state_param s,typename _and_impl::data_param d) const
```

AST · строки 25–37

```
35 Вызывает Gimpl0()(e,s,d)
36 Возвращает Gimpl1()(e,s,d)
```

<a id="sym-1733051"></a>

## _and_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/and_n.hpp, строка 59 · function

```
result_type _and_impl::operator ()(typename _and_impl::expr_param e,typename _and_impl::state_param s,typename _and_impl::data_param d) const
```

AST · строки 59–71

```
69 Вызывает Gimpl0()(e,s,d)
69 Вызывает Gimpl1()(e,s,d)
70 Возвращает Gimpl2()(e,s,d)
```

<a id="sym-1733052"></a>

## _and_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/and_n.hpp, строка 93 · function

```
result_type _and_impl::operator ()(typename _and_impl::expr_param e,typename _and_impl::state_param s,typename _and_impl::data_param d) const
```

AST · строки 93–105

```
103 Вызывает Gimpl0()(e,s,d)
103 Вызывает Gimpl1()(e,s,d)
103 Вызывает Gimpl2()(e,s,d)
104 Возвращает Gimpl3()(e,s,d)
```

<a id="sym-1733053"></a>

## _and_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/and_n.hpp, строка 127 · function

```
result_type _and_impl::operator ()(typename _and_impl::expr_param e,typename _and_impl::state_param s,typename _and_impl::data_param d) const
```

AST · строки 127–139

```
137 Вызывает Gimpl0()(e,s,d)
137 Вызывает Gimpl1()(e,s,d)
137 Вызывает Gimpl2()(e,s,d)
137 Вызывает Gimpl3()(e,s,d)
138 Возвращает Gimpl4()(e,s,d)
```

<a id="sym-1733054"></a>

## _and_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/and_n.hpp, строка 161 · function

```
result_type _and_impl::operator ()(typename _and_impl::expr_param e,typename _and_impl::state_param s,typename _and_impl::data_param d) const
```

AST · строки 161–173

```
171 Вызывает Gimpl0()(e,s,d)
171 Вызывает Gimpl1()(e,s,d)
171 Вызывает Gimpl2()(e,s,d)
171 Вызывает Gimpl3()(e,s,d)
171 Вызывает Gimpl4()(e,s,d)
172 Возвращает Gimpl5()(e,s,d)
```

<a id="sym-1733055"></a>

## _and_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/and_n.hpp, строка 195 · function

```
result_type _and_impl::operator ()(typename _and_impl::expr_param e,typename _and_impl::state_param s,typename _and_impl::data_param d) const
```

AST · строки 195–207

```
205 Вызывает Gimpl0()(e,s,d)
205 Вызывает Gimpl1()(e,s,d)
205 Вызывает Gimpl2()(e,s,d)
205 Вызывает Gimpl3()(e,s,d)
205 Вызывает Gimpl4()(e,s,d)
205 Вызывает Gimpl5()(e,s,d)
206 Возвращает Gimpl6()(e,s,d)
```

<a id="sym-1733056"></a>

## _and_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/and_n.hpp, строка 229 · function

```
result_type _and_impl::operator ()(typename _and_impl::expr_param e,typename _and_impl::state_param s,typename _and_impl::data_param d) const
```

AST · строки 229–241

```
239 Вызывает Gimpl0()(e,s,d)
239 Вызывает Gimpl1()(e,s,d)
239 Вызывает Gimpl2()(e,s,d)
239 Вызывает Gimpl3()(e,s,d)
239 Вызывает Gimpl4()(e,s,d)
239 Вызывает Gimpl5()(e,s,d)
239 Вызывает Gimpl6()(e,s,d)
240 Возвращает Gimpl7()(e,s,d)
```

<a id="sym-1733057"></a>

## _and_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/and_n.hpp, строка 263 · function

```
result_type _and_impl::operator ()(typename _and_impl::expr_param e,typename _and_impl::state_param s,typename _and_impl::data_param d) const
```

AST · строки 263–275

```
273 Вызывает Gimpl0()(e,s,d)
273 Вызывает Gimpl1()(e,s,d)
273 Вызывает Gimpl2()(e,s,d)
273 Вызывает Gimpl3()(e,s,d)
273 Вызывает Gimpl4()(e,s,d)
273 Вызывает Gimpl5()(e,s,d)
273 Вызывает Gimpl6()(e,s,d)
273 Вызывает Gimpl7()(e,s,d)
274 Возвращает Gimpl8()(e,s,d)
```

<a id="sym-1733058"></a>

## _and_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/and_n.hpp, строка 297 · function

```
result_type _and_impl::operator ()(typename _and_impl::expr_param e,typename _and_impl::state_param s,typename _and_impl::data_param d) const
```

AST · строки 297–309

```
307 Вызывает Gimpl0()(e,s,d)
307 Вызывает Gimpl1()(e,s,d)
307 Вызывает Gimpl2()(e,s,d)
307 Вызывает Gimpl3()(e,s,d)
307 Вызывает Gimpl4()(e,s,d)
307 Вызывает Gimpl5()(e,s,d)
307 Вызывает Gimpl6()(e,s,d)
307 Вызывает Gimpl7()(e,s,d)
307 Вызывает Gimpl8()(e,s,d)
308 Возвращает Gimpl9()(e,s,d)
```

<a id="sym-1733059"></a>

## basic_expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/basic_expr.hpp, строка 55 · function

```
BOOST_FORCEINLINE basic_expr const & basic_expr::proto_base() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 55–58

```
57 Возвращает *this
```

<a id="sym-1733060"></a>

## basic_expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/basic_expr.hpp, строка 62 · function

```
BOOST_FORCEINLINE basic_expr & basic_expr::proto_base()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 62–65

```
64 Возвращает *this
```

<a id="sym-1733061"></a>

## basic_expr::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/basic_expr.hpp, строка 71 · function

```
BOOST_FORCEINLINE basic_expr const basic_expr::make(A0 & a0)
```

AST · строки 71–74

```
73 Возвращает detail::make_terminal(a0, static_cast<basic_expr *>(0), static_cast<proto_args *>(0))
```

<a id="sym-1733062"></a>

## basic_expr::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/basic_expr.hpp, строка 79 · function

```
BOOST_FORCEINLINE basic_expr const basic_expr::make(A0 const & a0)
```

AST · строки 79–82

```
81 Возвращает detail::make_terminal(a0, static_cast<basic_expr *>(0), static_cast<proto_args *>(0))
```

<a id="sym-1733063"></a>

## basic_expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/basic_expr.hpp, строка 133 · function

```
BOOST_FORCEINLINE basic_expr const & basic_expr::proto_base() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 133–136

```
135 Возвращает *this
```

<a id="sym-1733064"></a>

## basic_expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/basic_expr.hpp, строка 140 · function

```
BOOST_FORCEINLINE basic_expr & basic_expr::proto_base()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 140–143

```
142 Возвращает *this
```

<a id="sym-1733065"></a>

## basic_expr::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/basic_expr.hpp, строка 149 · function

```
BOOST_FORCEINLINE basic_expr const basic_expr::make(A0 const & a0)
```

AST · строки 149–153

```
151 Объявляет — basic_expr that = {a0};
152 Возвращает that
```

<a id="sym-1733066"></a>

## basic_expr::operator address_of_hack_type_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/basic_expr.hpp, строка 166 · function

```
BOOST_FORCEINLINE basic_expr::operator address_of_hack_type_() const
```

Возвращает результат boost::addressof с аргументами this->child0. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 166–169

```
168 Возвращает boost::addressof(this->child0)
```

<a id="sym-1733067"></a>

## basic_expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/basic_expr.hpp, строка 217 · function

```
BOOST_FORCEINLINE basic_expr const & basic_expr::proto_base() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 217–220

```
219 Возвращает *this
```

<a id="sym-1733068"></a>

## basic_expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/basic_expr.hpp, строка 224 · function

```
BOOST_FORCEINLINE basic_expr & basic_expr::proto_base()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 224–227

```
226 Возвращает *this
```

<a id="sym-1733069"></a>

## basic_expr::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/basic_expr.hpp, строка 233 · function

```
BOOST_FORCEINLINE basic_expr const basic_expr::make(A0 const & a0,A1 const & a1)
```

AST · строки 233–237

```
235 Объявляет — basic_expr that = {a0 , a1};
236 Возвращает that
```

<a id="sym-1733070"></a>

## basic_expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/basic_expr.hpp, строка 288 · function

```
BOOST_FORCEINLINE basic_expr const & basic_expr::proto_base() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 288–291

```
290 Возвращает *this
```

<a id="sym-1733071"></a>

## basic_expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/basic_expr.hpp, строка 295 · function

```
BOOST_FORCEINLINE basic_expr & basic_expr::proto_base()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 295–298

```
297 Возвращает *this
```

<a id="sym-1733072"></a>

## basic_expr::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/basic_expr.hpp, строка 304 · function

```
BOOST_FORCEINLINE basic_expr const basic_expr::make(A0 const & a0,A1 const & a1,A2 const & a2)
```

AST · строки 304–308

```
306 Объявляет — basic_expr that = {a0 , a1 , a2};
307 Возвращает that
```

<a id="sym-1733073"></a>

## basic_expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/basic_expr.hpp, строка 359 · function

```
BOOST_FORCEINLINE basic_expr const & basic_expr::proto_base() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 359–362

```
361 Возвращает *this
```

<a id="sym-1733074"></a>

## basic_expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/basic_expr.hpp, строка 366 · function

```
BOOST_FORCEINLINE basic_expr & basic_expr::proto_base()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 366–369

```
368 Возвращает *this
```

<a id="sym-1733075"></a>

## basic_expr::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/basic_expr.hpp, строка 375 · function

```
BOOST_FORCEINLINE basic_expr const basic_expr::make(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3)
```

AST · строки 375–379

```
377 Объявляет — basic_expr that = {a0 , a1 , a2 , a3};
378 Возвращает that
```

<a id="sym-1733076"></a>

## basic_expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/basic_expr.hpp, строка 430 · function

```
BOOST_FORCEINLINE basic_expr const & basic_expr::proto_base() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 430–433

```
432 Возвращает *this
```

<a id="sym-1733077"></a>

## basic_expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/basic_expr.hpp, строка 437 · function

```
BOOST_FORCEINLINE basic_expr & basic_expr::proto_base()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 437–440

```
439 Возвращает *this
```

<a id="sym-1733078"></a>

## basic_expr::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/basic_expr.hpp, строка 446 · function

```
BOOST_FORCEINLINE basic_expr const basic_expr::make(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4)
```

AST · строки 446–450

```
448 Объявляет — basic_expr that = {a0 , a1 , a2 , a3 , a4};
449 Возвращает that
```

<a id="sym-1733079"></a>

## basic_expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/basic_expr.hpp, строка 501 · function

```
BOOST_FORCEINLINE basic_expr const & basic_expr::proto_base() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 501–504

```
503 Возвращает *this
```

<a id="sym-1733080"></a>

## basic_expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/basic_expr.hpp, строка 508 · function

```
BOOST_FORCEINLINE basic_expr & basic_expr::proto_base()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 508–511

```
510 Возвращает *this
```

<a id="sym-1733081"></a>

## basic_expr::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/basic_expr.hpp, строка 517 · function

```
BOOST_FORCEINLINE basic_expr const basic_expr::make(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5)
```

AST · строки 517–521

```
519 Объявляет — basic_expr that = {a0 , a1 , a2 , a3 , a4 , a5};
520 Возвращает that
```

<a id="sym-1733082"></a>

## basic_expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/basic_expr.hpp, строка 572 · function

```
BOOST_FORCEINLINE basic_expr const & basic_expr::proto_base() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 572–575

```
574 Возвращает *this
```

<a id="sym-1733083"></a>

## basic_expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/basic_expr.hpp, строка 579 · function

```
BOOST_FORCEINLINE basic_expr & basic_expr::proto_base()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 579–582

```
581 Возвращает *this
```

<a id="sym-1733084"></a>

## basic_expr::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/basic_expr.hpp, строка 588 · function

```
BOOST_FORCEINLINE basic_expr const basic_expr::make(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6)
```

AST · строки 588–592

```
590 Объявляет — basic_expr that = {a0 , a1 , a2 , a3 , a4 , a5 , a6};
591 Возвращает that
```

<a id="sym-1733085"></a>

## basic_expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/basic_expr.hpp, строка 643 · function

```
BOOST_FORCEINLINE basic_expr const & basic_expr::proto_base() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 643–646

```
645 Возвращает *this
```

<a id="sym-1733086"></a>

## basic_expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/basic_expr.hpp, строка 650 · function

```
BOOST_FORCEINLINE basic_expr & basic_expr::proto_base()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 650–653

```
652 Возвращает *this
```

<a id="sym-1733087"></a>

## basic_expr::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/basic_expr.hpp, строка 659 · function

```
BOOST_FORCEINLINE basic_expr const basic_expr::make(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6,A7 const & a7)
```

AST · строки 659–663

```
661 Объявляет — basic_expr that = {a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7};
662 Возвращает that
```

<a id="sym-1733088"></a>

## basic_expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/basic_expr.hpp, строка 714 · function

```
BOOST_FORCEINLINE basic_expr const & basic_expr::proto_base() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 714–717

```
716 Возвращает *this
```

<a id="sym-1733089"></a>

## basic_expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/basic_expr.hpp, строка 721 · function

```
BOOST_FORCEINLINE basic_expr & basic_expr::proto_base()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 721–724

```
723 Возвращает *this
```

<a id="sym-1733090"></a>

## basic_expr::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/basic_expr.hpp, строка 730 · function

```
BOOST_FORCEINLINE basic_expr const basic_expr::make(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6,A7 const & a7,A8 const & a8)
```

AST · строки 730–734

```
732 Объявляет — basic_expr that = {a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7 , a8};
733 Возвращает that
```

<a id="sym-1733091"></a>

## basic_expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/basic_expr.hpp, строка 785 · function

```
BOOST_FORCEINLINE basic_expr const & basic_expr::proto_base() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 785–788

```
787 Возвращает *this
```

<a id="sym-1733092"></a>

## basic_expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/basic_expr.hpp, строка 792 · function

```
BOOST_FORCEINLINE basic_expr & basic_expr::proto_base()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 792–795

```
794 Возвращает *this
```

<a id="sym-1733093"></a>

## basic_expr::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/basic_expr.hpp, строка 801 · function

```
BOOST_FORCEINLINE basic_expr const basic_expr::make(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6,A7 const & a7,A8 const & a8,A9 const & a9)
```

AST · строки 801–805

```
803 Объявляет — basic_expr that = {a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7 , a8 , a9};
804 Возвращает that
```

<a id="sym-1733094"></a>

## common_domain3::BOOST_PROTO_ASSERT_VALID_DOMAIN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/deduce_domain_n.hpp, строка 14 · prototype

```
common_domain3::BOOST_PROTO_ASSERT_VALID_DOMAIN(type)
```

[Одноимённые определения макроса](macros.md#macro-123)

<a id="sym-1733095"></a>

## common_domain4::BOOST_PROTO_ASSERT_VALID_DOMAIN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/deduce_domain_n.hpp, строка 28 · prototype

```
common_domain4::BOOST_PROTO_ASSERT_VALID_DOMAIN(type)
```

[Одноимённые определения макроса](macros.md#macro-123)

<a id="sym-1733096"></a>

## common_domain5::BOOST_PROTO_ASSERT_VALID_DOMAIN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/deduce_domain_n.hpp, строка 42 · prototype

```
common_domain5::BOOST_PROTO_ASSERT_VALID_DOMAIN(type)
```

[Одноимённые определения макроса](macros.md#macro-123)

<a id="sym-1733097"></a>

## common_domain6::BOOST_PROTO_ASSERT_VALID_DOMAIN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/deduce_domain_n.hpp, строка 56 · prototype

```
common_domain6::BOOST_PROTO_ASSERT_VALID_DOMAIN(type)
```

[Одноимённые определения макроса](macros.md#macro-123)

<a id="sym-1733098"></a>

## common_domain7::BOOST_PROTO_ASSERT_VALID_DOMAIN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/deduce_domain_n.hpp, строка 70 · prototype

```
common_domain7::BOOST_PROTO_ASSERT_VALID_DOMAIN(type)
```

[Одноимённые определения макроса](macros.md#macro-123)

<a id="sym-1733099"></a>

## common_domain8::BOOST_PROTO_ASSERT_VALID_DOMAIN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/deduce_domain_n.hpp, строка 84 · prototype

```
common_domain8::BOOST_PROTO_ASSERT_VALID_DOMAIN(type)
```

[Одноимённые определения макроса](macros.md#macro-123)

<a id="sym-1733100"></a>

## common_domain9::BOOST_PROTO_ASSERT_VALID_DOMAIN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/deduce_domain_n.hpp, строка 98 · prototype

```
common_domain9::BOOST_PROTO_ASSERT_VALID_DOMAIN(type)
```

[Одноимённые определения макроса](macros.md#macro-123)

<a id="sym-1733101"></a>

## common_domain10::BOOST_PROTO_ASSERT_VALID_DOMAIN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/deduce_domain_n.hpp, строка 112 · prototype

```
common_domain10::BOOST_PROTO_ASSERT_VALID_DOMAIN(type)
```

[Одноимённые определения макроса](macros.md#macro-123)

<a id="sym-1733102"></a>

## deep_copy_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/deep_copy.hpp, строка 23 · function

```
result_type deep_copy_impl::operator ()(Expr2 const & e,S const &,D const &) const
```

AST · строки 23–29

```
25 Объявляет — expr_type const that = { proto::deep_copy(e.proto_base().child0) };
28 Возвращает proto_generator()(that)
```

<a id="sym-1733103"></a>

## deep_copy_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/deep_copy.hpp, строка 46 · function

```
result_type deep_copy_impl::operator ()(Expr2 const & e,S const &,D const &) const
```

AST · строки 46–52

```
48 Объявляет — expr_type const that = { proto::deep_copy(e.proto_base().child0) , proto::deep_copy(e.proto_base().child1) };
51 Возвращает proto_generator()(that)
```

<a id="sym-1733104"></a>

## deep_copy_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/deep_copy.hpp, строка 69 · function

```
result_type deep_copy_impl::operator ()(Expr2 const & e,S const &,D const &) const
```

AST · строки 69–75

```
71 Объявляет — expr_type const that = { proto::deep_copy(e.proto_base().child0) , proto::deep_copy(e.proto_base().child1) , proto::deep_copy(e.proto_base().child2) };
74 Возвращает proto_generator()(that)
```

<a id="sym-1733105"></a>

## deep_copy_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/deep_copy.hpp, строка 92 · function

```
result_type deep_copy_impl::operator ()(Expr2 const & e,S const &,D const &) const
```

AST · строки 92–98

```
94 Объявляет — expr_type const that = { proto::deep_copy(e.proto_base().child0) , proto::deep_copy(e.proto_base().child1) , proto::deep_copy(e.proto_base().child2) , proto::deep_copy(e.proto_base().child3) };
97 Возвращает proto_generator()(that)
```

<a id="sym-1733106"></a>

## deep_copy_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/deep_copy.hpp, строка 115 · function

```
result_type deep_copy_impl::operator ()(Expr2 const & e,S const &,D const &) const
```

AST · строки 115–121

```
117 Объявляет — expr_type const that = { proto::deep_copy(e.proto_base().child0) , proto::deep_copy(e.proto_base().child1) , proto::deep_copy(e.proto_base().child2) , proto::deep_copy(e.proto_base().child3) , proto::deep_copy(e.proto_base().child4) };
120 Возвращает proto_generator()(that)
```

<a id="sym-1733107"></a>

## deep_copy_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/deep_copy.hpp, строка 138 · function

```
result_type deep_copy_impl::operator ()(Expr2 const & e,S const &,D const &) const
```

AST · строки 138–144

```
140 Объявляет — expr_type const that = { proto::deep_copy(e.proto_base().child0) , proto::deep_copy(e.proto_base().child1) , proto::deep_copy(e.proto_base().child2) , proto::deep_copy(e.proto_base().child3) , proto::deep_copy(e.proto_base().child4) , proto::deep_copy(e.proto_base().child5) };
143 Возвращает proto_generator()(that)
```

<a id="sym-1733108"></a>

## deep_copy_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/deep_copy.hpp, строка 161 · function

```
result_type deep_copy_impl::operator ()(Expr2 const & e,S const &,D const &) const
```

AST · строки 161–167

```
163 Объявляет — expr_type const that = { proto::deep_copy(e.proto_base().child0) , proto::deep_copy(e.proto_base().child1) , proto::deep_copy(e.proto_base().child2) , proto::deep_copy(e.proto_base().child3) , proto::deep_copy(e.proto_base().child4) , proto::deep_copy(e.proto_base().child5) , proto::deep_copy(e.proto_base().child6) };
166 Возвращает proto_generator()(that)
```

<a id="sym-1733109"></a>

## deep_copy_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/deep_copy.hpp, строка 184 · function

```
result_type deep_copy_impl::operator ()(Expr2 const & e,S const &,D const &) const
```

AST · строки 184–190

```
186 Объявляет — expr_type const that = { proto::deep_copy(e.proto_base().child0) , proto::deep_copy(e.proto_base().child1) , proto::deep_copy(e.proto_base().child2) , proto::deep_copy(e.proto_base().child3) , proto::deep_copy(e.proto_base().child4) , proto::deep_copy(e.proto_base().child5) , proto::deep_copy(e.proto_base().child6) , proto::deep_copy(e.proto_base().child7) };
189 Возвращает proto_generator()(that)
```

<a id="sym-1733110"></a>

## deep_copy_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/deep_copy.hpp, строка 207 · function

```
result_type deep_copy_impl::operator ()(Expr2 const & e,S const &,D const &) const
```

AST · строки 207–213

```
209 Объявляет — expr_type const that = { proto::deep_copy(e.proto_base().child0) , proto::deep_copy(e.proto_base().child1) , proto::deep_copy(e.proto_base().child2) , proto::deep_copy(e.proto_base().child3) , proto::deep_copy(e.proto_base().child4) , proto::deep_copy(e.proto_base().child5) , proto::deep_copy(e.proto_base().child6) , proto::deep_copy(e.proto_base().child7) , proto::deep_copy(e.proto_base().child8) };
212 Возвращает proto_generator()(that)
```

<a id="sym-1733111"></a>

## deep_copy_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/deep_copy.hpp, строка 230 · function

```
result_type deep_copy_impl::operator ()(Expr2 const & e,S const &,D const &) const
```

AST · строки 230–236

```
232 Объявляет — expr_type const that = { proto::deep_copy(e.proto_base().child0) , proto::deep_copy(e.proto_base().child1) , proto::deep_copy(e.proto_base().child2) , proto::deep_copy(e.proto_base().child3) , proto::deep_copy(e.proto_base().child4) , proto::deep_copy(e.proto_base().child5) , proto::deep_copy(e.proto_base().child6) , proto::deep_copy(e.proto_base().child7) , proto::deep_copy(e.proto_base().child8) , proto::deep_copy(e.proto_base().child9) };
235 Возвращает proto_generator()(that)
```

<a id="sym-1733112"></a>

## expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 55 · function

```
BOOST_FORCEINLINE expr const & expr::proto_base() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 55–58

```
57 Возвращает *this
```

<a id="sym-1733113"></a>

## expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 62 · function

```
BOOST_FORCEINLINE expr & expr::proto_base()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 62–65

```
64 Возвращает *this
```

<a id="sym-1733114"></a>

## expr::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 71 · function

```
BOOST_FORCEINLINE expr const expr::make(A0 & a0)
```

AST · строки 71–74

```
73 Возвращает detail::make_terminal(a0, static_cast<expr *>(0), static_cast<proto_args *>(0))
```

<a id="sym-1733115"></a>

## expr::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 79 · function

```
BOOST_FORCEINLINE expr const expr::make(A0 const & a0)
```

AST · строки 79–82

```
81 Возвращает detail::make_terminal(a0, static_cast<expr *>(0), static_cast<proto_args *>(0))
```

<a id="sym-1733116"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 96 · function

```
BOOST_FORCEINLINE proto::expr<proto::tag::assign,list2<expr &,expr const &>,2> const expr::operator =(expr const & a)
```

AST · строки 96–104

```
98 Объявляет — proto::expr< proto::tag::assign , list2<expr &, expr const &> , 2 > that = {*this, a};
103 Возвращает that
```

<a id="sym-1733117"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 116 · function

```
expr::operator =(A & a) const
```

AST · строки 116–124

```
118 Объявляет — proto::expr< proto::tag::assign , list2<expr const &, typename result_of::as_child<A>::type> , 2 > that = {*this, proto::as_child(a)};
123 Возвращает that
```

<a id="sym-1733118"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 134 · function

```
expr::operator =(A const & a) const
```

AST · строки 134–142

```
136 Объявляет — proto::expr< proto::tag::assign , list2<expr const &, typename result_of::as_child<A const>::type> , 2 > that = {*this, proto::as_child(a)};
141 Возвращает that
```

<a id="sym-1733119"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 152 · function

```
BOOST_FORCEINLINE proto::expr<proto::tag::assign,list2<expr &,typename result_of::as_child<A>::type>,2> const expr::operator =(A & a)
```

AST · строки 152–160

```
154 Объявляет — proto::expr< proto::tag::assign , list2<expr &, typename result_of::as_child<A>::type> , 2 > that = {*this, proto::as_child(a)};
159 Возвращает that
```

<a id="sym-1733120"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 170 · function

```
expr::operator =(A const & a)
```

AST · строки 170–178

```
172 Объявляет — proto::expr< proto::tag::assign , list2<expr &, typename result_of::as_child<A const>::type> , 2 > that = {*this, proto::as_child(a)};
177 Возвращает that
```

<a id="sym-1733121"></a>

## expr::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 190 · function

```
expr::operator [](A & a) const
```

AST · строки 190–198

```
192 Объявляет — proto::expr< proto::tag::subscript , list2<expr const &, typename result_of::as_child<A>::type> , 2 > that = {*this, proto::as_child(a)};
197 Возвращает that
```

<a id="sym-1733122"></a>

## expr::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 208 · function

```
expr::operator [](A const & a) const
```

AST · строки 208–216

```
210 Объявляет — proto::expr< proto::tag::subscript , list2<expr const &, typename result_of::as_child<A const>::type> , 2 > that = {*this, proto::as_child(a)};
215 Возвращает that
```

<a id="sym-1733123"></a>

## expr::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 226 · function

```
BOOST_FORCEINLINE proto::expr<proto::tag::subscript,list2<expr &,typename result_of::as_child<A>::type>,2> const expr::operator [](A & a)
```

AST · строки 226–234

```
228 Объявляет — proto::expr< proto::tag::subscript , list2<expr &, typename result_of::as_child<A>::type> , 2 > that = {*this, proto::as_child(a)};
233 Возвращает that
```

<a id="sym-1733124"></a>

## expr::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 244 · function

```
expr::operator [](A const & a)
```

AST · строки 244–252

```
246 Объявляет — proto::expr< proto::tag::subscript , list2<expr &, typename result_of::as_child<A const>::type> , 2 > that = {*this, proto::as_child(a)};
251 Возвращает that
```

<a id="sym-1733125"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 265 · function

```
BOOST_FORCEINLINE proto::expr<proto::tag::function,list1<expr const &>,1> const expr::operator ()() const
```

AST · строки 265–269

```
267 Объявляет — proto::expr<proto::tag::function, list1<expr const &>, 1> that = {*this};
268 Возвращает that
```

<a id="sym-1733126"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 274 · function

```
BOOST_FORCEINLINE proto::expr<proto::tag::function,list1<expr &>,1> const expr::operator ()()
```

AST · строки 274–278

```
276 Объявляет — proto::expr<proto::tag::function, list1<expr &>, 1> that = {*this};
277 Возвращает that
```

<a id="sym-1733127"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 287 · function

```
BOOST_FORCEINLINE typename result_of::funop1<expr const,default_domain,const A0>::type const expr::operator ()(A0 const & a0) const
```

AST · строки 287–293

```
289 Возвращает result_of::funop1< expr const , default_domain , const A0 >::call(*this , a0)
```

<a id="sym-1733128"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 302 · function

```
BOOST_FORCEINLINE typename result_of::funop1<expr,default_domain,const A0>::type const expr::operator ()(A0 const & a0)
```

AST · строки 302–308

```
304 Возвращает result_of::funop1< expr , default_domain , const A0 >::call(*this , a0)
```

<a id="sym-1733129"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 317 · function

```
BOOST_FORCEINLINE typename result_of::funop2<expr const,default_domain,const A0,const A1>::type const expr::operator ()(A0 const & a0,A1 const & a1) const
```

AST · строки 317–323

```
319 Возвращает result_of::funop2< expr const , default_domain , const A0 , const A1 >::call(*this , a0 , a1)
```

<a id="sym-1733130"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 332 · function

```
BOOST_FORCEINLINE typename result_of::funop2<expr,default_domain,const A0,const A1>::type const expr::operator ()(A0 const & a0,A1 const & a1)
```

AST · строки 332–338

```
334 Возвращает result_of::funop2< expr , default_domain , const A0 , const A1 >::call(*this , a0 , a1)
```

<a id="sym-1733131"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 347 · function

```
BOOST_FORCEINLINE typename result_of::funop3<expr const,default_domain,const A0,const A1,const A2>::type const expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2) const
```

AST · строки 347–353

```
349 Возвращает result_of::funop3< expr const , default_domain , const A0 , const A1 , const A2 >::call(*this , a0 , a1 , a2)
```

<a id="sym-1733132"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 362 · function

```
BOOST_FORCEINLINE typename result_of::funop3<expr,default_domain,const A0,const A1,const A2>::type const expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2)
```

AST · строки 362–368

```
364 Возвращает result_of::funop3< expr , default_domain , const A0 , const A1 , const A2 >::call(*this , a0 , a1 , a2)
```

<a id="sym-1733133"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 377 · function

```
BOOST_FORCEINLINE typename result_of::funop4<expr const,default_domain,const A0,const A1,const A2,const A3>::type const expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3) const
```

AST · строки 377–383

```
379 Возвращает result_of::funop4< expr const , default_domain , const A0 , const A1 , const A2 , const A3 >::call(*this , a0 , a1 , a2 , a3)
```

<a id="sym-1733134"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 392 · function

```
BOOST_FORCEINLINE typename result_of::funop4<expr,default_domain,const A0,const A1,const A2,const A3>::type const expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3)
```

AST · строки 392–398

```
394 Возвращает result_of::funop4< expr , default_domain , const A0 , const A1 , const A2 , const A3 >::call(*this , a0 , a1 , a2 , a3)
```

<a id="sym-1733135"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 407 · function

```
BOOST_FORCEINLINE typename result_of::funop5<expr const,default_domain,const A0,const A1,const A2,const A3,const A4>::type const expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4) const
```

AST · строки 407–413

```
409 Возвращает result_of::funop5< expr const , default_domain , const A0 , const A1 , const A2 , const A3 , const A4 >::call(*this , a0 , a1 , a2 , a3 , a4)
```

<a id="sym-1733136"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 422 · function

```
BOOST_FORCEINLINE typename result_of::funop5<expr,default_domain,const A0,const A1,const A2,const A3,const A4>::type const expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4)
```

AST · строки 422–428

```
424 Возвращает result_of::funop5< expr , default_domain , const A0 , const A1 , const A2 , const A3 , const A4 >::call(*this , a0 , a1 , a2 , a3 , a4)
```

<a id="sym-1733137"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 437 · function

```
expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5) const
```

AST · строки 437–443

```
439 Возвращает result_of::funop6< expr const , default_domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 >::call(*this , a0 , a1 , a2 , a3 , a4 , a5)
```

<a id="sym-1733138"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 452 · function

```
expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5)
```

AST · строки 452–458

```
454 Возвращает result_of::funop6< expr , default_domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 >::call(*this , a0 , a1 , a2 , a3 , a4 , a5)
```

<a id="sym-1733139"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 467 · function

```
expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6) const
```

AST · строки 467–473

```
469 Возвращает result_of::funop7< expr const , default_domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 , const A6 >::call(*this , a0 , a1 , a2 , a3 , a4 , a5 , a6)
```

<a id="sym-1733140"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 482 · function

```
expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6)
```

AST · строки 482–488

```
484 Возвращает result_of::funop7< expr , default_domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 , const A6 >::call(*this , a0 , a1 , a2 , a3 , a4 , a5 , a6)
```

<a id="sym-1733141"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 497 · function

```
expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6,A7 const & a7) const
```

AST · строки 497–503

```
499 Возвращает result_of::funop8< expr const , default_domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 , const A6 , const A7 >::call(*this , a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7)
```

<a id="sym-1733142"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 512 · function

```
expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6,A7 const & a7)
```

AST · строки 512–518

```
514 Возвращает result_of::funop8< expr , default_domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 , const A6 , const A7 >::call(*this , a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7)
```

<a id="sym-1733143"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 527 · function

```
expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6,A7 const & a7,A8 const & a8) const
```

AST · строки 527–533

```
529 Возвращает result_of::funop9< expr const , default_domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 , const A6 , const A7 , const A8 >::call(*this , a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7 , a8)
```

<a id="sym-1733144"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 542 · function

```
expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6,A7 const & a7,A8 const & a8)
```

AST · строки 542–548

```
544 Возвращает result_of::funop9< expr , default_domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 , const A6 , const A7 , const A8 >::call(*this , a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7 , a8)
```

<a id="sym-1733145"></a>

## expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 596 · function

```
BOOST_FORCEINLINE expr const & expr::proto_base() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 596–599

```
598 Возвращает *this
```

<a id="sym-1733146"></a>

## expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 603 · function

```
BOOST_FORCEINLINE expr & expr::proto_base()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 603–606

```
605 Возвращает *this
```

<a id="sym-1733147"></a>

## expr::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 612 · function

```
BOOST_FORCEINLINE expr const expr::make(A0 const & a0)
```

AST · строки 612–616

```
614 Объявляет — expr that = {a0};
615 Возвращает that
```

<a id="sym-1733148"></a>

## expr::operator address_of_hack_type_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 629 · function

```
BOOST_FORCEINLINE expr::operator address_of_hack_type_() const
```

Возвращает результат boost::addressof с аргументами this->child0. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 629–632

```
631 Возвращает boost::addressof(this->child0)
```

<a id="sym-1733149"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 643 · function

```
BOOST_FORCEINLINE proto::expr<proto::tag::assign,list2<expr &,expr const &>,2> const expr::operator =(expr const & a)
```

AST · строки 643–651

```
645 Объявляет — proto::expr< proto::tag::assign , list2<expr &, expr const &> , 2 > that = {*this, a};
650 Возвращает that
```

<a id="sym-1733150"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 663 · function

```
expr::operator =(A & a) const
```

AST · строки 663–671

```
665 Объявляет — proto::expr< proto::tag::assign , list2<expr const &, typename result_of::as_child<A>::type> , 2 > that = {*this, proto::as_child(a)};
670 Возвращает that
```

<a id="sym-1733151"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 681 · function

```
expr::operator =(A const & a) const
```

AST · строки 681–689

```
683 Объявляет — proto::expr< proto::tag::assign , list2<expr const &, typename result_of::as_child<A const>::type> , 2 > that = {*this, proto::as_child(a)};
688 Возвращает that
```

<a id="sym-1733152"></a>

## expr::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 701 · function

```
expr::operator [](A & a) const
```

AST · строки 701–709

```
703 Объявляет — proto::expr< proto::tag::subscript , list2<expr const &, typename result_of::as_child<A>::type> , 2 > that = {*this, proto::as_child(a)};
708 Возвращает that
```

<a id="sym-1733153"></a>

## expr::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 719 · function

```
expr::operator [](A const & a) const
```

AST · строки 719–727

```
721 Объявляет — proto::expr< proto::tag::subscript , list2<expr const &, typename result_of::as_child<A const>::type> , 2 > that = {*this, proto::as_child(a)};
726 Возвращает that
```

<a id="sym-1733154"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 740 · function

```
BOOST_FORCEINLINE proto::expr<proto::tag::function,list1<expr const &>,1> const expr::operator ()() const
```

AST · строки 740–744

```
742 Объявляет — proto::expr<proto::tag::function, list1<expr const &>, 1> that = {*this};
743 Возвращает that
```

<a id="sym-1733155"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 753 · function

```
BOOST_FORCEINLINE typename result_of::funop1<expr const,default_domain,const A0>::type const expr::operator ()(A0 const & a0) const
```

AST · строки 753–759

```
755 Возвращает result_of::funop1< expr const , default_domain , const A0 >::call(*this , a0)
```

<a id="sym-1733156"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 768 · function

```
BOOST_FORCEINLINE typename result_of::funop2<expr const,default_domain,const A0,const A1>::type const expr::operator ()(A0 const & a0,A1 const & a1) const
```

AST · строки 768–774

```
770 Возвращает result_of::funop2< expr const , default_domain , const A0 , const A1 >::call(*this , a0 , a1)
```

<a id="sym-1733157"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 783 · function

```
BOOST_FORCEINLINE typename result_of::funop3<expr const,default_domain,const A0,const A1,const A2>::type const expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2) const
```

AST · строки 783–789

```
785 Возвращает result_of::funop3< expr const , default_domain , const A0 , const A1 , const A2 >::call(*this , a0 , a1 , a2)
```

<a id="sym-1733158"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 798 · function

```
BOOST_FORCEINLINE typename result_of::funop4<expr const,default_domain,const A0,const A1,const A2,const A3>::type const expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3) const
```

AST · строки 798–804

```
800 Возвращает result_of::funop4< expr const , default_domain , const A0 , const A1 , const A2 , const A3 >::call(*this , a0 , a1 , a2 , a3)
```

<a id="sym-1733159"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 813 · function

```
BOOST_FORCEINLINE typename result_of::funop5<expr const,default_domain,const A0,const A1,const A2,const A3,const A4>::type const expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4) const
```

AST · строки 813–819

```
815 Возвращает result_of::funop5< expr const , default_domain , const A0 , const A1 , const A2 , const A3 , const A4 >::call(*this , a0 , a1 , a2 , a3 , a4)
```

<a id="sym-1733160"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 828 · function

```
expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5) const
```

AST · строки 828–834

```
830 Возвращает result_of::funop6< expr const , default_domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 >::call(*this , a0 , a1 , a2 , a3 , a4 , a5)
```

<a id="sym-1733161"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 843 · function

```
expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6) const
```

AST · строки 843–849

```
845 Возвращает result_of::funop7< expr const , default_domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 , const A6 >::call(*this , a0 , a1 , a2 , a3 , a4 , a5 , a6)
```

<a id="sym-1733162"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 858 · function

```
expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6,A7 const & a7) const
```

AST · строки 858–864

```
860 Возвращает result_of::funop8< expr const , default_domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 , const A6 , const A7 >::call(*this , a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7)
```

<a id="sym-1733163"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 873 · function

```
expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6,A7 const & a7,A8 const & a8) const
```

AST · строки 873–879

```
875 Возвращает result_of::funop9< expr const , default_domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 , const A6 , const A7 , const A8 >::call(*this , a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7 , a8)
```

<a id="sym-1733164"></a>

## expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 927 · function

```
BOOST_FORCEINLINE expr const & expr::proto_base() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 927–930

```
929 Возвращает *this
```

<a id="sym-1733165"></a>

## expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 934 · function

```
BOOST_FORCEINLINE expr & expr::proto_base()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 934–937

```
936 Возвращает *this
```

<a id="sym-1733166"></a>

## expr::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 943 · function

```
BOOST_FORCEINLINE expr const expr::make(A0 const & a0,A1 const & a1)
```

AST · строки 943–947

```
945 Объявляет — expr that = {a0 , a1};
946 Возвращает that
```

<a id="sym-1733167"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 961 · function

```
BOOST_FORCEINLINE proto::expr<proto::tag::assign,list2<expr &,expr const &>,2> const expr::operator =(expr const & a)
```

AST · строки 961–969

```
963 Объявляет — proto::expr< proto::tag::assign , list2<expr &, expr const &> , 2 > that = {*this, a};
968 Возвращает that
```

<a id="sym-1733168"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 981 · function

```
expr::operator =(A & a) const
```

AST · строки 981–989

```
983 Объявляет — proto::expr< proto::tag::assign , list2<expr const &, typename result_of::as_child<A>::type> , 2 > that = {*this, proto::as_child(a)};
988 Возвращает that
```

<a id="sym-1733169"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 999 · function

```
expr::operator =(A const & a) const
```

AST · строки 999–1007

```
1001 Объявляет — proto::expr< proto::tag::assign , list2<expr const &, typename result_of::as_child<A const>::type> , 2 > that = {*this, proto::as_child(a)};
1006 Возвращает that
```

<a id="sym-1733170"></a>

## expr::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 1019 · function

```
expr::operator [](A & a) const
```

AST · строки 1019–1027

```
1021 Объявляет — proto::expr< proto::tag::subscript , list2<expr const &, typename result_of::as_child<A>::type> , 2 > that = {*this, proto::as_child(a)};
1026 Возвращает that
```

<a id="sym-1733171"></a>

## expr::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 1037 · function

```
expr::operator [](A const & a) const
```

AST · строки 1037–1045

```
1039 Объявляет — proto::expr< proto::tag::subscript , list2<expr const &, typename result_of::as_child<A const>::type> , 2 > that = {*this, proto::as_child(a)};
1044 Возвращает that
```

<a id="sym-1733172"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 1058 · function

```
BOOST_FORCEINLINE proto::expr<proto::tag::function,list1<expr const &>,1> const expr::operator ()() const
```

AST · строки 1058–1062

```
1060 Объявляет — proto::expr<proto::tag::function, list1<expr const &>, 1> that = {*this};
1061 Возвращает that
```

<a id="sym-1733173"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 1071 · function

```
BOOST_FORCEINLINE typename result_of::funop1<expr const,default_domain,const A0>::type const expr::operator ()(A0 const & a0) const
```

AST · строки 1071–1077

```
1073 Возвращает result_of::funop1< expr const , default_domain , const A0 >::call(*this , a0)
```

<a id="sym-1733174"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 1086 · function

```
BOOST_FORCEINLINE typename result_of::funop2<expr const,default_domain,const A0,const A1>::type const expr::operator ()(A0 const & a0,A1 const & a1) const
```

AST · строки 1086–1092

```
1088 Возвращает result_of::funop2< expr const , default_domain , const A0 , const A1 >::call(*this , a0 , a1)
```

<a id="sym-1733175"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 1101 · function

```
BOOST_FORCEINLINE typename result_of::funop3<expr const,default_domain,const A0,const A1,const A2>::type const expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2) const
```

AST · строки 1101–1107

```
1103 Возвращает result_of::funop3< expr const , default_domain , const A0 , const A1 , const A2 >::call(*this , a0 , a1 , a2)
```

<a id="sym-1733176"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 1116 · function

```
BOOST_FORCEINLINE typename result_of::funop4<expr const,default_domain,const A0,const A1,const A2,const A3>::type const expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3) const
```

AST · строки 1116–1122

```
1118 Возвращает result_of::funop4< expr const , default_domain , const A0 , const A1 , const A2 , const A3 >::call(*this , a0 , a1 , a2 , a3)
```

<a id="sym-1733177"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 1131 · function

```
BOOST_FORCEINLINE typename result_of::funop5<expr const,default_domain,const A0,const A1,const A2,const A3,const A4>::type const expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4) const
```

AST · строки 1131–1137

```
1133 Возвращает result_of::funop5< expr const , default_domain , const A0 , const A1 , const A2 , const A3 , const A4 >::call(*this , a0 , a1 , a2 , a3 , a4)
```

<a id="sym-1733178"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 1146 · function

```
expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5) const
```

AST · строки 1146–1152

```
1148 Возвращает result_of::funop6< expr const , default_domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 >::call(*this , a0 , a1 , a2 , a3 , a4 , a5)
```

<a id="sym-1733179"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 1161 · function

```
expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6) const
```

AST · строки 1161–1167

```
1163 Возвращает result_of::funop7< expr const , default_domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 , const A6 >::call(*this , a0 , a1 , a2 , a3 , a4 , a5 , a6)
```

<a id="sym-1733180"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 1176 · function

```
expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6,A7 const & a7) const
```

AST · строки 1176–1182

```
1178 Возвращает result_of::funop8< expr const , default_domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 , const A6 , const A7 >::call(*this , a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7)
```

<a id="sym-1733181"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 1191 · function

```
expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6,A7 const & a7,A8 const & a8) const
```

AST · строки 1191–1197

```
1193 Возвращает result_of::funop9< expr const , default_domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 , const A6 , const A7 , const A8 >::call(*this , a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7 , a8)
```

<a id="sym-1733182"></a>

## expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 1245 · function

```
BOOST_FORCEINLINE expr const & expr::proto_base() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1245–1248

```
1247 Возвращает *this
```

<a id="sym-1733183"></a>

## expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 1252 · function

```
BOOST_FORCEINLINE expr & expr::proto_base()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1252–1255

```
1254 Возвращает *this
```

<a id="sym-1733184"></a>

## expr::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 1261 · function

```
BOOST_FORCEINLINE expr const expr::make(A0 const & a0,A1 const & a1,A2 const & a2)
```

AST · строки 1261–1265

```
1263 Объявляет — expr that = {a0 , a1 , a2};
1264 Возвращает that
```

<a id="sym-1733185"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 1279 · function

```
BOOST_FORCEINLINE proto::expr<proto::tag::assign,list2<expr &,expr const &>,2> const expr::operator =(expr const & a)
```

AST · строки 1279–1287

```
1281 Объявляет — proto::expr< proto::tag::assign , list2<expr &, expr const &> , 2 > that = {*this, a};
1286 Возвращает that
```

<a id="sym-1733186"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 1299 · function

```
expr::operator =(A & a) const
```

AST · строки 1299–1307

```
1301 Объявляет — proto::expr< proto::tag::assign , list2<expr const &, typename result_of::as_child<A>::type> , 2 > that = {*this, proto::as_child(a)};
1306 Возвращает that
```

<a id="sym-1733187"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 1317 · function

```
expr::operator =(A const & a) const
```

AST · строки 1317–1325

```
1319 Объявляет — proto::expr< proto::tag::assign , list2<expr const &, typename result_of::as_child<A const>::type> , 2 > that = {*this, proto::as_child(a)};
1324 Возвращает that
```

<a id="sym-1733188"></a>

## expr::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 1337 · function

```
expr::operator [](A & a) const
```

AST · строки 1337–1345

```
1339 Объявляет — proto::expr< proto::tag::subscript , list2<expr const &, typename result_of::as_child<A>::type> , 2 > that = {*this, proto::as_child(a)};
1344 Возвращает that
```

<a id="sym-1733189"></a>

## expr::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 1355 · function

```
expr::operator [](A const & a) const
```

AST · строки 1355–1363

```
1357 Объявляет — proto::expr< proto::tag::subscript , list2<expr const &, typename result_of::as_child<A const>::type> , 2 > that = {*this, proto::as_child(a)};
1362 Возвращает that
```

<a id="sym-1733190"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 1376 · function

```
BOOST_FORCEINLINE proto::expr<proto::tag::function,list1<expr const &>,1> const expr::operator ()() const
```

AST · строки 1376–1380

```
1378 Объявляет — proto::expr<proto::tag::function, list1<expr const &>, 1> that = {*this};
1379 Возвращает that
```

<a id="sym-1733191"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 1389 · function

```
BOOST_FORCEINLINE typename result_of::funop1<expr const,default_domain,const A0>::type const expr::operator ()(A0 const & a0) const
```

AST · строки 1389–1395

```
1391 Возвращает result_of::funop1< expr const , default_domain , const A0 >::call(*this , a0)
```

<a id="sym-1733192"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 1404 · function

```
BOOST_FORCEINLINE typename result_of::funop2<expr const,default_domain,const A0,const A1>::type const expr::operator ()(A0 const & a0,A1 const & a1) const
```

AST · строки 1404–1410

```
1406 Возвращает result_of::funop2< expr const , default_domain , const A0 , const A1 >::call(*this , a0 , a1)
```

<a id="sym-1733193"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 1419 · function

```
BOOST_FORCEINLINE typename result_of::funop3<expr const,default_domain,const A0,const A1,const A2>::type const expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2) const
```

AST · строки 1419–1425

```
1421 Возвращает result_of::funop3< expr const , default_domain , const A0 , const A1 , const A2 >::call(*this , a0 , a1 , a2)
```

<a id="sym-1733194"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 1434 · function

```
BOOST_FORCEINLINE typename result_of::funop4<expr const,default_domain,const A0,const A1,const A2,const A3>::type const expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3) const
```

AST · строки 1434–1440

```
1436 Возвращает result_of::funop4< expr const , default_domain , const A0 , const A1 , const A2 , const A3 >::call(*this , a0 , a1 , a2 , a3)
```

<a id="sym-1733195"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 1449 · function

```
BOOST_FORCEINLINE typename result_of::funop5<expr const,default_domain,const A0,const A1,const A2,const A3,const A4>::type const expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4) const
```

AST · строки 1449–1455

```
1451 Возвращает result_of::funop5< expr const , default_domain , const A0 , const A1 , const A2 , const A3 , const A4 >::call(*this , a0 , a1 , a2 , a3 , a4)
```

<a id="sym-1733196"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 1464 · function

```
expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5) const
```

AST · строки 1464–1470

```
1466 Возвращает result_of::funop6< expr const , default_domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 >::call(*this , a0 , a1 , a2 , a3 , a4 , a5)
```

<a id="sym-1733197"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 1479 · function

```
expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6) const
```

AST · строки 1479–1485

```
1481 Возвращает result_of::funop7< expr const , default_domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 , const A6 >::call(*this , a0 , a1 , a2 , a3 , a4 , a5 , a6)
```

<a id="sym-1733198"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 1494 · function

```
expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6,A7 const & a7) const
```

AST · строки 1494–1500

```
1496 Возвращает result_of::funop8< expr const , default_domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 , const A6 , const A7 >::call(*this , a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7)
```

<a id="sym-1733199"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 1509 · function

```
expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6,A7 const & a7,A8 const & a8) const
```

AST · строки 1509–1515

```
1511 Возвращает result_of::funop9< expr const , default_domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 , const A6 , const A7 , const A8 >::call(*this , a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7 , a8)
```

<a id="sym-1733200"></a>

## expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 1563 · function

```
BOOST_FORCEINLINE expr const & expr::proto_base() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1563–1566

```
1565 Возвращает *this
```

<a id="sym-1733201"></a>

## expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 1570 · function

```
BOOST_FORCEINLINE expr & expr::proto_base()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1570–1573

```
1572 Возвращает *this
```

<a id="sym-1733202"></a>

## expr::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 1579 · function

```
BOOST_FORCEINLINE expr const expr::make(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3)
```

AST · строки 1579–1583

```
1581 Объявляет — expr that = {a0 , a1 , a2 , a3};
1582 Возвращает that
```

<a id="sym-1733203"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 1597 · function

```
BOOST_FORCEINLINE proto::expr<proto::tag::assign,list2<expr &,expr const &>,2> const expr::operator =(expr const & a)
```

AST · строки 1597–1605

```
1599 Объявляет — proto::expr< proto::tag::assign , list2<expr &, expr const &> , 2 > that = {*this, a};
1604 Возвращает that
```

<a id="sym-1733204"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 1617 · function

```
expr::operator =(A & a) const
```

AST · строки 1617–1625

```
1619 Объявляет — proto::expr< proto::tag::assign , list2<expr const &, typename result_of::as_child<A>::type> , 2 > that = {*this, proto::as_child(a)};
1624 Возвращает that
```

<a id="sym-1733205"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 1635 · function

```
expr::operator =(A const & a) const
```

AST · строки 1635–1643

```
1637 Объявляет — proto::expr< proto::tag::assign , list2<expr const &, typename result_of::as_child<A const>::type> , 2 > that = {*this, proto::as_child(a)};
1642 Возвращает that
```

<a id="sym-1733206"></a>

## expr::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 1655 · function

```
expr::operator [](A & a) const
```

AST · строки 1655–1663

```
1657 Объявляет — proto::expr< proto::tag::subscript , list2<expr const &, typename result_of::as_child<A>::type> , 2 > that = {*this, proto::as_child(a)};
1662 Возвращает that
```

<a id="sym-1733207"></a>

## expr::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 1673 · function

```
expr::operator [](A const & a) const
```

AST · строки 1673–1681

```
1675 Объявляет — proto::expr< proto::tag::subscript , list2<expr const &, typename result_of::as_child<A const>::type> , 2 > that = {*this, proto::as_child(a)};
1680 Возвращает that
```

<a id="sym-1733208"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 1694 · function

```
BOOST_FORCEINLINE proto::expr<proto::tag::function,list1<expr const &>,1> const expr::operator ()() const
```

AST · строки 1694–1698

```
1696 Объявляет — proto::expr<proto::tag::function, list1<expr const &>, 1> that = {*this};
1697 Возвращает that
```

<a id="sym-1733209"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 1707 · function

```
BOOST_FORCEINLINE typename result_of::funop1<expr const,default_domain,const A0>::type const expr::operator ()(A0 const & a0) const
```

AST · строки 1707–1713

```
1709 Возвращает result_of::funop1< expr const , default_domain , const A0 >::call(*this , a0)
```

<a id="sym-1733210"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 1722 · function

```
BOOST_FORCEINLINE typename result_of::funop2<expr const,default_domain,const A0,const A1>::type const expr::operator ()(A0 const & a0,A1 const & a1) const
```

AST · строки 1722–1728

```
1724 Возвращает result_of::funop2< expr const , default_domain , const A0 , const A1 >::call(*this , a0 , a1)
```

<a id="sym-1733211"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 1737 · function

```
BOOST_FORCEINLINE typename result_of::funop3<expr const,default_domain,const A0,const A1,const A2>::type const expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2) const
```

AST · строки 1737–1743

```
1739 Возвращает result_of::funop3< expr const , default_domain , const A0 , const A1 , const A2 >::call(*this , a0 , a1 , a2)
```

<a id="sym-1733212"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 1752 · function

```
BOOST_FORCEINLINE typename result_of::funop4<expr const,default_domain,const A0,const A1,const A2,const A3>::type const expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3) const
```

AST · строки 1752–1758

```
1754 Возвращает result_of::funop4< expr const , default_domain , const A0 , const A1 , const A2 , const A3 >::call(*this , a0 , a1 , a2 , a3)
```

<a id="sym-1733213"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 1767 · function

```
BOOST_FORCEINLINE typename result_of::funop5<expr const,default_domain,const A0,const A1,const A2,const A3,const A4>::type const expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4) const
```

AST · строки 1767–1773

```
1769 Возвращает result_of::funop5< expr const , default_domain , const A0 , const A1 , const A2 , const A3 , const A4 >::call(*this , a0 , a1 , a2 , a3 , a4)
```

<a id="sym-1733214"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 1782 · function

```
expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5) const
```

AST · строки 1782–1788

```
1784 Возвращает result_of::funop6< expr const , default_domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 >::call(*this , a0 , a1 , a2 , a3 , a4 , a5)
```

<a id="sym-1733215"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 1797 · function

```
expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6) const
```

AST · строки 1797–1803

```
1799 Возвращает result_of::funop7< expr const , default_domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 , const A6 >::call(*this , a0 , a1 , a2 , a3 , a4 , a5 , a6)
```

<a id="sym-1733216"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 1812 · function

```
expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6,A7 const & a7) const
```

AST · строки 1812–1818

```
1814 Возвращает result_of::funop8< expr const , default_domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 , const A6 , const A7 >::call(*this , a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7)
```

<a id="sym-1733217"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 1827 · function

```
expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6,A7 const & a7,A8 const & a8) const
```

AST · строки 1827–1833

```
1829 Возвращает result_of::funop9< expr const , default_domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 , const A6 , const A7 , const A8 >::call(*this , a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7 , a8)
```

<a id="sym-1733218"></a>

## expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 1881 · function

```
BOOST_FORCEINLINE expr const & expr::proto_base() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1881–1884

```
1883 Возвращает *this
```

<a id="sym-1733219"></a>

## expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 1888 · function

```
BOOST_FORCEINLINE expr & expr::proto_base()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1888–1891

```
1890 Возвращает *this
```

<a id="sym-1733220"></a>

## expr::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 1897 · function

```
BOOST_FORCEINLINE expr const expr::make(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4)
```

AST · строки 1897–1901

```
1899 Объявляет — expr that = {a0 , a1 , a2 , a3 , a4};
1900 Возвращает that
```

<a id="sym-1733221"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 1915 · function

```
BOOST_FORCEINLINE proto::expr<proto::tag::assign,list2<expr &,expr const &>,2> const expr::operator =(expr const & a)
```

AST · строки 1915–1923

```
1917 Объявляет — proto::expr< proto::tag::assign , list2<expr &, expr const &> , 2 > that = {*this, a};
1922 Возвращает that
```

<a id="sym-1733222"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 1935 · function

```
expr::operator =(A & a) const
```

AST · строки 1935–1943

```
1937 Объявляет — proto::expr< proto::tag::assign , list2<expr const &, typename result_of::as_child<A>::type> , 2 > that = {*this, proto::as_child(a)};
1942 Возвращает that
```

<a id="sym-1733223"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 1953 · function

```
expr::operator =(A const & a) const
```

AST · строки 1953–1961

```
1955 Объявляет — proto::expr< proto::tag::assign , list2<expr const &, typename result_of::as_child<A const>::type> , 2 > that = {*this, proto::as_child(a)};
1960 Возвращает that
```

<a id="sym-1733224"></a>

## expr::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 1973 · function

```
expr::operator [](A & a) const
```

AST · строки 1973–1981

```
1975 Объявляет — proto::expr< proto::tag::subscript , list2<expr const &, typename result_of::as_child<A>::type> , 2 > that = {*this, proto::as_child(a)};
1980 Возвращает that
```

<a id="sym-1733225"></a>

## expr::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 1991 · function

```
expr::operator [](A const & a) const
```

AST · строки 1991–1999

```
1993 Объявляет — proto::expr< proto::tag::subscript , list2<expr const &, typename result_of::as_child<A const>::type> , 2 > that = {*this, proto::as_child(a)};
1998 Возвращает that
```

<a id="sym-1733226"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 2012 · function

```
BOOST_FORCEINLINE proto::expr<proto::tag::function,list1<expr const &>,1> const expr::operator ()() const
```

AST · строки 2012–2016

```
2014 Объявляет — proto::expr<proto::tag::function, list1<expr const &>, 1> that = {*this};
2015 Возвращает that
```

<a id="sym-1733227"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 2025 · function

```
BOOST_FORCEINLINE typename result_of::funop1<expr const,default_domain,const A0>::type const expr::operator ()(A0 const & a0) const
```

AST · строки 2025–2031

```
2027 Возвращает result_of::funop1< expr const , default_domain , const A0 >::call(*this , a0)
```

<a id="sym-1733228"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 2040 · function

```
BOOST_FORCEINLINE typename result_of::funop2<expr const,default_domain,const A0,const A1>::type const expr::operator ()(A0 const & a0,A1 const & a1) const
```

AST · строки 2040–2046

```
2042 Возвращает result_of::funop2< expr const , default_domain , const A0 , const A1 >::call(*this , a0 , a1)
```

<a id="sym-1733229"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 2055 · function

```
BOOST_FORCEINLINE typename result_of::funop3<expr const,default_domain,const A0,const A1,const A2>::type const expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2) const
```

AST · строки 2055–2061

```
2057 Возвращает result_of::funop3< expr const , default_domain , const A0 , const A1 , const A2 >::call(*this , a0 , a1 , a2)
```

<a id="sym-1733230"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 2070 · function

```
BOOST_FORCEINLINE typename result_of::funop4<expr const,default_domain,const A0,const A1,const A2,const A3>::type const expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3) const
```

AST · строки 2070–2076

```
2072 Возвращает result_of::funop4< expr const , default_domain , const A0 , const A1 , const A2 , const A3 >::call(*this , a0 , a1 , a2 , a3)
```

<a id="sym-1733231"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 2085 · function

```
BOOST_FORCEINLINE typename result_of::funop5<expr const,default_domain,const A0,const A1,const A2,const A3,const A4>::type const expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4) const
```

AST · строки 2085–2091

```
2087 Возвращает result_of::funop5< expr const , default_domain , const A0 , const A1 , const A2 , const A3 , const A4 >::call(*this , a0 , a1 , a2 , a3 , a4)
```

<a id="sym-1733232"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 2100 · function

```
expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5) const
```

AST · строки 2100–2106

```
2102 Возвращает result_of::funop6< expr const , default_domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 >::call(*this , a0 , a1 , a2 , a3 , a4 , a5)
```

<a id="sym-1733233"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 2115 · function

```
expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6) const
```

AST · строки 2115–2121

```
2117 Возвращает result_of::funop7< expr const , default_domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 , const A6 >::call(*this , a0 , a1 , a2 , a3 , a4 , a5 , a6)
```

<a id="sym-1733234"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 2130 · function

```
expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6,A7 const & a7) const
```

AST · строки 2130–2136

```
2132 Возвращает result_of::funop8< expr const , default_domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 , const A6 , const A7 >::call(*this , a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7)
```

<a id="sym-1733235"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 2145 · function

```
expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6,A7 const & a7,A8 const & a8) const
```

AST · строки 2145–2151

```
2147 Возвращает result_of::funop9< expr const , default_domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 , const A6 , const A7 , const A8 >::call(*this , a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7 , a8)
```

<a id="sym-1733236"></a>

## expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 2199 · function

```
BOOST_FORCEINLINE expr const & expr::proto_base() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 2199–2202

```
2201 Возвращает *this
```

<a id="sym-1733237"></a>

## expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 2206 · function

```
BOOST_FORCEINLINE expr & expr::proto_base()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 2206–2209

```
2208 Возвращает *this
```

<a id="sym-1733238"></a>

## expr::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 2215 · function

```
BOOST_FORCEINLINE expr const expr::make(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5)
```

AST · строки 2215–2219

```
2217 Объявляет — expr that = {a0 , a1 , a2 , a3 , a4 , a5};
2218 Возвращает that
```

<a id="sym-1733239"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 2233 · function

```
BOOST_FORCEINLINE proto::expr<proto::tag::assign,list2<expr &,expr const &>,2> const expr::operator =(expr const & a)
```

AST · строки 2233–2241

```
2235 Объявляет — proto::expr< proto::tag::assign , list2<expr &, expr const &> , 2 > that = {*this, a};
2240 Возвращает that
```

<a id="sym-1733240"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 2253 · function

```
expr::operator =(A & a) const
```

AST · строки 2253–2261

```
2255 Объявляет — proto::expr< proto::tag::assign , list2<expr const &, typename result_of::as_child<A>::type> , 2 > that = {*this, proto::as_child(a)};
2260 Возвращает that
```

<a id="sym-1733241"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 2271 · function

```
expr::operator =(A const & a) const
```

AST · строки 2271–2279

```
2273 Объявляет — proto::expr< proto::tag::assign , list2<expr const &, typename result_of::as_child<A const>::type> , 2 > that = {*this, proto::as_child(a)};
2278 Возвращает that
```

<a id="sym-1733242"></a>

## expr::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 2291 · function

```
expr::operator [](A & a) const
```

AST · строки 2291–2299

```
2293 Объявляет — proto::expr< proto::tag::subscript , list2<expr const &, typename result_of::as_child<A>::type> , 2 > that = {*this, proto::as_child(a)};
2298 Возвращает that
```

<a id="sym-1733243"></a>

## expr::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 2309 · function

```
expr::operator [](A const & a) const
```

AST · строки 2309–2317

```
2311 Объявляет — proto::expr< proto::tag::subscript , list2<expr const &, typename result_of::as_child<A const>::type> , 2 > that = {*this, proto::as_child(a)};
2316 Возвращает that
```

<a id="sym-1733244"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 2330 · function

```
BOOST_FORCEINLINE proto::expr<proto::tag::function,list1<expr const &>,1> const expr::operator ()() const
```

AST · строки 2330–2334

```
2332 Объявляет — proto::expr<proto::tag::function, list1<expr const &>, 1> that = {*this};
2333 Возвращает that
```

<a id="sym-1733245"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 2343 · function

```
BOOST_FORCEINLINE typename result_of::funop1<expr const,default_domain,const A0>::type const expr::operator ()(A0 const & a0) const
```

AST · строки 2343–2349

```
2345 Возвращает result_of::funop1< expr const , default_domain , const A0 >::call(*this , a0)
```

<a id="sym-1733246"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 2358 · function

```
BOOST_FORCEINLINE typename result_of::funop2<expr const,default_domain,const A0,const A1>::type const expr::operator ()(A0 const & a0,A1 const & a1) const
```

AST · строки 2358–2364

```
2360 Возвращает result_of::funop2< expr const , default_domain , const A0 , const A1 >::call(*this , a0 , a1)
```

<a id="sym-1733247"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 2373 · function

```
BOOST_FORCEINLINE typename result_of::funop3<expr const,default_domain,const A0,const A1,const A2>::type const expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2) const
```

AST · строки 2373–2379

```
2375 Возвращает result_of::funop3< expr const , default_domain , const A0 , const A1 , const A2 >::call(*this , a0 , a1 , a2)
```

<a id="sym-1733248"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 2388 · function

```
BOOST_FORCEINLINE typename result_of::funop4<expr const,default_domain,const A0,const A1,const A2,const A3>::type const expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3) const
```

AST · строки 2388–2394

```
2390 Возвращает result_of::funop4< expr const , default_domain , const A0 , const A1 , const A2 , const A3 >::call(*this , a0 , a1 , a2 , a3)
```

<a id="sym-1733249"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 2403 · function

```
BOOST_FORCEINLINE typename result_of::funop5<expr const,default_domain,const A0,const A1,const A2,const A3,const A4>::type const expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4) const
```

AST · строки 2403–2409

```
2405 Возвращает result_of::funop5< expr const , default_domain , const A0 , const A1 , const A2 , const A3 , const A4 >::call(*this , a0 , a1 , a2 , a3 , a4)
```

<a id="sym-1733250"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 2418 · function

```
expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5) const
```

AST · строки 2418–2424

```
2420 Возвращает result_of::funop6< expr const , default_domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 >::call(*this , a0 , a1 , a2 , a3 , a4 , a5)
```

<a id="sym-1733251"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 2433 · function

```
expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6) const
```

AST · строки 2433–2439

```
2435 Возвращает result_of::funop7< expr const , default_domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 , const A6 >::call(*this , a0 , a1 , a2 , a3 , a4 , a5 , a6)
```

<a id="sym-1733252"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 2448 · function

```
expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6,A7 const & a7) const
```

AST · строки 2448–2454

```
2450 Возвращает result_of::funop8< expr const , default_domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 , const A6 , const A7 >::call(*this , a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7)
```

<a id="sym-1733253"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 2463 · function

```
expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6,A7 const & a7,A8 const & a8) const
```

AST · строки 2463–2469

```
2465 Возвращает result_of::funop9< expr const , default_domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 , const A6 , const A7 , const A8 >::call(*this , a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7 , a8)
```

<a id="sym-1733254"></a>

## expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 2517 · function

```
BOOST_FORCEINLINE expr const & expr::proto_base() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 2517–2520

```
2519 Возвращает *this
```

<a id="sym-1733255"></a>

## expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 2524 · function

```
BOOST_FORCEINLINE expr & expr::proto_base()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 2524–2527

```
2526 Возвращает *this
```

<a id="sym-1733256"></a>

## expr::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 2533 · function

```
BOOST_FORCEINLINE expr const expr::make(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6)
```

AST · строки 2533–2537

```
2535 Объявляет — expr that = {a0 , a1 , a2 , a3 , a4 , a5 , a6};
2536 Возвращает that
```

<a id="sym-1733257"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 2551 · function

```
BOOST_FORCEINLINE proto::expr<proto::tag::assign,list2<expr &,expr const &>,2> const expr::operator =(expr const & a)
```

AST · строки 2551–2559

```
2553 Объявляет — proto::expr< proto::tag::assign , list2<expr &, expr const &> , 2 > that = {*this, a};
2558 Возвращает that
```

<a id="sym-1733258"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 2571 · function

```
expr::operator =(A & a) const
```

AST · строки 2571–2579

```
2573 Объявляет — proto::expr< proto::tag::assign , list2<expr const &, typename result_of::as_child<A>::type> , 2 > that = {*this, proto::as_child(a)};
2578 Возвращает that
```

<a id="sym-1733259"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 2589 · function

```
expr::operator =(A const & a) const
```

AST · строки 2589–2597

```
2591 Объявляет — proto::expr< proto::tag::assign , list2<expr const &, typename result_of::as_child<A const>::type> , 2 > that = {*this, proto::as_child(a)};
2596 Возвращает that
```

<a id="sym-1733260"></a>

## expr::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 2609 · function

```
expr::operator [](A & a) const
```

AST · строки 2609–2617

```
2611 Объявляет — proto::expr< proto::tag::subscript , list2<expr const &, typename result_of::as_child<A>::type> , 2 > that = {*this, proto::as_child(a)};
2616 Возвращает that
```

<a id="sym-1733261"></a>

## expr::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 2627 · function

```
expr::operator [](A const & a) const
```

AST · строки 2627–2635

```
2629 Объявляет — proto::expr< proto::tag::subscript , list2<expr const &, typename result_of::as_child<A const>::type> , 2 > that = {*this, proto::as_child(a)};
2634 Возвращает that
```

<a id="sym-1733262"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 2648 · function

```
BOOST_FORCEINLINE proto::expr<proto::tag::function,list1<expr const &>,1> const expr::operator ()() const
```

AST · строки 2648–2652

```
2650 Объявляет — proto::expr<proto::tag::function, list1<expr const &>, 1> that = {*this};
2651 Возвращает that
```

<a id="sym-1733263"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 2661 · function

```
BOOST_FORCEINLINE typename result_of::funop1<expr const,default_domain,const A0>::type const expr::operator ()(A0 const & a0) const
```

AST · строки 2661–2667

```
2663 Возвращает result_of::funop1< expr const , default_domain , const A0 >::call(*this , a0)
```

<a id="sym-1733264"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 2676 · function

```
BOOST_FORCEINLINE typename result_of::funop2<expr const,default_domain,const A0,const A1>::type const expr::operator ()(A0 const & a0,A1 const & a1) const
```

AST · строки 2676–2682

```
2678 Возвращает result_of::funop2< expr const , default_domain , const A0 , const A1 >::call(*this , a0 , a1)
```

<a id="sym-1733265"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 2691 · function

```
BOOST_FORCEINLINE typename result_of::funop3<expr const,default_domain,const A0,const A1,const A2>::type const expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2) const
```

AST · строки 2691–2697

```
2693 Возвращает result_of::funop3< expr const , default_domain , const A0 , const A1 , const A2 >::call(*this , a0 , a1 , a2)
```

<a id="sym-1733266"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 2706 · function

```
BOOST_FORCEINLINE typename result_of::funop4<expr const,default_domain,const A0,const A1,const A2,const A3>::type const expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3) const
```

AST · строки 2706–2712

```
2708 Возвращает result_of::funop4< expr const , default_domain , const A0 , const A1 , const A2 , const A3 >::call(*this , a0 , a1 , a2 , a3)
```

<a id="sym-1733267"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 2721 · function

```
BOOST_FORCEINLINE typename result_of::funop5<expr const,default_domain,const A0,const A1,const A2,const A3,const A4>::type const expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4) const
```

AST · строки 2721–2727

```
2723 Возвращает result_of::funop5< expr const , default_domain , const A0 , const A1 , const A2 , const A3 , const A4 >::call(*this , a0 , a1 , a2 , a3 , a4)
```

<a id="sym-1733268"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 2736 · function

```
expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5) const
```

AST · строки 2736–2742

```
2738 Возвращает result_of::funop6< expr const , default_domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 >::call(*this , a0 , a1 , a2 , a3 , a4 , a5)
```

<a id="sym-1733269"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 2751 · function

```
expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6) const
```

AST · строки 2751–2757

```
2753 Возвращает result_of::funop7< expr const , default_domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 , const A6 >::call(*this , a0 , a1 , a2 , a3 , a4 , a5 , a6)
```

<a id="sym-1733270"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 2766 · function

```
expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6,A7 const & a7) const
```

AST · строки 2766–2772

```
2768 Возвращает result_of::funop8< expr const , default_domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 , const A6 , const A7 >::call(*this , a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7)
```

<a id="sym-1733271"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 2781 · function

```
expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6,A7 const & a7,A8 const & a8) const
```

AST · строки 2781–2787

```
2783 Возвращает result_of::funop9< expr const , default_domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 , const A6 , const A7 , const A8 >::call(*this , a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7 , a8)
```

<a id="sym-1733272"></a>

## expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 2835 · function

```
BOOST_FORCEINLINE expr const & expr::proto_base() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 2835–2838

```
2837 Возвращает *this
```

<a id="sym-1733273"></a>

## expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 2842 · function

```
BOOST_FORCEINLINE expr & expr::proto_base()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 2842–2845

```
2844 Возвращает *this
```

<a id="sym-1733274"></a>

## expr::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 2851 · function

```
BOOST_FORCEINLINE expr const expr::make(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6,A7 const & a7)
```

AST · строки 2851–2855

```
2853 Объявляет — expr that = {a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7};
2854 Возвращает that
```

<a id="sym-1733275"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 2869 · function

```
BOOST_FORCEINLINE proto::expr<proto::tag::assign,list2<expr &,expr const &>,2> const expr::operator =(expr const & a)
```

AST · строки 2869–2877

```
2871 Объявляет — proto::expr< proto::tag::assign , list2<expr &, expr const &> , 2 > that = {*this, a};
2876 Возвращает that
```

<a id="sym-1733276"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 2889 · function

```
expr::operator =(A & a) const
```

AST · строки 2889–2897

```
2891 Объявляет — proto::expr< proto::tag::assign , list2<expr const &, typename result_of::as_child<A>::type> , 2 > that = {*this, proto::as_child(a)};
2896 Возвращает that
```

<a id="sym-1733277"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 2907 · function

```
expr::operator =(A const & a) const
```

AST · строки 2907–2915

```
2909 Объявляет — proto::expr< proto::tag::assign , list2<expr const &, typename result_of::as_child<A const>::type> , 2 > that = {*this, proto::as_child(a)};
2914 Возвращает that
```

<a id="sym-1733278"></a>

## expr::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 2927 · function

```
expr::operator [](A & a) const
```

AST · строки 2927–2935

```
2929 Объявляет — proto::expr< proto::tag::subscript , list2<expr const &, typename result_of::as_child<A>::type> , 2 > that = {*this, proto::as_child(a)};
2934 Возвращает that
```

<a id="sym-1733279"></a>

## expr::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 2945 · function

```
expr::operator [](A const & a) const
```

AST · строки 2945–2953

```
2947 Объявляет — proto::expr< proto::tag::subscript , list2<expr const &, typename result_of::as_child<A const>::type> , 2 > that = {*this, proto::as_child(a)};
2952 Возвращает that
```

<a id="sym-1733280"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 2966 · function

```
BOOST_FORCEINLINE proto::expr<proto::tag::function,list1<expr const &>,1> const expr::operator ()() const
```

AST · строки 2966–2970

```
2968 Объявляет — proto::expr<proto::tag::function, list1<expr const &>, 1> that = {*this};
2969 Возвращает that
```

<a id="sym-1733281"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 2979 · function

```
BOOST_FORCEINLINE typename result_of::funop1<expr const,default_domain,const A0>::type const expr::operator ()(A0 const & a0) const
```

AST · строки 2979–2985

```
2981 Возвращает result_of::funop1< expr const , default_domain , const A0 >::call(*this , a0)
```

<a id="sym-1733282"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 2994 · function

```
BOOST_FORCEINLINE typename result_of::funop2<expr const,default_domain,const A0,const A1>::type const expr::operator ()(A0 const & a0,A1 const & a1) const
```

AST · строки 2994–3000

```
2996 Возвращает result_of::funop2< expr const , default_domain , const A0 , const A1 >::call(*this , a0 , a1)
```

<a id="sym-1733283"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 3009 · function

```
BOOST_FORCEINLINE typename result_of::funop3<expr const,default_domain,const A0,const A1,const A2>::type const expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2) const
```

AST · строки 3009–3015

```
3011 Возвращает result_of::funop3< expr const , default_domain , const A0 , const A1 , const A2 >::call(*this , a0 , a1 , a2)
```

<a id="sym-1733284"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 3024 · function

```
BOOST_FORCEINLINE typename result_of::funop4<expr const,default_domain,const A0,const A1,const A2,const A3>::type const expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3) const
```

AST · строки 3024–3030

```
3026 Возвращает result_of::funop4< expr const , default_domain , const A0 , const A1 , const A2 , const A3 >::call(*this , a0 , a1 , a2 , a3)
```

<a id="sym-1733285"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 3039 · function

```
BOOST_FORCEINLINE typename result_of::funop5<expr const,default_domain,const A0,const A1,const A2,const A3,const A4>::type const expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4) const
```

AST · строки 3039–3045

```
3041 Возвращает result_of::funop5< expr const , default_domain , const A0 , const A1 , const A2 , const A3 , const A4 >::call(*this , a0 , a1 , a2 , a3 , a4)
```

<a id="sym-1733286"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 3054 · function

```
expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5) const
```

AST · строки 3054–3060

```
3056 Возвращает result_of::funop6< expr const , default_domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 >::call(*this , a0 , a1 , a2 , a3 , a4 , a5)
```

<a id="sym-1733287"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 3069 · function

```
expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6) const
```

AST · строки 3069–3075

```
3071 Возвращает result_of::funop7< expr const , default_domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 , const A6 >::call(*this , a0 , a1 , a2 , a3 , a4 , a5 , a6)
```

<a id="sym-1733288"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 3084 · function

```
expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6,A7 const & a7) const
```

AST · строки 3084–3090

```
3086 Возвращает result_of::funop8< expr const , default_domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 , const A6 , const A7 >::call(*this , a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7)
```

<a id="sym-1733289"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 3099 · function

```
expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6,A7 const & a7,A8 const & a8) const
```

AST · строки 3099–3105

```
3101 Возвращает result_of::funop9< expr const , default_domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 , const A6 , const A7 , const A8 >::call(*this , a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7 , a8)
```

<a id="sym-1733290"></a>

## expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 3153 · function

```
BOOST_FORCEINLINE expr const & expr::proto_base() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 3153–3156

```
3155 Возвращает *this
```

<a id="sym-1733291"></a>

## expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 3160 · function

```
BOOST_FORCEINLINE expr & expr::proto_base()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 3160–3163

```
3162 Возвращает *this
```

<a id="sym-1733292"></a>

## expr::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 3169 · function

```
BOOST_FORCEINLINE expr const expr::make(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6,A7 const & a7,A8 const & a8)
```

AST · строки 3169–3173

```
3171 Объявляет — expr that = {a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7 , a8};
3172 Возвращает that
```

<a id="sym-1733293"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 3187 · function

```
BOOST_FORCEINLINE proto::expr<proto::tag::assign,list2<expr &,expr const &>,2> const expr::operator =(expr const & a)
```

AST · строки 3187–3195

```
3189 Объявляет — proto::expr< proto::tag::assign , list2<expr &, expr const &> , 2 > that = {*this, a};
3194 Возвращает that
```

<a id="sym-1733294"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 3207 · function

```
expr::operator =(A & a) const
```

AST · строки 3207–3215

```
3209 Объявляет — proto::expr< proto::tag::assign , list2<expr const &, typename result_of::as_child<A>::type> , 2 > that = {*this, proto::as_child(a)};
3214 Возвращает that
```

<a id="sym-1733295"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 3225 · function

```
expr::operator =(A const & a) const
```

AST · строки 3225–3233

```
3227 Объявляет — proto::expr< proto::tag::assign , list2<expr const &, typename result_of::as_child<A const>::type> , 2 > that = {*this, proto::as_child(a)};
3232 Возвращает that
```

<a id="sym-1733296"></a>

## expr::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 3245 · function

```
expr::operator [](A & a) const
```

AST · строки 3245–3253

```
3247 Объявляет — proto::expr< proto::tag::subscript , list2<expr const &, typename result_of::as_child<A>::type> , 2 > that = {*this, proto::as_child(a)};
3252 Возвращает that
```

<a id="sym-1733297"></a>

## expr::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 3263 · function

```
expr::operator [](A const & a) const
```

AST · строки 3263–3271

```
3265 Объявляет — proto::expr< proto::tag::subscript , list2<expr const &, typename result_of::as_child<A const>::type> , 2 > that = {*this, proto::as_child(a)};
3270 Возвращает that
```

<a id="sym-1733298"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 3284 · function

```
BOOST_FORCEINLINE proto::expr<proto::tag::function,list1<expr const &>,1> const expr::operator ()() const
```

AST · строки 3284–3288

```
3286 Объявляет — proto::expr<proto::tag::function, list1<expr const &>, 1> that = {*this};
3287 Возвращает that
```

<a id="sym-1733299"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 3297 · function

```
BOOST_FORCEINLINE typename result_of::funop1<expr const,default_domain,const A0>::type const expr::operator ()(A0 const & a0) const
```

AST · строки 3297–3303

```
3299 Возвращает result_of::funop1< expr const , default_domain , const A0 >::call(*this , a0)
```

<a id="sym-1733300"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 3312 · function

```
BOOST_FORCEINLINE typename result_of::funop2<expr const,default_domain,const A0,const A1>::type const expr::operator ()(A0 const & a0,A1 const & a1) const
```

AST · строки 3312–3318

```
3314 Возвращает result_of::funop2< expr const , default_domain , const A0 , const A1 >::call(*this , a0 , a1)
```

<a id="sym-1733301"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 3327 · function

```
BOOST_FORCEINLINE typename result_of::funop3<expr const,default_domain,const A0,const A1,const A2>::type const expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2) const
```

AST · строки 3327–3333

```
3329 Возвращает result_of::funop3< expr const , default_domain , const A0 , const A1 , const A2 >::call(*this , a0 , a1 , a2)
```

<a id="sym-1733302"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 3342 · function

```
BOOST_FORCEINLINE typename result_of::funop4<expr const,default_domain,const A0,const A1,const A2,const A3>::type const expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3) const
```

AST · строки 3342–3348

```
3344 Возвращает result_of::funop4< expr const , default_domain , const A0 , const A1 , const A2 , const A3 >::call(*this , a0 , a1 , a2 , a3)
```

<a id="sym-1733303"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 3357 · function

```
BOOST_FORCEINLINE typename result_of::funop5<expr const,default_domain,const A0,const A1,const A2,const A3,const A4>::type const expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4) const
```

AST · строки 3357–3363

```
3359 Возвращает result_of::funop5< expr const , default_domain , const A0 , const A1 , const A2 , const A3 , const A4 >::call(*this , a0 , a1 , a2 , a3 , a4)
```

<a id="sym-1733304"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 3372 · function

```
expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5) const
```

AST · строки 3372–3378

```
3374 Возвращает result_of::funop6< expr const , default_domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 >::call(*this , a0 , a1 , a2 , a3 , a4 , a5)
```

<a id="sym-1733305"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 3387 · function

```
expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6) const
```

AST · строки 3387–3393

```
3389 Возвращает result_of::funop7< expr const , default_domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 , const A6 >::call(*this , a0 , a1 , a2 , a3 , a4 , a5 , a6)
```

<a id="sym-1733306"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 3402 · function

```
expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6,A7 const & a7) const
```

AST · строки 3402–3408

```
3404 Возвращает result_of::funop8< expr const , default_domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 , const A6 , const A7 >::call(*this , a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7)
```

<a id="sym-1733307"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 3417 · function

```
expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6,A7 const & a7,A8 const & a8) const
```

AST · строки 3417–3423

```
3419 Возвращает result_of::funop9< expr const , default_domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 , const A6 , const A7 , const A8 >::call(*this , a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7 , a8)
```

<a id="sym-1733308"></a>

## expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 3471 · function

```
BOOST_FORCEINLINE expr const & expr::proto_base() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 3471–3474

```
3473 Возвращает *this
```

<a id="sym-1733309"></a>

## expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 3478 · function

```
BOOST_FORCEINLINE expr & expr::proto_base()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 3478–3481

```
3480 Возвращает *this
```

<a id="sym-1733310"></a>

## expr::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 3487 · function

```
BOOST_FORCEINLINE expr const expr::make(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6,A7 const & a7,A8 const & a8,A9 const & a9)
```

AST · строки 3487–3491

```
3489 Объявляет — expr that = {a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7 , a8 , a9};
3490 Возвращает that
```

<a id="sym-1733311"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 3505 · function

```
BOOST_FORCEINLINE proto::expr<proto::tag::assign,list2<expr &,expr const &>,2> const expr::operator =(expr const & a)
```

AST · строки 3505–3513

```
3507 Объявляет — proto::expr< proto::tag::assign , list2<expr &, expr const &> , 2 > that = {*this, a};
3512 Возвращает that
```

<a id="sym-1733312"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 3525 · function

```
expr::operator =(A & a) const
```

AST · строки 3525–3533

```
3527 Объявляет — proto::expr< proto::tag::assign , list2<expr const &, typename result_of::as_child<A>::type> , 2 > that = {*this, proto::as_child(a)};
3532 Возвращает that
```

<a id="sym-1733313"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 3543 · function

```
expr::operator =(A const & a) const
```

AST · строки 3543–3551

```
3545 Объявляет — proto::expr< proto::tag::assign , list2<expr const &, typename result_of::as_child<A const>::type> , 2 > that = {*this, proto::as_child(a)};
3550 Возвращает that
```

<a id="sym-1733314"></a>

## expr::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 3563 · function

```
expr::operator [](A & a) const
```

AST · строки 3563–3571

```
3565 Объявляет — proto::expr< proto::tag::subscript , list2<expr const &, typename result_of::as_child<A>::type> , 2 > that = {*this, proto::as_child(a)};
3570 Возвращает that
```

<a id="sym-1733315"></a>

## expr::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 3581 · function

```
expr::operator [](A const & a) const
```

AST · строки 3581–3589

```
3583 Объявляет — proto::expr< proto::tag::subscript , list2<expr const &, typename result_of::as_child<A const>::type> , 2 > that = {*this, proto::as_child(a)};
3588 Возвращает that
```

<a id="sym-1733316"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 3602 · function

```
BOOST_FORCEINLINE proto::expr<proto::tag::function,list1<expr const &>,1> const expr::operator ()() const
```

AST · строки 3602–3606

```
3604 Объявляет — proto::expr<proto::tag::function, list1<expr const &>, 1> that = {*this};
3605 Возвращает that
```

<a id="sym-1733317"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 3615 · function

```
BOOST_FORCEINLINE typename result_of::funop1<expr const,default_domain,const A0>::type const expr::operator ()(A0 const & a0) const
```

AST · строки 3615–3621

```
3617 Возвращает result_of::funop1< expr const , default_domain , const A0 >::call(*this , a0)
```

<a id="sym-1733318"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 3630 · function

```
BOOST_FORCEINLINE typename result_of::funop2<expr const,default_domain,const A0,const A1>::type const expr::operator ()(A0 const & a0,A1 const & a1) const
```

AST · строки 3630–3636

```
3632 Возвращает result_of::funop2< expr const , default_domain , const A0 , const A1 >::call(*this , a0 , a1)
```

<a id="sym-1733319"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 3645 · function

```
BOOST_FORCEINLINE typename result_of::funop3<expr const,default_domain,const A0,const A1,const A2>::type const expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2) const
```

AST · строки 3645–3651

```
3647 Возвращает result_of::funop3< expr const , default_domain , const A0 , const A1 , const A2 >::call(*this , a0 , a1 , a2)
```

<a id="sym-1733320"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 3660 · function

```
BOOST_FORCEINLINE typename result_of::funop4<expr const,default_domain,const A0,const A1,const A2,const A3>::type const expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3) const
```

AST · строки 3660–3666

```
3662 Возвращает result_of::funop4< expr const , default_domain , const A0 , const A1 , const A2 , const A3 >::call(*this , a0 , a1 , a2 , a3)
```

<a id="sym-1733321"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 3675 · function

```
BOOST_FORCEINLINE typename result_of::funop5<expr const,default_domain,const A0,const A1,const A2,const A3,const A4>::type const expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4) const
```

AST · строки 3675–3681

```
3677 Возвращает result_of::funop5< expr const , default_domain , const A0 , const A1 , const A2 , const A3 , const A4 >::call(*this , a0 , a1 , a2 , a3 , a4)
```

<a id="sym-1733322"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 3690 · function

```
expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5) const
```

AST · строки 3690–3696

```
3692 Возвращает result_of::funop6< expr const , default_domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 >::call(*this , a0 , a1 , a2 , a3 , a4 , a5)
```

<a id="sym-1733323"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 3705 · function

```
expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6) const
```

AST · строки 3705–3711

```
3707 Возвращает result_of::funop7< expr const , default_domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 , const A6 >::call(*this , a0 , a1 , a2 , a3 , a4 , a5 , a6)
```

<a id="sym-1733324"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 3720 · function

```
expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6,A7 const & a7) const
```

AST · строки 3720–3726

```
3722 Возвращает result_of::funop8< expr const , default_domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 , const A6 , const A7 >::call(*this , a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7)
```

<a id="sym-1733325"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr.hpp, строка 3735 · function

```
expr::operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6,A7 const & a7,A8 const & a8) const
```

AST · строки 3735–3741

```
3737 Возвращает result_of::funop9< expr const , default_domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 , const A6 , const A7 , const A8 >::call(*this , a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7 , a8)
```

<a id="sym-1733326"></a>

## expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 55 · function

```
BOOST_FORCEINLINE expr const & expr::proto_base() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 55–58

```
57 Возвращает *this
```

<a id="sym-1733327"></a>

## expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 62 · function

```
BOOST_FORCEINLINE expr & expr::proto_base()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 62–65

```
64 Возвращает *this
```

<a id="sym-1733328"></a>

## expr::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 71 · function

```
BOOST_FORCEINLINE expr const expr::make(A0 & a0)
```

AST · строки 71–74

```
73 Возвращает detail::make_terminal(a0, static_cast<expr *>(0), static_cast<proto_args *>(0))
```

<a id="sym-1733329"></a>

## expr::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 79 · function

```
BOOST_FORCEINLINE expr const expr::make(A0 const & a0)
```

AST · строки 79–82

```
81 Возвращает detail::make_terminal(a0, static_cast<expr *>(0), static_cast<proto_args *>(0))
```

<a id="sym-1733330"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 96 · function

```
BOOST_FORCEINLINE proto::expr<proto::tag::assign,list2<expr &,expr const &>,2> const expr::operator =(expr const & a)
```

AST · строки 96–104

```
98 Объявляет — proto::expr< proto::tag::assign , list2<expr &, expr const &> , 2 > that = {*this, a};
103 Возвращает that
```

<a id="sym-1733331"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 116 · function

```
expr::operator =(A & a) const
```

AST · строки 116–124

```
118 Объявляет — proto::expr< proto::tag::assign , list2<expr const &, typename result_of::as_child<A>::type> , 2 > that = {*this, proto::as_child(a)};
123 Возвращает that
```

<a id="sym-1733332"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 134 · function

```
expr::operator =(A const & a) const
```

AST · строки 134–142

```
136 Объявляет — proto::expr< proto::tag::assign , list2<expr const &, typename result_of::as_child<A const>::type> , 2 > that = {*this, proto::as_child(a)};
141 Возвращает that
```

<a id="sym-1733333"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 152 · function

```
BOOST_FORCEINLINE proto::expr<proto::tag::assign,list2<expr &,typename result_of::as_child<A>::type>,2> const expr::operator =(A & a)
```

AST · строки 152–160

```
154 Объявляет — proto::expr< proto::tag::assign , list2<expr &, typename result_of::as_child<A>::type> , 2 > that = {*this, proto::as_child(a)};
159 Возвращает that
```

<a id="sym-1733334"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 170 · function

```
expr::operator =(A const & a)
```

AST · строки 170–178

```
172 Объявляет — proto::expr< proto::tag::assign , list2<expr &, typename result_of::as_child<A const>::type> , 2 > that = {*this, proto::as_child(a)};
177 Возвращает that
```

<a id="sym-1733335"></a>

## expr::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 190 · function

```
expr::operator [](A & a) const
```

AST · строки 190–198

```
192 Объявляет — proto::expr< proto::tag::subscript , list2<expr const &, typename result_of::as_child<A>::type> , 2 > that = {*this, proto::as_child(a)};
197 Возвращает that
```

<a id="sym-1733336"></a>

## expr::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 208 · function

```
expr::operator [](A const & a) const
```

AST · строки 208–216

```
210 Объявляет — proto::expr< proto::tag::subscript , list2<expr const &, typename result_of::as_child<A const>::type> , 2 > that = {*this, proto::as_child(a)};
215 Возвращает that
```

<a id="sym-1733337"></a>

## expr::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 226 · function

```
BOOST_FORCEINLINE proto::expr<proto::tag::subscript,list2<expr &,typename result_of::as_child<A>::type>,2> const expr::operator [](A & a)
```

AST · строки 226–234

```
228 Объявляет — proto::expr< proto::tag::subscript , list2<expr &, typename result_of::as_child<A>::type> , 2 > that = {*this, proto::as_child(a)};
233 Возвращает that
```

<a id="sym-1733338"></a>

## expr::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 244 · function

```
expr::operator [](A const & a)
```

AST · строки 244–252

```
246 Объявляет — proto::expr< proto::tag::subscript , list2<expr &, typename result_of::as_child<A const>::type> , 2 > that = {*this, proto::as_child(a)};
251 Возвращает that
```

<a id="sym-1733339"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 269 · function

```
BOOST_FORCEINLINE typename result_of::funop<expr const (A const &...),expr,default_domain>::type const expr::operator ()(A const &...a) const
```

AST · строки 269–276

```
271 Возвращает result_of::funop< expr const(A const &...) , expr , default_domain >::call(*this, a...)
```

<a id="sym-1733340"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 286 · function

```
BOOST_FORCEINLINE typename result_of::funop<expr (A const &...),expr,default_domain>::type const expr::operator ()(A const &...a)
```

AST · строки 286–293

```
288 Возвращает result_of::funop< expr(A const &...) , expr , default_domain >::call(*this, a...)
```

<a id="sym-1733341"></a>

## expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 341 · function

```
BOOST_FORCEINLINE expr const & expr::proto_base() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 341–344

```
343 Возвращает *this
```

<a id="sym-1733342"></a>

## expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 348 · function

```
BOOST_FORCEINLINE expr & expr::proto_base()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 348–351

```
350 Возвращает *this
```

<a id="sym-1733343"></a>

## expr::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 357 · function

```
BOOST_FORCEINLINE expr const expr::make(A0 const & a0)
```

AST · строки 357–361

```
359 Объявляет — expr that = {a0};
360 Возвращает that
```

<a id="sym-1733344"></a>

## expr::operator address_of_hack_type_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 374 · function

```
BOOST_FORCEINLINE expr::operator address_of_hack_type_() const
```

Возвращает результат boost::addressof с аргументами this->child0. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 374–377

```
376 Возвращает boost::addressof(this->child0)
```

<a id="sym-1733345"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 388 · function

```
BOOST_FORCEINLINE proto::expr<proto::tag::assign,list2<expr &,expr const &>,2> const expr::operator =(expr const & a)
```

AST · строки 388–396

```
390 Объявляет — proto::expr< proto::tag::assign , list2<expr &, expr const &> , 2 > that = {*this, a};
395 Возвращает that
```

<a id="sym-1733346"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 408 · function

```
expr::operator =(A & a) const
```

AST · строки 408–416

```
410 Объявляет — proto::expr< proto::tag::assign , list2<expr const &, typename result_of::as_child<A>::type> , 2 > that = {*this, proto::as_child(a)};
415 Возвращает that
```

<a id="sym-1733347"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 426 · function

```
expr::operator =(A const & a) const
```

AST · строки 426–434

```
428 Объявляет — proto::expr< proto::tag::assign , list2<expr const &, typename result_of::as_child<A const>::type> , 2 > that = {*this, proto::as_child(a)};
433 Возвращает that
```

<a id="sym-1733348"></a>

## expr::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 446 · function

```
expr::operator [](A & a) const
```

AST · строки 446–454

```
448 Объявляет — proto::expr< proto::tag::subscript , list2<expr const &, typename result_of::as_child<A>::type> , 2 > that = {*this, proto::as_child(a)};
453 Возвращает that
```

<a id="sym-1733349"></a>

## expr::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 464 · function

```
expr::operator [](A const & a) const
```

AST · строки 464–472

```
466 Объявляет — proto::expr< proto::tag::subscript , list2<expr const &, typename result_of::as_child<A const>::type> , 2 > that = {*this, proto::as_child(a)};
471 Возвращает that
```

<a id="sym-1733350"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 489 · function

```
BOOST_FORCEINLINE typename result_of::funop<expr const (A const &...),expr,default_domain>::type const expr::operator ()(A const &...a) const
```

AST · строки 489–496

```
491 Возвращает result_of::funop< expr const(A const &...) , expr , default_domain >::call(*this, a...)
```

<a id="sym-1733351"></a>

## expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 544 · function

```
BOOST_FORCEINLINE expr const & expr::proto_base() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 544–547

```
546 Возвращает *this
```

<a id="sym-1733352"></a>

## expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 551 · function

```
BOOST_FORCEINLINE expr & expr::proto_base()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 551–554

```
553 Возвращает *this
```

<a id="sym-1733353"></a>

## expr::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 560 · function

```
BOOST_FORCEINLINE expr const expr::make(A0 const & a0,A1 const & a1)
```

AST · строки 560–564

```
562 Объявляет — expr that = {a0 , a1};
563 Возвращает that
```

<a id="sym-1733354"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 578 · function

```
BOOST_FORCEINLINE proto::expr<proto::tag::assign,list2<expr &,expr const &>,2> const expr::operator =(expr const & a)
```

AST · строки 578–586

```
580 Объявляет — proto::expr< proto::tag::assign , list2<expr &, expr const &> , 2 > that = {*this, a};
585 Возвращает that
```

<a id="sym-1733355"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 598 · function

```
expr::operator =(A & a) const
```

AST · строки 598–606

```
600 Объявляет — proto::expr< proto::tag::assign , list2<expr const &, typename result_of::as_child<A>::type> , 2 > that = {*this, proto::as_child(a)};
605 Возвращает that
```

<a id="sym-1733356"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 616 · function

```
expr::operator =(A const & a) const
```

AST · строки 616–624

```
618 Объявляет — proto::expr< proto::tag::assign , list2<expr const &, typename result_of::as_child<A const>::type> , 2 > that = {*this, proto::as_child(a)};
623 Возвращает that
```

<a id="sym-1733357"></a>

## expr::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 636 · function

```
expr::operator [](A & a) const
```

AST · строки 636–644

```
638 Объявляет — proto::expr< proto::tag::subscript , list2<expr const &, typename result_of::as_child<A>::type> , 2 > that = {*this, proto::as_child(a)};
643 Возвращает that
```

<a id="sym-1733358"></a>

## expr::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 654 · function

```
expr::operator [](A const & a) const
```

AST · строки 654–662

```
656 Объявляет — proto::expr< proto::tag::subscript , list2<expr const &, typename result_of::as_child<A const>::type> , 2 > that = {*this, proto::as_child(a)};
661 Возвращает that
```

<a id="sym-1733359"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 679 · function

```
BOOST_FORCEINLINE typename result_of::funop<expr const (A const &...),expr,default_domain>::type const expr::operator ()(A const &...a) const
```

AST · строки 679–686

```
681 Возвращает result_of::funop< expr const(A const &...) , expr , default_domain >::call(*this, a...)
```

<a id="sym-1733360"></a>

## expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 734 · function

```
BOOST_FORCEINLINE expr const & expr::proto_base() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 734–737

```
736 Возвращает *this
```

<a id="sym-1733361"></a>

## expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 741 · function

```
BOOST_FORCEINLINE expr & expr::proto_base()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 741–744

```
743 Возвращает *this
```

<a id="sym-1733362"></a>

## expr::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 750 · function

```
BOOST_FORCEINLINE expr const expr::make(A0 const & a0,A1 const & a1,A2 const & a2)
```

AST · строки 750–754

```
752 Объявляет — expr that = {a0 , a1 , a2};
753 Возвращает that
```

<a id="sym-1733363"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 768 · function

```
BOOST_FORCEINLINE proto::expr<proto::tag::assign,list2<expr &,expr const &>,2> const expr::operator =(expr const & a)
```

AST · строки 768–776

```
770 Объявляет — proto::expr< proto::tag::assign , list2<expr &, expr const &> , 2 > that = {*this, a};
775 Возвращает that
```

<a id="sym-1733364"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 788 · function

```
expr::operator =(A & a) const
```

AST · строки 788–796

```
790 Объявляет — proto::expr< proto::tag::assign , list2<expr const &, typename result_of::as_child<A>::type> , 2 > that = {*this, proto::as_child(a)};
795 Возвращает that
```

<a id="sym-1733365"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 806 · function

```
expr::operator =(A const & a) const
```

AST · строки 806–814

```
808 Объявляет — proto::expr< proto::tag::assign , list2<expr const &, typename result_of::as_child<A const>::type> , 2 > that = {*this, proto::as_child(a)};
813 Возвращает that
```

<a id="sym-1733366"></a>

## expr::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 826 · function

```
expr::operator [](A & a) const
```

AST · строки 826–834

```
828 Объявляет — proto::expr< proto::tag::subscript , list2<expr const &, typename result_of::as_child<A>::type> , 2 > that = {*this, proto::as_child(a)};
833 Возвращает that
```

<a id="sym-1733367"></a>

## expr::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 844 · function

```
expr::operator [](A const & a) const
```

AST · строки 844–852

```
846 Объявляет — proto::expr< proto::tag::subscript , list2<expr const &, typename result_of::as_child<A const>::type> , 2 > that = {*this, proto::as_child(a)};
851 Возвращает that
```

<a id="sym-1733368"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 869 · function

```
BOOST_FORCEINLINE typename result_of::funop<expr const (A const &...),expr,default_domain>::type const expr::operator ()(A const &...a) const
```

AST · строки 869–876

```
871 Возвращает result_of::funop< expr const(A const &...) , expr , default_domain >::call(*this, a...)
```

<a id="sym-1733369"></a>

## expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 924 · function

```
BOOST_FORCEINLINE expr const & expr::proto_base() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 924–927

```
926 Возвращает *this
```

<a id="sym-1733370"></a>

## expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 931 · function

```
BOOST_FORCEINLINE expr & expr::proto_base()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 931–934

```
933 Возвращает *this
```

<a id="sym-1733371"></a>

## expr::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 940 · function

```
BOOST_FORCEINLINE expr const expr::make(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3)
```

AST · строки 940–944

```
942 Объявляет — expr that = {a0 , a1 , a2 , a3};
943 Возвращает that
```

<a id="sym-1733372"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 958 · function

```
BOOST_FORCEINLINE proto::expr<proto::tag::assign,list2<expr &,expr const &>,2> const expr::operator =(expr const & a)
```

AST · строки 958–966

```
960 Объявляет — proto::expr< proto::tag::assign , list2<expr &, expr const &> , 2 > that = {*this, a};
965 Возвращает that
```

<a id="sym-1733373"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 978 · function

```
expr::operator =(A & a) const
```

AST · строки 978–986

```
980 Объявляет — proto::expr< proto::tag::assign , list2<expr const &, typename result_of::as_child<A>::type> , 2 > that = {*this, proto::as_child(a)};
985 Возвращает that
```

<a id="sym-1733374"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 996 · function

```
expr::operator =(A const & a) const
```

AST · строки 996–1004

```
998 Объявляет — proto::expr< proto::tag::assign , list2<expr const &, typename result_of::as_child<A const>::type> , 2 > that = {*this, proto::as_child(a)};
1003 Возвращает that
```

<a id="sym-1733375"></a>

## expr::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 1016 · function

```
expr::operator [](A & a) const
```

AST · строки 1016–1024

```
1018 Объявляет — proto::expr< proto::tag::subscript , list2<expr const &, typename result_of::as_child<A>::type> , 2 > that = {*this, proto::as_child(a)};
1023 Возвращает that
```

<a id="sym-1733376"></a>

## expr::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 1034 · function

```
expr::operator [](A const & a) const
```

AST · строки 1034–1042

```
1036 Объявляет — proto::expr< proto::tag::subscript , list2<expr const &, typename result_of::as_child<A const>::type> , 2 > that = {*this, proto::as_child(a)};
1041 Возвращает that
```

<a id="sym-1733377"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 1059 · function

```
BOOST_FORCEINLINE typename result_of::funop<expr const (A const &...),expr,default_domain>::type const expr::operator ()(A const &...a) const
```

AST · строки 1059–1066

```
1061 Возвращает result_of::funop< expr const(A const &...) , expr , default_domain >::call(*this, a...)
```

<a id="sym-1733378"></a>

## expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 1114 · function

```
BOOST_FORCEINLINE expr const & expr::proto_base() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1114–1117

```
1116 Возвращает *this
```

<a id="sym-1733379"></a>

## expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 1121 · function

```
BOOST_FORCEINLINE expr & expr::proto_base()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1121–1124

```
1123 Возвращает *this
```

<a id="sym-1733380"></a>

## expr::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 1130 · function

```
BOOST_FORCEINLINE expr const expr::make(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4)
```

AST · строки 1130–1134

```
1132 Объявляет — expr that = {a0 , a1 , a2 , a3 , a4};
1133 Возвращает that
```

<a id="sym-1733381"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 1148 · function

```
BOOST_FORCEINLINE proto::expr<proto::tag::assign,list2<expr &,expr const &>,2> const expr::operator =(expr const & a)
```

AST · строки 1148–1156

```
1150 Объявляет — proto::expr< proto::tag::assign , list2<expr &, expr const &> , 2 > that = {*this, a};
1155 Возвращает that
```

<a id="sym-1733382"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 1168 · function

```
expr::operator =(A & a) const
```

AST · строки 1168–1176

```
1170 Объявляет — proto::expr< proto::tag::assign , list2<expr const &, typename result_of::as_child<A>::type> , 2 > that = {*this, proto::as_child(a)};
1175 Возвращает that
```

<a id="sym-1733383"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 1186 · function

```
expr::operator =(A const & a) const
```

AST · строки 1186–1194

```
1188 Объявляет — proto::expr< proto::tag::assign , list2<expr const &, typename result_of::as_child<A const>::type> , 2 > that = {*this, proto::as_child(a)};
1193 Возвращает that
```

<a id="sym-1733384"></a>

## expr::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 1206 · function

```
expr::operator [](A & a) const
```

AST · строки 1206–1214

```
1208 Объявляет — proto::expr< proto::tag::subscript , list2<expr const &, typename result_of::as_child<A>::type> , 2 > that = {*this, proto::as_child(a)};
1213 Возвращает that
```

<a id="sym-1733385"></a>

## expr::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 1224 · function

```
expr::operator [](A const & a) const
```

AST · строки 1224–1232

```
1226 Объявляет — proto::expr< proto::tag::subscript , list2<expr const &, typename result_of::as_child<A const>::type> , 2 > that = {*this, proto::as_child(a)};
1231 Возвращает that
```

<a id="sym-1733386"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 1249 · function

```
BOOST_FORCEINLINE typename result_of::funop<expr const (A const &...),expr,default_domain>::type const expr::operator ()(A const &...a) const
```

AST · строки 1249–1256

```
1251 Возвращает result_of::funop< expr const(A const &...) , expr , default_domain >::call(*this, a...)
```

<a id="sym-1733387"></a>

## expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 1304 · function

```
BOOST_FORCEINLINE expr const & expr::proto_base() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1304–1307

```
1306 Возвращает *this
```

<a id="sym-1733388"></a>

## expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 1311 · function

```
BOOST_FORCEINLINE expr & expr::proto_base()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1311–1314

```
1313 Возвращает *this
```

<a id="sym-1733389"></a>

## expr::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 1320 · function

```
BOOST_FORCEINLINE expr const expr::make(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5)
```

AST · строки 1320–1324

```
1322 Объявляет — expr that = {a0 , a1 , a2 , a3 , a4 , a5};
1323 Возвращает that
```

<a id="sym-1733390"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 1338 · function

```
BOOST_FORCEINLINE proto::expr<proto::tag::assign,list2<expr &,expr const &>,2> const expr::operator =(expr const & a)
```

AST · строки 1338–1346

```
1340 Объявляет — proto::expr< proto::tag::assign , list2<expr &, expr const &> , 2 > that = {*this, a};
1345 Возвращает that
```

<a id="sym-1733391"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 1358 · function

```
expr::operator =(A & a) const
```

AST · строки 1358–1366

```
1360 Объявляет — proto::expr< proto::tag::assign , list2<expr const &, typename result_of::as_child<A>::type> , 2 > that = {*this, proto::as_child(a)};
1365 Возвращает that
```

<a id="sym-1733392"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 1376 · function

```
expr::operator =(A const & a) const
```

AST · строки 1376–1384

```
1378 Объявляет — proto::expr< proto::tag::assign , list2<expr const &, typename result_of::as_child<A const>::type> , 2 > that = {*this, proto::as_child(a)};
1383 Возвращает that
```

<a id="sym-1733393"></a>

## expr::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 1396 · function

```
expr::operator [](A & a) const
```

AST · строки 1396–1404

```
1398 Объявляет — proto::expr< proto::tag::subscript , list2<expr const &, typename result_of::as_child<A>::type> , 2 > that = {*this, proto::as_child(a)};
1403 Возвращает that
```

<a id="sym-1733394"></a>

## expr::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 1414 · function

```
expr::operator [](A const & a) const
```

AST · строки 1414–1422

```
1416 Объявляет — proto::expr< proto::tag::subscript , list2<expr const &, typename result_of::as_child<A const>::type> , 2 > that = {*this, proto::as_child(a)};
1421 Возвращает that
```

<a id="sym-1733395"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 1439 · function

```
BOOST_FORCEINLINE typename result_of::funop<expr const (A const &...),expr,default_domain>::type const expr::operator ()(A const &...a) const
```

AST · строки 1439–1446

```
1441 Возвращает result_of::funop< expr const(A const &...) , expr , default_domain >::call(*this, a...)
```

<a id="sym-1733396"></a>

## expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 1494 · function

```
BOOST_FORCEINLINE expr const & expr::proto_base() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1494–1497

```
1496 Возвращает *this
```

<a id="sym-1733397"></a>

## expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 1501 · function

```
BOOST_FORCEINLINE expr & expr::proto_base()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1501–1504

```
1503 Возвращает *this
```

<a id="sym-1733398"></a>

## expr::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 1510 · function

```
BOOST_FORCEINLINE expr const expr::make(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6)
```

AST · строки 1510–1514

```
1512 Объявляет — expr that = {a0 , a1 , a2 , a3 , a4 , a5 , a6};
1513 Возвращает that
```

<a id="sym-1733399"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 1528 · function

```
BOOST_FORCEINLINE proto::expr<proto::tag::assign,list2<expr &,expr const &>,2> const expr::operator =(expr const & a)
```

AST · строки 1528–1536

```
1530 Объявляет — proto::expr< proto::tag::assign , list2<expr &, expr const &> , 2 > that = {*this, a};
1535 Возвращает that
```

<a id="sym-1733400"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 1548 · function

```
expr::operator =(A & a) const
```

AST · строки 1548–1556

```
1550 Объявляет — proto::expr< proto::tag::assign , list2<expr const &, typename result_of::as_child<A>::type> , 2 > that = {*this, proto::as_child(a)};
1555 Возвращает that
```

<a id="sym-1733401"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 1566 · function

```
expr::operator =(A const & a) const
```

AST · строки 1566–1574

```
1568 Объявляет — proto::expr< proto::tag::assign , list2<expr const &, typename result_of::as_child<A const>::type> , 2 > that = {*this, proto::as_child(a)};
1573 Возвращает that
```

<a id="sym-1733402"></a>

## expr::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 1586 · function

```
expr::operator [](A & a) const
```

AST · строки 1586–1594

```
1588 Объявляет — proto::expr< proto::tag::subscript , list2<expr const &, typename result_of::as_child<A>::type> , 2 > that = {*this, proto::as_child(a)};
1593 Возвращает that
```

<a id="sym-1733403"></a>

## expr::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 1604 · function

```
expr::operator [](A const & a) const
```

AST · строки 1604–1612

```
1606 Объявляет — proto::expr< proto::tag::subscript , list2<expr const &, typename result_of::as_child<A const>::type> , 2 > that = {*this, proto::as_child(a)};
1611 Возвращает that
```

<a id="sym-1733404"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 1629 · function

```
BOOST_FORCEINLINE typename result_of::funop<expr const (A const &...),expr,default_domain>::type const expr::operator ()(A const &...a) const
```

AST · строки 1629–1636

```
1631 Возвращает result_of::funop< expr const(A const &...) , expr , default_domain >::call(*this, a...)
```

<a id="sym-1733405"></a>

## expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 1684 · function

```
BOOST_FORCEINLINE expr const & expr::proto_base() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1684–1687

```
1686 Возвращает *this
```

<a id="sym-1733406"></a>

## expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 1691 · function

```
BOOST_FORCEINLINE expr & expr::proto_base()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1691–1694

```
1693 Возвращает *this
```

<a id="sym-1733407"></a>

## expr::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 1700 · function

```
BOOST_FORCEINLINE expr const expr::make(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6,A7 const & a7)
```

AST · строки 1700–1704

```
1702 Объявляет — expr that = {a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7};
1703 Возвращает that
```

<a id="sym-1733408"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 1718 · function

```
BOOST_FORCEINLINE proto::expr<proto::tag::assign,list2<expr &,expr const &>,2> const expr::operator =(expr const & a)
```

AST · строки 1718–1726

```
1720 Объявляет — proto::expr< proto::tag::assign , list2<expr &, expr const &> , 2 > that = {*this, a};
1725 Возвращает that
```

<a id="sym-1733409"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 1738 · function

```
expr::operator =(A & a) const
```

AST · строки 1738–1746

```
1740 Объявляет — proto::expr< proto::tag::assign , list2<expr const &, typename result_of::as_child<A>::type> , 2 > that = {*this, proto::as_child(a)};
1745 Возвращает that
```

<a id="sym-1733410"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 1756 · function

```
expr::operator =(A const & a) const
```

AST · строки 1756–1764

```
1758 Объявляет — proto::expr< proto::tag::assign , list2<expr const &, typename result_of::as_child<A const>::type> , 2 > that = {*this, proto::as_child(a)};
1763 Возвращает that
```

<a id="sym-1733411"></a>

## expr::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 1776 · function

```
expr::operator [](A & a) const
```

AST · строки 1776–1784

```
1778 Объявляет — proto::expr< proto::tag::subscript , list2<expr const &, typename result_of::as_child<A>::type> , 2 > that = {*this, proto::as_child(a)};
1783 Возвращает that
```

<a id="sym-1733412"></a>

## expr::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 1794 · function

```
expr::operator [](A const & a) const
```

AST · строки 1794–1802

```
1796 Объявляет — proto::expr< proto::tag::subscript , list2<expr const &, typename result_of::as_child<A const>::type> , 2 > that = {*this, proto::as_child(a)};
1801 Возвращает that
```

<a id="sym-1733413"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 1819 · function

```
BOOST_FORCEINLINE typename result_of::funop<expr const (A const &...),expr,default_domain>::type const expr::operator ()(A const &...a) const
```

AST · строки 1819–1826

```
1821 Возвращает result_of::funop< expr const(A const &...) , expr , default_domain >::call(*this, a...)
```

<a id="sym-1733414"></a>

## expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 1874 · function

```
BOOST_FORCEINLINE expr const & expr::proto_base() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1874–1877

```
1876 Возвращает *this
```

<a id="sym-1733415"></a>

## expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 1881 · function

```
BOOST_FORCEINLINE expr & expr::proto_base()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1881–1884

```
1883 Возвращает *this
```

<a id="sym-1733416"></a>

## expr::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 1890 · function

```
BOOST_FORCEINLINE expr const expr::make(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6,A7 const & a7,A8 const & a8)
```

AST · строки 1890–1894

```
1892 Объявляет — expr that = {a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7 , a8};
1893 Возвращает that
```

<a id="sym-1733417"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 1908 · function

```
BOOST_FORCEINLINE proto::expr<proto::tag::assign,list2<expr &,expr const &>,2> const expr::operator =(expr const & a)
```

AST · строки 1908–1916

```
1910 Объявляет — proto::expr< proto::tag::assign , list2<expr &, expr const &> , 2 > that = {*this, a};
1915 Возвращает that
```

<a id="sym-1733418"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 1928 · function

```
expr::operator =(A & a) const
```

AST · строки 1928–1936

```
1930 Объявляет — proto::expr< proto::tag::assign , list2<expr const &, typename result_of::as_child<A>::type> , 2 > that = {*this, proto::as_child(a)};
1935 Возвращает that
```

<a id="sym-1733419"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 1946 · function

```
expr::operator =(A const & a) const
```

AST · строки 1946–1954

```
1948 Объявляет — proto::expr< proto::tag::assign , list2<expr const &, typename result_of::as_child<A const>::type> , 2 > that = {*this, proto::as_child(a)};
1953 Возвращает that
```

<a id="sym-1733420"></a>

## expr::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 1966 · function

```
expr::operator [](A & a) const
```

AST · строки 1966–1974

```
1968 Объявляет — proto::expr< proto::tag::subscript , list2<expr const &, typename result_of::as_child<A>::type> , 2 > that = {*this, proto::as_child(a)};
1973 Возвращает that
```

<a id="sym-1733421"></a>

## expr::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 1984 · function

```
expr::operator [](A const & a) const
```

AST · строки 1984–1992

```
1986 Объявляет — proto::expr< proto::tag::subscript , list2<expr const &, typename result_of::as_child<A const>::type> , 2 > that = {*this, proto::as_child(a)};
1991 Возвращает that
```

<a id="sym-1733422"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 2009 · function

```
BOOST_FORCEINLINE typename result_of::funop<expr const (A const &...),expr,default_domain>::type const expr::operator ()(A const &...a) const
```

AST · строки 2009–2016

```
2011 Возвращает result_of::funop< expr const(A const &...) , expr , default_domain >::call(*this, a...)
```

<a id="sym-1733423"></a>

## expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 2064 · function

```
BOOST_FORCEINLINE expr const & expr::proto_base() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 2064–2067

```
2066 Возвращает *this
```

<a id="sym-1733424"></a>

## expr::proto_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 2071 · function

```
BOOST_FORCEINLINE expr & expr::proto_base()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 2071–2074

```
2073 Возвращает *this
```

<a id="sym-1733425"></a>

## expr::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 2080 · function

```
BOOST_FORCEINLINE expr const expr::make(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6,A7 const & a7,A8 const & a8,A9 const & a9)
```

AST · строки 2080–2084

```
2082 Объявляет — expr that = {a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7 , a8 , a9};
2083 Возвращает that
```

<a id="sym-1733426"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 2098 · function

```
BOOST_FORCEINLINE proto::expr<proto::tag::assign,list2<expr &,expr const &>,2> const expr::operator =(expr const & a)
```

AST · строки 2098–2106

```
2100 Объявляет — proto::expr< proto::tag::assign , list2<expr &, expr const &> , 2 > that = {*this, a};
2105 Возвращает that
```

<a id="sym-1733427"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 2118 · function

```
expr::operator =(A & a) const
```

AST · строки 2118–2126

```
2120 Объявляет — proto::expr< proto::tag::assign , list2<expr const &, typename result_of::as_child<A>::type> , 2 > that = {*this, proto::as_child(a)};
2125 Возвращает that
```

<a id="sym-1733428"></a>

## expr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 2136 · function

```
expr::operator =(A const & a) const
```

AST · строки 2136–2144

```
2138 Объявляет — proto::expr< proto::tag::assign , list2<expr const &, typename result_of::as_child<A const>::type> , 2 > that = {*this, proto::as_child(a)};
2143 Возвращает that
```

<a id="sym-1733429"></a>

## expr::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 2156 · function

```
expr::operator [](A & a) const
```

AST · строки 2156–2164

```
2158 Объявляет — proto::expr< proto::tag::subscript , list2<expr const &, typename result_of::as_child<A>::type> , 2 > that = {*this, proto::as_child(a)};
2163 Возвращает that
```

<a id="sym-1733430"></a>

## expr::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 2174 · function

```
expr::operator [](A const & a) const
```

AST · строки 2174–2182

```
2176 Объявляет — proto::expr< proto::tag::subscript , list2<expr const &, typename result_of::as_child<A const>::type> , 2 > that = {*this, proto::as_child(a)};
2181 Возвращает that
```

<a id="sym-1733431"></a>

## expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/expr_variadic.hpp, строка 2199 · function

```
BOOST_FORCEINLINE typename result_of::funop<expr const (A const &...),expr,default_domain>::type const expr::operator ()(A const &...a) const
```

AST · строки 2199–2206

```
2201 Возвращает result_of::funop< expr const(A const &...) , expr , default_domain >::call(*this, a...)
```

<a id="sym-1733432"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/extends_funop.hpp, строка 9 · function

```
BOOST_FORCEINLINE typename BOOST_PROTO_RESULT_OF<proto_generator (typename boost::proto::result_of::funop0<proto_derived_expr const,proto_domain>::type)>::type const operator ()() const
```

AST · строки 9–9

```
9 Операция — typedef boost::proto::result_of::funop0< proto_derived_expr const , proto_domain > funop;
9 Возвращает proto_generator()( funop::call( *static_cast<proto_derived_expr const *>(this) ) )
```

<a id="sym-1733433"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/extends_funop.hpp, строка 9 · function

```
BOOST_FORCEINLINE typename BOOST_PROTO_RESULT_OF<proto_generator (typename boost::proto::result_of::funop0<proto_derived_expr,proto_domain>::type)>::type const operator ()()
```

AST · строки 9–9

```
9 Операция — typedef boost::proto::result_of::funop0< proto_derived_expr const , proto_domain > funop;
9 Возвращает proto_generator()( funop::call( *static_cast<proto_derived_expr const *>(this) ) )
```

<a id="sym-1733434"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/extends_funop.hpp, строка 10 · function

```
BOOST_FORCEINLINE typename BOOST_PROTO_RESULT_OF<proto_generator (typename boost::proto::result_of::funop1<proto_derived_expr const,proto_domain,const A0>::type)>::type const operator ()(A0 const & a0) const
```

AST · строки 10–10

```
10 Операция — typedef boost::proto::result_of::funop1< proto_derived_expr const , proto_domain , const A0 > funop;
10 Возвращает proto_generator()( funop::call( *static_cast<proto_derived_expr const *>(this) , a0 ) )
```

<a id="sym-1733435"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/extends_funop.hpp, строка 10 · function

```
BOOST_FORCEINLINE typename BOOST_PROTO_RESULT_OF<proto_generator (typename boost::proto::result_of::funop1<proto_derived_expr,proto_domain,const A0>::type)>::type const operator ()(A0 const & a0)
```

AST · строки 10–10

```
10 Операция — typedef boost::proto::result_of::funop1< proto_derived_expr const , proto_domain , const A0 > funop;
10 Возвращает proto_generator()( funop::call( *static_cast<proto_derived_expr const *>(this) , a0 ) )
```

<a id="sym-1733436"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/extends_funop.hpp, строка 11 · function

```
BOOST_FORCEINLINE typename BOOST_PROTO_RESULT_OF<proto_generator (typename boost::proto::result_of::funop2<proto_derived_expr const,proto_domain,const A0,const A1>::type)>::type const operator ()(A0 const & a0,A1 const & a1) const
```

AST · строки 11–11

```
11 Операция — typedef boost::proto::result_of::funop2< proto_derived_expr const , proto_domain , const A0 , const A1 > funop;
11 Возвращает proto_generator()( funop::call( *static_cast<proto_derived_expr const *>(this) , a0 , a1 ) )
```

<a id="sym-1733437"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/extends_funop.hpp, строка 11 · function

```
BOOST_FORCEINLINE typename BOOST_PROTO_RESULT_OF<proto_generator (typename boost::proto::result_of::funop2<proto_derived_expr,proto_domain,const A0,const A1>::type)>::type const operator ()(A0 const & a0,A1 const & a1)
```

AST · строки 11–11

```
11 Операция — typedef boost::proto::result_of::funop2< proto_derived_expr const , proto_domain , const A0 , const A1 > funop;
11 Возвращает proto_generator()( funop::call( *static_cast<proto_derived_expr const *>(this) , a0 , a1 ) )
```

<a id="sym-1733438"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/extends_funop.hpp, строка 12 · function

```
BOOST_FORCEINLINE typename BOOST_PROTO_RESULT_OF<proto_generator (typename boost::proto::result_of::funop3<proto_derived_expr const,proto_domain,const A0,const A1,const A2>::type)>::type const operator ()(A0 const & a0,A1 const & a1,A2 const & a2) const
```

AST · строки 12–12

```
12 Операция — typedef boost::proto::result_of::funop3< proto_derived_expr const , proto_domain , const A0 , const A1 , const A2 > funop;
12 Возвращает proto_generator()( funop::call( *static_cast<proto_derived_expr const *>(this) , a0 , a1 , a2 ) )
```

<a id="sym-1733439"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/extends_funop.hpp, строка 12 · function

```
BOOST_FORCEINLINE typename BOOST_PROTO_RESULT_OF<proto_generator (typename boost::proto::result_of::funop3<proto_derived_expr,proto_domain,const A0,const A1,const A2>::type)>::type const operator ()(A0 const & a0,A1 const & a1,A2 const & a2)
```

AST · строки 12–12

```
12 Операция — typedef boost::proto::result_of::funop3< proto_derived_expr const , proto_domain , const A0 , const A1 , const A2 > funop;
12 Возвращает proto_generator()( funop::call( *static_cast<proto_derived_expr const *>(this) , a0 , a1 , a2 ) )
```

<a id="sym-1733440"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/extends_funop.hpp, строка 13 · function

```
BOOST_FORCEINLINE typename BOOST_PROTO_RESULT_OF<proto_generator (typename boost::proto::result_of::funop4<proto_derived_expr const,proto_domain,const A0,const A1,const A2,const A3>::type)>::type const operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3) const
```

AST · строки 13–13

```
13 Операция — typedef boost::proto::result_of::funop4< proto_derived_expr const , proto_domain , const A0 , const A1 , const A2 , const A3 > funop;
13 Возвращает proto_generator()( funop::call( *static_cast<proto_derived_expr const *>(this) , a0 , a1 , a2 , a3 ) )
```

<a id="sym-1733441"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/extends_funop.hpp, строка 13 · function

```
BOOST_FORCEINLINE typename BOOST_PROTO_RESULT_OF<proto_generator (typename boost::proto::result_of::funop4<proto_derived_expr,proto_domain,const A0,const A1,const A2,const A3>::type)>::type const operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3)
```

AST · строки 13–13

```
13 Операция — typedef boost::proto::result_of::funop4< proto_derived_expr const , proto_domain , const A0 , const A1 , const A2 , const A3 > funop;
13 Возвращает proto_generator()( funop::call( *static_cast<proto_derived_expr const *>(this) , a0 , a1 , a2 , a3 ) )
```

<a id="sym-1733442"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/extends_funop.hpp, строка 14 · function

```
BOOST_FORCEINLINE typename BOOST_PROTO_RESULT_OF<proto_generator (typename boost::proto::result_of::funop5<proto_derived_expr const,proto_domain,const A0,const A1,const A2,const A3,const A4>::type)>::type const operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4) const
```

AST · строки 14–14

```
14 Операция — typedef boost::proto::result_of::funop5< proto_derived_expr const , proto_domain , const A0 , const A1 , const A2 , const A3 , const A4 > funop;
14 Возвращает proto_generator()( funop::call( *static_cast<proto_derived_expr const *>(this) , a0 , a1 , a2 , a3 , a4 ) )
```

<a id="sym-1733443"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/extends_funop.hpp, строка 14 · function

```
BOOST_FORCEINLINE typename BOOST_PROTO_RESULT_OF<proto_generator (typename boost::proto::result_of::funop5<proto_derived_expr,proto_domain,const A0,const A1,const A2,const A3,const A4>::type)>::type const operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4)
```

AST · строки 14–14

```
14 Операция — typedef boost::proto::result_of::funop5< proto_derived_expr const , proto_domain , const A0 , const A1 , const A2 , const A3 , const A4 > funop;
14 Возвращает proto_generator()( funop::call( *static_cast<proto_derived_expr const *>(this) , a0 , a1 , a2 , a3 , a4 ) )
```

<a id="sym-1733444"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/extends_funop.hpp, строка 15 · function

```
BOOST_FORCEINLINE typename BOOST_PROTO_RESULT_OF<proto_generator (typename boost::proto::result_of::funop6<proto_derived_expr const,proto_domain,const A0,const A1,const A2,const A3,const A4,const A5>::type)>::type const operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5) const
```

AST · строки 15–15

```
15 Операция — typedef boost::proto::result_of::funop6< proto_derived_expr const , proto_domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 > funop;
15 Возвращает proto_generator()( funop::call( *static_cast<proto_derived_expr const *>(this) , a0 , a1 , a2 , a3 , a4 , a5 ) )
```

<a id="sym-1733445"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/extends_funop.hpp, строка 15 · function

```
BOOST_FORCEINLINE typename BOOST_PROTO_RESULT_OF<proto_generator (typename boost::proto::result_of::funop6<proto_derived_expr,proto_domain,const A0,const A1,const A2,const A3,const A4,const A5>::type)>::type const operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5)
```

AST · строки 15–15

```
15 Операция — typedef boost::proto::result_of::funop6< proto_derived_expr const , proto_domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 > funop;
15 Возвращает proto_generator()( funop::call( *static_cast<proto_derived_expr const *>(this) , a0 , a1 , a2 , a3 , a4 , a5 ) )
```

<a id="sym-1733446"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/extends_funop.hpp, строка 16 · function

```
BOOST_FORCEINLINE typename BOOST_PROTO_RESULT_OF<proto_generator (typename boost::proto::result_of::funop7<proto_derived_expr const,proto_domain,const A0,const A1,const A2,const A3,const A4,const A5,const A6>::type)>::type const operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6) const
```

AST · строки 16–16

```
16 Операция — typedef boost::proto::result_of::funop7< proto_derived_expr const , proto_domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 , const A6 > funop;
16 Возвращает proto_generator()( funop::call( *static_cast<proto_derived_expr const *>(this) , a0 , a1 , a2 , a3 , a4 , a5 , a6 ) )
```

<a id="sym-1733447"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/extends_funop.hpp, строка 16 · function

```
BOOST_FORCEINLINE typename BOOST_PROTO_RESULT_OF<proto_generator (typename boost::proto::result_of::funop7<proto_derived_expr,proto_domain,const A0,const A1,const A2,const A3,const A4,const A5,const A6>::type)>::type const operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6)
```

AST · строки 16–16

```
16 Операция — typedef boost::proto::result_of::funop7< proto_derived_expr const , proto_domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 , const A6 > funop;
16 Возвращает proto_generator()( funop::call( *static_cast<proto_derived_expr const *>(this) , a0 , a1 , a2 , a3 , a4 , a5 , a6 ) )
```

<a id="sym-1733448"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/extends_funop.hpp, строка 17 · function

```
BOOST_FORCEINLINE typename BOOST_PROTO_RESULT_OF<proto_generator (typename boost::proto::result_of::funop8<proto_derived_expr const,proto_domain,const A0,const A1,const A2,const A3,const A4,const A5,const A6,const A7>::type)>::type const operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6,A7 const & a7) const
```

AST · строки 17–17

```
17 Операция — typedef boost::proto::result_of::funop8< proto_derived_expr const , proto_domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 , const A6 , const A7 > funop;
17 Возвращает proto_generator()( funop::call( *static_cast<proto_derived_expr const *>(this) , a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7 ) )
```

<a id="sym-1733449"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/extends_funop.hpp, строка 17 · function

```
BOOST_FORCEINLINE typename BOOST_PROTO_RESULT_OF<proto_generator (typename boost::proto::result_of::funop8<proto_derived_expr,proto_domain,const A0,const A1,const A2,const A3,const A4,const A5,const A6,const A7>::type)>::type const operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6,A7 const & a7)
```

AST · строки 17–17

```
17 Операция — typedef boost::proto::result_of::funop8< proto_derived_expr const , proto_domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 , const A6 , const A7 > funop;
17 Возвращает proto_generator()( funop::call( *static_cast<proto_derived_expr const *>(this) , a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7 ) )
```

<a id="sym-1733450"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/extends_funop.hpp, строка 18 · function

```
BOOST_FORCEINLINE typename BOOST_PROTO_RESULT_OF<proto_generator (typename boost::proto::result_of::funop9<proto_derived_expr const,proto_domain,const A0,const A1,const A2,const A3,const A4,const A5,const A6,const A7,const A8>::type)>::type const operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6,A7 const & a7,A8 const & a8) const
```

AST · строки 18–18

```
18 Операция — typedef boost::proto::result_of::funop9< proto_derived_expr const , proto_domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 , const A6 , const A7 , const A8 > funop;
18 Возвращает proto_generator()( funop::call( *static_cast<proto_derived_expr const *>(this) , a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7 , a8 ) )
```

<a id="sym-1733451"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/extends_funop.hpp, строка 18 · function

```
BOOST_FORCEINLINE typename BOOST_PROTO_RESULT_OF<proto_generator (typename boost::proto::result_of::funop9<proto_derived_expr,proto_domain,const A0,const A1,const A2,const A3,const A4,const A5,const A6,const A7,const A8>::type)>::type const operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6,A7 const & a7,A8 const & a8)
```

AST · строки 18–18

```
18 Операция — typedef boost::proto::result_of::funop9< proto_derived_expr const , proto_domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 , const A6 , const A7 , const A8 > funop;
18 Возвращает proto_generator()( funop::call( *static_cast<proto_derived_expr const *>(this) , a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7 , a8 ) )
```

<a id="sym-1733452"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/extends_funop_const.hpp, строка 9 · function

```
BOOST_FORCEINLINE typename BOOST_PROTO_RESULT_OF<proto_generator (typename boost::proto::result_of::funop0<proto_derived_expr const,proto_domain>::type)>::type const operator ()() const
```

AST · строки 9–9

```
9 Операция — typedef boost::proto::result_of::funop0< proto_derived_expr const , proto_domain > funop;
9 Возвращает proto_generator()( funop::call( *static_cast<proto_derived_expr const *>(this) ) )
```

<a id="sym-1733453"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/extends_funop_const.hpp, строка 10 · function

```
BOOST_FORCEINLINE typename BOOST_PROTO_RESULT_OF<proto_generator (typename boost::proto::result_of::funop1<proto_derived_expr const,proto_domain,const A0>::type)>::type const operator ()(A0 const & a0) const
```

AST · строки 10–10

```
10 Операция — typedef boost::proto::result_of::funop1< proto_derived_expr const , proto_domain , const A0 > funop;
10 Возвращает proto_generator()( funop::call( *static_cast<proto_derived_expr const *>(this) , a0 ) )
```

<a id="sym-1733454"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/extends_funop_const.hpp, строка 11 · function

```
BOOST_FORCEINLINE typename BOOST_PROTO_RESULT_OF<proto_generator (typename boost::proto::result_of::funop2<proto_derived_expr const,proto_domain,const A0,const A1>::type)>::type const operator ()(A0 const & a0,A1 const & a1) const
```

AST · строки 11–11

```
11 Операция — typedef boost::proto::result_of::funop2< proto_derived_expr const , proto_domain , const A0 , const A1 > funop;
11 Возвращает proto_generator()( funop::call( *static_cast<proto_derived_expr const *>(this) , a0 , a1 ) )
```

<a id="sym-1733455"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/extends_funop_const.hpp, строка 12 · function

```
BOOST_FORCEINLINE typename BOOST_PROTO_RESULT_OF<proto_generator (typename boost::proto::result_of::funop3<proto_derived_expr const,proto_domain,const A0,const A1,const A2>::type)>::type const operator ()(A0 const & a0,A1 const & a1,A2 const & a2) const
```

AST · строки 12–12

```
12 Операция — typedef boost::proto::result_of::funop3< proto_derived_expr const , proto_domain , const A0 , const A1 , const A2 > funop;
12 Возвращает proto_generator()( funop::call( *static_cast<proto_derived_expr const *>(this) , a0 , a1 , a2 ) )
```

<a id="sym-1733456"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/extends_funop_const.hpp, строка 13 · function

```
BOOST_FORCEINLINE typename BOOST_PROTO_RESULT_OF<proto_generator (typename boost::proto::result_of::funop4<proto_derived_expr const,proto_domain,const A0,const A1,const A2,const A3>::type)>::type const operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3) const
```

AST · строки 13–13

```
13 Операция — typedef boost::proto::result_of::funop4< proto_derived_expr const , proto_domain , const A0 , const A1 , const A2 , const A3 > funop;
13 Возвращает proto_generator()( funop::call( *static_cast<proto_derived_expr const *>(this) , a0 , a1 , a2 , a3 ) )
```

<a id="sym-1733457"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/extends_funop_const.hpp, строка 14 · function

```
BOOST_FORCEINLINE typename BOOST_PROTO_RESULT_OF<proto_generator (typename boost::proto::result_of::funop5<proto_derived_expr const,proto_domain,const A0,const A1,const A2,const A3,const A4>::type)>::type const operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4) const
```

AST · строки 14–14

```
14 Операция — typedef boost::proto::result_of::funop5< proto_derived_expr const , proto_domain , const A0 , const A1 , const A2 , const A3 , const A4 > funop;
14 Возвращает proto_generator()( funop::call( *static_cast<proto_derived_expr const *>(this) , a0 , a1 , a2 , a3 , a4 ) )
```

<a id="sym-1733458"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/extends_funop_const.hpp, строка 15 · function

```
BOOST_FORCEINLINE typename BOOST_PROTO_RESULT_OF<proto_generator (typename boost::proto::result_of::funop6<proto_derived_expr const,proto_domain,const A0,const A1,const A2,const A3,const A4,const A5>::type)>::type const operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5) const
```

AST · строки 15–15

```
15 Операция — typedef boost::proto::result_of::funop6< proto_derived_expr const , proto_domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 > funop;
15 Возвращает proto_generator()( funop::call( *static_cast<proto_derived_expr const *>(this) , a0 , a1 , a2 , a3 , a4 , a5 ) )
```

<a id="sym-1733459"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/extends_funop_const.hpp, строка 16 · function

```
BOOST_FORCEINLINE typename BOOST_PROTO_RESULT_OF<proto_generator (typename boost::proto::result_of::funop7<proto_derived_expr const,proto_domain,const A0,const A1,const A2,const A3,const A4,const A5,const A6>::type)>::type const operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6) const
```

AST · строки 16–16

```
16 Операция — typedef boost::proto::result_of::funop7< proto_derived_expr const , proto_domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 , const A6 > funop;
16 Возвращает proto_generator()( funop::call( *static_cast<proto_derived_expr const *>(this) , a0 , a1 , a2 , a3 , a4 , a5 , a6 ) )
```

<a id="sym-1733460"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/extends_funop_const.hpp, строка 17 · function

```
BOOST_FORCEINLINE typename BOOST_PROTO_RESULT_OF<proto_generator (typename boost::proto::result_of::funop8<proto_derived_expr const,proto_domain,const A0,const A1,const A2,const A3,const A4,const A5,const A6,const A7>::type)>::type const operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6,A7 const & a7) const
```

AST · строки 17–17

```
17 Операция — typedef boost::proto::result_of::funop8< proto_derived_expr const , proto_domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 , const A6 , const A7 > funop;
17 Возвращает proto_generator()( funop::call( *static_cast<proto_derived_expr const *>(this) , a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7 ) )
```

<a id="sym-1733461"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/extends_funop_const.hpp, строка 18 · function

```
BOOST_FORCEINLINE typename BOOST_PROTO_RESULT_OF<proto_generator (typename boost::proto::result_of::funop9<proto_derived_expr const,proto_domain,const A0,const A1,const A2,const A3,const A4,const A5,const A6,const A7,const A8>::type)>::type const operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6,A7 const & a7,A8 const & a8) const
```

AST · строки 18–18

```
18 Операция — typedef boost::proto::result_of::funop9< proto_derived_expr const , proto_domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 , const A6 , const A7 , const A8 > funop;
18 Возвращает proto_generator()( funop::call( *static_cast<proto_derived_expr const *>(this) , a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7 , a8 ) )
```

<a id="sym-1733462"></a>

## funop0::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/funop.hpp, строка 22 · function

```
BOOST_FORCEINLINE type const funop0::call(Expr & e)
```

AST · строки 22–32

```
27 Объявляет — type that = { e };
31 Возвращает that
```

<a id="sym-1733463"></a>

## funop1::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/funop.hpp, строка 58 · function

```
BOOST_FORCEINLINE type const funop1::call(Expr & e,A0 & a0)
```

AST · строки 58–68

```
63 Объявляет — type that = { e , proto::as_child<Domain>(a0) };
67 Возвращает that
```

<a id="sym-1733464"></a>

## funop2::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/funop.hpp, строка 94 · function

```
BOOST_FORCEINLINE type const funop2::call(Expr & e,A0 & a0,A1 & a1)
```

AST · строки 94–104

```
99 Объявляет — type that = { e , proto::as_child<Domain>(a0) , proto::as_child<Domain>(a1) };
103 Возвращает that
```

<a id="sym-1733465"></a>

## funop3::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/funop.hpp, строка 130 · function

```
BOOST_FORCEINLINE type const funop3::call(Expr & e,A0 & a0,A1 & a1,A2 & a2)
```

AST · строки 130–140

```
135 Объявляет — type that = { e , proto::as_child<Domain>(a0) , proto::as_child<Domain>(a1) , proto::as_child<Domain>(a2) };
139 Возвращает that
```

<a id="sym-1733466"></a>

## funop4::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/funop.hpp, строка 166 · function

```
BOOST_FORCEINLINE type const funop4::call(Expr & e,A0 & a0,A1 & a1,A2 & a2,A3 & a3)
```

AST · строки 166–176

```
171 Объявляет — type that = { e , proto::as_child<Domain>(a0) , proto::as_child<Domain>(a1) , proto::as_child<Domain>(a2) , proto::as_child<Domain>(a3) };
175 Возвращает that
```

<a id="sym-1733467"></a>

## funop5::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/funop.hpp, строка 202 · function

```
BOOST_FORCEINLINE type const funop5::call(Expr & e,A0 & a0,A1 & a1,A2 & a2,A3 & a3,A4 & a4)
```

AST · строки 202–212

```
207 Объявляет — type that = { e , proto::as_child<Domain>(a0) , proto::as_child<Domain>(a1) , proto::as_child<Domain>(a2) , proto::as_child<Domain>(a3) , proto::as_child<Domain>(a4) };
211 Возвращает that
```

<a id="sym-1733468"></a>

## funop6::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/funop.hpp, строка 238 · function

```
BOOST_FORCEINLINE type const funop6::call(Expr & e,A0 & a0,A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5)
```

AST · строки 238–248

```
243 Объявляет — type that = { e , proto::as_child<Domain>(a0) , proto::as_child<Domain>(a1) , proto::as_child<Domain>(a2) , proto::as_child<Domain>(a3) , proto::as_child<Domain>(a4) , proto::as_child<Domain>(a5) };
247 Возвращает that
```

<a id="sym-1733469"></a>

## funop7::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/funop.hpp, строка 274 · function

```
BOOST_FORCEINLINE type const funop7::call(Expr & e,A0 & a0,A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6)
```

AST · строки 274–284

```
279 Объявляет — type that = { e , proto::as_child<Domain>(a0) , proto::as_child<Domain>(a1) , proto::as_child<Domain>(a2) , proto::as_child<Domain>(a3) , proto::as_child<Domain>(a4) , proto::as_child<Domain>(a5) , proto::as_child<Domain>(a6) };
283 Возвращает that
```

<a id="sym-1733470"></a>

## funop8::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/funop.hpp, строка 310 · function

```
BOOST_FORCEINLINE type const funop8::call(Expr & e,A0 & a0,A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6,A7 & a7)
```

AST · строки 310–320

```
315 Объявляет — type that = { e , proto::as_child<Domain>(a0) , proto::as_child<Domain>(a1) , proto::as_child<Domain>(a2) , proto::as_child<Domain>(a3) , proto::as_child<Domain>(a4) , proto::as_child<Domain>(a5) , proto::as_child<Domain>(a6) , proto::as_child<Domain>(a7) };
319 Возвращает that
```

<a id="sym-1733471"></a>

## funop9::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/funop.hpp, строка 346 · function

```
BOOST_FORCEINLINE type const funop9::call(Expr & e,A0 & a0,A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6,A7 & a7,A8 & a8)
```

AST · строки 346–356

```
351 Объявляет — type that = { e , proto::as_child<Domain>(a0) , proto::as_child<Domain>(a1) , proto::as_child<Domain>(a2) , proto::as_child<Domain>(a3) , proto::as_child<Domain>(a4) , proto::as_child<Domain>(a5) , proto::as_child<Domain>(a6) , proto::as_child<Domain>(a7) , proto::as_child<Domain>(a8) };
355 Возвращает that
```

<a id="sym-1733472"></a>

## by_value_generator_::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/generate_by_value.hpp, строка 24 · function

```
BOOST_FORCEINLINE type const by_value_generator_::call(src_type const & e)
```

AST · строки 24–30

```
26 Объявляет — type that = { e.child0 };
29 Возвращает that
```

<a id="sym-1733473"></a>

## by_value_generator_::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/generate_by_value.hpp, строка 48 · function

```
BOOST_FORCEINLINE type const by_value_generator_::call(src_type const & e)
```

AST · строки 48–54

```
50 Объявляет — type that = { e.child0 };
53 Возвращает that
```

<a id="sym-1733474"></a>

## by_value_generator_::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/generate_by_value.hpp, строка 72 · function

```
BOOST_FORCEINLINE type const by_value_generator_::call(src_type const & e)
```

AST · строки 72–78

```
74 Объявляет — type that = { e.child0 , e.child1 };
77 Возвращает that
```

<a id="sym-1733475"></a>

## by_value_generator_::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/generate_by_value.hpp, строка 96 · function

```
BOOST_FORCEINLINE type const by_value_generator_::call(src_type const & e)
```

AST · строки 96–102

```
98 Объявляет — type that = { e.child0 , e.child1 };
101 Возвращает that
```

<a id="sym-1733476"></a>

## by_value_generator_::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/generate_by_value.hpp, строка 120 · function

```
BOOST_FORCEINLINE type const by_value_generator_::call(src_type const & e)
```

AST · строки 120–126

```
122 Объявляет — type that = { e.child0 , e.child1 , e.child2 };
125 Возвращает that
```

<a id="sym-1733477"></a>

## by_value_generator_::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/generate_by_value.hpp, строка 144 · function

```
BOOST_FORCEINLINE type const by_value_generator_::call(src_type const & e)
```

AST · строки 144–150

```
146 Объявляет — type that = { e.child0 , e.child1 , e.child2 };
149 Возвращает that
```

<a id="sym-1733478"></a>

## by_value_generator_::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/generate_by_value.hpp, строка 168 · function

```
BOOST_FORCEINLINE type const by_value_generator_::call(src_type const & e)
```

AST · строки 168–174

```
170 Объявляет — type that = { e.child0 , e.child1 , e.child2 , e.child3 };
173 Возвращает that
```

<a id="sym-1733479"></a>

## by_value_generator_::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/generate_by_value.hpp, строка 192 · function

```
BOOST_FORCEINLINE type const by_value_generator_::call(src_type const & e)
```

AST · строки 192–198

```
194 Объявляет — type that = { e.child0 , e.child1 , e.child2 , e.child3 };
197 Возвращает that
```

<a id="sym-1733480"></a>

## by_value_generator_::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/generate_by_value.hpp, строка 216 · function

```
BOOST_FORCEINLINE type const by_value_generator_::call(src_type const & e)
```

AST · строки 216–222

```
218 Объявляет — type that = { e.child0 , e.child1 , e.child2 , e.child3 , e.child4 };
221 Возвращает that
```

<a id="sym-1733481"></a>

## by_value_generator_::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/generate_by_value.hpp, строка 240 · function

```
BOOST_FORCEINLINE type const by_value_generator_::call(src_type const & e)
```

AST · строки 240–246

```
242 Объявляет — type that = { e.child0 , e.child1 , e.child2 , e.child3 , e.child4 };
245 Возвращает that
```

<a id="sym-1733482"></a>

## by_value_generator_::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/generate_by_value.hpp, строка 264 · function

```
BOOST_FORCEINLINE type const by_value_generator_::call(src_type const & e)
```

AST · строки 264–270

```
266 Объявляет — type that = { e.child0 , e.child1 , e.child2 , e.child3 , e.child4 , e.child5 };
269 Возвращает that
```

<a id="sym-1733483"></a>

## by_value_generator_::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/generate_by_value.hpp, строка 288 · function

```
BOOST_FORCEINLINE type const by_value_generator_::call(src_type const & e)
```

AST · строки 288–294

```
290 Объявляет — type that = { e.child0 , e.child1 , e.child2 , e.child3 , e.child4 , e.child5 };
293 Возвращает that
```

<a id="sym-1733484"></a>

## by_value_generator_::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/generate_by_value.hpp, строка 312 · function

```
BOOST_FORCEINLINE type const by_value_generator_::call(src_type const & e)
```

AST · строки 312–318

```
314 Объявляет — type that = { e.child0 , e.child1 , e.child2 , e.child3 , e.child4 , e.child5 , e.child6 };
317 Возвращает that
```

<a id="sym-1733485"></a>

## by_value_generator_::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/generate_by_value.hpp, строка 336 · function

```
BOOST_FORCEINLINE type const by_value_generator_::call(src_type const & e)
```

AST · строки 336–342

```
338 Объявляет — type that = { e.child0 , e.child1 , e.child2 , e.child3 , e.child4 , e.child5 , e.child6 };
341 Возвращает that
```

<a id="sym-1733486"></a>

## by_value_generator_::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/generate_by_value.hpp, строка 360 · function

```
BOOST_FORCEINLINE type const by_value_generator_::call(src_type const & e)
```

AST · строки 360–366

```
362 Объявляет — type that = { e.child0 , e.child1 , e.child2 , e.child3 , e.child4 , e.child5 , e.child6 , e.child7 };
365 Возвращает that
```

<a id="sym-1733487"></a>

## by_value_generator_::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/generate_by_value.hpp, строка 384 · function

```
BOOST_FORCEINLINE type const by_value_generator_::call(src_type const & e)
```

AST · строки 384–390

```
386 Объявляет — type that = { e.child0 , e.child1 , e.child2 , e.child3 , e.child4 , e.child5 , e.child6 , e.child7 };
389 Возвращает that
```

<a id="sym-1733488"></a>

## by_value_generator_::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/generate_by_value.hpp, строка 408 · function

```
BOOST_FORCEINLINE type const by_value_generator_::call(src_type const & e)
```

AST · строки 408–414

```
410 Объявляет — type that = { e.child0 , e.child1 , e.child2 , e.child3 , e.child4 , e.child5 , e.child6 , e.child7 , e.child8 };
413 Возвращает that
```

<a id="sym-1733489"></a>

## by_value_generator_::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/generate_by_value.hpp, строка 432 · function

```
BOOST_FORCEINLINE type const by_value_generator_::call(src_type const & e)
```

AST · строки 432–438

```
434 Объявляет — type that = { e.child0 , e.child1 , e.child2 , e.child3 , e.child4 , e.child5 , e.child6 , e.child7 , e.child8 };
437 Возвращает that
```

<a id="sym-1733490"></a>

## by_value_generator_::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/generate_by_value.hpp, строка 456 · function

```
BOOST_FORCEINLINE type const by_value_generator_::call(src_type const & e)
```

AST · строки 456–462

```
458 Объявляет — type that = { e.child0 , e.child1 , e.child2 , e.child3 , e.child4 , e.child5 , e.child6 , e.child7 , e.child8 , e.child9 };
461 Возвращает that
```

<a id="sym-1733491"></a>

## by_value_generator_::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/generate_by_value.hpp, строка 480 · function

```
BOOST_FORCEINLINE type const by_value_generator_::call(src_type const & e)
```

AST · строки 480–486

```
482 Объявляет — type that = { e.child0 , e.child1 , e.child2 , e.child3 , e.child4 , e.child5 , e.child6 , e.child7 , e.child8 , e.child9 };
485 Возвращает that
```

<a id="sym-1733492"></a>

## make_expr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/make_expr.hpp, строка 19 · function

```
BOOST_FORCEINLINE typename lazy_disable_if<is_domain<A0>,result_of::make_expr<Tag,const A0,const A1>>::type const make_expr(const A0 & a0,const A1 & a1)
```

AST · строки 19–26

```
21 Возвращает proto::detail::make_expr_< Tag , deduce_domain , const A0 , const A1 >()(a0 , a1)
```

<a id="sym-1733493"></a>

## make_expr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/make_expr.hpp, строка 36 · function

```
BOOST_FORCEINLINE typename result_of::make_expr<Tag,Domain,const C0,const C1>::type const make_expr(const C0 & c0,const C1 & c1)
```

AST · строки 36–43

```
38 Возвращает proto::detail::make_expr_< Tag , Domain , const C0 , const C1 >()(c0 , c1)
```

<a id="sym-1733494"></a>

## make_expr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/make_expr.hpp, строка 55 · function

```
BOOST_FORCEINLINE typename lazy_disable_if<is_domain<A0>,result_of::make_expr<Tag,const A0,const A1,const A2>>::type const make_expr(const A0 & a0,const A1 & a1,const A2 & a2)
```

AST · строки 55–62

```
57 Возвращает proto::detail::make_expr_< Tag , deduce_domain , const A0 , const A1 , const A2 >()(a0 , a1 , a2)
```

<a id="sym-1733495"></a>

## make_expr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/make_expr.hpp, строка 72 · function

```
BOOST_FORCEINLINE typename result_of::make_expr<Tag,Domain,const C0,const C1,const C2>::type const make_expr(const C0 & c0,const C1 & c1,const C2 & c2)
```

AST · строки 72–79

```
74 Возвращает proto::detail::make_expr_< Tag , Domain , const C0 , const C1 , const C2 >()(c0 , c1 , c2)
```

<a id="sym-1733496"></a>

## make_expr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/make_expr.hpp, строка 91 · function

```
make_expr(const A0 & a0,const A1 & a1,const A2 & a2,const A3 & a3)
```

AST · строки 91–98

```
93 Возвращает proto::detail::make_expr_< Tag , deduce_domain , const A0 , const A1 , const A2 , const A3 >()(a0 , a1 , a2 , a3)
```

<a id="sym-1733497"></a>

## make_expr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/make_expr.hpp, строка 108 · function

```
BOOST_FORCEINLINE typename result_of::make_expr<Tag,Domain,const C0,const C1,const C2,const C3>::type const make_expr(const C0 & c0,const C1 & c1,const C2 & c2,const C3 & c3)
```

AST · строки 108–115

```
110 Возвращает proto::detail::make_expr_< Tag , Domain , const C0 , const C1 , const C2 , const C3 >()(c0 , c1 , c2 , c3)
```

<a id="sym-1733498"></a>

## make_expr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/make_expr.hpp, строка 127 · function

```
make_expr(const A0 & a0,const A1 & a1,const A2 & a2,const A3 & a3,const A4 & a4)
```

AST · строки 127–134

```
129 Возвращает proto::detail::make_expr_< Tag , deduce_domain , const A0 , const A1 , const A2 , const A3 , const A4 >()(a0 , a1 , a2 , a3 , a4)
```

<a id="sym-1733499"></a>

## make_expr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/make_expr.hpp, строка 144 · function

```
BOOST_FORCEINLINE typename result_of::make_expr<Tag,Domain,const C0,const C1,const C2,const C3,const C4>::type const make_expr(const C0 & c0,const C1 & c1,const C2 & c2,const C3 & c3,const C4 & c4)
```

AST · строки 144–151

```
146 Возвращает proto::detail::make_expr_< Tag , Domain , const C0 , const C1 , const C2 , const C3 , const C4 >()(c0 , c1 , c2 , c3 , c4)
```

<a id="sym-1733500"></a>

## make_expr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/make_expr.hpp, строка 163 · function

```
make_expr(const A0 & a0,const A1 & a1,const A2 & a2,const A3 & a3,const A4 & a4,const A5 & a5)
```

AST · строки 163–170

```
165 Возвращает proto::detail::make_expr_< Tag , deduce_domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 >()(a0 , a1 , a2 , a3 , a4 , a5)
```

<a id="sym-1733501"></a>

## make_expr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/make_expr.hpp, строка 180 · function

```
make_expr(const C0 & c0,const C1 & c1,const C2 & c2,const C3 & c3,const C4 & c4,const C5 & c5)
```

AST · строки 180–187

```
182 Возвращает proto::detail::make_expr_< Tag , Domain , const C0 , const C1 , const C2 , const C3 , const C4 , const C5 >()(c0 , c1 , c2 , c3 , c4 , c5)
```

<a id="sym-1733502"></a>

## make_expr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/make_expr.hpp, строка 199 · function

```
make_expr(const A0 & a0,const A1 & a1,const A2 & a2,const A3 & a3,const A4 & a4,const A5 & a5,const A6 & a6)
```

AST · строки 199–206

```
201 Возвращает proto::detail::make_expr_< Tag , deduce_domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 , const A6 >()(a0 , a1 , a2 , a3 , a4 , a5 , a6)
```

<a id="sym-1733503"></a>

## make_expr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/make_expr.hpp, строка 216 · function

```
make_expr(const C0 & c0,const C1 & c1,const C2 & c2,const C3 & c3,const C4 & c4,const C5 & c5,const C6 & c6)
```

AST · строки 216–223

```
218 Возвращает proto::detail::make_expr_< Tag , Domain , const C0 , const C1 , const C2 , const C3 , const C4 , const C5 , const C6 >()(c0 , c1 , c2 , c3 , c4 , c5 , c6)
```

<a id="sym-1733504"></a>

## make_expr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/make_expr.hpp, строка 235 · function

```
make_expr(const A0 & a0,const A1 & a1,const A2 & a2,const A3 & a3,const A4 & a4,const A5 & a5,const A6 & a6,const A7 & a7)
```

AST · строки 235–242

```
237 Возвращает proto::detail::make_expr_< Tag , deduce_domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 , const A6 , const A7 >()(a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7)
```

<a id="sym-1733505"></a>

## make_expr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/make_expr.hpp, строка 252 · function

```
make_expr(const C0 & c0,const C1 & c1,const C2 & c2,const C3 & c3,const C4 & c4,const C5 & c5,const C6 & c6,const C7 & c7)
```

AST · строки 252–259

```
254 Возвращает proto::detail::make_expr_< Tag , Domain , const C0 , const C1 , const C2 , const C3 , const C4 , const C5 , const C6 , const C7 >()(c0 , c1 , c2 , c3 , c4 , c5 , c6 , c7)
```

<a id="sym-1733506"></a>

## make_expr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/make_expr.hpp, строка 271 · function

```
make_expr(const A0 & a0,const A1 & a1,const A2 & a2,const A3 & a3,const A4 & a4,const A5 & a5,const A6 & a6,const A7 & a7,const A8 & a8)
```

AST · строки 271–278

```
273 Возвращает proto::detail::make_expr_< Tag , deduce_domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 , const A6 , const A7 , const A8 >()(a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7 , a8)
```

<a id="sym-1733507"></a>

## make_expr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/make_expr.hpp, строка 288 · function

```
make_expr(const C0 & c0,const C1 & c1,const C2 & c2,const C3 & c3,const C4 & c4,const C5 & c5,const C6 & c6,const C7 & c7,const C8 & c8)
```

AST · строки 288–295

```
290 Возвращает proto::detail::make_expr_< Tag , Domain , const C0 , const C1 , const C2 , const C3 , const C4 , const C5 , const C6 , const C7 , const C8 >()(c0 , c1 , c2 , c3 , c4 , c5 , c6 , c7 , c8)
```

<a id="sym-1733508"></a>

## make_expr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/make_expr.hpp, строка 307 · function

```
make_expr(const A0 & a0,const A1 & a1,const A2 & a2,const A3 & a3,const A4 & a4,const A5 & a5,const A6 & a6,const A7 & a7,const A8 & a8,const A9 & a9)
```

AST · строки 307–314

```
309 Возвращает proto::detail::make_expr_< Tag , deduce_domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 , const A6 , const A7 , const A8 , const A9 >()(a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7 , a8 , a9)
```

<a id="sym-1733509"></a>

## make_expr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/make_expr.hpp, строка 324 · function

```
make_expr(const C0 & c0,const C1 & c1,const C2 & c2,const C3 & c3,const C4 & c4,const C5 & c5,const C6 & c6,const C7 & c7,const C8 & c8,const C9 & c9)
```

AST · строки 324–331

```
326 Возвращает proto::detail::make_expr_< Tag , Domain , const C0 , const C1 , const C2 , const C3 , const C4 , const C5 , const C6 , const C7 , const C8 , const C9 >()(c0 , c1 , c2 , c3 , c4 , c5 , c6 , c7 , c8 , c9)
```

<a id="sym-1733510"></a>

## make_expr_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/make_expr_.hpp, строка 22 · function

```
BOOST_FORCEINLINE result_type make_expr_::operator ()(typename add_reference<A>::type a) const
```

AST · строки 22–25

```
24 Возвращает proto::detail::protoify<A, Domain>()(a)
```

<a id="sym-1733511"></a>

## make_expr_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/make_expr_.hpp, строка 45 · function

```
BOOST_FORCEINLINE result_type make_expr_::operator ()(typename add_reference<A0>::type a0) const
```

AST · строки 45–51

```
47 Объявляет — expr_type const that = { boost::proto::detail::protoify< A0 , Domain >()(a0) };
50 Возвращает proto_generator()(that)
```

<a id="sym-1733512"></a>

## make_expr_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/make_expr_.hpp, строка 75 · function

```
BOOST_FORCEINLINE result_type make_expr_::operator ()(typename add_reference<A0>::type a0,typename add_reference<A1>::type a1) const
```

AST · строки 75–81

```
77 Объявляет — expr_type const that = { boost::proto::detail::protoify< A0 , Domain >()(a0) , boost::proto::detail::protoify< A1 , Domain >()(a1) };
80 Возвращает proto_generator()(that)
```

<a id="sym-1733513"></a>

## make_expr_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/make_expr_.hpp, строка 105 · function

```
BOOST_FORCEINLINE result_type make_expr_::operator ()(typename add_reference<A0>::type a0,typename add_reference<A1>::type a1,typename add_reference<A2>::type a2) const
```

AST · строки 105–111

```
107 Объявляет — expr_type const that = { boost::proto::detail::protoify< A0 , Domain >()(a0) , boost::proto::detail::protoify< A1 , Domain >()(a1) , boost::proto::detail::protoify< A2 , Domain >()(a2) };
110 Возвращает proto_generator()(that)
```

<a id="sym-1733514"></a>

## make_expr_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/make_expr_.hpp, строка 135 · function

```
BOOST_FORCEINLINE result_type make_expr_::operator ()(typename add_reference<A0>::type a0,typename add_reference<A1>::type a1,typename add_reference<A2>::type a2,typename add_reference<A3>::type a3) const
```

AST · строки 135–141

```
137 Объявляет — expr_type const that = { boost::proto::detail::protoify< A0 , Domain >()(a0) , boost::proto::detail::protoify< A1 , Domain >()(a1) , boost::proto::detail::protoify< A2 , Domain >()(a2) , boost::proto::detail::protoify< A3 , Domain >()(a3) };
140 Возвращает proto_generator()(that)
```

<a id="sym-1733515"></a>

## make_expr_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/make_expr_.hpp, строка 165 · function

```
BOOST_FORCEINLINE result_type make_expr_::operator ()(typename add_reference<A0>::type a0,typename add_reference<A1>::type a1,typename add_reference<A2>::type a2,typename add_reference<A3>::type a3,typename add_reference<A4>::type a4) const
```

AST · строки 165–171

```
167 Объявляет — expr_type const that = { boost::proto::detail::protoify< A0 , Domain >()(a0) , boost::proto::detail::protoify< A1 , Domain >()(a1) , boost::proto::detail::protoify< A2 , Domain >()(a2) , boost::proto::detail::protoify< A3 , Domain >()(a3) , boost::proto::detail::protoify< A4 , Domain >()(a4) };
170 Возвращает proto_generator()(that)
```

<a id="sym-1733516"></a>

## make_expr_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/make_expr_.hpp, строка 195 · function

```
BOOST_FORCEINLINE result_type make_expr_::operator ()(typename add_reference<A0>::type a0,typename add_reference<A1>::type a1,typename add_reference<A2>::type a2,typename add_reference<A3>::type a3,typename add_reference<A4>::type a4,typename add_reference<A5>::type a5) const
```

AST · строки 195–201

```
197 Объявляет — expr_type const that = { boost::proto::detail::protoify< A0 , Domain >()(a0) , boost::proto::detail::protoify< A1 , Domain >()(a1) , boost::proto::detail::protoify< A2 , Domain >()(a2) , boost::proto::detail::protoify< A3 , Domain >()(a3) , boost::proto::detail::protoify< A4 , Domain >()(a4) , boost::proto::detail::protoify< A5 , Domain >()(a5) };
200 Возвращает proto_generator()(that)
```

<a id="sym-1733517"></a>

## make_expr_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/make_expr_.hpp, строка 225 · function

```
BOOST_FORCEINLINE result_type make_expr_::operator ()(typename add_reference<A0>::type a0,typename add_reference<A1>::type a1,typename add_reference<A2>::type a2,typename add_reference<A3>::type a3,typename add_reference<A4>::type a4,typename add_reference<A5>::type a5,typename add_reference<A6>::type a6) const
```

AST · строки 225–231

```
227 Объявляет — expr_type const that = { boost::proto::detail::protoify< A0 , Domain >()(a0) , boost::proto::detail::protoify< A1 , Domain >()(a1) , boost::proto::detail::protoify< A2 , Domain >()(a2) , boost::proto::detail::protoify< A3 , Domain >()(a3) , boost::proto::detail::protoify< A4 , Domain >()(a4) , boost::proto::detail::protoify< A5 , Domain >()(a5) , boost::proto::detail::protoify< A6 , Domain >()(a6) };
230 Возвращает proto_generator()(that)
```

<a id="sym-1733518"></a>

## make_expr_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/make_expr_.hpp, строка 255 · function

```
BOOST_FORCEINLINE result_type make_expr_::operator ()(typename add_reference<A0>::type a0,typename add_reference<A1>::type a1,typename add_reference<A2>::type a2,typename add_reference<A3>::type a3,typename add_reference<A4>::type a4,typename add_reference<A5>::type a5,typename add_reference<A6>::type a6,typename add_reference<A7>::type a7) const
```

AST · строки 255–261

```
257 Объявляет — expr_type const that = { boost::proto::detail::protoify< A0 , Domain >()(a0) , boost::proto::detail::protoify< A1 , Domain >()(a1) , boost::proto::detail::protoify< A2 , Domain >()(a2) , boost::proto::detail::protoify< A3 , Domain >()(a3) , boost::proto::detail::protoify< A4 , Domain >()(a4) , boost::proto::detail::protoify< A5 , Domain >()(a5) , boost::proto::detail::protoify< A6 , Domain >()(a6) , boost::proto::detail::protoify< A7 , Domain >()(a7) };
260 Возвращает proto_generator()(that)
```

<a id="sym-1733519"></a>

## make_expr_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/make_expr_.hpp, строка 285 · function

```
BOOST_FORCEINLINE result_type make_expr_::operator ()(typename add_reference<A0>::type a0,typename add_reference<A1>::type a1,typename add_reference<A2>::type a2,typename add_reference<A3>::type a3,typename add_reference<A4>::type a4,typename add_reference<A5>::type a5,typename add_reference<A6>::type a6,typename add_reference<A7>::type a7,typename add_reference<A8>::type a8) const
```

AST · строки 285–291

```
287 Объявляет — expr_type const that = { boost::proto::detail::protoify< A0 , Domain >()(a0) , boost::proto::detail::protoify< A1 , Domain >()(a1) , boost::proto::detail::protoify< A2 , Domain >()(a2) , boost::proto::detail::protoify< A3 , Domain >()(a3) , boost::proto::detail::protoify< A4 , Domain >()(a4) , boost::proto::detail::protoify< A5 , Domain >()(a5) , boost::proto::detail::protoify< A6 , Domain >()(a6) , boost::proto::detail::protoify< A7 , Domain >()(a7) , boost::proto::detail::protoify< A8 , Domain >()(a8) };
290 Возвращает proto_generator()(that)
```

<a id="sym-1733520"></a>

## make_expr_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/make_expr_.hpp, строка 315 · function

```
BOOST_FORCEINLINE result_type make_expr_::operator ()(typename add_reference<A0>::type a0,typename add_reference<A1>::type a1,typename add_reference<A2>::type a2,typename add_reference<A3>::type a3,typename add_reference<A4>::type a4,typename add_reference<A5>::type a5,typename add_reference<A6>::type a6,typename add_reference<A7>::type a7,typename add_reference<A8>::type a8,typename add_reference<A9>::type a9) const
```

AST · строки 315–321

```
317 Объявляет — expr_type const that = { boost::proto::detail::protoify< A0 , Domain >()(a0) , boost::proto::detail::protoify< A1 , Domain >()(a1) , boost::proto::detail::protoify< A2 , Domain >()(a2) , boost::proto::detail::protoify< A3 , Domain >()(a3) , boost::proto::detail::protoify< A4 , Domain >()(a4) , boost::proto::detail::protoify< A5 , Domain >()(a5) , boost::proto::detail::protoify< A6 , Domain >()(a6) , boost::proto::detail::protoify< A7 , Domain >()(a7) , boost::proto::detail::protoify< A8 , Domain >()(a8) , boost::proto::detail::protoify< A9 , Domain >()(a9) };
320 Возвращает proto_generator()(that)
```

<a id="sym-1733521"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/make_expr_funop.hpp, строка 28 · function

```
BOOST_FORCEINLINE typename result_of::make_expr<Tag,Domain,const A0,const A1>::type const operator ()(const A0 & a0,const A1 & a1) const
```

AST · строки 28–35

```
30 Возвращает proto::detail::make_expr_< Tag , Domain , const A0 , const A1 >()(a0 , a1)
```

<a id="sym-1733522"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/make_expr_funop.hpp, строка 56 · function

```
BOOST_FORCEINLINE typename result_of::make_expr<Tag,Domain,const A0,const A1,const A2>::type const operator ()(const A0 & a0,const A1 & a1,const A2 & a2) const
```

AST · строки 56–63

```
58 Возвращает proto::detail::make_expr_< Tag , Domain , const A0 , const A1 , const A2 >()(a0 , a1 , a2)
```

<a id="sym-1733523"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/make_expr_funop.hpp, строка 84 · function

```
BOOST_FORCEINLINE typename result_of::make_expr<Tag,Domain,const A0,const A1,const A2,const A3>::type const operator ()(const A0 & a0,const A1 & a1,const A2 & a2,const A3 & a3) const
```

AST · строки 84–91

```
86 Возвращает proto::detail::make_expr_< Tag , Domain , const A0 , const A1 , const A2 , const A3 >()(a0 , a1 , a2 , a3)
```

<a id="sym-1733524"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/make_expr_funop.hpp, строка 112 · function

```
BOOST_FORCEINLINE typename result_of::make_expr<Tag,Domain,const A0,const A1,const A2,const A3,const A4>::type const operator ()(const A0 & a0,const A1 & a1,const A2 & a2,const A3 & a3,const A4 & a4) const
```

AST · строки 112–119

```
114 Возвращает proto::detail::make_expr_< Tag , Domain , const A0 , const A1 , const A2 , const A3 , const A4 >()(a0 , a1 , a2 , a3 , a4)
```

<a id="sym-1733525"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/make_expr_funop.hpp, строка 140 · function

```
operator ()(const A0 & a0,const A1 & a1,const A2 & a2,const A3 & a3,const A4 & a4,const A5 & a5) const
```

AST · строки 140–147

```
142 Возвращает proto::detail::make_expr_< Tag , Domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 >()(a0 , a1 , a2 , a3 , a4 , a5)
```

<a id="sym-1733526"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/make_expr_funop.hpp, строка 168 · function

```
operator ()(const A0 & a0,const A1 & a1,const A2 & a2,const A3 & a3,const A4 & a4,const A5 & a5,const A6 & a6) const
```

AST · строки 168–175

```
170 Возвращает proto::detail::make_expr_< Tag , Domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 , const A6 >()(a0 , a1 , a2 , a3 , a4 , a5 , a6)
```

<a id="sym-1733527"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/make_expr_funop.hpp, строка 196 · function

```
operator ()(const A0 & a0,const A1 & a1,const A2 & a2,const A3 & a3,const A4 & a4,const A5 & a5,const A6 & a6,const A7 & a7) const
```

AST · строки 196–203

```
198 Возвращает proto::detail::make_expr_< Tag , Domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 , const A6 , const A7 >()(a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7)
```

<a id="sym-1733528"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/make_expr_funop.hpp, строка 224 · function

```
operator ()(const A0 & a0,const A1 & a1,const A2 & a2,const A3 & a3,const A4 & a4,const A5 & a5,const A6 & a6,const A7 & a7,const A8 & a8) const
```

AST · строки 224–231

```
226 Возвращает proto::detail::make_expr_< Tag , Domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 , const A6 , const A7 , const A8 >()(a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7 , a8)
```

<a id="sym-1733529"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/make_expr_funop.hpp, строка 252 · function

```
operator ()(const A0 & a0,const A1 & a1,const A2 & a2,const A3 & a3,const A4 & a4,const A5 & a5,const A6 & a6,const A7 & a7,const A8 & a8,const A9 & a9) const
```

AST · строки 252–259

```
254 Возвращает proto::detail::make_expr_< Tag , Domain , const A0 , const A1 , const A2 , const A3 , const A4 , const A5 , const A6 , const A7 , const A8 , const A9 >()(a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7 , a8 , a9)
```

<a id="sym-1733530"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/memfun_funop.hpp, строка 10 · function

```
BOOST_FORCEINLINE result_type operator ()(A0 const & a0) const
```

AST с фрагментами · строки 10–14

```
12 Вызывает BOOST_PROTO_USE_GET_POINTER()
13 Возвращает (BOOST_PROTO_GET_POINTER(V, obj) ->* pmf)(a0)
```

<a id="sym-1733531"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/memfun_funop.hpp, строка 17 · function

```
BOOST_FORCEINLINE result_type operator ()(A0 const & a0,A1 const & a1) const
```

AST с фрагментами · строки 17–21

```
19 Вызывает BOOST_PROTO_USE_GET_POINTER()
20 Возвращает (BOOST_PROTO_GET_POINTER(V, obj) ->* pmf)(a0 , a1)
```

<a id="sym-1733532"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/memfun_funop.hpp, строка 24 · function

```
BOOST_FORCEINLINE result_type operator ()(A0 const & a0,A1 const & a1,A2 const & a2) const
```

AST с фрагментами · строки 24–28

```
26 Вызывает BOOST_PROTO_USE_GET_POINTER()
27 Возвращает (BOOST_PROTO_GET_POINTER(V, obj) ->* pmf)(a0 , a1 , a2)
```

<a id="sym-1733533"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/memfun_funop.hpp, строка 31 · function

```
BOOST_FORCEINLINE result_type operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3) const
```

AST с фрагментами · строки 31–35

```
33 Вызывает BOOST_PROTO_USE_GET_POINTER()
34 Возвращает (BOOST_PROTO_GET_POINTER(V, obj) ->* pmf)(a0 , a1 , a2 , a3)
```

<a id="sym-1733534"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/memfun_funop.hpp, строка 38 · function

```
BOOST_FORCEINLINE result_type operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4) const
```

AST с фрагментами · строки 38–42

```
40 Вызывает BOOST_PROTO_USE_GET_POINTER()
41 Возвращает (BOOST_PROTO_GET_POINTER(V, obj) ->* pmf)(a0 , a1 , a2 , a3 , a4)
```

<a id="sym-1733535"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/memfun_funop.hpp, строка 45 · function

```
BOOST_FORCEINLINE result_type operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5) const
```

AST с фрагментами · строки 45–49

```
47 Вызывает BOOST_PROTO_USE_GET_POINTER()
48 Возвращает (BOOST_PROTO_GET_POINTER(V, obj) ->* pmf)(a0 , a1 , a2 , a3 , a4 , a5)
```

<a id="sym-1733536"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/memfun_funop.hpp, строка 52 · function

```
BOOST_FORCEINLINE result_type operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6) const
```

AST с фрагментами · строки 52–56

```
54 Вызывает BOOST_PROTO_USE_GET_POINTER()
55 Возвращает (BOOST_PROTO_GET_POINTER(V, obj) ->* pmf)(a0 , a1 , a2 , a3 , a4 , a5 , a6)
```

<a id="sym-1733537"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/memfun_funop.hpp, строка 59 · function

```
BOOST_FORCEINLINE result_type operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6,A7 const & a7) const
```

AST с фрагментами · строки 59–63

```
61 Вызывает BOOST_PROTO_USE_GET_POINTER()
62 Возвращает (BOOST_PROTO_GET_POINTER(V, obj) ->* pmf)(a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7)
```

<a id="sym-1733538"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/memfun_funop.hpp, строка 66 · function

```
BOOST_FORCEINLINE result_type operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6,A7 const & a7,A8 const & a8) const
```

AST с фрагментами · строки 66–70

```
68 Вызывает BOOST_PROTO_USE_GET_POINTER()
69 Возвращает (BOOST_PROTO_GET_POINTER(V, obj) ->* pmf)(a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7 , a8)
```

<a id="sym-1733539"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/memfun_funop.hpp, строка 73 · function

```
BOOST_FORCEINLINE result_type operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6,A7 const & a7,A8 const & a8,A9 const & a9) const
```

AST с фрагментами · строки 73–77

```
75 Вызывает BOOST_PROTO_USE_GET_POINTER()
76 Возвращает (BOOST_PROTO_GET_POINTER(V, obj) ->* pmf)(a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7 , a8 , a9)
```

<a id="sym-1733540"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/poly_function_funop.hpp, строка 22 · function

```
result<Derived const (A0 const &)>::type operator ()(A0 const & a0) const
```

AST · строки 22–30

```
24 Объявляет — result< Derived const( A0 const & ) > impl;
29 Возвращает impl(static_cast<typename normalize_arg<A0 const &> ::reference>(a0))
```

<a id="sym-1733541"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/poly_function_funop.hpp, строка 45 · function

```
result<Derived const (A0 const &,A1 const &)>::type operator ()(A0 const & a0,A1 const & a1) const
```

AST · строки 45–53

```
47 Объявляет — result< Derived const( A0 const & , A1 const & ) > impl;
52 Возвращает impl(static_cast<typename normalize_arg<A0 const &> ::reference>(a0) , static_cast<typename normalize_arg<A1 const &> ::reference>(a1))
```

<a id="sym-1733542"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/poly_function_funop.hpp, строка 68 · function

```
result<Derived const (A0 const &,A1 const &,A2 const &)>::type operator ()(A0 const & a0,A1 const & a1,A2 const & a2) const
```

AST · строки 68–76

```
70 Объявляет — result< Derived const( A0 const & , A1 const & , A2 const & ) > impl;
75 Возвращает impl(static_cast<typename normalize_arg<A0 const &> ::reference>(a0) , static_cast<typename normalize_arg<A1 const &> ::reference>(a1) , static_cast<typename normalize_arg<A2 const &> ::reference>(a2))
```

<a id="sym-1733543"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/poly_function_funop.hpp, строка 91 · function

```
result<Derived const (A0 const &,A1 const &,A2 const &,A3 const &)>::type operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3) const
```

AST · строки 91–99

```
93 Объявляет — result< Derived const( A0 const & , A1 const & , A2 const & , A3 const & ) > impl;
98 Возвращает impl(static_cast<typename normalize_arg<A0 const &> ::reference>(a0) , static_cast<typename normalize_arg<A1 const &> ::reference>(a1) , static_cast<typename normalize_arg<A2 const &> ::reference>(a2) , static_cast<typename normalize_arg<A3 const &> ::reference>(a3))
```

<a id="sym-1733544"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/poly_function_funop.hpp, строка 114 · function

```
result<Derived const (A0 const &,A1 const &,A2 const &,A3 const &,A4 const &)>::type operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4) const
```

AST · строки 114–122

```
116 Объявляет — result< Derived const( A0 const & , A1 const & , A2 const & , A3 const & , A4 const & ) > impl;
121 Возвращает impl(static_cast<typename normalize_arg<A0 const &> ::reference>(a0) , static_cast<typename normalize_arg<A1 const &> ::reference>(a1) , static_cast<typename normalize_arg<A2 const &> ::reference>(a2) , static_cast<typename normalize_arg<A3 const &> ::reference>(a3) , static_cast<typename normalize_arg<A4 const &> ::reference>(a4))
```

<a id="sym-1733545"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/poly_function_funop.hpp, строка 137 · function

```
result<Derived const (A0 const &,A1 const &,A2 const &,A3 const &,A4 const &,A5 const &)>::type operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5) const
```

AST · строки 137–145

```
139 Объявляет — result< Derived const( A0 const & , A1 const & , A2 const & , A3 const & , A4 const & , A5 const & ) > impl;
144 Возвращает impl(static_cast<typename normalize_arg<A0 const &> ::reference>(a0) , static_cast<typename normalize_arg<A1 const &> ::reference>(a1) , static_cast<typename normalize_arg<A2 const &> ::reference>(a2) , static_cast<typename normalize_arg<A3 const &> ::reference>(a3) , static_cast<typename normalize_arg<A4 const &> ::reference>(a4) , static_cast<typename normalize_arg<A5 const &> ::reference>(a5))
```

<a id="sym-1733546"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/poly_function_funop.hpp, строка 160 · function

```
result<Derived const (A0 const &,A1 const &,A2 const &,A3 const &,A4 const &,A5 const &,A6 const &)>::type operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6) const
```

AST · строки 160–168

```
162 Объявляет — result< Derived const( A0 const & , A1 const & , A2 const & , A3 const & , A4 const & , A5 const & , A6 const & ) > impl;
167 Возвращает impl(static_cast<typename normalize_arg<A0 const &> ::reference>(a0) , static_cast<typename normalize_arg<A1 const &> ::reference>(a1) , static_cast<typename normalize_arg<A2 const &> ::reference>(a2) , static_cast<typename normalize_arg<A3 const &> ::reference>(a3) , static_cast<typename normalize_arg<A4 const &> ::reference>(a4) , static_cast<typename normalize_arg<A5 const &> ::reference>(a5) , static_cast<typename normalize_arg<A6 const &> ::reference>(a6))
```

<a id="sym-1733547"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/poly_function_funop.hpp, строка 183 · function

```
result<Derived const (A0 const &,A1 const &,A2 const &,A3 const &,A4 const &,A5 const &,A6 const &,A7 const &)>::type operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6,A7 const & a7) const
```

AST · строки 183–191

```
185 Объявляет — result< Derived const( A0 const & , A1 const & , A2 const & , A3 const & , A4 const & , A5 const & , A6 const & , A7 const & ) > impl;
190 Возвращает impl(static_cast<typename normalize_arg<A0 const &> ::reference>(a0) , static_cast<typename normalize_arg<A1 const &> ::reference>(a1) , static_cast<typename normalize_arg<A2 const &> ::reference>(a2) , static_cast<typename normalize_arg<A3 const &> ::reference>(a3) , static_cast<typename normalize_arg<A4 const &> ::reference>(a4) , static_cast<typename normalize_arg<A5 const &> ::reference>(a5) , static_cast<typename normalize_arg<A6 const &> ::reference>(a6) , static_cast<typename normalize_arg<A7 const &> ::reference>(a7))
```

<a id="sym-1733548"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/poly_function_funop.hpp, строка 206 · function

```
result<Derived const (A0 const &,A1 const &,A2 const &,A3 const &,A4 const &,A5 const &,A6 const &,A7 const &,A8 const &)>::type operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6,A7 const & a7,A8 const & a8) const
```

AST · строки 206–214

```
208 Объявляет — result< Derived const( A0 const & , A1 const & , A2 const & , A3 const & , A4 const & , A5 const & , A6 const & , A7 const & , A8 const & ) > impl;
213 Возвращает impl(static_cast<typename normalize_arg<A0 const &> ::reference>(a0) , static_cast<typename normalize_arg<A1 const &> ::reference>(a1) , static_cast<typename normalize_arg<A2 const &> ::reference>(a2) , static_cast<typename normalize_arg<A3 const &> ::reference>(a3) , static_cast<typename normalize_arg<A4 const &> ::reference>(a4) , static_cast<typename normalize_arg<A5 const &> ::reference>(a5) , static_cast<typename normalize_arg<A6 const &> ::reference>(a6) , static_cast<typename normalize_arg<A7 const &> ::reference>(a7) , static_cast<typename normalize_arg<A8 const &> ::reference>(a8))
```

<a id="sym-1733549"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/poly_function_funop.hpp, строка 229 · function

```
result<Derived const (A0 const &,A1 const &,A2 const &,A3 const &,A4 const &,A5 const &,A6 const &,A7 const &,A8 const &,A9 const &)>::type operator ()(A0 const & a0,A1 const & a1,A2 const & a2,A3 const & a3,A4 const & a4,A5 const & a5,A6 const & a6,A7 const & a7,A8 const & a8,A9 const & a9) const
```

AST · строки 229–237

```
231 Объявляет — result< Derived const( A0 const & , A1 const & , A2 const & , A3 const & , A4 const & , A5 const & , A6 const & , A7 const & , A8 const & , A9 const & ) > impl;
236 Возвращает impl(static_cast<typename normalize_arg<A0 const &> ::reference>(a0) , static_cast<typename normalize_arg<A1 const &> ::reference>(a1) , static_cast<typename normalize_arg<A2 const &> ::reference>(a2) , static_cast<typename normalize_arg<A3 const &> ::reference>(a3) , static_cast<typename normalize_arg<A4 const &> ::reference>(a4) , static_cast<typename normalize_arg<A5 const &> ::reference>(a5) , static_cast<typename normalize_arg<A6 const &> ::reference>(a6) , static_cast<typename normalize_arg<A7 const &> ::reference>(a7) , static_cast<typename normalize_arg<A8 const &> ::reference>(a8) , static_cast<typename normalize_arg<A9 const &> ::reference>(a9))
```

<a id="sym-1733550"></a>

## template_arity_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/template_arity_helper.hpp, строка 13 · prototype

```
sized_type<2>::type template_arity_helper(F<T0> **,mpl::int_<1> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1733551"></a>

## template_arity_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/template_arity_helper.hpp, строка 19 · prototype

```
sized_type<3>::type template_arity_helper(F<T0,T1> **,mpl::int_<2> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1733552"></a>

## template_arity_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/template_arity_helper.hpp, строка 25 · prototype

```
sized_type<4>::type template_arity_helper(F<T0,T1,T2> **,mpl::int_<3> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1733553"></a>

## template_arity_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/template_arity_helper.hpp, строка 31 · prototype

```
sized_type<5>::type template_arity_helper(F<T0,T1,T2,T3> **,mpl::int_<4> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1733554"></a>

## template_arity_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/template_arity_helper.hpp, строка 37 · prototype

```
sized_type<6>::type template_arity_helper(F<T0,T1,T2,T3,T4> **,mpl::int_<5> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1733555"></a>

## template_arity_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/template_arity_helper.hpp, строка 43 · prototype

```
sized_type<7>::type template_arity_helper(F<T0,T1,T2,T3,T4,T5> **,mpl::int_<6> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1733556"></a>

## template_arity_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/template_arity_helper.hpp, строка 49 · prototype

```
sized_type<8>::type template_arity_helper(F<T0,T1,T2,T3,T4,T5,T6> **,mpl::int_<7> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1733557"></a>

## template_arity_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/template_arity_helper.hpp, строка 55 · prototype

```
sized_type<9>::type template_arity_helper(F<T0,T1,T2,T3,T4,T5,T6,T7> **,mpl::int_<8> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1733558"></a>

## template_arity_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/template_arity_helper.hpp, строка 61 · prototype

```
sized_type<10>::type template_arity_helper(F<T0,T1,T2,T3,T4,T5,T6,T7,T8> **,mpl::int_<9> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1733559"></a>

## template_arity_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/template_arity_helper.hpp, строка 67 · prototype

```
sized_type<11>::type template_arity_helper(F<T0,T1,T2,T3,T4,T5,T6,T7,T8,T9> **,mpl::int_<10> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1733560"></a>

## result_of::child_c::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/traits.hpp, строка 48 · function

```
BOOST_FORCEINLINE type result_of::child_c::call(Expr & e)
```

AST · строки 48–51

```
50 Возвращает e.proto_base().child0
```

<a id="sym-1733561"></a>

## result_of::child_c::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/traits.hpp, строка 70 · function

```
BOOST_FORCEINLINE type result_of::child_c::call(Expr const & e)
```

AST · строки 70–73

```
72 Возвращает e.proto_base().child0
```

<a id="sym-1733562"></a>

## result_of::child_c::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/traits.hpp, строка 190 · function

```
BOOST_FORCEINLINE type result_of::child_c::call(Expr & e)
```

AST · строки 190–193

```
192 Возвращает e.proto_base().child1
```

<a id="sym-1733563"></a>

## result_of::child_c::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/traits.hpp, строка 212 · function

```
BOOST_FORCEINLINE type result_of::child_c::call(Expr const & e)
```

AST · строки 212–215

```
214 Возвращает e.proto_base().child1
```

<a id="sym-1733564"></a>

## result_of::child_c::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/traits.hpp, строка 332 · function

```
BOOST_FORCEINLINE type result_of::child_c::call(Expr & e)
```

AST · строки 332–335

```
334 Возвращает e.proto_base().child2
```

<a id="sym-1733565"></a>

## result_of::child_c::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/traits.hpp, строка 354 · function

```
BOOST_FORCEINLINE type result_of::child_c::call(Expr const & e)
```

AST · строки 354–357

```
356 Возвращает e.proto_base().child2
```

<a id="sym-1733566"></a>

## result_of::child_c::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/traits.hpp, строка 474 · function

```
BOOST_FORCEINLINE type result_of::child_c::call(Expr & e)
```

AST · строки 474–477

```
476 Возвращает e.proto_base().child3
```

<a id="sym-1733567"></a>

## result_of::child_c::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/traits.hpp, строка 496 · function

```
BOOST_FORCEINLINE type result_of::child_c::call(Expr const & e)
```

AST · строки 496–499

```
498 Возвращает e.proto_base().child3
```

<a id="sym-1733568"></a>

## result_of::child_c::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/traits.hpp, строка 616 · function

```
BOOST_FORCEINLINE type result_of::child_c::call(Expr & e)
```

AST · строки 616–619

```
618 Возвращает e.proto_base().child4
```

<a id="sym-1733569"></a>

## result_of::child_c::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/traits.hpp, строка 638 · function

```
BOOST_FORCEINLINE type result_of::child_c::call(Expr const & e)
```

AST · строки 638–641

```
640 Возвращает e.proto_base().child4
```

<a id="sym-1733570"></a>

## result_of::child_c::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/traits.hpp, строка 758 · function

```
BOOST_FORCEINLINE type result_of::child_c::call(Expr & e)
```

AST · строки 758–761

```
760 Возвращает e.proto_base().child5
```

<a id="sym-1733571"></a>

## result_of::child_c::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/traits.hpp, строка 780 · function

```
BOOST_FORCEINLINE type result_of::child_c::call(Expr const & e)
```

AST · строки 780–783

```
782 Возвращает e.proto_base().child5
```

<a id="sym-1733572"></a>

## result_of::child_c::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/traits.hpp, строка 900 · function

```
BOOST_FORCEINLINE type result_of::child_c::call(Expr & e)
```

AST · строки 900–903

```
902 Возвращает e.proto_base().child6
```

<a id="sym-1733573"></a>

## result_of::child_c::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/traits.hpp, строка 922 · function

```
BOOST_FORCEINLINE type result_of::child_c::call(Expr const & e)
```

AST · строки 922–925

```
924 Возвращает e.proto_base().child6
```

<a id="sym-1733574"></a>

## result_of::child_c::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/traits.hpp, строка 1042 · function

```
BOOST_FORCEINLINE type result_of::child_c::call(Expr & e)
```

AST · строки 1042–1045

```
1044 Возвращает e.proto_base().child7
```

<a id="sym-1733575"></a>

## result_of::child_c::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/traits.hpp, строка 1064 · function

```
BOOST_FORCEINLINE type result_of::child_c::call(Expr const & e)
```

AST · строки 1064–1067

```
1066 Возвращает e.proto_base().child7
```

<a id="sym-1733576"></a>

## result_of::child_c::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/traits.hpp, строка 1184 · function

```
BOOST_FORCEINLINE type result_of::child_c::call(Expr & e)
```

AST · строки 1184–1187

```
1186 Возвращает e.proto_base().child8
```

<a id="sym-1733577"></a>

## result_of::child_c::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/traits.hpp, строка 1206 · function

```
BOOST_FORCEINLINE type result_of::child_c::call(Expr const & e)
```

AST · строки 1206–1209

```
1208 Возвращает e.proto_base().child8
```

<a id="sym-1733578"></a>

## result_of::child_c::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/traits.hpp, строка 1326 · function

```
BOOST_FORCEINLINE type result_of::child_c::call(Expr & e)
```

AST · строки 1326–1329

```
1328 Возвращает e.proto_base().child9
```

<a id="sym-1733579"></a>

## result_of::child_c::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/traits.hpp, строка 1348 · function

```
BOOST_FORCEINLINE type result_of::child_c::call(Expr const & e)
```

AST · строки 1348–1351

```
1350 Возвращает e.proto_base().child9
```

<a id="sym-1733580"></a>

## result_of::child_c::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/traits.hpp, строка 1459 · function

```
BOOST_FORCEINLINE type result_of::child_c::call(Expr & e)
```

AST · строки 1459–1462

```
1461 Возвращает e.proto_base().child10
```

<a id="sym-1733581"></a>

## result_of::child_c::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/traits.hpp, строка 1481 · function

```
BOOST_FORCEINLINE type result_of::child_c::call(Expr const & e)
```

AST · строки 1481–1484

```
1483 Возвращает e.proto_base().child10
```

<a id="sym-1733582"></a>

## unpack_expr_::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/unpack_expr_.hpp, строка 28 · function

```
BOOST_FORCEINLINE type const unpack_expr_::call(Sequence const & sequence)
```

AST · строки 28–31

```
30 Возвращает proto::detail::protoify<terminal_type, Domain>()(fusion::at_c<0>(sequence))
```

<a id="sym-1733583"></a>

## unpack_expr_::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/unpack_expr_.hpp, строка 50 · function

```
BOOST_FORCEINLINE type const unpack_expr_::call(Sequence const & sequence)
```

AST · строки 50–57

```
52 Объявляет — fusion_iterator0 it0 = fusion::begin(sequence);
53 Объявляет — expr_type const that = { detail::protoify< typename add_const< typename fusion::result_of::value_of< fusion_iterator0 >::type >::type , Domain >()(*it0) };
56 Возвращает proto_generator()(that)
```

<a id="sym-1733584"></a>

## unpack_expr_::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/unpack_expr_.hpp, строка 75 · function

```
BOOST_FORCEINLINE type const unpack_expr_::call(Sequence const & sequence)
```

Возвращает результат other::call с аргументами sequence. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает other::call(sequence)
```

<a id="sym-1733585"></a>

## unpack_expr_::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/unpack_expr_.hpp, строка 93 · function

```
BOOST_FORCEINLINE type const unpack_expr_::call(Sequence const & sequence)
```

AST · строки 93–100

```
95 Объявляет — fusion_iterator0 it0 = fusion::begin(sequence);
95 Объявляет — fusion_iterator1 it1 = fusion::next(it0);
96 Объявляет — expr_type const that = { detail::protoify< typename add_const< typename fusion::result_of::value_of< fusion_iterator0 >::type >::type , Domain >()(*it0) , detail::protoify< typename add_const< typename fusion::result_of::value_of< fusion_iterator1 >::type >::type , Domain >()(*it1) };
99 Возвращает proto_generator()(that)
```

<a id="sym-1733586"></a>

## unpack_expr_::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/unpack_expr_.hpp, строка 118 · function

```
BOOST_FORCEINLINE type const unpack_expr_::call(Sequence const & sequence)
```

Возвращает результат other::call с аргументами sequence. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–121

```
120 Возвращает other::call(sequence)
```

<a id="sym-1733587"></a>

## unpack_expr_::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/unpack_expr_.hpp, строка 136 · function

```
BOOST_FORCEINLINE type const unpack_expr_::call(Sequence const & sequence)
```

AST · строки 136–143

```
138 Объявляет — fusion_iterator0 it0 = fusion::begin(sequence);
138 Объявляет — fusion_iterator1 it1 = fusion::next(it0);
138 Объявляет — fusion_iterator2 it2 = fusion::next(it1);
139 Объявляет — expr_type const that = { detail::protoify< typename add_const< typename fusion::result_of::value_of< fusion_iterator0 >::type >::type , Domain >()(*it0) , detail::protoify< typename add_const< typename fusion::result_of::value_of< fusion_iterator1 >::type >::type , Domain >()(*it1) , detail::protoify< typename add_const< typename fusion::result_of::value_of< fusion_iterator2 >::type >::type , Domain >()(*it2) };
142 Возвращает proto_generator()(that)
```

<a id="sym-1733588"></a>

## unpack_expr_::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/unpack_expr_.hpp, строка 161 · function

```
BOOST_FORCEINLINE type const unpack_expr_::call(Sequence const & sequence)
```

Возвращает результат other::call с аргументами sequence. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–164

```
163 Возвращает other::call(sequence)
```

<a id="sym-1733589"></a>

## unpack_expr_::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/unpack_expr_.hpp, строка 179 · function

```
BOOST_FORCEINLINE type const unpack_expr_::call(Sequence const & sequence)
```

AST · строки 179–186

```
181 Объявляет — fusion_iterator0 it0 = fusion::begin(sequence);
181 Объявляет — fusion_iterator1 it1 = fusion::next(it0);
181 Объявляет — fusion_iterator2 it2 = fusion::next(it1);
181 Объявляет — fusion_iterator3 it3 = fusion::next(it2);
182 Объявляет — expr_type const that = { detail::protoify< typename add_const< typename fusion::result_of::value_of< fusion_iterator0 >::type >::type , Domain >()(*it0) , detail::protoify< typename add_const< typename fusion::result_of::value_of< fusion_iterator1 >::type >::type , Domain >()(*it1) , detail::protoify< typename add_const< typename fusion::result_of::value_of< fusion_iterator2 >::type >::type , Domain >()(*it2) , detail::protoify< typename add_const< typename fusion::result_of::value_of< fusion_iterator3 >::type >::type , Domain >()(*it3) };
185 Возвращает proto_generator()(that)
```

<a id="sym-1733590"></a>

## unpack_expr_::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/unpack_expr_.hpp, строка 204 · function

```
BOOST_FORCEINLINE type const unpack_expr_::call(Sequence const & sequence)
```

Возвращает результат other::call с аргументами sequence. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–207

```
206 Возвращает other::call(sequence)
```

<a id="sym-1733591"></a>

## unpack_expr_::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/unpack_expr_.hpp, строка 222 · function

```
BOOST_FORCEINLINE type const unpack_expr_::call(Sequence const & sequence)
```

AST · строки 222–229

```
224 Объявляет — fusion_iterator0 it0 = fusion::begin(sequence);
224 Объявляет — fusion_iterator1 it1 = fusion::next(it0);
224 Объявляет — fusion_iterator2 it2 = fusion::next(it1);
224 Объявляет — fusion_iterator3 it3 = fusion::next(it2);
224 Объявляет — fusion_iterator4 it4 = fusion::next(it3);
225 Объявляет — expr_type const that = { detail::protoify< typename add_const< typename fusion::result_of::value_of< fusion_iterator0 >::type >::type , Domain >()(*it0) , detail::protoify< typename add_const< typename fusion::result_of::value_of< fusion_iterator1 >::type >::type , Domain >()(*it1) , detail::protoify< typename add_const< typename fusion::result_of::value_of< fusion_iterator2 >::type >::type , Domain >()(*it2) , detail::protoify< typename add_const< typename fusion::result_of::value_of< fusion_iterator3 >::type >::type , Domain >()(*it3) , detail::protoify< typename add_const< typename fusion::result_of::value_of< fusion_iterator4 >::type >::type , Domain >()(*it4) };
228 Возвращает proto_generator()(that)
```

<a id="sym-1733592"></a>

## unpack_expr_::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/unpack_expr_.hpp, строка 247 · function

```
BOOST_FORCEINLINE type const unpack_expr_::call(Sequence const & sequence)
```

Возвращает результат other::call с аргументами sequence. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–250

```
249 Возвращает other::call(sequence)
```

<a id="sym-1733593"></a>

## unpack_expr_::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/unpack_expr_.hpp, строка 265 · function

```
BOOST_FORCEINLINE type const unpack_expr_::call(Sequence const & sequence)
```

AST · строки 265–272

```
267 Объявляет — fusion_iterator0 it0 = fusion::begin(sequence);
267 Объявляет — fusion_iterator1 it1 = fusion::next(it0);
267 Объявляет — fusion_iterator2 it2 = fusion::next(it1);
267 Объявляет — fusion_iterator3 it3 = fusion::next(it2);
267 Объявляет — fusion_iterator4 it4 = fusion::next(it3);
267 Объявляет — fusion_iterator5 it5 = fusion::next(it4);
268 Объявляет — expr_type const that = { detail::protoify< typename add_const< typename fusion::result_of::value_of< fusion_iterator0 >::type >::type , Domain >()(*it0) , detail::protoify< typename add_const< typename fusion::result_of::value_of< fusion_iterator1 >::type >::type , Domain >()(*it1) , detail::protoify< typename add_const< typename fusion::result_of::value_of< fusion_iterator2 >::type >::type , Domain >()(*it2) , detail::protoify< typename add_const< typename fusion::result_of::value_of< fusion_iterator3 >::type >::type , Domain >()(*it3) , detail::protoify< typename add_const< typename fusion::result_of::value_of< fusion_iterator4 >::type >::type , Domain >()(*it4) , detail::protoify< typename add_const< typename fusion::result_of::value_of< fusion_iterator5 >::type >::type , Domain >()(*it5) };
271 Возвращает proto_generator()(that)
```

<a id="sym-1733594"></a>

## unpack_expr_::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/unpack_expr_.hpp, строка 290 · function

```
BOOST_FORCEINLINE type const unpack_expr_::call(Sequence const & sequence)
```

Возвращает результат other::call с аргументами sequence. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 290–293

```
292 Возвращает other::call(sequence)
```

<a id="sym-1733595"></a>

## unpack_expr_::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/unpack_expr_.hpp, строка 308 · function

```
BOOST_FORCEINLINE type const unpack_expr_::call(Sequence const & sequence)
```

AST · строки 308–315

```
310 Объявляет — fusion_iterator0 it0 = fusion::begin(sequence);
310 Объявляет — fusion_iterator1 it1 = fusion::next(it0);
310 Объявляет — fusion_iterator2 it2 = fusion::next(it1);
310 Объявляет — fusion_iterator3 it3 = fusion::next(it2);
310 Объявляет — fusion_iterator4 it4 = fusion::next(it3);
310 Объявляет — fusion_iterator5 it5 = fusion::next(it4);
310 Объявляет — fusion_iterator6 it6 = fusion::next(it5);
311 Объявляет — expr_type const that = { detail::protoify< typename add_const< typename fusion::result_of::value_of< fusion_iterator0 >::type >::type , Domain >()(*it0) , detail::protoify< typename add_const< typename fusion::result_of::value_of< fusion_iterator1 >::type >::type , Domain >()(*it1) , detail::protoify< typename add_const< typename fusion::result_of::value_of< fusion_iterator2 >::type >::type , Domain >()(*it2) , detail::protoify< typename add_const< typename fusion::result_of::value_of< fusion_iterator3 >::type >::type , Domain >()(*it3) , detail::protoify< typename add_const< typename fusion::result_of::value_of< fusion_iterator4 >::type >::type , Domain >()(*it4) , detail::protoify< typename add_const< typename fusion::result_of::value_of< fusion_iterator5 >::type >::type , Domain >()(*it5) , detail::protoify< typename add_const< typename fusion::result_of::value_of< fusion_iterator6 >::type >::type , Domain >()(*it6) };
314 Возвращает proto_generator()(that)
```

<a id="sym-1733596"></a>

## unpack_expr_::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/unpack_expr_.hpp, строка 333 · function

```
BOOST_FORCEINLINE type const unpack_expr_::call(Sequence const & sequence)
```

Возвращает результат other::call с аргументами sequence. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 333–336

```
335 Возвращает other::call(sequence)
```

<a id="sym-1733597"></a>

## unpack_expr_::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/unpack_expr_.hpp, строка 351 · function

```
BOOST_FORCEINLINE type const unpack_expr_::call(Sequence const & sequence)
```

AST · строки 351–358

```
353 Объявляет — fusion_iterator0 it0 = fusion::begin(sequence);
353 Объявляет — fusion_iterator1 it1 = fusion::next(it0);
353 Объявляет — fusion_iterator2 it2 = fusion::next(it1);
353 Объявляет — fusion_iterator3 it3 = fusion::next(it2);
353 Объявляет — fusion_iterator4 it4 = fusion::next(it3);
353 Объявляет — fusion_iterator5 it5 = fusion::next(it4);
353 Объявляет — fusion_iterator6 it6 = fusion::next(it5);
353 Объявляет — fusion_iterator7 it7 = fusion::next(it6);
354 Объявляет — expr_type const that = { detail::protoify< typename add_const< typename fusion::result_of::value_of< fusion_iterator0 >::type >::type , Domain >()(*it0) , detail::protoify< typename add_const< typename fusion::result_of::value_of< fusion_iterator1 >::type >::type , Domain >()(*it1) , detail::protoify< typename add_const< typename fusion::result_of::value_of< fusion_iterator2 >::type >::type , Domain >()(*it2) , detail::protoify< typename add_const< typename fusion::result_of::value_of< fusion_iterator3 >::type >::type , Domain >()(*it3) , detail::protoify< typename add_const< typename fusion::result_of::value_of< fusion_iterator4 >::type >::type , Domain >()(*it4) , detail::protoify< typename add_const< typename fusion::result_of::value_of< fusion_iterator5 >::type >::type , Domain >()(*it5) , detail::protoify< typename add_const< typename fusion::result_of::value_of< fusion_iterator6 >::type >::type , Domain >()(*it6) , detail::protoify< typename add_const< typename fusion::result_of::value_of< fusion_iterator7 >::type >::type , Domain >()(*it7) };
357 Возвращает proto_generator()(that)
```

<a id="sym-1733598"></a>

## unpack_expr_::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/unpack_expr_.hpp, строка 376 · function

```
BOOST_FORCEINLINE type const unpack_expr_::call(Sequence const & sequence)
```

Возвращает результат other::call с аргументами sequence. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 376–379

```
378 Возвращает other::call(sequence)
```

<a id="sym-1733599"></a>

## unpack_expr_::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/unpack_expr_.hpp, строка 394 · function

```
BOOST_FORCEINLINE type const unpack_expr_::call(Sequence const & sequence)
```

AST · строки 394–401

```
396 Объявляет — fusion_iterator0 it0 = fusion::begin(sequence);
396 Объявляет — fusion_iterator1 it1 = fusion::next(it0);
396 Объявляет — fusion_iterator2 it2 = fusion::next(it1);
396 Объявляет — fusion_iterator3 it3 = fusion::next(it2);
396 Объявляет — fusion_iterator4 it4 = fusion::next(it3);
396 Объявляет — fusion_iterator5 it5 = fusion::next(it4);
396 Объявляет — fusion_iterator6 it6 = fusion::next(it5);
396 Объявляет — fusion_iterator7 it7 = fusion::next(it6);
396 Объявляет — fusion_iterator8 it8 = fusion::next(it7);
397 Объявляет — expr_type const that = { detail::protoify< typename add_const< typename fusion::result_of::value_of< fusion_iterator0 >::type >::type , Domain >()(*it0) , detail::protoify< typename add_const< typename fusion::result_of::value_of< fusion_iterator1 >::type >::type , Domain >()(*it1) , detail::protoify< typename add_const< typename fusion::result_of::value_of< fusion_iterator2 >::type >::type , Domain >()(*it2) , detail::protoify< typename add_const< typename fusion::result_of::value_of< fusion_iterator3 >::type >::type , Domain >()(*it3) , detail::protoify< typename add_const< typename fusion::result_of::value_of< fusion_iterator4 >::type >::type , Domain >()(*it4) , detail::protoify< typename add_const< typename fusion::result_of::value_of< fusion_iterator5 >::type >::type , Domain >()(*it5) , detail::protoify< typename add_const< typename fusion::result_of::value_of< fusion_iterator6 >::type >::type , Domain >()(*it6) , detail::protoify< typename add_const< typename fusion::result_of::value_of< fusion_iterator7 >::type >::type , Domain >()(*it7) , detail::protoify< typename add_const< typename fusion::result_of::value_of< fusion_iterator8 >::type >::type , Domain >()(*it8) };
400 Возвращает proto_generator()(that)
```

<a id="sym-1733600"></a>

## unpack_expr_::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/unpack_expr_.hpp, строка 419 · function

```
BOOST_FORCEINLINE type const unpack_expr_::call(Sequence const & sequence)
```

Возвращает результат other::call с аргументами sequence. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 419–422

```
421 Возвращает other::call(sequence)
```

<a id="sym-1733601"></a>

## unpack_expr_::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/unpack_expr_.hpp, строка 437 · function

```
BOOST_FORCEINLINE type const unpack_expr_::call(Sequence const & sequence)
```

AST · строки 437–444

```
439 Объявляет — fusion_iterator0 it0 = fusion::begin(sequence);
439 Объявляет — fusion_iterator1 it1 = fusion::next(it0);
439 Объявляет — fusion_iterator2 it2 = fusion::next(it1);
439 Объявляет — fusion_iterator3 it3 = fusion::next(it2);
439 Объявляет — fusion_iterator4 it4 = fusion::next(it3);
439 Объявляет — fusion_iterator5 it5 = fusion::next(it4);
439 Объявляет — fusion_iterator6 it6 = fusion::next(it5);
439 Объявляет — fusion_iterator7 it7 = fusion::next(it6);
439 Объявляет — fusion_iterator8 it8 = fusion::next(it7);
439 Объявляет — fusion_iterator9 it9 = fusion::next(it8);
440 Объявляет — expr_type const that = { detail::protoify< typename add_const< typename fusion::result_of::value_of< fusion_iterator0 >::type >::type , Domain >()(*it0) , detail::protoify< typename add_const< typename fusion::result_of::value_of< fusion_iterator1 >::type >::type , Domain >()(*it1) , detail::protoify< typename add_const< typename fusion::result_of::value_of< fusion_iterator2 >::type >::type , Domain >()(*it2) , detail::protoify< typename add_const< typename fusion::result_of::value_of< fusion_iterator3 >::type >::type , Domain >()(*it3) , detail::protoify< typename add_const< typename fusion::result_of::value_of< fusion_iterator4 >::type >::type , Domain >()(*it4) , detail::protoify< typename add_const< typename fusion::result_of::value_of< fusion_iterator5 >::type >::type , Domain >()(*it5) , detail::protoify< typename add_const< typename fusion::result_of::value_of< fusion_iterator6 >::type >::type , Domain >()(*it6) , detail::protoify< typename add_const< typename fusion::result_of::value_of< fusion_iterator7 >::type >::type , Domain >()(*it7) , detail::protoify< typename add_const< typename fusion::result_of::value_of< fusion_iterator8 >::type >::type , Domain >()(*it8) , detail::protoify< typename add_const< typename fusion::result_of::value_of< fusion_iterator9 >::type >::type , Domain >()(*it9) };
443 Возвращает proto_generator()(that)
```

<a id="sym-1733602"></a>

## unpack_expr_::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/preprocessed/unpack_expr_.hpp, строка 462 · function

```
BOOST_FORCEINLINE type const unpack_expr_::call(Sequence const & sequence)
```

Возвращает результат other::call с аргументами sequence. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 462–465

```
464 Возвращает other::call(sequence)
```

<a id="sym-1733603"></a>

## boost::proto::detail::template_arity_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/template_arity.hpp, строка 35 · prototype

```
sized_type<1>::type boost::proto::detail::template_arity_helper(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1733604"></a>

## template_arity_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/template_arity_helper.hpp, строка 40 · prototype

```
sized_type<BOOST_PP_INC (N)>::type template_arity_helper(F<BOOST_PP_ENUM_PARAMS (N,T)> **,mpl::int_<N> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1733605"></a>

## result_of::child_c::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/traits.hpp, строка 186 · function

```
BOOST_FORCEINLINE type result_of::child_c::call(Expr & e)
```

AST · строки 186–189

```
188 Возвращает e.proto_base().BOOST_PP_CAT(child, N)
```

<a id="sym-1733606"></a>

## result_of::child_c::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/traits.hpp, строка 212 · function

```
BOOST_FORCEINLINE type result_of::child_c::call(Expr const & e)
```

AST · строки 212–215

```
214 Возвращает e.proto_base().BOOST_PP_CAT(child, N)
```

<a id="sym-1733607"></a>

## unpack_expr_::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/unpack_expr_.hpp, строка 111 · function

```
BOOST_FORCEINLINE type const unpack_expr_::call(Sequence const & sequence)
```

AST · строки 111–114

```
113 Возвращает proto::detail::protoify<terminal_type, Domain>()(fusion::at_c<0>(sequence))
```

<a id="sym-1733608"></a>

## unpack_expr_::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/unpack_expr_.hpp, строка 160 · function

```
BOOST_FORCEINLINE type const unpack_expr_::call(Sequence const & sequence)
```

AST с фрагментами · строки 160–167

```
162 Вызывает BOOST_PROTO_FUSION_ITERATORS(N)
163 Объявляет — expr_type const that = { BOOST_PP_ENUM(N, BOOST_PROTO_FUSION_AS_CHILD_AT, ~) };
166 Возвращает proto_generator()(that)
```

<a id="sym-1733609"></a>

## unpack_expr_::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/detail/unpack_expr_.hpp, строка 189 · function

```
BOOST_FORCEINLINE type const unpack_expr_::call(Sequence const & sequence)
```

Возвращает результат other::call с аргументами sequence. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–192

```
191 Возвращает other::call(sequence)
```

<a id="sym-1733610"></a>

## boost::proto::domainns_::domain::as_expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/domain.hpp, строка 151 · function

```
BOOST_FORCEINLINE result_type boost::proto::domainns_::domain::as_expr::operator ()(T & e) const
```

AST · строки 151–154

```
153 Возвращает e
```

<a id="sym-1733611"></a>

## boost::proto::domainns_::domain::as_child::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/domain.hpp, строка 195 · function

```
BOOST_FORCEINLINE result_type boost::proto::domainns_::domain::as_child::operator ()(T & e) const
```

AST · строки 195–198

```
197 Возвращает e
```

<a id="sym-1733612"></a>

## boost::proto::functional::eval::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/eval.hpp, строка 65 · function

```
proto::result_of::eval<Expr,Context>::type boost::proto::functional::eval::operator ()(Expr & e,Context & ctx) const
```

AST с фрагментами · строки 65–68

```
67 Возвращает typename Context::template eval<Expr>()(e, ctx)
```

<a id="sym-1733613"></a>

## boost::proto::functional::eval::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/eval.hpp, строка 74 · function

```
proto::result_of::eval<Expr,Context>::type boost::proto::functional::eval::operator ()(Expr & e,Context const & ctx) const
```

AST с фрагментами · строки 74–77

```
76 Возвращает typename Context::template eval<Expr>()(e, ctx)
```

<a id="sym-1733614"></a>

## boost::proto::functional::eval::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/eval.hpp, строка 83 · function

```
proto::result_of::eval<Expr const,Context>::type boost::proto::functional::eval::operator ()(Expr const & e,Context & ctx) const
```

AST с фрагментами · строки 83–86

```
85 Возвращает typename Context::template eval<Expr const>()(e, ctx)
```

<a id="sym-1733615"></a>

## boost::proto::functional::eval::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/eval.hpp, строка 92 · function

```
proto::result_of::eval<Expr const,Context>::type boost::proto::functional::eval::operator ()(Expr const & e,Context const & ctx) const
```

AST с фрагментами · строки 92–95

```
94 Возвращает typename Context::template eval<Expr const>()(e, ctx)
```

<a id="sym-1733616"></a>

## boost::proto::eval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/eval.hpp, строка 107 · function

```
proto::result_of::eval<Expr,Context>::type boost::proto::eval(Expr & e,Context & ctx)
```

AST с фрагментами · строки 107–110

```
109 Возвращает typename Context::template eval<Expr>()(e, ctx)
```

<a id="sym-1733617"></a>

## boost::proto::eval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/eval.hpp, строка 116 · function

```
proto::result_of::eval<Expr,Context>::type boost::proto::eval(Expr & e,Context const & ctx)
```

AST с фрагментами · строки 116–119

```
118 Возвращает typename Context::template eval<Expr>()(e, ctx)
```

<a id="sym-1733618"></a>

## boost::proto::eval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/eval.hpp, строка 125 · function

```
proto::result_of::eval<Expr const,Context>::type boost::proto::eval(Expr const & e,Context & ctx)
```

AST с фрагментами · строки 125–128

```
127 Возвращает typename Context::template eval<Expr const>()(e, ctx)
```

<a id="sym-1733619"></a>

## boost::proto::eval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/eval.hpp, строка 134 · function

```
proto::result_of::eval<Expr const,Context>::type boost::proto::eval(Expr const & e,Context const & ctx)
```

AST с фрагментами · строки 134–137

```
136 Возвращает typename Context::template eval<Expr const>()(e, ctx)
```

<a id="sym-1733620"></a>

## boost::proto::detail::not_a_valid_type::not_a_valid_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/expr.hpp, строка 45 · function

```
boost::proto::detail::not_a_valid_type::not_a_valid_type()
```

AST · строки 45–46

```
46 Пустое тело функции.
```

<a id="sym-1733621"></a>

## boost::proto::detail::make_terminal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/expr.hpp, строка 63 · function

```
BOOST_FORCEINLINE Expr boost::proto::detail::make_terminal(T & t,Expr *,proto::term<Arg0> *)
```

AST · строки 63–67

```
65 Объявляет — Expr that = {t};
66 Возвращает that
```

<a id="sym-1733622"></a>

## boost::proto::detail::make_terminal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/expr.hpp, строка 71 · function

```
BOOST_FORCEINLINE Expr boost::proto::detail::make_terminal(T (& t)[N],Expr *,proto::term<Arg0[N]> *)
```

AST · строки 71–79

```
73 Объявляет — Expr that;
74 Цикл — for(std::size_t i = 0; i < N; ++i)
76   Записывает в that.child0[i] значение t[i]
78 Возвращает that
```

<a id="sym-1733623"></a>

## boost::proto::detail::make_terminal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/expr.hpp, строка 83 · function

```
BOOST_FORCEINLINE Expr boost::proto::detail::make_terminal(T const (& t)[N],Expr *,proto::term<Arg0[N]> *)
```

AST · строки 83–91

```
85 Объявляет — Expr that;
86 Цикл — for(std::size_t i = 0; i < N; ++i)
88   Записывает в that.child0[i] значение t[i]
90 Возвращает that
```

<a id="sym-1733624"></a>

## boost::proto::detail::make_terminal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/expr.hpp, строка 98 · function

```
BOOST_FORCEINLINE Expr boost::proto::detail::make_terminal(T & t,Expr *,proto::term<U C::* > *)
```

AST · строки 98–103

```
100 Объявляет — Expr that;
101 Записывает в that.child0 значение t
102 Возвращает that
```

<a id="sym-1733625"></a>

## boost::proto::unexpr::BOOST_PROTO_UNEXPR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/expr.hpp, строка 159 · function

```
boost::proto::unexpr::BOOST_PROTO_UNEXPR()
```

Границы Ctags · строки 159–164

```
164 Пустое тело функции.
```

<a id="sym-1733626"></a>

## boost::proto::exprns_::extends::extends

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/extends.hpp, строка 522 · function

```
BOOST_FORCEINLINE boost::proto::exprns_::extends::extends()
```

AST · строки 522–524

```
523 Инициализирует — : proto_expr_()
524 Пустое тело функции.
```

<a id="sym-1733627"></a>

## boost::proto::exprns_::extends::extends

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/extends.hpp, строка 527 · function

```
BOOST_FORCEINLINE boost::proto::exprns_::extends::extends(Expr const & expr_)
```

AST · строки 527–529

```
528 Инициализирует — : proto_expr_(expr_)
529 Пустое тело функции.
```

<a id="sym-1733628"></a>

## boost::proto::exprns_::extends::extends

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/extends.hpp, строка 548 · function

```
BOOST_FORCEINLINE boost::proto::exprns_::extends::extends()
```

AST · строки 548–550

```
549 Инициализирует — : proto_expr_()
550 Пустое тело функции.
```

<a id="sym-1733629"></a>

## boost::proto::exprns_::extends::extends

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/extends.hpp, строка 553 · function

```
BOOST_FORCEINLINE boost::proto::exprns_::extends::extends(Expr const & expr_)
```

AST · строки 553–555

```
554 Инициализирует — : proto_expr_(expr_)
555 Пустое тело функции.
```

<a id="sym-1733630"></a>

## boost::proto::exprns_::virtual_member::BOOST_PROTO_EXTENDS_SUBSCRIPT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/extends.hpp, строка 590 · function

```
BOOST_PROTO_EXTENDS_ASSIGN_ () boost::proto::exprns_::virtual_member::BOOST_PROTO_EXTENDS_SUBSCRIPT()
```

Границы Ctags · строки 590–604

```
602 Объявляет — proto_base_expr that = {this->child0(), this->child1()};
603 Возвращает that
```

<a id="sym-1733631"></a>

## boost::proto::exprns_::virtual_member::child0

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/extends.hpp, строка 607 · function

```
BOOST_FORCEINLINE proto_child0 boost::proto::exprns_::virtual_member::child0() const
```

AST · строки 607–611

```
609 Объявляет — using std::size_t;
610 Возвращает *(This *)((char *)this - BOOST_PROTO_OFFSETOF(This, proto_member_union_start_))
```

<a id="sym-1733632"></a>

## boost::proto::exprns_::virtual_member::child1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/extends.hpp, строка 614 · function

```
BOOST_FORCEINLINE proto_child1 boost::proto::exprns_::virtual_member::child1() const
```

AST · строки 614–618

```
616 Объявляет — static expr<tag::terminal, term<Fun>, 0> const that = {Fun()};
617 Возвращает that
```

<a id="sym-1733633"></a>

## boost::proto::functional::at::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/functional/fusion/at.hpp, строка 42 · function

```
fusion::result_of::at<Seq,N>::type boost::proto::functional::at::operator ()(Seq & seq,N const & BOOST_PROTO_DISABLE_IF_IS_CONST (Seq)) const
```

AST · строки 42–45

```
44 Возвращает fusion::at<N>(seq)
```

<a id="sym-1733634"></a>

## boost::proto::functional::at::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/functional/fusion/at.hpp, строка 49 · function

```
fusion::result_of::at<Seq const,N>::type boost::proto::functional::at::operator ()(Seq const & seq,N const &) const
```

AST · строки 49–52

```
51 Возвращает fusion::at<N>(seq)
```

<a id="sym-1733635"></a>

## boost::proto::functional::pop_back::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/functional/fusion/pop_back.hpp, строка 44 · function

```
fusion::result_of::pop_back<Seq>::type boost::proto::functional::pop_back::operator ()(Seq & seq) const
```

AST · строки 44–49

```
47 Операция — typedef typename fusion::result_of::pop_back<Seq>::type result_type;
48 Возвращает result_type(fusion::begin(seq), fusion::prior(fusion::end(seq)))
```

<a id="sym-1733636"></a>

## boost::proto::functional::pop_back::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/functional/fusion/pop_back.hpp, строка 53 · function

```
fusion::result_of::pop_back<Seq const>::type boost::proto::functional::pop_back::operator ()(Seq const & seq) const
```

Возвращает результат fusion::pop_back с аргументами seq. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает fusion::pop_back(seq)
```

<a id="sym-1733637"></a>

## boost::proto::functional::pop_front::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/functional/fusion/pop_front.hpp, строка 49 · function

```
fusion::result_of::pop_front<Seq>::type boost::proto::functional::pop_front::operator ()(Seq & seq) const
```

AST · строки 49–54

```
52 Операция — typedef typename fusion::result_of::pop_front<Seq>::type result_type;
53 Возвращает result_type(fusion::next(fusion::begin(seq)), fusion::end(seq))
```

<a id="sym-1733638"></a>

## boost::proto::functional::pop_front::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/functional/fusion/pop_front.hpp, строка 58 · function

```
fusion::result_of::pop_front<Seq const>::type boost::proto::functional::pop_front::operator ()(Seq const & seq) const
```

Возвращает результат fusion::pop_front с аргументами seq. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает fusion::pop_front(seq)
```

<a id="sym-1733639"></a>

## boost::proto::functional::push_back::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/functional/fusion/push_back.hpp, строка 42 · function

```
fusion::result_of::push_back<Seq const,T>::type boost::proto::functional::push_back::operator ()(Seq const & seq,T const & t) const
```

Возвращает результат fusion::push_back с аргументами seq, t. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает fusion::push_back(seq, t)
```

<a id="sym-1733640"></a>

## boost::proto::functional::push_front::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/functional/fusion/push_front.hpp, строка 42 · function

```
fusion::result_of::push_front<Seq const,T>::type boost::proto::functional::push_front::operator ()(Seq const & seq,T const & t) const
```

Возвращает результат fusion::push_front с аргументами seq, t. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает fusion::push_front(seq, t)
```

<a id="sym-1733641"></a>

## boost::proto::functional::reverse::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/functional/fusion/reverse.hpp, строка 44 · function

```
fusion::result_of::reverse<Seq>::type boost::proto::functional::reverse::operator ()(Seq & seq) const
```

AST · строки 44–49

```
47 Операция — typedef typename fusion::result_of::reverse<Seq>::type result_type;
48 Возвращает result_type(seq)
```

<a id="sym-1733642"></a>

## boost::proto::functional::reverse::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/functional/fusion/reverse.hpp, строка 53 · function

```
fusion::result_of::reverse<Seq const>::type boost::proto::functional::reverse::operator ()(Seq const & seq) const
```

Возвращает результат fusion::reverse с аргументами seq. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает fusion::reverse(seq)
```

<a id="sym-1733643"></a>

## boost::proto::functional::begin::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/functional/range/begin.hpp, строка 37 · function

```
boost::range_iterator<Rng>::type boost::proto::functional::begin::operator ()(Rng & rng) const
```

Возвращает результат boost::begin с аргументами rng. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает boost::begin(rng)
```

<a id="sym-1733644"></a>

## boost::proto::functional::begin::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/functional/range/begin.hpp, строка 43 · function

```
boost::range_iterator<Rng const>::type boost::proto::functional::begin::operator ()(Rng const & rng) const
```

Возвращает результат boost::begin с аргументами rng. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает boost::begin(rng)
```

<a id="sym-1733645"></a>

## boost::proto::functional::empty::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/functional/range/empty.hpp, строка 26 · function

```
bool boost::proto::functional::empty::operator ()(Rng const & rng) const
```

Возвращает результат boost::empty с аргументами rng. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает boost::empty(rng)
```

<a id="sym-1733646"></a>

## boost::proto::functional::end::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/functional/range/end.hpp, строка 37 · function

```
boost::range_iterator<Rng>::type boost::proto::functional::end::operator ()(Rng & rng) const
```

Возвращает результат boost::end с аргументами rng. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает boost::end(rng)
```

<a id="sym-1733647"></a>

## boost::proto::functional::end::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/functional/range/end.hpp, строка 43 · function

```
boost::range_iterator<Rng const>::type boost::proto::functional::end::operator ()(Rng const & rng) const
```

Возвращает результат boost::end с аргументами rng. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает boost::end(rng)
```

<a id="sym-1733648"></a>

## boost::proto::functional::rbegin::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/functional/range/rbegin.hpp, строка 37 · function

```
boost::range_reverse_iterator<Rng>::type boost::proto::functional::rbegin::operator ()(Rng & rng) const
```

Возвращает результат boost::rbegin с аргументами rng. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает boost::rbegin(rng)
```

<a id="sym-1733649"></a>

## boost::proto::functional::rbegin::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/functional/range/rbegin.hpp, строка 43 · function

```
boost::range_reverse_iterator<Rng const>::type boost::proto::functional::rbegin::operator ()(Rng const & rng) const
```

Возвращает результат boost::rbegin с аргументами rng. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает boost::rbegin(rng)
```

<a id="sym-1733650"></a>

## boost::proto::functional::rend::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/functional/range/rend.hpp, строка 37 · function

```
boost::range_reverse_iterator<Rng>::type boost::proto::functional::rend::operator ()(Rng & rng) const
```

Возвращает результат boost::rend с аргументами rng. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает boost::rend(rng)
```

<a id="sym-1733651"></a>

## boost::proto::functional::rend::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/functional/range/rend.hpp, строка 43 · function

```
boost::range_reverse_iterator<Rng const>::type boost::proto::functional::rend::operator ()(Rng const & rng) const
```

Возвращает результат boost::rend с аргументами rng. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает boost::rend(rng)
```

<a id="sym-1733652"></a>

## boost::proto::functional::size::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/functional/range/size.hpp, строка 37 · function

```
boost::range_size<Rng>::type boost::proto::functional::size::operator ()(Rng const & rng) const
```

Возвращает результат boost::size с аргументами rng. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает boost::size(rng)
```

<a id="sym-1733653"></a>

## boost::proto::functional::advance::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/functional/std/iterator.hpp, строка 28 · function

```
void boost::proto::functional::advance::operator ()(InputIterator & x,Distance n) const
```

Передаёт управление std::advance с аргументами x, n. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает std::advance(x, n)
```

<a id="sym-1733654"></a>

## boost::proto::functional::distance::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/functional/std/iterator.hpp, строка 56 · function

```
std::iterator_traits<InputIterator>::difference_type boost::proto::functional::distance::operator ()(InputIterator first,InputIterator last) const
```

Возвращает результат std::distance с аргументами first, last. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает std::distance(first, last)
```

<a id="sym-1733655"></a>

## boost::proto::functional::next::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/functional/std/iterator.hpp, строка 91 · function

```
ForwardIterator boost::proto::functional::next::operator ()(ForwardIterator x) const
```

AST · строки 91–97

```
93 Возвращает std::advance( x , static_cast<typename std::iterator_traits<ForwardIterator>::difference_type>(1) )
```

<a id="sym-1733656"></a>

## boost::proto::functional::next::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/functional/std/iterator.hpp, строка 100 · function

```
ForwardIterator boost::proto::functional::next::operator ()(ForwardIterator x,typename std::iterator_traits<ForwardIterator>::difference_type n) const
```

Возвращает результат std::advance с аргументами x, n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–106

```
105 Возвращает std::advance(x, n)
```

<a id="sym-1733657"></a>

## boost::proto::functional::prior::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/functional/std/iterator.hpp, строка 138 · function

```
BidirectionalIterator boost::proto::functional::prior::operator ()(BidirectionalIterator x) const
```

AST · строки 138–144

```
140 Возвращает std::advance( x , -static_cast<typename std::iterator_traits<BidirectionalIterator>::difference_type>(1) )
```

<a id="sym-1733658"></a>

## boost::proto::functional::prior::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/functional/std/iterator.hpp, строка 147 · function

```
BidirectionalIterator boost::proto::functional::prior::operator ()(BidirectionalIterator x,typename std::iterator_traits<BidirectionalIterator>::difference_type n) const
```

Возвращает результат std::advance с аргументами x, -n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–153

```
152 Возвращает std::advance(x, -n)
```

<a id="sym-1733659"></a>

## boost::proto::functional::make_pair::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/functional/std/utility.hpp, строка 43 · function

```
std::pair<First,Second> boost::proto::functional::make_pair::operator ()(First const & first,Second const & second) const
```

Возвращает результат std::make_pair с аргументами first, second. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает std::make_pair(first, second)
```

<a id="sym-1733660"></a>

## boost::proto::functional::first::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/functional/std/utility.hpp, строка 80 · function

```
Pair::first_type & boost::proto::functional::first::operator ()(Pair & pair) const
```

Границы Ctags · строки 80–83

```
82 Возвращает pair.first
```

<a id="sym-1733661"></a>

## boost::proto::functional::first::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/functional/std/utility.hpp, строка 86 · function

```
Pair::first_type const & boost::proto::functional::first::operator ()(Pair const & pair) const
```

Границы Ctags · строки 86–89

```
88 Возвращает pair.first
```

<a id="sym-1733662"></a>

## boost::proto::functional::second::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/functional/std/utility.hpp, строка 123 · function

```
Pair::second_type & boost::proto::functional::second::operator ()(Pair & pair) const
```

Границы Ctags · строки 123–126

```
125 Возвращает pair.second
```

<a id="sym-1733663"></a>

## boost::proto::functional::second::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/functional/std/utility.hpp, строка 129 · function

```
Pair::second_type const & boost::proto::functional::second::operator ()(Pair const & pair) const
```

Границы Ctags · строки 129–132

```
131 Возвращает pair.second
```

<a id="sym-1733664"></a>

## boost::proto::detail::expr_iterator::expr_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/fusion.hpp, строка 58 · function

```
boost::proto::detail::expr_iterator::expr_iterator(Expr & e)
```

AST · строки 58–60

```
59 Инициализирует — : expr(e)
60 Пустое тело функции.
```

<a id="sym-1733665"></a>

## boost::proto::detail::as_element::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/fusion.hpp, строка 87 · function

```
result<as_element (Expr &)>::type const boost::proto::detail::as_element::operator ()(Expr & e) const
```

AST с фрагментами · строки 87–90

```
89 Возвращает typename result<as_element(Expr &)>::type(e)
```

<a id="sym-1733666"></a>

## boost::proto::detail::as_element::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/fusion.hpp, строка 94 · function

```
result<as_element (Expr const &)>::type const boost::proto::detail::as_element::operator ()(Expr const & e) const
```

AST с фрагментами · строки 94–97

```
96 Возвращает typename result<as_element(Expr const &)>::type(e)
```

<a id="sym-1733667"></a>

## boost::proto::detail::flat_view::flat_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/fusion.hpp, строка 120 · function

```
boost::proto::detail::flat_view::flat_view(Expr & e)
```

AST · строки 120–122

```
121 Инициализирует — : segs_(fusion::as_list(fusion::transform(e, as_element<typename Expr::proto_tag>())))
122 Пустое тело функции.
```

<a id="sym-1733668"></a>

## boost::proto::functional::flatten::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/fusion.hpp, строка 176 · function

```
proto::detail::flat_view<Expr> const boost::proto::functional::flatten::operator ()(Expr & e) const
```

AST · строки 176–179

```
178 Возвращает proto::detail::flat_view<Expr>(e)
```

<a id="sym-1733669"></a>

## boost::proto::functional::flatten::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/fusion.hpp, строка 183 · function

```
proto::detail::flat_view<Expr const> const boost::proto::functional::flatten::operator ()(Expr const & e) const
```

AST · строки 183–186

```
185 Возвращает proto::detail::flat_view<Expr const>(e)
```

<a id="sym-1733670"></a>

## boost::proto::flatten

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/fusion.hpp, строка 203 · function

```
proto::detail::flat_view<Expr> const boost::proto::flatten(Expr & e)
```

AST · строки 203–206

```
205 Возвращает proto::detail::flat_view<Expr>(e)
```

<a id="sym-1733671"></a>

## boost::proto::flatten

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/fusion.hpp, строка 212 · function

```
proto::detail::flat_view<Expr const> const boost::proto::flatten(Expr const & e)
```

AST · строки 212–215

```
214 Возвращает proto::detail::flat_view<Expr const>(e)
```

<a id="sym-1733672"></a>

## boost::proto::eval_fun::eval_fun

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/fusion.hpp, строка 223 · function

```
boost::proto::eval_fun::eval_fun(Context & ctx)
```

AST · строки 223–225

```
224 Инициализирует — : ctx_(ctx)
225 Пустое тело функции.
```

<a id="sym-1733673"></a>

## boost::proto::eval_fun::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/fusion.hpp, строка 242 · function

```
proto::result_of::eval<Expr,Context>::type boost::proto::eval_fun::operator ()(Expr & e) const
```

Возвращает результат proto::eval с аргументами e, this->ctx_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–245

```
244 Возвращает proto::eval(e, this->ctx_)
```

<a id="sym-1733674"></a>

## boost::proto::eval_fun::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/fusion.hpp, строка 249 · function

```
proto::result_of::eval<Expr const,Context>::type boost::proto::eval_fun::operator ()(Expr const & e) const
```

Возвращает результат proto::eval с аргументами e, this->ctx_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–252

```
251 Возвращает proto::eval(e, this->ctx_)
```

<a id="sym-1733675"></a>

## boost::fusion::extension::deref_impl::apply::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/fusion.hpp, строка 362 · function

```
type boost::fusion::extension::deref_impl::apply::call(Iterator const & iter)
```

AST · строки 362–365

```
364 Возвращает proto::child_c<Iterator::index>(iter.expr)
```

<a id="sym-1733676"></a>

## boost::fusion::extension::deref_impl::apply::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/fusion.hpp, строка 377 · function

```
type boost::fusion::extension::deref_impl::apply::call(Iterator const & iter)
```

Возвращает результат proto::value с аргументами iter.expr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 377–380

```
379 Возвращает proto::value(iter.expr)
```

<a id="sym-1733677"></a>

## boost::fusion::extension::advance_impl::apply::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/fusion.hpp, строка 400 · function

```
type boost::fusion::extension::advance_impl::apply::call(Iterator const & iter)
```

Возвращает результат type с аргументами iter.expr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 400–403

```
402 Возвращает type(iter.expr)
```

<a id="sym-1733678"></a>

## boost::fusion::extension::begin_impl::apply::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/fusion.hpp, строка 479 · function

```
type boost::fusion::extension::begin_impl::apply::call(Sequence & seq)
```

Возвращает результат type с аргументами seq. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 479–482

```
481 Возвращает type(seq)
```

<a id="sym-1733679"></a>

## boost::fusion::extension::end_impl::apply::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/fusion.hpp, строка 502 · function

```
type boost::fusion::extension::end_impl::apply::call(Sequence & seq)
```

Возвращает результат type с аргументами seq. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 502–505

```
504 Возвращает type(seq)
```

<a id="sym-1733680"></a>

## boost::fusion::extension::at_impl::apply::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/fusion.hpp, строка 561 · function

```
type boost::fusion::extension::at_impl::apply::call(Sequence & seq)
```

AST · строки 561–564

```
563 Возвращает proto::child_c<Index::value>(seq)
```

<a id="sym-1733681"></a>

## boost::fusion::extension::at_impl::apply::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/fusion.hpp, строка 576 · function

```
type boost::fusion::extension::at_impl::apply::call(Sequence & seq)
```

Возвращает результат proto::value с аргументами seq. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 576–579

```
578 Возвращает proto::value(seq)
```

<a id="sym-1733682"></a>

## boost::fusion::extension::convert_impl::apply::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/fusion.hpp, строка 600 · function

```
type boost::fusion::extension::convert_impl::apply::call(Sequence & seq)
```

AST · строки 600–603

```
602 Возвращает proto::unpack_expr<Tag, Domain>(seq)
```

<a id="sym-1733683"></a>

## boost::fusion::extension::convert_impl::apply::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/fusion.hpp, строка 621 · function

```
type boost::fusion::extension::convert_impl::apply::call(Sequence & seq)
```

AST · строки 621–624

```
623 Возвращает proto::unpack_expr<Tag, Domain>(seq)
```

<a id="sym-1733684"></a>

## boost::fusion::extension::segments_impl::apply::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/fusion.hpp, строка 651 · function

```
type boost::fusion::extension::segments_impl::apply::call(Sequence & sequence)
```

AST · строки 651–654

```
653 Возвращает sequence.segs_
```

<a id="sym-1733685"></a>

## boost::proto::detail::by_value_generator_::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/generate.hpp, строка 52 · function

```
BOOST_FORCEINLINE type const boost::proto::detail::by_value_generator_::call(proto::expr<Tag,term<Arg>,0> const & e)
```

AST · строки 52–56

```
54 Объявляет — type that = {e.child0};
55 Возвращает that
```

<a id="sym-1733686"></a>

## boost::proto::detail::by_value_generator_::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/generate.hpp, строка 71 · function

```
BOOST_FORCEINLINE type const boost::proto::detail::by_value_generator_::call(proto::basic_expr<Tag,term<Arg>,0> const & e)
```

AST · строки 71–75

```
73 Объявляет — type that = {e.child0};
74 Возвращает that
```

<a id="sym-1733687"></a>

## boost::proto::default_generator::BOOST_PROTO_RETURN_TYPE_STRICT_LOOSE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/generate.hpp, строка 119 · function

```
BOOST_FORCEINLINE boost::proto::default_generator::BOOST_PROTO_RETURN_TYPE_STRICT_LOOSE(Expr,Expr const &)
```

AST · строки 119–123

```
122 Возвращает e
```

<a id="sym-1733688"></a>

## boost::proto::generator::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/generate.hpp, строка 178 · function

```
BOOST_FORCEINLINE Extends<Expr> boost::proto::generator::operator ()(Expr const & e) const
```

AST · строки 178–181

```
180 Возвращает Extends<Expr>(e)
```

<a id="sym-1733689"></a>

## boost::proto::pod_generator::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/generate.hpp, строка 225 · function

```
BOOST_FORCEINLINE Extends<Expr> boost::proto::pod_generator::operator ()(Expr const & e) const
```

AST · строки 225–229

```
227 Объявляет — Extends<Expr> that = {e};
228 Возвращает that
```

<a id="sym-1733690"></a>

## boost::proto::pod_generator::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/generate.hpp, строка 236 · function

```
BOOST_FORCEINLINE Extends<expr<tag::terminal,proto::term<Member Class::* >>> boost::proto::pod_generator::operator ()(expr<tag::terminal,proto::term<Member Class::* >> const & e) const
```

AST с фрагментами · строки 236–241

```
238 Объявляет — Extends<expr<tag::terminal, proto::term<Member Class::*> > > that;
239 Записывает в proto::value(that.proto_expr_) значение proto::value(e)
240 Возвращает that
```

<a id="sym-1733691"></a>

## boost::proto::pod_generator::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/generate.hpp, строка 245 · function

```
BOOST_FORCEINLINE Extends<basic_expr<tag::terminal,proto::term<Member Class::* >>> boost::proto::pod_generator::operator ()(basic_expr<tag::terminal,proto::term<Member Class::* >> const & e) const
```

AST с фрагментами · строки 245–250

```
247 Объявляет — Extends<basic_expr<tag::terminal, proto::term<Member Class::*> > > that;
248 Записывает в proto::value(that.proto_expr_) значение proto::value(e)
249 Возвращает that
```

<a id="sym-1733692"></a>

## boost::proto::by_value_generator::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/generate.hpp, строка 301 · function

```
BOOST_FORCEINLINE typename result<by_value_generator (Expr)>::type boost::proto::by_value_generator::operator ()(Expr const & e) const
```

AST · строки 301–304

```
303 Возвращает detail::by_value_generator_<Expr>::call(e)
```

<a id="sym-1733693"></a>

## boost::proto::compose_generators::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/generate.hpp, строка 359 · function

```
BOOST_FORCEINLINE typename result<compose_generators (Expr)>::type boost::proto::compose_generators::operator ()(Expr const & e) const
```

AST · строки 359–362

```
361 Возвращает Second()(First()(e))
```

<a id="sym-1733694"></a>

## boost::proto::utility::literal::literal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/literal.hpp, строка 49 · function

```
boost::proto::utility::literal::literal()
```

AST · строки 49–51

```
50 Инициализирует — : base_type(terminal_type::make(T()))
51 Пустое тело функции.
```

<a id="sym-1733695"></a>

## boost::proto::utility::literal::literal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/literal.hpp, строка 54 · prototype

```
boost::proto::utility::literal::literal(literal const &)
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1733696"></a>

## boost::proto::utility::literal::literal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/literal.hpp, строка 58 · function

```
boost::proto::utility::literal::literal(U & u)
```

AST · строки 58–60

```
59 Инициализирует — : base_type(terminal_type::make(u))
60 Пустое тело функции.
```

<a id="sym-1733697"></a>

## boost::proto::utility::literal::literal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/literal.hpp, строка 63 · function

```
boost::proto::utility::literal::literal(U const & u)
```

AST · строки 63–65

```
64 Инициализирует — : base_type(terminal_type::make(u))
65 Пустое тело функции.
```

<a id="sym-1733698"></a>

## boost::proto::utility::literal::literal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/literal.hpp, строка 68 · function

```
boost::proto::utility::literal::literal(literal<U,Domain> const & u)
```

AST · строки 68–70

```
69 Инициализирует — : base_type(terminal_type::make(u.get()))
70 Пустое тело функции.
```

<a id="sym-1733699"></a>

## boost::proto::utility::literal::BOOST_PROTO_EXTENDS_USING_ASSIGN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/literal.hpp, строка 72 · function

```
boost::proto::utility::literal::BOOST_PROTO_EXTENDS_USING_ASSIGN(literal_t)
```

Возвращает результат proto::value с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 72–77

```
76 Возвращает proto::value(*this)
```

<a id="sym-1733700"></a>

## boost::proto::utility::literal::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/literal.hpp, строка 79 · function

```
const_reference boost::proto::utility::literal::get() const
```

Возвращает результат proto::value с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает proto::value(*this)
```

<a id="sym-1733701"></a>

## boost::proto::lit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/literal.hpp, строка 92 · function

```
literal<T &> const boost::proto::lit(T & t)
```

AST · строки 92–95

```
94 Возвращает literal<T &>(t)
```

<a id="sym-1733702"></a>

## boost::proto::lit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/literal.hpp, строка 100 · function

```
literal<T const &> const boost::proto::lit(T const & t)
```

AST · строки 100–112

```
102 Ветка препроцессора — #ifdef BOOST_MSVC
103   Операция — #pragma warning(push)
104   Операция — #pragma warning(disable: 4180) // warning C4180: qualifier applied to function type has no meaning; ignored
107 Возвращает literal<T const &>(t)
109 Ветка препроцессора — #ifdef BOOST_MSVC
110   Операция — #pragma warning(pop)
```

<a id="sym-1733703"></a>

## boost::proto::functional::make_expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/make_expr.hpp, строка 292 · function

```
BOOST_FORCEINLINE typename result_of::make_expr<Tag,Domain,A0 const>::type const boost::proto::functional::make_expr::operator ()(A0 const & a0) const
```

AST · строки 292–299

```
294 Возвращает proto::detail::make_expr_< Tag , Domain , A0 const >()(a0)
```

<a id="sym-1733704"></a>

## boost::proto::functional::unpack_expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/make_expr.hpp, строка 358 · function

```
BOOST_FORCEINLINE typename result_of::unpack_expr<Tag,Domain,Sequence const>::type const boost::proto::functional::unpack_expr::operator ()(Sequence const & sequence) const
```

AST · строки 358–366

```
360 Возвращает proto::detail::unpack_expr_< Tag , Domain , Sequence const , fusion::result_of::size<Sequence>::type::value >::call(sequence)
```

<a id="sym-1733705"></a>

## boost::proto::make_expr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/make_expr.hpp, строка 401 · function

```
BOOST_FORCEINLINE typename lazy_disable_if<is_domain<A0>,result_of::make_expr<Tag,A0 const>>::type const boost::proto::make_expr(A0 const & a0)
```

AST · строки 401–408

```
403 Возвращает proto::detail::make_expr_< Tag , deduce_domain , A0 const >()(a0)
```

<a id="sym-1733706"></a>

## boost::proto::make_expr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/make_expr.hpp, строка 419 · function

```
BOOST_FORCEINLINE typename result_of::make_expr<Tag,Domain,C0 const>::type const boost::proto::make_expr(C0 const & c0)
```

AST · строки 419–426

```
421 Возвращает proto::detail::make_expr_< Tag , Domain , C0 const >()(c0)
```

<a id="sym-1733707"></a>

## boost::proto::unpack_expr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/make_expr.hpp, строка 464 · function

```
BOOST_FORCEINLINE typename lazy_disable_if<is_domain<Sequence>,result_of::unpack_expr<Tag,Sequence const>>::type const boost::proto::unpack_expr(Sequence const & sequence)
```

AST · строки 464–472

```
466 Возвращает proto::detail::unpack_expr_< Tag , deduce_domain , Sequence const , fusion::result_of::size<Sequence>::type::value >::call(sequence)
```

<a id="sym-1733708"></a>

## boost::proto::unpack_expr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/make_expr.hpp, строка 479 · function

```
BOOST_FORCEINLINE typename result_of::unpack_expr<Tag,Domain,Sequence2 const>::type const boost::proto::unpack_expr(Sequence2 const & sequence2)
```

AST · строки 479–487

```
481 Возвращает proto::detail::unpack_expr_< Tag , Domain , Sequence2 const , fusion::result_of::size<Sequence2>::type::value >::call(sequence2)
```

<a id="sym-1733709"></a>

## boost::proto::_::impl::BOOST_PROTO_RETURN_TYPE_STRICT_LOOSE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/matches.hpp, строка 574 · function

```
boost::proto::_::impl::BOOST_PROTO_RETURN_TYPE_STRICT_LOOSE(result_type,typename impl::expr_param)
```

Границы Ctags · строки 574–582

```
581 Возвращает e
```

<a id="sym-1733710"></a>

## boost::proto::not_::impl::BOOST_PROTO_RETURN_TYPE_STRICT_LOOSE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/matches.hpp, строка 619 · function

```
boost::proto::not_::impl::BOOST_PROTO_RETURN_TYPE_STRICT_LOOSE(result_type,typename impl::expr_param)
```

Границы Ctags · строки 619–627

```
626 Возвращает e
```

<a id="sym-1733711"></a>

## boost::proto::if_::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/matches.hpp, строка 711 · function

```
result_type boost::proto::if_::impl::operator ()(typename impl::expr_param e,typename impl::state_param s,typename impl::data_param d) const
```

AST с фрагментами · строки 711–718

```
717 Возвращает typename which::template impl<Expr, State, Data>()(e, s, d)
```

<a id="sym-1733712"></a>

## boost::proto::exprns_::BOOST_PROTO_DEFINE_OPERATORS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/operators.hpp, строка 307 · function

```
boost::proto::exprns_::BOOST_PROTO_DEFINE_OPERATORS(is_extension,deduce_domain)
```

Границы Ctags · строки 307–328

```
321 Возвращает proto::detail::make_expr_< tag::if_else_ , deduce_domain , A0 const & , A1 const & , A2 const & >()(a0, a1, a2)
```

<a id="sym-1733713"></a>

## boost::proto::detail::private_type_::operator ,

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/proto_fwd.hpp, строка 159 · prototype

```
private_type_ boost::proto::detail::private_type_::operator ,(int) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1733714"></a>

## boost::proto::detail::ignore::ignore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/proto_fwd.hpp, строка 206 · function

```
boost::proto::detail::ignore::ignore()
```

AST · строки 206–207

```
207 Пустое тело функции.
```

<a id="sym-1733715"></a>

## boost::proto::detail::ignore::ignore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/proto_fwd.hpp, строка 210 · function

```
boost::proto::detail::ignore::ignore(T const &)
```

AST · строки 210–211

```
211 Пустое тело функции.
```

<a id="sym-1733716"></a>

## boost::proto::terminal::impl::BOOST_PROTO_RETURN_TYPE_STRICT_LOOSE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/traits.hpp, строка 401 · function

```
BOOST_FORCEINLINE boost::proto::terminal::impl::BOOST_PROTO_RETURN_TYPE_STRICT_LOOSE(result_type,typename impl::expr_param)
```

AST · строки 401–409

```
408 Возвращает e
```

<a id="sym-1733717"></a>

## boost::proto::nullary_expr::impl::BOOST_PROTO_RETURN_TYPE_STRICT_LOOSE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/traits.hpp, строка 468 · function

```
BOOST_FORCEINLINE boost::proto::nullary_expr::impl::BOOST_PROTO_RETURN_TYPE_STRICT_LOOSE(result_type,typename impl::expr_param)
```

AST · строки 468–476

```
475 Возвращает e
```

<a id="sym-1733718"></a>

## boost::proto::functional::as_expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/traits.hpp, строка 657 · function

```
BOOST_FORCEINLINE typename add_const<typename result<as_expr (T &)>::type>::type boost::proto::functional::as_expr::operator ()(T & t) const
```

AST с фрагментами · строки 657–660

```
659 Возвращает typename Domain::template as_expr<T>()(t)
```

<a id="sym-1733719"></a>

## boost::proto::functional::as_expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/traits.hpp, строка 667 · function

```
BOOST_FORCEINLINE typename add_const<typename result<as_expr (T const &)>::type>::type boost::proto::functional::as_expr::operator ()(T const & t) const
```

AST с фрагментами · строки 667–670

```
669 Возвращает typename Domain::template as_expr<T const>()(t)
```

<a id="sym-1733720"></a>

## boost::proto::functional::as_expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/traits.hpp, строка 676 · function

```
BOOST_FORCEINLINE typename add_const<typename result<as_expr (T (&)[N_])>::type>::type boost::proto::functional::as_expr::operator ()(T (& t)[N_]) const
```

AST с фрагментами · строки 676–679

```
678 Возвращает typename Domain::template as_expr<T[N_]>()(t)
```

<a id="sym-1733721"></a>

## boost::proto::functional::as_expr::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/traits.hpp, строка 684 · function

```
BOOST_FORCEINLINE typename add_const<typename result<as_expr (T const (&)[N_])>::type>::type boost::proto::functional::as_expr::operator ()(T const (& t)[N_]) const
```

AST с фрагментами · строки 684–687

```
686 Возвращает typename Domain::template as_expr<T const[N_]>()(t)
```

<a id="sym-1733722"></a>

## boost::proto::functional::as_child::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/traits.hpp, строка 720 · function

```
BOOST_FORCEINLINE typename add_const<typename result<as_child (T &)>::type>::type boost::proto::functional::as_child::operator ()(T & t) const
```

AST с фрагментами · строки 720–723

```
722 Возвращает typename Domain::template as_child<T>()(t)
```

<a id="sym-1733723"></a>

## boost::proto::functional::as_child::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/traits.hpp, строка 730 · function

```
BOOST_FORCEINLINE typename add_const<typename result<as_child (T const &)>::type>::type boost::proto::functional::as_child::operator ()(T const & t) const
```

AST с фрагментами · строки 730–733

```
732 Возвращает typename Domain::template as_child<T const>()(t)
```

<a id="sym-1733724"></a>

## boost::proto::functional::child_c::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/traits.hpp, строка 761 · function

```
BOOST_FORCEINLINE typename result_of::child_c<Expr &,N>::type boost::proto::functional::child_c::operator ()(Expr & e) const
```

AST · строки 761–764

```
763 Возвращает result_of::child_c<Expr &, N>::call(e)
```

<a id="sym-1733725"></a>

## boost::proto::functional::child_c::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/traits.hpp, строка 771 · function

```
BOOST_FORCEINLINE typename result_of::child_c<Expr const &,N>::type boost::proto::functional::child_c::operator ()(Expr const & e) const
```

AST · строки 771–774

```
773 Возвращает result_of::child_c<Expr const &, N>::call(e)
```

<a id="sym-1733726"></a>

## boost::proto::functional::child::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/traits.hpp, строка 806 · function

```
BOOST_FORCEINLINE typename result_of::child<Expr &,N>::type boost::proto::functional::child::operator ()(Expr & e) const
```

AST · строки 806–809

```
808 Возвращает result_of::child<Expr &, N>::call(e)
```

<a id="sym-1733727"></a>

## boost::proto::functional::child::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/traits.hpp, строка 816 · function

```
BOOST_FORCEINLINE typename result_of::child<Expr const &,N>::type boost::proto::functional::child::operator ()(Expr const & e) const
```

AST · строки 816–819

```
818 Возвращает result_of::child<Expr const &, N>::call(e)
```

<a id="sym-1733728"></a>

## boost::proto::functional::value::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/traits.hpp, строка 846 · function

```
BOOST_FORCEINLINE typename result_of::value<Expr &>::type boost::proto::functional::value::operator ()(Expr & e) const
```

AST · строки 846–849

```
848 Возвращает e.proto_base().child0
```

<a id="sym-1733729"></a>

## boost::proto::functional::value::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/traits.hpp, строка 856 · function

```
BOOST_FORCEINLINE typename result_of::value<Expr const &>::type boost::proto::functional::value::operator ()(Expr const & e) const
```

AST · строки 856–859

```
858 Возвращает e.proto_base().child0
```

<a id="sym-1733730"></a>

## boost::proto::functional::left::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/traits.hpp, строка 886 · function

```
BOOST_FORCEINLINE typename result_of::left<Expr &>::type boost::proto::functional::left::operator ()(Expr & e) const
```

AST · строки 886–889

```
888 Возвращает e.proto_base().child0
```

<a id="sym-1733731"></a>

## boost::proto::functional::left::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/traits.hpp, строка 896 · function

```
BOOST_FORCEINLINE typename result_of::left<Expr const &>::type boost::proto::functional::left::operator ()(Expr const & e) const
```

AST · строки 896–899

```
898 Возвращает e.proto_base().child0
```

<a id="sym-1733732"></a>

## boost::proto::functional::right::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/traits.hpp, строка 926 · function

```
BOOST_FORCEINLINE typename result_of::right<Expr &>::type boost::proto::functional::right::operator ()(Expr & e) const
```

AST · строки 926–929

```
928 Возвращает e.proto_base().child1
```

<a id="sym-1733733"></a>

## boost::proto::functional::right::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/traits.hpp, строка 934 · function

```
BOOST_FORCEINLINE typename result_of::right<Expr const &>::type boost::proto::functional::right::operator ()(Expr const & e) const
```

AST · строки 934–937

```
936 Возвращает e.proto_base().child1
```

<a id="sym-1733734"></a>

## boost::proto::as_expr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/traits.hpp, строка 966 · function

```
BOOST_FORCEINLINE typename add_const<typename result_of::as_expr<T,default_domain>::type>::type boost::proto::as_expr(T & t BOOST_PROTO_DISABLE_IF_IS_CONST (T)BOOST_PROTO_DISABLE_IF_IS_FUNCTION (T))
```

Границы Ctags · строки 966–969

```
968 Возвращает default_domain::as_expr<T>()(t)
```

<a id="sym-1733735"></a>

## boost::proto::as_expr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/traits.hpp, строка 976 · function

```
BOOST_FORCEINLINE typename add_const<typename result_of::as_expr<T const,default_domain>::type>::type boost::proto::as_expr(T const & t)
```

AST · строки 976–979

```
978 Возвращает default_domain::as_expr<T const>()(t)
```

<a id="sym-1733736"></a>

## boost::proto::as_expr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/traits.hpp, строка 986 · function

```
BOOST_FORCEINLINE typename add_const<typename result_of::as_expr<T,Domain>::type>::type boost::proto::as_expr(T & t BOOST_PROTO_DISABLE_IF_IS_CONST (T)BOOST_PROTO_DISABLE_IF_IS_FUNCTION (T))
```

Границы Ctags с фрагментами · строки 986–989

```
988 Возвращает typename Domain::template as_expr<T>()(t)
```

<a id="sym-1733737"></a>

## boost::proto::as_expr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/traits.hpp, строка 996 · function

```
BOOST_FORCEINLINE typename add_const<typename result_of::as_expr<T const,Domain>::type>::type boost::proto::as_expr(T const & t)
```

AST с фрагментами · строки 996–999

```
998 Возвращает typename Domain::template as_expr<T const>()(t)
```

<a id="sym-1733738"></a>

## boost::proto::as_child

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/traits.hpp, строка 1023 · function

```
BOOST_FORCEINLINE typename add_const<typename result_of::as_child<T,default_domain>::type>::type boost::proto::as_child(T & t BOOST_PROTO_DISABLE_IF_IS_CONST (T)BOOST_PROTO_DISABLE_IF_IS_FUNCTION (T))
```

Границы Ctags · строки 1023–1026

```
1025 Возвращает default_domain::as_child<T>()(t)
```

<a id="sym-1733739"></a>

## boost::proto::as_child

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/traits.hpp, строка 1033 · function

```
BOOST_FORCEINLINE typename add_const<typename result_of::as_child<T const,default_domain>::type>::type boost::proto::as_child(T const & t)
```

AST · строки 1033–1036

```
1035 Возвращает default_domain::as_child<T const>()(t)
```

<a id="sym-1733740"></a>

## boost::proto::as_child

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/traits.hpp, строка 1043 · function

```
BOOST_FORCEINLINE typename add_const<typename result_of::as_child<T,Domain>::type>::type boost::proto::as_child(T & t BOOST_PROTO_DISABLE_IF_IS_CONST (T)BOOST_PROTO_DISABLE_IF_IS_FUNCTION (T))
```

Границы Ctags с фрагментами · строки 1043–1046

```
1045 Возвращает typename Domain::template as_child<T>()(t)
```

<a id="sym-1733741"></a>

## boost::proto::as_child

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/traits.hpp, строка 1053 · function

```
BOOST_FORCEINLINE typename add_const<typename result_of::as_child<T const,Domain>::type>::type boost::proto::as_child(T const & t)
```

AST с фрагментами · строки 1053–1056

```
1055 Возвращает typename Domain::template as_child<T const>()(t)
```

<a id="sym-1733742"></a>

## boost::proto::child

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/traits.hpp, строка 1074 · function

```
BOOST_FORCEINLINE typename result_of::child<Expr &,N>::type boost::proto::child(Expr & e BOOST_PROTO_DISABLE_IF_IS_CONST (Expr))
```

Границы Ctags · строки 1074–1077

```
1076 Возвращает result_of::child<Expr &, N>::call(e)
```

<a id="sym-1733743"></a>

## boost::proto::child

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/traits.hpp, строка 1084 · function

```
BOOST_FORCEINLINE typename result_of::child<Expr const &,N>::type boost::proto::child(Expr const & e)
```

AST · строки 1084–1087

```
1086 Возвращает result_of::child<Expr const &, N>::call(e)
```

<a id="sym-1733744"></a>

## boost::proto::child

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/traits.hpp, строка 1094 · function

```
BOOST_FORCEINLINE typename detail::expr_traits<typename Expr2::proto_base_expr::proto_child0>::reference boost::proto::child(Expr2 & expr2 BOOST_PROTO_DISABLE_IF_IS_CONST (Expr2))
```

Границы Ctags · строки 1094–1097

```
1096 Возвращает expr2.proto_base().child0
```

<a id="sym-1733745"></a>

## boost::proto::child

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/traits.hpp, строка 1104 · function

```
BOOST_FORCEINLINE typename detail::expr_traits<typename Expr2::proto_base_expr::proto_child0>::const_reference boost::proto::child(Expr2 const & expr2)
```

AST · строки 1104–1107

```
1106 Возвращает expr2.proto_base().child0
```

<a id="sym-1733746"></a>

## boost::proto::child_c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/traits.hpp, строка 1122 · function

```
BOOST_FORCEINLINE typename result_of::child_c<Expr &,N>::type boost::proto::child_c(Expr & e BOOST_PROTO_DISABLE_IF_IS_CONST (Expr))
```

Границы Ctags · строки 1122–1125

```
1124 Возвращает result_of::child_c<Expr &, N>::call(e)
```

<a id="sym-1733747"></a>

## boost::proto::child_c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/traits.hpp, строка 1132 · function

```
BOOST_FORCEINLINE typename result_of::child_c<Expr const &,N>::type boost::proto::child_c(Expr const & e)
```

AST · строки 1132–1135

```
1134 Возвращает result_of::child_c<Expr const &, N>::call(e)
```

<a id="sym-1733748"></a>

## boost::proto::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/traits.hpp, строка 1151 · function

```
BOOST_FORCEINLINE typename result_of::value<Expr &>::type boost::proto::value(Expr & e BOOST_PROTO_DISABLE_IF_IS_CONST (Expr))
```

Границы Ctags · строки 1151–1154

```
1153 Возвращает e.proto_base().child0
```

<a id="sym-1733749"></a>

## boost::proto::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/traits.hpp, строка 1161 · function

```
BOOST_FORCEINLINE typename result_of::value<Expr const &>::type boost::proto::value(Expr const & e)
```

AST · строки 1161–1164

```
1163 Возвращает e.proto_base().child0
```

<a id="sym-1733750"></a>

## boost::proto::left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/traits.hpp, строка 1180 · function

```
BOOST_FORCEINLINE typename result_of::left<Expr &>::type boost::proto::left(Expr & e BOOST_PROTO_DISABLE_IF_IS_CONST (Expr))
```

Границы Ctags · строки 1180–1183

```
1182 Возвращает e.proto_base().child0
```

<a id="sym-1733751"></a>

## boost::proto::left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/traits.hpp, строка 1190 · function

```
BOOST_FORCEINLINE typename result_of::left<Expr const &>::type boost::proto::left(Expr const & e)
```

AST · строки 1190–1193

```
1192 Возвращает e.proto_base().child0
```

<a id="sym-1733752"></a>

## boost::proto::right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/traits.hpp, строка 1209 · function

```
BOOST_FORCEINLINE typename result_of::right<Expr &>::type boost::proto::right(Expr & e BOOST_PROTO_DISABLE_IF_IS_CONST (Expr))
```

Границы Ctags · строки 1209–1212

```
1211 Возвращает e.proto_base().child1
```

<a id="sym-1733753"></a>

## boost::proto::right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/traits.hpp, строка 1219 · function

```
BOOST_FORCEINLINE typename result_of::right<Expr const &>::type boost::proto::right(Expr const & e)
```

AST · строки 1219–1222

```
1221 Возвращает e.proto_base().child1
```

<a id="sym-1733754"></a>

## boost::proto::_expr::impl::BOOST_PROTO_RETURN_TYPE_STRICT_LOOSE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/arg.hpp, строка 43 · function

```
boost::proto::_expr::impl::BOOST_PROTO_RETURN_TYPE_STRICT_LOOSE(result_type,typename impl::expr_param)
```

Границы Ctags · строки 43–51

```
50 Возвращает e
```

<a id="sym-1733755"></a>

## boost::proto::_state::impl::BOOST_PROTO_RETURN_TYPE_STRICT_LOOSE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/arg.hpp, строка 76 · function

```
boost::proto::_state::impl::BOOST_PROTO_RETURN_TYPE_STRICT_LOOSE(result_type,typename impl::state_param)
```

AST · строки 76–84

```
83 Возвращает s
```

<a id="sym-1733756"></a>

## boost::proto::_child_c::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/arg.hpp, строка 141 · function

```
result_type boost::proto::_child_c::impl::operator ()(typename impl::expr_param e,typename impl::state_param,typename impl::data_param) const
```

AST · строки 141–148

```
147 Возвращает proto::child_c<N>(e)
```

<a id="sym-1733757"></a>

## boost::proto::_value::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/arg.hpp, строка 181 · function

```
mpl::if_c<is_array<result_type>::value,result_type &,result_type>::type boost::proto::_value::impl::operator ()(typename impl::expr_param e,typename impl::state_param,typename impl::data_param) const
```

Возвращает результат proto::value с аргументами e. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–188

```
187 Возвращает proto::value(e)
```

<a id="sym-1733758"></a>

## boost::proto::_void::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/arg.hpp, строка 202 · function

```
void boost::proto::_void::impl::operator ()(typename impl::expr_param,typename impl::state_param,typename impl::data_param) const
```

AST · строки 202–207

```
207 Пустое тело функции.
```

<a id="sym-1733759"></a>

## boost::proto::_byref::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/arg.hpp, строка 244 · function

```
boost::reference_wrapper<T> const boost::proto::_byref::operator ()(T & t) const
```

AST · строки 244–247

```
246 Возвращает boost::reference_wrapper<T>(t)
```

<a id="sym-1733760"></a>

## boost::proto::_byref::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/arg.hpp, строка 252 · function

```
boost::reference_wrapper<T const> const boost::proto::_byref::operator ()(T const & t) const
```

AST · строки 252–255

```
254 Возвращает boost::reference_wrapper<T const>(t)
```

<a id="sym-1733761"></a>

## boost::proto::_byval::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/arg.hpp, строка 294 · function

```
T boost::proto::_byval::operator ()(T const & t) const
```

AST · строки 294–297

```
296 Возвращает t
```

<a id="sym-1733762"></a>

## boost::proto::_byval::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/arg.hpp, строка 302 · function

```
T boost::proto::_byval::operator ()(boost::reference_wrapper<T> const & t) const
```

AST · строки 302–305

```
304 Возвращает t
```

<a id="sym-1733763"></a>

## boost::proto::call::impl2::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/call.hpp, строка 125 · function

```
BOOST_FORCEINLINE result_type boost::proto::call::impl2::operator ()(typename impl2::expr_param,typename impl2::state_param,typename impl2::data_param) const
```

AST · строки 125–132

```
131 Возвращает Fun()()
```

<a id="sym-1733764"></a>

## boost::proto::call::impl2::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/call.hpp, строка 175 · function

```
BOOST_FORCEINLINE result_type boost::proto::call::impl2::operator ()(typename impl2::expr_param e,typename impl2::state_param s,typename impl2::data_param d) const
```

AST с фрагментами · строки 175–184

```
181 Возвращает typename detail::poly_function_traits<Fun, Fun(a0)>::function_type()( detail::as_lvalue(typename when<_, A0>::template impl<Expr, State, Data>()(e, s, d)) )
```

<a id="sym-1733765"></a>

## boost::proto::call::impl2::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/call.hpp, строка 195 · function

```
BOOST_FORCEINLINE result_type boost::proto::call::impl2::operator ()(typename impl2::expr_param e,typename impl2::state_param s,typename impl2::data_param d) const
```

AST с фрагментами · строки 195–206

```
201 Возвращает typename Fun::template impl<a0, State, Data>()( typename when<_, A0>::template impl<Expr, State, Data>()(e, s, d) , s , d )
```

<a id="sym-1733766"></a>

## boost::proto::call::impl2::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/call.hpp, строка 249 · function

```
BOOST_FORCEINLINE result_type boost::proto::call::impl2::operator ()(typename impl2::expr_param e,typename impl2::state_param s,typename impl2::data_param d) const
```

AST с фрагментами · строки 249–259

```
255 Возвращает typename detail::poly_function_traits<Fun, Fun(a0, a1)>::function_type()( detail::as_lvalue(typename when<_, A0>::template impl<Expr, State, Data>()(e, s, d)) , detail::as_lvalue(typename when<_, A1>::template impl<Expr, State, Data>()(e, s, d)) )
```

<a id="sym-1733767"></a>

## boost::proto::call::impl2::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/call.hpp, строка 271 · function

```
BOOST_FORCEINLINE result_type boost::proto::call::impl2::operator ()(typename impl2::expr_param e,typename impl2::state_param s,typename impl2::data_param d) const
```

AST с фрагментами · строки 271–282

```
277 Возвращает typename Fun::template impl<a0, a1, Data>()( typename when<_, A0>::template impl<Expr, State, Data>()(e, s, d) , typename when<_, A1>::template impl<Expr, State, Data>()(e, s, d) , d )
```

<a id="sym-1733768"></a>

## boost::proto::call::impl2::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/call.hpp, строка 333 · function

```
BOOST_FORCEINLINE result_type boost::proto::call::impl2::operator ()(typename impl2::expr_param e,typename impl2::state_param s,typename impl2::data_param d) const
```

AST с фрагментами · строки 333–344

```
339 Возвращает typename detail::poly_function_traits<Fun, Fun(a0, a1, a2)>::function_type()( detail::as_lvalue(typename when<_, A0>::template impl<Expr, State, Data>()(e, s, d)) , detail::as_lvalue(typename when<_, A1>::template impl<Expr, State, Data>()(e, s, d)) , detail::as_lvalue(typename when<_, A2>::template impl<Expr, State, Data>()(e, s, d)) )
```

<a id="sym-1733769"></a>

## boost::proto::call::impl2::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/call.hpp, строка 357 · function

```
BOOST_FORCEINLINE result_type boost::proto::call::impl2::operator ()(typename impl2::expr_param e,typename impl2::state_param s,typename impl2::data_param d) const
```

AST с фрагментами · строки 357–368

```
363 Возвращает typename Fun::template impl<a0, a1, a2>()( typename when<_, A0>::template impl<Expr, State, Data>()(e, s, d) , typename when<_, A1>::template impl<Expr, State, Data>()(e, s, d) , typename when<_, A2>::template impl<Expr, State, Data>()(e, s, d) )
```

<a id="sym-1733770"></a>

## boost::proto::detail::default_mem_ptr_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/default.hpp, строка 195 · function

```
result_type boost::proto::detail::default_mem_ptr_impl::operator ()(typename default_mem_ptr_impl::expr_param e,typename default_mem_ptr_impl::state_param s,typename default_mem_ptr_impl::data_param d) const
```

AST · строки 195–207

```
201 Объявляет — typename Grammar::template impl<e0, State, Data> t0;
202 Объявляет — typename Grammar::template impl<e1, State, Data> t1;
203 Возвращает detail::mem_ptr_fun<r0, r1>()( t0(proto::child_c<0>(e), s, d) , t1(proto::child_c<1>(e), s, d) )
```

<a id="sym-1733771"></a>

## boost::proto::detail::default_mem_ptr_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/default.hpp, строка 222 · function

```
result_type const boost::proto::detail::default_mem_ptr_impl::operator ()(typename default_mem_ptr_impl::expr_param e,typename default_mem_ptr_impl::state_param s,typename default_mem_ptr_impl::data_param d) const
```

AST · строки 222–234

```
228 Объявляет — typename Grammar::template impl<e0, State, Data> t0;
229 Объявляет — typename Grammar::template impl<e1, State, Data> t1;
230 Возвращает detail::memfun<r0, r1>( t0(proto::child_c<0>(e), s, d) , t1(proto::child_c<1>(e), s, d) )
```

<a id="sym-1733772"></a>

## boost::proto::detail::default_post_inc::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/default.hpp, строка 271 · function

```
boost::proto::detail::default_post_inc::impl::operator ()(typename impl::expr_param e,typename impl::state_param s,typename impl::data_param d) const
```

AST · строки 271–279

```
277 Объявляет — typename Grammar::template impl<e0, State, Data> t0;
278 Возвращает t0(proto::child_c<0>(e), s, d) ++
```

<a id="sym-1733773"></a>

## boost::proto::detail::default_post_dec::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/default.hpp, строка 301 · function

```
boost::proto::detail::default_post_dec::impl::operator ()(typename impl::expr_param e,typename impl::state_param s,typename impl::data_param d) const
```

AST · строки 301–309

```
307 Объявляет — typename Grammar::template impl<e0, State, Data> t0;
308 Возвращает t0(proto::child_c<0>(e), s, d) --
```

<a id="sym-1733774"></a>

## boost::proto::detail::default_subscript::impl::BOOST_PROTO_DECLTYPE_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/default.hpp, строка 332 · function

```
boost::proto::detail::default_subscript::impl::BOOST_PROTO_DECLTYPE_(proto::detail::make_subscriptable<r0> ()[proto::detail::make<r1> ()],result_type)
```

Границы Ctags · строки 332–346

```
342 Объявляет — typename Grammar::template impl<e0, State, Data> t0;
343 Объявляет — typename Grammar::template impl<e1, State, Data> t1;
344 Возвращает t0(proto::child_c<0>(e), s, d) [ t1(proto::child_c<1>(e), s, d) ]
```

<a id="sym-1733775"></a>

## boost::proto::detail::default_if_else_::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/default.hpp, строка 376 · function

```
boost::proto::detail::default_if_else_::impl::operator ()(typename impl::expr_param e,typename impl::state_param s,typename impl::data_param d) const
```

AST · строки 376–388

```
382 Объявляет — typename Grammar::template impl<e0, State, Data> t0;
383 Объявляет — typename Grammar::template impl<e1, State, Data> t1;
384 Объявляет — typename Grammar::template impl<e2, State, Data> t2;
385 Возвращает t0(proto::child_c<0>(e), s, d) ? t1(proto::child_c<1>(e), s, d) : t2(proto::child_c<2>(e), s, d)
```

<a id="sym-1733776"></a>

## boost::proto::detail::default_comma::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/default.hpp, строка 412 · function

```
result_type boost::proto::detail::default_comma::impl::operator ()(typename impl::expr_param e,typename impl::state_param s,typename impl::data_param d) const
```

AST · строки 412–422

```
418 Объявляет — typename Grammar::template impl<e0, State, Data> t0;
419 Объявляет — typename Grammar::template impl<e1, State, Data> t1;
420 Возвращает t0(proto::child_c<0>(e), s, d) , t1(proto::child_c<1>(e), s, d)
```

<a id="sym-1733777"></a>

## boost::proto::detail::default_function_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/default.hpp, строка 485 · function

```
result_type boost::proto::detail::default_function_impl::operator ()(typename default_function_impl::expr_param e,typename default_function_impl::state_param s,typename default_function_impl::data_param d) const
```

AST с фрагментами · строки 485–492

```
491 Возвращает BOOST_PROTO_DEFAULT_EVAL(~, 0, e)()
```

<a id="sym-1733778"></a>

## boost::proto::detail::default_function_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/default.hpp, строка 510 · function

```
result_type boost::proto::detail::default_function_impl::operator ()(typename default_function_impl::expr_param e,typename default_function_impl::state_param s,typename default_function_impl::data_param d) const
```

AST · строки 510–523

```
516 Возвращает this->invoke( e , s , d , is_member_function_pointer<function_type>() , is_member_object_pointer<function_type>() )
```

<a id="sym-1733779"></a>

## boost::proto::detail::default_function_impl::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/default.hpp, строка 526 · function

```
result_type boost::proto::detail::default_function_impl::invoke(typename default_function_impl::expr_param e,typename default_function_impl::state_param s,typename default_function_impl::data_param d,mpl::false_,mpl::false_) const
```

AST с фрагментами · строки 526–535

```
534 Возвращает BOOST_PROTO_DEFAULT_EVAL(~, 0, e)(BOOST_PROTO_DEFAULT_EVAL(~, 1, e))
```

<a id="sym-1733780"></a>

## boost::proto::detail::default_function_impl::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/default.hpp, строка 537 · function

```
result_type boost::proto::detail::default_function_impl::invoke(typename default_function_impl::expr_param e,typename default_function_impl::state_param s,typename default_function_impl::data_param d,mpl::true_,mpl::false_) const
```

AST с фрагментами · строки 537–551

```
545 Вызывает BOOST_PROTO_USE_GET_POINTER()
546 Операция — typedef typename detail::class_member_traits<function_type>::class_type class_type;
547 Возвращает ( BOOST_PROTO_GET_POINTER(class_type, (BOOST_PROTO_DEFAULT_EVAL(~, 1, e))) ->* BOOST_PROTO_DEFAULT_EVAL(~, 0, e) )()
```

<a id="sym-1733781"></a>

## boost::proto::detail::default_function_impl::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/default.hpp, строка 553 · function

```
result_type boost::proto::detail::default_function_impl::invoke(typename default_function_impl::expr_param e,typename default_function_impl::state_param s,typename default_function_impl::data_param d,mpl::false_,mpl::true_) const
```

AST с фрагментами · строки 553–567

```
561 Вызывает BOOST_PROTO_USE_GET_POINTER()
562 Операция — typedef typename detail::class_member_traits<function_type>::class_type class_type;
563 Возвращает ( BOOST_PROTO_GET_POINTER(class_type, (BOOST_PROTO_DEFAULT_EVAL(~, 1, e))) ->* BOOST_PROTO_DEFAULT_EVAL(~, 0, e) )
```

<a id="sym-1733782"></a>

## call::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/call.hpp, строка 72 · function

```
BOOST_FORCEINLINE result_type call::impl::operator ()(typename impl::expr_param e,typename impl::state_param s,typename impl::data_param d) const
```

AST с фрагментами · строки 72–80

```
78 Операция — typedef typename function_traits::function_type function_type;
79 Возвращает function_type()(BOOST_PP_ENUM(N, BOOST_PROTO_NTH_RESULT, ~))
```

<a id="sym-1733783"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/construct_funop.hpp, строка 37 · function

```
BOOST_FORCEINLINE Type operator ()(BOOST_PP_ENUM_BINARY_PARAMS (N,A,& a)) const
```

Границы Ctags · строки 37–40

```
39 Возвращает Type(BOOST_PP_ENUM_PARAMS(N, a))
```

<a id="sym-1733784"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/construct_pod_funop.hpp, строка 37 · function

```
BOOST_FORCEINLINE Type operator ()(BOOST_PP_ENUM_BINARY_PARAMS (N,A,& a)) const
```

Границы Ctags · строки 37–41

```
39 Объявляет — Type that = {BOOST_PP_ENUM_PARAMS(N, a)};
40 Возвращает that
```

<a id="sym-1733785"></a>

## default_function_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/default_function_impl.hpp, строка 57 · function

```
result_type default_function_impl::operator ()(typename default_function_impl::expr_param e,typename default_function_impl::state_param s,typename default_function_impl::data_param d) const
```

AST · строки 57–64

```
63 Возвращает this->invoke(e, s, d, is_member_function_pointer<function_type>())
```

<a id="sym-1733786"></a>

## default_function_impl::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/default_function_impl.hpp, строка 67 · function

```
result_type default_function_impl::invoke(typename default_function_impl::expr_param e,typename default_function_impl::state_param s,typename default_function_impl::data_param d,mpl::false_) const
```

AST с фрагментами · строки 67–77

```
74 Возвращает BOOST_PROTO_DEFAULT_EVAL(~, 0, e)( BOOST_PP_ENUM_SHIFTED(N, BOOST_PROTO_DEFAULT_EVAL, e) )
```

<a id="sym-1733787"></a>

## default_function_impl::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/default_function_impl.hpp, строка 79 · function

```
result_type default_function_impl::invoke(typename default_function_impl::expr_param e,typename default_function_impl::state_param s,typename default_function_impl::data_param d,mpl::true_) const
```

AST с фрагментами · строки 79–92

```
86 Вызывает BOOST_PROTO_USE_GET_POINTER()
87 Операция — typedef typename detail::class_member_traits<function_type>::class_type class_type;
88 Возвращает ( BOOST_PROTO_GET_POINTER(class_type, (BOOST_PROTO_DEFAULT_EVAL(~, 1, e))) ->* BOOST_PROTO_DEFAULT_EVAL(~, 0, e) )(BOOST_PP_ENUM(BOOST_PP_SUB(N, 2), BOOST_PROTO_DEF_FUN_INVOKE_ARG, e))
```

<a id="sym-1733788"></a>

## fold_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/fold_impl.hpp, строка 107 · function

```
result_type fold_impl::operator ()(typename fold_impl::expr_param e,typename fold_impl::state_param s,typename fold_impl::data_param d) const
```

AST с фрагментами · строки 107–117

```
113 Объявляет — state0 s0 = typename when<_, State0>::template impl<Expr, State, Data>()(e, s, d);
115 Вызывает BOOST_PP_REPEAT(N, BOOST_PROTO_FOLD_STATE, N)
116 Возвращает BOOST_PP_CAT(s, N)
```

<a id="sym-1733789"></a>

## reverse_fold_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/fold_impl.hpp, строка 128 · function

```
result_type reverse_fold_impl::operator ()(typename reverse_fold_impl::expr_param e,typename reverse_fold_impl::state_param s,typename reverse_fold_impl::data_param d) const
```

AST с фрагментами · строки 128–138

```
134 Вызывает BOOST_PP_CAT(state, N)
134 Записывает в BOOST_PP_CAT(s, N) значение typename when<_, State0>::template impl<Expr, State, Data>()(e, s, d)
136 Вызывает BOOST_PP_REPEAT(N, BOOST_PROTO_REVERSE_FOLD_STATE, N)
137 Возвращает s0
```

<a id="sym-1733790"></a>

## detail::construct_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/make.hpp, строка 112 · function

```
BOOST_FORCEINLINE result_type detail::construct_::operator ()(BOOST_PP_ENUM_BINARY_PARAMS (BOOST_PP_MAX (N,1),A,& a)) const
```

Границы Ctags · строки 112–115

```
114 Возвращает result_type::make(BOOST_PP_ENUM_PARAMS(BOOST_PP_MAX(N, 1), a))
```

<a id="sym-1733791"></a>

## detail::construct_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/make.hpp, строка 125 · function

```
BOOST_FORCEINLINE result_type detail::construct_::operator ()(BOOST_PP_ENUM_BINARY_PARAMS (BOOST_PP_MAX (N,1),A,& a)) const
```

Границы Ctags · строки 125–128

```
127 Возвращает result_type::make(BOOST_PP_ENUM_PARAMS(BOOST_PP_MAX(N, 1), a))
```

<a id="sym-1733792"></a>

## detail::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/make.hpp, строка 133 · function

```
BOOST_FORCEINLINE Type detail::construct(BOOST_PP_ENUM_BINARY_PARAMS (N,A,& a))
```

Границы Ctags · строки 133–136

```
135 Возвращает construct_<Type>()(BOOST_PP_ENUM_PARAMS(N, a))
```

<a id="sym-1733793"></a>

## make::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/make.hpp, строка 162 · function

```
BOOST_FORCEINLINE result_type make::impl::operator ()(typename impl::expr_param e,typename impl::state_param s,typename impl::data_param d) const
```

AST · строки 162–172

```
168 Вызывает proto::detail::ignore_unused(e)
169 Вызывает proto::detail::ignore_unused(s)
170 Вызывает proto::detail::ignore_unused(d)
171 Возвращает detail::construct<result_type>(BOOST_PP_ENUM(N, BOOST_PROTO_CONSTRUCT_ARG, DATA))
```

<a id="sym-1733794"></a>

## make::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/make_gcc_workaround.hpp, строка 62 · function

```
BOOST_FORCEINLINE result_type make::impl::operator ()(typename impl::expr_param e,typename impl::state_param s,typename impl::data_param d) const
```

AST · строки 62–71

```
68 Возвращает proto::expr<Tag, Args, Arity>::make( BOOST_PP_ENUM(N, BOOST_PROTO_EXPR_MAKE_ARG, DATA) )
```

<a id="sym-1733795"></a>

## make::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/make_gcc_workaround.hpp, строка 85 · function

```
BOOST_FORCEINLINE result_type make::impl::operator ()(typename impl::expr_param e,typename impl::state_param s,typename impl::data_param d) const
```

AST · строки 85–94

```
91 Возвращает proto::basic_expr<Tag, Args, Arity>::make( BOOST_PP_ENUM(N, BOOST_PROTO_EXPR_MAKE_ARG, DATA) )
```

<a id="sym-1733796"></a>

## BOOST_PP_CAT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/pack_impl.hpp, строка 49 · function

```
meta:struct BOOST_PP_CAT(expand_pattern_rest_,N)
```

Границы Ctags · строки 49–57

```
51 Операция — template<BOOST_PP_ENUM_PARAMS_WITH_A_DEFAULT(BOOST_PP_INC(M), typename C, void)> struct cat;
54 Операция — #define BOOST_PP_ITERATION_PARAMS_2 \ (3, (1, M, <boost/proto/transform/detail/pack_impl.hpp>))
56 Операция — #include BOOST_PP_ITERATE()
```

<a id="sym-1733797"></a>

## pass_through_impl::BOOST_PROTO_RETURN_TYPE_STRICT_LOOSE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/pass_through_impl.hpp, строка 84 · function

```
BOOST_FORCEINLINE pass_through_impl::BOOST_PROTO_RETURN_TYPE_STRICT_LOOSE(result_type,result_type const)
```

AST с фрагментами · строки 84–99

```
91 Объявляет — expr_type const that = { BOOST_PP_ENUM(N, BOOST_PROTO_DEFINE_TRANSFORM, ~) };
97 Вызывает detail::ignore_unused(&that)
98 Возвращает proto_generator()(that)
```

<a id="sym-1733798"></a>

## call::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/call.hpp, строка 88 · function

```
BOOST_FORCEINLINE result_type call::impl::operator ()(typename impl::expr_param e,typename impl::state_param s,typename impl::data_param d) const
```

AST · строки 88–96

```
94 Операция — typedef typename function_traits::function_type function_type;
95 Возвращает function_type()(detail::as_lvalue(a0()(e, s, d)) , detail::as_lvalue(a1()(e, s, d)) , detail::as_lvalue(a2()(e, s, d)) , detail::as_lvalue(a3()(e, s, d)))
```

<a id="sym-1733799"></a>

## call::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/call.hpp, строка 139 · function

```
BOOST_FORCEINLINE result_type call::impl::operator ()(typename impl::expr_param e,typename impl::state_param s,typename impl::data_param d) const
```

AST · строки 139–147

```
145 Операция — typedef typename function_traits::function_type function_type;
146 Возвращает function_type()(detail::as_lvalue(a0()(e, s, d)) , detail::as_lvalue(a1()(e, s, d)) , detail::as_lvalue(a2()(e, s, d)) , detail::as_lvalue(a3()(e, s, d)) , detail::as_lvalue(a4()(e, s, d)))
```

<a id="sym-1733800"></a>

## call::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/call.hpp, строка 190 · function

```
BOOST_FORCEINLINE result_type call::impl::operator ()(typename impl::expr_param e,typename impl::state_param s,typename impl::data_param d) const
```

AST · строки 190–198

```
196 Операция — typedef typename function_traits::function_type function_type;
197 Возвращает function_type()(detail::as_lvalue(a0()(e, s, d)) , detail::as_lvalue(a1()(e, s, d)) , detail::as_lvalue(a2()(e, s, d)) , detail::as_lvalue(a3()(e, s, d)) , detail::as_lvalue(a4()(e, s, d)) , detail::as_lvalue(a5()(e, s, d)))
```

<a id="sym-1733801"></a>

## call::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/call.hpp, строка 241 · function

```
BOOST_FORCEINLINE result_type call::impl::operator ()(typename impl::expr_param e,typename impl::state_param s,typename impl::data_param d) const
```

AST · строки 241–249

```
247 Операция — typedef typename function_traits::function_type function_type;
248 Возвращает function_type()(detail::as_lvalue(a0()(e, s, d)) , detail::as_lvalue(a1()(e, s, d)) , detail::as_lvalue(a2()(e, s, d)) , detail::as_lvalue(a3()(e, s, d)) , detail::as_lvalue(a4()(e, s, d)) , detail::as_lvalue(a5()(e, s, d)) , detail::as_lvalue(a6()(e, s, d)))
```

<a id="sym-1733802"></a>

## call::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/call.hpp, строка 292 · function

```
BOOST_FORCEINLINE result_type call::impl::operator ()(typename impl::expr_param e,typename impl::state_param s,typename impl::data_param d) const
```

AST · строки 292–300

```
298 Операция — typedef typename function_traits::function_type function_type;
299 Возвращает function_type()(detail::as_lvalue(a0()(e, s, d)) , detail::as_lvalue(a1()(e, s, d)) , detail::as_lvalue(a2()(e, s, d)) , detail::as_lvalue(a3()(e, s, d)) , detail::as_lvalue(a4()(e, s, d)) , detail::as_lvalue(a5()(e, s, d)) , detail::as_lvalue(a6()(e, s, d)) , detail::as_lvalue(a7()(e, s, d)))
```

<a id="sym-1733803"></a>

## call::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/call.hpp, строка 343 · function

```
BOOST_FORCEINLINE result_type call::impl::operator ()(typename impl::expr_param e,typename impl::state_param s,typename impl::data_param d) const
```

AST · строки 343–351

```
349 Операция — typedef typename function_traits::function_type function_type;
350 Возвращает function_type()(detail::as_lvalue(a0()(e, s, d)) , detail::as_lvalue(a1()(e, s, d)) , detail::as_lvalue(a2()(e, s, d)) , detail::as_lvalue(a3()(e, s, d)) , detail::as_lvalue(a4()(e, s, d)) , detail::as_lvalue(a5()(e, s, d)) , detail::as_lvalue(a6()(e, s, d)) , detail::as_lvalue(a7()(e, s, d)) , detail::as_lvalue(a8()(e, s, d)))
```

<a id="sym-1733804"></a>

## call::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/call.hpp, строка 394 · function

```
BOOST_FORCEINLINE result_type call::impl::operator ()(typename impl::expr_param e,typename impl::state_param s,typename impl::data_param d) const
```

AST · строки 394–402

```
400 Операция — typedef typename function_traits::function_type function_type;
401 Возвращает function_type()(detail::as_lvalue(a0()(e, s, d)) , detail::as_lvalue(a1()(e, s, d)) , detail::as_lvalue(a2()(e, s, d)) , detail::as_lvalue(a3()(e, s, d)) , detail::as_lvalue(a4()(e, s, d)) , detail::as_lvalue(a5()(e, s, d)) , detail::as_lvalue(a6()(e, s, d)) , detail::as_lvalue(a7()(e, s, d)) , detail::as_lvalue(a8()(e, s, d)) , detail::as_lvalue(a9()(e, s, d)))
```

<a id="sym-1733805"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/construct_funop.hpp, строка 10 · function

```
BOOST_FORCEINLINE Type operator ()(A0 & a0) const
```

Возвращает результат Type с аргументами a0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает Type(a0)
```

<a id="sym-1733806"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/construct_funop.hpp, строка 16 · function

```
BOOST_FORCEINLINE Type operator ()(A0 & a0,A1 & a1) const
```

Возвращает результат Type с аргументами a0 , a1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает Type(a0 , a1)
```

<a id="sym-1733807"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/construct_funop.hpp, строка 22 · function

```
BOOST_FORCEINLINE Type operator ()(A0 & a0,A1 & a1,A2 & a2) const
```

Возвращает результат Type с аргументами a0 , a1 , a2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает Type(a0 , a1 , a2)
```

<a id="sym-1733808"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/construct_funop.hpp, строка 28 · function

```
BOOST_FORCEINLINE Type operator ()(A0 & a0,A1 & a1,A2 & a2,A3 & a3) const
```

Возвращает результат Type с аргументами a0 , a1 , a2 , a3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает Type(a0 , a1 , a2 , a3)
```

<a id="sym-1733809"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/construct_funop.hpp, строка 34 · function

```
BOOST_FORCEINLINE Type operator ()(A0 & a0,A1 & a1,A2 & a2,A3 & a3,A4 & a4) const
```

Возвращает результат Type с аргументами a0 , a1 , a2 , a3 , a4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает Type(a0 , a1 , a2 , a3 , a4)
```

<a id="sym-1733810"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/construct_funop.hpp, строка 40 · function

```
BOOST_FORCEINLINE Type operator ()(A0 & a0,A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5) const
```

Возвращает результат Type с аргументами a0 , a1 , a2 , a3 , a4 , a5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает Type(a0 , a1 , a2 , a3 , a4 , a5)
```

<a id="sym-1733811"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/construct_funop.hpp, строка 46 · function

```
BOOST_FORCEINLINE Type operator ()(A0 & a0,A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6) const
```

Возвращает результат Type с аргументами a0 , a1 , a2 , a3 , a4 , a5 , a6. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает Type(a0 , a1 , a2 , a3 , a4 , a5 , a6)
```

<a id="sym-1733812"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/construct_funop.hpp, строка 52 · function

```
BOOST_FORCEINLINE Type operator ()(A0 & a0,A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6,A7 & a7) const
```

Возвращает результат Type с аргументами a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает Type(a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7)
```

<a id="sym-1733813"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/construct_funop.hpp, строка 58 · function

```
BOOST_FORCEINLINE Type operator ()(A0 & a0,A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6,A7 & a7,A8 & a8) const
```

Возвращает результат Type с аргументами a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7 , a8. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает Type(a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7 , a8)
```

<a id="sym-1733814"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/construct_funop.hpp, строка 64 · function

```
BOOST_FORCEINLINE Type operator ()(A0 & a0,A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6,A7 & a7,A8 & a8,A9 & a9) const
```

Возвращает результат Type с аргументами a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7 , a8 , a9. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает Type(a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7 , a8 , a9)
```

<a id="sym-1733815"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/construct_pod_funop.hpp, строка 10 · function

```
BOOST_FORCEINLINE Type operator ()(A0 & a0) const
```

AST · строки 10–14

```
12 Объявляет — Type that = {a0};
13 Возвращает that
```

<a id="sym-1733816"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/construct_pod_funop.hpp, строка 17 · function

```
BOOST_FORCEINLINE Type operator ()(A0 & a0,A1 & a1) const
```

AST · строки 17–21

```
19 Объявляет — Type that = {a0 , a1};
20 Возвращает that
```

<a id="sym-1733817"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/construct_pod_funop.hpp, строка 24 · function

```
BOOST_FORCEINLINE Type operator ()(A0 & a0,A1 & a1,A2 & a2) const
```

AST · строки 24–28

```
26 Объявляет — Type that = {a0 , a1 , a2};
27 Возвращает that
```

<a id="sym-1733818"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/construct_pod_funop.hpp, строка 31 · function

```
BOOST_FORCEINLINE Type operator ()(A0 & a0,A1 & a1,A2 & a2,A3 & a3) const
```

AST · строки 31–35

```
33 Объявляет — Type that = {a0 , a1 , a2 , a3};
34 Возвращает that
```

<a id="sym-1733819"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/construct_pod_funop.hpp, строка 38 · function

```
BOOST_FORCEINLINE Type operator ()(A0 & a0,A1 & a1,A2 & a2,A3 & a3,A4 & a4) const
```

AST · строки 38–42

```
40 Объявляет — Type that = {a0 , a1 , a2 , a3 , a4};
41 Возвращает that
```

<a id="sym-1733820"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/construct_pod_funop.hpp, строка 45 · function

```
BOOST_FORCEINLINE Type operator ()(A0 & a0,A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5) const
```

AST · строки 45–49

```
47 Объявляет — Type that = {a0 , a1 , a2 , a3 , a4 , a5};
48 Возвращает that
```

<a id="sym-1733821"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/construct_pod_funop.hpp, строка 52 · function

```
BOOST_FORCEINLINE Type operator ()(A0 & a0,A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6) const
```

AST · строки 52–56

```
54 Объявляет — Type that = {a0 , a1 , a2 , a3 , a4 , a5 , a6};
55 Возвращает that
```

<a id="sym-1733822"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/construct_pod_funop.hpp, строка 59 · function

```
BOOST_FORCEINLINE Type operator ()(A0 & a0,A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6,A7 & a7) const
```

AST · строки 59–63

```
61 Объявляет — Type that = {a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7};
62 Возвращает that
```

<a id="sym-1733823"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/construct_pod_funop.hpp, строка 66 · function

```
BOOST_FORCEINLINE Type operator ()(A0 & a0,A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6,A7 & a7,A8 & a8) const
```

AST · строки 66–70

```
68 Объявляет — Type that = {a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7 , a8};
69 Возвращает that
```

<a id="sym-1733824"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/construct_pod_funop.hpp, строка 73 · function

```
BOOST_FORCEINLINE Type operator ()(A0 & a0,A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6,A7 & a7,A8 & a8,A9 & a9) const
```

AST · строки 73–77

```
75 Объявляет — Type that = {a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7 , a8 , a9};
76 Возвращает that
```

<a id="sym-1733825"></a>

## default_function_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/default_function_impl.hpp, строка 22 · function

```
result_type default_function_impl::operator ()(typename default_function_impl::expr_param e,typename default_function_impl::state_param s,typename default_function_impl::data_param d) const
```

AST · строки 22–29

```
28 Возвращает this->invoke(e, s, d, is_member_function_pointer<function_type>())
```

<a id="sym-1733826"></a>

## default_function_impl::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/default_function_impl.hpp, строка 31 · function

```
result_type default_function_impl::invoke(typename default_function_impl::expr_param e,typename default_function_impl::state_param s,typename default_function_impl::data_param d,mpl::false_) const
```

AST с фрагментами · строки 31–41

```
38 Возвращает typename Grammar::template impl<e0, State, Data>()( proto::child_c< 0>( e), s, d )( typename Grammar::template impl<e1, State, Data>()( proto::child_c< 1>( e), s, d ) , typename Grammar::template impl<e2, State, Data>()( proto::child_c< 2>( e), s, d ) )
```

<a id="sym-1733827"></a>

## default_function_impl::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/default_function_impl.hpp, строка 42 · function

```
result_type default_function_impl::invoke(typename default_function_impl::expr_param e,typename default_function_impl::state_param s,typename default_function_impl::data_param d,mpl::true_) const
```

AST с фрагментами · строки 42–55

```
49 Вызывает BOOST_PROTO_USE_GET_POINTER()
50 Операция — typedef typename detail::class_member_traits<function_type>::class_type class_type;
51 Возвращает ( BOOST_PROTO_GET_POINTER(class_type, (typename Grammar::template impl<e1, State, Data>()( proto::child_c< 1>( e), s, d ))) ->* typename Grammar::template impl<e0, State, Data>()( proto::child_c< 0>( e), s, d ) )(typename Grammar::template impl<e2, State, Data>()( proto::child_c< 2>( e), s, d ))
```

<a id="sym-1733828"></a>

## default_function_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/default_function_impl.hpp, строка 70 · function

```
result_type default_function_impl::operator ()(typename default_function_impl::expr_param e,typename default_function_impl::state_param s,typename default_function_impl::data_param d) const
```

AST · строки 70–77

```
76 Возвращает this->invoke(e, s, d, is_member_function_pointer<function_type>())
```

<a id="sym-1733829"></a>

## default_function_impl::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/default_function_impl.hpp, строка 79 · function

```
result_type default_function_impl::invoke(typename default_function_impl::expr_param e,typename default_function_impl::state_param s,typename default_function_impl::data_param d,mpl::false_) const
```

AST с фрагментами · строки 79–89

```
86 Возвращает typename Grammar::template impl<e0, State, Data>()( proto::child_c< 0>( e), s, d )( typename Grammar::template impl<e1, State, Data>()( proto::child_c< 1>( e), s, d ) , typename Grammar::template impl<e2, State, Data>()( proto::child_c< 2>( e), s, d ) , typename Grammar::template impl<e3, State, Data>()( proto::child_c< 3>( e), s, d ) )
```

<a id="sym-1733830"></a>

## default_function_impl::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/default_function_impl.hpp, строка 90 · function

```
result_type default_function_impl::invoke(typename default_function_impl::expr_param e,typename default_function_impl::state_param s,typename default_function_impl::data_param d,mpl::true_) const
```

AST с фрагментами · строки 90–103

```
97 Вызывает BOOST_PROTO_USE_GET_POINTER()
98 Операция — typedef typename detail::class_member_traits<function_type>::class_type class_type;
99 Возвращает ( BOOST_PROTO_GET_POINTER(class_type, (typename Grammar::template impl<e1, State, Data>()( proto::child_c< 1>( e), s, d ))) ->* typename Grammar::template impl<e0, State, Data>()( proto::child_c< 0>( e), s, d ) )(typename Grammar::template impl<e2, State, Data>()( proto::child_c< 2>( e), s, d ) , typename Grammar::template impl<e3, State, Data>()( proto::child_c< 3>( e), s, d ))
```

<a id="sym-1733831"></a>

## default_function_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/default_function_impl.hpp, строка 118 · function

```
result_type default_function_impl::operator ()(typename default_function_impl::expr_param e,typename default_function_impl::state_param s,typename default_function_impl::data_param d) const
```

AST · строки 118–125

```
124 Возвращает this->invoke(e, s, d, is_member_function_pointer<function_type>())
```

<a id="sym-1733832"></a>

## default_function_impl::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/default_function_impl.hpp, строка 127 · function

```
result_type default_function_impl::invoke(typename default_function_impl::expr_param e,typename default_function_impl::state_param s,typename default_function_impl::data_param d,mpl::false_) const
```

AST с фрагментами · строки 127–137

```
134 Возвращает typename Grammar::template impl<e0, State, Data>()( proto::child_c< 0>( e), s, d )( typename Grammar::template impl<e1, State, Data>()( proto::child_c< 1>( e), s, d ) , typename Grammar::template impl<e2, State, Data>()( proto::child_c< 2>( e), s, d ) , typename Grammar::template impl<e3, State, Data>()( proto::child_c< 3>( e), s, d ) , typename Grammar::template impl<e4, State, Data>()( proto::child_c< 4>( e), s, d ) )
```

<a id="sym-1733833"></a>

## default_function_impl::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/default_function_impl.hpp, строка 138 · function

```
result_type default_function_impl::invoke(typename default_function_impl::expr_param e,typename default_function_impl::state_param s,typename default_function_impl::data_param d,mpl::true_) const
```

AST с фрагментами · строки 138–151

```
145 Вызывает BOOST_PROTO_USE_GET_POINTER()
146 Операция — typedef typename detail::class_member_traits<function_type>::class_type class_type;
147 Возвращает ( BOOST_PROTO_GET_POINTER(class_type, (typename Grammar::template impl<e1, State, Data>()( proto::child_c< 1>( e), s, d ))) ->* typename Grammar::template impl<e0, State, Data>()( proto::child_c< 0>( e), s, d ) )(typename Grammar::template impl<e2, State, Data>()( proto::child_c< 2>( e), s, d ) , typename Grammar::template impl<e3, State, Data>()( proto::child_c< 3>( e), s, d ) , typename Grammar::template impl<e4, State, Data>()( proto::child_c< 4>( e), s, d ))
```

<a id="sym-1733834"></a>

## default_function_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/default_function_impl.hpp, строка 166 · function

```
result_type default_function_impl::operator ()(typename default_function_impl::expr_param e,typename default_function_impl::state_param s,typename default_function_impl::data_param d) const
```

AST · строки 166–173

```
172 Возвращает this->invoke(e, s, d, is_member_function_pointer<function_type>())
```

<a id="sym-1733835"></a>

## default_function_impl::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/default_function_impl.hpp, строка 175 · function

```
result_type default_function_impl::invoke(typename default_function_impl::expr_param e,typename default_function_impl::state_param s,typename default_function_impl::data_param d,mpl::false_) const
```

AST с фрагментами · строки 175–185

```
182 Возвращает typename Grammar::template impl<e0, State, Data>()( proto::child_c< 0>( e), s, d )( typename Grammar::template impl<e1, State, Data>()( proto::child_c< 1>( e), s, d ) , typename Grammar::template impl<e2, State, Data>()( proto::child_c< 2>( e), s, d ) , typename Grammar::template impl<e3, State, Data>()( proto::child_c< 3>( e), s, d ) , typename Grammar::template impl<e4, State, Data>()( proto::child_c< 4>( e), s, d ) , typename Grammar::template impl<e5, State, Data>()( proto::child_c< 5>( e), s, d ) )
```

<a id="sym-1733836"></a>

## default_function_impl::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/default_function_impl.hpp, строка 186 · function

```
result_type default_function_impl::invoke(typename default_function_impl::expr_param e,typename default_function_impl::state_param s,typename default_function_impl::data_param d,mpl::true_) const
```

AST с фрагментами · строки 186–199

```
193 Вызывает BOOST_PROTO_USE_GET_POINTER()
194 Операция — typedef typename detail::class_member_traits<function_type>::class_type class_type;
195 Возвращает ( BOOST_PROTO_GET_POINTER(class_type, (typename Grammar::template impl<e1, State, Data>()( proto::child_c< 1>( e), s, d ))) ->* typename Grammar::template impl<e0, State, Data>()( proto::child_c< 0>( e), s, d ) )(typename Grammar::template impl<e2, State, Data>()( proto::child_c< 2>( e), s, d ) , typename Grammar::template impl<e3, State, Data>()( proto::child_c< 3>( e), s, d ) , typename Grammar::template impl<e4, State, Data>()( proto::child_c< 4>( e), s, d ) , typename Grammar::template impl<e5, State, Data>()( proto::child_c< 5>( e), s, d ))
```

<a id="sym-1733837"></a>

## default_function_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/default_function_impl.hpp, строка 214 · function

```
result_type default_function_impl::operator ()(typename default_function_impl::expr_param e,typename default_function_impl::state_param s,typename default_function_impl::data_param d) const
```

AST · строки 214–221

```
220 Возвращает this->invoke(e, s, d, is_member_function_pointer<function_type>())
```

<a id="sym-1733838"></a>

## default_function_impl::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/default_function_impl.hpp, строка 223 · function

```
result_type default_function_impl::invoke(typename default_function_impl::expr_param e,typename default_function_impl::state_param s,typename default_function_impl::data_param d,mpl::false_) const
```

AST с фрагментами · строки 223–233

```
230 Возвращает typename Grammar::template impl<e0, State, Data>()( proto::child_c< 0>( e), s, d )( typename Grammar::template impl<e1, State, Data>()( proto::child_c< 1>( e), s, d ) , typename Grammar::template impl<e2, State, Data>()( proto::child_c< 2>( e), s, d ) , typename Grammar::template impl<e3, State, Data>()( proto::child_c< 3>( e), s, d ) , typename Grammar::template impl<e4, State, Data>()( proto::child_c< 4>( e), s, d ) , typename Grammar::template impl<e5, State, Data>()( proto::child_c< 5>( e), s, d ) , typename Grammar::template impl<e6, State, Data>()( proto::child_c< 6>( e), s, d ) )
```

<a id="sym-1733839"></a>

## default_function_impl::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/default_function_impl.hpp, строка 234 · function

```
result_type default_function_impl::invoke(typename default_function_impl::expr_param e,typename default_function_impl::state_param s,typename default_function_impl::data_param d,mpl::true_) const
```

AST с фрагментами · строки 234–247

```
241 Вызывает BOOST_PROTO_USE_GET_POINTER()
242 Операция — typedef typename detail::class_member_traits<function_type>::class_type class_type;
243 Возвращает ( BOOST_PROTO_GET_POINTER(class_type, (typename Grammar::template impl<e1, State, Data>()( proto::child_c< 1>( e), s, d ))) ->* typename Grammar::template impl<e0, State, Data>()( proto::child_c< 0>( e), s, d ) )(typename Grammar::template impl<e2, State, Data>()( proto::child_c< 2>( e), s, d ) , typename Grammar::template impl<e3, State, Data>()( proto::child_c< 3>( e), s, d ) , typename Grammar::template impl<e4, State, Data>()( proto::child_c< 4>( e), s, d ) , typename Grammar::template impl<e5, State, Data>()( proto::child_c< 5>( e), s, d ) , typename Grammar::template impl<e6, State, Data>()( proto::child_c< 6>( e), s, d ))
```

<a id="sym-1733840"></a>

## default_function_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/default_function_impl.hpp, строка 262 · function

```
result_type default_function_impl::operator ()(typename default_function_impl::expr_param e,typename default_function_impl::state_param s,typename default_function_impl::data_param d) const
```

AST · строки 262–269

```
268 Возвращает this->invoke(e, s, d, is_member_function_pointer<function_type>())
```

<a id="sym-1733841"></a>

## default_function_impl::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/default_function_impl.hpp, строка 271 · function

```
result_type default_function_impl::invoke(typename default_function_impl::expr_param e,typename default_function_impl::state_param s,typename default_function_impl::data_param d,mpl::false_) const
```

AST с фрагментами · строки 271–281

```
278 Возвращает typename Grammar::template impl<e0, State, Data>()( proto::child_c< 0>( e), s, d )( typename Grammar::template impl<e1, State, Data>()( proto::child_c< 1>( e), s, d ) , typename Grammar::template impl<e2, State, Data>()( proto::child_c< 2>( e), s, d ) , typename Grammar::template impl<e3, State, Data>()( proto::child_c< 3>( e), s, d ) , typename Grammar::template impl<e4, State, Data>()( proto::child_c< 4>( e), s, d ) , typename Grammar::template impl<e5, State, Data>()( proto::child_c< 5>( e), s, d ) , typename Grammar::template impl<e6, State, Data>()( proto::child_c< 6>( e), s, d ) , typename Grammar::template impl<e7, State, Data>()( proto::child_c< 7>( e), s, d ) )
```

<a id="sym-1733842"></a>

## default_function_impl::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/default_function_impl.hpp, строка 282 · function

```
result_type default_function_impl::invoke(typename default_function_impl::expr_param e,typename default_function_impl::state_param s,typename default_function_impl::data_param d,mpl::true_) const
```

AST с фрагментами · строки 282–295

```
289 Вызывает BOOST_PROTO_USE_GET_POINTER()
290 Операция — typedef typename detail::class_member_traits<function_type>::class_type class_type;
291 Возвращает ( BOOST_PROTO_GET_POINTER(class_type, (typename Grammar::template impl<e1, State, Data>()( proto::child_c< 1>( e), s, d ))) ->* typename Grammar::template impl<e0, State, Data>()( proto::child_c< 0>( e), s, d ) )(typename Grammar::template impl<e2, State, Data>()( proto::child_c< 2>( e), s, d ) , typename Grammar::template impl<e3, State, Data>()( proto::child_c< 3>( e), s, d ) , typename Grammar::template impl<e4, State, Data>()( proto::child_c< 4>( e), s, d ) , typename Grammar::template impl<e5, State, Data>()( proto::child_c< 5>( e), s, d ) , typename Grammar::template impl<e6, State, Data>()( proto::child_c< 6>( e), s, d ) , typename Grammar::template impl<e7, State, Data>()( proto::child_c< 7>( e), s, d ))
```

<a id="sym-1733843"></a>

## default_function_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/default_function_impl.hpp, строка 310 · function

```
result_type default_function_impl::operator ()(typename default_function_impl::expr_param e,typename default_function_impl::state_param s,typename default_function_impl::data_param d) const
```

AST · строки 310–317

```
316 Возвращает this->invoke(e, s, d, is_member_function_pointer<function_type>())
```

<a id="sym-1733844"></a>

## default_function_impl::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/default_function_impl.hpp, строка 319 · function

```
result_type default_function_impl::invoke(typename default_function_impl::expr_param e,typename default_function_impl::state_param s,typename default_function_impl::data_param d,mpl::false_) const
```

AST с фрагментами · строки 319–329

```
326 Возвращает typename Grammar::template impl<e0, State, Data>()( proto::child_c< 0>( e), s, d )( typename Grammar::template impl<e1, State, Data>()( proto::child_c< 1>( e), s, d ) , typename Grammar::template impl<e2, State, Data>()( proto::child_c< 2>( e), s, d ) , typename Grammar::template impl<e3, State, Data>()( proto::child_c< 3>( e), s, d ) , typename Grammar::template impl<e4, State, Data>()( proto::child_c< 4>( e), s, d ) , typename Grammar::template impl<e5, State, Data>()( proto::child_c< 5>( e), s, d ) , typename Grammar::template impl<e6, State, Data>()( proto::child_c< 6>( e), s, d ) , typename Grammar::template impl<e7, State, Data>()( proto::child_c< 7>( e), s, d ) , typename Grammar::template impl<e8, State, Data>()( proto::child_c< 8>( e), s, d ) )
```

<a id="sym-1733845"></a>

## default_function_impl::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/default_function_impl.hpp, строка 330 · function

```
result_type default_function_impl::invoke(typename default_function_impl::expr_param e,typename default_function_impl::state_param s,typename default_function_impl::data_param d,mpl::true_) const
```

AST с фрагментами · строки 330–343

```
337 Вызывает BOOST_PROTO_USE_GET_POINTER()
338 Операция — typedef typename detail::class_member_traits<function_type>::class_type class_type;
339 Возвращает ( BOOST_PROTO_GET_POINTER(class_type, (typename Grammar::template impl<e1, State, Data>()( proto::child_c< 1>( e), s, d ))) ->* typename Grammar::template impl<e0, State, Data>()( proto::child_c< 0>( e), s, d ) )(typename Grammar::template impl<e2, State, Data>()( proto::child_c< 2>( e), s, d ) , typename Grammar::template impl<e3, State, Data>()( proto::child_c< 3>( e), s, d ) , typename Grammar::template impl<e4, State, Data>()( proto::child_c< 4>( e), s, d ) , typename Grammar::template impl<e5, State, Data>()( proto::child_c< 5>( e), s, d ) , typename Grammar::template impl<e6, State, Data>()( proto::child_c< 6>( e), s, d ) , typename Grammar::template impl<e7, State, Data>()( proto::child_c< 7>( e), s, d ) , typename Grammar::template impl<e8, State, Data>()( proto::child_c< 8>( e), s, d ))
```

<a id="sym-1733846"></a>

## default_function_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/default_function_impl.hpp, строка 358 · function

```
result_type default_function_impl::operator ()(typename default_function_impl::expr_param e,typename default_function_impl::state_param s,typename default_function_impl::data_param d) const
```

AST · строки 358–365

```
364 Возвращает this->invoke(e, s, d, is_member_function_pointer<function_type>())
```

<a id="sym-1733847"></a>

## default_function_impl::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/default_function_impl.hpp, строка 367 · function

```
result_type default_function_impl::invoke(typename default_function_impl::expr_param e,typename default_function_impl::state_param s,typename default_function_impl::data_param d,mpl::false_) const
```

AST с фрагментами · строки 367–377

```
374 Возвращает typename Grammar::template impl<e0, State, Data>()( proto::child_c< 0>( e), s, d )( typename Grammar::template impl<e1, State, Data>()( proto::child_c< 1>( e), s, d ) , typename Grammar::template impl<e2, State, Data>()( proto::child_c< 2>( e), s, d ) , typename Grammar::template impl<e3, State, Data>()( proto::child_c< 3>( e), s, d ) , typename Grammar::template impl<e4, State, Data>()( proto::child_c< 4>( e), s, d ) , typename Grammar::template impl<e5, State, Data>()( proto::child_c< 5>( e), s, d ) , typename Grammar::template impl<e6, State, Data>()( proto::child_c< 6>( e), s, d ) , typename Grammar::template impl<e7, State, Data>()( proto::child_c< 7>( e), s, d ) , typename Grammar::template impl<e8, State, Data>()( proto::child_c< 8>( e), s, d ) , typename Grammar::template impl<e9, State, Data>()( proto::child_c< 9>( e), s, d ) )
```

<a id="sym-1733848"></a>

## default_function_impl::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/default_function_impl.hpp, строка 378 · function

```
result_type default_function_impl::invoke(typename default_function_impl::expr_param e,typename default_function_impl::state_param s,typename default_function_impl::data_param d,mpl::true_) const
```

AST с фрагментами · строки 378–391

```
385 Вызывает BOOST_PROTO_USE_GET_POINTER()
386 Операция — typedef typename detail::class_member_traits<function_type>::class_type class_type;
387 Возвращает ( BOOST_PROTO_GET_POINTER(class_type, (typename Grammar::template impl<e1, State, Data>()( proto::child_c< 1>( e), s, d ))) ->* typename Grammar::template impl<e0, State, Data>()( proto::child_c< 0>( e), s, d ) )(typename Grammar::template impl<e2, State, Data>()( proto::child_c< 2>( e), s, d ) , typename Grammar::template impl<e3, State, Data>()( proto::child_c< 3>( e), s, d ) , typename Grammar::template impl<e4, State, Data>()( proto::child_c< 4>( e), s, d ) , typename Grammar::template impl<e5, State, Data>()( proto::child_c< 5>( e), s, d ) , typename Grammar::template impl<e6, State, Data>()( proto::child_c< 6>( e), s, d ) , typename Grammar::template impl<e7, State, Data>()( proto::child_c< 7>( e), s, d ) , typename Grammar::template impl<e8, State, Data>()( proto::child_c< 8>( e), s, d ) , typename Grammar::template impl<e9, State, Data>()( proto::child_c< 9>( e), s, d ))
```

<a id="sym-1733849"></a>

## fold_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/fold_impl.hpp, строка 15 · function

```
result_type fold_impl::operator ()(typename fold_impl::expr_param e,typename fold_impl::state_param s,typename fold_impl::data_param d) const
```

AST с фрагментами · строки 15–25

```
21 Объявляет — state0 s0 = typename when<_, State0>::template impl<Expr, State, Data>()(e, s, d);
23 Объявляет — state1 s1 = typename when<_, Fun>::template impl< typename result_of::child_c<Expr, 0>::type , state0 , Data >()( proto::child_c< 0>(e) , s0 , d );
24 Возвращает s1
```

<a id="sym-1733850"></a>

## reverse_fold_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/fold_impl.hpp, строка 34 · function

```
result_type reverse_fold_impl::operator ()(typename reverse_fold_impl::expr_param e,typename reverse_fold_impl::state_param s,typename reverse_fold_impl::data_param d) const
```

AST с фрагментами · строки 34–44

```
40 Объявляет — state1 s1 = typename when<_, State0>::template impl<Expr, State, Data>()(e, s, d);
42 Объявляет — state0 s0 = typename when<_, Fun>::template impl< typename result_of::child_c< Expr , 0 >::type , state1 , Data >()( proto::child_c<0>(e) , s1 , d );
43 Возвращает s0
```

<a id="sym-1733851"></a>

## fold_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/fold_impl.hpp, строка 53 · function

```
result_type fold_impl::operator ()(typename fold_impl::expr_param e,typename fold_impl::state_param s,typename fold_impl::data_param d) const
```

AST с фрагментами · строки 53–63

```
59 Объявляет — state0 s0 = typename when<_, State0>::template impl<Expr, State, Data>()(e, s, d);
61 Объявляет — state1 s1 = typename when<_, Fun>::template impl< typename result_of::child_c<Expr, 0>::type , state0 , Data >()( proto::child_c< 0>(e) , s0 , d );
61 Объявляет — state2 s2 = typename when<_, Fun>::template impl< typename result_of::child_c<Expr, 1>::type , state1 , Data >()( proto::child_c< 1>(e) , s1 , d );
62 Возвращает s2
```

<a id="sym-1733852"></a>

## reverse_fold_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/fold_impl.hpp, строка 72 · function

```
result_type reverse_fold_impl::operator ()(typename reverse_fold_impl::expr_param e,typename reverse_fold_impl::state_param s,typename reverse_fold_impl::data_param d) const
```

AST с фрагментами · строки 72–82

```
78 Объявляет — state2 s2 = typename when<_, State0>::template impl<Expr, State, Data>()(e, s, d);
80 Объявляет — state1 s1 = typename when<_, Fun>::template impl< typename result_of::child_c< Expr , 1 >::type , state2 , Data >()( proto::child_c<1>(e) , s2 , d );
80 Объявляет — state0 s0 = typename when<_, Fun>::template impl< typename result_of::child_c< Expr , 0 >::type , state1 , Data >()( proto::child_c<0>(e) , s1 , d );
81 Возвращает s0
```

<a id="sym-1733853"></a>

## fold_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/fold_impl.hpp, строка 91 · function

```
result_type fold_impl::operator ()(typename fold_impl::expr_param e,typename fold_impl::state_param s,typename fold_impl::data_param d) const
```

AST с фрагментами · строки 91–101

```
97 Объявляет — state0 s0 = typename when<_, State0>::template impl<Expr, State, Data>()(e, s, d);
99 Объявляет — state1 s1 = typename when<_, Fun>::template impl< typename result_of::child_c<Expr, 0>::type , state0 , Data >()( proto::child_c< 0>(e) , s0 , d );
99 Объявляет — state2 s2 = typename when<_, Fun>::template impl< typename result_of::child_c<Expr, 1>::type , state1 , Data >()( proto::child_c< 1>(e) , s1 , d );
99 Объявляет — state3 s3 = typename when<_, Fun>::template impl< typename result_of::child_c<Expr, 2>::type , state2 , Data >()( proto::child_c< 2>(e) , s2 , d );
100 Возвращает s3
```

<a id="sym-1733854"></a>

## reverse_fold_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/fold_impl.hpp, строка 110 · function

```
result_type reverse_fold_impl::operator ()(typename reverse_fold_impl::expr_param e,typename reverse_fold_impl::state_param s,typename reverse_fold_impl::data_param d) const
```

AST с фрагментами · строки 110–120

```
116 Объявляет — state3 s3 = typename when<_, State0>::template impl<Expr, State, Data>()(e, s, d);
118 Объявляет — state2 s2 = typename when<_, Fun>::template impl< typename result_of::child_c< Expr , 2 >::type , state3 , Data >()( proto::child_c<2>(e) , s3 , d );
118 Объявляет — state1 s1 = typename when<_, Fun>::template impl< typename result_of::child_c< Expr , 1 >::type , state2 , Data >()( proto::child_c<1>(e) , s2 , d );
118 Объявляет — state0 s0 = typename when<_, Fun>::template impl< typename result_of::child_c< Expr , 0 >::type , state1 , Data >()( proto::child_c<0>(e) , s1 , d );
119 Возвращает s0
```

<a id="sym-1733855"></a>

## fold_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/fold_impl.hpp, строка 129 · function

```
result_type fold_impl::operator ()(typename fold_impl::expr_param e,typename fold_impl::state_param s,typename fold_impl::data_param d) const
```

AST с фрагментами · строки 129–139

```
135 Объявляет — state0 s0 = typename when<_, State0>::template impl<Expr, State, Data>()(e, s, d);
137 Объявляет — state1 s1 = typename when<_, Fun>::template impl< typename result_of::child_c<Expr, 0>::type , state0 , Data >()( proto::child_c< 0>(e) , s0 , d );
137 Объявляет — state2 s2 = typename when<_, Fun>::template impl< typename result_of::child_c<Expr, 1>::type , state1 , Data >()( proto::child_c< 1>(e) , s1 , d );
137 Объявляет — state3 s3 = typename when<_, Fun>::template impl< typename result_of::child_c<Expr, 2>::type , state2 , Data >()( proto::child_c< 2>(e) , s2 , d );
137 Объявляет — state4 s4 = typename when<_, Fun>::template impl< typename result_of::child_c<Expr, 3>::type , state3 , Data >()( proto::child_c< 3>(e) , s3 , d );
138 Возвращает s4
```

<a id="sym-1733856"></a>

## reverse_fold_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/fold_impl.hpp, строка 148 · function

```
result_type reverse_fold_impl::operator ()(typename reverse_fold_impl::expr_param e,typename reverse_fold_impl::state_param s,typename reverse_fold_impl::data_param d) const
```

AST с фрагментами · строки 148–158

```
154 Объявляет — state4 s4 = typename when<_, State0>::template impl<Expr, State, Data>()(e, s, d);
156 Объявляет — state3 s3 = typename when<_, Fun>::template impl< typename result_of::child_c< Expr , 3 >::type , state4 , Data >()( proto::child_c<3>(e) , s4 , d );
156 Объявляет — state2 s2 = typename when<_, Fun>::template impl< typename result_of::child_c< Expr , 2 >::type , state3 , Data >()( proto::child_c<2>(e) , s3 , d );
156 Объявляет — state1 s1 = typename when<_, Fun>::template impl< typename result_of::child_c< Expr , 1 >::type , state2 , Data >()( proto::child_c<1>(e) , s2 , d );
156 Объявляет — state0 s0 = typename when<_, Fun>::template impl< typename result_of::child_c< Expr , 0 >::type , state1 , Data >()( proto::child_c<0>(e) , s1 , d );
157 Возвращает s0
```

<a id="sym-1733857"></a>

## fold_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/fold_impl.hpp, строка 167 · function

```
result_type fold_impl::operator ()(typename fold_impl::expr_param e,typename fold_impl::state_param s,typename fold_impl::data_param d) const
```

AST с фрагментами · строки 167–177

```
173 Объявляет — state0 s0 = typename when<_, State0>::template impl<Expr, State, Data>()(e, s, d);
175 Объявляет — state1 s1 = typename when<_, Fun>::template impl< typename result_of::child_c<Expr, 0>::type , state0 , Data >()( proto::child_c< 0>(e) , s0 , d );
175 Объявляет — state2 s2 = typename when<_, Fun>::template impl< typename result_of::child_c<Expr, 1>::type , state1 , Data >()( proto::child_c< 1>(e) , s1 , d );
175 Объявляет — state3 s3 = typename when<_, Fun>::template impl< typename result_of::child_c<Expr, 2>::type , state2 , Data >()( proto::child_c< 2>(e) , s2 , d );
175 Объявляет — state4 s4 = typename when<_, Fun>::template impl< typename result_of::child_c<Expr, 3>::type , state3 , Data >()( proto::child_c< 3>(e) , s3 , d );
175 Объявляет — state5 s5 = typename when<_, Fun>::template impl< typename result_of::child_c<Expr, 4>::type , state4 , Data >()( proto::child_c< 4>(e) , s4 , d );
176 Возвращает s5
```

<a id="sym-1733858"></a>

## reverse_fold_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/fold_impl.hpp, строка 186 · function

```
result_type reverse_fold_impl::operator ()(typename reverse_fold_impl::expr_param e,typename reverse_fold_impl::state_param s,typename reverse_fold_impl::data_param d) const
```

AST с фрагментами · строки 186–196

```
192 Объявляет — state5 s5 = typename when<_, State0>::template impl<Expr, State, Data>()(e, s, d);
194 Объявляет — state4 s4 = typename when<_, Fun>::template impl< typename result_of::child_c< Expr , 4 >::type , state5 , Data >()( proto::child_c<4>(e) , s5 , d );
194 Объявляет — state3 s3 = typename when<_, Fun>::template impl< typename result_of::child_c< Expr , 3 >::type , state4 , Data >()( proto::child_c<3>(e) , s4 , d );
194 Объявляет — state2 s2 = typename when<_, Fun>::template impl< typename result_of::child_c< Expr , 2 >::type , state3 , Data >()( proto::child_c<2>(e) , s3 , d );
194 Объявляет — state1 s1 = typename when<_, Fun>::template impl< typename result_of::child_c< Expr , 1 >::type , state2 , Data >()( proto::child_c<1>(e) , s2 , d );
194 Объявляет — state0 s0 = typename when<_, Fun>::template impl< typename result_of::child_c< Expr , 0 >::type , state1 , Data >()( proto::child_c<0>(e) , s1 , d );
195 Возвращает s0
```

<a id="sym-1733859"></a>

## fold_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/fold_impl.hpp, строка 205 · function

```
result_type fold_impl::operator ()(typename fold_impl::expr_param e,typename fold_impl::state_param s,typename fold_impl::data_param d) const
```

AST с фрагментами · строки 205–215

```
211 Объявляет — state0 s0 = typename when<_, State0>::template impl<Expr, State, Data>()(e, s, d);
213 Объявляет — state1 s1 = typename when<_, Fun>::template impl< typename result_of::child_c<Expr, 0>::type , state0 , Data >()( proto::child_c< 0>(e) , s0 , d );
213 Объявляет — state2 s2 = typename when<_, Fun>::template impl< typename result_of::child_c<Expr, 1>::type , state1 , Data >()( proto::child_c< 1>(e) , s1 , d );
213 Объявляет — state3 s3 = typename when<_, Fun>::template impl< typename result_of::child_c<Expr, 2>::type , state2 , Data >()( proto::child_c< 2>(e) , s2 , d );
213 Объявляет — state4 s4 = typename when<_, Fun>::template impl< typename result_of::child_c<Expr, 3>::type , state3 , Data >()( proto::child_c< 3>(e) , s3 , d );
213 Объявляет — state5 s5 = typename when<_, Fun>::template impl< typename result_of::child_c<Expr, 4>::type , state4 , Data >()( proto::child_c< 4>(e) , s4 , d );
213 Объявляет — state6 s6 = typename when<_, Fun>::template impl< typename result_of::child_c<Expr, 5>::type , state5 , Data >()( proto::child_c< 5>(e) , s5 , d );
214 Возвращает s6
```

<a id="sym-1733860"></a>

## reverse_fold_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/fold_impl.hpp, строка 224 · function

```
result_type reverse_fold_impl::operator ()(typename reverse_fold_impl::expr_param e,typename reverse_fold_impl::state_param s,typename reverse_fold_impl::data_param d) const
```

AST с фрагментами · строки 224–234

```
230 Объявляет — state6 s6 = typename when<_, State0>::template impl<Expr, State, Data>()(e, s, d);
232 Объявляет — state5 s5 = typename when<_, Fun>::template impl< typename result_of::child_c< Expr , 5 >::type , state6 , Data >()( proto::child_c<5>(e) , s6 , d );
232 Объявляет — state4 s4 = typename when<_, Fun>::template impl< typename result_of::child_c< Expr , 4 >::type , state5 , Data >()( proto::child_c<4>(e) , s5 , d );
232 Объявляет — state3 s3 = typename when<_, Fun>::template impl< typename result_of::child_c< Expr , 3 >::type , state4 , Data >()( proto::child_c<3>(e) , s4 , d );
232 Объявляет — state2 s2 = typename when<_, Fun>::template impl< typename result_of::child_c< Expr , 2 >::type , state3 , Data >()( proto::child_c<2>(e) , s3 , d );
232 Объявляет — state1 s1 = typename when<_, Fun>::template impl< typename result_of::child_c< Expr , 1 >::type , state2 , Data >()( proto::child_c<1>(e) , s2 , d );
232 Объявляет — state0 s0 = typename when<_, Fun>::template impl< typename result_of::child_c< Expr , 0 >::type , state1 , Data >()( proto::child_c<0>(e) , s1 , d );
233 Возвращает s0
```

<a id="sym-1733861"></a>

## fold_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/fold_impl.hpp, строка 243 · function

```
result_type fold_impl::operator ()(typename fold_impl::expr_param e,typename fold_impl::state_param s,typename fold_impl::data_param d) const
```

AST с фрагментами · строки 243–253

```
249 Объявляет — state0 s0 = typename when<_, State0>::template impl<Expr, State, Data>()(e, s, d);
251 Объявляет — state1 s1 = typename when<_, Fun>::template impl< typename result_of::child_c<Expr, 0>::type , state0 , Data >()( proto::child_c< 0>(e) , s0 , d );
251 Объявляет — state2 s2 = typename when<_, Fun>::template impl< typename result_of::child_c<Expr, 1>::type , state1 , Data >()( proto::child_c< 1>(e) , s1 , d );
251 Объявляет — state3 s3 = typename when<_, Fun>::template impl< typename result_of::child_c<Expr, 2>::type , state2 , Data >()( proto::child_c< 2>(e) , s2 , d );
251 Объявляет — state4 s4 = typename when<_, Fun>::template impl< typename result_of::child_c<Expr, 3>::type , state3 , Data >()( proto::child_c< 3>(e) , s3 , d );
251 Объявляет — state5 s5 = typename when<_, Fun>::template impl< typename result_of::child_c<Expr, 4>::type , state4 , Data >()( proto::child_c< 4>(e) , s4 , d );
251 Объявляет — state6 s6 = typename when<_, Fun>::template impl< typename result_of::child_c<Expr, 5>::type , state5 , Data >()( proto::child_c< 5>(e) , s5 , d );
251 Объявляет — state7 s7 = typename when<_, Fun>::template impl< typename result_of::child_c<Expr, 6>::type , state6 , Data >()( proto::child_c< 6>(e) , s6 , d );
252 Возвращает s7
```

<a id="sym-1733862"></a>

## reverse_fold_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/fold_impl.hpp, строка 262 · function

```
result_type reverse_fold_impl::operator ()(typename reverse_fold_impl::expr_param e,typename reverse_fold_impl::state_param s,typename reverse_fold_impl::data_param d) const
```

AST с фрагментами · строки 262–272

```
268 Объявляет — state7 s7 = typename when<_, State0>::template impl<Expr, State, Data>()(e, s, d);
270 Объявляет — state6 s6 = typename when<_, Fun>::template impl< typename result_of::child_c< Expr , 6 >::type , state7 , Data >()( proto::child_c<6>(e) , s7 , d );
270 Объявляет — state5 s5 = typename when<_, Fun>::template impl< typename result_of::child_c< Expr , 5 >::type , state6 , Data >()( proto::child_c<5>(e) , s6 , d );
270 Объявляет — state4 s4 = typename when<_, Fun>::template impl< typename result_of::child_c< Expr , 4 >::type , state5 , Data >()( proto::child_c<4>(e) , s5 , d );
270 Объявляет — state3 s3 = typename when<_, Fun>::template impl< typename result_of::child_c< Expr , 3 >::type , state4 , Data >()( proto::child_c<3>(e) , s4 , d );
270 Объявляет — state2 s2 = typename when<_, Fun>::template impl< typename result_of::child_c< Expr , 2 >::type , state3 , Data >()( proto::child_c<2>(e) , s3 , d );
270 Объявляет — state1 s1 = typename when<_, Fun>::template impl< typename result_of::child_c< Expr , 1 >::type , state2 , Data >()( proto::child_c<1>(e) , s2 , d );
270 Объявляет — state0 s0 = typename when<_, Fun>::template impl< typename result_of::child_c< Expr , 0 >::type , state1 , Data >()( proto::child_c<0>(e) , s1 , d );
271 Возвращает s0
```

<a id="sym-1733863"></a>

## fold_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/fold_impl.hpp, строка 281 · function

```
result_type fold_impl::operator ()(typename fold_impl::expr_param e,typename fold_impl::state_param s,typename fold_impl::data_param d) const
```

AST с фрагментами · строки 281–291

```
287 Объявляет — state0 s0 = typename when<_, State0>::template impl<Expr, State, Data>()(e, s, d);
289 Объявляет — state1 s1 = typename when<_, Fun>::template impl< typename result_of::child_c<Expr, 0>::type , state0 , Data >()( proto::child_c< 0>(e) , s0 , d );
289 Объявляет — state2 s2 = typename when<_, Fun>::template impl< typename result_of::child_c<Expr, 1>::type , state1 , Data >()( proto::child_c< 1>(e) , s1 , d );
289 Объявляет — state3 s3 = typename when<_, Fun>::template impl< typename result_of::child_c<Expr, 2>::type , state2 , Data >()( proto::child_c< 2>(e) , s2 , d );
289 Объявляет — state4 s4 = typename when<_, Fun>::template impl< typename result_of::child_c<Expr, 3>::type , state3 , Data >()( proto::child_c< 3>(e) , s3 , d );
289 Объявляет — state5 s5 = typename when<_, Fun>::template impl< typename result_of::child_c<Expr, 4>::type , state4 , Data >()( proto::child_c< 4>(e) , s4 , d );
289 Объявляет — state6 s6 = typename when<_, Fun>::template impl< typename result_of::child_c<Expr, 5>::type , state5 , Data >()( proto::child_c< 5>(e) , s5 , d );
289 Объявляет — state7 s7 = typename when<_, Fun>::template impl< typename result_of::child_c<Expr, 6>::type , state6 , Data >()( proto::child_c< 6>(e) , s6 , d );
289 Объявляет — state8 s8 = typename when<_, Fun>::template impl< typename result_of::child_c<Expr, 7>::type , state7 , Data >()( proto::child_c< 7>(e) , s7 , d );
290 Возвращает s8
```

<a id="sym-1733864"></a>

## reverse_fold_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/fold_impl.hpp, строка 300 · function

```
result_type reverse_fold_impl::operator ()(typename reverse_fold_impl::expr_param e,typename reverse_fold_impl::state_param s,typename reverse_fold_impl::data_param d) const
```

AST с фрагментами · строки 300–310

```
306 Объявляет — state8 s8 = typename when<_, State0>::template impl<Expr, State, Data>()(e, s, d);
308 Объявляет — state7 s7 = typename when<_, Fun>::template impl< typename result_of::child_c< Expr , 7 >::type , state8 , Data >()( proto::child_c<7>(e) , s8 , d );
308 Объявляет — state6 s6 = typename when<_, Fun>::template impl< typename result_of::child_c< Expr , 6 >::type , state7 , Data >()( proto::child_c<6>(e) , s7 , d );
308 Объявляет — state5 s5 = typename when<_, Fun>::template impl< typename result_of::child_c< Expr , 5 >::type , state6 , Data >()( proto::child_c<5>(e) , s6 , d );
308 Объявляет — state4 s4 = typename when<_, Fun>::template impl< typename result_of::child_c< Expr , 4 >::type , state5 , Data >()( proto::child_c<4>(e) , s5 , d );
308 Объявляет — state3 s3 = typename when<_, Fun>::template impl< typename result_of::child_c< Expr , 3 >::type , state4 , Data >()( proto::child_c<3>(e) , s4 , d );
308 Объявляет — state2 s2 = typename when<_, Fun>::template impl< typename result_of::child_c< Expr , 2 >::type , state3 , Data >()( proto::child_c<2>(e) , s3 , d );
308 Объявляет — state1 s1 = typename when<_, Fun>::template impl< typename result_of::child_c< Expr , 1 >::type , state2 , Data >()( proto::child_c<1>(e) , s2 , d );
308 Объявляет — state0 s0 = typename when<_, Fun>::template impl< typename result_of::child_c< Expr , 0 >::type , state1 , Data >()( proto::child_c<0>(e) , s1 , d );
309 Возвращает s0
```

<a id="sym-1733865"></a>

## fold_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/fold_impl.hpp, строка 319 · function

```
result_type fold_impl::operator ()(typename fold_impl::expr_param e,typename fold_impl::state_param s,typename fold_impl::data_param d) const
```

AST с фрагментами · строки 319–329

```
325 Объявляет — state0 s0 = typename when<_, State0>::template impl<Expr, State, Data>()(e, s, d);
327 Объявляет — state1 s1 = typename when<_, Fun>::template impl< typename result_of::child_c<Expr, 0>::type , state0 , Data >()( proto::child_c< 0>(e) , s0 , d );
327 Объявляет — state2 s2 = typename when<_, Fun>::template impl< typename result_of::child_c<Expr, 1>::type , state1 , Data >()( proto::child_c< 1>(e) , s1 , d );
327 Объявляет — state3 s3 = typename when<_, Fun>::template impl< typename result_of::child_c<Expr, 2>::type , state2 , Data >()( proto::child_c< 2>(e) , s2 , d );
327 Объявляет — state4 s4 = typename when<_, Fun>::template impl< typename result_of::child_c<Expr, 3>::type , state3 , Data >()( proto::child_c< 3>(e) , s3 , d );
327 Объявляет — state5 s5 = typename when<_, Fun>::template impl< typename result_of::child_c<Expr, 4>::type , state4 , Data >()( proto::child_c< 4>(e) , s4 , d );
327 Объявляет — state6 s6 = typename when<_, Fun>::template impl< typename result_of::child_c<Expr, 5>::type , state5 , Data >()( proto::child_c< 5>(e) , s5 , d );
327 Объявляет — state7 s7 = typename when<_, Fun>::template impl< typename result_of::child_c<Expr, 6>::type , state6 , Data >()( proto::child_c< 6>(e) , s6 , d );
327 Объявляет — state8 s8 = typename when<_, Fun>::template impl< typename result_of::child_c<Expr, 7>::type , state7 , Data >()( proto::child_c< 7>(e) , s7 , d );
327 Объявляет — state9 s9 = typename when<_, Fun>::template impl< typename result_of::child_c<Expr, 8>::type , state8 , Data >()( proto::child_c< 8>(e) , s8 , d );
328 Возвращает s9
```

<a id="sym-1733866"></a>

## reverse_fold_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/fold_impl.hpp, строка 338 · function

```
result_type reverse_fold_impl::operator ()(typename reverse_fold_impl::expr_param e,typename reverse_fold_impl::state_param s,typename reverse_fold_impl::data_param d) const
```

AST с фрагментами · строки 338–348

```
344 Объявляет — state9 s9 = typename when<_, State0>::template impl<Expr, State, Data>()(e, s, d);
346 Объявляет — state8 s8 = typename when<_, Fun>::template impl< typename result_of::child_c< Expr , 8 >::type , state9 , Data >()( proto::child_c<8>(e) , s9 , d );
346 Объявляет — state7 s7 = typename when<_, Fun>::template impl< typename result_of::child_c< Expr , 7 >::type , state8 , Data >()( proto::child_c<7>(e) , s8 , d );
346 Объявляет — state6 s6 = typename when<_, Fun>::template impl< typename result_of::child_c< Expr , 6 >::type , state7 , Data >()( proto::child_c<6>(e) , s7 , d );
346 Объявляет — state5 s5 = typename when<_, Fun>::template impl< typename result_of::child_c< Expr , 5 >::type , state6 , Data >()( proto::child_c<5>(e) , s6 , d );
346 Объявляет — state4 s4 = typename when<_, Fun>::template impl< typename result_of::child_c< Expr , 4 >::type , state5 , Data >()( proto::child_c<4>(e) , s5 , d );
346 Объявляет — state3 s3 = typename when<_, Fun>::template impl< typename result_of::child_c< Expr , 3 >::type , state4 , Data >()( proto::child_c<3>(e) , s4 , d );
346 Объявляет — state2 s2 = typename when<_, Fun>::template impl< typename result_of::child_c< Expr , 2 >::type , state3 , Data >()( proto::child_c<2>(e) , s3 , d );
346 Объявляет — state1 s1 = typename when<_, Fun>::template impl< typename result_of::child_c< Expr , 1 >::type , state2 , Data >()( proto::child_c<1>(e) , s2 , d );
346 Объявляет — state0 s0 = typename when<_, Fun>::template impl< typename result_of::child_c< Expr , 0 >::type , state1 , Data >()( proto::child_c<0>(e) , s1 , d );
347 Возвращает s0
```

<a id="sym-1733867"></a>

## fold_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/fold_impl.hpp, строка 357 · function

```
result_type fold_impl::operator ()(typename fold_impl::expr_param e,typename fold_impl::state_param s,typename fold_impl::data_param d) const
```

AST с фрагментами · строки 357–367

```
363 Объявляет — state0 s0 = typename when<_, State0>::template impl<Expr, State, Data>()(e, s, d);
365 Объявляет — state1 s1 = typename when<_, Fun>::template impl< typename result_of::child_c<Expr, 0>::type , state0 , Data >()( proto::child_c< 0>(e) , s0 , d );
365 Объявляет — state2 s2 = typename when<_, Fun>::template impl< typename result_of::child_c<Expr, 1>::type , state1 , Data >()( proto::child_c< 1>(e) , s1 , d );
365 Объявляет — state3 s3 = typename when<_, Fun>::template impl< typename result_of::child_c<Expr, 2>::type , state2 , Data >()( proto::child_c< 2>(e) , s2 , d );
365 Объявляет — state4 s4 = typename when<_, Fun>::template impl< typename result_of::child_c<Expr, 3>::type , state3 , Data >()( proto::child_c< 3>(e) , s3 , d );
365 Объявляет — state5 s5 = typename when<_, Fun>::template impl< typename result_of::child_c<Expr, 4>::type , state4 , Data >()( proto::child_c< 4>(e) , s4 , d );
365 Объявляет — state6 s6 = typename when<_, Fun>::template impl< typename result_of::child_c<Expr, 5>::type , state5 , Data >()( proto::child_c< 5>(e) , s5 , d );
365 Объявляет — state7 s7 = typename when<_, Fun>::template impl< typename result_of::child_c<Expr, 6>::type , state6 , Data >()( proto::child_c< 6>(e) , s6 , d );
365 Объявляет — state8 s8 = typename when<_, Fun>::template impl< typename result_of::child_c<Expr, 7>::type , state7 , Data >()( proto::child_c< 7>(e) , s7 , d );
365 Объявляет — state9 s9 = typename when<_, Fun>::template impl< typename result_of::child_c<Expr, 8>::type , state8 , Data >()( proto::child_c< 8>(e) , s8 , d );
365 Объявляет — state10 s10 = typename when<_, Fun>::template impl< typename result_of::child_c<Expr, 9>::type , state9 , Data >()( proto::child_c< 9>(e) , s9 , d );
366 Возвращает s10
```

<a id="sym-1733868"></a>

## reverse_fold_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/fold_impl.hpp, строка 376 · function

```
result_type reverse_fold_impl::operator ()(typename reverse_fold_impl::expr_param e,typename reverse_fold_impl::state_param s,typename reverse_fold_impl::data_param d) const
```

AST с фрагментами · строки 376–386

```
382 Объявляет — state10 s10 = typename when<_, State0>::template impl<Expr, State, Data>()(e, s, d);
384 Объявляет — state9 s9 = typename when<_, Fun>::template impl< typename result_of::child_c< Expr , 9 >::type , state10 , Data >()( proto::child_c<9>(e) , s10 , d );
384 Объявляет — state8 s8 = typename when<_, Fun>::template impl< typename result_of::child_c< Expr , 8 >::type , state9 , Data >()( proto::child_c<8>(e) , s9 , d );
384 Объявляет — state7 s7 = typename when<_, Fun>::template impl< typename result_of::child_c< Expr , 7 >::type , state8 , Data >()( proto::child_c<7>(e) , s8 , d );
384 Объявляет — state6 s6 = typename when<_, Fun>::template impl< typename result_of::child_c< Expr , 6 >::type , state7 , Data >()( proto::child_c<6>(e) , s7 , d );
384 Объявляет — state5 s5 = typename when<_, Fun>::template impl< typename result_of::child_c< Expr , 5 >::type , state6 , Data >()( proto::child_c<5>(e) , s6 , d );
384 Объявляет — state4 s4 = typename when<_, Fun>::template impl< typename result_of::child_c< Expr , 4 >::type , state5 , Data >()( proto::child_c<4>(e) , s5 , d );
384 Объявляет — state3 s3 = typename when<_, Fun>::template impl< typename result_of::child_c< Expr , 3 >::type , state4 , Data >()( proto::child_c<3>(e) , s4 , d );
384 Объявляет — state2 s2 = typename when<_, Fun>::template impl< typename result_of::child_c< Expr , 2 >::type , state3 , Data >()( proto::child_c<2>(e) , s3 , d );
384 Объявляет — state1 s1 = typename when<_, Fun>::template impl< typename result_of::child_c< Expr , 1 >::type , state2 , Data >()( proto::child_c<1>(e) , s2 , d );
384 Объявляет — state0 s0 = typename when<_, Fun>::template impl< typename result_of::child_c< Expr , 0 >::type , state1 , Data >()( proto::child_c<0>(e) , s1 , d );
385 Возвращает s0
```

<a id="sym-1733869"></a>

## detail::construct_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/make.hpp, строка 24 · function

```
BOOST_FORCEINLINE result_type detail::construct_::operator ()(A0 & a0) const
```

Возвращает результат result_type::make с аргументами a0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает result_type::make(a0)
```

<a id="sym-1733870"></a>

## detail::construct_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/make.hpp, строка 35 · function

```
BOOST_FORCEINLINE result_type detail::construct_::operator ()(A0 & a0) const
```

Возвращает результат result_type::make с аргументами a0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает result_type::make(a0)
```

<a id="sym-1733871"></a>

## detail::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/make.hpp, строка 42 · function

```
BOOST_FORCEINLINE Type detail::construct()
```

AST · строки 42–45

```
44 Возвращает construct_<Type>()()
```

<a id="sym-1733872"></a>

## make::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/make.hpp, строка 68 · function

```
BOOST_FORCEINLINE result_type make::impl::operator ()(typename impl::expr_param e,typename impl::state_param s,typename impl::data_param d) const
```

AST · строки 68–78

```
74 Вызывает proto::detail::ignore_unused(e)
75 Вызывает proto::detail::ignore_unused(s)
76 Вызывает proto::detail::ignore_unused(d)
77 Возвращает detail::construct<result_type>()
```

<a id="sym-1733873"></a>

## detail::construct_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/make.hpp, строка 126 · function

```
BOOST_FORCEINLINE result_type detail::construct_::operator ()(A0 & a0) const
```

Возвращает результат result_type::make с аргументами a0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает result_type::make(a0)
```

<a id="sym-1733874"></a>

## detail::construct_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/make.hpp, строка 137 · function

```
BOOST_FORCEINLINE result_type detail::construct_::operator ()(A0 & a0) const
```

Возвращает результат result_type::make с аргументами a0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–140

```
139 Возвращает result_type::make(a0)
```

<a id="sym-1733875"></a>

## detail::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/make.hpp, строка 144 · function

```
BOOST_FORCEINLINE Type detail::construct(A0 & a0)
```

AST · строки 144–147

```
146 Возвращает construct_<Type>()(a0)
```

<a id="sym-1733876"></a>

## make::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/make.hpp, строка 170 · function

```
BOOST_FORCEINLINE result_type make::impl::operator ()(typename impl::expr_param e,typename impl::state_param s,typename impl::data_param d) const
```

AST с фрагментами · строки 170–180

```
176 Вызывает proto::detail::ignore_unused(e)
177 Вызывает proto::detail::ignore_unused(s)
178 Вызывает proto::detail::ignore_unused(d)
179 Возвращает detail::construct<result_type>(detail::as_lvalue( typename when<_, A0>::template impl<Expr, State, Data>()(e, s, d) ))
```

<a id="sym-1733877"></a>

## detail::construct_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/make.hpp, строка 250 · function

```
BOOST_FORCEINLINE result_type detail::construct_::operator ()(A0 & a0,A1 & a1) const
```

Возвращает результат result_type::make с аргументами a0 , a1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–253

```
252 Возвращает result_type::make(a0 , a1)
```

<a id="sym-1733878"></a>

## detail::construct_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/make.hpp, строка 261 · function

```
BOOST_FORCEINLINE result_type detail::construct_::operator ()(A0 & a0,A1 & a1) const
```

Возвращает результат result_type::make с аргументами a0 , a1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–264

```
263 Возвращает result_type::make(a0 , a1)
```

<a id="sym-1733879"></a>

## detail::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/make.hpp, строка 268 · function

```
BOOST_FORCEINLINE Type detail::construct(A0 & a0,A1 & a1)
```

AST · строки 268–271

```
270 Возвращает construct_<Type>()(a0 , a1)
```

<a id="sym-1733880"></a>

## make::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/make.hpp, строка 294 · function

```
BOOST_FORCEINLINE result_type make::impl::operator ()(typename impl::expr_param e,typename impl::state_param s,typename impl::data_param d) const
```

AST с фрагментами · строки 294–304

```
300 Вызывает proto::detail::ignore_unused(e)
301 Вызывает proto::detail::ignore_unused(s)
302 Вызывает proto::detail::ignore_unused(d)
303 Возвращает detail::construct<result_type>(detail::as_lvalue( typename when<_, A0>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A1>::template impl<Expr, State, Data>()(e, s, d) ))
```

<a id="sym-1733881"></a>

## detail::construct_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/make.hpp, строка 374 · function

```
BOOST_FORCEINLINE result_type detail::construct_::operator ()(A0 & a0,A1 & a1,A2 & a2) const
```

Возвращает результат result_type::make с аргументами a0 , a1 , a2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 374–377

```
376 Возвращает result_type::make(a0 , a1 , a2)
```

<a id="sym-1733882"></a>

## detail::construct_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/make.hpp, строка 385 · function

```
BOOST_FORCEINLINE result_type detail::construct_::operator ()(A0 & a0,A1 & a1,A2 & a2) const
```

Возвращает результат result_type::make с аргументами a0 , a1 , a2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 385–388

```
387 Возвращает result_type::make(a0 , a1 , a2)
```

<a id="sym-1733883"></a>

## detail::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/make.hpp, строка 392 · function

```
BOOST_FORCEINLINE Type detail::construct(A0 & a0,A1 & a1,A2 & a2)
```

AST · строки 392–395

```
394 Возвращает construct_<Type>()(a0 , a1 , a2)
```

<a id="sym-1733884"></a>

## make::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/make.hpp, строка 418 · function

```
BOOST_FORCEINLINE result_type make::impl::operator ()(typename impl::expr_param e,typename impl::state_param s,typename impl::data_param d) const
```

AST с фрагментами · строки 418–428

```
424 Вызывает proto::detail::ignore_unused(e)
425 Вызывает proto::detail::ignore_unused(s)
426 Вызывает proto::detail::ignore_unused(d)
427 Возвращает detail::construct<result_type>(detail::as_lvalue( typename when<_, A0>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A1>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A2>::template impl<Expr, State, Data>()(e, s, d) ))
```

<a id="sym-1733885"></a>

## detail::construct_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/make.hpp, строка 498 · function

```
BOOST_FORCEINLINE result_type detail::construct_::operator ()(A0 & a0,A1 & a1,A2 & a2,A3 & a3) const
```

Возвращает результат result_type::make с аргументами a0 , a1 , a2 , a3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 498–501

```
500 Возвращает result_type::make(a0 , a1 , a2 , a3)
```

<a id="sym-1733886"></a>

## detail::construct_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/make.hpp, строка 509 · function

```
BOOST_FORCEINLINE result_type detail::construct_::operator ()(A0 & a0,A1 & a1,A2 & a2,A3 & a3) const
```

Возвращает результат result_type::make с аргументами a0 , a1 , a2 , a3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 509–512

```
511 Возвращает result_type::make(a0 , a1 , a2 , a3)
```

<a id="sym-1733887"></a>

## detail::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/make.hpp, строка 516 · function

```
BOOST_FORCEINLINE Type detail::construct(A0 & a0,A1 & a1,A2 & a2,A3 & a3)
```

AST · строки 516–519

```
518 Возвращает construct_<Type>()(a0 , a1 , a2 , a3)
```

<a id="sym-1733888"></a>

## make::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/make.hpp, строка 542 · function

```
BOOST_FORCEINLINE result_type make::impl::operator ()(typename impl::expr_param e,typename impl::state_param s,typename impl::data_param d) const
```

AST с фрагментами · строки 542–552

```
548 Вызывает proto::detail::ignore_unused(e)
549 Вызывает proto::detail::ignore_unused(s)
550 Вызывает proto::detail::ignore_unused(d)
551 Возвращает detail::construct<result_type>(detail::as_lvalue( typename when<_, A0>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A1>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A2>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A3>::template impl<Expr, State, Data>()(e, s, d) ))
```

<a id="sym-1733889"></a>

## detail::construct_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/make.hpp, строка 622 · function

```
BOOST_FORCEINLINE result_type detail::construct_::operator ()(A0 & a0,A1 & a1,A2 & a2,A3 & a3,A4 & a4) const
```

Возвращает результат result_type::make с аргументами a0 , a1 , a2 , a3 , a4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 622–625

```
624 Возвращает result_type::make(a0 , a1 , a2 , a3 , a4)
```

<a id="sym-1733890"></a>

## detail::construct_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/make.hpp, строка 633 · function

```
BOOST_FORCEINLINE result_type detail::construct_::operator ()(A0 & a0,A1 & a1,A2 & a2,A3 & a3,A4 & a4) const
```

Возвращает результат result_type::make с аргументами a0 , a1 , a2 , a3 , a4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 633–636

```
635 Возвращает result_type::make(a0 , a1 , a2 , a3 , a4)
```

<a id="sym-1733891"></a>

## detail::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/make.hpp, строка 640 · function

```
BOOST_FORCEINLINE Type detail::construct(A0 & a0,A1 & a1,A2 & a2,A3 & a3,A4 & a4)
```

AST · строки 640–643

```
642 Возвращает construct_<Type>()(a0 , a1 , a2 , a3 , a4)
```

<a id="sym-1733892"></a>

## make::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/make.hpp, строка 666 · function

```
BOOST_FORCEINLINE result_type make::impl::operator ()(typename impl::expr_param e,typename impl::state_param s,typename impl::data_param d) const
```

AST с фрагментами · строки 666–676

```
672 Вызывает proto::detail::ignore_unused(e)
673 Вызывает proto::detail::ignore_unused(s)
674 Вызывает proto::detail::ignore_unused(d)
675 Возвращает detail::construct<result_type>(detail::as_lvalue( typename when<_, A0>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A1>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A2>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A3>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A4>::template impl<Expr, State, Data>()(e, s, d) ))
```

<a id="sym-1733893"></a>

## detail::construct_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/make.hpp, строка 746 · function

```
BOOST_FORCEINLINE result_type detail::construct_::operator ()(A0 & a0,A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5) const
```

Возвращает результат result_type::make с аргументами a0 , a1 , a2 , a3 , a4 , a5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 746–749

```
748 Возвращает result_type::make(a0 , a1 , a2 , a3 , a4 , a5)
```

<a id="sym-1733894"></a>

## detail::construct_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/make.hpp, строка 757 · function

```
BOOST_FORCEINLINE result_type detail::construct_::operator ()(A0 & a0,A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5) const
```

Возвращает результат result_type::make с аргументами a0 , a1 , a2 , a3 , a4 , a5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 757–760

```
759 Возвращает result_type::make(a0 , a1 , a2 , a3 , a4 , a5)
```

<a id="sym-1733895"></a>

## detail::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/make.hpp, строка 764 · function

```
BOOST_FORCEINLINE Type detail::construct(A0 & a0,A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5)
```

AST · строки 764–767

```
766 Возвращает construct_<Type>()(a0 , a1 , a2 , a3 , a4 , a5)
```

<a id="sym-1733896"></a>

## make::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/make.hpp, строка 790 · function

```
BOOST_FORCEINLINE result_type make::impl::operator ()(typename impl::expr_param e,typename impl::state_param s,typename impl::data_param d) const
```

AST с фрагментами · строки 790–800

```
796 Вызывает proto::detail::ignore_unused(e)
797 Вызывает proto::detail::ignore_unused(s)
798 Вызывает proto::detail::ignore_unused(d)
799 Возвращает detail::construct<result_type>(detail::as_lvalue( typename when<_, A0>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A1>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A2>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A3>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A4>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A5>::template impl<Expr, State, Data>()(e, s, d) ))
```

<a id="sym-1733897"></a>

## detail::construct_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/make.hpp, строка 870 · function

```
BOOST_FORCEINLINE result_type detail::construct_::operator ()(A0 & a0,A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6) const
```

Возвращает результат result_type::make с аргументами a0 , a1 , a2 , a3 , a4 , a5 , a6. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 870–873

```
872 Возвращает result_type::make(a0 , a1 , a2 , a3 , a4 , a5 , a6)
```

<a id="sym-1733898"></a>

## detail::construct_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/make.hpp, строка 881 · function

```
BOOST_FORCEINLINE result_type detail::construct_::operator ()(A0 & a0,A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6) const
```

Возвращает результат result_type::make с аргументами a0 , a1 , a2 , a3 , a4 , a5 , a6. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 881–884

```
883 Возвращает result_type::make(a0 , a1 , a2 , a3 , a4 , a5 , a6)
```

<a id="sym-1733899"></a>

## detail::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/make.hpp, строка 888 · function

```
BOOST_FORCEINLINE Type detail::construct(A0 & a0,A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6)
```

AST · строки 888–891

```
890 Возвращает construct_<Type>()(a0 , a1 , a2 , a3 , a4 , a5 , a6)
```

<a id="sym-1733900"></a>

## make::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/make.hpp, строка 914 · function

```
BOOST_FORCEINLINE result_type make::impl::operator ()(typename impl::expr_param e,typename impl::state_param s,typename impl::data_param d) const
```

AST с фрагментами · строки 914–924

```
920 Вызывает proto::detail::ignore_unused(e)
921 Вызывает proto::detail::ignore_unused(s)
922 Вызывает proto::detail::ignore_unused(d)
923 Возвращает detail::construct<result_type>(detail::as_lvalue( typename when<_, A0>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A1>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A2>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A3>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A4>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A5>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A6>::template impl<Expr, State, Data>()(e, s, d) ))
```

<a id="sym-1733901"></a>

## detail::construct_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/make.hpp, строка 994 · function

```
BOOST_FORCEINLINE result_type detail::construct_::operator ()(A0 & a0,A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6,A7 & a7) const
```

Возвращает результат result_type::make с аргументами a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 994–997

```
996 Возвращает result_type::make(a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7)
```

<a id="sym-1733902"></a>

## detail::construct_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/make.hpp, строка 1005 · function

```
BOOST_FORCEINLINE result_type detail::construct_::operator ()(A0 & a0,A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6,A7 & a7) const
```

Возвращает результат result_type::make с аргументами a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1005–1008

```
1007 Возвращает result_type::make(a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7)
```

<a id="sym-1733903"></a>

## detail::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/make.hpp, строка 1012 · function

```
BOOST_FORCEINLINE Type detail::construct(A0 & a0,A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6,A7 & a7)
```

AST · строки 1012–1015

```
1014 Возвращает construct_<Type>()(a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7)
```

<a id="sym-1733904"></a>

## make::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/make.hpp, строка 1038 · function

```
BOOST_FORCEINLINE result_type make::impl::operator ()(typename impl::expr_param e,typename impl::state_param s,typename impl::data_param d) const
```

AST с фрагментами · строки 1038–1048

```
1044 Вызывает proto::detail::ignore_unused(e)
1045 Вызывает proto::detail::ignore_unused(s)
1046 Вызывает proto::detail::ignore_unused(d)
1047 Возвращает detail::construct<result_type>(detail::as_lvalue( typename when<_, A0>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A1>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A2>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A3>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A4>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A5>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A6>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A7>::template impl<Expr, State, Data>()(e, s, d) ))
```

<a id="sym-1733905"></a>

## detail::construct_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/make.hpp, строка 1118 · function

```
BOOST_FORCEINLINE result_type detail::construct_::operator ()(A0 & a0,A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6,A7 & a7,A8 & a8) const
```

Возвращает результат result_type::make с аргументами a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7 , a8. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1118–1121

```
1120 Возвращает result_type::make(a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7 , a8)
```

<a id="sym-1733906"></a>

## detail::construct_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/make.hpp, строка 1129 · function

```
BOOST_FORCEINLINE result_type detail::construct_::operator ()(A0 & a0,A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6,A7 & a7,A8 & a8) const
```

Возвращает результат result_type::make с аргументами a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7 , a8. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1129–1132

```
1131 Возвращает result_type::make(a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7 , a8)
```

<a id="sym-1733907"></a>

## detail::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/make.hpp, строка 1136 · function

```
BOOST_FORCEINLINE Type detail::construct(A0 & a0,A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6,A7 & a7,A8 & a8)
```

AST · строки 1136–1139

```
1138 Возвращает construct_<Type>()(a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7 , a8)
```

<a id="sym-1733908"></a>

## make::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/make.hpp, строка 1162 · function

```
BOOST_FORCEINLINE result_type make::impl::operator ()(typename impl::expr_param e,typename impl::state_param s,typename impl::data_param d) const
```

AST с фрагментами · строки 1162–1172

```
1168 Вызывает proto::detail::ignore_unused(e)
1169 Вызывает proto::detail::ignore_unused(s)
1170 Вызывает proto::detail::ignore_unused(d)
1171 Возвращает detail::construct<result_type>(detail::as_lvalue( typename when<_, A0>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A1>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A2>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A3>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A4>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A5>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A6>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A7>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A8>::template impl<Expr, State, Data>()(e, s, d) ))
```

<a id="sym-1733909"></a>

## detail::construct_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/make.hpp, строка 1242 · function

```
BOOST_FORCEINLINE result_type detail::construct_::operator ()(A0 & a0,A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6,A7 & a7,A8 & a8,A9 & a9) const
```

Возвращает результат result_type::make с аргументами a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7 , a8 , a9. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1242–1245

```
1244 Возвращает result_type::make(a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7 , a8 , a9)
```

<a id="sym-1733910"></a>

## detail::construct_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/make.hpp, строка 1253 · function

```
BOOST_FORCEINLINE result_type detail::construct_::operator ()(A0 & a0,A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6,A7 & a7,A8 & a8,A9 & a9) const
```

Возвращает результат result_type::make с аргументами a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7 , a8 , a9. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1253–1256

```
1255 Возвращает result_type::make(a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7 , a8 , a9)
```

<a id="sym-1733911"></a>

## detail::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/make.hpp, строка 1260 · function

```
BOOST_FORCEINLINE Type detail::construct(A0 & a0,A1 & a1,A2 & a2,A3 & a3,A4 & a4,A5 & a5,A6 & a6,A7 & a7,A8 & a8,A9 & a9)
```

AST · строки 1260–1263

```
1262 Возвращает construct_<Type>()(a0 , a1 , a2 , a3 , a4 , a5 , a6 , a7 , a8 , a9)
```

<a id="sym-1733912"></a>

## make::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/make.hpp, строка 1286 · function

```
BOOST_FORCEINLINE result_type make::impl::operator ()(typename impl::expr_param e,typename impl::state_param s,typename impl::data_param d) const
```

AST с фрагментами · строки 1286–1296

```
1292 Вызывает proto::detail::ignore_unused(e)
1293 Вызывает proto::detail::ignore_unused(s)
1294 Вызывает proto::detail::ignore_unused(d)
1295 Возвращает detail::construct<result_type>(detail::as_lvalue( typename when<_, A0>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A1>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A2>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A3>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A4>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A5>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A6>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A7>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A8>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A9>::template impl<Expr, State, Data>()(e, s, d) ))
```

<a id="sym-1733913"></a>

## make::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/make_gcc_workaround.hpp, строка 19 · function

```
BOOST_FORCEINLINE result_type make::impl::operator ()(typename impl::expr_param e,typename impl::state_param s,typename impl::data_param d) const
```

AST · строки 19–28

```
25 Возвращает proto::expr<Tag, Args, Arity>::make( )
```

<a id="sym-1733914"></a>

## make::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/make_gcc_workaround.hpp, строка 40 · function

```
BOOST_FORCEINLINE result_type make::impl::operator ()(typename impl::expr_param e,typename impl::state_param s,typename impl::data_param d) const
```

AST · строки 40–49

```
46 Возвращает proto::basic_expr<Tag, Args, Arity>::make( )
```

<a id="sym-1733915"></a>

## make::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/make_gcc_workaround.hpp, строка 62 · function

```
BOOST_FORCEINLINE result_type make::impl::operator ()(typename impl::expr_param e,typename impl::state_param s,typename impl::data_param d) const
```

AST с фрагментами · строки 62–71

```
68 Возвращает proto::expr<Tag, Args, Arity>::make( detail::as_lvalue( typename when<_, A0>::template impl<Expr, State, Data>()(e, s, d) ) )
```

<a id="sym-1733916"></a>

## make::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/make_gcc_workaround.hpp, строка 83 · function

```
BOOST_FORCEINLINE result_type make::impl::operator ()(typename impl::expr_param e,typename impl::state_param s,typename impl::data_param d) const
```

AST с фрагментами · строки 83–92

```
89 Возвращает proto::basic_expr<Tag, Args, Arity>::make( detail::as_lvalue( typename when<_, A0>::template impl<Expr, State, Data>()(e, s, d) ) )
```

<a id="sym-1733917"></a>

## make::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/make_gcc_workaround.hpp, строка 105 · function

```
BOOST_FORCEINLINE result_type make::impl::operator ()(typename impl::expr_param e,typename impl::state_param s,typename impl::data_param d) const
```

AST с фрагментами · строки 105–114

```
111 Возвращает proto::expr<Tag, Args, Arity>::make( detail::as_lvalue( typename when<_, A0>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A1>::template impl<Expr, State, Data>()(e, s, d) ) )
```

<a id="sym-1733918"></a>

## make::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/make_gcc_workaround.hpp, строка 126 · function

```
BOOST_FORCEINLINE result_type make::impl::operator ()(typename impl::expr_param e,typename impl::state_param s,typename impl::data_param d) const
```

AST с фрагментами · строки 126–135

```
132 Возвращает proto::basic_expr<Tag, Args, Arity>::make( detail::as_lvalue( typename when<_, A0>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A1>::template impl<Expr, State, Data>()(e, s, d) ) )
```

<a id="sym-1733919"></a>

## make::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/make_gcc_workaround.hpp, строка 148 · function

```
BOOST_FORCEINLINE result_type make::impl::operator ()(typename impl::expr_param e,typename impl::state_param s,typename impl::data_param d) const
```

AST с фрагментами · строки 148–157

```
154 Возвращает proto::expr<Tag, Args, Arity>::make( detail::as_lvalue( typename when<_, A0>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A1>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A2>::template impl<Expr, State, Data>()(e, s, d) ) )
```

<a id="sym-1733920"></a>

## make::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/make_gcc_workaround.hpp, строка 169 · function

```
BOOST_FORCEINLINE result_type make::impl::operator ()(typename impl::expr_param e,typename impl::state_param s,typename impl::data_param d) const
```

AST с фрагментами · строки 169–178

```
175 Возвращает proto::basic_expr<Tag, Args, Arity>::make( detail::as_lvalue( typename when<_, A0>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A1>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A2>::template impl<Expr, State, Data>()(e, s, d) ) )
```

<a id="sym-1733921"></a>

## make::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/make_gcc_workaround.hpp, строка 191 · function

```
BOOST_FORCEINLINE result_type make::impl::operator ()(typename impl::expr_param e,typename impl::state_param s,typename impl::data_param d) const
```

AST с фрагментами · строки 191–200

```
197 Возвращает proto::expr<Tag, Args, Arity>::make( detail::as_lvalue( typename when<_, A0>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A1>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A2>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A3>::template impl<Expr, State, Data>()(e, s, d) ) )
```

<a id="sym-1733922"></a>

## make::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/make_gcc_workaround.hpp, строка 212 · function

```
BOOST_FORCEINLINE result_type make::impl::operator ()(typename impl::expr_param e,typename impl::state_param s,typename impl::data_param d) const
```

AST с фрагментами · строки 212–221

```
218 Возвращает proto::basic_expr<Tag, Args, Arity>::make( detail::as_lvalue( typename when<_, A0>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A1>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A2>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A3>::template impl<Expr, State, Data>()(e, s, d) ) )
```

<a id="sym-1733923"></a>

## make::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/make_gcc_workaround.hpp, строка 234 · function

```
BOOST_FORCEINLINE result_type make::impl::operator ()(typename impl::expr_param e,typename impl::state_param s,typename impl::data_param d) const
```

AST с фрагментами · строки 234–243

```
240 Возвращает proto::expr<Tag, Args, Arity>::make( detail::as_lvalue( typename when<_, A0>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A1>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A2>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A3>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A4>::template impl<Expr, State, Data>()(e, s, d) ) )
```

<a id="sym-1733924"></a>

## make::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/make_gcc_workaround.hpp, строка 255 · function

```
BOOST_FORCEINLINE result_type make::impl::operator ()(typename impl::expr_param e,typename impl::state_param s,typename impl::data_param d) const
```

AST с фрагментами · строки 255–264

```
261 Возвращает proto::basic_expr<Tag, Args, Arity>::make( detail::as_lvalue( typename when<_, A0>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A1>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A2>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A3>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A4>::template impl<Expr, State, Data>()(e, s, d) ) )
```

<a id="sym-1733925"></a>

## make::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/make_gcc_workaround.hpp, строка 277 · function

```
BOOST_FORCEINLINE result_type make::impl::operator ()(typename impl::expr_param e,typename impl::state_param s,typename impl::data_param d) const
```

AST с фрагментами · строки 277–286

```
283 Возвращает proto::expr<Tag, Args, Arity>::make( detail::as_lvalue( typename when<_, A0>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A1>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A2>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A3>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A4>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A5>::template impl<Expr, State, Data>()(e, s, d) ) )
```

<a id="sym-1733926"></a>

## make::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/make_gcc_workaround.hpp, строка 298 · function

```
BOOST_FORCEINLINE result_type make::impl::operator ()(typename impl::expr_param e,typename impl::state_param s,typename impl::data_param d) const
```

AST с фрагментами · строки 298–307

```
304 Возвращает proto::basic_expr<Tag, Args, Arity>::make( detail::as_lvalue( typename when<_, A0>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A1>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A2>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A3>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A4>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A5>::template impl<Expr, State, Data>()(e, s, d) ) )
```

<a id="sym-1733927"></a>

## make::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/make_gcc_workaround.hpp, строка 320 · function

```
BOOST_FORCEINLINE result_type make::impl::operator ()(typename impl::expr_param e,typename impl::state_param s,typename impl::data_param d) const
```

AST с фрагментами · строки 320–329

```
326 Возвращает proto::expr<Tag, Args, Arity>::make( detail::as_lvalue( typename when<_, A0>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A1>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A2>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A3>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A4>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A5>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A6>::template impl<Expr, State, Data>()(e, s, d) ) )
```

<a id="sym-1733928"></a>

## make::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/make_gcc_workaround.hpp, строка 341 · function

```
BOOST_FORCEINLINE result_type make::impl::operator ()(typename impl::expr_param e,typename impl::state_param s,typename impl::data_param d) const
```

AST с фрагментами · строки 341–350

```
347 Возвращает proto::basic_expr<Tag, Args, Arity>::make( detail::as_lvalue( typename when<_, A0>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A1>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A2>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A3>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A4>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A5>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A6>::template impl<Expr, State, Data>()(e, s, d) ) )
```

<a id="sym-1733929"></a>

## make::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/make_gcc_workaround.hpp, строка 363 · function

```
BOOST_FORCEINLINE result_type make::impl::operator ()(typename impl::expr_param e,typename impl::state_param s,typename impl::data_param d) const
```

AST с фрагментами · строки 363–372

```
369 Возвращает proto::expr<Tag, Args, Arity>::make( detail::as_lvalue( typename when<_, A0>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A1>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A2>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A3>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A4>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A5>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A6>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A7>::template impl<Expr, State, Data>()(e, s, d) ) )
```

<a id="sym-1733930"></a>

## make::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/make_gcc_workaround.hpp, строка 384 · function

```
BOOST_FORCEINLINE result_type make::impl::operator ()(typename impl::expr_param e,typename impl::state_param s,typename impl::data_param d) const
```

AST с фрагментами · строки 384–393

```
390 Возвращает proto::basic_expr<Tag, Args, Arity>::make( detail::as_lvalue( typename when<_, A0>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A1>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A2>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A3>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A4>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A5>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A6>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A7>::template impl<Expr, State, Data>()(e, s, d) ) )
```

<a id="sym-1733931"></a>

## make::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/make_gcc_workaround.hpp, строка 406 · function

```
BOOST_FORCEINLINE result_type make::impl::operator ()(typename impl::expr_param e,typename impl::state_param s,typename impl::data_param d) const
```

AST с фрагментами · строки 406–415

```
412 Возвращает proto::expr<Tag, Args, Arity>::make( detail::as_lvalue( typename when<_, A0>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A1>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A2>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A3>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A4>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A5>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A6>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A7>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A8>::template impl<Expr, State, Data>()(e, s, d) ) )
```

<a id="sym-1733932"></a>

## make::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/make_gcc_workaround.hpp, строка 427 · function

```
BOOST_FORCEINLINE result_type make::impl::operator ()(typename impl::expr_param e,typename impl::state_param s,typename impl::data_param d) const
```

AST с фрагментами · строки 427–436

```
433 Возвращает proto::basic_expr<Tag, Args, Arity>::make( detail::as_lvalue( typename when<_, A0>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A1>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A2>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A3>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A4>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A5>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A6>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A7>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A8>::template impl<Expr, State, Data>()(e, s, d) ) )
```

<a id="sym-1733933"></a>

## make::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/make_gcc_workaround.hpp, строка 449 · function

```
BOOST_FORCEINLINE result_type make::impl::operator ()(typename impl::expr_param e,typename impl::state_param s,typename impl::data_param d) const
```

AST с фрагментами · строки 449–458

```
455 Возвращает proto::expr<Tag, Args, Arity>::make( detail::as_lvalue( typename when<_, A0>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A1>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A2>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A3>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A4>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A5>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A6>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A7>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A8>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A9>::template impl<Expr, State, Data>()(e, s, d) ) )
```

<a id="sym-1733934"></a>

## make::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/make_gcc_workaround.hpp, строка 470 · function

```
BOOST_FORCEINLINE result_type make::impl::operator ()(typename impl::expr_param e,typename impl::state_param s,typename impl::data_param d) const
```

AST с фрагментами · строки 470–479

```
476 Возвращает proto::basic_expr<Tag, Args, Arity>::make( detail::as_lvalue( typename when<_, A0>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A1>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A2>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A3>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A4>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A5>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A6>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A7>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A8>::template impl<Expr, State, Data>()(e, s, d) ) , detail::as_lvalue( typename when<_, A9>::template impl<Expr, State, Data>()(e, s, d) ) )
```

<a id="sym-1733935"></a>

## pass_through_impl::BOOST_PROTO_RETURN_TYPE_STRICT_LOOSE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/pass_through_impl.hpp, строка 34 · function

```
BOOST_FORCEINLINE pass_through_impl::BOOST_PROTO_RETURN_TYPE_STRICT_LOOSE(result_type,result_type const)
```

AST с фрагментами · строки 34–49

```
41 Объявляет — expr_type const that = { typename Grammar::proto_child0::template impl< typename result_of::child_c<Expr, 0>::type , State , Data >()( e.proto_base().child0, s, d ) };
47 Вызывает detail::ignore_unused(&that)
48 Возвращает proto_generator()(that)
```

<a id="sym-1733936"></a>

## pass_through_impl::BOOST_PROTO_RETURN_TYPE_STRICT_LOOSE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/pass_through_impl.hpp, строка 75 · function

```
BOOST_FORCEINLINE pass_through_impl::BOOST_PROTO_RETURN_TYPE_STRICT_LOOSE(result_type,result_type const)
```

AST с фрагментами · строки 75–90

```
82 Объявляет — expr_type const that = { typename Grammar::proto_child0::template impl< typename result_of::child_c<Expr, 0>::type , State , Data >()( e.proto_base().child0, s, d ) , typename Grammar::proto_child1::template impl< typename result_of::child_c<Expr, 1>::type , State , Data >()( e.proto_base().child1, s, d ) };
88 Вызывает detail::ignore_unused(&that)
89 Возвращает proto_generator()(that)
```

<a id="sym-1733937"></a>

## pass_through_impl::BOOST_PROTO_RETURN_TYPE_STRICT_LOOSE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/pass_through_impl.hpp, строка 116 · function

```
BOOST_FORCEINLINE pass_through_impl::BOOST_PROTO_RETURN_TYPE_STRICT_LOOSE(result_type,result_type const)
```

AST с фрагментами · строки 116–131

```
123 Объявляет — expr_type const that = { typename Grammar::proto_child0::template impl< typename result_of::child_c<Expr, 0>::type , State , Data >()( e.proto_base().child0, s, d ) , typename Grammar::proto_child1::template impl< typename result_of::child_c<Expr, 1>::type , State , Data >()( e.proto_base().child1, s, d ) , typename Grammar::proto_child2::template impl< typename result_of::child_c<Expr, 2>::type , State , Data >()( e.proto_base().child2, s, d ) };
129 Вызывает detail::ignore_unused(&that)
130 Возвращает proto_generator()(that)
```

<a id="sym-1733938"></a>

## pass_through_impl::BOOST_PROTO_RETURN_TYPE_STRICT_LOOSE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/pass_through_impl.hpp, строка 157 · function

```
BOOST_FORCEINLINE pass_through_impl::BOOST_PROTO_RETURN_TYPE_STRICT_LOOSE(result_type,result_type const)
```

AST с фрагментами · строки 157–172

```
164 Объявляет — expr_type const that = { typename Grammar::proto_child0::template impl< typename result_of::child_c<Expr, 0>::type , State , Data >()( e.proto_base().child0, s, d ) , typename Grammar::proto_child1::template impl< typename result_of::child_c<Expr, 1>::type , State , Data >()( e.proto_base().child1, s, d ) , typename Grammar::proto_child2::template impl< typename result_of::child_c<Expr, 2>::type , State , Data >()( e.proto_base().child2, s, d ) , typename Grammar::proto_child3::template impl< typename result_of::child_c<Expr, 3>::type , State , Data >()( e.proto_base().child3, s, d ) };
170 Вызывает detail::ignore_unused(&that)
171 Возвращает proto_generator()(that)
```

<a id="sym-1733939"></a>

## pass_through_impl::BOOST_PROTO_RETURN_TYPE_STRICT_LOOSE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/pass_through_impl.hpp, строка 198 · function

```
BOOST_FORCEINLINE pass_through_impl::BOOST_PROTO_RETURN_TYPE_STRICT_LOOSE(result_type,result_type const)
```

AST с фрагментами · строки 198–213

```
205 Объявляет — expr_type const that = { typename Grammar::proto_child0::template impl< typename result_of::child_c<Expr, 0>::type , State , Data >()( e.proto_base().child0, s, d ) , typename Grammar::proto_child1::template impl< typename result_of::child_c<Expr, 1>::type , State , Data >()( e.proto_base().child1, s, d ) , typename Grammar::proto_child2::template impl< typename result_of::child_c<Expr, 2>::type , State , Data >()( e.proto_base().child2, s, d ) , typename Grammar::proto_child3::template impl< typename result_of::child_c<Expr, 3>::type , State , Data >()( e.proto_base().child3, s, d ) , typename Grammar::proto_child4::template impl< typename result_of::child_c<Expr, 4>::type , State , Data >()( e.proto_base().child4, s, d ) };
211 Вызывает detail::ignore_unused(&that)
212 Возвращает proto_generator()(that)
```

<a id="sym-1733940"></a>

## pass_through_impl::BOOST_PROTO_RETURN_TYPE_STRICT_LOOSE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/pass_through_impl.hpp, строка 239 · function

```
BOOST_FORCEINLINE pass_through_impl::BOOST_PROTO_RETURN_TYPE_STRICT_LOOSE(result_type,result_type const)
```

AST с фрагментами · строки 239–254

```
246 Объявляет — expr_type const that = { typename Grammar::proto_child0::template impl< typename result_of::child_c<Expr, 0>::type , State , Data >()( e.proto_base().child0, s, d ) , typename Grammar::proto_child1::template impl< typename result_of::child_c<Expr, 1>::type , State , Data >()( e.proto_base().child1, s, d ) , typename Grammar::proto_child2::template impl< typename result_of::child_c<Expr, 2>::type , State , Data >()( e.proto_base().child2, s, d ) , typename Grammar::proto_child3::template impl< typename result_of::child_c<Expr, 3>::type , State , Data >()( e.proto_base().child3, s, d ) , typename Grammar::proto_child4::template impl< typename result_of::child_c<Expr, 4>::type , State , Data >()( e.proto_base().child4, s, d ) , typename Grammar::proto_child5::template impl< typename result_of::child_c<Expr, 5>::type , State , Data >()( e.proto_base().child5, s, d ) };
252 Вызывает detail::ignore_unused(&that)
253 Возвращает proto_generator()(that)
```

<a id="sym-1733941"></a>

## pass_through_impl::BOOST_PROTO_RETURN_TYPE_STRICT_LOOSE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/pass_through_impl.hpp, строка 280 · function

```
BOOST_FORCEINLINE pass_through_impl::BOOST_PROTO_RETURN_TYPE_STRICT_LOOSE(result_type,result_type const)
```

AST с фрагментами · строки 280–295

```
287 Объявляет — expr_type const that = { typename Grammar::proto_child0::template impl< typename result_of::child_c<Expr, 0>::type , State , Data >()( e.proto_base().child0, s, d ) , typename Grammar::proto_child1::template impl< typename result_of::child_c<Expr, 1>::type , State , Data >()( e.proto_base().child1, s, d ) , typename Grammar::proto_child2::template impl< typename result_of::child_c<Expr, 2>::type , State , Data >()( e.proto_base().child2, s, d ) , typename Grammar::proto_child3::template impl< typename result_of::child_c<Expr, 3>::type , State , Data >()( e.proto_base().child3, s, d ) , typename Grammar::proto_child4::template impl< typename result_of::child_c<Expr, 4>::type , State , Data >()( e.proto_base().child4, s, d ) , typename Grammar::proto_child5::template impl< typename result_of::child_c<Expr, 5>::type , State , Data >()( e.proto_base().child5, s, d ) , typename Grammar::proto_child6::template impl< typename result_of::child_c<Expr, 6>::type , State , Data >()( e.proto_base().child6, s, d ) };
293 Вызывает detail::ignore_unused(&that)
294 Возвращает proto_generator()(that)
```

<a id="sym-1733942"></a>

## pass_through_impl::BOOST_PROTO_RETURN_TYPE_STRICT_LOOSE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/pass_through_impl.hpp, строка 321 · function

```
BOOST_FORCEINLINE pass_through_impl::BOOST_PROTO_RETURN_TYPE_STRICT_LOOSE(result_type,result_type const)
```

AST с фрагментами · строки 321–336

```
328 Объявляет — expr_type const that = { typename Grammar::proto_child0::template impl< typename result_of::child_c<Expr, 0>::type , State , Data >()( e.proto_base().child0, s, d ) , typename Grammar::proto_child1::template impl< typename result_of::child_c<Expr, 1>::type , State , Data >()( e.proto_base().child1, s, d ) , typename Grammar::proto_child2::template impl< typename result_of::child_c<Expr, 2>::type , State , Data >()( e.proto_base().child2, s, d ) , typename Grammar::proto_child3::template impl< typename result_of::child_c<Expr, 3>::type , State , Data >()( e.proto_base().child3, s, d ) , typename Grammar::proto_child4::template impl< typename result_of::child_c<Expr, 4>::type , State , Data >()( e.proto_base().child4, s, d ) , typename Grammar::proto_child5::template impl< typename result_of::child_c<Expr, 5>::type , State , Data >()( e.proto_base().child5, s, d ) , typename Grammar::proto_child6::template impl< typename result_of::child_c<Expr, 6>::type , State , Data >()( e.proto_base().child6, s, d ) , typename Grammar::proto_child7::template impl< typename result_of::child_c<Expr, 7>::type , State , Data >()( e.proto_base().child7, s, d ) };
334 Вызывает detail::ignore_unused(&that)
335 Возвращает proto_generator()(that)
```

<a id="sym-1733943"></a>

## pass_through_impl::BOOST_PROTO_RETURN_TYPE_STRICT_LOOSE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/pass_through_impl.hpp, строка 362 · function

```
BOOST_FORCEINLINE pass_through_impl::BOOST_PROTO_RETURN_TYPE_STRICT_LOOSE(result_type,result_type const)
```

AST с фрагментами · строки 362–377

```
369 Объявляет — expr_type const that = { typename Grammar::proto_child0::template impl< typename result_of::child_c<Expr, 0>::type , State , Data >()( e.proto_base().child0, s, d ) , typename Grammar::proto_child1::template impl< typename result_of::child_c<Expr, 1>::type , State , Data >()( e.proto_base().child1, s, d ) , typename Grammar::proto_child2::template impl< typename result_of::child_c<Expr, 2>::type , State , Data >()( e.proto_base().child2, s, d ) , typename Grammar::proto_child3::template impl< typename result_of::child_c<Expr, 3>::type , State , Data >()( e.proto_base().child3, s, d ) , typename Grammar::proto_child4::template impl< typename result_of::child_c<Expr, 4>::type , State , Data >()( e.proto_base().child4, s, d ) , typename Grammar::proto_child5::template impl< typename result_of::child_c<Expr, 5>::type , State , Data >()( e.proto_base().child5, s, d ) , typename Grammar::proto_child6::template impl< typename result_of::child_c<Expr, 6>::type , State , Data >()( e.proto_base().child6, s, d ) , typename Grammar::proto_child7::template impl< typename result_of::child_c<Expr, 7>::type , State , Data >()( e.proto_base().child7, s, d ) , typename Grammar::proto_child8::template impl< typename result_of::child_c<Expr, 8>::type , State , Data >()( e.proto_base().child8, s, d ) };
375 Вызывает detail::ignore_unused(&that)
376 Возвращает proto_generator()(that)
```

<a id="sym-1733944"></a>

## pass_through_impl::BOOST_PROTO_RETURN_TYPE_STRICT_LOOSE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/detail/preprocessed/pass_through_impl.hpp, строка 403 · function

```
BOOST_FORCEINLINE pass_through_impl::BOOST_PROTO_RETURN_TYPE_STRICT_LOOSE(result_type,result_type const)
```

AST с фрагментами · строки 403–418

```
410 Объявляет — expr_type const that = { typename Grammar::proto_child0::template impl< typename result_of::child_c<Expr, 0>::type , State , Data >()( e.proto_base().child0, s, d ) , typename Grammar::proto_child1::template impl< typename result_of::child_c<Expr, 1>::type , State , Data >()( e.proto_base().child1, s, d ) , typename Grammar::proto_child2::template impl< typename result_of::child_c<Expr, 2>::type , State , Data >()( e.proto_base().child2, s, d ) , typename Grammar::proto_child3::template impl< typename result_of::child_c<Expr, 3>::type , State , Data >()( e.proto_base().child3, s, d ) , typename Grammar::proto_child4::template impl< typename result_of::child_c<Expr, 4>::type , State , Data >()( e.proto_base().child4, s, d ) , typename Grammar::proto_child5::template impl< typename result_of::child_c<Expr, 5>::type , State , Data >()( e.proto_base().child5, s, d ) , typename Grammar::proto_child6::template impl< typename result_of::child_c<Expr, 6>::type , State , Data >()( e.proto_base().child6, s, d ) , typename Grammar::proto_child7::template impl< typename result_of::child_c<Expr, 7>::type , State , Data >()( e.proto_base().child7, s, d ) , typename Grammar::proto_child8::template impl< typename result_of::child_c<Expr, 8>::type , State , Data >()( e.proto_base().child8, s, d ) , typename Grammar::proto_child9::template impl< typename result_of::child_c<Expr, 9>::type , State , Data >()( e.proto_base().child9, s, d ) };
416 Вызывает detail::ignore_unused(&that)
417 Возвращает proto_generator()(that)
```

<a id="sym-1733945"></a>

## boost::proto::envns_::env::env

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/env.hpp, строка 110 · function

```
boost::proto::envns_::env::env(const_reference value,Base const & base=Base ())
```

AST · строки 110–113

```
111 Инициализирует — : Base(base) , value_(value)
113 Пустое тело функции.
```

<a id="sym-1733946"></a>

## boost::proto::envns_::env::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/env.hpp, строка 149 · function

```
const_reference boost::proto::envns_::env::operator [](Key) const
```

AST · строки 149–152

```
151 Возвращает this->value_
```

<a id="sym-1733947"></a>

## boost::proto::envns_::env::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/env.hpp, строка 157 · function

```
const_reference boost::proto::envns_::env::at(Key,T const &) const
```

AST · строки 157–160

```
159 Возвращает this->value_
```

<a id="sym-1733948"></a>

## boost::proto::envns_::BOOST_PROTO_DEFINE_ENV_VAR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/env.hpp, строка 164 · prototype

```
boost::proto::envns_::BOOST_PROTO_DEFINE_ENV_VAR(data_type,data)
```

[Одноимённые определения макроса](macros.md#macro-124)

Комментарий исходника

```
define proto::data_type type and proto::data global
```

<a id="sym-1733949"></a>

## boost::proto::functional::as_env::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/env.hpp, строка 184 · function

```
result_type const boost::proto::functional::as_env::impl::operator ()(detail::arg<T> t) const
```

AST · строки 184–187

```
186 Возвращает result_type(t())
```

<a id="sym-1733950"></a>

## boost::proto::functional::as_env::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/env.hpp, строка 196 · function

```
add_const<T>::type boost::proto::functional::as_env::impl::operator ()(detail::arg<T> t) const
```

Возвращает результат t без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–199

```
198 Возвращает t()
```

<a id="sym-1733951"></a>

## boost::proto::functional::as_env::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/env.hpp, строка 213 · function

```
impl<typename detail::normalize_arg<T &>::type>::result_type const boost::proto::functional::as_env::operator ()(T & t BOOST_PROTO_DISABLE_IF_IS_CONST (T)) const
```

AST · строки 213–218

```
215 Возвращает impl<typename detail::normalize_arg<T &>::type>()( static_cast<typename detail::normalize_arg<T &>::reference>(t) )
```

<a id="sym-1733952"></a>

## boost::proto::functional::as_env::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/env.hpp, строка 222 · function

```
impl<typename detail::normalize_arg<T const &>::type>::result_type const boost::proto::functional::as_env::operator ()(T const & t) const
```

AST · строки 222–227

```
224 Возвращает impl<typename detail::normalize_arg<T const &>::type>()( static_cast<typename detail::normalize_arg<T const &>::reference>(t) )
```

<a id="sym-1733953"></a>

## boost::proto::functional::has_env_var::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/env.hpp, строка 250 · function

```
result_type boost::proto::functional::has_env_var::impl::operator ()(detail::arg<Env>) const
```

Возвращает результат result_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–253

```
252 Возвращает result_type()
```

<a id="sym-1733954"></a>

## boost::proto::functional::has_env_var::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/env.hpp, строка 261 · function

```
result_type boost::proto::functional::has_env_var::impl::operator ()(detail::arg<Env>) const
```

Возвращает результат result_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–264

```
263 Возвращает result_type()
```

<a id="sym-1733955"></a>

## boost::proto::functional::has_env_var::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/env.hpp, строка 286 · function

```
result_type boost::proto::functional::has_env_var::impl::operator ()(detail::arg<Env>) const
```

Возвращает результат result_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 286–289

```
288 Возвращает result_type()
```

<a id="sym-1733956"></a>

## boost::proto::functional::has_env_var::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/env.hpp, строка 297 · function

```
result_type boost::proto::functional::has_env_var::impl::operator ()(detail::arg<Env>) const
```

Возвращает результат result_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 297–300

```
299 Возвращает result_type()
```

<a id="sym-1733957"></a>

## boost::proto::functional::env_var::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/env.hpp, строка 319 · function

```
result_type boost::proto::functional::env_var::impl::operator ()(detail::arg<Env> e) const
```

AST · строки 319–322

```
321 Возвращает e()[Key()]
```

<a id="sym-1733958"></a>

## boost::proto::functional::env_var::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/env.hpp, строка 337 · function

```
result_type boost::proto::functional::env_var::impl::operator ()(detail::arg<Env> e) const
```

Возвращает результат e без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 337–340

```
339 Возвращает e()
```

<a id="sym-1733959"></a>

## boost::proto::functional::env_var::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/env.hpp, строка 350 · function

```
result_type boost::proto::functional::env_var::impl::operator ()(detail::arg<Env> e) const
```

AST · строки 350–353

```
352 Возвращает e()[proto::data]
```

<a id="sym-1733960"></a>

## boost::proto::as_env

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/env.hpp, строка 379 · function

```
proto::result_of::as_env<T &>::type const boost::proto::as_env(T & t BOOST_PROTO_DISABLE_IF_IS_CONST (T))
```

Границы Ctags · строки 379–382

```
381 Возвращает proto::functional::as_env()(t)
```

<a id="sym-1733961"></a>

## boost::proto::as_env

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/env.hpp, строка 385 · function

```
proto::result_of::as_env<T const &>::type const boost::proto::as_env(T const & t)
```

AST · строки 385–388

```
387 Возвращает proto::functional::as_env()(t)
```

<a id="sym-1733962"></a>

## boost::proto::has_env_var

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/env.hpp, строка 393 · function

```
proto::result_of::has_env_var<Env &,Key>::type boost::proto::has_env_var(Env & e BOOST_PROTO_DISABLE_IF_IS_CONST (Env))
```

Границы Ctags · строки 393–396

```
395 Возвращает functional::has_env_var<Key>()(e)
```

<a id="sym-1733963"></a>

## boost::proto::has_env_var

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/env.hpp, строка 399 · function

```
proto::result_of::has_env_var<Env const &,Key>::type boost::proto::has_env_var(Env const & e)
```

AST · строки 399–402

```
401 Возвращает functional::has_env_var<Key>()(e)
```

<a id="sym-1733964"></a>

## boost::proto::env_var

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/env.hpp, строка 407 · function

```
proto::result_of::env_var<Env &,Key>::type boost::proto::env_var(Env & e BOOST_PROTO_DISABLE_IF_IS_CONST (Env))
```

Границы Ctags · строки 407–410

```
409 Возвращает functional::env_var<Key>()(e)
```

<a id="sym-1733965"></a>

## boost::proto::env_var

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/env.hpp, строка 413 · function

```
proto::result_of::env_var<Env const &,Key>::type boost::proto::env_var(Env const & e)
```

AST · строки 413–416

```
415 Возвращает functional::env_var<Key>()(e)
```

<a id="sym-1733966"></a>

## boost::proto::envns_::operator ,

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/env.hpp, строка 426 · function

```
disable_if_c<is_const<T>::value,env<T1,V1,BOOST_PROTO_UNCVREF (typename result_of::as_env<T &>::type)>>::type const boost::proto::envns_::operator ,(T & t,env<T1,V1> const & head)
```

AST · строки 426–432

```
428 Возвращает env<T1, V1, BOOST_PROTO_UNCVREF(typename result_of::as_env<T &>::type)>( head[T1()] , proto::as_env(t) )
```

<a id="sym-1733967"></a>

## boost::proto::envns_::operator ,

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/env.hpp, строка 436 · function

```
env<T1,V1,BOOST_PROTO_UNCVREF (typename result_of::as_env<T const &>::type)> const boost::proto::envns_::operator ,(T const & t,env<T1,V1> const & head)
```

AST · строки 436–442

```
438 Возвращает env<T1, V1, BOOST_PROTO_UNCVREF(typename result_of::as_env<T const &>::type)>( head[T1()] , proto::as_env(t) )
```

<a id="sym-1733968"></a>

## boost::proto::_env_var::impl::BOOST_PROTO_RETURN_TYPE_STRICT_LOOSE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/env.hpp, строка 458 · function

```
boost::proto::_env_var::impl::BOOST_PROTO_RETURN_TYPE_STRICT_LOOSE(result_type,typename impl::data::template lookup<Key>::const_reference)
```

AST · строки 458–466

```
465 Возвращает d[Key()]
```

<a id="sym-1733969"></a>

## boost::proto::_env::impl::BOOST_PROTO_RETURN_TYPE_STRICT_LOOSE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/env.hpp, строка 479 · function

```
boost::proto::_env::impl::BOOST_PROTO_RETURN_TYPE_STRICT_LOOSE(result_type,typename impl::data_param)
```

AST · строки 479–487

```
486 Возвращает d
```

<a id="sym-1733970"></a>

## boost::proto::detail::as_callable::as_callable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/fold.hpp, строка 31 · function

```
boost::proto::detail::as_callable::as_callable(Data d)
```

AST · строки 31–33

```
32 Инициализирует — : d_(d)
33 Пустое тело функции.
```

<a id="sym-1733971"></a>

## boost::proto::detail::as_callable::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/fold.hpp, строка 48 · function

```
when<_,Transform>::impl::result_type boost::proto::detail::as_callable::operator ()(State const & s,Expr & e) const
```

AST с фрагментами · строки 48–51

```
50 Возвращает typename when<_, Transform>::template impl<Expr &, State const &, Data>()(e, s, this->d_)
```

<a id="sym-1733972"></a>

## boost::proto::fold::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/fold.hpp, строка 127 · function

```
result_type boost::proto::fold::impl::operator ()(typename impl::expr_param e,typename impl::state_param s,typename impl::data_param d) const
```

AST с фрагментами · строки 127–140

```
133 Объявляет — typename when<_, Sequence>::template impl<Expr, State, Data> seq;
134 Объявляет — detail::as_callable<Fun, Data> f(d);
135 Возвращает fusion::fold( seq(e, s, d) , typename when<_, State0>::template impl<Expr, State, Data>()(e, s, d) , f )
```

<a id="sym-1733973"></a>

## boost::proto::reverse_fold::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/fold.hpp, строка 189 · function

```
result_type boost::proto::reverse_fold::impl::operator ()(typename impl::expr_param e,typename impl::state_param s,typename impl::data_param d) const
```

AST с фрагментами · строки 189–202

```
195 Объявляет — typename when<_, Sequence>::template impl<Expr, State, Data> seq;
196 Объявляет — detail::as_callable<Fun, Data> f(d);
197 Возвращает fusion::reverse_fold( seq(e, s, d) , typename when<_, State0>::template impl<Expr, State, Data>()(e, s, d) , f )
```

<a id="sym-1733974"></a>

## boost::proto::envns_::empty_env::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/impl.hpp, строка 48 · function

```
key_not_found boost::proto::envns_::empty_env::operator [](detail::any) const
```

Возвращает результат key_not_found без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает key_not_found()
```

<a id="sym-1733975"></a>

## boost::proto::envns_::empty_env::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/impl.hpp, строка 54 · function

```
T const & boost::proto::envns_::empty_env::at(detail::any,T const & t) const
```

Границы Ctags · строки 54–57

```
56 Возвращает t
```

<a id="sym-1733976"></a>

## boost::proto::integral_c::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/integral_c.hpp, строка 31 · function

```
T boost::proto::integral_c::impl::operator ()(typename impl::expr_param,typename impl::state_param,typename impl::data_param) const
```

AST · строки 31–38

```
37 Возвращает I
```

<a id="sym-1733977"></a>

## boost::proto::detail::construct_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/make.hpp, строка 127 · function

```
BOOST_FORCEINLINE Type boost::proto::detail::construct_::operator ()() const
```

Возвращает результат Type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–130

```
129 Возвращает Type()
```

<a id="sym-1733978"></a>

## boost::proto::detail::construct_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/make.hpp, строка 142 · function

```
BOOST_FORCEINLINE Type boost::proto::detail::construct_::operator ()() const
```

Возвращает результат Type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–145

```
144 Возвращает Type()
```

<a id="sym-1733979"></a>

## boost::proto::make::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/make.hpp, строка 243 · function

```
BOOST_FORCEINLINE result_type boost::proto::make::impl::operator ()(typename impl::expr_param,typename impl::state_param,typename impl::data_param) const
```

Возвращает результат result_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 243–250

```
249 Возвращает result_type()
```

<a id="sym-1733980"></a>

## boost::proto::detail::pass_through_impl::BOOST_PROTO_RETURN_TYPE_STRICT_LOOSE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/pass_through.hpp, строка 59 · function

```
BOOST_FORCEINLINE boost::proto::detail::pass_through_impl::BOOST_PROTO_RETURN_TYPE_STRICT_LOOSE(result_type,typename pass_through_impl::expr_param)
```

Границы Ctags · строки 59–67

```
66 Возвращает e
```

<a id="sym-1733981"></a>

## boost::proto::detail::when_impl::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/when.hpp, строка 72 · function

```
BOOST_FORCEINLINE result_type boost::proto::detail::when_impl::impl::operator ()(typename impl::expr_param e,typename impl::state_param s,typename impl::data_param d) const
```

AST с фрагментами · строки 72–79

```
78 Возвращает typename which::template impl<Expr, State, Data>()(e, s, d)
```

<a id="sym-1733982"></a>

## boost::proto::envns_::BOOST_PROTO_DEFINE_ENV_VAR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/proto/transform/when.hpp, строка 163 · prototype

```
boost::proto::envns_::BOOST_PROTO_DEFINE_ENV_VAR(transforms_type,transforms)
```

[Одноимённые определения макроса](macros.md#macro-124)

Комментарий исходника

```
Define the transforms global
```

<a id="sym-1733983"></a>

## boost::new_clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/clone_allocator.hpp, строка 26 · function

```
T * boost::new_clone(const T & r)
```

AST · строки 26–38

```
34 Объявляет — T* res = new T( r );
35 Вызывает BOOST_ASSERT( typeid(r) == typeid(*res) && "Default new_clone() sliced object!" )
37 Возвращает res
```

<a id="sym-1733984"></a>

## boost::delete_clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/clone_allocator.hpp, строка 43 · function

```
void boost::delete_clone(const T * r)
```

Передаёт управление checked_delete с аргументами  r . Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает checked_delete( r )
```

<a id="sym-1733985"></a>

## boost::heap_clone_allocator::allocate_clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/clone_allocator.hpp, строка 55 · function

```
U * boost::heap_clone_allocator::allocate_clone(const U & r)
```

Возвращает результат new_clone с аргументами  r . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает new_clone( r )
```

<a id="sym-1733986"></a>

## boost::heap_clone_allocator::deallocate_clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/clone_allocator.hpp, строка 61 · function

```
void boost::heap_clone_allocator::deallocate_clone(const U * r)
```

Передаёт управление delete_clone с аргументами  r . Сам вызов записан как отдельная инструкция.

AST · строки 61–64

```
63 Вызывает delete_clone( r )
```

<a id="sym-1733987"></a>

## boost::view_clone_allocator::allocate_clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/clone_allocator.hpp, строка 73 · function

```
U * boost::view_clone_allocator::allocate_clone(const U & r)
```

AST · строки 73–76

```
75 Возвращает const_cast<U*>(&r)
```

<a id="sym-1733988"></a>

## boost::view_clone_allocator::deallocate_clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/clone_allocator.hpp, строка 79 · function

```
void boost::view_clone_allocator::deallocate_clone(const U *)
```

AST · строки 79–82

```
80 Пустое тело функции.
```

<a id="sym-1733989"></a>

## boost::ptr_container_detail::associative_ptr_container::associative_ptr_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/associative_ptr_container.hpp, строка 76 · function

```
boost::ptr_container_detail::associative_ptr_container::associative_ptr_container()
```

AST · строки 76–77

```
77 Пустое тело функции.
```

<a id="sym-1733990"></a>

## boost::ptr_container_detail::associative_ptr_container::associative_ptr_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/associative_ptr_container.hpp, строка 80 · function

```
boost::ptr_container_detail::associative_ptr_container::associative_ptr_container(SizeType n,unordered_associative_container_tag tag)
```

AST · строки 80–82

```
81 Инициализирует — : base_type( n, tag )
82 Пустое тело функции.
```

<a id="sym-1733991"></a>

## boost::ptr_container_detail::associative_ptr_container::associative_ptr_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/associative_ptr_container.hpp, строка 85 · function

```
boost::ptr_container_detail::associative_ptr_container::associative_ptr_container(const Compare & comp,const Allocator & a)
```

AST · строки 85–88

```
87 Инициализирует — : base_type( comp, a, container_type() )
88 Пустое тело функции.
```

<a id="sym-1733992"></a>

## boost::ptr_container_detail::associative_ptr_container::associative_ptr_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/associative_ptr_container.hpp, строка 91 · function

```
boost::ptr_container_detail::associative_ptr_container::associative_ptr_container(const Hash & hash,const Pred & pred,const Allocator & a)
```

AST · строки 91–95

```
94 Инициализирует — : base_type( hash, pred, a )
95 Пустое тело функции.
```

<a id="sym-1733993"></a>

## boost::ptr_container_detail::associative_ptr_container::associative_ptr_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/associative_ptr_container.hpp, строка 98 · function

```
boost::ptr_container_detail::associative_ptr_container::associative_ptr_container(InputIterator first,InputIterator last,const Compare & comp,const Allocator & a)
```

AST · строки 98–102

```
101 Инициализирует — : base_type( first, last, comp, a, container_type() )
102 Пустое тело функции.
```

<a id="sym-1733994"></a>

## boost::ptr_container_detail::associative_ptr_container::associative_ptr_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/associative_ptr_container.hpp, строка 105 · function

```
boost::ptr_container_detail::associative_ptr_container::associative_ptr_container(InputIterator first,InputIterator last,const Hash & hash,const Pred & pred,const Allocator & a)
```

AST · строки 105–110

```
109 Инициализирует — : base_type( first, last, hash, pred, a )
110 Пустое тело функции.
```

<a id="sym-1733995"></a>

## boost::ptr_container_detail::associative_ptr_container::associative_ptr_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/associative_ptr_container.hpp, строка 114 · function

```
boost::ptr_container_detail::associative_ptr_container::associative_ptr_container(std::auto_ptr<PtrContainer> r)
```

AST · строки 114–116

```
115 Инициализирует — : base_type( r )
116 Пустое тело функции.
```

<a id="sym-1733996"></a>

## boost::ptr_container_detail::associative_ptr_container::associative_ptr_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/associative_ptr_container.hpp, строка 120 · function

```
boost::ptr_container_detail::associative_ptr_container::associative_ptr_container(std::unique_ptr<PtrContainer> r)
```

AST · строки 120–122

```
121 Инициализирует — : base_type( std::move( r ) )
122 Пустое тело функции.
```

<a id="sym-1733997"></a>

## boost::ptr_container_detail::associative_ptr_container::associative_ptr_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/associative_ptr_container.hpp, строка 125 · function

```
boost::ptr_container_detail::associative_ptr_container::associative_ptr_container(const associative_ptr_container & r)
```

AST · строки 125–127

```
126 Инициализирует — : base_type( r.begin(), r.end(), container_type() )
127 Пустое тело функции.
```

<a id="sym-1733998"></a>

## boost::ptr_container_detail::associative_ptr_container::associative_ptr_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/associative_ptr_container.hpp, строка 130 · function

```
boost::ptr_container_detail::associative_ptr_container::associative_ptr_container(const associative_ptr_container<C,V> & r)
```

AST · строки 130–132

```
131 Инициализирует — : base_type( r.begin(), r.end(), container_type() )
132 Пустое тело функции.
```

<a id="sym-1733999"></a>

## boost::ptr_container_detail::associative_ptr_container::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/associative_ptr_container.hpp, строка 136 · function

```
associative_ptr_container & boost::ptr_container_detail::associative_ptr_container::operator =(std::auto_ptr<PtrContainer> r)
```

Границы Ctags · строки 136–140

```
138 Вызывает base_type::operator=( r )
139 Возвращает *this
```

<a id="sym-1734000"></a>

## boost::ptr_container_detail::associative_ptr_container::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/ptr_container/detail/associative_ptr_container.hpp, строка 144 · function

```
associative_ptr_container & boost::ptr_container_detail::associative_ptr_container::operator =(std::unique_ptr<PtrContainer> r)
```

Границы Ctags · строки 144–148

```
146 Вызывает base_type::operator=( std::move( r ) )
147 Возвращает *this
```

