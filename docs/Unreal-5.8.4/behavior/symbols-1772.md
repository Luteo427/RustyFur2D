# Записи 1771001–1772000

[По модулям](README.md) · [Предыдущий том](symbols-1771.md) · [Следующий том](symbols-1773.md)

<a id="sym-1771001"></a>

## boost::yap::expression::left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/expression.hpp, строка 68 · function

```
decltype(auto) boost::yap::expression::left()
```

AST · строки 68–68

```
68 Возвращает ::boost::yap::left(*this)
```

<a id="sym-1771002"></a>

## boost::yap::expression::left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/expression.hpp, строка 72 · function

```
decltype(auto) boost::yap::expression::left() const
```

AST · строки 72–75

```
74 Возвращает ::boost::yap::left(*this)
```

<a id="sym-1771003"></a>

## boost::yap::expression::left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/expression.hpp, строка 77 · function

```
decltype(auto) boost::yap::expression::left()
```

AST · строки 77–80

```
79 Возвращает ::boost::yap::left(std::move(*this))
```

<a id="sym-1771004"></a>

## boost::yap::expression::right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/expression.hpp, строка 86 · function

```
decltype(auto) boost::yap::expression::right()
```

AST · строки 86–89

```
88 Возвращает ::boost::yap::right(*this)
```

<a id="sym-1771005"></a>

## boost::yap::expression::right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/expression.hpp, строка 93 · function

```
decltype(auto) boost::yap::expression::right() const
```

AST · строки 93–96

```
95 Возвращает ::boost::yap::right(*this)
```

<a id="sym-1771006"></a>

## boost::yap::expression::right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/expression.hpp, строка 98 · function

```
decltype(auto) boost::yap::expression::right()
```

AST · строки 98–101

```
100 Возвращает ::boost::yap::right(std::move(*this))
```

<a id="sym-1771007"></a>

## boost::yap::expression::expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/expression.hpp, строка 133 · function

```
boost::yap::expression::expression()
```

AST · строки 133–133

```
133 Пустое тело функции.
```

<a id="sym-1771008"></a>

## boost::yap::expression::expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/expression.hpp, строка 136 · function

```
boost::yap::expression::expression(T && t)
```

AST · строки 136–136

```
136 Инициализирует — : elements(static_cast<T &&>(t))
136 Пустое тело функции.
```

<a id="sym-1771009"></a>

## boost::yap::expression::expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/expression.hpp, строка 139 · function

```
boost::yap::expression::expression(hana::tuple<T> const & rhs)
```

AST · строки 139–139

```
139 Инициализирует — : elements(rhs)
139 Пустое тело функции.
```

<a id="sym-1771010"></a>

## boost::yap::expression::expression

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/expression.hpp, строка 142 · function

```
boost::yap::expression::expression(hana::tuple<T> && rhs)
```

AST · строки 142–143

```
142 Инициализирует — : elements(std::move(rhs))
143 Пустое тело функции.
```

<a id="sym-1771011"></a>

## boost::yap::expression::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/expression.hpp, строка 149 · function

```
decltype(auto) boost::yap::expression::value()
```

AST · строки 149–152

```
151 Возвращает ::boost::yap::value(*this)
```

<a id="sym-1771012"></a>

## boost::yap::expression::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/expression.hpp, строка 156 · function

```
decltype(auto) boost::yap::expression::value() const
```

AST · строки 156–159

```
158 Возвращает ::boost::yap::value(*this)
```

<a id="sym-1771013"></a>

## boost::yap::expression::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/expression.hpp, строка 161 · function

```
decltype(auto) boost::yap::expression::value()
```

AST · строки 161–164

```
163 Возвращает ::boost::yap::value(std::move(*this))
```

<a id="sym-1771014"></a>

## boost::yap::BOOST_YAP_USER_UNARY_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/expression.hpp, строка 176 · function

```
boost::yap::BOOST_YAP_USER_UNARY_OPERATOR(unary_plus,expression,expression)
```

Границы Ctags · строки 176–320

```
319 Возвращает make_expression<expression, Kind>(static_cast<T &&>(t)...)
```

<a id="sym-1771015"></a>

## boost::yap::make_terminal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/expression.hpp, строка 324 · function

```
auto boost::yap::make_terminal(T && t)
```

AST · строки 324–327

```
326 Возвращает make_terminal<expression>(static_cast<T &&>(t))
```

<a id="sym-1771016"></a>

## boost::yap::as_expr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/expression.hpp, строка 331 · function

```
decltype(auto) boost::yap::as_expr(T && t)
```

AST · строки 331–334

```
333 Возвращает as_expr<expression>(static_cast<T &&>(t))
```

<a id="sym-1771017"></a>

## boost::yap::op_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/print.hpp, строка 23 · function

```
char const * boost::yap::op_string(expr_kind kind)
```

AST · строки 23–80

```
25 Выбор ветви — switch (kind)
26   Ветка expr_kind::expr_ref
26     Возвращает "ref"
28   Ветка expr_kind::terminal
28     Возвращает "term"
30   Ветка expr_kind::unary_plus
30     Возвращает "+"
31   Ветка expr_kind::negate
31     Возвращает "-"
32   Ветка expr_kind::dereference
32     Возвращает "*"
33   Ветка expr_kind::complement
33     Возвращает "~"
34   Ветка expr_kind::address_of
34     Возвращает "&"
35   Ветка expr_kind::logical_not
35     Возвращает "!"
36   Ветка expr_kind::pre_inc
36     Возвращает "++"
37   Ветка expr_kind::pre_dec
37     Возвращает "--"
38   Ветка expr_kind::post_inc
38     Возвращает "++(int)"
39   Ветка expr_kind::post_dec
39     Возвращает "--(int)"
41   Ветка expr_kind::shift_left
41     Возвращает "<<"
42   Ветка expr_kind::shift_right
42     Возвращает ">>"
43   Ветка expr_kind::multiplies
43     Возвращает "*"
44   Ветка expr_kind::divides
44     Возвращает "/"
45   Ветка expr_kind::modulus
45     Возвращает "%"
46   Ветка expr_kind::plus
46     Возвращает "+"
47   Ветка expr_kind::minus
47     Возвращает "-"
48   Ветка expr_kind::less
48     Возвращает "<"
49   Ветка expr_kind::greater
49     Возвращает ">"
50   Ветка expr_kind::less_equal
50     Возвращает "<="
51   Ветка expr_kind::greater_equal
51     Возвращает ">="
52   Ветка expr_kind::equal_to
52     Возвращает "=="
53   Ветка expr_kind::not_equal_to
53     Возвращает "!="
54   Ветка expr_kind::logical_or
54     Возвращает "||"
55   Ветка expr_kind::logical_and
55     Возвращает "&&"
56   Ветка expr_kind::bitwise_and
56     Возвращает "&"
57   Ветка expr_kind::bitwise_or
57     Возвращает "|"
58   Ветка expr_kind::bitwise_xor
58     Возвращает "^"
59   Ветка expr_kind::comma
59     Возвращает ","
60   Ветка expr_kind::mem_ptr
60     Возвращает "->*"
61   Ветка expr_kind::assign
61     Возвращает "="
62   Ветка expr_kind::shift_left_assign
62     Возвращает "<<="
63   Ветка expr_kind::shift_right_assign
63     Возвращает ">>="
64   Ветка expr_kind::multiplies_assign
64     Возвращает "*="
65   Ветка expr_kind::divides_assign
65     Возвращает "/="
66   Ветка expr_kind::modulus_assign
66     Возвращает "%="
67   Ветка expr_kind::plus_assign
67     Возвращает "+="
68   Ветка expr_kind::minus_assign
68     Возвращает "-="
69   Ветка expr_kind::bitwise_and_assign
69     Возвращает "&="
70   Ветка expr_kind::bitwise_or_assign
70     Возвращает "|="
71   Ветка expr_kind::bitwise_xor_assign
71     Возвращает "^="
72   Ветка expr_kind::subscript
72     Возвращает "[]"
74   Ветка expr_kind::if_else
74     Возвращает "?:"
76   Ветка expr_kind::call
76     Возвращает "()"
78   Ветка default
78     Возвращает "** ERROR: UNKNOWN OPERATOR! **"
```

<a id="sym-1771018"></a>

## boost::yap::detail::print_kind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/print.hpp, строка 84 · function

```
std::ostream & boost::yap::detail::print_kind(std::ostream & os,expr_kind kind)
```

Границы Ctags · строки 84–87

```
86 Возвращает os << op_string(kind)
```

<a id="sym-1771019"></a>

## boost::yap::detail::printer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/print.hpp, строка 92 · function

```
std::ostream & boost::yap::detail::printer::operator ()(std::ostream & os,T const &)
```

Границы Ctags · строки 92–95

```
94 Возвращает os << "<<unprintable-value>>"
```

<a id="sym-1771020"></a>

## boost::yap::detail::printer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/print.hpp, строка 104 · function

```
std::ostream & boost::yap::detail::printer::operator ()(std::ostream & os,T const & x)
```

Границы Ctags · строки 104–107

```
106 Возвращает os << x
```

<a id="sym-1771021"></a>

## boost::yap::detail::print_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/print.hpp, строка 111 · function

```
std::ostream & boost::yap::detail::print_value(std::ostream & os,T const & x)
```

Границы Ctags · строки 111–114

```
113 Возвращает printer<T>{}(os, x)
```

<a id="sym-1771022"></a>

## boost::yap::detail::print_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/print.hpp, строка 117 · function

```
std::ostream & boost::yap::detail::print_value(std::ostream & os,hana::llong<I>)
```

Границы Ctags · строки 117–120

```
119 Возвращает os << I << "_p"
```

<a id="sym-1771023"></a>

## boost::yap::detail::print_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/print.hpp, строка 123 · function

```
std::ostream & boost::yap::detail::print_type(std::ostream & os,hana::tuple<T> const &)
```

Границы Ctags · строки 123–135

```
125 Операция — os << typeindex::type_id<T>().pretty_name()
126 Если (std::is_const<std::remove_reference_t<T>>::value)
127   Операция — os << " const"
128 Если (std::is_volatile<std::remove_reference_t<T>>::value)
129   Операция — os << " volatile"
130 Если (std::is_lvalue_reference<T>::value)
131   Операция — os << " &"
132 Если (std::is_rvalue_reference<T>::value)
133   Операция — os << " &&"
134 Возвращает os
```

<a id="sym-1771024"></a>

## boost::yap::detail::is_const_expr_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/print.hpp, строка 138 · function

```
bool boost::yap::detail::is_const_expr_ref(T const &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 138–141

```
140 Возвращает false
```

<a id="sym-1771025"></a>

## boost::yap::detail::is_const_expr_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/print.hpp, строка 143 · function

```
bool boost::yap::detail::is_const_expr_ref(expr_template<expr_kind::expr_ref,hana::tuple<T const * >> const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 143–147

```
146 Возвращает true
```

<a id="sym-1771026"></a>

## boost::yap::detail::print_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/print.hpp, строка 155 · function

```
std::ostream & boost::yap::detail::print_impl::operator ()(std::ostream & os,Expr const & expr,int indent,char const * indent_str,bool is_ref=false,bool is_const_ref=false)
```

Границы Ctags · строки 155–185

```
163 Цикл — for (int i = 0; i < indent; ++i)
164   Операция — os << indent_str
167 Операция — os << "expr<"
168 Вызывает ::boost::yap::detail::print_kind(os, Expr::kind)
169 Операция — os << ">"
170 Если (is_const_ref)
171   Операция — os << " const &"
172 Иначе
172   Если (is_ref)
173     Операция — os << " &"
174 Операция — os << "\n"
175 Вызывает hana::for_each( expr.elements, [&os, indent, indent_str](auto const & element) { using element_type = decltype(element); constexpr expr_kind kind = detail::remove_cv_ref_t<element_type>::kind; print_impl<kind>{}(os, element, indent + 1, indent_str); })
184 Возвращает os
```

<a id="sym-1771027"></a>

## boost::yap::detail::print_impl::operator ()::__anone5e85ee60102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/print.hpp, строка 177 · function

```
boost::yap::detail::print_impl::operator ()::__anone5e85ee60102(auto const & element)
```

Лямбда AST · строки 177–182

```
177 Захват лямбды — [&os, indent, indent_str]
178 Операция — using element_type = decltype(element);
179 Объявляет — constexpr expr_kind kind = detail::remove_cv_ref_t<element_type>::kind;
181 Вызывает print_impl<kind>{}(os, element, indent + 1, indent_str)
```

<a id="sym-1771028"></a>

## boost::yap::detail::print_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/print.hpp, строка 192 · function

```
std::ostream & boost::yap::detail::print_impl::operator ()(std::ostream & os,Expr const & expr,int indent,char const * indent_str,bool is_ref=false,bool is_const_ref=false)
```

Границы Ctags · строки 192–211

```
200 Операция — using ref_type = decltype(::boost::yap::deref(expr));
201 Объявляет — constexpr expr_kind ref_kind = detail::remove_cv_ref_t<ref_type>::kind;
203 Вызывает print_impl<ref_kind>{}( os, ::boost::yap::deref(expr), indent, indent_str, true, ::boost::yap::detail::is_const_expr_ref(expr))
210 Возвращает os
```

<a id="sym-1771029"></a>

## boost::yap::detail::print_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/print.hpp, строка 218 · function

```
std::ostream & boost::yap::detail::print_impl::operator ()(std::ostream & os,Expr const & expr,int indent,char const * indent_str,bool is_ref=false,bool is_const_ref=false)
```

Границы Ctags · строки 218–243

```
226 Цикл — for (int i = 0; i < indent; ++i)
227   Операция — os << indent_str
230 Операция — os << "term<"
231 Вызывает ::boost::yap::detail::print_type(os, expr.elements)
232 Операция — os << ">[="
233 Вызывает ::boost::yap::detail::print_value( os, ::boost::yap::value(expr))
235 Операция — os << "]"
236 Если (is_const_ref)
237   Операция — os << " const &"
238 Иначе
238   Если (is_ref)
239     Операция — os << " &"
240 Операция — os << "\n"
242 Возвращает os
```

<a id="sym-1771030"></a>

## boost::yap::detail::print_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/print.hpp, строка 249 · function

```
std::ostream & boost::yap::detail::print_impl(std::ostream & os,Expr const & expr,int indent,char const * indent_str,bool is_ref=false,bool is_const_ref=false)
```

Границы Ctags · строки 249–301

```
257 Если (Expr::kind == expr_kind::expr_ref)
258   Вызывает print_impl( os, ::boost::yap::deref(expr), indent, indent_str, true, ::boost::yap::detail::is_const_expr_ref(expr))
265 Иначе
266   Цикл — for (int i = 0; i < indent; ++i)
267     Операция — os << indent_str
270   Если (Expr::kind == expr_kind::terminal)
271     Операция — os << "term<"
272     Вызывает ::boost::yap::detail::print_type(os, expr.elements)
273     Операция — os << ">[="
274     Вызывает ::boost::yap::detail::print_value( os, ::boost::yap::value(expr))
276     Операция — os << "]"
277     Если (is_const_ref)
278       Операция — os << " const &"
279     Иначе
279       Если (is_ref)
280         Операция — os << " &"
281     Операция — os << "\n"
282   Иначе
283     Операция — os << "expr<"
284     Вызывает ::boost::yap::detail::print_kind(os, Expr::kind)
285     Операция — os << ">"
286     Если (is_const_ref)
287       Операция — os << " const &"
288     Иначе
288       Если (is_ref)
289         Операция — os << " &"
290     Операция — os << "\n"
291     Вызывает hana::for_each( expr.elements, [&os, indent, indent_str](auto const & element) { ::boost::yap::detail::print_impl( os, element, indent + 1, indent_str); })
300 Возвращает os
```

<a id="sym-1771031"></a>

## boost::yap::detail::print_impl::__anone5e85ee60202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/print.hpp, строка 293 · function

```
boost::yap::detail::print_impl::__anone5e85ee60202(auto const & element)
```

Лямбда AST · строки 293–296

```
293 Захват лямбды — [&os, indent, indent_str]
294 Вызывает ::boost::yap::detail::print_impl( os, element, indent + 1, indent_str)
```

<a id="sym-1771032"></a>

## boost::yap::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/yap/print.hpp, строка 308 · function

```
std::ostream & boost::yap::print(std::ostream & os,Expr const & expr)
```

Границы Ctags · строки 308–316

```
310 Ветка препроцессора — #ifdef BOOST_NO_CONSTEXPR_IF
311   Возвращает detail::print_impl<detail::remove_cv_ref_t<Expr>::kind>{}( os, expr, 0, "    ")
313   Ветка препроцессора — #else
314     Возвращает detail::print_impl(os, expr, 0, "    ")
```

<a id="sym-1771033"></a>

## base::AtomicFlag::AtomicFlag

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_atomic_flag.h, строка 59 · prototype

```
base::AtomicFlag::AtomicFlag()
```

Реализация для этой записи пока не установлена.

<a id="sym-1771034"></a>

## base::AtomicFlag::AtomicFlag

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_atomic_flag.h, строка 61 · prototype

```
base::AtomicFlag::AtomicFlag(const AtomicFlag &)
```

Явное объявление · строки 61–61

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1771035"></a>

## base::AtomicFlag::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_atomic_flag.h, строка 62 · prototype

```
AtomicFlag & base::AtomicFlag::operator =(const AtomicFlag &)
```

Явное объявление · строки 62–62

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1771036"></a>

## base::AtomicFlag::~AtomicFlag

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_atomic_flag.h, строка 64 · prototype

```
base::AtomicFlag::~AtomicFlag()
```

Реализация для этой записи пока не установлена.

<a id="sym-1771037"></a>

## base::AtomicFlag::Set

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_atomic_flag.h, строка 69 · prototype

```
void base::AtomicFlag::Set()
```

Комментарий исходника

```

Set the flag. Must always be called from the same thread.
```

<a id="sym-1771038"></a>

## base::AtomicFlag::IsSet

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_atomic_flag.h, строка 77 · function

```
bool base::AtomicFlag::IsSet() const
```

AST · строки 77–80

```
79 Возвращает flag_.load(std::memory_order_acquire) != 0
```

<a id="sym-1771039"></a>

## base::AtomicFlag::UnsafeResetForTesting

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_atomic_flag.h, строка 86 · prototype

```
void base::AtomicFlag::UnsafeResetForTesting()
```

Комментарий исходника

```

Resets the flag. Be careful when using this: callers might not expect
IsSet() to return false after returning true once.
```

<a id="sym-1771040"></a>

## base::AtomicRefCount::AtomicRefCount

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_atomic_ref_count.h, строка 57 · function

```
base::AtomicRefCount::AtomicRefCount()
```

AST · строки 57–57

```
57 Инициализирует — : ref_count_(0)
57 Пустое тело функции.
```

<a id="sym-1771041"></a>

## base::AtomicRefCount::AtomicRefCount

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_atomic_ref_count.h, строка 58 · function

```
base::AtomicRefCount::AtomicRefCount(int initial_value)
```

AST · строки 58–59

```
59 Инициализирует — : ref_count_(initial_value)
59 Пустое тело функции.
```

<a id="sym-1771042"></a>

## base::AtomicRefCount::Increment

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_atomic_ref_count.h, строка 65 · function

```
int base::AtomicRefCount::Increment()
```

Возвращает результат Increment с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–65

```
65 Возвращает Increment(1)
```

<a id="sym-1771043"></a>

## base::AtomicRefCount::Increment

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_atomic_ref_count.h, строка 71 · function

```
int base::AtomicRefCount::Increment(int increment)
```

Возвращает результат ref_count_.fetch_add с аргументами increment, std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–73

```
72 Возвращает ref_count_.fetch_add(increment, std::memory_order_relaxed)
```

<a id="sym-1771044"></a>

## base::AtomicRefCount::Decrement

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_atomic_ref_count.h, строка 80 · function

```
bool base::AtomicRefCount::Decrement()
```

AST · строки 80–86

```
85 Возвращает ref_count_.fetch_sub(1, std::memory_order_acq_rel) != 1
```

<a id="sym-1771045"></a>

## base::AtomicRefCount::IsOne

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_atomic_ref_count.h, строка 96 · function

```
bool base::AtomicRefCount::IsOne() const
```

AST · строки 96–96

```
96 Возвращает ref_count_.load(std::memory_order_acquire) == 1
```

<a id="sym-1771046"></a>

## base::AtomicRefCount::IsZero

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_atomic_ref_count.h, строка 103 · function

```
bool base::AtomicRefCount::IsZero() const
```

AST · строки 103–105

```
104 Возвращает ref_count_.load(std::memory_order_acquire) == 0
```

<a id="sym-1771047"></a>

## base::AtomicRefCount::SubtleRefCountForDebug

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_atomic_ref_count.h, строка 111 · function

```
int base::AtomicRefCount::SubtleRefCountForDebug() const
```

Возвращает результат ref_count_.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–113

```
112 Возвращает ref_count_.load(std::memory_order_relaxed)
```

<a id="sym-1771048"></a>

## base::AutoReset::AutoReset

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_auto_reset.h, строка 60 · function

```
base::AutoReset::AutoReset(T * scoped_variable,U && new_value)
```

AST · строки 60–63

```
61 Инициализирует — : scoped_variable_(scoped_variable), original_value_( std::exchange(*scoped_variable_, std::forward<U>(new_value)))
63 Пустое тело функции.
```

<a id="sym-1771049"></a>

## base::AutoReset::AutoReset

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_auto_reset.h, строка 65 · function

```
base::AutoReset::AutoReset(AutoReset && other)
```

AST · строки 65–67

```
66 Инициализирует — : scoped_variable_(std::exchange(other.scoped_variable_, nullptr)), original_value_(std::move(other.original_value_))
67 Пустое тело функции.
```

<a id="sym-1771050"></a>

## base::AutoReset::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_auto_reset.h, строка 69 · function

```
AutoReset & base::AutoReset::operator =(AutoReset && rhs)
```

Границы Ctags · строки 69–73

```
70 Записывает в scoped_variable_ значение std::exchange(rhs.scoped_variable_, nullptr)
71 Записывает в original_value_ значение std::move(rhs.original_value_)
72 Возвращает *this
```

<a id="sym-1771051"></a>

## base::AutoReset::~AutoReset

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_auto_reset.h, строка 75 · function

```
base::AutoReset::~AutoReset()
```

AST · строки 75–79

```
76 Если (scoped_variable_)
77   Записывает в *scoped_variable_ значение std::move(original_value_)
```

<a id="sym-1771052"></a>

## base::BindOnce

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_bind.h, строка 100 · function

```
OnceCallback<cef_internal::MakeUnboundRunType<Functor,Args...>> base::BindOnce(Functor && functor,Args &&...args)
```

AST · строки 100–113

```
101 Операция — static_assert(!cef_internal::IsOnceCallback<std::decay_t<Functor>>() || (std::is_rvalue_reference<Functor&&>() && !std::is_const<std::remove_reference_t<Functor>>()), "BindOnce requires non-const rvalue for OnceCallback binding." " I.e.: base::BindOnce(std::move(callback)).");
106 Операция — static_assert( std::conjunction<cef_internal::AssertBindArgIsNotBasePassed< std::decay_t<Args>>...>::value, "Use std::move() instead of base::Passed() with base::BindOnce()");
111 Возвращает cef_internal::BindImpl<OnceCallback>(std::forward<Functor>(functor), std::forward<Args>(args)...)
```

<a id="sym-1771053"></a>

## base::BindRepeating

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_bind.h, строка 120 · function

```
RepeatingCallback<cef_internal::MakeUnboundRunType<Functor,Args...>> base::BindRepeating(Functor && functor,Args &&...args)
```

AST · строки 120–127

```
121 Операция — static_assert( !cef_internal::IsOnceCallback<std::decay_t<Functor>>(), "BindRepeating cannot bind OnceCallback. Use BindOnce with std::move().");
125 Возвращает cef_internal::BindImpl<RepeatingCallback>( std::forward<Functor>(functor), std::forward<Args>(args)...)
```

<a id="sym-1771054"></a>

## base::BindOnce

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_bind.h, строка 135 · function

```
OnceCallback<Signature> base::BindOnce(OnceCallback<Signature> callback)
```

AST · строки 135–138

```
136 Вызывает CHECK(callback)
137 Возвращает callback
```

<a id="sym-1771055"></a>

## base::BindOnce

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_bind.h, строка 141 · function

```
OnceCallback<Signature> base::BindOnce(RepeatingCallback<Signature> callback)
```

AST · строки 141–144

```
142 Вызывает CHECK(callback)
143 Возвращает callback
```

<a id="sym-1771056"></a>

## base::BindRepeating

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_bind.h, строка 147 · function

```
RepeatingCallback<Signature> base::BindRepeating(RepeatingCallback<Signature> callback)
```

AST · строки 147–151

```
149 Вызывает CHECK(callback)
150 Возвращает callback
```

<a id="sym-1771057"></a>

## base::Unretained

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_bind.h, строка 176 · function

```
cef_internal::UnretainedWrapper<T> base::Unretained(T * o)
```

AST · строки 176–178

```
177 Возвращает cef_internal::UnretainedWrapper<T>(o)
```

<a id="sym-1771058"></a>

## base::RetainedRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_bind.h, строка 202 · function

```
cef_internal::RetainedRefWrapper<T> base::RetainedRef(T * o)
```

AST · строки 202–204

```
203 Возвращает cef_internal::RetainedRefWrapper<T>(o)
```

<a id="sym-1771059"></a>

## base::RetainedRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_bind.h, строка 206 · function

```
cef_internal::RetainedRefWrapper<T> base::RetainedRef(scoped_refptr<T> o)
```

AST · строки 206–208

```
207 Возвращает cef_internal::RetainedRefWrapper<T>(std::move(o))
```

<a id="sym-1771060"></a>

## base::Owned

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_bind.h, строка 235 · function

```
cef_internal::OwnedWrapper<T> base::Owned(T * o)
```

AST · строки 235–237

```
236 Возвращает cef_internal::OwnedWrapper<T>(o)
```

<a id="sym-1771061"></a>

## base::Owned

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_bind.h, строка 240 · function

```
cef_internal::OwnedWrapper<T,Deleter> base::Owned(std::unique_ptr<T,Deleter> && ptr)
```

AST · строки 240–243

```
242 Возвращает cef_internal::OwnedWrapper<T, Deleter>(std::move(ptr))
```

<a id="sym-1771062"></a>

## base::OwnedRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_bind.h, строка 278 · function

```
cef_internal::OwnedRefWrapper<std::decay_t<T>> base::OwnedRef(T && t)
```

AST · строки 278–280

```
279 Возвращает cef_internal::OwnedRefWrapper<std::decay_t<T>>(std::forward<T>(t))
```

<a id="sym-1771063"></a>

## base::Passed

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_bind.h, строка 330 · function

```
cef_internal::PassedWrapper<T> base::Passed(T && scoper)
```

AST · строки 330–332

```
331 Возвращает cef_internal::PassedWrapper<T>(std::move(scoper))
```

<a id="sym-1771064"></a>

## base::Passed

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_bind.h, строка 334 · function

```
cef_internal::PassedWrapper<T> base::Passed(T * scoper)
```

AST · строки 334–336

```
335 Возвращает cef_internal::PassedWrapper<T>(std::move(*scoper))
```

<a id="sym-1771065"></a>

## base::IgnoreResult

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_bind.h, строка 358 · function

```
cef_internal::IgnoreResultHelper<T> base::IgnoreResult(T data)
```

AST · строки 358–360

```
359 Возвращает cef_internal::IgnoreResultHelper<T>(std::move(data))
```

<a id="sym-1771066"></a>

## base::OnceCallback::OnceCallback

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback.h, строка 93 · prototype

```
base::OnceCallback::OnceCallback()
```

Явное объявление · строки 93–93

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1771067"></a>

## base::OnceCallback::OnceCallback

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback.h, строка 94 · prototype

```
base::OnceCallback::OnceCallback(std::nullptr_t)
```

Явное объявление · строки 94–94

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1771068"></a>

## base::OnceCallback::OnceCallback

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback.h, строка 96 · function

```
base::OnceCallback::OnceCallback(cef_internal::BindStateBase * bind_state)
```

AST · строки 96–97

```
97 Инициализирует — : cef_internal::CallbackBase(bind_state)
97 Пустое тело функции.
```

<a id="sym-1771069"></a>

## base::OnceCallback::OnceCallback

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback.h, строка 99 · prototype

```
base::OnceCallback::OnceCallback(const OnceCallback &)
```

Явное объявление · строки 99–99

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1771070"></a>

## base::OnceCallback::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback.h, строка 100 · prototype

```
OnceCallback & base::OnceCallback::operator =(const OnceCallback &)
```

Явное объявление · строки 100–100

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1771071"></a>

## base::OnceCallback::OnceCallback

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback.h, строка 102 · prototype

```
base::OnceCallback::OnceCallback(OnceCallback &&)
```

Явное объявление · строки 102–102

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1771072"></a>

## base::OnceCallback::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback.h, строка 103 · prototype

```
OnceCallback & base::OnceCallback::operator =(OnceCallback &&)
```

Явное объявление · строки 103–103

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1771073"></a>

## base::OnceCallback::OnceCallback

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback.h, строка 105 · function

```
base::OnceCallback::OnceCallback(RepeatingCallback<RunType> other)
```

AST · строки 105–106

```
106 Инициализирует — : cef_internal::CallbackBase(std::move(other))
106 Пустое тело функции.
```

<a id="sym-1771074"></a>

## base::OnceCallback::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback.h, строка 108 · function

```
OnceCallback & base::OnceCallback::operator =(RepeatingCallback<RunType> other)
```

Границы Ctags · строки 108–111

```
109 Записывает в static_cast<cef_internal::CallbackBase&>(*this) значение std::move(other)
110 Возвращает *this
```

<a id="sym-1771075"></a>

## base::OnceCallback::Run

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback.h, строка 113 · function

```
R base::OnceCallback::Run(Args...args) const
```

AST · строки 113–118

```
114 Операция — static_assert(!sizeof(*this), "OnceCallback::Run() may only be invoked on a non-const " "rvalue, i.e. std::move(callback).Run().");
117 Вызывает NOTREACHED()
```

<a id="sym-1771076"></a>

## base::OnceCallback::Run

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback.h, строка 120 · function

```
R base::OnceCallback::Run(Args...args)
```

AST · строки 120–129

```
125 Объявляет — OnceCallback cb = std::move(*this);
126 Объявляет — PolymorphicInvoke f = reinterpret_cast<PolymorphicInvoke>(cb.polymorphic_invoke());
128 Возвращает f(cb.bind_state_.get(), std::forward<Args>(args)...)
```

<a id="sym-1771077"></a>

## base::OnceCallback::Then

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback.h, строка 142 · function

```
OnceCallback<ThenR (Args...)> base::OnceCallback::Then(OnceCallback<ThenR (ThenArgs...)> then)
```

AST · строки 142–148

```
143 Вызывает CHECK(then)
144 Возвращает BindOnce( cef_internal::ThenHelper< OnceCallback, OnceCallback<ThenR(ThenArgs...)>>::CreateTrampoline(), std::move(*this), std::move(then))
```

<a id="sym-1771078"></a>

## base::OnceCallback::Then

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback.h, строка 154 · function

```
OnceCallback<ThenR (Args...)> base::OnceCallback::Then(RepeatingCallback<ThenR (ThenArgs...)> then)
```

AST · строки 154–162

```
156 Вызывает CHECK(then)
157 Возвращает BindOnce( cef_internal::ThenHelper< OnceCallback, RepeatingCallback<ThenR(ThenArgs...)>>::CreateTrampoline(), std::move(*this), std::move(then))
```

<a id="sym-1771079"></a>

## base::RepeatingCallback::RepeatingCallback

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback.h, строка 174 · prototype

```
base::RepeatingCallback::RepeatingCallback()
```

Явное объявление · строки 174–174

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1771080"></a>

## base::RepeatingCallback::RepeatingCallback

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback.h, строка 175 · prototype

```
base::RepeatingCallback::RepeatingCallback(std::nullptr_t)
```

Явное объявление · строки 175–175

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1771081"></a>

## base::RepeatingCallback::RepeatingCallback

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback.h, строка 177 · function

```
base::RepeatingCallback::RepeatingCallback(cef_internal::BindStateBase * bind_state)
```

AST · строки 177–178

```
178 Инициализирует — : cef_internal::CallbackBaseCopyable(bind_state)
178 Пустое тело функции.
```

<a id="sym-1771082"></a>

## base::RepeatingCallback::RepeatingCallback

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback.h, строка 181 · prototype

```
base::RepeatingCallback::RepeatingCallback(const RepeatingCallback &)
```

Явное объявление · строки 181–181

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1771083"></a>

## base::RepeatingCallback::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback.h, строка 182 · prototype

```
RepeatingCallback & base::RepeatingCallback::operator =(const RepeatingCallback &)
```

Явное объявление · строки 182–182

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1771084"></a>

## base::RepeatingCallback::RepeatingCallback

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback.h, строка 183 · prototype

```
base::RepeatingCallback::RepeatingCallback(RepeatingCallback &&)
```

Явное объявление · строки 183–183

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1771085"></a>

## base::RepeatingCallback::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback.h, строка 184 · prototype

```
RepeatingCallback & base::RepeatingCallback::operator =(RepeatingCallback &&)
```

Явное объявление · строки 184–184

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1771086"></a>

## base::RepeatingCallback::operator ==

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback.h, строка 186 · function

```
bool base::RepeatingCallback::operator ==(const RepeatingCallback & other) const
```

Возвращает результат EqualsInternal с аргументами other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–188

```
187 Возвращает EqualsInternal(other)
```

<a id="sym-1771087"></a>

## base::RepeatingCallback::operator !=

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback.h, строка 190 · function

```
bool base::RepeatingCallback::operator !=(const RepeatingCallback & other) const
```

AST · строки 190–192

```
191 Возвращает !operator==(other)
```

<a id="sym-1771088"></a>

## base::RepeatingCallback::Run

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback.h, строка 194 · function

```
R base::RepeatingCallback::Run(Args...args) const
```

AST · строки 194–198

```
195 Объявляет — PolymorphicInvoke f = reinterpret_cast<PolymorphicInvoke>(this->polymorphic_invoke());
197 Возвращает f(this->bind_state_.get(), std::forward<Args>(args)...)
```

<a id="sym-1771089"></a>

## base::RepeatingCallback::Run

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback.h, строка 200 · function

```
R base::RepeatingCallback::Run(Args...args)
```

AST · строки 200–209

```
205 Объявляет — RepeatingCallback cb = std::move(*this);
206 Объявляет — PolymorphicInvoke f = reinterpret_cast<PolymorphicInvoke>(cb.polymorphic_invoke());
208 Возвращает f(std::move(cb).bind_state_.get(), std::forward<Args>(args)...)
```

<a id="sym-1771090"></a>

## base::RepeatingCallback::Then

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback.h, строка 224 · function

```
RepeatingCallback<ThenR (Args...)> base::RepeatingCallback::Then(RepeatingCallback<ThenR (ThenArgs...)> then) const
```

AST · строки 224–232

```
226 Вызывает CHECK(then)
227 Возвращает BindRepeating( cef_internal::ThenHelper< RepeatingCallback, RepeatingCallback<ThenR(ThenArgs...)>>::CreateTrampoline(), *this, std::move(then))
```

<a id="sym-1771091"></a>

## base::RepeatingCallback::Then

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback.h, строка 235 · function

```
RepeatingCallback<ThenR (Args...)> base::RepeatingCallback::Then(RepeatingCallback<ThenR (ThenArgs...)> then)
```

AST · строки 235–243

```
237 Вызывает CHECK(then)
238 Возвращает BindRepeating( cef_internal::ThenHelper< RepeatingCallback, RepeatingCallback<ThenR(ThenArgs...)>>::CreateTrampoline(), std::move(*this), std::move(then))
```

<a id="sym-1771092"></a>

## base::internal::OnceCallbackHolder::OnceCallbackHolder

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback_helpers.h, строка 113 · function

```
base::internal::OnceCallbackHolder::OnceCallbackHolder(OnceCallback<void (Args...)> callback,bool ignore_extra_runs)
```

AST · строки 113–117

```
115 Инициализирует — : callback_(std::move(callback)), ignore_extra_runs_(ignore_extra_runs)
116 Вызывает DCHECK(callback_)
```

<a id="sym-1771093"></a>

## base::internal::OnceCallbackHolder::OnceCallbackHolder

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback_helpers.h, строка 118 · prototype

```
base::internal::OnceCallbackHolder::OnceCallbackHolder(const OnceCallbackHolder &)
```

Явное объявление · строки 118–118

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1771094"></a>

## base::internal::OnceCallbackHolder::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback_helpers.h, строка 119 · prototype

```
OnceCallbackHolder & base::internal::OnceCallbackHolder::operator =(const OnceCallbackHolder &)
```

Явное объявление · строки 119–119

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1771095"></a>

## base::internal::OnceCallbackHolder::Run

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback_helpers.h, строка 121 · function

```
void base::internal::OnceCallbackHolder::Run(Args...args)
```

AST · строки 121–130

```
122 Если (has_run_.exchange(true))
123   Операция — CHECK(ignore_extra_runs_) << "Both OnceCallbacks returned by " "base::SplitOnceCallback() were run. " "At most one of the pair should be run."
126   Завершает вызов без значения
128 Вызывает DCHECK(callback_)
129 Вызывает std::move(callback_).Run(std::forward<Args>(args)...)
```

<a id="sym-1771096"></a>

## base::AdaptCallbackForRepeating

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback_helpers.h, строка 151 · function

```
RepeatingCallback<void (Args...)> base::AdaptCallbackForRepeating(OnceCallback<void (Args...)> callback)
```

AST · строки 151–157

```
153 Операция — using Helper = internal::OnceCallbackHolder<Args...>;
154 Возвращает base::BindRepeating( &Helper::Run, std::make_unique<Helper>(std::move(callback), /*ignore_extra_runs=*/true))
```

<a id="sym-1771097"></a>

## base::SplitOnceCallback

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback_helpers.h, строка 166 · function

```
std::pair<OnceCallback<void (Args...)>,OnceCallback<void (Args...)>> base::SplitOnceCallback(OnceCallback<void (Args...)> callback)
```

AST · строки 166–172

```
167 Операция — using Helper = internal::OnceCallbackHolder<Args...>;
168 Объявляет — auto wrapped_once = base::BindRepeating( &Helper::Run, std::make_unique<Helper>(std::move(callback), /*ignore_extra_runs=*/false));
171 Возвращает std::make_pair(wrapped_once, wrapped_once)
```

<a id="sym-1771098"></a>

## base::ScopedClosureRunner::ScopedClosureRunner

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback_helpers.h, строка 182 · prototype

```
base::ScopedClosureRunner::ScopedClosureRunner()
```

Реализация для этой записи пока не установлена.

<a id="sym-1771099"></a>

## base::ScopedClosureRunner::ScopedClosureRunner

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback_helpers.h, строка 183 · prototype

```
base::ScopedClosureRunner::ScopedClosureRunner(OnceClosure closure)
```

Реализация для этой записи пока не установлена.

<a id="sym-1771100"></a>

## base::ScopedClosureRunner::ScopedClosureRunner

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback_helpers.h, строка 184 · prototype

```
base::ScopedClosureRunner::ScopedClosureRunner(ScopedClosureRunner && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1771101"></a>

## base::ScopedClosureRunner::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback_helpers.h, строка 189 · prototype

```
ScopedClosureRunner & base::ScopedClosureRunner::operator =(ScopedClosureRunner && other)
```

Комментарий исходника

```
Runs the current closure if it's set, then replaces it with the closure
from |other|. This is akin to how unique_ptr frees the contained pointer in
its move assignment operator. If you need to explicitly avoid running any
current closure, use ReplaceClosure().
```

<a id="sym-1771102"></a>

## base::ScopedClosureRunner::~ScopedClosureRunner

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback_helpers.h, строка 190 · prototype

```
base::ScopedClosureRunner::~ScopedClosureRunner()
```

Реализация для этой записи пока не установлена.

<a id="sym-1771103"></a>

## base::ScopedClosureRunner::operator bool

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback_helpers.h, строка 192 · function

```
base::ScopedClosureRunner::operator bool() const
```

Границы Ctags · строки 192–192

```
192 Возвращает !!closure_
```

<a id="sym-1771104"></a>

## base::ScopedClosureRunner::RunAndReset

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback_helpers.h, строка 195 · prototype

```
void base::ScopedClosureRunner::RunAndReset()
```

Комментарий исходника

```
Calls the current closure and resets it, so it wont be called again.
```

<a id="sym-1771105"></a>

## base::ScopedClosureRunner::ReplaceClosure

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback_helpers.h, строка 198 · prototype

```
void base::ScopedClosureRunner::ReplaceClosure(OnceClosure closure)
```

Комментарий исходника

```
Replaces closure with the new one releasing the old one without calling it.
```

<a id="sym-1771106"></a>

## base::ScopedClosureRunner::Release

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback_helpers.h, строка 201 · prototype

```
OnceClosure base::ScopedClosureRunner::Release()
```

Комментарий исходника

```
Releases the Closure without calling.
```

<a id="sym-1771107"></a>

## base::NullCallback::operator RepeatingCallback<R(Args...)>

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback_helpers.h, строка 213 · function

```
base::NullCallback::operator RepeatingCallback<R(Args...)>() const
```

Границы Ctags · строки 213–215

```
214 Возвращает RepeatingCallback<R(Args...)>()
```

<a id="sym-1771108"></a>

## base::NullCallback::operator OnceCallback<R(Args...)>

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback_helpers.h, строка 217 · function

```
base::NullCallback::operator OnceCallback<R(Args...)>() const
```

Границы Ctags · строки 217–219

```
218 Возвращает OnceCallback<R(Args...)>()
```

<a id="sym-1771109"></a>

## base::DoNothing::operator RepeatingCallback<void(Args...)>

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback_helpers.h, строка 228 · function

```
base::DoNothing::operator RepeatingCallback<void(Args...)>() const
```

Границы Ctags · строки 228–230

```
229 Возвращает Repeatedly<Args...>()
```

<a id="sym-1771110"></a>

## base::DoNothing::operator OnceCallback<void(Args...)>

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback_helpers.h, строка 232 · function

```
base::DoNothing::operator OnceCallback<void(Args...)>() const
```

Границы Ctags · строки 232–234

```
233 Возвращает Once<Args...>()
```

<a id="sym-1771111"></a>

## base::DoNothing::Repeatedly

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback_helpers.h, строка 238 · function

```
RepeatingCallback<void (Args...)> base::DoNothing::Repeatedly()
```

AST · строки 238–240

```
239 Возвращает BindRepeating([](Args... args) {})
```

<a id="sym-1771112"></a>

## base::DoNothing::Repeatedly::__anond3235c880102

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback_helpers.h, строка 239 · function

```
base::DoNothing::Repeatedly::__anond3235c880102(Args... args)
```

Лямбда AST · строки 239–239

```
239 Захват лямбды — []
239 Пустое тело функции.
```

<a id="sym-1771113"></a>

## base::DoNothing::Once

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback_helpers.h, строка 242 · function

```
OnceCallback<void (Args...)> base::DoNothing::Once()
```

AST · строки 242–244

```
243 Возвращает BindOnce([](Args... args) {})
```

<a id="sym-1771114"></a>

## base::DoNothing::Once::__anond3235c880202

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback_helpers.h, строка 243 · function

```
base::DoNothing::Once::__anond3235c880202(Args... args)
```

Лямбда AST · строки 243–243

```
243 Захват лямбды — []
243 Пустое тело функции.
```

<a id="sym-1771115"></a>

## base::DeletePointer

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback_helpers.h, строка 253 · function

```
void base::DeletePointer(T * obj)
```

AST · строки 253–255

```
254 Операция — delete obj
```

<a id="sym-1771116"></a>

## base::CallbackListSubscription::CallbackListSubscription

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback_list.h, строка 128 · prototype

```
base::CallbackListSubscription::CallbackListSubscription()
```

Реализация для этой записи пока не установлена.

<a id="sym-1771117"></a>

## base::CallbackListSubscription::CallbackListSubscription

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback_list.h, строка 129 · prototype

```
base::CallbackListSubscription::CallbackListSubscription(CallbackListSubscription && subscription)
```

Реализация для этой записи пока не установлена.

<a id="sym-1771118"></a>

## base::CallbackListSubscription::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback_list.h, строка 130 · prototype

```
CallbackListSubscription & base::CallbackListSubscription::operator =(CallbackListSubscription && subscription)
```

Реализация для этой записи пока не установлена.

<a id="sym-1771119"></a>

## base::CallbackListSubscription::~CallbackListSubscription

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback_list.h, строка 131 · prototype

```
base::CallbackListSubscription::~CallbackListSubscription()
```

Реализация для этой записи пока не установлена.

<a id="sym-1771120"></a>

## base::CallbackListSubscription::operator bool

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback_list.h, строка 133 · function

```
base::CallbackListSubscription::operator bool() const
```

Границы Ctags · строки 133–133

```
133 Возвращает !!closure_
```

<a id="sym-1771121"></a>

## base::CallbackListSubscription::CallbackListSubscription

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback_list.h, строка 139 · prototype

```
base::CallbackListSubscription::CallbackListSubscription(base::OnceClosure closure)
```

Реализация для этой записи пока не установлена.

<a id="sym-1771122"></a>

## base::CallbackListSubscription::Run

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback_list.h, строка 141 · prototype

```
void base::CallbackListSubscription::Run()
```

Реализация для этой записи пока не установлена.

<a id="sym-1771123"></a>

## base::internal::EraseIf

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback_list.h, строка 150 · function

```
size_t base::internal::EraseIf(std::list<T,Allocator> & container,Predicate pred)
```

AST · строки 150–154

```
151 Объявляет — size_t old_size = container.size();
152 Вызывает container.remove_if(pred)
153 Возвращает old_size - container.size()
```

<a id="sym-1771124"></a>

## base::internal::CallbackListBase::CallbackListBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback_list.h, строка 185 · prototype

```
base::internal::CallbackListBase::CallbackListBase()
```

Явное объявление · строки 185–185

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1771125"></a>

## base::internal::CallbackListBase::CallbackListBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback_list.h, строка 186 · prototype

```
base::internal::CallbackListBase::CallbackListBase(const CallbackListBase &)
```

Явное объявление · строки 186–186

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1771126"></a>

## base::internal::CallbackListBase::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback_list.h, строка 187 · prototype

```
CallbackListBase & base::internal::CallbackListBase::operator =(const CallbackListBase &)
```

Явное объявление · строки 187–187

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1771127"></a>

## base::internal::CallbackListBase::~CallbackListBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback_list.h, строка 189 · function

```
base::internal::CallbackListBase::~CallbackListBase()
```

Передаёт управление CHECK с аргументами !iterating_. Сам вызов записан как отдельная инструкция.

AST · строки 189–192

```
191 Вызывает CHECK(!iterating_)
```

<a id="sym-1771128"></a>

## base::internal::CallbackListBase::Add

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback_list.h, строка 196 · function

```
CallbackListSubscription base::internal::CallbackListBase::Add(CallbackType cb)
```

AST · строки 196–201

```
197 Вызывает DCHECK(!cb.is_null())
198 Возвращает CallbackListSubscription(base::BindOnce( &CallbackListBase::CancelCallback, weak_ptr_factory_.GetWeakPtr(), callbacks_.insert(callbacks_.end(), std::move(cb))))
```

<a id="sym-1771129"></a>

## base::internal::CallbackListBase::AddUnsafe

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback_list.h, строка 209 · function

```
void base::internal::CallbackListBase::AddUnsafe(CallbackType cb)
```

AST · строки 209–212

```
210 Вызывает DCHECK(!cb.is_null())
211 Вызывает callbacks_.push_back(std::move(cb))
```

<a id="sym-1771130"></a>

## base::internal::CallbackListBase::set_removal_callback

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback_list.h, строка 216 · function

```
void base::internal::CallbackListBase::set_removal_callback(const RepeatingClosure & removal_callback)
```

Выполняет присваивание removal_callback_ из removal_callback. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 216–218

```
217 Записывает в removal_callback_ значение removal_callback
```

<a id="sym-1771131"></a>

## base::internal::CallbackListBase::empty

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback_list.h, строка 222 · function

```
bool base::internal::CallbackListBase::empty() const
```

AST · строки 222–225

```
223 Возвращает std::all_of(callbacks_.cbegin(), callbacks_.cend(), [](const auto& callback) { return callback.is_null(); })
```

<a id="sym-1771132"></a>

## base::internal::CallbackListBase::empty::__anon0a865a710102

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback_list.h, строка 224 · function

```
base::internal::CallbackListBase::empty::__anon0a865a710102(const auto& callback)
```

Лямбда AST · строки 224–224

```
224 Захват лямбды — []
224 Возвращает callback.is_null()
```

<a id="sym-1771133"></a>

## base::internal::CallbackListBase::Notify

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback_list.h, строка 244 · function

```
void base::internal::CallbackListBase::Notify(RunArgs &&...args)
```

AST · строки 244–291

```
245 Если (empty())
246   Завершает вызов без значения
250 Объявляет — AutoReset<bool> iterating(&iterating_, true);
255 Объявляет — const auto next_valid = [this](const auto it) { return std::find_if_not(it, callbacks_.end(), [](const auto& callback) { return callback.is_null(); }); };
260 Цикл — for (auto it = next_valid(callbacks_.begin()); it != callbacks_.end(); it = next_valid(it))
264   Вызывает static_cast<CallbackListImpl*>(this)->RunCallback(it++, args...)
272 Если (iterating_)
273   Завершает вызов без значения
278 Объявляет — const size_t erased_callbacks = EraseIf(callbacks_, [](const auto& cb) { return cb.is_null(); });
287 Если (removal_callback_ && (erased_callbacks || IsOnceCallback<CallbackType>::value))
289   Вызывает removal_callback_.Run()
```

<a id="sym-1771134"></a>

## base::internal::CallbackListBase::Notify::__anon0a865a710202

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback_list.h, строка 255 · function

```
base::internal::CallbackListBase::Notify::__anon0a865a710202(const auto it)
```

Лямбда AST · строки 255–259

```
255 Захват лямбды — [this]
256 Возвращает std::find_if_not(it, callbacks_.end(), [](const auto& callback) { return callback.is_null(); })
```

<a id="sym-1771135"></a>

## base::internal::CallbackListBase::Notify::__anon0a865a710202::__anon0a865a710302

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback_list.h, строка 256 · function

```
base::internal::CallbackListBase::Notify::__anon0a865a710202::__anon0a865a710302(const auto& callback)
```

Лямбда AST · строки 256–258

```
256 Захват лямбды — []
257 Возвращает callback.is_null()
```

<a id="sym-1771136"></a>

## base::internal::CallbackListBase::Notify::__anon0a865a710402

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback_list.h, строка 279 · function

```
base::internal::CallbackListBase::Notify::__anon0a865a710402(const auto& cb)
```

Лямбда AST · строки 279–279

```
279 Захват лямбды — []
279 Возвращает cb.is_null()
```

<a id="sym-1771137"></a>

## base::internal::CallbackListBase::CancelCallback

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback_list.h, строка 301 · function

```
void base::internal::CallbackListBase::CancelCallback(const typename Callbacks::iterator & it)
```

AST · строки 301–318

```
302 Если (static_cast<CallbackListImpl*>(this)->CancelNullCallback(it))
303   Завершает вызов без значения
306 Если (iterating_)
311   Вызывает it->Reset()
312 Иначе
313   Вызывает callbacks_.erase(it)
314   Если (removal_callback_)
315     Вызывает removal_callback_.Run()
```

<a id="sym-1771138"></a>

## base::OnceCallbackList::RunCallback

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback_list.h, строка 341 · function

```
void base::OnceCallbackList::RunCallback(typename Traits::Callbacks::iterator it,RunArgs &&...args)
```

AST · строки 341–349

```
344 Вызывает null_callbacks_.splice(null_callbacks_.end(), this->callbacks_, it)
348 Вызывает std::move(*it).Run(args...)
```

<a id="sym-1771139"></a>

## base::OnceCallbackList::CancelNullCallback

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback_list.h, строка 353 · function

```
bool base::OnceCallbackList::CancelNullCallback(const typename Traits::Callbacks::iterator & it)
```

AST · строки 353–359

```
354 Если (it->is_null())
355   Вызывает null_callbacks_.erase(it)
356   Возвращает true
358 Возвращает false
```

<a id="sym-1771140"></a>

## base::RepeatingCallbackList::RunCallback

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback_list.h, строка 376 · function

```
void base::RepeatingCallbackList::RunCallback(typename Traits::Callbacks::iterator it,RunArgs &&...args)
```

Передаёт управление it->Run с аргументами args.... Сам вызов записан как отдельная инструкция.

AST · строки 376–380

```
379 Вызывает it->Run(args...)
```

<a id="sym-1771141"></a>

## base::RepeatingCallbackList::CancelNullCallback

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_callback_list.h, строка 384 · function

```
bool base::RepeatingCallbackList::CancelNullCallback(const typename Traits::Callbacks::iterator & it)
```

AST · строки 384–390

```
388 Вызывает DCHECK(!it->is_null())
389 Возвращает false
```

<a id="sym-1771142"></a>

## base::internal::CancelableCallbackImpl::CancelableCallbackImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_cancelable_callback.h, строка 104 · prototype

```
base::internal::CancelableCallbackImpl::CancelableCallbackImpl()
```

Явное объявление · строки 104–104

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1771143"></a>

## base::internal::CancelableCallbackImpl::CancelableCallbackImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_cancelable_callback.h, строка 105 · prototype

```
base::internal::CancelableCallbackImpl::CancelableCallbackImpl(const CancelableCallbackImpl &)
```

Явное объявление · строки 105–105

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1771144"></a>

## base::internal::CancelableCallbackImpl::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_cancelable_callback.h, строка 106 · prototype

```
CancelableCallbackImpl & base::internal::CancelableCallbackImpl::operator =(const CancelableCallbackImpl &)
```

Явное объявление · строки 106–106

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1771145"></a>

## base::internal::CancelableCallbackImpl::CancelableCallbackImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_cancelable_callback.h, строка 109 · function

```
base::internal::CancelableCallbackImpl::CancelableCallbackImpl(CallbackType callback)
```

AST · строки 109–112

```
110 Инициализирует — : callback_(std::move(callback))
111 Вызывает DCHECK(callback_)
```

<a id="sym-1771146"></a>

## base::internal::CancelableCallbackImpl::~CancelableCallbackImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_cancelable_callback.h, строка 114 · prototype

```
base::internal::CancelableCallbackImpl::~CancelableCallbackImpl()
```

Явное объявление · строки 114–114

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1771147"></a>

## base::internal::CancelableCallbackImpl::Cancel

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_cancelable_callback.h, строка 117 · function

```
void base::internal::CancelableCallbackImpl::Cancel()
```

AST · строки 117–120

```
118 Вызывает weak_ptr_factory_.InvalidateWeakPtrs()
119 Вызывает callback_.Reset()
```

<a id="sym-1771148"></a>

## base::internal::CancelableCallbackImpl::IsCancelled

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_cancelable_callback.h, строка 123 · function

```
bool base::internal::CancelableCallbackImpl::IsCancelled() const
```

Возвращает результат callback_.is_null без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–123

```
123 Возвращает callback_.is_null()
```

<a id="sym-1771149"></a>

## base::internal::CancelableCallbackImpl::Reset

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_cancelable_callback.h, строка 127 · function

```
void base::internal::CancelableCallbackImpl::Reset(CallbackType callback)
```

AST · строки 127–132

```
128 Вызывает DCHECK(callback)
130 Вызывает Cancel()
131 Записывает в callback_ значение std::move(callback)
```

<a id="sym-1771150"></a>

## base::internal::CancelableCallbackImpl::callback

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_cancelable_callback.h, строка 135 · function

```
CallbackType base::internal::CancelableCallbackImpl::callback() const
```

AST · строки 135–142

```
136 Если (!callback_)
137   Возвращает CallbackType()
139 Объявляет — CallbackType forwarder;
140 Вызывает MakeForwarder(&forwarder)
141 Возвращает forwarder
```

<a id="sym-1771151"></a>

## base::internal::CancelableCallbackImpl::MakeForwarder

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_cancelable_callback.h, строка 146 · function

```
void base::internal::CancelableCallbackImpl::MakeForwarder(RepeatingCallback<void (Args...)> * out) const
```

AST с фрагментами · строки 146–150

```
147 Операция — using ForwarderType = void (CancelableCallbackImpl::*)(Args...);
148 Объявляет — ForwarderType forwarder = &CancelableCallbackImpl::ForwardRepeating;
149 Записывает в *out значение BindRepeating(forwarder, weak_ptr_factory_.GetWeakPtr())
```

<a id="sym-1771152"></a>

## base::internal::CancelableCallbackImpl::MakeForwarder

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_cancelable_callback.h, строка 153 · function

```
void base::internal::CancelableCallbackImpl::MakeForwarder(OnceCallback<void (Args...)> * out) const
```

AST с фрагментами · строки 153–157

```
154 Операция — using ForwarderType = void (CancelableCallbackImpl::*)(Args...);
155 Объявляет — ForwarderType forwarder = &CancelableCallbackImpl::ForwardOnce;
156 Записывает в *out значение BindOnce(forwarder, weak_ptr_factory_.GetWeakPtr())
```

<a id="sym-1771153"></a>

## base::internal::CancelableCallbackImpl::ForwardRepeating

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_cancelable_callback.h, строка 160 · function

```
void base::internal::CancelableCallbackImpl::ForwardRepeating(Args...args)
```

AST · строки 160–162

```
161 Вызывает callback_.Run(std::forward<Args>(args)...)
```

<a id="sym-1771154"></a>

## base::internal::CancelableCallbackImpl::ForwardOnce

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_cancelable_callback.h, строка 165 · function

```
void base::internal::CancelableCallbackImpl::ForwardOnce(Args...args)
```

AST · строки 165–168

```
166 Вызывает weak_ptr_factory_.InvalidateWeakPtrs()
167 Вызывает std::move(callback_).Run(std::forward<Args>(args)...)
```

<a id="sym-1771155"></a>

## AnalyzerNoReturn

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_compiler_specific.h, строка 325 · function

```
bool AnalyzerNoReturn()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 325–327

```
326 Возвращает false
```

<a id="sym-1771156"></a>

## AnalyzerAssumeTrue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_compiler_specific.h, строка 329 · function

```
bool AnalyzerAssumeTrue(bool arg)
```

AST · строки 329–333

```
332 Возвращает arg || AnalyzerNoReturn()
```

<a id="sym-1771157"></a>

## CefDumpWithoutCrashing

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_dump_without_crashing.h, строка 62 · prototype

```
bool CefDumpWithoutCrashing(long long mseconds_between_dumps=kOneDayInMilliseconds,const char * function_name=__builtin_FUNCTION (),const char * file_name=__builtin_FILE (),int line_number=__builtin_LINE ())
```

Комментарий исходника

```

CefDumpWithoutCrashing allows for generating crash dumps with a throttling
mechanism, preventing frequent dumps from being generated in a short period
of time from the same location. The |function_name|, |file_name|, and
|line_number| determine the location of the dump. The
|mseconds_between_dumps| is an interval between consecutive dumps in
milliseconds from the same location.

Returns true if the dump was successfully generated, false otherwise.
```

<a id="sym-1771158"></a>

## CefDumpWithoutCrashingUnthrottled

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_dump_without_crashing.h, строка 74 · prototype

```
bool CefDumpWithoutCrashingUnthrottled()
```

Комментарий исходника

```

CefDumpWithoutCrashingUnthrottled allows for immediate crash dumping without
any throttling constraints.

Returns true if the dump was successfully generated, false otherwise.
```

<a id="sym-1771159"></a>

## base::cef_internal::Lock::Lock

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_lock.h, строка 58 · function

```
base::cef_internal::Lock::Lock()
```

AST · строки 58–58

```
58 Инициализирует — : lock_()
58 Пустое тело функции.
```

<a id="sym-1771160"></a>

## base::cef_internal::Lock::Lock

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_lock.h, строка 60 · prototype

```
base::cef_internal::Lock::Lock(const Lock &)
```

Явное объявление · строки 60–60

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1771161"></a>

## base::cef_internal::Lock::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_lock.h, строка 61 · prototype

```
Lock & base::cef_internal::Lock::operator =(const Lock &)
```

Явное объявление · строки 61–61

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1771162"></a>

## base::cef_internal::Lock::~Lock

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_lock.h, строка 63 · function

```
base::cef_internal::Lock::~Lock()
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-1771163"></a>

## base::cef_internal::Lock::Acquire

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_lock.h, строка 64 · function

```
void base::cef_internal::Lock::Acquire()
```

Передаёт управление lock_.Lock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 64–64

```
64 Вызывает lock_.Lock()
```

<a id="sym-1771164"></a>

## base::cef_internal::Lock::Release

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_lock.h, строка 65 · function

```
void base::cef_internal::Lock::Release()
```

Передаёт управление lock_.Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 65–65

```
65 Вызывает lock_.Unlock()
```

<a id="sym-1771165"></a>

## base::cef_internal::Lock::Try

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_lock.h, строка 73 · function

```
bool base::cef_internal::Lock::Try()
```

Возвращает результат lock_.Try без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает lock_.Try()
```

<a id="sym-1771166"></a>

## base::cef_internal::Lock::AssertAcquired

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_lock.h, строка 76 · function

```
void base::cef_internal::Lock::AssertAcquired() const
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-1771167"></a>

## base::cef_internal::Lock::CheckHeldAndUnmark

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_lock.h, строка 111 · prototype

```
void base::cef_internal::Lock::CheckHeldAndUnmark()
```

Комментарий исходника

```
Members and routines taking care of locks assertions.
Note that this checks for recursive locks and allows them
if the variable is set.  This is allowed by the underlying implementation
on windows but not on Posix, so we're doing unneeded checks on Posix.
It's worth it to share the code.
```

<a id="sym-1771168"></a>

## base::cef_internal::Lock::CheckUnheldAndMark

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_lock.h, строка 112 · prototype

```
void base::cef_internal::Lock::CheckUnheldAndMark()
```

Реализация для этой записи пока не установлена.

<a id="sym-1771169"></a>

## base::cef_internal::AutoLock::AutoLock

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_lock.h, строка 130 · function

```
base::cef_internal::AutoLock::AutoLock(Lock & lock)
```

AST · строки 130–130

```
130 Инициализирует — : lock_(lock)
130 Вызывает lock_.Acquire()
```

<a id="sym-1771170"></a>

## base::cef_internal::AutoLock::AutoLock

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_lock.h, строка 132 · function

```
base::cef_internal::AutoLock::AutoLock(Lock & lock,const AlreadyAcquired &)
```

AST · строки 132–134

```
132 Инициализирует — : lock_(lock)
133 Вызывает lock_.AssertAcquired()
```

<a id="sym-1771171"></a>

## base::cef_internal::AutoLock::AutoLock

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_lock.h, строка 136 · prototype

```
base::cef_internal::AutoLock::AutoLock(const AutoLock &)
```

Явное объявление · строки 136–136

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1771172"></a>

## base::cef_internal::AutoLock::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_lock.h, строка 137 · prototype

```
AutoLock & base::cef_internal::AutoLock::operator =(const AutoLock &)
```

Явное объявление · строки 137–137

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1771173"></a>

## base::cef_internal::AutoLock::~AutoLock

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_lock.h, строка 139 · function

```
base::cef_internal::AutoLock::~AutoLock()
```

AST · строки 139–142

```
140 Вызывает lock_.AssertAcquired()
141 Вызывает lock_.Release()
```

<a id="sym-1771174"></a>

## base::cef_internal::AutoUnlock::AutoUnlock

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_lock.h, строка 154 · function

```
base::cef_internal::AutoUnlock::AutoUnlock(Lock & lock)
```

AST · строки 154–158

```
154 Инициализирует — : lock_(lock)
156 Вызывает lock_.AssertAcquired()
157 Вызывает lock_.Release()
```

<a id="sym-1771175"></a>

## base::cef_internal::AutoUnlock::AutoUnlock

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_lock.h, строка 160 · prototype

```
base::cef_internal::AutoUnlock::AutoUnlock(const AutoUnlock &)
```

Явное объявление · строки 160–160

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1771176"></a>

## base::cef_internal::AutoUnlock::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_lock.h, строка 161 · prototype

```
AutoUnlock & base::cef_internal::AutoUnlock::operator =(const AutoUnlock &)
```

Явное объявление · строки 161–161

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1771177"></a>

## base::cef_internal::AutoUnlock::~AutoUnlock

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_lock.h, строка 163 · function

```
base::cef_internal::AutoUnlock::~AutoUnlock()
```

Передаёт управление lock_.Acquire без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 163–163

```
163 Вызывает lock_.Acquire()
```

<a id="sym-1771178"></a>

## cef::logging::GetMinLogLevel

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_logging.h, строка 193 · function

```
int cef::logging::GetMinLogLevel()
```

Возвращает результат cef_get_min_log_level без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–195

```
194 Возвращает cef_get_min_log_level()
```

<a id="sym-1771179"></a>

## cef::logging::GetVlogLevel

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_logging.h, строка 200 · function

```
int cef::logging::GetVlogLevel(const char (& file)[N])
```

Возвращает результат cef_get_vlog_level с аргументами file, N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–202

```
201 Возвращает cef_get_vlog_level(file, N)
```

<a id="sym-1771180"></a>

## cef::logging::MakeCheckOpString

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_logging.h, строка 383 · function

```
std::string * cef::logging::MakeCheckOpString(const t1 & v1,const t2 & v2,const char * names)
```

AST · строки 383–388

```
384 Объявляет — std::ostringstream ss;
385 Операция — ss << names << " (" << v1 << " vs. " << v2 << ")"
386 Объявляет — std::string* msg = new std::string(ss.str());
387 Возвращает msg
```

<a id="sym-1771181"></a>

## cef::logging::MakeCheckOpString

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_logging.h, строка 394 · prototype

```
std::string * cef::logging::MakeCheckOpString(const int &,const int &,const char * names)
```

Комментарий исходника

```
Commonly used instantiations of MakeCheckOpString<>. Explicitly instantiated
in logging.cc.
```

<a id="sym-1771182"></a>

## cef::logging::MakeCheckOpString

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_logging.h, строка 397 · prototype

```
std::string * cef::logging::MakeCheckOpString(const unsigned long &,const unsigned long &,const char * names)
```

Реализация для этой записи пока не установлена.

<a id="sym-1771183"></a>

## cef::logging::MakeCheckOpString

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_logging.h, строка 401 · prototype

```
std::string * cef::logging::MakeCheckOpString(const unsigned long &,const unsigned int &,const char * names)
```

Реализация для этой записи пока не установлена.

<a id="sym-1771184"></a>

## cef::logging::MakeCheckOpString

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_logging.h, строка 405 · prototype

```
std::string * cef::logging::MakeCheckOpString(const unsigned int &,const unsigned long &,const char * names)
```

Реализация для этой записи пока не установлена.

<a id="sym-1771185"></a>

## cef::logging::MakeCheckOpString

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_logging.h, строка 409 · prototype

```
std::string * cef::logging::MakeCheckOpString(const std::string &,const std::string &,const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1771186"></a>

## cef::logging::LogMessage::LogMessage

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_logging.h, строка 593 · prototype

```
cef::logging::LogMessage::LogMessage(const char * file,int line,LogSeverity severity)
```

Комментарий исходника

```
Used for LOG(severity).
```

<a id="sym-1771187"></a>

## cef::logging::LogMessage::LogMessage

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_logging.h, строка 597 · prototype

```
cef::logging::LogMessage::LogMessage(const char * file,int line,std::string * result)
```

Комментарий исходника

```
Used for CHECK_EQ(), etc. Takes ownership of the given string.
Implied severity = LOG_FATAL.
```

<a id="sym-1771188"></a>

## cef::logging::LogMessage::LogMessage

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_logging.h, строка 600 · prototype

```
cef::logging::LogMessage::LogMessage(const char * file,int line,LogSeverity severity,std::string * result)
```

Комментарий исходника

```
Used for DCHECK_EQ(), etc. Takes ownership of the given string.
```

<a id="sym-1771189"></a>

## cef::logging::LogMessage::LogMessage

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_logging.h, строка 605 · prototype

```
cef::logging::LogMessage::LogMessage(const LogMessage &)
```

Явное объявление · строки 605–605

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1771190"></a>

## cef::logging::LogMessage::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_logging.h, строка 606 · prototype

```
LogMessage & cef::logging::LogMessage::operator =(const LogMessage &)
```

Явное объявление · строки 606–606

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1771191"></a>

## cef::logging::LogMessage::~LogMessage

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_logging.h, строка 608 · prototype

```
cef::logging::LogMessage::~LogMessage()
```

Реализация для этой записи пока не установлена.

<a id="sym-1771192"></a>

## cef::logging::LogMessage::stream

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_logging.h, строка 610 · function

```
std::ostream & cef::logging::LogMessage::stream()
```

Границы Ctags · строки 610–610

```
610 Возвращает stream_
```

<a id="sym-1771193"></a>

## cef::logging::LogMessage::SaveLastError::SaveLastError

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_logging.h, строка 628 · prototype

```
cef::logging::LogMessage::SaveLastError::SaveLastError()
```

Реализация для этой записи пока не установлена.

<a id="sym-1771194"></a>

## cef::logging::LogMessage::SaveLastError::~SaveLastError

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_logging.h, строка 629 · prototype

```
cef::logging::LogMessage::SaveLastError::~SaveLastError()
```

Реализация для этой записи пока не установлена.

<a id="sym-1771195"></a>

## cef::logging::LogMessage::SaveLastError::get_error

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_logging.h, строка 631 · function

```
unsigned long cef::logging::LogMessage::SaveLastError::get_error() const
```

AST · строки 631–631

```
631 Возвращает last_error_
```

<a id="sym-1771196"></a>

## cef::logging::LogAtLevel

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_logging.h, строка 643 · function

```
void cef::logging::LogAtLevel(int const log_level,std::string const & msg)
```

AST · строки 643–645

```
644 Операция — LogMessage(__FILE__, __LINE__, log_level).stream() << msg
```

<a id="sym-1771197"></a>

## cef::logging::LogMessageVoidify::LogMessageVoidify

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_logging.h, строка 652 · function

```
cef::logging::LogMessageVoidify::LogMessageVoidify()
```

AST · строки 652–652

```
652 Пустое тело функции.
```

<a id="sym-1771198"></a>

## cef::logging::LogMessageVoidify::operator &

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_logging.h, строка 655 · function

```
void cef::logging::LogMessageVoidify::operator &(std::ostream &)
```

AST · строки 655–655

```
655 Пустое тело функции.
```

<a id="sym-1771199"></a>

## cef::logging::GetLastSystemErrorCode

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_logging.h, строка 666 · prototype

```
SystemErrorCode cef::logging::GetLastSystemErrorCode()
```

Комментарий исходника

```
Alias for ::GetLastError() on Windows and errno on POSIX. Avoids having to
pull in windows.h just for GetLastError() and DWORD.
```

<a id="sym-1771200"></a>

## cef::logging::SystemErrorCodeToString

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_logging.h, строка 667 · prototype

```
std::string cef::logging::SystemErrorCodeToString(SystemErrorCode error_code)
```

Реализация для этой записи пока не установлена.

<a id="sym-1771201"></a>

## cef::logging::Win32ErrorLogMessage::Win32ErrorLogMessage

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_logging.h, строка 673 · prototype

```
cef::logging::Win32ErrorLogMessage::Win32ErrorLogMessage(const char * file,int line,LogSeverity severity,SystemErrorCode err)
```

Реализация для этой записи пока не установлена.

<a id="sym-1771202"></a>

## cef::logging::Win32ErrorLogMessage::Win32ErrorLogMessage

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_logging.h, строка 678 · prototype

```
cef::logging::Win32ErrorLogMessage::Win32ErrorLogMessage(const Win32ErrorLogMessage &)
```

Явное объявление · строки 678–678

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1771203"></a>

## cef::logging::Win32ErrorLogMessage::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_logging.h, строка 679 · prototype

```
Win32ErrorLogMessage & cef::logging::Win32ErrorLogMessage::operator =(const Win32ErrorLogMessage &)
```

Явное объявление · строки 679–679

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1771204"></a>

## cef::logging::Win32ErrorLogMessage::~Win32ErrorLogMessage

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_logging.h, строка 682 · prototype

```
cef::logging::Win32ErrorLogMessage::~Win32ErrorLogMessage()
```

Комментарий исходника

```
Appends the error message before destructing the encapsulated class.
```

<a id="sym-1771205"></a>

## cef::logging::Win32ErrorLogMessage::stream

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_logging.h, строка 684 · function

```
std::ostream & cef::logging::Win32ErrorLogMessage::stream()
```

Возвращает результат log_message_.stream без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 684–684

```
684 Возвращает log_message_.stream()
```

<a id="sym-1771206"></a>

## cef::logging::ErrnoLogMessage::ErrnoLogMessage

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_logging.h, строка 694 · prototype

```
cef::logging::ErrnoLogMessage::ErrnoLogMessage(const char * file,int line,LogSeverity severity,SystemErrorCode err)
```

Реализация для этой записи пока не установлена.

<a id="sym-1771207"></a>

## cef::logging::ErrnoLogMessage::ErrnoLogMessage

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_logging.h, строка 699 · prototype

```
cef::logging::ErrnoLogMessage::ErrnoLogMessage(const ErrnoLogMessage &)
```

Явное объявление · строки 699–699

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1771208"></a>

## cef::logging::ErrnoLogMessage::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_logging.h, строка 700 · prototype

```
ErrnoLogMessage & cef::logging::ErrnoLogMessage::operator =(const ErrnoLogMessage &)
```

Явное объявление · строки 700–700

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1771209"></a>

## cef::logging::ErrnoLogMessage::~ErrnoLogMessage

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_logging.h, строка 703 · prototype

```
cef::logging::ErrnoLogMessage::~ErrnoLogMessage()
```

Комментарий исходника

```
Appends the error message before destructing the encapsulated class.
```

<a id="sym-1771210"></a>

## cef::logging::ErrnoLogMessage::stream

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_logging.h, строка 705 · function

```
std::ostream & cef::logging::ErrnoLogMessage::stream()
```

Возвращает результат log_message_.stream без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 705–705

```
705 Возвращает log_message_.stream()
```

<a id="sym-1771211"></a>

## operator <<

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_logging.h, строка 722 · prototype

```
std::ostream & operator <<(std::ostream & out,const wchar_t * wstr)
```

Комментарий исходника

```
These functions are provided as a convenience for logging, which is where we
use streams (it is against Google style to use streams in other places). It
is designed to allow you to emit non-ASCII Unicode strings to the log file,
which is normally ASCII. It is relatively slow, so try not to use it for
common cases. Non-ASCII characters will be converted to UTF-8 by these
operators.
```

<a id="sym-1771212"></a>

## operator <<

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_logging.h, строка 723 · function

```
std::ostream & operator <<(std::ostream & out,const std::wstring & wstr)
```

Границы Ctags · строки 723–725

```
724 Возвращает out << wstr.c_str()
```

<a id="sym-1771213"></a>

## operator <<

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_logging.h, строка 727 · prototype

```
std::ostream & operator <<(std::ostream & out,const char16_t * wstr)
```

[Разбор связанной реализации](symbols-1772.md#sym-1771214)

<a id="sym-1771214"></a>

## operator <<

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_logging.h, строка 729 · function

```
std::ostream & operator <<(std::ostream & out,const char16_t * wstr)
```

Границы Ctags · строки 729–731

```
730 Возвращает operator<<(out, reinterpret_cast<const wchar_t*>(wstr))
```

<a id="sym-1771215"></a>

## base::PlatformThreadRef::PlatformThreadRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_platform_thread.h, строка 70 · function

```
base::PlatformThreadRef::PlatformThreadRef()
```

AST · строки 70–70

```
70 Инициализирует — : id_(0)
70 Пустое тело функции.
```

<a id="sym-1771216"></a>

## base::PlatformThreadRef::PlatformThreadRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_platform_thread.h, строка 72 · function

```
base::PlatformThreadRef::PlatformThreadRef(RefType id)
```

AST · строки 72–72

```
72 Инициализирует — : id_(id)
72 Пустое тело функции.
```

<a id="sym-1771217"></a>

## base::PlatformThreadRef::operator ==

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_platform_thread.h, строка 74 · function

```
bool base::PlatformThreadRef::operator ==(PlatformThreadRef other) const
```

Результат определяет оператор == для левого операнда id_ и правого операнда other.id_.

AST · строки 74–74

```
74 Возвращает id_ == other.id_
```

<a id="sym-1771218"></a>

## base::PlatformThreadRef::is_null

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_platform_thread.h, строка 76 · function

```
bool base::PlatformThreadRef::is_null() const
```

Результат определяет оператор == для левого операнда id_ и правого операнда 0.

AST · строки 76–76

```
76 Возвращает id_ == 0
```

<a id="sym-1771219"></a>

## base::PlatformThread::CurrentId

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_platform_thread.h, строка 92 · function

```
PlatformThreadId base::PlatformThread::CurrentId()
```

Возвращает результат cef_get_current_platform_thread_id без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–94

```
93 Возвращает cef_get_current_platform_thread_id()
```

<a id="sym-1771220"></a>

## base::PlatformThread::CurrentRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_platform_thread.h, строка 100 · function

```
PlatformThreadRef base::PlatformThread::CurrentRef()
```

AST · строки 100–102

```
101 Возвращает PlatformThreadRef(cef_get_current_platform_thread_handle())
```

<a id="sym-1771221"></a>

## base::cef_subtle::RefCountedBase::HasOneRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_ref_counted.h, строка 60 · function

```
bool base::cef_subtle::RefCountedBase::HasOneRef() const
```

Результат определяет оператор == для левого операнда ref_count_ и правого операнда 1.

AST · строки 60–60

```
60 Возвращает ref_count_ == 1
```

<a id="sym-1771222"></a>

## base::cef_subtle::RefCountedBase::HasAtLeastOneRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_ref_counted.h, строка 61 · function

```
bool base::cef_subtle::RefCountedBase::HasAtLeastOneRef() const
```

Результат определяет оператор >= для левого операнда ref_count_ и правого операнда 1.

AST · строки 61–61

```
61 Возвращает ref_count_ >= 1
```

<a id="sym-1771223"></a>

## base::cef_subtle::RefCountedBase::RefCountedBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_ref_counted.h, строка 64 · function

```
base::cef_subtle::RefCountedBase::RefCountedBase(StartRefCountFromZeroTag)
```

AST · строки 64–68

```
65 Ветка препроцессора — #if DCHECK_IS_ON()
66   Вызывает thread_checker_.DetachFromThread()
```

<a id="sym-1771224"></a>

## base::cef_subtle::RefCountedBase::RefCountedBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_ref_counted.h, строка 70 · function

```
base::cef_subtle::RefCountedBase::RefCountedBase(StartRefCountFromOneTag)
```

AST · строки 70–75

```
70 Инициализирует — : ref_count_(1)
71 Ветка препроцессора — #if DCHECK_IS_ON()
72   Записывает в needs_adopt_ref_ значение true
73   Вызывает thread_checker_.DetachFromThread()
```

<a id="sym-1771225"></a>

## base::cef_subtle::RefCountedBase::RefCountedBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_ref_counted.h, строка 77 · prototype

```
base::cef_subtle::RefCountedBase::RefCountedBase(const RefCountedBase &)
```

Явное объявление · строки 77–77

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1771226"></a>

## base::cef_subtle::RefCountedBase::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_ref_counted.h, строка 78 · prototype

```
RefCountedBase & base::cef_subtle::RefCountedBase::operator =(const RefCountedBase &)
```

Явное объявление · строки 78–78

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1771227"></a>

## base::cef_subtle::RefCountedBase::~RefCountedBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_ref_counted.h, строка 80 · function

```
base::cef_subtle::RefCountedBase::~RefCountedBase()
```

AST · строки 80–84

```
81 Ветка препроцессора — #if DCHECK_IS_ON()
82   Операция — DCHECK(in_dtor_) << "RefCounted object deleted without calling Release()"
```

<a id="sym-1771228"></a>

## base::cef_subtle::RefCountedBase::AddRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_ref_counted.h, строка 86 · function

```
void base::cef_subtle::RefCountedBase::AddRef() const
```

AST · строки 86–99

```
87 Ветка препроцессора — #if DCHECK_IS_ON()
88   Вызывает DCHECK(!in_dtor_)
89   Операция — DCHECK(!needs_adopt_ref_) << "This RefCounted object is created with non-zero reference count." << " The first reference to such a object has to be made by AdoptRef or" << " MakeRefCounted."
93   Если (ref_count_ >= 1)
94     Вызывает DCHECK(CalledOnValidThread())
98 Вызывает AddRefImpl()
```

<a id="sym-1771229"></a>

## base::cef_subtle::RefCountedBase::Release

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_ref_counted.h, строка 102 · function

```
bool base::cef_subtle::RefCountedBase::Release() const
```

AST · строки 102–120

```
103 Вызывает ReleaseImpl()
105 Ветка препроцессора — #if DCHECK_IS_ON()
106   Вызывает DCHECK(!in_dtor_)
107   Если (ref_count_ == 0)
108     Записывает в in_dtor_ значение true
111   Если (ref_count_ >= 1)
112     Вызывает DCHECK(CalledOnValidThread())
114   Если (ref_count_ == 1)
115     Вызывает thread_checker_.DetachFromThread()
119 Возвращает ref_count_ == 0
```

<a id="sym-1771230"></a>

## base::cef_subtle::RefCountedBase::IsOnValidThread

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_ref_counted.h, строка 135 · function

```
bool base::cef_subtle::RefCountedBase::IsOnValidThread() const
```

AST · строки 135–141

```
136 Ветка препроцессора — #if DCHECK_IS_ON()
137   Возвращает ref_count_ <= 1 || CalledOnValidThread()
138   Ветка препроцессора — #else
139     Возвращает true
```

<a id="sym-1771231"></a>

## base::cef_subtle::RefCountedBase::Adopted

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_ref_counted.h, строка 147 · function

```
void base::cef_subtle::RefCountedBase::Adopted() const
```

AST · строки 147–152

```
148 Ветка препроцессора — #if DCHECK_IS_ON()
149   Вызывает DCHECK(needs_adopt_ref_)
150   Записывает в needs_adopt_ref_ значение false
```

<a id="sym-1771232"></a>

## base::cef_subtle::RefCountedBase::AddRefImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_ref_counted.h, строка 155 · prototype

```
void base::cef_subtle::RefCountedBase::AddRefImpl() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1772.md#sym-1771234) · [вариант 2](symbols-1775.md#sym-1774028) · [вариант 3](symbols-1777.md#sym-1776811)

Употребления имени в той же области · [строка 98](symbols-1772.md#sym-1771228) · [строка 98](symbols-1775.md#sym-1774022) · [строка 98](symbols-1777.md#sym-1776805)

<a id="sym-1771233"></a>

## base::cef_subtle::RefCountedBase::ReleaseImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_ref_counted.h, строка 156 · prototype

```
void base::cef_subtle::RefCountedBase::ReleaseImpl() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1772.md#sym-1771235) · [вариант 2](symbols-1775.md#sym-1774029) · [вариант 3](symbols-1777.md#sym-1776812)

Употребления имени в той же области · [строка 103](symbols-1772.md#sym-1771229) · [строка 103](symbols-1775.md#sym-1774023) · [строка 103](symbols-1777.md#sym-1776806)

<a id="sym-1771234"></a>

## base::cef_subtle::RefCountedBase::AddRefImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_ref_counted.h, строка 158 · function

```
void base::cef_subtle::RefCountedBase::AddRefImpl() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef CEF_INCLUDE_BASE_CEF_REF_COUNTED_H_
#if defined(USING_CHROMIUM_INCLUDES) → #else // !USING_CHROMIUM_INCLUDES
#if defined(ARCH_CPU_64_BITS) → #else
```

AST · строки 158–158

```
158 Операция — ++ref_count_
```

<a id="sym-1771235"></a>

## base::cef_subtle::RefCountedBase::ReleaseImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_ref_counted.h, строка 159 · function

```
void base::cef_subtle::RefCountedBase::ReleaseImpl() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef CEF_INCLUDE_BASE_CEF_REF_COUNTED_H_
#if defined(USING_CHROMIUM_INCLUDES) → #else // !USING_CHROMIUM_INCLUDES
#if defined(ARCH_CPU_64_BITS) → #else
```

AST · строки 159–159

```
159 Операция — --ref_count_
```

<a id="sym-1771236"></a>

## base::cef_subtle::RefCountedBase::CalledOnValidThread

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_ref_counted.h, строка 163 · prototype

```
bool base::cef_subtle::RefCountedBase::CalledOnValidThread() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1771237"></a>

## base::cef_subtle::RefCountedThreadSafeBase::HasOneRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_ref_counted.h, строка 179 · prototype

```
bool base::cef_subtle::RefCountedThreadSafeBase::HasOneRef() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1771238"></a>

## base::cef_subtle::RefCountedThreadSafeBase::HasAtLeastOneRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_ref_counted.h, строка 180 · prototype

```
bool base::cef_subtle::RefCountedThreadSafeBase::HasAtLeastOneRef() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1771239"></a>

## base::cef_subtle::RefCountedThreadSafeBase::RefCountedThreadSafeBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_ref_counted.h, строка 183 · function

```
base::cef_subtle::RefCountedThreadSafeBase::RefCountedThreadSafeBase(StartRefCountFromZeroTag)
```

AST · строки 183–183

```
183 Пустое тело функции.
```

<a id="sym-1771240"></a>

## base::cef_subtle::RefCountedThreadSafeBase::RefCountedThreadSafeBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_ref_counted.h, строка 184 · function

```
base::cef_subtle::RefCountedThreadSafeBase::RefCountedThreadSafeBase(StartRefCountFromOneTag)
```

AST · строки 184–189

```
185 Инициализирует — : ref_count_(1)
186 Ветка препроцессора — #if DCHECK_IS_ON()
187   Записывает в needs_adopt_ref_ значение true
```

<a id="sym-1771241"></a>

## base::cef_subtle::RefCountedThreadSafeBase::RefCountedThreadSafeBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_ref_counted.h, строка 191 · prototype

```
base::cef_subtle::RefCountedThreadSafeBase::RefCountedThreadSafeBase(const RefCountedThreadSafeBase &)
```

Явное объявление · строки 191–191

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1771242"></a>

## base::cef_subtle::RefCountedThreadSafeBase::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_ref_counted.h, строка 192 · prototype

```
RefCountedThreadSafeBase & base::cef_subtle::RefCountedThreadSafeBase::operator =(const RefCountedThreadSafeBase &)
```

Явное объявление · строки 192–192

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1771243"></a>

## base::cef_subtle::RefCountedThreadSafeBase::~RefCountedThreadSafeBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_ref_counted.h, строка 195 · prototype

```
base::cef_subtle::RefCountedThreadSafeBase::~RefCountedThreadSafeBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-1771244"></a>

## base::cef_subtle::RefCountedThreadSafeBase::~RefCountedThreadSafeBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_ref_counted.h, строка 197 · prototype

```
base::cef_subtle::RefCountedThreadSafeBase::~RefCountedThreadSafeBase()
```

Явное объявление · строки 197–197

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1771245"></a>

## base::cef_subtle::RefCountedThreadSafeBase::Release

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_ref_counted.h, строка 205 · function

```
bool base::cef_subtle::RefCountedThreadSafeBase::Release() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef CEF_INCLUDE_BASE_CEF_REF_COUNTED_H_
#if defined(USING_CHROMIUM_INCLUDES) → #else // !USING_CHROMIUM_INCLUDES
#if defined(ARCH_CPU_X86_FAMILY)
```

Возвращает результат ReleaseImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–205

```
205 Возвращает ReleaseImpl()
```

<a id="sym-1771246"></a>

## base::cef_subtle::RefCountedThreadSafeBase::AddRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_ref_counted.h, строка 206 · function

```
void base::cef_subtle::RefCountedThreadSafeBase::AddRef() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef CEF_INCLUDE_BASE_CEF_REF_COUNTED_H_
#if defined(USING_CHROMIUM_INCLUDES) → #else // !USING_CHROMIUM_INCLUDES
#if defined(ARCH_CPU_X86_FAMILY)
```

Передаёт управление AddRefImpl без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 206–206

```
206 Вызывает AddRefImpl()
```

<a id="sym-1771247"></a>

## base::cef_subtle::RefCountedThreadSafeBase::AddRefWithCheck

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_ref_counted.h, строка 207 · function

```
void base::cef_subtle::RefCountedThreadSafeBase::AddRefWithCheck() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef CEF_INCLUDE_BASE_CEF_REF_COUNTED_H_
#if defined(USING_CHROMIUM_INCLUDES) → #else // !USING_CHROMIUM_INCLUDES
#if defined(ARCH_CPU_X86_FAMILY)
```

Передаёт управление AddRefWithCheckImpl без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 207–207

```
207 Вызывает AddRefWithCheckImpl()
```

<a id="sym-1771248"></a>

## base::cef_subtle::RefCountedThreadSafeBase::Release

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_ref_counted.h, строка 210 · prototype

```
bool base::cef_subtle::RefCountedThreadSafeBase::Release() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1772.md#sym-1771245) · [вариант 2](symbols-1775.md#sym-1774039) · [вариант 3](symbols-1777.md#sym-1776822)

Комментарий исходника

```
Returns true if the object should self-delete.
```

<a id="sym-1771249"></a>

## base::cef_subtle::RefCountedThreadSafeBase::AddRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_ref_counted.h, строка 211 · prototype

```
void base::cef_subtle::RefCountedThreadSafeBase::AddRef() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1772.md#sym-1771246) · [вариант 2](symbols-1775.md#sym-1774040) · [вариант 3](symbols-1777.md#sym-1776823)

<a id="sym-1771250"></a>

## base::cef_subtle::RefCountedThreadSafeBase::AddRefWithCheck

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_ref_counted.h, строка 212 · prototype

```
void base::cef_subtle::RefCountedThreadSafeBase::AddRefWithCheck() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1772.md#sym-1771247) · [вариант 2](symbols-1775.md#sym-1774041) · [вариант 3](symbols-1777.md#sym-1776824)

<a id="sym-1771251"></a>

## base::cef_subtle::RefCountedThreadSafeBase::Adopted

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_ref_counted.h, строка 219 · function

```
void base::cef_subtle::RefCountedThreadSafeBase::Adopted() const
```

AST · строки 219–224

```
220 Ветка препроцессора — #if DCHECK_IS_ON()
221   Вызывает DCHECK(needs_adopt_ref_)
222   Записывает в needs_adopt_ref_ значение false
```

<a id="sym-1771252"></a>

## base::cef_subtle::RefCountedThreadSafeBase::AddRefImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_ref_counted.h, строка 226 · function

```
ALWAYS_INLINE void base::cef_subtle::RefCountedThreadSafeBase::AddRefImpl() const
```

AST · строки 226–235

```
227 Ветка препроцессора — #if DCHECK_IS_ON()
228   Вызывает DCHECK(!in_dtor_)
229   Операция — DCHECK(!needs_adopt_ref_) << "This RefCounted object is created with non-zero reference count." << " The first reference to such a object has to be made by AdoptRef or" << " MakeRefCounted."
234 Вызывает ref_count_.Increment()
```

<a id="sym-1771253"></a>

## base::cef_subtle::RefCountedThreadSafeBase::AddRefWithCheckImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_ref_counted.h, строка 237 · function

```
ALWAYS_INLINE void base::cef_subtle::RefCountedThreadSafeBase::AddRefWithCheckImpl() const
```

AST · строки 237–246

```
238 Ветка препроцессора — #if DCHECK_IS_ON()
239   Вызывает DCHECK(!in_dtor_)
240   Операция — DCHECK(!needs_adopt_ref_) << "This RefCounted object is created with non-zero reference count." << " The first reference to such a object has to be made by AdoptRef or" << " MakeRefCounted."
245 Вызывает CHECK(ref_count_.Increment() > 0)
```

<a id="sym-1771254"></a>

## base::cef_subtle::RefCountedThreadSafeBase::ReleaseImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_ref_counted.h, строка 248 · function

```
ALWAYS_INLINE bool base::cef_subtle::RefCountedThreadSafeBase::ReleaseImpl() const
```

AST · строки 248–260

```
249 Ветка препроцессора — #if DCHECK_IS_ON()
250   Вызывает DCHECK(!in_dtor_)
251   Вызывает DCHECK(!ref_count_.IsZero())
253 Если (!ref_count_.Decrement())
254   Ветка препроцессора — #if DCHECK_IS_ON()
255     Записывает в in_dtor_ значение true
257   Возвращает true
259 Возвращает false
```

<a id="sym-1771255"></a>

## base::cef_subtle::ScopedAllowCrossThreadRefCountAccess::ScopedAllowCrossThreadRefCountAccess

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_ref_counted.h, строка 282 · prototype

```
base::cef_subtle::ScopedAllowCrossThreadRefCountAccess::ScopedAllowCrossThreadRefCountAccess()
```

Реализация для этой записи пока не установлена.

<a id="sym-1771256"></a>

## base::cef_subtle::ScopedAllowCrossThreadRefCountAccess::~ScopedAllowCrossThreadRefCountAccess

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_ref_counted.h, строка 283 · prototype

```
base::cef_subtle::ScopedAllowCrossThreadRefCountAccess::~ScopedAllowCrossThreadRefCountAccess()
```

Реализация для этой записи пока не установлена.

<a id="sym-1771257"></a>

## base::DefaultRefCountedTraits::Destruct

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_ref_counted.h, строка 328 · function

```
void base::DefaultRefCountedTraits::Destruct(const T * x)
```

AST · строки 328–330

```
329 Вызывает RefCounted<T, DefaultRefCountedTraits>::DeleteInternal(x)
```

<a id="sym-1771258"></a>

## base::RefCounted::RefCounted

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_ref_counted.h, строка 367 · function

```
base::RefCounted::RefCounted()
```

AST · строки 367–367

```
367 Инициализирует — : cef_subtle::RefCountedBase(T::kRefCountPreference)
367 Пустое тело функции.
```

<a id="sym-1771259"></a>

## base::RefCounted::RefCounted

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_ref_counted.h, строка 369 · prototype

```
base::RefCounted::RefCounted(const RefCounted &)
```

Явное объявление · строки 369–369

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1771260"></a>

## base::RefCounted::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_ref_counted.h, строка 370 · prototype

```
RefCounted & base::RefCounted::operator =(const RefCounted &)
```

Явное объявление · строки 370–370

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1771261"></a>

## base::RefCounted::AddRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_ref_counted.h, строка 372 · function

```
void base::RefCounted::AddRef() const
```

Передаёт управление cef_subtle::RefCountedBase::AddRef без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 372–372

```
372 Вызывает cef_subtle::RefCountedBase::AddRef()
```

<a id="sym-1771262"></a>

## base::RefCounted::Release

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_ref_counted.h, строка 374 · function

```
void base::RefCounted::Release() const
```

AST · строки 374–383

```
375 Если (cef_subtle::RefCountedBase::Release())
379   Вызывает ANALYZER_SKIP_THIS_PATH()
381   Вызывает Traits::Destruct(static_cast<const T*>(this))
```

<a id="sym-1771263"></a>

## base::RefCounted::~RefCounted

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_ref_counted.h, строка 386 · prototype

```
base::RefCounted::~RefCounted()
```

Явное объявление · строки 386–386

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1771264"></a>

## base::RefCounted::DeleteInternal

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_ref_counted.h, строка 391 · function

```
void base::RefCounted::DeleteInternal(const U * x)
```

AST · строки 391–393

```
392 Операция — delete x
```

<a id="sym-1771265"></a>

## base::DefaultRefCountedThreadSafeTraits::Destruct

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_ref_counted.h, строка 406 · function

```
void base::DefaultRefCountedThreadSafeTraits::Destruct(const T * x)
```

AST · строки 406–412

```
410 Вызывает RefCountedThreadSafe<T, DefaultRefCountedThreadSafeTraits>::DeleteInternal( x)
```

<a id="sym-1771266"></a>

## base::RefCountedThreadSafe::RefCountedThreadSafe

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_ref_counted.h, строка 441 · function

```
base::RefCountedThreadSafe::RefCountedThreadSafe()
```

AST · строки 441–442

```
442 Инициализирует — : cef_subtle::RefCountedThreadSafeBase(T::kRefCountPreference)
442 Пустое тело функции.
```

<a id="sym-1771267"></a>

## base::RefCountedThreadSafe::RefCountedThreadSafe

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_ref_counted.h, строка 444 · prototype

```
base::RefCountedThreadSafe::RefCountedThreadSafe(const RefCountedThreadSafe &)
```

Явное объявление · строки 444–444

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1771268"></a>

## base::RefCountedThreadSafe::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_ref_counted.h, строка 445 · prototype

```
RefCountedThreadSafe & base::RefCountedThreadSafe::operator =(const RefCountedThreadSafe &)
```

Явное объявление · строки 445–445

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1771269"></a>

## base::RefCountedThreadSafe::AddRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_ref_counted.h, строка 447 · function

```
void base::RefCountedThreadSafe::AddRef() const
```

Передаёт управление AddRefImpl с аргументами T::kRefCountPreference. Сам вызов записан как отдельная инструкция.

AST · строки 447–447

```
447 Вызывает AddRefImpl(T::kRefCountPreference)
```

<a id="sym-1771270"></a>

## base::RefCountedThreadSafe::Release

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_ref_counted.h, строка 449 · function

```
void base::RefCountedThreadSafe::Release() const
```

AST · строки 449–454

```
450 Если (cef_subtle::RefCountedThreadSafeBase::Release())
451   Вызывает ANALYZER_SKIP_THIS_PATH()
452   Вызывает Traits::Destruct(static_cast<const T*>(this))
```

<a id="sym-1771271"></a>

## base::RefCountedThreadSafe::~RefCountedThreadSafe

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_ref_counted.h, строка 457 · prototype

```
base::RefCountedThreadSafe::~RefCountedThreadSafe()
```

Явное объявление · строки 457–457

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1771272"></a>

## base::RefCountedThreadSafe::DeleteInternal

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_ref_counted.h, строка 462 · function

```
void base::RefCountedThreadSafe::DeleteInternal(const U * x)
```

AST · строки 462–464

```
463 Операция — delete x
```

<a id="sym-1771273"></a>

## base::RefCountedThreadSafe::AddRefImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_ref_counted.h, строка 466 · function

```
void base::RefCountedThreadSafe::AddRefImpl(cef_subtle::StartRefCountFromZeroTag) const
```

Передаёт управление cef_subtle::RefCountedThreadSafeBase::AddRef без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 466–468

```
467 Вызывает cef_subtle::RefCountedThreadSafeBase::AddRef()
```

<a id="sym-1771274"></a>

## base::RefCountedThreadSafe::AddRefImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_ref_counted.h, строка 470 · function

```
void base::RefCountedThreadSafe::AddRefImpl(cef_subtle::StartRefCountFromOneTag) const
```

Передаёт управление cef_subtle::RefCountedThreadSafeBase::AddRefWithCheck без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 470–472

```
471 Вызывает cef_subtle::RefCountedThreadSafeBase::AddRefWithCheck()
```

<a id="sym-1771275"></a>

## base::RefCountedData::RefCountedData

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_ref_counted.h, строка 483 · function

```
base::RefCountedData::RefCountedData()
```

AST · строки 483–483

```
483 Инициализирует — : data()
483 Пустое тело функции.
```

<a id="sym-1771276"></a>

## base::RefCountedData::RefCountedData

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_ref_counted.h, строка 484 · function

```
base::RefCountedData::RefCountedData(const T & in_value)
```

AST · строки 484–484

```
484 Инициализирует — : data(in_value)
484 Пустое тело функции.
```

<a id="sym-1771277"></a>

## base::RefCountedData::RefCountedData

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_ref_counted.h, строка 485 · function

```
base::RefCountedData::RefCountedData(T && in_value)
```

AST · строки 485–485

```
485 Инициализирует — : data(std::move(in_value))
485 Пустое тело функции.
```

<a id="sym-1771278"></a>

## base::RefCountedData::RefCountedData

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_ref_counted.h, строка 487 · function

```
base::RefCountedData::RefCountedData(std::in_place_t,Args &&...args)
```

AST · строки 487–488

```
488 Инициализирует — : data(std::forward<Args>(args)...)
488 Пустое тело функции.
```

<a id="sym-1771279"></a>

## base::RefCountedData::~RefCountedData

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_ref_counted.h, строка 494 · prototype

```
base::RefCountedData::~RefCountedData()
```

Явное объявление · строки 494–494

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1771280"></a>

## base::operator ==

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_ref_counted.h, строка 498 · function

```
bool base::operator ==(const RefCountedData<T> & lhs,const RefCountedData<T> & rhs)
```

Результат определяет оператор == для левого операнда lhs.data и правого операнда rhs.data.

AST · строки 498–500

```
499 Возвращает lhs.data == rhs.data
```

<a id="sym-1771281"></a>

## base::operator !=

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_ref_counted.h, строка 503 · function

```
bool base::operator !=(const RefCountedData<T> & lhs,const RefCountedData<T> & rhs)
```

AST · строки 503–505

```
504 Возвращает !(lhs == rhs)
```

<a id="sym-1771282"></a>

## base::AdoptRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_scoped_refptr.h, строка 64 · prototype

```
scoped_refptr<T> base::AdoptRef(T * t)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1772.md#sym-1771286) · [вариант 2](symbols-1775.md#sym-1774080) · [вариант 3](symbols-1777.md#sym-1776863)

<a id="sym-1771283"></a>

## base::cef_subtle::IsRefCountPreferenceOverridden

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_scoped_refptr.h, строка 79 · function

```
bool base::cef_subtle::IsRefCountPreferenceOverridden(const T *,const RefCounted<U,V> *)
```

AST · строки 79–83

```
81 Возвращает !std::is_same<std::decay_t<decltype(T::kRefCountPreference)>, std::decay_t<decltype(U::kRefCountPreference)>>::value
```

<a id="sym-1771284"></a>

## base::cef_subtle::IsRefCountPreferenceOverridden

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_scoped_refptr.h, строка 86 · function

```
bool base::cef_subtle::IsRefCountPreferenceOverridden(const T *,const RefCountedThreadSafe<U,V> *)
```

AST · строки 86–91

```
89 Возвращает !std::is_same<std::decay_t<decltype(T::kRefCountPreference)>, std::decay_t<decltype(U::kRefCountPreference)>>::value
```

<a id="sym-1771285"></a>

## base::cef_subtle::IsRefCountPreferenceOverridden

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_scoped_refptr.h, строка 93 · function

```
bool base::cef_subtle::IsRefCountPreferenceOverridden(...)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 93–95

```
94 Возвращает false
```

<a id="sym-1771286"></a>

## base::AdoptRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_scoped_refptr.h, строка 103 · function

```
scoped_refptr<T> base::AdoptRef(T * obj)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef CEF_INCLUDE_BASE_CEF_SCOPED_REFPTR_H_
#if defined(USING_CHROMIUM_INCLUDES) → #else // !USING_CHROMIUM_INCLUDES
```

AST · строки 103–112

```
104 Операция — using Tag = std::decay_t<decltype(T::kRefCountPreference)>;
105 Операция — static_assert(std::is_same<cef_subtle::StartRefCountFromOneTag, Tag>::value, "Use AdoptRef only if the reference count starts from one.");
108 Вызывает DCHECK(obj)
109 Вызывает DCHECK(obj->HasOneRef())
110 Вызывает obj->Adopted()
111 Возвращает scoped_refptr<T>(obj, cef_subtle::kAdoptRefTag)
```

<a id="sym-1771287"></a>

## base::cef_subtle::AdoptRefIfNeeded

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_scoped_refptr.h, строка 117 · function

```
scoped_refptr<T> base::cef_subtle::AdoptRefIfNeeded(T * obj,StartRefCountFromZeroTag)
```

AST · строки 117–119

```
118 Возвращает scoped_refptr<T>(obj)
```

<a id="sym-1771288"></a>

## base::cef_subtle::AdoptRefIfNeeded

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_scoped_refptr.h, строка 122 · function

```
scoped_refptr<T> base::cef_subtle::AdoptRefIfNeeded(T * obj,StartRefCountFromOneTag)
```

Возвращает результат AdoptRef с аргументами obj. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–124

```
123 Возвращает AdoptRef(obj)
```

<a id="sym-1771289"></a>

## base::MakeRefCounted

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_scoped_refptr.h, строка 131 · function

```
scoped_refptr<T> base::MakeRefCounted(Args &&...args)
```

AST · строки 131–134

```
132 Объявляет — T* obj = new T(std::forward<Args>(args)...);
133 Возвращает cef_subtle::AdoptRefIfNeeded(obj, T::kRefCountPreference)
```

<a id="sym-1771290"></a>

## base::WrapRefCounted

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_scoped_refptr.h, строка 139 · function

```
scoped_refptr<T> base::WrapRefCounted(T * t)
```

AST · строки 139–141

```
140 Возвращает scoped_refptr<T>(t)
```

<a id="sym-1771291"></a>

## scoped_refptr::scoped_refptr

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_scoped_refptr.h, строка 220 · prototype

```
scoped_refptr::scoped_refptr()
```

Явное объявление · строки 220–220

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1771292"></a>

## scoped_refptr::scoped_refptr

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_scoped_refptr.h, строка 223 · function

```
scoped_refptr::scoped_refptr(std::nullptr_t)
```

AST · строки 223–223

```
223 Пустое тело функции.
```

<a id="sym-1771293"></a>

## scoped_refptr::scoped_refptr

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_scoped_refptr.h, строка 231 · function

```
scoped_refptr::scoped_refptr(T * p)
```

AST · строки 231–235

```
231 Инициализирует — : ptr_(p)
232 Если (ptr_)
233   Вызывает AddRef(ptr_)
```

<a id="sym-1771294"></a>

## scoped_refptr::scoped_refptr

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_scoped_refptr.h, строка 239 · function

```
scoped_refptr::scoped_refptr(const scoped_refptr & r)
```

AST · строки 239–239

```
239 Инициализирует — : scoped_refptr(r.ptr_)
239 Пустое тело функции.
```

<a id="sym-1771295"></a>

## scoped_refptr::scoped_refptr

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_scoped_refptr.h, строка 245 · function

```
scoped_refptr::scoped_refptr(const scoped_refptr<U> & r)
```

AST · строки 245–245

```
245 Инициализирует — : scoped_refptr(r.ptr_)
245 Пустое тело функции.
```

<a id="sym-1771296"></a>

## scoped_refptr::scoped_refptr

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_scoped_refptr.h, строка 249 · function

```
scoped_refptr::scoped_refptr(scoped_refptr && r)
```

AST · строки 249–249

```
249 Инициализирует — : ptr_(r.ptr_)
249 Записывает в r.ptr_ значение nullptr
```

<a id="sym-1771297"></a>

## scoped_refptr::scoped_refptr

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_scoped_refptr.h, строка 255 · function

```
scoped_refptr::scoped_refptr(scoped_refptr<U> && r)
```

AST · строки 255–257

```
255 Инициализирует — : ptr_(r.ptr_)
256 Записывает в r.ptr_ значение nullptr
```

<a id="sym-1771298"></a>

## scoped_refptr::~scoped_refptr

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_scoped_refptr.h, строка 259 · function

```
scoped_refptr::~scoped_refptr()
```

AST · строки 259–268

```
260 Операция — static_assert(!base::cef_subtle::IsRefCountPreferenceOverridden( static_cast<T*>(nullptr), static_cast<T*>(nullptr)), "It's unsafe to override the ref count preference." " Please remove REQUIRE_ADOPTION_FOR_REFCOUNTED_TYPE" " from subclasses.");
265 Если (ptr_)
266   Вызывает Release(ptr_)
```

<a id="sym-1771299"></a>

## scoped_refptr::get

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_scoped_refptr.h, строка 270 · function

```
T * scoped_refptr::get() const
```

AST · строки 270–270

```
270 Возвращает ptr_
```

<a id="sym-1771300"></a>

## scoped_refptr::operator *

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_scoped_refptr.h, строка 272 · function

```
T & scoped_refptr::operator *() const
```

Границы Ctags · строки 272–275

```
273 Вызывает DCHECK(ptr_)
274 Возвращает *ptr_
```

<a id="sym-1771301"></a>

## scoped_refptr::operator ->

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_scoped_refptr.h, строка 277 · function

```
T * scoped_refptr::operator ->() const
```

AST · строки 277–280

```
278 Вызывает DCHECK(ptr_)
279 Возвращает ptr_
```

<a id="sym-1771302"></a>

## scoped_refptr::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_scoped_refptr.h, строка 282 · function

```
scoped_refptr & scoped_refptr::operator =(std::nullptr_t)
```

Границы Ctags · строки 282–285

```
283 Вызывает reset()
284 Возвращает *this
```

<a id="sym-1771303"></a>

## scoped_refptr::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_scoped_refptr.h, строка 287 · function

```
scoped_refptr & scoped_refptr::operator =(T * p)
```

Границы Ctags · строки 287–287

```
287 Возвращает *this = scoped_refptr(p)
```

<a id="sym-1771304"></a>

## scoped_refptr::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_scoped_refptr.h, строка 290 · function

```
scoped_refptr & scoped_refptr::operator =(scoped_refptr r)
```

Границы Ctags · строки 290–293

```
291 Вызывает swap(r)
292 Возвращает *this
```

<a id="sym-1771305"></a>

## scoped_refptr::reset

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_scoped_refptr.h, строка 297 · function

```
void scoped_refptr::reset()
```

AST · строки 297–297

```
297 Вызывает scoped_refptr().swap(*this)
```

<a id="sym-1771306"></a>

## scoped_refptr::release

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_scoped_refptr.h, строка 301 · prototype

```
T * scoped_refptr::release()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1772.md#sym-1771315) · [вариант 2](symbols-1775.md#sym-1774109) · [вариант 3](symbols-1777.md#sym-1776892)

Комментарий исходника

```
Returns the owned pointer (if any), releasing ownership to the caller. The
caller is responsible for managing the lifetime of the reference.
```

<a id="sym-1771307"></a>

## scoped_refptr::swap

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_scoped_refptr.h, строка 303 · function

```
void scoped_refptr::swap(scoped_refptr & r)
```

Передаёт управление std::swap с аргументами ptr_, r.ptr_. Сам вызов записан как отдельная инструкция.

AST · строки 303–303

```
303 Вызывает std::swap(ptr_, r.ptr_)
```

<a id="sym-1771308"></a>

## scoped_refptr::operator bool

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_scoped_refptr.h, строка 305 · function

```
scoped_refptr::operator bool() const
```

Результат определяет оператор != для левого операнда ptr_ и правого операнда nullptr.

Границы Ctags · строки 305–305

```
305 Возвращает ptr_ != nullptr
```

<a id="sym-1771309"></a>

## scoped_refptr::operator ==

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_scoped_refptr.h, строка 308 · function

```
bool scoped_refptr::operator ==(const scoped_refptr<U> & rhs) const
```

AST · строки 308–310

```
309 Возвращает ptr_ == rhs.get()
```

<a id="sym-1771310"></a>

## scoped_refptr::operator !=

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_scoped_refptr.h, строка 313 · function

```
bool scoped_refptr::operator !=(const scoped_refptr<U> & rhs) const
```

AST · строки 313–315

```
314 Возвращает !operator==(rhs)
```

<a id="sym-1771311"></a>

## scoped_refptr::operator <

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_scoped_refptr.h, строка 318 · function

```
bool scoped_refptr::operator <(const scoped_refptr<U> & rhs) const
```

AST · строки 318–320

```
319 Возвращает ptr_ < rhs.get()
```

<a id="sym-1771312"></a>

## scoped_refptr::scoped_refptr

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_scoped_refptr.h, строка 335 · function

```
scoped_refptr::scoped_refptr(T * p,base::cef_subtle::AdoptRefTag)
```

AST · строки 335–335

```
335 Инициализирует — : ptr_(p)
335 Пустое тело функции.
```

<a id="sym-1771313"></a>

## scoped_refptr::AddRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_scoped_refptr.h, строка 345 · prototype

```
void scoped_refptr::AddRef(T * ptr)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1772.md#sym-1771316) · [вариант 2](symbols-1775.md#sym-1774110) · [вариант 3](symbols-1777.md#sym-1776893)

Комментарий исходника

```
Non-inline helpers to allow:
class Opaque;
extern template class scoped_refptr<Opaque>;
Otherwise the compiler will complain that Opaque is an incomplete type.
```

<a id="sym-1771314"></a>

## scoped_refptr::Release

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_scoped_refptr.h, строка 346 · prototype

```
void scoped_refptr::Release(T * ptr)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1772.md#sym-1771317) · [вариант 2](symbols-1775.md#sym-1774111) · [вариант 3](symbols-1777.md#sym-1776894)

Употребления имени в той же области · [строка 266](symbols-1772.md#sym-1771298) · [строка 266](symbols-1775.md#sym-1774092) · [строка 266](symbols-1777.md#sym-1776875)

<a id="sym-1771315"></a>

## scoped_refptr::release

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_scoped_refptr.h, строка 350 · function

```
T * scoped_refptr::release()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef CEF_INCLUDE_BASE_CEF_SCOPED_REFPTR_H_
#if defined(USING_CHROMIUM_INCLUDES) → #else // !USING_CHROMIUM_INCLUDES
```

AST · строки 350–354

```
351 Объявляет — T* ptr = ptr_;
352 Записывает в ptr_ значение nullptr
353 Возвращает ptr
```

<a id="sym-1771316"></a>

## scoped_refptr::AddRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_scoped_refptr.h, строка 358 · function

```
void scoped_refptr::AddRef(T * ptr)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef CEF_INCLUDE_BASE_CEF_SCOPED_REFPTR_H_
#if defined(USING_CHROMIUM_INCLUDES) → #else // !USING_CHROMIUM_INCLUDES
```

Передаёт управление ptr->AddRef без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 358–360

```
359 Вызывает ptr->AddRef()
```

<a id="sym-1771317"></a>

## scoped_refptr::Release

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_scoped_refptr.h, строка 364 · function

```
void scoped_refptr::Release(T * ptr)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef CEF_INCLUDE_BASE_CEF_SCOPED_REFPTR_H_
#if defined(USING_CHROMIUM_INCLUDES) → #else // !USING_CHROMIUM_INCLUDES
```

Передаёт управление ptr->Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 364–366

```
365 Вызывает ptr->Release()
```

<a id="sym-1771318"></a>

## operator ==

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_scoped_refptr.h, строка 369 · function

```
bool operator ==(const scoped_refptr<T> & lhs,const U * rhs)
```

AST · строки 369–371

```
370 Возвращает lhs.get() == rhs
```

<a id="sym-1771319"></a>

## operator ==

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_scoped_refptr.h, строка 374 · function

```
bool operator ==(const T * lhs,const scoped_refptr<U> & rhs)
```

AST · строки 374–376

```
375 Возвращает lhs == rhs.get()
```

<a id="sym-1771320"></a>

## operator ==

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_scoped_refptr.h, строка 379 · function

```
bool operator ==(const scoped_refptr<T> & lhs,std::nullptr_t null)
```

AST · строки 379–381

```
380 Возвращает !static_cast<bool>(lhs)
```

<a id="sym-1771321"></a>

## operator ==

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_scoped_refptr.h, строка 384 · function

```
bool operator ==(std::nullptr_t null,const scoped_refptr<T> & rhs)
```

AST · строки 384–386

```
385 Возвращает !static_cast<bool>(rhs)
```

<a id="sym-1771322"></a>

## operator !=

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_scoped_refptr.h, строка 389 · function

```
bool operator !=(const scoped_refptr<T> & lhs,const U * rhs)
```

AST · строки 389–391

```
390 Возвращает !operator==(lhs, rhs)
```

<a id="sym-1771323"></a>

## operator !=

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_scoped_refptr.h, строка 394 · function

```
bool operator !=(const T * lhs,const scoped_refptr<U> & rhs)
```

AST · строки 394–396

```
395 Возвращает !operator==(lhs, rhs)
```

<a id="sym-1771324"></a>

## operator !=

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_scoped_refptr.h, строка 399 · function

```
bool operator !=(const scoped_refptr<T> & lhs,std::nullptr_t null)
```

AST · строки 399–401

```
400 Возвращает !operator==(lhs, null)
```

<a id="sym-1771325"></a>

## operator !=

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_scoped_refptr.h, строка 404 · function

```
bool operator !=(std::nullptr_t null,const scoped_refptr<T> & rhs)
```

AST · строки 404–406

```
405 Возвращает !operator==(null, rhs)
```

<a id="sym-1771326"></a>

## operator <<

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_scoped_refptr.h, строка 409 · function

```
std::ostream & operator <<(std::ostream & out,const scoped_refptr<T> & p)
```

Границы Ctags · строки 409–411

```
410 Возвращает out << p.get()
```

<a id="sym-1771327"></a>

## swap

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_scoped_refptr.h, строка 414 · function

```
void swap(scoped_refptr<T> & lhs,scoped_refptr<T> & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 414–416

```
415 Вызывает lhs.swap(rhs)
```

<a id="sym-1771328"></a>

## base::cef_internal::ThreadCheckerDoNothing::CalledOnValidThread

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_thread_checker.h, строка 70 · function

```
bool base::cef_internal::ThreadCheckerDoNothing::CalledOnValidThread() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 70–70

```
70 Возвращает true
```

<a id="sym-1771329"></a>

## base::cef_internal::ThreadCheckerDoNothing::DetachFromThread

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_thread_checker.h, строка 72 · function

```
void base::cef_internal::ThreadCheckerDoNothing::DetachFromThread()
```

AST · строки 72–72

```
72 Пустое тело функции.
```

<a id="sym-1771330"></a>

## cef_trace_event::CefTraceEndOnScopeClose::CefTraceEndOnScopeClose

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_trace_event.h, строка 369 · function

```
cef_trace_event::CefTraceEndOnScopeClose::CefTraceEndOnScopeClose(const char * category,const char * name)
```

AST · строки 369–370

```
370 Инициализирует — : category_(category), name_(name)
370 Пустое тело функции.
```

<a id="sym-1771331"></a>

## cef_trace_event::CefTraceEndOnScopeClose::~CefTraceEndOnScopeClose

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_trace_event.h, строка 371 · function

```
cef_trace_event::CefTraceEndOnScopeClose::~CefTraceEndOnScopeClose()
```

Передаёт управление cef_trace_event_end с аргументами category_, name_, NULL, 0, NULL, 0. Сам вызов записан как отдельная инструкция.

AST · строки 371–373

```
372 Вызывает cef_trace_event_end(category_, name_, NULL, 0, NULL, 0)
```

<a id="sym-1771332"></a>

## base::DispatchToMethodImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_tuple.h, строка 89 · function

```
void base::DispatchToMethodImpl(const ObjT & obj,Method method,Tuple && args,std::index_sequence<Ns...>)
```

AST с фрагментами · строки 89–94

```
93 Вызывает (obj->*method)(std::get<Ns>(std::forward<Tuple>(args))...)
```

<a id="sym-1771333"></a>

## base::DispatchToMethod

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_tuple.h, строка 97 · function

```
void base::DispatchToMethod(const ObjT & obj,Method method,Tuple && args)
```

AST · строки 97–101

```
98 Объявляет — constexpr size_t size = std::tuple_size<std::decay_t<Tuple>>::value;
99 Вызывает DispatchToMethodImpl(obj, method, std::forward<Tuple>(args), std::make_index_sequence<size>())
```

<a id="sym-1771334"></a>

## base::DispatchToFunctionImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_tuple.h, строка 106 · function

```
void base::DispatchToFunctionImpl(Function function,Tuple && args,std::index_sequence<Ns...>)
```

AST · строки 106–110

```
109 Вызывает (*function)(std::get<Ns>(std::forward<Tuple>(args))...)
```

<a id="sym-1771335"></a>

## base::DispatchToFunction

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_tuple.h, строка 113 · function

```
void base::DispatchToFunction(Function function,Tuple && args)
```

AST · строки 113–117

```
114 Объявляет — constexpr size_t size = std::tuple_size<std::decay_t<Tuple>>::value;
115 Вызывает DispatchToFunctionImpl(function, std::forward<Tuple>(args), std::make_index_sequence<size>())
```

<a id="sym-1771336"></a>

## base::DispatchToMethodImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_tuple.h, строка 127 · function

```
void base::DispatchToMethodImpl(const ObjT & obj,Method method,InTuple && in,OutTuple * out,std::index_sequence<InNs...>,std::index_sequence<OutNs...>)
```

AST с фрагментами · строки 127–135

```
133 Вызывает (obj->*method)(std::get<InNs>(std::forward<InTuple>(in))..., &std::get<OutNs>(*out)...)
```

<a id="sym-1771337"></a>

## base::DispatchToMethod

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_tuple.h, строка 138 · function

```
void base::DispatchToMethod(const ObjT & obj,Method method,InTuple && in,OutTuple * out)
```

AST · строки 138–147

```
142 Объявляет — constexpr size_t in_size = std::tuple_size<std::decay_t<InTuple>>::value;
143 Объявляет — constexpr size_t out_size = std::tuple_size<OutTuple>::value;
144 Вызывает DispatchToMethodImpl(obj, method, std::forward<InTuple>(in), out, std::make_index_sequence<in_size>(), std::make_index_sequence<out_size>())
```

<a id="sym-1771338"></a>

## base::cef_internal::WeakReference::Flag::Flag

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_weak_ptr.h, строка 136 · prototype

```
base::cef_internal::WeakReference::Flag::Flag()
```

Реализация для этой записи пока не установлена.

<a id="sym-1771339"></a>

## base::cef_internal::WeakReference::Flag::Invalidate

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_weak_ptr.h, строка 138 · prototype

```
void base::cef_internal::WeakReference::Flag::Invalidate()
```

Реализация для этой записи пока не установлена.

<a id="sym-1771340"></a>

## base::cef_internal::WeakReference::Flag::IsValid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_weak_ptr.h, строка 139 · prototype

```
bool base::cef_internal::WeakReference::Flag::IsValid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1771341"></a>

## base::cef_internal::WeakReference::Flag::MaybeValid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_weak_ptr.h, строка 141 · prototype

```
bool base::cef_internal::WeakReference::Flag::MaybeValid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1771342"></a>

## base::cef_internal::WeakReference::Flag::DetachFromThread

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_weak_ptr.h, строка 143 · prototype

```
void base::cef_internal::WeakReference::Flag::DetachFromThread()
```

Реализация для этой записи пока не установлена.

<a id="sym-1771343"></a>

## base::cef_internal::WeakReference::Flag::~Flag

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_weak_ptr.h, строка 148 · prototype

```
base::cef_internal::WeakReference::Flag::~Flag()
```

Реализация для этой записи пока не установлена.

<a id="sym-1771344"></a>

## base::cef_internal::WeakReference::WeakReference

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_weak_ptr.h, строка 154 · prototype

```
base::cef_internal::WeakReference::WeakReference()
```

Реализация для этой записи пока не установлена.

<a id="sym-1771345"></a>

## base::cef_internal::WeakReference::WeakReference

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_weak_ptr.h, строка 155 · prototype

```
base::cef_internal::WeakReference::WeakReference(const scoped_refptr<Flag> & flag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1771346"></a>

## base::cef_internal::WeakReference::~WeakReference

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_weak_ptr.h, строка 156 · prototype

```
base::cef_internal::WeakReference::~WeakReference()
```

Реализация для этой записи пока не установлена.

<a id="sym-1771347"></a>

## base::cef_internal::WeakReference::WeakReference

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_weak_ptr.h, строка 158 · prototype

```
base::cef_internal::WeakReference::WeakReference(WeakReference && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1771348"></a>

## base::cef_internal::WeakReference::WeakReference

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_weak_ptr.h, строка 159 · prototype

```
base::cef_internal::WeakReference::WeakReference(const WeakReference & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1771349"></a>

## base::cef_internal::WeakReference::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_weak_ptr.h, строка 160 · prototype

```
WeakReference & base::cef_internal::WeakReference::operator =(WeakReference && other)
```

Явное объявление · строки 160–160

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1771350"></a>

## base::cef_internal::WeakReference::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_weak_ptr.h, строка 161 · prototype

```
WeakReference & base::cef_internal::WeakReference::operator =(const WeakReference & other)
```

Явное объявление · строки 161–161

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1771351"></a>

## base::cef_internal::WeakReference::IsValid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_weak_ptr.h, строка 163 · prototype

```
bool base::cef_internal::WeakReference::IsValid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1771352"></a>

## base::cef_internal::WeakReference::MaybeValid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_weak_ptr.h, строка 164 · prototype

```
bool base::cef_internal::WeakReference::MaybeValid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1771353"></a>

## base::cef_internal::WeakReferenceOwner::WeakReferenceOwner

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_weak_ptr.h, строка 172 · prototype

```
base::cef_internal::WeakReferenceOwner::WeakReferenceOwner()
```

Реализация для этой записи пока не установлена.

<a id="sym-1771354"></a>

## base::cef_internal::WeakReferenceOwner::~WeakReferenceOwner

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_weak_ptr.h, строка 173 · prototype

```
base::cef_internal::WeakReferenceOwner::~WeakReferenceOwner()
```

Реализация для этой записи пока не установлена.

<a id="sym-1771355"></a>

## base::cef_internal::WeakReferenceOwner::GetRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_weak_ptr.h, строка 175 · prototype

```
WeakReference base::cef_internal::WeakReferenceOwner::GetRef() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1771356"></a>

## base::cef_internal::WeakReferenceOwner::HasRefs

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_weak_ptr.h, строка 177 · function

```
bool base::cef_internal::WeakReferenceOwner::HasRefs() const
```

AST · строки 177–177

```
177 Возвращает !flag_->HasOneRef()
```

<a id="sym-1771357"></a>

## base::cef_internal::WeakReferenceOwner::Invalidate

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_weak_ptr.h, строка 179 · prototype

```
void base::cef_internal::WeakReferenceOwner::Invalidate()
```

Реализация для этой записи пока не установлена.

<a id="sym-1771358"></a>

## base::cef_internal::WeakPtrBase::WeakPtrBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_weak_ptr.h, строка 191 · prototype

```
base::cef_internal::WeakPtrBase::WeakPtrBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-1771359"></a>

## base::cef_internal::WeakPtrBase::~WeakPtrBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_weak_ptr.h, строка 192 · prototype

```
base::cef_internal::WeakPtrBase::~WeakPtrBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-1771360"></a>

## base::cef_internal::WeakPtrBase::WeakPtrBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_weak_ptr.h, строка 194 · prototype

```
base::cef_internal::WeakPtrBase::WeakPtrBase(const WeakPtrBase & other)
```

Явное объявление · строки 194–194

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1771361"></a>

## base::cef_internal::WeakPtrBase::WeakPtrBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_weak_ptr.h, строка 195 · prototype

```
base::cef_internal::WeakPtrBase::WeakPtrBase(WeakPtrBase && other)
```

Явное объявление · строки 195–195

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1771362"></a>

## base::cef_internal::WeakPtrBase::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_weak_ptr.h, строка 196 · prototype

```
WeakPtrBase & base::cef_internal::WeakPtrBase::operator =(const WeakPtrBase & other)
```

Явное объявление · строки 196–196

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1771363"></a>

## base::cef_internal::WeakPtrBase::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_weak_ptr.h, строка 197 · prototype

```
WeakPtrBase & base::cef_internal::WeakPtrBase::operator =(WeakPtrBase && other)
```

Явное объявление · строки 197–197

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1771364"></a>

## base::cef_internal::WeakPtrBase::reset

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_weak_ptr.h, строка 199 · function

```
void base::cef_internal::WeakPtrBase::reset()
```

AST · строки 199–202

```
200 Записывает в ref_ значение cef_internal::WeakReference()
201 Записывает в ptr_ значение 0
```

<a id="sym-1771365"></a>

## base::cef_internal::WeakPtrBase::WeakPtrBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_weak_ptr.h, строка 205 · prototype

```
base::cef_internal::WeakPtrBase::WeakPtrBase(const WeakReference & ref,uintptr_t ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1771366"></a>

## base::cef_internal::SupportsWeakPtrBase::StaticAsWeakPtr

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_weak_ptr.h, строка 226 · function

```
WeakPtr<Derived> base::cef_internal::SupportsWeakPtrBase::StaticAsWeakPtr(Derived * t)
```

AST · строки 226–231

```
227 Операция — static_assert( std::is_base_of<cef_internal::SupportsWeakPtrBase, Derived>::value, "AsWeakPtr argument must inherit from SupportsWeakPtr");
230 Возвращает AsWeakPtrImpl<Derived>(t)
```

<a id="sym-1771367"></a>

## base::cef_internal::SupportsWeakPtrBase::AsWeakPtrImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_weak_ptr.h, строка 238 · function

```
WeakPtr<Derived> base::cef_internal::SupportsWeakPtrBase::AsWeakPtrImpl(SupportsWeakPtr<Base> * t)
```

AST · строки 238–242

```
239 Объявляет — WeakPtr<Base> ptr = t->AsWeakPtr();
240 Возвращает WeakPtr<Derived>( ptr.ref_, static_cast<Derived*>(reinterpret_cast<Base*>(ptr.ptr_)))
```

<a id="sym-1771368"></a>

## base::WeakPtr::WeakPtr

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_weak_ptr.h, строка 269 · prototype

```
base::WeakPtr::WeakPtr()
```

Явное объявление · строки 269–269

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1771369"></a>

## base::WeakPtr::WeakPtr

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_weak_ptr.h, строка 270 · function

```
base::WeakPtr::WeakPtr(std::nullptr_t)
```

AST · строки 270–270

```
270 Пустое тело функции.
```

<a id="sym-1771370"></a>

## base::WeakPtr::WeakPtr

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_weak_ptr.h, строка 277 · function

```
base::WeakPtr::WeakPtr(const WeakPtr<U> & other)
```

AST · строки 277–282

```
277 Инициализирует — : WeakPtrBase(other)
280 Объявляет — T* t = reinterpret_cast<U*>(other.ptr_);
281 Записывает в ptr_ значение reinterpret_cast<uintptr_t>(t)
```

<a id="sym-1771371"></a>

## base::WeakPtr::WeakPtr

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_weak_ptr.h, строка 284 · function

```
base::WeakPtr::WeakPtr(WeakPtr<U> && other)
```

AST · строки 284–289

```
284 Инициализирует — : WeakPtrBase(std::move(other))
287 Объявляет — T* t = reinterpret_cast<U*>(other.ptr_);
288 Записывает в ptr_ значение reinterpret_cast<uintptr_t>(t)
```

<a id="sym-1771372"></a>

## base::WeakPtr::get

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_weak_ptr.h, строка 291 · function

```
T * base::WeakPtr::get() const
```

AST · строки 291–293

```
292 Возвращает ref_.IsValid() ? reinterpret_cast<T*>(ptr_) : nullptr
```

<a id="sym-1771373"></a>

## base::WeakPtr::operator *

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_weak_ptr.h, строка 295 · function

```
T & base::WeakPtr::operator *() const
```

Границы Ctags · строки 295–298

```
296 Вызывает CHECK(ref_.IsValid())
297 Возвращает *get()
```

<a id="sym-1771374"></a>

## base::WeakPtr::operator ->

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_weak_ptr.h, строка 299 · function

```
T * base::WeakPtr::operator ->() const
```

AST · строки 299–302

```
300 Вызывает CHECK(ref_.IsValid())
301 Возвращает get()
```

<a id="sym-1771375"></a>

## base::WeakPtr::operator bool

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_weak_ptr.h, строка 307 · function

```
base::WeakPtr::operator bool() const
```

Границы Ctags · строки 307–307

```
307 Возвращает get() != nullptr
```

<a id="sym-1771376"></a>

## base::WeakPtr::MaybeValid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_weak_ptr.h, строка 318 · function

```
bool base::WeakPtr::MaybeValid() const
```

Возвращает результат ref_.MaybeValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 318–318

```
318 Возвращает ref_.MaybeValid()
```

<a id="sym-1771377"></a>

## base::WeakPtr::WasInvalidated

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_weak_ptr.h, строка 325 · function

```
bool base::WeakPtr::WasInvalidated() const
```

AST · строки 325–325

```
325 Возвращает ptr_ && !ref_.IsValid()
```

<a id="sym-1771378"></a>

## base::WeakPtr::WeakPtr

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_weak_ptr.h, строка 334 · function

```
base::WeakPtr::WeakPtr(const cef_internal::WeakReference & ref,T * ptr)
```

AST · строки 334–335

```
335 Инициализирует — : WeakPtrBase(ref, reinterpret_cast<uintptr_t>(ptr))
335 Пустое тело функции.
```

<a id="sym-1771379"></a>

## base::operator !=

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_weak_ptr.h, строка 342 · function

```
bool base::operator !=(const WeakPtr<T> & weak_ptr,std::nullptr_t)
```

AST · строки 342–344

```
343 Возвращает !(weak_ptr == nullptr)
```

<a id="sym-1771380"></a>

## base::operator !=

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_weak_ptr.h, строка 346 · function

```
bool base::operator !=(std::nullptr_t,const WeakPtr<T> & weak_ptr)
```

Результат определяет оператор != для левого операнда weak_ptr и правого операнда nullptr.

AST · строки 346–348

```
347 Возвращает weak_ptr != nullptr
```

<a id="sym-1771381"></a>

## base::operator ==

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_weak_ptr.h, строка 350 · function

```
bool base::operator ==(const WeakPtr<T> & weak_ptr,std::nullptr_t)
```

AST · строки 350–352

```
351 Возвращает weak_ptr.get() == nullptr
```

<a id="sym-1771382"></a>

## base::operator ==

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_weak_ptr.h, строка 354 · function

```
bool base::operator ==(std::nullptr_t,const WeakPtr<T> & weak_ptr)
```

Результат определяет оператор == для левого операнда weak_ptr и правого операнда nullptr.

AST · строки 354–356

```
355 Возвращает weak_ptr == nullptr
```

<a id="sym-1771383"></a>

## base::cef_internal::WeakPtrFactoryBase::WeakPtrFactoryBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_weak_ptr.h, строка 361 · prototype

```
base::cef_internal::WeakPtrFactoryBase::WeakPtrFactoryBase(uintptr_t ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1771384"></a>

## base::cef_internal::WeakPtrFactoryBase::~WeakPtrFactoryBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_weak_ptr.h, строка 362 · prototype

```
base::cef_internal::WeakPtrFactoryBase::~WeakPtrFactoryBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-1771385"></a>

## base::WeakPtrFactory::WeakPtrFactory

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_weak_ptr.h, строка 379 · prototype

```
base::WeakPtrFactory::WeakPtrFactory()
```

Явное объявление · строки 379–379

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1771386"></a>

## base::WeakPtrFactory::WeakPtrFactory

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_weak_ptr.h, строка 381 · function

```
base::WeakPtrFactory::WeakPtrFactory(T * ptr)
```

AST · строки 381–382

```
382 Инициализирует — : WeakPtrFactoryBase(reinterpret_cast<uintptr_t>(ptr))
382 Пустое тело функции.
```

<a id="sym-1771387"></a>

## base::WeakPtrFactory::WeakPtrFactory

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_weak_ptr.h, строка 384 · prototype

```
base::WeakPtrFactory::WeakPtrFactory(const WeakPtrFactory &)
```

Явное объявление · строки 384–384

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1771388"></a>

## base::WeakPtrFactory::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_weak_ptr.h, строка 385 · prototype

```
WeakPtrFactory & base::WeakPtrFactory::operator =(const WeakPtrFactory &)
```

Явное объявление · строки 385–385

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1771389"></a>

## base::WeakPtrFactory::~WeakPtrFactory

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_weak_ptr.h, строка 387 · prototype

```
base::WeakPtrFactory::~WeakPtrFactory()
```

Явное объявление · строки 387–387

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1771390"></a>

## base::WeakPtrFactory::GetWeakPtr

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_weak_ptr.h, строка 389 · function

```
WeakPtr<T> base::WeakPtrFactory::GetWeakPtr() const
```

AST · строки 389–392

```
390 Возвращает WeakPtr<T>(weak_reference_owner_.GetRef(), reinterpret_cast<T*>(ptr_))
```

<a id="sym-1771391"></a>

## base::WeakPtrFactory::InvalidateWeakPtrs

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_weak_ptr.h, строка 397 · function

```
void base::WeakPtrFactory::InvalidateWeakPtrs()
```

AST · строки 397–400

```
398 Вызывает DCHECK(ptr_)
399 Вызывает weak_reference_owner_.Invalidate()
```

<a id="sym-1771392"></a>

## base::WeakPtrFactory::HasWeakPtrs

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_weak_ptr.h, строка 405 · function

```
bool base::WeakPtrFactory::HasWeakPtrs() const
```

AST · строки 405–408

```
406 Вызывает DCHECK(ptr_)
407 Возвращает weak_reference_owner_.HasRefs()
```

<a id="sym-1771393"></a>

## base::SupportsWeakPtr::SupportsWeakPtr

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_weak_ptr.h, строка 421 · prototype

```
base::SupportsWeakPtr::SupportsWeakPtr()
```

Явное объявление · строки 421–421

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1771394"></a>

## base::SupportsWeakPtr::SupportsWeakPtr

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_weak_ptr.h, строка 423 · prototype

```
base::SupportsWeakPtr::SupportsWeakPtr(const SupportsWeakPtr &)
```

Явное объявление · строки 423–423

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1771395"></a>

## base::SupportsWeakPtr::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_weak_ptr.h, строка 424 · prototype

```
SupportsWeakPtr & base::SupportsWeakPtr::operator =(const SupportsWeakPtr &)
```

Явное объявление · строки 424–424

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1771396"></a>

## base::SupportsWeakPtr::AsWeakPtr

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_weak_ptr.h, строка 426 · function

```
WeakPtr<T> base::SupportsWeakPtr::AsWeakPtr()
```

AST · строки 426–428

```
427 Возвращает WeakPtr<T>(weak_reference_owner_.GetRef(), static_cast<T*>(this))
```

<a id="sym-1771397"></a>

## base::SupportsWeakPtr::~SupportsWeakPtr

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_weak_ptr.h, строка 431 · prototype

```
base::SupportsWeakPtr::~SupportsWeakPtr()
```

Явное объявление · строки 431–431

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1771398"></a>

## base::AsWeakPtr

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/cef_weak_ptr.h, строка 461 · function

```
WeakPtr<Derived> base::AsWeakPtr(Derived * t)
```

AST · строки 461–463

```
462 Возвращает cef_internal::SupportsWeakPtrBase::StaticAsWeakPtr<Derived>(t)
```

<a id="sym-1771399"></a>

## base::cef_internal::UnretainedWrapper::UnretainedWrapper

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_bind_internal.h, строка 107 · function

```
base::cef_internal::UnretainedWrapper::UnretainedWrapper(T * o)
```

AST · строки 107–107

```
107 Инициализирует — : ptr_(o)
107 Пустое тело функции.
```

<a id="sym-1771400"></a>

## base::cef_internal::UnretainedWrapper::get

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_bind_internal.h, строка 108 · function

```
T * base::cef_internal::UnretainedWrapper::get() const
```

AST · строки 108–108

```
108 Возвращает ptr_
```

<a id="sym-1771401"></a>

## base::cef_internal::RetainedRefWrapper::RetainedRefWrapper

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_bind_internal.h, строка 117 · function

```
base::cef_internal::RetainedRefWrapper::RetainedRefWrapper(T * o)
```

AST · строки 117–117

```
117 Инициализирует — : ptr_(o)
117 Пустое тело функции.
```

<a id="sym-1771402"></a>

## base::cef_internal::RetainedRefWrapper::RetainedRefWrapper

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_bind_internal.h, строка 118 · function

```
base::cef_internal::RetainedRefWrapper::RetainedRefWrapper(scoped_refptr<T> o)
```

AST · строки 118–118

```
118 Инициализирует — : ptr_(std::move(o))
118 Пустое тело функции.
```

<a id="sym-1771403"></a>

## base::cef_internal::RetainedRefWrapper::get

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_bind_internal.h, строка 119 · function

```
T * base::cef_internal::RetainedRefWrapper::get() const
```

Возвращает результат ptr_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–119

```
119 Возвращает ptr_.get()
```

<a id="sym-1771404"></a>

## base::cef_internal::IgnoreResultHelper::IgnoreResultHelper

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_bind_internal.h, строка 127 · function

```
base::cef_internal::IgnoreResultHelper::IgnoreResultHelper(T functor)
```

AST · строки 127–127

```
127 Инициализирует — : functor_(std::move(functor))
127 Пустое тело функции.
```

<a id="sym-1771405"></a>

## base::cef_internal::IgnoreResultHelper::operator bool

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_bind_internal.h, строка 128 · function

```
base::cef_internal::IgnoreResultHelper::operator bool() const
```

Границы Ctags · строки 128–128

```
128 Возвращает !!functor_
```

<a id="sym-1771406"></a>

## base::cef_internal::OwnedWrapper::OwnedWrapper

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_bind_internal.h, строка 136 · function

```
base::cef_internal::OwnedWrapper::OwnedWrapper(T * o)
```

AST · строки 136–136

```
136 Инициализирует — : ptr_(o)
136 Пустое тело функции.
```

<a id="sym-1771407"></a>

## base::cef_internal::OwnedWrapper::OwnedWrapper

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_bind_internal.h, строка 137 · function

```
base::cef_internal::OwnedWrapper::OwnedWrapper(std::unique_ptr<T,Deleter> && ptr)
```

AST · строки 137–138

```
138 Инициализирует — : ptr_(std::move(ptr))
138 Пустое тело функции.
```

<a id="sym-1771408"></a>

## base::cef_internal::OwnedWrapper::get

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_bind_internal.h, строка 139 · function

```
T * base::cef_internal::OwnedWrapper::get() const
```

Возвращает результат ptr_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–139

```
139 Возвращает ptr_.get()
```

<a id="sym-1771409"></a>

## base::cef_internal::OwnedRefWrapper::OwnedRefWrapper

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_bind_internal.h, строка 148 · function

```
base::cef_internal::OwnedRefWrapper::OwnedRefWrapper(const T & t)
```

AST · строки 148–148

```
148 Инициализирует — : t_(t)
148 Пустое тело функции.
```

<a id="sym-1771410"></a>

## base::cef_internal::OwnedRefWrapper::OwnedRefWrapper

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_bind_internal.h, строка 149 · function

```
base::cef_internal::OwnedRefWrapper::OwnedRefWrapper(T && t)
```

AST · строки 149–149

```
149 Инициализирует — : t_(std::move(t))
149 Пустое тело функции.
```

<a id="sym-1771411"></a>

## base::cef_internal::OwnedRefWrapper::get

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_bind_internal.h, строка 150 · function

```
T & base::cef_internal::OwnedRefWrapper::get() const
```

Границы Ctags · строки 150–150

```
150 Возвращает t_
```

<a id="sym-1771412"></a>

## base::cef_internal::PassedWrapper::PassedWrapper

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_bind_internal.h, строка 182 · function

```
base::cef_internal::PassedWrapper::PassedWrapper(T && scoper)
```

AST · строки 182–183

```
183 Инициализирует — : is_valid_(true), scoper_(std::move(scoper))
183 Пустое тело функции.
```

<a id="sym-1771413"></a>

## base::cef_internal::PassedWrapper::PassedWrapper

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_bind_internal.h, строка 184 · function

```
base::cef_internal::PassedWrapper::PassedWrapper(PassedWrapper && other)
```

AST · строки 184–185

```
185 Инициализирует — : is_valid_(other.is_valid_), scoper_(std::move(other.scoper_))
185 Пустое тело функции.
```

<a id="sym-1771414"></a>

## base::cef_internal::PassedWrapper::Take

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_bind_internal.h, строка 186 · function

```
T base::cef_internal::PassedWrapper::Take() const
```

AST · строки 186–190

```
187 Вызывает CHECK(is_valid_)
188 Записывает в is_valid_ значение false
189 Возвращает std::move(scoper_)
```

<a id="sym-1771415"></a>

## base::cef_internal::Unwrap

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_bind_internal.h, строка 201 · function

```
decltype(auto) base::cef_internal::Unwrap(T && o)
```

AST · строки 201–203

```
202 Возвращает Unwrapper<T>::Unwrap(std::forward<T>(o))
```

<a id="sym-1771416"></a>

## base::cef_internal::FunctorTraits::Invoke

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_bind_internal.h, строка 412 · function

```
ExtractReturnType<RunType> base::cef_internal::FunctorTraits::Invoke(RunFunctor && functor,RunArgs &&...args)
```

AST · строки 412–415

```
414 Возвращает std::forward<RunFunctor>(functor)(std::forward<RunArgs>(args)...)
```

<a id="sym-1771417"></a>

## base::cef_internal::FunctorTraits::Invoke

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_bind_internal.h, строка 427 · function

```
R base::cef_internal::FunctorTraits::Invoke(Function && function,RunArgs &&...args)
```

AST · строки 427–429

```
428 Возвращает std::forward<Function>(function)(std::forward<RunArgs>(args)...)
```

<a id="sym-1771418"></a>

## base::cef_internal::FunctorTraits::Invoke

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_bind_internal.h, строка 443 · function

```
R base::cef_internal::FunctorTraits::Invoke(R (__stdcall * function)(Args...),RunArgs &&...args)
```

AST · строки 443–445

```
444 Возвращает function(std::forward<RunArgs>(args)...)
```

<a id="sym-1771419"></a>

## base::cef_internal::FunctorTraits::Invoke

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_bind_internal.h, строка 457 · function

```
R base::cef_internal::FunctorTraits::Invoke(R (__fastcall * function)(Args...),RunArgs &&...args)
```

AST · строки 457–459

```
458 Возвращает function(std::forward<RunArgs>(args)...)
```

<a id="sym-1771420"></a>

## base::cef_internal::FunctorTraits::Invoke

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_bind_internal.h, строка 487 · function

```
R base::cef_internal::FunctorTraits::Invoke(BlockType && block,RunArgs &&...args)
```

AST с фрагментами · строки 487–496

```
494 Объявляет — __attribute__((objc_precise_lifetime)) R (^scoped_block)(Args...) = block;
495 Возвращает scoped_block(std::forward<RunArgs>(args)...)
```

<a id="sym-1771421"></a>

## base::cef_internal::FunctorTraits::Invoke

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_bind_internal.h, строка 509 · function

```
R base::cef_internal::FunctorTraits::Invoke(BlockType && block,RunArgs &&...args)
```

AST с фрагментами · строки 509–515

```
513 Объявляет — base::mac::ScopedBlock<R (^)(Args...)> scoped_block(block);
514 Возвращает scoped_block.get()(std::forward<RunArgs>(args)...)
```

<a id="sym-1771422"></a>

## base::cef_internal::FunctorTraits::Invoke

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_bind_internal.h, строка 530 · function

```
R base::cef_internal::FunctorTraits::Invoke(Method method,ReceiverPtr && receiver_ptr,RunArgs &&...args)
```

AST · строки 530–534

```
533 Возвращает ((*receiver_ptr).*method)(std::forward<RunArgs>(args)...)
```

<a id="sym-1771423"></a>

## base::cef_internal::FunctorTraits::Invoke

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_bind_internal.h, строка 546 · function

```
R base::cef_internal::FunctorTraits::Invoke(Method method,ReceiverPtr && receiver_ptr,RunArgs &&...args)
```

AST · строки 546–550

```
549 Возвращает ((*receiver_ptr).*method)(std::forward<RunArgs>(args)...)
```

<a id="sym-1771424"></a>

## base::cef_internal::FunctorTraits::Invoke

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_bind_internal.h, строка 564 · function

```
R base::cef_internal::FunctorTraits::Invoke(Method method,ReceiverPtr && receiver_ptr,RunArgs &&...args)
```

AST · строки 564–568

```
567 Возвращает ((*receiver_ptr).*method)(std::forward<RunArgs>(args)...)
```

<a id="sym-1771425"></a>

## base::cef_internal::FunctorTraits::Invoke

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_bind_internal.h, строка 580 · function

```
R base::cef_internal::FunctorTraits::Invoke(Method method,ReceiverPtr && receiver_ptr,RunArgs &&...args)
```

AST · строки 580–584

```
583 Возвращает ((*receiver_ptr).*method)(std::forward<RunArgs>(args)...)
```

<a id="sym-1771426"></a>

## base::cef_internal::FunctorTraits::Invoke

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_bind_internal.h, строка 613 · function

```
void base::cef_internal::FunctorTraits::Invoke(IgnoreResultType && ignore_result_helper,RunArgs &&...args)
```

AST · строки 613–618

```
615 Вызывает FunctorTraits<T>::Invoke( std::forward<IgnoreResultType>(ignore_result_helper).functor_, std::forward<RunArgs>(args)...)
```

<a id="sym-1771427"></a>

## base::cef_internal::FunctorTraits::Invoke

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_bind_internal.h, строка 630 · function

```
R base::cef_internal::FunctorTraits::Invoke(CallbackType && callback,RunArgs &&...args)
```

AST · строки 630–634

```
631 Вызывает DCHECK(!callback.is_null())
632 Возвращает std::forward<CallbackType>(callback).Run( std::forward<RunArgs>(args)...)
```

<a id="sym-1771428"></a>

## base::cef_internal::FunctorTraits::Invoke

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_bind_internal.h, строка 646 · function

```
R base::cef_internal::FunctorTraits::Invoke(CallbackType && callback,RunArgs &&...args)
```

AST · строки 646–650

```
647 Вызывает DCHECK(!callback.is_null())
648 Возвращает std::forward<CallbackType>(callback).Run( std::forward<RunArgs>(args)...)
```

<a id="sym-1771429"></a>

## base::cef_internal::InvokeHelper::MakeItSo

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_bind_internal.h, строка 670 · function

```
ReturnType base::cef_internal::InvokeHelper::MakeItSo(Functor && functor,RunArgs &&...args)
```

AST · строки 670–674

```
671 Операция — using Traits = MakeFunctorTraits<Functor>;
672 Возвращает Traits::Invoke(std::forward<Functor>(functor), std::forward<RunArgs>(args)...)
```

<a id="sym-1771430"></a>

## base::cef_internal::InvokeHelper::MakeItSo

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_bind_internal.h, строка 686 · function

```
void base::cef_internal::InvokeHelper::MakeItSo(Functor && functor,BoundWeakPtr && weak_ptr,RunArgs &&...args)
```

AST · строки 686–696

```
689 Если (!weak_ptr)
690   Завершает вызов без значения
692 Операция — using Traits = MakeFunctorTraits<Functor>;
693 Вызывает Traits::Invoke(std::forward<Functor>(functor), std::forward<BoundWeakPtr>(weak_ptr), std::forward<RunArgs>(args)...)
```

<a id="sym-1771431"></a>

## base::cef_internal::Invoker::RunOnce

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_bind_internal.h, строка 707 · function

```
R base::cef_internal::Invoker::RunOnce(BindStateBase * base,PassingType<UnboundArgs>...unbound_args)
```

AST · строки 707–719

```
712 Объявляет — StorageType* storage = static_cast<StorageType*>(base);
713 Объявляет — static constexpr size_t num_bound_args = std::tuple_size<decltype(storage->bound_args_)>::value;
715 Возвращает RunImpl(std::move(storage->functor_), std::move(storage->bound_args_), std::make_index_sequence<num_bound_args>(), std::forward<UnboundArgs>(unbound_args)...)
```

<a id="sym-1771432"></a>

## base::cef_internal::Invoker::Run

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_bind_internal.h, строка 721 · function

```
R base::cef_internal::Invoker::Run(BindStateBase * base,PassingType<UnboundArgs>...unbound_args)
```

AST · строки 721–731

```
725 Объявляет — const StorageType* storage = static_cast<StorageType*>(base);
726 Объявляет — static constexpr size_t num_bound_args = std::tuple_size<decltype(storage->bound_args_)>::value;
728 Возвращает RunImpl(storage->functor_, storage->bound_args_, std::make_index_sequence<num_bound_args>(), std::forward<UnboundArgs>(unbound_args)...)
```

<a id="sym-1771433"></a>

## base::cef_internal::Invoker::RunImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_bind_internal.h, строка 735 · function

```
R base::cef_internal::Invoker::RunImpl(Functor && functor,BoundArgsTuple && bound,std::index_sequence<indices...>,UnboundArgs &&...unbound_args)
```

AST · строки 735–750

```
739 Объявляет — static constexpr bool is_method = MakeFunctorTraits<Functor>::is_method;
741 Операция — using DecayedArgsTuple = std::decay_t<BoundArgsTuple>;
742 Объявляет — static constexpr bool is_weak_call = IsWeakMethod<is_method, std::tuple_element_t<indices, DecayedArgsTuple>...>();
746 Возвращает InvokeHelper<is_weak_call, R>::MakeItSo( std::forward<Functor>(functor), Unwrap(std::get<indices>(std::forward<BoundArgsTuple>(bound)))..., std::forward<UnboundArgs>(unbound_args)...)
```

<a id="sym-1771434"></a>

## base::cef_internal::IsNull

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_bind_internal.h, строка 783 · function

```
std::enable_if_t<FunctorTraits<Functor>::is_nullable,bool> base::cef_internal::IsNull(const Functor & functor)
```

Возвращает результат применения оператора ! к functor.

AST · строки 783–786

```
785 Возвращает !functor
```

<a id="sym-1771435"></a>

## base::cef_internal::IsNull

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_bind_internal.h, строка 789 · function

```
std::enable_if_t<!FunctorTraits<Functor>::is_nullable,bool> base::cef_internal::IsNull(const Functor &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 789–792

```
791 Возвращает false
```

<a id="sym-1771436"></a>

## base::cef_internal::QueryCancellationTraitsImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_bind_internal.h, строка 796 · function

```
bool base::cef_internal::QueryCancellationTraitsImpl(BindStateBase::CancellationQueryMode mode,const Functor & functor,const BoundArgsTuple & bound_args,std::index_sequence<indices...>)
```

AST · строки 796–810

```
800 Выбор ветви — switch (mode)
801   Ветка BindStateBase::IS_CANCELLED
802     Возвращает CallbackCancellationTraits<Functor, BoundArgsTuple>::IsCancelled( functor, std::get<indices>(bound_args)...)
804   Ветка BindStateBase::MAYBE_VALID
805     Возвращает CallbackCancellationTraits<Functor, BoundArgsTuple>::MaybeValid( functor, std::get<indices>(bound_args)...)
808 Вызывает NOTREACHED()
809 Возвращает false
```

<a id="sym-1771437"></a>

## base::cef_internal::QueryCancellationTraits

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_bind_internal.h, строка 815 · function

```
bool base::cef_internal::QueryCancellationTraits(const BindStateBase * base,BindStateBase::CancellationQueryMode mode)
```

AST · строки 815–823

```
817 Объявляет — const BindStateType* storage = static_cast<const BindStateType*>(base);
818 Объявляет — static constexpr size_t num_bound_args = std::tuple_size<decltype(storage->bound_args_)>::value;
820 Возвращает QueryCancellationTraitsImpl( mode, storage->functor_, storage->bound_args_, std::make_index_sequence<num_bound_args>())
```

<a id="sym-1771438"></a>

## base::cef_internal::BanUnconstructedRefCountedReceiver

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_bind_internal.h, строка 831 · function

```
std::enable_if_t<!(MakeFunctorTraits<Functor>::is_method && std::is_pointer<std::decay_t<Receiver>>::value && IsRefCountedType<std::remove_pointer_t<std::decay_t<Receiver>>>::value)> base::cef_internal::BanUnconstructedRefCountedReceiver(const Receiver & receiver,Unused &&...)
```

AST · строки 831–831

```
831 Пустое тело функции.
```

<a id="sym-1771439"></a>

## base::cef_internal::BanUnconstructedRefCountedReceiver

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_bind_internal.h, строка 834 · function

```
void base::cef_internal::BanUnconstructedRefCountedReceiver()
```

AST · строки 834–834

```
834 Пустое тело функции.
```

<a id="sym-1771440"></a>

## base::cef_internal::BanUnconstructedRefCountedReceiver

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_bind_internal.h, строка 842 · function

```
base::cef_internal::BanUnconstructedRefCountedReceiver(const Receiver & receiver,Unused &&...)
```

AST · строки 842–873

```
843 Вызывает DCHECK(receiver)
868 Операция — DCHECK(receiver->HasAtLeastOneRef()) << "base::Bind{Once,Repeating}() refuses to create the first reference " "to ref-counted objects. That typically happens around PostTask() in " "their constructor, and such objects can be destroyed before `new` " "returns if the task resolves fast enough."
```

<a id="sym-1771441"></a>

## base::cef_internal::BindState::Create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_bind_internal.h, строка 884 · function

```
BindState * base::cef_internal::BindState::Create(BindStateBase::InvokeFuncStorage invoke_func,ForwardFunctor && functor,ForwardBoundArgs &&...bound_args)
```

AST · строки 884–897

```
889 Вызывает BanUnconstructedRefCountedReceiver<ForwardFunctor>(bound_args...)
894 Возвращает new BindState(IsCancellable{}, invoke_func, std::forward<ForwardFunctor>(functor), std::forward<ForwardBoundArgs>(bound_args)...)
```

<a id="sym-1771442"></a>

## base::cef_internal::BindState::BindState

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_bind_internal.h, строка 907 · function

```
base::cef_internal::BindState::BindState(std::true_type,BindStateBase::InvokeFuncStorage invoke_func,ForwardFunctor && functor,ForwardBoundArgs &&...bound_args)
```

AST · строки 907–925

```
911 Инициализирует — : BindStateBase(invoke_func, &Destroy, &QueryCancellationTraits<BindState>), functor_(std::forward<ForwardFunctor>(functor)), bound_args_(std::forward<ForwardBoundArgs>(bound_args)...)
920 Если (is_nested_callback)
921   Вызывает CHECK(!IsNull(functor_))
922 Иначе
923   Вызывает DCHECK(!IsNull(functor_))
```

<a id="sym-1771443"></a>

## base::cef_internal::BindState::BindState

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_bind_internal.h, строка 928 · function

```
base::cef_internal::BindState::BindState(std::false_type,BindStateBase::InvokeFuncStorage invoke_func,ForwardFunctor && functor,ForwardBoundArgs &&...bound_args)
```

AST · строки 928–941

```
932 Инициализирует — : BindStateBase(invoke_func, &Destroy), functor_(std::forward<ForwardFunctor>(functor)), bound_args_(std::forward<ForwardBoundArgs>(bound_args)...)
936 Если (is_nested_callback)
937   Вызывает CHECK(!IsNull(functor_))
938 Иначе
939   Вызывает DCHECK(!IsNull(functor_))
```

<a id="sym-1771444"></a>

## base::cef_internal::BindState::~BindState

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_bind_internal.h, строка 943 · prototype

```
base::cef_internal::BindState::~BindState()
```

Явное объявление · строки 943–943

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1771445"></a>

## base::cef_internal::BindState::Destroy

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_bind_internal.h, строка 945 · function

```
void base::cef_internal::BindState::Destroy(const BindStateBase * self)
```

AST · строки 945–947

```
946 Операция — delete static_cast<const BindState*>(self)
```

<a id="sym-1771446"></a>

## base::cef_internal::GetInvokeFunc

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_bind_internal.h, строка 1215 · function

```
auto base::cef_internal::GetInvokeFunc(std::true_type)
```

AST · строки 1215–1217

```
1216 Возвращает Invoker::RunOnce
```

<a id="sym-1771447"></a>

## base::cef_internal::GetInvokeFunc

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_bind_internal.h, строка 1220 · function

```
auto base::cef_internal::GetInvokeFunc(std::false_type)
```

AST · строки 1220–1222

```
1221 Возвращает Invoker::Run
```

<a id="sym-1771448"></a>

## base::cef_internal::BindImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_bind_internal.h, строка 1227 · function

```
decltype(auto) base::cef_internal::BindImpl(Functor && functor,Args &&...args)
```

AST · строки 1227–1260

```
1231 Объявляет — static constexpr bool kIsOnce = IsOnceCallback<CallbackT<void()>>::value;
1232 Операция — using Helper = BindTypeHelper<Functor, Args...>;
1233 Операция — using FunctorTraits = typename Helper::FunctorTraits;
1234 Операция — using BoundArgsList = typename Helper::BoundArgsList;
1235 Операция — using UnwrappedArgsList = MakeUnwrappedTypeList<kIsOnce, FunctorTraits::is_method, Args&&...>;
1237 Операция — using BoundParamsList = typename Helper::BoundParamsList;
1238 Операция — static_assert( AssertBindArgsValidity<std::make_index_sequence<Helper::num_bounds>, BoundArgsList, UnwrappedArgsList, BoundParamsList>::ok, "The bound args need to be convertible to the target params.");
1244 Операция — using BindState = MakeBindStateType<Functor, Args...>;
1245 Операция — using UnboundRunType = MakeUnboundRunType<Functor, Args...>;
1246 Операция — using Invoker = Invoker<BindState, UnboundRunType>;
1247 Операция — using CallbackType = CallbackT<UnboundRunType>;
1252 Операция — using PolymorphicInvoke = typename CallbackType::PolymorphicInvoke;
1253 Объявляет — PolymorphicInvoke invoke_func = GetInvokeFunc<Invoker>(std::bool_constant<kIsOnce>());
1256 Операция — using InvokeFuncStorage = BindStateBase::InvokeFuncStorage;
1257 Возвращает CallbackType(BindState::Create( reinterpret_cast<InvokeFuncStorage>(invoke_func), std::forward<Functor>(functor), std::forward<Args>(args)...))
```

<a id="sym-1771449"></a>

## base::MaybeValidTraits::MaybeValid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_bind_internal.h, строка 1289 · function

```
bool base::MaybeValidTraits::MaybeValid(const T & o)
```

Возвращает результат o.MaybeValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1289–1291

```
1290 Возвращает o.MaybeValid()
```

<a id="sym-1771450"></a>

## base::BindUnwrapTraits::Unwrap

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_bind_internal.h, строка 1300 · function

```
T && base::BindUnwrapTraits::Unwrap(T && o)
```

Границы Ctags · строки 1300–1302

```
1301 Возвращает std::forward<T>(o)
```

<a id="sym-1771451"></a>

## base::BindUnwrapTraits::Unwrap

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_bind_internal.h, строка 1307 · function

```
T * base::BindUnwrapTraits::Unwrap(const cef_internal::UnretainedWrapper<T> & o)
```

Возвращает результат o.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1307–1309

```
1308 Возвращает o.get()
```

<a id="sym-1771452"></a>

## base::BindUnwrapTraits::Unwrap

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_bind_internal.h, строка 1314 · function

```
T * base::BindUnwrapTraits::Unwrap(const cef_internal::RetainedRefWrapper<T> & o)
```

Возвращает результат o.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1314–1316

```
1315 Возвращает o.get()
```

<a id="sym-1771453"></a>

## base::BindUnwrapTraits::Unwrap

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_bind_internal.h, строка 1321 · function

```
T * base::BindUnwrapTraits::Unwrap(const cef_internal::OwnedWrapper<T,Deleter> & o)
```

Возвращает результат o.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1321–1323

```
1322 Возвращает o.get()
```

<a id="sym-1771454"></a>

## base::BindUnwrapTraits::Unwrap

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_bind_internal.h, строка 1328 · function

```
T & base::BindUnwrapTraits::Unwrap(const cef_internal::OwnedRefWrapper<T> & o)
```

Возвращает результат o.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1328–1330

```
1329 Возвращает o.get()
```

<a id="sym-1771455"></a>

## base::BindUnwrapTraits::Unwrap

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_bind_internal.h, строка 1335 · function

```
T base::BindUnwrapTraits::Unwrap(const cef_internal::PassedWrapper<T> & o)
```

Возвращает результат o.Take без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1335–1335

```
1335 Возвращает o.Take()
```

<a id="sym-1771456"></a>

## base::BindUnwrapTraits::Unwrap

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_bind_internal.h, строка 1341 · function

```
T * base::BindUnwrapTraits::Unwrap(const Microsoft::WRL::ComPtr<T> & ptr)
```

Возвращает результат ptr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1341–1341

```
1341 Возвращает ptr.Get()
```

<a id="sym-1771457"></a>

## base::CallbackCancellationTraits::IsCancelled

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_bind_internal.h, строка 1365 · function

```
bool base::CallbackCancellationTraits::IsCancelled(const Functor &,const Receiver & receiver,const Args &...)
```

Возвращает результат применения оператора ! к receiver.

AST · строки 1365–1369

```
1368 Возвращает !receiver
```

<a id="sym-1771458"></a>

## base::CallbackCancellationTraits::MaybeValid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_bind_internal.h, строка 1372 · function

```
bool base::CallbackCancellationTraits::MaybeValid(const Functor &,const Receiver & receiver,const Args &...)
```

AST · строки 1372–1376

```
1375 Возвращает MaybeValidTraits<Receiver>::MaybeValid(receiver)
```

<a id="sym-1771459"></a>

## base::CallbackCancellationTraits::IsCancelled

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_bind_internal.h, строка 1386 · function

```
bool base::CallbackCancellationTraits::IsCancelled(const Functor & functor,const BoundArgs &...)
```

Возвращает результат functor.IsCancelled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1386–1388

```
1387 Возвращает functor.IsCancelled()
```

<a id="sym-1771460"></a>

## base::CallbackCancellationTraits::MaybeValid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_bind_internal.h, строка 1391 · function

```
bool base::CallbackCancellationTraits::MaybeValid(const Functor & functor,const BoundArgs &...)
```

AST · строки 1391–1393

```
1392 Возвращает MaybeValidTraits<Functor>::MaybeValid(functor)
```

<a id="sym-1771461"></a>

## base::CallbackCancellationTraits::IsCancelled

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_bind_internal.h, строка 1402 · function

```
bool base::CallbackCancellationTraits::IsCancelled(const Functor & functor,const BoundArgs &...)
```

Возвращает результат functor.IsCancelled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1402–1404

```
1403 Возвращает functor.IsCancelled()
```

<a id="sym-1771462"></a>

## base::CallbackCancellationTraits::MaybeValid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_bind_internal.h, строка 1407 · function

```
bool base::CallbackCancellationTraits::MaybeValid(const Functor & functor,const BoundArgs &...)
```

AST · строки 1407–1409

```
1408 Возвращает MaybeValidTraits<Functor>::MaybeValid(functor)
```

<a id="sym-1771463"></a>

## base::cef_internal::BindStateBaseRefCountTraits::Destruct

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_callback_internal.h, строка 62 · prototype

```
void base::cef_internal::BindStateBaseRefCountTraits::Destruct(const BindStateBase *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1771464"></a>

## base::cef_internal::BindStateBase::REQUIRE_ADOPTION_FOR_REFCOUNTED_TYPE

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_callback_internal.h, строка 81 · prototype

```
base::cef_internal::BindStateBase::REQUIRE_ADOPTION_FOR_REFCOUNTED_TYPE()
```

[Одноимённые определения макроса](macros.md#macro-1730)

<a id="sym-1771465"></a>

## base::cef_internal::BindStateBase::BindStateBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_callback_internal.h, строка 90 · prototype

```
base::cef_internal::BindStateBase::BindStateBase(const BindStateBase &)
```

Явное объявление · строки 90–90

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1771466"></a>

## base::cef_internal::BindStateBase::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_callback_internal.h, строка 91 · prototype

```
BindStateBase & base::cef_internal::BindStateBase::operator =(const BindStateBase &)
```

Явное объявление · строки 91–91

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1771467"></a>

## base::cef_internal::BindStateBase::BindStateBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_callback_internal.h, строка 94 · prototype

```
base::cef_internal::BindStateBase::BindStateBase(InvokeFuncStorage polymorphic_invoke,void (* destructor)(const BindStateBase *))
```

Реализация для этой записи пока не установлена.

<a id="sym-1771468"></a>

## base::cef_internal::BindStateBase::BindStateBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_callback_internal.h, строка 96 · prototype

```
base::cef_internal::BindStateBase::BindStateBase(InvokeFuncStorage polymorphic_invoke,void (* destructor)(const BindStateBase *),bool (* query_cancellation_traits)(const BindStateBase *,CancellationQueryMode mode))
```

Реализация для этой записи пока не установлена.

<a id="sym-1771469"></a>

## base::cef_internal::BindStateBase::~BindStateBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_callback_internal.h, строка 101 · prototype

```
base::cef_internal::BindStateBase::~BindStateBase()
```

Явное объявление · строки 101–101

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1771470"></a>

## base::cef_internal::BindStateBase::IsCancelled

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_callback_internal.h, строка 114 · function

```
bool base::cef_internal::BindStateBase::IsCancelled() const
```

Возвращает результат query_cancellation_traits_ с аргументами this, IS_CANCELLED. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–116

```
115 Возвращает query_cancellation_traits_(this, IS_CANCELLED)
```

<a id="sym-1771471"></a>

## base::cef_internal::BindStateBase::MaybeValid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_callback_internal.h, строка 118 · function

```
bool base::cef_internal::BindStateBase::MaybeValid() const
```

Возвращает результат query_cancellation_traits_ с аргументами this, MAYBE_VALID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–120

```
119 Возвращает query_cancellation_traits_(this, MAYBE_VALID)
```

<a id="sym-1771472"></a>

## base::cef_internal::CallbackBase::CallbackBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_callback_internal.h, строка 140 · prototype

```
base::cef_internal::CallbackBase::CallbackBase(CallbackBase && c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1771473"></a>

## base::cef_internal::CallbackBase::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_callback_internal.h, строка 141 · prototype

```
CallbackBase & base::cef_internal::CallbackBase::operator =(CallbackBase && c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1771474"></a>

## base::cef_internal::CallbackBase::CallbackBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_callback_internal.h, строка 143 · prototype

```
base::cef_internal::CallbackBase::CallbackBase(const CallbackBaseCopyable & c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1771475"></a>

## base::cef_internal::CallbackBase::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_callback_internal.h, строка 144 · prototype

```
CallbackBase & base::cef_internal::CallbackBase::operator =(const CallbackBaseCopyable & c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1771476"></a>

## base::cef_internal::CallbackBase::CallbackBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_callback_internal.h, строка 146 · prototype

```
base::cef_internal::CallbackBase::CallbackBase(CallbackBaseCopyable && c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1771477"></a>

## base::cef_internal::CallbackBase::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_callback_internal.h, строка 147 · prototype

```
CallbackBase & base::cef_internal::CallbackBase::operator =(CallbackBaseCopyable && c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1771478"></a>

## base::cef_internal::CallbackBase::is_null

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_callback_internal.h, строка 150 · function

```
bool base::cef_internal::CallbackBase::is_null() const
```

Возвращает результат применения оператора ! к bind_state_.

AST · строки 150–150

```
150 Возвращает !bind_state_
```

<a id="sym-1771479"></a>

## base::cef_internal::CallbackBase::operator bool

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_callback_internal.h, строка 151 · function

```
base::cef_internal::CallbackBase::operator bool() const
```

Границы Ctags · строки 151–151

```
151 Возвращает !is_null()
```

<a id="sym-1771480"></a>

## base::cef_internal::CallbackBase::IsCancelled

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_callback_internal.h, строка 157 · prototype

```
bool base::cef_internal::CallbackBase::IsCancelled() const
```

Комментарий исходника

```
Returns true if the callback invocation will be nop due to an cancellation.
It's invalid to call this on uninitialized callback.

Must be called on the Callback's destination sequence.
```

<a id="sym-1771481"></a>

## base::cef_internal::CallbackBase::MaybeValid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_callback_internal.h, строка 163 · prototype

```
bool base::cef_internal::CallbackBase::MaybeValid() const
```

Комментарий исходника

```
If this returns false, the callback invocation will be a nop due to a
cancellation. This may(!) still return true, even on a cancelled callback.

This function is thread-safe.
```

<a id="sym-1771482"></a>

## base::cef_internal::CallbackBase::Reset

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_callback_internal.h, строка 166 · prototype

```
void base::cef_internal::CallbackBase::Reset()
```

Комментарий исходника

```
Returns the Callback into an uninitialized state.
```

<a id="sym-1771483"></a>

## base::cef_internal::CallbackBase::EqualsInternal

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_callback_internal.h, строка 178 · prototype

```
bool base::cef_internal::CallbackBase::EqualsInternal(const CallbackBase & other) const
```

Комментарий исходника

```
Returns true if this callback equals |other|. |other| may be null.
```

<a id="sym-1771484"></a>

## base::cef_internal::CallbackBase::CallbackBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_callback_internal.h, строка 180 · prototype

```
base::cef_internal::CallbackBase::CallbackBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-1771485"></a>

## base::cef_internal::CallbackBase::CallbackBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_callback_internal.h, строка 184 · prototype

```
base::cef_internal::CallbackBase::CallbackBase(BindStateBase * bind_state)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1772.md#sym-1771490) · [вариант 2](symbols-1775.md#sym-1774284) · [вариант 3](symbols-1778.md#sym-1777067)

Комментарий исходника

```
Allow initializing of |bind_state_| via the constructor to avoid default
initialization of the scoped_refptr.
```

<a id="sym-1771486"></a>

## base::cef_internal::CallbackBase::polymorphic_invoke

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_callback_internal.h, строка 186 · function

```
InvokeFuncStorage base::cef_internal::CallbackBase::polymorphic_invoke() const
```

AST · строки 186–188

```
187 Возвращает bind_state_->polymorphic_invoke_
```

<a id="sym-1771487"></a>

## base::cef_internal::CallbackBase::~CallbackBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_callback_internal.h, строка 193 · prototype

```
base::cef_internal::CallbackBase::~CallbackBase()
```

Комментарий исходника

```
Force the destructor to be instantiated inside this translation unit so
that our subclasses will not get inlined versions.  Avoids more template
bloat.
```

<a id="sym-1771488"></a>

## base::cef_internal::CallbackBase::CallbackBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_callback_internal.h, строка 198 · prototype

```
base::cef_internal::CallbackBase::CallbackBase()
```

Явное объявление · строки 198–198

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1771489"></a>

## base::cef_internal::CallbackBase::CallbackBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_callback_internal.h, строка 199 · prototype

```
base::cef_internal::CallbackBase::CallbackBase(CallbackBase &&)
```

Явное объявление · строки 199–199

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1771490"></a>

## base::cef_internal::CallbackBase::CallbackBase

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_callback_internal.h, строка 200 · function

```
base::cef_internal::CallbackBase::CallbackBase(BindStateBase * bind_state)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef CEF_INCLUDE_BASE_INTERNAL_CEF_CALLBACK_INTERNAL_H_
```

AST · строки 200–201

```
201 Инициализирует — : bind_state_(AdoptRef(bind_state))
201 Пустое тело функции.
```

<a id="sym-1771491"></a>

## base::cef_internal::CallbackBaseCopyable::CallbackBaseCopyable

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_callback_internal.h, строка 206 · prototype

```
base::cef_internal::CallbackBaseCopyable::CallbackBaseCopyable(const CallbackBaseCopyable & c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1771492"></a>

## base::cef_internal::CallbackBaseCopyable::CallbackBaseCopyable

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_callback_internal.h, строка 207 · prototype

```
base::cef_internal::CallbackBaseCopyable::CallbackBaseCopyable(CallbackBaseCopyable && c)
```

Явное объявление · строки 207–207

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1771493"></a>

## base::cef_internal::CallbackBaseCopyable::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_callback_internal.h, строка 208 · prototype

```
CallbackBaseCopyable & base::cef_internal::CallbackBaseCopyable::operator =(const CallbackBaseCopyable & c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1771494"></a>

## base::cef_internal::CallbackBaseCopyable::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_callback_internal.h, строка 209 · prototype

```
CallbackBaseCopyable & base::cef_internal::CallbackBaseCopyable::operator =(CallbackBaseCopyable && c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1771495"></a>

## base::cef_internal::CallbackBaseCopyable::CallbackBaseCopyable

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_callback_internal.h, строка 212 · prototype

```
base::cef_internal::CallbackBaseCopyable::CallbackBaseCopyable()
```

Явное объявление · строки 212–212

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1771496"></a>

## base::cef_internal::CallbackBaseCopyable::CallbackBaseCopyable

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_callback_internal.h, строка 213 · function

```
base::cef_internal::CallbackBaseCopyable::CallbackBaseCopyable(BindStateBase * bind_state)
```

AST · строки 213–214

```
214 Инициализирует — : CallbackBase(bind_state)
214 Пустое тело функции.
```

<a id="sym-1771497"></a>

## base::cef_internal::CallbackBaseCopyable::~CallbackBaseCopyable

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_callback_internal.h, строка 215 · prototype

```
base::cef_internal::CallbackBaseCopyable::~CallbackBaseCopyable()
```

Явное объявление · строки 215–215

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1771498"></a>

## base::cef_internal::ThenHelper::CreateTrampoline

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_callback_internal.h, строка 235 · function

```
auto base::cef_internal::ThenHelper::CreateTrampoline()
```

AST · строки 235–241

```
236 Возвращает [](OriginalCallback<void(OriginalArgs...)> c1, ThenCallback<ThenR(ThenArgs...)> c2, OriginalArgs... c1_args) { std::move(c1).Run(std::forward<OriginalArgs>(c1_args)...); return std::move(c2).Run(); }
```

<a id="sym-1771499"></a>

## base::cef_internal::ThenHelper::CreateTrampoline::__anoncac70e9e0102

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_callback_internal.h, строка 237 · function

```
base::cef_internal::ThenHelper::CreateTrampoline::__anoncac70e9e0102(OriginalCallback<void(OriginalArgs...)> c1, ThenCallback<ThenR(ThenArgs...)> c2, OriginalArgs... c1_args)
```

Лямбда AST · строки 237–240

```
236 Захват лямбды — []
238 Вызывает std::move(c1).Run(std::forward<OriginalArgs>(c1_args)...)
239 Возвращает std::move(c2).Run()
```

<a id="sym-1771500"></a>

## base::cef_internal::ThenHelper::CreateTrampoline

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_callback_internal.h, строка 263 · function

```
auto base::cef_internal::ThenHelper::CreateTrampoline()
```

AST · строки 263–269

```
264 Возвращает [](OriginalCallback<OriginalR(OriginalArgs...)> c1, ThenCallback<ThenR(ThenArgs...)> c2, OriginalArgs... c1_args) { return std::move(c2).Run( std::move(c1).Run(std::forward<OriginalArgs>(c1_args)...)); }
```

<a id="sym-1771501"></a>

## base::cef_internal::ThenHelper::CreateTrampoline::__anoncac70e9e0202

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_callback_internal.h, строка 265 · function

```
base::cef_internal::ThenHelper::CreateTrampoline::__anoncac70e9e0202(OriginalCallback<OriginalR(OriginalArgs...)> c1, ThenCallback<ThenR(ThenArgs...)> c2, OriginalArgs... c1_args)
```

Лямбда AST · строки 265–268

```
264 Захват лямбды — []
266 Возвращает std::move(c2).Run( std::move(c1).Run(std::forward<OriginalArgs>(c1_args)...))
```

<a id="sym-1771502"></a>

## base::cef_internal::LockImpl::LockImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_lock_impl.h, строка 57 · prototype

```
base::cef_internal::LockImpl::LockImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1771503"></a>

## base::cef_internal::LockImpl::LockImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_lock_impl.h, строка 59 · prototype

```
base::cef_internal::LockImpl::LockImpl(const LockImpl &)
```

Явное объявление · строки 59–59

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1771504"></a>

## base::cef_internal::LockImpl::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_lock_impl.h, строка 60 · prototype

```
LockImpl & base::cef_internal::LockImpl::operator =(const LockImpl &)
```

Явное объявление · строки 60–60

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1771505"></a>

## base::cef_internal::LockImpl::~LockImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_lock_impl.h, строка 62 · prototype

```
base::cef_internal::LockImpl::~LockImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1771506"></a>

## base::cef_internal::LockImpl::Try

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_lock_impl.h, строка 66 · prototype

```
bool base::cef_internal::LockImpl::Try()
```

Комментарий исходника

```
If the lock is not held, take it and return true.  If the lock is already
held by something else, immediately return false.
```

<a id="sym-1771507"></a>

## base::cef_internal::LockImpl::Lock

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_lock_impl.h, строка 69 · prototype

```
void base::cef_internal::LockImpl::Lock()
```

Комментарий исходника

```
Take the lock, blocking until it is available if necessary.
```

<a id="sym-1771508"></a>

## base::cef_internal::LockImpl::Unlock

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_lock_impl.h, строка 73 · prototype

```
void base::cef_internal::LockImpl::Unlock()
```

Комментарий исходника

```
Release the lock.  This must only be called by the lock's holder: after
a successful call to Try, or a call to Lock.
```

<a id="sym-1771509"></a>

## base::cef_internal::LockImpl::native_handle

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_lock_impl.h, строка 78 · function

```
NativeHandle * base::cef_internal::LockImpl::native_handle()
```

Применяет унарный оператор & к native_handle_ и возвращает результат.

AST · строки 78–78

```
78 Возвращает &native_handle_
```

<a id="sym-1771510"></a>

## base::cef_internal::ThreadCheckerImpl::ThreadCheckerImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_thread_checker_impl.h, строка 50 · prototype

```
base::cef_internal::ThreadCheckerImpl::ThreadCheckerImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1771511"></a>

## base::cef_internal::ThreadCheckerImpl::~ThreadCheckerImpl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_thread_checker_impl.h, строка 51 · prototype

```
base::cef_internal::ThreadCheckerImpl::~ThreadCheckerImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1771512"></a>

## base::cef_internal::ThreadCheckerImpl::CalledOnValidThread

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_thread_checker_impl.h, строка 53 · prototype

```
bool base::cef_internal::ThreadCheckerImpl::CalledOnValidThread() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1771513"></a>

## base::cef_internal::ThreadCheckerImpl::DetachFromThread

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_thread_checker_impl.h, строка 58 · prototype

```
void base::cef_internal::ThreadCheckerImpl::DetachFromThread()
```

Комментарий исходника

```
Changes the thread that is checked for in CalledOnValidThread.  This may
be useful when an object may be created on one thread and then used
exclusively on another thread.
```

<a id="sym-1771514"></a>

## base::cef_internal::ThreadCheckerImpl::EnsureThreadIdAssigned

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/base/internal/cef_thread_checker_impl.h, строка 61 · prototype

```
void base::cef_internal::ThreadCheckerImpl::EnsureThreadIdAssigned() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1771515"></a>

## cef_execute_process

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_app_capi.h, строка 128 · prototype

```
CEF_EXPORT int cef_execute_process(const cef_main_args_t * args,cef_app_t * application,void * windows_sandbox_info)
```

Комментарий исходника

```

This function should be called from the application entry point function to
execute a secondary process. It can be used to run secondary processes from
the browser client executable (default behavior) or from a separate
executable specified by the cef_settings_t.browser_subprocess_path value. If
called for the browser process (identified by no "type" command-line value)
it will return immediately with a value of -1. If called for a recognized
secondary process it will block until the process should exit and then
return the process exit code. The |application| parameter may be NULL. The
|windows_sandbox_info| parameter is only used on Windows and may be NULL
(see cef_sandbox_win.h for details).
```

<a id="sym-1771516"></a>

## cef_initialize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_app_capi.h, строка 142 · prototype

```
CEF_EXPORT int cef_initialize(const cef_main_args_t * args,const struct _cef_settings_t * settings,cef_app_t * application,void * windows_sandbox_info)
```

Комментарий исходника

```

This function should be called on the main application thread to initialize
the CEF browser process. The |application| parameter may be NULL. Returns
true (1) if initialization succeeds. Returns false (0) if initialization
fails or if early exit is desired (for example, due to process singleton
relaunch behavior). If this function returns false (0) then the application
should exit immediately without calling any other CEF functions except,
optionally, CefGetErrorCode. The |windows_sandbox_info| parameter is only
used on Windows and may be NULL (see cef_sandbox_win.h for details).
```

<a id="sym-1771517"></a>

## cef_get_exit_code

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_app_capi.h, строка 156 · prototype

```
CEF_EXPORT int cef_get_exit_code(void)
```

Комментарий исходника

```

This function can optionally be called on the main application thread after
CefInitialize to retrieve the initialization exit code. When CefInitialize
returns true (1) the exit code will be 0 (CEF_RESULT_CODE_NORMAL_EXIT).
Otherwise, see cef_resultcode_t for possible exit code values including
browser process initialization errors and normal early exit conditions (such
as CEF_RESULT_CODE_NORMAL_EXIT_PROCESS_NOTIFIED for process singleton
relaunch behavior).
```

<a id="sym-1771518"></a>

## cef_shutdown

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_app_capi.h, строка 163 · prototype

```
CEF_EXPORT void cef_shutdown(void)
```

Комментарий исходника

```

This function should be called on the main application thread to shut down
the CEF browser process before the application exits. Do not call any other
CEF functions after calling this function.
```

<a id="sym-1771519"></a>

## cef_do_message_loop_work

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_app_capi.h, строка 180 · prototype

```
CEF_EXPORT void cef_do_message_loop_work(void)
```

Комментарий исходника

```

Perform a single iteration of CEF message loop processing. This function is
provided for cases where the CEF message loop must be integrated into an
existing application message loop. Use of this function is not recommended
for most users; use either the cef_run_message_loop() function or
cef_settings_t.multi_threaded_message_loop if possible. When using this
function care must be taken to balance performance against excessive CPU
usage. It is recommended to enable the cef_settings_t.external_message_pump
option when using this function so that
cef_browser_process_handler_t::on_schedule_message_pump_work() callbacks can
facilitate the scheduling process. This function should only be called on
the main application thread and only if cef_initialize() is called with a
cef_settings_t.multi_threaded_message_loop value of false (0). This function
will not block.
```

<a id="sym-1771520"></a>

## cef_run_message_loop

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_app_capi.h, строка 190 · prototype

```
CEF_EXPORT void cef_run_message_loop(void)
```

Комментарий исходника

```

Run the CEF message loop. Use this function instead of an application-
provided message loop to get the best balance between performance and CPU
usage. This function should only be called on the main application thread
and only if cef_initialize() is called with a
cef_settings_t.multi_threaded_message_loop value of false (0). This function
will block until a quit message is received by the system.
```

<a id="sym-1771521"></a>

## cef_quit_message_loop

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_app_capi.h, строка 197 · prototype

```
CEF_EXPORT void cef_quit_message_loop(void)
```

Комментарий исходника

```

Quit the CEF message loop that was started by calling
cef_run_message_loop(). This function should only be called on the main
application thread and only if cef_run_message_loop() was used.
```

<a id="sym-1771522"></a>

## _cef_browser_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_browser_capi.h, строка 182 · prototype

```
_cef_browser_t::size_t(CEF_CALLBACK * get_frame_count)
```

Комментарий исходника

```

Returns the number of frames that currently exist.
```

<a id="sym-1771523"></a>

## _cef_browser_host_t::cef_window_handle_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_browser_capi.h, строка 338 · prototype

```
_cef_browser_host_t::cef_window_handle_t(CEF_CALLBACK * get_window_handle)
```

Комментарий исходника

```

Retrieve the window handle (if any) for this browser. If this browser is
wrapped in a cef_browser_view_t this function should be called on the
browser process UI thread and it will return the handle for the top-level
native window.
```

<a id="sym-1771524"></a>

## _cef_browser_host_t::cef_window_handle_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_browser_capi.h, строка 347 · prototype

```
_cef_browser_host_t::cef_window_handle_t(CEF_CALLBACK * get_opener_window_handle)
```

Комментарий исходника

```

Retrieve the window handle (if any) of the browser that opened this
browser. Will return NULL for non-popup browsers or if this browser is
wrapped in a cef_browser_view_t. This function can be used in combination
with custom handling of modal windows.
```

<a id="sym-1771525"></a>

## _cef_browser_host_t::cef_runtime_style_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_browser_capi.h, строка 978 · prototype

```
_cef_browser_host_t::cef_runtime_style_t(CEF_CALLBACK * get_runtime_style)
```

Комментарий исходника

```

Returns the runtime style for this browser (ALLOY or CHROME). See
cef_runtime_style_t documentation for details.
```

<a id="sym-1771526"></a>

## cef_browser_host_create_browser

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_browser_capi.h, строка 992 · prototype

```
CEF_EXPORT int cef_browser_host_create_browser(const cef_window_info_t * windowInfo,struct _cef_client_t * client,const cef_string_t * url,const struct _cef_browser_settings_t * settings,struct _cef_dictionary_value_t * extra_info,struct _cef_request_context_t * request_context)
```

Комментарий исходника

```

Create a new browser using the window parameters specified by |windowInfo|.
All values will be copied internally and the actual window (if any) will be
created on the UI thread. If |request_context| is NULL the global request
context will be used. This function can be called on any browser process
thread and will not block. The optional |extra_info| parameter provides an
opportunity to specify extra information specific to the created browser
that will be passed to cef_render_process_handler_t::on_browser_created() in
the render process.
```

<a id="sym-1771527"></a>

## cef_browser_host_create_browser_sync

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_browser_capi.h, строка 1008 · prototype

```
CEF_EXPORT cef_browser_t * cef_browser_host_create_browser_sync(const cef_window_info_t * windowInfo,struct _cef_client_t * client,const cef_string_t * url,const struct _cef_browser_settings_t * settings,struct _cef_dictionary_value_t * extra_info,struct _cef_request_context_t * request_context)
```

Комментарий исходника

```

Create a new browser using the window parameters specified by |windowInfo|.
If |request_context| is NULL the global request context will be used. This
function can only be called on the browser process UI thread. The optional
|extra_info| parameter provides an opportunity to specify extra information
specific to the created browser that will be passed to
cef_render_process_handler_t::on_browser_created() in the render process.
```

<a id="sym-1771528"></a>

## _cef_command_line_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_command_line_capi.h, строка 118 · prototype

```
_cef_command_line_t::cef_string_userfree_t(CEF_CALLBACK * get_command_line_string)
```

Комментарий исходника

```

Constructs and returns the represented command line string. Use this
function cautiously because quoting behavior is unclear.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771529"></a>

## _cef_command_line_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_command_line_capi.h, строка 125 · prototype

```
_cef_command_line_t::cef_string_userfree_t(CEF_CALLBACK * get_program)
```

Комментарий исходника

```

Get the program part of the command line string (the first item).

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771530"></a>

## _cef_command_line_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_command_line_capi.h, строка 150 · prototype

```
_cef_command_line_t::cef_string_userfree_t(CEF_CALLBACK * get_switch_value)
```

Комментарий исходника

```

Returns the value associated with the given switch. If the switch has no
value or isn't present this function returns the NULL string.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771531"></a>

## cef_command_line_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_command_line_capi.h, строка 203 · prototype

```
CEF_EXPORT cef_command_line_t * cef_command_line_create(void)
```

Комментарий исходника

```

Create a new cef_command_line_t instance.
```

<a id="sym-1771532"></a>

## cef_command_line_get_global

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_command_line_capi.h, строка 209 · prototype

```
CEF_EXPORT cef_command_line_t * cef_command_line_get_global(void)
```

Комментарий исходника

```

Returns the singleton global cef_command_line_t object. The returned object
will be read-only.
```

<a id="sym-1771533"></a>

## _cef_context_menu_params_t::cef_context_menu_type_flags_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_context_menu_handler_capi.h, строка 233 · prototype

```
_cef_context_menu_params_t::cef_context_menu_type_flags_t(CEF_CALLBACK * get_type_flags)
```

Комментарий исходника

```

Returns flags representing the type of node that the context menu was
invoked on.
```

<a id="sym-1771534"></a>

## _cef_context_menu_params_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_context_menu_handler_capi.h, строка 241 · prototype

```
_cef_context_menu_params_t::cef_string_userfree_t(CEF_CALLBACK * get_link_url)
```

Комментарий исходника

```

Returns the URL of the link, if any, that encloses the node that the
context menu was invoked on.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771535"></a>

## _cef_context_menu_params_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_context_menu_handler_capi.h, строка 249 · prototype

```
_cef_context_menu_params_t::cef_string_userfree_t(CEF_CALLBACK * get_unfiltered_link_url)
```

Комментарий исходника

```

Returns the link URL, if any, to be used ONLY for "copy link address". We
don't validate this field in the frontend process.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771536"></a>

## _cef_context_menu_params_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_context_menu_handler_capi.h, строка 258 · prototype

```
_cef_context_menu_params_t::cef_string_userfree_t(CEF_CALLBACK * get_source_url)
```

Комментарий исходника

```

Returns the source URL, if any, for the element that the context menu was
invoked on. Example of elements with source URLs are img, audio, and
video.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771537"></a>

## _cef_context_menu_params_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_context_menu_handler_capi.h, строка 273 · prototype

```
_cef_context_menu_params_t::cef_string_userfree_t(CEF_CALLBACK * get_title_text)
```

Комментарий исходника

```

Returns the title text or the alt text if the context menu was invoked on
an image.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771538"></a>

## _cef_context_menu_params_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_context_menu_handler_capi.h, строка 281 · prototype

```
_cef_context_menu_params_t::cef_string_userfree_t(CEF_CALLBACK * get_page_url)
```

Комментарий исходника

```

Returns the URL of the top level page that the context menu was invoked
on.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771539"></a>

## _cef_context_menu_params_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_context_menu_handler_capi.h, строка 288 · prototype

```
_cef_context_menu_params_t::cef_string_userfree_t(CEF_CALLBACK * get_frame_url)
```

Комментарий исходника

```

Returns the URL of the subframe that the context menu was invoked on.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771540"></a>

## _cef_context_menu_params_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_context_menu_handler_capi.h, строка 296 · prototype

```
_cef_context_menu_params_t::cef_string_userfree_t(CEF_CALLBACK * get_frame_charset)
```

Комментарий исходника

```

Returns the character encoding of the subframe that the context menu was
invoked on.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771541"></a>

## _cef_context_menu_params_t::cef_context_menu_media_type_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_context_menu_handler_capi.h, строка 302 · prototype

```
_cef_context_menu_params_t::cef_context_menu_media_type_t(CEF_CALLBACK * get_media_type)
```

Комментарий исходника

```

Returns the type of context node that the context menu was invoked on.
```

<a id="sym-1771542"></a>

## _cef_context_menu_params_t::cef_context_menu_media_state_flags_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_context_menu_handler_capi.h, строка 309 · prototype

```
_cef_context_menu_params_t::cef_context_menu_media_state_flags_t(CEF_CALLBACK * get_media_state_flags)
```

Комментарий исходника

```

Returns flags representing the actions supported by the media element, if
any, that the context menu was invoked on.
```

<a id="sym-1771543"></a>

## _cef_context_menu_params_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_context_menu_handler_capi.h, строка 317 · prototype

```
_cef_context_menu_params_t::cef_string_userfree_t(CEF_CALLBACK * get_selection_text)
```

Комментарий исходника

```

Returns the text of the selection, if any, that the context menu was
invoked on.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771544"></a>

## _cef_context_menu_params_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_context_menu_handler_capi.h, строка 325 · prototype

```
_cef_context_menu_params_t::cef_string_userfree_t(CEF_CALLBACK * get_misspelled_word)
```

Комментарий исходника

```

Returns the text of the misspelled word, if any, that the context menu was
invoked on.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771545"></a>

## _cef_context_menu_params_t::cef_context_menu_edit_state_flags_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_context_menu_handler_capi.h, строка 353 · prototype

```
_cef_context_menu_params_t::cef_context_menu_edit_state_flags_t(CEF_CALLBACK * get_edit_state_flags)
```

Комментарий исходника

```

Returns flags representing the actions supported by the editable node, if
any, that the context menu was invoked on.
```

<a id="sym-1771546"></a>

## cef_cookie_manager_get_global_manager

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_cookie_capi.h, строка 132 · prototype

```
CEF_EXPORT cef_cookie_manager_t * cef_cookie_manager_get_global_manager(struct _cef_completion_callback_t * callback)
```

Комментарий исходника

```

Returns the global cookie manager. By default data will be stored at
cef_settings_t.cache_path if specified or in memory otherwise. If |callback|
is non-NULL it will be executed asnychronously on the UI thread after the
manager's storage has been initialized. Using this function is equivalent to
calling cef_request_context_t::cef_request_context_get_global_context()-
>GetDefaultCookieManager().
```

<a id="sym-1771547"></a>

## cef_crash_reporting_enabled

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_crash_util_capi.h, строка 142 · prototype

```
CEF_EXPORT int cef_crash_reporting_enabled(void)
```

Комментарий исходника

```

Crash reporting is configured using an INI-style config file named
"crash_reporter.cfg". On Windows and Linux this file must be placed next to
the main application executable. On macOS this file must be placed in the
top-level app bundle Resources directory (e.g.
"<appname>.app/Contents/Resources"). File contents are as follows:

<pre>
# Comments start with a hash character and must be on their own line.

[Config]
ProductName=<Value of the "prod" crash key; defaults to "cef">
ProductVersion=<Value of the "ver" crash key; defaults to the CEF version>
AppName=<Windows only; App-specific folder name component for storing crash
information; default to "CEF">
ExternalHandler=<Windows only; Name of the external handler exe to use
instead of re-launching the main exe; default to empty>
BrowserCrashForwardingEnabled=<macOS only; True if browser process crashes
should be forwarded to the system crash
reporter; default to false>
ServerURL=<crash server URL; default to empty>
RateLimitEnabled=<True if uploads should be rate limited; default to true>
MaxUploadsPerDay=<Max uploads per 24 hours, used if rate limit is enabled;
default to 5>
MaxDatabaseSizeInMb=<Total crash report disk usage greater than this value
will cause older reports to be deleted; default to 20>
MaxDatabaseAgeInDays=<Crash reports older than this value will be deleted;
default to 5>

[CrashKeys]
my_key1=<small|medium|large>
my_key2=<small|medium|large>
</pre>

<b>Config section:</b>

If "ProductName" and/or "ProductVersion" are set then the specified values
will be included in the crash dump metadata. On macOS if these values are
set to NULL then they will be retrieved from the Info.plist file using the
"CFBundleName" and "CFBundleShortVersionString" keys respectively.

If "AppName" is set on Windows then crash report information (metrics,
database and dumps) will be stored locally on disk under the
"C:\Users\[CurrentUser]\AppData\Local\[AppName]\User Data" folder. On other
platforms the cef_settings_t.root_cache_path value will be used.

If "ExternalHandler" is set on Windows then the specified exe will be
launched as the crashpad-handler instead of re-launching the main process
exe. The value can be an absolute path or a path relative to the main exe
directory. On Linux the cef_settings_t.browser_subprocess_path value will be
used. On macOS the existing subprocess app bundle will be used.

If "BrowserCrashForwardingEnabled" is set to true (1) on macOS then browser
process crashes will be forwarded to the system crash reporter. This results
in the crash UI dialog being displayed to the user and crash reports being
logged under "~/Library/Logs/DiagnosticReports". Forwarding of crash reports
from non-browser processes and Debug builds is always disabled.

If "ServerURL" is set then crashes will be uploaded as a multi-part POST
request to the specified URL. Otherwise, reports will only be stored locally
on disk.

If "RateLimitEnabled" is set to true (1) then crash report uploads will be
rate limited as follows:
1. If "MaxUploadsPerDay" is set to a positive value then at most the
specified number of crashes will be uploaded in each 24 hour period.
2. If crash upload fails due to a network or server error then an
incremental backoff delay up to a maximum of 24 hours will be applied
for retries.
3. If a backoff delay is applied and "MaxUploadsPerDay" is > 1 then the
"MaxUploadsPerDay" value will be reduced to 1 until the client is
restarted. This helps to avoid an upload flood when the network or
server error is resolved.
Rate limiting is not supported on Linux.

If "MaxDatabaseSizeInMb" is set to a positive value then crash report
storage on disk will be limited to that size in megabytes. For example, on
Windows each dump is about 600KB so a "MaxDatabaseSizeInMb" value of 20
equates to about 34 crash reports stored on disk. Not supported on Linux.

If "MaxDatabaseAgeInDays" is set to a positive value then crash reports
older than the specified age in days will be deleted. Not supported on
Linux.

<b>CrashKeys section:</b>

A maximum of 26 crash keys of each size can be specified for use by the
application. Crash key values will be truncated based on the specified size
(small = 64 bytes, medium = 256 bytes, large = 1024 bytes). The value of
crash keys can be set from any thread or process using the
CefSetCrashKeyValue function. These key/value pairs will be sent to the
crash server along with the crash dump file.
```

<a id="sym-1771548"></a>

## cef_set_crash_key_value

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_crash_util_capi.h, строка 147 · prototype

```
CEF_EXPORT void cef_set_crash_key_value(const cef_string_t * key,const cef_string_t * value)
```

Комментарий исходника

```

Sets or clears a specific key-value pair from the crash metadata.
```

<a id="sym-1771549"></a>

## _cef_domdocument_t::cef_dom_document_type_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_dom_capi.h, строка 86 · prototype

```
_cef_domdocument_t::cef_dom_document_type_t(CEF_CALLBACK * get_type)
```

Комментарий исходника

```

Returns the document type.
```

<a id="sym-1771550"></a>

## _cef_domdocument_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_dom_capi.h, строка 111 · prototype

```
_cef_domdocument_t::cef_string_userfree_t(CEF_CALLBACK * get_title)
```

Комментарий исходника

```

Returns the title of an HTML document.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771551"></a>

## _cef_domdocument_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_dom_capi.h, строка 147 · prototype

```
_cef_domdocument_t::cef_string_userfree_t(CEF_CALLBACK * get_selection_as_markup)
```

Комментарий исходника

```

Returns the contents of this selection as markup.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771552"></a>

## _cef_domdocument_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_dom_capi.h, строка 154 · prototype

```
_cef_domdocument_t::cef_string_userfree_t(CEF_CALLBACK * get_selection_as_text)
```

Комментарий исходника

```

Returns the contents of this selection as text.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771553"></a>

## _cef_domdocument_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_dom_capi.h, строка 161 · prototype

```
_cef_domdocument_t::cef_string_userfree_t(CEF_CALLBACK * get_base_url)
```

Комментарий исходника

```

Returns the base URL for the document.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771554"></a>

## _cef_domdocument_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_dom_capi.h, строка 169 · prototype

```
_cef_domdocument_t::cef_string_userfree_t(CEF_CALLBACK * get_complete_url)
```

Комментарий исходника

```

Returns a complete URL based on the document base URL and the specified
partial URL.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771555"></a>

## _cef_domnode_t::cef_dom_node_type_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_dom_capi.h, строка 187 · prototype

```
_cef_domnode_t::cef_dom_node_type_t(CEF_CALLBACK * get_type)
```

Комментарий исходника

```

Returns the type for this node.
```

<a id="sym-1771556"></a>

## _cef_domnode_t::cef_dom_form_control_type_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_dom_capi.h, строка 212 · prototype

```
_cef_domnode_t::cef_dom_form_control_type_t(CEF_CALLBACK * get_form_control_element_type)
```

Комментарий исходника

```

Returns the type of this form control element node.
```

<a id="sym-1771557"></a>

## _cef_domnode_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_dom_capi.h, строка 226 · prototype

```
_cef_domnode_t::cef_string_userfree_t(CEF_CALLBACK * get_name)
```

Комментарий исходника

```

Returns the name of this node.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771558"></a>

## _cef_domnode_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_dom_capi.h, строка 232 · prototype

```
_cef_domnode_t::cef_string_userfree_t(CEF_CALLBACK * get_value)
```

Комментарий исходника

```

Returns the value of this node.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771559"></a>

## _cef_domnode_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_dom_capi.h, строка 244 · prototype

```
_cef_domnode_t::cef_string_userfree_t(CEF_CALLBACK * get_as_markup)
```

Комментарий исходника

```

Returns the contents of this node as markup.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771560"></a>

## _cef_domnode_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_dom_capi.h, строка 291 · prototype

```
_cef_domnode_t::cef_string_userfree_t(CEF_CALLBACK * get_element_tag_name)
```

Комментарий исходника

```

Returns the tag name of this element.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771561"></a>

## _cef_domnode_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_dom_capi.h, строка 309 · prototype

```
_cef_domnode_t::cef_string_userfree_t(CEF_CALLBACK * get_element_attribute)
```

Комментарий исходника

```

Returns the element attribute named |attrName|.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771562"></a>

## _cef_domnode_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_dom_capi.h, строка 331 · prototype

```
_cef_domnode_t::cef_string_userfree_t(CEF_CALLBACK * get_element_inner_text)
```

Комментарий исходника

```

Returns the inner text of the element.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771563"></a>

## _cef_domnode_t::cef_rect_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_dom_capi.h, строка 338 · prototype

```
_cef_domnode_t::cef_rect_t(CEF_CALLBACK * get_element_bounds)
```

Комментарий исходника

```

Returns the bounds of the element in device pixels. Use
"window.devicePixelRatio" to convert to/from CSS pixels.
```

<a id="sym-1771564"></a>

## _cef_download_item_t::cef_download_interrupt_reason_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_download_item_capi.h, строка 87 · prototype

```
_cef_download_item_t::cef_download_interrupt_reason_t(CEF_CALLBACK * get_interrupt_reason)
```

Комментарий исходника

```

Returns the most recent interrupt reason.
```

<a id="sym-1771565"></a>

## _cef_download_item_t::int64_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_download_item_capi.h, строка 93 · prototype

```
_cef_download_item_t::int64_t(CEF_CALLBACK * get_current_speed)
```

Комментарий исходника

```

Returns a simple speed estimate in bytes/s.
```

<a id="sym-1771566"></a>

## _cef_download_item_t::int64_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_download_item_capi.h, строка 104 · prototype

```
_cef_download_item_t::int64_t(CEF_CALLBACK * get_total_bytes)
```

Комментарий исходника

```

Returns the total number of bytes.
```

<a id="sym-1771567"></a>

## _cef_download_item_t::int64_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_download_item_capi.h, строка 109 · prototype

```
_cef_download_item_t::int64_t(CEF_CALLBACK * get_received_bytes)
```

Комментарий исходника

```

Returns the number of received bytes.
```

<a id="sym-1771568"></a>

## _cef_download_item_t::cef_basetime_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_download_item_capi.h, строка 114 · prototype

```
_cef_download_item_t::cef_basetime_t(CEF_CALLBACK * get_start_time)
```

Комментарий исходника

```

Returns the time that the download started.
```

<a id="sym-1771569"></a>

## _cef_download_item_t::cef_basetime_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_download_item_capi.h, строка 120 · prototype

```
_cef_download_item_t::cef_basetime_t(CEF_CALLBACK * get_end_time)
```

Комментарий исходника

```

Returns the time that the download ended.
```

<a id="sym-1771570"></a>

## _cef_download_item_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_download_item_capi.h, строка 126 · prototype

```
_cef_download_item_t::cef_string_userfree_t(CEF_CALLBACK * get_full_path)
```

Комментарий исходника

```

Returns the full path to the downloaded or downloading file.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771571"></a>

## _cef_download_item_t::uint32_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_download_item_capi.h, строка 132 · prototype

```
_cef_download_item_t::uint32_t(CEF_CALLBACK * get_id)
```

Комментарий исходника

```

Returns the unique identifier for this download.
```

<a id="sym-1771572"></a>

## _cef_download_item_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_download_item_capi.h, строка 138 · prototype

```
_cef_download_item_t::cef_string_userfree_t(CEF_CALLBACK * get_url)
```

Комментарий исходника

```

Returns the URL.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771573"></a>

## _cef_download_item_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_download_item_capi.h, строка 145 · prototype

```
_cef_download_item_t::cef_string_userfree_t(CEF_CALLBACK * get_original_url)
```

Комментарий исходника

```

Returns the original URL before any redirections.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771574"></a>

## _cef_download_item_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_download_item_capi.h, строка 152 · prototype

```
_cef_download_item_t::cef_string_userfree_t(CEF_CALLBACK * get_suggested_file_name)
```

Комментарий исходника

```

Returns the suggested file name.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771575"></a>

## _cef_download_item_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_download_item_capi.h, строка 159 · prototype

```
_cef_download_item_t::cef_string_userfree_t(CEF_CALLBACK * get_content_disposition)
```

Комментарий исходника

```

Returns the content disposition.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771576"></a>

## _cef_download_item_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_download_item_capi.h, строка 166 · prototype

```
_cef_download_item_t::cef_string_userfree_t(CEF_CALLBACK * get_mime_type)
```

Комментарий исходника

```

Returns the mime type.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771577"></a>

## _cef_drag_data_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_drag_data_capi.h, строка 90 · prototype

```
_cef_drag_data_t::cef_string_userfree_t(CEF_CALLBACK * get_link_url)
```

Комментарий исходника

```

Return the link URL that is being dragged.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771578"></a>

## _cef_drag_data_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_drag_data_capi.h, строка 97 · prototype

```
_cef_drag_data_t::cef_string_userfree_t(CEF_CALLBACK * get_link_title)
```

Комментарий исходника

```

Return the title associated with the link being dragged.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771579"></a>

## _cef_drag_data_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_drag_data_capi.h, строка 104 · prototype

```
_cef_drag_data_t::cef_string_userfree_t(CEF_CALLBACK * get_link_metadata)
```

Комментарий исходника

```

Return the metadata, if any, associated with the link being dragged.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771580"></a>

## _cef_drag_data_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_drag_data_capi.h, строка 111 · prototype

```
_cef_drag_data_t::cef_string_userfree_t(CEF_CALLBACK * get_fragment_text)
```

Комментарий исходника

```

Return the plain text fragment that is being dragged.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771581"></a>

## _cef_drag_data_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_drag_data_capi.h, строка 118 · prototype

```
_cef_drag_data_t::cef_string_userfree_t(CEF_CALLBACK * get_fragment_html)
```

Комментарий исходника

```

Return the text/html fragment that is being dragged.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771582"></a>

## _cef_drag_data_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_drag_data_capi.h, строка 126 · prototype

```
_cef_drag_data_t::cef_string_userfree_t(CEF_CALLBACK * get_fragment_base_url)
```

Комментарий исходника

```

Return the base URL that the fragment came from. This value is used for
resolving relative URLs and may be NULL.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771583"></a>

## _cef_drag_data_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_drag_data_capi.h, строка 133 · prototype

```
_cef_drag_data_t::cef_string_userfree_t(CEF_CALLBACK * get_file_name)
```

Комментарий исходника

```

Return the name of the file being dragged out of the browser window.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771584"></a>

## _cef_drag_data_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_drag_data_capi.h, строка 142 · prototype

```
_cef_drag_data_t::size_t(CEF_CALLBACK * get_file_contents)
```

Комментарий исходника

```

Write the contents of the file being dragged out of the web view into
|writer|. Returns the number of bytes sent to |writer|. If |writer| is
NULL this function will return the size of the file contents in bytes.
Call get_file_name() to get a suggested name for the file.
```

<a id="sym-1771585"></a>

## _cef_drag_data_t::cef_point_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_drag_data_capi.h, строка 223 · prototype

```
_cef_drag_data_t::cef_point_t(CEF_CALLBACK * get_image_hotspot)
```

Комментарий исходника

```

Get the image hotspot (drag start location relative to image dimensions).
```

<a id="sym-1771586"></a>

## cef_drag_data_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_drag_data_capi.h, строка 234 · prototype

```
CEF_EXPORT cef_drag_data_t * cef_drag_data_create(void)
```

Комментарий исходника

```

Create a new cef_drag_data_t object.
```

<a id="sym-1771587"></a>

## cef_create_directory

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_file_util_capi.h, строка 55 · prototype

```
CEF_EXPORT int cef_create_directory(const cef_string_t * full_path)
```

Комментарий исходника

```

Creates a directory and all parent directories if they don't already exist.
Returns true (1) on successful creation or if the directory already exists.
The directory is only readable by the current user. Calling this function on
the browser process UI or IO threads is not allowed.
```

<a id="sym-1771588"></a>

## cef_get_temp_directory

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_file_util_capi.h, строка 65 · prototype

```
CEF_EXPORT int cef_get_temp_directory(cef_string_t * temp_dir)
```

Комментарий исходника

```

Get the temporary directory provided by the system.

WARNING: In general, you should use the temp directory variants below
instead of this function. Those variants will ensure that the proper
permissions are set so that other users on the system can't edit them while
they're open (which could lead to security issues).
```

<a id="sym-1771589"></a>

## cef_create_new_temp_directory

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_file_util_capi.h, строка 74 · prototype

```
CEF_EXPORT int cef_create_new_temp_directory(const cef_string_t * prefix,cef_string_t * new_temp_path)
```

Комментарий исходника

```

Creates a new directory. On Windows if |prefix| is provided the new
directory name is in the format of "prefixyyyy". Returns true (1) on success
and sets |new_temp_path| to the full path of the directory that was created.
The directory is only readable by the current user. Calling this function on
the browser process UI or IO threads is not allowed.
```

<a id="sym-1771590"></a>

## cef_create_temp_directory_in_directory

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_file_util_capi.h, строка 85 · prototype

```
CEF_EXPORT int cef_create_temp_directory_in_directory(const cef_string_t * base_dir,const cef_string_t * prefix,cef_string_t * new_dir)
```

Комментарий исходника

```

Creates a directory within another directory. Extra characters will be
appended to |prefix| to ensure that the new directory does not have the same
name as an existing directory. Returns true (1) on success and sets
|new_dir| to the full path of the directory that was created. The directory
is only readable by the current user. Calling this function on the browser
process UI or IO threads is not allowed.
```

<a id="sym-1771591"></a>

## cef_directory_exists

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_file_util_capi.h, строка 94 · prototype

```
CEF_EXPORT int cef_directory_exists(const cef_string_t * path)
```

Комментарий исходника

```

Returns true (1) if the given path exists and is a directory. Calling this
function on the browser process UI or IO threads is not allowed.
```

<a id="sym-1771592"></a>

## cef_delete_file

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_file_util_capi.h, строка 105 · prototype

```
CEF_EXPORT int cef_delete_file(const cef_string_t * path,int recursive)
```

Комментарий исходника

```

Deletes the given path whether it's a file or a directory. If |path| is a
directory all contents will be deleted.  If |recursive| is true (1) any sub-
directories and their contents will also be deleted (equivalent to executing
"rm -rf", so use with caution). On POSIX environments if |path| is a
symbolic link then only the symlink will be deleted. Returns true (1) on
successful deletion or if |path| does not exist. Calling this function on
the browser process UI or IO threads is not allowed.
```

<a id="sym-1771593"></a>

## cef_zip_directory

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_file_util_capi.h, строка 113 · prototype

```
CEF_EXPORT int cef_zip_directory(const cef_string_t * src_dir,const cef_string_t * dest_file,int include_hidden_files)
```

Комментарий исходника

```

Writes the contents of |src_dir| into a zip archive at |dest_file|. If
|include_hidden_files| is true (1) files starting with "." will be included.
Returns true (1) on success.  Calling this function on the browser process
UI or IO threads is not allowed.
```

<a id="sym-1771594"></a>

## cef_load_crlsets_file

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_file_util_capi.h, строка 126 · prototype

```
CEF_EXPORT void cef_load_crlsets_file(const cef_string_t * path)
```

Комментарий исходника

```

Loads the existing "Certificate Revocation Lists" file that is managed by
Google Chrome. This file can generally be found in Chrome's User Data
directory (e.g. "C:\Users\[User]\AppData\Local\Google\Chrome\User Data\" on
Windows) and is updated periodically by Chrome's component updater service.
Must be called in the browser process after the context has been
initialized. See https://dev.chromium.org/Home/chromium-security/crlsets for
background.
```

<a id="sym-1771595"></a>

## _cef_frame_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_frame_capi.h, строка 178 · prototype

```
_cef_frame_t::cef_string_userfree_t(CEF_CALLBACK * get_name)
```

Комментарий исходника

```

Returns the name for this frame. If the frame has an assigned name (for
example, set via the iframe "name" attribute) then that value will be
returned. Otherwise a unique name will be constructed based on the frame
parent hierarchy. The main (top-level) frame will always have an NULL name
value.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771596"></a>

## _cef_frame_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_frame_capi.h, строка 185 · prototype

```
_cef_frame_t::cef_string_userfree_t(CEF_CALLBACK * get_identifier)
```

Комментарий исходника

```

Returns the globally unique identifier for this frame or NULL if the
underlying frame does not yet exist.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771597"></a>

## _cef_frame_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_frame_capi.h, строка 198 · prototype

```
_cef_frame_t::cef_string_userfree_t(CEF_CALLBACK * get_url)
```

Комментарий исходника

```

Returns the URL currently loaded in this frame.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771598"></a>

## cef_is_rtl

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_i18n_util_capi.h, строка 52 · prototype

```
CEF_EXPORT int cef_is_rtl(void)
```

Комментарий исходника

```

Returns true (1) if the application text direction is right-to-left.
```

<a id="sym-1771599"></a>

## _cef_image_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_image_capi.h, строка 115 · prototype

```
_cef_image_t::size_t(CEF_CALLBACK * get_width)
```

Комментарий исходника

```

Returns the image width in density independent pixel (DIP) units.
```

<a id="sym-1771600"></a>

## _cef_image_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_image_capi.h, строка 120 · prototype

```
_cef_image_t::size_t(CEF_CALLBACK * get_height)
```

Комментарий исходника

```

Returns the image height in density independent pixel (DIP) units.
```

<a id="sym-1771601"></a>

## cef_image_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_image_capi.h, строка 200 · prototype

```
CEF_EXPORT cef_image_t * cef_image_create(void)
```

Комментарий исходника

```

Create a new cef_image_t. It will initially be NULL. Use the Add*()
functions to add representations at different scale factors.
```

<a id="sym-1771602"></a>

## cef_media_router_get_global

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_media_router_capi.h, строка 120 · prototype

```
CEF_EXPORT cef_media_router_t * cef_media_router_get_global(struct _cef_completion_callback_t * callback)
```

Комментарий исходника

```

Returns the MediaRouter object associated with the global request context.
If |callback| is non-NULL it will be executed asnychronously on the UI
thread after the manager's storage has been initialized. Equivalent to
calling cef_request_context_t::cef_request_context_get_global_context()-
>get_media_router().
```

<a id="sym-1771603"></a>

## _cef_media_route_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_media_router_capi.h, строка 186 · prototype

```
_cef_media_route_t::cef_string_userfree_t(CEF_CALLBACK * get_id)
```

Комментарий исходника

```

Returns the ID for this route.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771604"></a>

## _cef_media_sink_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_media_router_capi.h, строка 252 · prototype

```
_cef_media_sink_t::cef_string_userfree_t(CEF_CALLBACK * get_id)
```

Комментарий исходника

```

Returns the ID for this sink.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771605"></a>

## _cef_media_sink_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_media_router_capi.h, строка 258 · prototype

```
_cef_media_sink_t::cef_string_userfree_t(CEF_CALLBACK * get_name)
```

Комментарий исходника

```

Returns the name of this sink.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771606"></a>

## _cef_media_sink_t::cef_media_sink_icon_type_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_media_router_capi.h, строка 263 · prototype

```
_cef_media_sink_t::cef_media_sink_icon_type_t(CEF_CALLBACK * get_icon_type)
```

Комментарий исходника

```

Returns the icon type for this sink.
```

<a id="sym-1771607"></a>

## _cef_media_source_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_media_router_capi.h, строка 325 · prototype

```
_cef_media_source_t::cef_string_userfree_t(CEF_CALLBACK * get_id)
```

Комментарий исходника

```

Returns the ID (media source URN or URL) for this source.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771608"></a>

## _cef_menu_model_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_menu_model_capi.h, строка 75 · prototype

```
_cef_menu_model_t::size_t(CEF_CALLBACK * get_count)
```

Комментарий исходника

```

Returns the number of items in this menu.
```

<a id="sym-1771609"></a>

## _cef_menu_model_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_menu_model_capi.h, строка 195 · prototype

```
_cef_menu_model_t::cef_string_userfree_t(CEF_CALLBACK * get_label)
```

Комментарий исходника

```

Returns the label for the specified |command_id| or NULL if not found.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771610"></a>

## _cef_menu_model_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_menu_model_capi.h, строка 203 · prototype

```
_cef_menu_model_t::cef_string_userfree_t(CEF_CALLBACK * get_label_at)
```

Комментарий исходника

```

Returns the label at the specified |index| or NULL if not found due to
invalid range or the index being a separator.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771611"></a>

## _cef_menu_model_t::cef_menu_item_type_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_menu_model_capi.h, строка 224 · prototype

```
_cef_menu_model_t::cef_menu_item_type_t(CEF_CALLBACK * get_type)
```

Комментарий исходника

```

Returns the item type for the specified |command_id|.
```

<a id="sym-1771612"></a>

## _cef_menu_model_t::cef_menu_item_type_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_menu_model_capi.h, строка 230 · prototype

```
_cef_menu_model_t::cef_menu_item_type_t(CEF_CALLBACK * get_type_at)
```

Комментарий исходника

```

Returns the item type at the specified |index|.
```

<a id="sym-1771613"></a>

## cef_menu_model_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_menu_model_capi.h, строка 510 · prototype

```
CEF_EXPORT cef_menu_model_t * cef_menu_model_create(struct _cef_menu_model_delegate_t * delegate)
```

Комментарий исходника

```

Create a new MenuModel with the specified |delegate|.
```

<a id="sym-1771614"></a>

## _cef_navigation_entry_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_navigation_entry_capi.h, строка 70 · prototype

```
_cef_navigation_entry_t::cef_string_userfree_t(CEF_CALLBACK * get_url)
```

Комментарий исходника

```

Returns the actual URL of the page. For some pages this may be data: URL
or similar. Use get_display_url() to return a display-friendly version.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771615"></a>

## _cef_navigation_entry_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_navigation_entry_capi.h, строка 77 · prototype

```
_cef_navigation_entry_t::cef_string_userfree_t(CEF_CALLBACK * get_display_url)
```

Комментарий исходника

```

Returns a display-friendly version of the URL.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771616"></a>

## _cef_navigation_entry_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_navigation_entry_capi.h, строка 85 · prototype

```
_cef_navigation_entry_t::cef_string_userfree_t(CEF_CALLBACK * get_original_url)
```

Комментарий исходника

```

Returns the original URL that was entered by the user before any
redirects.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771617"></a>

## _cef_navigation_entry_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_navigation_entry_capi.h, строка 92 · prototype

```
_cef_navigation_entry_t::cef_string_userfree_t(CEF_CALLBACK * get_title)
```

Комментарий исходника

```

Returns the title set by the page. This value may be NULL.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771618"></a>

## _cef_navigation_entry_t::cef_transition_type_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_navigation_entry_capi.h, строка 99 · prototype

```
_cef_navigation_entry_t::cef_transition_type_t(CEF_CALLBACK * get_transition_type)
```

Комментарий исходника

```

Returns the transition type which indicates what the user did to move to
this page from the previous page.
```

<a id="sym-1771619"></a>

## _cef_navigation_entry_t::cef_basetime_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_navigation_entry_capi.h, строка 112 · prototype

```
_cef_navigation_entry_t::cef_basetime_t(CEF_CALLBACK * get_completion_time)
```

Комментарий исходника

```

Returns the time for the last known successful navigation completion. A
navigation may be completed more than once if the page is reloaded. May be
0 if the navigation has not yet completed.
```

<a id="sym-1771620"></a>

## cef_add_cross_origin_whitelist_entry

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_origin_whitelist_capi.h, строка 86 · prototype

```
CEF_EXPORT int cef_add_cross_origin_whitelist_entry(const cef_string_t * source_origin,const cef_string_t * target_protocol,const cef_string_t * target_domain,int allow_target_subdomains)
```

Комментарий исходника

```

Add an entry to the cross-origin access whitelist.

The same-origin policy restricts how scripts hosted from different origins
(scheme + domain + port) can communicate. By default, scripts can only
access resources with the same origin. Scripts hosted on the HTTP and HTTPS
schemes (but no other schemes) can use the "Access-Control-Allow-Origin"
header to allow cross-origin requests. For example,
https://source.example.com can make XMLHttpRequest requests on
http://target.example.com if the http://target.example.com request returns
an "Access-Control-Allow-Origin: https://source.example.com" response
header.

Scripts in separate frames or iframes and hosted from the same protocol and
domain suffix can execute cross-origin JavaScript if both pages set the
document.domain value to the same domain suffix. For example,
scheme://foo.example.com and scheme://bar.example.com can communicate using
JavaScript if both domains set document.domain="example.com".

This function is used to allow access to origins that would otherwise
violate the same-origin policy. Scripts hosted underneath the fully
qualified |source_origin| URL (like http://www.example.com) will be allowed
access to all resources hosted on the specified |target_protocol| and
|target_domain|. If |target_domain| is non-NULL and
|allow_target_subdomains| is false (0) only exact domain matches will be
allowed. If |target_domain| contains a top- level domain component (like
"example.com") and |allow_target_subdomains| is true (1) sub-domain matches
will be allowed. If |target_domain| is NULL and |allow_target_subdomains| if
true (1) all domains and IP addresses will be allowed.

This function cannot be used to bypass the restrictions on local or display
isolated schemes. See the comments on CefRegisterCustomScheme for more
information.

This function may be called on any thread. Returns false (0) if
|source_origin| is invalid or the whitelist cannot be accessed.
```

<a id="sym-1771621"></a>

## cef_remove_cross_origin_whitelist_entry

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_origin_whitelist_capi.h, строка 96 · prototype

```
CEF_EXPORT int cef_remove_cross_origin_whitelist_entry(const cef_string_t * source_origin,const cef_string_t * target_protocol,const cef_string_t * target_domain,int allow_target_subdomains)
```

Комментарий исходника

```

Remove an entry from the cross-origin access whitelist. Returns false (0) if
|source_origin| is invalid or the whitelist cannot be accessed.
```

<a id="sym-1771622"></a>

## cef_clear_cross_origin_whitelist

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_origin_whitelist_capi.h, строка 106 · prototype

```
CEF_EXPORT int cef_clear_cross_origin_whitelist(void)
```

Комментарий исходника

```

Remove all entries from the cross-origin access whitelist. Returns false (0)
if the whitelist cannot be accessed.
```

<a id="sym-1771623"></a>

## cef_resolve_url

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_parser_capi.h, строка 53 · prototype

```
CEF_EXPORT int cef_resolve_url(const cef_string_t * base_url,const cef_string_t * relative_url,cef_string_t * resolved_url)
```

Комментарий исходника

```

Combines specified |base_url| and |relative_url| into |resolved_url|.
Returns false (0) if one of the URLs is NULL or invalid.
```

<a id="sym-1771624"></a>

## cef_parse_url

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_parser_capi.h, строка 61 · prototype

```
CEF_EXPORT int cef_parse_url(const cef_string_t * url,struct _cef_urlparts_t * parts)
```

Комментарий исходника

```

Parse the specified |url| into its component parts. Returns false (0) if the
URL is NULL or invalid.
```

<a id="sym-1771625"></a>

## cef_create_url

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_parser_capi.h, строка 69 · prototype

```
CEF_EXPORT int cef_create_url(const struct _cef_urlparts_t * parts,cef_string_t * url)
```

Комментарий исходника

```

Creates a URL from the specified |parts|, which must contain a non-NULL spec
or a non-NULL host and path (at a minimum), but not both. Returns false (0)
if |parts| isn't initialized as described.
```

<a id="sym-1771626"></a>

## cef_format_url_for_security_display

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_parser_capi.h, строка 84 · prototype

```
CEF_EXPORT cef_string_userfree_t cef_format_url_for_security_display(const cef_string_t * origin_url)
```

Реализация для этой записи пока не установлена.

<a id="sym-1771627"></a>

## cef_get_mime_type

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_parser_capi.h, строка 92 · prototype

```
CEF_EXPORT cef_string_userfree_t cef_get_mime_type(const cef_string_t * extension)
```

Реализация для этой записи пока не установлена.

<a id="sym-1771628"></a>

## cef_get_extensions_for_mime_type

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_parser_capi.h, строка 100 · prototype

```
CEF_EXPORT void cef_get_extensions_for_mime_type(const cef_string_t * mime_type,cef_string_list_t extensions)
```

Комментарий исходника

```

Get the extensions associated with the given mime type. This should be
passed in lower case. There could be multiple extensions for a given mime
type, like "html,htm" for "text/html", or "txt,text,html,..." for "text/*".
Any existing elements in the provided vector will not be erased.
```

<a id="sym-1771629"></a>

## cef_base64encode

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_parser_capi.h, строка 107 · prototype

```
CEF_EXPORT cef_string_userfree_t cef_base64encode(const void * data,size_t data_size)
```

Комментарий исходника

```

Encodes |data| as a base64 string.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771630"></a>

## cef_base64decode

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_parser_capi.h, строка 114 · prototype

```
CEF_EXPORT struct _cef_binary_value_t * cef_base64decode(const cef_string_t * data)
```

Комментарий исходника

```

Decodes the base64 encoded string |data|. The returned value will be NULL if
the decoding fails.
```

<a id="sym-1771631"></a>

## cef_uriencode

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_parser_capi.h, строка 124 · prototype

```
CEF_EXPORT cef_string_userfree_t cef_uriencode(const cef_string_t * text,int use_plus)
```

Комментарий исходника

```

Escapes characters in |text| which are unsuitable for use as a query
parameter value. Everything except alphanumerics and -_.!~*'() will be
converted to "%XX". If |use_plus| is true (1) spaces will change to "+". The
result is basically the same as encodeURIComponent in Javacript.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771632"></a>

## cef_uridecode

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_parser_capi.h, строка 139 · prototype

```
CEF_EXPORT cef_string_userfree_t cef_uridecode(const cef_string_t * text,int convert_to_utf8,cef_uri_unescape_rule_t unescape_rule)
```

Реализация для этой записи пока не установлена.

<a id="sym-1771633"></a>

## cef_parse_json

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_parser_capi.h, строка 147 · prototype

```
CEF_EXPORT struct _cef_value_t * cef_parse_json(const cef_string_t * json_string,cef_json_parser_options_t options)
```

Комментарий исходника

```

Parses the specified |json_string| and returns a dictionary or list
representation. If JSON parsing fails this function returns NULL.
```

<a id="sym-1771634"></a>

## cef_parse_json_buffer

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_parser_capi.h, строка 156 · prototype

```
CEF_EXPORT struct _cef_value_t * cef_parse_json_buffer(const void * json,size_t json_size,cef_json_parser_options_t options)
```

Комментарий исходника

```

Parses the specified UTF8-encoded |json| buffer of size |json_size| and
returns a dictionary or list representation. If JSON parsing fails this
function returns NULL.
```

<a id="sym-1771635"></a>

## cef_parse_jsonand_return_error

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_parser_capi.h, строка 166 · prototype

```
CEF_EXPORT struct _cef_value_t * cef_parse_jsonand_return_error(const cef_string_t * json_string,cef_json_parser_options_t options,cef_string_t * error_msg_out)
```

Комментарий исходника

```

Parses the specified |json_string| and returns a dictionary or list
representation. If JSON parsing fails this function returns NULL and
populates |error_msg_out| with a formatted error message.
```

<a id="sym-1771636"></a>

## cef_write_json

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_parser_capi.h, строка 178 · prototype

```
CEF_EXPORT cef_string_userfree_t cef_write_json(struct _cef_value_t * node,cef_json_writer_options_t options)
```

Реализация для этой записи пока не установлена.

<a id="sym-1771637"></a>

## cef_get_path

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_path_util_capi.h, строка 53 · prototype

```
CEF_EXPORT int cef_get_path(cef_path_key_t key,cef_string_t * path)
```

Комментарий исходника

```

Retrieve the path associated with the specified |key|. Returns true (1) on
success. Can be called on any thread in the browser process.
```

<a id="sym-1771638"></a>

## cef_preference_manager_get_global

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_preference_capi.h, строка 142 · prototype

```
CEF_EXPORT cef_preference_manager_t * cef_preference_manager_get_global(void)
```

Комментарий исходника

```

Returns the global preference manager object.
```

<a id="sym-1771639"></a>

## _cef_print_handler_t::cef_size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_print_handler_capi.h, строка 150 · prototype

```
_cef_print_handler_t::cef_size_t(CEF_CALLBACK * get_pdf_paper_size)
```

Комментарий исходника

```

Return the PDF paper size in device units. Used in combination with
cef_browser_host_t::print_to_pdf().
```

<a id="sym-1771640"></a>

## _cef_print_settings_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_print_settings_capi.h, строка 102 · prototype

```
_cef_print_settings_t::cef_string_userfree_t(CEF_CALLBACK * get_device_name)
```

Комментарий исходника

```

Get the device name.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771641"></a>

## _cef_print_settings_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_print_settings_capi.h, строка 125 · prototype

```
_cef_print_settings_t::size_t(CEF_CALLBACK * get_page_ranges_count)
```

Комментарий исходника

```

Returns the number of page ranges that currently exist.
```

<a id="sym-1771642"></a>

## _cef_print_settings_t::cef_color_model_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_print_settings_capi.h, строка 166 · prototype

```
_cef_print_settings_t::cef_color_model_t(CEF_CALLBACK * get_color_model)
```

Комментарий исходника

```

Get the color model.
```

<a id="sym-1771643"></a>

## _cef_print_settings_t::cef_duplex_mode_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_print_settings_capi.h, строка 189 · prototype

```
_cef_print_settings_t::cef_duplex_mode_t(CEF_CALLBACK * get_duplex_mode)
```

Комментарий исходника

```

Get the duplex mode.
```

<a id="sym-1771644"></a>

## cef_print_settings_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_print_settings_capi.h, строка 196 · prototype

```
CEF_EXPORT cef_print_settings_t * cef_print_settings_create(void)
```

Комментарий исходника

```

Create a new cef_print_settings_t object.
```

<a id="sym-1771645"></a>

## _cef_process_message_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_process_message_capi.h, строка 83 · prototype

```
_cef_process_message_t::cef_string_userfree_t(CEF_CALLBACK * get_name)
```

Комментарий исходника

```

Returns the message name.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771646"></a>

## cef_process_message_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_process_message_capi.h, строка 104 · prototype

```
CEF_EXPORT cef_process_message_t * cef_process_message_create(const cef_string_t * name)
```

Комментарий исходника

```

Create a new cef_process_message_t object with the specified name.
```

<a id="sym-1771647"></a>

## cef_launch_process

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_process_util_capi.h, строка 59 · prototype

```
CEF_EXPORT int cef_launch_process(struct _cef_command_line_t * command_line)
```

Комментарий исходника

```

Launches the process specified via |command_line|. Returns true (1) upon
success. Must be called on the browser process TID_PROCESS_LAUNCHER thread.

Unix-specific notes:
- All file descriptors open in the parent process will be closed in the
child process except for stdin, stdout, and stderr.
- If the first argument on the command line does not contain a slash, PATH
will be searched. (See man execvp.)
```

<a id="sym-1771648"></a>

## _cef_request_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_request_capi.h, строка 71 · prototype

```
_cef_request_t::cef_string_userfree_t(CEF_CALLBACK * get_url)
```

Комментарий исходника

```

Get the fully qualified URL.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771649"></a>

## _cef_request_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_request_capi.h, строка 84 · prototype

```
_cef_request_t::cef_string_userfree_t(CEF_CALLBACK * get_method)
```

Комментарий исходника

```

Get the request function type. The value will default to POST if post data
is provided and GET otherwise.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771650"></a>

## _cef_request_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_request_capi.h, строка 105 · prototype

```
_cef_request_t::cef_string_userfree_t(CEF_CALLBACK * get_referrer_url)
```

Комментарий исходника

```

Get the referrer URL.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771651"></a>

## _cef_request_t::cef_referrer_policy_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_request_capi.h, строка 111 · prototype

```
_cef_request_t::cef_referrer_policy_t(CEF_CALLBACK * get_referrer_policy)
```

Комментарий исходника

```

Get the referrer policy.
```

<a id="sym-1771652"></a>

## _cef_request_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_request_capi.h, строка 145 · prototype

```
_cef_request_t::cef_string_userfree_t(CEF_CALLBACK * get_header_by_name)
```

Комментарий исходника

```

Returns the first header value for |name| or an NULL string if not found.
Will not return the Referer value if any. Use GetHeaderMap instead if
|name| might have multiple values.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771653"></a>

## _cef_request_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_request_capi.h, строка 186 · prototype

```
_cef_request_t::cef_string_userfree_t(CEF_CALLBACK * get_first_party_for_cookies)
```

Комментарий исходника

```

Get the URL to the first party for cookies used in combination with
cef_urlrequest_t.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771654"></a>

## _cef_request_t::cef_resource_type_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_request_capi.h, строка 200 · prototype

```
_cef_request_t::cef_resource_type_t(CEF_CALLBACK * get_resource_type)
```

Комментарий исходника

```

Get the resource type for this request. Only available in the browser
process.
```

<a id="sym-1771655"></a>

## _cef_request_t::cef_transition_type_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_request_capi.h, строка 208 · prototype

```
_cef_request_t::cef_transition_type_t(CEF_CALLBACK * get_transition_type)
```

Комментарий исходника

```

Get the transition type for this request. Only available in the browser
process and only applies to requests that represent a main frame or sub-
frame navigation.
```

<a id="sym-1771656"></a>

## _cef_request_t::uint64_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_request_capi.h, строка 217 · prototype

```
_cef_request_t::uint64_t(CEF_CALLBACK * get_identifier)
```

Комментарий исходника

```

Returns the globally unique identifier for this request or 0 if not
specified. Can be used by cef_resource_request_handler_t implementations
in the browser process to track a single request across multiple
callbacks.
```

<a id="sym-1771657"></a>

## cef_request_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_request_capi.h, строка 223 · prototype

```
CEF_EXPORT cef_request_t * cef_request_create(void)
```

Комментарий исходника

```

Create a new cef_request_t object.
```

<a id="sym-1771658"></a>

## _cef_post_data_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_request_capi.h, строка 251 · prototype

```
_cef_post_data_t::size_t(CEF_CALLBACK * get_element_count)
```

Комментарий исходника

```

Returns the number of existing post data elements.
```

<a id="sym-1771659"></a>

## cef_post_data_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_request_capi.h, строка 283 · prototype

```
CEF_EXPORT cef_post_data_t * cef_post_data_create(void)
```

Комментарий исходника

```

Create a new cef_post_data_t object.
```

<a id="sym-1771660"></a>

## _cef_post_data_element_t::cef_postdataelement_type_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_request_capi.h, строка 322 · prototype

```
_cef_post_data_element_t::cef_postdataelement_type_t(CEF_CALLBACK * get_type)
```

Комментарий исходника

```

Return the type of this post data element.
```

<a id="sym-1771661"></a>

## _cef_post_data_element_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_request_capi.h, строка 329 · prototype

```
_cef_post_data_element_t::cef_string_userfree_t(CEF_CALLBACK * get_file)
```

Комментарий исходника

```

Return the file name.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771662"></a>

## _cef_post_data_element_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_request_capi.h, строка 335 · prototype

```
_cef_post_data_element_t::size_t(CEF_CALLBACK * get_bytes_count)
```

Комментарий исходника

```

Return the number of bytes.
```

<a id="sym-1771663"></a>

## _cef_post_data_element_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_request_capi.h, строка 341 · prototype

```
_cef_post_data_element_t::size_t(CEF_CALLBACK * get_bytes)
```

Комментарий исходника

```

Read up to |size| bytes into |bytes| and return the number of bytes
actually read.
```

<a id="sym-1771664"></a>

## cef_post_data_element_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_request_capi.h, строка 349 · prototype

```
CEF_EXPORT cef_post_data_element_t * cef_post_data_element_create(void)
```

Комментарий исходника

```

Create a new cef_post_data_element_t object.
```

<a id="sym-1771665"></a>

## _cef_request_context_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_request_context_capi.h, строка 129 · prototype

```
_cef_request_context_t::cef_string_userfree_t(CEF_CALLBACK * get_cache_path)
```

Комментарий исходника

```

Returns the cache path for this object. If NULL an "incognito mode" in-
memory cache is being used.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771666"></a>

## _cef_request_context_t::cef_content_setting_values_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_request_context_capi.h, строка 254 · prototype

```
_cef_request_context_t::cef_content_setting_values_t(CEF_CALLBACK * get_content_setting)
```

Комментарий исходника

```

Returns the current value for |content_type| that applies for the
specified URLs. If both URLs are NULL the default value will be returned.
Returns CEF_CONTENT_SETTING_VALUE_DEFAULT if no value is configured. Must
be called on the browser process UI thread.
```

<a id="sym-1771667"></a>

## _cef_request_context_t::cef_color_variant_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_request_context_capi.h, строка 297 · prototype

```
_cef_request_context_t::cef_color_variant_t(CEF_CALLBACK * get_chrome_color_scheme_mode)
```

Комментарий исходника

```

Returns the current Chrome color scheme mode (SYSTEM, LIGHT or DARK). Must
be called on the browser process UI thread.
```

<a id="sym-1771668"></a>

## _cef_request_context_t::cef_color_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_request_context_capi.h, строка 304 · prototype

```
_cef_request_context_t::cef_color_t(CEF_CALLBACK * get_chrome_color_scheme_color)
```

Комментарий исходника

```

Returns the current Chrome color scheme color, or transparent (0) for the
default color. Must be called on the browser process UI thread.
```

<a id="sym-1771669"></a>

## _cef_request_context_t::cef_color_variant_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_request_context_capi.h, строка 311 · prototype

```
_cef_request_context_t::cef_color_variant_t(CEF_CALLBACK * get_chrome_color_scheme_variant)
```

Комментарий исходника

```

Returns the current Chrome color scheme variant. Must be called on the
browser process UI thread.
```

<a id="sym-1771670"></a>

## cef_request_context_get_global_context

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_request_context_capi.h, строка 318 · prototype

```
CEF_EXPORT cef_request_context_t * cef_request_context_get_global_context(void)
```

Комментарий исходника

```

Returns the global context object.
```

<a id="sym-1771671"></a>

## cef_request_context_create_context

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_request_context_capi.h, строка 324 · prototype

```
CEF_EXPORT cef_request_context_t * cef_request_context_create_context(const struct _cef_request_context_settings_t * settings,struct _cef_request_context_handler_t * handler)
```

Комментарий исходника

```

Creates a new context object with the specified |settings| and optional
|handler|.
```

<a id="sym-1771672"></a>

## cef_create_context_shared

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_request_context_capi.h, строка 332 · prototype

```
CEF_EXPORT cef_request_context_t * cef_create_context_shared(cef_request_context_t * other,struct _cef_request_context_handler_t * handler)
```

Комментарий исходника

```

Creates a new context object that shares storage with |other| and uses an
optional |handler|.
```

<a id="sym-1771673"></a>

## _cef_resource_bundle_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_resource_bundle_capi.h, строка 69 · prototype

```
_cef_resource_bundle_t::cef_string_userfree_t(CEF_CALLBACK * get_localized_string)
```

Комментарий исходника

```

Returns the localized string for the specified |string_id| or an NULL
string if the value is not found. Include cef_pack_strings.h for a listing
of valid string ID values.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771674"></a>

## cef_resource_bundle_get_global

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_resource_bundle_capi.h, строка 98 · prototype

```
CEF_EXPORT cef_resource_bundle_t * cef_resource_bundle_get_global(void)
```

Комментарий исходника

```

Returns the global resource bundle instance.
```

<a id="sym-1771675"></a>

## _cef_resource_request_handler_t::cef_return_value_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_resource_request_handler_capi.h, строка 94 · prototype

```
_cef_resource_request_handler_t::cef_return_value_t(CEF_CALLBACK * on_before_resource_load)
```

Комментарий исходника

```

Called on the IO thread before a resource request is loaded. The |browser|
and |frame| values represent the source of the request, and may be NULL
for requests originating from service workers or cef_urlrequest_t. To
redirect or change the resource load optionally modify |request|.
Modification of the request URL will be treated as a redirect. Return
RV_CONTINUE to continue the request immediately. Return RV_CONTINUE_ASYNC
and call cef_callback_t functions at a later time to continue or cancel
the request asynchronously. Return RV_CANCEL to cancel the request
immediately.
```

<a id="sym-1771676"></a>

## _cef_response_t::cef_errorcode_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_response_capi.h, строка 67 · prototype

```
_cef_response_t::cef_errorcode_t(CEF_CALLBACK * get_error)
```

Комментарий исходника

```

Get the response error code. Returns ERR_NONE if there was no error.
```

<a id="sym-1771677"></a>

## _cef_response_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_response_capi.h, строка 90 · prototype

```
_cef_response_t::cef_string_userfree_t(CEF_CALLBACK * get_status_text)
```

Комментарий исходника

```

Get the response status text.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771678"></a>

## _cef_response_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_response_capi.h, строка 103 · prototype

```
_cef_response_t::cef_string_userfree_t(CEF_CALLBACK * get_mime_type)
```

Комментарий исходника

```

Get the response mime type.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771679"></a>

## _cef_response_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_response_capi.h, строка 116 · prototype

```
_cef_response_t::cef_string_userfree_t(CEF_CALLBACK * get_charset)
```

Комментарий исходника

```

Get the response charset.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771680"></a>

## _cef_response_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_response_capi.h, строка 129 · prototype

```
_cef_response_t::cef_string_userfree_t(CEF_CALLBACK * get_header_by_name)
```

Комментарий исходника

```

Get the value for the specified response header field.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771681"></a>

## _cef_response_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_response_capi.h, строка 159 · prototype

```
_cef_response_t::cef_string_userfree_t(CEF_CALLBACK * get_url)
```

Комментарий исходника

```

Get the resolved URL after redirects or changed as a result of HSTS.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771682"></a>

## cef_response_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_response_capi.h, строка 171 · prototype

```
CEF_EXPORT cef_response_t * cef_response_create(void)
```

Комментарий исходника

```

Create a new cef_response_t object.
```

<a id="sym-1771683"></a>

## _cef_response_filter_t::cef_response_filter_status_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_response_filter_capi.h, строка 96 · prototype

```
_cef_response_filter_t::cef_response_filter_status_t(CEF_CALLBACK * filter)
```

Комментарий исходника

```

Called to filter a chunk of data. Expected usage is as follows:

1. Read input data from |data_in| and set |data_in_read| to the number of
bytes that were read up to a maximum of |data_in_size|. |data_in| will
be NULL if |data_in_size| is zero.
2. Write filtered output data to |data_out| and set |data_out_written| to
the number of bytes that were written up to a maximum of
|data_out_size|. If no output data was written then all data must be
read from |data_in| (user must set |data_in_read| = |data_in_size|).
3. Return RESPONSE_FILTER_DONE if all output data was written or
RESPONSE_FILTER_NEED_MORE_DATA if output data is still pending.

This function will be called repeatedly until the input buffer has been
fully read (user sets |data_in_read| = |data_in_size|) and there is no
more input data to filter (the resource response is complete). This
function may then be called an additional time with an NULL input buffer
if the user filled the output buffer (set |data_out_written| =
|data_out_size|) and returned RESPONSE_FILTER_NEED_MORE_DATA to indicate
that output data is still pending.

Calls to this function will stop when one of the following conditions is
met:

1. There is no more input data to filter (the resource response is
complete) and the user sets |data_out_written| = 0 or returns
RESPONSE_FILTER_DONE to indicate that all data has been written, or;
2. The user returns RESPONSE_FILTER_ERROR to indicate an error.

Do not keep a reference to the buffers passed to this function.
```

<a id="sym-1771684"></a>

## cef_register_scheme_handler_factory

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_scheme_capi.h, строка 122 · prototype

```
CEF_EXPORT int cef_register_scheme_handler_factory(const cef_string_t * scheme_name,const cef_string_t * domain_name,cef_scheme_handler_factory_t * factory)
```

Комментарий исходника

```

Register a scheme handler factory with the global request context. An NULL
|domain_name| value for a standard scheme will cause the factory to match
all domain names. The |domain_name| value will be ignored for non-standard
schemes. If |scheme_name| is a built-in scheme and no handler is returned by
|factory| then the built-in scheme handler factory will be called. If
|scheme_name| is a custom scheme then you must also implement the
cef_app_t::on_register_custom_schemes() function in all processes. This
function may be called multiple times to change or remove the factory that
matches the specified |scheme_name| and optional |domain_name|. Returns
false (0) if an error occurs. This function may be called on any thread in
the browser process. Using this function is equivalent to calling cef_reques
t_context_t::cef_request_context_get_global_context()-
>register_scheme_handler_factory().
```

<a id="sym-1771685"></a>

## cef_clear_scheme_handler_factories

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_scheme_capi.h, строка 134 · prototype

```
CEF_EXPORT int cef_clear_scheme_handler_factories(void)
```

Комментарий исходника

```

Clear all scheme handler factories registered with the global request
context. Returns false (0) on error. This function may be called on any
thread in the browser process. Using this function is equivalent to calling
cef_request_context_t::cef_request_context_get_global_context()-
>clear_scheme_handler_factories().
```

<a id="sym-1771686"></a>

## _cef_server_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_server_capi.h, строка 92 · prototype

```
_cef_server_t::cef_string_userfree_t(CEF_CALLBACK * get_address)
```

Комментарий исходника

```

Returns the server address including the port number.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771687"></a>

## cef_server_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_server_capi.h, строка 205 · prototype

```
CEF_EXPORT void cef_server_create(const cef_string_t * address,uint16_t port,int backlog,struct _cef_server_handler_t * handler)
```

Комментарий исходника

```

Create a new server that binds to |address| and |port|. |address| must be a
valid IPv4 or IPv6 address (e.g. 127.0.0.1 or ::1) and |port| must be a port
number outside of the reserved range (e.g. between 1025 and 65535 on most
platforms). |backlog| is the maximum number of pending connections. A new
thread will be created for each CreateServer call (the "dedicated server
thread"). It is therefore recommended to use a different
cef_server_handler_t instance for each CreateServer call to avoid thread
safety issues in the cef_server_handler_t implementation. The
cef_server_handler_t::OnServerCreated function will be called on the
dedicated server thread to report success or failure. See
cef_server_handler_t::OnServerCreated documentation for a description of
server lifespan.
```

<a id="sym-1771688"></a>

## _cef_shared_memory_region_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_shared_memory_region_capi.h, строка 66 · prototype

```
_cef_shared_memory_region_t::size_t(CEF_CALLBACK * size)
```

Комментарий исходника

```

Returns the size of the mapping in bytes. Returns 0 for invalid instances.
```

<a id="sym-1771689"></a>

## _cef_shared_process_message_builder_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_shared_process_message_builder_capi.h, строка 70 · prototype

```
_cef_shared_process_message_builder_t::size_t(CEF_CALLBACK * size)
```

Комментарий исходника

```

Returns the size of the shared memory region in bytes. Returns 0 for
invalid instances.
```

<a id="sym-1771690"></a>

## cef_shared_process_message_builder_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_shared_process_message_builder_capi.h, строка 94 · prototype

```
CEF_EXPORT cef_shared_process_message_builder_t * cef_shared_process_message_builder_create(const cef_string_t * name,size_t byte_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1771691"></a>

## _cef_sslinfo_t::cef_cert_status_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_ssl_info_capi.h, строка 64 · prototype

```
_cef_sslinfo_t::cef_cert_status_t(CEF_CALLBACK * get_cert_status)
```

Комментарий исходника

```

Returns a bitmask containing any and all problems verifying the server
certificate.
```

<a id="sym-1771692"></a>

## cef_is_cert_status_error

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_ssl_info_capi.h, строка 76 · prototype

```
CEF_EXPORT int cef_is_cert_status_error(cef_cert_status_t status)
```

Комментарий исходника

```

Returns true (1) if the certificate status represents an error.
```

<a id="sym-1771693"></a>

## _cef_sslstatus_t::cef_cert_status_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_ssl_status_capi.h, строка 69 · prototype

```
_cef_sslstatus_t::cef_cert_status_t(CEF_CALLBACK * get_cert_status)
```

Комментарий исходника

```

Returns a bitmask containing any and all problems verifying the server
certificate.
```

<a id="sym-1771694"></a>

## _cef_sslstatus_t::cef_ssl_version_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_ssl_status_capi.h, строка 75 · prototype

```
_cef_sslstatus_t::cef_ssl_version_t(CEF_CALLBACK * get_sslversion)
```

Комментарий исходника

```

Returns the SSL version used for the SSL connection.
```

<a id="sym-1771695"></a>

## _cef_sslstatus_t::cef_ssl_content_status_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_ssl_status_capi.h, строка 81 · prototype

```
_cef_sslstatus_t::cef_ssl_content_status_t(CEF_CALLBACK * get_content_status)
```

Комментарий исходника

```

Returns a bitmask containing the page security content status.
```

<a id="sym-1771696"></a>

## _cef_read_handler_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_stream_capi.h, строка 62 · prototype

```
_cef_read_handler_t::size_t(CEF_CALLBACK * read)
```

Комментарий исходника

```

Read raw binary data.
```

<a id="sym-1771697"></a>

## _cef_read_handler_t::int64_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_stream_capi.h, строка 79 · prototype

```
_cef_read_handler_t::int64_t(CEF_CALLBACK * tell)
```

Комментарий исходника

```

Return the current offset position.
```

<a id="sym-1771698"></a>

## _cef_stream_reader_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_stream_capi.h, строка 107 · prototype

```
_cef_stream_reader_t::size_t(CEF_CALLBACK * read)
```

Комментарий исходника

```

Read raw binary data.
```

<a id="sym-1771699"></a>

## _cef_stream_reader_t::int64_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_stream_capi.h, строка 124 · prototype

```
_cef_stream_reader_t::int64_t(CEF_CALLBACK * tell)
```

Комментарий исходника

```

Return the current offset position.
```

<a id="sym-1771700"></a>

## cef_stream_reader_create_for_file

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_stream_capi.h, строка 142 · prototype

```
CEF_EXPORT cef_stream_reader_t * cef_stream_reader_create_for_file(const cef_string_t * fileName)
```

Комментарий исходника

```

Create a new cef_stream_reader_t object from a file.
```

<a id="sym-1771701"></a>

## cef_stream_reader_create_for_data

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_stream_capi.h, строка 148 · prototype

```
CEF_EXPORT cef_stream_reader_t * cef_stream_reader_create_for_data(void * data,size_t size)
```

Комментарий исходника

```

Create a new cef_stream_reader_t object from data.
```

<a id="sym-1771702"></a>

## cef_stream_reader_create_for_handler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_stream_capi.h, строка 154 · prototype

```
CEF_EXPORT cef_stream_reader_t * cef_stream_reader_create_for_handler(cef_read_handler_t * handler)
```

Комментарий исходника

```

Create a new cef_stream_reader_t object from a custom handler.
```

<a id="sym-1771703"></a>

## _cef_write_handler_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_stream_capi.h, строка 170 · prototype

```
_cef_write_handler_t::size_t(CEF_CALLBACK * write)
```

Комментарий исходника

```

Write raw binary data.
```

<a id="sym-1771704"></a>

## _cef_write_handler_t::int64_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_stream_capi.h, строка 187 · prototype

```
_cef_write_handler_t::int64_t(CEF_CALLBACK * tell)
```

Комментарий исходника

```

Return the current offset position.
```

<a id="sym-1771705"></a>

## _cef_stream_writer_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_stream_capi.h, строка 215 · prototype

```
_cef_stream_writer_t::size_t(CEF_CALLBACK * write)
```

Комментарий исходника

```

Write raw binary data.
```

<a id="sym-1771706"></a>

## _cef_stream_writer_t::int64_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_stream_capi.h, строка 232 · prototype

```
_cef_stream_writer_t::int64_t(CEF_CALLBACK * tell)
```

Комментарий исходника

```

Return the current offset position.
```

<a id="sym-1771707"></a>

## cef_stream_writer_create_for_file

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_stream_capi.h, строка 250 · prototype

```
CEF_EXPORT cef_stream_writer_t * cef_stream_writer_create_for_file(const cef_string_t * fileName)
```

Комментарий исходника

```

Create a new cef_stream_writer_t object for a file.
```

<a id="sym-1771708"></a>

## cef_stream_writer_create_for_handler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_stream_capi.h, строка 256 · prototype

```
CEF_EXPORT cef_stream_writer_t * cef_stream_writer_create_for_handler(cef_write_handler_t * handler)
```

Комментарий исходника

```

Create a new cef_stream_writer_t object for a custom handler.
```

<a id="sym-1771709"></a>

## cef_task_runner_get_for_current_thread

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_task_capi.h, строка 125 · prototype

```
CEF_EXPORT cef_task_runner_t * cef_task_runner_get_for_current_thread(void)
```

Комментарий исходника

```

Returns the task runner for the current thread. Only CEF threads will have
task runners. An NULL reference will be returned if this function is called
on an invalid thread.
```

<a id="sym-1771710"></a>

## cef_task_runner_get_for_thread

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_task_capi.h, строка 130 · prototype

```
CEF_EXPORT cef_task_runner_t * cef_task_runner_get_for_thread(cef_thread_id_t threadId)
```

Комментарий исходника

```

Returns the task runner for the specified CEF thread.
```

<a id="sym-1771711"></a>

## cef_currently_on

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_task_capi.h, строка 137 · prototype

```
CEF_EXPORT int cef_currently_on(cef_thread_id_t threadId)
```

Комментарий исходника

```

Returns true (1) if called on the specified thread. Equivalent to using
cef_task_runner_t::GetForThread(threadId)->belongs_to_current_thread().
```

<a id="sym-1771712"></a>

## cef_post_task

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_task_capi.h, строка 143 · prototype

```
CEF_EXPORT int cef_post_task(cef_thread_id_t threadId,cef_task_t * task)
```

Комментарий исходника

```

Post a task for execution on the specified thread. Equivalent to using
cef_task_runner_t::GetForThread(threadId)->PostTask(task).
```

<a id="sym-1771713"></a>

## cef_post_delayed_task

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_task_capi.h, строка 150 · prototype

```
CEF_EXPORT int cef_post_delayed_task(cef_thread_id_t threadId,cef_task_t * task,int64_t delay_ms)
```

Комментарий исходника

```

Post a task for delayed execution on the specified thread. Equivalent to
using cef_task_runner_t::GetForThread(threadId)->PostDelayedTask(task,
delay_ms).
```

<a id="sym-1771714"></a>

## _cef_task_manager_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_task_manager_capi.h, строка 63 · prototype

```
_cef_task_manager_t::size_t(CEF_CALLBACK * get_tasks_count)
```

Комментарий исходника

```

Returns the number of tasks currently tracked by the task manager. Returns
0 if the function was called from the incorrect thread.
```

<a id="sym-1771715"></a>

## _cef_task_manager_t::int64_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_task_manager_capi.h, строка 102 · prototype

```
_cef_task_manager_t::int64_t(CEF_CALLBACK * get_task_id_for_browser_id)
```

Комментарий исходника

```

Returns the task ID associated with the main task for |browser_id| (value
from cef_browser_t::GetIdentifier). Returns -1 if |browser_id| is invalid,
does not currently have an associated task, or the function was called
from the incorrect thread.
```

<a id="sym-1771716"></a>

## cef_task_manager_get

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_task_manager_capi.h, строка 111 · prototype

```
CEF_EXPORT cef_task_manager_t * cef_task_manager_get(void)
```

Комментарий исходника

```

Returns the global task manager object. Returns nullptr if the function was
called from the incorrect thread.
```

<a id="sym-1771717"></a>

## _cef_thread_t::cef_platform_thread_id_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_thread_capi.h, строка 78 · prototype

```
_cef_thread_t::cef_platform_thread_id_t(CEF_CALLBACK * get_platform_thread_id)
```

Комментарий исходника

```

Returns the platform thread ID. It will return the same value after stop()
is called. This function is safe to call from any thread.
```

<a id="sym-1771718"></a>

## cef_thread_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_thread_capi.h, строка 106 · prototype

```
CEF_EXPORT cef_thread_t * cef_thread_create(const cef_string_t * display_name,cef_thread_priority_t priority,cef_message_loop_type_t message_loop_type,int stoppable,cef_com_init_mode_t com_init_mode)
```

Комментарий исходника

```

Create and start a new thread. This function does not block waiting for the
thread to run initialization. |display_name| is the name that will be used
to identify the thread. |priority| is the thread execution priority.
|message_loop_type| indicates the set of asynchronous events that the thread
can process. If |stoppable| is true (1) the thread will stopped and joined
on destruction or when stop() is called; otherwise, the thread cannot be
stopped and will be leaked on shutdown. On Windows the |com_init_mode| value
specifies how COM will be initialized for the thread. If |com_init_mode| is
set to COM_INIT_MODE_STA then |message_loop_type| must be set to ML_TYPE_UI.
```

<a id="sym-1771719"></a>

## cef_begin_tracing

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_trace_capi.h, строка 90 · prototype

```
CEF_EXPORT int cef_begin_tracing(const cef_string_t * categories,struct _cef_completion_callback_t * callback)
```

Комментарий исходника

```

Start tracing events on all processes. Tracing is initialized asynchronously
and |callback| will be executed on the UI thread after initialization is
complete.

If CefBeginTracing was called previously, or if a CefEndTracingAsync call is
pending, CefBeginTracing will fail and return false (0).

|categories| is a comma-delimited list of category wildcards. A category can
have an optional '-' prefix to make it an excluded category. Having both
included and excluded categories in the same list is not supported.

Examples:
- "test_MyTest*"
- "test_MyTest*,test_OtherStuff"
- "-excluded_category1,-excluded_category2"

This function must be called on the browser process UI thread.
```

<a id="sym-1771720"></a>

## cef_end_tracing

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_trace_capi.h, строка 106 · prototype

```
CEF_EXPORT int cef_end_tracing(const cef_string_t * tracing_file,cef_end_tracing_callback_t * callback)
```

Комментарий исходника

```

Stop tracing events on all processes.

This function will fail and return false (0) if a previous call to
CefEndTracingAsync is already pending or if CefBeginTracing was not called.

|tracing_file| is the path at which tracing data will be written and
|callback| is the callback that will be executed once all processes have
sent their trace data. If |tracing_file| is NULL a new temporary file path
will be used. If |callback| is NULL no trace data will be written.

This function must be called on the browser process UI thread.
```

<a id="sym-1771721"></a>

## cef_now_from_system_trace_time

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_trace_capi.h, строка 114 · prototype

```
CEF_EXPORT int64_t cef_now_from_system_trace_time(void)
```

Комментарий исходника

```

Returns the current system trace time or, if none is defined, the current
high-res time. Can be used by clients to synchronize with the time
information in trace events.
```

<a id="sym-1771722"></a>

## _cef_urlrequest_t::cef_urlrequest_status_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_urlrequest_capi.h, строка 84 · prototype

```
_cef_urlrequest_t::cef_urlrequest_status_t(CEF_CALLBACK * get_request_status)
```

Комментарий исходника

```

Returns the request status.
```

<a id="sym-1771723"></a>

## _cef_urlrequest_t::cef_errorcode_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_urlrequest_capi.h, строка 91 · prototype

```
_cef_urlrequest_t::cef_errorcode_t(CEF_CALLBACK * get_request_error)
```

Комментарий исходника

```

Returns the request error if status is UR_CANCELED or UR_FAILED, or 0
otherwise.
```

<a id="sym-1771724"></a>

## cef_urlrequest_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_urlrequest_capi.h, строка 129 · prototype

```
CEF_EXPORT cef_urlrequest_t * cef_urlrequest_create(struct _cef_request_t * request,struct _cef_urlrequest_client_t * client,struct _cef_request_context_t * request_context)
```

Комментарий исходника

```

Create a new URL request that is not associated with a specific browser or
frame. Use cef_frame_t::CreateURLRequest instead if you want the request to
have this association, in which case it may be handled differently (see
documentation on that function). A request created with this function may
only originate from the browser process, and will behave as follows:
- It may be intercepted by the client via CefResourceRequestHandler or
CefSchemeHandlerFactory.
- POST data may only contain only a single element of type PDE_TYPE_FILE
or PDE_TYPE_BYTES.
- If |request_context| is empty the global request context will be used.

The |request| object will be marked as read-only after calling this
function.
```

<a id="sym-1771725"></a>

## cef_v8context_get_current_context

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_v8_capi.h, строка 146 · prototype

```
CEF_EXPORT cef_v8context_t * cef_v8context_get_current_context(void)
```

Комментарий исходника

```

Returns the current (top) context object in the V8 context stack.
```

<a id="sym-1771726"></a>

## cef_v8context_get_entered_context

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_v8_capi.h, строка 151 · prototype

```
CEF_EXPORT cef_v8context_t * cef_v8context_get_entered_context(void)
```

Комментарий исходника

```

Returns the entered (bottom) context object in the V8 context stack.
```

<a id="sym-1771727"></a>

## cef_v8context_in_context

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_v8_capi.h, строка 156 · prototype

```
CEF_EXPORT int cef_v8context_in_context(void)
```

Комментарий исходника

```

Returns true (1) if V8 is currently inside a context.
```

<a id="sym-1771728"></a>

## _cef_v8exception_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_v8_capi.h, строка 309 · prototype

```
_cef_v8exception_t::cef_string_userfree_t(CEF_CALLBACK * get_message)
```

Комментарий исходника

```

Returns the exception message.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771729"></a>

## _cef_v8exception_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_v8_capi.h, строка 316 · prototype

```
_cef_v8exception_t::cef_string_userfree_t(CEF_CALLBACK * get_source_line)
```

Комментарий исходника

```

Returns the line of source code that the exception occurred within.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771730"></a>

## _cef_v8exception_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_v8_capi.h, строка 324 · prototype

```
_cef_v8exception_t::cef_string_userfree_t(CEF_CALLBACK * get_script_resource_name)
```

Комментарий исходника

```

Returns the resource name for the script from where the function causing
the error originates.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771731"></a>

## _cef_v8value_t::int32_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_v8_capi.h, строка 477 · prototype

```
_cef_v8value_t::int32_t(CEF_CALLBACK * get_int_value)
```

Комментарий исходника

```

Return an int value.
```

<a id="sym-1771732"></a>

## _cef_v8value_t::uint32_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_v8_capi.h, строка 482 · prototype

```
_cef_v8value_t::uint32_t(CEF_CALLBACK * get_uint_value)
```

Комментарий исходника

```

Return an unsigned int value.
```

<a id="sym-1771733"></a>

## _cef_v8value_t::cef_basetime_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_v8_capi.h, строка 492 · prototype

```
_cef_v8value_t::cef_basetime_t(CEF_CALLBACK * get_date_value)
```

Комментарий исходника

```

Return a Date value.
```

<a id="sym-1771734"></a>

## _cef_v8value_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_v8_capi.h, строка 498 · prototype

```
_cef_v8value_t::cef_string_userfree_t(CEF_CALLBACK * get_string_value)
```

Комментарий исходника

```

Return a string value.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771735"></a>

## _cef_v8value_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_v8_capi.h, строка 684 · prototype

```
_cef_v8value_t::size_t(CEF_CALLBACK * get_array_buffer_byte_length)
```

Комментарий исходника

```

Returns the length (in bytes) of the ArrayBuffer.
```

<a id="sym-1771736"></a>

## _cef_v8value_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_v8_capi.h, строка 698 · prototype

```
_cef_v8value_t::cef_string_userfree_t(CEF_CALLBACK * get_function_name)
```

Комментарий исходника

```

Returns the function name.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771737"></a>

## cef_v8value_create_undefined

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_v8_capi.h, строка 764 · prototype

```
CEF_EXPORT cef_v8value_t * cef_v8value_create_undefined(void)
```

Комментарий исходника

```

Create a new cef_v8value_t object of type undefined.
```

<a id="sym-1771738"></a>

## cef_v8value_create_null

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_v8_capi.h, строка 769 · prototype

```
CEF_EXPORT cef_v8value_t * cef_v8value_create_null(void)
```

Комментарий исходника

```

Create a new cef_v8value_t object of type null.
```

<a id="sym-1771739"></a>

## cef_v8value_create_bool

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_v8_capi.h, строка 774 · prototype

```
CEF_EXPORT cef_v8value_t * cef_v8value_create_bool(int value)
```

Комментарий исходника

```

Create a new cef_v8value_t object of type bool.
```

<a id="sym-1771740"></a>

## cef_v8value_create_int

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_v8_capi.h, строка 779 · prototype

```
CEF_EXPORT cef_v8value_t * cef_v8value_create_int(int32_t value)
```

Комментарий исходника

```

Create a new cef_v8value_t object of type int.
```

<a id="sym-1771741"></a>

## cef_v8value_create_uint

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_v8_capi.h, строка 784 · prototype

```
CEF_EXPORT cef_v8value_t * cef_v8value_create_uint(uint32_t value)
```

Комментарий исходника

```

Create a new cef_v8value_t object of type unsigned int.
```

<a id="sym-1771742"></a>

## cef_v8value_create_double

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_v8_capi.h, строка 789 · prototype

```
CEF_EXPORT cef_v8value_t * cef_v8value_create_double(double value)
```

Комментарий исходника

```

Create a new cef_v8value_t object of type double.
```

<a id="sym-1771743"></a>

## cef_v8value_create_date

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_v8_capi.h, строка 797 · prototype

```
CEF_EXPORT cef_v8value_t * cef_v8value_create_date(cef_basetime_t date)
```

Комментарий исходника

```

Create a new cef_v8value_t object of type Date. This function should only be
called from within the scope of a cef_render_process_handler_t,
cef_v8handler_t or cef_v8accessor_t callback, or in combination with calling
enter() and exit() on a stored cef_v8context_t reference.
```

<a id="sym-1771744"></a>

## cef_v8value_create_string

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_v8_capi.h, строка 802 · prototype

```
CEF_EXPORT cef_v8value_t * cef_v8value_create_string(const cef_string_t * value)
```

Комментарий исходника

```

Create a new cef_v8value_t object of type string.
```

<a id="sym-1771745"></a>

## cef_v8value_create_object

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_v8_capi.h, строка 811 · prototype

```
CEF_EXPORT cef_v8value_t * cef_v8value_create_object(cef_v8accessor_t * accessor,cef_v8interceptor_t * interceptor)
```

Комментарий исходника

```

Create a new cef_v8value_t object of type object with optional accessor
and/or interceptor. This function should only be called from within the
scope of a cef_render_process_handler_t, cef_v8handler_t or cef_v8accessor_t
callback, or in combination with calling enter() and exit() on a stored
cef_v8context_t reference.
```

<a id="sym-1771746"></a>

## cef_v8value_create_array

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_v8_capi.h, строка 823 · prototype

```
CEF_EXPORT cef_v8value_t * cef_v8value_create_array(int length)
```

Комментарий исходника

```

Create a new cef_v8value_t object of type array with the specified |length|.
If |length| is negative the returned array will have length 0. This function
should only be called from within the scope of a
cef_render_process_handler_t, cef_v8handler_t or cef_v8accessor_t callback,
or in combination with calling enter() and exit() on a stored
cef_v8context_t reference.
```

<a id="sym-1771747"></a>

## cef_v8value_create_array_buffer

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_v8_capi.h, строка 837 · prototype

```
CEF_EXPORT cef_v8value_t * cef_v8value_create_array_buffer(void * buffer,size_t length,cef_v8array_buffer_release_callback_t * release_callback)
```

Комментарий исходника

```

Create a new cef_v8value_t object of type ArrayBuffer which wraps the
provided |buffer| of size |length| bytes. The ArrayBuffer is externalized,
meaning that it does not own |buffer|. The caller is responsible for freeing
|buffer| when requested via a call to
cef_v8array_buffer_release_callback_t::ReleaseBuffer. This function should
only be called from within the scope of a cef_render_process_handler_t,
cef_v8handler_t or cef_v8accessor_t callback, or in combination with calling
enter() and exit() on a stored cef_v8context_t reference.

NOTE: Always returns nullptr when V8 sandbox is enabled.
```

<a id="sym-1771748"></a>

## cef_v8value_create_array_buffer_with_copy

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_v8_capi.h, строка 849 · prototype

```
CEF_EXPORT cef_v8value_t * cef_v8value_create_array_buffer_with_copy(void * buffer,size_t length)
```

Комментарий исходника

```

Create a new cef_v8value_t object of type ArrayBuffer which copies the
provided |buffer| of size |length| bytes. This function should only be
called from within the scope of a cef_render_process_handler_t,
cef_v8handler_t or cef_v8accessor_t callback, or in combination with calling
enter() and exit() on a stored cef_v8context_t reference.
```

<a id="sym-1771749"></a>

## cef_v8value_create_function

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_v8_capi.h, строка 859 · prototype

```
CEF_EXPORT cef_v8value_t * cef_v8value_create_function(const cef_string_t * name,cef_v8handler_t * handler)
```

Комментарий исходника

```

Create a new cef_v8value_t object of type function. This function should
only be called from within the scope of a cef_render_process_handler_t,
cef_v8handler_t or cef_v8accessor_t callback, or in combination with calling
enter() and exit() on a stored cef_v8context_t reference.
```

<a id="sym-1771750"></a>

## cef_v8value_create_promise

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_v8_capi.h, строка 868 · prototype

```
CEF_EXPORT cef_v8value_t * cef_v8value_create_promise(void)
```

Комментарий исходника

```

Create a new cef_v8value_t object of type Promise. This function should only
be called from within the scope of a cef_render_process_handler_t,
cef_v8handler_t or cef_v8accessor_t callback, or in combination with calling
enter() and exit() on a stored cef_v8context_t reference.
```

<a id="sym-1771751"></a>

## cef_v8stack_trace_get_current

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_v8_capi.h, строка 906 · prototype

```
CEF_EXPORT cef_v8stack_trace_t * cef_v8stack_trace_get_current(int frame_limit)
```

Комментарий исходника

```

Returns the stack trace for the currently active context. |frame_limit| is
the maximum number of frames that will be captured.
```

<a id="sym-1771752"></a>

## _cef_v8stack_frame_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_v8_capi.h, строка 932 · prototype

```
_cef_v8stack_frame_t::cef_string_userfree_t(CEF_CALLBACK * get_script_name)
```

Комментарий исходника

```

Returns the name of the resource script that contains the function.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771753"></a>

## _cef_v8stack_frame_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_v8_capi.h, строка 941 · prototype

```
_cef_v8stack_frame_t::cef_string_userfree_t(CEF_CALLBACK * get_script_name_or_source_url)
```

Комментарий исходника

```

Returns the name of the resource script that contains the function or the
sourceURL value if the script name is undefined and its source ends with a
"//@ sourceURL=..." string.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771754"></a>

## _cef_v8stack_frame_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_v8_capi.h, строка 948 · prototype

```
_cef_v8stack_frame_t::cef_string_userfree_t(CEF_CALLBACK * get_function_name)
```

Комментарий исходника

```

Returns the name of the function.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771755"></a>

## cef_register_extension

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_v8_capi.h, строка 1031 · prototype

```
CEF_EXPORT int cef_register_extension(const cef_string_t * extension_name,const cef_string_t * javascript_code,cef_v8handler_t * handler)
```

Комментарий исходника

```

Register a new V8 extension with the specified JavaScript extension code and
handler. Functions implemented by the handler are prototyped using the
keyword 'native'. The calling of a native function is restricted to the
scope in which the prototype of the native function is defined. This
function may only be called on the render process main thread.

Example JavaScript extension code: <pre>
// create the 'example' global object if it doesn't already exist.
if (!example)
example = {};
// create the 'example.test' global object if it doesn't already exist.
if (!example.test)
example.test = {};
(function() {
// Define the function 'example.test.myfunction'.
example.test.myfunction = function() {
// Call CefV8Handler::Execute() with the function name 'MyFunction'
// and no arguments.
native function MyFunction();
return MyFunction();
};
// Define the getter function for parameter 'example.test.myparam'.
example.test.__defineGetter__('myparam', function() {
// Call CefV8Handler::Execute() with the function name 'GetMyParam'
// and no arguments.
native function GetMyParam();
return GetMyParam();
});
// Define the setter function for parameter 'example.test.myparam'.
example.test.__defineSetter__('myparam', function(b) {
// Call CefV8Handler::Execute() with the function name 'SetMyParam'
// and a single argument.
native function SetMyParam();
if(b) SetMyParam(b);
});

// Extension definitions can also contain normal JavaScript variables
// and functions.
var myint = 0;
example.test.increment = function() {
myint += 1;
return myint;
};
})();
</pre>

Example usage in the page: <pre>
// Call the function.
example.test.myfunction();
// Set the parameter.
example.test.myparam = value;
// Get the parameter.
value = example.test.myparam;
// Call another function.
example.test.increment();
</pre>
```

<a id="sym-1771756"></a>

## _cef_value_t::cef_value_type_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_values_capi.h, строка 108 · prototype

```
_cef_value_t::cef_value_type_t(CEF_CALLBACK * get_type)
```

Комментарий исходника

```

Returns the underlying value type.
```

<a id="sym-1771757"></a>

## _cef_value_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_values_capi.h, строка 129 · prototype

```
_cef_value_t::cef_string_userfree_t(CEF_CALLBACK * get_string)
```

Комментарий исходника

```

Returns the underlying value as type string.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771758"></a>

## cef_value_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_values_capi.h, строка 222 · prototype

```
CEF_EXPORT cef_value_t * cef_value_create(void)
```

Комментарий исходника

```

Creates a new object.
```

<a id="sym-1771759"></a>

## _cef_binary_value_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_values_capi.h, строка 277 · prototype

```
_cef_binary_value_t::size_t(CEF_CALLBACK * get_size)
```

Комментарий исходника

```

Returns the data size.
```

<a id="sym-1771760"></a>

## _cef_binary_value_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_values_capi.h, строка 283 · prototype

```
_cef_binary_value_t::size_t(CEF_CALLBACK * get_data)
```

Комментарий исходника

```

Read up to |buffer_size| number of bytes into |buffer|. Reading begins at
the specified byte |data_offset|. Returns the number of bytes read.
```

<a id="sym-1771761"></a>

## cef_binary_value_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_values_capi.h, строка 293 · prototype

```
CEF_EXPORT cef_binary_value_t * cef_binary_value_create(const void * data,size_t data_size)
```

Комментарий исходника

```

Creates a new object that is not owned by any other object. The specified
|data| will be copied.
```

<a id="sym-1771762"></a>

## _cef_dictionary_value_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_values_capi.h, строка 351 · prototype

```
_cef_dictionary_value_t::size_t(CEF_CALLBACK * get_size)
```

Комментарий исходника

```

Returns the number of values.
```

<a id="sym-1771763"></a>

## _cef_dictionary_value_t::cef_value_type_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_values_capi.h, строка 380 · prototype

```
_cef_dictionary_value_t::cef_value_type_t(CEF_CALLBACK * get_type)
```

Комментарий исходника

```

Returns the value type for the specified key.
```

<a id="sym-1771764"></a>

## _cef_dictionary_value_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_values_capi.h, строка 416 · prototype

```
_cef_dictionary_value_t::cef_string_userfree_t(CEF_CALLBACK * get_string)
```

Комментарий исходника

```

Returns the value at the specified key as type string.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771765"></a>

## cef_dictionary_value_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_values_capi.h, строка 534 · prototype

```
CEF_EXPORT cef_dictionary_value_t * cef_dictionary_value_create(void)
```

Комментарий исходника

```

Creates a new object that is not owned by any other object.
```

<a id="sym-1771766"></a>

## _cef_list_value_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_values_capi.h, строка 593 · prototype

```
_cef_list_value_t::size_t(CEF_CALLBACK * get_size)
```

Комментарий исходника

```

Returns the number of values.
```

<a id="sym-1771767"></a>

## _cef_list_value_t::cef_value_type_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_values_capi.h, строка 608 · prototype

```
_cef_list_value_t::cef_value_type_t(CEF_CALLBACK * get_type)
```

Комментарий исходника

```

Returns the value type at the specified index.
```

<a id="sym-1771768"></a>

## _cef_list_value_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_values_capi.h, строка 641 · prototype

```
_cef_list_value_t::cef_string_userfree_t(CEF_CALLBACK * get_string)
```

Комментарий исходника

```

Returns the value at the specified index as type string.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771769"></a>

## cef_list_value_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_values_capi.h, строка 755 · prototype

```
CEF_EXPORT cef_list_value_t * cef_list_value_create(void)
```

Комментарий исходника

```

Creates a new object that is not owned by any other object.
```

<a id="sym-1771770"></a>

## cef_waitable_event_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_waitable_event_capi.h, строка 109 · prototype

```
CEF_EXPORT cef_waitable_event_t * cef_waitable_event_create(int automatic_reset,int initially_signaled)
```

Комментарий исходника

```

Create a new waitable event. If |automatic_reset| is true (1) then the event
state is automatically reset to un-signaled after a single waiting thread
has been released; otherwise, the state remains signaled until reset() is
called manually. If |initially_signaled| is true (1) then the event will
start in the signaled state.
```

<a id="sym-1771771"></a>

## _cef_x509cert_principal_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_x509_certificate_capi.h, строка 65 · prototype

```
_cef_x509cert_principal_t::cef_string_userfree_t(CEF_CALLBACK * get_display_name)
```

Комментарий исходника

```

Returns a name that can be used to represent the issuer. It tries in this
order: Common Name (CN), Organization Name (O) and Organizational Unit
Name (OU) and returns the first non-NULL one found.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771772"></a>

## _cef_x509cert_principal_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_x509_certificate_capi.h, строка 72 · prototype

```
_cef_x509cert_principal_t::cef_string_userfree_t(CEF_CALLBACK * get_common_name)
```

Комментарий исходника

```

Returns the common name.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771773"></a>

## _cef_x509cert_principal_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_x509_certificate_capi.h, строка 79 · prototype

```
_cef_x509cert_principal_t::cef_string_userfree_t(CEF_CALLBACK * get_locality_name)
```

Комментарий исходника

```

Returns the locality name.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771774"></a>

## _cef_x509cert_principal_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_x509_certificate_capi.h, строка 86 · prototype

```
_cef_x509cert_principal_t::cef_string_userfree_t(CEF_CALLBACK * get_state_or_province_name)
```

Комментарий исходника

```

Returns the state or province name.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771775"></a>

## _cef_x509cert_principal_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_x509_certificate_capi.h, строка 93 · prototype

```
_cef_x509cert_principal_t::cef_string_userfree_t(CEF_CALLBACK * get_country_name)
```

Комментарий исходника

```

Returns the country name.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771776"></a>

## _cef_x509certificate_t::cef_basetime_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_x509_certificate_capi.h, строка 145 · prototype

```
_cef_x509certificate_t::cef_basetime_t(CEF_CALLBACK * get_valid_start)
```

Комментарий исходника

```

Returns the date before which the X.509 certificate is invalid.
CefBaseTime.GetTimeT() will return 0 if no date was specified.
```

<a id="sym-1771777"></a>

## _cef_x509certificate_t::cef_basetime_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_x509_certificate_capi.h, строка 152 · prototype

```
_cef_x509certificate_t::cef_basetime_t(CEF_CALLBACK * get_valid_expiry)
```

Комментарий исходника

```

Returns the date after which the X.509 certificate is invalid.
CefBaseTime.GetTimeT() will return 0 if no date was specified.
```

<a id="sym-1771778"></a>

## _cef_x509certificate_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_x509_certificate_capi.h, строка 171 · prototype

```
_cef_x509certificate_t::size_t(CEF_CALLBACK * get_issuer_chain_size)
```

Комментарий исходника

```

Returns the number of certificates in the issuer chain. If 0, the
certificate is self-signed.
```

<a id="sym-1771779"></a>

## _cef_xml_reader_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_xml_reader_capi.h, строка 83 · prototype

```
_cef_xml_reader_t::cef_string_userfree_t(CEF_CALLBACK * get_error)
```

Комментарий исходника

```

Returns the error string.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771780"></a>

## _cef_xml_reader_t::cef_xml_node_type_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_xml_reader_capi.h, строка 89 · prototype

```
_cef_xml_reader_t::cef_xml_node_type_t(CEF_CALLBACK * get_type)
```

Комментарий исходника

```

Returns the node type.
```

<a id="sym-1771781"></a>

## _cef_xml_reader_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_xml_reader_capi.h, строка 101 · prototype

```
_cef_xml_reader_t::cef_string_userfree_t(CEF_CALLBACK * get_local_name)
```

Комментарий исходника

```

Returns the local name. See http://www.w3.org/TR/REC-xml-names/#NT-
LocalPart for additional details.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771782"></a>

## _cef_xml_reader_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_xml_reader_capi.h, строка 109 · prototype

```
_cef_xml_reader_t::cef_string_userfree_t(CEF_CALLBACK * get_prefix)
```

Комментарий исходника

```

Returns the namespace prefix. See http://www.w3.org/TR/REC-xml-names/ for
additional details.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771783"></a>

## _cef_xml_reader_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_xml_reader_capi.h, строка 117 · prototype

```
_cef_xml_reader_t::cef_string_userfree_t(CEF_CALLBACK * get_qualified_name)
```

Комментарий исходника

```

Returns the qualified name, equal to (Prefix:)LocalName. See
http://www.w3.org/TR/REC-xml-names/#ns-qualnames for additional details.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771784"></a>

## _cef_xml_reader_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_xml_reader_capi.h, строка 125 · prototype

```
_cef_xml_reader_t::cef_string_userfree_t(CEF_CALLBACK * get_namespace_uri)
```

Комментарий исходника

```

Returns the URI defining the namespace associated with the node. See
http://www.w3.org/TR/REC-xml-names/ for additional details.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771785"></a>

## _cef_xml_reader_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_xml_reader_capi.h, строка 133 · prototype

```
_cef_xml_reader_t::cef_string_userfree_t(CEF_CALLBACK * get_base_uri)
```

Комментарий исходника

```

Returns the base URI of the node. See http://www.w3.org/TR/xmlbase/ for
additional details.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771786"></a>

## _cef_xml_reader_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_xml_reader_capi.h, строка 141 · prototype

```
_cef_xml_reader_t::cef_string_userfree_t(CEF_CALLBACK * get_xml_lang)
```

Комментарий исходника

```

Returns the xml:lang scope within which the node resides. See
http://www.w3.org/TR/REC-xml/#sec-lang-tag for additional details.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771787"></a>

## _cef_xml_reader_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_xml_reader_capi.h, строка 159 · prototype

```
_cef_xml_reader_t::cef_string_userfree_t(CEF_CALLBACK * get_value)
```

Комментарий исходника

```

Returns the text value.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771788"></a>

## _cef_xml_reader_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_xml_reader_capi.h, строка 170 · prototype

```
_cef_xml_reader_t::size_t(CEF_CALLBACK * get_attribute_count)
```

Комментарий исходника

```

Returns the number of attributes.
```

<a id="sym-1771789"></a>

## _cef_xml_reader_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_xml_reader_capi.h, строка 176 · prototype

```
_cef_xml_reader_t::cef_string_userfree_t(CEF_CALLBACK * get_attribute_byindex)
```

Комментарий исходника

```

Returns the value of the attribute at the specified 0-based index.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771790"></a>

## _cef_xml_reader_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_xml_reader_capi.h, строка 184 · prototype

```
_cef_xml_reader_t::cef_string_userfree_t(CEF_CALLBACK * get_attribute_byqname)
```

Комментарий исходника

```

Returns the value of the attribute with the specified qualified name.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771791"></a>

## _cef_xml_reader_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_xml_reader_capi.h, строка 193 · prototype

```
_cef_xml_reader_t::cef_string_userfree_t(CEF_CALLBACK * get_attribute_bylname)
```

Комментарий исходника

```

Returns the value of the attribute with the specified local name and
namespace URI.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771792"></a>

## _cef_xml_reader_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_xml_reader_capi.h, строка 202 · prototype

```
_cef_xml_reader_t::cef_string_userfree_t(CEF_CALLBACK * get_inner_xml)
```

Комментарий исходника

```

Returns an XML representation of the current node's children.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771793"></a>

## _cef_xml_reader_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_xml_reader_capi.h, строка 209 · prototype

```
_cef_xml_reader_t::cef_string_userfree_t(CEF_CALLBACK * get_outer_xml)
```

Комментарий исходника

```

Returns an XML representation of the current node including its children.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771794"></a>

## cef_xml_reader_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_xml_reader_capi.h, строка 265 · prototype

```
CEF_EXPORT cef_xml_reader_t * cef_xml_reader_create(struct _cef_stream_reader_t * stream,cef_xml_encoding_type_t encodingType,const cef_string_t * URI)
```

Комментарий исходника

```

Create a new cef_xml_reader_t object. The returned object's functions can
only be called from the thread that created the object.
```

<a id="sym-1771795"></a>

## _cef_zip_reader_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_zip_reader_capi.h, строка 92 · prototype

```
_cef_zip_reader_t::cef_string_userfree_t(CEF_CALLBACK * get_file_name)
```

Комментарий исходника

```

Returns the name of the file.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771796"></a>

## _cef_zip_reader_t::int64_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_zip_reader_capi.h, строка 98 · prototype

```
_cef_zip_reader_t::int64_t(CEF_CALLBACK * get_file_size)
```

Комментарий исходника

```

Returns the uncompressed size of the file.
```

<a id="sym-1771797"></a>

## _cef_zip_reader_t::cef_basetime_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_zip_reader_capi.h, строка 103 · prototype

```
_cef_zip_reader_t::cef_basetime_t(CEF_CALLBACK * get_file_last_modified)
```

Комментарий исходника

```

Returns the last modified timestamp for the file.
```

<a id="sym-1771798"></a>

## _cef_zip_reader_t::int64_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_zip_reader_capi.h, строка 129 · prototype

```
_cef_zip_reader_t::int64_t(CEF_CALLBACK * tell)
```

Комментарий исходника

```

Returns the current offset in the uncompressed file contents.
```

<a id="sym-1771799"></a>

## cef_zip_reader_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/cef_zip_reader_capi.h, строка 141 · prototype

```
CEF_EXPORT cef_zip_reader_t * cef_zip_reader_create(struct _cef_stream_reader_t * stream)
```

Комментарий исходника

```

Create a new cef_zip_reader_t object. The returned object's functions can
only be called from the thread that created the object.
```

<a id="sym-1771800"></a>

## cef_execute_java_script_with_user_gesture_for_tests

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/test/cef_test_helpers_capi.h, строка 58 · prototype

```
CEF_EXPORT void cef_execute_java_script_with_user_gesture_for_tests(struct _cef_frame_t * frame,const cef_string_t * javascript)
```

Комментарий исходника

```

Execute JavaScript with a user gesture to trigger functionality like
onbeforeunload handlers that will otherwise be blocked.
```

<a id="sym-1771801"></a>

## cef_set_data_directory_for_tests

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/test/cef_test_helpers_capi.h, строка 68 · prototype

```
CEF_EXPORT void cef_set_data_directory_for_tests(const cef_string_t * dir)
```

Комментарий исходника

```

Set the DIR_SRC_TEST_DATA_ROOT directory used to load test data. Must be
configured when running from a CEF binary distribution. Defaults to the
"chromium/src" directory when running from a local CEF/Chromium build. |dir|
must be an absolute path.
```

<a id="sym-1771802"></a>

## cef_is_feature_enabled_for_tests

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/test/cef_test_helpers_capi.h, строка 75 · prototype

```
CEF_EXPORT int cef_is_feature_enabled_for_tests(const cef_string_t * feature_name)
```

Комментарий исходника

```

Returns true (1) if |feature_name| is enabled by default, command line or
field trial. This supports a short list of curated values that are queried
by unit tests.
```

<a id="sym-1771803"></a>

## _cef_test_server_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/test/cef_test_server_capi.h, строка 86 · prototype

```
_cef_test_server_t::cef_string_userfree_t(CEF_CALLBACK * get_origin)
```

Комментарий исходника

```

Returns the server origin including the port number (e.g.
"[http|https]://127.0.0.1:<port>".

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771804"></a>

## cef_test_server_create_and_start

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/test/cef_test_server_capi.h, строка 106 · prototype

```
CEF_EXPORT cef_test_server_t * cef_test_server_create_and_start(uint16_t port,int https_server,cef_test_cert_type_t https_cert_type,struct _cef_test_server_handler_t * handler)
```

Комментарий исходника

```

Create and start a new test server that binds to |port|. If |port| is 0 an
available port number will be selected. If |https_server| is true (1) the
server will be HTTPS, otherwise it will be HTTP. When |https_server| is true
(1) the |https_cert_type| value is used to configure the certificate type.
Returns the newly created server object on success, or nullptr if the server
cannot be started.

A new thread will be created for each CreateAndStart call (the "dedicated
server thread"). It is therefore recommended to use a different
cef_test_server_handler_t instance for each CreateAndStart call to avoid
thread safety issues in the cef_test_server_handler_t implementation.

On success, this function will block until the dedicated server thread has
started. The server will continue running until Stop is called.
```

<a id="sym-1771805"></a>

## _cef_translator_test_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/test/cef_translator_test_capi.h, строка 100 · prototype

```
_cef_translator_test_t::size_t(CEF_CALLBACK * get_sizet)
```

Комментарий исходника

```

Return a size_t value.
```

<a id="sym-1771806"></a>

## _cef_translator_test_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/test/cef_translator_test_capi.h, строка 150 · prototype

```
_cef_translator_test_t::size_t(CEF_CALLBACK * get_int_list_size)
```

Комментарий исходника

```

Return the number of points that will be output above.
```

<a id="sym-1771807"></a>

## _cef_translator_test_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/test/cef_translator_test_capi.h, строка 156 · prototype

```
_cef_translator_test_t::cef_string_userfree_t(CEF_CALLBACK * get_string)
```

Комментарий исходника

```

Return a string value.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771808"></a>

## _cef_translator_test_t::cef_point_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/test/cef_translator_test_capi.h, строка 211 · prototype

```
_cef_translator_test_t::cef_point_t(CEF_CALLBACK * get_point)
```

Комментарий исходника

```

Return a point value.
```

<a id="sym-1771809"></a>

## _cef_translator_test_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/test/cef_translator_test_capi.h, строка 242 · prototype

```
_cef_translator_test_t::size_t(CEF_CALLBACK * get_point_list_size)
```

Комментарий исходника

```

Return the number of points that will be output above.
```

<a id="sym-1771810"></a>

## _cef_translator_test_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/test/cef_translator_test_capi.h, строка 311 · prototype

```
_cef_translator_test_t::size_t(CEF_CALLBACK * get_ref_ptr_library_list_size)
```

Комментарий исходника

```

Return the number of object that will be output above.
```

<a id="sym-1771811"></a>

## _cef_translator_test_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/test/cef_translator_test_capi.h, строка 373 · prototype

```
_cef_translator_test_t::size_t(CEF_CALLBACK * get_ref_ptr_client_list_size)
```

Комментарий исходника

```

Return the number of object that will be output above.
```

<a id="sym-1771812"></a>

## cef_translator_test_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/test/cef_translator_test_capi.h, строка 515 · prototype

```
CEF_EXPORT cef_translator_test_t * cef_translator_test_create(void)
```

Комментарий исходника

```

Create the test object.
```

<a id="sym-1771813"></a>

## cef_translator_test_ref_ptr_library_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/test/cef_translator_test_capi.h, строка 544 · prototype

```
CEF_EXPORT cef_translator_test_ref_ptr_library_t * cef_translator_test_ref_ptr_library_create(int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1771814"></a>

## cef_translator_test_ref_ptr_library_child_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/test/cef_translator_test_capi.h, строка 573 · prototype

```
CEF_EXPORT cef_translator_test_ref_ptr_library_child_t * cef_translator_test_ref_ptr_library_child_create(int value,int other_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1771815"></a>

## cef_translator_test_ref_ptr_library_child_child_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/test/cef_translator_test_capi.h, строка 602 · prototype

```
CEF_EXPORT cef_translator_test_ref_ptr_library_child_child_t * cef_translator_test_ref_ptr_library_child_child_create(int value,int other_value,int other_other_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1771816"></a>

## cef_translator_test_scoped_library_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/test/cef_translator_test_capi.h, строка 665 · prototype

```
CEF_EXPORT cef_translator_test_scoped_library_t * cef_translator_test_scoped_library_create(int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1771817"></a>

## cef_translator_test_scoped_library_child_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/test/cef_translator_test_capi.h, строка 694 · prototype

```
CEF_EXPORT cef_translator_test_scoped_library_child_t * cef_translator_test_scoped_library_child_create(int value,int other_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1771818"></a>

## cef_translator_test_scoped_library_child_child_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/test/cef_translator_test_capi.h, строка 723 · prototype

```
CEF_EXPORT cef_translator_test_scoped_library_child_child_t * cef_translator_test_scoped_library_child_child_create(int value,int other_value,int other_other_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1771819"></a>

## _cef_browser_view_t::cef_runtime_style_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/views/cef_browser_view_capi.h, строка 101 · prototype

```
_cef_browser_view_t::cef_runtime_style_t(CEF_CALLBACK * get_runtime_style)
```

Комментарий исходника

```

Returns the runtime style for this BrowserView (ALLOY or CHROME). See
cef_runtime_style_t documentation for details.
```

<a id="sym-1771820"></a>

## cef_browser_view_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/views/cef_browser_view_capi.h, строка 112 · prototype

```
CEF_EXPORT cef_browser_view_t * cef_browser_view_create(struct _cef_client_t * client,const cef_string_t * url,const struct _cef_browser_settings_t * settings,struct _cef_dictionary_value_t * extra_info,struct _cef_request_context_t * request_context,struct _cef_browser_view_delegate_t * delegate)
```

Комментарий исходника

```

Create a new BrowserView. The underlying cef_browser_t will not be created
until this view is added to the views hierarchy. The optional |extra_info|
parameter provides an opportunity to specify extra information specific to
the created browser that will be passed to
cef_render_process_handler_t::on_browser_created() in the render process.
```

<a id="sym-1771821"></a>

## cef_browser_view_get_for_browser

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/views/cef_browser_view_capi.h, строка 123 · prototype

```
CEF_EXPORT cef_browser_view_t * cef_browser_view_get_for_browser(struct _cef_browser_t * browser)
```

Комментарий исходника

```

Returns the BrowserView associated with |browser|.
```

<a id="sym-1771822"></a>

## _cef_browser_view_delegate_t::cef_chrome_toolbar_type_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/views/cef_browser_view_delegate_capi.h, строка 121 · prototype

```
_cef_browser_view_delegate_t::cef_chrome_toolbar_type_t(CEF_CALLBACK * get_chrome_toolbar_type)
```

Комментарий исходника

```

Returns the Chrome toolbar type that will be available via
cef_browser_view_t::get_chrome_toolbar(). See that function for related
documentation.
```

<a id="sym-1771823"></a>

## _cef_browser_view_delegate_t::cef_runtime_style_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/views/cef_browser_view_delegate_capi.h, строка 149 · prototype

```
_cef_browser_view_delegate_t::cef_runtime_style_t(CEF_CALLBACK * get_browser_runtime_style)
```

Комментарий исходника

```

Optionally change the runtime style for this BrowserView. See
cef_runtime_style_t documentation for details.
```

<a id="sym-1771824"></a>

## _cef_button_t::cef_button_state_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/views/cef_button_capi.h, строка 77 · prototype

```
_cef_button_t::cef_button_state_t(CEF_CALLBACK * get_state)
```

Комментарий исходника

```

Returns the current display state of the Button.
```

<a id="sym-1771825"></a>

## _cef_display_t::int64_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/views/cef_display_capi.h, строка 66 · prototype

```
_cef_display_t::int64_t(CEF_CALLBACK * get_id)
```

Комментарий исходника

```

Returns the unique identifier for this Display.
```

<a id="sym-1771826"></a>

## _cef_display_t::cef_rect_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/views/cef_display_capi.h, строка 94 · prototype

```
_cef_display_t::cef_rect_t(CEF_CALLBACK * get_bounds)
```

Комментарий исходника

```

Returns this Display's bounds in DIP screen coordinates. This is the full
size of the display.
```

<a id="sym-1771827"></a>

## _cef_display_t::cef_rect_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/views/cef_display_capi.h, строка 100 · prototype

```
_cef_display_t::cef_rect_t(CEF_CALLBACK * get_work_area)
```

Комментарий исходника

```

Returns this Display's work area in DIP screen coordinates. This excludes
areas of the display that are occupied with window manager toolbars, etc.
```

<a id="sym-1771828"></a>

## cef_display_get_primary

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/views/cef_display_capi.h, строка 111 · prototype

```
CEF_EXPORT cef_display_t * cef_display_get_primary(void)
```

Комментарий исходника

```

Returns the primary Display.
```

<a id="sym-1771829"></a>

## cef_display_get_nearest_point

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/views/cef_display_capi.h, строка 117 · prototype

```
CEF_EXPORT cef_display_t * cef_display_get_nearest_point(const cef_point_t * point,int input_pixel_coords)
```

Комментарий исходника

```

Returns the Display nearest |point|. Set |input_pixel_coords| to true (1) if
|point| is in pixel screen coordinates instead of DIP screen coordinates.
```

<a id="sym-1771830"></a>

## cef_display_get_matching_bounds

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/views/cef_display_capi.h, строка 126 · prototype

```
CEF_EXPORT cef_display_t * cef_display_get_matching_bounds(const cef_rect_t * bounds,int input_pixel_coords)
```

Комментарий исходника

```

Returns the Display that most closely intersects |bounds|.  Set
|input_pixel_coords| to true (1) if |bounds| is in pixel screen coordinates
instead of DIP screen coordinates.
```

<a id="sym-1771831"></a>

## cef_display_get_count

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/views/cef_display_capi.h, строка 134 · prototype

```
CEF_EXPORT size_t cef_display_get_count(void)
```

Комментарий исходника

```

Returns the total number of Displays. Mirrored displays are excluded; this
function is intended to return the number of distinct, usable displays.
```

<a id="sym-1771832"></a>

## cef_display_get_alls

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/views/cef_display_capi.h, строка 140 · prototype

```
CEF_EXPORT void cef_display_get_alls(size_t * displaysCount,cef_display_t ** displays)
```

Комментарий исходника

```

Returns all Displays. Mirrored displays are excluded; this function is
intended to return distinct, usable displays.
```

<a id="sym-1771833"></a>

## cef_display_convert_screen_point_to_pixels

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/views/cef_display_capi.h, строка 148 · prototype

```
CEF_EXPORT cef_point_t cef_display_convert_screen_point_to_pixels(const cef_point_t * point)
```

Реализация для этой записи пока не установлена.

<a id="sym-1771834"></a>

## cef_display_convert_screen_point_from_pixels

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/views/cef_display_capi.h, строка 155 · prototype

```
CEF_EXPORT cef_point_t cef_display_convert_screen_point_from_pixels(const cef_point_t * point)
```

Реализация для этой записи пока не установлена.

<a id="sym-1771835"></a>

## cef_display_convert_screen_rect_to_pixels

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/views/cef_display_capi.h, строка 162 · prototype

```
CEF_EXPORT cef_rect_t cef_display_convert_screen_rect_to_pixels(const cef_rect_t * rect)
```

Реализация для этой записи пока не установлена.

<a id="sym-1771836"></a>

## cef_display_convert_screen_rect_from_pixels

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/views/cef_display_capi.h, строка 169 · prototype

```
CEF_EXPORT cef_rect_t cef_display_convert_screen_rect_from_pixels(const cef_rect_t * rect)
```

Реализация для этой записи пока не установлена.

<a id="sym-1771837"></a>

## _cef_label_button_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/views/cef_label_button_capi.h, строка 81 · prototype

```
_cef_label_button_t::cef_string_userfree_t(CEF_CALLBACK * get_text)
```

Комментарий исходника

```

Returns the text shown on the LabelButton.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771838"></a>

## cef_label_button_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/views/cef_label_button_capi.h, строка 155 · prototype

```
CEF_EXPORT cef_label_button_t * cef_label_button_create(struct _cef_button_delegate_t * delegate,const cef_string_t * text)
```

Комментарий исходника

```

Create a new LabelButton. A |delegate| must be provided to handle the button
click. |text| will be shown on the LabelButton and used as the default
accessible name.
```

<a id="sym-1771839"></a>

## cef_menu_button_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/views/cef_menu_button_capi.h, строка 91 · prototype

```
CEF_EXPORT cef_menu_button_t * cef_menu_button_create(struct _cef_menu_button_delegate_t * delegate,const cef_string_t * text)
```

Комментарий исходника

```

Create a new MenuButton. A |delegate| must be provided to call show_menu()
when the button is clicked. |text| will be shown on the MenuButton and used
as the default accessible name. If |with_frame| is true (1) the button will
have a visible frame at all times, center alignment, additional padding and
a default minimum size of 70x33 DIP. If |with_frame| is false (0) the button
will only have a visible frame on hover/press, left alignment, less padding
and no default minimum size.
```

<a id="sym-1771840"></a>

## _cef_overlay_controller_t::cef_docking_mode_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/views/cef_overlay_controller_capi.h, строка 92 · prototype

```
_cef_overlay_controller_t::cef_docking_mode_t(CEF_CALLBACK * get_docking_mode)
```

Комментарий исходника

```

Returns the docking mode for this overlay.
```

<a id="sym-1771841"></a>

## _cef_overlay_controller_t::cef_rect_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/views/cef_overlay_controller_capi.h, строка 117 · prototype

```
_cef_overlay_controller_t::cef_rect_t(CEF_CALLBACK * get_bounds)
```

Комментарий исходника

```

Returns the bounds (size and position) of this overlay in parent
coordinates.
```

<a id="sym-1771842"></a>

## _cef_overlay_controller_t::cef_rect_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/views/cef_overlay_controller_capi.h, строка 123 · prototype

```
_cef_overlay_controller_t::cef_rect_t(CEF_CALLBACK * get_bounds_in_screen)
```

Комментарий исходника

```

Returns the bounds (size and position) of this overlay in DIP screen
coordinates.
```

<a id="sym-1771843"></a>

## _cef_overlay_controller_t::cef_size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/views/cef_overlay_controller_capi.h, строка 142 · prototype

```
_cef_overlay_controller_t::cef_size_t(CEF_CALLBACK * get_size)
```

Комментарий исходника

```

Returns the size of this overlay in parent coordinates.
```

<a id="sym-1771844"></a>

## _cef_overlay_controller_t::cef_point_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/views/cef_overlay_controller_capi.h, строка 159 · prototype

```
_cef_overlay_controller_t::cef_point_t(CEF_CALLBACK * get_position)
```

Комментарий исходника

```

Returns the position of this overlay in parent coordinates.
```

<a id="sym-1771845"></a>

## _cef_overlay_controller_t::cef_insets_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/views/cef_overlay_controller_capi.h, строка 173 · prototype

```
_cef_overlay_controller_t::cef_insets_t(CEF_CALLBACK * get_insets)
```

Комментарий исходника

```

Returns the insets for this overlay in parent coordinates.
```

<a id="sym-1771846"></a>

## _cef_panel_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/views/cef_panel_capi.h, строка 132 · prototype

```
_cef_panel_t::size_t(CEF_CALLBACK * get_child_view_count)
```

Комментарий исходника

```

Returns the number of child Views.
```

<a id="sym-1771847"></a>

## cef_panel_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/views/cef_panel_capi.h, строка 144 · prototype

```
CEF_EXPORT cef_panel_t * cef_panel_create(struct _cef_panel_delegate_t * delegate)
```

Комментарий исходника

```

Create a new Panel.
```

<a id="sym-1771848"></a>

## _cef_scroll_view_t::cef_rect_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/views/cef_scroll_view_capi.h, строка 76 · prototype

```
_cef_scroll_view_t::cef_rect_t(CEF_CALLBACK * get_visible_content_rect)
```

Комментарий исходника

```

Returns the visible region of the content View.
```

<a id="sym-1771849"></a>

## cef_scroll_view_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/views/cef_scroll_view_capi.h, строка 105 · prototype

```
CEF_EXPORT cef_scroll_view_t * cef_scroll_view_create(struct _cef_view_delegate_t * delegate)
```

Комментарий исходника

```

Create a new ScrollView.
```

<a id="sym-1771850"></a>

## _cef_textfield_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/views/cef_textfield_capi.h, строка 87 · prototype

```
_cef_textfield_t::cef_string_userfree_t(CEF_CALLBACK * get_text)
```

Комментарий исходника

```

Returns the currently displayed text.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771851"></a>

## _cef_textfield_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/views/cef_textfield_capi.h, строка 117 · prototype

```
_cef_textfield_t::cef_string_userfree_t(CEF_CALLBACK * get_selected_text)
```

Комментарий исходника

```

Returns the currently selected text.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771852"></a>

## _cef_textfield_t::cef_range_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/views/cef_textfield_capi.h, строка 135 · prototype

```
_cef_textfield_t::cef_range_t(CEF_CALLBACK * get_selected_range)
```

Комментарий исходника

```

Returns the selected logical text range.
```

<a id="sym-1771853"></a>

## _cef_textfield_t::size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/views/cef_textfield_capi.h, строка 146 · prototype

```
_cef_textfield_t::size_t(CEF_CALLBACK * get_cursor_position)
```

Комментарий исходника

```

Returns the current cursor position.
```

<a id="sym-1771854"></a>

## _cef_textfield_t::cef_color_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/views/cef_textfield_capi.h, строка 157 · prototype

```
_cef_textfield_t::cef_color_t(CEF_CALLBACK * get_text_color)
```

Комментарий исходника

```

Returns the text color.
```

<a id="sym-1771855"></a>

## _cef_textfield_t::cef_color_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/views/cef_textfield_capi.h, строка 168 · prototype

```
_cef_textfield_t::cef_color_t(CEF_CALLBACK * get_selection_text_color)
```

Комментарий исходника

```

Returns the selection text color.
```

<a id="sym-1771856"></a>

## _cef_textfield_t::cef_color_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/views/cef_textfield_capi.h, строка 181 · prototype

```
_cef_textfield_t::cef_color_t(CEF_CALLBACK * get_selection_background_color)
```

Комментарий исходника

```

Returns the selection background color.
```

<a id="sym-1771857"></a>

## _cef_textfield_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/views/cef_textfield_capi.h, строка 249 · prototype

```
_cef_textfield_t::cef_string_userfree_t(CEF_CALLBACK * get_placeholder_text)
```

Комментарий исходника

```

Returns the placeholder text that will be displayed when the Textfield is
NULL.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771858"></a>

## cef_textfield_create

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/views/cef_textfield_capi.h, строка 268 · prototype

```
CEF_EXPORT cef_textfield_t * cef_textfield_create(struct _cef_textfield_delegate_t * delegate)
```

Комментарий исходника

```

Create a new Textfield.
```

<a id="sym-1771859"></a>

## _cef_view_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/views/cef_view_capi.h, строка 101 · prototype

```
_cef_view_t::cef_string_userfree_t(CEF_CALLBACK * get_type_string)
```

Комментарий исходника

```

Returns the type of this View as a string. Used primarily for testing
purposes.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771860"></a>

## _cef_view_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/views/cef_view_capi.h, строка 111 · prototype

```
_cef_view_t::cef_string_userfree_t(CEF_CALLBACK * to_string)
```

Комментарий исходника

```

Returns a string representation of this View which includes the type and
various type-specific identifying attributes. If |include_children| is
true (1) any child Views will also be included. Used primarily for testing
purposes.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771861"></a>

## _cef_view_t::cef_rect_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/views/cef_view_capi.h, строка 189 · prototype

```
_cef_view_t::cef_rect_t(CEF_CALLBACK * get_bounds)
```

Комментарий исходника

```

Returns the bounds (size and position) of this View in parent coordinates,
or DIP screen coordinates if there is no parent.
```

<a id="sym-1771862"></a>

## _cef_view_t::cef_rect_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/views/cef_view_capi.h, строка 195 · prototype

```
_cef_view_t::cef_rect_t(CEF_CALLBACK * get_bounds_in_screen)
```

Комментарий исходника

```

Returns the bounds (size and position) of this View in DIP screen
coordinates.
```

<a id="sym-1771863"></a>

## _cef_view_t::cef_size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/views/cef_view_capi.h, строка 208 · prototype

```
_cef_view_t::cef_size_t(CEF_CALLBACK * get_size)
```

Комментарий исходника

```

Returns the size of this View in parent coordinates, or DIP screen
coordinates if there is no parent.
```

<a id="sym-1771864"></a>

## _cef_view_t::cef_point_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/views/cef_view_capi.h, строка 221 · prototype

```
_cef_view_t::cef_point_t(CEF_CALLBACK * get_position)
```

Комментарий исходника

```

Returns the position of this View. Position is in parent coordinates, or
DIP screen coordinates if there is no parent.
```

<a id="sym-1771865"></a>

## _cef_view_t::cef_insets_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/views/cef_view_capi.h, строка 234 · prototype

```
_cef_view_t::cef_insets_t(CEF_CALLBACK * get_insets)
```

Комментарий исходника

```

Returns the insets for this View in parent coordinates, or DIP screen
coordinates if there is no parent.
```

<a id="sym-1771866"></a>

## _cef_view_t::cef_size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/views/cef_view_capi.h, строка 241 · prototype

```
_cef_view_t::cef_size_t(CEF_CALLBACK * get_preferred_size)
```

Комментарий исходника

```

Returns the size this View would like to be if enough space is available.
Size is in parent coordinates, or DIP screen coordinates if there is no
parent.
```

<a id="sym-1771867"></a>

## _cef_view_t::cef_size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/views/cef_view_capi.h, строка 253 · prototype

```
_cef_view_t::cef_size_t(CEF_CALLBACK * get_minimum_size)
```

Комментарий исходника

```

Returns the minimum size for this View. Size is in parent coordinates, or
DIP screen coordinates if there is no parent.
```

<a id="sym-1771868"></a>

## _cef_view_t::cef_size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/views/cef_view_capi.h, строка 259 · prototype

```
_cef_view_t::cef_size_t(CEF_CALLBACK * get_maximum_size)
```

Комментарий исходника

```

Returns the maximum size for this View. Size is in parent coordinates, or
DIP screen coordinates if there is no parent.
```

<a id="sym-1771869"></a>

## _cef_view_t::cef_color_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/views/cef_view_capi.h, строка 354 · prototype

```
_cef_view_t::cef_color_t(CEF_CALLBACK * get_background_color)
```

Комментарий исходника

```

Returns the background color for this View. If the background color is
unset then the current `GetThemeColor(CEF_ColorPrimaryBackground)` value
will be returned. If this View belongs to an overlay (created with
cef_window_t::AddOverlayView), and the background color is unset, then a
value of transparent (0) will be returned.
```

<a id="sym-1771870"></a>

## _cef_view_t::cef_color_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/views/cef_view_capi.h, строка 362 · prototype

```
_cef_view_t::cef_color_t(CEF_CALLBACK * get_theme_color)
```

Комментарий исходника

```

Returns the current theme color associated with |color_id|, or the
placeholder color (red) if unset. See cef_color_ids.h for standard ID
values. Standard colors can be overridden and custom colors can be added
using cef_window_t::SetThemeColor.
```

<a id="sym-1771871"></a>

## _cef_view_delegate_t::cef_size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/views/cef_view_delegate_capi.h, строка 67 · prototype

```
_cef_view_delegate_t::cef_size_t(CEF_CALLBACK * get_preferred_size)
```

Комментарий исходника

```

Return the preferred size for |view|. The Layout will use this information
to determine the display size.
```

<a id="sym-1771872"></a>

## _cef_view_delegate_t::cef_size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/views/cef_view_delegate_capi.h, строка 74 · prototype

```
_cef_view_delegate_t::cef_size_t(CEF_CALLBACK * get_minimum_size)
```

Комментарий исходника

```

Return the minimum size for |view|.
```

<a id="sym-1771873"></a>

## _cef_view_delegate_t::cef_size_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/views/cef_view_delegate_capi.h, строка 80 · prototype

```
_cef_view_delegate_t::cef_size_t(CEF_CALLBACK * get_maximum_size)
```

Комментарий исходника

```

Return the maximum size for |view|.
```

<a id="sym-1771874"></a>

## _cef_window_t::cef_string_userfree_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/views/cef_window_capi.h, строка 190 · prototype

```
_cef_window_t::cef_string_userfree_t(CEF_CALLBACK * get_title)
```

Комментарий исходника

```

Get the Window title.

The resulting string must be freed by calling cef_string_userfree_free().
```

<a id="sym-1771875"></a>

## _cef_window_t::cef_rect_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/views/cef_window_capi.h, строка 281 · prototype

```
_cef_window_t::cef_rect_t(CEF_CALLBACK * get_client_area_bounds_in_screen)
```

Комментарий исходника

```

Returns the bounds (size and position) of this Window's client area.
Position is in screen coordinates.
```

<a id="sym-1771876"></a>

## _cef_window_t::cef_window_handle_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/views/cef_window_capi.h, строка 298 · prototype

```
_cef_window_t::cef_window_handle_t(CEF_CALLBACK * get_window_handle)
```

Комментарий исходника

```

Retrieve the platform window handle for this Window.
```

<a id="sym-1771877"></a>

## _cef_window_t::cef_runtime_style_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/views/cef_window_capi.h, строка 409 · prototype

```
_cef_window_t::cef_runtime_style_t(CEF_CALLBACK * get_runtime_style)
```

Комментарий исходника

```

Returns the runtime style for this Window (ALLOY or CHROME). See
cef_runtime_style_t documentation for details.
```

<a id="sym-1771878"></a>

## cef_window_create_top_level

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/views/cef_window_capi.h, строка 416 · prototype

```
CEF_EXPORT cef_window_t * cef_window_create_top_level(struct _cef_window_delegate_t * delegate)
```

Комментарий исходника

```

Create a new Window.
```

<a id="sym-1771879"></a>

## _cef_window_delegate_t::cef_rect_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/views/cef_window_delegate_capi.h, строка 147 · prototype

```
_cef_window_delegate_t::cef_rect_t(CEF_CALLBACK * get_initial_bounds)
```

Комментарий исходника

```

Return the initial bounds for |window| in density independent pixel (DIP)
coordinates. If this function returns an NULL CefRect then
get_preferred_size() will be called to retrieve the size, and the window
will be placed on the screen with origin (0,0). This function can be used
in combination with cef_view_t::get_bounds_in_screen() to restore the
previous window bounds.
```

<a id="sym-1771880"></a>

## _cef_window_delegate_t::cef_show_state_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/views/cef_window_delegate_capi.h, строка 154 · prototype

```
_cef_window_delegate_t::cef_show_state_t(CEF_CALLBACK * get_initial_show_state)
```

Комментарий исходника

```

Return the initial show state for |window|.
```

<a id="sym-1771881"></a>

## _cef_window_delegate_t::cef_state_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/views/cef_window_delegate_capi.h, строка 195 · prototype

```
_cef_window_delegate_t::cef_state_t(CEF_CALLBACK * accepts_first_mouse)
```

Комментарий исходника

```

Return whether the view should accept the initial mouse-down event,
allowing it to respond to click-through behavior. If STATE_ENABLED is
returned, the view will be sent a mouseDown: message for an initial mouse-
down event, activating the view with one click, instead of clicking first
to make the window active and then clicking the view.

This function is only supported on macOS. For more details, refer to the
documentation of acceptsFirstMouse.
```

<a id="sym-1771882"></a>

## _cef_window_delegate_t::cef_runtime_style_t

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/capi/views/cef_window_delegate_capi.h, строка 281 · prototype

```
_cef_window_delegate_t::cef_runtime_style_t(CEF_CALLBACK * get_window_runtime_style)
```

Комментарий исходника

```

Optionally change the runtime style for this Window. See
cef_runtime_style_t documentation for details.
```

<a id="sym-1771883"></a>

## CefAccessibilityHandler::OnAccessibilityTreeChange

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_accessibility_handler.h, строка 56 · prototype

```
void CefAccessibilityHandler::OnAccessibilityTreeChange(CefRefPtr<CefValue> value)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771884"></a>

## CefAccessibilityHandler::OnAccessibilityLocationChange

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_accessibility_handler.h, строка 63 · prototype

```
void CefAccessibilityHandler::OnAccessibilityLocationChange(CefRefPtr<CefValue> value)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771885"></a>

## cef_api_hash

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_api_hash.h, строка 66 · prototype

```
CEF_EXPORT const char * cef_api_hash(int entry)
```

Комментарий исходника

```

Returns CEF API hashes for the libcef library. The returned string is owned
by the library and should not be freed. The |entry| parameter describes which
hash value will be returned:
0 - CEF_API_HASH_PLATFORM
1 - CEF_API_HASH_UNIVERSAL
2 - CEF_COMMIT_HASH (from cef_version.h)
```

<a id="sym-1771886"></a>

## CefExecuteProcess

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_app.h, строка 64 · prototype

```
int CefExecuteProcess(const CefMainArgs & args,CefRefPtr<CefApp> application,void * windows_sandbox_info)
```

Комментарий исходника

```
--cef(api_hash_check,optional_param=application,
optional_param=windows_sandbox_info)--
```

<a id="sym-1771887"></a>

## CefInitialize

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_app.h, строка 80 · prototype

```
bool CefInitialize(const CefMainArgs & args,const CefSettings & settings,CefRefPtr<CefApp> application,void * windows_sandbox_info)
```

Комментарий исходника

```
--cef(api_hash_check,optional_param=application,
optional_param=windows_sandbox_info)--
```

<a id="sym-1771888"></a>

## CefGetExitCode

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_app.h, строка 95 · prototype

```
int CefGetExitCode()
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1771889"></a>

## CefShutdown

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_app.h, строка 103 · prototype

```
void CefShutdown()
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1771890"></a>

## CefDoMessageLoopWork

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_app.h, строка 121 · prototype

```
void CefDoMessageLoopWork()
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1771891"></a>

## CefRunMessageLoop

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_app.h, строка 132 · prototype

```
void CefRunMessageLoop()
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1771892"></a>

## CefQuitMessageLoop

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_app.h, строка 140 · prototype

```
void CefQuitMessageLoop()
```

Комментарий исходника

```
--cef()--
```

<a id="sym-1771893"></a>

## CefApp::OnBeforeCommandLineProcessing

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_app.h, строка 162 · function

```
void CefApp::OnBeforeCommandLineProcessing(const CefString & process_type,CefRefPtr<CefCommandLine> command_line)
```

AST · строки 162–164

```
164 Пустое тело функции.
```

<a id="sym-1771894"></a>

## CefApp::OnRegisterCustomSchemes

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_app.h, строка 173 · function

```
void CefApp::OnRegisterCustomSchemes(CefRawPtr<CefSchemeRegistrar> registrar)
```

AST · строки 173–174

```
174 Пустое тело функции.
```

<a id="sym-1771895"></a>

## CefApp::GetResourceBundleHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_app.h, строка 182 · function

```
CefRefPtr<CefResourceBundleHandler> CefApp::GetResourceBundleHandler()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 182–184

```
183 Возвращает nullptr
```

<a id="sym-1771896"></a>

## CefApp::GetBrowserProcessHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_app.h, строка 191 · function

```
CefRefPtr<CefBrowserProcessHandler> CefApp::GetBrowserProcessHandler()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 191–193

```
192 Возвращает nullptr
```

<a id="sym-1771897"></a>

## CefApp::GetRenderProcessHandler

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_app.h, строка 200 · function

```
CefRefPtr<CefRenderProcessHandler> CefApp::GetRenderProcessHandler()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 200–202

```
201 Возвращает nullptr
```

<a id="sym-1771898"></a>

## CefAudioHandler::GetAudioParameters

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_audio_handler.h, строка 59 · function

```
bool CefAudioHandler::GetAudioParameters(CefRefPtr<CefBrowser> browser,CefAudioParameters & params)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 59–62

```
61 Возвращает true
```

<a id="sym-1771899"></a>

## CefAudioHandler::OnAudioStreamStarted

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_audio_handler.h, строка 72 · prototype

```
void CefAudioHandler::OnAudioStreamStarted(CefRefPtr<CefBrowser> browser,const CefAudioParameters & params,int channels)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771900"></a>

## CefAudioHandler::OnAudioStreamPacket

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_audio_handler.h, строка 87 · prototype

```
void CefAudioHandler::OnAudioStreamPacket(CefRefPtr<CefBrowser> browser,const float ** data,int frames,int64_t pts)
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771901"></a>

## CefAudioHandler::OnAudioStreamStopped

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_audio_handler.h, строка 98 · prototype

```
void CefAudioHandler::OnAudioStreamStopped(CefRefPtr<CefBrowser> browser)
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771902"></a>

## CefAudioHandler::OnAudioStreamError

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_audio_handler.h, строка 107 · prototype

```
void CefAudioHandler::OnAudioStreamError(CefRefPtr<CefBrowser> browser,const CefString & message)
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771903"></a>

## CefAuthCallback::Continue

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_auth_callback.h, строка 54 · prototype

```
void CefAuthCallback::Continue(const CefString & username,const CefString & password)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771904"></a>

## CefAuthCallback::Cancel

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_auth_callback.h, строка 61 · prototype

```
void CefAuthCallback::Cancel()
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771905"></a>

## CefBaseRefCounted::AddRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_base.h, строка 59 · prototype

```
void CefBaseRefCounted::AddRef() const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771906"></a>

## CefBaseRefCounted::Release

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_base.h, строка 65 · prototype

```
bool CefBaseRefCounted::Release() const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771907"></a>

## CefBaseRefCounted::HasOneRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_base.h, строка 70 · prototype

```
bool CefBaseRefCounted::HasOneRef() const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771908"></a>

## CefBaseRefCounted::HasAtLeastOneRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_base.h, строка 75 · prototype

```
bool CefBaseRefCounted::HasAtLeastOneRef() const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771909"></a>

## CefBaseRefCounted::~CefBaseRefCounted

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_base.h, строка 78 · function

```
CefBaseRefCounted::~CefBaseRefCounted()
```

AST · строки 78–78

```
78 Пустое тело функции.
```

<a id="sym-1771910"></a>

## CefBaseScoped::~CefBaseScoped

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_base.h, строка 86 · function

```
CefBaseScoped::~CefBaseScoped()
```

AST · строки 86–86

```
86 Пустое тело функции.
```

<a id="sym-1771911"></a>

## CefRefCount::CefRefCount

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_base.h, строка 94 · prototype

```
CefRefCount::CefRefCount()
```

Явное объявление · строки 94–94

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1771912"></a>

## CefRefCount::CefRefCount

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_base.h, строка 96 · prototype

```
CefRefCount::CefRefCount(const CefRefCount &)
```

Явное объявление · строки 96–96

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1771913"></a>

## CefRefCount::operator =

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_base.h, строка 97 · prototype

```
CefRefCount & CefRefCount::operator =(const CefRefCount &)
```

Явное объявление · строки 97–97

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1771914"></a>

## CefRefCount::AddRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_base.h, строка 102 · function

```
void CefRefCount::AddRef() const
```

Передаёт управление ref_count_.Increment без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 102–102

```
102 Вызывает ref_count_.Increment()
```

<a id="sym-1771915"></a>

## CefRefCount::Release

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_base.h, строка 107 · function

```
bool CefRefCount::Release() const
```

AST · строки 107–107

```
107 Возвращает !ref_count_.Decrement()
```

<a id="sym-1771916"></a>

## CefRefCount::HasOneRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_base.h, строка 112 · function

```
bool CefRefCount::HasOneRef() const
```

Возвращает результат ref_count_.IsOne без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–112

```
112 Возвращает ref_count_.IsOne()
```

<a id="sym-1771917"></a>

## CefRefCount::HasAtLeastOneRef

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_base.h, строка 117 · function

```
bool CefRefCount::HasAtLeastOneRef() const
```

AST · строки 117–117

```
117 Возвращает !ref_count_.IsZero()
```

<a id="sym-1771918"></a>

## CefBrowser::IsValid

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 69 · prototype

```
bool CefBrowser::IsValid()
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771919"></a>

## CefBrowser::GetHost

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 76 · prototype

```
CefRefPtr<CefBrowserHost> CefBrowser::GetHost()
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771920"></a>

## CefBrowser::CanGoBack

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 82 · prototype

```
bool CefBrowser::CanGoBack()
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771921"></a>

## CefBrowser::GoBack

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 88 · prototype

```
void CefBrowser::GoBack()
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771922"></a>

## CefBrowser::CanGoForward

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 94 · prototype

```
bool CefBrowser::CanGoForward()
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771923"></a>

## CefBrowser::GoForward

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 100 · prototype

```
void CefBrowser::GoForward()
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771924"></a>

## CefBrowser::IsLoading

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 106 · prototype

```
bool CefBrowser::IsLoading()
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771925"></a>

## CefBrowser::Reload

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 112 · prototype

```
void CefBrowser::Reload()
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771926"></a>

## CefBrowser::ReloadIgnoreCache

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 118 · prototype

```
void CefBrowser::ReloadIgnoreCache()
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771927"></a>

## CefBrowser::StopLoad

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 124 · prototype

```
void CefBrowser::StopLoad()
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771928"></a>

## CefBrowser::GetIdentifier

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 131 · prototype

```
int CefBrowser::GetIdentifier()
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771929"></a>

## CefBrowser::IsSame

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 138 · prototype

```
bool CefBrowser::IsSame(CefRefPtr<CefBrowser> that)
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771930"></a>

## CefBrowser::IsPopup

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 144 · prototype

```
bool CefBrowser::IsPopup()
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771931"></a>

## CefBrowser::HasDocument

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 150 · prototype

```
bool CefBrowser::HasDocument()
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771932"></a>

## CefBrowser::GetMainFrame

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 162 · prototype

```
CefRefPtr<CefFrame> CefBrowser::GetMainFrame()
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771933"></a>

## CefBrowser::GetFocusedFrame

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 168 · prototype

```
CefRefPtr<CefFrame> CefBrowser::GetFocusedFrame()
```

Явное объявление · строки 168–168

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771934"></a>

## CefBrowser::GetFrameByIdentifier

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 174 · prototype

```
CefRefPtr<CefFrame> CefBrowser::GetFrameByIdentifier(const CefString & identifier)
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771935"></a>

## CefBrowser::GetFrameByName

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 181 · prototype

```
CefRefPtr<CefFrame> CefBrowser::GetFrameByName(const CefString & name)
```

Явное объявление · строки 181–181

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771936"></a>

## CefBrowser::GetFrameCount

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 187 · prototype

```
size_t CefBrowser::GetFrameCount()
```

Явное объявление · строки 187–187

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771937"></a>

## CefBrowser::GetFrameIdentifiers

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 193 · prototype

```
void CefBrowser::GetFrameIdentifiers(std::vector<CefString> & identifiers)
```

Явное объявление · строки 193–193

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771938"></a>

## CefBrowser::GetFrameNames

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 199 · prototype

```
void CefBrowser::GetFrameNames(std::vector<CefString> & names)
```

Явное объявление · строки 199–199

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771939"></a>

## CefRunFileDialogCallback::OnFileDialogDismissed

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 215 · prototype

```
void CefRunFileDialogCallback::OnFileDialogDismissed(const std::vector<CefString> & file_paths)
```

Явное объявление · строки 215–215

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771940"></a>

## CefNavigationEntryVisitor::Visit

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 234 · prototype

```
bool CefNavigationEntryVisitor::Visit(CefRefPtr<CefNavigationEntry> entry,bool current,int index,int total)
```

Явное объявление · строки 234–234

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771941"></a>

## CefPdfPrintCallback::OnPdfPrintFinished

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 253 · prototype

```
void CefPdfPrintCallback::OnPdfPrintFinished(const CefString & path,bool ok)
```

Явное объявление · строки 253–253

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771942"></a>

## CefDownloadImageCallback::OnDownloadImageFinished

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 270 · prototype

```
void CefDownloadImageCallback::OnDownloadImageFinished(const CefString & image_url,int http_status_code,CefRefPtr<CefImage> image)
```

Явное объявление · строки 270–270

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771943"></a>

## CefBrowserHost::CreateBrowser

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 301 · prototype

```
bool CefBrowserHost::CreateBrowser(const CefWindowInfo & windowInfo,CefRefPtr<CefClient> client,const CefString & url,const CefBrowserSettings & settings,CefRefPtr<CefDictionaryValue> extra_info,CefRefPtr<CefRequestContext> request_context)
```

Комментарий исходника

```
--cef(optional_param=client,optional_param=url,
optional_param=request_context,optional_param=extra_info)--
```

<a id="sym-1771944"></a>

## CefBrowserHost::CreateBrowserSync

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 319 · prototype

```
CefRefPtr<CefBrowser> CefBrowserHost::CreateBrowserSync(const CefWindowInfo & windowInfo,CefRefPtr<CefClient> client,const CefString & url,const CefBrowserSettings & settings,CefRefPtr<CefDictionaryValue> extra_info,CefRefPtr<CefRequestContext> request_context)
```

Комментарий исходника

```
--cef(optional_param=client,optional_param=url,
optional_param=request_context,optional_param=extra_info)--
```

<a id="sym-1771945"></a>

## CefBrowserHost::GetBrowser

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 331 · prototype

```
CefRefPtr<CefBrowser> CefBrowserHost::GetBrowser()
```

Явное объявление · строки 331–331

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771946"></a>

## CefBrowserHost::CloseBrowser

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 344 · prototype

```
void CefBrowserHost::CloseBrowser(bool force_close)
```

Явное объявление · строки 344–344

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771947"></a>

## CefBrowserHost::TryCloseBrowser

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 356 · prototype

```
bool CefBrowserHost::TryCloseBrowser()
```

Явное объявление · строки 356–356

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771948"></a>

## CefBrowserHost::SetFocus

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 362 · prototype

```
void CefBrowserHost::SetFocus(bool focus)
```

Явное объявление · строки 362–362

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771949"></a>

## CefBrowserHost::GetWindowHandle

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 371 · prototype

```
CefWindowHandle CefBrowserHost::GetWindowHandle()
```

Явное объявление · строки 371–371

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771950"></a>

## CefBrowserHost::GetOpenerWindowHandle

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 380 · prototype

```
CefWindowHandle CefBrowserHost::GetOpenerWindowHandle()
```

Явное объявление · строки 380–380

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771951"></a>

## CefBrowserHost::HasView

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 386 · prototype

```
bool CefBrowserHost::HasView()
```

Явное объявление · строки 386–386

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771952"></a>

## CefBrowserHost::GetClient

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 392 · prototype

```
CefRefPtr<CefClient> CefBrowserHost::GetClient()
```

Явное объявление · строки 392–392

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771953"></a>

## CefBrowserHost::GetRequestContext

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 398 · prototype

```
CefRefPtr<CefRequestContext> CefBrowserHost::GetRequestContext()
```

Явное объявление · строки 398–398

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771954"></a>

## CefBrowserHost::CanZoom

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 405 · prototype

```
bool CefBrowserHost::CanZoom(cef_zoom_command_t command)
```

Явное объявление · строки 405–405

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771955"></a>

## CefBrowserHost::Zoom

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 413 · prototype

```
void CefBrowserHost::Zoom(cef_zoom_command_t command)
```

Явное объявление · строки 413–413

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771956"></a>

## CefBrowserHost::GetDefaultZoomLevel

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 420 · prototype

```
double CefBrowserHost::GetDefaultZoomLevel()
```

Явное объявление · строки 420–420

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771957"></a>

## CefBrowserHost::GetZoomLevel

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 427 · prototype

```
double CefBrowserHost::GetZoomLevel()
```

Явное объявление · строки 427–427

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771958"></a>

## CefBrowserHost::SetZoomLevel

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 436 · prototype

```
void CefBrowserHost::SetZoomLevel(double zoomLevel)
```

Явное объявление · строки 436–436

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771959"></a>

## CefBrowserHost::RunFileDialog

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 456 · prototype

```
void CefBrowserHost::RunFileDialog(FileDialogMode mode,const CefString & title,const CefString & default_file_path,const std::vector<CefString> & accept_filters,CefRefPtr<CefRunFileDialogCallback> callback)
```

Явное объявление · строки 456–456

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771960"></a>

## CefBrowserHost::StartDownload

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 466 · prototype

```
void CefBrowserHost::StartDownload(const CefString & url)
```

Явное объявление · строки 466–466

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771961"></a>

## CefBrowserHost::DownloadImage

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 481 · prototype

```
void CefBrowserHost::DownloadImage(const CefString & image_url,bool is_favicon,uint32_t max_image_size,bool bypass_cache,CefRefPtr<CefDownloadImageCallback> callback)
```

Явное объявление · строки 481–481

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771962"></a>

## CefBrowserHost::Print

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 491 · prototype

```
void CefBrowserHost::Print()
```

Явное объявление · строки 491–491

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771963"></a>

## CefBrowserHost::PrintToPDF

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 500 · prototype

```
void CefBrowserHost::PrintToPDF(const CefString & path,const CefPdfPrintSettings & settings,CefRefPtr<CefPdfPrintCallback> callback)
```

Явное объявление · строки 500–500

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771964"></a>

## CefBrowserHost::Find

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 514 · prototype

```
void CefBrowserHost::Find(const CefString & searchText,bool forward,bool matchCase,bool findNext)
```

Явное объявление · строки 514–514

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771965"></a>

## CefBrowserHost::StopFinding

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 523 · prototype

```
void CefBrowserHost::StopFinding(bool clearSelection)
```

Явное объявление · строки 523–523

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771966"></a>

## CefBrowserHost::ShowDevTools

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 536 · prototype

```
void CefBrowserHost::ShowDevTools(const CefWindowInfo & windowInfo,CefRefPtr<CefClient> client,const CefBrowserSettings & settings,const CefPoint & inspect_element_at)
```

Явное объявление · строки 536–536

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771967"></a>

## CefBrowserHost::CloseDevTools

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 545 · prototype

```
void CefBrowserHost::CloseDevTools()
```

Явное объявление · строки 545–545

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771968"></a>

## CefBrowserHost::HasDevTools

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 552 · prototype

```
bool CefBrowserHost::HasDevTools()
```

Явное объявление · строки 552–552

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771969"></a>

## CefBrowserHost::SendDevToolsMessage

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 587 · prototype

```
bool CefBrowserHost::SendDevToolsMessage(const void * message,size_t message_size)
```

Явное объявление · строки 587–587

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771970"></a>

## CefBrowserHost::ExecuteDevToolsMethod

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 603 · prototype

```
int CefBrowserHost::ExecuteDevToolsMethod(int message_id,const CefString & method,CefRefPtr<CefDictionaryValue> params)
```

Явное объявление · строки 603–603

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771971"></a>

## CefBrowserHost::AddDevToolsMessageObserver

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 614 · prototype

```
CefRefPtr<CefRegistration> CefBrowserHost::AddDevToolsMessageObserver(CefRefPtr<CefDevToolsMessageObserver> observer)
```

Явное объявление · строки 614–614

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771972"></a>

## CefBrowserHost::GetNavigationEntries

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 623 · prototype

```
void CefBrowserHost::GetNavigationEntries(CefRefPtr<CefNavigationEntryVisitor> visitor,bool current_only)
```

Явное объявление · строки 623–623

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771973"></a>

## CefBrowserHost::ReplaceMisspelling

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 632 · prototype

```
void CefBrowserHost::ReplaceMisspelling(const CefString & word)
```

Явное объявление · строки 632–632

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771974"></a>

## CefBrowserHost::AddWordToDictionary

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 638 · prototype

```
void CefBrowserHost::AddWordToDictionary(const CefString & word)
```

Явное объявление · строки 638–638

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771975"></a>

## CefBrowserHost::IsWindowRenderingDisabled

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 644 · prototype

```
bool CefBrowserHost::IsWindowRenderingDisabled()
```

Явное объявление · строки 644–644

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771976"></a>

## CefBrowserHost::WasResized

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 653 · prototype

```
void CefBrowserHost::WasResized()
```

Явное объявление · строки 653–653

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771977"></a>

## CefBrowserHost::WasHidden

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 661 · prototype

```
void CefBrowserHost::WasHidden(bool hidden)
```

Явное объявление · строки 661–661

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771978"></a>

## CefBrowserHost::NotifyScreenInfoChanged

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 672 · prototype

```
void CefBrowserHost::NotifyScreenInfoChanged()
```

Явное объявление · строки 672–672

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771979"></a>

## CefBrowserHost::Invalidate

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 680 · prototype

```
void CefBrowserHost::Invalidate(PaintElementType type)
```

Явное объявление · строки 680–680

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771980"></a>

## CefBrowserHost::SendExternalBeginFrame

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 687 · prototype

```
void CefBrowserHost::SendExternalBeginFrame()
```

Явное объявление · строки 687–687

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771981"></a>

## CefBrowserHost::SendKeyEvent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 693 · prototype

```
void CefBrowserHost::SendKeyEvent(const CefKeyEvent & event)
```

Явное объявление · строки 693–693

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771982"></a>

## CefBrowserHost::SendMouseClickEvent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 700 · prototype

```
void CefBrowserHost::SendMouseClickEvent(const CefMouseEvent & event,MouseButtonType type,bool mouseUp,int clickCount)
```

Явное объявление · строки 700–700

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771983"></a>

## CefBrowserHost::SendMouseMoveEvent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 710 · prototype

```
void CefBrowserHost::SendMouseMoveEvent(const CefMouseEvent & event,bool mouseLeave)
```

Явное объявление · строки 710–710

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771984"></a>

## CefBrowserHost::SendMouseWheelEvent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 722 · prototype

```
void CefBrowserHost::SendMouseWheelEvent(const CefMouseEvent & event,int deltaX,int deltaY)
```

Явное объявление · строки 722–722

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771985"></a>

## CefBrowserHost::SendTouchEvent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 730 · prototype

```
void CefBrowserHost::SendTouchEvent(const CefTouchEvent & event)
```

Явное объявление · строки 730–730

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771986"></a>

## CefBrowserHost::SendCaptureLostEvent

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 736 · prototype

```
void CefBrowserHost::SendCaptureLostEvent()
```

Явное объявление · строки 736–736

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771987"></a>

## CefBrowserHost::NotifyMoveOrResizeStarted

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 743 · prototype

```
void CefBrowserHost::NotifyMoveOrResizeStarted()
```

Явное объявление · строки 743–743

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771988"></a>

## CefBrowserHost::GetWindowlessFrameRate

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 753 · prototype

```
int CefBrowserHost::GetWindowlessFrameRate()
```

Явное объявление · строки 753–753

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771989"></a>

## CefBrowserHost::SetWindowlessFrameRate

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 763 · prototype

```
void CefBrowserHost::SetWindowlessFrameRate(int frame_rate)
```

Явное объявление · строки 763–763

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771990"></a>

## CefBrowserHost::ImeSetComposition

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 791 · prototype

```
void CefBrowserHost::ImeSetComposition(const CefString & text,const std::vector<CefCompositionUnderline> & underlines,const CefRange & replacement_range,const CefRange & selection_range)
```

Явное объявление · строки 791–791

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771991"></a>

## CefBrowserHost::ImeCommitText

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 807 · prototype

```
void CefBrowserHost::ImeCommitText(const CefString & text,const CefRange & replacement_range,int relative_cursor_pos)
```

Явное объявление · строки 807–807

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771992"></a>

## CefBrowserHost::ImeFinishComposingText

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 818 · prototype

```
void CefBrowserHost::ImeFinishComposingText(bool keep_selection)
```

Явное объявление · строки 818–818

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771993"></a>

## CefBrowserHost::ImeCancelComposition

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 827 · prototype

```
void CefBrowserHost::ImeCancelComposition()
```

Явное объявление · строки 827–827

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771994"></a>

## CefBrowserHost::DragTargetDragEnter

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 839 · prototype

```
void CefBrowserHost::DragTargetDragEnter(CefRefPtr<CefDragData> drag_data,const CefMouseEvent & event,DragOperationsMask allowed_ops)
```

Явное объявление · строки 839–839

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771995"></a>

## CefBrowserHost::DragTargetDragOver

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 850 · prototype

```
void CefBrowserHost::DragTargetDragOver(const CefMouseEvent & event,DragOperationsMask allowed_ops)
```

Явное объявление · строки 850–850

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771996"></a>

## CefBrowserHost::DragTargetDragLeave

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 859 · prototype

```
void CefBrowserHost::DragTargetDragLeave()
```

Явное объявление · строки 859–859

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771997"></a>

## CefBrowserHost::DragTargetDrop

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 869 · prototype

```
void CefBrowserHost::DragTargetDrop(const CefMouseEvent & event)
```

Явное объявление · строки 869–869

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771998"></a>

## CefBrowserHost::DragSourceEndedAt

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 881 · prototype

```
void CefBrowserHost::DragSourceEndedAt(int x,int y,DragOperationsMask op)
```

Явное объявление · строки 881–881

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1771999"></a>

## CefBrowserHost::DragSourceSystemDragEnded

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 893 · prototype

```
void CefBrowserHost::DragSourceSystemDragEnded()
```

Явное объявление · строки 893–893

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1772000"></a>

## CefBrowserHost::GetVisibleNavigationEntry

Source/ThirdParty/CEF3/cef_binary_128.4.13+ge76af7e+chromium-128.0.6613.138+v2_windows64/include/cef_browser.h, строка 900 · prototype

```
CefRefPtr<CefNavigationEntry> CefBrowserHost::GetVisibleNavigationEntry()
```

Явное объявление · строки 900–900

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

