# Записи 1715001–1716000

[По модулям](README.md) · [Предыдущий том](symbols-1715.md) · [Следующий том](symbols-1717.md)

<a id="sym-1715001"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_relops.hpp, строка 39 · function

```
bool boost::operator !=(optional<T> const & x,optional<T> const & y)
```

AST · строки 39–40

```
40 Возвращает !( x == y )
```

<a id="sym-1715002"></a>

## boost::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_relops.hpp, строка 44 · function

```
bool boost::operator >(optional<T> const & x,optional<T> const & y)
```

Результат определяет оператор < для левого операнда y и правого операнда x.

AST · строки 44–45

```
45 Возвращает y < x
```

<a id="sym-1715003"></a>

## boost::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_relops.hpp, строка 49 · function

```
bool boost::operator <=(optional<T> const & x,optional<T> const & y)
```

AST · строки 49–50

```
50 Возвращает !( y < x )
```

<a id="sym-1715004"></a>

## boost::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_relops.hpp, строка 54 · function

```
bool boost::operator >=(optional<T> const & x,optional<T> const & y)
```

AST · строки 54–55

```
55 Возвращает !( x < y )
```

<a id="sym-1715005"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_relops.hpp, строка 63 · function

```
bool boost::operator ==(optional<T> const & x,T const & y)
```

AST · строки 63–64

```
64 Возвращает x && (*x == y)
```

<a id="sym-1715006"></a>

## boost::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_relops.hpp, строка 68 · function

```
bool boost::operator <(optional<T> const & x,T const & y)
```

AST · строки 68–69

```
69 Возвращает (!x) || (*x < y)
```

<a id="sym-1715007"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_relops.hpp, строка 73 · function

```
bool boost::operator !=(optional<T> const & x,T const & y)
```

AST · строки 73–74

```
74 Возвращает !( x == y )
```

<a id="sym-1715008"></a>

## boost::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_relops.hpp, строка 78 · function

```
bool boost::operator >(optional<T> const & x,T const & y)
```

Результат определяет оператор < для левого операнда y и правого операнда x.

AST · строки 78–79

```
79 Возвращает y < x
```

<a id="sym-1715009"></a>

## boost::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_relops.hpp, строка 83 · function

```
bool boost::operator <=(optional<T> const & x,T const & y)
```

AST · строки 83–84

```
84 Возвращает !( y < x )
```

<a id="sym-1715010"></a>

## boost::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_relops.hpp, строка 88 · function

```
bool boost::operator >=(optional<T> const & x,T const & y)
```

AST · строки 88–89

```
89 Возвращает !( x < y )
```

<a id="sym-1715011"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_relops.hpp, строка 97 · function

```
bool boost::operator ==(T const & x,optional<T> const & y)
```

AST · строки 97–98

```
98 Возвращает y && (x == *y)
```

<a id="sym-1715012"></a>

## boost::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_relops.hpp, строка 102 · function

```
bool boost::operator <(T const & x,optional<T> const & y)
```

AST · строки 102–103

```
103 Возвращает y && (x < *y)
```

<a id="sym-1715013"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_relops.hpp, строка 107 · function

```
bool boost::operator !=(T const & x,optional<T> const & y)
```

AST · строки 107–108

```
108 Возвращает !( x == y )
```

<a id="sym-1715014"></a>

## boost::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_relops.hpp, строка 112 · function

```
bool boost::operator >(T const & x,optional<T> const & y)
```

Результат определяет оператор < для левого операнда y и правого операнда x.

AST · строки 112–113

```
113 Возвращает y < x
```

<a id="sym-1715015"></a>

## boost::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_relops.hpp, строка 117 · function

```
bool boost::operator <=(T const & x,optional<T> const & y)
```

AST · строки 117–118

```
118 Возвращает !( y < x )
```

<a id="sym-1715016"></a>

## boost::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_relops.hpp, строка 122 · function

```
bool boost::operator >=(T const & x,optional<T> const & y)
```

AST · строки 122–123

```
123 Возвращает !( x < y )
```

<a id="sym-1715017"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_relops.hpp, строка 132 · function

```
bool boost::operator ==(optional<T> const & x,none_t)
```

Возвращает результат применения оператора ! к x.

AST · строки 132–133

```
133 Возвращает !x
```

<a id="sym-1715018"></a>

## boost::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_relops.hpp, строка 137 · function

```
bool boost::operator <(optional<T> const &,none_t)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 137–138

```
138 Возвращает false
```

<a id="sym-1715019"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_relops.hpp, строка 142 · function

```
bool boost::operator !=(optional<T> const & x,none_t)
```

Возвращает результат bool с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–143

```
143 Возвращает bool(x)
```

<a id="sym-1715020"></a>

## boost::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_relops.hpp, строка 147 · function

```
bool boost::operator >(optional<T> const & x,none_t y)
```

Результат определяет оператор < для левого операнда y и правого операнда x.

AST · строки 147–148

```
148 Возвращает y < x
```

<a id="sym-1715021"></a>

## boost::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_relops.hpp, строка 152 · function

```
bool boost::operator <=(optional<T> const & x,none_t y)
```

AST · строки 152–153

```
153 Возвращает !( y < x )
```

<a id="sym-1715022"></a>

## boost::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_relops.hpp, строка 157 · function

```
bool boost::operator >=(optional<T> const & x,none_t y)
```

AST · строки 157–158

```
158 Возвращает !( x < y )
```

<a id="sym-1715023"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_relops.hpp, строка 166 · function

```
bool boost::operator ==(none_t,optional<T> const & y)
```

Возвращает результат применения оператора ! к y.

AST · строки 166–167

```
167 Возвращает !y
```

<a id="sym-1715024"></a>

## boost::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_relops.hpp, строка 171 · function

```
bool boost::operator <(none_t,optional<T> const & y)
```

Возвращает результат bool с аргументами y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–172

```
172 Возвращает bool(y)
```

<a id="sym-1715025"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_relops.hpp, строка 176 · function

```
bool boost::operator !=(none_t,optional<T> const & y)
```

Возвращает результат bool с аргументами y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–177

```
177 Возвращает bool(y)
```

<a id="sym-1715026"></a>

## boost::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_relops.hpp, строка 181 · function

```
bool boost::operator >(none_t x,optional<T> const & y)
```

Результат определяет оператор < для левого операнда y и правого операнда x.

AST · строки 181–182

```
182 Возвращает y < x
```

<a id="sym-1715027"></a>

## boost::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_relops.hpp, строка 186 · function

```
bool boost::operator <=(none_t x,optional<T> const & y)
```

AST · строки 186–187

```
187 Возвращает !( y < x )
```

<a id="sym-1715028"></a>

## boost::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_relops.hpp, строка 191 · function

```
bool boost::operator >=(none_t x,optional<T> const & y)
```

AST · строки 191–192

```
192 Возвращает !( x < y )
```

<a id="sym-1715029"></a>

## boost::optional_detail::swap_selector::optional_swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_swap.hpp, строка 29 · function

```
void boost::optional_detail::swap_selector::optional_swap(optional<T> & x,optional<T> & y)
```

AST · строки 29–49

```
31 Объявляет — const bool hasX = !!x;
32 Объявляет — const bool hasY = !!y;
34 Если ( !hasX && !hasY )
35   Завершает вызов без значения
37 Если ( !hasX )
38   Вызывает x.emplace()
39 Иначе
39   Если ( !hasY )
40     Вызывает y.emplace()
43 Вызывает boost::core::invoke_swap(x.get(), y.get())
45 Если ( !hasX )
46   Записывает в y значение boost::none
47 Иначе
47   Если ( !hasY )
48     Записывает в x значение boost::none
```

<a id="sym-1715030"></a>

## boost::optional_detail::swap_selector::optional_swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_swap.hpp, строка 66 · function

```
void boost::optional_detail::swap_selector::optional_swap(optional<T> & x,optional<T> & y)
```

AST · строки 66–89

```
69 Если (x)
71   Если (y)
73     Вызывает boost::core::invoke_swap(*x, *y)
75   Иначе
77     Записывает в y значение BOOST_OPTIONAL_DETAIL_MOVE(*x)
78     Записывает в x значение boost::none
81 Иначе
83   Если (y)
85     Записывает в x значение BOOST_OPTIONAL_DETAIL_MOVE(*y)
86     Записывает в y значение boost::none
```

<a id="sym-1715031"></a>

## boost::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_swap.hpp, строка 107 · function

```
void boost::swap(optional<T> & x,optional<T> & y)
```

AST · строки 107–111

```
110 Вызывает optional_detail::swap_selector<optional_swap_should_use_default_constructor<T>::value>::optional_swap(x, y)
```

<a id="sym-1715032"></a>

## tc_optional_base::tc_optional_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_trivially_copyable_base.hpp, строка 34 · function

```
tc_optional_base::tc_optional_base()
```

AST · строки 34–36

```
35 Инициализирует — : m_initialized(false), m_storage()
36 Пустое тело функции.
```

<a id="sym-1715033"></a>

## tc_optional_base::tc_optional_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_trivially_copyable_base.hpp, строка 38 · function

```
tc_optional_base::tc_optional_base(none_t)
```

AST · строки 38–40

```
39 Инициализирует — : m_initialized(false), m_storage()
40 Пустое тело функции.
```

<a id="sym-1715034"></a>

## tc_optional_base::tc_optional_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_trivially_copyable_base.hpp, строка 42 · function

```
tc_optional_base::tc_optional_base(init_value_tag,argument_type val)
```

AST · строки 42–44

```
43 Инициализирует — : m_initialized(true), m_storage(val)
44 Пустое тело функции.
```

<a id="sym-1715035"></a>

## tc_optional_base::tc_optional_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_trivially_copyable_base.hpp, строка 46 · function

```
tc_optional_base::tc_optional_base(bool cond,argument_type val)
```

AST · строки 46–48

```
47 Инициализирует — : m_initialized(cond), m_storage(val)
48 Пустое тело функции.
```

<a id="sym-1715036"></a>

## tc_optional_base::tc_optional_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_trivially_copyable_base.hpp, строка 53 · function

```
tc_optional_base::tc_optional_base(Expr && expr,PtrExpr const * tag)
```

AST · строки 53–58

```
54 Инициализирует — : m_initialized(false)
57 Вызывает construct(optional_detail::forward<Expr>(expr),tag)
```

<a id="sym-1715037"></a>

## tc_optional_base::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_trivially_copyable_base.hpp, строка 64 · function

```
void tc_optional_base::assign(tc_optional_base const & rhs)
```

AST · строки 64–67

```
66 Записывает в *this значение rhs
```

<a id="sym-1715038"></a>

## tc_optional_base::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_trivially_copyable_base.hpp, строка 71 · function

```
void tc_optional_base::assign(optional<U> const & rhs)
```

AST с фрагментами · строки 71–81

```
73 Если ( rhs.is_initialized() )
73   Операция — 
74 Ветка препроцессора — #ifndef BOOST_OPTIONAL_CONFIG_RESTORE_ASSIGNMENT_OF_NONCONVERTIBLE_TYPES
75   Записывает в m_storage значение rhs.get()
76   Ветка препроцессора — #else
77     Записывает в m_storage значение static_cast<value_type>(rhs.get())
80 Записывает в m_initialized значение rhs.is_initialized()
```

<a id="sym-1715039"></a>

## tc_optional_base::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_trivially_copyable_base.hpp, строка 85 · function

```
void tc_optional_base::assign(optional<U> && rhs)
```

AST с фрагментами · строки 85–91

```
87 Операция — typedef BOOST_DEDUCED_TYPENAME optional<U>::rval_reference_type ref_type;
88 Если ( rhs.is_initialized() )
89   Записывает в m_storage значение static_cast<ref_type>(rhs.get())
90 Записывает в m_initialized значение rhs.is_initialized()
```

<a id="sym-1715040"></a>

## tc_optional_base::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_trivially_copyable_base.hpp, строка 93 · function

```
void tc_optional_base::assign(argument_type val)
```

Передаёт управление construct с аргументами val. Сам вызов записан как отдельная инструкция.

AST · строки 93–96

```
95 Вызывает construct(val)
```

<a id="sym-1715041"></a>

## tc_optional_base::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_trivially_copyable_base.hpp, строка 98 · function

```
void tc_optional_base::assign(none_t)
```

Передаёт управление destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 98–98

```
98 Вызывает destroy()
```

<a id="sym-1715042"></a>

## tc_optional_base::assign_expr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_trivially_copyable_base.hpp, строка 103 · function

```
void tc_optional_base::assign_expr(Expr && expr,ExprPtr const * tag)
```

AST · строки 103–106

```
105 Вызывает construct(optional_detail::forward<Expr>(expr),tag)
```

<a id="sym-1715043"></a>

## tc_optional_base::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_trivially_copyable_base.hpp, строка 114 · function

```
void tc_optional_base::reset()
```

Передаёт управление destroy без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 114–114

```
114 Вызывает destroy()
```

<a id="sym-1715044"></a>

## tc_optional_base::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_trivially_copyable_base.hpp, строка 117 · function

```
void tc_optional_base::reset(argument_type val)
```

Передаёт управление assign с аргументами val. Сам вызов записан как отдельная инструкция.

AST · строки 117–117

```
117 Вызывает assign(val)
```

<a id="sym-1715045"></a>

## tc_optional_base::get_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_trivially_copyable_base.hpp, строка 122 · function

```
pointer_const_type tc_optional_base::get_ptr() const
```

AST · строки 122–122

```
122 Возвращает m_initialized ? get_ptr_impl() : 0
```

<a id="sym-1715046"></a>

## tc_optional_base::get_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_trivially_copyable_base.hpp, строка 123 · function

```
pointer_type tc_optional_base::get_ptr()
```

AST · строки 123–123

```
123 Возвращает m_initialized ? get_ptr_impl() : 0
```

<a id="sym-1715047"></a>

## tc_optional_base::is_initialized

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_trivially_copyable_base.hpp, строка 125 · function

```
bool tc_optional_base::is_initialized() const
```

AST · строки 125–125

```
125 Возвращает m_initialized
```

<a id="sym-1715048"></a>

## tc_optional_base::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_trivially_copyable_base.hpp, строка 129 · function

```
void tc_optional_base::construct(argument_type val)
```

AST · строки 129–133

```
131 Записывает в m_storage значение val
132 Записывает в m_initialized значение true
```

<a id="sym-1715049"></a>

## tc_optional_base::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_trivially_copyable_base.hpp, строка 139 · function

```
void tc_optional_base::construct(in_place_init_t,Args &&...args)
```

AST · строки 139–143

```
141 Записывает в m_storage значение value_type( optional_detail::forward<Args>(args)... )
142 Записывает в m_initialized значение true
```

<a id="sym-1715050"></a>

## tc_optional_base::emplace_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_trivially_copyable_base.hpp, строка 146 · function

```
void tc_optional_base::emplace_assign(Args &&...args)
```

AST · строки 146–149

```
148 Вызывает construct(in_place_init, optional_detail::forward<Args>(args)...)
```

<a id="sym-1715051"></a>

## tc_optional_base::tc_optional_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_trivially_copyable_base.hpp, строка 152 · function

```
tc_optional_base::tc_optional_base(in_place_init_t,Args &&...args)
```

AST · строки 152–157

```
153 Инициализирует — : m_initialized(false)
156 Вызывает construct(in_place_init, optional_detail::forward<Args>(args)...)
```

<a id="sym-1715052"></a>

## tc_optional_base::tc_optional_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_trivially_copyable_base.hpp, строка 160 · function

```
tc_optional_base::tc_optional_base(in_place_init_if_t,bool cond,Args &&...args)
```

AST · строки 160–166

```
161 Инициализирует — : m_initialized(false)
164 Если ( cond )
165   Вызывает construct(in_place_init, optional_detail::forward<Args>(args)...)
```

<a id="sym-1715053"></a>

## tc_optional_base::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_trivially_copyable_base.hpp, строка 172 · function

```
void tc_optional_base::construct(Expr && factory,in_place_factory_base const *)
```

AST · строки 172–176

```
174 Вызывает boost_optional_detail::construct<value_type>(factory, boost::addressof(m_storage))
175 Записывает в m_initialized значение true
```

<a id="sym-1715054"></a>

## tc_optional_base::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_trivially_copyable_base.hpp, строка 180 · function

```
void tc_optional_base::construct(Expr && factory,typed_in_place_factory_base const *)
```

AST · строки 180–184

```
182 Вызывает factory.apply(boost::addressof(m_storage))
183 Записывает в m_initialized значение true
```

<a id="sym-1715055"></a>

## tc_optional_base::assign_expr_to_initialized

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_trivially_copyable_base.hpp, строка 187 · function

```
void tc_optional_base::assign_expr_to_initialized(Expr && factory,in_place_factory_base const * tag)
```

AST · строки 187–191

```
189 Вызывает destroy()
190 Вызывает construct(factory,tag)
```

<a id="sym-1715056"></a>

## tc_optional_base::assign_expr_to_initialized

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_trivially_copyable_base.hpp, строка 195 · function

```
void tc_optional_base::assign_expr_to_initialized(Expr && factory,typed_in_place_factory_base const * tag)
```

AST · строки 195–199

```
197 Вызывает destroy()
198 Вызывает construct(factory,tag)
```

<a id="sym-1715057"></a>

## tc_optional_base::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_trivially_copyable_base.hpp, строка 208 · function

```
void tc_optional_base::construct(Expr && expr,void const *)
```

AST · строки 208–212

```
210 Записывает в m_storage значение value_type(optional_detail::forward<Expr>(expr))
211 Записывает в m_initialized значение true
```

<a id="sym-1715058"></a>

## tc_optional_base::assign_expr_to_initialized

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_trivially_copyable_base.hpp, строка 219 · function

```
void tc_optional_base::assign_expr_to_initialized(Expr && expr,void const *)
```

AST · строки 219–222

```
221 Вызывает assign_value( optional_detail::forward<Expr>(expr) )
```

<a id="sym-1715059"></a>

## tc_optional_base::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_trivially_copyable_base.hpp, строка 240 · function

```
void tc_optional_base::construct(Expr && expr,optional_tag const *)
```

AST · строки 240–249

```
242 Если ( expr.is_initialized() )
246   Записывает в m_storage значение value_type(optional_detail::move(expr.get()))
247   Записывает в m_initialized значение true
```

<a id="sym-1715060"></a>

## tc_optional_base::assign_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_trivially_copyable_base.hpp, строка 252 · function

```
void tc_optional_base::assign_value(argument_type val)
```

Выполняет присваивание m_storage из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 252–252

```
252 Записывает в m_storage значение val
```

<a id="sym-1715061"></a>

## tc_optional_base::assign_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_trivially_copyable_base.hpp, строка 253 · function

```
void tc_optional_base::assign_value(rval_reference_type val)
```

AST · строки 253–253

```
253 Записывает в m_storage значение static_cast<rval_reference_type>(val)
```

<a id="sym-1715062"></a>

## tc_optional_base::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_trivially_copyable_base.hpp, строка 255 · function

```
void tc_optional_base::destroy()
```

Выполняет присваивание m_initialized из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 255–258

```
257 Записывает в m_initialized значение false
```

<a id="sym-1715063"></a>

## tc_optional_base::get_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_trivially_copyable_base.hpp, строка 260 · function

```
reference_const_type tc_optional_base::get_impl() const
```

AST · строки 260–260

```
260 Возвращает m_storage
```

<a id="sym-1715064"></a>

## tc_optional_base::get_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_trivially_copyable_base.hpp, строка 261 · function

```
reference_type tc_optional_base::get_impl()
```

AST · строки 261–261

```
261 Возвращает m_storage
```

<a id="sym-1715065"></a>

## tc_optional_base::get_ptr_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_trivially_copyable_base.hpp, строка 263 · function

```
pointer_const_type tc_optional_base::get_ptr_impl() const
```

Возвращает результат boost::addressof с аргументами m_storage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 263–263

```
263 Возвращает boost::addressof(m_storage)
```

<a id="sym-1715066"></a>

## tc_optional_base::get_ptr_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_trivially_copyable_base.hpp, строка 264 · function

```
pointer_type tc_optional_base::get_ptr_impl()
```

Возвращает результат boost::addressof с аргументами m_storage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 264–264

```
264 Возвращает boost::addressof(m_storage)
```

<a id="sym-1715067"></a>

## boost::optional_detail::forward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_utility.hpp, строка 20 · function

```
T && boost::optional_detail::forward(typename boost::remove_reference<T>::type & t)
```

Границы Ctags · строки 20–23

```
22 Возвращает static_cast<T&&>(t)
```

<a id="sym-1715068"></a>

## boost::optional_detail::forward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_utility.hpp, строка 26 · function

```
T && boost::optional_detail::forward(typename boost::remove_reference<T>::type && t)
```

Границы Ctags · строки 26–30

```
28 Операция — static_assert(!boost::is_lvalue_reference<T>::value, "Can not forward an rvalue as an lvalue.");
29 Возвращает static_cast<T&&>(t)
```

<a id="sym-1715069"></a>

## boost::optional_detail::move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/detail/optional_utility.hpp, строка 33 · function

```
boost::remove_reference<T>::type && boost::optional_detail::move(T && t)
```

Границы Ctags · строки 33–36

```
35 Возвращает static_cast<typename boost::remove_reference<T>::type&&>(t)
```

<a id="sym-1715070"></a>

## boost::optional_detail::declval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 76 · prototype

```
T boost::optional_detail::declval()
```

Реализация для этой записи пока не установлена.

<a id="sym-1715071"></a>

## boost::optional_ns::in_place_init_t::in_place_init_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 105 · function

```
BOOST_CONSTEXPR boost::optional_ns::in_place_init_t::in_place_init_t(init_tag)
```

AST · строки 105–105

```
105 Пустое тело функции.
```

<a id="sym-1715072"></a>

## boost::optional_ns::in_place_init_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 107 · prototype

```
BOOST_INLINE_CONSTEXPR boost::optional_ns::in_place_init_t(in_place_init_t::init_tag ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1715073"></a>

## boost::optional_ns::in_place_init_if_t::in_place_init_if_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 113 · function

```
BOOST_CONSTEXPR boost::optional_ns::in_place_init_if_t::in_place_init_if_t(init_tag)
```

AST · строки 113–113

```
113 Пустое тело функции.
```

<a id="sym-1715074"></a>

## boost::optional_ns::in_place_init_if_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 115 · prototype

```
BOOST_INLINE_CONSTEXPR boost::optional_ns::in_place_init_if_t(in_place_init_if_t::init_tag ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1715075"></a>

## boost::optional_detail::optional_base::optional_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 155 · function

```
boost::optional_detail::optional_base::optional_base()
```

AST · строки 155–157

```
156 Инициализирует — : m_initialized(false)
157 Пустое тело функции.
```

<a id="sym-1715076"></a>

## boost::optional_detail::optional_base::optional_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 161 · function

```
boost::optional_detail::optional_base::optional_base(none_t)
```

AST · строки 161–163

```
162 Инициализирует — : m_initialized(false)
163 Пустое тело функции.
```

<a id="sym-1715077"></a>

## boost::optional_detail::optional_base::optional_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 167 · function

```
boost::optional_detail::optional_base::optional_base(init_value_tag,argument_type val)
```

AST · строки 167–172

```
168 Инициализирует — : m_initialized(false)
171 Вызывает construct(val)
```

<a id="sym-1715078"></a>

## boost::optional_detail::optional_base::optional_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 176 · function

```
boost::optional_detail::optional_base::optional_base(init_value_tag,rval_reference_type val)
```

AST · строки 176–181

```
177 Инициализирует — : m_initialized(false)
180 Вызывает construct( optional_detail::move(val) )
```

<a id="sym-1715079"></a>

## boost::optional_detail::optional_base::optional_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 185 · function

```
boost::optional_detail::optional_base::optional_base(bool cond,argument_type val)
```

AST · строки 185–191

```
186 Инициализирует — : m_initialized(false)
189 Если ( cond )
190   Вызывает construct(val)
```

<a id="sym-1715080"></a>

## boost::optional_detail::optional_base::optional_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 195 · function

```
boost::optional_detail::optional_base::optional_base(bool cond,rval_reference_type val)
```

AST · строки 195–201

```
196 Инициализирует — : m_initialized(false)
199 Если ( cond )
200   Вызывает construct(optional_detail::move(val))
```

<a id="sym-1715081"></a>

## boost::optional_detail::optional_base::optional_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 205 · function

```
boost::optional_detail::optional_base::optional_base(optional_base const & rhs)
```

AST · строки 205–211

```
206 Инициализирует — : m_initialized(false)
209 Если ( rhs.is_initialized() )
210   Вызывает construct(rhs.get_impl())
```

<a id="sym-1715082"></a>

## boost::optional_detail::optional_base::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 216 · function

```
optional_base && rhs boost::optional_detail::optional_base::BOOST_NOEXCEPT_IF(::boost::is_nothrow_move_constructible<T>::value)
```

AST · строки 216–222

```
217 Инициализирует — : m_initialized(false)
220 Если ( rhs.is_initialized() )
221   Вызывает construct( optional_detail::move(rhs.get_impl()) )
```

<a id="sym-1715083"></a>

## boost::optional_detail::optional_base::optional_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 226 · function

```
boost::optional_detail::optional_base::optional_base(Expr && expr,PtrExpr const * tag)
```

AST · строки 226–231

```
227 Инициализирует — : m_initialized(false)
230 Вызывает construct(optional_detail::forward<Expr>(expr),tag)
```

<a id="sym-1715084"></a>

## boost::optional_detail::optional_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 233 · function

```
optional_base & boost::optional_detail::optional_base::operator =(optional_base const & rhs)
```

Границы Ctags · строки 233–237

```
235 Вызывает this->assign(rhs)
236 Возвращает *this
```

<a id="sym-1715085"></a>

## boost::optional_detail::optional_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 239 · function

```
optional_base & boost::optional_detail::optional_base::operator =(optional_base && rhs)
```

Границы Ctags · строки 239–244

```
242 Вызывает this->assign(static_cast<optional_base&&>(rhs))
243 Возвращает *this
```

<a id="sym-1715086"></a>

## boost::optional_detail::optional_base::~optional_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 247 · function

```
boost::optional_detail::optional_base::~optional_base()
```

Передаёт управление destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 247–247

```
247 Вызывает destroy()
```

<a id="sym-1715087"></a>

## boost::optional_detail::optional_base::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 250 · function

```
void boost::optional_detail::optional_base::assign(optional_base const & rhs)
```

AST · строки 250–263

```
252 Если (is_initialized())
254   Если ( rhs.is_initialized() )
255     Вызывает assign_value(rhs.get_impl())
256   Иначе
256     Вызывает destroy()
258 Иначе
260   Если ( rhs.is_initialized() )
261     Вызывает construct(rhs.get_impl())
```

<a id="sym-1715088"></a>

## boost::optional_detail::optional_base::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 266 · function

```
void boost::optional_detail::optional_base::assign(optional_base && rhs)
```

AST · строки 266–279

```
268 Если (is_initialized())
270   Если ( rhs.is_initialized() )
271     Вызывает assign_value( optional_detail::move(rhs.get_impl()) )
272   Иначе
272     Вызывает destroy()
274 Иначе
276   Если ( rhs.is_initialized() )
277     Вызывает construct(optional_detail::move(rhs.get_impl()))
```

<a id="sym-1715089"></a>

## boost::optional_detail::optional_base::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 283 · function

```
void boost::optional_detail::optional_base::assign(optional<U> const & rhs)
```

AST с фрагментами · строки 283–305

```
285 Если (is_initialized())
287   Если ( rhs.is_initialized() )
287     Операция — 
288   Ветка препроцессора — #ifndef BOOST_OPTIONAL_CONFIG_RESTORE_ASSIGNMENT_OF_NONCONVERTIBLE_TYPES
289     Вызывает assign_value( rhs.get() )
290     Ветка препроцессора — #else
291       Вызывает assign_value( static_cast<value_type>(rhs.get()) )
294   Объявляет — else destroy();
296 Иначе
298   Если ( rhs.is_initialized() )
298     Операция — 
299   Ветка препроцессора — #ifndef BOOST_OPTIONAL_CONFIG_RESTORE_ASSIGNMENT_OF_NONCONVERTIBLE_TYPES
300     Вызывает construct(rhs.get())
301     Ветка препроцессора — #else
302       Вызывает construct(static_cast<value_type>(rhs.get()))
```

<a id="sym-1715090"></a>

## boost::optional_detail::optional_base::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 309 · function

```
void boost::optional_detail::optional_base::assign(optional<U> && rhs)
```

AST с фрагментами · строки 309–323

```
311 Операция — typedef BOOST_DEDUCED_TYPENAME optional<U>::rval_reference_type ref_type;
312 Если (is_initialized())
314   Если ( rhs.is_initialized() )
315     Вызывает assign_value( static_cast<ref_type>(rhs.get()) )
316   Иначе
316     Вызывает destroy()
318 Иначе
320   Если ( rhs.is_initialized() )
321     Вызывает construct(static_cast<ref_type>(rhs.get()))
```

<a id="sym-1715091"></a>

## boost::optional_detail::optional_base::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 326 · function

```
void boost::optional_detail::optional_base::assign(argument_type val)
```

AST · строки 326–331

```
328 Если (is_initialized())
329   Вызывает assign_value(val)
330 Иначе
330   Вызывает construct(val)
```

<a id="sym-1715092"></a>

## boost::optional_detail::optional_base::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 334 · function

```
void boost::optional_detail::optional_base::assign(rval_reference_type val)
```

AST · строки 334–339

```
336 Если (is_initialized())
337   Вызывает assign_value( optional_detail::move(val) )
338 Иначе
338   Вызывает construct( optional_detail::move(val) )
```

<a id="sym-1715093"></a>

## boost::optional_detail::optional_base::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 343 · function

```
void boost::optional_detail::optional_base::assign(none_t)
```

Передаёт управление destroy без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 343–343

```
343 Вызывает destroy()
```

<a id="sym-1715094"></a>

## boost::optional_detail::optional_base::assign_expr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 348 · function

```
void boost::optional_detail::optional_base::assign_expr(Expr && expr,ExprPtr const * tag)
```

AST · строки 348–353

```
350 Если (is_initialized())
351   Вызывает assign_expr_to_initialized(optional_detail::forward<Expr>(expr),tag)
352 Иначе
352   Вызывает construct(optional_detail::forward<Expr>(expr),tag)
```

<a id="sym-1715095"></a>

## boost::optional_detail::optional_base::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 361 · function

```
void boost::optional_detail::optional_base::reset()
```

Передаёт управление destroy без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 361–361

```
361 Вызывает destroy()
```

<a id="sym-1715096"></a>

## boost::optional_detail::optional_base::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 364 · function

```
void boost::optional_detail::optional_base::reset(argument_type val)
```

Передаёт управление assign с аргументами val. Сам вызов записан как отдельная инструкция.

AST · строки 364–364

```
364 Вызывает assign(val)
```

<a id="sym-1715097"></a>

## boost::optional_detail::optional_base::get_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 369 · function

```
pointer_const_type boost::optional_detail::optional_base::get_ptr() const
```

AST · строки 369–369

```
369 Возвращает m_initialized ? get_ptr_impl() : 0
```

<a id="sym-1715098"></a>

## boost::optional_detail::optional_base::get_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 370 · function

```
pointer_type boost::optional_detail::optional_base::get_ptr()
```

AST · строки 370–370

```
370 Возвращает m_initialized ? get_ptr_impl() : 0
```

<a id="sym-1715099"></a>

## boost::optional_detail::optional_base::is_initialized

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 372 · function

```
bool boost::optional_detail::optional_base::is_initialized() const
```

AST · строки 372–372

```
372 Возвращает m_initialized
```

<a id="sym-1715100"></a>

## boost::optional_detail::optional_base::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 376 · function

```
void boost::optional_detail::optional_base::construct(argument_type val)
```

AST · строки 376–380

```
378 Операция — ::new (m_storage.address()) unqualified_value_type(val)
379 Записывает в m_initialized значение true
```

<a id="sym-1715101"></a>

## boost::optional_detail::optional_base::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 382 · function

```
void boost::optional_detail::optional_base::construct(rval_reference_type val)
```

AST · строки 382–386

```
384 Операция — ::new (m_storage.address()) unqualified_value_type( optional_detail::move(val) )
385 Записывает в m_initialized значение true
```

<a id="sym-1715102"></a>

## boost::optional_detail::optional_base::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 392 · function

```
void boost::optional_detail::optional_base::construct(in_place_init_t,Args &&...args)
```

AST · строки 392–396

```
394 Операция — ::new (m_storage.address()) unqualified_value_type( optional_detail::forward<Args>(args)... )
395 Записывает в m_initialized значение true
```

<a id="sym-1715103"></a>

## boost::optional_detail::optional_base::emplace_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 399 · function

```
void boost::optional_detail::optional_base::emplace_assign(Args &&...args)
```

AST · строки 399–403

```
401 Вызывает destroy()
402 Вызывает construct(in_place_init, optional_detail::forward<Args>(args)...)
```

<a id="sym-1715104"></a>

## boost::optional_detail::optional_base::optional_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 406 · function

```
boost::optional_detail::optional_base::optional_base(in_place_init_t,Args &&...args)
```

AST · строки 406–411

```
407 Инициализирует — : m_initialized(false)
410 Вызывает construct(in_place_init, optional_detail::forward<Args>(args)...)
```

<a id="sym-1715105"></a>

## boost::optional_detail::optional_base::optional_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 414 · function

```
boost::optional_detail::optional_base::optional_base(in_place_init_if_t,bool cond,Args &&...args)
```

AST · строки 414–420

```
415 Инициализирует — : m_initialized(false)
418 Если ( cond )
419   Вызывает construct(in_place_init, optional_detail::forward<Args>(args)...)
```

<a id="sym-1715106"></a>

## boost::optional_detail::optional_base::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 426 · function

```
void boost::optional_detail::optional_base::construct(Expr && factory,in_place_factory_base const *)
```

AST · строки 426–430

```
428 Вызывает boost_optional_detail::construct<value_type>(factory, m_storage.address())
429 Записывает в m_initialized значение true
```

<a id="sym-1715107"></a>

## boost::optional_detail::optional_base::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 434 · function

```
void boost::optional_detail::optional_base::construct(Expr && factory,typed_in_place_factory_base const *)
```

AST · строки 434–438

```
436 Вызывает factory.apply(m_storage.address())
437 Записывает в m_initialized значение true
```

<a id="sym-1715108"></a>

## boost::optional_detail::optional_base::assign_expr_to_initialized

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 441 · function

```
void boost::optional_detail::optional_base::assign_expr_to_initialized(Expr && factory,in_place_factory_base const * tag)
```

AST · строки 441–445

```
443 Вызывает destroy()
444 Вызывает construct(factory,tag)
```

<a id="sym-1715109"></a>

## boost::optional_detail::optional_base::assign_expr_to_initialized

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 449 · function

```
void boost::optional_detail::optional_base::assign_expr_to_initialized(Expr && factory,typed_in_place_factory_base const * tag)
```

AST · строки 449–453

```
451 Вызывает destroy()
452 Вызывает construct(factory,tag)
```

<a id="sym-1715110"></a>

## boost::optional_detail::optional_base::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 462 · function

```
void boost::optional_detail::optional_base::construct(Expr && expr,void const *)
```

AST · строки 462–466

```
464 Операция — new (m_storage.address()) unqualified_value_type(optional_detail::forward<Expr>(expr))
465 Записывает в m_initialized значение true
```

<a id="sym-1715111"></a>

## boost::optional_detail::optional_base::assign_expr_to_initialized

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 473 · function

```
void boost::optional_detail::optional_base::assign_expr_to_initialized(Expr && expr,void const *)
```

AST · строки 473–476

```
475 Вызывает assign_value( optional_detail::forward<Expr>(expr) )
```

<a id="sym-1715112"></a>

## boost::optional_detail::optional_base::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 494 · function

```
void boost::optional_detail::optional_base::construct(Expr && expr,optional_tag const *)
```

AST · строки 494–503

```
496 Если ( expr.is_initialized() )
500   Операция — new (m_storage.address()) unqualified_value_type(optional_detail::move(expr.get()))
501   Записывает в m_initialized значение true
```

<a id="sym-1715113"></a>

## boost::optional_detail::optional_base::assign_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 506 · function

```
void boost::optional_detail::optional_base::assign_value(argument_type val)
```

AST · строки 506–506

```
506 Записывает в get_impl() значение val
```

<a id="sym-1715114"></a>

## boost::optional_detail::optional_base::assign_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 507 · function

```
void boost::optional_detail::optional_base::assign_value(rval_reference_type val)
```

AST · строки 507–507

```
507 Записывает в get_impl() значение static_cast<rval_reference_type>(val)
```

<a id="sym-1715115"></a>

## boost::optional_detail::optional_base::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 509 · function

```
void boost::optional_detail::optional_base::destroy()
```

AST · строки 509–513

```
511 Если ( m_initialized )
512   Вызывает destroy_impl()
```

<a id="sym-1715116"></a>

## boost::optional_detail::optional_base::get_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 515 · function

```
reference_const_type boost::optional_detail::optional_base::get_impl() const
```

Возвращает результат m_storage.ref без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 515–515

```
515 Возвращает m_storage.ref()
```

<a id="sym-1715117"></a>

## boost::optional_detail::optional_base::get_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 516 · function

```
reference_type boost::optional_detail::optional_base::get_impl()
```

Возвращает результат m_storage.ref без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 516–516

```
516 Возвращает m_storage.ref()
```

<a id="sym-1715118"></a>

## boost::optional_detail::optional_base::get_ptr_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 518 · function

```
pointer_const_type boost::optional_detail::optional_base::get_ptr_impl() const
```

Возвращает результат m_storage.ptr_ref без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 518–518

```
518 Возвращает m_storage.ptr_ref()
```

<a id="sym-1715119"></a>

## boost::optional_detail::optional_base::get_ptr_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 519 · function

```
pointer_type boost::optional_detail::optional_base::get_ptr_impl()
```

Возвращает результат m_storage.ptr_ref без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 519–519

```
519 Возвращает m_storage.ptr_ref()
```

<a id="sym-1715120"></a>

## boost::optional_detail::optional_base::destroy_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 524 · function

```
void boost::optional_detail::optional_base::destroy_impl()
```

AST · строки 524–524

```
524 Вызывает m_storage.ptr_ref()->~T()
524 Записывает в m_initialized значение false
```

<a id="sym-1715121"></a>

## boost::optional::optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 666 · function

```
boost::optional::optional()
```

Границы Ctags · строки 666–666

```
666 Пустое тело функции.
```

<a id="sym-1715122"></a>

## boost::optional::optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 670 · function

```
boost::optional::optional(none_t none_)
```

AST · строки 670–670

```
670 Инициализирует — : base(none_)
670 Пустое тело функции.
```

<a id="sym-1715123"></a>

## boost::optional::optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 674 · function

```
boost::optional::optional(argument_type val)
```

AST · строки 674–674

```
674 Инициализирует — : base(optional_detail::init_value_tag(), val)
674 Пустое тело функции.
```

<a id="sym-1715124"></a>

## boost::optional::optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 678 · function

```
boost::optional::optional(rval_reference_type val)
```

AST · строки 678–679

```
678 Инициализирует — : base(optional_detail::init_value_tag(), optional_detail::forward<T>(val))
679 Пустое тело функции.
```

<a id="sym-1715125"></a>

## boost::optional::optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 683 · function

```
boost::optional::optional(bool cond,argument_type val)
```

AST · строки 683–683

```
683 Инициализирует — : base(cond,val)
683 Пустое тело функции.
```

<a id="sym-1715126"></a>

## boost::optional::optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 687 · function

```
boost::optional::optional(bool cond,rval_reference_type val)
```

AST · строки 687–688

```
687 Инициализирует — : base( cond, optional_detail::forward<T>(val) )
688 Пустое тело функции.
```

<a id="sym-1715127"></a>

## boost::optional::optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 696 · function

```
boost::optional::optional(optional<U> const & rhs,BOOST_DEDUCED_TYPENAME boost::enable_if<optional_detail::is_optional_constructible<T,U const &>,bool>::type=true)
```

AST · строки 696–706

```
701 Инициализирует — : base()
704 Если ( rhs.is_initialized() )
705   Вызывает this->construct(rhs.get())
```

<a id="sym-1715128"></a>

## boost::optional::optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 712 · function

```
boost::optional::optional(optional<U> && rhs,BOOST_DEDUCED_TYPENAME boost::enable_if<optional_detail::is_optional_constructible<T,U>,bool>::type=true)
```

AST · строки 712–722

```
717 Инициализирует — : base()
720 Если ( rhs.is_initialized() )
721   Вызывает this->construct( optional_detail::move(rhs.get()) )
```

<a id="sym-1715129"></a>

## boost::optional::optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 737 · function

```
boost::optional::optional(Expr && expr,BOOST_DEDUCED_TYPENAME boost::enable_if<optional_detail::is_optional_val_init_candidate<T,Expr>,bool>::type=true)
```

AST · строки 737–741

```
740 Инициализирует — : base(optional_detail::forward<Expr>(expr),boost::addressof(expr))
741 Пустое тело функции.
```

<a id="sym-1715130"></a>

## boost::optional::optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 748 · prototype

```
boost::optional::optional(optional const &)
```

[Разбор связанной реализации](symbols-1716.md#sym-1715131)

<a id="sym-1715131"></a>

## boost::optional::optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 750 · function

```
boost::optional::optional(optional const & rhs)
```

AST · строки 750–750

```
750 Инициализирует — : base( static_cast<base const&>(rhs) )
750 Пустое тело функции.
```

<a id="sym-1715132"></a>

## boost::optional::optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 756 · prototype

```
boost::optional::optional(optional &&)
```

Явное объявление · строки 756–756

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715133"></a>

## boost::optional::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 759 · function

```
optional && rhs boost::optional::BOOST_NOEXCEPT_IF(::boost::is_nothrow_move_constructible<T>::value)
```

AST · строки 759–761

```
760 Инициализирует — : base( optional_detail::move(rhs) )
761 Пустое тело функции.
```

<a id="sym-1715134"></a>

## boost::optional::~optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 767 · function

```
boost::optional::~optional()
```

AST · строки 767–767

```
767 Пустое тело функции.
```

<a id="sym-1715135"></a>

## boost::optional::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 777 · function

```
BOOST_DEDUCED_TYPENAME boost::enable_if<optional_detail::is_optional_val_assign_candidate<T,Expr>,optional &>::type boost::optional::operator =(Expr && expr)
```

AST · строки 777–781

```
779 Вызывает this->assign_expr(optional_detail::forward<Expr>(expr),boost::addressof(expr))
780 Возвращает *this
```

<a id="sym-1715136"></a>

## boost::optional::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 789 · function

```
optional & boost::optional::operator =(optional<U> const & rhs)
```

Границы Ctags · строки 789–793

```
791 Вызывает this->assign(rhs)
792 Возвращает *this
```

<a id="sym-1715137"></a>

## boost::optional::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 799 · function

```
optional & boost::optional::operator =(optional<U> && rhs)
```

Границы Ctags · строки 799–803

```
801 Вызывает this->assign(optional_detail::move(rhs))
802 Возвращает *this
```

<a id="sym-1715138"></a>

## boost::optional::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 809 · prototype

```
optional & boost::optional::operator =(optional const & rhs)
```

[Разбор связанной реализации](symbols-1716.md#sym-1715139)

<a id="sym-1715139"></a>

## boost::optional::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 811 · function

```
optional & boost::optional::operator =(optional const & rhs)
```

Границы Ctags · строки 811–815

```
813 Вызывает this->assign( static_cast<base const&>(rhs) )
814 Возвращает *this
```

<a id="sym-1715140"></a>

## boost::optional::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 820 · prototype

```
optional & boost::optional::operator =(optional &&)
```

[Разбор связанной реализации](symbols-1716.md#sym-1715141)

<a id="sym-1715141"></a>

## boost::optional::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 822 · function

```
optional & boost::optional::operator =(optional && rhs)
```

Границы Ctags · строки 822–827

```
825 Вызывает this->assign( static_cast<base &&>(rhs) )
826 Возвращает *this
```

<a id="sym-1715142"></a>

## boost::optional::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 835 · function

```
BOOST_DEDUCED_TYPENAME boost::enable_if<boost::is_same<T,BOOST_DEDUCED_TYPENAME boost::decay<T_>::type>,optional &>::type boost::optional::operator =(T_ && val)
```

AST · строки 835–839

```
837 Вызывает this->assign( optional_detail::forward<T_>(val) )
838 Возвращает *this
```

<a id="sym-1715143"></a>

## boost::optional::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 845 · function

```
optional & boost::optional::operator =(argument_type val)
```

Границы Ctags · строки 845–849

```
847 Вызывает this->assign( val )
848 Возвращает *this
```

<a id="sym-1715144"></a>

## boost::optional::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 852 · function

```
optional & boost::optional::operator =(rval_reference_type val)
```

Границы Ctags · строки 852–856

```
854 Вызывает this->assign( optional_detail::move(val) )
855 Возвращает *this
```

<a id="sym-1715145"></a>

## boost::optional::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 863 · function

```
optional & boost::optional::operator =(none_t none_)
```

Границы Ctags · строки 863–867

```
865 Вызывает this->assign( none_ )
866 Возвращает *this
```

<a id="sym-1715146"></a>

## boost::optional::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 872 · function

```
void boost::optional::emplace(Args &&...args)
```

AST · строки 872–875

```
874 Вызывает this->emplace_assign( optional_detail::forward<Args>(args)... )
```

<a id="sym-1715147"></a>

## boost::optional::optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 878 · function

```
boost::optional::optional(in_place_init_t,Args &&...args)
```

AST · строки 878–880

```
879 Инициализирует — : base( in_place_init, optional_detail::forward<Args>(args)... )
880 Пустое тело функции.
```

<a id="sym-1715148"></a>

## boost::optional::optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 883 · function

```
boost::optional::optional(in_place_init_if_t,bool cond,Args &&...args)
```

AST · строки 883–885

```
884 Инициализирует — : base( in_place_init_if, cond, optional_detail::forward<Args>(args)... )
885 Пустое тело функции.
```

<a id="sym-1715149"></a>

## boost::optional::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 887 · function

```
void boost::optional::swap(optional & arg)
```

Передаёт управление boost::core::invoke_swap с аргументами *this, arg. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 887–892

```
891 Вызывает boost::core::invoke_swap(*this, arg)
```

<a id="sym-1715150"></a>

## boost::optional::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 898 · function

```
reference_const_type boost::optional::get() const
```

AST · строки 898–898

```
898 Вызывает BOOST_ASSERT(this->is_initialized())
898 Возвращает this->get_impl()
```

<a id="sym-1715151"></a>

## boost::optional::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 899 · function

```
reference_type boost::optional::get()
```

AST · строки 899–899

```
899 Вызывает BOOST_ASSERT(this->is_initialized())
899 Возвращает this->get_impl()
```

<a id="sym-1715152"></a>

## boost::optional::get_value_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 902 · function

```
reference_const_type boost::optional::get_value_or(reference_const_type v) const
```

AST · строки 902–902

```
902 Возвращает this->is_initialized() ? get() : v
```

<a id="sym-1715153"></a>

## boost::optional::get_value_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 903 · function

```
reference_type boost::optional::get_value_or(reference_type v)
```

AST · строки 903–903

```
903 Возвращает this->is_initialized() ? get() : v
```

<a id="sym-1715154"></a>

## boost::optional::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 908 · function

```
pointer_const_type boost::optional::operator ->() const
```

AST · строки 908–908

```
908 Вызывает BOOST_ASSERT(this->is_initialized())
908 Возвращает this->get_ptr_impl()
```

<a id="sym-1715155"></a>

## boost::optional::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 909 · function

```
pointer_type boost::optional::operator ->()
```

AST · строки 909–909

```
909 Вызывает BOOST_ASSERT(this->is_initialized())
909 Возвращает this->get_ptr_impl()
```

<a id="sym-1715156"></a>

## boost::optional::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 914 · function

```
reference_const_type boost::optional::operator *()
```

Возвращает результат this->get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 914–914

```
914 Возвращает this->get()
```

<a id="sym-1715157"></a>

## boost::optional::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 915 · function

```
reference_type boost::optional::operator *()
```

Возвращает результат this->get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 915–915

```
915 Возвращает this->get()
```

<a id="sym-1715158"></a>

## boost::optional::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 918 · function

```
reference_type_of_temporary_wrapper boost::optional::operator *()
```

AST · строки 918–918

```
918 Возвращает optional_detail::move(this->get())
```

<a id="sym-1715159"></a>

## boost::optional::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 921 · function

```
reference_const_type boost::optional::value()
```

Границы Ctags · строки 921–927

```
923 Если (this->is_initialized())
924   Возвращает this->get()
925 Иначе
926   Вызывает throw_exception(bad_optional_access())
```

<a id="sym-1715160"></a>

## boost::optional::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 929 · function

```
reference_type boost::optional::value()
```

Границы Ctags · строки 929–935

```
931 Если (this->is_initialized())
932   Возвращает this->get()
933 Иначе
934   Вызывает throw_exception(bad_optional_access())
```

<a id="sym-1715161"></a>

## boost::optional::value_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 938 · function

```
value_type boost::optional::value_or(U && v)
```

Границы Ctags · строки 938–944

```
940 Если (this->is_initialized())
941   Возвращает get()
942 Иначе
943   Возвращает optional_detail::forward<U>(v)
```

<a id="sym-1715162"></a>

## boost::optional::value_or_eval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 947 · function

```
value_type boost::optional::value_or_eval(F f)
```

Границы Ctags · строки 947–953

```
949 Если (this->is_initialized())
950   Возвращает get()
951 Иначе
952   Возвращает f()
```

<a id="sym-1715163"></a>

## boost::optional::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 956 · function

```
reference_type_of_temporary_wrapper boost::optional::value()
```

AST · строки 956–962

```
958 Если (this->is_initialized())
959   Возвращает optional_detail::move(this->get())
960 Иначе
961   Вызывает throw_exception(bad_optional_access())
```

<a id="sym-1715164"></a>

## boost::optional::value_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 965 · function

```
value_type boost::optional::value_or(U && v)
```

AST · строки 965–971

```
967 Если (this->is_initialized())
968   Возвращает optional_detail::move(get())
969 Иначе
970   Возвращает optional_detail::forward<U>(v)
```

<a id="sym-1715165"></a>

## boost::optional::value_or_eval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 974 · function

```
value_type boost::optional::value_or_eval(F f)
```

AST · строки 974–980

```
976 Если (this->is_initialized())
977   Возвращает optional_detail::move(get())
978 Иначе
979   Возвращает f()
```

<a id="sym-1715166"></a>

## boost::optional::map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 986 · function

```
optional<typename optional_detail::result_of<F,reference_type>::type> boost::optional::map(F f)
```

Границы Ctags · строки 986–992

```
988 Если (this->has_value())
989   Возвращает f(get())
990 Иначе
991   Возвращает none
```

<a id="sym-1715167"></a>

## boost::optional::map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 995 · function

```
optional<typename optional_detail::result_of<F,reference_const_type>::type> boost::optional::map(F f)
```

Границы Ctags · строки 995–1001

```
997 Если (this->has_value())
998   Возвращает f(get())
999 Иначе
1000   Возвращает none
```

<a id="sym-1715168"></a>

## boost::optional::map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 1005 · function

```
optional<typename optional_detail::result_of<F,reference_type_of_temporary_wrapper>::type> boost::optional::map(F f)
```

AST · строки 1005–1011

```
1007 Если (this->has_value())
1008   Возвращает f(optional_detail::move(this->get()))
1009 Иначе
1010   Возвращает none
```

<a id="sym-1715169"></a>

## boost::optional::flat_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 1016 · function

```
optional<typename optional_detail::result_value_type<F,reference_type>::type> boost::optional::flat_map(F f)
```

AST · строки 1016–1022

```
1018 Если (this->has_value())
1019   Возвращает f(get())
1020 Иначе
1021   Возвращает none
```

<a id="sym-1715170"></a>

## boost::optional::flat_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 1026 · function

```
optional<typename optional_detail::result_value_type<F,reference_const_type>::type> boost::optional::flat_map(F f)
```

AST · строки 1026–1032

```
1028 Если (this->has_value())
1029   Возвращает f(get())
1030 Иначе
1031   Возвращает none
```

<a id="sym-1715171"></a>

## boost::optional::flat_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 1037 · function

```
optional<typename optional_detail::result_value_type<F,reference_type_of_temporary_wrapper>::type> boost::optional::flat_map(F f)
```

AST · строки 1037–1043

```
1039 Если (this->has_value())
1040   Возвращает f(optional_detail::move(get()))
1041 Иначе
1042   Возвращает none
```

<a id="sym-1715172"></a>

## boost::optional::has_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 1046 · function

```
bool boost::optional::has_value() const
```

Возвращает результат this->is_initialized без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1046–1046

```
1046 Возвращает this->is_initialized()
```

<a id="sym-1715173"></a>

## boost::optional::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 1048 · function

```
boost::optional::operator bool() const
```

Возвращает результат this->has_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1048–1048

```
1048 Возвращает this->has_value()
```

<a id="sym-1715174"></a>

## boost::make_optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 1069 · function

```
optional<BOOST_DEDUCED_TYPENAME boost::decay<T>::type> boost::make_optional(T && v)
```

AST с фрагментами · строки 1069–1072

```
1071 Возвращает optional<BOOST_DEDUCED_TYPENAME boost::decay<T>::type>(optional_detail::forward<T>(v))
```

<a id="sym-1715175"></a>

## boost::make_optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 1077 · function

```
optional<BOOST_DEDUCED_TYPENAME boost::decay<T>::type> boost::make_optional(bool cond,T && v)
```

AST с фрагментами · строки 1077–1080

```
1079 Возвращает optional<BOOST_DEDUCED_TYPENAME boost::decay<T>::type>(cond,optional_detail::forward<T>(v))
```

<a id="sym-1715176"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 1088 · function

```
BOOST_DEDUCED_TYPENAME optional<T>::reference_const_type boost::get(optional<T> const & opt)
```

Возвращает результат opt.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1088–1091

```
1090 Возвращает opt.get()
```

<a id="sym-1715177"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 1096 · function

```
BOOST_DEDUCED_TYPENAME optional<T>::reference_type boost::get(optional<T> & opt)
```

Возвращает результат opt.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1096–1099

```
1098 Возвращает opt.get()
```

<a id="sym-1715178"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 1106 · function

```
BOOST_DEDUCED_TYPENAME optional<T>::pointer_const_type boost::get(optional<T> const * opt)
```

Возвращает результат opt->get_ptr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1106–1109

```
1108 Возвращает opt->get_ptr()
```

<a id="sym-1715179"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 1114 · function

```
BOOST_DEDUCED_TYPENAME optional<T>::pointer_type boost::get(optional<T> * opt)
```

Возвращает результат opt->get_ptr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1114–1117

```
1116 Возвращает opt->get_ptr()
```

<a id="sym-1715180"></a>

## boost::get_optional_value_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 1124 · function

```
BOOST_DEDUCED_TYPENAME optional<T>::reference_const_type boost::get_optional_value_or(optional<T> const & opt,BOOST_DEDUCED_TYPENAME optional<T>::reference_const_type v)
```

Возвращает результат opt.get_value_or с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1124–1127

```
1126 Возвращает opt.get_value_or(v)
```

<a id="sym-1715181"></a>

## boost::get_optional_value_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 1132 · function

```
BOOST_DEDUCED_TYPENAME optional<T>::reference_type boost::get_optional_value_or(optional<T> & opt,BOOST_DEDUCED_TYPENAME optional<T>::reference_type v)
```

Возвращает результат opt.get_value_or с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1132–1135

```
1134 Возвращает opt.get_value_or(v)
```

<a id="sym-1715182"></a>

## boost::get_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 1142 · function

```
BOOST_DEDUCED_TYPENAME optional<T>::pointer_const_type boost::get_pointer(optional<T> const & opt)
```

Возвращает результат opt.get_ptr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1142–1145

```
1144 Возвращает opt.get_ptr()
```

<a id="sym-1715183"></a>

## boost::get_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 1150 · function

```
BOOST_DEDUCED_TYPENAME optional<T>::pointer_type boost::get_pointer(optional<T> & opt)
```

Возвращает результат opt.get_ptr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1150–1153

```
1152 Возвращает opt.get_ptr()
```

<a id="sym-1715184"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional.hpp, строка 1163 · function

```
std::basic_ostream<CharType,CharTrait> & boost::operator <<(std::basic_ostream<CharType,CharTrait> & os,optional_detail::optional_tag const &)
```

AST · строки 1163–1167

```
1165 Операция — static_assert(sizeof(CharType) == 0, "If you want to output boost::optional, include header <boost/optional/optional_io.hpp>");
1166 Возвращает os
```

<a id="sym-1715185"></a>

## boost::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional_fwd.hpp, строка 26 · prototype

```
void boost::swap(optional<T> &,optional<T> &)
```

[Разбор связанной реализации](symbols-1716.md#sym-1715031)

Комментарий исходника

```
This forward is needed to refer to namespace scope swap from the member swap
```

<a id="sym-1715186"></a>

## boost::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional_fwd.hpp, строка 34 · prototype

```
void boost::swap(optional<T &> &,optional<T &> &)
```

[Разбор связанной реализации](symbols-1715.md#sym-1714998)

<a id="sym-1715187"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional_io.hpp, строка 29 · function

```
std::basic_ostream<CharType,CharTrait> & boost::operator <<(std::basic_ostream<CharType,CharTrait> & out,none_t)
```

AST · строки 29–37

```
31 Если (out.good())
33   Операция — out << "--"
36 Возвращает out
```

<a id="sym-1715188"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional_io.hpp, строка 42 · function

```
std::basic_ostream<CharType,CharTrait> & boost::operator <<(std::basic_ostream<CharType,CharTrait> & out,optional<T> const & v)
```

AST · строки 42–52

```
44 Если (out.good())
46   Если (!v)
47     Операция — out << "--"
48   Иначе
48     Операция — out << ' ' << *v
51 Возвращает out
```

<a id="sym-1715189"></a>

## boost::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/optional/optional_io.hpp, строка 57 · function

```
std::basic_istream<CharType,CharTrait> & boost::operator >>(std::basic_istream<CharType,CharTrait> & in,optional<T> & v)
```

AST · строки 57–86

```
59 Если (in.good())
61   Объявляет — int d = in.get();
62   Если (d == ' ')
64     Объявляет — T x;
65     Операция — in >> x
66     Записывает в v значение optional_detail::move(x)
68   Иначе
70     Если (d == '-')
72       Записывает в d значение in.get()
74       Если (d == '-')
76         Записывает в v значение none
77         Возвращает in
81     Вызывает in.setstate( std::ios::failbit )
85 Возвращает in
```

<a id="sym-1715190"></a>

## bad_result_access::bad_result_access

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/bad_access.hpp, строка 46 · function

```
bad_result_access::bad_result_access(const char * what)
```

AST · строки 46–49

```
47 Инициализирует — : std::logic_error(what)
48 Пустое тело функции.
```

<a id="sym-1715191"></a>

## bad_result_access_with::bad_result_access_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/bad_access.hpp, строка 60 · function

```
bad_result_access_with::bad_result_access_with(S v)
```

AST · строки 60–64

```
61 Инициализирует — : bad_result_access("no value") , _error(std::move(v))
63 Пустое тело функции.
```

<a id="sym-1715192"></a>

## bad_result_access_with::error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/bad_access.hpp, строка 68 · function

```
const S & bad_result_access_with::error() const
```

Границы Ctags · строки 68–68

```
68 Возвращает _error
```

<a id="sym-1715193"></a>

## bad_result_access_with::error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/bad_access.hpp, строка 72 · function

```
S & bad_result_access_with::error()
```

Границы Ctags · строки 72–72

```
72 Возвращает _error
```

<a id="sym-1715194"></a>

## bad_result_access_with::error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/bad_access.hpp, строка 76 · function

```
const S && bad_result_access_with::error() const
```

Границы Ctags · строки 76–76

```
76 Возвращает _error
```

<a id="sym-1715195"></a>

## bad_result_access_with::error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/bad_access.hpp, строка 80 · function

```
S && bad_result_access_with::error()
```

Границы Ctags · строки 80–80

```
80 Возвращает _error
```

<a id="sym-1715196"></a>

## bad_outcome_access::bad_outcome_access

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/bad_access.hpp, строка 89 · function

```
bad_outcome_access::bad_outcome_access(const char * what)
```

AST · строки 89–92

```
90 Инициализирует — : std::logic_error(what)
91 Пустое тело функции.
```

<a id="sym-1715197"></a>

## detail::extract_exception_from_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_outcome.hpp, строка 158 · function

```
const V & detail::extract_exception_from_failure(const failure_type<U,V> & v)
```

Возвращает результат v.exception без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 158–161

```
160 Возвращает v.exception()
```

<a id="sym-1715198"></a>

## detail::extract_exception_from_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_outcome.hpp, строка 162 · function

```
V && detail::extract_exception_from_failure(failure_type<U,V> && v)
```

Границы Ctags · строки 162–165

```
164 Возвращает static_cast<failure_type<U, V> &&>(v).exception()
```

<a id="sym-1715199"></a>

## detail::extract_exception_from_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_outcome.hpp, строка 166 · function

```
const U & detail::extract_exception_from_failure(const failure_type<U,void> & v)
```

Возвращает результат v.error без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 166–169

```
168 Возвращает v.error()
```

<a id="sym-1715200"></a>

## detail::extract_exception_from_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_outcome.hpp, строка 170 · function

```
U && detail::extract_exception_from_failure(failure_type<U,void> && v)
```

Границы Ctags · строки 170–173

```
172 Возвращает static_cast<failure_type<U, void> &&>(v).error()
```

<a id="sym-1715201"></a>

## hooks::override_outcome_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_outcome.hpp, строка 243 · prototype

```
void hooks::override_outcome_exception(basic_outcome<R,S,P,NoValuePolicy> * o,U && v)
```

[Разбор связанной реализации](symbols-1716.md#sym-1715241)

Комментарий исходника

```
! AWAITING HUGO JSON CONVERSION TOOL
SIGNATURE NOT RECOGNISED
```

<a id="sym-1715202"></a>

## basic_outcome::BOOST_OUTCOME_TEMPLATE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_outcome.hpp, строка 440 · prototype

```
basic_outcome::BOOST_OUTCOME_TEMPLATE(class Arg,class...Args)
```

[Одноимённые определения макроса](macros.md#macro-117)

Комментарий исходника

```
! AWAITING HUGO JSON CONVERSION TOOL
SIGNATURE NOT RECOGNISED
```

<a id="sym-1715203"></a>

## basic_outcome::BOOST_OUTCOME_TREQUIRES

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_outcome.hpp, строка 448 · prototype

```
class:T basic_outcome::BOOST_OUTCOME_TREQUIRES(BOOST_OUTCOME_TPRED ((predicate::constructors_enabled &&!predicate::implicit_constructors_enabled && (detail::is_implicitly_constructible<value_type,T>||detail::is_implicitly_constructible<error_type,T>||detail::is_implicitly_constructible<exception_type,T>))))
```

[Одноимённые определения макроса](macros.md#macro-118)

<a id="sym-1715204"></a>

## basic_outcome::BOOST_OUTCOME_TREQUIRES

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_outcome.hpp, строка 458 · function

```
class:T basic_outcome::BOOST_OUTCOME_TREQUIRES(BOOST_OUTCOME_TPRED (predicate::template enable_value_converting_constructor<T>))
```

Границы Ctags · строки 458–465

```
464 Вызывает no_value_policy_type::on_outcome_construction(this, static_cast<T &&>(t))
```

<a id="sym-1715205"></a>

## basic_outcome::BOOST_OUTCOME_TREQUIRES

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_outcome.hpp, строка 470 · function

```
class:T basic_outcome::BOOST_OUTCOME_TREQUIRES(BOOST_OUTCOME_TPRED (predicate::template enable_error_converting_constructor<T>))
```

Границы Ctags · строки 470–477

```
476 Вызывает no_value_policy_type::on_outcome_construction(this, static_cast<T &&>(t))
```

<a id="sym-1715206"></a>

## basic_outcome::BOOST_OUTCOME_TREQUIRES

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_outcome.hpp, строка 482 · function

```
class:ErrorCondEnum basic_outcome::BOOST_OUTCOME_TREQUIRES(BOOST_OUTCOME_TEXPR (error_type (make_error_code (ErrorCondEnum ()))),BOOST_OUTCOME_TPRED (predicate::template enable_error_condition_converting_constructor<ErrorCondEnum>))
```

Границы Ctags · строки 482–489

```
488 Вызывает no_value_policy_type::on_outcome_construction(this, static_cast<ErrorCondEnum &&>(t))
```

<a id="sym-1715207"></a>

## basic_outcome::BOOST_OUTCOME_TREQUIRES

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_outcome.hpp, строка 494 · function

```
class:T basic_outcome::BOOST_OUTCOME_TREQUIRES(BOOST_OUTCOME_TPRED (predicate::template enable_exception_converting_constructor<T>))
```

Границы Ctags · строки 494–502

```
500 Вызывает this->_state._status.set_have_exception(true)
501 Вызывает no_value_policy_type::on_outcome_construction(this, static_cast<T &&>(t))
```

<a id="sym-1715208"></a>

## basic_outcome::BOOST_OUTCOME_TEMPLATE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_outcome.hpp, строка 506 · function

```
basic_outcome::BOOST_OUTCOME_TEMPLATE(class T,class U)
```

Границы Ctags · строки 506–515

```
513 Вызывает this->_state._status.set_have_exception(true)
514 Вызывает no_value_policy_type::on_outcome_construction(this, static_cast<T &&>(a), static_cast<U &&>(b))
```

<a id="sym-1715209"></a>

## basic_outcome::basic_outcome

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_outcome.hpp, строка 524 · function

```
basic_outcome::basic_outcome(T && o,explicit_valueorerror_converting_constructor_tag=explicit_valueorerror_converting_constructor_tag ())
```

AST · строки 524–528

```
526 Инициализирует — : basic_outcome{convert::value_or_error<basic_outcome, std::decay_t<T>>{}(static_cast<T &&>(o))}
527 Пустое тело функции.
```

<a id="sym-1715210"></a>

## basic_outcome::BOOST_OUTCOME_TEMPLATE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_outcome.hpp, строка 532 · function

```
basic_outcome::BOOST_OUTCOME_TEMPLATE(class T,class U,class V,class W)
```

Передаёт управление no_value_policy_type::on_outcome_copy_construction с аргументами this, o. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 532–543

```
542 Вызывает no_value_policy_type::on_outcome_copy_construction(this, o)
```

<a id="sym-1715211"></a>

## basic_outcome::BOOST_OUTCOME_TEMPLATE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_outcome.hpp, строка 547 · function

```
basic_outcome::BOOST_OUTCOME_TEMPLATE(class T,class U,class V,class W)
```

Границы Ctags · строки 547–558

```
557 Вызывает no_value_policy_type::on_outcome_move_construction(this, static_cast<basic_outcome<T, U, V, W> &&>(o))
```

<a id="sym-1715212"></a>

## basic_outcome::BOOST_OUTCOME_TEMPLATE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_outcome.hpp, строка 562 · function

```
basic_outcome::BOOST_OUTCOME_TEMPLATE(class T,class U,class V)
```

Передаёт управление no_value_policy_type::on_outcome_copy_construction с аргументами this, o. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 562–573

```
572 Вызывает no_value_policy_type::on_outcome_copy_construction(this, o)
```

<a id="sym-1715213"></a>

## basic_outcome::BOOST_OUTCOME_TEMPLATE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_outcome.hpp, строка 577 · function

```
basic_outcome::BOOST_OUTCOME_TEMPLATE(class T,class U,class V)
```

Границы Ctags · строки 577–588

```
587 Вызывает no_value_policy_type::on_outcome_move_construction(this, static_cast<basic_result<T, U, V> &&>(o))
```

<a id="sym-1715214"></a>

## basic_outcome::BOOST_OUTCOME_TEMPLATE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_outcome.hpp, строка 592 · function

```
basic_outcome::BOOST_OUTCOME_TEMPLATE(class T,class U,class V)
```

Передаёт управление no_value_policy_type::on_outcome_copy_construction с аргументами this, o. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 592–603

```
602 Вызывает no_value_policy_type::on_outcome_copy_construction(this, o)
```

<a id="sym-1715215"></a>

## basic_outcome::BOOST_OUTCOME_TEMPLATE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_outcome.hpp, строка 607 · function

```
basic_outcome::BOOST_OUTCOME_TEMPLATE(class T,class U,class V)
```

Границы Ctags · строки 607–618

```
617 Вызывает no_value_policy_type::on_outcome_move_construction(this, static_cast<basic_result<T, U, V> &&>(o))
```

<a id="sym-1715216"></a>

## basic_outcome::BOOST_OUTCOME_TREQUIRES

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_outcome.hpp, строка 625 · function

```
class:...Args basic_outcome::BOOST_OUTCOME_TREQUIRES(BOOST_OUTCOME_TPRED (predicate::template enable_inplace_value_constructor<Args...>))
```

Границы Ctags · строки 625–631

```
630 Вызывает no_value_policy_type::on_outcome_in_place_construction(this, in_place_type<value_type>, static_cast<Args &&>(args)...)
```

<a id="sym-1715217"></a>

## basic_outcome::BOOST_OUTCOME_TEMPLATE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_outcome.hpp, строка 635 · function

```
basic_outcome::BOOST_OUTCOME_TEMPLATE(class U,class...Args)
```

Границы Ctags · строки 635–643

```
642 Вызывает no_value_policy_type::on_outcome_in_place_construction(this, in_place_type<value_type>, il, static_cast<Args &&>(args)...)
```

<a id="sym-1715218"></a>

## basic_outcome::BOOST_OUTCOME_TREQUIRES

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_outcome.hpp, строка 648 · function

```
class:...Args basic_outcome::BOOST_OUTCOME_TREQUIRES(BOOST_OUTCOME_TPRED (predicate::template enable_inplace_error_constructor<Args...>))
```

Границы Ctags · строки 648–654

```
653 Вызывает no_value_policy_type::on_outcome_in_place_construction(this, in_place_type<error_type>, static_cast<Args &&>(args)...)
```

<a id="sym-1715219"></a>

## basic_outcome::BOOST_OUTCOME_TEMPLATE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_outcome.hpp, строка 658 · function

```
basic_outcome::BOOST_OUTCOME_TEMPLATE(class U,class...Args)
```

Границы Ctags · строки 658–666

```
665 Вызывает no_value_policy_type::on_outcome_in_place_construction(this, in_place_type<error_type>, il, static_cast<Args &&>(args)...)
```

<a id="sym-1715220"></a>

## basic_outcome::BOOST_OUTCOME_TREQUIRES

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_outcome.hpp, строка 671 · function

```
class:...Args basic_outcome::BOOST_OUTCOME_TREQUIRES(BOOST_OUTCOME_TPRED (predicate::template enable_inplace_exception_constructor<Args...>))
```

Границы Ctags · строки 671–679

```
677 Вызывает this->_state._status.set_have_exception(true)
678 Вызывает no_value_policy_type::on_outcome_in_place_construction(this, in_place_type<exception_type>, static_cast<Args &&>(args)...)
```

<a id="sym-1715221"></a>

## basic_outcome::BOOST_OUTCOME_TEMPLATE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_outcome.hpp, строка 683 · function

```
basic_outcome::BOOST_OUTCOME_TEMPLATE(class U,class...Args)
```

Границы Ctags · строки 683–692

```
690 Вызывает this->_state._status.set_have_exception(true)
691 Вызывает no_value_policy_type::on_outcome_in_place_construction(this, in_place_type<exception_type>, il, static_cast<Args &&>(args)...)
```

<a id="sym-1715222"></a>

## basic_outcome::BOOST_OUTCOME_TEMPLATE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_outcome.hpp, строка 696 · function

```
basic_outcome::BOOST_OUTCOME_TEMPLATE(class A1,class A2,class...Args)
```

Границы Ctags · строки 696–704

```
703 Пустое тело функции.
```

<a id="sym-1715223"></a>

## basic_outcome::basic_outcome

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_outcome.hpp, строка 709 · function

```
basic_outcome::basic_outcome(const success_type<void> & o)
```

AST · строки 709–714

```
710 Инициализирует — : base{in_place_type<typename base::_value_type>}
712 Вызывает hooks::set_spare_storage(this, o.spare_storage())
713 Вызывает no_value_policy_type::on_outcome_copy_construction(this, o)
```

<a id="sym-1715224"></a>

## basic_outcome::basic_outcome

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_outcome.hpp, строка 720 · function

```
basic_outcome::basic_outcome(const success_type<T> & o)
```

AST · строки 720–725

```
721 Инициализирует — : base{in_place_type<typename base::_value_type>, detail::extract_value_from_success<value_type>(o)}
723 Вызывает hooks::set_spare_storage(this, o.spare_storage())
724 Вызывает no_value_policy_type::on_outcome_copy_construction(this, o)
```

<a id="sym-1715225"></a>

## basic_outcome::basic_outcome

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_outcome.hpp, строка 731 · function

```
basic_outcome::basic_outcome(success_type<T> && o)
```

AST · строки 731–736

```
732 Инициализирует — : base{in_place_type<typename base::_value_type>, detail::extract_value_from_success<value_type>(static_cast<success_type<T> &&>(o))}
734 Вызывает hooks::set_spare_storage(this, o.spare_storage())
735 Вызывает no_value_policy_type::on_outcome_move_construction(this, static_cast<success_type<T> &&>(o))
```

<a id="sym-1715226"></a>

## basic_outcome::basic_outcome

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_outcome.hpp, строка 743 · function

```
basic_outcome::basic_outcome(const failure_type<T> & o,error_failure_tag=error_failure_tag ())
```

AST · строки 743–750

```
745 Инициализирует — : base{in_place_type<typename base::_error_type>, detail::extract_error_from_failure<error_type>(o)} , _ptr()
748 Вызывает hooks::set_spare_storage(this, o.spare_storage())
749 Вызывает no_value_policy_type::on_outcome_copy_construction(this, o)
```

<a id="sym-1715227"></a>

## basic_outcome::basic_outcome

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_outcome.hpp, строка 756 · function

```
basic_outcome::basic_outcome(const failure_type<T> & o,exception_failure_tag=exception_failure_tag ())
```

AST · строки 756–764

```
758 Инициализирует — : base() , _ptr(detail::extract_exception_from_failure<exception_type>(o))
761 Вызывает this->_state._status.set_have_exception(true)
762 Вызывает hooks::set_spare_storage(this, o.spare_storage())
763 Вызывает no_value_policy_type::on_outcome_copy_construction(this, o)
```

<a id="sym-1715228"></a>

## basic_outcome::basic_outcome

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_outcome.hpp, строка 770 · function

```
basic_outcome::basic_outcome(const failure_type<T> & o,explicit_make_error_code_compatible_copy_conversion_tag=explicit_make_error_code_compatible_copy_conversion_tag ())
```

AST · строки 770–778

```
773 Инициализирует — : base{in_place_type<typename base::_error_type>, make_error_code(detail::extract_error_from_failure<error_type>(o))} , _ptr()
776 Вызывает hooks::set_spare_storage(this, o.spare_storage())
777 Вызывает no_value_policy_type::on_outcome_copy_construction(this, o)
```

<a id="sym-1715229"></a>

## basic_outcome::BOOST_OUTCOME_TEMPLATE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_outcome.hpp, строка 782 · function

```
basic_outcome::BOOST_OUTCOME_TEMPLATE(class T,class U)
```

Границы Ctags · строки 782–799

```
789 Если (!o.has_error())
791   Вызывает this->_state._status.set_have_error(false)
793 Если (o.has_exception())
795   Вызывает this->_state._status.set_have_exception(true)
797 Вызывает hooks::set_spare_storage(this, o.spare_storage())
798 Вызывает no_value_policy_type::on_outcome_copy_construction(this, o)
```

<a id="sym-1715230"></a>

## basic_outcome::basic_outcome

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_outcome.hpp, строка 806 · function

```
basic_outcome::basic_outcome(failure_type<T> && o,error_failure_tag=error_failure_tag ())
```

AST · строки 806–813

```
808 Инициализирует — : base{in_place_type<typename base::_error_type>, detail::extract_error_from_failure<error_type>(static_cast<failure_type<T> &&>(o))} , _ptr()
811 Вызывает hooks::set_spare_storage(this, o.spare_storage())
812 Вызывает no_value_policy_type::on_outcome_copy_construction(this, o)
```

<a id="sym-1715231"></a>

## basic_outcome::basic_outcome

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_outcome.hpp, строка 819 · function

```
basic_outcome::basic_outcome(failure_type<T> && o,exception_failure_tag=exception_failure_tag ())
```

AST · строки 819–827

```
821 Инициализирует — : base() , _ptr(detail::extract_exception_from_failure<exception_type>(static_cast<failure_type<T> &&>(o)))
824 Вызывает this->_state._status.set_have_exception(true)
825 Вызывает hooks::set_spare_storage(this, o.spare_storage())
826 Вызывает no_value_policy_type::on_outcome_copy_construction(this, o)
```

<a id="sym-1715232"></a>

## basic_outcome::basic_outcome

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_outcome.hpp, строка 833 · function

```
basic_outcome::basic_outcome(failure_type<T> && o,explicit_make_error_code_compatible_move_conversion_tag=explicit_make_error_code_compatible_move_conversion_tag ())
```

AST · строки 833–841

```
836 Инициализирует — : base{in_place_type<typename base::_error_type>, make_error_code(detail::extract_error_from_failure<error_type>(static_cast<failure_type<T> &&>(o)))} , _ptr()
839 Вызывает hooks::set_spare_storage(this, o.spare_storage())
840 Вызывает no_value_policy_type::on_outcome_copy_construction(this, o)
```

<a id="sym-1715233"></a>

## basic_outcome::BOOST_OUTCOME_TEMPLATE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_outcome.hpp, строка 845 · function

```
basic_outcome::BOOST_OUTCOME_TEMPLATE(class T,class U)
```

Границы Ctags · строки 845–862

```
852 Если (!o.has_error())
854   Вызывает this->_state._status.set_have_error(false)
856 Если (o.has_exception())
858   Вызывает this->_state._status.set_have_exception(true)
860 Вызывает hooks::set_spare_storage(this, o.spare_storage())
861 Вызывает no_value_policy_type::on_outcome_move_construction(this, static_cast<failure_type<T, U> &&>(o))
```

<a id="sym-1715234"></a>

## basic_outcome::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_outcome.hpp, строка 983 · function

```
void basic_outcome::swap(basic_outcome & o)
```

AST · строки 983–1063

```
987 Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
988   Объявляет — constexpr bool value_throws = !std::is_void<value_type>::value && !detail::is_nothrow_swappable<value_type>::value;
989   Объявляет — constexpr bool error_throws = !std::is_void<error_type>::value && !detail::is_nothrow_swappable<error_type>::value;
990   Объявляет — constexpr bool exception_throws = !std::is_void<exception_type>::value && !detail::is_nothrow_swappable<exception_type>::value;
991   Ветка препроцессора — #ifdef _MSC_VER
992     Операция — #pragma warning(push)
993     Операция — #pragma warning(disable : 4127) // conditional expression is constant
995   Если (!exception_throws && !value_throws && !error_throws)
998     Вызывает this->_state.swap(o._state)
999     Объявляет — using std::swap;
1000     Вызывает swap(this->_ptr, o._ptr)
1001     Завершает вызов без значения
1003   Объявляет — struct some_type { basic_outcome &a, &b; bool exceptioned{false}; bool all_good{false}; ~some_type() { if(!this->all_good) { // We lost one of the values this->a._state._status.set_have_lost_consistency(true); this->b._state._status.set_have_lost_consistency(true); return; } if(this->exceptioned) { // The value + error swap threw an exception. Try to swap back _ptr try { strong_swap(this->all_good, this->a._ptr, this->b._ptr); } catch(...) { // We lost one of the values this->a._state._status.set_have_lost_consistency(true); this->b._state._status.set_have_lost_consistency(true); // throw away second exception } // Prevent has_value() == has_error() or has_value() == has_exception() auto check = [](basic_outcome *t) { if(t->has_value() && (t->has_error() || t->has_exception())) { t->_state._status.set_have_error(false).set_have_exception(false); t->_state._status.set_have_lost_consistency(true); } if(!t->has_value() && !(t->has_error() || t->has_exception())) { // Choose error, for no particular reason t->_state._status.set_have_error(true).set_have_lost_consistency(true); } }; check(&this->a); check(&this->b); } } } some_type_value{*this, o};
1051   Вызывает strong_swap(some_type_value.all_good, this->_ptr, o._ptr)
1052   Записывает в some_type_value.exceptioned значение true
1053   Вызывает this->_state.swap(o._state)
1054   Записывает в some_type_value.exceptioned значение false
1055   Ветка препроцессора — #ifdef _MSC_VER
1056     Операция — #pragma warning(pop)
1058   Ветка препроцессора — #else
1059     Вызывает this->_state.swap(o._state)
1060     Объявляет — using std::swap;
1061     Вызывает swap(this->_ptr, o._ptr)
```

<a id="sym-1715235"></a>

## basic_outcome::swap::some_type::~some_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_outcome.hpp, строка 1008 · function

```
basic_outcome::swap::some_type::~some_type()
```

AST · строки 1008–1049

```
1010 Если (!this->all_good)
1013   Вызывает this->a._state._status.set_have_lost_consistency(true)
1014   Вызывает this->b._state._status.set_have_lost_consistency(true)
1015   Завершает вызов без значения
1017 Если (this->exceptioned)
1020   Защищённый блок — try
1022     Вызывает strong_swap(this->all_good, this->a._ptr, this->b._ptr)
1024     Обработчик исключения — catch(...)
1027       Вызывает this->a._state._status.set_have_lost_consistency(true)
1028       Вызывает this->b._state._status.set_have_lost_consistency(true)
1033   Объявляет — auto check = [](basic_outcome *t) { if(t->has_value() && (t->has_error() || t->has_exception())) { t->_state._status.set_have_error(false).set_have_exception(false); t->_state._status.set_have_lost_consistency(true); } if(!t->has_value() && !(t->has_error() || t->has_exception())) { // Choose error, for no particular reason t->_state._status.set_have_error(true).set_have_lost_consistency(true); } };
1046   Вызывает check(&this->a)
1047   Вызывает check(&this->b)
```

<a id="sym-1715236"></a>

## basic_outcome::swap::some_type::~some_type::__anon462c71480102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_outcome.hpp, строка 1034 · function

```
basic_outcome::swap::some_type::~some_type::__anon462c71480102(basic_outcome *t)
```

Лямбда AST · строки 1034–1045

```
1033 Захват лямбды — []
1035 Если (t->has_value() && (t->has_error() || t->has_exception()))
1037   Вызывает t->_state._status.set_have_error(false).set_have_exception(false)
1038   Вызывает t->_state._status.set_have_lost_consistency(true)
1040 Если (!t->has_value() && !(t->has_error() || t->has_exception()))
1043   Вызывает t->_state._status.set_have_error(true).set_have_lost_consistency(true)
```

<a id="sym-1715237"></a>

## basic_outcome::as_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_outcome.hpp, строка 1068 · function

```
failure_type<error_type,exception_type> basic_outcome::as_failure() const
```

AST · строки 1068–1079

```
1070 Если (this->has_error() && this->has_exception())
1072   Возвращает failure_type<error_type, exception_type>(this->assume_error(), this->assume_exception(), hooks::spare_storage(this))
1074 Если (this->has_exception())
1076   Возвращает failure_type<error_type, exception_type>(in_place_type<exception_type>, this->assume_exception(), hooks::spare_storage(this))
1078 Возвращает failure_type<error_type, exception_type>(in_place_type<error_type>, this->assume_error(), hooks::spare_storage(this))
```

<a id="sym-1715238"></a>

## basic_outcome::as_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_outcome.hpp, строка 1084 · function

```
failure_type<error_type,exception_type> basic_outcome::as_failure()
```

AST · строки 1084–1097

```
1086 Вызывает this->_state._status.set_have_moved_from(true)
1087 Если (this->has_error() && this->has_exception())
1089   Возвращает failure_type<error_type, exception_type>(static_cast<S &&>(this->assume_error()), static_cast<P &&>(this->assume_exception()), hooks::spare_storage(this))
1092 Если (this->has_exception())
1094   Возвращает failure_type<error_type, exception_type>(in_place_type<exception_type>, static_cast<P &&>(this->assume_exception()), hooks::spare_storage(this))
1096 Возвращает failure_type<error_type, exception_type>(in_place_type<error_type>, static_cast<S &&>(this->assume_error()), hooks::spare_storage(this))
```

<a id="sym-1715239"></a>

## basic_outcome::_xcode_workaround_as_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_outcome.hpp, строка 1100 · prototype

```
failure_type<error_type,exception_type> basic_outcome::_xcode_workaround_as_failure()
```

Реализация для этой записи пока не установлена.

<a id="sym-1715240"></a>

## swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_outcome.hpp, строка 1133 · function

```
void swap(basic_outcome<R,S,P,N> & a,basic_outcome<R,S,P,N> & b)
```

Передаёт управление a.swap с аргументами b. Сам вызов записан как отдельная инструкция.

AST · строки 1133–1136

```
1135 Вызывает a.swap(b)
```

<a id="sym-1715241"></a>

## hooks::override_outcome_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_outcome.hpp, строка 1144 · function

```
void hooks::override_outcome_exception(basic_outcome<R,S,P,NoValuePolicy> * o,U && v)
```

AST · строки 1144–1148

```
1146 Записывает в o->_ptr значение static_cast<U &&>(v)
1147 Вызывает o->_state._status.set_have_exception(true)
```

<a id="sym-1715242"></a>

## detail::extract_value_from_success

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_result.hpp, строка 151 · function

```
const U & detail::extract_value_from_success(const success_type<U> & v)
```

Возвращает результат v.value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 151–154

```
153 Возвращает v.value()
```

<a id="sym-1715243"></a>

## detail::extract_value_from_success

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_result.hpp, строка 155 · function

```
U && detail::extract_value_from_success(success_type<U> && v)
```

Границы Ctags · строки 155–158

```
157 Возвращает static_cast<success_type<U> &&>(v).value()
```

<a id="sym-1715244"></a>

## detail::extract_value_from_success

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_result.hpp, строка 159 · function

```
T detail::extract_value_from_success(const success_type<void> &)
```

AST · строки 159–162

```
161 Возвращает T{}
```

<a id="sym-1715245"></a>

## detail::extract_error_from_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_result.hpp, строка 164 · function

```
const U & detail::extract_error_from_failure(const failure_type<U,V> & v)
```

Возвращает результат v.error без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 164–167

```
166 Возвращает v.error()
```

<a id="sym-1715246"></a>

## detail::extract_error_from_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_result.hpp, строка 168 · function

```
U && detail::extract_error_from_failure(failure_type<U,V> && v)
```

Границы Ctags · строки 168–171

```
170 Возвращает static_cast<failure_type<U, V> &&>(v).error()
```

<a id="sym-1715247"></a>

## detail::extract_error_from_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_result.hpp, строка 172 · function

```
T detail::extract_error_from_failure(const failure_type<void,V> &)
```

AST · строки 172–175

```
174 Возвращает T{}
```

<a id="sym-1715248"></a>

## hooks::spare_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_result.hpp, строка 241 · function

```
uint16_t hooks::spare_storage(const detail::basic_result_storage<R,S,NoValuePolicy> * r)
```

AST · строки 241–244

```
243 Возвращает r->_state._status.spare_storage_value
```

<a id="sym-1715249"></a>

## hooks::set_spare_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_result.hpp, строка 249 · function

```
void hooks::set_spare_storage(detail::basic_result_storage<R,S,NoValuePolicy> * r,uint16_t v)
```

Выполняет присваивание r->_state._status.spare_storage_value из v. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 249–252

```
251 Записывает в r->_state._status.spare_storage_value значение v
```

<a id="sym-1715250"></a>

## basic_result::basic_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_result.hpp, строка 393 · prototype

```
basic_result::basic_result()
```

Явное объявление · строки 393–393

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1715251"></a>

## basic_result::basic_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_result.hpp, строка 397 · prototype

```
basic_result::basic_result(basic_result &&)
```

Явное объявление · строки 397–397

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715252"></a>

## basic_result::basic_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_result.hpp, строка 401 · prototype

```
basic_result::basic_result(const basic_result &)
```

Явное объявление · строки 401–401

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715253"></a>

## basic_result::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_result.hpp, строка 405 · prototype

```
basic_result & basic_result::operator =(basic_result &&)
```

Явное объявление · строки 405–405

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1715254"></a>

## basic_result::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_result.hpp, строка 409 · prototype

```
basic_result & basic_result::operator =(const basic_result &)
```

Явное объявление · строки 409–409

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1715255"></a>

## basic_result::~basic_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_result.hpp, строка 410 · prototype

```
basic_result::~basic_result()
```

Явное объявление · строки 410–410

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715256"></a>

## basic_result::BOOST_OUTCOME_TEMPLATE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_result.hpp, строка 415 · prototype

```
basic_result::BOOST_OUTCOME_TEMPLATE(class Arg,class...Args)
```

[Одноимённые определения макроса](macros.md#macro-117)

Комментарий исходника

```
! AWAITING HUGO JSON CONVERSION TOOL
SIGNATURE NOT RECOGNISED
```

<a id="sym-1715257"></a>

## basic_result::BOOST_OUTCOME_TREQUIRES

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_result.hpp, строка 423 · prototype

```
class:T basic_result::BOOST_OUTCOME_TREQUIRES(BOOST_OUTCOME_TPRED ((predicate::constructors_enabled &&!predicate::implicit_constructors_enabled && (detail::is_implicitly_constructible<value_type,T>||detail::is_implicitly_constructible<error_type,T>))))
```

[Одноимённые определения макроса](macros.md#macro-118)

<a id="sym-1715258"></a>

## basic_result::BOOST_OUTCOME_TREQUIRES

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_result.hpp, строка 432 · function

```
class:T basic_result::BOOST_OUTCOME_TREQUIRES(BOOST_OUTCOME_TPRED (predicate::template enable_value_converting_constructor<T>))
```

Границы Ctags · строки 432–438

```
437 Вызывает no_value_policy_type::on_result_construction(this, static_cast<T &&>(t))
```

<a id="sym-1715259"></a>

## basic_result::BOOST_OUTCOME_TREQUIRES

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_result.hpp, строка 443 · function

```
class:T basic_result::BOOST_OUTCOME_TREQUIRES(BOOST_OUTCOME_TPRED (predicate::template enable_error_converting_constructor<T>))
```

Границы Ctags · строки 443–449

```
448 Вызывает no_value_policy_type::on_result_construction(this, static_cast<T &&>(t))
```

<a id="sym-1715260"></a>

## basic_result::BOOST_OUTCOME_TREQUIRES

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_result.hpp, строка 454 · function

```
class:ErrorCondEnum basic_result::BOOST_OUTCOME_TREQUIRES(BOOST_OUTCOME_TEXPR (error_type (make_error_code (ErrorCondEnum ()))),BOOST_OUTCOME_TPRED (predicate::template enable_error_condition_converting_constructor<ErrorCondEnum>))
```

Границы Ctags · строки 454–461

```
460 Вызывает no_value_policy_type::on_result_construction(this, static_cast<ErrorCondEnum &&>(t))
```

<a id="sym-1715261"></a>

## basic_result::basic_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_result.hpp, строка 469 · function

```
basic_result::basic_result(T && o,explicit_valueorerror_converting_constructor_tag=explicit_valueorerror_converting_constructor_tag ())
```

AST · строки 469–473

```
471 Инициализирует — : basic_result{convert::value_or_error<basic_result, std::decay_t<T>>{}(static_cast<T &&>(o))}
472 Пустое тело функции.
```

<a id="sym-1715262"></a>

## basic_result::BOOST_OUTCOME_TEMPLATE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_result.hpp, строка 477 · function

```
basic_result::BOOST_OUTCOME_TEMPLATE(class T,class U,class V)
```

Передаёт управление no_value_policy_type::on_result_copy_construction с аргументами this, o. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 477–486

```
485 Вызывает no_value_policy_type::on_result_copy_construction(this, o)
```

<a id="sym-1715263"></a>

## basic_result::BOOST_OUTCOME_TEMPLATE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_result.hpp, строка 490 · function

```
basic_result::BOOST_OUTCOME_TEMPLATE(class T,class U,class V)
```

Границы Ctags · строки 490–499

```
498 Вызывает no_value_policy_type::on_result_move_construction(this, static_cast<basic_result<T, U, V> &&>(o))
```

<a id="sym-1715264"></a>

## basic_result::BOOST_OUTCOME_TEMPLATE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_result.hpp, строка 503 · function

```
basic_result::BOOST_OUTCOME_TEMPLATE(class T,class U,class V)
```

Передаёт управление no_value_policy_type::on_result_copy_construction с аргументами this, o. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 503–512

```
511 Вызывает no_value_policy_type::on_result_copy_construction(this, o)
```

<a id="sym-1715265"></a>

## basic_result::BOOST_OUTCOME_TEMPLATE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_result.hpp, строка 516 · function

```
basic_result::BOOST_OUTCOME_TEMPLATE(class T,class U,class V)
```

Границы Ctags · строки 516–525

```
524 Вызывает no_value_policy_type::on_result_move_construction(this, static_cast<basic_result<T, U, V> &&>(o))
```

<a id="sym-1715266"></a>

## basic_result::BOOST_OUTCOME_TEMPLATE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_result.hpp, строка 529 · function

```
basic_result::BOOST_OUTCOME_TEMPLATE(class T,class U,class V)
```

Передаёт управление no_value_policy_type::on_result_copy_construction с аргументами this, o. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 529–538

```
537 Вызывает no_value_policy_type::on_result_copy_construction(this, o)
```

<a id="sym-1715267"></a>

## basic_result::BOOST_OUTCOME_TEMPLATE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_result.hpp, строка 542 · function

```
basic_result::BOOST_OUTCOME_TEMPLATE(class T,class U,class V)
```

Границы Ctags · строки 542–551

```
550 Вызывает no_value_policy_type::on_result_move_construction(this, static_cast<basic_result<T, U, V> &&>(o))
```

<a id="sym-1715268"></a>

## basic_result::BOOST_OUTCOME_TREQUIRES

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_result.hpp, строка 557 · function

```
class:...Args basic_result::BOOST_OUTCOME_TREQUIRES(BOOST_OUTCOME_TPRED (predicate::template enable_inplace_value_constructor<Args...>))
```

Границы Ctags · строки 557–562

```
561 Вызывает no_value_policy_type::on_result_in_place_construction(this, in_place_type<value_type>, static_cast<Args &&>(args)...)
```

<a id="sym-1715269"></a>

## basic_result::BOOST_OUTCOME_TEMPLATE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_result.hpp, строка 566 · function

```
basic_result::BOOST_OUTCOME_TEMPLATE(class U,class...Args)
```

Границы Ctags · строки 566–573

```
572 Вызывает no_value_policy_type::on_result_in_place_construction(this, in_place_type<value_type>, il, static_cast<Args &&>(args)...)
```

<a id="sym-1715270"></a>

## basic_result::BOOST_OUTCOME_TREQUIRES

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_result.hpp, строка 578 · function

```
class:...Args basic_result::BOOST_OUTCOME_TREQUIRES(BOOST_OUTCOME_TPRED (predicate::template enable_inplace_error_constructor<Args...>))
```

Границы Ctags · строки 578–583

```
582 Вызывает no_value_policy_type::on_result_in_place_construction(this, in_place_type<error_type>, static_cast<Args &&>(args)...)
```

<a id="sym-1715271"></a>

## basic_result::BOOST_OUTCOME_TEMPLATE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_result.hpp, строка 587 · function

```
basic_result::BOOST_OUTCOME_TEMPLATE(class U,class...Args)
```

Границы Ctags · строки 587–594

```
593 Вызывает no_value_policy_type::on_result_in_place_construction(this, in_place_type<error_type>, il, static_cast<Args &&>(args)...)
```

<a id="sym-1715272"></a>

## basic_result::BOOST_OUTCOME_TEMPLATE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_result.hpp, строка 598 · function

```
basic_result::BOOST_OUTCOME_TEMPLATE(class A1,class A2,class...Args)
```

Границы Ctags · строки 598–605

```
604 Пустое тело функции.
```

<a id="sym-1715273"></a>

## basic_result::basic_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_result.hpp, строка 610 · function

```
basic_result::basic_result(const success_type<void> & o)
```

AST · строки 610–615

```
611 Инициализирует — : base{in_place_type<value_type_if_enabled>}
613 Вызывает hooks::set_spare_storage(this, o.spare_storage())
614 Вызывает no_value_policy_type::on_result_copy_construction(this, o)
```

<a id="sym-1715274"></a>

## basic_result::BOOST_OUTCOME_TREQUIRES

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_result.hpp, строка 620 · function

```
class:T basic_result::BOOST_OUTCOME_TREQUIRES(BOOST_OUTCOME_TPRED (predicate::template enable_compatible_conversion<T,void,void>))
```

Границы Ctags · строки 620–626

```
624 Вызывает hooks::set_spare_storage(this, o.spare_storage())
625 Вызывает no_value_policy_type::on_result_copy_construction(this, o)
```

<a id="sym-1715275"></a>

## basic_result::basic_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_result.hpp, строка 632 · function

```
basic_result::basic_result(success_type<T> && o)
```

AST · строки 632–637

```
633 Инициализирует — : base{in_place_type<value_type_if_enabled>, detail::extract_value_from_success<value_type>(static_cast<success_type<T> &&>(o))}
635 Вызывает hooks::set_spare_storage(this, o.spare_storage())
636 Вызывает no_value_policy_type::on_result_move_construction(this, static_cast<success_type<T> &&>(o))
```

<a id="sym-1715276"></a>

## basic_result::BOOST_OUTCOME_TREQUIRES

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_result.hpp, строка 642 · function

```
class:T basic_result::BOOST_OUTCOME_TREQUIRES(BOOST_OUTCOME_TPRED (predicate::template enable_compatible_conversion<void,T,void>))
```

Границы Ctags · строки 642–649

```
647 Вызывает hooks::set_spare_storage(this, o.spare_storage())
648 Вызывает no_value_policy_type::on_result_copy_construction(this, o)
```

<a id="sym-1715277"></a>

## basic_result::BOOST_OUTCOME_TREQUIRES

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_result.hpp, строка 654 · function

```
class:T basic_result::BOOST_OUTCOME_TREQUIRES(BOOST_OUTCOME_TPRED (predicate::template enable_compatible_conversion<void,T,void>))
```

Границы Ctags · строки 654–661

```
659 Вызывает hooks::set_spare_storage(this, o.spare_storage())
660 Вызывает no_value_policy_type::on_result_move_construction(this, static_cast<failure_type<T> &&>(o))
```

<a id="sym-1715278"></a>

## basic_result::BOOST_OUTCOME_TREQUIRES

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_result.hpp, строка 666 · function

```
class:T basic_result::BOOST_OUTCOME_TREQUIRES(BOOST_OUTCOME_TPRED (predicate::template enable_make_error_code_compatible_conversion<void,T,void>))
```

Границы Ctags · строки 666–674

```
672 Вызывает hooks::set_spare_storage(this, o.spare_storage())
673 Вызывает no_value_policy_type::on_result_copy_construction(this, o)
```

<a id="sym-1715279"></a>

## basic_result::BOOST_OUTCOME_TREQUIRES

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_result.hpp, строка 679 · function

```
class:T basic_result::BOOST_OUTCOME_TREQUIRES(BOOST_OUTCOME_TPRED (predicate::template enable_make_error_code_compatible_conversion<void,T,void>))
```

Границы Ctags · строки 679–687

```
685 Вызывает hooks::set_spare_storage(this, o.spare_storage())
686 Вызывает no_value_policy_type::on_result_move_construction(this, static_cast<failure_type<T> &&>(o))
```

<a id="sym-1715280"></a>

## basic_result::BOOST_OUTCOME_TREQUIRES

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_result.hpp, строка 692 · function

```
class:T basic_result::BOOST_OUTCOME_TREQUIRES(BOOST_OUTCOME_TPRED (predicate::template enable_make_exception_ptr_compatible_conversion<void,T,void>))
```

Границы Ctags · строки 692–700

```
698 Вызывает hooks::set_spare_storage(this, o.spare_storage())
699 Вызывает no_value_policy_type::on_result_copy_construction(this, o)
```

<a id="sym-1715281"></a>

## basic_result::BOOST_OUTCOME_TREQUIRES

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_result.hpp, строка 705 · function

```
class:T basic_result::BOOST_OUTCOME_TREQUIRES(BOOST_OUTCOME_TPRED (predicate::template enable_make_exception_ptr_compatible_conversion<void,T,void>))
```

Границы Ctags · строки 705–713

```
711 Вызывает hooks::set_spare_storage(this, o.spare_storage())
712 Вызывает no_value_policy_type::on_result_move_construction(this, static_cast<failure_type<T> &&>(o))
```

<a id="sym-1715282"></a>

## basic_result::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_result.hpp, строка 718 · function

```
void basic_result::swap(basic_result & o)
```

Передаёт управление this->_state.swap с аргументами o._state. Сам вызов записан как отдельная инструкция.

AST · строки 718–722

```
721 Вызывает this->_state.swap(o._state)
```

<a id="sym-1715283"></a>

## basic_result::as_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_result.hpp, строка 727 · function

```
auto basic_result::as_failure() const
```

AST · строки 727–727

```
727 Возвращает failure(this->assume_error(), hooks::spare_storage(this))
```

<a id="sym-1715284"></a>

## basic_result::as_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_result.hpp, строка 731 · function

```
auto basic_result::as_failure()
```

AST · строки 731–735

```
733 Вызывает this->_state._status.set_have_moved_from(true)
734 Возвращает failure(static_cast<basic_result &&>(*this).assume_error(), hooks::spare_storage(this))
```

<a id="sym-1715285"></a>

## basic_result::_xcode_workaround_as_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_result.hpp, строка 738 · prototype

```
failure_type<error_type> basic_result::_xcode_workaround_as_failure()
```

Реализация для этой записи пока не установлена.

<a id="sym-1715286"></a>

## swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/basic_result.hpp, строка 745 · function

```
void swap(basic_result<R,S,P> & a,basic_result<R,S,P> & b)
```

Передаёт управление a.swap с аргументами b. Сам вызов записан как отдельная инструкция.

AST · строки 745–748

```
747 Вызывает a.swap(b)
```

<a id="sym-1715287"></a>

## boost::system::basic_outcome_failure_exception_from_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/boost_outcome.hpp, строка 45 · function

```
boost::exception_ptr boost::system::basic_outcome_failure_exception_from_error(const boost::system::error_code & ec)
```

AST · строки 45–48

```
47 Возвращает boost::copy_exception(boost::system::system_error(ec))
```

<a id="sym-1715288"></a>

## policy::detail::make_error_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/boost_result.hpp, строка 51 · function

```
boost::system::error_code policy::detail::make_error_code(boost::system::error_code v)
```

AST · строки 51–51

```
51 Возвращает v
```

<a id="sym-1715289"></a>

## policy::detail::make_exception_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/boost_result.hpp, строка 55 · function

```
boost::exception_ptr policy::detail::make_exception_ptr(boost::exception_ptr v)
```

AST · строки 55–55

```
55 Возвращает v
```

<a id="sym-1715290"></a>

## boost::system::outcome_throw_as_system_error_with_payload

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/boost_result.hpp, строка 68 · function

```
void boost::system::outcome_throw_as_system_error_with_payload(const error_code & error)
```

AST · строки 68–68

```
68 Вызывает BOOST_OUTCOME_THROW_EXCEPTION(system_error(error))
```

<a id="sym-1715291"></a>

## boost::system::errc::outcome_throw_as_system_error_with_payload

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/boost_result.hpp, строка 73 · function

```
boost::system::errc::outcome_throw_as_system_error_with_payload(Error && error)
```

AST · строки 73–73

```
73 Вызывает BOOST_OUTCOME_THROW_EXCEPTION(system_error(make_error_code(error)))
```

<a id="sym-1715292"></a>

## detail::_set_error_is_errno

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/boost_result.hpp, строка 83 · function

```
void detail::_set_error_is_errno(State & state,const boost::system::error_code & error)
```

AST с фрагментами · строки 83–93

```
85 Если (error.category() == boost::system::generic_category() #ifndef _WIN32 || error.category() == boost::system::system_category() #endif )
91   Вызывает state._status.set_have_error_is_errno(true)
```

<a id="sym-1715293"></a>

## detail::_set_error_is_errno

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/boost_result.hpp, строка 94 · function

```
void detail::_set_error_is_errno(State & state,const boost::system::error_condition & error)
```

AST с фрагментами · строки 94–104

```
96 Если (error.category() == boost::system::generic_category() #ifndef _WIN32 || error.category() == boost::system::system_category() #endif )
102   Вызывает state._status.set_have_error_is_errno(true)
```

<a id="sym-1715294"></a>

## detail::_set_error_is_errno

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/boost_result.hpp, строка 105 · function

```
void detail::_set_error_is_errno(State & state,const boost::system::errc::errc_t &)
```

Передаёт управление state._status.set_have_error_is_errno с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 105–108

```
107 Вызывает state._status.set_have_error_is_errno(true)
```

<a id="sym-1715295"></a>

## detail::void_type::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/config.hpp, строка 243 · function

```
bool detail::void_type::operator ==(void_type) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 243–243

```
243 Возвращает true
```

<a id="sym-1715296"></a>

## detail::void_type::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/config.hpp, строка 244 · function

```
bool detail::void_type::operator !=(void_type) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 244–244

```
244 Возвращает false
```

<a id="sym-1715297"></a>

## convert::detail::make_type::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/convert.hpp, строка 144 · function

```
T convert::detail::make_type::value(U && v)
```

AST · строки 144–144

```
144 Возвращает T{in_place_type<typename T::value_type>, static_cast<U &&>(v).value()}
```

<a id="sym-1715298"></a>

## convert::detail::make_type::error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/convert.hpp, строка 145 · function

```
T convert::detail::make_type::error(U && v)
```

AST · строки 145–145

```
145 Возвращает T{in_place_type<typename T::error_type>, static_cast<U &&>(v).error()}
```

<a id="sym-1715299"></a>

## convert::detail::make_type::error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/convert.hpp, строка 146 · function

```
T convert::detail::make_type::error()
```

AST · строки 146–146

```
146 Возвращает T{in_place_type<typename T::error_type>}
```

<a id="sym-1715300"></a>

## convert::detail::make_type::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/convert.hpp, строка 150 · function

```
T convert::detail::make_type::value(U &&)
```

AST · строки 150–150

```
150 Возвращает T{in_place_type<typename T::value_type>}
```

<a id="sym-1715301"></a>

## convert::detail::make_type::error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/convert.hpp, строка 151 · function

```
T convert::detail::make_type::error(U &&)
```

AST · строки 151–151

```
151 Возвращает T{in_place_type<typename T::error_type>}
```

<a id="sym-1715302"></a>

## convert::detail::make_type::error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/convert.hpp, строка 152 · function

```
T convert::detail::make_type::error()
```

AST · строки 152–152

```
152 Возвращает T{in_place_type<typename T::error_type>}
```

<a id="sym-1715303"></a>

## convert::value_or_error::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/convert.hpp, строка 171 · function

```
convert::value_or_error::operator ()(X && v)
```

AST · строки 171–175

```
173 Возвращает v.has_value() ? detail::make_type<T, typename T::value_type>::value(static_cast<X &&>(v)) : detail::make_type<T, typename U::error_type>::error(static_cast<X &&>(v))
```

<a id="sym-1715304"></a>

## awaitables::detail::error_is_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/coroutine_support.hpp, строка 55 · function

```
bool awaitables::detail::error_is_set(std::error_code ec)
```

AST · строки 55–55

```
55 Возвращает !!ec
```

<a id="sym-1715305"></a>

## awaitables::detail::error_from_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/coroutine_support.hpp, строка 56 · function

```
std::error_code awaitables::detail::error_from_exception(std::exception_ptr && ep,std::error_code not_matched)
```

AST · строки 56–56

```
56 Возвращает BOOST_OUTCOME_V2_NAMESPACE::error_from_exception(static_cast<std::exception_ptr &&>(ep), not_matched)
```

<a id="sym-1715306"></a>

## detail::basic_outcome_exception_observers::assume_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_outcome_exception_observers.hpp, строка 46 · prototype

```
exception_type & detail::basic_outcome_exception_observers::assume_exception()
```

[Разбор связанной реализации](symbols-1716.md#sym-1715323)

<a id="sym-1715307"></a>

## detail::basic_outcome_exception_observers::assume_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_outcome_exception_observers.hpp, строка 47 · prototype

```
const exception_type & detail::basic_outcome_exception_observers::assume_exception() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1715308"></a>

## detail::basic_outcome_exception_observers::assume_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_outcome_exception_observers.hpp, строка 48 · prototype

```
exception_type && detail::basic_outcome_exception_observers::assume_exception()
```

[Разбор связанной реализации](symbols-1716.md#sym-1715325)

<a id="sym-1715309"></a>

## detail::basic_outcome_exception_observers::assume_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_outcome_exception_observers.hpp, строка 49 · prototype

```
const exception_type && detail::basic_outcome_exception_observers::assume_exception() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1715310"></a>

## detail::basic_outcome_exception_observers::exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_outcome_exception_observers.hpp, строка 51 · prototype

```
exception_type & detail::basic_outcome_exception_observers::exception()
```

[Разбор связанной реализации](symbols-1716.md#sym-1715327)

<a id="sym-1715311"></a>

## detail::basic_outcome_exception_observers::exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_outcome_exception_observers.hpp, строка 52 · prototype

```
const exception_type & detail::basic_outcome_exception_observers::exception() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1715312"></a>

## detail::basic_outcome_exception_observers::exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_outcome_exception_observers.hpp, строка 53 · prototype

```
exception_type && detail::basic_outcome_exception_observers::exception()
```

[Разбор связанной реализации](symbols-1716.md#sym-1715329)

<a id="sym-1715313"></a>

## detail::basic_outcome_exception_observers::exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_outcome_exception_observers.hpp, строка 54 · prototype

```
const exception_type && detail::basic_outcome_exception_observers::exception() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1715314"></a>

## detail::basic_outcome_exception_observers::assume_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_outcome_exception_observers.hpp, строка 63 · function

```
void detail::basic_outcome_exception_observers::assume_exception()
```

Передаёт управление NoValuePolicy::narrow_exception_check с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 63–63

```
63 Вызывает NoValuePolicy::narrow_exception_check(*this)
```

<a id="sym-1715315"></a>

## detail::basic_outcome_exception_observers::assume_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_outcome_exception_observers.hpp, строка 64 · function

```
void detail::basic_outcome_exception_observers::assume_exception() const
```

Передаёт управление NoValuePolicy::narrow_exception_check с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 64–64

```
64 Вызывает NoValuePolicy::narrow_exception_check(*this)
```

<a id="sym-1715316"></a>

## detail::basic_outcome_exception_observers::assume_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_outcome_exception_observers.hpp, строка 65 · function

```
void detail::basic_outcome_exception_observers::assume_exception()
```

AST · строки 65–65

```
65 Вызывает NoValuePolicy::narrow_exception_check(std::move(*this))
```

<a id="sym-1715317"></a>

## detail::basic_outcome_exception_observers::assume_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_outcome_exception_observers.hpp, строка 66 · function

```
void detail::basic_outcome_exception_observers::assume_exception() const
```

AST · строки 66–66

```
66 Вызывает NoValuePolicy::narrow_exception_check(std::move(*this))
```

<a id="sym-1715318"></a>

## detail::basic_outcome_exception_observers::exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_outcome_exception_observers.hpp, строка 68 · function

```
void detail::basic_outcome_exception_observers::exception()
```

Передаёт управление NoValuePolicy::wide_exception_check с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 68–68

```
68 Вызывает NoValuePolicy::wide_exception_check(*this)
```

<a id="sym-1715319"></a>

## detail::basic_outcome_exception_observers::exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_outcome_exception_observers.hpp, строка 69 · function

```
void detail::basic_outcome_exception_observers::exception() const
```

Передаёт управление NoValuePolicy::wide_exception_check с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 69–69

```
69 Вызывает NoValuePolicy::wide_exception_check(*this)
```

<a id="sym-1715320"></a>

## detail::basic_outcome_exception_observers::exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_outcome_exception_observers.hpp, строка 70 · function

```
void detail::basic_outcome_exception_observers::exception()
```

AST · строки 70–70

```
70 Вызывает NoValuePolicy::wide_exception_check(std::move(*this))
```

<a id="sym-1715321"></a>

## detail::basic_outcome_exception_observers::exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_outcome_exception_observers.hpp, строка 71 · function

```
void detail::basic_outcome_exception_observers::exception() const
```

AST · строки 71–71

```
71 Вызывает NoValuePolicy::wide_exception_check(std::move(*this))
```

<a id="sym-1715322"></a>

## policy::base::_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_outcome_exception_observers_impl.hpp, строка 42 · function

```
auto && policy::base::_exception(Impl && self)
```

Границы Ctags · строки 42–54

```
46 Операция — using Outcome = BOOST_OUTCOME_V2_NAMESPACE::detail::rebind_type<basic_outcome<R, S, P, NoValuePolicy>, decltype(self)>;
47 Ветка препроцессора — #if defined(_MSC_VER) && _MSC_VER < 1920
49   Объявляет — basic_outcome<R, S, P, NoValuePolicy> &_self = (basic_outcome<R, S, P, NoValuePolicy> &) (self);
50   Ветка препроцессора — #else
51     Объявляет — Outcome _self = static_cast<Outcome>(self);
53 Возвращает static_cast<Outcome>(_self)._ptr
```

<a id="sym-1715323"></a>

## detail::basic_outcome_exception_observers::assume_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_outcome_exception_observers_impl.hpp, строка 59 · function

```
basic_outcome_exception_observers<Base,R,S,P,NoValuePolicy>::exception_type & detail::basic_outcome_exception_observers::assume_exception()
```

Границы Ctags · строки 59–63

```
61 Вызывает NoValuePolicy::narrow_exception_check(*this)
62 Возвращает NoValuePolicy::template _exception<R, S, P, NoValuePolicy>(*this)
```

<a id="sym-1715324"></a>

## detail::basic_outcome_exception_observers::assume_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_outcome_exception_observers_impl.hpp, строка 64 · function

```
const typename basic_outcome_exception_observers<Base,R,S,P,NoValuePolicy>::exception_type & detail::basic_outcome_exception_observers::assume_exception() const
```

Границы Ctags · строки 64–68

```
66 Вызывает NoValuePolicy::narrow_exception_check(*this)
67 Возвращает NoValuePolicy::template _exception<R, S, P, NoValuePolicy>(*this)
```

<a id="sym-1715325"></a>

## detail::basic_outcome_exception_observers::assume_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_outcome_exception_observers_impl.hpp, строка 69 · function

```
basic_outcome_exception_observers<Base,R,S,P,NoValuePolicy>::exception_type && detail::basic_outcome_exception_observers::assume_exception()
```

Границы Ctags · строки 69–73

```
71 Вызывает NoValuePolicy::narrow_exception_check(std::move(*this))
72 Возвращает NoValuePolicy::template _exception<R, S, P, NoValuePolicy>(std::move(*this))
```

<a id="sym-1715326"></a>

## detail::basic_outcome_exception_observers::assume_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_outcome_exception_observers_impl.hpp, строка 74 · function

```
const typename basic_outcome_exception_observers<Base,R,S,P,NoValuePolicy>::exception_type && detail::basic_outcome_exception_observers::assume_exception() const
```

Границы Ctags · строки 74–78

```
76 Вызывает NoValuePolicy::narrow_exception_check(std::move(*this))
77 Возвращает NoValuePolicy::template _exception<R, S, P, NoValuePolicy>(std::move(*this))
```

<a id="sym-1715327"></a>

## detail::basic_outcome_exception_observers::exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_outcome_exception_observers_impl.hpp, строка 80 · function

```
basic_outcome_exception_observers<Base,R,S,P,NoValuePolicy>::exception_type & detail::basic_outcome_exception_observers::exception()
```

Границы Ctags · строки 80–84

```
82 Вызывает NoValuePolicy::wide_exception_check(*this)
83 Возвращает NoValuePolicy::template _exception<R, S, P, NoValuePolicy>(*this)
```

<a id="sym-1715328"></a>

## detail::basic_outcome_exception_observers::exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_outcome_exception_observers_impl.hpp, строка 85 · function

```
const typename basic_outcome_exception_observers<Base,R,S,P,NoValuePolicy>::exception_type & detail::basic_outcome_exception_observers::exception() const
```

Границы Ctags · строки 85–89

```
87 Вызывает NoValuePolicy::wide_exception_check(*this)
88 Возвращает NoValuePolicy::template _exception<R, S, P, NoValuePolicy>(*this)
```

<a id="sym-1715329"></a>

## detail::basic_outcome_exception_observers::exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_outcome_exception_observers_impl.hpp, строка 90 · function

```
basic_outcome_exception_observers<Base,R,S,P,NoValuePolicy>::exception_type && detail::basic_outcome_exception_observers::exception()
```

Границы Ctags · строки 90–94

```
92 Вызывает NoValuePolicy::wide_exception_check(std::move(*this))
93 Возвращает NoValuePolicy::template _exception<R, S, P, NoValuePolicy>(std::move(*this))
```

<a id="sym-1715330"></a>

## detail::basic_outcome_exception_observers::exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_outcome_exception_observers_impl.hpp, строка 95 · function

```
const typename basic_outcome_exception_observers<Base,R,S,P,NoValuePolicy>::exception_type && detail::basic_outcome_exception_observers::exception() const
```

Границы Ctags · строки 95–99

```
97 Вызывает NoValuePolicy::wide_exception_check(std::move(*this))
98 Возвращает NoValuePolicy::template _exception<R, S, P, NoValuePolicy>(std::move(*this))
```

<a id="sym-1715331"></a>

## detail::adl::_delayed_lookup_basic_outcome_failure_exception_from_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_outcome_failure_observers.hpp, строка 49 · function

```
auto detail::adl::_delayed_lookup_basic_outcome_failure_exception_from_error(const S & ec,search_detail_adl)
```

Возвращает результат basic_outcome_failure_exception_from_error с аргументами ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–53

```
52 Возвращает basic_outcome_failure_exception_from_error(ec)
```

<a id="sym-1715332"></a>

## detail::_delayed_lookup_basic_outcome_failure_exception_from_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_outcome_failure_observers.hpp, строка 57 · function

```
void detail::_delayed_lookup_basic_outcome_failure_exception_from_error(...)
```

AST · строки 57–57

```
57 Операция — static_assert(sizeof(S) == 0, "No specialisation for these error and exception types available!");
```

<a id="sym-1715333"></a>

## detail::_delayed_lookup_basic_outcome_failure_exception_from_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_outcome_failure_observers.hpp, строка 59 · prototype

```
void detail::_delayed_lookup_basic_outcome_failure_exception_from_error(...)
```

[Разбор связанной реализации](symbols-1716.md#sym-1715332)

<a id="sym-1715334"></a>

## detail::current_exception_or_fatal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_outcome_failure_observers.hpp, строка 62 · function

```
exception_type detail::current_exception_or_fatal(std::exception_ptr e)
```

Передаёт управление std::rethrow_exception с аргументами e. Сам вызов записан как отдельная инструкция.

AST · строки 62–62

```
62 Вызывает std::rethrow_exception(e)
```

<a id="sym-1715335"></a>

## detail::current_exception_or_fatal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_outcome_failure_observers.hpp, строка 63 · function

```
std::exception_ptr detail::current_exception_or_fatal(std::exception_ptr e)
```

AST · строки 63–63

```
63 Возвращает e
```

<a id="sym-1715336"></a>

## detail::basic_outcome_failure_observers::failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_outcome_failure_observers.hpp, строка 71 · function

```
exception_type detail::basic_outcome_failure_observers::failure() const
```

AST с фрагментами · строки 71–95

```
73 Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
74   Фрагмент с неоднозначным синтаксисом — try
77 Если (this->_state._status.have_exception())
79   Возвращает this->assume_exception()
81 Если (this->_state._status.have_error())
83   Возвращает _delayed_lookup_basic_outcome_failure_exception_from_error(this->assume_error(), adl::search_detail_adl())
85 Возвращает exception_type()
87 Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
88   Вложенное определение — catch(...)
```

<a id="sym-1715337"></a>

## detail::basic_result_error_observers::assume_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_error_observers.hpp, строка 46 · function

```
error_type & detail::basic_result_error_observers::assume_error()
```

Границы Ctags · строки 46–50

```
48 Вызывает NoValuePolicy::narrow_error_check(static_cast<basic_result_error_observers &>(*this))
49 Возвращает this->_state._error
```

<a id="sym-1715338"></a>

## detail::basic_result_error_observers::assume_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_error_observers.hpp, строка 51 · function

```
const error_type & detail::basic_result_error_observers::assume_error() const
```

Границы Ctags · строки 51–55

```
53 Вызывает NoValuePolicy::narrow_error_check(static_cast<const basic_result_error_observers &>(*this))
54 Возвращает this->_state._error
```

<a id="sym-1715339"></a>

## detail::basic_result_error_observers::assume_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_error_observers.hpp, строка 56 · function

```
error_type && detail::basic_result_error_observers::assume_error()
```

Границы Ctags · строки 56–60

```
58 Вызывает NoValuePolicy::narrow_error_check(static_cast<basic_result_error_observers &&>(*this))
59 Возвращает static_cast<error_type &&>(this->_state._error)
```

<a id="sym-1715340"></a>

## detail::basic_result_error_observers::assume_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_error_observers.hpp, строка 61 · function

```
const error_type && detail::basic_result_error_observers::assume_error() const
```

Границы Ctags · строки 61–65

```
63 Вызывает NoValuePolicy::narrow_error_check(static_cast<const basic_result_error_observers &&>(*this))
64 Возвращает static_cast<const error_type &&>(this->_state._error)
```

<a id="sym-1715341"></a>

## detail::basic_result_error_observers::error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_error_observers.hpp, строка 67 · function

```
error_type & detail::basic_result_error_observers::error()
```

Границы Ctags · строки 67–71

```
69 Вызывает NoValuePolicy::wide_error_check(static_cast<basic_result_error_observers &>(*this))
70 Возвращает this->_state._error
```

<a id="sym-1715342"></a>

## detail::basic_result_error_observers::error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_error_observers.hpp, строка 72 · function

```
const error_type & detail::basic_result_error_observers::error() const
```

Границы Ctags · строки 72–76

```
74 Вызывает NoValuePolicy::wide_error_check(static_cast<const basic_result_error_observers &>(*this))
75 Возвращает this->_state._error
```

<a id="sym-1715343"></a>

## detail::basic_result_error_observers::error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_error_observers.hpp, строка 77 · function

```
error_type && detail::basic_result_error_observers::error()
```

Границы Ctags · строки 77–81

```
79 Вызывает NoValuePolicy::wide_error_check(static_cast<basic_result_error_observers &&>(*this))
80 Возвращает static_cast<error_type &&>(this->_state._error)
```

<a id="sym-1715344"></a>

## detail::basic_result_error_observers::error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_error_observers.hpp, строка 82 · function

```
const error_type && detail::basic_result_error_observers::error() const
```

Границы Ctags · строки 82–86

```
84 Вызывает NoValuePolicy::wide_error_check(static_cast<const basic_result_error_observers &&>(*this))
85 Возвращает static_cast<const error_type &&>(this->_state._error)
```

<a id="sym-1715345"></a>

## detail::basic_result_error_observers::assume_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_error_observers.hpp, строка 93 · function

```
void detail::basic_result_error_observers::assume_error()
```

AST · строки 93–93

```
93 Вызывает NoValuePolicy::narrow_error_check(static_cast<basic_result_error_observers &>(*this))
```

<a id="sym-1715346"></a>

## detail::basic_result_error_observers::assume_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_error_observers.hpp, строка 94 · function

```
void detail::basic_result_error_observers::assume_error() const
```

AST · строки 94–94

```
94 Вызывает NoValuePolicy::narrow_error_check(static_cast<const basic_result_error_observers &>(*this))
```

<a id="sym-1715347"></a>

## detail::basic_result_error_observers::assume_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_error_observers.hpp, строка 95 · function

```
void detail::basic_result_error_observers::assume_error()
```

AST · строки 95–95

```
95 Вызывает NoValuePolicy::narrow_error_check(static_cast<basic_result_error_observers &&>(*this))
```

<a id="sym-1715348"></a>

## detail::basic_result_error_observers::assume_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_error_observers.hpp, строка 96 · function

```
void detail::basic_result_error_observers::assume_error() const
```

AST · строки 96–96

```
96 Вызывает NoValuePolicy::narrow_error_check(static_cast<const basic_result_error_observers &&>(*this))
```

<a id="sym-1715349"></a>

## detail::basic_result_error_observers::error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_error_observers.hpp, строка 98 · function

```
void detail::basic_result_error_observers::error()
```

AST · строки 98–98

```
98 Вызывает NoValuePolicy::wide_error_check(static_cast<basic_result_error_observers &>(*this))
```

<a id="sym-1715350"></a>

## detail::basic_result_error_observers::error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_error_observers.hpp, строка 99 · function

```
void detail::basic_result_error_observers::error() const
```

AST · строки 99–99

```
99 Вызывает NoValuePolicy::wide_error_check(static_cast<const basic_result_error_observers &>(*this))
```

<a id="sym-1715351"></a>

## detail::basic_result_error_observers::error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_error_observers.hpp, строка 100 · function

```
void detail::basic_result_error_observers::error()
```

AST · строки 100–100

```
100 Вызывает NoValuePolicy::wide_error_check(static_cast<basic_result_error_observers &&>(*this))
```

<a id="sym-1715352"></a>

## detail::basic_result_error_observers::error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_error_observers.hpp, строка 101 · function

```
void detail::basic_result_error_observers::error() const
```

AST · строки 101–101

```
101 Вызывает NoValuePolicy::wide_error_check(static_cast<const basic_result_error_observers &&>(*this))
```

<a id="sym-1715353"></a>

## detail::basic_result_final::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_final.hpp, строка 56 · function

```
detail::basic_result_final::operator bool() const
```

Возвращает результат this->_state._status.have_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 56–56

```
56 Возвращает this->_state._status.have_value()
```

<a id="sym-1715354"></a>

## detail::basic_result_final::has_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_final.hpp, строка 57 · function

```
bool detail::basic_result_final::has_value() const
```

Возвращает результат this->_state._status.have_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–57

```
57 Возвращает this->_state._status.have_value()
```

<a id="sym-1715355"></a>

## detail::basic_result_final::has_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_final.hpp, строка 58 · function

```
bool detail::basic_result_final::has_error() const
```

Возвращает результат this->_state._status.have_error без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–58

```
58 Возвращает this->_state._status.have_error()
```

<a id="sym-1715356"></a>

## detail::basic_result_final::has_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_final.hpp, строка 59 · function

```
bool detail::basic_result_final::has_exception() const
```

Возвращает результат this->_state._status.have_exception без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–59

```
59 Возвращает this->_state._status.have_exception()
```

<a id="sym-1715357"></a>

## detail::basic_result_final::has_lost_consistency

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_final.hpp, строка 60 · function

```
bool detail::basic_result_final::has_lost_consistency() const
```

Возвращает результат this->_state._status.have_lost_consistency без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–60

```
60 Возвращает this->_state._status.have_lost_consistency()
```

<a id="sym-1715358"></a>

## detail::basic_result_final::has_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_final.hpp, строка 61 · function

```
bool detail::basic_result_final::has_failure() const
```

AST · строки 61–61

```
61 Возвращает this->_state._status.have_error() || this->_state._status.have_exception()
```

<a id="sym-1715359"></a>

## detail::basic_result_final::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_final.hpp, строка 81 · function

```
detail::basic_result_final::operator ==(const success_type<T> & o) const
```

AST · строки 81–89

```
84 Если (this->_state._status.have_value())
86   Возвращает this->_state._value == o.value()
88 Возвращает false
```

<a id="sym-1715360"></a>

## detail::basic_result_final::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_final.hpp, строка 90 · function

```
bool detail::basic_result_final::operator ==(const success_type<void> & o) const
```

AST · строки 90–94

```
92 Операция — (void) o
93 Возвращает this->_state._status.have_value()
```

<a id="sym-1715361"></a>

## detail::basic_result_final::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_final.hpp, строка 97 · function

```
detail::basic_result_final::operator ==(const failure_type<T,void> & o) const
```

AST · строки 97–105

```
100 Если (this->_state._status.have_error())
102   Возвращает this->_state._error == o.error()
104 Возвращает false
```

<a id="sym-1715362"></a>

## detail::basic_result_final::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_final.hpp, строка 124 · function

```
detail::basic_result_final::operator !=(const success_type<T> & o) const
```

AST · строки 124–132

```
127 Если (this->_state._status.have_value())
129   Возвращает this->_state._value != o.value()
131 Возвращает false
```

<a id="sym-1715363"></a>

## detail::basic_result_final::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_final.hpp, строка 133 · function

```
bool detail::basic_result_final::operator !=(const success_type<void> & o) const
```

AST · строки 133–137

```
135 Операция — (void) o
136 Возвращает !this->_state._status.have_value()
```

<a id="sym-1715364"></a>

## detail::basic_result_final::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_final.hpp, строка 140 · function

```
detail::basic_result_final::operator !=(const failure_type<T,void> & o) const
```

AST · строки 140–148

```
143 Если (this->_state._status.have_error())
145   Возвращает this->_state._error != o.error()
147 Возвращает true
```

<a id="sym-1715365"></a>

## detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_final.hpp, строка 150 · function

```
bool detail::operator ==(const success_type<W> & a,const basic_result_final<T,U,V> & b)
```

Результат определяет оператор == для левого операнда b и правого операнда a.

AST · строки 150–150

```
150 Возвращает b == a
```

<a id="sym-1715366"></a>

## detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_final.hpp, строка 151 · function

```
bool detail::operator ==(const failure_type<W,void> & a,const basic_result_final<T,U,V> & b)
```

Результат определяет оператор == для левого операнда b и правого операнда a.

AST · строки 151–151

```
151 Возвращает b == a
```

<a id="sym-1715367"></a>

## detail::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_final.hpp, строка 152 · function

```
bool detail::operator !=(const success_type<W> & a,const basic_result_final<T,U,V> & b)
```

Результат определяет оператор != для левого операнда b и правого операнда a.

AST · строки 152–152

```
152 Возвращает b != a
```

<a id="sym-1715368"></a>

## detail::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_final.hpp, строка 153 · function

```
bool detail::operator !=(const failure_type<W,void> & a,const basic_result_final<T,U,V> & b)
```

Результат определяет оператор != для левого операнда b и правого операнда a.

AST · строки 153–153

```
153 Возвращает b != a
```

<a id="sym-1715369"></a>

## hooks::spare_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_storage.hpp, строка 47 · prototype

```
uint16_t hooks::spare_storage(const detail::basic_result_storage<R,S,NoValuePolicy> * r)
```

[Разбор связанной реализации](symbols-1716.md#sym-1715248)

<a id="sym-1715370"></a>

## hooks::set_spare_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_storage.hpp, строка 49 · prototype

```
void hooks::set_spare_storage(detail::basic_result_storage<R,S,NoValuePolicy> * r,uint16_t v)
```

[Разбор связанной реализации](symbols-1716.md#sym-1715249)

<a id="sym-1715371"></a>

## detail::basic_result_storage::_iostreams_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_storage.hpp, строка 95 · function

```
_state_type & detail::basic_result_storage::_iostreams_state()
```

Границы Ctags · строки 95–95

```
95 Возвращает _state
```

<a id="sym-1715372"></a>

## detail::basic_result_storage::_iostreams_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_storage.hpp, строка 96 · function

```
const _state_type & detail::basic_result_storage::_iostreams_state() const
```

Границы Ctags · строки 96–96

```
96 Возвращает _state
```

<a id="sym-1715373"></a>

## detail::basic_result_storage::basic_result_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_storage.hpp, строка 99 · prototype

```
detail::basic_result_storage::basic_result_storage()
```

Явное объявление · строки 99–99

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715374"></a>

## detail::basic_result_storage::basic_result_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_storage.hpp, строка 100 · prototype

```
detail::basic_result_storage::basic_result_storage(const basic_result_storage &)
```

Явное объявление · строки 100–100

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715375"></a>

## detail::basic_result_storage::basic_result_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_storage.hpp, строка 101 · prototype

```
detail::basic_result_storage::basic_result_storage(basic_result_storage &&)
```

Явное объявление · строки 101–101

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715376"></a>

## detail::basic_result_storage::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_storage.hpp, строка 102 · prototype

```
basic_result_storage & detail::basic_result_storage::operator =(const basic_result_storage &)
```

Явное объявление · строки 102–102

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1715377"></a>

## detail::basic_result_storage::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_storage.hpp, строка 103 · prototype

```
basic_result_storage & detail::basic_result_storage::operator =(basic_result_storage &&)
```

Явное объявление · строки 103–103

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1715378"></a>

## detail::basic_result_storage::~basic_result_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_storage.hpp, строка 104 · prototype

```
detail::basic_result_storage::~basic_result_storage()
```

Явное объявление · строки 104–104

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715379"></a>

## detail::basic_result_storage::basic_result_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_storage.hpp, строка 107 · function

```
detail::basic_result_storage::basic_result_storage(in_place_type_t<_value_type> _,Args &&...args)
```

AST · строки 107–111

```
109 Инициализирует — : _state{_, static_cast<Args &&>(args)...}
110 Пустое тело функции.
```

<a id="sym-1715380"></a>

## detail::basic_result_storage::basic_result_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_storage.hpp, строка 113 · function

```
detail::basic_result_storage::basic_result_storage(in_place_type_t<_value_type> _,std::initializer_list<U> il,Args &&...args)
```

AST · строки 113–117

```
115 Инициализирует — : _state{_, il, static_cast<Args &&>(args)...}
116 Пустое тело функции.
```

<a id="sym-1715381"></a>

## detail::basic_result_storage::basic_result_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_storage.hpp, строка 119 · function

```
detail::basic_result_storage::basic_result_storage(in_place_type_t<_error_type> _,Args &&...args)
```

AST · строки 119–123

```
121 Инициализирует — : _state{_, static_cast<Args &&>(args)...}
122 Пустое тело функции.
```

<a id="sym-1715382"></a>

## detail::basic_result_storage::basic_result_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_storage.hpp, строка 125 · function

```
detail::basic_result_storage::basic_result_storage(in_place_type_t<_error_type> _,std::initializer_list<U> il,Args &&...args)
```

AST · строки 125–129

```
127 Инициализирует — : _state{_, il, static_cast<Args &&>(args)...}
128 Пустое тело функции.
```

<a id="sym-1715383"></a>

## detail::basic_result_storage::basic_result_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_storage.hpp, строка 135 · function

```
detail::basic_result_storage::basic_result_storage(compatible_conversion_tag,const basic_result_storage<T,U,V> & o)
```

AST · строки 135–139

```
137 Инициализирует — : _state(o._state)
138 Пустое тело функции.
```

<a id="sym-1715384"></a>

## detail::basic_result_storage::basic_result_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_storage.hpp, строка 141 · function

```
detail::basic_result_storage::basic_result_storage(compatible_conversion_tag,basic_result_storage<T,U,V> && o)
```

AST · строки 141–145

```
143 Инициализирует — : _state(static_cast<decltype(o._state) &&>(o._state))
144 Пустое тело функции.
```

<a id="sym-1715385"></a>

## detail::basic_result_storage::basic_result_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_storage.hpp, строка 151 · function

```
detail::basic_result_storage::basic_result_storage(make_error_code_compatible_conversion_tag,const basic_result_storage<T,U,V> & o)
```

AST · строки 151–156

```
153 Инициализирует — : _state(o._state._status.have_value() ? _state_type(in_place_type<_value_type>, o._state._value) : _state_type(in_place_type<_error_type>, make_error_code(o._state._error)))
155 Пустое тело функции.
```

<a id="sym-1715386"></a>

## detail::basic_result_storage::basic_result_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_storage.hpp, строка 158 · function

```
detail::basic_result_storage::basic_result_storage(make_error_code_compatible_conversion_tag,basic_result_storage<T,U,V> && o)
```

AST · строки 158–163

```
160 Инициализирует — : _state(o._state._status.have_value() ? _state_type(in_place_type<_value_type>, static_cast<T &&>(o._state._value)) : _state_type(in_place_type<_error_type>, make_error_code(static_cast<U &&>(o._state._error))))
162 Пустое тело функции.
```

<a id="sym-1715387"></a>

## detail::basic_result_storage::basic_result_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_storage.hpp, строка 169 · function

```
detail::basic_result_storage::basic_result_storage(make_exception_ptr_compatible_conversion_tag,const basic_result_storage<T,U,V> & o)
```

AST · строки 169–174

```
171 Инициализирует — : _state(o._state._status.have_value() ? _state_type(in_place_type<_value_type>, o._state._value) : _state_type(in_place_type<_error_type>, make_exception_ptr(o._state._error)))
173 Пустое тело функции.
```

<a id="sym-1715388"></a>

## detail::basic_result_storage::basic_result_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_storage.hpp, строка 176 · function

```
detail::basic_result_storage::basic_result_storage(make_exception_ptr_compatible_conversion_tag,basic_result_storage<T,U,V> && o)
```

AST · строки 176–181

```
178 Инициализирует — : _state(o._state._status.have_value() ? _state_type(in_place_type<_value_type>, static_cast<T &&>(o._state._value)) : _state_type(in_place_type<_error_type>, make_exception_ptr(static_cast<U &&>(o._state._error))))
180 Пустое тело функции.
```

<a id="sym-1715389"></a>

## detail::basic_result_value_observers::assume_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_value_observers.hpp, строка 46 · function

```
value_type & detail::basic_result_value_observers::assume_value()
```

Границы Ctags · строки 46–50

```
48 Вызывает NoValuePolicy::narrow_value_check(static_cast<basic_result_value_observers &>(*this))
49 Возвращает this->_state._value
```

<a id="sym-1715390"></a>

## detail::basic_result_value_observers::assume_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_value_observers.hpp, строка 51 · function

```
const value_type & detail::basic_result_value_observers::assume_value() const
```

Границы Ctags · строки 51–55

```
53 Вызывает NoValuePolicy::narrow_value_check(static_cast<const basic_result_value_observers &>(*this))
54 Возвращает this->_state._value
```

<a id="sym-1715391"></a>

## detail::basic_result_value_observers::assume_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_value_observers.hpp, строка 56 · function

```
value_type && detail::basic_result_value_observers::assume_value()
```

Границы Ctags · строки 56–60

```
58 Вызывает NoValuePolicy::narrow_value_check(static_cast<basic_result_value_observers &&>(*this))
59 Возвращает static_cast<value_type &&>(this->_state._value)
```

<a id="sym-1715392"></a>

## detail::basic_result_value_observers::assume_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_value_observers.hpp, строка 61 · function

```
const value_type && detail::basic_result_value_observers::assume_value() const
```

Границы Ctags · строки 61–65

```
63 Вызывает NoValuePolicy::narrow_value_check(static_cast<const basic_result_value_observers &&>(*this))
64 Возвращает static_cast<const value_type &&>(this->_state._value)
```

<a id="sym-1715393"></a>

## detail::basic_result_value_observers::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_value_observers.hpp, строка 67 · function

```
value_type & detail::basic_result_value_observers::value()
```

Границы Ctags · строки 67–71

```
69 Вызывает NoValuePolicy::wide_value_check(static_cast<basic_result_value_observers &>(*this))
70 Возвращает this->_state._value
```

<a id="sym-1715394"></a>

## detail::basic_result_value_observers::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_value_observers.hpp, строка 72 · function

```
const value_type & detail::basic_result_value_observers::value() const
```

Границы Ctags · строки 72–76

```
74 Вызывает NoValuePolicy::wide_value_check(static_cast<const basic_result_value_observers &>(*this))
75 Возвращает this->_state._value
```

<a id="sym-1715395"></a>

## detail::basic_result_value_observers::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_value_observers.hpp, строка 77 · function

```
value_type && detail::basic_result_value_observers::value()
```

Границы Ctags · строки 77–81

```
79 Вызывает NoValuePolicy::wide_value_check(static_cast<basic_result_value_observers &&>(*this))
80 Возвращает static_cast<value_type &&>(this->_state._value)
```

<a id="sym-1715396"></a>

## detail::basic_result_value_observers::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_value_observers.hpp, строка 82 · function

```
const value_type && detail::basic_result_value_observers::value() const
```

Границы Ctags · строки 82–86

```
84 Вызывает NoValuePolicy::wide_value_check(static_cast<const basic_result_value_observers &&>(*this))
85 Возвращает static_cast<const value_type &&>(this->_state._value)
```

<a id="sym-1715397"></a>

## detail::basic_result_value_observers::assume_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_value_observers.hpp, строка 93 · function

```
void detail::basic_result_value_observers::assume_value()
```

AST · строки 93–93

```
93 Вызывает NoValuePolicy::narrow_value_check(static_cast<basic_result_value_observers &>(*this))
```

<a id="sym-1715398"></a>

## detail::basic_result_value_observers::assume_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_value_observers.hpp, строка 94 · function

```
void detail::basic_result_value_observers::assume_value() const
```

AST · строки 94–94

```
94 Вызывает NoValuePolicy::narrow_value_check(static_cast<const basic_result_value_observers &>(*this))
```

<a id="sym-1715399"></a>

## detail::basic_result_value_observers::assume_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_value_observers.hpp, строка 95 · function

```
void detail::basic_result_value_observers::assume_value()
```

AST · строки 95–95

```
95 Вызывает NoValuePolicy::narrow_value_check(static_cast<basic_result_value_observers &&>(*this))
```

<a id="sym-1715400"></a>

## detail::basic_result_value_observers::assume_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_value_observers.hpp, строка 96 · function

```
void detail::basic_result_value_observers::assume_value() const
```

AST · строки 96–96

```
96 Вызывает NoValuePolicy::narrow_value_check(static_cast<const basic_result_value_observers &&>(*this))
```

<a id="sym-1715401"></a>

## detail::basic_result_value_observers::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_value_observers.hpp, строка 98 · function

```
void detail::basic_result_value_observers::value()
```

AST · строки 98–98

```
98 Вызывает NoValuePolicy::wide_value_check(static_cast<basic_result_value_observers &>(*this))
```

<a id="sym-1715402"></a>

## detail::basic_result_value_observers::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_value_observers.hpp, строка 99 · function

```
void detail::basic_result_value_observers::value() const
```

AST · строки 99–99

```
99 Вызывает NoValuePolicy::wide_value_check(static_cast<const basic_result_value_observers &>(*this))
```

<a id="sym-1715403"></a>

## detail::basic_result_value_observers::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_value_observers.hpp, строка 100 · function

```
void detail::basic_result_value_observers::value()
```

AST · строки 100–100

```
100 Вызывает NoValuePolicy::wide_value_check(static_cast<basic_result_value_observers &&>(*this))
```

<a id="sym-1715404"></a>

## detail::basic_result_value_observers::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/basic_result_value_observers.hpp, строка 101 · function

```
void detail::basic_result_value_observers::value() const
```

AST · строки 101–101

```
101 Вызывает NoValuePolicy::wide_value_check(static_cast<const basic_result_value_observers &&>(*this))
```

<a id="sym-1715405"></a>

## awaitables::detail::extract_error_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 120 · function

```
type_found<U> awaitables::detail::extract_error_type(int)
```

AST · строки 120–123

```
122 Возвращает {}
```

<a id="sym-1715406"></a>

## awaitables::detail::extract_error_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 124 · function

```
type_found<error_type_not_found> awaitables::detail::extract_error_type(...)
```

AST · строки 124–127

```
126 Возвращает {}
```

<a id="sym-1715407"></a>

## awaitables::detail::extract_exception_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 128 · function

```
type_found<U> awaitables::detail::extract_exception_type(int)
```

AST · строки 128–131

```
130 Возвращает {}
```

<a id="sym-1715408"></a>

## awaitables::detail::extract_exception_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 132 · function

```
type_found<exception_type_not_found> awaitables::detail::extract_exception_type(...)
```

AST · строки 132–135

```
134 Возвращает {}
```

<a id="sym-1715409"></a>

## awaitables::detail::BOOST_OUTCOME_TEMPLATE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 137 · function

```
awaitables::detail::BOOST_OUTCOME_TEMPLATE(class T,class U)
```

Границы Ctags · строки 137–143

```
141 Операция — new(result) U(static_cast<T &&>(e))
142 Возвращает true
```

<a id="sym-1715410"></a>

## awaitables::detail::try_set_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 144 · function

```
bool awaitables::detail::try_set_error(T &&,...)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 144–147

```
146 Возвращает false
```

<a id="sym-1715411"></a>

## awaitables::detail::BOOST_OUTCOME_TEMPLATE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 148 · function

```
awaitables::detail::BOOST_OUTCOME_TEMPLATE(class T,class U)
```

Границы Ctags · строки 148–153

```
152 Операция — new(result) U(e)
```

<a id="sym-1715412"></a>

## awaitables::detail::set_or_rethrow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 154 · function

```
void awaitables::detail::set_or_rethrow(T & e,...)
```

Передаёт управление rethrow_exception с аргументами e. Сам вызов записан как отдельная инструкция.

AST · строки 154–157

```
156 Вызывает rethrow_exception(e)
```

<a id="sym-1715413"></a>

## awaitables::detail::fake_atomic::fake_atomic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 163 · function

```
awaitables::detail::fake_atomic::fake_atomic(T v)
```

AST · строки 163–166

```
164 Инициализирует — : _v(v)
165 Пустое тело функции.
```

<a id="sym-1715414"></a>

## awaitables::detail::fake_atomic::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 167 · function

```
T awaitables::detail::fake_atomic::load(std::memory_order)
```

AST · строки 167–167

```
167 Возвращает _v
```

<a id="sym-1715415"></a>

## awaitables::detail::fake_atomic::store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 168 · function

```
void awaitables::detail::fake_atomic::store(T v,std::memory_order)
```

Выполняет присваивание _v из v. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 168–168

```
168 Записывает в _v значение v
```

<a id="sym-1715416"></a>

## awaitables::detail::fake_atomic::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 169 · function

```
bool awaitables::detail::fake_atomic::compare_exchange_strong(T & expected,T v,std::memory_order,std::memory_order)
```

AST · строки 169–177

```
171 Если (_v == expected)
173   Записывает в _v значение v
174   Возвращает true
176 Возвращает false
```

<a id="sym-1715417"></a>

## awaitables::detail::outcome_promise_type::outcome_promise_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 196 · function

```
awaitables::detail::outcome_promise_type::outcome_promise_type()
```

Передаёт управление BOOST_OUTCOME_V2_AWAITABLES_DEBUG_PRINTER с аргументами this << " promise constructed". Сам вызов записан как отдельная инструкция.

AST · строки 196–196

```
196 Вызывает BOOST_OUTCOME_V2_AWAITABLES_DEBUG_PRINTER(this << " promise constructed")
```

<a id="sym-1715418"></a>

## awaitables::detail::outcome_promise_type::outcome_promise_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 197 · prototype

```
awaitables::detail::outcome_promise_type::outcome_promise_type(const outcome_promise_type &)
```

Явное объявление · строки 197–197

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1715419"></a>

## awaitables::detail::outcome_promise_type::outcome_promise_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 198 · prototype

```
awaitables::detail::outcome_promise_type::outcome_promise_type(outcome_promise_type &&)
```

Явное объявление · строки 198–198

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1715420"></a>

## awaitables::detail::outcome_promise_type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 199 · prototype

```
outcome_promise_type & awaitables::detail::outcome_promise_type::operator =(const outcome_promise_type &)
```

Явное объявление · строки 199–199

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1715421"></a>

## awaitables::detail::outcome_promise_type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 200 · prototype

```
outcome_promise_type & awaitables::detail::outcome_promise_type::operator =(outcome_promise_type &&)
```

Явное объявление · строки 200–200

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1715422"></a>

## awaitables::detail::outcome_promise_type::~outcome_promise_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 201 · function

```
awaitables::detail::outcome_promise_type::~outcome_promise_type()
```

AST · строки 201–208

```
203 Вызывает BOOST_OUTCOME_V2_AWAITABLES_DEBUG_PRINTER(this << " promise destructs")
204 Если (result_set.load(std::memory_order_acquire))
206   Вызывает result.~container_type()
```

<a id="sym-1715423"></a>

## awaitables::detail::outcome_promise_type::get_return_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 209 · function

```
auto awaitables::detail::outcome_promise_type::get_return_object()
```

AST · строки 209–213

```
211 Вызывает BOOST_OUTCOME_V2_AWAITABLES_DEBUG_PRINTER(this << " promise returns awaitable")
212 Возвращает Awaitable{*this}
```

<a id="sym-1715424"></a>

## awaitables::detail::outcome_promise_type::return_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 214 · function

```
void awaitables::detail::outcome_promise_type::return_value(container_type && value)
```

AST · строки 214–224

```
216 Вызывает BOOST_OUTCOME_V2_AWAITABLES_DEBUG_PRINTER(this << " promise returns value")
217 Вызывает BOOST_OUTCOME_ASSERT(!result_set.load(std::memory_order_acquire))
218 Если (result_set.load(std::memory_order_acquire))
220   Вызывает result.~container_type()
222 Операция — new(&result) container_type(static_cast<container_type &&>(value))
223 Вызывает result_set.store(true, std::memory_order_release)
```

<a id="sym-1715425"></a>

## awaitables::detail::outcome_promise_type::return_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 225 · function

```
void awaitables::detail::outcome_promise_type::return_value(const container_type & value)
```

AST · строки 225–235

```
227 Вызывает BOOST_OUTCOME_V2_AWAITABLES_DEBUG_PRINTER(this << " promise returns value")
228 Вызывает BOOST_OUTCOME_ASSERT(!result_set.load(std::memory_order_acquire))
229 Если (result_set.load(std::memory_order_acquire))
231   Вызывает result.~container_type()
233 Операция — new(&result) container_type(value)
234 Вызывает result_set.store(true, std::memory_order_release)
```

<a id="sym-1715426"></a>

## awaitables::detail::outcome_promise_type::unhandled_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 236 · function

```
void awaitables::detail::outcome_promise_type::unhandled_exception()
```

AST · строки 236–256

```
238 Вызывает BOOST_OUTCOME_V2_AWAITABLES_DEBUG_PRINTER(this << " promise unhandled exception")
239 Вызывает BOOST_OUTCOME_ASSERT(!result_set.load(std::memory_order_acquire))
240 Если (result_set.load(std::memory_order_acquire))
242   Вызывает result.~container_type()
244 Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
245   Объявляет — auto e = std::current_exception();
246   Объявляет — auto ec = detail::error_from_exception(static_cast<decltype(e) &&>(e), {});
248   Если (!detail::error_is_set(ec) || !detail::try_set_error(static_cast<decltype(ec) &&>(ec), &result))
250     Вызывает detail::set_or_rethrow(e, &result)
252   Ветка препроцессора — #else
253     Вызывает std::terminate()
255 Вызывает result_set.store(true, std::memory_order_release)
```

<a id="sym-1715427"></a>

## awaitables::detail::outcome_promise_type::initial_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 257 · function

```
auto awaitables::detail::outcome_promise_type::initial_suspend()
```

AST · строки 257–267

```
259 Вызывает BOOST_OUTCOME_V2_AWAITABLES_DEBUG_PRINTER(this << " promise initial suspend = " << suspend_initial)
260 Операция — struct awaiter { constexpr bool await_ready() noexcept { return !suspend_initial; } void await_resume() noexcept {} void await_suspend(coroutine_handle<> /*unused*/) noexcept {} }
266 Возвращает awaiter{}
```

<a id="sym-1715428"></a>

## awaitables::detail::outcome_promise_type::initial_suspend::awaiter::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 262 · function

```
bool awaitables::detail::outcome_promise_type::initial_suspend::awaiter::await_ready()
```

Возвращает результат применения оператора ! к suspend_initial.

AST · строки 262–262

```
262 Возвращает !suspend_initial
```

<a id="sym-1715429"></a>

## awaitables::detail::outcome_promise_type::initial_suspend::awaiter::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 263 · function

```
void awaitables::detail::outcome_promise_type::initial_suspend::awaiter::await_resume()
```

AST · строки 263–263

```
263 Пустое тело функции.
```

<a id="sym-1715430"></a>

## awaitables::detail::outcome_promise_type::initial_suspend::awaiter::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 264 · function

```
void awaitables::detail::outcome_promise_type::initial_suspend::awaiter::await_suspend(coroutine_handle<>)
```

AST · строки 264–264

```
264 Пустое тело функции.
```

<a id="sym-1715431"></a>

## awaitables::detail::outcome_promise_type::final_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 268 · function

```
auto awaitables::detail::outcome_promise_type::final_suspend()
```

AST · строки 268–305

```
270 Операция — struct awaiter { // If we don't force a final suspend, promise will get deleted before awaitable // TODO: Implement detachable awaitables constexpr bool await_ready() noexcept { return false; } void await_resume() noexcept {} #if BOOST_OUTCOME_HAVE_NOOP_COROUTINE coroutine_handle<> await_suspend(coroutine_handle<outcome_promise_type> self) noexcept { if(self.promise().continuation) { BOOST_OUTCOME_V2_AWAITABLES_DEBUG_PRINTER(&self.promise() << " promise final suspend will resume coroutine " << self.promise().continuation.address()); } else { BOOST_OUTCOME_V2_AWAITABLES_DEBUG_PRINTER(&self.promise() << " promise final suspend will exit"); } return self.promise().continuation ? self.promise().continuation : noop_coroutine(); } #else void await_suspend(coroutine_handle<outcome_promise_type> self) { if(self.promise().continuation) { BOOST_OUTCOME_V2_AWAITABLES_DEBUG_PRINTER(&self.promise() << " promise final suspend will resume coroutine " << self.promise().continuation.address()); return self.promise().continuation.resume(); } else { BOOST_OUTCOME_V2_AWAITABLES_DEBUG_PRINTER(&self.promise() << " promise final suspend will exit"); } } #endif }
304 Возвращает awaiter{}
```

<a id="sym-1715432"></a>

## awaitables::detail::outcome_promise_type::final_suspend::awaiter::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 274 · function

```
bool awaitables::detail::outcome_promise_type::final_suspend::awaiter::await_ready()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 274–274

```
274 Возвращает false
```

<a id="sym-1715433"></a>

## awaitables::detail::outcome_promise_type::final_suspend::awaiter::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 275 · function

```
void awaitables::detail::outcome_promise_type::final_suspend::awaiter::await_resume()
```

AST · строки 275–275

```
275 Пустое тело функции.
```

<a id="sym-1715434"></a>

## awaitables::detail::outcome_promise_type::final_suspend::awaiter::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 277 · function

```
coroutine_handle<> awaitables::detail::outcome_promise_type::final_suspend::awaiter::await_suspend(coroutine_handle<outcome_promise_type> self)
```

AST · строки 277–288

```
279 Если (self.promise().continuation)
281   Вызывает BOOST_OUTCOME_V2_AWAITABLES_DEBUG_PRINTER(&self.promise() << " promise final suspend will resume coroutine " << self.promise().continuation.address())
283 Иначе
285   Вызывает BOOST_OUTCOME_V2_AWAITABLES_DEBUG_PRINTER(&self.promise() << " promise final suspend will exit")
287 Возвращает self.promise().continuation ? self.promise().continuation : noop_coroutine()
```

<a id="sym-1715435"></a>

## awaitables::detail::outcome_promise_type::final_suspend::awaiter::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 290 · function

```
void awaitables::detail::outcome_promise_type::final_suspend::awaiter::await_suspend(coroutine_handle<outcome_promise_type> self)
```

AST · строки 290–301

```
292 Если (self.promise().continuation)
294   Вызывает BOOST_OUTCOME_V2_AWAITABLES_DEBUG_PRINTER(&self.promise() << " promise final suspend will resume coroutine " << self.promise().continuation.address())
295   Возвращает self.promise().continuation.resume()
297 Иначе
299   Вызывает BOOST_OUTCOME_V2_AWAITABLES_DEBUG_PRINTER(&self.promise() << " promise final suspend will exit")
```

<a id="sym-1715436"></a>

## awaitables::detail::outcome_promise_type::outcome_promise_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 317 · function

```
awaitables::detail::outcome_promise_type::outcome_promise_type()
```

Передаёт управление BOOST_OUTCOME_V2_AWAITABLES_DEBUG_PRINTER с аргументами this << " promise constructed". Сам вызов записан как отдельная инструкция.

AST · строки 317–317

```
317 Вызывает BOOST_OUTCOME_V2_AWAITABLES_DEBUG_PRINTER(this << " promise constructed")
```

<a id="sym-1715437"></a>

## awaitables::detail::outcome_promise_type::outcome_promise_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 318 · prototype

```
awaitables::detail::outcome_promise_type::outcome_promise_type(const outcome_promise_type &)
```

Явное объявление · строки 318–318

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1715438"></a>

## awaitables::detail::outcome_promise_type::outcome_promise_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 319 · prototype

```
awaitables::detail::outcome_promise_type::outcome_promise_type(outcome_promise_type &&)
```

Явное объявление · строки 319–319

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1715439"></a>

## awaitables::detail::outcome_promise_type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 320 · prototype

```
outcome_promise_type & awaitables::detail::outcome_promise_type::operator =(const outcome_promise_type &)
```

Явное объявление · строки 320–320

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1715440"></a>

## awaitables::detail::outcome_promise_type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 321 · prototype

```
outcome_promise_type & awaitables::detail::outcome_promise_type::operator =(outcome_promise_type &&)
```

Явное объявление · строки 321–321

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1715441"></a>

## awaitables::detail::outcome_promise_type::~outcome_promise_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 322 · prototype

```
awaitables::detail::outcome_promise_type::~outcome_promise_type()
```

[Разбор связанной реализации](symbols-1716.md#sym-1715422)

<a id="sym-1715442"></a>

## awaitables::detail::outcome_promise_type::get_return_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 323 · function

```
auto awaitables::detail::outcome_promise_type::get_return_object()
```

AST · строки 323–327

```
325 Вызывает BOOST_OUTCOME_V2_AWAITABLES_DEBUG_PRINTER(this << " promise returns awaitable")
326 Возвращает Awaitable{*this}
```

<a id="sym-1715443"></a>

## awaitables::detail::outcome_promise_type::return_void

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 328 · function

```
void awaitables::detail::outcome_promise_type::return_void()
```

AST · строки 328–333

```
330 Вызывает BOOST_OUTCOME_V2_AWAITABLES_DEBUG_PRINTER(this << " promise returns void")
331 Вызывает BOOST_OUTCOME_ASSERT(!result_set.load(std::memory_order_acquire))
332 Вызывает result_set.store(true, std::memory_order_release)
```

<a id="sym-1715444"></a>

## awaitables::detail::outcome_promise_type::unhandled_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 334 · function

```
void awaitables::detail::outcome_promise_type::unhandled_exception()
```

AST · строки 334–339

```
336 Вызывает BOOST_OUTCOME_V2_AWAITABLES_DEBUG_PRINTER(this << " promise unhandled exception")
337 Вызывает BOOST_OUTCOME_ASSERT(!result_set.load(std::memory_order_acquire))
338 Вызывает std::rethrow_exception(std::current_exception())
```

<a id="sym-1715445"></a>

## awaitables::detail::outcome_promise_type::initial_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 340 · function

```
auto awaitables::detail::outcome_promise_type::initial_suspend()
```

AST · строки 340–350

```
342 Вызывает BOOST_OUTCOME_V2_AWAITABLES_DEBUG_PRINTER(this << " promise initial suspend = " << suspend_initial)
343 Операция — struct awaiter { constexpr bool await_ready() noexcept { return !suspend_initial; } void await_resume() noexcept {} void await_suspend(coroutine_handle<> /*unused*/) noexcept {} }
349 Возвращает awaiter{}
```

<a id="sym-1715446"></a>

## awaitables::detail::outcome_promise_type::initial_suspend::awaiter::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 345 · function

```
bool awaitables::detail::outcome_promise_type::initial_suspend::awaiter::await_ready()
```

Возвращает результат применения оператора ! к suspend_initial.

AST · строки 345–345

```
345 Возвращает !suspend_initial
```

<a id="sym-1715447"></a>

## awaitables::detail::outcome_promise_type::initial_suspend::awaiter::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 346 · function

```
void awaitables::detail::outcome_promise_type::initial_suspend::awaiter::await_resume()
```

AST · строки 346–346

```
346 Пустое тело функции.
```

<a id="sym-1715448"></a>

## awaitables::detail::outcome_promise_type::initial_suspend::awaiter::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 347 · function

```
void awaitables::detail::outcome_promise_type::initial_suspend::awaiter::await_suspend(coroutine_handle<>)
```

AST · строки 347–347

```
347 Пустое тело функции.
```

<a id="sym-1715449"></a>

## awaitables::detail::outcome_promise_type::final_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 351 · function

```
auto awaitables::detail::outcome_promise_type::final_suspend()
```

AST · строки 351–388

```
353 Операция — struct awaiter { // If we don't force a final suspend, promise will get deleted before awaitable // TODO: Implement detachable awaitables constexpr bool await_ready() noexcept { return false; } void await_resume() noexcept {} #if BOOST_OUTCOME_HAVE_NOOP_COROUTINE coroutine_handle<> await_suspend(coroutine_handle<outcome_promise_type> self) noexcept { if(self.promise().continuation) { BOOST_OUTCOME_V2_AWAITABLES_DEBUG_PRINTER(&self.promise() << " promise final suspend will resume coroutine " << self.promise().continuation.address()); } else { BOOST_OUTCOME_V2_AWAITABLES_DEBUG_PRINTER(&self.promise() << " promise final suspend will exit"); } return self.promise().continuation ? self.promise().continuation : noop_coroutine(); } #else void await_suspend(coroutine_handle<outcome_promise_type> self) { if(self.promise().continuation) { BOOST_OUTCOME_V2_AWAITABLES_DEBUG_PRINTER(&self.promise() << " promise final suspend will resume coroutine " << self.promise().continuation.address()); return self.promise().continuation.resume(); } else { BOOST_OUTCOME_V2_AWAITABLES_DEBUG_PRINTER(&self.promise() << " promise final suspend will exit"); } } #endif }
387 Возвращает awaiter{}
```

<a id="sym-1715450"></a>

## awaitables::detail::outcome_promise_type::final_suspend::awaiter::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 357 · function

```
bool awaitables::detail::outcome_promise_type::final_suspend::awaiter::await_ready()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 357–357

```
357 Возвращает false
```

<a id="sym-1715451"></a>

## awaitables::detail::outcome_promise_type::final_suspend::awaiter::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 358 · function

```
void awaitables::detail::outcome_promise_type::final_suspend::awaiter::await_resume()
```

AST · строки 358–358

```
358 Пустое тело функции.
```

<a id="sym-1715452"></a>

## awaitables::detail::outcome_promise_type::final_suspend::awaiter::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 360 · function

```
coroutine_handle<> awaitables::detail::outcome_promise_type::final_suspend::awaiter::await_suspend(coroutine_handle<outcome_promise_type> self)
```

AST · строки 360–371

```
362 Если (self.promise().continuation)
364   Вызывает BOOST_OUTCOME_V2_AWAITABLES_DEBUG_PRINTER(&self.promise() << " promise final suspend will resume coroutine " << self.promise().continuation.address())
366 Иначе
368   Вызывает BOOST_OUTCOME_V2_AWAITABLES_DEBUG_PRINTER(&self.promise() << " promise final suspend will exit")
370 Возвращает self.promise().continuation ? self.promise().continuation : noop_coroutine()
```

<a id="sym-1715453"></a>

## awaitables::detail::outcome_promise_type::final_suspend::awaiter::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 373 · function

```
void awaitables::detail::outcome_promise_type::final_suspend::awaiter::await_suspend(coroutine_handle<outcome_promise_type> self)
```

AST · строки 373–384

```
375 Если (self.promise().continuation)
377   Вызывает BOOST_OUTCOME_V2_AWAITABLES_DEBUG_PRINTER(&self.promise() << " promise final suspend will resume coroutine " << self.promise().continuation.address())
378   Возвращает self.promise().continuation.resume()
380 Иначе
382   Вызывает BOOST_OUTCOME_V2_AWAITABLES_DEBUG_PRINTER(&self.promise() << " promise final suspend will exit")
```

<a id="sym-1715454"></a>

## awaitables::detail::move_result_from_promise_if_not_void

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 391 · function

```
auto awaitables::detail::move_result_from_promise_if_not_void(outcome_promise_type<Awaitable,suspend_initial,use_atomic,false> & p)
```

AST · строки 391–394

```
393 Возвращает static_cast<typename Awaitable::container_type &&>(p.result)
```

<a id="sym-1715455"></a>

## awaitables::detail::move_result_from_promise_if_not_void

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 396 · function

```
void awaitables::detail::move_result_from_promise_if_not_void(outcome_promise_type<Awaitable,suspend_initial,use_atomic,true> &)
```

AST · строки 396–398

```
397 Пустое тело функции.
```

<a id="sym-1715456"></a>

## awaitables::detail::awaitable::awaitable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 408 · function

```
awaitables::detail::awaitable::awaitable(awaitable && o)
```

AST · строки 408–412

```
409 Инициализирует — : _h(static_cast<coroutine_handle<promise_type> &&>(o._h))
411 Записывает в o._h значение nullptr
```

<a id="sym-1715457"></a>

## awaitables::detail::awaitable::awaitable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 413 · prototype

```
awaitables::detail::awaitable::awaitable(const awaitable & o)
```

Явное объявление · строки 413–413

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1715458"></a>

## awaitables::detail::awaitable::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 414 · prototype

```
awaitable & awaitables::detail::awaitable::operator =(awaitable &&)
```

Явное объявление · строки 414–414

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1715459"></a>

## awaitables::detail::awaitable::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 415 · prototype

```
awaitable & awaitables::detail::awaitable::operator =(const awaitable &)
```

Явное объявление · строки 415–415

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1715460"></a>

## awaitables::detail::awaitable::~awaitable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 416 · function

```
awaitables::detail::awaitable::~awaitable()
```

AST · строки 416–423

```
418 Вызывает BOOST_OUTCOME_V2_AWAITABLES_DEBUG_PRINTER(&_h.promise() << " awaitable destructs")
419 Если (_h)
421   Вызывает _h.destroy()
```

<a id="sym-1715461"></a>

## awaitables::detail::awaitable::awaitable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 424 · function

```
awaitables::detail::awaitable::awaitable(promise_type & p)
```

AST · строки 424–429

```
425 Инициализирует — : _h(coroutine_handle<promise_type>::from_promise(p))
427 Вызывает BOOST_OUTCOME_V2_AWAITABLES_DEBUG_PRINTER(&_h.promise() << " awaitable constructs for coroutine " << _h.address() << " shall resume on first suspend = " << promise_type::is_initially_suspended)
```

<a id="sym-1715462"></a>

## awaitables::detail::awaitable::valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 430 · function

```
bool awaitables::detail::awaitable::valid() const
```

Результат определяет оператор != для левого операнда _h и правого операнда nullptr.

AST · строки 430–430

```
430 Возвращает _h != nullptr
```

<a id="sym-1715463"></a>

## awaitables::detail::awaitable::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 431 · function

```
bool awaitables::detail::awaitable::await_ready()
```

AST · строки 431–435

```
433 Вызывает BOOST_OUTCOME_V2_AWAITABLES_DEBUG_PRINTER(&_h.promise() << " await_ready = " << _h.promise().result_set.load(std::memory_order_acquire))
434 Возвращает _h.promise().result_set.load(std::memory_order_acquire)
```

<a id="sym-1715464"></a>

## awaitables::detail::awaitable::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 436 · function

```
container_type awaitables::detail::awaitable::await_resume()
```

AST · строки 436–445

```
438 Вызывает BOOST_OUTCOME_V2_AWAITABLES_DEBUG_PRINTER(&_h.promise() << " await_resume")
439 Вызывает BOOST_OUTCOME_ASSERT(_h.promise().result_set.load(std::memory_order_acquire))
440 Если (!_h.promise().result_set.load(std::memory_order_acquire))
442   Вызывает std::terminate()
444 Возвращает detail::move_result_from_promise_if_not_void(_h.promise())
```

<a id="sym-1715465"></a>

## awaitables::detail::awaitable::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 447 · function

```
coroutine_handle<> awaitables::detail::awaitable::await_suspend(coroutine_handle<> cont)
```

AST · строки 447–460

```
449 Вызывает BOOST_OUTCOME_V2_AWAITABLES_DEBUG_PRINTER(&_h.promise() << " await_suspend suspends coroutine " << cont.address())
450 Объявляет — auto &p = _h.promise();
451 Записывает в p.continuation значение cont
452 Объявляет — bool expected = true;
453 Если (p.pending_first_resumption.compare_exchange_strong(expected, false, std::memory_order_acq_rel, std::memory_order_relaxed))
455   Вызывает BOOST_OUTCOME_V2_AWAITABLES_DEBUG_PRINTER(&_h.promise() << " await_suspend does one time first resumption of initially suspended coroutine " << _h.address())
457   Возвращает _h
459 Возвращает noop_coroutine()
```

<a id="sym-1715466"></a>

## awaitables::detail::awaitable::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 462 · function

```
void awaitables::detail::awaitable::await_suspend(coroutine_handle<> cont)
```

AST · строки 462–474

```
464 Вызывает BOOST_OUTCOME_V2_AWAITABLES_DEBUG_PRINTER(&_h.promise() << " await_suspend suspends coroutine " << cont.address())
465 Объявляет — auto &p = _h.promise();
466 Записывает в p.continuation значение cont
467 Объявляет — bool expected = true;
468 Если (p.pending_first_resumption.compare_exchange_strong(expected, false, std::memory_order_acq_rel, std::memory_order_relaxed))
470   Вызывает BOOST_OUTCOME_V2_AWAITABLES_DEBUG_PRINTER(&_h.promise() << " await_suspend does one time first resumption of initially suspended coroutine " << _h.address())
472   Вызывает _h.resume()
```

<a id="sym-1715467"></a>

## awaitables::detail::generator::promise_type::promise_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 496 · function

```
awaitables::detail::generator::promise_type::promise_type()
```

AST · строки 496–496

```
496 Пустое тело функции.
```

<a id="sym-1715468"></a>

## awaitables::detail::generator::promise_type::promise_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 497 · prototype

```
awaitables::detail::generator::promise_type::promise_type(const promise_type &)
```

Явное объявление · строки 497–497

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1715469"></a>

## awaitables::detail::generator::promise_type::promise_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 498 · prototype

```
awaitables::detail::generator::promise_type::promise_type(promise_type &&)
```

Явное объявление · строки 498–498

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1715470"></a>

## awaitables::detail::generator::promise_type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 499 · prototype

```
promise_type & awaitables::detail::generator::promise_type::operator =(const promise_type &)
```

Явное объявление · строки 499–499

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1715471"></a>

## awaitables::detail::generator::promise_type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 500 · prototype

```
promise_type & awaitables::detail::generator::promise_type::operator =(promise_type &&)
```

Явное объявление · строки 500–500

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1715472"></a>

## awaitables::detail::generator::promise_type::~promise_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 501 · function

```
awaitables::detail::generator::promise_type::~promise_type()
```

AST · строки 501–507

```
503 Если (result_set.load(std::memory_order_acquire) == 1)
505   Вызывает result.~container_type()
```

<a id="sym-1715473"></a>

## awaitables::detail::generator::promise_type::get_return_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 509 · function

```
auto awaitables::detail::generator::promise_type::get_return_object()
```

AST · строки 509–512

```
511 Возвращает generator{*this}
```

<a id="sym-1715474"></a>

## awaitables::detail::generator::promise_type::return_void

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 513 · function

```
void awaitables::detail::generator::promise_type::return_void()
```

AST · строки 513–521

```
515 Вызывает BOOST_OUTCOME_ASSERT(result_set.load(std::memory_order_acquire) >= 0)
516 Если (result_set.load(std::memory_order_acquire) == 1)
518   Вызывает result.~container_type()
520 Вызывает result_set.store(-1, std::memory_order_release)
```

<a id="sym-1715475"></a>

## awaitables::detail::generator::promise_type::yield_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 522 · function

```
suspend_always awaitables::detail::generator::promise_type::yield_value(container_type && value)
```

AST · строки 522–532

```
524 Вызывает BOOST_OUTCOME_ASSERT(result_set.load(std::memory_order_acquire) >= 0)
525 Если (result_set.load(std::memory_order_acquire) == 1)
527   Вызывает result.~container_type()
529 Операция — new(&result) container_type(static_cast<container_type &&>(value))
530 Вызывает result_set.store(1, std::memory_order_release)
531 Возвращает {}
```

<a id="sym-1715476"></a>

## awaitables::detail::generator::promise_type::yield_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 533 · function

```
suspend_always awaitables::detail::generator::promise_type::yield_value(const container_type & value)
```

AST · строки 533–543

```
535 Вызывает BOOST_OUTCOME_ASSERT(result_set.load(std::memory_order_acquire) >= 0)
536 Если (result_set.load(std::memory_order_acquire) == 1)
538   Вызывает result.~container_type()
540 Операция — new(&result) container_type(value)
541 Вызывает result_set.store(1, std::memory_order_release)
542 Возвращает {}
```

<a id="sym-1715477"></a>

## awaitables::detail::generator::promise_type::unhandled_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 544 · function

```
void awaitables::detail::generator::promise_type::unhandled_exception()
```

AST · строки 544–563

```
546 Вызывает BOOST_OUTCOME_ASSERT(result_set.load(std::memory_order_acquire) >= 0)
547 Если (result_set.load(std::memory_order_acquire) == 1)
549   Вызывает result.~container_type()
551 Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
552   Объявляет — auto e = std::current_exception();
553   Объявляет — auto ec = detail::error_from_exception(static_cast<decltype(e) &&>(e), {});
555   Если (!detail::error_is_set(ec) || !detail::try_set_error(static_cast<decltype(ec) &&>(ec), &result))
557     Вызывает detail::set_or_rethrow(e, &result)
559   Ветка препроцессора — #else
560     Вызывает std::terminate()
562 Вызывает result_set.store(1, std::memory_order_release)
```

<a id="sym-1715478"></a>

## awaitables::detail::generator::promise_type::initial_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 564 · function

```
auto awaitables::detail::generator::promise_type::initial_suspend()
```

AST · строки 564–573

```
566 Операция — struct awaiter { bool await_ready() noexcept { return !suspend_initial; } void await_resume() noexcept {} void await_suspend(coroutine_handle<> /*unused*/) noexcept {} }
572 Возвращает awaiter{}
```

<a id="sym-1715479"></a>

## awaitables::detail::generator::promise_type::initial_suspend::awaiter::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 568 · function

```
bool awaitables::detail::generator::promise_type::initial_suspend::awaiter::await_ready()
```

Возвращает результат применения оператора ! к suspend_initial.

AST · строки 568–568

```
568 Возвращает !suspend_initial
```

<a id="sym-1715480"></a>

## awaitables::detail::generator::promise_type::initial_suspend::awaiter::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 569 · function

```
void awaitables::detail::generator::promise_type::initial_suspend::awaiter::await_resume()
```

AST · строки 569–569

```
569 Пустое тело функции.
```

<a id="sym-1715481"></a>

## awaitables::detail::generator::promise_type::initial_suspend::awaiter::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 570 · function

```
void awaitables::detail::generator::promise_type::initial_suspend::awaiter::await_suspend(coroutine_handle<>)
```

AST · строки 570–570

```
570 Пустое тело функции.
```

<a id="sym-1715482"></a>

## awaitables::detail::generator::promise_type::final_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 574 · function

```
auto awaitables::detail::generator::promise_type::final_suspend()
```

AST · строки 574–596

```
576 Операция — struct awaiter { bool await_ready() noexcept { return false; } void await_resume() noexcept {} #if BOOST_OUTCOME_HAVE_NOOP_COROUTINE coroutine_handle<> await_suspend(coroutine_handle<promise_type> self) noexcept { return self.promise().continuation ? self.promise().continuation : noop_coroutine(); } #else void await_suspend(coroutine_handle<promise_type> self) { if(self.promise().continuation) { return self.promise().continuation.resume(); } } #endif }
595 Возвращает awaiter{}
```

<a id="sym-1715483"></a>

## awaitables::detail::generator::promise_type::final_suspend::awaiter::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 578 · function

```
bool awaitables::detail::generator::promise_type::final_suspend::awaiter::await_ready()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 578–578

```
578 Возвращает false
```

<a id="sym-1715484"></a>

## awaitables::detail::generator::promise_type::final_suspend::awaiter::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 579 · function

```
void awaitables::detail::generator::promise_type::final_suspend::awaiter::await_resume()
```

AST · строки 579–579

```
579 Пустое тело функции.
```

<a id="sym-1715485"></a>

## awaitables::detail::generator::promise_type::final_suspend::awaiter::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 581 · function

```
coroutine_handle<> awaitables::detail::generator::promise_type::final_suspend::awaiter::await_suspend(coroutine_handle<promise_type> self)
```

AST · строки 581–584

```
583 Возвращает self.promise().continuation ? self.promise().continuation : noop_coroutine()
```

<a id="sym-1715486"></a>

## awaitables::detail::generator::promise_type::final_suspend::awaiter::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 586 · function

```
void awaitables::detail::generator::promise_type::final_suspend::awaiter::await_suspend(coroutine_handle<promise_type> self)
```

AST · строки 586–592

```
588 Если (self.promise().continuation)
590   Возвращает self.promise().continuation.resume()
```

<a id="sym-1715487"></a>

## awaitables::detail::generator::generator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 600 · function

```
awaitables::detail::generator::generator(generator && o)
```

AST · строки 600–604

```
601 Инициализирует — : _h(static_cast<coroutine_handle<promise_type> &&>(o._h))
603 Записывает в o._h значение nullptr
```

<a id="sym-1715488"></a>

## awaitables::detail::generator::generator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 605 · prototype

```
awaitables::detail::generator::generator(const generator & o)
```

Явное объявление · строки 605–605

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1715489"></a>

## awaitables::detail::generator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 606 · prototype

```
generator & awaitables::detail::generator::operator =(generator &&)
```

Явное объявление · строки 606–606

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1715490"></a>

## awaitables::detail::generator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 607 · prototype

```
generator & awaitables::detail::generator::operator =(const generator &)
```

Явное объявление · строки 607–607

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1715491"></a>

## awaitables::detail::generator::~generator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 608 · function

```
awaitables::detail::generator::~generator()
```

AST · строки 608–614

```
610 Если (_h)
612   Вызывает _h.destroy()
```

<a id="sym-1715492"></a>

## awaitables::detail::generator::generator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 615 · function

```
awaitables::detail::generator::generator(promise_type & p)
```

AST · строки 615–618

```
616 Инициализирует — : _h(coroutine_handle<promise_type>::from_promise(p))
617 Пустое тело функции.
```

<a id="sym-1715493"></a>

## awaitables::detail::generator::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 619 · function

```
awaitables::detail::generator::operator bool() const
```

Возвращает результат valid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 619–622

```
621 Возвращает valid()
```

<a id="sym-1715494"></a>

## awaitables::detail::generator::valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 623 · function

```
bool awaitables::detail::generator::valid() const
```

AST · строки 623–631

```
625 Объявляет — auto &p = _h.promise();
626 Если (p.result_set.load(std::memory_order_acquire) == 0)
628   Вызывает const_cast<generator *>(this)->_h()
630 Возвращает p.result_set.load(std::memory_order_acquire) >= 0
```

<a id="sym-1715495"></a>

## awaitables::detail::generator::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 632 · function

```
container_type awaitables::detail::generator::operator ()()
```

AST · строки 632–648

```
634 Объявляет — auto &p = _h.promise();
635 Если (p.result_set.load(std::memory_order_acquire) == 0)
637   Вызывает _h()
639 Вызывает BOOST_OUTCOME_ASSERT(p.result_set.load(std::memory_order_acquire) >= 0)
640 Если (p.result_set.load(std::memory_order_acquire) < 0)
642   Вызывает std::terminate()
644 Объявляет — container_type ret(static_cast<container_type &&>(p.result));
645 Вызывает p.result.~container_type()
646 Вызывает p.result_set.store(0, std::memory_order_release)
647 Возвращает ret
```

<a id="sym-1715496"></a>

## awaitables::detail::generator::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 650 · function

```
coroutine_handle<> awaitables::detail::generator::await_suspend(coroutine_handle<> cont)
```

AST · строки 650–654

```
652 Записывает в _h.promise().continuation значение cont
653 Возвращает _h
```

<a id="sym-1715497"></a>

## awaitables::detail::generator::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/coroutine_support.ipp, строка 656 · function

```
void awaitables::detail::generator::await_suspend(coroutine_handle<> cont)
```

AST · строки 656–660

```
658 Записывает в _h.promise().continuation значение cont
659 Вызывает _h.resume()
```

<a id="sym-1715498"></a>

## detail::_set_error_is_errno

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/trait_std_error_code.hpp, строка 43 · function

```
void detail::_set_error_is_errno(State & state,const std::error_code & error)
```

AST с фрагментами · строки 43–53

```
45 Если (error.category() == std::generic_category() #ifndef _WIN32 || error.category() == std::system_category() #endif )
51   Вызывает state._status.set_have_error_is_errno(true)
```

<a id="sym-1715499"></a>

## detail::_set_error_is_errno

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/trait_std_error_code.hpp, строка 54 · function

```
void detail::_set_error_is_errno(State & state,const std::error_condition & error)
```

AST с фрагментами · строки 54–64

```
56 Если (error.category() == std::generic_category() #ifndef _WIN32 || error.category() == std::system_category() #endif )
62   Вызывает state._status.set_have_error_is_errno(true)
```

<a id="sym-1715500"></a>

## detail::_set_error_is_errno

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/trait_std_error_code.hpp, строка 65 · function

```
void detail::_set_error_is_errno(State & state,const std::errc &)
```

Передаёт управление state._status.set_have_error_is_errno с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 65–67

```
66 Вызывает state._status.set_have_error_is_errno(true)
```

<a id="sym-1715501"></a>

## policy::detail::make_error_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/trait_std_error_code.hpp, строка 77 · function

```
std::error_code policy::detail::make_error_code(std::error_code v)
```

AST · строки 77–77

```
77 Возвращает v
```

<a id="sym-1715502"></a>

## policy::detail::error_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/trait_std_error_code.hpp, строка 80 · function

```
decltype(auto) policy::detail::error_code(T && v)
```

AST · строки 80–80

```
80 Возвращает make_error_code(std::forward<T>(v))
```

<a id="sym-1715503"></a>

## policy::error_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/trait_std_error_code.hpp, строка 90 · function

```
decltype(auto) policy::error_code(T && v)
```

AST · строки 90–90

```
90 Возвращает detail::error_code(std::forward<T>(v))
```

<a id="sym-1715504"></a>

## policy::outcome_throw_as_system_error_with_payload

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/trait_std_error_code.hpp, строка 96 · function

```
void policy::outcome_throw_as_system_error_with_payload(const std::error_code & error)
```

AST · строки 96–96

```
96 Вызывает BOOST_OUTCOME_THROW_EXCEPTION(std::system_error(error))
```

<a id="sym-1715505"></a>

## policy::outcome_throw_as_system_error_with_payload

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/trait_std_error_code.hpp, строка 99 · function

```
policy::outcome_throw_as_system_error_with_payload(Error && error,detail::std_enum_overload_tag=detail::std_enum_overload_tag ())
```

AST · строки 99–99

```
99 Вызывает BOOST_OUTCOME_THROW_EXCEPTION(std::system_error(make_error_code(error)))
```

<a id="sym-1715506"></a>

## policy::detail::make_exception_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/trait_std_exception.hpp, строка 46 · function

```
std::exception_ptr policy::detail::make_exception_ptr(std::exception_ptr v)
```

AST · строки 46–46

```
46 Возвращает v
```

<a id="sym-1715507"></a>

## policy::detail::exception_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/trait_std_exception.hpp, строка 49 · function

```
decltype(auto) policy::detail::exception_ptr(T && v)
```

AST · строки 49–49

```
49 Возвращает make_exception_ptr(std::forward<T>(v))
```

<a id="sym-1715508"></a>

## policy::exception_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/trait_std_exception.hpp, строка 55 · function

```
decltype(auto) policy::exception_ptr(T && v)
```

AST · строки 55–55

```
55 Возвращает detail::exception_ptr(std::forward<T>(v))
```

<a id="sym-1715509"></a>

## policy::detail::_rethrow_exception::_rethrow_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/trait_std_exception.hpp, строка 61 · function

```
policy::detail::_rethrow_exception::_rethrow_exception(Exception &&)
```

AST · строки 61–63

```
62 Пустое тело функции.
```

<a id="sym-1715510"></a>

## policy::detail::_rethrow_exception::_rethrow_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/trait_std_exception.hpp, строка 67 · function

```
policy::detail::_rethrow_exception::_rethrow_exception(Exception && excpt)
```

AST · строки 67–71

```
70 Вызывает rethrow_exception(policy::exception_ptr(std::forward<Exception>(excpt)))
```

<a id="sym-1715511"></a>

## detail::move_assign_to_empty::move_assign_to_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 48 · function

```
detail::move_assign_to_empty::move_assign_to_empty(T * dest,T * o)
```

AST · строки 48–48

```
48 Операция — new(dest) T(static_cast<T &&>(*o))
```

<a id="sym-1715512"></a>

## detail::move_assign_to_empty::move_assign_to_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 52 · function

```
detail::move_assign_to_empty::move_assign_to_empty(T * dest,T * o)
```

AST · строки 52–52

```
52 Операция — new(dest) T(static_cast<T &&>(*o))
```

<a id="sym-1715513"></a>

## detail::move_assign_to_empty::move_assign_to_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 57 · function

```
detail::move_assign_to_empty::move_assign_to_empty(T * dest,T * o)
```

AST · строки 57–61

```
59 Операция — new(dest) T
60 Записывает в *dest значение static_cast<T &&>(*o)
```

<a id="sym-1715514"></a>

## detail::move_assign_to_empty::move_assign_to_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 66 · function

```
detail::move_assign_to_empty::move_assign_to_empty(void *,void *)
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-1715515"></a>

## detail::move_assign_to_empty::move_assign_to_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 70 · function

```
detail::move_assign_to_empty::move_assign_to_empty(const void *,const void *)
```

AST · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-1715516"></a>

## detail::copy_assign_to_empty::copy_assign_to_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 79 · function

```
detail::copy_assign_to_empty::copy_assign_to_empty(T * dest,const T * o)
```

AST · строки 79–79

```
79 Операция — new(dest) T(*o)
```

<a id="sym-1715517"></a>

## detail::copy_assign_to_empty::copy_assign_to_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 83 · function

```
detail::copy_assign_to_empty::copy_assign_to_empty(T * dest,const T * o)
```

AST · строки 83–83

```
83 Операция — new(dest) T(*o)
```

<a id="sym-1715518"></a>

## detail::copy_assign_to_empty::copy_assign_to_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 88 · function

```
detail::copy_assign_to_empty::copy_assign_to_empty(T * dest,const T * o)
```

AST · строки 88–92

```
90 Операция — new(dest) T
91 Записывает в *dest значение *o
```

<a id="sym-1715519"></a>

## detail::copy_assign_to_empty::copy_assign_to_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 97 · function

```
detail::copy_assign_to_empty::copy_assign_to_empty(void *,void *)
```

AST · строки 97–97

```
97 Пустое тело функции.
```

<a id="sym-1715520"></a>

## detail::copy_assign_to_empty::copy_assign_to_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 101 · function

```
detail::copy_assign_to_empty::copy_assign_to_empty(const void *,const void *)
```

AST · строки 101–101

```
101 Пустое тело функции.
```

<a id="sym-1715521"></a>

## detail::strong_swap_impl::strong_swap_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 106 · function

```
detail::strong_swap_impl::strong_swap_impl(bool & allgood,T & a,T & b)
```

AST · строки 106–111

```
108 Записывает в allgood значение true
109 Объявляет — using std::swap;
110 Вызывает swap(a, b)
```

<a id="sym-1715522"></a>

## detail::strong_placement_impl::strong_placement_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 115 · function

```
detail::strong_placement_impl::strong_placement_impl(bool & allgood,T * a,T * b,F && f)
```

AST · строки 115–121

```
117 Записывает в allgood значение true
118 Операция — new(a) T(static_cast<T &&>(*b))
119 Вызывает b->~T()
120 Вызывает f()
```

<a id="sym-1715523"></a>

## detail::strong_swap_impl::strong_swap_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 126 · function

```
detail::strong_swap_impl::strong_swap_impl(bool & allgood,T & a,T & b)
```

AST · строки 126–172

```
128 Записывает в allgood значение true
129 Объявляет — T v(static_cast<T &&>(a));
130 Защищённый блок — try
132   Записывает в a значение static_cast<T &&>(b)
134   Обработчик исключения — catch(...)
137     Защищённый блок — try
139       Записывает в a значение static_cast<T &&>(v)
142       Обработчик исключения — catch(...)
145         Записывает в allgood значение false
148     Выбрасывает исключение — throw;
151 Защищённый блок — try
153   Записывает в b значение static_cast<T &&>(v)
155   Обработчик исключения — catch(...)
158     Защищённый блок — try
160       Записывает в b значение static_cast<T &&>(a)
161       Записывает в a значение static_cast<T &&>(v)
164       Обработчик исключения — catch(...)
167         Записывает в allgood значение false
170     Выбрасывает исключение — throw;
```

<a id="sym-1715524"></a>

## detail::strong_placement_impl::strong_placement_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 176 · function

```
detail::strong_placement_impl::strong_placement_impl(bool & allgood,T * a,T * b,F && f)
```

AST · строки 176–203

```
178 Операция — new(a) T(static_cast<T &&>(*b))
179 Защищённый блок — try
181   Вызывает b->~T()
182   Вызывает f()
184   Обработчик исключения — catch(...)
187     Если (allgood)
189       Защищённый блок — try
191         Операция — new(b) T(static_cast<T &&>(*a))
194         Обработчик исключения — catch(...)
197           Записывает в allgood значение false
200       Выбрасывает исключение — throw;
```

<a id="sym-1715525"></a>

## BOOST_OUTCOME_TREQUIRES

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 211 · function

```
class:T BOOST_OUTCOME_TREQUIRES(BOOST_OUTCOME_TPRED (std::is_move_constructible<T>::value && std::is_move_assignable<T>::value))
```

Границы Ctags · строки 211–215

```
214 Вызывает detail::strong_swap_impl<T, detail::is_nothrow_swappable<T>::value>(allgood, a, b)
```

<a id="sym-1715526"></a>

## BOOST_OUTCOME_TEMPLATE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 218 · function

```
BOOST_OUTCOME_TEMPLATE(class T,class F)
```

Границы Ctags · строки 218–223

```
222 Вызывает detail::strong_placement_impl<T, std::is_nothrow_move_constructible<T>::value>(allgood, a, b, static_cast<F &&>(f))
```

<a id="sym-1715527"></a>

## detail::make_ub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 235 · function

```
void detail::make_ub(T &&)
```

AST · строки 235–243

```
237 Вызывает BOOST_OUTCOME_ASSERT(false)
238 Ветка препроцессора — #if defined(__GNUC__) || defined(__clang__)
239   Вызывает __builtin_unreachable()
240   Ветка препроцессора — #elif defined(_MSC_VER)
241     Вызывает __assume(0)
```

<a id="sym-1715528"></a>

## detail::status_bitfield_type::status_bitfield_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 310 · prototype

```
detail::status_bitfield_type::status_bitfield_type()
```

Явное объявление · строки 310–310

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715529"></a>

## detail::status_bitfield_type::status_bitfield_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 311 · function

```
detail::status_bitfield_type::status_bitfield_type(status v)
```

AST · строки 311–314

```
312 Инициализирует — : status_value(v)
313 Пустое тело функции.
```

<a id="sym-1715530"></a>

## detail::status_bitfield_type::status_bitfield_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 315 · function

```
detail::status_bitfield_type::status_bitfield_type(status v,uint16_t s)
```

AST · строки 315–319

```
316 Инициализирует — : status_value(v) , spare_storage_value(s)
318 Пустое тело функции.
```

<a id="sym-1715531"></a>

## detail::status_bitfield_type::status_bitfield_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 320 · prototype

```
detail::status_bitfield_type::status_bitfield_type(const status_bitfield_type &)
```

Явное объявление · строки 320–320

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715532"></a>

## detail::status_bitfield_type::status_bitfield_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 321 · prototype

```
detail::status_bitfield_type::status_bitfield_type(status_bitfield_type &&)
```

Явное объявление · строки 321–321

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715533"></a>

## detail::status_bitfield_type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 322 · prototype

```
status_bitfield_type & detail::status_bitfield_type::operator =(const status_bitfield_type &)
```

Явное объявление · строки 322–322

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1715534"></a>

## detail::status_bitfield_type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 323 · prototype

```
status_bitfield_type & detail::status_bitfield_type::operator =(status_bitfield_type &&)
```

Явное объявление · строки 323–323

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1715535"></a>

## detail::status_bitfield_type::have_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 326 · function

```
bool detail::status_bitfield_type::have_value() const
```

AST · строки 326–326

```
326 Возвращает (static_cast<uint16_t>(status_value) & static_cast<uint16_t>(status::have_value)) != 0
```

<a id="sym-1715536"></a>

## detail::status_bitfield_type::have_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 327 · function

```
bool detail::status_bitfield_type::have_error() const
```

AST · строки 327–327

```
327 Возвращает (static_cast<uint16_t>(status_value) & static_cast<uint16_t>(status::have_error)) != 0
```

<a id="sym-1715537"></a>

## detail::status_bitfield_type::have_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 328 · function

```
bool detail::status_bitfield_type::have_exception() const
```

AST · строки 328–328

```
328 Возвращает (static_cast<uint16_t>(status_value) & static_cast<uint16_t>(status::have_exception)) != 0
```

<a id="sym-1715538"></a>

## detail::status_bitfield_type::have_lost_consistency

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 329 · function

```
bool detail::status_bitfield_type::have_lost_consistency() const
```

AST · строки 329–332

```
331 Возвращает (static_cast<uint16_t>(status_value) & static_cast<uint16_t>(status::have_lost_consistency)) != 0
```

<a id="sym-1715539"></a>

## detail::status_bitfield_type::have_error_is_errno

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 333 · function

```
bool detail::status_bitfield_type::have_error_is_errno() const
```

AST · строки 333–336

```
335 Возвращает (static_cast<uint16_t>(status_value) & static_cast<uint16_t>(status::have_error_is_errno)) != 0
```

<a id="sym-1715540"></a>

## detail::status_bitfield_type::have_moved_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 337 · function

```
bool detail::status_bitfield_type::have_moved_from() const
```

AST · строки 337–337

```
337 Возвращает (static_cast<uint16_t>(status_value) & static_cast<uint16_t>(status::have_moved_from)) != 0
```

<a id="sym-1715541"></a>

## detail::status_bitfield_type::set_have_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 339 · function

```
status_bitfield_type & detail::status_bitfield_type::set_have_value(bool v)
```

Границы Ctags · строки 339–344

```
341 Записывает в status_value значение static_cast<status>(v ? (static_cast<uint16_t>(status_value) | static_cast<uint16_t>(status::have_value)) : (static_cast<uint16_t>(status_value) & ~static_cast<uint16_t>(status::have_value)))
343 Возвращает *this
```

<a id="sym-1715542"></a>

## detail::status_bitfield_type::set_have_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 345 · function

```
status_bitfield_type & detail::status_bitfield_type::set_have_error(bool v)
```

Границы Ctags · строки 345–350

```
347 Записывает в status_value значение static_cast<status>(v ? (static_cast<uint16_t>(status_value) | static_cast<uint16_t>(status::have_error)) : (static_cast<uint16_t>(status_value) & ~static_cast<uint16_t>(status::have_error)))
349 Возвращает *this
```

<a id="sym-1715543"></a>

## detail::status_bitfield_type::set_have_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 351 · function

```
status_bitfield_type & detail::status_bitfield_type::set_have_exception(bool v)
```

Границы Ctags · строки 351–356

```
353 Записывает в status_value значение static_cast<status>(v ? (static_cast<uint16_t>(status_value) | static_cast<uint16_t>(status::have_exception)) : (static_cast<uint16_t>(status_value) & ~static_cast<uint16_t>(status::have_exception)))
355 Возвращает *this
```

<a id="sym-1715544"></a>

## detail::status_bitfield_type::set_have_error_is_errno

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 357 · function

```
status_bitfield_type & detail::status_bitfield_type::set_have_error_is_errno(bool v)
```

Границы Ctags · строки 357–362

```
359 Записывает в status_value значение static_cast<status>(v ? (static_cast<uint16_t>(status_value) | static_cast<uint16_t>(status::have_error_is_errno)) : (static_cast<uint16_t>(status_value) & ~static_cast<uint16_t>(status::have_error_is_errno)))
361 Возвращает *this
```

<a id="sym-1715545"></a>

## detail::status_bitfield_type::set_have_lost_consistency

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 363 · function

```
status_bitfield_type & detail::status_bitfield_type::set_have_lost_consistency(bool v)
```

Границы Ctags · строки 363–368

```
365 Записывает в status_value значение static_cast<status>(v ? (static_cast<uint16_t>(status_value) | static_cast<uint16_t>(status::have_lost_consistency)) : (static_cast<uint16_t>(status_value) & ~static_cast<uint16_t>(status::have_lost_consistency)))
367 Возвращает *this
```

<a id="sym-1715546"></a>

## detail::status_bitfield_type::set_have_moved_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 369 · function

```
status_bitfield_type & detail::status_bitfield_type::set_have_moved_from(bool v)
```

Границы Ctags · строки 369–374

```
371 Записывает в status_value значение static_cast<status>(v ? (static_cast<uint16_t>(status_value) | static_cast<uint16_t>(status::have_moved_from)) : (static_cast<uint16_t>(status_value) & ~static_cast<uint16_t>(status::have_moved_from)))
373 Возвращает *this
```

<a id="sym-1715547"></a>

## detail::_set_error_is_errno

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 390 · function

```
void detail::_set_error_is_errno(State &)
```

AST · строки 390–390

```
390 Пустое тело функции.
```

<a id="sym-1715548"></a>

## detail::value_storage_trivial::value_storage_trivial

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 422 · function

```
detail::value_storage_trivial::value_storage_trivial()
```

AST · строки 422–425

```
423 Инициализирует — : _empty{}
424 Пустое тело функции.
```

<a id="sym-1715549"></a>

## detail::value_storage_trivial::value_storage_trivial

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 426 · prototype

```
detail::value_storage_trivial::value_storage_trivial(const value_storage_trivial &)
```

Явное объявление · строки 426–426

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715550"></a>

## detail::value_storage_trivial::value_storage_trivial

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 427 · prototype

```
detail::value_storage_trivial::value_storage_trivial(value_storage_trivial &&)
```

Явное объявление · строки 427–427

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715551"></a>

## detail::value_storage_trivial::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 428 · prototype

```
value_storage_trivial & detail::value_storage_trivial::operator =(const value_storage_trivial &)
```

Явное объявление · строки 428–428

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1715552"></a>

## detail::value_storage_trivial::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 429 · prototype

```
value_storage_trivial & detail::value_storage_trivial::operator =(value_storage_trivial &&)
```

Явное объявление · строки 429–429

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1715553"></a>

## detail::value_storage_trivial::~value_storage_trivial

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 430 · prototype

```
detail::value_storage_trivial::~value_storage_trivial()
```

Явное объявление · строки 430–430

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715554"></a>

## detail::value_storage_trivial::value_storage_trivial

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 431 · function

```
detail::value_storage_trivial::value_storage_trivial(status_bitfield_type status)
```

AST · строки 431–435

```
432 Инициализирует — : _empty() , _status(status)
434 Пустое тело функции.
```

<a id="sym-1715555"></a>

## detail::value_storage_trivial::value_storage_trivial

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 437 · function

```
detail::value_storage_trivial::value_storage_trivial(in_place_type_t<_value_type>,Args &&...args)
```

AST · строки 437–442

```
439 Инициализирует — : _value(static_cast<Args &&>(args)...) , _status(status::have_value)
441 Пустое тело функции.
```

<a id="sym-1715556"></a>

## detail::value_storage_trivial::value_storage_trivial

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 444 · function

```
detail::value_storage_trivial::value_storage_trivial(in_place_type_t<_value_type>,std::initializer_list<U> il,Args &&...args)
```

AST · строки 444–449

```
446 Инициализирует — : _value(il, static_cast<Args &&>(args)...) , _status(status::have_value)
448 Пустое тело функции.
```

<a id="sym-1715557"></a>

## detail::value_storage_trivial::value_storage_trivial

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 451 · function

```
detail::value_storage_trivial::value_storage_trivial(in_place_type_t<_error_type>,Args &&...args)
```

AST · строки 451–457

```
453 Инициализирует — : _error(static_cast<Args &&>(args)...) , _status(status::have_error)
456 Вызывает _set_error_is_errno(*this)
```

<a id="sym-1715558"></a>

## detail::value_storage_trivial::value_storage_trivial

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 459 · function

```
detail::value_storage_trivial::value_storage_trivial(in_place_type_t<_error_type>,std::initializer_list<U> il,Args &&...args)
```

AST · строки 459–465

```
461 Инициализирует — : _error(il, static_cast<Args &&>(args)...) , _status(status::have_error)
464 Вызывает _set_error_is_errno(*this)
```

<a id="sym-1715559"></a>

## detail::value_storage_trivial::BOOST_OUTCOME_TEMPLATE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 474 · function

```
detail::value_storage_trivial::BOOST_OUTCOME_TEMPLATE(class U,class V)
```

Выполняет присваивание _status из o._status. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 474–484

```
483 Записывает в _status значение o._status
```

<a id="sym-1715560"></a>

## detail::value_storage_trivial::BOOST_OUTCOME_TEMPLATE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 485 · function

```
detail::value_storage_trivial::BOOST_OUTCOME_TEMPLATE(class U,class V)
```

Выполняет присваивание _status из o._status. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 485–496

```
495 Записывает в _status значение o._status
```

<a id="sym-1715561"></a>

## detail::value_storage_trivial::BOOST_OUTCOME_TREQUIRES

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 505 · function

```
class:V detail::value_storage_trivial::BOOST_OUTCOME_TREQUIRES(BOOST_OUTCOME_TPRED (enable_void_value_converting_constructor<V>))
```

Выполняет присваивание _status из o._status. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 505–513

```
512 Записывает в _status значение o._status
```

<a id="sym-1715562"></a>

## detail::value_storage_trivial::BOOST_OUTCOME_TREQUIRES

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 515 · function

```
class:V detail::value_storage_trivial::BOOST_OUTCOME_TREQUIRES(BOOST_OUTCOME_TPRED (enable_void_value_converting_constructor<V>))
```

Выполняет присваивание _status из o._status. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 515–524

```
523 Записывает в _status значение o._status
```

<a id="sym-1715563"></a>

## detail::value_storage_trivial::BOOST_OUTCOME_TREQUIRES

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 533 · function

```
class:U detail::value_storage_trivial::BOOST_OUTCOME_TREQUIRES(BOOST_OUTCOME_TPRED (enable_void_error_converting_constructor<U>))
```

Выполняет присваивание _status из o._status. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 533–541

```
540 Записывает в _status значение o._status
```

<a id="sym-1715564"></a>

## detail::value_storage_trivial::BOOST_OUTCOME_TREQUIRES

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 543 · function

```
class:U detail::value_storage_trivial::BOOST_OUTCOME_TREQUIRES(BOOST_OUTCOME_TPRED (enable_void_error_converting_constructor<U>))
```

Выполняет присваивание _status из o._status. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 543–551

```
550 Записывает в _status значение o._status
```

<a id="sym-1715565"></a>

## detail::value_storage_trivial::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 552 · function

```
void detail::value_storage_trivial::swap(value_storage_trivial & o)
```

AST · строки 552–558

```
555 Объявляет — auto temp = static_cast<value_storage_trivial &&>(*this);
556 Записывает в *this значение static_cast<value_storage_trivial &&>(o)
557 Записывает в o значение static_cast<value_storage_trivial &&>(temp)
```

<a id="sym-1715566"></a>

## detail::value_storage_nontrivial::value_storage_nontrivial

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 593 · function

```
detail::value_storage_nontrivial::value_storage_nontrivial()
```

AST · строки 593–597

```
594 Инициализирует — : _empty1{} , _empty2{}
596 Пустое тело функции.
```

<a id="sym-1715567"></a>

## detail::value_storage_nontrivial::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 598 · prototype

```
value_storage_nontrivial & detail::value_storage_nontrivial::operator =(const value_storage_nontrivial &)
```

Явное объявление · строки 598–598

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1715568"></a>

## detail::value_storage_nontrivial::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 599 · prototype

```
value_storage_nontrivial & detail::value_storage_nontrivial::operator =(value_storage_nontrivial &&)
```

Явное объявление · строки 599–599

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1715569"></a>

## detail::value_storage_nontrivial::value_storage_nontrivial

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 603 · function

```
detail::value_storage_nontrivial::value_storage_nontrivial(value_storage_nontrivial && o)
```

AST · строки 603–616

```
606 Если (o._status.have_value())
608   Операция — new(BOOST_OUTCOME_ADDRESS_OF(_value)) _value_type_(static_cast<_value_type_ &&>(o._value))
610 Иначе
610   Если (o._status.have_error())
612     Операция — new(BOOST_OUTCOME_ADDRESS_OF(_error)) _error_type_(static_cast<_error_type_ &&>(o._error))
614 Записывает в _status значение o._status
615 Вызывает o._status.set_have_moved_from(true)
```

<a id="sym-1715570"></a>

## detail::value_storage_nontrivial::value_storage_nontrivial

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 620 · function

```
detail::value_storage_nontrivial::value_storage_nontrivial(const value_storage_nontrivial & o)
```

AST · строки 620–632

```
623 Если (o._status.have_value())
625   Операция — new(BOOST_OUTCOME_ADDRESS_OF(_value)) _value_type_(o._value)
627 Иначе
627   Если (o._status.have_error())
629     Операция — new(BOOST_OUTCOME_ADDRESS_OF(_error)) _error_type_(o._error)
631 Записывает в _status значение o._status
```

<a id="sym-1715571"></a>

## detail::value_storage_nontrivial::value_storage_nontrivial

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 636 · function

```
detail::value_storage_nontrivial::value_storage_nontrivial(status_bitfield_type status)
```

AST · строки 636–641

```
637 Инициализирует — : _empty1() , _status(status) , _empty2()
640 Пустое тело функции.
```

<a id="sym-1715572"></a>

## detail::value_storage_nontrivial::value_storage_nontrivial

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 643 · function

```
detail::value_storage_nontrivial::value_storage_nontrivial(in_place_type_t<_value_type>,Args &&...args)
```

AST · строки 643–648

```
645 Инициализирует — : _value(static_cast<Args &&>(args)...) // NOLINT , _status(status::have_value)
647 Пустое тело функции.
```

<a id="sym-1715573"></a>

## detail::value_storage_nontrivial::value_storage_nontrivial

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 650 · function

```
detail::value_storage_nontrivial::value_storage_nontrivial(in_place_type_t<_value_type>,std::initializer_list<U> il,Args &&...args)
```

AST · строки 650–655

```
652 Инициализирует — : _value(il, static_cast<Args &&>(args)...) , _status(status::have_value)
654 Пустое тело функции.
```

<a id="sym-1715574"></a>

## detail::value_storage_nontrivial::value_storage_nontrivial

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 657 · function

```
detail::value_storage_nontrivial::value_storage_nontrivial(in_place_type_t<_error_type>,Args &&...args)
```

AST · строки 657–663

```
659 Инициализирует — : _status(status::have_error) , _error(static_cast<Args &&>(args)...)
662 Вызывает _set_error_is_errno(*this)
```

<a id="sym-1715575"></a>

## detail::value_storage_nontrivial::value_storage_nontrivial

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 665 · function

```
detail::value_storage_nontrivial::value_storage_nontrivial(in_place_type_t<_error_type>,std::initializer_list<U> il,Args &&...args)
```

AST · строки 665–671

```
667 Инициализирует — : _status(status::have_error) , _error(il, static_cast<Args &&>(args)...)
670 Вызывает _set_error_is_errno(*this)
```

<a id="sym-1715576"></a>

## detail::value_storage_nontrivial::BOOST_OUTCOME_TEMPLATE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 680 · function

```
detail::value_storage_nontrivial::BOOST_OUTCOME_TEMPLATE(class U,class V)
```

Выполняет присваивание _status из o._status. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 680–689

```
688 Записывает в _status значение o._status
```

<a id="sym-1715577"></a>

## detail::value_storage_nontrivial::BOOST_OUTCOME_TEMPLATE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 690 · function

```
detail::value_storage_nontrivial::BOOST_OUTCOME_TEMPLATE(class U,class V)
```

Выполняет присваивание _status из o._status. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 690–700

```
699 Записывает в _status значение o._status
```

<a id="sym-1715578"></a>

## detail::value_storage_nontrivial::BOOST_OUTCOME_TEMPLATE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 701 · function

```
detail::value_storage_nontrivial::BOOST_OUTCOME_TEMPLATE(class U,class V)
```

Выполняет присваивание _status из o._status. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 701–710

```
709 Записывает в _status значение o._status
```

<a id="sym-1715579"></a>

## detail::value_storage_nontrivial::BOOST_OUTCOME_TEMPLATE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 711 · function

```
detail::value_storage_nontrivial::BOOST_OUTCOME_TEMPLATE(class U,class V)
```

Выполняет присваивание _status из o._status. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 711–721

```
720 Записывает в _status значение o._status
```

<a id="sym-1715580"></a>

## detail::value_storage_nontrivial::BOOST_OUTCOME_TREQUIRES

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 730 · function

```
class:V detail::value_storage_nontrivial::BOOST_OUTCOME_TREQUIRES(BOOST_OUTCOME_TPRED (enable_void_value_converting_constructor<V>))
```

Границы Ctags · строки 730–743

```
734 Если (o._status.have_value())
736   Операция — new(BOOST_OUTCOME_ADDRESS_OF(_value)) _value_type_()
738 Иначе
738   Если (o._status.have_error())
740     Операция — new(BOOST_OUTCOME_ADDRESS_OF(_error)) _error_type_(o._error)
742 Записывает в _status значение o._status
```

<a id="sym-1715581"></a>

## detail::value_storage_nontrivial::BOOST_OUTCOME_TREQUIRES

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 745 · function

```
class:V detail::value_storage_nontrivial::BOOST_OUTCOME_TREQUIRES(BOOST_OUTCOME_TPRED (enable_void_value_converting_constructor<V>))
```

Границы Ctags · строки 745–759

```
749 Если (o._status.have_value())
751   Операция — new(BOOST_OUTCOME_ADDRESS_OF(_value)) _value_type_()
753 Иначе
753   Если (o._status.have_error())
755     Операция — new(BOOST_OUTCOME_ADDRESS_OF(_error)) _error_type_(static_cast<_error_type_ &&>(o._error))
757 Записывает в _status значение o._status
758 Вызывает o._status.set_have_moved_from(true)
```

<a id="sym-1715582"></a>

## detail::value_storage_nontrivial::BOOST_OUTCOME_TREQUIRES

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 768 · function

```
class:U detail::value_storage_nontrivial::BOOST_OUTCOME_TREQUIRES(BOOST_OUTCOME_TPRED (enable_void_error_converting_constructor<U>))
```

Границы Ctags · строки 768–781

```
772 Если (o._status.have_value())
774   Операция — new(BOOST_OUTCOME_ADDRESS_OF(_value)) _value_type_(o._value)
776 Иначе
776   Если (o._status.have_error())
778     Операция — new(BOOST_OUTCOME_ADDRESS_OF(_error)) _error_type_()
780 Записывает в _status значение o._status
```

<a id="sym-1715583"></a>

## detail::value_storage_nontrivial::BOOST_OUTCOME_TREQUIRES

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 783 · function

```
class:U detail::value_storage_nontrivial::BOOST_OUTCOME_TREQUIRES(BOOST_OUTCOME_TPRED (enable_void_error_converting_constructor<U>))
```

Границы Ctags · строки 783–797

```
787 Если (o._status.have_value())
789   Операция — new(BOOST_OUTCOME_ADDRESS_OF(_value)) _value_type_(static_cast<_value_type_ &&>(o._value))
791 Иначе
791   Если (o._status.have_error())
793     Операция — new(BOOST_OUTCOME_ADDRESS_OF(_error)) _error_type_()
795 Записывает в _status значение o._status
796 Вызывает o._status.set_have_moved_from(true)
```

<a id="sym-1715584"></a>

## detail::value_storage_nontrivial::~value_storage_nontrivial

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 802 · function

```
detail::value_storage_nontrivial::~value_storage_nontrivial()
```

AST · строки 802–820

```
804 Если (this->_status.have_value())
806   Если (!trait::is_move_bitcopying<value_type>::value || !this->_status.have_moved_from())
808     Вызывает this->_value.~_value_type_()
810   Вызывает this->_status.set_have_value(false)
812 Иначе
812   Если (this->_status.have_error())
814     Если (!trait::is_move_bitcopying<error_type>::value || !this->_status.have_moved_from())
816       Вызывает this->_error.~_error_type_()
818     Вызывает this->_status.set_have_error(false)
```

<a id="sym-1715585"></a>

## detail::value_storage_nontrivial::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 825 · function

```
void detail::value_storage_nontrivial::swap(value_storage_nontrivial & o)
```

AST · строки 825–958

```
827 Объявляет — using std::swap;
829 Если (!_status.have_value() && !o._status.have_value() && !_status.have_error() && !o._status.have_error())
831   Вызывает swap(_status, o._status)
832   Завершает вызов без значения
835 Если (_status.have_value() && o._status.have_value())
837   Объявляет — struct some_type { status_bitfield_type &a, &b; bool all_good{false}; ~some_type() { if(!this->all_good) { // We lost one of the values this->a.set_have_lost_consistency(true); this->b.set_have_lost_consistency(true); } } } some_type_value{_status, o._status};
851   Вызывает strong_swap(some_type_value.all_good, _value, o._value)
852   Вызывает swap(_status, o._status)
853   Завершает вызов без значения
856 Если (_status.have_error() && o._status.have_error())
858   Объявляет — struct some_type { status_bitfield_type &a, &b; bool all_good{false}; ~some_type() { if(!this->all_good) { // We lost one of the values this->a.set_have_lost_consistency(true); this->b.set_have_lost_consistency(true); } } } some_type_value{_status, o._status};
872   Вызывает strong_swap(some_type_value.all_good, _error, o._error)
873   Вызывает swap(_status, o._status)
874   Завершает вызов без значения
877 Если (_status.have_value() && !o._status.have_error())
880   Операция — new(BOOST_OUTCOME_ADDRESS_OF(o._value)) _value_type_(static_cast<_value_type_ &&>(_value))
881   Если (!trait::is_move_bitcopying<value_type>::value)
883     Вызывает this->_value.~value_type()
885   Вызывает swap(_status, o._status)
886   Завершает вызов без значения
888 Если (o._status.have_value() && !_status.have_error())
891   Операция — new(BOOST_OUTCOME_ADDRESS_OF(_value)) _value_type_(static_cast<_value_type_ &&>(o._value))
892   Если (!trait::is_move_bitcopying<value_type>::value)
894     Вызывает o._value.~value_type()
896   Вызывает swap(_status, o._status)
897   Завершает вызов без значения
899 Если (_status.have_error() && !o._status.have_value())
902   Операция — new(BOOST_OUTCOME_ADDRESS_OF(o._error)) _error_type_(static_cast<_error_type_ &&>(_error))
903   Если (!trait::is_move_bitcopying<error_type>::value)
905     Вызывает this->_error.~error_type()
907   Вызывает swap(_status, o._status)
908   Завершает вызов без значения
910 Если (o._status.have_error() && !_status.have_value())
913   Операция — new(BOOST_OUTCOME_ADDRESS_OF(_error)) _error_type_(static_cast<_error_type_ &&>(o._error))
914   Если (!trait::is_move_bitcopying<error_type>::value)
916     Вызывает o._error.~error_type()
918   Вызывает swap(_status, o._status)
919   Завершает вызов без значения
922 Объявляет — struct some_type { status_bitfield_type &a, &b; _value_type_ *value, *o_value; _error_type_ *error, *o_error; bool all_good{true}; ~some_type() { if(!this->all_good) { // We lost one of the values this->a.set_have_lost_consistency(true); this->b.set_have_lost_consistency(true); } } } some_type_value{_status, o._status, BOOST_OUTCOME_ADDRESS_OF(_value), BOOST_OUTCOME_ADDRESS_OF(o._value), BOOST_OUTCOME_ADDRESS_OF(_error), BOOST_OUTCOME_ADDRESS_OF(o._error)};
938 Если (_status.have_value() && o._status.have_error())
940   Вызывает strong_placement(some_type_value.all_good, some_type_value.o_value, some_type_value.value, [&some_type_value] { // strong_placement(some_type_value.all_good, some_type_value.error, some_type_value.o_error, [&some_type_value] { // swap(some_type_value.a, some_type_value.b); // }); })
945   Завершает вызов без значения
947 Если (_status.have_error() && o._status.have_value())
949   Вызывает strong_placement(some_type_value.all_good, some_type_value.o_error, some_type_value.error, [&some_type_value] { // strong_placement(some_type_value.all_good, some_type_value.value, some_type_value.o_value, [&some_type_value] { // swap(some_type_value.a, some_type_value.b); // }); })
954   Завершает вызов без значения
957 Вызывает make_ub(_value)
```

<a id="sym-1715586"></a>

## detail::value_storage_nontrivial::swap::some_type::~some_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 841 · function

```
detail::value_storage_nontrivial::swap::some_type::~some_type()
```

AST · строки 841–849

```
843 Если (!this->all_good)
846   Вызывает this->a.set_have_lost_consistency(true)
847   Вызывает this->b.set_have_lost_consistency(true)
```

<a id="sym-1715587"></a>

## detail::value_storage_nontrivial::swap::some_type::~some_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 862 · function

```
detail::value_storage_nontrivial::swap::some_type::~some_type()
```

AST · строки 862–870

```
864 Если (!this->all_good)
867   Вызывает this->a.set_have_lost_consistency(true)
868   Вызывает this->b.set_have_lost_consistency(true)
```

<a id="sym-1715588"></a>

## detail::value_storage_nontrivial::swap::some_type::~some_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 928 · function

```
detail::value_storage_nontrivial::swap::some_type::~some_type()
```

AST · строки 928–936

```
930 Если (!this->all_good)
933   Вызывает this->a.set_have_lost_consistency(true)
934   Вызывает this->b.set_have_lost_consistency(true)
```

<a id="sym-1715589"></a>

## detail::value_storage_nontrivial::swap::__anon59a486de0402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 940 · function

```
detail::value_storage_nontrivial::swap::__anon59a486de0402
```

Лямбда AST · строки 940–944

```
940 Захват лямбды — [&some_type_value]
941 Вызывает strong_placement(some_type_value.all_good, some_type_value.error, some_type_value.o_error, [&some_type_value] { // swap(some_type_value.a, some_type_value.b); // })
```

<a id="sym-1715590"></a>

## detail::value_storage_nontrivial::swap::__anon59a486de0402::__anon59a486de0502

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 941 · function

```
detail::value_storage_nontrivial::swap::__anon59a486de0402::__anon59a486de0502
```

Лямбда AST · строки 941–943

```
941 Захват лямбды — [&some_type_value]
942 Вызывает swap(some_type_value.a, some_type_value.b)
```

<a id="sym-1715591"></a>

## detail::value_storage_nontrivial::swap::__anon59a486de0602

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 949 · function

```
detail::value_storage_nontrivial::swap::__anon59a486de0602
```

Лямбда AST · строки 949–953

```
949 Захват лямбды — [&some_type_value]
950 Вызывает strong_placement(some_type_value.all_good, some_type_value.value, some_type_value.o_value, [&some_type_value] { // swap(some_type_value.a, some_type_value.b); // })
```

<a id="sym-1715592"></a>

## detail::value_storage_nontrivial::swap::__anon59a486de0602::__anon59a486de0702

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 950 · function

```
detail::value_storage_nontrivial::swap::__anon59a486de0602::__anon59a486de0702
```

Лямбда AST · строки 950–952

```
950 Захват лямбды — [&some_type_value]
951 Вызывает swap(some_type_value.a, some_type_value.b)
```

<a id="sym-1715593"></a>

## detail::value_storage_delete_copy_constructor::value_storage_delete_copy_constructor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 965 · prototype

```
detail::value_storage_delete_copy_constructor::value_storage_delete_copy_constructor()
```

Явное объявление · строки 965–965

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715594"></a>

## detail::value_storage_delete_copy_constructor::value_storage_delete_copy_constructor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 966 · prototype

```
detail::value_storage_delete_copy_constructor::value_storage_delete_copy_constructor(const value_storage_delete_copy_constructor &)
```

Явное объявление · строки 966–966

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1715595"></a>

## detail::value_storage_delete_copy_constructor::value_storage_delete_copy_constructor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 967 · prototype

```
detail::value_storage_delete_copy_constructor::value_storage_delete_copy_constructor(value_storage_delete_copy_constructor &&)
```

Явное объявление · строки 967–967

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715596"></a>

## detail::value_storage_delete_copy_constructor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 968 · prototype

```
value_storage_delete_copy_constructor & detail::value_storage_delete_copy_constructor::operator =(const value_storage_delete_copy_constructor & o)
```

Явное объявление · строки 968–968

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1715597"></a>

## detail::value_storage_delete_copy_constructor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 969 · prototype

```
value_storage_delete_copy_constructor & detail::value_storage_delete_copy_constructor::operator =(value_storage_delete_copy_constructor && o)
```

Явное объявление · строки 969–969

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1715598"></a>

## detail::value_storage_delete_copy_constructor::~value_storage_delete_copy_constructor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 970 · prototype

```
detail::value_storage_delete_copy_constructor::~value_storage_delete_copy_constructor()
```

Явное объявление · строки 970–970

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715599"></a>

## detail::value_storage_delete_copy_assignment::value_storage_delete_copy_assignment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 977 · prototype

```
detail::value_storage_delete_copy_assignment::value_storage_delete_copy_assignment()
```

Явное объявление · строки 977–977

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715600"></a>

## detail::value_storage_delete_copy_assignment::value_storage_delete_copy_assignment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 978 · prototype

```
detail::value_storage_delete_copy_assignment::value_storage_delete_copy_assignment(const value_storage_delete_copy_assignment &)
```

Явное объявление · строки 978–978

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715601"></a>

## detail::value_storage_delete_copy_assignment::value_storage_delete_copy_assignment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 979 · prototype

```
detail::value_storage_delete_copy_assignment::value_storage_delete_copy_assignment(value_storage_delete_copy_assignment &&)
```

Явное объявление · строки 979–979

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715602"></a>

## detail::value_storage_delete_copy_assignment::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 980 · prototype

```
value_storage_delete_copy_assignment & detail::value_storage_delete_copy_assignment::operator =(const value_storage_delete_copy_assignment & o)
```

Явное объявление · строки 980–980

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1715603"></a>

## detail::value_storage_delete_copy_assignment::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 981 · prototype

```
value_storage_delete_copy_assignment & detail::value_storage_delete_copy_assignment::operator =(value_storage_delete_copy_assignment && o)
```

Явное объявление · строки 981–981

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1715604"></a>

## detail::value_storage_delete_copy_assignment::~value_storage_delete_copy_assignment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 982 · prototype

```
detail::value_storage_delete_copy_assignment::~value_storage_delete_copy_assignment()
```

Явное объявление · строки 982–982

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715605"></a>

## detail::value_storage_delete_move_assignment::value_storage_delete_move_assignment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 989 · prototype

```
detail::value_storage_delete_move_assignment::value_storage_delete_move_assignment()
```

Явное объявление · строки 989–989

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715606"></a>

## detail::value_storage_delete_move_assignment::value_storage_delete_move_assignment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 990 · prototype

```
detail::value_storage_delete_move_assignment::value_storage_delete_move_assignment(const value_storage_delete_move_assignment &)
```

Явное объявление · строки 990–990

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715607"></a>

## detail::value_storage_delete_move_assignment::value_storage_delete_move_assignment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 991 · prototype

```
detail::value_storage_delete_move_assignment::value_storage_delete_move_assignment(value_storage_delete_move_assignment &&)
```

Явное объявление · строки 991–991

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715608"></a>

## detail::value_storage_delete_move_assignment::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 992 · prototype

```
value_storage_delete_move_assignment & detail::value_storage_delete_move_assignment::operator =(const value_storage_delete_move_assignment & o)
```

Явное объявление · строки 992–992

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1715609"></a>

## detail::value_storage_delete_move_assignment::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 993 · prototype

```
value_storage_delete_move_assignment & detail::value_storage_delete_move_assignment::operator =(value_storage_delete_move_assignment && o)
```

Явное объявление · строки 993–993

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1715610"></a>

## detail::value_storage_delete_move_assignment::~value_storage_delete_move_assignment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 994 · prototype

```
detail::value_storage_delete_move_assignment::~value_storage_delete_move_assignment()
```

Явное объявление · строки 994–994

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715611"></a>

## detail::value_storage_delete_move_constructor::value_storage_delete_move_constructor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 1001 · prototype

```
detail::value_storage_delete_move_constructor::value_storage_delete_move_constructor()
```

Явное объявление · строки 1001–1001

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715612"></a>

## detail::value_storage_delete_move_constructor::value_storage_delete_move_constructor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 1002 · prototype

```
detail::value_storage_delete_move_constructor::value_storage_delete_move_constructor(const value_storage_delete_move_constructor &)
```

Явное объявление · строки 1002–1002

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715613"></a>

## detail::value_storage_delete_move_constructor::value_storage_delete_move_constructor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 1003 · prototype

```
detail::value_storage_delete_move_constructor::value_storage_delete_move_constructor(value_storage_delete_move_constructor &&)
```

Явное объявление · строки 1003–1003

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1715614"></a>

## detail::value_storage_delete_move_constructor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 1004 · prototype

```
value_storage_delete_move_constructor & detail::value_storage_delete_move_constructor::operator =(const value_storage_delete_move_constructor & o)
```

Явное объявление · строки 1004–1004

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1715615"></a>

## detail::value_storage_delete_move_constructor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 1005 · prototype

```
value_storage_delete_move_constructor & detail::value_storage_delete_move_constructor::operator =(value_storage_delete_move_constructor && o)
```

Явное объявление · строки 1005–1005

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1715616"></a>

## detail::value_storage_delete_move_constructor::~value_storage_delete_move_constructor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 1006 · prototype

```
detail::value_storage_delete_move_constructor::~value_storage_delete_move_constructor()
```

Явное объявление · строки 1006–1006

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715617"></a>

## detail::value_storage_nontrivial_move_assignment::value_storage_nontrivial_move_assignment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 1013 · prototype

```
detail::value_storage_nontrivial_move_assignment::value_storage_nontrivial_move_assignment()
```

Явное объявление · строки 1013–1013

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715618"></a>

## detail::value_storage_nontrivial_move_assignment::value_storage_nontrivial_move_assignment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 1014 · prototype

```
detail::value_storage_nontrivial_move_assignment::value_storage_nontrivial_move_assignment(const value_storage_nontrivial_move_assignment &)
```

Явное объявление · строки 1014–1014

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715619"></a>

## detail::value_storage_nontrivial_move_assignment::value_storage_nontrivial_move_assignment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 1015 · prototype

```
detail::value_storage_nontrivial_move_assignment::value_storage_nontrivial_move_assignment(value_storage_nontrivial_move_assignment &&)
```

Явное объявление · строки 1015–1015

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715620"></a>

## detail::value_storage_nontrivial_move_assignment::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 1016 · prototype

```
value_storage_nontrivial_move_assignment & detail::value_storage_nontrivial_move_assignment::operator =(const value_storage_nontrivial_move_assignment & o)
```

Явное объявление · строки 1016–1016

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1715621"></a>

## detail::value_storage_nontrivial_move_assignment::~value_storage_nontrivial_move_assignment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 1017 · prototype

```
detail::value_storage_nontrivial_move_assignment::~value_storage_nontrivial_move_assignment()
```

Явное объявление · строки 1017–1017

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715622"></a>

## detail::value_storage_nontrivial_move_assignment::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 1022 · function

```
value_storage_nontrivial_move_assignment & detail::value_storage_nontrivial_move_assignment::operator =(value_storage_nontrivial_move_assignment && o)
```

AST · строки 1022–1109

```
1029 Операция — using _value_type_ = typename Base::_value_type_;
1030 Операция — using _error_type_ = typename Base::_error_type_;
1031 Если (!this->_status.have_value() && !this->_status.have_error() && !o._status.have_value() && !o._status.have_error())
1033   Записывает в this->_status значение o._status
1034   Вызывает o._status.set_have_moved_from(true)
1035   Возвращает *this
1037 Если (this->_status.have_value() && o._status.have_value())
1039   Записывает в this->_value значение static_cast<_value_type_ &&>(o._value)
1040   Записывает в this->_status значение o._status
1041   Вызывает o._status.set_have_moved_from(true)
1042   Возвращает *this
1044 Если (this->_status.have_error() && o._status.have_error())
1046   Записывает в this->_error значение static_cast<_error_type_ &&>(o._error)
1047   Записывает в this->_status значение o._status
1048   Вызывает o._status.set_have_moved_from(true)
1049   Возвращает *this
1051 Если (this->_status.have_value() && !o._status.have_value() && !o._status.have_error())
1053   Если (!trait::is_move_bitcopying<value_type>::value || this->_status.have_moved_from())
1055     Вызывает this->_value.~_value_type_()
1057   Записывает в this->_status значение o._status
1058   Вызывает o._status.set_have_moved_from(true)
1059   Возвращает *this
1061 Если (!this->_status.have_value() && !this->_status.have_error() && o._status.have_value())
1063   Вызывает move_assign_to_empty<_value_type_>(BOOST_OUTCOME_ADDRESS_OF(this->_value), BOOST_OUTCOME_ADDRESS_OF(o._value))
1064   Записывает в this->_status значение o._status
1065   Вызывает o._status.set_have_moved_from(true)
1066   Возвращает *this
1068 Если (this->_status.have_error() && !o._status.have_value() && !o._status.have_error())
1070   Если (!trait::is_move_bitcopying<error_type>::value || this->_status.have_moved_from())
1072     Вызывает this->_error.~_error_type_()
1074   Записывает в this->_status значение o._status
1075   Вызывает o._status.set_have_moved_from(true)
1076   Возвращает *this
1078 Если (!this->_status.have_value() && !this->_status.have_error() && o._status.have_error())
1080   Вызывает move_assign_to_empty<_error_type_>(BOOST_OUTCOME_ADDRESS_OF(this->_error), BOOST_OUTCOME_ADDRESS_OF(o._error))
1081   Записывает в this->_status значение o._status
1082   Вызывает o._status.set_have_moved_from(true)
1083   Возвращает *this
1085 Если (this->_status.have_value() && o._status.have_error())
1087   Если (!trait::is_move_bitcopying<value_type>::value || this->_status.have_moved_from())
1089     Вызывает this->_value.~_value_type_()
1091   Вызывает move_assign_to_empty<_error_type_>(BOOST_OUTCOME_ADDRESS_OF(this->_error), BOOST_OUTCOME_ADDRESS_OF(o._error))
1092   Записывает в this->_status значение o._status
1093   Вызывает o._status.set_have_moved_from(true)
1094   Возвращает *this
1096 Если (this->_status.have_error() && o._status.have_value())
1098   Если (!trait::is_move_bitcopying<error_type>::value || this->_status.have_moved_from())
1100     Вызывает this->_error.~_error_type_()
1102   Вызывает move_assign_to_empty<_value_type_>(BOOST_OUTCOME_ADDRESS_OF(this->_value), BOOST_OUTCOME_ADDRESS_OF(o._value))
1103   Записывает в this->_status значение o._status
1104   Вызывает o._status.set_have_moved_from(true)
1105   Возвращает *this
1108 Вызывает make_ub(this->_value)
```

<a id="sym-1715623"></a>

## detail::value_storage_nontrivial_copy_assignment::value_storage_nontrivial_copy_assignment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 1116 · prototype

```
detail::value_storage_nontrivial_copy_assignment::value_storage_nontrivial_copy_assignment()
```

Явное объявление · строки 1116–1116

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715624"></a>

## detail::value_storage_nontrivial_copy_assignment::value_storage_nontrivial_copy_assignment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 1117 · prototype

```
detail::value_storage_nontrivial_copy_assignment::value_storage_nontrivial_copy_assignment(const value_storage_nontrivial_copy_assignment &)
```

Явное объявление · строки 1117–1117

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715625"></a>

## detail::value_storage_nontrivial_copy_assignment::value_storage_nontrivial_copy_assignment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 1118 · prototype

```
detail::value_storage_nontrivial_copy_assignment::value_storage_nontrivial_copy_assignment(value_storage_nontrivial_copy_assignment &&)
```

Явное объявление · строки 1118–1118

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715626"></a>

## detail::value_storage_nontrivial_copy_assignment::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 1119 · prototype

```
value_storage_nontrivial_copy_assignment & detail::value_storage_nontrivial_copy_assignment::operator =(value_storage_nontrivial_copy_assignment && o)
```

Явное объявление · строки 1119–1119

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1715627"></a>

## detail::value_storage_nontrivial_copy_assignment::~value_storage_nontrivial_copy_assignment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 1120 · prototype

```
detail::value_storage_nontrivial_copy_assignment::~value_storage_nontrivial_copy_assignment()
```

Явное объявление · строки 1120–1120

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715628"></a>

## detail::value_storage_nontrivial_copy_assignment::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/detail/value_storage.hpp, строка 1125 · function

```
value_storage_nontrivial_copy_assignment & detail::value_storage_nontrivial_copy_assignment::operator =(const value_storage_nontrivial_copy_assignment & o)
```

AST · строки 1125–1201

```
1130 Операция — using _value_type_ = typename Base::_value_type_;
1131 Операция — using _error_type_ = typename Base::_error_type_;
1132 Если (!this->_status.have_value() && !this->_status.have_error() && !o._status.have_value() && !o._status.have_error())
1134   Записывает в this->_status значение o._status
1135   Возвращает *this
1137 Если (this->_status.have_value() && o._status.have_value())
1139   Записывает в this->_value значение o._value
1140   Записывает в this->_status значение o._status
1141   Возвращает *this
1143 Если (this->_status.have_error() && o._status.have_error())
1145   Записывает в this->_error значение o._error
1146   Записывает в this->_status значение o._status
1147   Возвращает *this
1149 Если (this->_status.have_value() && !o._status.have_value() && !o._status.have_error())
1151   Если (!trait::is_move_bitcopying<value_type>::value || this->_status.have_moved_from())
1153     Вызывает this->_value.~_value_type_()
1155   Записывает в this->_status значение o._status
1156   Возвращает *this
1158 Если (!this->_status.have_value() && !this->_status.have_error() && o._status.have_value())
1160   Вызывает copy_assign_to_empty<_value_type_>(BOOST_OUTCOME_ADDRESS_OF(this->_value), BOOST_OUTCOME_ADDRESS_OF(o._value))
1161   Записывает в this->_status значение o._status
1162   Возвращает *this
1164 Если (this->_status.have_error() && !o._status.have_value() && !o._status.have_error())
1166   Если (!trait::is_move_bitcopying<error_type>::value || this->_status.have_moved_from())
1168     Вызывает this->_error.~_error_type_()
1170   Записывает в this->_status значение o._status
1171   Возвращает *this
1173 Если (!this->_status.have_value() && !this->_status.have_error() && o._status.have_error())
1175   Вызывает copy_assign_to_empty<_error_type_>(BOOST_OUTCOME_ADDRESS_OF(this->_error), BOOST_OUTCOME_ADDRESS_OF(o._error))
1176   Записывает в this->_status значение o._status
1177   Возвращает *this
1179 Если (this->_status.have_value() && o._status.have_error())
1181   Если (!trait::is_move_bitcopying<value_type>::value || this->_status.have_moved_from())
1183     Вызывает this->_value.~_value_type_()
1185   Вызывает copy_assign_to_empty<_error_type_>(BOOST_OUTCOME_ADDRESS_OF(this->_error), BOOST_OUTCOME_ADDRESS_OF(o._error))
1186   Записывает в this->_status значение o._status
1187   Возвращает *this
1189 Если (this->_status.have_error() && o._status.have_value())
1191   Если (!trait::is_move_bitcopying<error_type>::value || this->_status.have_moved_from())
1193     Вызывает this->_error.~_error_type_()
1195   Вызывает copy_assign_to_empty<_value_type_>(BOOST_OUTCOME_ADDRESS_OF(this->_value), BOOST_OUTCOME_ADDRESS_OF(o._value))
1196   Записывает в this->_status значение o._status
1197   Возвращает *this
1200 Вызывает make_ub(this->_value)
```

<a id="sym-1715629"></a>

## awaitables::detail::error_is_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/coroutine_support.hpp, строка 64 · function

```
bool awaitables::detail::error_is_set(BOOST_OUTCOME_SYSTEM_ERROR2_NAMESPACE::system_code & sc)
```

Возвращает результат sc.failure без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–64

```
64 Возвращает sc.failure()
```

<a id="sym-1715630"></a>

## awaitables::detail::error_from_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/coroutine_support.hpp, строка 65 · function

```
BOOST_OUTCOME_SYSTEM_ERROR2_NAMESPACE::system_code awaitables::detail::error_from_exception(std::exception_ptr && ep=std::current_exception (),BOOST_OUTCOME_SYSTEM_ERROR2_NAMESPACE::system_code not_matched=BOOST_OUTCOME_SYSTEM_ERROR2_NAMESPACE::generic_code (BOOST_OUTCOME_SYSTEM_ERROR2_NAMESPACE::errc::resource_unavailable_try_again))
```

AST · строки 65–68

```
67 Возвращает BOOST_OUTCOME_SYSTEM_ERROR2_NAMESPACE::system_code_from_exception(static_cast<std::exception_ptr &&>(ep), static_cast<BOOST_OUTCOME_SYSTEM_ERROR2_NAMESPACE::system_code &&>(not_matched))
```

<a id="sym-1715631"></a>

## outcome_make_result_status_code_failure_posix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/result.h, строка 130 · prototype

```
BOOST_OUTCOME_C_WEAK void outcome_make_result_status_code_failure_posix(void * out,size_t bytes,size_t offset,int errcode)
```

[Разбор связанной реализации](symbols-1716.md#sym-1715636)

<a id="sym-1715632"></a>

## outcome_make_result_status_code_failure_system

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/result.h, строка 131 · prototype

```
BOOST_OUTCOME_C_WEAK void outcome_make_result_status_code_failure_system(void * out,size_t bytes,size_t offset,intptr_t errcode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1715633"></a>

## outcome_status_code_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/result.h, строка 132 · prototype

```
BOOST_OUTCOME_C_WEAK int outcome_status_code_equal(const void * a,const void * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1715634"></a>

## outcome_status_code_equal_generic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/result.h, строка 133 · prototype

```
BOOST_OUTCOME_C_WEAK int outcome_status_code_equal_generic(const void * a,int errcode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1715635"></a>

## outcome_status_code_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/result.h, строка 134 · prototype

```
BOOST_OUTCOME_C_WEAK const char * outcome_status_code_message(const void * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1715636"></a>

## outcome_make_result_status_code_failure_posix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/result.h, строка 306 · function

```
BOOST_OUTCOME_C_WEAK void outcome_make_result_status_code_failure_posix(void * out,size_t bytes,size_t offset,int errcode)
```

AST · строки 306–331

```
308 Операция — using value_type = BOOST_OUTCOME_V2_NAMESPACE::experimental::posix_code::value_type;
309 Объявляет — union type_punner_t { BOOST_OUTCOME_V2_NAMESPACE::experimental::status_result<intptr_t> cpp; struct cxx_status_code { intptr_t value; unsigned flags; cxx_status_code_system error; } c; explicit type_punner_t(BOOST_OUTCOME_V2_NAMESPACE::experimental::status_result<intptr_t> res) : cpp(std::move(res)) { } ~type_punner_t() {} } pun{BOOST_OUTCOME_V2_NAMESPACE::experimental::posix_code(errcode)};
325 Операция — static_assert(sizeof(pun.cpp) == sizeof(pun.c), "");
326 Объявляет — static constexpr size_t punoffset = offsetof(type_punner_t::cxx_status_code, flags);
327 Вызывает assert(bytes - offset >= sizeof(pun.cpp) - punoffset)
328 Объявляет — const size_t tocopy = std::min(bytes - offset, sizeof(pun.cpp) - punoffset);
329 Вызывает memcpy(out, (void *) &pun.c, sizeof(value_type))
330 Вызывает memcpy((void *) ((char *) out + offset), (const void *) ((const char *) &pun.c + punoffset), tocopy)
```

<a id="sym-1715637"></a>

## outcome_make_result_status_code_failure_posix::type_punner_t::type_punner_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/result.h, строка 319 · function

```
outcome_make_result_status_code_failure_posix::type_punner_t::type_punner_t(BOOST_OUTCOME_V2_NAMESPACE::experimental::status_result<intptr_t> res)
```

AST · строки 319–322

```
320 Инициализирует — : cpp(std::move(res))
321 Пустое тело функции.
```

<a id="sym-1715638"></a>

## outcome_make_result_status_code_failure_posix::type_punner_t::~type_punner_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/result.h, строка 323 · function

```
outcome_make_result_status_code_failure_posix::type_punner_t::~type_punner_t()
```

AST · строки 323–323

```
323 Пустое тело функции.
```

<a id="sym-1715639"></a>

## BOOST_OUTCOME_C_MSVC_FORCE_EMIT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/result.h, строка 332 · function

```
BOOST_OUTCOME_C_MSVC_FORCE_EMIT(outcome_make_result_status_code_failure_posix)
```

Границы Ctags с фрагментами · строки 332–365

```
336 Операция — using value_type = BOOST_OUTCOME_V2_NAMESPACE::experimental::system_code::value_type;
337 Вложенное определение — union type_punner_t
358 Операция — ;
359 Операция — static_assert(sizeof(pun.cpp) == sizeof(pun.c), "");
360 Объявляет — static constexpr size_t punoffset = offsetof(type_punner_t::cxx_status_code, flags);
361 Вызывает assert(bytes - offset >= sizeof(pun.cpp) - punoffset)
362 Объявляет — const size_t tocopy = std::min(bytes - offset, sizeof(pun.cpp) - punoffset);
363 Вызывает memcpy(out, (void *) &pun.c, sizeof(value_type))
364 Вызывает memcpy((void *) ((char *) out + offset), (const void *) ((const char *) &pun.c + punoffset), tocopy)
```

<a id="sym-1715640"></a>

## BOOST_OUTCOME_C_MSVC_FORCE_EMIT::type_punner_t::type_punner_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/result.h, строка 347 · function

```
BOOST_OUTCOME_C_MSVC_FORCE_EMIT::type_punner_t::type_punner_t(BOOST_OUTCOME_V2_NAMESPACE::experimental::status_result<intptr_t> res)
```

AST · строки 347–350

```
348 Инициализирует — : cpp(std::move(res))
349 Пустое тело функции.
```

<a id="sym-1715641"></a>

## BOOST_OUTCOME_C_MSVC_FORCE_EMIT::type_punner_t::~type_punner_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/result.h, строка 351 · function

```
BOOST_OUTCOME_C_MSVC_FORCE_EMIT::type_punner_t::~type_punner_t()
```

AST · строки 351–351

```
351 Пустое тело функции.
```

<a id="sym-1715642"></a>

## BOOST_OUTCOME_C_MSVC_FORCE_EMIT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/result.h, строка 366 · function

```
BOOST_OUTCOME_C_MSVC_FORCE_EMIT(outcome_make_result_status_code_failure_system)
```

Границы Ctags · строки 366–373

```
370 Объявляет — const auto *a = (const BOOST_OUTCOME_SYSTEM_ERROR2_NAMESPACE::system_code *) _a;
371 Объявляет — const auto *b = (const BOOST_OUTCOME_SYSTEM_ERROR2_NAMESPACE::system_code *) _b;
372 Возвращает *a == *b
```

<a id="sym-1715643"></a>

## BOOST_OUTCOME_C_MSVC_FORCE_EMIT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/result.h, строка 374 · function

```
BOOST_OUTCOME_C_MSVC_FORCE_EMIT(outcome_status_code_equal)
```

Границы Ctags · строки 374–380

```
378 Объявляет — const auto *a = (const BOOST_OUTCOME_SYSTEM_ERROR2_NAMESPACE::system_code *) _a;
379 Возвращает *a == (BOOST_OUTCOME_SYSTEM_ERROR2_NAMESPACE::errc) errcode
```

<a id="sym-1715644"></a>

## BOOST_OUTCOME_C_MSVC_FORCE_EMIT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/result.h, строка 381 · function

```
BOOST_OUTCOME_C_MSVC_FORCE_EMIT(outcome_status_code_equal_generic)
```

Границы Ctags · строки 381–389

```
385 Объявляет — static thread_local BOOST_OUTCOME_SYSTEM_ERROR2_NAMESPACE::system_code::string_ref msg((const char *) nullptr, 0);
386 Объявляет — const auto *a = (const BOOST_OUTCOME_SYSTEM_ERROR2_NAMESPACE::system_code *) _a;
387 Записывает в msg значение a->message()
388 Возвращает msg.c_str()
```

<a id="sym-1715645"></a>

## experimental::detail::outcome_make_result_failure_system_enum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/result.h, строка 397 · function

```
RetType experimental::detail::outcome_make_result_failure_system_enum(EnumType v)
```

AST · строки 397–425

```
399 Операция — using value_type = BOOST_OUTCOME_V2_NAMESPACE::experimental::system_code::value_type;
400 Объявляет — union type_punner_t { BOOST_OUTCOME_V2_NAMESPACE::experimental::status_result<intptr_t> cpp; struct cxx_status_code { intptr_t value; unsigned flags; cxx_status_code_system error; } c; explicit type_punner_t(BOOST_OUTCOME_V2_NAMESPACE::experimental::status_result<intptr_t> res) : cpp(std::move(res)) { } ~type_punner_t() {} } pun{BOOST_OUTCOME_V2_NAMESPACE::experimental::quick_status_code_from_enum_code<EnumType>(v)};
416 Объявляет — static constexpr size_t bytes = sizeof(RetType);
417 Объявляет — static constexpr size_t offset = offsetof(RetType, flags);
418 Объявляет — static constexpr size_t punoffset = offsetof(typename type_punner_t::cxx_status_code, flags);
419 Вызывает assert(bytes - offset >= sizeof(pun.cpp) - punoffset)
420 Объявляет — const size_t tocopy = std::min(bytes - offset, sizeof(pun.cpp) - punoffset);
421 Объявляет — RetType ret;
422 Вызывает memcpy(&ret, (void *) &pun.c, sizeof(value_type))
423 Вызывает memcpy((void *) ((char *) &ret + offset), (const void *) ((const char *) &pun.c + punoffset), tocopy)
424 Возвращает ret
```

<a id="sym-1715646"></a>

## experimental::detail::outcome_make_result_failure_system_enum::type_punner_t::type_punner_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/result.h, строка 410 · function

```
experimental::detail::outcome_make_result_failure_system_enum::type_punner_t::type_punner_t(BOOST_OUTCOME_V2_NAMESPACE::experimental::status_result<intptr_t> res)
```

AST · строки 410–413

```
411 Инициализирует — : cpp(std::move(res))
412 Пустое тело функции.
```

<a id="sym-1715647"></a>

## experimental::detail::outcome_make_result_failure_system_enum::type_punner_t::~type_punner_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/result.h, строка 414 · function

```
experimental::detail::outcome_make_result_failure_system_enum::type_punner_t::~type_punner_t()
```

AST · строки 414–414

```
414 Пустое тело функции.
```

<a id="sym-1715648"></a>

## mixins::mixin::mixin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/boost_error_code.hpp, строка 56 · prototype

```
mixins::mixin::mixin(boost::system::error_code ec)
```

[Разбор связанной реализации](symbols-1716.md#sym-1715674)

Комментарий исходника

```
! Implicit constructor from a `boost::system::error_code`
```

<a id="sym-1715649"></a>

## mixins::mixin::category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/boost_error_code.hpp, строка 59 · prototype

```
const boost::system::error_category & mixins::mixin::category() const
```

[Разбор связанной реализации](symbols-1716.md#sym-1715675)

Комментарий исходника

```
! Returns the error code category
```

<a id="sym-1715650"></a>

## _boost_error_code_domain::_make_string_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/boost_error_code.hpp, строка 75 · function

```
_base::string_ref _boost_error_code_domain::_make_string_ref(_error_code_type c)
```

AST с фрагментами · строки 75–96

```
77 Ветка препроцессора — #if defined(__cpp_exceptions) || defined(__EXCEPTIONS) || defined(_CPPUNWIND)
78   Фрагмент с неоднозначным синтаксисом — try
81 Объявляет — std::string msg = c.message();
82 Объявляет — auto *p = static_cast<char *>(malloc(msg.size() + 1));
83 Если (p == nullptr)
85   Возвращает _base::string_ref("failed to allocate message")
87 Вызывает memcpy(p, msg.c_str(), msg.size() + 1)
88 Возвращает _base::atomic_refcounted_string_ref(p, msg.size())
90 Ветка препроцессора — #if defined(__cpp_exceptions) || defined(__EXCEPTIONS) || defined(_CPPUNWIND)
91   Вложенное определение — catch(...)
```

<a id="sym-1715651"></a>

## _boost_error_code_domain::error_category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/boost_error_code.hpp, строка 104 · function

```
const _error_category_type & _boost_error_code_domain::error_category() const
```

Границы Ctags · строки 104–108

```
106 Объявляет — auto ptr = 0x0ea88ff382d94915 ^ this->id();
107 Возвращает *reinterpret_cast<const _error_category_type *>(ptr)
```

<a id="sym-1715652"></a>

## _boost_error_code_domain::_boost_error_code_domain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/boost_error_code.hpp, строка 111 · function

```
_boost_error_code_domain::_boost_error_code_domain(const _error_category_type & category)
```

AST · строки 111–117

```
112 Инициализирует — : _base(0x0ea88ff382d94915 ^ reinterpret_cast<_base::unique_id_type>(&category)) , _name("boost_error_code_domain(")
115 Вызывает _name.append(category.name())
116 Вызывает _name.push_back(')')
```

<a id="sym-1715653"></a>

## _boost_error_code_domain::_boost_error_code_domain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/boost_error_code.hpp, строка 118 · prototype

```
_boost_error_code_domain::_boost_error_code_domain(const _boost_error_code_domain &)
```

Явное объявление · строки 118–118

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715654"></a>

## _boost_error_code_domain::_boost_error_code_domain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/boost_error_code.hpp, строка 119 · prototype

```
_boost_error_code_domain::_boost_error_code_domain(_boost_error_code_domain &&)
```

Явное объявление · строки 119–119

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715655"></a>

## _boost_error_code_domain::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/boost_error_code.hpp, строка 120 · prototype

```
_boost_error_code_domain & _boost_error_code_domain::operator =(const _boost_error_code_domain &)
```

Явное объявление · строки 120–120

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1715656"></a>

## _boost_error_code_domain::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/boost_error_code.hpp, строка 121 · prototype

```
_boost_error_code_domain & _boost_error_code_domain::operator =(_boost_error_code_domain &&)
```

Явное объявление · строки 121–121

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1715657"></a>

## _boost_error_code_domain::~_boost_error_code_domain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/boost_error_code.hpp, строка 122 · prototype

```
_boost_error_code_domain::~_boost_error_code_domain()
```

Явное объявление · строки 122–122

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715658"></a>

## _boost_error_code_domain::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/boost_error_code.hpp, строка 124 · prototype

```
const _boost_error_code_domain * _boost_error_code_domain::get(_error_code_type ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1715659"></a>

## _boost_error_code_domain::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/boost_error_code.hpp, строка 126 · function

```
string_ref _boost_error_code_domain::name() const
```

AST · строки 126–126

```
126 Возвращает string_ref(_name.c_str(), _name.size())
```

<a id="sym-1715660"></a>

## _boost_error_code_domain::payload_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/boost_error_code.hpp, строка 128 · function

```
payload_info_t _boost_error_code_domain::payload_info() const
```

AST · строки 128–132

```
130 Возвращает {sizeof(value_type), sizeof(status_code_domain *) + sizeof(value_type), (alignof(value_type) > alignof(status_code_domain *)) ? alignof(value_type) : alignof(status_code_domain *)}
```

<a id="sym-1715661"></a>

## _boost_error_code_domain::_do_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/boost_error_code.hpp, строка 135 · prototype

```
bool _boost_error_code_domain::_do_failure(const status_code<void> & code) const
```

[Разбор связанной реализации](symbols-1716.md#sym-1715677)

<a id="sym-1715662"></a>

## _boost_error_code_domain::_do_equivalent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/boost_error_code.hpp, строка 136 · prototype

```
bool _boost_error_code_domain::_do_equivalent(const status_code<void> & code1,const status_code<void> & code2) const
```

[Разбор связанной реализации](symbols-1716.md#sym-1715678)

<a id="sym-1715663"></a>

## _boost_error_code_domain::_generic_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/boost_error_code.hpp, строка 137 · prototype

```
generic_code _boost_error_code_domain::_generic_code(const status_code<void> & code) const
```

[Разбор связанной реализации](symbols-1716.md#sym-1715679)

<a id="sym-1715664"></a>

## _boost_error_code_domain::_do_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/boost_error_code.hpp, строка 138 · prototype

```
string_ref _boost_error_code_domain::_do_message(const status_code<void> & code) const
```

[Разбор связанной реализации](symbols-1716.md#sym-1715680)

<a id="sym-1715665"></a>

## _boost_error_code_domain::_do_throw_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/boost_error_code.hpp, строка 140 · prototype

```
BOOST_OUTCOME_SYSTEM_ERROR2_NORETURN void _boost_error_code_domain::_do_throw_exception(const status_code<void> & code) const
```

[Разбор связанной реализации](symbols-1716.md#sym-1715681)

<a id="sym-1715666"></a>

## detail::boost_error_code_domain_from_category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/boost_error_code.hpp, строка 146 · function

```
_boost_error_code_domain * detail::boost_error_code_domain_from_category(const boost::system::error_category & category)
```

AST · строки 146–202

```
148 Объявляет — static constexpr size_t max_items = 64;
149 Объявляет — static struct storage_t { std::atomic<unsigned> _lock; union item_t { int _init; _boost_error_code_domain domain; constexpr item_t() : _init(0) { } ~item_t() {} } items[max_items]; size_t count{0}; void lock() { while(_lock.exchange(1, std::memory_order_acquire) != 0) ; } void unlock() { _lock.store(0, std::memory_order_release); } storage_t() {} ~storage_t() { lock(); for(size_t n = 0; n < count; n++) { items[n].domain.~_boost_error_code_domain(); } unlock(); } _boost_error_code_domain *add(const boost::system::error_category &category) { _boost_error_code_domain *ret = nullptr; lock(); for(size_t n = 0; n < count; n++) { if(items[n].domain.error_category() == category) { ret = &items[n].domain; break; } } if(ret == nullptr && count < max_items) { ret = new(BOOST_OUTCOME_SYSTEM_ERROR2_ADDRESS_OF(items[count++].domain)) _boost_error_code_domain(category); } unlock(); return ret; } } storage;
201 Возвращает storage.add(category)
```

<a id="sym-1715667"></a>

## detail::boost_error_code_domain_from_category::storage_t::item_t::item_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/boost_error_code.hpp, строка 156 · function

```
detail::boost_error_code_domain_from_category::storage_t::item_t::item_t()
```

AST · строки 156–159

```
157 Инициализирует — : _init(0)
158 Пустое тело функции.
```

<a id="sym-1715668"></a>

## detail::boost_error_code_domain_from_category::storage_t::item_t::~item_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/boost_error_code.hpp, строка 160 · function

```
detail::boost_error_code_domain_from_category::storage_t::item_t::~item_t()
```

AST · строки 160–160

```
160 Пустое тело функции.
```

<a id="sym-1715669"></a>

## detail::boost_error_code_domain_from_category::storage_t::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/boost_error_code.hpp, строка 164 · function

```
void detail::boost_error_code_domain_from_category::storage_t::lock()
```

AST · строки 164–168

```
166 Цикл с условием — while(_lock.exchange(1, std::memory_order_acquire) != 0)
167   Операция — ;
```

<a id="sym-1715670"></a>

## detail::boost_error_code_domain_from_category::storage_t::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/boost_error_code.hpp, строка 169 · function

```
void detail::boost_error_code_domain_from_category::storage_t::unlock()
```

Передаёт управление _lock.store с аргументами 0, std::memory_order_release. Сам вызов записан как отдельная инструкция.

AST · строки 169–169

```
169 Вызывает _lock.store(0, std::memory_order_release)
```

<a id="sym-1715671"></a>

## detail::boost_error_code_domain_from_category::storage_t::storage_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/boost_error_code.hpp, строка 171 · function

```
detail::boost_error_code_domain_from_category::storage_t::storage_t()
```

AST · строки 171–171

```
171 Пустое тело функции.
```

<a id="sym-1715672"></a>

## detail::boost_error_code_domain_from_category::storage_t::~storage_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/boost_error_code.hpp, строка 172 · function

```
detail::boost_error_code_domain_from_category::storage_t::~storage_t()
```

AST · строки 172–180

```
174 Вызывает lock()
175 Цикл — for(size_t n = 0; n < count; n++)
177   Вызывает items[n].domain.~_boost_error_code_domain()
179 Вызывает unlock()
```

<a id="sym-1715673"></a>

## detail::boost_error_code_domain_from_category::storage_t::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/boost_error_code.hpp, строка 181 · function

```
_boost_error_code_domain * detail::boost_error_code_domain_from_category::storage_t::add(const boost::system::error_category & category)
```

AST · строки 181–199

```
183 Объявляет — _boost_error_code_domain *ret = nullptr;
184 Вызывает lock()
185 Цикл — for(size_t n = 0; n < count; n++)
187   Если (items[n].domain.error_category() == category)
189     Записывает в ret значение &items[n].domain
190     Выходит из ближайшего цикла или switch — break;
193 Если (ret == nullptr && count < max_items)
195   Записывает в ret значение new(BOOST_OUTCOME_SYSTEM_ERROR2_ADDRESS_OF(items[count++].domain)) _boost_error_code_domain(category)
197 Вызывает unlock()
198 Возвращает ret
```

<a id="sym-1715674"></a>

## mixins::mixin::mixin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/boost_error_code.hpp, строка 208 · function

```
mixins::mixin::mixin(boost::system::error_code ec)
```

AST · строки 208–211

```
209 Инициализирует — : Base(typename Base::_value_type_constructor{}, _boost_error_code_domain::get(ec), ec.value())
210 Пустое тело функции.
```

<a id="sym-1715675"></a>

## mixins::mixin::category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/boost_error_code.hpp, строка 213 · function

```
const boost::system::error_category & mixins::mixin::category() const
```

Границы Ctags · строки 213–217

```
215 Объявляет — const auto &domain = static_cast<const _boost_error_code_domain &>(this->domain());
216 Возвращает domain.error_category()
```

<a id="sym-1715676"></a>

## _boost_error_code_domain::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/boost_error_code.hpp, строка 220 · function

```
const _boost_error_code_domain * _boost_error_code_domain::get(boost::system::error_code ec)
```

AST · строки 220–229

```
222 Объявляет — auto *p = detail::boost_error_code_domain_from_category(ec.category());
223 Вызывает assert(p != nullptr)
224 Если (p == nullptr)
226   Вызывает abort()
228 Возвращает p
```

<a id="sym-1715677"></a>

## _boost_error_code_domain::_do_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/boost_error_code.hpp, строка 232 · function

```
bool _boost_error_code_domain::_do_failure(const status_code<void> & code) const
```

AST · строки 232–236

```
234 Вызывает assert(code.domain() == *this)
235 Возвращает static_cast<const boost_error_code &>(code).value() != 0
```

<a id="sym-1715678"></a>

## _boost_error_code_domain::_do_equivalent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/boost_error_code.hpp, строка 238 · function

```
bool _boost_error_code_domain::_do_equivalent(const status_code<void> & code1,const status_code<void> & code2) const
```

AST · строки 238–276

```
240 Вызывает assert(code1.domain() == *this)
241 Объявляет — const auto &c1 = static_cast<const boost_error_code &>(code1);
242 Объявляет — const auto &cat1 = c1.category();
244 Если (code2.domain() == *this)
246   Объявляет — const auto &c2 = static_cast<const boost_error_code &>(code2);
247   Объявляет — const auto &cat2 = c2.category();
249   Если (cat1 == cat2)
251     Возвращает c1.value() == c2.value()
254   Возвращает false
257 Если (cat1 == boost::system::generic_category())
260   Объявляет — generic_code _c1(static_cast<errc>(c1.value()));
261   Возвращает _c1 == code2
264 Если (cat1 == boost::system::system_category())
267   Ветка препроцессора — #ifdef _WIN32
268     Объявляет — win32_code _c1((win32::DWORD) c1.value());
269     Возвращает _c1 == code2
270     Ветка препроцессора — #elif !defined(BOOST_OUTCOME_SYSTEM_ERROR2_NOT_POSIX)
271       Объявляет — posix_code _c1(c1.value());
272       Возвращает _c1 == code2
275 Возвращает false
```

<a id="sym-1715679"></a>

## _boost_error_code_domain::_generic_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/boost_error_code.hpp, строка 278 · function

```
generic_code _boost_error_code_domain::_generic_code(const status_code<void> & code) const
```

AST · строки 278–295

```
280 Вызывает assert(code.domain() == *this)
281 Объявляет — const auto &c = static_cast<const boost_error_code &>(code);
283 Объявляет — boost::system::error_condition cond(c.category().default_error_condition(c.value()));
284 Если (cond.category() == boost::system::generic_category())
286   Возвращает generic_code(static_cast<errc>(cond.value()))
288 Ветка препроцессора — #if !defined(BOOST_OUTCOME_SYSTEM_ERROR2_NOT_POSIX) && !defined(_WIN32)
289   Если (cond.category() == boost::system::system_category())
291     Возвращает generic_code(static_cast<errc>(cond.value()))
294 Возвращает errc::unknown
```

<a id="sym-1715680"></a>

## _boost_error_code_domain::_do_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/boost_error_code.hpp, строка 297 · function

```
_boost_error_code_domain::string_ref _boost_error_code_domain::_do_message(const status_code<void> & code) const
```

AST · строки 297–302

```
299 Вызывает assert(code.domain() == *this)
300 Объявляет — const auto &c = static_cast<const boost_error_code &>(code);
301 Возвращает _make_string_ref(_error_code_type(c.value(), c.category()))
```

<a id="sym-1715681"></a>

## _boost_error_code_domain::_do_throw_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/boost_error_code.hpp, строка 305 · function

```
BOOST_OUTCOME_SYSTEM_ERROR2_NORETURN void _boost_error_code_domain::_do_throw_exception(const status_code<void> & code) const
```

AST · строки 305–310

```
307 Вызывает assert(code.domain() == *this)
308 Объявляет — const auto &c = static_cast<const boost_error_code &>(code);
309 Выбрасывает исключение — throw boost::system::system_error(boost::system::error_code(c.value(), c.category()));
```

<a id="sym-1715682"></a>

## boost::system::make_status_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/boost_error_code.hpp, строка 322 · function

```
BOOST_OUTCOME_SYSTEM_ERROR2_NAMESPACE::erased_status_code<int> boost::system::make_status_code(error_code c)
```

AST · строки 322–330

```
324 Если (c.category() == detail::interop_category())
327   Возвращает std::make_status_code(std::error_code(c))
329 Возвращает BOOST_OUTCOME_SYSTEM_ERROR2_NAMESPACE::boost_error_code(c)
```

<a id="sym-1715683"></a>

## _com_code_domain::_make_string_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/com_code.hpp, строка 70 · function

```
_base::string_ref _com_code_domain::_make_string_ref(HRESULT c,wchar_t * perrinfo=nullptr)
```

AST · строки 70–126

```
75 Объявляет — _com_error ce(c, perrinfo);
76 Ветка препроцессора — #ifdef _UNICODE
77   Объявляет — win32::DWORD wlen = (win32::DWORD) wcslen(ce.ErrorMessage());
78   Объявляет — size_t allocation = wlen + (wlen >> 1);
79   Объявляет — win32::DWORD bytes;
80   Если (wlen == 0)
82     Возвращает _base::string_ref("failed to get message from system")
84   Цикл — for(;;)
86     Объявляет — auto *p = static_cast<char *>(malloc(allocation));
87     Если (p == nullptr)
89       Возвращает _base::string_ref("failed to get message from system")
91     Записывает в bytes значение win32::WideCharToMultiByte(65001 /*CP_UTF8*/, 0, ce.ErrorMessage(), (int) (wlen + 1), p, (int) allocation, nullptr, nullptr)
92     Если (bytes != 0)
94       Объявляет — char *end = strchr(p, 0);
95       Цикл с условием — while(end[-1] == 10 || end[-1] == 13)
97         Операция — --end
99       Записывает в *end значение 0
100       Возвращает _base::atomic_refcounted_string_ref(p, end - p)
102     Вызывает free(p)
103     Если (win32::GetLastError() == 0x7a /*ERROR_INSUFFICIENT_BUFFER*/)
105       Обновляет allocation операцией += с allocation >> 2
106       Переходит к следующей итерации — continue;
108     Возвращает _base::string_ref("failed to get message from system")
110   Ветка препроцессора — #else
111     Объявляет — auto wlen = static_cast<win32::DWORD>(strlen(ce.ErrorMessage()));
112     Объявляет — auto *p = static_cast<char *>(malloc(wlen + 1));
113     Если (p == nullptr)
115       Возвращает _base::string_ref("failed to get message from system")
117     Вызывает memcpy(p, ce.ErrorMessage(), wlen + 1)
118     Объявляет — char *end = strchr(p, 0);
119     Цикл с условием — while(end[-1] == 10 || end[-1] == 13)
121       Операция — --end
123     Записывает в *end значение 0
124     Возвращает _base::atomic_refcounted_string_ref(p, end - p)
```

<a id="sym-1715684"></a>

## _com_code_domain::_com_code_domain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/com_code.hpp, строка 135 · function

```
_com_code_domain::_com_code_domain(typename _base::unique_id_type id=0xdc8275428b4effac)
```

AST · строки 135–138

```
136 Инициализирует — : _base(id)
137 Пустое тело функции.
```

<a id="sym-1715685"></a>

## _com_code_domain::_com_code_domain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/com_code.hpp, строка 139 · prototype

```
_com_code_domain::_com_code_domain(const _com_code_domain &)
```

Явное объявление · строки 139–139

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715686"></a>

## _com_code_domain::_com_code_domain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/com_code.hpp, строка 140 · prototype

```
_com_code_domain::_com_code_domain(_com_code_domain &&)
```

Явное объявление · строки 140–140

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715687"></a>

## _com_code_domain::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/com_code.hpp, строка 141 · prototype

```
_com_code_domain & _com_code_domain::operator =(const _com_code_domain &)
```

Явное объявление · строки 141–141

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1715688"></a>

## _com_code_domain::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/com_code.hpp, строка 142 · prototype

```
_com_code_domain & _com_code_domain::operator =(_com_code_domain &&)
```

Явное объявление · строки 142–142

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1715689"></a>

## _com_code_domain::~_com_code_domain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/com_code.hpp, строка 143 · prototype

```
_com_code_domain::~_com_code_domain()
```

Явное объявление · строки 143–143

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715690"></a>

## _com_code_domain::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/com_code.hpp, строка 146 · prototype

```
const _com_code_domain & _com_code_domain::get()
```

[Разбор связанной реализации](symbols-1716.md#sym-1715698)

Комментарий исходника

```
! Constexpr singleton getter. Returns the constexpr com_code_domain variable.
```

<a id="sym-1715691"></a>

## _com_code_domain::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/com_code.hpp, строка 148 · function

```
string_ref _com_code_domain::name() const
```

Возвращает результат string_ref с аргументами "COM domain". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–148

```
148 Возвращает string_ref("COM domain")
```

<a id="sym-1715692"></a>

## _com_code_domain::payload_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/com_code.hpp, строка 150 · function

```
payload_info_t _com_code_domain::payload_info() const
```

AST · строки 150–154

```
152 Возвращает {sizeof(value_type), sizeof(status_code_domain *) + sizeof(value_type), (alignof(value_type) > alignof(status_code_domain *)) ? alignof(value_type) : alignof(status_code_domain *)}
```

<a id="sym-1715693"></a>

## _com_code_domain::_do_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/com_code.hpp, строка 157 · function

```
bool _com_code_domain::_do_failure(const status_code<void> & code) const
```

AST · строки 157–161

```
159 Вызывает assert(code.domain() == *this)
160 Возвращает static_cast<const com_code &>(code).value() < 0
```

<a id="sym-1715694"></a>

## _com_code_domain::_do_equivalent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/com_code.hpp, строка 164 · function

```
bool _com_code_domain::_do_equivalent(const status_code<void> & code1,const status_code<void> & code2) const
```

AST · строки 164–212

```
166 Вызывает assert(code1.domain() == *this)
167 Объявляет — const auto &c1 = static_cast<const com_code &>(code1);
168 Если (code2.domain() == *this)
170   Объявляет — const auto &c2 = static_cast<const com_code &>(code2);
171   Возвращает c1.value() == c2.value()
173 Если ((c1.value() & FACILITY_NT_BIT) != 0)
175   Если (code2.domain() == nt_code_domain)
177     Объявляет — const auto &c2 = static_cast<const nt_code &>(code2);
178     Если (c2.value() == (c1.value() & ~FACILITY_NT_BIT))
180       Возвращает true
183   Иначе
183     Если (code2.domain() == generic_code_domain)
185       Объявляет — const auto &c2 = static_cast<const generic_code &>(code2);
186       Если (static_cast<int>(c2.value()) == _nt_code_domain::_nt_code_to_errno(c1.value() & ~FACILITY_NT_BIT))
188         Возвращает true
192 Иначе
192   Если (HRESULT_FACILITY(c1.value()) == FACILITY_WIN32)
194     Если (code2.domain() == win32_code_domain)
196       Объявляет — const auto &c2 = static_cast<const win32_code &>(code2);
197       Если (c2.value() == HRESULT_CODE(c1.value()))
199         Возвращает true
202     Иначе
202       Если (code2.domain() == generic_code_domain)
204         Объявляет — const auto &c2 = static_cast<const generic_code &>(code2);
205         Если (static_cast<int>(c2.value()) == _win32_code_domain::_win32_code_to_errno(HRESULT_CODE(c1.value())))
207           Возвращает true
211 Возвращает false
```

<a id="sym-1715695"></a>

## _com_code_domain::_generic_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/com_code.hpp, строка 213 · function

```
generic_code _com_code_domain::_generic_code(const status_code<void> & code) const
```

AST · строки 213–230

```
215 Вызывает assert(code.domain() == *this)
216 Объявляет — const auto &c1 = static_cast<const com_code &>(code);
217 Если (c1.value() == S_OK)
219   Возвращает generic_code(errc::success)
221 Если ((c1.value() & FACILITY_NT_BIT) != 0)
223   Возвращает generic_code(static_cast<errc>(_nt_code_domain::_nt_code_to_errno(c1.value() & ~FACILITY_NT_BIT)))
225 Если (HRESULT_FACILITY(c1.value()) == FACILITY_WIN32)
227   Возвращает generic_code(static_cast<errc>(_win32_code_domain::_win32_code_to_errno(HRESULT_CODE(c1.value()))))
229 Возвращает generic_code(errc::unknown)
```

<a id="sym-1715696"></a>

## _com_code_domain::_do_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/com_code.hpp, строка 231 · function

```
string_ref _com_code_domain::_do_message(const status_code<void> & code) const
```

AST · строки 231–236

```
233 Вызывает assert(code.domain() == *this)
234 Объявляет — const auto &c = static_cast<const com_code &>(code);
235 Возвращает _make_string_ref(c.value())
```

<a id="sym-1715697"></a>

## _com_code_domain::_do_throw_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/com_code.hpp, строка 238 · function

```
BOOST_OUTCOME_SYSTEM_ERROR2_NORETURN void _com_code_domain::_do_throw_exception(const status_code<void> & code) const
```

AST · строки 238–243

```
240 Вызывает assert(code.domain() == *this)
241 Объявляет — const auto &c = static_cast<const com_code &>(code);
242 Выбрасывает исключение — throw status_error<_com_code_domain>(c);
```

<a id="sym-1715698"></a>

## _com_code_domain::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/com_code.hpp, строка 248 · function

```
const _com_code_domain & _com_code_domain::get()
```

Границы Ctags · строки 248–251

```
250 Возвращает com_code_domain
```

<a id="sym-1715699"></a>

## detail::cstrlen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/config.hpp, строка 239 · function

```
size_t detail::cstrlen(const char * str)
```

AST · строки 239–245

```
241 Объявляет — const char *end = nullptr;
242 Цикл — for(end = str; *end != 0; ++end) // NOLINT
243   Операция — ;
244 Возвращает end - str
```

<a id="sym-1715700"></a>

## detail::bit_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/config.hpp, строка 301 · function

```
requires (is_bit_castable<To,From>::value && is_union_castable<To,From>::value && (!std::is_trivially_copyable_v<From>||!std::is_trivially_copyable_v<To>))To detail::bit_cast(const From & from)
```

AST · строки 301–304

```
303 Возвращает bit_cast_union<To, From>{from}.target
```

<a id="sym-1715701"></a>

## detail::bit_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/config.hpp, строка 310 · function

```
requires (is_bit_castable<To,From>::value &&!is_union_castable<To,From>::value && (!std::is_trivially_copyable_v<From>||!std::is_trivially_copyable_v<To>))To detail::bit_cast(const From & from)
```

AST · строки 310–316

```
313 Объявляет — bit_cast_union<To, From> ret;
314 Вызывает memmove(&ret.source, &from, sizeof(ret.source))
315 Возвращает ret.target
```

<a id="sym-1715702"></a>

## detail::BOOST_OUTCOME_SYSTEM_ERROR2_TEMPLATE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/config.hpp, строка 318 · function

```
detail::BOOST_OUTCOME_SYSTEM_ERROR2_TEMPLATE(class To,class From,int=5)
```

Границы Ctags · строки 318–322

```
322 Возвращает static_cast<To>(from)
```

<a id="sym-1715703"></a>

## detail::BOOST_OUTCOME_SYSTEM_ERROR2_TEMPLATE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/config.hpp, строка 328 · function

```
detail::BOOST_OUTCOME_SYSTEM_ERROR2_TEMPLATE(class To,class From,long=5)
```

Границы Ctags · строки 328–332

```
332 Возвращает bit_cast_union<To, From>{from}.target
```

<a id="sym-1715704"></a>

## detail::BOOST_OUTCOME_SYSTEM_ERROR2_TEMPLATE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/config.hpp, строка 337 · function

```
detail::BOOST_OUTCOME_SYSTEM_ERROR2_TEMPLATE(class To,class From,short=5)
```

Границы Ctags · строки 337–346

```
343 Объявляет — bit_cast_union<To, From> ret;
344 Вызывает memmove(&ret.source, &from, sizeof(ret.source))
345 Возвращает ret.target
```

<a id="sym-1715705"></a>

## detail::padded_erasure_object::padded_erasure_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/config.hpp, строка 379 · function

```
detail::padded_erasure_object::padded_erasure_object(const ErasedType & v)
```

AST · строки 379–383

```
380 Инициализирует — : value(v) , padding{}
382 Пустое тело функции.
```

<a id="sym-1715706"></a>

## detail::BOOST_OUTCOME_SYSTEM_ERROR2_TEMPLATE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/config.hpp, строка 386 · function

```
detail::BOOST_OUTCOME_SYSTEM_ERROR2_TEMPLATE(class To,class From)
```

Границы Ctags · строки 386–388

```
388 Возвращает bit_cast<To>(from)
```

<a id="sym-1715707"></a>

## detail::BOOST_OUTCOME_SYSTEM_ERROR2_TEMPLATE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/config.hpp, строка 392 · function

```
detail::BOOST_OUTCOME_SYSTEM_ERROR2_TEMPLATE(class To,class From,long=5)
```

Границы Ctags · строки 392–394

```
394 Возвращает static_cast<To>(bit_cast<erasure_integer_type<From, To>>(from))
```

<a id="sym-1715708"></a>

## detail::BOOST_OUTCOME_SYSTEM_ERROR2_TEMPLATE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/config.hpp, строка 396 · function

```
detail::BOOST_OUTCOME_SYSTEM_ERROR2_TEMPLATE(class To,class From,int=5)
```

Границы Ctags · строки 396–398

```
398 Возвращает bit_cast<To>(static_cast<erasure_integer_type<To, From>>(from))
```

<a id="sym-1715709"></a>

## detail::BOOST_OUTCOME_SYSTEM_ERROR2_TEMPLATE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/config.hpp, строка 400 · function

```
detail::BOOST_OUTCOME_SYSTEM_ERROR2_TEMPLATE(class To,class From,short=5)
```

Границы Ctags · строки 400–402

```
402 Возвращает bit_cast<padded_erasure_object<To, sizeof(From) - sizeof(To)>>(from).value
```

<a id="sym-1715710"></a>

## detail::BOOST_OUTCOME_SYSTEM_ERROR2_TEMPLATE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/config.hpp, строка 404 · function

```
detail::BOOST_OUTCOME_SYSTEM_ERROR2_TEMPLATE(class To,class From,char=5)
```

Границы Ctags · строки 404–406

```
406 Возвращает bit_cast<To>(padded_erasure_object<From, sizeof(To) - sizeof(From)>{from})
```

<a id="sym-1715711"></a>

## detail::BOOST_OUTCOME_SYSTEM_ERROR2_TEMPLATE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/config.hpp, строка 408 · function

```
detail::BOOST_OUTCOME_SYSTEM_ERROR2_TEMPLATE(class To,class From,short=5)
```

Границы Ctags · строки 408–410

```
410 Возвращает bit_cast<padded_erasure_object<To, sizeof(From) - sizeof(To)>>(from).value
```

<a id="sym-1715712"></a>

## detail::BOOST_OUTCOME_SYSTEM_ERROR2_TEMPLATE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/config.hpp, строка 412 · function

```
detail::BOOST_OUTCOME_SYSTEM_ERROR2_TEMPLATE(class To,class From,char=5)
```

Границы Ctags · строки 412–414

```
414 Возвращает bit_cast<To>(padded_erasure_object<From, sizeof(To) - sizeof(From)>{from})
```

<a id="sym-1715713"></a>

## detail::avoid_stdio_include::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/config.hpp, строка 434 · prototype

```
ptrdiff_t detail::avoid_stdio_include::write(int,const void *,size_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1715714"></a>

## detail::do_fatal_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/config.hpp, строка 446 · function

```
void detail::do_fatal_exit(const char * msg)
```

AST · строки 446–452

```
448 Объявляет — using namespace avoid_stdio_include;
449 Вызывает write(2 /*stderr*/, msg, cstrlen(msg))
450 Вызывает write(2 /*stderr*/, "\n", 1)
451 Вызывает abort()
```

<a id="sym-1715715"></a>

## errored_status_code::_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/errored_status_code.hpp, строка 53 · function

```
void errored_status_code::_check()
```

AST · строки 53–59

```
55 Если (_base::success())
57   Вызывает std::terminate()
```

<a id="sym-1715716"></a>

## errored_status_code::errored_status_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/errored_status_code.hpp, строка 70 · prototype

```
errored_status_code::errored_status_code()
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715717"></a>

## errored_status_code::errored_status_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/errored_status_code.hpp, строка 72 · prototype

```
errored_status_code::errored_status_code(const errored_status_code &)
```

Явное объявление · строки 72–72

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715718"></a>

## errored_status_code::errored_status_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/errored_status_code.hpp, строка 74 · prototype

```
errored_status_code::errored_status_code(errored_status_code &&)
```

Явное объявление · строки 74–74

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715719"></a>

## errored_status_code::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/errored_status_code.hpp, строка 76 · prototype

```
errored_status_code & errored_status_code::operator =(const errored_status_code &)
```

Явное объявление · строки 76–76

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1715720"></a>

## errored_status_code::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/errored_status_code.hpp, строка 78 · prototype

```
errored_status_code & errored_status_code::operator =(errored_status_code &&)
```

Явное объявление · строки 78–78

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1715721"></a>

## errored_status_code::~errored_status_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/errored_status_code.hpp, строка 79 · prototype

```
errored_status_code::~errored_status_code()
```

Явное объявление · строки 79–79

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715722"></a>

## errored_status_code::errored_status_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/errored_status_code.hpp, строка 82 · function

```
errored_status_code::errored_status_code(const _base & o)
```

AST · строки 82–86

```
83 Инициализирует — : _base(o)
85 Вызывает _check()
```

<a id="sym-1715723"></a>

## errored_status_code::errored_status_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/errored_status_code.hpp, строка 88 · function

```
errored_status_code::errored_status_code(_base && o)
```

AST · строки 88–92

```
89 Инициализирует — : _base(static_cast<_base &&>(o))
91 Вызывает _check()
```

<a id="sym-1715724"></a>

## errored_status_code::errored_status_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/errored_status_code.hpp, строка 104 · function

```
errored_status_code::errored_status_code(T && v,Args &&...args)
```

AST · строки 104–108

```
105 Инициализирует — : errored_status_code(make_status_code(static_cast<T &&>(v), static_cast<Args &&>(args)...))
107 Вызывает _check()
```

<a id="sym-1715725"></a>

## errored_status_code::BOOST_OUTCOME_SYSTEM_ERROR2_TEMPLATE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/errored_status_code.hpp, строка 111 · function

```
errored_status_code::BOOST_OUTCOME_SYSTEM_ERROR2_TEMPLATE(class Enum,class QuickStatusCodeType=typename quick_status_code_from_enum<Enum>::code_type)
```

Передаёт управление _check без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 111–118

```
117 Вызывает _check()
```

<a id="sym-1715726"></a>

## errored_status_code::errored_status_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/errored_status_code.hpp, строка 121 · function

```
errored_status_code::errored_status_code(in_place_t _,Args &&...args)
```

AST · строки 121–125

```
122 Инициализирует — : _base(_, static_cast<Args &&>(args)...)
124 Вызывает _check()
```

<a id="sym-1715727"></a>

## errored_status_code::errored_status_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/errored_status_code.hpp, строка 128 · function

```
errored_status_code::errored_status_code(in_place_t _,std::initializer_list<T> il,Args &&...args)
```

AST · строки 128–133

```
130 Инициализирует — : _base(_, il, static_cast<Args &&>(args)...)
132 Вызывает _check()
```

<a id="sym-1715728"></a>

## errored_status_code::errored_status_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/errored_status_code.hpp, строка 135 · function

```
errored_status_code::errored_status_code(const value_type & v)
```

AST · строки 135–139

```
136 Инициализирует — : _base(v)
138 Вызывает _check()
```

<a id="sym-1715729"></a>

## errored_status_code::errored_status_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/errored_status_code.hpp, строка 141 · function

```
errored_status_code::errored_status_code(value_type && v)
```

AST · строки 141–145

```
142 Инициализирует — : _base(static_cast<value_type &&>(v))
144 Вызывает _check()
```

<a id="sym-1715730"></a>

## errored_status_code::BOOST_OUTCOME_SYSTEM_ERROR2_TREQUIRES

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/errored_status_code.hpp, строка 151 · function

```
class:ErasedType errored_status_code::BOOST_OUTCOME_SYSTEM_ERROR2_TREQUIRES(BOOST_OUTCOME_SYSTEM_ERROR2_TPRED (detail::domain_value_type_erasure_is_safe<domain_type,detail::erased<ErasedType>>::value))
```

Границы Ctags · строки 151–157

```
155 Вызывает assert(v.domain() == this->domain())
156 Вызывает _check()
```

<a id="sym-1715731"></a>

## errored_status_code::success

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/errored_status_code.hpp, строка 160 · function

```
bool errored_status_code::success() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 160–160

```
160 Возвращает false
```

<a id="sym-1715732"></a>

## errored_status_code::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/errored_status_code.hpp, строка 162 · function

```
const value_type & errored_status_code::value() const
```

Границы Ctags · строки 162–162

```
162 Возвращает this->_value
```

<a id="sym-1715733"></a>

## errored_status_code::_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/errored_status_code.hpp, строка 178 · function

```
void errored_status_code::_check()
```

AST · строки 178–184

```
180 Если (_base::success())
182   Вызывает std::terminate()
```

<a id="sym-1715734"></a>

## errored_status_code::errored_status_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/errored_status_code.hpp, строка 192 · prototype

```
errored_status_code::errored_status_code()
```

Явное объявление · строки 192–192

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715735"></a>

## errored_status_code::errored_status_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/errored_status_code.hpp, строка 194 · prototype

```
errored_status_code::errored_status_code(const errored_status_code &)
```

Явное объявление · строки 194–194

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715736"></a>

## errored_status_code::errored_status_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/errored_status_code.hpp, строка 196 · prototype

```
errored_status_code::errored_status_code(errored_status_code &&)
```

Явное объявление · строки 196–196

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715737"></a>

## errored_status_code::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/errored_status_code.hpp, строка 198 · prototype

```
errored_status_code & errored_status_code::operator =(const errored_status_code &)
```

Явное объявление · строки 198–198

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1715738"></a>

## errored_status_code::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/errored_status_code.hpp, строка 200 · prototype

```
errored_status_code & errored_status_code::operator =(errored_status_code &&)
```

Явное объявление · строки 200–200

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1715739"></a>

## errored_status_code::~errored_status_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/errored_status_code.hpp, строка 201 · prototype

```
errored_status_code::~errored_status_code()
```

Явное объявление · строки 201–201

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715740"></a>

## errored_status_code::errored_status_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/errored_status_code.hpp, строка 204 · function

```
errored_status_code::errored_status_code(const _base & o)
```

AST · строки 204–208

```
205 Инициализирует — : _base(o)
207 Вызывает _check()
```

<a id="sym-1715741"></a>

## errored_status_code::errored_status_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/errored_status_code.hpp, строка 210 · function

```
errored_status_code::errored_status_code(_base && o)
```

AST · строки 210–214

```
211 Инициализирует — : _base(static_cast<_base &&>(o))
213 Вызывает _check()
```

<a id="sym-1715742"></a>

## errored_status_code::BOOST_OUTCOME_SYSTEM_ERROR2_TPRED

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/errored_status_code.hpp, строка 220 · function

```
errored_status_code::BOOST_OUTCOME_SYSTEM_ERROR2_TPRED(detail::domain_value_type_erasure_is_safe<detail::erased<ErasedType>,DomainType>::value)
```

Передаёт управление _check без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 220–226

```
225 Вызывает _check()
```

<a id="sym-1715743"></a>

## errored_status_code::BOOST_OUTCOME_SYSTEM_ERROR2_TPRED

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/errored_status_code.hpp, строка 230 · function

```
errored_status_code::BOOST_OUTCOME_SYSTEM_ERROR2_TPRED(detail::domain_value_type_erasure_is_safe<detail::erased<ErasedType>,DomainType>::value)
```

Передаёт управление _check без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 230–236

```
235 Вызывает _check()
```

<a id="sym-1715744"></a>

## errored_status_code::BOOST_OUTCOME_SYSTEM_ERROR2_TREQUIRES

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/errored_status_code.hpp, строка 239 · function

```
class:DomainType errored_status_code::BOOST_OUTCOME_SYSTEM_ERROR2_TREQUIRES(BOOST_OUTCOME_SYSTEM_ERROR2_TPRED (detail::domain_value_type_erasure_is_safe<detail::erased<ErasedType>,DomainType>::value))
```

Передаёт управление _check без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 239–244

```
243 Вызывает _check()
```

<a id="sym-1715745"></a>

## errored_status_code::BOOST_OUTCOME_SYSTEM_ERROR2_TREQUIRES

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/errored_status_code.hpp, строка 247 · function

```
class:DomainType errored_status_code::BOOST_OUTCOME_SYSTEM_ERROR2_TREQUIRES(BOOST_OUTCOME_SYSTEM_ERROR2_TPRED (detail::domain_value_type_erasure_is_safe<detail::erased<ErasedType>,DomainType>::value))
```

Передаёт управление _check без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 247–252

```
251 Вызывает _check()
```

<a id="sym-1715746"></a>

## errored_status_code::errored_status_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/errored_status_code.hpp, строка 262 · function

```
errored_status_code::errored_status_code(T && v,Args &&...args)
```

AST · строки 262–266

```
263 Инициализирует — : errored_status_code(make_status_code(static_cast<T &&>(v), static_cast<Args &&>(args)...))
265 Вызывает _check()
```

<a id="sym-1715747"></a>

## errored_status_code::BOOST_OUTCOME_SYSTEM_ERROR2_TEMPLATE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/errored_status_code.hpp, строка 268 · function

```
errored_status_code::BOOST_OUTCOME_SYSTEM_ERROR2_TEMPLATE(class Enum,class QuickStatusCodeType=typename quick_status_code_from_enum<Enum>::code_type)
```

Передаёт управление _check без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 268–275

```
274 Вызывает _check()
```

<a id="sym-1715748"></a>

## errored_status_code::errored_status_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/errored_status_code.hpp, строка 279 · function

```
errored_status_code::errored_status_code(in_place_t _,const status_code<void> & v)
```

AST · строки 279–283

```
280 Инициализирует — : _base(_, v)
282 Вызывает _check()
```

<a id="sym-1715749"></a>

## errored_status_code::success

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/errored_status_code.hpp, строка 287 · function

```
bool errored_status_code::success() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 287–287

```
287 Возвращает false
```

<a id="sym-1715750"></a>

## errored_status_code::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/errored_status_code.hpp, строка 289 · function

```
value_type errored_status_code::value() const
```

AST · строки 289–289

```
289 Возвращает this->_value
```

<a id="sym-1715751"></a>

## operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/errored_status_code.hpp, строка 308 · function

```
bool operator ==(const errored_status_code<DomainType1> & a,const errored_status_code<DomainType2> & b)
```

AST · строки 308–311

```
310 Возвращает a.equivalent(static_cast<const status_code<DomainType2> &>(b))
```

<a id="sym-1715752"></a>

## operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/errored_status_code.hpp, строка 313 · function

```
bool operator ==(const status_code<DomainType1> & a,const errored_status_code<DomainType2> & b)
```

AST · строки 313–316

```
315 Возвращает a.equivalent(static_cast<const status_code<DomainType2> &>(b))
```

<a id="sym-1715753"></a>

## operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/errored_status_code.hpp, строка 318 · function

```
bool operator ==(const errored_status_code<DomainType1> & a,const status_code<DomainType2> & b)
```

AST · строки 318–321

```
320 Возвращает static_cast<const status_code<DomainType1> &>(a).equivalent(b)
```

<a id="sym-1715754"></a>

## operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/errored_status_code.hpp, строка 324 · function

```
bool operator !=(const errored_status_code<DomainType1> & a,const errored_status_code<DomainType2> & b)
```

AST · строки 324–327

```
326 Возвращает !a.equivalent(static_cast<const status_code<DomainType2> &>(b))
```

<a id="sym-1715755"></a>

## operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/errored_status_code.hpp, строка 329 · function

```
bool operator !=(const status_code<DomainType1> & a,const errored_status_code<DomainType2> & b)
```

AST · строки 329–332

```
331 Возвращает !a.equivalent(static_cast<const status_code<DomainType2> &>(b))
```

<a id="sym-1715756"></a>

## operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/errored_status_code.hpp, строка 334 · function

```
bool operator !=(const errored_status_code<DomainType1> & a,const status_code<DomainType2> & b)
```

AST · строки 334–337

```
336 Возвращает !static_cast<const status_code<DomainType1> &>(a).equivalent(b)
```

<a id="sym-1715757"></a>

## operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/errored_status_code.hpp, строка 378 · function

```
bool operator ==(const errored_status_code<DomainType1> & a,const T & b)
```

AST · строки 378–381

```
380 Возвращает a.equivalent(QuickStatusCodeType(b))
```

<a id="sym-1715758"></a>

## operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/errored_status_code.hpp, строка 386 · function

```
bool operator ==(const T & a,const errored_status_code<DomainType1> & b)
```

AST · строки 386–389

```
388 Возвращает b.equivalent(QuickStatusCodeType(a))
```

<a id="sym-1715759"></a>

## operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/errored_status_code.hpp, строка 394 · function

```
bool operator !=(const errored_status_code<DomainType1> & a,const T & b)
```

AST · строки 394–397

```
396 Возвращает !a.equivalent(QuickStatusCodeType(b))
```

<a id="sym-1715760"></a>

## operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/errored_status_code.hpp, строка 402 · function

```
bool operator !=(const T & a,const errored_status_code<DomainType1> & b)
```

AST · строки 402–405

```
404 Возвращает !b.equivalent(QuickStatusCodeType(a))
```

<a id="sym-1715761"></a>

## detail::generic_code_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/generic_code.hpp, строка 126 · function

```
BOOST_OUTCOME_SYSTEM_ERROR2_CONSTEXPR14 const char * detail::generic_code_message(errc code)
```

AST · строки 126–293

```
128 Выбор ветви — switch(code)
130   Ветка errc::success
131     Возвращает "Success"
132   Ветка errc::address_family_not_supported
133     Возвращает "Address family not supported by protocol"
134   Ветка errc::address_in_use
135     Возвращает "Address already in use"
136   Ветка errc::address_not_available
137     Возвращает "Cannot assign requested address"
138   Ветка errc::already_connected
139     Возвращает "Transport endpoint is already connected"
140   Ветка errc::argument_list_too_long
141     Возвращает "Argument list too long"
142   Ветка errc::argument_out_of_domain
143     Возвращает "Numerical argument out of domain"
144   Ветка errc::bad_address
145     Возвращает "Bad address"
146   Ветка errc::bad_file_descriptor
147     Возвращает "Bad file descriptor"
148   Ветка errc::bad_message
149     Возвращает "Bad message"
150   Ветка errc::broken_pipe
151     Возвращает "Broken pipe"
152   Ветка errc::connection_aborted
153     Возвращает "Software caused connection abort"
154   Ветка errc::connection_already_in_progress
155     Возвращает "Operation already in progress"
156   Ветка errc::connection_refused
157     Возвращает "Connection refused"
158   Ветка errc::connection_reset
159     Возвращает "Connection reset by peer"
160   Ветка errc::cross_device_link
161     Возвращает "Invalid cross-device link"
162   Ветка errc::destination_address_required
163     Возвращает "Destination address required"
164   Ветка errc::device_or_resource_busy
165     Возвращает "Device or resource busy"
166   Ветка errc::directory_not_empty
167     Возвращает "Directory not empty"
168   Ветка errc::executable_format_error
169     Возвращает "Exec format error"
170   Ветка errc::file_exists
171     Возвращает "File exists"
172   Ветка errc::file_too_large
173     Возвращает "File too large"
174   Ветка errc::filename_too_long
175     Возвращает "File name too long"
176   Ветка errc::function_not_supported
177     Возвращает "Function not implemented"
178   Ветка errc::host_unreachable
179     Возвращает "No route to host"
180   Ветка errc::identifier_removed
181     Возвращает "Identifier removed"
182   Ветка errc::illegal_byte_sequence
183     Возвращает "Invalid or incomplete multibyte or wide character"
184   Ветка errc::inappropriate_io_control_operation
185     Возвращает "Inappropriate ioctl for device"
186   Ветка errc::interrupted
187     Возвращает "Interrupted system call"
188   Ветка errc::invalid_argument
189     Возвращает "Invalid argument"
190   Ветка errc::invalid_seek
191     Возвращает "Illegal seek"
192   Ветка errc::io_error
193     Возвращает "Input/output error"
194   Ветка errc::is_a_directory
195     Возвращает "Is a directory"
196   Ветка errc::message_size
197     Возвращает "Message too long"
198   Ветка errc::network_down
199     Возвращает "Network is down"
200   Ветка errc::network_reset
201     Возвращает "Network dropped connection on reset"
202   Ветка errc::network_unreachable
203     Возвращает "Network is unreachable"
204   Ветка errc::no_buffer_space
205     Возвращает "No buffer space available"
206   Ветка errc::no_child_process
207     Возвращает "No child processes"
208   Ветка errc::no_link
209     Возвращает "Link has been severed"
210   Ветка errc::no_lock_available
211     Возвращает "No locks available"
212   Ветка errc::no_message
213     Возвращает "No message of desired type"
214   Ветка errc::no_protocol_option
215     Возвращает "Protocol not available"
216   Ветка errc::no_space_on_device
217     Возвращает "No space left on device"
218   Ветка errc::no_stream_resources
219     Возвращает "Out of streams resources"
220   Ветка errc::no_such_device_or_address
221     Возвращает "No such device or address"
222   Ветка errc::no_such_device
223     Возвращает "No such device"
224   Ветка errc::no_such_file_or_directory
225     Возвращает "No such file or directory"
226   Ветка errc::no_such_process
227     Возвращает "No such process"
228   Ветка errc::not_a_directory
229     Возвращает "Not a directory"
230   Ветка errc::not_a_socket
231     Возвращает "Socket operation on non-socket"
232   Ветка errc::not_a_stream
233     Возвращает "Device not a stream"
234   Ветка errc::not_connected
235     Возвращает "Transport endpoint is not connected"
236   Ветка errc::not_enough_memory
237     Возвращает "Cannot allocate memory"
238   Ветка препроцессора — #if ENOTSUP != EOPNOTSUPP
239     Ветка errc::not_supported
240       Возвращает "Operation not supported"
242   Ветка errc::operation_canceled
243     Возвращает "Operation canceled"
244   Ветка errc::operation_in_progress
245     Возвращает "Operation now in progress"
246   Ветка errc::operation_not_permitted
247     Возвращает "Operation not permitted"
248   Ветка errc::operation_not_supported
249     Возвращает "Operation not supported"
250   Ветка препроцессора — #if EAGAIN != EWOULDBLOCK
251     Ветка errc::operation_would_block
252       Возвращает "Resource temporarily unavailable"
254   Ветка errc::owner_dead
255     Возвращает "Owner died"
256   Ветка errc::permission_denied
257     Возвращает "Permission denied"
258   Ветка errc::protocol_error
259     Возвращает "Protocol error"
260   Ветка errc::protocol_not_supported
261     Возвращает "Protocol not supported"
262   Ветка errc::read_only_file_system
263     Возвращает "Read-only file system"
264   Ветка errc::resource_deadlock_would_occur
265     Возвращает "Resource deadlock avoided"
266   Ветка errc::resource_unavailable_try_again
267     Возвращает "Resource temporarily unavailable"
268   Ветка errc::result_out_of_range
269     Возвращает "Numerical result out of range"
270   Ветка errc::state_not_recoverable
271     Возвращает "State not recoverable"
272   Ветка errc::stream_timeout
273     Возвращает "Timer expired"
274   Ветка errc::text_file_busy
275     Возвращает "Text file busy"
276   Ветка errc::timed_out
277     Возвращает "Connection timed out"
278   Ветка errc::too_many_files_open_in_system
279     Возвращает "Too many open files in system"
280   Ветка errc::too_many_files_open
281     Возвращает "Too many open files"
282   Ветка errc::too_many_links
283     Возвращает "Too many links"
284   Ветка errc::too_many_symbolic_link_levels
285     Возвращает "Too many levels of symbolic links"
286   Ветка errc::value_too_large
287     Возвращает "Value too large for defined data type"
288   Ветка errc::wrong_protocol_type
289     Возвращает "Protocol wrong type for socket"
290   Ветка default
291     Возвращает "unknown"
```

<a id="sym-1715762"></a>

## _generic_code_domain::_generic_code_domain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/generic_code.hpp, строка 310 · function

```
_generic_code_domain::_generic_code_domain(typename _base::unique_id_type id=0x746d6354f4f733e9)
```

AST · строки 310–313

```
311 Инициализирует — : _base(id)
312 Пустое тело функции.
```

<a id="sym-1715763"></a>

## _generic_code_domain::_generic_code_domain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/generic_code.hpp, строка 314 · prototype

```
_generic_code_domain::_generic_code_domain(const _generic_code_domain &)
```

Явное объявление · строки 314–314

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715764"></a>

## _generic_code_domain::_generic_code_domain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/generic_code.hpp, строка 315 · prototype

```
_generic_code_domain::_generic_code_domain(_generic_code_domain &&)
```

Явное объявление · строки 315–315

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715765"></a>

## _generic_code_domain::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/generic_code.hpp, строка 316 · prototype

```
_generic_code_domain & _generic_code_domain::operator =(const _generic_code_domain &)
```

Явное объявление · строки 316–316

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1715766"></a>

## _generic_code_domain::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/generic_code.hpp, строка 317 · prototype

```
_generic_code_domain & _generic_code_domain::operator =(_generic_code_domain &&)
```

Явное объявление · строки 317–317

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1715767"></a>

## _generic_code_domain::~_generic_code_domain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/generic_code.hpp, строка 318 · prototype

```
_generic_code_domain::~_generic_code_domain()
```

Явное объявление · строки 318–318

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715768"></a>

## _generic_code_domain::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/generic_code.hpp, строка 321 · prototype

```
const _generic_code_domain & _generic_code_domain::get()
```

[Разбор связанной реализации](symbols-1716.md#sym-1715776)

Комментарий исходника

```
! Constexpr singleton getter. Returns the constexpr generic_code_domain variable.
```

<a id="sym-1715769"></a>

## _generic_code_domain::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/generic_code.hpp, строка 323 · function

```
_base::string_ref _generic_code_domain::name() const
```

Возвращает результат string_ref с аргументами "generic domain". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 323–323

```
323 Возвращает string_ref("generic domain")
```

<a id="sym-1715770"></a>

## _generic_code_domain::payload_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/generic_code.hpp, строка 325 · function

```
payload_info_t _generic_code_domain::payload_info() const
```

AST · строки 325–329

```
327 Возвращает {sizeof(value_type), sizeof(status_code_domain *) + sizeof(value_type), (alignof(value_type) > alignof(status_code_domain *)) ? alignof(value_type) : alignof(status_code_domain *)}
```

<a id="sym-1715771"></a>

## _generic_code_domain::_do_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/generic_code.hpp, строка 332 · function

```
bool _generic_code_domain::_do_failure(const status_code<void> & code) const
```

AST · строки 332–336

```
334 Вызывает assert(code.domain() == *this)
335 Возвращает static_cast<const generic_code &>(code).value() != errc::success
```

<a id="sym-1715772"></a>

## _generic_code_domain::_do_equivalent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/generic_code.hpp, строка 337 · function

```
bool _generic_code_domain::_do_equivalent(const status_code<void> & code1,const status_code<void> & code2) const
```

AST · строки 337–347

```
339 Вызывает assert(code1.domain() == *this)
340 Объявляет — const auto &c1 = static_cast<const generic_code &>(code1);
341 Если (code2.domain() == *this)
343   Объявляет — const auto &c2 = static_cast<const generic_code &>(code2);
344   Возвращает c1.value() == c2.value()
346 Возвращает false
```

<a id="sym-1715773"></a>

## _generic_code_domain::_generic_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/generic_code.hpp, строка 348 · function

```
generic_code _generic_code_domain::_generic_code(const status_code<void> & code) const
```

AST · строки 348–352

```
350 Вызывает assert(code.domain() == *this)
351 Возвращает static_cast<const generic_code &>(code)
```

<a id="sym-1715774"></a>

## _generic_code_domain::_do_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/generic_code.hpp, строка 353 · function

```
_base::string_ref _generic_code_domain::_do_message(const status_code<void> & code) const
```

AST · строки 353–358

```
355 Вызывает assert(code.domain() == *this)
356 Объявляет — const auto &c = static_cast<const generic_code &>(code);
357 Возвращает string_ref(detail::generic_code_message(c.value()))
```

<a id="sym-1715775"></a>

## _generic_code_domain::_do_throw_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/generic_code.hpp, строка 360 · function

```
BOOST_OUTCOME_SYSTEM_ERROR2_NORETURN void _generic_code_domain::_do_throw_exception(const status_code<void> & code) const
```

AST · строки 360–365

```
362 Вызывает assert(code.domain() == *this)
363 Объявляет — const auto &c = static_cast<const generic_code &>(code);
364 Выбрасывает исключение — throw status_error<_generic_code_domain>(c);
```

<a id="sym-1715776"></a>

## _generic_code_domain::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/generic_code.hpp, строка 372 · function

```
const _generic_code_domain & _generic_code_domain::get()
```

Границы Ctags · строки 372–375

```
374 Возвращает generic_code_domain
```

<a id="sym-1715777"></a>

## make_status_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/generic_code.hpp, строка 377 · function

```
BOOST_OUTCOME_SYSTEM_ERROR2_CONSTEXPR14 generic_code make_status_code(errc c)
```

Возвращает результат generic_code с аргументами in_place, c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 377–380

```
379 Возвращает generic_code(in_place, c)
```

<a id="sym-1715778"></a>

## status_code::equivalent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/generic_code.hpp, строка 386 · function

```
BOOST_OUTCOME_SYSTEM_ERROR2_CONSTEXPR14 bool status_code::equivalent(const status_code<T> & o) const
```

AST · строки 386–411

```
388 Если (_domain && o._domain)
390   Если (_domain->_do_equivalent(*this, o))
392     Возвращает true
394   Если (o._domain->_do_equivalent(o, *this))
396     Возвращает true
398   Объявляет — generic_code c1 = o._domain->_generic_code(o);
399   Если (c1.value() != errc::unknown && _domain->_do_equivalent(*this, c1))
401     Возвращает true
403   Объявляет — generic_code c2 = _domain->_generic_code(*this);
404   Если (c2.value() != errc::unknown && o._domain->_do_equivalent(o, c2))
406     Возвращает true
410 Возвращает (!_domain && !o._domain)
```

<a id="sym-1715779"></a>

## operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/generic_code.hpp, строка 414 · function

```
BOOST_OUTCOME_SYSTEM_ERROR2_CONSTEXPR14 bool operator ==(const status_code<DomainType1> & a,const status_code<DomainType2> & b)
```

Возвращает результат a.equivalent с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 414–417

```
416 Возвращает a.equivalent(b)
```

<a id="sym-1715780"></a>

## operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/generic_code.hpp, строка 420 · function

```
BOOST_OUTCOME_SYSTEM_ERROR2_CONSTEXPR14 bool operator !=(const status_code<DomainType1> & a,const status_code<DomainType2> & b)
```

AST · строки 420–423

```
422 Возвращает !a.equivalent(b)
```

<a id="sym-1715781"></a>

## operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/generic_code.hpp, строка 464 · function

```
BOOST_OUTCOME_SYSTEM_ERROR2_CONSTEXPR14 bool operator ==(const status_code<DomainType1> & a,const T & b)
```

AST · строки 464–467

```
466 Возвращает a.equivalent(QuickStatusCodeType(b))
```

<a id="sym-1715782"></a>

## operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/generic_code.hpp, строка 472 · function

```
BOOST_OUTCOME_SYSTEM_ERROR2_CONSTEXPR14 bool operator ==(const T & a,const status_code<DomainType1> & b)
```

AST · строки 472–475

```
474 Возвращает b.equivalent(QuickStatusCodeType(a))
```

<a id="sym-1715783"></a>

## operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/generic_code.hpp, строка 480 · function

```
BOOST_OUTCOME_SYSTEM_ERROR2_CONSTEXPR14 bool operator !=(const status_code<DomainType1> & a,const T & b)
```

AST · строки 480–483

```
482 Возвращает !a.equivalent(QuickStatusCodeType(b))
```

<a id="sym-1715784"></a>

## operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/generic_code.hpp, строка 488 · function

```
BOOST_OUTCOME_SYSTEM_ERROR2_CONSTEXPR14 bool operator !=(const T & a,const status_code<DomainType1> & b)
```

AST · строки 488–491

```
490 Возвращает !b.equivalent(QuickStatusCodeType(a))
```

<a id="sym-1715785"></a>

## _getaddrinfo_code_domain::_getaddrinfo_code_domain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/getaddrinfo_code.hpp, строка 65 · function

```
_getaddrinfo_code_domain::_getaddrinfo_code_domain(typename _base::unique_id_type id=0x5b24b2de470ff7b6)
```

AST · строки 65–68

```
66 Инициализирует — : _base(id)
67 Пустое тело функции.
```

<a id="sym-1715786"></a>

## _getaddrinfo_code_domain::_getaddrinfo_code_domain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/getaddrinfo_code.hpp, строка 69 · prototype

```
_getaddrinfo_code_domain::_getaddrinfo_code_domain(const _getaddrinfo_code_domain &)
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715787"></a>

## _getaddrinfo_code_domain::_getaddrinfo_code_domain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/getaddrinfo_code.hpp, строка 70 · prototype

```
_getaddrinfo_code_domain::_getaddrinfo_code_domain(_getaddrinfo_code_domain &&)
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715788"></a>

## _getaddrinfo_code_domain::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/getaddrinfo_code.hpp, строка 71 · prototype

```
_getaddrinfo_code_domain & _getaddrinfo_code_domain::operator =(const _getaddrinfo_code_domain &)
```

Явное объявление · строки 71–71

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1715789"></a>

## _getaddrinfo_code_domain::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/getaddrinfo_code.hpp, строка 72 · prototype

```
_getaddrinfo_code_domain & _getaddrinfo_code_domain::operator =(_getaddrinfo_code_domain &&)
```

Явное объявление · строки 72–72

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1715790"></a>

## _getaddrinfo_code_domain::~_getaddrinfo_code_domain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/getaddrinfo_code.hpp, строка 73 · prototype

```
_getaddrinfo_code_domain::~_getaddrinfo_code_domain()
```

Явное объявление · строки 73–73

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715791"></a>

## _getaddrinfo_code_domain::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/getaddrinfo_code.hpp, строка 76 · prototype

```
const _getaddrinfo_code_domain & _getaddrinfo_code_domain::get()
```

[Разбор связанной реализации](symbols-1716.md#sym-1715799)

Комментарий исходника

```
! Constexpr singleton getter. Returns constexpr getaddrinfo_code_domain variable.
```

<a id="sym-1715792"></a>

## _getaddrinfo_code_domain::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/getaddrinfo_code.hpp, строка 78 · function

```
string_ref _getaddrinfo_code_domain::name() const
```

AST · строки 78–78

```
78 Возвращает string_ref("getaddrinfo() domain")
```

<a id="sym-1715793"></a>

## _getaddrinfo_code_domain::payload_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/getaddrinfo_code.hpp, строка 80 · function

```
payload_info_t _getaddrinfo_code_domain::payload_info() const
```

AST · строки 80–84

```
82 Возвращает {sizeof(value_type), sizeof(status_code_domain *) + sizeof(value_type), (alignof(value_type) > alignof(status_code_domain *)) ? alignof(value_type) : alignof(status_code_domain *)}
```

<a id="sym-1715794"></a>

## _getaddrinfo_code_domain::_do_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/getaddrinfo_code.hpp, строка 87 · function

```
bool _getaddrinfo_code_domain::_do_failure(const status_code<void> & code) const
```

AST · строки 87–91

```
89 Вызывает assert(code.domain() == *this)
90 Возвращает static_cast<const getaddrinfo_code &>(code).value() != 0
```

<a id="sym-1715795"></a>

## _getaddrinfo_code_domain::_do_equivalent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/getaddrinfo_code.hpp, строка 92 · function

```
bool _getaddrinfo_code_domain::_do_equivalent(const status_code<void> & code1,const status_code<void> & code2) const
```

AST · строки 92–102

```
94 Вызывает assert(code1.domain() == *this)
95 Объявляет — const auto &c1 = static_cast<const getaddrinfo_code &>(code1);
96 Если (code2.domain() == *this)
98   Объявляет — const auto &c2 = static_cast<const getaddrinfo_code &>(code2);
99   Возвращает c1.value() == c2.value()
101 Возвращает false
```

<a id="sym-1715796"></a>

## _getaddrinfo_code_domain::_generic_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/getaddrinfo_code.hpp, строка 103 · function

```
generic_code _getaddrinfo_code_domain::_generic_code(const status_code<void> & code) const
```

AST · строки 103–139

```
105 Вызывает assert(code.domain() == *this)
106 Объявляет — const auto &c = static_cast<const getaddrinfo_code &>(code);
107 Выбор ветви — switch(c.value())
109   Ветка препроцессора — #ifdef EAI_ADDRFAMILY
110     Ветка EAI_ADDRFAMILY
111       Возвращает errc::no_such_device_or_address
113   Ветка EAI_FAIL
114     Возвращает errc::io_error
115   Ветка EAI_MEMORY
116     Возвращает errc::not_enough_memory
117   Ветка препроцессора — #ifdef EAI_NODATA
118     Ветка EAI_NODATA
119       Возвращает errc::no_such_device_or_address
121   Ветка EAI_NONAME
122     Возвращает errc::no_such_device_or_address
123   Ветка препроцессора — #ifdef EAI_OVERFLOW
124     Ветка EAI_OVERFLOW
125       Возвращает errc::argument_list_too_long
127   Ветка EAI_BADFLAGS
128   Ветка EAI_SERVICE
129     Возвращает errc::invalid_argument
130   Ветка EAI_FAMILY
131   Ветка EAI_SOCKTYPE
132     Возвращает errc::operation_not_supported
133   Ветка EAI_AGAIN
134   Ветка EAI_SYSTEM
135     Возвращает errc::resource_unavailable_try_again
136   Ветка default
137     Возвращает errc::unknown
```

<a id="sym-1715797"></a>

## _getaddrinfo_code_domain::_do_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/getaddrinfo_code.hpp, строка 140 · function

```
string_ref _getaddrinfo_code_domain::_do_message(const status_code<void> & code) const
```

AST · строки 140–145

```
142 Вызывает assert(code.domain() == *this)
143 Объявляет — const auto &c = static_cast<const getaddrinfo_code &>(code);
144 Возвращает string_ref(gai_strerror(c.value()))
```

<a id="sym-1715798"></a>

## _getaddrinfo_code_domain::_do_throw_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/getaddrinfo_code.hpp, строка 147 · function

```
BOOST_OUTCOME_SYSTEM_ERROR2_NORETURN void _getaddrinfo_code_domain::_do_throw_exception(const status_code<void> & code) const
```

AST · строки 147–152

```
149 Вызывает assert(code.domain() == *this)
150 Объявляет — const auto &c = static_cast<const getaddrinfo_code &>(code);
151 Выбрасывает исключение — throw status_error<_getaddrinfo_code_domain>(c);
```

<a id="sym-1715799"></a>

## _getaddrinfo_code_domain::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/getaddrinfo_code.hpp, строка 157 · function

```
const _getaddrinfo_code_domain & _getaddrinfo_code_domain::get()
```

Границы Ctags · строки 157–160

```
159 Возвращает getaddrinfo_code_domain
```

<a id="sym-1715800"></a>

## mixins::mixin::is_http_informational

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/http_status_code.hpp, строка 49 · prototype

```
bool mixins::mixin::is_http_informational() const
```

[Разбор связанной реализации](symbols-1716.md#sym-1715821)

Комментарий исходника

```
! True if the HTTP status code is informational
```

<a id="sym-1715801"></a>

## mixins::mixin::is_http_success

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/http_status_code.hpp, строка 51 · prototype

```
bool mixins::mixin::is_http_success() const
```

[Разбор связанной реализации](symbols-1716.md#sym-1715822)

Комментарий исходника

```
! True if the HTTP status code is successful
```

<a id="sym-1715802"></a>

## mixins::mixin::is_http_redirection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/http_status_code.hpp, строка 53 · prototype

```
bool mixins::mixin::is_http_redirection() const
```

[Разбор связанной реализации](symbols-1716.md#sym-1715823)

Комментарий исходника

```
! True if the HTTP status code is redirection
```

<a id="sym-1715803"></a>

## mixins::mixin::is_http_client_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/http_status_code.hpp, строка 55 · prototype

```
bool mixins::mixin::is_http_client_error() const
```

[Разбор связанной реализации](symbols-1716.md#sym-1715824)

Комментарий исходника

```
! True if the HTTP status code is client error
```

<a id="sym-1715804"></a>

## mixins::mixin::is_http_server_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/http_status_code.hpp, строка 57 · prototype

```
bool mixins::mixin::is_http_server_error() const
```

[Разбор связанной реализации](symbols-1716.md#sym-1715825)

Комментарий исходника

```
! True if the HTTP status code is server error
```

<a id="sym-1715805"></a>

## _http_status_code_domain::_http_status_code_domain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/http_status_code.hpp, строка 74 · function

```
_http_status_code_domain::_http_status_code_domain(typename _base::unique_id_type id=0xbdb4cde88378a333ull)
```

AST · строки 74–77

```
75 Инициализирует — : _base(id)
76 Пустое тело функции.
```

<a id="sym-1715806"></a>

## _http_status_code_domain::_http_status_code_domain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/http_status_code.hpp, строка 78 · prototype

```
_http_status_code_domain::_http_status_code_domain(const _http_status_code_domain &)
```

Явное объявление · строки 78–78

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715807"></a>

## _http_status_code_domain::_http_status_code_domain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/http_status_code.hpp, строка 79 · prototype

```
_http_status_code_domain::_http_status_code_domain(_http_status_code_domain &&)
```

Явное объявление · строки 79–79

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715808"></a>

## _http_status_code_domain::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/http_status_code.hpp, строка 80 · prototype

```
_http_status_code_domain & _http_status_code_domain::operator =(const _http_status_code_domain &)
```

Явное объявление · строки 80–80

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1715809"></a>

## _http_status_code_domain::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/http_status_code.hpp, строка 81 · prototype

```
_http_status_code_domain & _http_status_code_domain::operator =(_http_status_code_domain &&)
```

Явное объявление · строки 81–81

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1715810"></a>

## _http_status_code_domain::~_http_status_code_domain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/http_status_code.hpp, строка 82 · prototype

```
_http_status_code_domain::~_http_status_code_domain()
```

Явное объявление · строки 82–82

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715811"></a>

## _http_status_code_domain::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/http_status_code.hpp, строка 85 · prototype

```
const _http_status_code_domain & _http_status_code_domain::get()
```

[Разбор связанной реализации](symbols-1716.md#sym-1715820)

Комментарий исходника

```
! Constexpr singleton getter. Returns constexpr http_status_code_domain variable.
```

<a id="sym-1715812"></a>

## _http_status_code_domain::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/http_status_code.hpp, строка 87 · function

```
string_ref _http_status_code_domain::name() const
```

Возвращает результат string_ref с аргументами "HTTP status domain". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–87

```
87 Возвращает string_ref("HTTP status domain")
```

<a id="sym-1715813"></a>

## _http_status_code_domain::payload_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/http_status_code.hpp, строка 89 · function

```
payload_info_t _http_status_code_domain::payload_info() const
```

AST · строки 89–93

```
91 Возвращает {sizeof(value_type), sizeof(status_code_domain *) + sizeof(value_type), (alignof(value_type) > alignof(status_code_domain *)) ? alignof(value_type) : alignof(status_code_domain *)}
```

<a id="sym-1715814"></a>

## _http_status_code_domain::_do_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/http_status_code.hpp, строка 96 · function

```
bool _http_status_code_domain::_do_failure(const status_code<void> & code) const
```

AST · строки 96–100

```
98 Вызывает assert(code.domain() == *this)
99 Возвращает static_cast<const http_status_code &>(code).value() >= 400
```

<a id="sym-1715815"></a>

## _http_status_code_domain::_do_equivalent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/http_status_code.hpp, строка 101 · function

```
bool _http_status_code_domain::_do_equivalent(const status_code<void> & code1,const status_code<void> & code2) const
```

AST · строки 101–111

```
103 Вызывает assert(code1.domain() == *this)
104 Объявляет — const auto &c1 = static_cast<const http_status_code &>(code1);
105 Если (code2.domain() == *this)
107   Объявляет — const auto &c2 = static_cast<const http_status_code &>(code2);
108   Возвращает c1.value() == c2.value()
110 Возвращает false
```

<a id="sym-1715816"></a>

## _http_status_code_domain::_generic_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/http_status_code.hpp, строка 112 · function

```
generic_code _http_status_code_domain::_generic_code(const status_code<void> & code) const
```

AST · строки 112–150

```
114 Вызывает assert(code.domain() == *this)
115 Объявляет — const auto &c = static_cast<const http_status_code &>(code);
116 Выбор ветви — switch(c.value())
118   Ветка 102
119   Ветка 202
120     Возвращает errc::operation_in_progress
121   Ветка 400
122     Возвращает errc::invalid_argument
123   Ветка 401
124     Возвращает errc::operation_not_permitted
125   Ветка 403
126     Возвращает errc::permission_denied
127   Ветка 404
128   Ветка 410
129     Возвращает errc::no_such_file_or_directory
130   Ветка 405
131   Ветка 418
132     Возвращает errc::operation_not_supported
133   Ветка 406
134     Возвращает errc::protocol_not_supported
135   Ветка 408
136     Возвращает errc::timed_out
137   Ветка 413
138     Возвращает errc::result_out_of_range
139   Ветка 501
140     Возвращает errc::not_supported
141   Ветка 503
142     Возвращает errc::resource_unavailable_try_again
143   Ветка 504
144     Возвращает errc::timed_out
145   Ветка 507
146     Возвращает errc::no_space_on_device
147   Ветка default
148     Возвращает errc::unknown
```

<a id="sym-1715817"></a>

## _http_status_code_domain::_do_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/http_status_code.hpp, строка 151 · function

```
string_ref _http_status_code_domain::_do_message(const status_code<void> & code) const
```

AST · строки 151–290

```
153 Вызывает assert(code.domain() == *this)
154 Объявляет — const auto &c = static_cast<const http_status_code &>(code);
155 Возвращает string_ref( [&]() -> const char * { switch(c.value()) { case 100: return "Continue"; case 101: return "Switching Protocols"; case 102: return "Processing"; case 103: return "Early Hints"; case 200: return "OK"; case 201: return "Created"; case 202: return "Accepted"; case 203: return "Non-Authoritative Information"; case 204: return "No Content"; case 205: return "Reset Content"; case 206: return "Partial Content"; case 207: return "Multi-Status"; case 208: return "Already Reported"; case 209: return "IM Used"; case 300: return "Multiple Choices"; case 301: return "Moved Permanently"; case 302: return "Found"; case 303: return "See Other"; case 304: return "Not Modified"; case 305: return "Use Proxy"; case 306: return "Switch Proxy"; case 307: return "Temporary Redirect"; case 308: return "Permanent Redirect"; case 400: return "Bad Request"; case 401: return "Unauthorized"; case 402: return "Payment Required"; case 403: return "Forbidden"; case 404: return "Not Found"; case 405: return "Method Not Allowed"; case 406: return "Not Acceptable"; case 407: return "Proxy Authentication Required"; case 408: return "Request Timeout"; case 409: return "Conflict"; case 410: return "Gone"; case 411: return "Length Required"; case 412: return "Precondition Failed"; case 413: return "Payload Too Large"; case 414: return "URI Too Long"; case 415: return "Unsupported Media Type"; case 416: return "Range Not Satisfiable"; case 417: return "Expectation Failed"; case 418: return "I'm a teapot"; case 421: return "Misdirected Request"; case 422: return "Unprocessable Entity"; case 423: return "Locked"; case 424: return "Failed Dependency"; case 425: return "Too Early"; case 426: return "Upgrade Required"; case 428: return "Precondition Required"; case 429: return "Too Many Requests"; case 431: return "Request Header Fields Too Large"; case 451: return "Unavailable For Legal Reasons"; case 500: return "Internal Server Error"; case 501: return "Not Implemented"; case 502: return "Bad Gateway"; case 503: return "Service Unavailable"; case 504: return "Gateway Timeout"; case 505: return "HTTP Version Not Supported"; case 506: return "Variant Also Negotiates"; case 507: return "Insufficient Storage"; case 508: return "Loop Detected"; case 510: return "Not Extended"; case 511: return "Network Authentication Required"; default: return "Unknown"; } }())
```

<a id="sym-1715818"></a>

## _http_status_code_domain::_do_message::__anona14b79800102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/http_status_code.hpp, строка 157 · function

```
const char * _http_status_code_domain::_do_message::__anona14b79800102()
```

Лямбда AST · строки 157–289

```
156 Захват лямбды — [&]
158 Выбор ветви — switch(c.value())
160   Ветка 100
161     Возвращает "Continue"
162   Ветка 101
163     Возвращает "Switching Protocols"
164   Ветка 102
165     Возвращает "Processing"
166   Ветка 103
167     Возвращает "Early Hints"
168   Ветка 200
169     Возвращает "OK"
170   Ветка 201
171     Возвращает "Created"
172   Ветка 202
173     Возвращает "Accepted"
174   Ветка 203
175     Возвращает "Non-Authoritative Information"
176   Ветка 204
177     Возвращает "No Content"
178   Ветка 205
179     Возвращает "Reset Content"
180   Ветка 206
181     Возвращает "Partial Content"
182   Ветка 207
183     Возвращает "Multi-Status"
184   Ветка 208
185     Возвращает "Already Reported"
186   Ветка 209
187     Возвращает "IM Used"
188   Ветка 300
189     Возвращает "Multiple Choices"
190   Ветка 301
191     Возвращает "Moved Permanently"
192   Ветка 302
193     Возвращает "Found"
194   Ветка 303
195     Возвращает "See Other"
196   Ветка 304
197     Возвращает "Not Modified"
198   Ветка 305
199     Возвращает "Use Proxy"
200   Ветка 306
201     Возвращает "Switch Proxy"
202   Ветка 307
203     Возвращает "Temporary Redirect"
204   Ветка 308
205     Возвращает "Permanent Redirect"
206   Ветка 400
207     Возвращает "Bad Request"
208   Ветка 401
209     Возвращает "Unauthorized"
210   Ветка 402
211     Возвращает "Payment Required"
212   Ветка 403
213     Возвращает "Forbidden"
214   Ветка 404
215     Возвращает "Not Found"
216   Ветка 405
217     Возвращает "Method Not Allowed"
218   Ветка 406
219     Возвращает "Not Acceptable"
220   Ветка 407
221     Возвращает "Proxy Authentication Required"
222   Ветка 408
223     Возвращает "Request Timeout"
224   Ветка 409
225     Возвращает "Conflict"
226   Ветка 410
227     Возвращает "Gone"
228   Ветка 411
229     Возвращает "Length Required"
230   Ветка 412
231     Возвращает "Precondition Failed"
232   Ветка 413
233     Возвращает "Payload Too Large"
234   Ветка 414
235     Возвращает "URI Too Long"
236   Ветка 415
237     Возвращает "Unsupported Media Type"
238   Ветка 416
239     Возвращает "Range Not Satisfiable"
240   Ветка 417
241     Возвращает "Expectation Failed"
242   Ветка 418
243     Возвращает "I'm a teapot"
244   Ветка 421
245     Возвращает "Misdirected Request"
246   Ветка 422
247     Возвращает "Unprocessable Entity"
248   Ветка 423
249     Возвращает "Locked"
250   Ветка 424
251     Возвращает "Failed Dependency"
252   Ветка 425
253     Возвращает "Too Early"
254   Ветка 426
255     Возвращает "Upgrade Required"
256   Ветка 428
257     Возвращает "Precondition Required"
258   Ветка 429
259     Возвращает "Too Many Requests"
260   Ветка 431
261     Возвращает "Request Header Fields Too Large"
262   Ветка 451
263     Возвращает "Unavailable For Legal Reasons"
264   Ветка 500
265     Возвращает "Internal Server Error"
266   Ветка 501
267     Возвращает "Not Implemented"
268   Ветка 502
269     Возвращает "Bad Gateway"
270   Ветка 503
271     Возвращает "Service Unavailable"
272   Ветка 504
273     Возвращает "Gateway Timeout"
274   Ветка 505
275     Возвращает "HTTP Version Not Supported"
276   Ветка 506
277     Возвращает "Variant Also Negotiates"
278   Ветка 507
279     Возвращает "Insufficient Storage"
280   Ветка 508
281     Возвращает "Loop Detected"
282   Ветка 510
283     Возвращает "Not Extended"
284   Ветка 511
285     Возвращает "Network Authentication Required"
286   Ветка default
287     Возвращает "Unknown"
```

<a id="sym-1715819"></a>

## _http_status_code_domain::_do_throw_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/http_status_code.hpp, строка 292 · function

```
BOOST_OUTCOME_SYSTEM_ERROR2_NORETURN void _http_status_code_domain::_do_throw_exception(const status_code<void> & code) const
```

AST · строки 292–297

```
294 Вызывает assert(code.domain() == *this)
295 Объявляет — const auto &c = static_cast<const http_status_code &>(code);
296 Выбрасывает исключение — throw status_error<_http_status_code_domain>(c);
```

<a id="sym-1715820"></a>

## _http_status_code_domain::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/http_status_code.hpp, строка 302 · function

```
const _http_status_code_domain & _http_status_code_domain::get()
```

Границы Ctags · строки 302–305

```
304 Возвращает http_status_code_domain
```

<a id="sym-1715821"></a>

## mixins::mixin::is_http_informational

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/http_status_code.hpp, строка 309 · function

```
bool mixins::mixin::is_http_informational() const
```

AST · строки 309–313

```
311 Объявляет — const auto &c = static_cast<const http_status_code *>(this)->value();
312 Возвращает c >= 100 && c < 200
```

<a id="sym-1715822"></a>

## mixins::mixin::is_http_success

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/http_status_code.hpp, строка 314 · function

```
bool mixins::mixin::is_http_success() const
```

AST · строки 314–318

```
316 Объявляет — const auto &c = static_cast<const http_status_code *>(this)->value();
317 Возвращает c >= 200 && c < 300
```

<a id="sym-1715823"></a>

## mixins::mixin::is_http_redirection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/http_status_code.hpp, строка 319 · function

```
bool mixins::mixin::is_http_redirection() const
```

AST · строки 319–323

```
321 Объявляет — const auto &c = static_cast<const http_status_code *>(this)->value();
322 Возвращает c >= 300 && c < 400
```

<a id="sym-1715824"></a>

## mixins::mixin::is_http_client_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/http_status_code.hpp, строка 324 · function

```
bool mixins::mixin::is_http_client_error() const
```

AST · строки 324–328

```
326 Объявляет — const auto &c = static_cast<const http_status_code *>(this)->value();
327 Возвращает c >= 400 && c < 500
```

<a id="sym-1715825"></a>

## mixins::mixin::is_http_server_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/http_status_code.hpp, строка 329 · function

```
bool mixins::mixin::is_http_server_error() const
```

AST · строки 329–333

```
331 Объявляет — const auto &c = static_cast<const http_status_code *>(this)->value();
332 Возвращает c >= 500 && c < 600
```

<a id="sym-1715826"></a>

## operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/iostream_support.hpp, строка 58 · function

```
std::ostream & operator <<(std::ostream & s,const status_code_domain::string_ref & v)
```

Границы Ctags · строки 58–61

```
60 Возвращает s << v.c_str()
```

<a id="sym-1715827"></a>

## operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/iostream_support.hpp, строка 65 · function

```
std::ostream & operator <<(std::ostream & s,const status_code<detail::erased<ErasedType>> & v)
```

Границы Ctags · строки 65–72

```
67 Если (v.empty())
69   Возвращает s << "(empty)"
71 Возвращает s << v.domain().name() << ": " << v.message()
```

<a id="sym-1715828"></a>

## operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/iostream_support.hpp, строка 76 · function

```
std::ostream & operator <<(std::ostream & s,const generic_code & v)
```

Границы Ctags · строки 76–83

```
78 Если (v.empty())
80   Возвращает s << "(empty)"
82 Возвращает s << v.domain().name() << ": " << v.message()
```

<a id="sym-1715829"></a>

## detail::indirecting_domain::payload_type::payload_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/nested_status_code.hpp, строка 52 · function

```
detail::indirecting_domain::payload_type::payload_type(StatusCode _sc,Allocator _alloc)
```

AST · строки 52–56

```
53 Инициализирует — : alloc(static_cast<Allocator &&>(_alloc))
55 Вызывает allocator_traits::construct(alloc, &sc, static_cast<StatusCode &&>(_sc))
```

<a id="sym-1715830"></a>

## detail::indirecting_domain::payload_type::payload_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/nested_status_code.hpp, строка 57 · prototype

```
detail::indirecting_domain::payload_type::payload_type(const payload_type &)
```

Явное объявление · строки 57–57

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1715831"></a>

## detail::indirecting_domain::payload_type::payload_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/nested_status_code.hpp, строка 58 · prototype

```
detail::indirecting_domain::payload_type::payload_type(payload_type &&)
```

Явное объявление · строки 58–58

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1715832"></a>

## detail::indirecting_domain::payload_type::~payload_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/nested_status_code.hpp, строка 59 · function

```
detail::indirecting_domain::payload_type::~payload_type()
```

Передаёт управление allocator_traits::destroy с аргументами alloc, &sc. Сам вызов записан как отдельная инструкция.

AST · строки 59–59

```
59 Вызывает allocator_traits::destroy(alloc, &sc)
```

<a id="sym-1715833"></a>

## detail::indirecting_domain::indirecting_domain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/nested_status_code.hpp, строка 65 · function

```
detail::indirecting_domain::indirecting_domain()
```

AST · строки 65–68

```
66 Инициализирует — : _base(0xc44f7bdeb2cc50e9 ^ typename StatusCode::domain_type().id() /* unique-ish based on domain's unique id */)
67 Пустое тело функции.
```

<a id="sym-1715834"></a>

## detail::indirecting_domain::indirecting_domain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/nested_status_code.hpp, строка 69 · prototype

```
detail::indirecting_domain::indirecting_domain(const indirecting_domain &)
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715835"></a>

## detail::indirecting_domain::indirecting_domain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/nested_status_code.hpp, строка 70 · prototype

```
detail::indirecting_domain::indirecting_domain(indirecting_domain &&)
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715836"></a>

## detail::indirecting_domain::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/nested_status_code.hpp, строка 71 · prototype

```
indirecting_domain & detail::indirecting_domain::operator =(const indirecting_domain &)
```

Явное объявление · строки 71–71

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1715837"></a>

## detail::indirecting_domain::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/nested_status_code.hpp, строка 72 · prototype

```
indirecting_domain & detail::indirecting_domain::operator =(indirecting_domain &&)
```

Явное объявление · строки 72–72

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1715838"></a>

## detail::indirecting_domain::~indirecting_domain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/nested_status_code.hpp, строка 73 · prototype

```
detail::indirecting_domain::~indirecting_domain()
```

Явное объявление · строки 73–73

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715839"></a>

## detail::indirecting_domain::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/nested_status_code.hpp, строка 76 · function

```
const indirecting_domain & detail::indirecting_domain::get()
```

Границы Ctags · строки 76–80

```
78 Объявляет — static indirecting_domain v;
79 Возвращает v
```

<a id="sym-1715840"></a>

## detail::indirecting_domain::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/nested_status_code.hpp, строка 82 · prototype

```
const indirecting_domain & detail::indirecting_domain::get()
```

[Разбор связанной реализации](symbols-1716.md#sym-1715839)

<a id="sym-1715841"></a>

## detail::indirecting_domain::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/nested_status_code.hpp, строка 85 · function

```
string_ref detail::indirecting_domain::name() const
```

AST с фрагментами · строки 85–85

```
85 Возвращает typename StatusCode::domain_type().name()
```

<a id="sym-1715842"></a>

## detail::indirecting_domain::payload_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/nested_status_code.hpp, строка 87 · function

```
payload_info_t detail::indirecting_domain::payload_info() const
```

AST · строки 87–91

```
89 Возвращает {sizeof(value_type), sizeof(status_code_domain *) + sizeof(value_type), (alignof(value_type) > alignof(status_code_domain *)) ? alignof(value_type) : alignof(status_code_domain *)}
```

<a id="sym-1715843"></a>

## detail::indirecting_domain::_do_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/nested_status_code.hpp, строка 95 · function

```
bool detail::indirecting_domain::_do_failure(const status_code<void> & code) const
```

AST с фрагментами · строки 95–100

```
97 Вызывает assert(code.domain() == *this)
98 Объявляет — const auto &c = static_cast<const _mycode &>(code);
99 Возвращает static_cast<status_code_domain &&>(typename StatusCode::domain_type())._do_failure(c.value()->sc)
```

<a id="sym-1715844"></a>

## detail::indirecting_domain::_do_equivalent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/nested_status_code.hpp, строка 101 · function

```
bool detail::indirecting_domain::_do_equivalent(const status_code<void> & code1,const status_code<void> & code2) const
```

AST с фрагментами · строки 101–106

```
103 Вызывает assert(code1.domain() == *this)
104 Объявляет — const auto &c1 = static_cast<const _mycode &>(code1);
105 Возвращает static_cast<status_code_domain &&>(typename StatusCode::domain_type())._do_equivalent(c1.value()->sc, code2)
```

<a id="sym-1715845"></a>

## detail::indirecting_domain::_generic_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/nested_status_code.hpp, строка 107 · function

```
generic_code detail::indirecting_domain::_generic_code(const status_code<void> & code) const
```

AST с фрагментами · строки 107–112

```
109 Вызывает assert(code.domain() == *this)
110 Объявляет — const auto &c = static_cast<const _mycode &>(code);
111 Возвращает static_cast<status_code_domain &&>(typename StatusCode::domain_type())._generic_code(c.value()->sc)
```

<a id="sym-1715846"></a>

## detail::indirecting_domain::_do_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/nested_status_code.hpp, строка 113 · function

```
string_ref detail::indirecting_domain::_do_message(const status_code<void> & code) const
```

AST с фрагментами · строки 113–118

```
115 Вызывает assert(code.domain() == *this)
116 Объявляет — const auto &c = static_cast<const _mycode &>(code);
117 Возвращает static_cast<status_code_domain &&>(typename StatusCode::domain_type())._do_message(c.value()->sc)
```

<a id="sym-1715847"></a>

## detail::indirecting_domain::_do_throw_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/nested_status_code.hpp, строка 120 · function

```
BOOST_OUTCOME_SYSTEM_ERROR2_NORETURN void detail::indirecting_domain::_do_throw_exception(const status_code<void> & code) const
```

AST с фрагментами · строки 120–126

```
122 Вызывает assert(code.domain() == *this)
123 Объявляет — const auto &c = static_cast<const _mycode &>(code);
124 Фрагмент с неоднозначным синтаксисом — static_cast<status_code_domain &&>(typename StatusCode::domain_type()).
124 Вызывает _do_throw_exception(c.value()->sc)
125 Вызывает abort()
```

<a id="sym-1715848"></a>

## detail::indirecting_domain::_do_erased_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/nested_status_code.hpp, строка 128 · function

```
bool detail::indirecting_domain::_do_erased_copy(status_code<void> & dst,const status_code<void> & src,payload_info_t dstinfo) const
```

AST с фрагментами · строки 128–157

```
131 Объявляет — const auto srcinfo = payload_info();
132 Вызывает assert(src.domain() == *this)
133 Если (dstinfo.total_size < srcinfo.total_size)
135   Возвращает false
137 Объявляет — auto &d = static_cast<_mycode &>(dst);
138 Объявляет — const auto &_s = static_cast<const _mycode &>(src);
139 Объявляет — const payload_type &sp = *_s.value();
140 Объявляет — typename payload_allocator_traits::template rebind_alloc<payload_type> payload_alloc(sp.alloc);
141 Объявляет — auto *dp = payload_allocator_traits::allocate(payload_alloc, 1);
142 Ветка препроцессора — #if defined(_CPPUNWIND) || defined(__EXCEPTIONS) || defined(BOOST_OUTCOME_STANDARDESE_IS_IN_THE_HOUSE)
143   Фрагмент с неоднозначным синтаксисом — try
146 Вызывает payload_allocator_traits::construct(payload_alloc, dp, sp.sc, sp.alloc)
147 Операция — new(BOOST_OUTCOME_SYSTEM_ERROR2_ADDRESS_OF(d)) _mycode(in_place, dp)
149 Ветка препроцессора — #if defined(_CPPUNWIND) || defined(__EXCEPTIONS) || defined(BOOST_OUTCOME_STANDARDESE_IS_IN_THE_HOUSE)
150   Вложенное определение — catch(...)
156 Возвращает true
```

<a id="sym-1715849"></a>

## detail::indirecting_domain::_do_erased_destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/nested_status_code.hpp, строка 158 · function

```
void detail::indirecting_domain::_do_erased_destroy(status_code<void> & code,payload_info_t) const
```

AST · строки 158–166

```
160 Вызывает assert(code.domain() == *this)
161 Объявляет — auto &c = static_cast<_mycode &>(code);
162 Объявляет — payload_type *p = c.value();
163 Объявляет — typename payload_allocator_traits::template rebind_alloc<payload_type> payload_alloc(p->alloc);
164 Вызывает payload_allocator_traits::destroy(payload_alloc, p)
165 Вызывает payload_allocator_traits::deallocate(payload_alloc, p, 1)
```

<a id="sym-1715850"></a>

## detail::indirecting_domain::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/nested_status_code.hpp, строка 171 · function

```
const indirecting_domain<StatusCode,Allocator> & detail::indirecting_domain::get()
```

Границы Ctags · строки 171–174

```
173 Возвращает _indirecting_domain<StatusCode, Allocator>
```

<a id="sym-1715851"></a>

## BOOST_OUTCOME_SYSTEM_ERROR2_TEMPLATE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/nested_status_code.hpp, строка 185 · function

```
BOOST_OUTCOME_SYSTEM_ERROR2_TEMPLATE(class T,class Alloc=std::allocator<typename std::decay<T>::type>)
```

Границы Ctags с фрагментами · строки 185–208

```
189 Операция — using status_code_type = typename std::decay<T>::type;
190 Операция — using domain_type = detail::indirecting_domain<status_code_type, typename std::decay<Alloc>::type>;
191 Операция — using payload_allocator_traits = typename domain_type::payload_allocator_traits;
192 Объявляет — typename payload_allocator_traits::template rebind_alloc<typename domain_type::payload_type> payload_alloc(alloc);
193 Объявляет — auto *p = payload_allocator_traits::allocate(payload_alloc, 1);
194 Ветка препроцессора — #if defined(_CPPUNWIND) || defined(__EXCEPTIONS) || defined(BOOST_OUTCOME_STANDARDESE_IS_IN_THE_HOUSE)
195   Фрагмент с неоднозначным синтаксисом — try
198 Вызывает payload_allocator_traits::construct(payload_alloc, p, static_cast<T &&>(v), static_cast<Alloc &&>(alloc))
199 Возвращает status_code<domain_type>(in_place, p)
201 Ветка препроцессора — #if defined(_CPPUNWIND) || defined(__EXCEPTIONS) || defined(BOOST_OUTCOME_STANDARDESE_IS_IN_THE_HOUSE)
202   Вложенное определение — catch(...)
```

<a id="sym-1715852"></a>

## BOOST_OUTCOME_SYSTEM_ERROR2_TEMPLATE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/nested_status_code.hpp, строка 213 · function

```
BOOST_OUTCOME_SYSTEM_ERROR2_TEMPLATE(class StatusCode,class U)
```

Границы Ctags с фрагментами · строки 213–227

```
216 Если ((0xc44f7bdeb2cc50e9 ^ typename StatusCode::domain_type().id()) != v->domain().id())
218   Возвращает nullptr
220 Операция — union { U value; StatusCode *ret; }
225 Записывает в value значение v->value()
226 Возвращает ret
```

<a id="sym-1715853"></a>

## BOOST_OUTCOME_SYSTEM_ERROR2_TEMPLATE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/nested_status_code.hpp, строка 229 · function

```
BOOST_OUTCOME_SYSTEM_ERROR2_TEMPLATE(class StatusCode,class U)
```

Границы Ctags с фрагментами · строки 229–244

```
233 Если ((0xc44f7bdeb2cc50e9 ^ typename StatusCode::domain_type().id()) != v->domain().id())
235   Возвращает nullptr
237 Операция — union { U value; const StatusCode *ret; }
242 Записывает в value значение v->value()
243 Возвращает ret
```

<a id="sym-1715854"></a>

## get_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/nested_status_code.hpp, строка 249 · function

```
status_code_domain::unique_id_type get_id(const status_code<detail::erased<U>> & v)
```

AST · строки 249–252

```
251 Возвращает 0xc44f7bdeb2cc50e9 ^ v.domain().id()
```

<a id="sym-1715855"></a>

## win32::GetModuleHandleW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/nt_code.hpp, строка 59 · prototype

```
HMODULE __stdcall win32::GetModuleHandleW(const wchar_t * lpModuleName)
```

Комментарий исходника

```
Used to retrieve where the NTDLL DLL is mapped into memory
```

<a id="sym-1715856"></a>

## _nt_code_domain::_nt_code_to_errno

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/nt_code.hpp, строка 89 · function

```
int _nt_code_domain::_nt_code_to_errno(win32::NTSTATUS c)
```

AST · строки 89–100

```
91 Если (c >= 0)
93   Возвращает 0
95 Выбор ветви — switch(static_cast<unsigned>(c))
97   Операция — #include "detail/nt_code_to_generic_code.ipp"
99 Возвращает -1
```

<a id="sym-1715857"></a>

## _nt_code_domain::_nt_code_to_win32_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/nt_code.hpp, строка 101 · function

```
win32::DWORD _nt_code_domain::_nt_code_to_win32_code(win32::NTSTATUS c)
```

AST · строки 101–112

```
103 Если (c >= 0)
105   Возвращает 0
107 Выбор ветви — switch(static_cast<unsigned>(c))
109   Операция — #include "detail/nt_code_to_win32_code.ipp"
111 Возвращает static_cast<win32::DWORD>(-1)
```

<a id="sym-1715858"></a>

## _nt_code_domain::_make_string_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/nt_code.hpp, строка 114 · function

```
_base::string_ref _nt_code_domain::_make_string_ref(win32::NTSTATUS c)
```

AST · строки 114–153

```
116 Объявляет — wchar_t buffer[32768];
117 Объявляет — static win32::HMODULE ntdll = win32::GetModuleHandleW(L"NTDLL.DLL");
118 Объявляет — win32::DWORD wlen = win32::FormatMessageW(0x00000800 /*FORMAT_MESSAGE_FROM_HMODULE*/ | 0x00001000 /*FORMAT_MESSAGE_FROM_SYSTEM*/ | 0x00000200 /*FORMAT_MESSAGE_IGNORE_INSERTS*/, ntdll, c, (1 << 10) /*MAKELANGID(LANG_NEUTRAL, SUBLANG_DEFAULT)*/, buffer, 32768, nullptr);
121 Объявляет — size_t allocation = wlen + (wlen >> 1);
122 Объявляет — win32::DWORD bytes;
123 Если (wlen == 0)
125   Возвращает _base::string_ref("failed to get message from system")
127 Цикл — for(;;)
129   Объявляет — auto *p = static_cast<char *>(malloc(allocation));
130   Если (p == nullptr)
132     Возвращает _base::string_ref("failed to get message from system")
134   Записывает в bytes значение win32::WideCharToMultiByte(65001 /*CP_UTF8*/, 0, buffer, (int) (wlen + 1), p, (int) allocation, nullptr, nullptr)
135   Если (bytes != 0)
137     Объявляет — char *end = strchr(p, 0);
138     Цикл с условием — while(end[-1] == 10 || end[-1] == 13)
140       Операция — --end
142     Записывает в *end значение 0
143     Возвращает _base::atomic_refcounted_string_ref(p, end - p)
145   Вызывает free(p)
146   Если (win32::GetLastError() == 0x7a /*ERROR_INSUFFICIENT_BUFFER*/)
148     Обновляет allocation операцией += с allocation >> 2
149     Переходит к следующей итерации — continue;
151   Возвращает _base::string_ref("failed to get message from system")
```

<a id="sym-1715859"></a>

## _nt_code_domain::_nt_code_domain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/nt_code.hpp, строка 162 · function

```
_nt_code_domain::_nt_code_domain(typename _base::unique_id_type id=0x93f3b4487e4af25b)
```

AST · строки 162–165

```
163 Инициализирует — : _base(id)
164 Пустое тело функции.
```

<a id="sym-1715860"></a>

## _nt_code_domain::_nt_code_domain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/nt_code.hpp, строка 166 · prototype

```
_nt_code_domain::_nt_code_domain(const _nt_code_domain &)
```

Явное объявление · строки 166–166

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715861"></a>

## _nt_code_domain::_nt_code_domain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/nt_code.hpp, строка 167 · prototype

```
_nt_code_domain::_nt_code_domain(_nt_code_domain &&)
```

Явное объявление · строки 167–167

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715862"></a>

## _nt_code_domain::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/nt_code.hpp, строка 168 · prototype

```
_nt_code_domain & _nt_code_domain::operator =(const _nt_code_domain &)
```

Явное объявление · строки 168–168

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1715863"></a>

## _nt_code_domain::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/nt_code.hpp, строка 169 · prototype

```
_nt_code_domain & _nt_code_domain::operator =(_nt_code_domain &&)
```

Явное объявление · строки 169–169

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1715864"></a>

## _nt_code_domain::~_nt_code_domain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/nt_code.hpp, строка 170 · prototype

```
_nt_code_domain::~_nt_code_domain()
```

Явное объявление · строки 170–170

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715865"></a>

## _nt_code_domain::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/nt_code.hpp, строка 173 · prototype

```
const _nt_code_domain & _nt_code_domain::get()
```

[Разбор связанной реализации](symbols-1716.md#sym-1715873)

Комментарий исходника

```
! Constexpr singleton getter. Returns the constexpr nt_code_domain variable.
```

<a id="sym-1715866"></a>

## _nt_code_domain::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/nt_code.hpp, строка 175 · function

```
string_ref _nt_code_domain::name() const
```

Возвращает результат string_ref с аргументами "NT domain". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–175

```
175 Возвращает string_ref("NT domain")
```

<a id="sym-1715867"></a>

## _nt_code_domain::payload_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/nt_code.hpp, строка 177 · function

```
payload_info_t _nt_code_domain::payload_info() const
```

AST · строки 177–181

```
179 Возвращает {sizeof(value_type), sizeof(status_code_domain *) + sizeof(value_type), (alignof(value_type) > alignof(status_code_domain *)) ? alignof(value_type) : alignof(status_code_domain *)}
```

<a id="sym-1715868"></a>

## _nt_code_domain::_do_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/nt_code.hpp, строка 184 · function

```
bool _nt_code_domain::_do_failure(const status_code<void> & code) const
```

AST · строки 184–188

```
186 Вызывает assert(code.domain() == *this)
187 Возвращает static_cast<const nt_code &>(code).value() < 0
```

<a id="sym-1715869"></a>

## _nt_code_domain::_do_equivalent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/nt_code.hpp, строка 189 · function

```
bool _nt_code_domain::_do_equivalent(const status_code<void> & code1,const status_code<void> & code2) const
```

AST · строки 189–215

```
191 Вызывает assert(code1.domain() == *this)
192 Объявляет — const auto &c1 = static_cast<const nt_code &>(code1);
193 Если (code2.domain() == *this)
195   Объявляет — const auto &c2 = static_cast<const nt_code &>(code2);
196   Возвращает c1.value() == c2.value()
198 Если (code2.domain() == generic_code_domain)
200   Объявляет — const auto &c2 = static_cast<const generic_code &>(code2);
201   Если (static_cast<int>(c2.value()) == _nt_code_to_errno(c1.value()))
203     Возвращает true
206 Если (code2.domain() == win32_code_domain)
208   Объявляет — const auto &c2 = static_cast<const win32_code &>(code2);
209   Если (c2.value() == _nt_code_to_win32_code(c1.value()))
211     Возвращает true
214 Возвращает false
```

<a id="sym-1715870"></a>

## _nt_code_domain::_generic_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/nt_code.hpp, строка 216 · function

```
generic_code _nt_code_domain::_generic_code(const status_code<void> & code) const
```

AST · строки 216–221

```
218 Вызывает assert(code.domain() == *this)
219 Объявляет — const auto &c = static_cast<const nt_code &>(code);
220 Возвращает generic_code(static_cast<errc>(_nt_code_to_errno(c.value())))
```

<a id="sym-1715871"></a>

## _nt_code_domain::_do_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/nt_code.hpp, строка 222 · function

```
string_ref _nt_code_domain::_do_message(const status_code<void> & code) const
```

AST · строки 222–227

```
224 Вызывает assert(code.domain() == *this)
225 Объявляет — const auto &c = static_cast<const nt_code &>(code);
226 Возвращает _make_string_ref(c.value())
```

<a id="sym-1715872"></a>

## _nt_code_domain::_do_throw_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/nt_code.hpp, строка 229 · function

```
BOOST_OUTCOME_SYSTEM_ERROR2_NORETURN void _nt_code_domain::_do_throw_exception(const status_code<void> & code) const
```

AST · строки 229–234

```
231 Вызывает assert(code.domain() == *this)
232 Объявляет — const auto &c = static_cast<const nt_code &>(code);
233 Выбрасывает исключение — throw status_error<_nt_code_domain>(c);
```

<a id="sym-1715873"></a>

## _nt_code_domain::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/nt_code.hpp, строка 239 · function

```
const _nt_code_domain & _nt_code_domain::get()
```

Границы Ctags · строки 239–242

```
241 Возвращает nt_code_domain
```

<a id="sym-1715874"></a>

## detail::avoid_string_include::strerror_r

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/posix_code.hpp, строка 57 · prototype

```
char * detail::avoid_string_include::strerror_r(int errnum,char * buf,size_t buflen)
```

[Одноимённые определения макроса](macros.md#macro-2359)

Комментарий исходника

```
This returns int for non-glibc strerror_r, but glibc's is particularly weird so we retain it
```

<a id="sym-1715875"></a>

## mixins::mixin::current

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/posix_code.hpp, строка 78 · prototype

```
posix_code mixins::mixin::current()
```

[Разбор связанной реализации](symbols-1716.md#sym-1715892)

Комментарий исходника

```
! Returns a `posix_code` for the current value of `errno`.
```

<a id="sym-1715876"></a>

## _posix_code_domain::_make_string_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/posix_code.hpp, строка 89 · function

```
_base::string_ref _posix_code_domain::_make_string_ref(int c)
```

AST · строки 89–114

```
91 Объявляет — char buffer[1024] = "";
92 Ветка препроцессора — #ifdef _WIN32
93   Вызывает strerror_s(buffer, sizeof(buffer), c)
94   Ветка препроцессора — #elif defined(__GLIBC__) && !defined(__UCLIBC__) // handle glibc's weird strerror_r()
95     Объявляет — char *s = detail::avoid_string_include::strerror_r(c, buffer, sizeof(buffer));
96     Если (s != nullptr)
98       Вызывает strncpy(buffer, s, sizeof(buffer) - 1)
99       Записывает в buffer[1023] значение 0
101     Ветка препроцессора — #elif !defined(__APPLE__)
102       Вызывает detail::avoid_string_include::strerror_r(c, buffer, sizeof(buffer))
103       Ветка препроцессора — #else
104         Вызывает strerror_r(c, buffer, sizeof(buffer))
106 Объявляет — size_t length = strlen(buffer);
107 Объявляет — auto *p = static_cast<char *>(malloc(length + 1));
108 Если (p == nullptr)
110   Возвращает _base::string_ref("failed to get message from system")
112 Вызывает memcpy(p, buffer, length + 1)
113 Возвращает _base::atomic_refcounted_string_ref(p, length)
```

<a id="sym-1715877"></a>

## _posix_code_domain::_posix_code_domain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/posix_code.hpp, строка 122 · function

```
_posix_code_domain::_posix_code_domain(typename _base::unique_id_type id=0xa59a56fe5f310933)
```

AST · строки 122–125

```
123 Инициализирует — : _base(id)
124 Пустое тело функции.
```

<a id="sym-1715878"></a>

## _posix_code_domain::_posix_code_domain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/posix_code.hpp, строка 126 · prototype

```
_posix_code_domain::_posix_code_domain(const _posix_code_domain &)
```

Явное объявление · строки 126–126

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715879"></a>

## _posix_code_domain::_posix_code_domain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/posix_code.hpp, строка 127 · prototype

```
_posix_code_domain::_posix_code_domain(_posix_code_domain &&)
```

Явное объявление · строки 127–127

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715880"></a>

## _posix_code_domain::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/posix_code.hpp, строка 128 · prototype

```
_posix_code_domain & _posix_code_domain::operator =(const _posix_code_domain &)
```

Явное объявление · строки 128–128

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1715881"></a>

## _posix_code_domain::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/posix_code.hpp, строка 129 · prototype

```
_posix_code_domain & _posix_code_domain::operator =(_posix_code_domain &&)
```

Явное объявление · строки 129–129

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1715882"></a>

## _posix_code_domain::~_posix_code_domain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/posix_code.hpp, строка 130 · prototype

```
_posix_code_domain::~_posix_code_domain()
```

Явное объявление · строки 130–130

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715883"></a>

## _posix_code_domain::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/posix_code.hpp, строка 133 · prototype

```
const _posix_code_domain & _posix_code_domain::get()
```

[Разбор связанной реализации](symbols-1716.md#sym-1715891)

Комментарий исходника

```
! Constexpr singleton getter. Returns constexpr posix_code_domain variable.
```

<a id="sym-1715884"></a>

## _posix_code_domain::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/posix_code.hpp, строка 135 · function

```
string_ref _posix_code_domain::name() const
```

Возвращает результат string_ref с аргументами "posix domain". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–135

```
135 Возвращает string_ref("posix domain")
```

<a id="sym-1715885"></a>

## _posix_code_domain::payload_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/posix_code.hpp, строка 137 · function

```
payload_info_t _posix_code_domain::payload_info() const
```

AST · строки 137–141

```
139 Возвращает {sizeof(value_type), sizeof(status_code_domain *) + sizeof(value_type), (alignof(value_type) > alignof(status_code_domain *)) ? alignof(value_type) : alignof(status_code_domain *)}
```

<a id="sym-1715886"></a>

## _posix_code_domain::_do_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/posix_code.hpp, строка 144 · function

```
bool _posix_code_domain::_do_failure(const status_code<void> & code) const
```

AST · строки 144–148

```
146 Вызывает assert(code.domain() == *this)
147 Возвращает static_cast<const posix_code &>(code).value() != 0
```

<a id="sym-1715887"></a>

## _posix_code_domain::_do_equivalent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/posix_code.hpp, строка 149 · function

```
bool _posix_code_domain::_do_equivalent(const status_code<void> & code1,const status_code<void> & code2) const
```

AST · строки 149–167

```
151 Вызывает assert(code1.domain() == *this)
152 Объявляет — const auto &c1 = static_cast<const posix_code &>(code1);
153 Если (code2.domain() == *this)
155   Объявляет — const auto &c2 = static_cast<const posix_code &>(code2);
156   Возвращает c1.value() == c2.value()
158 Если (code2.domain() == generic_code_domain)
160   Объявляет — const auto &c2 = static_cast<const generic_code &>(code2);
161   Если (static_cast<int>(c2.value()) == c1.value())
163     Возвращает true
166 Возвращает false
```

<a id="sym-1715888"></a>

## _posix_code_domain::_generic_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/posix_code.hpp, строка 168 · function

```
generic_code _posix_code_domain::_generic_code(const status_code<void> & code) const
```

AST · строки 168–173

```
170 Вызывает assert(code.domain() == *this)
171 Объявляет — const auto &c = static_cast<const posix_code &>(code);
172 Возвращает generic_code(static_cast<errc>(c.value()))
```

<a id="sym-1715889"></a>

## _posix_code_domain::_do_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/posix_code.hpp, строка 174 · function

```
string_ref _posix_code_domain::_do_message(const status_code<void> & code) const
```

AST · строки 174–179

```
176 Вызывает assert(code.domain() == *this)
177 Объявляет — const auto &c = static_cast<const posix_code &>(code);
178 Возвращает _make_string_ref(c.value())
```

<a id="sym-1715890"></a>

## _posix_code_domain::_do_throw_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/posix_code.hpp, строка 181 · function

```
BOOST_OUTCOME_SYSTEM_ERROR2_NORETURN void _posix_code_domain::_do_throw_exception(const status_code<void> & code) const
```

AST · строки 181–186

```
183 Вызывает assert(code.domain() == *this)
184 Объявляет — const auto &c = static_cast<const posix_code &>(code);
185 Выбрасывает исключение — throw status_error<_posix_code_domain>(c);
```

<a id="sym-1715891"></a>

## _posix_code_domain::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/posix_code.hpp, строка 191 · function

```
const _posix_code_domain & _posix_code_domain::get()
```

Границы Ctags · строки 191–194

```
193 Возвращает posix_code_domain
```

<a id="sym-1715892"></a>

## mixins::mixin::current

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/posix_code.hpp, строка 198 · function

```
posix_code mixins::mixin::current()
```

Возвращает результат posix_code с аргументами errno. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–201

```
200 Возвращает posix_code(errno)
```

<a id="sym-1715893"></a>

## _quick_status_code_from_enum_domain::_quick_status_code_from_enum_domain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/quick_status_code_from_enum.hpp, строка 78 · function

```
_quick_status_code_from_enum_domain::_quick_status_code_from_enum_domain()
```

AST · строки 78–81

```
79 Инициализирует — : status_code_domain(_src::domain_uuid, _uuid_size<detail::cstrlen(_src::domain_uuid)>())
80 Пустое тело функции.
```

<a id="sym-1715894"></a>

## _quick_status_code_from_enum_domain::_quick_status_code_from_enum_domain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/quick_status_code_from_enum.hpp, строка 82 · prototype

```
_quick_status_code_from_enum_domain::_quick_status_code_from_enum_domain(const _quick_status_code_from_enum_domain &)
```

Явное объявление · строки 82–82

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715895"></a>

## _quick_status_code_from_enum_domain::_quick_status_code_from_enum_domain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/quick_status_code_from_enum.hpp, строка 83 · prototype

```
_quick_status_code_from_enum_domain::_quick_status_code_from_enum_domain(_quick_status_code_from_enum_domain &&)
```

Явное объявление · строки 83–83

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715896"></a>

## _quick_status_code_from_enum_domain::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/quick_status_code_from_enum.hpp, строка 84 · prototype

```
_quick_status_code_from_enum_domain & _quick_status_code_from_enum_domain::operator =(const _quick_status_code_from_enum_domain &)
```

Явное объявление · строки 84–84

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1715897"></a>

## _quick_status_code_from_enum_domain::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/quick_status_code_from_enum.hpp, строка 85 · prototype

```
_quick_status_code_from_enum_domain & _quick_status_code_from_enum_domain::operator =(_quick_status_code_from_enum_domain &&)
```

Явное объявление · строки 85–85

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1715898"></a>

## _quick_status_code_from_enum_domain::~_quick_status_code_from_enum_domain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/quick_status_code_from_enum.hpp, строка 86 · prototype

```
_quick_status_code_from_enum_domain::~_quick_status_code_from_enum_domain()
```

Явное объявление · строки 86–86

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715899"></a>

## _quick_status_code_from_enum_domain::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/quick_status_code_from_enum.hpp, строка 89 · function

```
const _quick_status_code_from_enum_domain & _quick_status_code_from_enum_domain::get()
```

Границы Ctags · строки 89–93

```
91 Объявляет — static _quick_status_code_from_enum_domain v;
92 Возвращает v
```

<a id="sym-1715900"></a>

## _quick_status_code_from_enum_domain::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/quick_status_code_from_enum.hpp, строка 95 · prototype

```
const _quick_status_code_from_enum_domain & _quick_status_code_from_enum_domain::get()
```

[Разбор связанной реализации](symbols-1716.md#sym-1715899)

<a id="sym-1715901"></a>

## _quick_status_code_from_enum_domain::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/quick_status_code_from_enum.hpp, строка 98 · function

```
string_ref _quick_status_code_from_enum_domain::name() const
```

Возвращает результат string_ref с аргументами _src::domain_name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–98

```
98 Возвращает string_ref(_src::domain_name)
```

<a id="sym-1715902"></a>

## _quick_status_code_from_enum_domain::payload_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/quick_status_code_from_enum.hpp, строка 100 · function

```
payload_info_t _quick_status_code_from_enum_domain::payload_info() const
```

AST · строки 100–104

```
102 Возвращает {sizeof(value_type), sizeof(status_code_domain *) + sizeof(value_type), (alignof(value_type) > alignof(status_code_domain *)) ? alignof(value_type) : alignof(status_code_domain *)}
```

<a id="sym-1715903"></a>

## _quick_status_code_from_enum_domain::_find_mapping

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/quick_status_code_from_enum.hpp, строка 109 · function

```
BOOST_OUTCOME_SYSTEM_ERROR2_CONSTEXPR14 const typename _src::mapping * _quick_status_code_from_enum_domain::_find_mapping(value_type v)
```

AST · строки 109–119

```
111 Перебор — for(const auto &i : _src::value_mappings())
113   Если (i.value == v)
115     Возвращает &i
118 Возвращает nullptr
```

<a id="sym-1715904"></a>

## _quick_status_code_from_enum_domain::_do_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/quick_status_code_from_enum.hpp, строка 121 · function

```
bool _quick_status_code_from_enum_domain::_do_failure(const status_code<void> & code) const
```

AST · строки 121–140

```
123 Вызывает assert(code.domain() == *this)
125 Объявляет — const auto *mapping = _find_mapping(static_cast<const quick_status_code_from_enum_code<value_type> &>(code).value());
126 Ветка препроцессора — #if BOOST_OUTCOME_SYSTEM_ERROR2_QUICK_STATUS_CODE_FROM_ENUM_ASSERT_ON_MISSING_MAPPING_TABLE_ENTRIES
127   Вызывает assert(mapping != nullptr)
129 Если (mapping != nullptr)
131   Перебор — for(errc ec : mapping->code_mappings)
133     Если (ec == errc::success)
135       Возвращает false
139 Возвращает true
```

<a id="sym-1715905"></a>

## _quick_status_code_from_enum_domain::_do_equivalent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/quick_status_code_from_enum.hpp, строка 141 · function

```
bool _quick_status_code_from_enum_domain::_do_equivalent(const status_code<void> & code1,const status_code<void> & code2) const
```

AST · строки 141–169

```
143 Вызывает assert(code1.domain() == *this)
144 Объявляет — const auto &c1 = static_cast<const quick_status_code_from_enum_code<value_type> &>(code1);
145 Если (code2.domain() == *this)
147   Объявляет — const auto &c2 = static_cast<const quick_status_code_from_enum_code<value_type> &>(code2);
148   Возвращает c1.value() == c2.value()
150 Если (code2.domain() == generic_code_domain)
152   Объявляет — const auto &c2 = static_cast<const generic_code &>(code2);
153   Объявляет — const auto *mapping = _find_mapping(c1.value());
154   Ветка препроцессора — #if BOOST_OUTCOME_SYSTEM_ERROR2_QUICK_STATUS_CODE_FROM_ENUM_ASSERT_ON_MISSING_MAPPING_TABLE_ENTRIES
155     Вызывает assert(mapping != nullptr)
157   Если (mapping != nullptr)
159     Перебор — for(errc ec : mapping->code_mappings)
161       Если (ec == c2.value())
163         Возвращает true
168 Возвращает false
```

<a id="sym-1715906"></a>

## _quick_status_code_from_enum_domain::_generic_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/quick_status_code_from_enum.hpp, строка 170 · function

```
generic_code _quick_status_code_from_enum_domain::_generic_code(const status_code<void> & code) const
```

AST · строки 170–185

```
172 Вызывает assert(code.domain() == *this)
173 Объявляет — const auto *mapping = _find_mapping(static_cast<const quick_status_code_from_enum_code<value_type> &>(code).value());
174 Ветка препроцессора — #if BOOST_OUTCOME_SYSTEM_ERROR2_QUICK_STATUS_CODE_FROM_ENUM_ASSERT_ON_MISSING_MAPPING_TABLE_ENTRIES
175   Вызывает assert(mapping != nullptr)
177 Если (mapping != nullptr)
179   Если (mapping->code_mappings.size() > 0)
181     Возвращает *mapping->code_mappings.begin()
184 Возвращает errc::unknown
```

<a id="sym-1715907"></a>

## _quick_status_code_from_enum_domain::_do_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/quick_status_code_from_enum.hpp, строка 186 · function

```
string_ref _quick_status_code_from_enum_domain::_do_message(const status_code<void> & code) const
```

AST · строки 186–198

```
188 Вызывает assert(code.domain() == *this)
189 Объявляет — const auto *mapping = _find_mapping(static_cast<const quick_status_code_from_enum_code<value_type> &>(code).value());
190 Ветка препроцессора — #if BOOST_OUTCOME_SYSTEM_ERROR2_QUICK_STATUS_CODE_FROM_ENUM_ASSERT_ON_MISSING_MAPPING_TABLE_ENTRIES
191   Вызывает assert(mapping != nullptr)
193 Если (mapping != nullptr)
195   Возвращает string_ref(mapping->message)
197 Возвращает string_ref("unknown")
```

<a id="sym-1715908"></a>

## _quick_status_code_from_enum_domain::_do_throw_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/quick_status_code_from_enum.hpp, строка 200 · function

```
BOOST_OUTCOME_SYSTEM_ERROR2_NORETURN void _quick_status_code_from_enum_domain::_do_throw_exception(const status_code<void> & code) const
```

AST · строки 200–205

```
202 Вызывает assert(code.domain() == *this)
203 Объявляет — const auto &c = static_cast<const quick_status_code_from_enum_code<value_type> &>(code);
204 Выбрасывает исключение — throw status_error<_quick_status_code_from_enum_domain>(c);
```

<a id="sym-1715909"></a>

## _quick_status_code_from_enum_domain::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/quick_status_code_from_enum.hpp, строка 211 · function

```
const _quick_status_code_from_enum_domain<Enum> & _quick_status_code_from_enum_domain::get()
```

Границы Ctags · строки 211–214

```
213 Возвращает quick_status_code_from_enum_domain<Enum>
```

<a id="sym-1715910"></a>

## bad_result_access::bad_result_access

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/result.hpp, строка 61 · prototype

```
bad_result_access::bad_result_access()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715911"></a>

## bad_result_access::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/result.hpp, строка 63 · function

```
const char * bad_result_access::what() const
```

AST · строки 63–63

```
63 Возвращает "bad result access"
```

<a id="sym-1715912"></a>

## result::_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/result.hpp, строка 115 · function

```
void result::_check() const
```

AST · строки 115–121

```
117 Если (_base::index() == 0)
119   Вызывает std::get_if<0>(this)->throw_exception()
```

<a id="sym-1715913"></a>

## result::_ub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/result.hpp, строка 128 · function

```
void result::_ub()
```

AST · строки 128–136

```
130 Вызывает assert(false)
131 Ветка препроцессора — #if defined(__GNUC__) || defined(__clang__)
132   Вызывает __builtin_unreachable()
133   Ветка препроцессора — #elif defined(_MSC_VER)
134     Вызывает __assume(0)
```

<a id="sym-1715914"></a>

## result::_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/result.hpp, строка 139 · function

```
_base & result::_internal()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 139–139

```
139 Возвращает *this
```

<a id="sym-1715915"></a>

## result::_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/result.hpp, строка 140 · function

```
const _base & result::_internal() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 140–140

```
140 Возвращает *this
```

<a id="sym-1715916"></a>

## result::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/result.hpp, строка 143 · prototype

```
result::result()
```

Явное объявление · строки 143–143

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1715917"></a>

## result::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/result.hpp, строка 145 · prototype

```
result::result(const result &)
```

Явное объявление · строки 145–145

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1715918"></a>

## result::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/result.hpp, строка 147 · prototype

```
result::result(result &&)
```

Явное объявление · строки 147–147

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715919"></a>

## result::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/result.hpp, строка 149 · prototype

```
result & result::operator =(const result &)
```

Явное объявление · строки 149–149

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1715920"></a>

## result::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/result.hpp, строка 151 · prototype

```
result & result::operator =(result &&)
```

Явное объявление · строки 151–151

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1715921"></a>

## result::~result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/result.hpp, строка 153 · prototype

```
result::~result()
```

Явное объявление · строки 153–153

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715922"></a>

## result::BOOST_OUTCOME_SYSTEM_ERROR2_TREQUIRES

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/result.hpp, строка 157 · function

```
class:U result::BOOST_OUTCOME_SYSTEM_ERROR2_TREQUIRES(BOOST_OUTCOME_SYSTEM_ERROR2_TPRED (std::is_convertible_v<U,T>))
```

Границы Ctags · строки 157–160

```
159 Пустое тело функции.
```

<a id="sym-1715923"></a>

## result::BOOST_OUTCOME_SYSTEM_ERROR2_TREQUIRES

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/result.hpp, строка 163 · function

```
class:U result::BOOST_OUTCOME_SYSTEM_ERROR2_TREQUIRES(BOOST_OUTCOME_SYSTEM_ERROR2_TPRED (std::is_convertible_v<U,T>))
```

Границы Ctags · строки 163–166

```
165 Пустое тело функции.
```

<a id="sym-1715924"></a>

## result::BOOST_OUTCOME_SYSTEM_ERROR2_TREQUIRES

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/result.hpp, строка 169 · function

```
class:U result::BOOST_OUTCOME_SYSTEM_ERROR2_TREQUIRES(BOOST_OUTCOME_SYSTEM_ERROR2_TPRED (std::is_constructible_v<T,U>))
```

Границы Ctags · строки 169–172

```
171 Пустое тело функции.
```

<a id="sym-1715925"></a>

## result::BOOST_OUTCOME_SYSTEM_ERROR2_TREQUIRES

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/result.hpp, строка 175 · function

```
class:U result::BOOST_OUTCOME_SYSTEM_ERROR2_TREQUIRES(BOOST_OUTCOME_SYSTEM_ERROR2_TPRED (std::is_constructible_v<T,U>))
```

Границы Ctags · строки 175–178

```
177 Пустое тело функции.
```

<a id="sym-1715926"></a>

## result::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/result.hpp, строка 184 · function

```
result::result(std::in_place_type_t<void>)
```

AST · строки 184–187

```
185 Инициализирует — : _base(in_place_type<detail::void_>)
186 Пустое тело функции.
```

<a id="sym-1715927"></a>

## result::BOOST_OUTCOME_SYSTEM_ERROR2_TEMPLATE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/result.hpp, строка 190 · function

```
result::BOOST_OUTCOME_SYSTEM_ERROR2_TEMPLATE(class Arg1,class Arg2,class...Args,long=5)
```

Границы Ctags · строки 190–196

```
195 Пустое тело функции.
```

<a id="sym-1715928"></a>

## result::BOOST_OUTCOME_SYSTEM_ERROR2_TEMPLATE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/result.hpp, строка 199 · function

```
result::BOOST_OUTCOME_SYSTEM_ERROR2_TEMPLATE(class Arg1,class Arg2,class...Args,int=5)
```

Границы Ctags · строки 199–205

```
204 Пустое тело функции.
```

<a id="sym-1715929"></a>

## result::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/result.hpp, строка 214 · function

```
result::result(U && v,Args &&...args)
```

AST · строки 214–217

```
215 Инициализирует — : _base(std::in_place_index<0>, make_status_code(static_cast<U &&>(v), static_cast<Args &&>(args)...))
216 Пустое тело функции.
```

<a id="sym-1715930"></a>

## result::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/result.hpp, строка 220 · function

```
void result::swap(result & o)
```

Передаёт управление _base::swap с аргументами o. Сам вызов записан как отдельная инструкция.

AST · строки 220–220

```
220 Вызывает _base::swap(o)
```

<a id="sym-1715931"></a>

## result::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/result.hpp, строка 223 · function

```
result result::clone() const
```

AST · строки 223–223

```
223 Возвращает has_value() ? result(value()) : result(error().clone())
```

<a id="sym-1715932"></a>

## result::has_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/result.hpp, строка 226 · function

```
bool result::has_value() const
```

AST · строки 226–226

```
226 Возвращает _base::index() == 1
```

<a id="sym-1715933"></a>

## result::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/result.hpp, строка 228 · function

```
result::operator bool() const
```

Возвращает результат has_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 228–228

```
228 Возвращает has_value()
```

<a id="sym-1715934"></a>

## result::has_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/result.hpp, строка 230 · function

```
bool result::has_error() const
```

AST · строки 230–230

```
230 Возвращает _base::index() == 0
```

<a id="sym-1715935"></a>

## result::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/result.hpp, строка 233 · function

```
value_type_if_enabled & result::value()
```

Границы Ctags · строки 233–237

```
235 Вызывает _check()
236 Возвращает std::get<1>(*this)
```

<a id="sym-1715936"></a>

## result::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/result.hpp, строка 239 · function

```
const value_type_if_enabled & result::value() const
```

Границы Ctags · строки 239–243

```
241 Вызывает _check()
242 Возвращает std::get<1>(*this)
```

<a id="sym-1715937"></a>

## result::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/result.hpp, строка 245 · function

```
value_type_if_enabled && result::value()
```

Границы Ctags · строки 245–249

```
247 Вызывает _check()
248 Возвращает std::get<1>(std::move(*this))
```

<a id="sym-1715938"></a>

## result::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/result.hpp, строка 251 · function

```
const value_type_if_enabled && result::value() const
```

Границы Ctags · строки 251–255

```
253 Вызывает _check()
254 Возвращает std::get<1>(std::move(*this))
```

<a id="sym-1715939"></a>

## result::error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/result.hpp, строка 258 · function

```
error_type & result::error()
```

Границы Ctags · строки 258–269

```
260 Если (!has_error())
262   Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
263     Выбрасывает исключение — throw bad_result_access();
264     Ветка препроцессора — #else
265       Вызывает abort()
268 Возвращает *std::get_if<0>(this)
```

<a id="sym-1715940"></a>

## result::error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/result.hpp, строка 271 · function

```
const error_type & result::error() const
```

Границы Ctags · строки 271–282

```
273 Если (!has_error())
275   Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
276     Выбрасывает исключение — throw bad_result_access();
277     Ветка препроцессора — #else
278       Вызывает abort()
281 Возвращает *std::get_if<0>(this)
```

<a id="sym-1715941"></a>

## result::error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/result.hpp, строка 284 · function

```
error_type && result::error()
```

Границы Ctags · строки 284–295

```
286 Если (!has_error())
288   Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
289     Выбрасывает исключение — throw bad_result_access();
290     Ветка препроцессора — #else
291       Вызывает abort()
294 Возвращает std::move(*std::get_if<0>(this))
```

<a id="sym-1715942"></a>

## result::error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/result.hpp, строка 297 · function

```
const error_type && result::error() const
```

Границы Ctags · строки 297–308

```
299 Если (!has_error())
301   Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
302     Выбрасывает исключение — throw bad_result_access();
303     Ветка препроцессора — #else
304       Вызывает abort()
307 Возвращает std::move(*std::get_if<0>(this))
```

<a id="sym-1715943"></a>

## result::assume_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/result.hpp, строка 311 · function

```
value_type_if_enabled & result::assume_value()
```

Границы Ctags · строки 311–318

```
313 Если (!has_value())
315   Вызывает _ub()
317 Возвращает *std::get_if<1>(this)
```

<a id="sym-1715944"></a>

## result::assume_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/result.hpp, строка 320 · function

```
const value_type_if_enabled & result::assume_value() const
```

Границы Ctags · строки 320–327

```
322 Если (!has_value())
324   Вызывает _ub()
326 Возвращает *std::get_if<1>(this)
```

<a id="sym-1715945"></a>

## result::assume_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/result.hpp, строка 329 · function

```
value_type_if_enabled && result::assume_value()
```

Границы Ctags · строки 329–336

```
331 Если (!has_value())
333   Вызывает _ub()
335 Возвращает std::move(*std::get_if<1>(this))
```

<a id="sym-1715946"></a>

## result::assume_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/result.hpp, строка 338 · function

```
const value_type_if_enabled && result::assume_value() const
```

Границы Ctags · строки 338–345

```
340 Если (!has_value())
342   Вызывает _ub()
344 Возвращает std::move(*std::get_if<1>(this))
```

<a id="sym-1715947"></a>

## result::assume_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/result.hpp, строка 348 · function

```
error_type & result::assume_error()
```

Границы Ctags · строки 348–355

```
350 Если (!has_error())
352   Вызывает _ub()
354 Возвращает *std::get_if<0>(this)
```

<a id="sym-1715948"></a>

## result::assume_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/result.hpp, строка 357 · function

```
const error_type & result::assume_error() const
```

Границы Ctags · строки 357–364

```
359 Если (!has_error())
361   Вызывает _ub()
363 Возвращает *std::get_if<0>(this)
```

<a id="sym-1715949"></a>

## result::assume_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/result.hpp, строка 366 · function

```
error_type && result::assume_error()
```

Границы Ctags · строки 366–373

```
368 Если (!has_error())
370   Вызывает _ub()
372 Возвращает std::move(*std::get_if<0>(this))
```

<a id="sym-1715950"></a>

## result::assume_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/result.hpp, строка 375 · function

```
const error_type && result::assume_error() const
```

Границы Ctags · строки 375–382

```
377 Если (!has_error())
379   Вызывает _ub()
381 Возвращает std::move(*std::get_if<0>(this))
```

<a id="sym-1715951"></a>

## operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/result.hpp, строка 386 · function

```
bool operator ==(const result<T> & a,const result<U> & b)
```

AST · строки 386–390

```
388 Объявляет — const auto &x = a._internal();
389 Возвращает x == b
```

<a id="sym-1715952"></a>

## operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/result.hpp, строка 392 · function

```
bool operator !=(const result<T> & a,const result<U> & b)
```

AST · строки 392–396

```
394 Объявляет — const auto &x = a._internal();
395 Возвращает x != b
```

<a id="sym-1715953"></a>

## status_code::status_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code.hpp, строка 231 · prototype

```
status_code::status_code()
```

Явное объявление · строки 231–231

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715954"></a>

## status_code::status_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code.hpp, строка 233 · prototype

```
status_code::status_code(const status_code &)
```

Явное объявление · строки 233–233

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715955"></a>

## status_code::status_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code.hpp, строка 235 · prototype

```
status_code::status_code(status_code &&)
```

Явное объявление · строки 235–235

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715956"></a>

## status_code::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code.hpp, строка 237 · prototype

```
status_code & status_code::operator =(const status_code &)
```

Явное объявление · строки 237–237

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1715957"></a>

## status_code::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code.hpp, строка 239 · prototype

```
status_code & status_code::operator =(status_code &&)
```

Явное объявление · строки 239–239

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1715958"></a>

## status_code::~status_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code.hpp, строка 241 · prototype

```
status_code::~status_code()
```

Явное объявление · строки 241–241

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715959"></a>

## status_code::status_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code.hpp, строка 244 · function

```
status_code::status_code(const status_code_domain * v)
```

AST · строки 244–247

```
245 Инициализирует — : _domain(v)
246 Пустое тело функции.
```

<a id="sym-1715960"></a>

## status_code::_domain_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code.hpp, строка 250 · function

```
const status_code_domain * status_code::_domain_ptr() const
```

AST · строки 250–250

```
250 Возвращает _domain
```

<a id="sym-1715961"></a>

## status_code::domain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code.hpp, строка 254 · function

```
const status_code_domain & status_code::domain() const
```

Границы Ctags · строки 254–254

```
254 Возвращает *_domain
```

<a id="sym-1715962"></a>

## status_code::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code.hpp, строка 256 · function

```
BOOST_OUTCOME_SYSTEM_ERROR2_NODISCARD bool status_code::empty() const
```

Результат определяет оператор == для левого операнда _domain и правого операнда nullptr.

AST · строки 256–256

```
256 Возвращает _domain == nullptr
```

<a id="sym-1715963"></a>

## status_code::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code.hpp, строка 259 · function

```
BOOST_OUTCOME_SYSTEM_ERROR2_CONSTEXPR20 string_ref status_code::message() const
```

AST · строки 259–267

```
262 Если (_domain != nullptr)
264   Возвращает _domain->_do_message(*this)
266 Возвращает string_ref("(empty)")
```

<a id="sym-1715964"></a>

## status_code::success

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code.hpp, строка 269 · function

```
BOOST_OUTCOME_SYSTEM_ERROR2_CONSTEXPR20 bool status_code::success() const
```

AST · строки 269–269

```
269 Возвращает (_domain != nullptr) ? !_domain->_do_failure(*this) : false
```

<a id="sym-1715965"></a>

## status_code::failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code.hpp, строка 271 · function

```
BOOST_OUTCOME_SYSTEM_ERROR2_CONSTEXPR20 bool status_code::failure() const
```

AST · строки 271–271

```
271 Возвращает (_domain != nullptr) ? _domain->_do_failure(*this) : false
```

<a id="sym-1715966"></a>

## status_code::strictly_equivalent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code.hpp, строка 277 · function

```
BOOST_OUTCOME_SYSTEM_ERROR2_CONSTEXPR14 bool status_code::strictly_equivalent(const status_code<T> & o) const
```

AST · строки 277–290

```
279 Если (_domain && o._domain)
281   Возвращает _domain->_do_equivalent(*this, o)
284 Если (!_domain && !o._domain)
286   Возвращает true
289 Возвращает false
```

<a id="sym-1715967"></a>

## status_code::equivalent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code.hpp, строка 295 · prototype

```
BOOST_OUTCOME_SYSTEM_ERROR2_CONSTEXPR14 bool status_code::equivalent(const status_code<T> & o) const
```

[Разбор связанной реализации](symbols-1716.md#sym-1715778)

Комментарий исходника

```
! True if code is equivalent, by any means, to another code in another domain (guaranteed transitive).
Firstly `strictly_equivalent()` is run in both directions. If neither succeeds, each domain is asked
for the equivalent generic code and those are compared.
```

<a id="sym-1715968"></a>

## status_code::throw_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code.hpp, строка 298 · function

```
BOOST_OUTCOME_SYSTEM_ERROR2_NORETURN void status_code::throw_exception() const
```

AST · строки 298–302

```
300 Вызывает _domain->_do_throw_exception(*this)
301 Вызывает abort()
```

<a id="sym-1715969"></a>

## detail::status_code_storage::domain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code.hpp, строка 343 · function

```
const domain_type & detail::status_code_storage::domain() const
```

Границы Ctags · строки 343–343

```
343 Возвращает *static_cast<const domain_type *>(this->_domain)
```

<a id="sym-1715970"></a>

## detail::status_code_storage::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code.hpp, строка 346 · function

```
BOOST_OUTCOME_SYSTEM_ERROR2_CONSTEXPR14 void detail::status_code_storage::clear()
```

AST · строки 346–351

```
348 Вызывает this->_value.~value_type()
349 Записывает в this->_domain значение nullptr
350 Операция — new(std::addressof(this->_value)) value_type()
```

<a id="sym-1715971"></a>

## detail::status_code_storage::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code.hpp, строка 355 · function

```
value_type & detail::status_code_storage::value()
```

Границы Ctags · строки 355–355

```
355 Возвращает this->_value
```

<a id="sym-1715972"></a>

## detail::status_code_storage::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code.hpp, строка 357 · function

```
value_type && detail::status_code_storage::value()
```

Границы Ctags · строки 357–357

```
357 Возвращает static_cast<value_type &&>(this->_value)
```

<a id="sym-1715973"></a>

## detail::status_code_storage::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code.hpp, строка 360 · function

```
const value_type & detail::status_code_storage::value() const
```

Границы Ctags · строки 360–360

```
360 Возвращает this->_value
```

<a id="sym-1715974"></a>

## detail::status_code_storage::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code.hpp, строка 362 · function

```
const value_type && detail::status_code_storage::value() const
```

Границы Ctags · строки 362–362

```
362 Возвращает static_cast<const value_type &&>(this->_value)
```

<a id="sym-1715975"></a>

## detail::status_code_storage::status_code_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code.hpp, строка 365 · prototype

```
detail::status_code_storage::status_code_storage()
```

Явное объявление · строки 365–365

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715976"></a>

## detail::status_code_storage::status_code_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code.hpp, строка 366 · prototype

```
detail::status_code_storage::status_code_storage(const status_code_storage &)
```

Явное объявление · строки 366–366

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715977"></a>

## detail::status_code_storage::status_code_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code.hpp, строка 367 · function

```
BOOST_OUTCOME_SYSTEM_ERROR2_CONSTEXPR14 detail::status_code_storage::status_code_storage(status_code_storage && o)
```

Выполняет присваивание o._domain из nullptr. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 367–372

```
371 Записывает в o._domain значение nullptr
```

<a id="sym-1715978"></a>

## detail::status_code_storage::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code.hpp, строка 373 · prototype

```
status_code_storage & detail::status_code_storage::operator =(const status_code_storage &)
```

Явное объявление · строки 373–373

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1715979"></a>

## detail::status_code_storage::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code.hpp, строка 374 · function

```
BOOST_OUTCOME_SYSTEM_ERROR2_CONSTEXPR14 status_code_storage & detail::status_code_storage::operator =(status_code_storage && o)
```

Границы Ctags · строки 374–379

```
376 Вызывает this->~status_code_storage()
377 Операция — new(this) status_code_storage(static_cast<status_code_storage &&>(o))
378 Возвращает *this
```

<a id="sym-1715980"></a>

## detail::status_code_storage::~status_code_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code.hpp, строка 380 · prototype

```
detail::status_code_storage::~status_code_storage()
```

Явное объявление · строки 380–380

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715981"></a>

## detail::status_code_storage::status_code_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code.hpp, строка 387 · function

```
detail::status_code_storage::status_code_storage(_value_type_constructor,const status_code_domain * v,Args &&...args)
```

AST · строки 387–391

```
388 Инициализирует — : _base(v) , _value(static_cast<Args &&>(args)...)
390 Пустое тело функции.
```

<a id="sym-1715982"></a>

## status_code::status_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code.hpp, строка 456 · prototype

```
status_code::status_code()
```

Явное объявление · строки 456–456

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715983"></a>

## status_code::status_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code.hpp, строка 458 · prototype

```
status_code::status_code(const status_code &)
```

Явное объявление · строки 458–458

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715984"></a>

## status_code::status_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code.hpp, строка 460 · prototype

```
status_code::status_code(status_code &&)
```

Явное объявление · строки 460–460

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715985"></a>

## status_code::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code.hpp, строка 462 · prototype

```
status_code & status_code::operator =(const status_code &)
```

Явное объявление · строки 462–462

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1715986"></a>

## status_code::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code.hpp, строка 464 · prototype

```
status_code & status_code::operator =(status_code &&)
```

Явное объявление · строки 464–464

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1715987"></a>

## status_code::~status_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code.hpp, строка 465 · prototype

```
status_code::~status_code()
```

Явное объявление · строки 465–465

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715988"></a>

## status_code::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code.hpp, строка 468 · function

```
BOOST_OUTCOME_SYSTEM_ERROR2_CONSTEXPR14 status_code status_code::clone() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 468–468

```
468 Возвращает *this
```

<a id="sym-1715989"></a>

## status_code::status_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code.hpp, строка 480 · function

```
status_code::status_code(T && v,Args &&...args)
```

AST · строки 480–483

```
481 Инициализирует — : status_code(make_status_code(static_cast<T &&>(v), static_cast<Args &&>(args)...))
482 Пустое тело функции.
```

<a id="sym-1715990"></a>

## status_code::BOOST_OUTCOME_SYSTEM_ERROR2_TEMPLATE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code.hpp, строка 485 · function

```
status_code::BOOST_OUTCOME_SYSTEM_ERROR2_TEMPLATE(class Enum,class QuickStatusCodeType=typename quick_status_code_from_enum<Enum>::code_type)
```

Границы Ctags · строки 485–491

```
490 Пустое тело функции.
```

<a id="sym-1715991"></a>

## status_code::status_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code.hpp, строка 494 · function

```
status_code::status_code(in_place_t,Args &&...args)
```

AST · строки 494–497

```
495 Инициализирует — : _base(typename _base::_value_type_constructor{}, &domain_type::get(), static_cast<Args &&>(args)...)
496 Пустое тело функции.
```

<a id="sym-1715992"></a>

## status_code::status_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code.hpp, строка 500 · function

```
status_code::status_code(in_place_t,std::initializer_list<T> il,Args &&...args)
```

AST · строки 500–504

```
502 Инициализирует — : _base(typename _base::_value_type_constructor{}, &domain_type::get(), il, static_cast<Args &&>(args)...)
503 Пустое тело функции.
```

<a id="sym-1715993"></a>

## status_code::status_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code.hpp, строка 506 · function

```
status_code::status_code(const value_type & v)
```

AST · строки 506–509

```
507 Инициализирует — : _base(typename _base::_value_type_constructor{}, &domain_type::get(), v)
508 Пустое тело функции.
```

<a id="sym-1715994"></a>

## status_code::status_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code.hpp, строка 511 · function

```
status_code::status_code(value_type && v)
```

AST · строки 511–514

```
512 Инициализирует — : _base(typename _base::_value_type_constructor{}, &domain_type::get(), static_cast<value_type &&>(v))
513 Пустое тело функции.
```

<a id="sym-1715995"></a>

## status_code::BOOST_OUTCOME_SYSTEM_ERROR2_TREQUIRES

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code.hpp, строка 520 · function

```
class:ErasedType status_code::BOOST_OUTCOME_SYSTEM_ERROR2_TREQUIRES(BOOST_OUTCOME_SYSTEM_ERROR2_TPRED (detail::domain_value_type_erasure_is_safe<domain_type,detail::erased<ErasedType>>::value))
```

Границы Ctags · строки 520–527

```
524 Ветка препроцессора — #if __cplusplus >= 201400
525   Вызывает assert(v.domain() == this->domain())
```

<a id="sym-1715996"></a>

## status_code::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code.hpp, строка 530 · function

```
BOOST_OUTCOME_SYSTEM_ERROR2_CONSTEXPR20 string_ref status_code::message() const
```

AST · строки 530–538

```
533 Если (this->_domain != nullptr)
535   Возвращает string_ref(this->domain()._do_message(*this))
537 Возвращает string_ref("(empty)")
```

<a id="sym-1715997"></a>

## status_code::status_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code.hpp, строка 576 · prototype

```
status_code::status_code()
```

Явное объявление · строки 576–576

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1715998"></a>

## status_code::status_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code.hpp, строка 578 · prototype

```
status_code::status_code(const status_code &)
```

Явное объявление · строки 578–578

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1715999"></a>

## status_code::status_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code.hpp, строка 580 · prototype

```
status_code::status_code(status_code &&)
```

Явное объявление · строки 580–580

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1716000"></a>

## status_code::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code.hpp, строка 582 · prototype

```
status_code & status_code::operator =(const status_code &)
```

Явное объявление · строки 582–582

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

