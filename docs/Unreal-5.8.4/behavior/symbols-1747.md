# Записи 1746001–1747000

[По модулям](README.md) · [Предыдущий том](symbols-1746.md) · [Следующий том](symbols-1748.md)

<a id="sym-1746001"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/scoped_array.hpp, строка 117 · function

```
bool boost::operator !=(std::nullptr_t,scoped_array<T> const & p)
```

AST · строки 117–120

```
119 Возвращает p.get() != 0
```

<a id="sym-1746002"></a>

## boost::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/scoped_array.hpp, строка 122 · function

```
void boost::swap(scoped_array<T> & a,scoped_array<T> & b)
```

Передаёт управление a.swap с аргументами b. Сам вызов записан как отдельная инструкция.

AST · строки 122–125

```
124 Вызывает a.swap(b)
```

<a id="sym-1746003"></a>

## boost::sp_scalar_constructor_hook

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/scoped_ptr.hpp, строка 38 · prototype

```
void boost::sp_scalar_constructor_hook(void * p)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 193](symbols-1745.md#sym-1744239) · [строка 80](symbols-1746.md#sym-1745663) · [строка 69](symbols-1747.md#sym-1746009) · [строка 78](symbols-1747.md#sym-1746010)

<a id="sym-1746004"></a>

## boost::sp_scalar_destructor_hook

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/scoped_ptr.hpp, строка 39 · prototype

```
void boost::sp_scalar_destructor_hook(void * p)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 207](symbols-1745.md#sym-1744242) · [строка 87](symbols-1746.md#sym-1745664) · [строка 87](symbols-1747.md#sym-1746011)

<a id="sym-1746005"></a>

## boost::scoped_ptr::scoped_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/scoped_ptr.hpp, строка 54 · prototype

```
boost::scoped_ptr::scoped_ptr(scoped_ptr const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1746006"></a>

## boost::scoped_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/scoped_ptr.hpp, строка 55 · prototype

```
scoped_ptr & boost::scoped_ptr::operator =(scoped_ptr const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1746007"></a>

## boost::scoped_ptr::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/scoped_ptr.hpp, строка 59 · prototype

```
void boost::scoped_ptr::operator ==(scoped_ptr const &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1746008"></a>

## boost::scoped_ptr::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/scoped_ptr.hpp, строка 60 · prototype

```
void boost::scoped_ptr::operator !=(scoped_ptr const &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1746009"></a>

## boost::scoped_ptr::scoped_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/scoped_ptr.hpp, строка 66 · function

```
boost::scoped_ptr::scoped_ptr(T * p=0)
```

AST · строки 66–71

```
66 Инициализирует — : px( p )
68 Ветка препроцессора — #if defined(BOOST_SP_ENABLE_DEBUG_HOOKS)
69   Вызывает boost::sp_scalar_constructor_hook( px )
```

<a id="sym-1746010"></a>

## boost::scoped_ptr::scoped_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/scoped_ptr.hpp, строка 75 · function

```
boost::scoped_ptr::scoped_ptr(std::auto_ptr<T> p)
```

AST · строки 75–80

```
75 Инициализирует — : px( p.release() )
77 Ветка препроцессора — #if defined(BOOST_SP_ENABLE_DEBUG_HOOKS)
78   Вызывает boost::sp_scalar_constructor_hook( px )
```

<a id="sym-1746011"></a>

## boost::scoped_ptr::~scoped_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/scoped_ptr.hpp, строка 84 · function

```
boost::scoped_ptr::~scoped_ptr()
```

AST · строки 84–90

```
86 Ветка препроцессора — #if defined(BOOST_SP_ENABLE_DEBUG_HOOKS)
87   Вызывает boost::sp_scalar_destructor_hook( px )
89 Вызывает boost::checked_delete( px )
```

<a id="sym-1746012"></a>

## boost::scoped_ptr::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/scoped_ptr.hpp, строка 92 · function

```
void boost::scoped_ptr::reset(T * p=0)
```

Границы Ctags · строки 92–96

```
94 Вызывает BOOST_ASSERT( p == 0 || p != px )
95 Вызывает this_type(p).swap(*this)
```

<a id="sym-1746013"></a>

## boost::scoped_ptr::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/scoped_ptr.hpp, строка 98 · function

```
T & boost::scoped_ptr::operator *() const
```

Границы Ctags · строки 98–102

```
100 Вызывает BOOST_ASSERT( px != 0 )
101 Возвращает *px
```

<a id="sym-1746014"></a>

## boost::scoped_ptr::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/scoped_ptr.hpp, строка 104 · function

```
T * boost::scoped_ptr::operator ->() const
```

Границы Ctags · строки 104–108

```
106 Вызывает BOOST_ASSERT( px != 0 )
107 Возвращает px
```

<a id="sym-1746015"></a>

## boost::scoped_ptr::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/scoped_ptr.hpp, строка 110 · function

```
T * boost::scoped_ptr::get() const
```

AST · строки 110–113

```
112 Возвращает px
```

<a id="sym-1746016"></a>

## boost::scoped_ptr::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/scoped_ptr.hpp, строка 115 · function

```
boost::scoped_ptr::operator bool() const
```

Результат определяет оператор != для левого операнда px и правого операнда 0.

Границы Ctags · строки 115–118

```
117 Возвращает px != 0
```

<a id="sym-1746017"></a>

## boost::scoped_ptr::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/scoped_ptr.hpp, строка 120 · function

```
void boost::scoped_ptr::swap(scoped_ptr & b)
```

AST · строки 120–125

```
122 Объявляет — T * tmp = b.px;
123 Записывает в b.px значение px
124 Записывает в px значение tmp
```

<a id="sym-1746018"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/scoped_ptr.hpp, строка 128 · function

```
bool boost::operator ==(scoped_ptr<T> const & p,std::nullptr_t)
```

AST · строки 128–131

```
130 Возвращает p.get() == 0
```

<a id="sym-1746019"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/scoped_ptr.hpp, строка 133 · function

```
bool boost::operator ==(std::nullptr_t,scoped_ptr<T> const & p)
```

AST · строки 133–136

```
135 Возвращает p.get() == 0
```

<a id="sym-1746020"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/scoped_ptr.hpp, строка 138 · function

```
bool boost::operator !=(scoped_ptr<T> const & p,std::nullptr_t)
```

AST · строки 138–141

```
140 Возвращает p.get() != 0
```

<a id="sym-1746021"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/scoped_ptr.hpp, строка 143 · function

```
bool boost::operator !=(std::nullptr_t,scoped_ptr<T> const & p)
```

AST · строки 143–146

```
145 Возвращает p.get() != 0
```

<a id="sym-1746022"></a>

## boost::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/scoped_ptr.hpp, строка 148 · function

```
void boost::swap(scoped_ptr<T> & a,scoped_ptr<T> & b)
```

Передаёт управление a.swap с аргументами b. Сам вызов записан как отдельная инструкция.

AST · строки 148–151

```
150 Вызывает a.swap(b)
```

<a id="sym-1746023"></a>

## boost::get_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/scoped_ptr.hpp, строка 155 · function

```
T * boost::get_pointer(scoped_ptr<T> const & p)
```

Возвращает результат p.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–158

```
157 Возвращает p.get()
```

<a id="sym-1746024"></a>

## boost::shared_array::shared_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_array.hpp, строка 52 · function

```
boost::shared_array::shared_array()
```

AST · строки 52–54

```
52 Инициализирует — : px( 0 ), pn()
53 Пустое тело функции.
```

<a id="sym-1746025"></a>

## boost::shared_array::shared_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_array.hpp, строка 56 · function

```
boost::shared_array::shared_array(std::nullptr_t)
```

AST · строки 56–58

```
56 Инициализирует — : px( 0 ), pn()
57 Пустое тело функции.
```

<a id="sym-1746026"></a>

## boost::shared_array::shared_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_array.hpp, строка 61 · function

```
boost::shared_array::shared_array(Y * p)
```

AST · строки 61–64

```
61 Инициализирует — : px( p ), pn( p, checked_array_deleter<Y>() )
63 Вызывает boost::detail::sp_assert_convertible< Y[], T[] >()
```

<a id="sym-1746027"></a>

## boost::shared_array::shared_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_array.hpp, строка 72 · function

```
boost::shared_array::shared_array(Y * p,D d)
```

AST · строки 72–75

```
72 Инициализирует — : px( p ), pn( p, d )
74 Вызывает boost::detail::sp_assert_convertible< Y[], T[] >()
```

<a id="sym-1746028"></a>

## boost::shared_array::shared_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_array.hpp, строка 79 · function

```
boost::shared_array::shared_array(Y * p,D d,A a)
```

AST · строки 79–82

```
79 Инициализирует — : px( p ), pn( p, d, a )
81 Вызывает boost::detail::sp_assert_convertible< Y[], T[] >()
```

<a id="sym-1746029"></a>

## boost::shared_array::shared_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_array.hpp, строка 87 · function

```
boost::shared_array::shared_array(shared_array const & r)
```

AST · строки 87–89

```
87 Инициализирует — : px( r.px ), pn( r.pn )
88 Пустое тело функции.
```

<a id="sym-1746030"></a>

## boost::shared_array::shared_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_array.hpp, строка 91 · function

```
boost::shared_array::shared_array(shared_array && r)
```

AST · строки 91–95

```
91 Инициализирует — : px( r.px ), pn()
93 Вызывает pn.swap( r.pn )
94 Записывает в r.px значение 0
```

<a id="sym-1746031"></a>

## boost::shared_array::shared_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_array.hpp, строка 100 · function

```
boost::shared_array::shared_array(shared_array<Y> const & r,typename boost::detail::sp_enable_if_convertible<Y[],T[]>::type=boost::detail::sp_empty ())
```

AST · строки 100–104

```
101 Инициализирует — : px( r.px ), pn( r.pn )
103 Вызывает boost::detail::sp_assert_convertible< Y[], T[] >()
```

<a id="sym-1746032"></a>

## boost::shared_array::shared_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_array.hpp, строка 109 · function

```
boost::shared_array::shared_array(shared_array<Y> const & r,element_type * p)
```

AST · строки 109–111

```
109 Инициализирует — : px( p ), pn( r.pn )
110 Пустое тело функции.
```

<a id="sym-1746033"></a>

## boost::shared_array::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_array.hpp, строка 115 · function

```
shared_array & boost::shared_array::operator =(shared_array const & r)
```

Границы Ctags · строки 115–119

```
117 Вызывает this_type( r ).swap( *this )
118 Возвращает *this
```

<a id="sym-1746034"></a>

## boost::shared_array::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_array.hpp, строка 122 · function

```
shared_array & boost::shared_array::operator =(shared_array<Y> const & r)
```

Границы Ctags · строки 122–126

```
124 Вызывает this_type( r ).swap( *this )
125 Возвращает *this
```

<a id="sym-1746035"></a>

## boost::shared_array::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_array.hpp, строка 128 · function

```
shared_array & boost::shared_array::operator =(shared_array && r)
```

Границы Ctags · строки 128–132

```
130 Вызывает this_type( static_cast< shared_array && >( r ) ).swap( *this )
131 Возвращает *this
```

<a id="sym-1746036"></a>

## boost::shared_array::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_array.hpp, строка 135 · function

```
shared_array & boost::shared_array::operator =(shared_array<Y> && r)
```

Границы Ctags · строки 135–139

```
137 Вызывает this_type( static_cast< shared_array<Y> && >( r ) ).swap( *this )
138 Возвращает *this
```

<a id="sym-1746037"></a>

## boost::shared_array::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_array.hpp, строка 141 · function

```
void boost::shared_array::reset()
```

AST · строки 141–144

```
143 Вызывает this_type().swap( *this )
```

<a id="sym-1746038"></a>

## boost::shared_array::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_array.hpp, строка 146 · function

```
void boost::shared_array::reset(Y * p)
```

AST · строки 146–150

```
148 Вызывает BOOST_ASSERT( p == 0 || p != px )
149 Вызывает this_type( p ).swap( *this )
```

<a id="sym-1746039"></a>

## boost::shared_array::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_array.hpp, строка 152 · function

```
void boost::shared_array::reset(Y * p,D d)
```

AST · строки 152–155

```
154 Вызывает this_type( p, d ).swap( *this )
```

<a id="sym-1746040"></a>

## boost::shared_array::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_array.hpp, строка 157 · function

```
void boost::shared_array::reset(Y * p,D d,A a)
```

AST · строки 157–160

```
159 Вызывает this_type( p, d, a ).swap( *this )
```

<a id="sym-1746041"></a>

## boost::shared_array::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_array.hpp, строка 162 · function

```
void boost::shared_array::reset(shared_array<Y> const & r,element_type * p)
```

AST · строки 162–165

```
164 Вызывает this_type( r, p ).swap( *this )
```

<a id="sym-1746042"></a>

## boost::shared_array::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_array.hpp, строка 167 · function

```
T & boost::shared_array::operator [] (std::ptrdiff_t i) const
```

Границы Ctags · строки 167–172

```
169 Вызывает BOOST_ASSERT(px != 0)
170 Вызывает BOOST_ASSERT(i >= 0)
171 Возвращает px[i]
```

<a id="sym-1746043"></a>

## boost::shared_array::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_array.hpp, строка 174 · function

```
T * boost::shared_array::get() const
```

AST · строки 174–177

```
176 Возвращает px
```

<a id="sym-1746044"></a>

## boost::shared_array::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_array.hpp, строка 179 · function

```
boost::shared_array::operator bool() const
```

Результат определяет оператор != для левого операнда px и правого операнда 0.

Границы Ctags · строки 179–182

```
181 Возвращает px != 0
```

<a id="sym-1746045"></a>

## boost::shared_array::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_array.hpp, строка 184 · function

```
bool boost::shared_array::unique() const
```

Возвращает результат pn.unique без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–187

```
186 Возвращает pn.unique()
```

<a id="sym-1746046"></a>

## boost::shared_array::use_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_array.hpp, строка 189 · function

```
long boost::shared_array::use_count() const
```

Возвращает результат pn.use_count без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–192

```
191 Возвращает pn.use_count()
```

<a id="sym-1746047"></a>

## boost::shared_array::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_array.hpp, строка 194 · function

```
void boost::shared_array::swap(shared_array<T> & other)
```

AST · строки 194–198

```
196 Вызывает std::swap(px, other.px)
197 Вызывает pn.swap(other.pn)
```

<a id="sym-1746048"></a>

## boost::shared_array::_internal_get_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_array.hpp, строка 200 · function

```
void * boost::shared_array::_internal_get_deleter(boost::detail::sp_typeinfo_ const & ti) const
```

Возвращает результат pn.get_deleter с аргументами  ti . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–203

```
202 Возвращает pn.get_deleter( ti )
```

<a id="sym-1746049"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_array.hpp, строка 214 · function

```
bool boost::operator ==(shared_array<T> const & a,shared_array<T> const & b)
```

AST · строки 214–217

```
216 Возвращает a.get() == b.get()
```

<a id="sym-1746050"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_array.hpp, строка 219 · function

```
bool boost::operator !=(shared_array<T> const & a,shared_array<T> const & b)
```

AST · строки 219–222

```
221 Возвращает a.get() != b.get()
```

<a id="sym-1746051"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_array.hpp, строка 224 · function

```
bool boost::operator ==(shared_array<T> const & p,std::nullptr_t)
```

AST · строки 224–227

```
226 Возвращает p.get() == 0
```

<a id="sym-1746052"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_array.hpp, строка 229 · function

```
bool boost::operator ==(std::nullptr_t,shared_array<T> const & p)
```

AST · строки 229–232

```
231 Возвращает p.get() == 0
```

<a id="sym-1746053"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_array.hpp, строка 234 · function

```
bool boost::operator !=(shared_array<T> const & p,std::nullptr_t)
```

AST · строки 234–237

```
236 Возвращает p.get() != 0
```

<a id="sym-1746054"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_array.hpp, строка 239 · function

```
bool boost::operator !=(std::nullptr_t,shared_array<T> const & p)
```

AST · строки 239–242

```
241 Возвращает p.get() != 0
```

<a id="sym-1746055"></a>

## boost::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_array.hpp, строка 244 · function

```
bool boost::operator <(shared_array<T> const & a,shared_array<T> const & b)
```

AST · строки 244–247

```
246 Возвращает std::less<T*>()(a.get(), b.get())
```

<a id="sym-1746056"></a>

## boost::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_array.hpp, строка 249 · function

```
void boost::swap(shared_array<T> & a,shared_array<T> & b)
```

Передаёт управление a.swap с аргументами b. Сам вызов записан как отдельная инструкция.

AST · строки 249–252

```
251 Вызывает a.swap(b)
```

<a id="sym-1746057"></a>

## boost::get_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_array.hpp, строка 254 · function

```
D * boost::get_deleter(shared_array<T> const & p)
```

AST · строки 254–257

```
256 Возвращает static_cast< D * >( p._internal_get_deleter( BOOST_SP_TYPEID_(D) ) )
```

<a id="sym-1746058"></a>

## boost::detail::sp_enable_shared_from_this

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 163 · function

```
void boost::detail::sp_enable_shared_from_this(boost::shared_ptr<X> const * ppx,Y const * py,boost::enable_shared_from_this<T> const * pe)
```

AST · строки 163–169

```
165 Если ( pe != 0 )
167   Вызывает pe->_internal_accept_owner( ppx, const_cast< Y* >( py ) )
```

<a id="sym-1746059"></a>

## boost::detail::sp_enable_shared_from_this

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 171 · prototype

```
void boost::detail::sp_enable_shared_from_this(boost::shared_ptr<X> * ppx,Y const * py,boost::enable_shared_from_raw const * pe)
```

[Разбор связанной реализации](symbols-1746.md#sym-1745791)

<a id="sym-1746060"></a>

## boost::detail::sp_any_pointer::sp_any_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 179 · function

```
boost::detail::sp_any_pointer::sp_any_pointer(T *)
```

AST · строки 179–179

```
179 Пустое тело функции.
```

<a id="sym-1746061"></a>

## boost::detail::sp_enable_shared_from_this

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 182 · function

```
void boost::detail::sp_enable_shared_from_this(sp_any_pointer,sp_any_pointer,sp_any_pointer)
```

AST · строки 182–184

```
183 Пустое тело функции.
```

<a id="sym-1746062"></a>

## boost::detail::sp_enable_shared_from_this

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 188 · function

```
void boost::detail::sp_enable_shared_from_this(...)
```

AST · строки 188–190

```
189 Пустое тело функции.
```

<a id="sym-1746063"></a>

## boost::detail::sp_assert_convertible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 196 · function

```
void boost::detail::sp_assert_convertible()
```

AST · строки 196–199

```
198 Операция — static_assert( sp_convertible< Y, T >::value, "incompatible pointer type" );
```

<a id="sym-1746064"></a>

## boost::detail::sp_pointer_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 203 · function

```
void boost::detail::sp_pointer_construct(boost::shared_ptr<T> * ppx,Y * p,boost::detail::shared_count & pn)
```

AST · строки 203–207

```
205 Вызывает boost::detail::shared_count( p ).swap( pn )
206 Вызывает boost::detail::sp_enable_shared_from_this( ppx, p, p )
```

<a id="sym-1746065"></a>

## boost::detail::sp_pointer_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 209 · function

```
void boost::detail::sp_pointer_construct(boost::shared_ptr<T[]> *,Y * p,boost::detail::shared_count & pn)
```

AST · строки 209–213

```
211 Вызывает sp_assert_convertible< Y[], T[] >()
212 Вызывает boost::detail::shared_count( p, boost::checked_array_deleter< T >() ).swap( pn )
```

<a id="sym-1746066"></a>

## boost::detail::sp_pointer_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 215 · function

```
void boost::detail::sp_pointer_construct(boost::shared_ptr<T[N]> *,Y * p,boost::detail::shared_count & pn)
```

AST · строки 215–219

```
217 Вызывает sp_assert_convertible< Y[N], T[N] >()
218 Вызывает boost::detail::shared_count( p, boost::checked_array_deleter< T >() ).swap( pn )
```

<a id="sym-1746067"></a>

## boost::detail::sp_deleter_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 223 · function

```
void boost::detail::sp_deleter_construct(boost::shared_ptr<T> * ppx,Y * p)
```

Передаёт управление boost::detail::sp_enable_shared_from_this с аргументами  ppx, p, p . Сам вызов записан как отдельная инструкция.

AST · строки 223–226

```
225 Вызывает boost::detail::sp_enable_shared_from_this( ppx, p, p )
```

<a id="sym-1746068"></a>

## boost::detail::sp_deleter_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 228 · function

```
void boost::detail::sp_deleter_construct(boost::shared_ptr<T[]> *,Y *)
```

AST · строки 228–231

```
230 Вызывает sp_assert_convertible< Y[], T[] >()
```

<a id="sym-1746069"></a>

## boost::detail::sp_deleter_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 233 · function

```
void boost::detail::sp_deleter_construct(boost::shared_ptr<T[N]> *,Y *)
```

AST · строки 233–236

```
235 Вызывает sp_assert_convertible< Y[N], T[N] >()
```

<a id="sym-1746070"></a>

## boost::shared_ptr::shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 264 · function

```
boost::shared_ptr::shared_ptr()
```

AST · строки 264–266

```
264 Инициализирует — : px( 0 ), pn()
265 Пустое тело функции.
```

<a id="sym-1746071"></a>

## boost::shared_ptr::shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 268 · function

```
boost::shared_ptr::shared_ptr(std::nullptr_t)
```

AST · строки 268–270

```
268 Инициализирует — : px( 0 ), pn()
269 Пустое тело функции.
```

<a id="sym-1746072"></a>

## boost::shared_ptr::shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 272 · function

```
boost::shared_ptr::shared_ptr(boost::detail::sp_internal_constructor_tag,element_type * px_,boost::detail::shared_count const & pn_)
```

AST · строки 272–274

```
272 Инициализирует — : px( px_ ), pn( pn_ )
273 Пустое тело функции.
```

<a id="sym-1746073"></a>

## boost::shared_ptr::shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 276 · function

```
boost::shared_ptr::shared_ptr(boost::detail::sp_internal_constructor_tag,element_type * px_,boost::detail::shared_count && pn_)
```

AST · строки 276–278

```
276 Инициализирует — : px( px_ ), pn( std::move( pn_ ) )
277 Пустое тело функции.
```

<a id="sym-1746074"></a>

## boost::shared_ptr::shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 281 · function

```
boost::shared_ptr::shared_ptr(Y * p)
```

AST · строки 281–284

```
281 Инициализирует — : px( p ), pn()
283 Вызывает boost::detail::sp_pointer_construct( this, p, pn )
```

<a id="sym-1746075"></a>

## boost::shared_ptr::shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 292 · function

```
boost::shared_ptr::shared_ptr(Y * p,D d)
```

AST · строки 292–295

```
292 Инициализирует — : px( p ), pn( p, static_cast< D&& >( d ) )
294 Вызывает boost::detail::sp_deleter_construct( this, p )
```

<a id="sym-1746076"></a>

## boost::shared_ptr::shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 297 · function

```
boost::shared_ptr::shared_ptr(std::nullptr_t p,D d)
```

AST · строки 297–299

```
297 Инициализирует — : px( p ), pn( p, static_cast< D&& >( d ) )
298 Пустое тело функции.
```

<a id="sym-1746077"></a>

## boost::shared_ptr::shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 303 · function

```
boost::shared_ptr::shared_ptr(Y * p,D d,A a)
```

AST · строки 303–306

```
303 Инициализирует — : px( p ), pn( p, static_cast< D&& >( d ), a )
305 Вызывает boost::detail::sp_deleter_construct( this, p )
```

<a id="sym-1746078"></a>

## boost::shared_ptr::shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 308 · function

```
boost::shared_ptr::shared_ptr(std::nullptr_t p,D d,A a)
```

AST · строки 308–310

```
308 Инициализирует — : px( p ), pn( p, static_cast< D&& >( d ), a )
309 Пустое тело функции.
```

<a id="sym-1746079"></a>

## boost::shared_ptr::shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 315 · function

```
boost::shared_ptr::shared_ptr(shared_ptr const & r)
```

AST · строки 315–317

```
315 Инициализирует — : px( r.px ), pn( r.pn )
316 Пустое тело функции.
```

<a id="sym-1746080"></a>

## boost::shared_ptr::shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 320 · function

```
boost::shared_ptr::shared_ptr(weak_ptr<Y> const & r)
```

AST · строки 320–326

```
320 Инициализирует — : pn( r.pn )
322 Вызывает boost::detail::sp_assert_convertible< Y, T >()
325 Записывает в px значение r.px
```

<a id="sym-1746081"></a>

## boost::shared_ptr::shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 329 · function

```
boost::shared_ptr::shared_ptr(weak_ptr<Y> const & r,boost::detail::sp_nothrow_tag)
```

AST · строки 329–336

```
330 Инициализирует — : px( 0 ), pn( r.pn, boost::detail::sp_nothrow_tag() )
332 Если ( !pn.empty() )
334   Записывает в px значение r.px
```

<a id="sym-1746082"></a>

## boost::shared_ptr::shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 339 · function

```
boost::shared_ptr::shared_ptr(shared_ptr<Y> const & r,typename boost::detail::sp_enable_if_convertible<Y,T>::type=boost::detail::sp_empty ())
```

AST · строки 339–343

```
340 Инициализирует — : px( r.px ), pn( r.pn )
342 Вызывает boost::detail::sp_assert_convertible< Y, T >()
```

<a id="sym-1746083"></a>

## boost::shared_ptr::shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 347 · function

```
boost::shared_ptr::shared_ptr(shared_ptr<Y> const & r,element_type * p)
```

AST · строки 347–349

```
347 Инициализирует — : px( p ), pn( r.pn )
348 Пустое тело функции.
```

<a id="sym-1746084"></a>

## boost::shared_ptr::shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 354 · function

```
boost::shared_ptr::shared_ptr(std::auto_ptr<Y> & r)
```

AST · строки 354–362

```
354 Инициализирует — : px(r.get()), pn()
356 Вызывает boost::detail::sp_assert_convertible< Y, T >()
358 Объявляет — Y * tmp = r.get();
359 Записывает в pn значение boost::detail::shared_count( r )
361 Вызывает boost::detail::sp_deleter_construct( this, tmp )
```

<a id="sym-1746085"></a>

## boost::shared_ptr::shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 365 · function

```
boost::shared_ptr::shared_ptr(std::auto_ptr<Y> && r)
```

AST · строки 365–373

```
365 Инициализирует — : px(r.get()), pn()
367 Вызывает boost::detail::sp_assert_convertible< Y, T >()
369 Объявляет — Y * tmp = r.get();
370 Записывает в pn значение boost::detail::shared_count( r )
372 Вызывает boost::detail::sp_deleter_construct( this, tmp )
```

<a id="sym-1746086"></a>

## boost::shared_ptr::shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 378 · function

```
boost::shared_ptr::shared_ptr(std::unique_ptr<Y,D> && r)
```

AST · строки 378–389

```
378 Инициализирует — : px( r.get() ), pn()
380 Вызывает boost::detail::sp_assert_convertible< Y, T >()
382 Объявляет — typename std::unique_ptr< Y, D >::pointer tmp = r.get();
384 Если ( tmp != 0 )
386   Записывает в pn значение boost::detail::shared_count( r )
387   Вызывает boost::detail::sp_deleter_construct( this, tmp )
```

<a id="sym-1746087"></a>

## boost::shared_ptr::shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 392 · function

```
boost::shared_ptr::shared_ptr(boost::movelib::unique_ptr<Y,D> r)
```

AST · строки 392–403

```
392 Инициализирует — : px( r.get() ), pn()
394 Вызывает boost::detail::sp_assert_convertible< Y, T >()
396 Объявляет — typename boost::movelib::unique_ptr< Y, D >::pointer tmp = r.get();
398 Если ( tmp != 0 )
400   Записывает в pn значение boost::detail::shared_count( r )
401   Вызывает boost::detail::sp_deleter_construct( this, tmp )
```

<a id="sym-1746088"></a>

## boost::shared_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 407 · function

```
shared_ptr & boost::shared_ptr::operator =(shared_ptr const & r)
```

Границы Ctags · строки 407–411

```
409 Вызывает this_type(r).swap(*this)
410 Возвращает *this
```

<a id="sym-1746089"></a>

## boost::shared_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 414 · function

```
shared_ptr & boost::shared_ptr::operator =(shared_ptr<Y> const & r)
```

Границы Ctags · строки 414–418

```
416 Вызывает this_type(r).swap(*this)
417 Возвращает *this
```

<a id="sym-1746090"></a>

## boost::shared_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 423 · function

```
shared_ptr & boost::shared_ptr::operator =(std::auto_ptr<Y> & r)
```

Границы Ctags · строки 423–427

```
425 Вызывает this_type( r ).swap( *this )
426 Возвращает *this
```

<a id="sym-1746091"></a>

## boost::shared_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 430 · function

```
shared_ptr & boost::shared_ptr::operator =(std::auto_ptr<Y> && r)
```

Границы Ctags · строки 430–434

```
432 Вызывает this_type( static_cast< std::auto_ptr<Y> && >( r ) ).swap( *this )
433 Возвращает *this
```

<a id="sym-1746092"></a>

## boost::shared_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 439 · function

```
shared_ptr & boost::shared_ptr::operator =(std::unique_ptr<Y,D> && r)
```

Границы Ctags · строки 439–443

```
441 Вызывает this_type( static_cast< std::unique_ptr<Y, D> && >( r ) ).swap(*this)
442 Возвращает *this
```

<a id="sym-1746093"></a>

## boost::shared_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 446 · function

```
shared_ptr & boost::shared_ptr::operator =(boost::movelib::unique_ptr<Y,D> r)
```

Границы Ctags · строки 446–467

```
450 Вызывает boost::detail::sp_assert_convertible< Y, T >()
452 Объявляет — typename boost::movelib::unique_ptr< Y, D >::pointer p = r.get();
454 Объявляет — shared_ptr tmp;
456 Если ( p != 0 )
458   Записывает в tmp.px значение p
459   Записывает в tmp.pn значение boost::detail::shared_count( r )
461   Вызывает boost::detail::sp_deleter_construct( &tmp, p )
464 Вызывает tmp.swap( *this )
466 Возвращает *this
```

<a id="sym-1746094"></a>

## boost::shared_ptr::shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 471 · function

```
boost::shared_ptr::shared_ptr(shared_ptr && r)
```

AST · строки 471–474

```
471 Инициализирует — : px( r.px ), pn( static_cast< boost::detail::shared_count && >( r.pn ) )
473 Записывает в r.px значение 0
```

<a id="sym-1746095"></a>

## boost::shared_ptr::shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 477 · function

```
boost::shared_ptr::shared_ptr(shared_ptr<Y> && r,typename boost::detail::sp_enable_if_convertible<Y,T>::type=boost::detail::sp_empty ())
```

AST · строки 477–482

```
478 Инициализирует — : px( r.px ), pn( static_cast< boost::detail::shared_count && >( r.pn ) )
480 Вызывает boost::detail::sp_assert_convertible< Y, T >()
481 Записывает в r.px значение 0
```

<a id="sym-1746096"></a>

## boost::shared_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 484 · function

```
shared_ptr & boost::shared_ptr::operator =(shared_ptr && r)
```

Границы Ctags · строки 484–488

```
486 Вызывает this_type( static_cast< shared_ptr && >( r ) ).swap( *this )
487 Возвращает *this
```

<a id="sym-1746097"></a>

## boost::shared_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 491 · function

```
shared_ptr & boost::shared_ptr::operator =(shared_ptr<Y> && r)
```

Границы Ctags · строки 491–495

```
493 Вызывает this_type( static_cast< shared_ptr<Y> && >( r ) ).swap( *this )
494 Возвращает *this
```

<a id="sym-1746098"></a>

## boost::shared_ptr::shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 499 · function

```
boost::shared_ptr::shared_ptr(shared_ptr<Y> && r,element_type * p)
```

AST · строки 499–503

```
499 Инициализирует — : px( p ), pn()
501 Вызывает pn.swap( r.pn )
502 Записывает в r.px значение 0
```

<a id="sym-1746099"></a>

## boost::shared_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 505 · function

```
shared_ptr & boost::shared_ptr::operator =(std::nullptr_t)
```

Границы Ctags · строки 505–509

```
507 Вызывает this_type().swap(*this)
508 Возвращает *this
```

<a id="sym-1746100"></a>

## boost::shared_ptr::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 511 · function

```
void boost::shared_ptr::reset()
```

AST · строки 511–514

```
513 Вызывает this_type().swap(*this)
```

<a id="sym-1746101"></a>

## boost::shared_ptr::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 516 · function

```
void boost::shared_ptr::reset(Y * p)
```

AST · строки 516–520

```
518 Вызывает BOOST_ASSERT( p == 0 || p != px )
519 Вызывает this_type( p ).swap( *this )
```

<a id="sym-1746102"></a>

## boost::shared_ptr::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 522 · function

```
void boost::shared_ptr::reset(Y * p,D d)
```

AST · строки 522–525

```
524 Вызывает this_type( p, static_cast< D&& >( d ) ).swap( *this )
```

<a id="sym-1746103"></a>

## boost::shared_ptr::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 527 · function

```
void boost::shared_ptr::reset(Y * p,D d,A a)
```

AST · строки 527–530

```
529 Вызывает this_type( p, static_cast< D&& >( d ), a ).swap( *this )
```

<a id="sym-1746104"></a>

## boost::shared_ptr::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 532 · function

```
void boost::shared_ptr::reset(shared_ptr<Y> const & r,element_type * p)
```

AST · строки 532–535

```
534 Вызывает this_type( r, p ).swap( *this )
```

<a id="sym-1746105"></a>

## boost::shared_ptr::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 537 · function

```
void boost::shared_ptr::reset(shared_ptr<Y> && r,element_type * p)
```

AST · строки 537–540

```
539 Вызывает this_type( static_cast< shared_ptr<Y> && >( r ), p ).swap( *this )
```

<a id="sym-1746106"></a>

## boost::shared_ptr::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 542 · function

```
boost::detail::sp_dereference<T>::type boost::shared_ptr::operator *() const
```

Границы Ctags · строки 542–546

```
544 Вызывает BOOST_ASSERT( px != 0 )
545 Возвращает *px
```

<a id="sym-1746107"></a>

## boost::shared_ptr::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 548 · function

```
boost::detail::sp_member_access<T>::type boost::shared_ptr::operator ->() const
```

Границы Ctags · строки 548–552

```
550 Вызывает BOOST_ASSERT( px != 0 )
551 Возвращает px
```

<a id="sym-1746108"></a>

## boost::shared_ptr::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 554 · function

```
boost::detail::sp_array_access<T>::type boost::shared_ptr::operator [] (std::ptrdiff_t i) const
```

AST · строки 554–560

```
556 Вызывает BOOST_ASSERT( px != 0 )
557 Вызывает BOOST_ASSERT( i >= 0 && ( i < boost::detail::sp_extent< T >::value || boost::detail::sp_extent< T >::value == 0 ) )
559 Возвращает static_cast< typename boost::detail::sp_array_access< T >::type >( px[ i ] )
```

<a id="sym-1746109"></a>

## boost::shared_ptr::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 562 · function

```
element_type * boost::shared_ptr::get() const
```

AST · строки 562–565

```
564 Возвращает px
```

<a id="sym-1746110"></a>

## boost::shared_ptr::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 567 · function

```
boost::shared_ptr::operator bool() const
```

Результат определяет оператор != для левого операнда px и правого операнда 0.

Границы Ctags · строки 567–570

```
569 Возвращает px != 0
```

<a id="sym-1746111"></a>

## boost::shared_ptr::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 572 · function

```
bool boost::shared_ptr::unique() const
```

Возвращает результат pn.unique без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 572–575

```
574 Возвращает pn.unique()
```

<a id="sym-1746112"></a>

## boost::shared_ptr::use_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 577 · function

```
long boost::shared_ptr::use_count() const
```

Возвращает результат pn.use_count без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 577–580

```
579 Возвращает pn.use_count()
```

<a id="sym-1746113"></a>

## boost::shared_ptr::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 582 · function

```
void boost::shared_ptr::swap(shared_ptr & other)
```

AST · строки 582–586

```
584 Вызывает std::swap(px, other.px)
585 Вызывает pn.swap(other.pn)
```

<a id="sym-1746114"></a>

## boost::shared_ptr::owner_before

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 588 · function

```
bool boost::shared_ptr::owner_before(shared_ptr<Y> const & rhs) const
```

Результат определяет оператор < для левого операнда pn и правого операнда rhs.pn.

AST · строки 588–591

```
590 Возвращает pn < rhs.pn
```

<a id="sym-1746115"></a>

## boost::shared_ptr::owner_before

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 593 · function

```
bool boost::shared_ptr::owner_before(weak_ptr<Y> const & rhs) const
```

Результат определяет оператор < для левого операнда pn и правого операнда rhs.pn.

AST · строки 593–596

```
595 Возвращает pn < rhs.pn
```

<a id="sym-1746116"></a>

## boost::shared_ptr::owner_equals

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 598 · function

```
bool boost::shared_ptr::owner_equals(shared_ptr<Y> const & rhs) const
```

Результат определяет оператор == для левого операнда pn и правого операнда rhs.pn.

AST · строки 598–601

```
600 Возвращает pn == rhs.pn
```

<a id="sym-1746117"></a>

## boost::shared_ptr::owner_equals

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 603 · function

```
bool boost::shared_ptr::owner_equals(weak_ptr<Y> const & rhs) const
```

Результат определяет оператор == для левого операнда pn и правого операнда rhs.pn.

AST · строки 603–606

```
605 Возвращает pn == rhs.pn
```

<a id="sym-1746118"></a>

## boost::shared_ptr::owner_hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 608 · function

```
std::size_t boost::shared_ptr::owner_hash_value() const
```

Возвращает результат pn.hash_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 608–611

```
610 Возвращает pn.hash_value()
```

<a id="sym-1746119"></a>

## boost::shared_ptr::_internal_get_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 613 · function

```
void * boost::shared_ptr::_internal_get_deleter(boost::detail::sp_typeinfo_ const & ti) const
```

Возвращает результат pn.get_deleter с аргументами  ti . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 613–616

```
615 Возвращает pn.get_deleter( ti )
```

<a id="sym-1746120"></a>

## boost::shared_ptr::_internal_get_local_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 618 · function

```
void * boost::shared_ptr::_internal_get_local_deleter(boost::detail::sp_typeinfo_ const & ti) const
```

Возвращает результат pn.get_local_deleter с аргументами  ti . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 618–621

```
620 Возвращает pn.get_local_deleter( ti )
```

<a id="sym-1746121"></a>

## boost::shared_ptr::_internal_get_untyped_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 623 · function

```
void * boost::shared_ptr::_internal_get_untyped_deleter() const
```

Возвращает результат pn.get_untyped_deleter без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 623–626

```
625 Возвращает pn.get_untyped_deleter()
```

<a id="sym-1746122"></a>

## boost::shared_ptr::_internal_equiv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 628 · function

```
bool boost::shared_ptr::_internal_equiv(shared_ptr const & r) const
```

AST · строки 628–631

```
630 Возвращает px == r.px && pn == r.pn
```

<a id="sym-1746123"></a>

## boost::shared_ptr::_internal_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 633 · function

```
boost::detail::shared_count boost::shared_ptr::_internal_count() const
```

AST · строки 633–636

```
635 Возвращает pn
```

<a id="sym-1746124"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 649 · function

```
bool boost::operator ==(shared_ptr<T> const & a,shared_ptr<U> const & b)
```

AST · строки 649–652

```
651 Возвращает a.get() == b.get()
```

<a id="sym-1746125"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 654 · function

```
bool boost::operator !=(shared_ptr<T> const & a,shared_ptr<U> const & b)
```

AST · строки 654–657

```
656 Возвращает a.get() != b.get()
```

<a id="sym-1746126"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 659 · function

```
bool boost::operator ==(shared_ptr<T> const & p,std::nullptr_t)
```

AST · строки 659–662

```
661 Возвращает p.get() == 0
```

<a id="sym-1746127"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 664 · function

```
bool boost::operator ==(std::nullptr_t,shared_ptr<T> const & p)
```

AST · строки 664–667

```
666 Возвращает p.get() == 0
```

<a id="sym-1746128"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 669 · function

```
bool boost::operator !=(shared_ptr<T> const & p,std::nullptr_t)
```

AST · строки 669–672

```
671 Возвращает p.get() != 0
```

<a id="sym-1746129"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 674 · function

```
bool boost::operator !=(std::nullptr_t,shared_ptr<T> const & p)
```

AST · строки 674–677

```
676 Возвращает p.get() != 0
```

<a id="sym-1746130"></a>

## boost::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 679 · function

```
bool boost::operator <(shared_ptr<T> const & a,shared_ptr<U> const & b)
```

Возвращает результат a.owner_before с аргументами  b . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 679–682

```
681 Возвращает a.owner_before( b )
```

<a id="sym-1746131"></a>

## boost::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 684 · function

```
void boost::swap(shared_ptr<T> & a,shared_ptr<T> & b)
```

Передаёт управление a.swap с аргументами b. Сам вызов записан как отдельная инструкция.

AST · строки 684–687

```
686 Вызывает a.swap(b)
```

<a id="sym-1746132"></a>

## boost::static_pointer_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 689 · function

```
shared_ptr<T> boost::static_pointer_cast(shared_ptr<U> const & r)
```

AST · строки 689–697

```
691 Операция — (void) static_cast< T* >( static_cast< U* >( 0 ) )
693 Операция — typedef typename shared_ptr<T>::element_type E;
695 Объявляет — E * p = static_cast< E* >( r.get() );
696 Возвращает shared_ptr<T>( r, p )
```

<a id="sym-1746133"></a>

## boost::const_pointer_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 699 · function

```
shared_ptr<T> boost::const_pointer_cast(shared_ptr<U> const & r)
```

AST · строки 699–707

```
701 Операция — (void) const_cast< T* >( static_cast< U* >( 0 ) )
703 Операция — typedef typename shared_ptr<T>::element_type E;
705 Объявляет — E * p = const_cast< E* >( r.get() );
706 Возвращает shared_ptr<T>( r, p )
```

<a id="sym-1746134"></a>

## boost::dynamic_pointer_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 709 · function

```
shared_ptr<T> boost::dynamic_pointer_cast(shared_ptr<U> const & r)
```

AST · строки 709–717

```
711 Операция — (void) dynamic_cast< T* >( static_cast< U* >( 0 ) )
713 Операция — typedef typename shared_ptr<T>::element_type E;
715 Объявляет — E * p = dynamic_cast< E* >( r.get() );
716 Возвращает p? shared_ptr<T>( r, p ): shared_ptr<T>()
```

<a id="sym-1746135"></a>

## boost::reinterpret_pointer_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 719 · function

```
shared_ptr<T> boost::reinterpret_pointer_cast(shared_ptr<U> const & r)
```

AST · строки 719–727

```
721 Операция — (void) reinterpret_cast< T* >( static_cast< U* >( 0 ) )
723 Операция — typedef typename shared_ptr<T>::element_type E;
725 Объявляет — E * p = reinterpret_cast< E* >( r.get() );
726 Возвращает shared_ptr<T>( r, p )
```

<a id="sym-1746136"></a>

## boost::static_pointer_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 729 · function

```
shared_ptr<T> boost::static_pointer_cast(shared_ptr<U> && r)
```

AST · строки 729–737

```
731 Операция — (void) static_cast< T* >( static_cast< U* >( 0 ) )
733 Операция — typedef typename shared_ptr<T>::element_type E;
735 Объявляет — E * p = static_cast< E* >( r.get() );
736 Возвращает shared_ptr<T>( std::move(r), p )
```

<a id="sym-1746137"></a>

## boost::const_pointer_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 739 · function

```
shared_ptr<T> boost::const_pointer_cast(shared_ptr<U> && r)
```

AST · строки 739–747

```
741 Операция — (void) const_cast< T* >( static_cast< U* >( 0 ) )
743 Операция — typedef typename shared_ptr<T>::element_type E;
745 Объявляет — E * p = const_cast< E* >( r.get() );
746 Возвращает shared_ptr<T>( std::move(r), p )
```

<a id="sym-1746138"></a>

## boost::dynamic_pointer_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 749 · function

```
shared_ptr<T> boost::dynamic_pointer_cast(shared_ptr<U> && r)
```

AST · строки 749–757

```
751 Операция — (void) dynamic_cast< T* >( static_cast< U* >( 0 ) )
753 Операция — typedef typename shared_ptr<T>::element_type E;
755 Объявляет — E * p = dynamic_cast< E* >( r.get() );
756 Возвращает p? shared_ptr<T>( std::move(r), p ): shared_ptr<T>()
```

<a id="sym-1746139"></a>

## boost::reinterpret_pointer_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 759 · function

```
shared_ptr<T> boost::reinterpret_pointer_cast(shared_ptr<U> && r)
```

AST · строки 759–767

```
761 Операция — (void) reinterpret_cast< T* >( static_cast< U* >( 0 ) )
763 Операция — typedef typename shared_ptr<T>::element_type E;
765 Объявляет — E * p = reinterpret_cast< E* >( r.get() );
766 Возвращает shared_ptr<T>( std::move(r), p )
```

<a id="sym-1746140"></a>

## boost::get_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 771 · function

```
shared_ptr<T>::element_type * boost::get_pointer(shared_ptr<T> const & p)
```

Возвращает результат p.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 771–774

```
773 Возвращает p.get()
```

<a id="sym-1746141"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 778 · function

```
std::basic_ostream<E,T> & boost::operator <<(std::basic_ostream<E,T> & os,shared_ptr<Y> const & p)
```

Границы Ctags · строки 778–782

```
780 Операция — os << p.get()
781 Возвращает os
```

<a id="sym-1746142"></a>

## boost::detail::basic_get_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 789 · function

```
D * boost::detail::basic_get_deleter(shared_ptr<T> const & p)
```

AST · строки 789–792

```
791 Возвращает static_cast<D *>( p._internal_get_deleter(BOOST_SP_TYPEID_(D)) )
```

<a id="sym-1746143"></a>

## boost::detail::basic_get_local_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 794 · prototype

```
D * boost::detail::basic_get_local_deleter(D *,shared_ptr<T> const & p)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746161)

<a id="sym-1746144"></a>

## boost::detail::basic_get_local_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 795 · prototype

```
D const * boost::detail::basic_get_local_deleter(D const *,shared_ptr<T> const & p)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746162)

<a id="sym-1746145"></a>

## boost::detail::esft2_deleter_wrapper::esft2_deleter_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 805 · function

```
boost::detail::esft2_deleter_wrapper::esft2_deleter_wrapper()
```

AST · строки 805–807

```
806 Пустое тело функции.
```

<a id="sym-1746146"></a>

## boost::detail::esft2_deleter_wrapper::set_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 809 · function

```
void boost::detail::esft2_deleter_wrapper::set_deleter(shared_ptr<T> const & deleter)
```

Выполняет присваивание deleter_ из deleter. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 809–812

```
811 Записывает в deleter_ значение deleter
```

<a id="sym-1746147"></a>

## boost::detail::esft2_deleter_wrapper::get_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 814 · function

```
D * boost::detail::esft2_deleter_wrapper::get_deleter() const
```

AST · строки 814–817

```
816 Возвращает boost::detail::basic_get_deleter<D>( deleter_ )
```

<a id="sym-1746148"></a>

## boost::detail::esft2_deleter_wrapper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 819 · function

```
void boost::detail::esft2_deleter_wrapper::operator ()(T *)
```

Границы Ctags · строки 819–823

```
821 Вызывает BOOST_ASSERT( deleter_.use_count() <= 1 )
822 Вызывает deleter_.reset()
```

<a id="sym-1746149"></a>

## boost::get_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 828 · function

```
D * boost::get_deleter(shared_ptr<T> const & p)
```

AST · строки 828–846

```
830 Объявляет — D * d = boost::detail::basic_get_deleter<D>( p );
832 Если ( d == 0 )
834   Записывает в d значение boost::detail::basic_get_local_deleter( d, p )
837 Если ( d == 0 )
839   Объявляет — boost::detail::esft2_deleter_wrapper *del_wrapper = boost::detail::basic_get_deleter<boost::detail::esft2_deleter_wrapper>(p);
842   Если (del_wrapper)
842     Записывает в d значение del_wrapper->::boost::detail::esft2_deleter_wrapper::get_deleter<D>()
845 Возвращает d
```

<a id="sym-1746150"></a>

## boost::atomic_is_lock_free

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 852 · function

```
bool boost::atomic_is_lock_free(shared_ptr<T> const *)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 852–855

```
854 Возвращает false
```

<a id="sym-1746151"></a>

## boost::atomic_load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 857 · function

```
shared_ptr<T> boost::atomic_load(shared_ptr<T> const * p)
```

AST · строки 857–861

```
859 Объявляет — boost::detail::spinlock_pool<2>::scoped_lock lock( p );
860 Возвращает *p
```

<a id="sym-1746152"></a>

## boost::atomic_load_explicit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 863 · function

```
shared_ptr<T> boost::atomic_load_explicit(shared_ptr<T> const * p,M)
```

Возвращает результат atomic_load с аргументами  p . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 863–866

```
865 Возвращает atomic_load( p )
```

<a id="sym-1746153"></a>

## boost::atomic_store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 868 · function

```
void boost::atomic_store(shared_ptr<T> * p,shared_ptr<T> r)
```

AST · строки 868–872

```
870 Объявляет — boost::detail::spinlock_pool<2>::scoped_lock lock( p );
871 Вызывает p->swap( r )
```

<a id="sym-1746154"></a>

## boost::atomic_store_explicit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 874 · function

```
void boost::atomic_store_explicit(shared_ptr<T> * p,shared_ptr<T> r,M)
```

Передаёт управление atomic_store с аргументами  p, r . Сам вызов записан как отдельная инструкция.

AST · строки 874–877

```
876 Вызывает atomic_store( p, r )
```

<a id="sym-1746155"></a>

## boost::atomic_exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 879 · function

```
shared_ptr<T> boost::atomic_exchange(shared_ptr<T> * p,shared_ptr<T> r)
```

AST · строки 879–888

```
881 Объявляет — boost::detail::spinlock & sp = boost::detail::spinlock_pool<2>::spinlock_for( p );
883 Вызывает sp.lock()
884 Вызывает p->swap( r )
885 Вызывает sp.unlock()
887 Возвращает r
```

<a id="sym-1746156"></a>

## boost::atomic_exchange_explicit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 890 · function

```
shared_ptr<T> boost::atomic_exchange_explicit(shared_ptr<T> * p,shared_ptr<T> r,M)
```

Возвращает результат atomic_exchange с аргументами  p, r . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 890–893

```
892 Возвращает atomic_exchange( p, r )
```

<a id="sym-1746157"></a>

## boost::atomic_compare_exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 895 · function

```
bool boost::atomic_compare_exchange(shared_ptr<T> * p,shared_ptr<T> * v,shared_ptr<T> w)
```

AST · строки 895–918

```
897 Объявляет — boost::detail::spinlock & sp = boost::detail::spinlock_pool<2>::spinlock_for( p );
899 Вызывает sp.lock()
901 Если ( p->_internal_equiv( *v ) )
903   Вызывает p->swap( w )
905   Вызывает sp.unlock()
907   Возвращает true
909 Иначе
911   Объявляет — shared_ptr<T> tmp( *p );
913   Вызывает sp.unlock()
915   Вызывает tmp.swap( *v )
916   Возвращает false
```

<a id="sym-1746158"></a>

## boost::atomic_compare_exchange_explicit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 920 · function

```
bool boost::atomic_compare_exchange_explicit(shared_ptr<T> * p,shared_ptr<T> * v,shared_ptr<T> w,M,M)
```

Возвращает результат atomic_compare_exchange с аргументами  p, v, w . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 920–923

```
922 Возвращает atomic_compare_exchange( p, v, w )
```

<a id="sym-1746159"></a>

## boost::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 931 · function

```
std::size_t boost::hash_value(boost::shared_ptr<T> const & p)
```

AST · строки 931–934

```
933 Возвращает boost::hash< typename boost::shared_ptr<T>::element_type* >()( p.get() )
```

<a id="sym-1746160"></a>

## std::hash::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 945 · function

```
std::size_t std::hash::operator ()(::boost::shared_ptr<T> const & p) const
```

AST · строки 945–948

```
947 Возвращает std::hash< typename ::boost::shared_ptr<T>::element_type* >()( p.get() )
```

<a id="sym-1746161"></a>

## boost::detail::basic_get_local_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 961 · function

```
D * boost::detail::basic_get_local_deleter(D *,shared_ptr<T> const & p)
```

AST · строки 961–964

```
963 Возвращает static_cast<D *>( p._internal_get_local_deleter( BOOST_SP_TYPEID_(local_sp_deleter<D>) ) )
```

<a id="sym-1746162"></a>

## boost::detail::basic_get_local_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 966 · function

```
D const * boost::detail::basic_get_local_deleter(D const *,shared_ptr<T> const & p)
```

AST · строки 966–969

```
968 Возвращает static_cast<D *>( p._internal_get_local_deleter( BOOST_SP_TYPEID_(local_sp_deleter<D>) ) )
```

<a id="sym-1746163"></a>

## boost::shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 975 · prototype

```
boost::shared_ptr(weak_ptr<T>)
```

Реализация для этой записи пока не установлена.

<a id="sym-1746164"></a>

## boost::shared_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/shared_ptr.hpp, строка 976 · prototype

```
boost::shared_ptr(std::unique_ptr<T,D>)
```

Реализация для этой записи пока не установлена.

<a id="sym-1746165"></a>

## boost::weak_ptr::weak_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/weak_ptr.hpp, строка 35 · function

```
boost::weak_ptr::weak_ptr()
```

AST · строки 35–37

```
35 Инициализирует — : px(0), pn()
36 Пустое тело функции.
```

<a id="sym-1746166"></a>

## boost::weak_ptr::weak_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/weak_ptr.hpp, строка 42 · function

```
boost::weak_ptr::weak_ptr(weak_ptr const & r)
```

AST · строки 42–44

```
42 Инициализирует — : px( r.px ), pn( r.pn )
43 Пустое тело функции.
```

<a id="sym-1746167"></a>

## boost::weak_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/weak_ptr.hpp, строка 46 · function

```
weak_ptr & boost::weak_ptr::operator =(weak_ptr const & r)
```

Границы Ctags · строки 46–51

```
48 Записывает в px значение r.px
49 Записывает в pn значение r.pn
50 Возвращает *this
```

<a id="sym-1746168"></a>

## boost::weak_ptr::weak_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/weak_ptr.hpp, строка 71 · function

```
boost::weak_ptr::weak_ptr(weak_ptr<Y> const & r,typename boost::detail::sp_enable_if_convertible<Y,T>::type=boost::detail::sp_empty ())
```

AST · строки 71–75

```
72 Инициализирует — : px(r.lock().get()), pn(r.pn)
74 Вызывает boost::detail::sp_assert_convertible< Y, T >()
```

<a id="sym-1746169"></a>

## boost::weak_ptr::weak_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/weak_ptr.hpp, строка 78 · function

```
boost::weak_ptr::weak_ptr(weak_ptr<Y> && r,typename boost::detail::sp_enable_if_convertible<Y,T>::type=boost::detail::sp_empty ())
```

AST · строки 78–83

```
79 Инициализирует — : px( r.lock().get() ), pn( static_cast< boost::detail::weak_count && >( r.pn ) )
81 Вызывает boost::detail::sp_assert_convertible< Y, T >()
82 Записывает в r.px значение 0
```

<a id="sym-1746170"></a>

## boost::weak_ptr::weak_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/weak_ptr.hpp, строка 86 · function

```
boost::weak_ptr::weak_ptr(weak_ptr && r)
```

AST · строки 86–90

```
87 Инициализирует — : px( r.px ), pn( static_cast< boost::detail::weak_count && >( r.pn ) )
89 Записывает в r.px значение 0
```

<a id="sym-1746171"></a>

## boost::weak_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/weak_ptr.hpp, строка 93 · function

```
weak_ptr & boost::weak_ptr::operator =(weak_ptr && r)
```

Границы Ctags · строки 93–97

```
95 Вызывает this_type( static_cast< weak_ptr && >( r ) ).swap( *this )
96 Возвращает *this
```

<a id="sym-1746172"></a>

## boost::weak_ptr::weak_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/weak_ptr.hpp, строка 101 · function

```
boost::weak_ptr::weak_ptr(shared_ptr<Y> const & r,typename boost::detail::sp_enable_if_convertible<Y,T>::type=boost::detail::sp_empty ())
```

AST · строки 101–105

```
102 Инициализирует — : px( r.px ), pn( r.pn )
104 Вызывает boost::detail::sp_assert_convertible< Y, T >()
```

<a id="sym-1746173"></a>

## boost::weak_ptr::weak_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/weak_ptr.hpp, строка 108 · function

```
boost::weak_ptr::weak_ptr(shared_ptr<Y> const & r,element_type * p)
```

AST · строки 108–110

```
108 Инициализирует — : px( p ), pn( r.pn )
109 Пустое тело функции.
```

<a id="sym-1746174"></a>

## boost::weak_ptr::weak_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/weak_ptr.hpp, строка 112 · function

```
boost::weak_ptr::weak_ptr(weak_ptr<Y> const & r,element_type * p)
```

AST · строки 112–114

```
112 Инициализирует — : px( p ), pn( r.pn )
113 Пустое тело функции.
```

<a id="sym-1746175"></a>

## boost::weak_ptr::weak_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/weak_ptr.hpp, строка 116 · function

```
boost::weak_ptr::weak_ptr(weak_ptr<Y> && r,element_type * p)
```

AST · строки 116–118

```
116 Инициализирует — : px( p ), pn( std::move( r.pn ) )
117 Пустое тело функции.
```

<a id="sym-1746176"></a>

## boost::weak_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/weak_ptr.hpp, строка 121 · function

```
weak_ptr & boost::weak_ptr::operator =(weak_ptr<Y> const & r)
```

Границы Ctags · строки 121–129

```
123 Вызывает boost::detail::sp_assert_convertible< Y, T >()
125 Записывает в px значение r.lock().get()
126 Записывает в pn значение r.pn
128 Возвращает *this
```

<a id="sym-1746177"></a>

## boost::weak_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/weak_ptr.hpp, строка 132 · function

```
weak_ptr & boost::weak_ptr::operator =(weak_ptr<Y> && r)
```

Границы Ctags · строки 132–136

```
134 Вызывает this_type( static_cast< weak_ptr<Y> && >( r ) ).swap( *this )
135 Возвращает *this
```

<a id="sym-1746178"></a>

## boost::weak_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/weak_ptr.hpp, строка 139 · function

```
weak_ptr & boost::weak_ptr::operator =(shared_ptr<Y> const & r)
```

Границы Ctags · строки 139–147

```
141 Вызывает boost::detail::sp_assert_convertible< Y, T >()
143 Записывает в px значение r.px
144 Записывает в pn значение r.pn
146 Возвращает *this
```

<a id="sym-1746179"></a>

## boost::weak_ptr::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/weak_ptr.hpp, строка 149 · function

```
shared_ptr<T> boost::weak_ptr::lock() const
```

AST · строки 149–152

```
151 Возвращает shared_ptr<T>( *this, boost::detail::sp_nothrow_tag() )
```

<a id="sym-1746180"></a>

## boost::weak_ptr::use_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/weak_ptr.hpp, строка 154 · function

```
long boost::weak_ptr::use_count() const
```

Возвращает результат pn.use_count без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–157

```
156 Возвращает pn.use_count()
```

<a id="sym-1746181"></a>

## boost::weak_ptr::expired

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/weak_ptr.hpp, строка 159 · function

```
bool boost::weak_ptr::expired() const
```

AST · строки 159–162

```
161 Возвращает pn.use_count() == 0
```

<a id="sym-1746182"></a>

## boost::weak_ptr::_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/weak_ptr.hpp, строка 164 · function

```
bool boost::weak_ptr::_empty() const
```

Возвращает результат pn.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–167

```
166 Возвращает pn.empty()
```

<a id="sym-1746183"></a>

## boost::weak_ptr::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/weak_ptr.hpp, строка 169 · function

```
bool boost::weak_ptr::empty() const
```

Возвращает результат pn.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–172

```
171 Возвращает pn.empty()
```

<a id="sym-1746184"></a>

## boost::weak_ptr::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/weak_ptr.hpp, строка 174 · function

```
void boost::weak_ptr::reset()
```

AST · строки 174–177

```
176 Вызывает this_type().swap(*this)
```

<a id="sym-1746185"></a>

## boost::weak_ptr::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/weak_ptr.hpp, строка 179 · function

```
void boost::weak_ptr::swap(this_type & other)
```

AST · строки 179–183

```
181 Вызывает std::swap(px, other.px)
182 Вызывает pn.swap(other.pn)
```

<a id="sym-1746186"></a>

## boost::weak_ptr::owner_before

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/weak_ptr.hpp, строка 185 · function

```
bool boost::weak_ptr::owner_before(weak_ptr<Y> const & rhs) const
```

Результат определяет оператор < для левого операнда pn и правого операнда rhs.pn.

AST · строки 185–188

```
187 Возвращает pn < rhs.pn
```

<a id="sym-1746187"></a>

## boost::weak_ptr::owner_before

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/weak_ptr.hpp, строка 190 · function

```
bool boost::weak_ptr::owner_before(shared_ptr<Y> const & rhs) const
```

Результат определяет оператор < для левого операнда pn и правого операнда rhs.pn.

AST · строки 190–193

```
192 Возвращает pn < rhs.pn
```

<a id="sym-1746188"></a>

## boost::weak_ptr::owner_equals

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/weak_ptr.hpp, строка 195 · function

```
bool boost::weak_ptr::owner_equals(weak_ptr<Y> const & rhs) const
```

Результат определяет оператор == для левого операнда pn и правого операнда rhs.pn.

AST · строки 195–198

```
197 Возвращает pn == rhs.pn
```

<a id="sym-1746189"></a>

## boost::weak_ptr::owner_equals

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/weak_ptr.hpp, строка 200 · function

```
bool boost::weak_ptr::owner_equals(shared_ptr<Y> const & rhs) const
```

Результат определяет оператор == для левого операнда pn и правого операнда rhs.pn.

AST · строки 200–203

```
202 Возвращает pn == rhs.pn
```

<a id="sym-1746190"></a>

## boost::weak_ptr::owner_hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/weak_ptr.hpp, строка 205 · function

```
std::size_t boost::weak_ptr::owner_hash_value() const
```

Возвращает результат pn.hash_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–208

```
207 Возвращает pn.hash_value()
```

<a id="sym-1746191"></a>

## boost::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/weak_ptr.hpp, строка 220 · function

```
bool boost::operator <(weak_ptr<T> const & a,weak_ptr<U> const & b)
```

Возвращает результат a.owner_before с аргументами  b . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 220–223

```
222 Возвращает a.owner_before( b )
```

<a id="sym-1746192"></a>

## boost::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/weak_ptr.hpp, строка 225 · function

```
void boost::swap(weak_ptr<T> & a,weak_ptr<T> & b)
```

Передаёт управление a.swap с аргументами b. Сам вызов записан как отдельная инструкция.

AST · строки 225–228

```
227 Вызывает a.swap(b)
```

<a id="sym-1746193"></a>

## boost::weak_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/weak_ptr.hpp, строка 232 · prototype

```
boost::weak_ptr(shared_ptr<T>)
```

Реализация для этой записи пока не установлена.

<a id="sym-1746194"></a>

## boost::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/weak_ptr.hpp, строка 238 · function

```
std::size_t boost::hash_value(boost::weak_ptr<T> const & p)
```

Возвращает результат p.owner_hash_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–241

```
240 Возвращает p.owner_hash_value()
```

<a id="sym-1746195"></a>

## std::hash::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/weak_ptr.hpp, строка 252 · function

```
std::size_t std::hash::operator ()(::boost::weak_ptr<T> const & p) const
```

Возвращает результат p.owner_hash_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–255

```
254 Возвращает p.owner_hash_value()
```

<a id="sym-1746196"></a>

## std::equal_to::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/smart_ptr/weak_ptr.hpp, строка 260 · function

```
bool std::equal_to::operator ()(::boost::weak_ptr<T> const & a,::boost::weak_ptr<T> const & b) const
```

Возвращает результат a.owner_equals с аргументами  b . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–263

```
262 Возвращает a.owner_equals( b )
```

<a id="sym-1746197"></a>

## boost::sort::blk_detail::backbone::backbone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/blk_detail/backbone.hpp, строка 99 · prototype

```
boost::sort::blk_detail::backbone::backbone(Iter_t first,Iter_t last,Compare comp)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746203)

Комментарий исходника

```

------------------------------------------------------------------------
F U N C T I O N S
------------------------------------------------------------------------
```

<a id="sym-1746198"></a>

## boost::sort::blk_detail::backbone::get_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/blk_detail/backbone.hpp, строка 107 · function

```
block_t boost::sort::blk_detail::backbone::get_block(size_t pos) const
```

AST · строки 107–110

```
109 Возвращает block_t (global_range.first + (pos * Block_size))
```

<a id="sym-1746199"></a>

## boost::sort::blk_detail::backbone::get_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/blk_detail/backbone.hpp, строка 117 · function

```
range_it boost::sort::blk_detail::backbone::get_range(size_t pos) const
```

AST · строки 117–123

```
119 Объявляет — Iter_t it1 = global_range.first + (pos * Block_size);
120 Объявляет — Iter_t it2 = (pos == (nblock - 1)) ? global_range.last : it1 + Block_size;
122 Возвращает range_it (it1, it2)
```

<a id="sym-1746200"></a>

## boost::sort::blk_detail::backbone::get_range_buf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/blk_detail/backbone.hpp, строка 128 · function

```
range_buf boost::sort::blk_detail::backbone::get_range_buf() const
```

AST · строки 128–131

```
130 Возвращает range_buf (buf, buf + Block_size)
```

<a id="sym-1746201"></a>

## boost::sort::blk_detail::backbone::exec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/blk_detail/backbone.hpp, строка 143 · function

```
void boost::sort::blk_detail::backbone::exec(value_t * ptr_buf,atomic_t & counter)
```

AST · строки 143–147

```
145 Записывает в buf значение ptr_buf
146 Вызывает exec (counter)
```

<a id="sym-1746202"></a>

## boost::sort::blk_detail::backbone::exec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/blk_detail/backbone.hpp, строка 149 · prototype

```
void boost::sort::blk_detail::backbone::exec(atomic_t & counter)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746204)

<a id="sym-1746203"></a>

## boost::sort::blk_detail::backbone::backbone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/blk_detail/backbone.hpp, строка 179 · function

```
boost::sort::blk_detail::backbone::backbone(Iter_t first,Iter_t last,Compare comp)
```

AST · строки 179–195

```
180 Инициализирует — : global_range (first, last), cmp (comp), error (false)
182 Вызывает assert ((last - first) >= 0)
183 Если (first == last)
183   Завершает вызов без значения
185 Записывает в nelem значение size_t (last - first)
186 Записывает в nblock значение (nelem + Block_size - 1) / Block_size
187 Записывает в ntail значение (nelem % Block_size)
188 Вызывает index.reserve (nblock + 1)
190 Цикл — for (size_t i = 0; i < nblock; ++i)
190   Вызывает index.emplace_back (block_pos (i))
192 Записывает в range_tail.first значение (ntail == 0) ? last : (first + ((nblock - 1) * Block_size))
194 Записывает в range_tail.last значение last
```

<a id="sym-1746204"></a>

## boost::sort::blk_detail::backbone::exec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/blk_detail/backbone.hpp, строка 204 · function

```
void boost::sort::blk_detail::backbone::exec(atomic_t & counter)
```

AST · строки 204–212

```
206 Объявляет — function_t func_exec;
207 Цикл с условием — while (bscu::atomic_read (counter) != 0)
209   Если (works.pop_move_back (func_exec))
209     Вызывает func_exec ( )
210   Иначе
210     Вызывает std::this_thread::yield ( )
```

<a id="sym-1746205"></a>

## boost::sort::blk_detail::block_pos::block_pos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/blk_detail/block.hpp, строка 47 · function

```
boost::sort::blk_detail::block_pos::block_pos(void)
```

AST · строки 47–47

```
47 Инициализирует — : num (0)
47 Пустое тело функции.
```

<a id="sym-1746206"></a>

## boost::sort::blk_detail::block_pos::block_pos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/blk_detail/block.hpp, строка 55 · function

```
boost::sort::blk_detail::block_pos::block_pos(size_t position,bool side=false)
```

AST · строки 55–58

```
57 Записывает в num значение (position << 1) + ((side) ? 1 : 0)
```

<a id="sym-1746207"></a>

## boost::sort::blk_detail::block_pos::pos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/blk_detail/block.hpp, строка 65 · function

```
size_t boost::sort::blk_detail::block_pos::pos(void) const
```

AST · строки 65–65

```
65 Возвращает (num >> 1)
```

<a id="sym-1746208"></a>

## boost::sort::blk_detail::block_pos::set_pos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/blk_detail/block.hpp, строка 72 · function

```
void boost::sort::blk_detail::block_pos::set_pos(size_t position)
```

AST · строки 72–72

```
72 Записывает в num значение (position << 1) + (num & 1)
```

<a id="sym-1746209"></a>

## boost::sort::blk_detail::block_pos::side

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/blk_detail/block.hpp, строка 79 · function

```
bool boost::sort::blk_detail::block_pos::side(void) const
```

AST · строки 79–79

```
79 Возвращает ((num & 1) != 0)
```

<a id="sym-1746210"></a>

## boost::sort::blk_detail::block_pos::set_side

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/blk_detail/block.hpp, строка 86 · function

```
void boost::sort::blk_detail::block_pos::set_side(bool sd)
```

AST · строки 86–86

```
86 Записывает в num значение (num & ~1) + ((sd) ? 1 : 0)
```

<a id="sym-1746211"></a>

## boost::sort::blk_detail::block::block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/blk_detail/block.hpp, строка 108 · function

```
boost::sort::blk_detail::block::block(Iter_t it)
```

AST · строки 108–108

```
108 Инициализирует — : first (it)
108 Пустое тело функции.
```

<a id="sym-1746212"></a>

## boost::sort::blk_detail::block::get_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/blk_detail/block.hpp, строка 115 · function

```
range<Iter_t> boost::sort::blk_detail::block::get_range(void)
```

AST · строки 115–118

```
117 Возвращает range_it (first, first + Block_size)
```

<a id="sym-1746213"></a>

## boost::sort::blk_detail::compare_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/blk_detail/block.hpp, строка 131 · function

```
bool boost::sort::blk_detail::compare_block(block<Block_size,Iter_t> block1,block<Block_size,Iter_t> block2,Compare cmp=Compare ())
```

AST · строки 131–136

```
135 Возвращает cmp (*block1.first, *block2.first)
```

<a id="sym-1746214"></a>

## boost::sort::blk_detail::compare_block_pos::compare_block_pos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/blk_detail/block.hpp, строка 157 · function

```
boost::sort::blk_detail::compare_block_pos::compare_block_pos(Iter_t g_first,Compare cmp)
```

AST · строки 157–158

```
158 Инициализирует — : global_first (g_first), comp (cmp)
158 Пустое тело функции.
```

<a id="sym-1746215"></a>

## boost::sort::blk_detail::compare_block_pos::operator ( ) 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/blk_detail/block.hpp, строка 167 · function

```
bool boost::sort::blk_detail::compare_block_pos::operator ( ) (block_pos block_pos1,block_pos block_pos2) const
```

Границы Ctags · строки 167–171

```
169 Возвращает comp (*(global_first + (block_pos1.pos ( ) * Block_size)), *(global_first + (block_pos2.pos ( ) * Block_size)))
```

<a id="sym-1746216"></a>

## boost::sort::blk_detail::merge_blocks::merge_blocks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/blk_detail/merge_blocks.hpp, строка 71 · prototype

```
boost::sort::blk_detail::merge_blocks::merge_blocks(backbone_t & bkb,size_t pos_index1,size_t pos_index2,size_t pos_index3)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746225)

Комментарий исходника

```

------------------------------------------------------------------------
F U N C T I O N S
------------------------------------------------------------------------
```

<a id="sym-1746217"></a>

## boost::sort::blk_detail::merge_blocks::tail_process

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/blk_detail/merge_blocks.hpp, строка 74 · prototype

```
void boost::sort::blk_detail::merge_blocks::tail_process(std::vector<block_pos> & vblkpos1,std::vector<block_pos> & vblkpos2)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746226)

<a id="sym-1746218"></a>

## boost::sort::blk_detail::merge_blocks::cut_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/blk_detail/merge_blocks.hpp, строка 77 · prototype

```
void boost::sort::blk_detail::merge_blocks::cut_range(range_pos rng)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746227)

<a id="sym-1746219"></a>

## boost::sort::blk_detail::merge_blocks::merge_range_pos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/blk_detail/merge_blocks.hpp, строка 79 · prototype

```
void boost::sort::blk_detail::merge_blocks::merge_range_pos(range_pos rng)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746228)

<a id="sym-1746220"></a>

## boost::sort::blk_detail::merge_blocks::extract_ranges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/blk_detail/merge_blocks.hpp, строка 81 · prototype

```
void boost::sort::blk_detail::merge_blocks::extract_ranges(range_pos range_input)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746229)

<a id="sym-1746221"></a>

## boost::sort::blk_detail::merge_blocks::function_merge_range_pos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/blk_detail/merge_blocks.hpp, строка 96 · function

```
void boost::sort::blk_detail::merge_blocks::function_merge_range_pos(const range_pos & rng_input,atomic_t & counter,bool & error)
```

AST · строки 96–116

```
99 Вызывает bscu::atomic_add(counter, 1)
100 Объявляет — function_t f1 = [this, rng_input, &counter, &error]( ) -> void { if (not error) { try { this->merge_range_pos (rng_input); } catch (std::bad_alloc &) { error = true; } } bscu::atomic_sub (counter, 1); };
115 Вызывает bk.works.emplace_back(f1)
```

<a id="sym-1746222"></a>

## boost::sort::blk_detail::merge_blocks::function_merge_range_pos::__anon74fdbc500102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/blk_detail/merge_blocks.hpp, строка 101 · function

```
void boost::sort::blk_detail::merge_blocks::function_merge_range_pos::__anon74fdbc500102( )
```

Лямбда AST · строки 101–114

```
100 Захват лямбды — [this, rng_input, &counter, &error]
102 Если (not error)
104   Защищённый блок — try
106     Вызывает this->merge_range_pos (rng_input)
108     Обработчик исключения — catch (std::bad_alloc &)
110       Записывает в error значение true
113 Вызывает bscu::atomic_sub (counter, 1)
```

<a id="sym-1746223"></a>

## boost::sort::blk_detail::merge_blocks::function_cut_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/blk_detail/merge_blocks.hpp, строка 131 · function

```
void boost::sort::blk_detail::merge_blocks::function_cut_range(const range_pos & rng_input,atomic_t & counter,bool & error)
```

AST · строки 131–151

```
134 Вызывает bscu::atomic_add(counter, 1)
135 Объявляет — function_t f1 = [this, rng_input, &counter, &error]( ) -> void { if (not error) { try { this->cut_range (rng_input); } catch (std::bad_alloc &) { error = true; } } bscu::atomic_sub (counter, 1); };
150 Вызывает bk.works.emplace_back(f1)
```

<a id="sym-1746224"></a>

## boost::sort::blk_detail::merge_blocks::function_cut_range::__anon74fdbc500202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/blk_detail/merge_blocks.hpp, строка 136 · function

```
void boost::sort::blk_detail::merge_blocks::function_cut_range::__anon74fdbc500202( )
```

Лямбда AST · строки 136–149

```
135 Захват лямбды — [this, rng_input, &counter, &error]
137 Если (not error)
139   Защищённый блок — try
141     Вызывает this->cut_range (rng_input)
143     Обработчик исключения — catch (std::bad_alloc &)
145       Записывает в error значение true
148 Вызывает bscu::atomic_sub (counter, 1)
```

<a id="sym-1746225"></a>

## boost::sort::blk_detail::merge_blocks::merge_blocks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/blk_detail/merge_blocks.hpp, строка 181 · function

```
boost::sort::blk_detail::merge_blocks::merge_blocks(backbone_t & bkb,size_t pos_index1,size_t pos_index2,size_t pos_index3)
```

AST · строки 181–222

```
182 Инициализирует — : bk(bkb)
184 Объявляет — size_t nblock1 = pos_index2 - pos_index1;
185 Объявляет — size_t nblock2 = pos_index3 - pos_index2;
186 Если (nblock1 == 0 or nblock2 == 0)
186   Завершает вызов без значения
191 Объявляет — std::vector<block_pos> vpos1, vpos2;
192 Вызывает vpos1.reserve(nblock1 + 1)
193 Вызывает vpos2.reserve(nblock2 + 1)
195 Цикл — for (size_t i = pos_index1; i < pos_index2; ++i)
197   Вызывает vpos1.emplace_back(bk.index[i].pos(), true)
200 Цикл — for (size_t i = pos_index2; i < pos_index3; ++i)
202   Вызывает vpos2.emplace_back(bk.index[i].pos(), false)
207 Если (vpos2.back().pos() == (bk.nblock - 1) and bk.range_tail.first != bk.range_tail.last)
210   Вызывает tail_process(vpos1, vpos2)
211   Записывает в nblock1 значение vpos1.size()
212   Записывает в nblock2 значение vpos2.size()
215 Объявляет — compare_block_pos_t cmp_blk(bk.global_range.first, bk.cmp);
216 Если (bk.error)
216   Завершает вызов без значения
217 Вызывает bscu::merge(vpos1.begin(), vpos1.end(), vpos2.begin(), vpos2.end(), bk.index.begin() + pos_index1, cmp_blk)
219 Если (bk.error)
219   Завершает вызов без значения
221 Вызывает extract_ranges(range_pos(pos_index1, pos_index1 + nblock1 + nblock2))
```

<a id="sym-1746226"></a>

## boost::sort::blk_detail::merge_blocks::tail_process

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/blk_detail/merge_blocks.hpp, строка 236 · function

```
void boost::sort::blk_detail::merge_blocks::tail_process(std::vector<block_pos> & vblkpos1,std::vector<block_pos> & vblkpos2)
```

AST · строки 236–262

```
239 Если (vblkpos1.size() == 0 or vblkpos2.size() == 0)
239   Завершает вызов без значения
241 Вызывает vblkpos2.pop_back()
243 Объявляет — size_t posback1 = vblkpos1.back().pos();
244 Объявляет — range_it range_back1 = bk.get_range(posback1);
246 Если (bsc::is_mergeable(range_back1, bk.range_tail, bk.cmp))
248   Вызывает bsc::merge_uncontiguous(range_back1, bk.range_tail, bk.get_range_buf(), bk.cmp)
250   Если (vblkpos1.size() > 1)
252     Объявляет — size_t pos_aux = vblkpos1[vblkpos1.size() - 2].pos();
253     Объявляет — range_it range_aux = bk.get_range(pos_aux);
255     Если (bsc::is_mergeable(range_aux, range_back1, bk.cmp))
257       Вызывает vblkpos2.emplace_back(posback1, false)
258       Вызывает vblkpos1.pop_back()
```

<a id="sym-1746227"></a>

## boost::sort::blk_detail::merge_blocks::cut_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/blk_detail/merge_blocks.hpp, строка 275 · function

```
void boost::sort::blk_detail::merge_blocks::cut_range(range_pos rng_input)
```

AST · строки 275–313

```
277 Если (rng_input.size() < Group_size)
279   Вызывает merge_range_pos(rng_input)
280   Завершает вызов без значения
283 Объявляет — atomic_t counter(0);
284 Объявляет — size_t npart = (rng_input.size() + Group_size - 1) / Group_size;
285 Объявляет — size_t size_part = rng_input.size() / npart;
287 Объявляет — size_t pos_ini = rng_input.first;
288 Объявляет — size_t pos_last = rng_input.last;
290 Цикл с условием — while (pos_ini < pos_last)
292   Объявляет — size_t pos = pos_ini + size_part;
293   Цикл с условием — while (pos < pos_last and bk.index[pos - 1].side() == bk.index[pos].side())
296     Операция — ++pos
298   Если (pos < pos_last)
300     Вызывает merge_uncontiguous(bk.get_range(bk.index[pos - 1].pos()), bk.get_range(bk.index[pos].pos()), bk.get_range_buf(), bk.cmp)
304   Иначе
304     Записывает в pos значение pos_last
305   Если ((pos - pos_ini) > 1)
307     Объявляет — range_pos rng_aux(pos_ini, pos);
308     Вызывает function_merge_range_pos(rng_aux, counter, bk.error)
310   Записывает в pos_ini значение pos
312 Вызывает bk.exec(counter)
```

<a id="sym-1746228"></a>

## boost::sort::blk_detail::merge_blocks::merge_range_pos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/blk_detail/merge_blocks.hpp, строка 325 · function

```
void boost::sort::blk_detail::merge_blocks::merge_range_pos(range_pos rng_input)
```

AST · строки 325–342

```
327 Если (rng_input.size() < 2)
327   Завершает вызов без значения
328 Объявляет — range_buf rbuf = bk.get_range_buf();
330 Объявляет — range_it rng_prev = bk.get_range(bk.index[rng_input.first].pos());
331 Вызывает move_forward(rbuf, rng_prev)
332 Объявляет — range_it rng_posx(rng_prev);
334 Цикл — for (size_t posx = rng_input.first + 1; posx != rng_input.last; ++posx)
336   Записывает в rng_posx значение bk.get_range(bk.index[posx].pos())
337   Вызывает bsc::merge_flow(rng_prev, rbuf, rng_posx, bk.cmp)
338   Записывает в rng_prev значение rng_posx
341 Вызывает move_forward(rng_posx, rbuf)
```

<a id="sym-1746229"></a>

## boost::sort::blk_detail::merge_blocks::extract_ranges

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/blk_detail/merge_blocks.hpp, строка 359 · function

```
void boost::sort::blk_detail::merge_blocks::extract_ranges(range_pos range_input)
```

AST · строки 359–420

```
361 Если (range_input.size() < 2)
361   Завершает вызов без значения
362 Объявляет — atomic_t counter(0);
365 Объявляет — size_t posx_ini = range_input.first;
366 Объявляет — block_pos bp_posx_ini = bk.index[posx_ini];
368 Объявляет — range_it rng_max = bk.get_range(bp_posx_ini.pos());
369 Объявляет — bool side_max = bp_posx_ini.side();
371 Объявляет — block_pos bp_posx;
372 Объявляет — range_it rng_posx = rng_max;
373 Объявляет — bool side_posx = side_max;
375 Цикл — for (size_t posx = posx_ini + 1; posx <= range_input.last; ++posx)
377   Объявляет — bool final = (posx == range_input.last);
378   Объявляет — bool mergeable = false;
380   Если (not final)
382     Записывает в bp_posx значение bk.index[posx]
383     Записывает в rng_posx значение bk.get_range(bp_posx.pos())
384     Записывает в side_posx значение bp_posx.side()
385     Записывает в mergeable значение (side_max != side_posx and is_mergeable(rng_max, rng_posx, bk.cmp))
388   Если (bk.error)
388     Завершает вызов без значения
389   Если (final or not mergeable)
391     Объявляет — range_pos rp_final(posx_ini, posx);
392     Если (rp_final.size() > 1)
394       Если (rp_final.size() > Group_size)
396         Вызывает function_cut_range(rp_final, counter, bk.error)
398       Иначе
400         Вызывает function_merge_range_pos(rp_final, counter, bk.error)
403     Записывает в posx_ini значение posx
404     Если (not final)
406       Записывает в rng_max значение rng_posx
407       Записывает в side_max значение side_posx
410   Иначе
412     Если (bk.cmp(*(rng_max.back()), *(rng_posx.back())))
414       Записывает в rng_max значение rng_posx
415       Записывает в side_max значение side_posx
419 Вызывает bk.exec(counter)
```

<a id="sym-1746230"></a>

## boost::sort::blk_detail::move_blocks::move_blocks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/blk_detail/move_blocks.hpp, строка 65 · prototype

```
boost::sort::blk_detail::move_blocks::move_blocks(backbone_t & bkb)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746237)

Комментарий исходника

```
------------------------------------------------------------------------
F U N C T I O N S
------------------------------------------------------------------------
```

<a id="sym-1746231"></a>

## boost::sort::blk_detail::move_blocks::move_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/blk_detail/move_blocks.hpp, строка 67 · prototype

```
void boost::sort::blk_detail::move_blocks::move_sequence(const std::vector<size_t> & init_sequence)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746238)

<a id="sym-1746232"></a>

## boost::sort::blk_detail::move_blocks::move_long_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/blk_detail/move_blocks.hpp, строка 69 · prototype

```
void boost::sort::blk_detail::move_blocks::move_long_sequence(const std::vector<size_t> & init_sequence)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746239)

<a id="sym-1746233"></a>

## boost::sort::blk_detail::move_blocks::function_move_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/blk_detail/move_blocks.hpp, строка 83 · function

```
void boost::sort::blk_detail::move_blocks::function_move_sequence(std::vector<size_t> & sequence,atomic_t & counter,bool & error)
```

AST · строки 83–103

```
86 Вызывает bscu::atomic_add(counter, 1)
87 Объявляет — function_t f1 = [this, sequence, &counter, &error]( ) -> void { if (not error) { try { this->move_sequence (sequence); } catch (std::bad_alloc &) { error = true; } } bscu::atomic_sub (counter, 1); };
102 Вызывает bk.works.emplace_back(f1)
```

<a id="sym-1746234"></a>

## boost::sort::blk_detail::move_blocks::function_move_sequence::__anoncd4d19970102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/blk_detail/move_blocks.hpp, строка 88 · function

```
void boost::sort::blk_detail::move_blocks::function_move_sequence::__anoncd4d19970102( )
```

Лямбда AST · строки 88–101

```
87 Захват лямбды — [this, sequence, &counter, &error]
89 Если (not error)
91   Защищённый блок — try
93     Вызывает this->move_sequence (sequence)
95     Обработчик исключения — catch (std::bad_alloc &)
97       Записывает в error значение true
100 Вызывает bscu::atomic_sub (counter, 1)
```

<a id="sym-1746235"></a>

## boost::sort::blk_detail::move_blocks::function_move_long_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/blk_detail/move_blocks.hpp, строка 118 · function

```
void boost::sort::blk_detail::move_blocks::function_move_long_sequence(std::vector<size_t> & sequence,atomic_t & counter,bool & error)
```

AST · строки 118–138

```
121 Вызывает bscu::atomic_add(counter, 1)
122 Объявляет — function_t f1 = [this, sequence, &counter, &error]( ) -> void { if (not error) { try { this->move_long_sequence (sequence); } catch (std::bad_alloc &) { error = true; } } bscu::atomic_sub (counter, 1); };
137 Вызывает bk.works.emplace_back(f1)
```

<a id="sym-1746236"></a>

## boost::sort::blk_detail::move_blocks::function_move_long_sequence::__anoncd4d19970202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/blk_detail/move_blocks.hpp, строка 123 · function

```
void boost::sort::blk_detail::move_blocks::function_move_long_sequence::__anoncd4d19970202( )
```

Лямбда AST · строки 123–136

```
122 Захват лямбды — [this, sequence, &counter, &error]
124 Если (not error)
126   Защищённый блок — try
128     Вызывает this->move_long_sequence (sequence)
130     Обработчик исключения — catch (std::bad_alloc &)
132       Записывает в error значение true
135 Вызывает bscu::atomic_sub (counter, 1)
```

<a id="sym-1746237"></a>

## boost::sort::blk_detail::move_blocks::move_blocks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/blk_detail/move_blocks.hpp, строка 161 · function

```
boost::sort::blk_detail::move_blocks::move_blocks(backbone_t & bkb)
```

AST · строки 161–205

```
161 Инициализирует — : bk(bkb)
163 Объявляет — std::vector<std::vector<size_t> > vsequence;
164 Вызывает vsequence.reserve(bk.index.size() >> 1)
165 Объявляет — std::vector<size_t> sequence;
166 Объявляет — atomic_t counter(0);
168 Объявляет — size_t pos_index_ini = 0, pos_index_src = 0, pos_index_dest = 0;
169 Цикл с условием — while (pos_index_ini < bk.index.size())
171   Цикл с условием — while (pos_index_ini < bk.index.size() and bk.index[pos_index_ini].pos() == pos_index_ini)
174     Операция — ++pos_index_ini
177   Если (pos_index_ini == bk.index.size())
177     Выходит из ближайшего цикла или switch — break;
179   Вызывает sequence.clear()
180   Записывает в pos_index_src значение pos_index_dest = pos_index_ini
181   Вызывает sequence.push_back(pos_index_ini)
183   Цикл с условием — while (bk.index[pos_index_dest].pos() != pos_index_ini)
185     Записывает в pos_index_src значение bk.index[pos_index_dest].pos()
186     Вызывает sequence.push_back(pos_index_src)
188     Вызывает bk.index[pos_index_dest].set_pos(pos_index_dest)
189     Записывает в pos_index_dest значение pos_index_src
192   Вызывает bk.index[pos_index_dest].set_pos(pos_index_dest)
193   Вызывает vsequence.push_back(sequence)
195   Если (sequence.size() < Group_size)
197     Вызывает function_move_sequence(vsequence.back(), counter, bk.error)
199   Иначе
201     Вызывает function_move_long_sequence(vsequence.back(), counter, bk.error)
204 Вызывает bk.exec(counter)
```

<a id="sym-1746238"></a>

## boost::sort::blk_detail::move_blocks::move_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/blk_detail/move_blocks.hpp, строка 217 · function

```
void boost::sort::blk_detail::move_blocks::move_sequence(const std::vector<size_t> & init_sequence)
```

AST · строки 217–233

```
219 Объявляет — range_buf rbuf = bk.get_range_buf();
220 Объявляет — size_t pos_range2 = init_sequence[0];
222 Объявляет — range_it range2 = bk.get_range(pos_range2);
223 Вызывает move_forward(rbuf, range2)
225 Цикл — for (size_t i = 1; i < init_sequence.size(); ++i)
227   Записывает в pos_range2 значение init_sequence[i]
228   Объявляет — range_it range1(range2);
229   Записывает в range2 значение bk.get_range(pos_range2)
230   Вызывает move_forward(range1, range2)
232 Вызывает move_forward(range2, rbuf)
```

<a id="sym-1746239"></a>

## boost::sort::blk_detail::move_blocks::move_long_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/blk_detail/move_blocks.hpp, строка 247 · function

```
void boost::sort::blk_detail::move_blocks::move_long_sequence(const std::vector<size_t> & init_sequence)
```

AST · строки 247–276

```
249 Если (init_sequence.size() < Group_size)
249   Возвращает move_sequence(init_sequence)
251 Объявляет — size_t npart = (init_sequence.size() + Group_size - 1) / Group_size;
252 Объявляет — size_t size_part = init_sequence.size() / npart;
253 Объявляет — atomic_t son_counter(0);
255 Объявляет — std::vector<size_t> sequence;
256 Вызывает sequence.reserve(size_part)
258 Объявляет — std::vector<size_t> index_seq;
259 Вызывает index_seq.reserve(npart)
261 Объявляет — auto it_pos = init_sequence.begin();
262 Цикл — for (size_t i = 0; i < (npart - 1); ++i, it_pos += size_part)
264   Вызывает sequence.assign(it_pos, it_pos + size_part)
265   Вызывает index_seq.emplace_back(*(it_pos + size_part - 1))
266   Вызывает function_move_sequence(sequence, son_counter, bk.error)
269 Вызывает sequence.assign(it_pos, init_sequence.end())
270 Вызывает index_seq.emplace_back(init_sequence.back())
271 Вызывает function_move_sequence(sequence, son_counter, bk.error)
273 Вызывает bk.exec(son_counter)
274 Если (bk.error)
274   Завершает вызов без значения
275 Вызывает move_long_sequence(index_seq)
```

<a id="sym-1746240"></a>

## boost::sort::blk_detail::parallel_sort::parallel_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/blk_detail/parallel_sort.hpp, строка 71 · prototype

```
boost::sort::blk_detail::parallel_sort::parallel_sort(backbone_t & bkbn,Iter_t first,Iter_t last)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746244)

Комментарий исходника

```
------------------------------------------------------------------------
F U N C T I O N S
------------------------------------------------------------------------
```

<a id="sym-1746241"></a>

## boost::sort::blk_detail::parallel_sort::divide_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/blk_detail/parallel_sort.hpp, строка 73 · prototype

```
void boost::sort::blk_detail::parallel_sort::divide_sort(Iter_t first,Iter_t last,uint32_t level)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746245)

<a id="sym-1746242"></a>

## boost::sort::blk_detail::parallel_sort::function_divide_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/blk_detail/parallel_sort.hpp, строка 91 · function

```
void boost::sort::blk_detail::parallel_sort::function_divide_sort(Iter_t first,Iter_t last,uint32_t level,atomic_t & counter,bool & error)
```

AST · строки 91–111

```
94 Вызывает bscu::atomic_add(counter, 1)
95 Объявляет — function_t f1 = [this, first, last, level, &counter, &error]( ) { if (not error) { try { this->divide_sort (first, last, level); } catch (std::bad_alloc &) { error = true; } } bscu::atomic_sub (counter, 1); };
110 Вызывает bk.works.emplace_back(f1)
```

<a id="sym-1746243"></a>

## boost::sort::blk_detail::parallel_sort::function_divide_sort::__anon23b4e7570102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/blk_detail/parallel_sort.hpp, строка 96 · function

```
boost::sort::blk_detail::parallel_sort::function_divide_sort::__anon23b4e7570102( )
```

Лямбда AST · строки 96–109

```
95 Захват лямбды — [this, first, last, level, &counter, &error]
97 Если (not error)
99   Защищённый блок — try
101     Вызывает this->divide_sort (first, last, level)
103     Обработчик исключения — catch (std::bad_alloc &)
105       Записывает в error значение true
108 Вызывает bscu::atomic_sub (counter, 1)
```

<a id="sym-1746244"></a>

## boost::sort::blk_detail::parallel_sort::parallel_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/blk_detail/parallel_sort.hpp, строка 134 · function

```
boost::sort::blk_detail::parallel_sort::parallel_sort(backbone_t & bkbn,Iter_t first,Iter_t last)
```

AST · строки 134–178

```
135 Инициализирует — : bk(bkbn), counter(0)
137 Объявляет — using std::swap;
138 Вызывает assert((last - first) >= 0)
139 Объявляет — size_t nelem = size_t(last - first);
142 Объявляет — bool sorted = true;
143 Цикл — for (Iter_t it1 = first, it2 = first + 1; it2 != last and (sorted = not bk.cmp(*it2, *it1)); it1 = it2++)
144   Операция — ;
145 Если (sorted)
145   Завершает вызов без значения
148 Записывает в sorted значение true
149 Цикл — for (Iter_t it1 = first, it2 = first + 1; it2 != last and (sorted = not bk.cmp(*it1, *it2)); it1 = it2++)
150   Операция — ;
152 Если (sorted)
154   Объявляет — size_t nelem2 = nelem >> 1;
155   Объявляет — Iter_t it1 = first, it2 = last - 1;
156   Цикл — for (size_t i = 0; i < nelem2; ++i)
157     Вызывает swap(*(it1++), *(it2--))
158   Завершает вызов без значения
162 Объявляет — uint32_t nbits_size = (nbits64(sizeof(value_t))) >> 1;
163 Если (nbits_size > 5)
163   Записывает в nbits_size значение 5
164 Записывает в max_per_thread значение (size_t) 1 << (18 - nbits_size)
166 Объявляет — uint32_t level = ((nbits64(nelem / max_per_thread)) * 3) / 2;
169 Если (nelem < (max_per_thread))
171   Вызывает pdqsort(first, last, bk.cmp)
172   Завершает вызов без значения
174 Если (not bk.error)
174   Вызывает divide_sort(first, last, level)
177 Вызывает bk.exec(counter)
```

<a id="sym-1746245"></a>

## boost::sort::blk_detail::parallel_sort::divide_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/blk_detail/parallel_sort.hpp, строка 190 · function

```
void boost::sort::blk_detail::parallel_sort::divide_sort(Iter_t first,Iter_t last,uint32_t level)
```

AST · строки 190–231

```
192 Объявляет — using std::swap;
194 Объявляет — bool sorted = true;
195 Цикл — for (Iter_t it1 = first, it2 = first + 1; it2 != last and (sorted = not bk.cmp(*it2, *it1)); it1 = it2++)
196   Операция — ;
197 Если (sorted)
197   Завершает вызов без значения
200 Объявляет — size_t nelem = last - first;
201 Если (level == 0 or nelem < (max_per_thread))
203   Возвращает pdqsort(first, last, bk.cmp)
207 Вызывает pivot9(first, last, bk.cmp)
208 Объявляет — const value_t &val = const_cast<value_t &>(*first);
209 Объявляет — Iter_t c_first = first + 1, c_last = last - 1;
211 Цикл с условием — while (bk.cmp(*c_first, val))
211   Операция — ++c_first
212 Цикл с условием — while (bk.cmp(val, *c_last))
212   Операция — --c_last
214 Цикл с условием — while (c_first < c_last)
216   Вызывает swap(*(c_first++), *(c_last--))
217   Цикл с условием — while (bk.cmp(*c_first, val))
218     Операция — ++c_first
219   Цикл с условием — while (bk.cmp(val, *c_last))
220     Операция — --c_last
223 Вызывает swap(*first, *c_last)
226 Вызывает function_divide_sort(c_first, last, level - 1, counter, bk.error)
227 Если (bk.error)
227   Завершает вызов без значения
230 Вызывает function_divide_sort(first, c_last, level - 1, counter, bk.error)
```

<a id="sym-1746246"></a>

## boost::sort::blk_detail::block_indirect_sort::block_indirect_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/block_indirect_sort.hpp, строка 116 · prototype

```
boost::sort::blk_detail::block_indirect_sort::block_indirect_sort(Iter_t first,Iter_t last,Compare cmp,uint32_t nthr)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746254)

<a id="sym-1746247"></a>

## boost::sort::blk_detail::block_indirect_sort::block_indirect_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/block_indirect_sort.hpp, строка 118 · function

```
boost::sort::blk_detail::block_indirect_sort::block_indirect_sort(Iter_t first,Iter_t last)
```

AST · строки 118–120

```
118 Инициализирует — : block_indirect_sort(first, last, Compare(), std::thread::hardware_concurrency())
120 Пустое тело функции.
```

<a id="sym-1746248"></a>

## boost::sort::blk_detail::block_indirect_sort::block_indirect_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/block_indirect_sort.hpp, строка 123 · function

```
boost::sort::blk_detail::block_indirect_sort::block_indirect_sort(Iter_t first,Iter_t last,Compare cmp)
```

AST · строки 123–125

```
123 Инициализирует — : block_indirect_sort(first, last, cmp, std::thread::hardware_concurrency())
125 Пустое тело функции.
```

<a id="sym-1746249"></a>

## boost::sort::blk_detail::block_indirect_sort::block_indirect_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/block_indirect_sort.hpp, строка 128 · function

```
boost::sort::blk_detail::block_indirect_sort::block_indirect_sort(Iter_t first,Iter_t last,uint32_t nthread)
```

AST · строки 128–129

```
128 Инициализирует — : block_indirect_sort(first, last, Compare(), nthread)
129 Пустое тело функции.
```

<a id="sym-1746250"></a>

## boost::sort::blk_detail::block_indirect_sort::destroy_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/block_indirect_sort.hpp, строка 139 · function

```
void boost::sort::blk_detail::block_indirect_sort::destroy_all(void)
```

AST · строки 139–151

```
141 Если (ptr != nullptr)
143   Если (construct)
145     Вызывает destroy(rglobal_buf)
146     Записывает в construct значение false
148   Вызывает std::free (ptr)
149   Записывает в ptr значение nullptr
```

<a id="sym-1746251"></a>

## boost::sort::blk_detail::block_indirect_sort::~block_indirect_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/block_indirect_sort.hpp, строка 158 · function

```
boost::sort::blk_detail::block_indirect_sort::~block_indirect_sort(void)
```

Передаёт управление destroy_all без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 158–161

```
160 Вызывает destroy_all()
```

<a id="sym-1746252"></a>

## boost::sort::blk_detail::block_indirect_sort::split_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/block_indirect_sort.hpp, строка 163 · prototype

```
void boost::sort::blk_detail::block_indirect_sort::split_range(size_t pos_index1,size_t pos_index2,uint32_t level_thread)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746257)

<a id="sym-1746253"></a>

## boost::sort::blk_detail::block_indirect_sort::start_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/block_indirect_sort.hpp, строка 166 · prototype

```
void boost::sort::blk_detail::block_indirect_sort::start_function(void)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746260)

<a id="sym-1746254"></a>

## boost::sort::blk_detail::block_indirect_sort::block_indirect_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/block_indirect_sort.hpp, строка 192 · function

```
boost::sort::blk_detail::block_indirect_sort::block_indirect_sort(Iter_t first,Iter_t last,Compare cmp,uint32_t nthr)
```

AST · строки 192–293

```
193 Инициализирует — : bk(first, last, cmp), counter(0), ptr(nullptr), construct(false), nthread(nthr)
196 Защищённый блок — try
198   Вызывает assert((last - first) >= 0)
199   Объявляет — size_t nelem = size_t(last - first);
200   Если (nelem == 0)
200     Завершает вызов без значения
203   Объявляет — bool sorted = true;
204   Цикл — for (Iter_t it1 = first, it2 = first + 1; it2 != last and (sorted = not bk.cmp(*it2, *it1)); it1 = it2++)
205     Операция — ;
206   Если (sorted)
206     Завершает вызов без значения
209   Записывает в sorted значение true
210   Цикл — for (Iter_t it1 = first, it2 = first + 1; it2 != last and (sorted = not bk.cmp(*it1, *it2)); it1 = it2++)
211     Операция — ;
213   Если (sorted)
215     Объявляет — size_t nelem2 = nelem >> 1;
216     Объявляет — Iter_t it1 = first, it2 = last - 1;
217     Цикл — for (size_t i = 0; i < nelem2; ++i)
219       Объявляет — using std::swap;
220       Вызывает swap(*(it1++), *(it2--))
222     Завершает вызов без значения
226   Объявляет — size_t nthreadmax = nelem / (Block_size * Group_size) + 1;
227   Если (nthread > nthreadmax)
227     Записывает в nthread значение (uint32_t) nthreadmax
229   Объявляет — uint32_t nbits_size = (nbits64(sizeof(value_t)) >> 1);
230   Если (nbits_size > 5)
230     Записывает в nbits_size значение 5
231   Объявляет — size_t max_per_thread = (size_t) 1 << (18 - nbits_size);
233   Если (nelem < (max_per_thread) or nthread < 2)
236     Вызывает pdqsort(first, last, bk.cmp)
237     Завершает вызов без значения
241   Записывает в ptr значение reinterpret_cast <value_t*> (std::malloc (Block_size * nthread * sizeof(value_t)))
243   Если (ptr == nullptr)
245     Записывает в bk.error значение true
246     Выбрасывает исключение — throw std::bad_alloc();
249   Записывает в rglobal_buf значение range_buf(ptr, ptr + (Block_size * nthread))
250   Вызывает initialize(rglobal_buf, *first)
251   Записывает в construct значение true
254   Объявляет — std::vector<value_t *> vbuf(nthread);
255   Цикл — for (uint32_t i = 0; i < nthread; ++i)
257     Записывает в vbuf[i] значение ptr + (i * Block_size)
261   Вызывает bscu::atomic_write(counter, 1)
262   Объявляет — function_t f1 = [&]( ) { start_function ( ); bscu::atomic_sub (counter, 1); };
267   Вызывает bk.works.emplace_back(f1)
272   Объявляет — std::vector<std::future<void> > vfuture(nthread);
278   Цикл — for (uint32_t i = 0; i < nthread; ++i)
280     Объявляет — auto f1 = [&vbuf,i, this]( ) { bk.exec (vbuf[i], this->counter);};
282     Записывает в vfuture[i] значение std::async(std::launch::async, f1)
284   Цикл — for (uint32_t i = 0; i < nthread; ++i)
285     Вызывает vfuture[i].get()
286   Если (bk.error)
286     Выбрасывает исключение — throw std::bad_alloc();
288   Обработчик исключения — catch (std::bad_alloc &)
290     Вызывает destroy_all()
291     Выбрасывает исключение — throw;
```

<a id="sym-1746255"></a>

## boost::sort::blk_detail::block_indirect_sort::block_indirect_sort::__anon6d90f50c0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/block_indirect_sort.hpp, строка 263 · function

```
boost::sort::blk_detail::block_indirect_sort::block_indirect_sort::__anon6d90f50c0102( )
```

Лямбда AST · строки 263–266

```
262 Захват лямбды — [&]
264 Вызывает start_function ( )
265 Вызывает bscu::atomic_sub (counter, 1)
```

<a id="sym-1746256"></a>

## boost::sort::blk_detail::block_indirect_sort::block_indirect_sort::__anon6d90f50c0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/block_indirect_sort.hpp, строка 281 · function

```
boost::sort::blk_detail::block_indirect_sort::block_indirect_sort::__anon6d90f50c0202( )
```

Лямбда AST · строки 281–281

```
280 Захват лямбды — [&vbuf,i, this]
281 Вызывает bk.exec (vbuf[i], this->counter)
```

<a id="sym-1746257"></a>

## boost::sort::blk_detail::block_indirect_sort::split_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/block_indirect_sort.hpp, строка 306 · function

```
void boost::sort::blk_detail::block_indirect_sort::split_range(size_t pos_index1,size_t pos_index2,uint32_t level_thread)
```

AST · строки 306–356

```
308 Объявляет — size_t nblock = pos_index2 - pos_index1;
313 Объявляет — Iter_t first = bk.get_block(pos_index1).first;
314 Объявляет — Iter_t last = bk.get_range(pos_index2 - 1).last;
316 Если (nblock < Group_size)
318   Вызывает pdqsort(first, last, bk.cmp)
319   Завершает вызов без значения
322 Объявляет — size_t pos_index_mid = pos_index1 + (nblock >> 1);
323 Объявляет — atomic_t son_counter(1);
329 Если (level_thread != 0)
331   Объявляет — auto f1 = [this, &son_counter, pos_index_mid, pos_index2, level_thread]( ) { split_range (pos_index_mid, pos_index2, level_thread - 1); bscu::atomic_sub (son_counter, 1); };
337   Вызывает bk.works.emplace_back(f1)
338   Если (bk.error)
338     Завершает вызов без значения
339   Вызывает split_range(pos_index1, pos_index_mid, level_thread - 1)
341 Иначе
343   Объявляет — Iter_t mid = first + ((nblock >> 1) * Block_size);
344   Объявляет — auto f1 = [this, &son_counter, mid, last]( ) { parallel_sort_t (this->bk, mid, last); bscu::atomic_sub (son_counter, 1); };
349   Вызывает bk.works.emplace_back(f1)
350   Если (bk.error)
350     Завершает вызов без значения
351   Вызывает parallel_sort_t(bk, first, mid)
353 Вызывает bk.exec(son_counter)
354 Если (bk.error)
354   Завершает вызов без значения
355 Вызывает merge_blocks_t(bk, pos_index1, pos_index_mid, pos_index2)
```

<a id="sym-1746258"></a>

## boost::sort::blk_detail::block_indirect_sort::split_range::__anon6d90f50c0302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/block_indirect_sort.hpp, строка 333 · function

```
boost::sort::blk_detail::block_indirect_sort::split_range::__anon6d90f50c0302( )
```

Лямбда AST · строки 333–336

```
331 Захват лямбды — [this, &son_counter, pos_index_mid, pos_index2, level_thread]
334 Вызывает split_range (pos_index_mid, pos_index2, level_thread - 1)
335 Вызывает bscu::atomic_sub (son_counter, 1)
```

<a id="sym-1746259"></a>

## boost::sort::blk_detail::block_indirect_sort::split_range::__anon6d90f50c0402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/block_indirect_sort.hpp, строка 345 · function

```
boost::sort::blk_detail::block_indirect_sort::split_range::__anon6d90f50c0402( )
```

Лямбда AST · строки 345–348

```
344 Захват лямбды — [this, &son_counter, mid, last]
346 Вызывает parallel_sort_t (this->bk, mid, last)
347 Вызывает bscu::atomic_sub (son_counter, 1)
```

<a id="sym-1746260"></a>

## boost::sort::blk_detail::block_indirect_sort::start_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/block_indirect_sort.hpp, строка 366 · function

```
void boost::sort::blk_detail::block_indirect_sort::start_function(void)
```

AST · строки 366–379

```
368 Если (nthread < BOOST_NTHREAD_BORDER)
370   Вызывает parallel_sort_t(bk, bk.global_range.first, bk.global_range.last)
372 Иначе
374   Объявляет — uint32_t level_thread = nbits64 (nthread - 1) - 1;
375   Вызывает split_range(0, bk.nblock, level_thread - 1)
376   Если (bk.error)
376     Завершает вызов без значения
377   Объявляет — move_blocks_t k(bk);
```

<a id="sym-1746261"></a>

## boost::sort::blk_detail::block_indirect_sort_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/block_indirect_sort.hpp, строка 389 · function

```
void boost::sort::blk_detail::block_indirect_sort_call(Iter_t first,Iter_t last,Compare cmp,uint32_t nthr)
```

AST · строки 389–393

```
392 Вызывает block_indirect_sort<128, 128, Iter_t, Compare>(first, last, cmp, nthr)
```

<a id="sym-1746262"></a>

## boost::sort::blk_detail::block_indirect_sort_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/block_indirect_sort.hpp, строка 413 · function

```
void boost::sort::blk_detail::block_indirect_sort_call(Iter_t first,Iter_t last,Compare cmp,uint32_t nthr)
```

AST · строки 413–418

```
416 Вызывает block_indirect_sort<block_size<sizeof (value_iter<Iter_t> )>::data, 64, Iter_t, Compare> (first, last, cmp, nthr)
```

<a id="sym-1746263"></a>

## boost::sort::block_indirect_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/block_indirect_sort.hpp, строка 443 · function

```
void boost::sort::block_indirect_sort(Iter_t first,Iter_t last)
```

AST · строки 443–448

```
445 Операция — typedef bscu::compare_iter<Iter_t> Compare;
446 Вызывает blk_detail::block_indirect_sort_call (first, last, Compare(), std::thread::hardware_concurrency())
```

<a id="sym-1746264"></a>

## boost::sort::block_indirect_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/block_indirect_sort.hpp, строка 462 · function

```
void boost::sort::block_indirect_sort(Iter_t first,Iter_t last,uint32_t nthread)
```

AST · строки 462–466

```
464 Операция — typedef bscu::compare_iter<Iter_t> Compare;
465 Вызывает blk_detail::block_indirect_sort_call(first, last, Compare(), nthread)
```

<a id="sym-1746265"></a>

## boost::sort::block_indirect_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/block_indirect_sort.hpp, строка 480 · function

```
void boost::sort::block_indirect_sort(Iter_t first,Iter_t last,Compare comp)
```

AST · строки 480–484

```
482 Вызывает blk_detail::block_indirect_sort_call (first, last, comp, std::thread::hardware_concurrency())
```

<a id="sym-1746266"></a>

## boost::sort::block_indirect_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/block_indirect_sort/block_indirect_sort.hpp, строка 499 · function

```
void boost::sort::block_indirect_sort(Iter_t first,Iter_t last,Compare comp,uint32_t nthread)
```

Передаёт управление blk_detail::block_indirect_sort_call с аргументами first, last, comp, nthread. Сам вызов записан как отдельная инструкция.

AST · строки 499–503

```
502 Вызывает blk_detail::block_indirect_sort_call(first, last, comp, nthread)
```

<a id="sym-1746267"></a>

## boost::sort::common::deque_cnc::deque_cnc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/deque_cnc.hpp, строка 79 · function

```
boost::sort::common::deque_cnc::deque_cnc(void)
```

AST · строки 79–79

```
79 Инициализирует — : dq()
79 Пустое тело функции.
```

<a id="sym-1746268"></a>

## boost::sort::common::deque_cnc::deque_cnc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/deque_cnc.hpp, строка 86 · function

```
boost::sort::common::deque_cnc::deque_cnc(const Allocator & ALLC)
```

AST · строки 86–86

```
86 Инициализирует — : dq(ALLC)
86 Пустое тело функции.
```

<a id="sym-1746269"></a>

## boost::sort::common::deque_cnc::~deque_cnc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/deque_cnc.hpp, строка 92 · function

```
boost::sort::common::deque_cnc::~deque_cnc(void)
```

Передаёт управление dq.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 92–92

```
92 Вызывает dq.clear()
```

<a id="sym-1746270"></a>

## boost::sort::common::deque_cnc::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/deque_cnc.hpp, строка 98 · function

```
void boost::sort::common::deque_cnc::clear(void)
```

AST · строки 98–102

```
100 Объявляет — std::lock_guard < spinlock_t > S(spl);
101 Вызывает dq.clear()
```

<a id="sym-1746271"></a>

## boost::sort::common::deque_cnc::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/deque_cnc.hpp, строка 110 · function

```
void boost::sort::common::deque_cnc::swap(deque_cnc & A)
```

AST · строки 110–115

```
112 Если (this == &A)
112   Завершает вызов без значения
113 Объявляет — std::lock_guard < spinlock_t > S(spl);
114 Вызывает dq.swap(A.dq)
```

<a id="sym-1746272"></a>

## boost::sort::common::deque_cnc::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/deque_cnc.hpp, строка 127 · function

```
size_type boost::sort::common::deque_cnc::size(void) const
```

AST · строки 127–131

```
129 Объявляет — std::lock_guard < spinlock_t > S(spl);
130 Возвращает dq.size()
```

<a id="sym-1746273"></a>

## boost::sort::common::deque_cnc::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/deque_cnc.hpp, строка 138 · function

```
size_type boost::sort::common::deque_cnc::max_size(void) const
```

AST · строки 138–142

```
140 Объявляет — std::lock_guard < spinlock_t > S(spl);
141 Возвращает (dq.max_size())
```

<a id="sym-1746274"></a>

## boost::sort::common::deque_cnc::shrink_to_fit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/deque_cnc.hpp, строка 154 · function

```
void boost::sort::common::deque_cnc::shrink_to_fit()
```

AST · строки 154–158

```
156 Объявляет — std::lock_guard < spinlock_t > S(spl);
157 Вызывает dq.shrink_to_fit()
```

<a id="sym-1746275"></a>

## boost::sort::common::deque_cnc::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/deque_cnc.hpp, строка 165 · function

```
bool boost::sort::common::deque_cnc::empty(void) const
```

AST · строки 165–169

```
167 Объявляет — std::lock_guard < spinlock_t > S(spl);
168 Возвращает (dq.empty())
```

<a id="sym-1746276"></a>

## boost::sort::common::deque_cnc::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/deque_cnc.hpp, строка 176 · function

```
void boost::sort::common::deque_cnc::push_back(const value_type & D)
```

AST · строки 176–180

```
178 Объявляет — std::lock_guard < spinlock_t > S(spl);
179 Вызывает dq.push_back(D)
```

<a id="sym-1746277"></a>

## boost::sort::common::deque_cnc::emplace_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/deque_cnc.hpp, строка 188 · function

```
void boost::sort::common::deque_cnc::emplace_back(Args &&...args)
```

AST · строки 188–192

```
190 Объявляет — std::lock_guard < spinlock_t > S(spl);
191 Вызывает dq.emplace_back(std::forward <Args>(args) ...)
```

<a id="sym-1746278"></a>

## boost::sort::common::deque_cnc::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/deque_cnc.hpp, строка 201 · function

```
deque_cnc & boost::sort::common::deque_cnc::push_back(const std::deque<value_type,Allocator2> & D)
```

Границы Ctags · строки 201–207

```
203 Объявляет — std::lock_guard < spinlock_t > S(spl);
204 Цикл — for (size_type i = 0; i < D.size(); ++i)
205   Вызывает dq.push_back(D[i])
206 Возвращает *this
```

<a id="sym-1746279"></a>

## boost::sort::common::deque_cnc::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/deque_cnc.hpp, строка 215 · function

```
deque_cnc & boost::sort::common::deque_cnc::push_back(std::deque<value_type,Allocator> && D)
```

Границы Ctags · строки 215–221

```
217 Объявляет — std::lock_guard < spinlock_t > S(spl);
218 Цикл — for (size_type i = 0; i < D.size(); ++i)
219   Вызывает dq.emplace_back(std::move(D[i]))
220 Возвращает *this
```

<a id="sym-1746280"></a>

## boost::sort::common::deque_cnc::pop_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/deque_cnc.hpp, строка 227 · function

```
void boost::sort::common::deque_cnc::pop_back(void)
```

AST · строки 227–231

```
229 Объявляет — std::lock_guard < spinlock_t > S(spl);
230 Вызывает dq.pop_back()
```

<a id="sym-1746281"></a>

## boost::sort::common::deque_cnc::pop_copy_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/deque_cnc.hpp, строка 241 · function

```
bool boost::sort::common::deque_cnc::pop_copy_back(value_type & P)
```

AST · строки 241–248

```
243 Объявляет — std::lock_guard < spinlock_t > S(spl);
244 Если (dq.size() == 0)
244   Возвращает false
245 Записывает в P значение dq.back()
246 Вызывает dq.pop_back()
247 Возвращает true
```

<a id="sym-1746282"></a>

## boost::sort::common::deque_cnc::pop_move_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/deque_cnc.hpp, строка 258 · function

```
bool boost::sort::common::deque_cnc::pop_move_back(value_type & P)
```

AST · строки 258–265

```
260 Объявляет — std::lock_guard < spinlock_t > S(spl);
261 Если (dq.size() == 0)
261   Возвращает false
262 Записывает в P значение std::move(dq.back())
263 Вызывает dq.pop_back()
264 Возвращает true
```

<a id="sym-1746283"></a>

## boost::sort::common::deque_cnc::push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/deque_cnc.hpp, строка 272 · function

```
void boost::sort::common::deque_cnc::push_front(const value_type & D)
```

AST · строки 272–276

```
274 Объявляет — std::lock_guard < spinlock_t > S(spl);
275 Вызывает dq.push_front(D)
```

<a id="sym-1746284"></a>

## boost::sort::common::deque_cnc::emplace_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/deque_cnc.hpp, строка 284 · function

```
void boost::sort::common::deque_cnc::emplace_front(Args &&...args)
```

AST · строки 284–288

```
286 Объявляет — std::lock_guard < spinlock_t > S(spl);
287 Вызывает dq.emplace_front(std::forward <Args>(args) ...)
```

<a id="sym-1746285"></a>

## boost::sort::common::deque_cnc::push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/deque_cnc.hpp, строка 297 · function

```
deque_cnc & boost::sort::common::deque_cnc::push_front(const std::deque<value_type,Allocator2> & V1)
```

Границы Ctags · строки 297–303

```
299 Объявляет — std::lock_guard < spinlock_t > S(spl);
300 Цикл — for (size_type i = 0; i < V1.size(); ++i)
301   Вызывает dq.push_front(V1[i])
302 Возвращает *this
```

<a id="sym-1746286"></a>

## boost::sort::common::deque_cnc::push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/deque_cnc.hpp, строка 311 · function

```
deque_cnc & boost::sort::common::deque_cnc::push_front(std::deque<value_type,Allocator> && V1)
```

Границы Ctags · строки 311–317

```
313 Объявляет — std::lock_guard < spinlock_t > S(spl);
314 Цикл — for (size_type i = 0; i < V1.size(); ++i)
315   Вызывает dq.emplace_front(std::move(V1[i]))
316 Возвращает *this
```

<a id="sym-1746287"></a>

## boost::sort::common::deque_cnc::pop_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/deque_cnc.hpp, строка 323 · function

```
void boost::sort::common::deque_cnc::pop_front(void)
```

AST · строки 323–327

```
325 Объявляет — std::lock_guard < spinlock_t > S(spl);
326 Вызывает dq.pop_front()
```

<a id="sym-1746288"></a>

## boost::sort::common::deque_cnc::pop_copy_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/deque_cnc.hpp, строка 337 · function

```
bool boost::sort::common::deque_cnc::pop_copy_front(value_type & P)
```

AST · строки 337–344

```
339 Объявляет — std::lock_guard < spinlock_t > S(spl);
340 Если (dq.size() == 0)
340   Возвращает false
341 Записывает в P значение dq.front()
342 Вызывает dq.pop_front()
343 Возвращает true
```

<a id="sym-1746289"></a>

## boost::sort::common::deque_cnc::pop_move_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/deque_cnc.hpp, строка 354 · function

```
bool boost::sort::common::deque_cnc::pop_move_front(value_type & P)
```

AST · строки 354–361

```
356 Объявляет — std::lock_guard < spinlock_t > S(spl);
357 Если (dq.size() == 0)
357   Возвращает false
358 Записывает в P значение std::move(dq.front())
359 Вызывает dq.pop_front()
360 Возвращает true
```

<a id="sym-1746290"></a>

## boost::sort::common::generate_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/file_vector.hpp, строка 46 · function

```
int boost::sort::common::generate_file(const std::string & filename,size_t NElem)
```

AST · строки 46–64

```
48 Объявляет — std::ofstream ofile;
49 Вызывает ofile.open(filename, std::ios_base::out | std::ios_base::binary | std::ios_base::trunc)
51 Если (ofile.bad())
53   Выбрасывает исключение — throw std::ios_base::failure("could not open file \n");
54 Операция — ;
55 Объявляет — std::mt19937_64 my_rand(0);
57 Цикл — for (size_t i = 0; i < NElem; ++i)
59   Объявляет — uint64_t Aux = my_rand();
60   Вызывает ofile.write((char *) &Aux, 8)
62 Вызывает ofile.close()
63 Возвращает 0
```

<a id="sym-1746291"></a>

## boost::sort::common::fill_vector_uint64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/file_vector.hpp, строка 76 · function

```
int boost::sort::common::fill_vector_uint64(const std::string & filename,std::vector<uint64_t> & V,size_t NElem)
```

AST · строки 76–106

```
79 Объявляет — std::ifstream input(filename, std::ios_base::in | std::ios_base::binary);
80 Если (input.fail())
82   Выбрасывает исключение — throw std::ios_base::failure("could not open file \n");
83 Операция — ;
87 Вызывает input.seekg(0, std::ios_base::end)
88 Объявляет — size_t length = input.tellg();
89 Объявляет — size_t uCount = length / 8;
90 Если (uCount < NElem)
92   Выбрасывает исключение — throw std::ios_base::failure("incorrect length of the file\n");
93 Операция — ;
94 Вызывает V.clear()
95 Вызывает V.reserve(NElem)
97 Объявляет — uint64_t Aux = 0;
98 Вызывает input.seekg(0, std::ios_base::beg)
99 Цикл — for (size_t i = 0; i < NElem; ++i)
101   Вызывает input.read(reinterpret_cast<char *>(&Aux), 8)
102   Вызывает V.push_back(Aux)
103 Операция — ;
104 Вызывает input.close()
105 Возвращает 0
```

<a id="sym-1746292"></a>

## boost::sort::common::write_file_uint64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/file_vector.hpp, строка 118 · function

```
int boost::sort::common::write_file_uint64(const std::vector<uint64_t> & V,const std::string & filename)
```

AST · строки 118–135

```
121 Объявляет — std::ofstream ofile;
122 Вызывает ofile.open(filename, std::ios_base::out | std::ios_base::binary | std::ios_base::trunc)
125 Если (ofile.bad())
127   Выбрасывает исключение — throw std::ios_base::failure("could not open file \n");
128 Операция — ;
129 Цикл — for (size_t i = 0; i < V.size(); ++i)
131   Вызывает ofile.write((char *) &(V[i]), 8)
133 Вызывает ofile.close()
134 Возвращает 0
```

<a id="sym-1746293"></a>

## boost::sort::common::fill_vector_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/file_vector.hpp, строка 147 · function

```
int boost::sort::common::fill_vector_string(const std::string & filename,std::vector<std::string> & V,size_t NElem)
```

AST · строки 147–180

```
150 Объявляет — std::ifstream input(filename, std::ios_base::in | std::ios_base::binary);
151 Если (input.fail())
153   Выбрасывает исключение — throw std::ios_base::failure("could not open file \n");
154 Операция — ;
158 Вызывает input.seekg(0, std::ios_base::end)
159 Вызывает V.clear()
160 Вызывает V.reserve(NElem)
162 Объявляет — std::string inval;
163 Вызывает input.seekg(0, std::ios_base::beg)
165 Цикл — for (size_t i = 0; i < NElem; ++i)
167   Если (!input.eof())
169     Операция — input >> inval
170     Вызывает V.push_back(inval)
171     Вызывает inval.clear()
173   Иначе
175     Выбрасывает исключение — throw std::ios_base::failure("Insuficient lenght of the file\n");
176   Операция — ;
177 Операция — ;
178 Вызывает input.close()
179 Возвращает 0
```

<a id="sym-1746294"></a>

## boost::sort::common::write_file_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/file_vector.hpp, строка 192 · function

```
int boost::sort::common::write_file_string(const std::vector<std::string> & V,const std::string & filename)
```

AST · строки 192–210

```
195 Объявляет — std::ofstream ofile;
196 Вызывает ofile.open(filename, std::ios_base::out | std::ios_base::binary | std::ios_base::trunc)
199 Если (ofile.bad())
201   Выбрасывает исключение — throw std::ios_base::failure("could not open file \n");
202 Операция — ;
203 Цикл — for (size_t i = 0; i < V.size(); ++i)
205   Вызывает ofile.write((char *) &(V[i][0]), V[i].size())
206   Вызывает ofile.put(0x0)
208 Вызывает ofile.close()
209 Возвращает 0
```

<a id="sym-1746295"></a>

## boost::sort::common::uint64_file_generator::uint64_file_generator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/file_vector.hpp, строка 229 · function

```
boost::sort::common::uint64_file_generator::uint64_file_generator(const std::string & filename)
```

AST · строки 229–246

```
231 Записывает в s значение filename
232 Вызывает input.open(filename, std::ios_base::in | std::ios_base::binary)
233 Если (input.fail() or input.bad())
235   Выбрасывает исключение — throw std::ios_base::failure("could not open file \n");
236 Операция — ;
240 Вызывает input.seekg(0, std::ios_base::end)
241 Объявляет — size_t length = input.tellg();
242 Записывает в NMax значение length / 8
243 Записывает в Pos значение 0
244 Записывает в Max_Val значение ~((size_t) 0)
245 Вызывает input.seekg(0)
```

<a id="sym-1746296"></a>

## boost::sort::common::uint64_file_generator::set_max_val

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/file_vector.hpp, строка 248 · function

```
void boost::sort::common::uint64_file_generator::set_max_val(size_t MV)
```

Выполняет присваивание Max_Val из MV. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 248–248

```
248 Записывает в Max_Val значение MV
```

<a id="sym-1746297"></a>

## boost::sort::common::uint64_file_generator::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/file_vector.hpp, строка 250 · function

```
size_t boost::sort::common::uint64_file_generator::size() const
```

AST · строки 250–250

```
250 Возвращает NMax
```

<a id="sym-1746298"></a>

## boost::sort::common::uint64_file_generator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/file_vector.hpp, строка 252 · function

```
uint64_t boost::sort::common::uint64_file_generator::get(void)
```

AST · строки 252–257

```
254 Объявляет — uint64_t Aux;
255 Вызывает input.read(reinterpret_cast<char *>(&Aux), 8)
256 Возвращает (Aux % Max_Val)
```

<a id="sym-1746299"></a>

## boost::sort::common::uint64_file_generator::operator ( )

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/file_vector.hpp, строка 259 · function

```
uint64_t boost::sort::common::uint64_file_generator::operator ( )()
```

Возвращает результат get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 259–259

```
259 Возвращает get()
```

<a id="sym-1746300"></a>

## boost::sort::common::uint64_file_generator::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/file_vector.hpp, строка 261 · function

```
void boost::sort::common::uint64_file_generator::reset(void)
```

Передаёт управление input.seekg с аргументами 0, std::ios_base::beg. Сам вызов записан как отдельная инструкция.

AST · строки 261–261

```
261 Вызывает input.seekg(0, std::ios_base::beg)
```

<a id="sym-1746301"></a>

## boost::sort::common::uint64_file_generator::~uint64_file_generator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/file_vector.hpp, строка 263 · function

```
boost::sort::common::uint64_file_generator::~uint64_file_generator()
```

AST · строки 263–263

```
263 Если (input.is_open())
263   Вызывает input.close()
```

<a id="sym-1746302"></a>

## boost::sort::common::less_ptr_no_null::less_ptr_no_null

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/indirect.hpp, строка 48 · function

```
boost::sort::common::less_ptr_no_null::less_ptr_no_null(Compare C1=Compare ())
```

AST · строки 48–48

```
48 Инициализирует — : comp(C1)
48 Пустое тело функции.
```

<a id="sym-1746303"></a>

## boost::sort::common::less_ptr_no_null::operator ( )

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/indirect.hpp, строка 59 · function

```
bool boost::sort::common::less_ptr_no_null::operator ( )(Iter_t T1,Iter_t T2) const
```

Возвращает результат comp с аргументами *T1, *T2. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 59–62

```
61 Возвращает comp(*T1, *T2)
```

<a id="sym-1746304"></a>

## boost::sort::common::create_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/indirect.hpp, строка 75 · function

```
void boost::sort::common::create_index(Iter_t first,Iter_t last,std::vector<Iter_t> & index)
```

AST · строки 75–82

```
77 Объявляет — auto nelem = last - first;
78 Вызывает assert(nelem >= 0)
79 Вызывает index.clear()
80 Вызывает index.reserve(nelem)
81 Цикл — for (; first != last; ++first)
81   Вызывает index.push_back(first)
```

<a id="sym-1746305"></a>

## boost::sort::common::sort_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/indirect.hpp, строка 94 · function

```
void boost::sort::common::sort_index(Iter_t global_first,std::vector<Iter_t> & index)
```

AST · строки 94–131

```
96 Операция — typedef util::value_iter<Iter_t> value_t;
98 Объявляет — size_t pos_dest = 0;
99 Объявляет — size_t pos_src = 0;
100 Объявляет — size_t pos_in_vector = 0;
101 Объявляет — size_t nelem = index.size();
102 Объявляет — Iter_t it_dest, it_src;
104 Цикл с условием — while (pos_in_vector < nelem)
106   Цикл с условием — while (pos_in_vector < nelem && (size_t(index[pos_in_vector] - global_first)) == pos_in_vector)
109     Операция — ++pos_in_vector
112   Если (pos_in_vector == nelem)
112     Завершает вызов без значения
113   Записывает в pos_dest значение pos_src = pos_in_vector
114   Записывает в it_dest значение global_first + pos_dest
115   Объявляет — value_t Aux = std::move(*it_dest);
117   Цикл с условием — while ((pos_src = (size_t(index[pos_dest] - global_first))) != pos_in_vector)
120     Записывает в index[pos_dest] значение it_dest
121     Записывает в it_src значение global_first + pos_src
122     Записывает в *it_dest значение std::move(*it_src)
123     Записывает в it_dest значение it_src
124     Записывает в pos_dest значение pos_src
127   Записывает в *it_dest значение std::move(Aux)
128   Записывает в index[pos_dest] значение it_dest
129   Операция — ++pos_in_vector
```

<a id="sym-1746306"></a>

## boost::sort::common::indirect_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/indirect.hpp, строка 134 · function

```
void boost::sort::common::indirect_sort(func method,Iter_t first,Iter_t last,Compare comp)
```

AST · строки 134–145

```
136 Объявляет — auto nelem = (last - first);
137 Вызывает assert(nelem >= 0)
138 Если (nelem < 2)
138   Завершает вызов без значения
139 Объявляет — std::vector<Iter_t> index;
140 Вызывает index.reserve((size_t) nelem)
141 Вызывает create_index(first, last, index)
142 Объявляет — less_ptr_no_null<Iter_t, Compare> index_comp(comp);
143 Вызывает method(index.begin(), index.end(), index_comp)
144 Вызывает sort_index(first, index)
```

<a id="sym-1746307"></a>

## boost::sort::common::int_array::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/int_array.hpp, строка 35 · function

```
int_array<NN> boost::sort::common::int_array::generate(generator & gen)
```

AST · строки 35–43

```
37 Объявляет — int_array<NN> result;
38 Цикл — for (uint32_t i = 0; i < NN; ++i)
40   Записывает в result.M[i] значение gen()
41 Операция — ;
42 Возвращает result
```

<a id="sym-1746308"></a>

## boost::sort::common::int_array::counter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/int_array.hpp, строка 45 · function

```
uint64_t boost::sort::common::int_array::counter(void) const
```

AST · строки 45–51

```
47 Объявляет — uint64_t Acc = M[0];
48 Цикл — for (uint32_t i = 1; i < NN; Acc += M[i++])
49   Операция — ;
50 Возвращает Acc
```

<a id="sym-1746309"></a>

## boost::sort::common::H_comp::operator ( )

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/int_array.hpp, строка 57 · function

```
bool boost::sort::common::H_comp::operator ( )(const IA & A1,const IA & A2) const
```

Границы Ctags · строки 57–60

```
59 Возвращает (A1.counter() < A2.counter())
```

<a id="sym-1746310"></a>

## boost::sort::common::L_comp::operator ( )

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/int_array.hpp, строка 66 · function

```
bool boost::sort::common::L_comp::operator ( )(const IA & A1,const IA & A2) const
```

Границы Ctags · строки 66–69

```
68 Возвращает (A1.M[0] < A2.M[0])
```

<a id="sym-1746311"></a>

## boost::sort::common::merge_block::merge_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/merge_block.hpp, строка 98 · function

```
boost::sort::common::merge_block::merge_block(Iter_t first,Iter_t last,Compare comp,circular_t * pcirc_buffer)
```

AST · строки 98–121

```
100 Инициализирует — : global_range(first, last), cmp(comp), ptr_circ(pcirc_buffer), owned(pcirc_buffer == nullptr)
103 Вызывает assert((last - first) >= 0)
104 Если (first == last)
104   Завершает вызов без значения
106 Записывает в nelem значение size_t(last - first)
107 Записывает в nblock значение (nelem + BLOCK_SIZE - 1) / BLOCK_SIZE
108 Записывает в ntail значение (nelem % BLOCK_SIZE)
109 Вызывает index.reserve(nblock + 1)
111 Цикл — for (size_t i = 0; i < nblock; ++i)
112   Вызывает index.emplace_back(i)
114 Записывает в range_tail.first значение first + ((nblock - 1) << LOG_BLOCK)
115 Записывает в range_tail.last значение last
116 Если (owned)
118   Записывает в ptr_circ значение new circular_t
119   Вызывает ptr_circ->initialize(*first)
120 Операция — ;
```

<a id="sym-1746312"></a>

## boost::sort::common::merge_block::merge_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/merge_block.hpp, строка 123 · function

```
boost::sort::common::merge_block::merge_block(Iter_t first,Iter_t last,Compare comp)
```

AST · строки 123–124

```
124 Инициализирует — : merge_block(first, last, comp, nullptr)
124 Пустое тело функции.
```

<a id="sym-1746313"></a>

## boost::sort::common::merge_block::~merge_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/merge_block.hpp, строка 126 · function

```
boost::sort::common::merge_block::~merge_block()
```

AST · строки 126–133

```
128 Если (ptr_circ != nullptr && owned)
130   Операция — delete ptr_circ
131   Записывает в ptr_circ значение nullptr
132 Операция — ;
```

<a id="sym-1746314"></a>

## boost::sort::common::merge_block::get_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/merge_block.hpp, строка 140 · function

```
range_it boost::sort::common::merge_block::get_range(size_t pos) const
```

AST · строки 140–146

```
142 Объявляет — Iter_t it1 = global_range.first + (pos << LOG_BLOCK);
143 Объявляет — Iter_t it2 = (pos == (nblock - 1)) ? global_range.last : it1 + BLOCK_SIZE;
145 Возвращает range_it(it1, it2)
```

<a id="sym-1746315"></a>

## boost::sort::common::merge_block::get_group_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/merge_block.hpp, строка 155 · function

```
range_it boost::sort::common::merge_block::get_group_range(size_t pos,size_t nrange) const
```

AST · строки 155–164

```
157 Объявляет — Iter_t it1 = global_range.first + (pos << LOG_BLOCK);
159 Объявляет — Iter_t it2 = ((pos + nrange) == nblock)?global_range.last: global_range.first + ((pos + nrange) << LOG_BLOCK);
163 Возвращает range_it(it1, it2)
```

<a id="sym-1746316"></a>

## boost::sort::common::merge_block::is_tail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/merge_block.hpp, строка 171 · function

```
bool boost::sort::common::merge_block::is_tail(size_t pos) const
```

AST · строки 171–174

```
173 Возвращает (pos == (nblock - 1) && ntail != 0)
```

<a id="sym-1746317"></a>

## boost::sort::common::merge_block::merge_range_pos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/merge_block.hpp, строка 181 · prototype

```
void boost::sort::common::merge_block::merge_range_pos(it_index itx_first,it_index itx_mid,it_index itx_last)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746320)

Комментарий исходника

```
-------------------------------------------------------------------------
function :
@brief
@param
@return
-------------------------------------------------------------------------
```

<a id="sym-1746318"></a>

## boost::sort::common::merge_block::move_range_pos_backward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/merge_block.hpp, строка 192 · prototype

```
void boost::sort::common::merge_block::move_range_pos_backward(it_index itx_first,it_index itx_last,size_t npos)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746321)

Комментарий исходника

```
-------------------------------------------------------------------------
function : move_range_pos_backward
@brief Move backward the elements of a range of blocks in a index
@param itx_first : iterator to the position of the first block
@param  itx_last : itertor to the position of the last block
@param  npos : number of positions to move. Must be less than BLOCK_SIZE
@return
-------------------------------------------------------------------------
```

<a id="sym-1746319"></a>

## boost::sort::common::merge_block::rearrange_with_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/merge_block.hpp, строка 203 · prototype

```
void boost::sort::common::merge_block::rearrange_with_index(void)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746322)

Комментарий исходника

```
-------------------------------------------------------------------------
function : rearrange_with_index
@brief rearrange the blocks with the relative positions of the index
@param
@param
@param
@return
-------------------------------------------------------------------------
```

<a id="sym-1746320"></a>

## boost::sort::common::merge_block::merge_range_pos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/merge_block.hpp, строка 223 · function

```
void boost::sort::common::merge_block::merge_range_pos(it_index itx_first,it_index itx_mid,it_index itx_last)
```

AST · строки 223–329

```
225 Вызывает assert((itx_last - itx_mid) >= 0 && (itx_mid - itx_first) >= 0)
227 Объявляет — size_t nelemA = (itx_mid - itx_first), nelemB = (itx_last - itx_mid);
228 Если (nelemA == 0 || nelemB == 0)
228   Завершает вызов без значения
233 Объявляет — std::vector<size_t> indexA, indexB;
234 Вызывает indexA.reserve(nelemA + 1)
235 Вызывает indexB.reserve(nelemB)
237 Вызывает indexA.insert(indexA.begin(), itx_first, itx_mid)
238 Вызывает indexB.insert(indexB.begin(), itx_mid, itx_last)
240 Объявляет — it_index itx_out = itx_first;
241 Объявляет — it_index itxA = indexA.begin(), itxB = indexB.begin();
242 Объявляет — range_it rngA, rngB;
243 Объявляет — Iter_t itA = global_range.first, itB = global_range.first;
244 Объявляет — bool validA = false, validB = false;
246 Цикл с условием — while (itxA != indexA.end() && itxB != indexB.end())
250   Если (! validA)
252     Записывает в rngA значение get_range(*itxA)
253     Записывает в itA значение rngA.first
254     Записывает в validA значение true
255   Операция — ;
256   Если (! validB)
258     Записывает в rngB значение get_range(*itxB)
259     Записывает в itB значение rngB.first
260     Записывает в validB значение true
261   Операция — ;
266   Если (ptr_circ->size() == 0)
268     Если (! cmp(*rngB.front(), *rngA.back()))
270       Записывает в *(itx_out++) значение *(itxA++)
271       Записывает в validA значение false
272       Переходит к следующей итерации — continue;
273     Операция — ;
274     Если (cmp(*rngB.back(), *rngA.front()))
276       Если (! is_tail(*itxB))
277         Записывает в *(itx_out++) значение *itxB
278       Иначе
278         Вызывает ptr_circ->push_move_back(rngB.first, rngB.size())
279       Операция — ++itxB
280       Записывает в validB значение false
281       Переходит к следующей итерации — continue;
282     Операция — ;
283   Операция — ;
287   Объявляет — bool side = util::merge_circular(itA, rngA.last, itB, rngB.last, *ptr_circ, cmp, itA, itB);
289   Если (side)
291     Вызывает ptr_circ->pop_move_front(rngA.first, rngA.size())
292     Записывает в *(itx_out++) значение *(itxA++)
293     Записывает в validA значение false
295   Иначе
297     Если (! is_tail(*itxB))
299       Вызывает ptr_circ->pop_move_front(rngB.first, rngB.size())
300       Записывает в *(itx_out++) значение *itxB
301     Операция — ;
302     Операция — ++itxB
303     Записывает в validB значение false
304   Операция — ;
305 Операция — ;
307 Если (itxA == indexA.end())
309   Записывает в rngB значение get_range(*itxB)
310   Вызывает ptr_circ->pop_move_front(rngB.first, ptr_circ->size())
311   Цикл с условием — while (itxB != indexB.end())
312     Записывает в *(itx_out++) значение *(itxB++)
314 Иначе
316   Записывает в rngA значение get_range(*itxA)
317   Если (ntail != 0 && indexB.back() == (nblock - 1))
319     Вызывает indexA.push_back(indexB.back())
320     Объявляет — size_t numA = size_t(itA - rngA.first);
321     Вызывает ptr_circ->pop_move_back(rngA.first, numA)
322     Вызывает move_range_pos_backward(itxA, indexA.end(), ntail)
323   Операция — ;
325   Вызывает ptr_circ->pop_move_front(rngA.first, ptr_circ->size())
326   Цикл с условием — while (itxA != indexA.end())
327     Записывает в *(itx_out++) значение *(itxA++)
328 Операция — ;
```

<a id="sym-1746321"></a>

## boost::sort::common::merge_block::move_range_pos_backward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/merge_block.hpp, строка 341 · function

```
void boost::sort::common::merge_block::move_range_pos_backward(it_index itx_first,it_index itx_last,size_t npos)
```

AST · строки 341–368

```
343 Вызывает assert((itx_last - itx_first) >= 0 && npos <= BLOCK_SIZE)
349 Объявляет — range_it rng1 = get_range(*(itx_last - 1));
350 Вызывает assert(rng1.size() >= npos)
351 Если (rng1.size() > npos)
353   Объявляет — size_t nmove = rng1.size() - npos;
354   Вызывает util::move_backward(rng1.last, rng1.first, rng1.first + nmove)
355 Операция — ;
359 Цикл — for (it_index itx = itx_last - 1; itx != itx_first;)
361   Операция — --itx
362   Объявляет — range_it rng2 = rng1;
363   Записывает в rng1 значение get_range(*itx)
364   Объявляет — Iter_t it_mid1 = rng1.last - npos, it_mid2 = rng2.first + npos;
365   Вызывает util::move_backward(it_mid2, it_mid1, rng1.last)
366   Вызывает util::move_backward(rng1.last, rng1.first, it_mid1)
367 Операция — ;
```

<a id="sym-1746322"></a>

## boost::sort::common::merge_block::rearrange_with_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/merge_block.hpp, строка 379 · function

```
void boost::sort::common::merge_block::rearrange_with_index(void)
```

AST · строки 379–411

```
383 Объявляет — size_t pos_dest, pos_src, pos_ini;
384 Объявляет — size_t nelem = index.size();
386 Вызывает ptr_circ->clear()
387 Объявляет — value_t * aux = ptr_circ->get_buffer();
388 Объявляет — range_buf rng_buf(aux, aux + ptr_circ->NMAX);
390 Записывает в pos_ini значение 0
391 Цикл с условием — while (pos_ini < nelem)
393   Цикл с условием — while (pos_ini < nelem && index[pos_ini] == pos_ini)
394     Операция — ++pos_ini
395   Если (pos_ini == nelem)
395     Завершает вызов без значения
396   Записывает в pos_dest значение pos_src = pos_ini
397   Записывает в rng_buf значение move_forward(rng_buf, get_range(pos_ini))
398   Записывает в pos_src значение index[pos_ini]
400   Цикл с условием — while (pos_src != pos_ini)
402     Вызывает move_forward(get_range(pos_dest), get_range(pos_src))
403     Записывает в index[pos_dest] значение pos_dest
404     Записывает в pos_dest значение pos_src
405     Записывает в pos_src значение index[pos_src]
406   Операция — ;
407   Вызывает move_forward(get_range(pos_dest), rng_buf)
408   Записывает в index[pos_dest] значение pos_dest
409   Операция — ++pos_ini
410 Операция — ;
```

<a id="sym-1746323"></a>

## boost::sort::common::less_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/merge_four.hpp, строка 55 · function

```
bool boost::sort::common::less_range(Iter_t it1,uint32_t pos1,Iter_t it2,uint32_t pos2,Compare comp=Compare ())
```

AST · строки 55–60

```
58 Возвращает (comp(*it1, *it2)) ? true : (pos2 < pos1) ? false : not (comp(*it2, *it1))
```

<a id="sym-1746324"></a>

## boost::sort::common::full_merge4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/merge_four.hpp, строка 75 · function

```
range<Iter1_t> boost::sort::common::full_merge4(const range<Iter1_t> & rdest,range<Iter2_t> vrange_input[4],uint32_t nrange_input,Compare comp)
```

AST · строки 75–193

```
79 Объявляет — using std::swap;
80 Операция — typedef range<Iter1_t> range1_t;
81 Операция — typedef util::value_iter<Iter1_t> type1;
82 Операция — typedef util::value_iter<Iter2_t> type2;
83 Операция — static_assert (std::is_same< type1, type2 >::value, "Incompatible iterators\n");
86 Объявляет — size_t ndest = 0;
87 Объявляет — uint32_t i = 0;
88 Цикл с условием — while (i < nrange_input)
90   Если (vrange_input[i].size() != 0)
92     Обновляет ndest операцией += с vrange_input[i++].size()
94   Иначе
96     Цикл — for (uint32_t k = i + 1; k < nrange_input; ++k)
98       Записывает в vrange_input[k - 1] значение vrange_input[k]
100     Операция — --nrange_input
104 Если (nrange_input == 0)
104   Возвращает range1_t(rdest.first, rdest.first)
105 Если (nrange_input == 1)
105   Возвращает move_forward(rdest, vrange_input[0])
106 Если (nrange_input == 2)
108   Возвращает merge(rdest, vrange_input[0], vrange_input[1], comp)
114 Объявляет — uint32_t pos[4] = { 0, 1, 2, 3 }, npos = nrange_input;
121 Если (less_range(vrange_input[pos[1]].first, pos[1], vrange_input[pos[0]].first, pos[0], comp))
124   Вызывает swap(pos[0], pos[1])
126 Если (npos == 4 and less_range(vrange_input[pos[3]].first, pos[3], vrange_input[pos[2]].first, pos[2], comp))
129   Вызывает swap(pos[3], pos[2])
131 Если (less_range (vrange_input[pos[2]].first, pos[2], vrange_input[pos[0]].first, pos[0], comp))
134   Вызывает swap(pos[0], pos[2])
135 Операция — ;
136 Если (npos == 4 and less_range (vrange_input[pos[3]].first, pos[3], vrange_input[pos[1]].first, pos[1], comp))
140   Вызывает swap(pos[1], pos[3])
142 Если (less_range (vrange_input[pos[2]].first, pos[2], vrange_input[pos[1]].first, pos[1], comp))
145   Вызывает swap(pos[1], pos[2])
148 Объявляет — Iter1_t it_dest = rdest.first;
149 Цикл с условием — while (npos > 2)
151   Записывает в *(it_dest++) значение std::move(*(vrange_input[pos[0]].first++))
152   Если (vrange_input[pos[0]].size() == 0)
154     Записывает в pos[0] значение pos[1]
155     Записывает в pos[1] значение pos[2]
156     Записывает в pos[2] значение pos[3]
157     Операция — --npos
159   Иначе
161     Если (less_range(vrange_input[pos[1]].first, pos[1], vrange_input[pos[0]].first, pos[0], comp))
164       Вызывает swap(pos[0], pos[1])
165       Если (less_range(vrange_input[pos[2]].first, pos[2], vrange_input[pos[1]].first, pos[1], comp))
168         Вызывает swap(pos[1], pos[2])
169         Если (npos == 4 and less_range(vrange_input[pos[3]].first, pos[3], vrange_input[pos[2]].first, pos[2], comp))
175           Вызывает swap(pos[2], pos[3])
182 Объявляет — range1_t raux1(rdest.first, it_dest), raux2(it_dest, rdest.last);
183 Если (pos[0] < pos[1])
185   Возвращает concat(raux1,merge(raux2, vrange_input[pos[0]], vrange_input[pos[1]], comp))
188 Иначе
190   Возвращает concat(raux1, merge (raux2, vrange_input[pos[1]], vrange_input[pos[0]], comp))
```

<a id="sym-1746325"></a>

## boost::sort::common::uninit_full_merge4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/merge_four.hpp, строка 208 · function

```
range<Value_t * > boost::sort::common::uninit_full_merge4(const range<Value_t * > & dest,range<Iter_t> vrange_input[4],uint32_t nrange_input,Compare comp)
```

AST · строки 208–323

```
212 Объявляет — using std::swap;
213 Операция — typedef util::value_iter<Iter_t> type1;
214 Операция — static_assert (std::is_same< type1, Value_t >::value, "Incompatible iterators\n");
217 Объявляет — size_t ndest = 0;
218 Объявляет — uint32_t i = 0;
219 Цикл с условием — while (i < nrange_input)
221   Если (vrange_input[i].size() != 0)
223     Обновляет ndest операцией += с vrange_input[i++].size()
225   Иначе
227     Цикл — for (uint32_t k = i + 1; k < nrange_input; ++k)
229       Записывает в vrange_input[k - 1] значение vrange_input[k]
230     Операция — ;
231     Операция — --nrange_input
232   Операция — ;
233 Операция — ;
234 Если (nrange_input == 0)
234   Возвращает range<Value_t *>(dest.first, dest.first)
235 Если (nrange_input == 1)
235   Возвращает move_construct(dest, vrange_input[0])
236 Если (nrange_input == 2)
238   Возвращает merge_construct(dest, vrange_input[0], vrange_input[1], comp)
244 Объявляет — uint32_t pos[4] = { 0, 1, 2, 3 }, npos = nrange_input;
250 Если (less_range(vrange_input[pos[1]].first, pos[1], vrange_input[pos[0]].first, pos[0], comp))
253   Вызывает swap(pos[0], pos[1])
254 Операция — ;
255 Если (npos == 4 and less_range(vrange_input[pos[3]].first, pos[3], vrange_input[pos[2]].first, pos[2], comp))
258   Вызывает swap(pos[3], pos[2])
259 Операция — ;
260 Если (less_range(vrange_input[pos[2]].first, pos[2], vrange_input[pos[0]].first, pos[0], comp))
263   Вызывает swap(pos[0], pos[2])
264 Операция — ;
265 Если (npos == 4 and less_range(vrange_input[pos[3]].first, pos[3], vrange_input[pos[1]].first, pos[1], comp))
268   Вызывает swap(pos[1], pos[3])
269 Операция — ;
270 Если (less_range(vrange_input[pos[2]].first, pos[2], vrange_input[pos[1]].first, pos[1], comp))
273   Вызывает swap(pos[1], pos[2])
274 Операция — ;
276 Объявляет — Value_t *it_dest = dest.first;
277 Цикл с условием — while (npos > 2)
279   Вызывает util::construct_object(&(*(it_dest++)), std::move(*(vrange_input[pos[0]].first++)))
281   Если (vrange_input[pos[0]].size() == 0)
283     Записывает в pos[0] значение pos[1]
284     Записывает в pos[1] значение pos[2]
285     Записывает в pos[2] значение pos[3]
286     Операция — --npos
288   Иначе
290     Если (less_range (vrange_input[pos[1]].first, pos[1], vrange_input[pos[0]].first, pos[0], comp))
293       Вызывает swap(pos[0], pos[1])
294       Если (less_range (vrange_input[pos[2]].first, pos[2], vrange_input[pos[1]].first, pos[1], comp))
297         Вызывает swap(pos[1], pos[2])
298         Если (npos == 4 and less_range(vrange_input[pos[3]].first, pos[3], vrange_input[pos[2]].first, pos[2], comp))
303           Вызывает swap(pos[2], pos[3])
304         Операция — ;
305       Операция — ;
306     Операция — ;
307   Операция — ;
308 Операция — ;
310 Объявляет — range<Value_t *> raux1(dest.first, it_dest), raux2(it_dest, dest.last);
311 Если (pos[0] < pos[1])
313   Возвращает concat(raux1, merge_construct(raux2, vrange_input[pos[0]], vrange_input[pos[1]], comp))
317 Иначе
319   Возвращает concat(raux1, merge_construct(raux2, vrange_input[pos[1]], vrange_input[pos[0]], comp))
```

<a id="sym-1746326"></a>

## boost::sort::common::merge_level4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/merge_vector.hpp, строка 55 · function

```
void boost::sort::common::merge_level4(range<Iter1_t> dest,std::vector<range<Iter2_t>> & v_input,std::vector<range<Iter1_t>> & v_output,Compare comp)
```

AST · строки 55–85

```
58 Операция — typedef range<Iter1_t> range1_t;
59 Операция — typedef util::value_iter<Iter1_t> type1;
60 Операция — typedef util::value_iter<Iter2_t> type2;
61 Операция — static_assert (std::is_same< type1, type2 >::value, "Incompatible iterators\n");
64 Вызывает v_output.clear()
65 Если (v_input.size() == 0)
65   Завершает вызов без значения
66 Если (v_input.size() == 1)
68   Вызывает v_output.emplace_back(move_forward(dest, v_input[0]))
69   Завершает вызов без значения
72 Объявляет — uint32_t nrange = v_input.size();
73 Объявляет — uint32_t pos_ini = 0;
74 Цикл с условием — while (pos_ini < v_input.size())
76   Объявляет — uint32_t nmerge = (nrange + 3) >> 2;
77   Объявляет — uint32_t nelem = (nrange + nmerge - 1) / nmerge;
78   Объявляет — range1_t rz = full_merge4(dest, &v_input[pos_ini], nelem, comp);
79   Вызывает v_output.emplace_back(rz)
80   Записывает в dest.first значение rz.last
81   Обновляет pos_ini операцией += с nelem
82   Обновляет nrange операцией -= с nelem
84 Завершает вызов без значения
```

<a id="sym-1746327"></a>

## boost::sort::common::uninit_merge_level4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/merge_vector.hpp, строка 102 · function

```
void boost::sort::common::uninit_merge_level4(range<Value_t * > dest,std::vector<range<Iter_t>> & v_input,std::vector<range<Value_t * >> & v_output,Compare comp)
```

AST · строки 102–132

```
106 Операция — typedef range<Value_t *> range1_t;
107 Операция — typedef util::value_iter<Iter_t> type1;
108 Операция — static_assert (std::is_same< type1, Value_t >::value, "Incompatible iterators\n");
111 Вызывает v_output.clear()
112 Если (v_input.size() == 0)
112   Завершает вызов без значения
113 Если (v_input.size() == 1)
115   Вызывает v_output.emplace_back(move_construct(dest, v_input[0]))
116   Завершает вызов без значения
117 Операция — ;
119 Объявляет — uint32_t nrange = v_input.size();
120 Объявляет — uint32_t pos_ini = 0;
121 Цикл с условием — while (pos_ini < v_input.size())
123   Объявляет — uint32_t nmerge = (nrange + 3) >> 2;
124   Объявляет — uint32_t nelem = (nrange + nmerge - 1) / nmerge;
125   Объявляет — range1_t rz = uninit_full_merge4(dest, &v_input[pos_ini], nelem, comp);
126   Вызывает v_output.emplace_back(rz)
127   Записывает в dest.first значение rz.last
128   Обновляет pos_ini операцией += с nelem
129   Обновляет nrange операцией -= с nelem
130 Операция — ;
131 Завершает вызов без значения
```

<a id="sym-1746328"></a>

## boost::sort::common::merge_vector4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/merge_vector.hpp, строка 150 · function

```
range<Iter2_t> boost::sort::common::merge_vector4(range<Iter1_t> range_input,range<Iter2_t> range_output,std::vector<range<Iter1_t>> & v_input,std::vector<range<Iter2_t>> & v_output,Compare comp)
```

AST · строки 150–190

```
156 Операция — typedef range<Iter2_t> range2_t;
157 Операция — typedef util::value_iter<Iter1_t> type1;
158 Операция — typedef util::value_iter<Iter2_t> type2;
159 Операция — static_assert (std::is_same< type1, type2 >::value, "Incompatible iterators\n");
162 Вызывает v_output.clear()
163 Если (v_input.size() == 0)
165   Возвращает range2_t(range_output.first, range_output.first)
166 Операция — ;
167 Если (v_input.size() == 1)
169   Возвращает move_forward(range_output, v_input[0])
170 Операция — ;
171 Объявляет — bool sw = false;
172 Объявляет — uint32_t nrange = v_input.size();
174 Цикл с условием — while (nrange > 1)
176   Если (sw)
178     Вызывает merge_level4(range_input, v_output, v_input, comp)
179     Записывает в sw значение false
180     Записывает в nrange значение v_input.size()
182   Иначе
184     Вызывает merge_level4(range_output, v_input, v_output, comp)
185     Записывает в sw значение true
186     Записывает в nrange значение v_output.size()
187   Операция — ;
188 Операция — ;
189 Возвращает (sw) ? v_output[0] : move_forward(range_output, v_input[0])
```

<a id="sym-1746329"></a>

## boost::sort::common::mid3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/pivot.hpp, строка 44 · function

```
Iter_t boost::sort::common::mid3(Iter_t iter_1,Iter_t iter_2,Iter_t iter_3,Compare comp)
```

AST · строки 44–53

```
46 Объявляет — using std::swap;
47 Если (comp (*iter_2, *iter_1))
47   Вызывает swap ( *iter_2, *iter_1)
48 Если (comp (*iter_3, *iter_2))
49   Вызывает swap ( *iter_3, *iter_2)
50   Если (comp (*iter_2, *iter_1))
50     Вызывает swap ( *iter_2, *iter_1)
51 Операция — ;
52 Возвращает iter_2
```

<a id="sym-1746330"></a>

## boost::sort::common::pivot3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/pivot.hpp, строка 66 · function

```
void boost::sort::common::pivot3(Iter_t first,Iter_t last,Compare comp)
```

AST · строки 66–72

```
68 Объявляет — using std::swap;
69 Объявляет — auto N2 = (last - first) >> 1;
70 Объявляет — Iter_t it_val = mid3 (first + 1, first + N2, last - 1, comp);
71 Вызывает swap (*first, *it_val)
```

<a id="sym-1746331"></a>

## boost::sort::common::mid9

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/pivot.hpp, строка 92 · function

```
Iter_t boost::sort::common::mid9(Iter_t iter_1,Iter_t iter_2,Iter_t iter_3,Iter_t iter_4,Iter_t iter_5,Iter_t iter_6,Iter_t iter_7,Iter_t iter_8,Iter_t iter_9,Compare comp)
```

AST · строки 92–99

```
96 Возвращает mid3 (mid3 (iter_1, iter_2, iter_3, comp), mid3 (iter_4, iter_5, iter_6, comp), mid3 (iter_7, iter_8, iter_9, comp), comp)
```

<a id="sym-1746332"></a>

## boost::sort::common::pivot9

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/pivot.hpp, строка 113 · function

```
void boost::sort::common::pivot9(Iter_t first,Iter_t last,Compare comp)
```

AST · строки 113–121

```
115 Объявляет — using std::swap;
116 Объявляет — size_t cupo = (last - first) >> 3;
117 Объявляет — Iter_t itaux = mid9 (first + 1, first + cupo, first + 2 * cupo, first + 3 * cupo, first + 4 * cupo, first + 5 * cupo, first + 6 * cupo, first + 7 * cupo, last - 1, comp);
120 Вызывает swap (*first, *itaux)
```

<a id="sym-1746333"></a>

## boost::sort::common::range::range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/range.hpp, строка 46 · function

```
boost::sort::common::range::range(void)
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-1746334"></a>

## boost::sort::common::range::range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/range.hpp, строка 54 · function

```
boost::sort::common::range::range(const Iter_t & frs,const Iter_t & lst)
```

AST · строки 54–54

```
54 Инициализирует — : first(frs), last(lst)
54 Пустое тело функции.
```

<a id="sym-1746335"></a>

## boost::sort::common::range::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/range.hpp, строка 61 · function

```
bool boost::sort::common::range::empty(void) const
```

AST · строки 61–61

```
61 Возвращает (first == last)
```

<a id="sym-1746336"></a>

## boost::sort::common::range::not_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/range.hpp, строка 68 · function

```
bool boost::sort::common::range::not_empty(void) const
```

AST · строки 68–68

```
68 Возвращает (first != last)
```

<a id="sym-1746337"></a>

## boost::sort::common::range::valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/range.hpp, строка 75 · function

```
bool boost::sort::common::range::valid(void) const
```

AST · строки 75–75

```
75 Возвращает ((last - first) >= 0)
```

<a id="sym-1746338"></a>

## boost::sort::common::range::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/range.hpp, строка 82 · function

```
size_t boost::sort::common::range::size(void) const
```

AST · строки 82–82

```
82 Возвращает (last - first)
```

<a id="sym-1746339"></a>

## boost::sort::common::range::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/range.hpp, строка 89 · function

```
Iter_t boost::sort::common::range::front(void) const
```

AST · строки 89–89

```
89 Возвращает first
```

<a id="sym-1746340"></a>

## boost::sort::common::range::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/range.hpp, строка 96 · function

```
Iter_t boost::sort::common::range::back(void) const
```

AST · строки 96–96

```
96 Возвращает (last - 1)
```

<a id="sym-1746341"></a>

## boost::sort::common::concat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/range.hpp, строка 108 · function

```
range<Iter_t> boost::sort::common::concat(const range<Iter_t> & it1,const range<Iter_t> & it2)
```

AST · строки 108–111

```
110 Возвращает range<Iter_t>(it1.first, it2.last)
```

<a id="sym-1746342"></a>

## boost::sort::common::move_forward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/range.hpp, строка 122 · function

```
range<Iter2_t> boost::sort::common::move_forward(const range<Iter2_t> & dest,const range<Iter1_t> & src)
```

AST · строки 122–128

```
125 Вызывает assert(dest.size() >= src.size())
126 Объявляет — Iter2_t it_aux = util::move_forward(dest.first, src.first, src.last);
127 Возвращает range<Iter2_t>(dest.first, it_aux)
```

<a id="sym-1746343"></a>

## boost::sort::common::move_backward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/range.hpp, строка 139 · function

```
range<Iter2_t> boost::sort::common::move_backward(const range<Iter2_t> & dest,const range<Iter1_t> & src)
```

AST · строки 139–146

```
142 Вызывает assert(dest.size() >= src.size())
143 Объявляет — Iter2_t it_aux = util::move_backward(dest.first + src.size(), src.first, src.last);
145 Возвращает range<Iter2_t>(dest.first, dest.src.size())
```

<a id="sym-1746344"></a>

## boost::sort::common::move_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/range.hpp, строка 157 · function

```
range<Value_t * > boost::sort::common::move_construct(const range<Value_t * > & dest,const range<Iter_t> & src)
```

AST · строки 157–162

```
160 Объявляет — Value_t *ptr_aux = util::move_construct(dest.first, src.first, src.last);
161 Возвращает range<Value_t*>(dest.first, ptr_aux)
```

<a id="sym-1746345"></a>

## boost::sort::common::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/range.hpp, строка 171 · function

```
void boost::sort::common::destroy(range<Iter_t> rng)
```

Передаёт управление util::destroy с аргументами rng.first, rng.last. Сам вызов записан как отдельная инструкция.

AST · строки 171–174

```
173 Вызывает util::destroy(rng.first, rng.last)
```

<a id="sym-1746346"></a>

## boost::sort::common::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/range.hpp, строка 185 · function

```
range<Iter_t> boost::sort::common::initialize(const range<Iter_t> & rng,Value_t & val)
```

AST · строки 185–189

```
187 Вызывает util::initialize(rng.first, rng.last, val)
188 Возвращает rng
```

<a id="sym-1746347"></a>

## boost::sort::common::is_mergeable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/range.hpp, строка 202 · function

```
bool boost::sort::common::is_mergeable(const range<Iter1_t> & src1,const range<Iter2_t> & src2,Compare comp)
```

AST · строки 202–216

```
208 Операция — typedef util::value_iter<Iter1_t> type1;
209 Операция — typedef util::value_iter<Iter2_t> type2;
210 Операция — static_assert (std::is_same< type1, type2 >::value, "Incompatible iterators\n");
215 Возвращает comp(*(src2.front()), *(src1.back()))
```

<a id="sym-1746348"></a>

## boost::sort::common::is_mergeable_stable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/range.hpp, строка 229 · function

```
bool boost::sort::common::is_mergeable_stable(const range<Iter1_t> & src1,const range<Iter2_t> & src2,Compare comp)
```

AST · строки 229–243

```
235 Операция — typedef util::value_iter<Iter1_t> type1;
236 Операция — typedef util::value_iter<Iter2_t> type2;
237 Операция — static_assert (std::is_same< type1, type2 >::value, "Incompatible iterators\n");
242 Возвращает ! comp(*(src1.back()), *(src2.front()))
```

<a id="sym-1746349"></a>

## boost::sort::common::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/range.hpp, строка 260 · function

```
range<Iter3_t> boost::sort::common::merge(const range<Iter3_t> & dest,const range<Iter1_t> & src1,const range<Iter2_t> & src2,Compare comp)
```

AST · строки 260–267

```
264 Объявляет — Iter3_t it_aux = util::merge(src1.first, src1.last, src2.first, src2.last, dest.first, comp);
266 Возвращает range<Iter3_t>(dest.first, it_aux)
```

<a id="sym-1746350"></a>

## boost::sort::common::merge_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/range.hpp, строка 284 · function

```
range<Value_t * > boost::sort::common::merge_construct(const range<Value_t * > & dest,const range<Iter1_t> & src1,const range<Iter2_t> & src2,Compare comp)
```

AST · строки 284–292

```
289 Объявляет — Value_t * ptr_aux = util::merge_construct(src1.first, src1.last, src2.first, src2.last, dest.first, comp);
291 Возвращает range<Value_t*>(dest.first, ptr_aux)
```

<a id="sym-1746351"></a>

## boost::sort::common::merge_half

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/range.hpp, строка 309 · function

```
range<Iter2_t> boost::sort::common::merge_half(const range<Iter2_t> & dest,const range<Iter1_t> & src1,const range<Iter2_t> & src2,Compare comp)
```

AST · строки 309–316

```
313 Объявляет — Iter2_t it_aux = util::merge_half(src1.first, src1.last, src2.first, src2.last, dest.first, comp);
315 Возвращает range<Iter2_t>(dest.first, it_aux)
```

<a id="sym-1746352"></a>

## boost::sort::common::merge_uncontiguous

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/range.hpp, строка 331 · function

```
bool boost::sort::common::merge_uncontiguous(const range<Iter1_t> & src1,const range<Iter2_t> & src2,const range<Iter3_t> & aux,Compare comp)
```

Возвращает результат util::merge_uncontiguous с аргументами src1.first, src1.last, src2.first, src2.last, aux.first, comp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 331–337

```
335 Возвращает util::merge_uncontiguous(src1.first, src1.last, src2.first, src2.last, aux.first, comp)
```

<a id="sym-1746353"></a>

## boost::sort::common::merge_contiguous

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/range.hpp, строка 351 · function

```
range<Iter1_t> boost::sort::common::merge_contiguous(const range<Iter1_t> & src1,const range<Iter1_t> & src2,const range<Iter2_t> & buf,Compare comp)
```

AST · строки 351–357

```
355 Вызывает util::merge_contiguous(src1.first, src1.last, src2.last, buf.first, comp)
356 Возвращает concat(src1, src2)
```

<a id="sym-1746354"></a>

## boost::sort::common::merge_flow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/range.hpp, строка 376 · function

```
void boost::sort::common::merge_flow(range<Iter1_t> rng1,range<Iter2_t> rbuf,range<Iter1_t> rng2,Compare cmp)
```

AST · строки 376–402

```
382 Операция — typedef util::value_iter<Iter1_t> type1;
383 Операция — typedef util::value_iter<Iter2_t> type2;
384 Операция — static_assert (std::is_same< type1, type2 >::value, "Incompatible iterators\n");
390 Объявляет — range<Iter2_t> rbx(rbuf);
391 Объявляет — range<Iter1_t> rx1(rng1), rx2(rng2);
392 Вызывает assert(rbx.size() == rx1.size() && rx1.size() == rx2.size())
393 Цикл с условием — while (rx1.first != rx1.last)
395   Записывает в *(rx1.first++) значение (cmp(*rbx.first, *rx2.first)) ? std::move(*(rbx.first++)): std::move(*(rx2.first++))
398 Операция — ;
399 Если (rx2.first == rx2.last)
399   Завершает вызов без значения
400 Если (rbx.first == rbx.last)
400   Вызывает move_forward(rbuf, rng2)
401 Иначе
401   Вызывает merge_half(rbuf, rx2, rbx, cmp)
```

<a id="sym-1746355"></a>

## boost::sort::common::filter_iterator::filter_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/rearrange.hpp, строка 42 · function

```
boost::sort::common::filter_iterator::filter_iterator(Iter_data global_first)
```

AST · строки 42–42

```
42 Инициализирует — : origin(global_first)
42 Пустое тело функции.
```

<a id="sym-1746356"></a>

## boost::sort::common::filter_iterator::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/rearrange.hpp, строка 43 · function

```
size_t boost::sort::common::filter_iterator::operator ()(Iter_data itx) const
```

Возвращает результат size_t с аргументами itx - origin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает size_t(itx - origin)
```

<a id="sym-1746357"></a>

## boost::sort::common::filter_pos::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/rearrange.hpp, строка 51 · function

```
size_t boost::sort::common::filter_pos::operator ()(size_t pos) const
```

AST · строки 51–51

```
51 Возвращает pos
```

<a id="sym-1746358"></a>

## boost::sort::common::rearrange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/rearrange.hpp, строка 64 · function

```
void boost::sort::common::rearrange(Iter_data global_first,Iter_index itx_first,Iter_index itx_last,Filter_pos pos)
```

AST · строки 64–104

```
70 Операция — typedef util::value_iter<Iter_data> value_data;
71 Операция — typedef util::value_iter<Iter_index> value_index;
76 Вызывает assert((itx_last - itx_first) >= 0)
77 Объявляет — size_t pos_dest, pos_src, pos_ini;
78 Объявляет — size_t nelem = size_t(itx_last - itx_first);
79 Объявляет — Iter_data data = global_first;
80 Объявляет — Iter_index index = itx_first;
82 Записывает в pos_ini значение 0
83 Цикл с условием — while (pos_ini < nelem)
85   Цикл с условием — while (pos_ini < nelem && pos(index[pos_ini]) == pos_ini)
86     Операция — ++pos_ini
87   Если (pos_ini == nelem)
87     Завершает вызов без значения
88   Записывает в pos_dest значение pos_src = pos_ini
89   Объявляет — value_data aux = std::move(data[pos_ini]);
90   Объявляет — value_index itx_src = std::move(index[pos_ini]);
92   Цикл с условием — while ((pos_src = pos(itx_src)) != pos_ini)
94     Объявляет — using std::swap;
95     Записывает в data[pos_dest] значение std::move(data[pos_src])
96     Вызывает swap(itx_src, index[pos_src])
97     Записывает в pos_dest значение pos_src
98   Операция — ;
100   Записывает в data[pos_dest] значение std::move(aux)
101   Записывает в index[pos_ini] значение std::move(itx_src)
102   Операция — ++pos_ini
103 Операция — ;
```

<a id="sym-1746359"></a>

## boost::sort::common::scheduler::scheduler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/scheduler.hpp, строка 87 · function

```
boost::sort::common::scheduler::scheduler(void)
```

AST · строки 87–87

```
87 Инициализирует — : mp(), nelem(0)
87 Пустое тело функции.
```

<a id="sym-1746360"></a>

## boost::sort::common::scheduler::scheduler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/scheduler.hpp, строка 94 · prototype

```
boost::sort::common::scheduler::scheduler(scheduler && VT)
```

Явное объявление · строки 94–94

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1746361"></a>

## boost::sort::common::scheduler::scheduler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/scheduler.hpp, строка 95 · prototype

```
boost::sort::common::scheduler::scheduler(const scheduler & VT)
```

Явное объявление · строки 95–95

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1746362"></a>

## boost::sort::common::scheduler::~scheduler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/scheduler.hpp, строка 101 · function

```
boost::sort::common::scheduler::~scheduler(void)
```

Передаёт управление mp.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 101–101

```
101 Вызывает mp.clear()
```

<a id="sym-1746363"></a>

## boost::sort::common::scheduler::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/scheduler.hpp, строка 109 · prototype

```
scheduler & boost::sort::common::scheduler::operator =(const scheduler & VT)
```

Явное объявление · строки 109–109

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1746364"></a>

## boost::sort::common::scheduler::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/scheduler.hpp, строка 117 · function

```
size_t boost::sort::common::scheduler::size(void) const
```

AST · строки 117–121

```
119 Объявляет — lock_t s(spl);
120 Возвращает nelem
```

<a id="sym-1746365"></a>

## boost::sort::common::scheduler::clear_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/scheduler.hpp, строка 127 · function

```
void boost::sort::common::scheduler::clear_all(void)
```

AST · строки 127–132

```
129 Объявляет — lock_t s(spl);
130 Вызывает mp.clear()
131 Записывает в nelem значение 0
```

<a id="sym-1746366"></a>

## boost::sort::common::scheduler::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/scheduler.hpp, строка 143 · function

```
void boost::sort::common::scheduler::insert(Func_t & f)
```

AST · строки 143–156

```
145 Объявляет — lock_t s(spl);
146 Объявляет — key_t th_id = std::this_thread::get_id();
147 Объявляет — it_map itmp = mp.find(th_id);
148 Если (itmp == mp.end())
150   Объявляет — auto aux = mp.emplace(th_id, deque_t());
151   Если (aux.second == false)
151     Выбрасывает исключение — throw std::bad_alloc();
152   Записывает в itmp значение aux.first
153 Операция — ;
154 Вызывает itmp->second.emplace_back(std::move(f))
155 Операция — nelem++
```

<a id="sym-1746367"></a>

## boost::sort::common::scheduler::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/scheduler.hpp, строка 167 · function

```
void boost::sort::common::scheduler::emplace(Args &&...args)
```

AST · строки 167–180

```
169 Объявляет — lock_t s(spl);
170 Объявляет — key_t th_id = std::this_thread::get_id();
171 Объявляет — it_map itmp = mp.find(th_id);
172 Если (itmp == mp.end())
174   Объявляет — auto aux = mp.emplace(th_id, deque_t());
175   Если (aux.second == false)
175     Выбрасывает исключение — throw std::bad_alloc();
176   Записывает в itmp значение aux.first
177 Операция — ;
178 Вызывает itmp->second.emplace_back(std::forward <Args>(args) ...)
179 Операция — nelem++
```

<a id="sym-1746368"></a>

## boost::sort::common::scheduler::insert_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/scheduler.hpp, строка 190 · function

```
void boost::sort::common::scheduler::insert_range(it_func first,it_func last)
```

AST · строки 190–218

```
195 Операция — typedef util::value_iter<it_func> value2_t;
196 Операция — static_assert (std::is_same< Func_t, value2_t >::value, "Incompatible iterators\n");
202 Вызывает assert((last - first) > 0)
204 Объявляет — lock_t s(spl);
205 Объявляет — key_t th_id = std::this_thread::get_id();
206 Объявляет — it_map itmp = mp.find(th_id);
207 Если (itmp == mp.end())
209   Объявляет — auto aux = mp.emplace(th_id, deque_t());
210   Если (aux.second == true)
210     Выбрасывает исключение — throw std::bad_alloc();
211   Записывает в itmp значение aux.first
212 Операция — ;
213 Цикл с условием — while (first != last)
215   Вызывает itmp->second.emplace_back(std::move(*(first++)))
216   Операция — nelem++
217 Операция — ;
```

<a id="sym-1746369"></a>

## boost::sort::common::scheduler::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/scheduler.hpp, строка 229 · function

```
bool boost::sort::common::scheduler::extract(Func_t & f)
```

AST · строки 229–251

```
231 Объявляет — lock_t s(spl);
232 Если (nelem == 0)
232   Возвращает false
233 Объявляет — key_t th_id = std::this_thread::get_id();
234 Объявляет — it_map itmp = mp.find(th_id);
235 Если (itmp != mp.end() and not itmp->second.empty())
237   Записывает в f значение std::move(itmp->second.back())
238   Вызывает itmp->second.pop_back()
239   Операция — --nelem
240   Возвращает true
241 Операция — ;
242 Цикл — for (itmp = mp.begin(); itmp != mp.end(); ++itmp)
244   Если (itmp->second.empty())
244     Переходит к следующей итерации — continue;
245   Записывает в f значение std::move(itmp->second.back())
246   Вызывает itmp->second.pop_back()
247   Операция — --nelem
248   Возвращает true
250 Возвращает false
```

<a id="sym-1746370"></a>

## boost::sort::common::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/scheduler.hpp, строка 258 · function

```
std::ostream & boost::sort::common::operator <<(std::ostream & out,const std::deque<Args...> & dq)
```

Границы Ctags · строки 258–264

```
260 Цикл — for (uint32_t i = 0; i < dq.size(); ++i)
261   Операция — out << dq[i] << " "
262 Операция — out << std::endl
263 Возвращает out
```

<a id="sym-1746371"></a>

## boost::sort::common::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/scheduler.hpp, строка 267 · function

```
std::ostream & boost::sort::common::operator <<(std::ostream & out,const scheduler<Func_t,Allocator> & sch)
```

Границы Ctags · строки 267–277

```
270 Объявляет — std::unique_lock < spinlock_t > s(sch.spl);
271 Операция — out << "Nelem :" << sch.nelem << std::endl
272 Цикл — for (auto it = sch.mp.begin(); it != sch.mp.end(); ++it)
274   Операция — out << it->first << "  :" << it->second << std::endl
276 Возвращает out
```

<a id="sym-1746372"></a>

## boost::sort::common::is_stable_sorted_forward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/sort_basic.hpp, строка 50 · function

```
Iter_t boost::sort::common::is_stable_sorted_forward(Iter_t first,Iter_t last,Compare comp=Compare ())
```

AST · строки 50–60

```
53 Ветка препроцессора — #ifdef __BS_DEBUG
54   Вызывает assert ( (last- first) >= 0)
56 Если ((last - first) < 2)
56   Возвращает first
57 Объявляет — Iter_t it2 = first + 1;
58 Цикл — for (Iter_t it1 = first; it2 != last && ! comp(*it2, *it1); it1 = it2++)
58   Операция — ;
59 Возвращает it2
```

<a id="sym-1746373"></a>

## boost::sort::common::is_reverse_stable_sorted_forward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/sort_basic.hpp, строка 73 · function

```
Iter_t boost::sort::common::is_reverse_stable_sorted_forward(Iter_t first,Iter_t last,Compare comp=Compare ())
```

AST · строки 73–83

```
76 Ветка препроцессора — #ifdef __BS_DEBUG
77   Вызывает assert ( (last- first) >= 0)
79 Если ((last - first) < 2)
79   Возвращает first
80 Объявляет — Iter_t it2 = first + 1;
81 Цикл — for (Iter_t it1 = first; it2 != last && comp(*it2, *it1); it1 = it2++)
81   Операция — ;
82 Возвращает it2
```

<a id="sym-1746374"></a>

## boost::sort::common::number_stable_sorted_forward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/sort_basic.hpp, строка 96 · function

```
size_t boost::sort::common::number_stable_sorted_forward(Iter_t first,Iter_t last,size_t min_process,Compare comp=Compare ())
```

AST · строки 96–120

```
100 Ветка препроцессора — #ifdef __BS_DEBUG
101   Вызывает assert ( (last- first) >= 0)
103 Если ((last - first) < 2)
103   Возвращает 0
106 Объявляет — Iter_t it2 = first + 1;
107 Цикл — for (Iter_t it1 = first; it2 != last && ! comp(*it2, *it1); it1 = it2++)
107   Операция — ;
108 Объявляет — size_t nsorted = size_t ( it2 - first);
109 Если ( nsorted != 1)
110   Возвращает (nsorted >= min_process) ? nsorted: 0
113 Записывает в it2 значение first + 1
114 Цикл — for (Iter_t it1 = first; it2 != last && comp(*it2, *it1); it1 = it2++)
114   Операция — ;
115 Записывает в nsorted значение size_t ( it2 - first)
117 Если ( nsorted < min_process)
117   Возвращает 0
118 Вызывает util::reverse ( first , it2)
119 Возвращает nsorted
```

<a id="sym-1746375"></a>

## boost::sort::common::is_stable_sorted_backward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/sort_basic.hpp, строка 134 · function

```
Iter_t boost::sort::common::is_stable_sorted_backward(Iter_t first,Iter_t last,Compare comp=Compare ())
```

AST · строки 134–144

```
137 Ветка препроцессора — #ifdef __BS_DEBUG
138   Вызывает assert ( (last- first) >= 0)
140 Если ((last - first) < 2)
140   Возвращает first
141 Объявляет — Iter_t itaux = last - 1;
142 Цикл с условием — while (itaux != first && ! comp(*itaux, *(itaux - 1)))
142   Операция — --itaux
142 Операция — ;
143 Возвращает itaux
```

<a id="sym-1746376"></a>

## boost::sort::common::is_reverse_stable_sorted_backward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/sort_basic.hpp, строка 157 · function

```
Iter_t boost::sort::common::is_reverse_stable_sorted_backward(Iter_t first,Iter_t last,Compare comp=Compare ())
```

AST · строки 157–167

```
160 Ветка препроцессора — #ifdef __BS_DEBUG
161   Вызывает assert ( (last- first) >= 0)
163 Если ((last - first) < 2)
163   Возвращает first
164 Объявляет — Iter_t itaux = last - 1;
165 Цикл — for (; itaux != first && comp(*itaux, *(itaux - 1)); --itaux)
165   Операция — ;
166 Возвращает itaux
```

<a id="sym-1746377"></a>

## boost::sort::common::number_stable_sorted_backward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/sort_basic.hpp, строка 181 · function

```
size_t boost::sort::common::number_stable_sorted_backward(Iter_t first,Iter_t last,size_t min_process,Compare comp=Compare ())
```

AST · строки 181–201

```
185 Ветка препроцессора — #ifdef __BS_DEBUG
186   Вызывает assert ( (last- first) >= 0)
188 Если ((last - first) < 2)
188   Возвращает 0
189 Объявляет — Iter_t itaux = last - 1;
190 Цикл с условием — while (itaux != first && ! comp(*itaux, *(itaux - 1)))
190   Операция — --itaux
190 Операция — ;
191 Объявляет — size_t nsorted = size_t ( last - itaux);
192 Если ( nsorted != 1)
193   Возвращает ( nsorted >= min_process)?nsorted: 0
195 Записывает в itaux значение last - 1
196 Цикл — for (; itaux != first && comp(*itaux, *(itaux - 1)); --itaux)
196   Операция — ;
197 Записывает в nsorted значение size_t ( last - itaux)
198 Если ( nsorted < min_process)
198   Возвращает 0
199 Вызывает util::reverse ( itaux, last )
200 Возвращает nsorted
```

<a id="sym-1746378"></a>

## boost::sort::common::internal_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/sort_basic.hpp, строка 214 · function

```
void boost::sort::common::internal_sort(const range<Iter1_t> & rng1,const range<Iter2_t> & rng2,Compare comp,uint32_t level,bool even=true)
```

AST · строки 214–251

```
221 Операция — typedef value_iter<Iter1_t> value_t;
222 Операция — typedef value_iter<Iter2_t> value2_t;
223 Операция — static_assert (std::is_same< value_t, value2_t>::value, "Incompatible iterators\n");
229 Ветка препроцессора — #ifdef __BS_DEBUG
230   Вызывает assert (rng1.size ( ) == rng2.size ( ) )
232 Объявляет — size_t nelem = (rng1.size() + 1) >> 1;
234 Объявляет — range<Iter1_t> rng1_left(rng1.first, rng1.first + nelem), rng1_right(rng1.first + nelem, rng1.last);
237 Объявляет — range<Iter2_t> rng2_left(rng2.first, rng2.first + nelem), rng2_right(rng2.first + nelem, rng2.last);
240 Если (nelem <= 32 && (level & 1) == even)
242   Вызывает insert_sort(rng1_left.first, rng1_left.last, comp)
243   Вызывает insert_sort(rng1_right.first, rng1_right.last, comp)
245 Иначе
247   Вызывает internal_sort(rng2_left, rng1_left, comp, level + 1, even)
248   Вызывает internal_sort(rng2_right, rng1_right, comp, level + 1, even)
249 Операция — ;
250 Вызывает merge(rng2, rng1_left, rng1_right, comp)
```

<a id="sym-1746379"></a>

## boost::sort::common::range_sort_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/sort_basic.hpp, строка 262 · function

```
void boost::sort::common::range_sort_data(const range<Iter1_t> & rng_data,const range<Iter2_t> & rng_aux,Compare comp)
```

AST · строки 262–288

```
268 Операция — typedef value_iter<Iter1_t> value_t;
269 Операция — typedef value_iter<Iter2_t> value2_t;
270 Операция — static_assert (std::is_same< value_t, value2_t>::value, "Incompatible iterators\n");
276 Ветка препроцессора — #ifdef __BS_DEBUG
277   Вызывает assert ( rng_data.size() == rng_aux.size())
280 Объявляет — const uint32_t sort_min = 32;
281 Если (rng_data.size() <= sort_min)
283   Вызывает insert_sort(rng_data.first, rng_data.last, comp)
284   Завершает вызов без значения
285 Операция — ;
287 Вызывает internal_sort(rng_aux, rng_data, comp, 0, true)
```

<a id="sym-1746380"></a>

## boost::sort::common::range_sort_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/sort_basic.hpp, строка 299 · function

```
void boost::sort::common::range_sort_buffer(const range<Iter1_t> & rng_data,const range<Iter2_t> & rng_aux,Compare comp)
```

AST · строки 299–326

```
305 Операция — typedef value_iter<Iter1_t> value_t;
306 Операция — typedef value_iter<Iter2_t> value2_t;
307 Операция — static_assert (std::is_same< value_t, value2_t>::value, "Incompatible iterators\n");
313 Ветка препроцессора — #ifdef __BS_DEBUG
314   Вызывает assert ( rng_data.size() == rng_aux.size())
317 Объявляет — const uint32_t sort_min = 32;
318 Если (rng_data.size() <= sort_min)
320   Вызывает insert_sort(rng_data.first, rng_data.last, comp)
321   Вызывает move_forward(rng_aux, rng_data)
322   Завершает вызов без значения
323 Операция — ;
325 Вызывает internal_sort(rng_data, rng_aux, comp, 0, false)
```

<a id="sym-1746381"></a>

## boost::sort::common::spinlock_t::spinlock_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/spinlock.hpp, строка 51 · function

```
boost::sort::common::spinlock_t::spinlock_t()
```

AST · строки 51–51

```
51 Вызывает af.clear ( )
```

<a id="sym-1746382"></a>

## boost::sort::common::spinlock_t::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/spinlock.hpp, строка 57 · function

```
void boost::sort::common::spinlock_t::lock()
```

AST · строки 57–63

```
59 Цикл с условием — while (af.test_and_set (std::memory_order_acquire))
61   Вызывает std::this_thread::yield ( )
```

<a id="sym-1746383"></a>

## boost::sort::common::spinlock_t::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/spinlock.hpp, строка 71 · function

```
bool boost::sort::common::spinlock_t::try_lock()
```

AST · строки 71–74

```
73 Возвращает !af.test_and_set (std::memory_order_acquire)
```

<a id="sym-1746384"></a>

## boost::sort::common::spinlock_t::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/spinlock.hpp, строка 80 · function

```
void boost::sort::common::spinlock_t::unlock()
```

AST · строки 80–80

```
80 Вызывает af.clear (std::memory_order_release)
```

<a id="sym-1746385"></a>

## boost::sort::common::stack_cnc::stack_cnc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/stack_cnc.hpp, строка 76 · function

```
boost::sort::common::stack_cnc::stack_cnc(void)
```

AST · строки 76–76

```
76 Инициализирует — : v_t()
76 Пустое тело функции.
```

<a id="sym-1746386"></a>

## boost::sort::common::stack_cnc::stack_cnc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/stack_cnc.hpp, строка 83 · prototype

```
boost::sort::common::stack_cnc::stack_cnc(stack_cnc &&)
```

Явное объявление · строки 83–83

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1746387"></a>

## boost::sort::common::stack_cnc::~stack_cnc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/stack_cnc.hpp, строка 89 · function

```
boost::sort::common::stack_cnc::~stack_cnc(void)
```

Передаёт управление v_t.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 89–89

```
89 Вызывает v_t.clear()
```

<a id="sym-1746388"></a>

## boost::sort::common::stack_cnc::emplace_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/stack_cnc.hpp, строка 98 · function

```
void boost::sort::common::stack_cnc::emplace_back(Args &&...args)
```

AST · строки 98–102

```
100 Объявляет — std::lock_guard < spinlock_t > guard(spl);
101 Вызывает v_t.emplace_back(std::forward< Args > (args)...)
```

<a id="sym-1746389"></a>

## boost::sort::common::stack_cnc::pop_move_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/stack_cnc.hpp, строка 112 · function

```
bool boost::sort::common::stack_cnc::pop_move_back(value_type & P)
```

AST · строки 112–119

```
114 Объявляет — std::lock_guard < spinlock_t > S(spl);
115 Если (v_t.size() == 0)
115   Возвращает false
116 Записывает в P значение std::move(v_t.back())
117 Вызывает v_t.pop_back()
118 Возвращает true
```

<a id="sym-1746390"></a>

## boost::sort::common::stack_cnc::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/stack_cnc.hpp, строка 127 · function

```
stack_cnc & boost::sort::common::stack_cnc::push_back(const std::vector<value_type,Allocator2> & v_other)
```

Границы Ctags · строки 127–135

```
129 Объявляет — std::lock_guard < spinlock_t > guard(spl);
130 Цикл — for (size_type i = 0; i < v_other.size(); ++i)
132   Вызывает v_t.push_back(v_other[i])
134 Возвращает *this
```

<a id="sym-1746391"></a>

## boost::sort::common::now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/time_measure.hpp, строка 40 · function

```
time_point boost::sort::common::now()
```

Возвращает результат chrn::steady_clock::now с аргументами  . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает chrn::steady_clock::now( )
```

<a id="sym-1746392"></a>

## boost::sort::common::subtract_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/time_measure.hpp, строка 49 · function

```
double boost::sort::common::subtract_time(const time_point & t1,const time_point & t2)
```

AST · строки 49–54

```
51 Объявляет — chrn::duration<double> time_span = chrn::duration_cast < chrn::duration < double > > ( t1 - t2 );
53 Возвращает time_span.count( )
```

<a id="sym-1746393"></a>

## boost::sort::common::util::nbits32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/algorithm.hpp, строка 114 · function

```
uint32_t boost::sort::common::util::nbits32(uint32_t num)
```

AST · строки 114–119

```
116 Объявляет — int Pos = (num & 0xffff0000U) ? 16 : 0;
117 Если ((num >> Pos) & 0xff00U)
117   Обновляет Pos операцией += с 8
118 Возвращает (tmsb[num >> Pos] + Pos)
```

<a id="sym-1746394"></a>

## boost::sort::common::util::nbits64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/algorithm.hpp, строка 128 · function

```
uint32_t boost::sort::common::util::nbits64(uint64_t num)
```

AST · строки 128–134

```
130 Объявляет — uint32_t Pos = (num & 0xffffffff00000000ULL) ? 32 : 0;
131 Если ((num >> Pos) & 0xffff0000ULL)
131   Обновляет Pos операцией += с 16
132 Если ((num >> Pos) & 0xff00ULL)
132   Обновляет Pos операцией += с 8
133 Возвращает (tmsb[num >> Pos] + Pos)
```

<a id="sym-1746395"></a>

## boost::sort::common::util::construct_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/algorithm.hpp, строка 144 · function

```
void boost::sort::common::util::construct_object(Value_t * ptr,Args &&...args)
```

AST · строки 144–147

```
146 Операция — (::new (static_cast<void *>(ptr)) Value_t(std::forward< Args > (args)...))
```

<a id="sym-1746396"></a>

## boost::sort::common::util::destroy_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/algorithm.hpp, строка 155 · function

```
void boost::sort::common::util::destroy_object(Value_t * ptr)
```

AST · строки 155–158

```
157 Вызывает ptr->~Value_t()
```

<a id="sym-1746397"></a>

## boost::sort::common::util::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/algorithm.hpp, строка 169 · function

```
void boost::sort::common::util::initialize(Iter_t first,Iter_t last,Value_t & val)
```

AST · строки 169–190

```
174 Операция — typedef value_iter<Iter_t> value_t;
175 Операция — static_assert (std::is_same< Value_t, value_t >::value, "Incompatible iterators\n");
181 Если (first == last)
181   Завершает вызов без значения
182 Вызывает construct_object(&(*first), std::move(val))
184 Объявляет — Iter_t it1 = first, it2 = first + 1;
185 Цикл с условием — while (it2 != last)
187   Вызывает construct_object(&(*(it2++)), std::move(*(it1++)))
189 Записывает в val значение std::move(*(last - 1))
```

<a id="sym-1746398"></a>

## boost::sort::common::util::move_forward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/algorithm.hpp, строка 202 · function

```
Iter2_t boost::sort::common::util::move_forward(Iter2_t it_dest,Iter1_t first,Iter1_t last)
```

AST · строки 202–219

```
207 Операция — typedef value_iter<Iter1_t> value1_t;
208 Операция — typedef value_iter<Iter2_t> value2_t;
209 Операция — static_assert (std::is_same< value1_t, value2_t >::value, "Incompatible iterators\n");
215 Цикл с условием — while (first != last)
216   Записывает в *it_dest++ значение std::move(*first++)
218 Возвращает it_dest
```

<a id="sym-1746399"></a>

## boost::sort::common::util::move_backward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/algorithm.hpp, строка 230 · function

```
Iter2_t boost::sort::common::util::move_backward(Iter2_t it_dest,Iter1_t first,Iter1_t last)
```

AST · строки 230–247

```
235 Операция — typedef value_iter<Iter1_t> value1_t;
236 Операция — typedef value_iter<Iter2_t> value2_t;
237 Операция — static_assert (std::is_same< value1_t, value2_t >::value, "Incompatible iterators\n");
243 Цикл с условием — while (first != last)
244   Записывает в *(--it_dest) значение std::move (*(--last))
246 Возвращает it_dest
```

<a id="sym-1746400"></a>

## boost::sort::common::util::move_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/algorithm.hpp, строка 259 · function

```
Value_t * boost::sort::common::util::move_construct(Value_t * ptr,Iter_t first,Iter_t last)
```

AST · строки 259–276

```
264 Операция — typedef typename iterator_traits<Iter_t>::value_type value2_t;
265 Операция — static_assert (std::is_same< Value_t, value2_t >::value, "Incompatible iterators\n");
271 Цикл с условием — while (first != last)
273   Операция — ::new (static_cast<void *>(ptr++)) Value_t(std::move(*(first++)))
275 Возвращает ptr
```

<a id="sym-1746401"></a>

## boost::sort::common::util::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/algorithm.hpp, строка 285 · function

```
void boost::sort::common::util::destroy(Iter_t first,const Iter_t last)
```

AST · строки 285–289

```
287 Цикл с условием — while (first != last)
288   Вызывает destroy_object(&(*(first++)))
```

<a id="sym-1746402"></a>

## boost::sort::common::util::reverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/algorithm.hpp, строка 298 · function

```
void boost::sort::common::util::reverse(Iter_t first,Iter_t last)
```

AST · строки 298–301

```
300 Вызывает std::reverse ( first, last)
```

<a id="sym-1746403"></a>

## boost::sort::common::util::atomic_read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/atomic.hpp, строка 35 · function

```
T boost::sort::common::util::atomic_read(std::atomic<T> & at_var)
```

AST · строки 35–38

```
37 Возвращает std::atomic_load_explicit < T > (&at_var, std::memory_order_acquire)
```

<a id="sym-1746404"></a>

## boost::sort::common::util::atomic_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/atomic.hpp, строка 48 · function

```
T boost::sort::common::util::atomic_add(std::atomic<T> & at_var,T2 num)
```

AST · строки 48–53

```
50 Операция — static_assert (std::is_integral< T2 >::value, "Bad parameter");
51 Возвращает std::atomic_fetch_add_explicit <T> (&at_var, (T) num, std::memory_order_acq_rel)
```

<a id="sym-1746405"></a>

## boost::sort::common::util::atomic_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/atomic.hpp, строка 63 · function

```
T boost::sort::common::util::atomic_sub(std::atomic<T> & at_var,T2 num)
```

AST · строки 63–68

```
65 Операция — static_assert (std::is_integral< T2 >::value, "Bad parameter");
66 Возвращает std::atomic_fetch_sub_explicit <T> (&at_var, (T) num, std::memory_order_acq_rel)
```

<a id="sym-1746406"></a>

## boost::sort::common::util::atomic_write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/atomic.hpp, строка 77 · function

```
void boost::sort::common::util::atomic_write(std::atomic<T> & at_var,T2 num)
```

AST · строки 77–82

```
79 Операция — static_assert (std::is_integral< T2 >::value, "Bad parameter");
80 Вызывает std::atomic_store_explicit <T> (&at_var, (T) num, std::memory_order_release)
```

<a id="sym-1746407"></a>

## boost::sort::common::util::counter_guard::counter_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/atomic.hpp, строка 89 · function

```
boost::sort::common::util::counter_guard::counter_guard(atomic_t & counter)
```

AST · строки 89–89

```
89 Инициализирует — : count(counter)
89 Пустое тело функции.
```

<a id="sym-1746408"></a>

## boost::sort::common::util::counter_guard::~counter_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/atomic.hpp, строка 90 · function

```
boost::sort::common::util::counter_guard::~counter_guard()
```

Передаёт управление atomic_sub с аргументами count, 1. Сам вызов записан как отдельная инструкция.

AST · строки 90–90

```
90 Вызывает atomic_sub(count, 1)
```

<a id="sym-1746409"></a>

## boost::sort::common::util::circular_buffer::circular_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/circular_buffer.hpp, строка 71 · function

```
boost::sort::common::util::circular_buffer::circular_buffer(void)
```

AST · строки 71–76

```
72 Инициализирует — : ptr(nullptr), nelem(0), first_pos(0), initialized(false)
74 Записывает в ptr значение static_cast <Value_t*> (std::malloc (NMAX * sizeof(Value_t)))
75 Если (ptr == nullptr)
75   Выбрасывает исключение — throw std::bad_alloc();
```

<a id="sym-1746410"></a>

## boost::sort::common::util::circular_buffer::~circular_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/circular_buffer.hpp, строка 82 · function

```
boost::sort::common::util::circular_buffer::~circular_buffer()
```

AST · строки 82–89

```
84 Если (initialized)
85   Цикл — for (size_t i = 0; i < NMAX; ++i)
85     Вызывает (ptr + i)->~Value_t()
86   Записывает в initialized значение false
88 Вызывает std::free(static_cast <void*> (ptr))
```

<a id="sym-1746411"></a>

## boost::sort::common::util::circular_buffer::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/circular_buffer.hpp, строка 98 · function

```
void boost::sort::common::util::circular_buffer::initialize(Value_t & val)
```

AST · строки 98–106

```
100 Вызывает assert (initialized == false)
101 Операция — ::new (static_cast<void*>(ptr)) Value_t(std::move(val))
102 Цикл — for (size_t i = 1; i < NMAX; ++i)
103   Операция — ::new (static_cast<void*>(ptr + i)) Value_t(std::move(ptr[i - 1]))
104 Записывает в val значение std::move(ptr[NMAX - 1])
105 Записывает в initialized значение true
```

<a id="sym-1746412"></a>

## boost::sort::common::util::circular_buffer::destroy_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/circular_buffer.hpp, строка 112 · function

```
void boost::sort::common::util::circular_buffer::destroy_all(void)
```

Передаёт управление destroy с аргументами ptr, ptr + NMAX. Сам вызов записан как отдельная инструкция.

AST · строки 112–112

```
112 Вызывает destroy(ptr, ptr + NMAX)
```

<a id="sym-1746413"></a>

## boost::sort::common::util::circular_buffer::get_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/circular_buffer.hpp, строка 119 · function

```
Value_t * boost::sort::common::util::circular_buffer::get_buffer(void)
```

AST · строки 119–119

```
119 Возвращает ptr
```

<a id="sym-1746414"></a>

## boost::sort::common::util::circular_buffer::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/circular_buffer.hpp, строка 126 · function

```
bool boost::sort::common::util::circular_buffer::empty(void) const
```

AST · строки 126–126

```
126 Возвращает (nelem == 0)
```

<a id="sym-1746415"></a>

## boost::sort::common::util::circular_buffer::full

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/circular_buffer.hpp, строка 133 · function

```
bool boost::sort::common::util::circular_buffer::full(void) const
```

AST · строки 133–133

```
133 Возвращает (nelem == NMAX)
```

<a id="sym-1746416"></a>

## boost::sort::common::util::circular_buffer::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/circular_buffer.hpp, строка 140 · function

```
size_t boost::sort::common::util::circular_buffer::size(void) const
```

AST · строки 140–140

```
140 Возвращает nelem
```

<a id="sym-1746417"></a>

## boost::sort::common::util::circular_buffer::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/circular_buffer.hpp, строка 147 · function

```
size_t boost::sort::common::util::circular_buffer::capacity(void) const
```

AST · строки 147–147

```
147 Возвращает NMAX
```

<a id="sym-1746418"></a>

## boost::sort::common::util::circular_buffer::free_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/circular_buffer.hpp, строка 154 · function

```
size_t boost::sort::common::util::circular_buffer::free_size(void) const
```

AST · строки 154–154

```
154 Возвращает (NMAX - nelem)
```

<a id="sym-1746419"></a>

## boost::sort::common::util::circular_buffer::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/circular_buffer.hpp, строка 160 · function

```
void boost::sort::common::util::circular_buffer::clear(void)
```

AST · строки 160–160

```
160 Записывает в nelem значение first_pos = 0
```

<a id="sym-1746420"></a>

## boost::sort::common::util::circular_buffer::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/circular_buffer.hpp, строка 167 · function

```
Value_t & boost::sort::common::util::circular_buffer::front(void)
```

Границы Ctags · строки 167–173

```
169 Ветка препроцессора — #ifdef __BS_DEBUG
170   Вызывает assert (nelem > 0)
172 Возвращает (ptr[first_pos])
```

<a id="sym-1746421"></a>

## boost::sort::common::util::circular_buffer::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/circular_buffer.hpp, строка 180 · function

```
const Value_t & boost::sort::common::util::circular_buffer::front(void) const
```

Границы Ctags · строки 180–186

```
182 Ветка препроцессора — #ifdef __BS_DEBUG
183   Вызывает assert ( nelem > 0 )
185 Возвращает (ptr[first_pos])
```

<a id="sym-1746422"></a>

## boost::sort::common::util::circular_buffer::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/circular_buffer.hpp, строка 193 · function

```
Value_t & boost::sort::common::util::circular_buffer::back(void)
```

Границы Ctags · строки 193–199

```
195 Ветка препроцессора — #ifdef __BS_DEBUG
196   Вызывает assert ( nelem > 0 )
198 Возвращает (ptr[(first_pos + nelem - 1) & MASK])
```

<a id="sym-1746423"></a>

## boost::sort::common::util::circular_buffer::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/circular_buffer.hpp, строка 206 · function

```
const Value_t & boost::sort::common::util::circular_buffer::back(void) const
```

Границы Ctags · строки 206–212

```
208 Ветка препроцессора — #ifdef __BS_DEBUG
209   Вызывает assert ( nelem > 0 )
211 Возвращает (ptr[(first_pos + nelem - 1) & MASK])
```

<a id="sym-1746424"></a>

## boost::sort::common::util::circular_buffer::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/circular_buffer.hpp, строка 220 · function

```
Value_t & boost::sort::common::util::circular_buffer::operator [](uint32_t pos)
```

Границы Ctags · строки 220–226

```
222 Ветка препроцессора — #ifdef __BS_DEBUG
223   Вызывает assert ( nelem > 0 )
225 Возвращает ptr[(first_pos + pos) & MASK]
```

<a id="sym-1746425"></a>

## boost::sort::common::util::circular_buffer::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/circular_buffer.hpp, строка 234 · function

```
const Value_t & boost::sort::common::util::circular_buffer::operator [](uint32_t pos) const
```

Границы Ctags · строки 234–241

```
237 Ветка препроцессора — #ifdef __BS_DEBUG
238   Вызывает assert ( nelem > 0 )
240 Возвращает ptr[(first_pos + pos) & MASK]
```

<a id="sym-1746426"></a>

## boost::sort::common::util::circular_buffer::push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/circular_buffer.hpp, строка 248 · function

```
void boost::sort::common::util::circular_buffer::push_front(const Value_t & val)
```

AST · строки 248–257

```
250 Ветка препроцессора — #ifdef __BS_DEBUG
251   Вызывает assert ( nelem != NMAX)
253 Операция — ++nelem
254 Записывает в first_pos значение ((first_pos + MASK) & MASK)
255 Записывает в ptr[first_pos] значение val
```

<a id="sym-1746427"></a>

## boost::sort::common::util::circular_buffer::push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/circular_buffer.hpp, строка 264 · function

```
void boost::sort::common::util::circular_buffer::push_front(Value_t && val)
```

AST · строки 264–272

```
266 Ветка препроцессора — #ifdef __BS_DEBUG
267   Вызывает assert ( nelem != NMAX)
269 Операция — ++nelem
270 Записывает в first_pos значение ((first_pos + MASK) & MASK)
271 Записывает в ptr[first_pos] значение val
```

<a id="sym-1746428"></a>

## boost::sort::common::util::circular_buffer::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/circular_buffer.hpp, строка 279 · function

```
void boost::sort::common::util::circular_buffer::push_back(const Value_t & val)
```

AST · строки 279–285

```
281 Ветка препроцессора — #ifdef __BS_DEBUG
282   Вызывает assert ( nelem != NMAX)
284 Записывает в ptr[(first_pos + (nelem++)) & MASK] значение val
```

<a id="sym-1746429"></a>

## boost::sort::common::util::circular_buffer::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/circular_buffer.hpp, строка 292 · function

```
void boost::sort::common::util::circular_buffer::push_back(Value_t && val)
```

AST · строки 292–298

```
294 Ветка препроцессора — #ifdef __BS_DEBUG
295   Вызывает assert ( nelem != NMAX)
297 Записывает в ptr[(first_pos + (nelem++)) & MASK] значение std::move(val)
```

<a id="sym-1746430"></a>

## boost::sort::common::util::circular_buffer::pop_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/circular_buffer.hpp, строка 304 · function

```
void boost::sort::common::util::circular_buffer::pop_front(void)
```

AST · строки 304–311

```
306 Ветка препроцессора — #ifdef __BS_DEBUG
307   Вызывает assert ( nelem > 0 )
309 Операция — --nelem
310 Обновляет (++first_pos) операцией &= с MASK
```

<a id="sym-1746431"></a>

## boost::sort::common::util::circular_buffer::pop_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/circular_buffer.hpp, строка 317 · function

```
void boost::sort::common::util::circular_buffer::pop_back(void)
```

AST · строки 317–323

```
319 Ветка препроцессора — #ifdef __BS_DEBUG
320   Вызывает assert ( nelem > 0 )
322 Операция — --nelem
```

<a id="sym-1746432"></a>

## boost::sort::common::util::circular_buffer::pop_copy_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/circular_buffer.hpp, строка 326 · prototype

```
void boost::sort::common::util::circular_buffer::pop_copy_front(iter_t it_dest,size_t num)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746440)

<a id="sym-1746433"></a>

## boost::sort::common::util::circular_buffer::pop_move_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/circular_buffer.hpp, строка 329 · prototype

```
void boost::sort::common::util::circular_buffer::pop_move_front(iter_t it_dest,size_t num)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746441)

<a id="sym-1746434"></a>

## boost::sort::common::util::circular_buffer::pop_copy_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/circular_buffer.hpp, строка 332 · prototype

```
void boost::sort::common::util::circular_buffer::pop_copy_back(iter_t it_dest,size_t num)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746442)

<a id="sym-1746435"></a>

## boost::sort::common::util::circular_buffer::pop_move_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/circular_buffer.hpp, строка 335 · prototype

```
void boost::sort::common::util::circular_buffer::pop_move_back(iter_t it_dest,size_t num)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746443)

<a id="sym-1746436"></a>

## boost::sort::common::util::circular_buffer::push_copy_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/circular_buffer.hpp, строка 338 · prototype

```
void boost::sort::common::util::circular_buffer::push_copy_front(iter_t it_src,size_t num)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746444)

<a id="sym-1746437"></a>

## boost::sort::common::util::circular_buffer::push_move_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/circular_buffer.hpp, строка 341 · prototype

```
void boost::sort::common::util::circular_buffer::push_move_front(iter_t it_src,size_t num)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746445)

<a id="sym-1746438"></a>

## boost::sort::common::util::circular_buffer::push_copy_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/circular_buffer.hpp, строка 344 · prototype

```
void boost::sort::common::util::circular_buffer::push_copy_back(iter_t it_src,size_t num)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746446)

<a id="sym-1746439"></a>

## boost::sort::common::util::circular_buffer::push_move_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/circular_buffer.hpp, строка 347 · prototype

```
void boost::sort::common::util::circular_buffer::push_move_back(iter_t it_src,size_t num)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746447)

<a id="sym-1746440"></a>

## boost::sort::common::util::circular_buffer::pop_copy_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/circular_buffer.hpp, строка 369 · function

```
void boost::sort::common::util::circular_buffer::pop_copy_front(iter_t it_dest,size_t num)
```

AST · строки 369–385

```
371 Операция — static_assert ( std::is_same <value_iter<iter_t>, Value_t>::value, "Incompatible iterator");
373 Если (num == 0)
373   Завершает вызов без значения
374 Ветка препроцессора — #ifdef __BS_DEBUG
375   Вызывает assert ( num <= nelem)
377 Обновляет nelem операцией -= с num
378 Объявляет — size_t pos = first_pos;
379 Записывает в first_pos значение (first_pos + num) & MASK
380 Цикл — for (size_t i = 0; i < num; ++i)
382   Записывает в *(it_dest++) значение ptr[pos++ & MASK]
384 Обновляет first_pos операцией &= с MASK
```

<a id="sym-1746441"></a>

## boost::sort::common::util::circular_buffer::pop_move_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/circular_buffer.hpp, строка 397 · function

```
void boost::sort::common::util::circular_buffer::pop_move_front(iter_t it_dest,size_t num)
```

AST · строки 397–413

```
399 Операция — static_assert ( std::is_same <value_iter<iter_t>, Value_t>::value, "Incompatible iterator");
401 Если (num == 0)
401   Завершает вызов без значения
402 Ветка препроцессора — #ifdef __BS_DEBUG
403   Вызывает assert ( num <= nelem)
405 Обновляет nelem операцией -= с num
406 Объявляет — size_t pos = first_pos;
407 Записывает в first_pos значение (first_pos + num) & MASK
408 Цикл — for (size_t i = 0; i < num; ++i)
410   Записывает в *(it_dest++) значение std::move(ptr[pos++ & MASK])
412 Обновляет first_pos операцией &= с MASK
```

<a id="sym-1746442"></a>

## boost::sort::common::util::circular_buffer::pop_copy_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/circular_buffer.hpp, строка 424 · function

```
void boost::sort::common::util::circular_buffer::pop_copy_back(iter_t it_dest,size_t num)
```

AST · строки 424–438

```
426 Операция — static_assert ( std::is_same <value_iter<iter_t>, Value_t>::value, "Incompatible iterator");
428 Если (num == 0)
428   Завершает вызов без значения
429 Ветка препроцессора — #ifdef __BS_DEBUG
430   Вызывает assert ( num <= nelem)
432 Обновляет nelem операцией -= с num
433 Объявляет — size_t pos = (first_pos + nelem) & MASK;
434 Цикл — for (size_t i = 0; i < num; ++i)
436   Записывает в *(it_dest++) значение ptr[pos++ & MASK]
```

<a id="sym-1746443"></a>

## boost::sort::common::util::circular_buffer::pop_move_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/circular_buffer.hpp, строка 449 · function

```
void boost::sort::common::util::circular_buffer::pop_move_back(iter_t it_dest,size_t num)
```

AST · строки 449–463

```
451 Операция — static_assert ( std::is_same <value_iter<iter_t>, Value_t>::value, "Incompatible iterator");
453 Если (num == 0)
453   Завершает вызов без значения
454 Ветка препроцессора — #ifdef __BS_DEBUG
455   Вызывает assert ( num <= nelem)
457 Обновляет nelem операцией -= с num
458 Объявляет — size_t pos = (first_pos + nelem) & MASK;
459 Цикл — for (size_t i = 0; i < num; ++i)
461   Записывает в *(it_dest++) значение std::move(ptr[pos++ & MASK])
```

<a id="sym-1746444"></a>

## boost::sort::common::util::circular_buffer::push_copy_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/circular_buffer.hpp, строка 474 · function

```
void boost::sort::common::util::circular_buffer::push_copy_front(iter_t it_src,size_t num)
```

AST · строки 474–490

```
476 Операция — static_assert ( std::is_same <value_iter<iter_t>, Value_t>::value, "Incompatible iterator");
478 Если (num == 0)
478   Завершает вызов без значения
479 Ветка препроцессора — #ifdef __BS_DEBUG
480   Вызывает assert ( free_size() >= num)
482 Обновляет nelem операцией += с num
484 Записывает в first_pos значение (first_pos + NMAX - num) & MASK
485 Объявляет — size_t pos = first_pos;
486 Цикл — for (size_t i = 0; i < num; ++i)
488   Записывает в ptr[(pos++) & MASK] значение *(it_src++)
```

<a id="sym-1746445"></a>

## boost::sort::common::util::circular_buffer::push_move_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/circular_buffer.hpp, строка 501 · function

```
void boost::sort::common::util::circular_buffer::push_move_front(iter_t it_src,size_t num)
```

AST · строки 501–515

```
503 Операция — static_assert ( std::is_same <value_iter<iter_t>, Value_t>::value, "Incompatible iterator");
505 Если (num == 0)
505   Завершает вызов без значения
506 Ветка препроцессора — #ifdef __BS_DEBUG
507   Вызывает assert ( free_size() >= num)
509 Обновляет nelem операцией += с num
510 Объявляет — size_t pos = first_pos;
511 Цикл — for (size_t i = 0; i < num; ++i)
513   Записывает в ptr[(pos++) & MASK] значение std::move(*(it_src++))
```

<a id="sym-1746446"></a>

## boost::sort::common::util::circular_buffer::push_copy_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/circular_buffer.hpp, строка 526 · function

```
void boost::sort::common::util::circular_buffer::push_copy_back(iter_t it_src,size_t num)
```

AST · строки 526–540

```
528 Операция — static_assert ( std::is_same <value_iter<iter_t>, Value_t>::value, "Incompatible iterator");
530 Если (num == 0)
530   Завершает вызов без значения
531 Ветка препроцессора — #ifdef __BS_DEBUG
532   Вызывает assert ( free_size() >= num)
534 Объявляет — size_t pos = first_pos + nelem;
535 Обновляет nelem операцией += с num
536 Цикл — for (size_t i = 0; i < num; ++i)
538   Записывает в ptr[(pos++) & MASK] значение *(it_src++)
```

<a id="sym-1746447"></a>

## boost::sort::common::util::circular_buffer::push_move_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/circular_buffer.hpp, строка 551 · function

```
void boost::sort::common::util::circular_buffer::push_move_back(iter_t it_src,size_t num)
```

AST · строки 551–565

```
553 Операция — static_assert ( std::is_same <value_iter<iter_t>, Value_t>::value, "Incompatible iterator");
555 Если (num == 0)
555   Завершает вызов без значения
556 Ветка препроцессора — #ifdef __BS_DEBUG
557   Вызывает assert ( free_size() >= num)
559 Объявляет — size_t pos = first_pos + nelem;
560 Обновляет nelem операцией += с num
561 Цикл — for (size_t i = 0; i < num; ++i)
563   Записывает в ptr[(pos++) & MASK] значение std::move(*(it_src++))
```

<a id="sym-1746448"></a>

## boost::sort::common::util::insert_sorted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/insert.hpp, строка 60 · function

```
void boost::sort::common::util::insert_sorted(Iter1_t first,Iter1_t mid,Iter1_t last,Compare comp,Iter2_t it_aux)
```

AST · строки 60–95

```
66 Операция — typedef value_iter<Iter1_t> value_t;
67 Операция — typedef value_iter<Iter2_t> value2_t;
68 Операция — static_assert (std::is_same< value_t, value2_t>::value, "Incompatible iterators\n");
74 Если (mid == last)
74   Завершает вызов без значения
75 Если (first == mid)
75   Завершает вызов без значения
82 Вызывает move_forward(it_aux, mid, last)
85 Объявляет — size_t ndata = last - mid;
86 Объявляет — Iter1_t mv_first = mid, mv_last = mid;
88 Цикл — for (size_t i = ndata; i > 0; --i)
90   Записывает в mv_last значение mv_first
91   Записывает в mv_first значение std::upper_bound(first, mv_last, it_aux[i - 1], comp)
92   Объявляет — Iter1_t it1 = here::move_backward(mv_last + i, mv_first, mv_last);
93   Записывает в *(it1 - 1) значение std::move(it_aux[i - 1])
```

<a id="sym-1746449"></a>

## boost::sort::common::util::insert_sorted_backward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/insert.hpp, строка 98 · function

```
void boost::sort::common::util::insert_sorted_backward(Iter1_t first,Iter1_t mid,Iter1_t last,Compare comp,Iter2_t it_aux)
```

AST · строки 98–133

```
104 Операция — typedef value_iter<Iter1_t> value_t;
105 Операция — typedef value_iter<Iter2_t> value2_t;
106 Операция — static_assert (std::is_same< value_t, value2_t>::value, "Incompatible iterators\n");
112 Если (mid == last)
112   Завершает вызов без значения
113 Если (first == mid)
113   Завершает вызов без значения
119 Вызывает move_forward(it_aux, first, mid)
122 Объявляет — size_t ndata = mid - first;
123 Объявляет — Iter1_t mv_first = mid, mv_last = mid;
125 Цикл — for (size_t i = 0; i < ndata; ++i)
127   Записывает в mv_first значение mv_last
128   Записывает в mv_last значение std::lower_bound(mv_first, last, it_aux[i], comp)
129   Объявляет — Iter1_t it1 = move_forward(mv_first - (ndata - i), mv_first, mv_last);
130   Записывает в *(it1) значение std::move(it_aux[i])
```

<a id="sym-1746450"></a>

## boost::sort::common::util::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/merge.hpp, строка 85 · function

```
Iter3_t boost::sort::common::util::merge(Iter1_t buf1,const Iter1_t end_buf1,Iter2_t buf2,const Iter2_t end_buf2,Iter3_t buf_out,Compare comp)
```

AST · строки 85–130

```
91 Операция — typedef value_iter<Iter1_t> value1_t;
92 Операция — typedef value_iter<Iter2_t> value2_t;
93 Операция — typedef value_iter<Iter3_t> value3_t;
94 Операция — static_assert (std::is_same< value1_t, value2_t >::value, "Incompatible iterators\n");
96 Операция — static_assert (std::is_same< value3_t, value2_t >::value, "Incompatible iterators\n");
102 Объявляет — const size_t MIN_CHECK = 1024;
104 Если (size_t((end_buf1 - buf1) + (end_buf2 - buf2)) >= MIN_CHECK)
106   Если (buf1 == end_buf1)
106     Возвращает move_forward(buf_out, buf2, end_buf2)
107   Если (buf2 == end_buf2)
107     Возвращает move_forward(buf_out, buf1, end_buf1)
109   Если (! comp(*buf2, *(end_buf1 - 1)))
111     Объявляет — Iter3_t mid = move_forward(buf_out, buf1, end_buf1);
112     Возвращает move_forward(mid, buf2, end_buf2)
115   Если (comp(*(end_buf2 - 1), *buf1))
117     Объявляет — Iter3_t mid = move_forward(buf_out, buf2, end_buf2);
118     Возвращает move_forward(mid, buf1, end_buf1)
121 Цикл с условием — while ((buf1 != end_buf1) && (buf2 != end_buf2))
123   Записывает в *(buf_out++) значение (! comp(*buf2, *buf1)) ? std::move(*(buf1++)) : std::move(*(buf2++))
127 Возвращает (buf1 == end_buf1) ? move_forward(buf_out, buf2, end_buf2) : move_forward(buf_out, buf1, end_buf1)
```

<a id="sym-1746451"></a>

## boost::sort::common::util::merge_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/merge.hpp, строка 146 · function

```
Value_t * boost::sort::common::util::merge_construct(Iter1_t first1,const Iter1_t last1,Iter2_t first2,const Iter2_t last2,Value_t * it_out,Compare comp)
```

AST · строки 146–192

```
153 Операция — typedef value_iter<Iter1_t> type1;
154 Операция — typedef value_iter<Iter2_t> type2;
155 Операция — static_assert (std::is_same< Value_t, type1 >::value, "Incompatible iterators\n");
157 Операция — static_assert (std::is_same< Value_t, type2 >::value, "Incompatible iterators\n");
163 Объявляет — const size_t MIN_CHECK = 1024;
165 Если (size_t((last1 - first1) + (last2 - first2)) >= MIN_CHECK)
167   Если (first1 == last1)
167     Возвращает move_construct(it_out, first2, last2)
168   Если (first2 == last2)
168     Возвращает move_construct(it_out, first1, last1)
170   Если (! comp(*first2, *(last1 - 1)))
172     Объявляет — Value_t* mid = move_construct(it_out, first1, last1);
173     Возвращает move_construct(mid, first2, last2)
176   Если (comp(*(last2 - 1), *first1))
178     Объявляет — Value_t* mid = move_construct(it_out, first2, last2);
179     Возвращает move_construct(mid, first1, last1)
182 Цикл с условием — while (first1 != last1 && first2 != last2)
184   Вызывает construct_object((it_out++), (! comp(*first2, *first1)) ? std::move(*(first1++)) : std::move(*(first2++)))
189 Возвращает (first1 == last1) ? move_construct(it_out, first2, last2) : move_construct(it_out, first1, last1)
```

<a id="sym-1746452"></a>

## boost::sort::common::util::merge_half

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/merge.hpp, строка 210 · function

```
Iter2_t boost::sort::common::util::merge_half(Iter1_t buf1,const Iter1_t end_buf1,Iter2_t buf2,const Iter2_t end_buf2,Iter2_t buf_out,Compare comp)
```

AST · строки 210–252

```
216 Операция — typedef value_iter<Iter1_t> value1_t;
217 Операция — typedef value_iter<Iter2_t> value2_t;
218 Операция — static_assert (std::is_same< value1_t, value2_t >::value, "Incompatible iterators\n");
224 Ветка препроцессора — #ifdef __BS_DEBUG
225   Вызывает assert ( (buf2 - buf_out) == ( end_buf1 - buf1))
227 Объявляет — const size_t MIN_CHECK = 1024;
229 Если (size_t((end_buf1 - buf1) + (end_buf2 - buf2)) >= MIN_CHECK)
231   Если (buf1 == end_buf1)
231     Возвращает end_buf2
232   Если (buf2 == end_buf2)
232     Возвращает move_forward(buf_out, buf1, end_buf1)
234   Если (! comp(*buf2, *(end_buf1 - 1)))
236     Вызывает move_forward(buf_out, buf1, end_buf1)
237     Возвращает end_buf2
240   Если (comp(*(end_buf2 - 1), *buf1))
242     Объявляет — Iter2_t mid = move_forward(buf_out, buf2, end_buf2);
243     Возвращает move_forward(mid, buf1, end_buf1)
246 Цикл с условием — while ((buf1 != end_buf1) && (buf2 != end_buf2))
248   Записывает в *(buf_out++) значение (! comp(*buf2, *buf1)) ? std::move(*(buf1++)) : std::move(*(buf2++))
251 Возвращает (buf2 == end_buf2)? move_forward(buf_out, buf1, end_buf1) : end_buf2
```

<a id="sym-1746453"></a>

## boost::sort::common::util::merge_half_backward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/merge.hpp, строка 271 · function

```
Iter2_t boost::sort::common::util::merge_half_backward(Iter1_t buf1,Iter1_t end_buf1,Iter2_t buf2,Iter2_t end_buf2,Iter1_t end_buf_out,Compare comp)
```

AST · строки 271–318

```
278 Операция — typedef value_iter<Iter1_t> value1_t;
279 Операция — typedef value_iter<Iter2_t> value2_t;
280 Операция — static_assert (std::is_same< value1_t, value2_t >::value, "Incompatible iterators\n");
286 Ветка препроцессора — #ifdef __BS_DEBUG
287   Вызывает assert ((end_buf_out - end_buf1) == (end_buf2 - buf2) )
289 Объявляет — const size_t MIN_CHECK = 1024;
291 Если (size_t((end_buf1 - buf1) + (end_buf2 - buf2)) >= MIN_CHECK)
293   Если (buf2 == end_buf2)
293     Возвращает buf1
294   Если (buf1 == end_buf1)
295     Возвращает here::move_backward(end_buf_out, buf2, end_buf2)
297   Если (! comp(*buf2, *(end_buf1 - 1)))
299     Вызывает here::move_backward(end_buf_out, buf2, end_buf2)
300     Возвращает buf1
303   Если (comp(*(end_buf2 - 1), *buf1))
305     Объявляет — Iter1_t mid = here::move_backward(end_buf_out, buf1, end_buf1);
306     Возвращает here::move_backward(mid, buf2, end_buf2)
309 Цикл с условием — while ((buf1 != end_buf1) && (buf2 != end_buf2))
311   Записывает в *(--end_buf_out) значение (! comp(*(end_buf2 - 1), *(end_buf1 - 1))) ? std::move(*(--end_buf2)): std::move(*(--end_buf1))
316 Возвращает (buf1 == end_buf1) ? here::move_backward(end_buf_out, buf2, end_buf2) : buf1
```

<a id="sym-1746454"></a>

## boost::sort::common::util::merge_uncontiguous

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/merge.hpp, строка 336 · function

```
bool boost::sort::common::util::merge_uncontiguous(Iter1_t src1,const Iter1_t end_src1,Iter2_t src2,const Iter2_t end_src2,Iter3_t aux,Compare comp)
```

AST · строки 336–380

```
343 Операция — typedef value_iter<Iter1_t> type1;
344 Операция — typedef value_iter<Iter2_t> type2;
345 Операция — typedef value_iter<Iter3_t> type3;
346 Операция — static_assert (std::is_same< type1, type2 >::value, "Incompatible iterators\n");
348 Операция — static_assert (std::is_same< type3, type2 >::value, "Incompatible iterators\n");
354 Если (src1 == end_src1 || src2 == end_src2 || ! comp(*src2, *(end_src1 - 1)))
355   Возвращает true
357 Цикл с условием — while (src1 != end_src1 && ! comp(*src2, *src1))
358   Операция — ++src1
360 Объявляет — Iter3_t const end_aux = aux + (end_src1 - src1);
361 Объявляет — Iter2_t src2_first = src2;
362 Вызывает move_forward(aux, src1, end_src1)
364 Цикл с условием — while ((src1 != end_src1) && (src2 != end_src2))
366   Записывает в *(src1++) значение std::move((! comp(*src2, *aux)) ? *(aux++) : *(src2++))
369 Если (src2 == end_src2)
371   Цикл с условием — while (src1 != end_src1)
372     Записывает в *(src1++) значение std::move(*(aux++))
373   Вызывает move_forward(src2_first, aux, end_aux)
375 Иначе
377   Вызывает merge_half(aux, end_aux, src2, end_src2, src2_first, comp)
379 Возвращает false
```

<a id="sym-1746455"></a>

## boost::sort::common::util::merge_contiguous

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/merge.hpp, строка 397 · function

```
bool boost::sort::common::util::merge_contiguous(Iter1_t src1,Iter1_t src2,Iter1_t end_src2,Iter2_t buf,Compare comp)
```

AST · строки 397–424

```
403 Операция — typedef value_iter<Iter1_t> type1;
404 Операция — typedef value_iter<Iter2_t> type2;
405 Операция — static_assert (std::is_same< type1, type2 >::value, "Incompatible iterators\n");
411 Если (src1 == src2 || src2 == end_src2 || ! comp(*src2, *(src2 - 1)))
412   Возвращает true
414 Объявляет — Iter1_t end_src1 = src2;
415 Цикл с условием — while (src1 != end_src1 && ! comp(*src2, *src1))
416   Операция — ++src1
418 Если (src1 == end_src1)
418   Возвращает false
420 Объявляет — size_t nx = end_src1 - src1;
421 Вызывает move_forward(buf, src1, end_src1)
422 Вызывает merge_half(buf, buf + nx, src2, end_src2, src1, comp)
423 Возвращает false
```

<a id="sym-1746456"></a>

## boost::sort::common::util::merge_circular

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/merge.hpp, строка 440 · function

```
bool boost::sort::common::util::merge_circular(Iter1_t buf1,Iter1_t end_buf1,Iter2_t buf2,Iter2_t end_buf2,Circular & circ,Compare comp,Iter1_t & it1_out,Iter2_t & it2_out)
```

AST · строки 440–485

```
447 Операция — typedef value_iter<Iter1_t> type1;
448 Операция — typedef value_iter<Iter2_t> type2;
449 Операция — static_assert (std::is_same< type1, type2 >::value, "Incompatible iterators\n");
451 Операция — typedef typename Circular::value_t type3;
452 Операция — static_assert (std::is_same<type1, type3>::value, "Incompatible iterators\n");
458 Ветка препроцессора — #ifdef __BS_DEBUG
459   Вызывает assert ( circ.free_size() >= size_t ((end_buf1-buf1) + (end_buf2-buf2)))
462 Если (! comp(*buf2, *(end_buf1 - 1)))
464   Вызывает circ.push_move_back(buf1, (end_buf1 - buf1))
465   Записывает в it1_out значение end_buf1
466   Записывает в it2_out значение buf2
467   Возвращает true
469 Если (comp(*(end_buf2 - 1), *buf1))
471   Вызывает circ.push_move_back(buf2, (end_buf2 - buf2))
472   Записывает в it1_out значение buf1
473   Записывает в it2_out значение end_buf2
474   Возвращает false
476 Цикл с условием — while (buf1 != end_buf1 && buf2 != end_buf2)
478   Вызывает circ.push_back(comp(*buf2, *buf1) ? std::move(*(buf2++)) : std::move(*(buf1++)))
481 Записывает в it2_out значение buf2
482 Записывает в it1_out значение buf1
483 Объявляет — bool ret = (buf1 == end_buf1);
484 Возвращает ret
```

<a id="sym-1746457"></a>

## boost::sort::common::util::filter_pass::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/search.hpp, строка 30 · function

```
const key & boost::sort::common::util::filter_pass::operator ()(const T & val) const
```

Границы Ctags · строки 30–33

```
32 Возвращает val
```

<a id="sym-1746458"></a>

## boost::sort::common::util::internal_find_first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/search.hpp, строка 70 · function

```
Iter_t boost::sort::common::util::internal_find_first(Iter_t first,Iter_t last,const typename Filter::key & val,const Compare & comp=Compare (),Filter flt=Filter ())
```

AST · строки 70–84

```
75 Объявляет — Iter_t LI = first, LS = last - 1, it_out = first;
76 Цикл с условием — while (LI != LS)
78   Записывает в it_out значение LI + ((LS - LI) >> 1)
79   Если (comp(flt(*it_out), val))
80     Записывает в LI значение it_out + 1
81   Иначе
81     Записывает в LS значение it_out
83 Возвращает LS
```

<a id="sym-1746459"></a>

## boost::sort::common::util::internal_find_last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/search.hpp, строка 104 · function

```
Iter_t boost::sort::common::util::internal_find_last(Iter_t first,Iter_t last,const typename Filter::key & val,const Compare & comp=Compare (),Filter flt=Filter ())
```

AST · строки 104–117

```
109 Объявляет — Iter_t LI = first, LS = last - 1, it_out = first;
110 Цикл с условием — while (LI != LS)
112   Записывает в it_out значение LI + ((LS - LI + 1) >> 1)
113   Если (comp(val, flt(*it_out)))
113     Записывает в LS значение it_out - 1
114   Иначе
114     Записывает в LI значение it_out
116 Возвращает LS
```

<a id="sym-1746460"></a>

## boost::sort::common::util::find_first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/search.hpp, строка 143 · function

```
Iter_t boost::sort::common::util::find_first(Iter_t first,Iter_t last,const typename Filter::key & val,const Compare & comp=Compare (),Filter flt=Filter ())
```

AST · строки 143–152

```
148 Вызывает assert((last - first) >= 0)
149 Если (first == last)
149   Возвращает last
150 Объявляет — Iter_t LS = internal_find_first(first, last, val, comp, flt);
151 Возвращает (comp(flt(*LS), val) or comp(val, flt(*LS))) ? last : LS
```

<a id="sym-1746461"></a>

## boost::sort::common::util::find_last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/search.hpp, строка 168 · function

```
Iter_t boost::sort::common::util::find_last(Iter_t first,Iter_t last,const typename Filter::key & val,const Compare & comp=Compare (),Filter flt=Filter ())
```

AST · строки 168–177

```
173 Вызывает assert((last - first) >= 0)
174 Если (last == first)
174   Возвращает last
175 Объявляет — Iter_t LS = internal_find_last(first, last, val, comp, flt);
176 Возвращает (comp(flt(*LS), val) or comp(val, flt(*LS))) ? last : LS
```

<a id="sym-1746462"></a>

## boost::sort::common::util::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/search.hpp, строка 190 · function

```
Iter_t boost::sort::common::util::lower_bound(Iter_t first,Iter_t last,const typename Filter::key & val,const Compare & comp=Compare (),Filter flt=Filter ())
```

AST · строки 190–199

```
195 Вызывает assert((last - first) >= 0)
196 Если (last == first)
196   Возвращает last
197 Объявляет — Iter_t itaux = internal_find_first(first, last, val, comp, flt);
198 Возвращает (itaux == (last - 1) and comp(flt(*itaux), val)) ? last : itaux
```

<a id="sym-1746463"></a>

## boost::sort::common::util::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/search.hpp, строка 214 · function

```
Iter_t boost::sort::common::util::upper_bound(Iter_t first,Iter_t last,const typename Filter::key & val,const Compare & comp=Compare (),Filter flt=Filter ())
```

AST · строки 214–223

```
219 Вызывает assert((last - first) >= 0)
220 Если (last == first)
220   Возвращает last
221 Объявляет — Iter_t itaux = internal_find_last(first, last, val, comp, flt);
222 Возвращает (itaux == first and comp(val, flt(*itaux))) ? itaux : itaux + 1
```

<a id="sym-1746464"></a>

## boost::sort::common::util::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/search.hpp, строка 238 · function

```
std::pair<Iter_t,Iter_t> boost::sort::common::util::equal_range(Iter_t first,Iter_t last,const typename Filter::key & val,const Compare & comp=Compare (),Filter flt=Filter ())
```

AST · строки 238–245

```
243 Возвращает std::make_pair(lower_bound(first, last, val, comp, flt), upper_bound(first, last, val, comp, flt))
```

<a id="sym-1746465"></a>

## boost::sort::common::util::insert_first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/search.hpp, строка 260 · function

```
Iter_t boost::sort::common::util::insert_first(Iter_t first,Iter_t last,const typename Filter::key & val,const Compare & comp=Compare (),Filter flt=Filter ())
```

Возвращает результат lower_bound с аргументами first, last, val, comp, flt. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–266

```
265 Возвращает lower_bound(first, last, val, comp, flt)
```

<a id="sym-1746466"></a>

## boost::sort::common::util::insert_last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/search.hpp, строка 282 · function

```
Iter_t boost::sort::common::util::insert_last(Iter_t first,Iter_t last,const typename Filter::key & val,const Compare & comp=Compare (),Filter flt=Filter ())
```

Возвращает результат upper_bound с аргументами first, last, val, comp, flt. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 282–288

```
287 Возвращает upper_bound(first, last, val, comp, flt)
```

<a id="sym-1746467"></a>

## boost::sort::common::util::constructor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/common/util/traits.hpp, строка 112 · function

```
void boost::sort::common::util::constructor::operator ()(Args &&...args)
```

AST · строки 112–115

```
114 Вызывает T(std::forward<Args> (args) ...)
```

<a id="sym-1746468"></a>

## boost::sort::flat_internal::flat_stable_sort::flat_stable_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/flat_stable_sort/flat_stable_sort.hpp, строка 85 · function

```
boost::sort::flat_internal::flat_stable_sort::flat_stable_sort(Iter_t first,Iter_t last,Compare comp,circular_t * ptr_circ)
```

AST · строки 85–94

```
87 Инициализирует — : merge_block_t(first, last, comp, ptr_circ)
89 Объявляет — auto nelem = last - first;
90 Вызывает assert (nelem >= 0)
91 Если (nelem < 2)
91   Завершает вызов без значения
92 Вызывает divide(index.begin(), index.end())
93 Вызывает rearrange_with_index()
```

<a id="sym-1746469"></a>

## boost::sort::flat_internal::flat_stable_sort::flat_stable_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/flat_stable_sort/flat_stable_sort.hpp, строка 96 · function

```
boost::sort::flat_internal::flat_stable_sort::flat_stable_sort(Iter_t first,Iter_t last,Compare comp=Compare ())
```

AST · строки 96–97

```
97 Инициализирует — : flat_stable_sort(first, last, comp, nullptr)
97 Пустое тело функции.
```

<a id="sym-1746470"></a>

## boost::sort::flat_internal::flat_stable_sort::divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/flat_stable_sort/flat_stable_sort.hpp, строка 99 · prototype

```
void boost::sort::flat_internal::flat_stable_sort::divide(it_index itx_first,it_index itx_last)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746474)

<a id="sym-1746471"></a>

## boost::sort::flat_internal::flat_stable_sort::sort_small

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/flat_stable_sort/flat_stable_sort.hpp, строка 101 · prototype

```
void boost::sort::flat_internal::flat_stable_sort::sort_small(it_index itx_first,it_index itx_last)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746475)

<a id="sym-1746472"></a>

## boost::sort::flat_internal::flat_stable_sort::is_sorted_forward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/flat_stable_sort/flat_stable_sort.hpp, строка 103 · prototype

```
bool boost::sort::flat_internal::flat_stable_sort::is_sorted_forward(it_index itx_first,it_index itx_last)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746476)

<a id="sym-1746473"></a>

## boost::sort::flat_internal::flat_stable_sort::is_sorted_backward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/flat_stable_sort/flat_stable_sort.hpp, строка 105 · prototype

```
bool boost::sort::flat_internal::flat_stable_sort::is_sorted_backward(it_index itx_first,it_index itx_last)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746477)

<a id="sym-1746474"></a>

## boost::sort::flat_internal::flat_stable_sort::divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/flat_stable_sort/flat_stable_sort.hpp, строка 120 · function

```
void boost::sort::flat_internal::flat_stable_sort::divide(it_index itx_first,it_index itx_last)
```

AST · строки 120–135

```
122 Объявляет — size_t nblock = size_t(itx_last - itx_first);
123 Если (nblock < 5)
124   Вызывает sort_small(itx_first, itx_last)
125   Завершает вызов без значения
126 Операция — ;
127 Если ( nblock > 7)
128   Если (is_sorted_forward(itx_first, itx_last))
128     Завершает вызов без значения
129   Если (is_sorted_backward(itx_first, itx_last))
129     Завершает вызов без значения
130 Операция — ;
131 Объявляет — size_t nblock1 = (nblock + 1) >> 1;
132 Вызывает divide(itx_first, itx_first + nblock1)
133 Вызывает divide(itx_first + nblock1, itx_last)
134 Вызывает merge_range_pos(itx_first, itx_first + nblock1, itx_last)
```

<a id="sym-1746475"></a>

## boost::sort::flat_internal::flat_stable_sort::sort_small

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/flat_stable_sort/flat_stable_sort.hpp, строка 145 · function

```
void boost::sort::flat_internal::flat_stable_sort::sort_small(it_index itx_first,it_index itx_last)
```

AST · строки 145–171

```
147 Объявляет — size_t nblock = size_t(itx_last - itx_first);
148 Вызывает assert(nblock > 0 && nblock < 5)
149 Объявляет — value_t *paux = ptr_circ->get_buffer();
150 Объявляет — range_it rng_data = get_group_range(*itx_first, nblock);
152 Если (nblock < 3)
154   Объявляет — range_buf rng_aux(paux, paux + rng_data.size());
155   Вызывает range_sort_data(rng_data, rng_aux, cmp)
156   Завершает вызов без значения
157 Операция — ;
162 Объявляет — size_t nblock1 = (nblock + 1) >> 1;
163 Объявляет — range_it rng_data1 = get_group_range(*itx_first, nblock1);
164 Объявляет — range_it rng_data2(rng_data1.last, rng_data.last);
165 Объявляет — range_buf rng_aux1(paux, paux + rng_data1.size());
166 Объявляет — range_buf rng_aux2(paux, paux + rng_data2.size());
168 Вызывает range_sort_data(rng_data2, rng_aux2, cmp)
169 Вызывает range_sort_buffer(rng_data1, rng_aux1, cmp)
170 Вызывает merge_half(rng_data, rng_aux1, rng_data2, cmp)
```

<a id="sym-1746476"></a>

## boost::sort::flat_internal::flat_stable_sort::is_sorted_forward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/flat_stable_sort/flat_stable_sort.hpp, строка 182 · function

```
bool boost::sort::flat_internal::flat_stable_sort::is_sorted_forward(it_index itx_first,it_index itx_last)
```

AST · строки 182–212

```
184 Объявляет — size_t nblock = size_t(itx_last - itx_first);
185 Объявляет — range_it rng = get_group_range(*itx_first, nblock);
186 Объявляет — size_t nelem = rng.size();
187 Объявляет — size_t min_process = (std::max)(BLOCK_SIZE, (nelem >> 3));
189 Объявляет — size_t nsorted1 = bsc::number_stable_sorted_forward (rng.first, rng.last, min_process, cmp);
191 Если (nsorted1 == nelem)
191   Возвращает true
192 Если (nsorted1 == 0)
192   Возвращает false
194 Объявляет — size_t nsorted2 = nelem - nsorted1;
195 Объявляет — Iter_t itaux = rng.first + nsorted1;
196 Если (nsorted2 <= (BLOCK_SIZE << 1))
198   Вызывает flat_stable_sort(itaux, rng.last, cmp, ptr_circ)
199   Вызывает bscu::insert_sorted(rng.first, itaux, rng.last, cmp, ptr_circ->get_buffer())
202 Иначе
204   Объявляет — size_t mask = ~(BLOCK_SIZE - 1);
205   Объявляет — size_t nsorted1_adjust = nsorted1 & mask;
206   Вызывает flat_stable_sort(rng.first + nsorted1_adjust, rng.last, cmp, ptr_circ)
208   Объявляет — size_t nblock1 = nsorted1_adjust >> Power2;
209   Вызывает merge_range_pos(itx_first, itx_first + nblock1, itx_last)
210 Операция — ;
211 Возвращает true
```

<a id="sym-1746477"></a>

## boost::sort::flat_internal::flat_stable_sort::is_sorted_backward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/flat_stable_sort/flat_stable_sort.hpp, строка 223 · function

```
bool boost::sort::flat_internal::flat_stable_sort::is_sorted_backward(it_index itx_first,it_index itx_last)
```

AST · строки 223–253

```
225 Объявляет — size_t nblock = size_t(itx_last - itx_first);
226 Объявляет — range_it rng = get_group_range(*itx_first, nblock);
228 Объявляет — size_t nelem = rng.size();
229 Объявляет — size_t min_process = (std::max)(BLOCK_SIZE, (nelem >> 3));
231 Объявляет — size_t nsorted2 = bsc::number_stable_sorted_backward(rng.first, rng.last, min_process, cmp);
233 Если (nsorted2 == nelem)
233   Возвращает true
234 Если (nsorted2 == 0 )
234   Возвращает false
235 Объявляет — Iter_t itaux = rng.last - nsorted2;
236 Объявляет — size_t nsorted1 = nelem - nsorted2;
238 Если (nsorted1 <= (BLOCK_SIZE << 1))
240   Вызывает flat_stable_sort(rng.first, itaux, cmp, ptr_circ)
241   Вызывает bscu::insert_sorted_backward(rng.first, itaux, rng.last, cmp, ptr_circ->get_buffer())
244 Иначе
246   Объявляет — size_t nblock1 = (nsorted1 + BLOCK_SIZE - 1) >> Power2;
247   Объявляет — size_t nsorted1_adjust = (nblock1 << Power2);
248   Вызывает flat_stable_sort(rng.first, rng.first + nsorted1_adjust, cmp, ptr_circ)
250   Вызывает merge_range_pos(itx_first, itx_first + nblock1, itx_last)
251 Операция — ;
252 Возвращает true
```

<a id="sym-1746478"></a>

## boost::sort::flat_stable_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/flat_stable_sort/flat_stable_sort.hpp, строка 269 · function

```
void boost::sort::flat_stable_sort(Iter_t first,Iter_t last,Compare cmp=Compare ())
```

AST · строки 269–273

```
272 Вызывает flat::flat_stable_sort<Iter_t, Compare, 6> (first, last, cmp)
```

<a id="sym-1746479"></a>

## boost::sort::flat_stable_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/flat_stable_sort/flat_stable_sort.hpp, строка 294 · function

```
void boost::sort::flat_stable_sort(Iter_t first,Iter_t last,Compare cmp=Compare ())
```

AST · строки 294–300

```
297 Вызывает flat::flat_stable_sort<Iter_t, Compare, block_size_fss<sizeof(value_iter<Iter_t> )>::data> (first, last, cmp)
```

<a id="sym-1746480"></a>

## boost::sort::indirect_flat_stable_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/flat_stable_sort/flat_stable_sort.hpp, строка 303 · function

```
void boost::sort::indirect_flat_stable_sort(Iter_t first,Iter_t last,Compare comp=Compare ())
```

AST · строки 303–310

```
306 Операция — typedef typename std::vector<Iter_t>::iterator itx_iter;
307 Операция — typedef common::less_ptr_no_null <Iter_t, Compare> itx_comp;
308 Вызывает common::indirect_sort ( flat_stable_sort<itx_iter, itx_comp>, first, last, comp)
```

<a id="sym-1746481"></a>

## boost::sort::insert_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/insert_sort/insert_sort.hpp, строка 38 · function

```
void boost::sort::insert_sort(Iter_t first,Iter_t last,Compare comp=Compare ())
```

AST · строки 38–60

```
44 Операция — typedef value_iter< Iter_t > value_t;
46 Если ((last - first) < 2)
46   Завершает вызов без значения
48 Цикл — for (Iter_t it_examine = first + 1; it_examine != last; ++it_examine)
50   Объявляет — value_t Aux = std::move (*it_examine);
51   Объявляет — Iter_t it_insertion = it_examine;
53   Цикл с условием — while (it_insertion != first && comp (Aux, *(it_insertion - 1)))
55     Записывает в *it_insertion значение std::move (*(it_insertion - 1))
56     Операция — --it_insertion
57   Операция — ;
58   Записывает в *it_insertion значение std::move (Aux)
59 Операция — ;
```

<a id="sym-1746482"></a>

## boost::sort::stable_detail::parallel_stable_sort::parallel_stable_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/parallel_stable_sort/parallel_stable_sort.hpp, строка 69 · function

```
boost::sort::stable_detail::parallel_stable_sort::parallel_stable_sort(Iter_t first,Iter_t last)
```

AST · строки 69–71

```
70 Инициализирует — : parallel_stable_sort (first, last, Compare(), std::thread::hardware_concurrency())
71 Пустое тело функции.
```

<a id="sym-1746483"></a>

## boost::sort::stable_detail::parallel_stable_sort::parallel_stable_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/parallel_stable_sort/parallel_stable_sort.hpp, строка 73 · function

```
boost::sort::stable_detail::parallel_stable_sort::parallel_stable_sort(Iter_t first,Iter_t last,Compare cmp)
```

AST · строки 73–75

```
74 Инициализирует — : parallel_stable_sort (first, last, cmp, std::thread::hardware_concurrency())
75 Пустое тело функции.
```

<a id="sym-1746484"></a>

## boost::sort::stable_detail::parallel_stable_sort::parallel_stable_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/parallel_stable_sort/parallel_stable_sort.hpp, строка 77 · function

```
boost::sort::stable_detail::parallel_stable_sort::parallel_stable_sort(Iter_t first,Iter_t last,uint32_t num_thread)
```

AST · строки 77–78

```
78 Инициализирует — : parallel_stable_sort (first, last, Compare(), num_thread)
78 Пустое тело функции.
```

<a id="sym-1746485"></a>

## boost::sort::stable_detail::parallel_stable_sort::parallel_stable_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/parallel_stable_sort/parallel_stable_sort.hpp, строка 80 · prototype

```
boost::sort::stable_detail::parallel_stable_sort::parallel_stable_sort(Iter_t first,Iter_t last,Compare cmp,uint32_t num_thread)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746488)

<a id="sym-1746486"></a>

## boost::sort::stable_detail::parallel_stable_sort::destroy_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/parallel_stable_sort/parallel_stable_sort.hpp, строка 89 · function

```
void boost::sort::stable_detail::parallel_stable_sort::destroy_all()
```

AST · строки 89–92

```
91 Если (ptr != nullptr)
91   Вызывает std::free (ptr)
```

<a id="sym-1746487"></a>

## boost::sort::stable_detail::parallel_stable_sort::~parallel_stable_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/parallel_stable_sort/parallel_stable_sort.hpp, строка 99 · function

```
boost::sort::stable_detail::parallel_stable_sort::~parallel_stable_sort()
```

Передаёт управление destroy_all без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 99–99

```
99 Вызывает destroy_all()
```

<a id="sym-1746488"></a>

## boost::sort::stable_detail::parallel_stable_sort::parallel_stable_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/parallel_stable_sort/parallel_stable_sort.hpp, строка 125 · function

```
boost::sort::stable_detail::parallel_stable_sort::parallel_stable_sort(Iter_t first,Iter_t last,Compare comp,uint32_t nthread)
```

AST · строки 125–203

```
126 Инициализирует — : nelem(0), ptr(nullptr)
128 Объявляет — range<Iter_t> range_initial(first, last);
129 Вызывает assert(range_initial.valid())
131 Записывает в nelem значение range_initial.size()
132 Объявляет — size_t nptr = (nelem + 1) >> 1;
134 Если (nelem < nelem_min or nthread < 2)
136   Вызывает bss::spinsort<Iter_t, Compare> (range_initial.first, range_initial.last, comp)
138   Завершает вызов без значения
139 Операция — ;
142 Объявляет — bool sw = true;
143 Цикл — for (Iter_t it1 = first, it2 = first + 1; it2 != last and (sw = not comp(*it2, *it1)); it1 = it2++)
144   Операция — ;
145 Если (sw)
145   Завершает вызов без значения
148 Записывает в sw значение true
149 Цикл — for (Iter_t it1 = first, it2 = first + 1; it2 != last and (sw = comp(*it2, *it1)); it1 = it2++)
150   Операция — ;
151 Если (sw)
153   Объявляет — using std::swap;
154   Объявляет — size_t nelem2 = nelem >> 1;
155   Объявляет — Iter_t it1 = first, it2 = last - 1;
156   Цикл — for (size_t i = 0; i < nelem2; ++i)
157     Вызывает swap(*(it1++), *(it2--))
158   Завершает вызов без значения
159 Операция — ;
161 Записывает в ptr значение reinterpret_cast <value_t*> (std::malloc (nptr * sizeof(value_t)))
164 Если (ptr == nullptr)
164   Выбрасывает исключение — throw std::bad_alloc();
169 Объявляет — range<Iter_t> range_first(range_initial.first, range_initial.first + nptr);
171 Объявляет — range<Iter_t> range_second(range_initial.first + nptr, range_initial.last);
173 Объявляет — range<value_t *> range_buffer(ptr, ptr + nptr);
175 Защищённый блок — try
177   Вызывает sample_sort<Iter_t, Compare> (range_initial.first, range_initial.first + nptr, comp, nthread, range_buffer)
180   Обработчик исключения — catch (std::bad_alloc &)
182     Вызывает destroy_all()
183     Выбрасывает исключение — throw std::bad_alloc();
184 Операция — ;
186 Защищённый блок — try
188   Вызывает sample_sort<Iter_t, Compare> (range_initial.first + nptr, range_initial.last, comp, nthread, range_buffer)
191   Обработчик исключения — catch (std::bad_alloc &)
193     Вызывает destroy_all()
194     Выбрасывает исключение — throw std::bad_alloc();
195 Операция — ;
197 Записывает в range_buffer значение move_construct(range_buffer, range_first)
198 Записывает в range_initial значение merge_half(range_initial, range_buffer, range_second, comp)
199 Вызывает destroy (range_buffer)
```

<a id="sym-1746489"></a>

## boost::sort::parallel_stable_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/parallel_stable_sort/parallel_stable_sort.hpp, строка 236 · function

```
void boost::sort::parallel_stable_sort(Iter_t first,Iter_t last)
```

AST · строки 236–240

```
238 Операция — typedef bscu::compare_iter<Iter_t> Compare;
239 Вызывает stable_detail::parallel_stable_sort<Iter_t, Compare>(first, last)
```

<a id="sym-1746490"></a>

## boost::sort::parallel_stable_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/parallel_stable_sort/parallel_stable_sort.hpp, строка 253 · function

```
void boost::sort::parallel_stable_sort(Iter_t first,Iter_t last,uint32_t nthread)
```

AST · строки 253–257

```
255 Операция — typedef bscu::compare_iter<Iter_t> Compare;
256 Вызывает stable_detail::parallel_stable_sort<Iter_t, Compare>(first, last, nthread)
```

<a id="sym-1746491"></a>

## boost::sort::parallel_stable_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/parallel_stable_sort/parallel_stable_sort.hpp, строка 271 · function

```
void boost::sort::parallel_stable_sort(Iter_t first,Iter_t last,Compare comp)
```

AST · строки 271–274

```
273 Вызывает stable_detail::parallel_stable_sort<Iter_t, Compare>(first, last, comp)
```

<a id="sym-1746492"></a>

## boost::sort::parallel_stable_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/parallel_stable_sort/parallel_stable_sort.hpp, строка 289 · function

```
void boost::sort::parallel_stable_sort(Iter_t first,Iter_t last,Compare comp,uint32_t nthread)
```

AST · строки 289–294

```
292 Вызывает stable_detail::parallel_stable_sort<Iter_t, Compare> (first, last, comp, nthread)
```

<a id="sym-1746493"></a>

## boost::sort::pdqsort_detail::log2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/pdqsort/pdqsort.hpp, строка 56 · function

```
int boost::sort::pdqsort_detail::log2(T n)
```

AST · строки 56–60

```
57 Объявляет — int log = 0;
58 Цикл с условием — while (n >>= 1)
58   Операция — ++log
59 Возвращает log
```

<a id="sym-1746494"></a>

## boost::sort::pdqsort_detail::insertion_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/pdqsort/pdqsort.hpp, строка 64 · function

```
void boost::sort::pdqsort_detail::insertion_sort(Iter begin,Iter end,Compare comp)
```

AST · строки 64–82

```
65 Операция — typedef typename std::iterator_traits<Iter>::value_type T;
66 Если (begin == end)
66   Завершает вызов без значения
68 Цикл — for (Iter cur = begin + 1; cur != end; ++cur)
69   Объявляет — Iter sift = cur;
70   Объявляет — Iter sift_1 = cur - 1;
73   Если (comp(*sift, *sift_1))
74     Объявляет — T tmp = BOOST_PDQSORT_PREFER_MOVE(*sift);
76     Тело цикла — do
76       Записывает в *sift-- значение BOOST_PDQSORT_PREFER_MOVE(*sift_1)
76     Условие продолжения — (sift != begin && comp(tmp, *--sift_1))
79     Записывает в *sift значение BOOST_PDQSORT_PREFER_MOVE(tmp)
```

<a id="sym-1746495"></a>

## boost::sort::pdqsort_detail::unguarded_insertion_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/pdqsort/pdqsort.hpp, строка 87 · function

```
void boost::sort::pdqsort_detail::unguarded_insertion_sort(Iter begin,Iter end,Compare comp)
```

AST · строки 87–105

```
88 Операция — typedef typename std::iterator_traits<Iter>::value_type T;
89 Если (begin == end)
89   Завершает вызов без значения
91 Цикл — for (Iter cur = begin + 1; cur != end; ++cur)
92   Объявляет — Iter sift = cur;
93   Объявляет — Iter sift_1 = cur - 1;
96   Если (comp(*sift, *sift_1))
97     Объявляет — T tmp = BOOST_PDQSORT_PREFER_MOVE(*sift);
99     Тело цикла — do
99       Записывает в *sift-- значение BOOST_PDQSORT_PREFER_MOVE(*sift_1)
99     Условие продолжения — (comp(tmp, *--sift_1))
102     Записывает в *sift значение BOOST_PDQSORT_PREFER_MOVE(tmp)
```

<a id="sym-1746496"></a>

## boost::sort::pdqsort_detail::partial_insertion_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/pdqsort/pdqsort.hpp, строка 111 · function

```
bool boost::sort::pdqsort_detail::partial_insertion_sort(Iter begin,Iter end,Compare comp)
```

AST · строки 111–135

```
112 Операция — typedef typename std::iterator_traits<Iter>::value_type T;
113 Если (begin == end)
113   Возвращает true
115 Объявляет — std::size_t limit = 0;
116 Цикл — for (Iter cur = begin + 1; cur != end; ++cur)
117   Объявляет — Iter sift = cur;
118   Объявляет — Iter sift_1 = cur - 1;
121   Если (comp(*sift, *sift_1))
122     Объявляет — T tmp = BOOST_PDQSORT_PREFER_MOVE(*sift);
124     Тело цикла — do
124       Записывает в *sift-- значение BOOST_PDQSORT_PREFER_MOVE(*sift_1)
124     Условие продолжения — (sift != begin && comp(tmp, *--sift_1))
127     Записывает в *sift значение BOOST_PDQSORT_PREFER_MOVE(tmp)
128     Обновляет limit операцией += с cur - sift
131   Если (limit > partial_insertion_sort_limit)
131     Возвращает false
134 Возвращает true
```

<a id="sym-1746497"></a>

## boost::sort::pdqsort_detail::sort2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/pdqsort/pdqsort.hpp, строка 138 · function

```
void boost::sort::pdqsort_detail::sort2(Iter a,Iter b,Compare comp)
```

AST · строки 138–140

```
139 Если (comp(*b, *a))
139   Вызывает std::iter_swap(a, b)
```

<a id="sym-1746498"></a>

## boost::sort::pdqsort_detail::sort3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/pdqsort/pdqsort.hpp, строка 144 · function

```
void boost::sort::pdqsort_detail::sort3(Iter a,Iter b,Iter c,Compare comp)
```

AST · строки 144–148

```
145 Вызывает sort2(a, b, comp)
146 Вызывает sort2(b, c, comp)
147 Вызывает sort2(a, b, comp)
```

<a id="sym-1746499"></a>

## boost::sort::pdqsort_detail::align_cacheline

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/pdqsort/pdqsort.hpp, строка 151 · function

```
T * boost::sort::pdqsort_detail::align_cacheline(T * p)
```

AST · строки 151–159

```
152 Ветка препроцессора — #if defined(UINTPTR_MAX) && __cplusplus >= 201103L
153   Объявляет — std::uintptr_t ip = reinterpret_cast<std::uintptr_t>(p);
154   Ветка препроцессора — #else
155     Объявляет — std::size_t ip = reinterpret_cast<std::size_t>(p);
157 Записывает в ip значение (ip + cacheline_size - 1) & -cacheline_size
158 Возвращает reinterpret_cast<T*>(ip)
```

<a id="sym-1746500"></a>

## boost::sort::pdqsort_detail::swap_offsets

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/pdqsort/pdqsort.hpp, строка 162 · function

```
void boost::sort::pdqsort_detail::swap_offsets(Iter first,Iter last,unsigned char * offsets_l,unsigned char * offsets_r,size_t num,bool use_swaps)
```

AST · строки 162–181

```
165 Операция — typedef typename std::iterator_traits<Iter>::value_type T;
166 Если (use_swaps)
169   Цикл — for (size_t i = 0; i < num; ++i)
170     Вызывает std::iter_swap(first + offsets_l[i], last - offsets_r[i])
172 Иначе
172   Если (num > 0)
173     Объявляет — Iter l = first + offsets_l[0];
173     Объявляет — Iter r = last - offsets_r[0];
174     Объявляет — T tmp(BOOST_PDQSORT_PREFER_MOVE(*l));
174     Записывает в *l значение BOOST_PDQSORT_PREFER_MOVE(*r)
175     Цикл — for (size_t i = 1; i < num; ++i)
176       Записывает в l значение first + offsets_l[i]
176       Записывает в *r значение BOOST_PDQSORT_PREFER_MOVE(*l)
177       Записывает в r значение last - offsets_r[i]
177       Записывает в *l значение BOOST_PDQSORT_PREFER_MOVE(*r)
179     Записывает в *r значение BOOST_PDQSORT_PREFER_MOVE(tmp)
```

<a id="sym-1746501"></a>

## boost::sort::pdqsort_detail::partition_right_branchless

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/pdqsort/pdqsort.hpp, строка 189 · function

```
std::pair<Iter,bool> boost::sort::pdqsort_detail::partition_right_branchless(Iter begin,Iter end,Compare comp)
```

AST · строки 189–306

```
190 Операция — typedef typename std::iterator_traits<Iter>::value_type T;
193 Объявляет — T pivot(BOOST_PDQSORT_PREFER_MOVE(*begin));
194 Объявляет — Iter first = begin;
195 Объявляет — Iter last = end;
199 Цикл с условием — while (comp(*++first, pivot))
199   Операция — ;
203 Если (first - 1 == begin)
203   Цикл с условием — while (first < last && !comp(*--last, pivot))
203     Операция — ;
204 Иначе
204   Цикл с условием — while ( !comp(*--last, pivot))
204     Операция — ;
208 Объявляет — bool already_partitioned = first >= last;
209 Если (!already_partitioned)
210   Вызывает std::iter_swap(first, last)
211   Операция — ++first
216   Объявляет — unsigned char offsets_l_storage[block_size + cacheline_size];
217   Объявляет — unsigned char offsets_r_storage[block_size + cacheline_size];
218   Объявляет — unsigned char* offsets_l = align_cacheline(offsets_l_storage);
219   Объявляет — unsigned char* offsets_r = align_cacheline(offsets_r_storage);
221   Объявляет — Iter offsets_l_base = first;
222   Объявляет — Iter offsets_r_base = last;
223   Объявляет — size_t num_l, num_r, start_l, start_r;
224   Записывает в num_l значение num_r = start_l = start_r = 0
226   Цикл с условием — while (first < last)
229     Объявляет — size_t num_unknown = last - first;
230     Объявляет — size_t left_split = num_l == 0 ? (num_r == 0 ? num_unknown / 2 : num_unknown) : 0;
231     Объявляет — size_t right_split = num_r == 0 ? (num_unknown - left_split) : 0;
234     Если (left_split >= block_size)
235       Цикл — for (unsigned char i = 0; i < static_cast<unsigned char>(block_size);)
236         Записывает в offsets_l[num_l] значение i++
236         Обновляет num_l операцией += с !comp(*first, pivot)
236         Операция — ++first
237         Записывает в offsets_l[num_l] значение i++
237         Обновляет num_l операцией += с !comp(*first, pivot)
237         Операция — ++first
238         Записывает в offsets_l[num_l] значение i++
238         Обновляет num_l операцией += с !comp(*first, pivot)
238         Операция — ++first
239         Записывает в offsets_l[num_l] значение i++
239         Обновляет num_l операцией += с !comp(*first, pivot)
239         Операция — ++first
240         Записывает в offsets_l[num_l] значение i++
240         Обновляет num_l операцией += с !comp(*first, pivot)
240         Операция — ++first
241         Записывает в offsets_l[num_l] значение i++
241         Обновляет num_l операцией += с !comp(*first, pivot)
241         Операция — ++first
242         Записывает в offsets_l[num_l] значение i++
242         Обновляет num_l операцией += с !comp(*first, pivot)
242         Операция — ++first
243         Записывает в offsets_l[num_l] значение i++
243         Обновляет num_l операцией += с !comp(*first, pivot)
243         Операция — ++first
245     Иначе
246       Цикл — for (unsigned char i = 0; i < static_cast<unsigned char>(left_split);)
247         Записывает в offsets_l[num_l] значение i++
247         Обновляет num_l операцией += с !comp(*first, pivot)
247         Операция — ++first
251     Если (right_split >= block_size)
252       Цикл — for (unsigned char i = 0; i < static_cast<unsigned char>(block_size);)
253         Записывает в offsets_r[num_r] значение ++i
253         Обновляет num_r операцией += с comp(*--last, pivot)
254         Записывает в offsets_r[num_r] значение ++i
254         Обновляет num_r операцией += с comp(*--last, pivot)
255         Записывает в offsets_r[num_r] значение ++i
255         Обновляет num_r операцией += с comp(*--last, pivot)
256         Записывает в offsets_r[num_r] значение ++i
256         Обновляет num_r операцией += с comp(*--last, pivot)
257         Записывает в offsets_r[num_r] значение ++i
257         Обновляет num_r операцией += с comp(*--last, pivot)
258         Записывает в offsets_r[num_r] значение ++i
258         Обновляет num_r операцией += с comp(*--last, pivot)
259         Записывает в offsets_r[num_r] значение ++i
259         Обновляет num_r операцией += с comp(*--last, pivot)
260         Записывает в offsets_r[num_r] значение ++i
260         Обновляет num_r операцией += с comp(*--last, pivot)
262     Иначе
263       Цикл — for (unsigned char i = 0; i < static_cast<unsigned char>(right_split);)
264         Записывает в offsets_r[num_r] значение ++i
264         Обновляет num_r операцией += с comp(*--last, pivot)
269     Объявляет — size_t num = (std::min)(num_l, num_r);
270     Вызывает swap_offsets(offsets_l_base, offsets_r_base, offsets_l + start_l, offsets_r + start_r, num, num_l == num_r)
273     Обновляет num_l операцией -= с num
273     Обновляет num_r операцией -= с num
274     Обновляет start_l операцией += с num
274     Обновляет start_r операцией += с num
276     Если (num_l == 0)
277       Записывает в start_l значение 0
278       Записывает в offsets_l_base значение first
281     Если (num_r == 0)
282       Записывает в start_r значение 0
283       Записывает в offsets_r_base значение last
288   Если (num_l)
289     Обновляет offsets_l операцией += с start_l
290     Цикл с условием — while (num_l--)
290       Вызывает std::iter_swap(offsets_l_base + offsets_l[num_l], --last)
291     Записывает в first значение last
293   Если (num_r)
294     Обновляет offsets_r операцией += с start_r
295     Цикл с условием — while (num_r--)
295       Операция — std::iter_swap(offsets_r_base - offsets_r[num_r], first), ++first
296     Записывает в last значение first
301 Объявляет — Iter pivot_pos = first - 1;
302 Записывает в *begin значение BOOST_PDQSORT_PREFER_MOVE(*pivot_pos)
303 Записывает в *pivot_pos значение BOOST_PDQSORT_PREFER_MOVE(pivot)
305 Возвращает std::make_pair(pivot_pos, already_partitioned)
```

<a id="sym-1746502"></a>

## boost::sort::pdqsort_detail::partition_right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/pdqsort/pdqsort.hpp, строка 314 · function

```
std::pair<Iter,bool> boost::sort::pdqsort_detail::partition_right(Iter begin,Iter end,Compare comp)
```

AST · строки 314–351

```
315 Операция — typedef typename std::iterator_traits<Iter>::value_type T;
318 Объявляет — T pivot(BOOST_PDQSORT_PREFER_MOVE(*begin));
320 Объявляет — Iter first = begin;
321 Объявляет — Iter last = end;
325 Цикл с условием — while (comp(*++first, pivot))
325   Операция — ;
329 Если (first - 1 == begin)
329   Цикл с условием — while (first < last && !comp(*--last, pivot))
329     Операция — ;
330 Иначе
330   Цикл с условием — while ( !comp(*--last, pivot))
330     Операция — ;
334 Объявляет — bool already_partitioned = first >= last;
339 Цикл с условием — while (first < last)
340   Вызывает std::iter_swap(first, last)
341   Цикл с условием — while (comp(*++first, pivot))
341     Операция — ;
342   Цикл с условием — while (!comp(*--last, pivot))
342     Операция — ;
346 Объявляет — Iter pivot_pos = first - 1;
347 Записывает в *begin значение BOOST_PDQSORT_PREFER_MOVE(*pivot_pos)
348 Записывает в *pivot_pos значение BOOST_PDQSORT_PREFER_MOVE(pivot)
350 Возвращает std::make_pair(pivot_pos, already_partitioned)
```

<a id="sym-1746503"></a>

## boost::sort::pdqsort_detail::partition_left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/pdqsort/pdqsort.hpp, строка 358 · function

```
Iter boost::sort::pdqsort_detail::partition_left(Iter begin,Iter end,Compare comp)
```

AST · строки 358–381

```
359 Операция — typedef typename std::iterator_traits<Iter>::value_type T;
361 Объявляет — T pivot(BOOST_PDQSORT_PREFER_MOVE(*begin));
362 Объявляет — Iter first = begin;
363 Объявляет — Iter last = end;
365 Цикл с условием — while (comp(pivot, *--last))
365   Операция — ;
367 Если (last + 1 == end)
367   Цикл с условием — while (first < last && !comp(pivot, *++first))
367     Операция — ;
368 Иначе
368   Цикл с условием — while ( !comp(pivot, *++first))
368     Операция — ;
370 Цикл с условием — while (first < last)
371   Вызывает std::iter_swap(first, last)
372   Цикл с условием — while (comp(pivot, *--last))
372     Операция — ;
373   Цикл с условием — while (!comp(pivot, *++first))
373     Операция — ;
376 Объявляет — Iter pivot_pos = last;
377 Записывает в *begin значение BOOST_PDQSORT_PREFER_MOVE(*pivot_pos)
378 Записывает в *pivot_pos значение BOOST_PDQSORT_PREFER_MOVE(pivot)
380 Возвращает pivot_pos
```

<a id="sym-1746504"></a>

## boost::sort::pdqsort_detail::pdqsort_loop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/pdqsort/pdqsort.hpp, строка 385 · function

```
void boost::sort::pdqsort_detail::pdqsort_loop(Iter begin,Iter end,Compare comp,int bad_allowed,bool leftmost=true)
```

AST · строки 385–476

```
386 Операция — typedef typename std::iterator_traits<Iter>::difference_type diff_t;
389 Цикл с условием — while (true)
390   Объявляет — diff_t size = end - begin;
393   Если (size < insertion_sort_threshold)
394     Если (leftmost)
394       Вызывает insertion_sort(begin, end, comp)
395     Иначе
395       Вызывает unguarded_insertion_sort(begin, end, comp)
396     Завершает вызов без значения
400   Объявляет — diff_t s2 = size / 2;
401   Если (size > ninther_threshold)
402     Вызывает sort3(begin, begin + s2, end - 1, comp)
403     Вызывает sort3(begin + 1, begin + (s2 - 1), end - 2, comp)
404     Вызывает sort3(begin + 2, begin + (s2 + 1), end - 3, comp)
405     Вызывает sort3(begin + (s2 - 1), begin + s2, begin + (s2 + 1), comp)
406     Вызывает std::iter_swap(begin, begin + s2)
407   Иначе
407     Вызывает sort3(begin + s2, begin, end - 1, comp)
414   Если (!leftmost && !comp(*(begin - 1), *begin))
415     Записывает в begin значение partition_left(begin, end, comp) + 1
416     Переходит к следующей итерации — continue;
420   Объявляет — std::pair<Iter, bool> part_result = Branchless ? partition_right_branchless(begin, end, comp) : partition_right(begin, end, comp);
423   Объявляет — Iter pivot_pos = part_result.first;
424   Объявляет — bool already_partitioned = part_result.second;
427   Объявляет — diff_t l_size = pivot_pos - begin;
428   Объявляет — diff_t r_size = end - (pivot_pos + 1);
429   Объявляет — bool highly_unbalanced = l_size < size / 8 || r_size < size / 8;
432   Если (highly_unbalanced)
434     Если (--bad_allowed == 0)
435       Вызывает std::make_heap(begin, end, comp)
436       Вызывает std::sort_heap(begin, end, comp)
437       Завершает вызов без значения
440     Если (l_size >= insertion_sort_threshold)
441       Вызывает std::iter_swap(begin, begin + l_size / 4)
442       Вызывает std::iter_swap(pivot_pos - 1, pivot_pos - l_size / 4)
444       Если (l_size > ninther_threshold)
445         Вызывает std::iter_swap(begin + 1, begin + (l_size / 4 + 1))
446         Вызывает std::iter_swap(begin + 2, begin + (l_size / 4 + 2))
447         Вызывает std::iter_swap(pivot_pos - 2, pivot_pos - (l_size / 4 + 1))
448         Вызывает std::iter_swap(pivot_pos - 3, pivot_pos - (l_size / 4 + 2))
452     Если (r_size >= insertion_sort_threshold)
453       Вызывает std::iter_swap(pivot_pos + 1, pivot_pos + (1 + r_size / 4))
454       Вызывает std::iter_swap(end - 1, end - r_size / 4)
456       Если (r_size > ninther_threshold)
457         Вызывает std::iter_swap(pivot_pos + 2, pivot_pos + (2 + r_size / 4))
458         Вызывает std::iter_swap(pivot_pos + 3, pivot_pos + (3 + r_size / 4))
459         Вызывает std::iter_swap(end - 2, end - (1 + r_size / 4))
460         Вызывает std::iter_swap(end - 3, end - (2 + r_size / 4))
463   Иначе
466     Если (already_partitioned && partial_insertion_sort(begin, pivot_pos, comp) && partial_insertion_sort(pivot_pos + 1, end, comp))
467       Завершает вызов без значения
472   Вызывает pdqsort_loop<Iter, Compare, Branchless>(begin, pivot_pos, comp, bad_allowed, leftmost)
473   Записывает в begin значение pivot_pos + 1
474   Записывает в leftmost значение false
```

<a id="sym-1746505"></a>

## boost::sort::pdqsort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/pdqsort/pdqsort.hpp, строка 506 · function

```
void boost::sort::pdqsort(Iter first,Iter last,Compare comp)
```

AST · строки 506–512

```
507 Если (first == last)
507   Завершает вызов без значения
508 Вызывает pdqsort_detail::pdqsort_loop<Iter, Compare, pdqsort_detail::is_default_compare<typename boost::decay<Compare>::type>::value && boost::is_arithmetic<typename std::iterator_traits<Iter>::value_type>::value>( first, last, comp, pdqsort_detail::log2(last - first))
```

<a id="sym-1746506"></a>

## boost::sort::pdqsort_branchless

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/pdqsort/pdqsort.hpp, строка 543 · function

```
void boost::sort::pdqsort_branchless(Iter first,Iter last,Compare comp)
```

AST · строки 543–547

```
544 Если (first == last)
544   Завершает вызов без значения
545 Вызывает pdqsort_detail::pdqsort_loop<Iter, Compare, true>( first, last, comp, pdqsort_detail::log2(last - first))
```

<a id="sym-1746507"></a>

## boost::sort::pdqsort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/pdqsort/pdqsort.hpp, строка 575 · function

```
void boost::sort::pdqsort(Iter first,Iter last)
```

AST · строки 575–578

```
576 Операция — typedef typename std::iterator_traits<Iter>::value_type T;
577 Вызывает pdqsort(first, last, std::less<T>())
```

<a id="sym-1746508"></a>

## boost::sort::pdqsort_branchless

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/pdqsort/pdqsort.hpp, строка 608 · function

```
void boost::sort::pdqsort_branchless(Iter first,Iter last)
```

AST · строки 608–611

```
609 Операция — typedef typename std::iterator_traits<Iter>::value_type T;
610 Вызывает pdqsort_branchless(first, last, std::less<T>())
```

<a id="sym-1746509"></a>

## boost::sort::sample_detail::sample_sort::initial_configuration

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/sample_sort/sample_sort.hpp, строка 120 · prototype

```
void boost::sort::sample_detail::sample_sort::initial_configuration(void)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746524)

Комментарий исходника

```
------------------------------------------------------------------------
FUNCTIONS OF THE STRUCT
------------------------------------------------------------------------
```

<a id="sym-1746510"></a>

## boost::sort::sample_detail::sample_sort::sample_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/sample_sort/sample_sort.hpp, строка 122 · prototype

```
boost::sort::sample_detail::sample_sort::sample_sort(Iter_t first,Iter_t last,Compare cmp,uint32_t num_thread,value_t * paux,size_t naux)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746522)

<a id="sym-1746511"></a>

## boost::sort::sample_detail::sample_sort::sample_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/sample_sort/sample_sort.hpp, строка 125 · function

```
boost::sort::sample_detail::sample_sort::sample_sort(Iter_t first,Iter_t last)
```

AST · строки 125–127

```
126 Инициализирует — : sample_sort (first, last, Compare(), std::thread::hardware_concurrency(), nullptr, 0)
127 Пустое тело функции.
```

<a id="sym-1746512"></a>

## boost::sort::sample_detail::sample_sort::sample_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/sample_sort/sample_sort.hpp, строка 129 · function

```
boost::sort::sample_detail::sample_sort::sample_sort(Iter_t first,Iter_t last,Compare cmp)
```

AST · строки 129–131

```
130 Инициализирует — : sample_sort(first, last, cmp, std::thread::hardware_concurrency(), nullptr, 0)
131 Пустое тело функции.
```

<a id="sym-1746513"></a>

## boost::sort::sample_detail::sample_sort::sample_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/sample_sort/sample_sort.hpp, строка 133 · function

```
boost::sort::sample_detail::sample_sort::sample_sort(Iter_t first,Iter_t last,uint32_t num_thread)
```

AST · строки 133–134

```
134 Инициализирует — : sample_sort(first, last, Compare(), num_thread, nullptr, 0)
134 Пустое тело функции.
```

<a id="sym-1746514"></a>

## boost::sort::sample_detail::sample_sort::sample_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/sample_sort/sample_sort.hpp, строка 136 · function

```
boost::sort::sample_detail::sample_sort::sample_sort(Iter_t first,Iter_t last,Compare cmp,uint32_t num_thread)
```

AST · строки 136–137

```
137 Инициализирует — : sample_sort(first, last, cmp, num_thread, nullptr, 0)
137 Пустое тело функции.
```

<a id="sym-1746515"></a>

## boost::sort::sample_detail::sample_sort::sample_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/sample_sort/sample_sort.hpp, строка 139 · function

```
boost::sort::sample_detail::sample_sort::sample_sort(Iter_t first,Iter_t last,Compare cmp,uint32_t num_thread,range_buf range_buf_initial)
```

AST · строки 139–142

```
141 Инициализирует — : sample_sort(first, last, cmp, num_thread, range_buf_initial.first, range_buf_initial.size())
142 Пустое тело функции.
```

<a id="sym-1746516"></a>

## boost::sort::sample_detail::sample_sort::destroy_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/sample_sort/sample_sort.hpp, строка 144 · prototype

```
void boost::sort::sample_detail::sample_sort::destroy_all(void)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746523)

<a id="sym-1746517"></a>

## boost::sort::sample_detail::sample_sort::~sample_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/sample_sort/sample_sort.hpp, строка 151 · function

```
boost::sort::sample_detail::sample_sort::~sample_sort(void)
```

Передаёт управление destroy_all без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 151–151

```
151 Вызывает destroy_all()
```

<a id="sym-1746518"></a>

## boost::sort::sample_detail::sample_sort::execute_first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/sample_sort/sample_sort.hpp, строка 157 · function

```
void boost::sort::sample_detail::sample_sort::execute_first(void)
```

AST · строки 157–165

```
159 Объявляет — uint32_t job = 0;
160 Цикл с условием — while ((job = atomic_add(njob, 1)) < ninterval)
162   Вызывает uninit_merge_level4(vrange_buf_ini[job], vv_range_it[job], vv_range_buf[job], comp)
```

<a id="sym-1746519"></a>

## boost::sort::sample_detail::sample_sort::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/sample_sort/sample_sort.hpp, строка 171 · function

```
void boost::sort::sample_detail::sample_sort::execute(void)
```

AST · строки 171–179

```
173 Объявляет — uint32_t job = 0;
174 Цикл с условием — while ((job = atomic_add(njob, 1)) < ninterval)
176   Вызывает merge_vector4(vrange_buf_ini[job], vrange_it_ini[job], vv_range_buf[job], vv_range_it[job], comp)
```

<a id="sym-1746520"></a>

## boost::sort::sample_detail::sample_sort::first_merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/sample_sort/sample_sort.hpp, строка 185 · function

```
void boost::sort::sample_detail::sample_sort::first_merge(void)
```

AST · строки 185–196

```
187 Записывает в njob значение 0
189 Цикл — for (uint32_t i = 0; i < nthread; ++i)
191   Записывает в vfuture[i] значение std::async(std::launch::async, &this_t::execute_first, this)
193 Операция — ;
194 Цикл — for (uint32_t i = 0; i < nthread; ++i)
195   Вызывает vfuture[i].get()
```

<a id="sym-1746521"></a>

## boost::sort::sample_detail::sample_sort::final_merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/sample_sort/sample_sort.hpp, строка 202 · function

```
void boost::sort::sample_detail::sample_sort::final_merge(void)
```

AST · строки 202–212

```
204 Записывает в njob значение 0
206 Цикл — for (uint32_t i = 0; i < nthread; ++i)
208   Записывает в vfuture[i] значение std::async(std::launch::async, &this_t::execute, this)
210 Цикл — for (uint32_t i = 0; i < nthread; ++i)
211   Вызывает vfuture[i].get()
```

<a id="sym-1746522"></a>

## boost::sort::sample_detail::sample_sort::sample_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/sample_sort/sample_sort.hpp, строка 240 · function

```
boost::sort::sample_detail::sample_sort::sample_sort(Iter_t first,Iter_t last,Compare cmp,uint32_t num_thread,value_t * paux,size_t naux)
```

AST · строки 240–321

```
242 Инициализирует — : nthread(num_thread), owner(false), comp(cmp), global_range(first, last), global_buf(nullptr, nullptr), error(false)
245 Вызывает assert((last - first) >= 0)
246 Объявляет — size_t nelem = size_t(last - first);
247 Записывает в construct значение false
248 Записывает в njob значение 0
249 Вызывает vfuture.resize(nthread)
252 Цикл с условием — while (nelem > thread_min and (nthread * nthread) > (nelem >> 3))
254   Обновляет nthread операцией /= с 2
255 Операция — ;
256 Записывает в ninterval значение (nthread << 3)
258 Если (nthread < 2 or nelem <= (thread_min))
260   Вызывает bss::spinsort<Iter_t, Compare>(first, last, comp)
261   Завершает вызов без значения
265 Объявляет — bool sw = true;
266 Цикл — for (Iter_t it1 = first, it2 = first + 1; it2 != last and (sw = not comp(*it2, *it1)); it1 = it2++)
267   Операция — ;
268 Если (sw)
268   Завершает вызов без значения
271 Записывает в sw значение true
272 Цикл — for (Iter_t it1 = first, it2 = first + 1; it2 != last and (sw = comp(*it2, *it1)); it1 = it2++)
273   Операция — ;
274 Если (sw)
276   Объявляет — using std::swap;
277   Объявляет — size_t nelem2 = nelem >> 1;
278   Объявляет — Iter_t it1 = first, it2 = last - 1;
279   Цикл — for (size_t i = 0; i < nelem2; ++i)
280     Вызывает swap(*(it1++), *(it2--))
281   Завершает вызов без значения
284 Если (paux != nullptr)
286   Вызывает assert(naux != 0)
287   Записывает в global_buf.first значение paux
288   Записывает в global_buf.last значение paux + naux
289   Записывает в owner значение false
291 Иначе
293   Объявляет — value_t * ptr = reinterpret_cast <value_t*> (std::malloc (nelem * sizeof(value_t)));
296   Если (ptr == nullptr)
296     Выбрасывает исключение — throw std::bad_alloc();
297   Записывает в owner значение true
298   Записывает в global_buf значение range_buf(ptr, ptr + nelem)
303 Защищённый блок — try
305   Вызывает initial_configuration()
306   Обработчик исключения — catch (std::bad_alloc &)
308     Записывает в error значение true
310 Если (not error)
312   Вызывает first_merge()
313   Записывает в construct значение true
314   Вызывает final_merge()
316 Если (error)
318   Вызывает destroy_all()
319   Выбрасывает исключение — throw std::bad_alloc();
```

<a id="sym-1746523"></a>

## boost::sort::sample_detail::sample_sort::destroy_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/sample_sort/sample_sort.hpp, строка 330 · function

```
void boost::sort::sample_detail::sample_sort::destroy_all(void)
```

AST · строки 330–339

```
332 Если (construct)
334   Вызывает destroy(global_buf)
335   Записывает в construct значение false
337 Если (global_buf.first != nullptr and owner)
338   Вызывает std::free(global_buf.first)
```

<a id="sym-1746524"></a>

## boost::sort::sample_detail::sample_sort::initial_configuration

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/sample_sort/sample_sort.hpp, строка 347 · function

```
void boost::sort::sample_detail::sample_sort::initial_configuration(void)
```

AST · строки 347–477

```
349 Объявляет — std::vector<range_it> vmem_thread;
350 Объявляет — std::vector<range_buf> vbuf_thread;
351 Объявляет — size_t nelem = global_range.size();
354 Объявляет — size_t cupo = nelem / nthread;
355 Объявляет — Iter_t it_first = global_range.first;
356 Объявляет — value_t *buf_first = global_buf.first;
357 Вызывает vmem_thread.reserve(nthread + 1)
358 Вызывает vbuf_thread.reserve(nthread + 1)
360 Цикл — for (uint32_t i = 0; i < (nthread - 1); ++i, it_first += cupo, buf_first += cupo)
363   Вызывает vmem_thread.emplace_back(it_first, it_first + cupo)
364   Вызывает vbuf_thread.emplace_back(buf_first, buf_first + cupo)
365 Операция — ;
367 Вызывает vmem_thread.emplace_back(it_first, global_range.last)
368 Вызывает vbuf_thread.emplace_back(buf_first, global_buf.last)
373 Объявляет — std::vector<std::future<void>> vfuture(nthread);
375 Цикл — for (uint32_t i = 0; i < nthread; ++i)
377   Объявляет — auto func = [this, &vmem_thread, i, &vbuf_thread]() { bss::spinsort<Iter_t, Compare> (vmem_thread[i].first, vmem_thread[i].last, this->comp, vbuf_thread[i]); };
383   Записывает в vfuture[i] значение std::async(std::launch::async, func)
384 Операция — ;
386 Цикл — for (uint32_t i = 0; i < nthread; ++i)
387   Вызывает vfuture[i].get()
392 Объявляет — std::vector<Iter_t> vsample;
393 Вызывает vsample.reserve(nthread * (ninterval - 1))
395 Цикл — for (uint32_t i = 0; i < nthread; ++i)
397   Объявляет — size_t distance = vmem_thread[i].size() / ninterval;
398   Цикл — for (size_t j = 1, pos = distance; j < ninterval; ++j, pos += distance)
400     Вызывает vsample.push_back(vmem_thread[i].first + pos)
401   Операция — ;
402 Операция — ;
403 Операция — typedef less_ptr_no_null<Iter_t, Compare> compare_ptr;
404 Операция — typedef typename std::vector<Iter_t>::iterator it_to_it;
406 Вызывает bss::spinsort<it_to_it, compare_ptr>(vsample.begin(), vsample.end(), compare_ptr(comp))
412 Объявляет — std::vector<Iter_t> vmilestone;
413 Вызывает vmilestone.reserve(ninterval)
415 Цикл — for (uint32_t pos = nthread >> 1; pos < vsample.size(); pos += nthread)
417   Вызывает vmilestone.push_back(vsample[pos])
418 Операция — ;
423 Объявляет — std::vector<std::vector<range<Iter_t>>>vv_range_first (nthread);
425 Цикл — for (uint32_t i = 0; i < nthread; ++i)
427   Объявляет — Iter_t itaux = vmem_thread[i].first;
429   Цикл — for (uint32_t k = 0; k < (ninterval - 1); ++k)
431     Объявляет — Iter_t it2 = std::upper_bound(itaux, vmem_thread[i].last, *vmilestone[k], comp);
434     Вызывает vv_range_first[i].emplace_back(itaux, it2)
435     Записывает в itaux значение it2
436   Операция — ;
437   Вызывает vv_range_first[i].emplace_back(itaux, vmem_thread[i].last)
438 Операция — ;
443 Вызывает vv_range_it.resize(ninterval)
444 Вызывает vv_range_buf.resize(ninterval)
445 Вызывает vrange_it_ini.reserve(ninterval)
446 Вызывает vrange_buf_ini.reserve(ninterval)
448 Цикл — for (uint32_t i = 0; i < ninterval; ++i)
450   Вызывает vv_range_it[i].reserve(nthread)
451   Вызывает vv_range_buf[i].reserve(nthread)
452 Операция — ;
454 Объявляет — Iter_t it = global_range.first;
455 Объявляет — value_t *it_buf = global_buf.first;
457 Цикл — for (uint32_t k = 0; k < ninterval; ++k)
459   Объявляет — size_t nelem_interval = 0;
461   Цикл — for (uint32_t i = 0; i < nthread; ++i)
463     Объявляет — size_t nelem_range = vv_range_first[i][k].size();
464     Если (nelem_range != 0)
466       Вызывает vv_range_it[k].push_back(vv_range_first[i][k])
468     Обновляет nelem_interval операцией += с nelem_range
471   Вызывает vrange_it_ini.emplace_back(it, it + nelem_interval)
472   Вызывает vrange_buf_ini.emplace_back(it_buf, it_buf + nelem_interval)
474   Обновляет it операцией += с nelem_interval
475   Обновляет it_buf операцией += с nelem_interval
```

<a id="sym-1746525"></a>

## boost::sort::sample_detail::sample_sort::initial_configuration::__anon3029e1180102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/sample_sort/sample_sort.hpp, строка 378 · function

```
boost::sort::sample_detail::sample_sort::initial_configuration::__anon3029e1180102()
```

Лямбда AST · строки 378–382

```
377 Захват лямбды — [this, &vmem_thread, i, &vbuf_thread]
379 Вызывает bss::spinsort<Iter_t, Compare> (vmem_thread[i].first, vmem_thread[i].last, this->comp, vbuf_thread[i])
```

<a id="sym-1746526"></a>

## boost::sort::sample_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/sample_sort/sample_sort.hpp, строка 504 · function

```
void boost::sort::sample_sort(Iter_t first,Iter_t last)
```

AST · строки 504–508

```
506 Операция — typedef compare_iter<Iter_t> Compare;
507 Вызывает sample_detail::sample_sort<Iter_t, Compare>(first, last)
```

<a id="sym-1746527"></a>

## boost::sort::sample_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/sample_sort/sample_sort.hpp, строка 520 · function

```
void boost::sort::sample_sort(Iter_t first,Iter_t last,uint32_t nthread)
```

AST · строки 520–524

```
522 Операция — typedef compare_iter<Iter_t> Compare;
523 Вызывает sample_detail::sample_sort<Iter_t, Compare>(first, last, nthread)
```

<a id="sym-1746528"></a>

## boost::sort::sample_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/sample_sort/sample_sort.hpp, строка 537 · function

```
void boost::sort::sample_sort(Iter_t first,Iter_t last,Compare comp)
```

AST · строки 537–540

```
539 Вызывает sample_detail::sample_sort<Iter_t, Compare>(first, last, comp)
```

<a id="sym-1746529"></a>

## boost::sort::sample_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/sample_sort/sample_sort.hpp, строка 554 · function

```
void boost::sort::sample_sort(Iter_t first,Iter_t last,Compare comp,uint32_t nthread)
```

AST · строки 554–557

```
556 Вызывает sample_detail::sample_sort<Iter_t, Compare>(first, last, comp, nthread)
```

<a id="sym-1746530"></a>

## boost::sort::spin_detail::insert_partial_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spinsort/spinsort.hpp, строка 57 · prototype

```
void boost::sort::spin_detail::insert_partial_sort(Iter1_t first,Iter1_t mid,Iter1_t last,Compare comp,const range<Iter2_t> & rng_aux)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746534)

Комментарий исходника

```

############################################################################
##
D E F I N I T I O N S    O F    F U N C T I O N S               ##
##
############################################################################
```

<a id="sym-1746531"></a>

## boost::sort::spin_detail::check_stable_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spinsort/spinsort.hpp, строка 62 · prototype

```
bool boost::sort::spin_detail::check_stable_sort(const range<Iter1_t> & rng_data,const range<Iter2_t> & rng_aux,Compare comp)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746535)

<a id="sym-1746532"></a>

## boost::sort::spin_detail::range_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spinsort/spinsort.hpp, строка 66 · prototype

```
void boost::sort::spin_detail::range_sort(const range<Iter1_t> & range1,const range<Iter2_t> & range2,Compare comp,uint32_t level)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746536)

<a id="sym-1746533"></a>

## boost::sort::spin_detail::sort_range_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spinsort/spinsort.hpp, строка 71 · prototype

```
void boost::sort::spin_detail::sort_range_sort(const range<Iter1_t> & rng_data,const range<Iter2_t> & rng_aux,Compare comp)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746537)

<a id="sym-1746534"></a>

## boost::sort::spin_detail::insert_partial_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spinsort/spinsort.hpp, строка 86 · function

```
void boost::sort::spin_detail::insert_partial_sort(Iter1_t first,Iter1_t mid,Iter1_t last,Compare comp,const range<Iter2_t> & rng_aux)
```

AST · строки 86–136

```
92 Операция — typedef value_iter<Iter1_t> value_t;
93 Операция — typedef value_iter<Iter2_t> value2_t;
94 Операция — static_assert (std::is_same<value_t, value2_t>::value, "Incompatible iterators\n");
100 Вызывает assert(size_t(last - mid) <= rng_aux.size())
102 Если (mid == last)
102   Завершает вызов без значения
104 Если (first == mid)
104   Завершает вызов без значения
111 Объявляет — std::vector<Iter1_t> viter;
112 Объявляет — Iter2_t beta = rng_aux.first, data = rng_aux.first;
114 Цикл — for (Iter1_t alpha = mid; alpha != last; ++alpha)
115   Записывает в *(beta++) значение std::move(*alpha)
117 Объявляет — size_t ndata = last - mid;
119 Объявляет — Iter1_t linf = first, lsup = mid;
120 Цикл — for (uint32_t i = 0; i < ndata; ++i)
122   Объявляет — Iter1_t it1 = std::upper_bound(linf, lsup, *(data + i), comp);
123   Вызывает viter.push_back(it1)
124   Записывает в linf значение it1
125 Операция — ;
128 Вызывает viter.push_back(mid)
129 Цикл — for (uint32_t i = viter.size() - 1; i != 0; --i)
131   Объявляет — Iter1_t src = viter[i], limit = viter[i - 1];
132   Объявляет — Iter1_t dest = src + (i);
133   Цикл с условием — while (src != limit)
133     Записывает в *(--dest) значение std::move(*(--src))
134   Записывает в *(viter[i - 1] + (i - 1)) значение std::move(*(data + (i - 1)))
135 Операция — ;
```

<a id="sym-1746535"></a>

## boost::sort::spin_detail::check_stable_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spinsort/spinsort.hpp, строка 155 · function

```
bool boost::sort::spin_detail::check_stable_sort(const range<Iter1_t> & rng_data,const range<Iter2_t> & rng_aux,Compare comp)
```

AST · строки 155–224

```
161 Операция — typedef value_iter<Iter1_t> value_t;
162 Операция — typedef value_iter<Iter2_t> value2_t;
163 Операция — static_assert (std::is_same<value_t, value2_t>::value, "Incompatible iterators\n");
172 Объявляет — const size_t ndata = rng_data.size();
173 Если (ndata < 32)
175   Вызывает insert_sort(rng_data.first, rng_data.last, comp)
176   Возвращает true
177 Операция — ;
178 Объявляет — const size_t min_insert_partial_sort = ((ndata >> 3) < 33) ? 32 : (ndata >> 3);
180 Если (ndata < 2)
180   Возвращает true
183 Объявляет — bool sw = true;
184 Объявляет — Iter1_t it2 = rng_data.first + 1;
185 Цикл — for (Iter1_t it1 = rng_data.first; it2 != rng_data.last and (sw = not comp(*it2, *it1)); it1 = it2++)
188   Операция — ;
189 Если (sw)
189   Возвращает true
192 Если (size_t(rng_data.last - it2) < min_insert_partial_sort)
194   Вызывает sort_range_sort(range<Iter1_t>(it2, rng_data.last), rng_aux, comp)
195   Вызывает insert_partial_sort(rng_data.first, it2, rng_data.last, comp, rng_aux)
196   Возвращает true
197 Операция — ;
200 Если ((it2 != (rng_data.first + 1)))
200   Возвращает false
201 Записывает в sw значение true
202 Цикл — for (Iter1_t it1 = rng_data.first; it2 != rng_data.last and (sw = comp(*it2, *it1)); it1 = it2++)
205   Операция — ;
206 Если (size_t(rng_data.last - it2) >= min_insert_partial_sort)
206   Возвращает false
209 Объявляет — size_t nreverse = it2 - rng_data.first;
210 Объявляет — Iter1_t alpha(rng_data.first), beta(it2 - 1), mid( rng_data.first + (nreverse >> 1));
212 Цикл с условием — while (alpha != mid)
213   Объявляет — using std::swap;
214   Вызывает swap(*(alpha++), *(beta--))
218 Если (it2 != rng_data.last)
220   Вызывает sort_range_sort(range<Iter1_t>(it2, rng_data.last), rng_aux, comp)
221   Вызывает insert_partial_sort(rng_data.first, it2, rng_data.last, comp, rng_aux)
222 Операция — ;
223 Возвращает true
```

<a id="sym-1746536"></a>

## boost::sort::spin_detail::range_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spinsort/spinsort.hpp, строка 243 · function

```
void boost::sort::spin_detail::range_sort(const range<Iter1_t> & range1,const range<Iter2_t> & range2,Compare comp,uint32_t level)
```

AST · строки 243–299

```
250 Операция — typedef value_iter<Iter1_t> value_t;
251 Операция — typedef value_iter<Iter2_t> value2_t;
252 Операция — static_assert (std::is_same<value_t, value2_t>::value, "Incompatible iterators\n");
258 Операция — typedef range<Iter1_t> range_it1;
259 Операция — typedef range<Iter2_t> range_it2;
260 Вызывает assert(range1.size() == range2.size() and level != 0)
263 Если (range1.size() > 1024)
265   Если ((level & 1) == 0)
267     Если (check_stable_sort(range2, range1, comp))
267       Завершает вызов без значения
269   Иначе
271     Если (check_stable_sort(range1, range2, comp))
273       Вызывает move_forward(range2, range1)
274       Завершает вызов без значения
275     Операция — ;
276   Операция — ;
277 Операция — ;
280 Объявляет — size_t nelem1 = (range1.size() + 1) >> 1;
281 Объявляет — range_it1 range_input1(range1.first, range1.first + nelem1), range_input2(range1.first + nelem1, range1.last);
284 Если (level < 2)
286   Вызывает insert_sort(range_input1.first, range_input1.last, comp)
287   Вызывает insert_sort(range_input2.first, range_input2.last, comp)
289 Иначе
291   Вызывает range_sort (range_it2(range2.first, range2.first + nelem1), range_input1, comp, level - 1)
294   Вызывает range_sort (range_it2(range2.first + nelem1, range2.last), range_input2, comp, level - 1)
296 Операция — ;
298 Вызывает merge(range2, range_input1, range_input2, comp)
```

<a id="sym-1746537"></a>

## boost::sort::spin_detail::sort_range_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spinsort/spinsort.hpp, строка 311 · function

```
void boost::sort::spin_detail::sort_range_sort(const range<Iter1_t> & rng_data,const range<Iter2_t> & rng_aux,Compare comp)
```

AST · строки 311–351

```
317 Операция — typedef value_iter<Iter1_t> value_t;
318 Операция — typedef value_iter<Iter2_t> value2_t;
319 Операция — static_assert (std::is_same<value_t, value2_t>::value, "Incompatible iterators\n");
326 Объявляет — static const uint32_t sort_min = 32;
327 Если (rng_data.size() <= sort_min)
329   Вызывает insert_sort(rng_data.first, rng_data.last, comp)
330   Завершает вызов без значения
331 Операция — ;
333 Ветка препроцессора — #ifdef __BS_DEBUG
334   Вызывает assert (rng_aux.size () >= rng_data.size ())
337 Объявляет — range<Iter2_t> rng_buffer(rng_aux.first, rng_aux.first + rng_data.size());
338 Объявляет — uint32_t nlevel = nbits64(((rng_data.size() + sort_min - 1) / sort_min) - 1);
342 Если ((nlevel & 1) == 0)
344   Вызывает range_sort(rng_buffer, rng_data, comp, nlevel)
346 Иначе
348   Вызывает range_sort(rng_data, rng_buffer, comp, nlevel)
349   Вызывает move_forward(rng_data, rng_buffer)
350 Операция — ;
```

<a id="sym-1746538"></a>

## boost::sort::spin_detail::spinsort::spinsort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spinsort/spinsort.hpp, строка 397 · prototype

```
boost::sort::spin_detail::spinsort::spinsort(Iter_t first,Iter_t last,Compare comp,value_t * paux,size_t naux)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746542)

Комментарий исходника

```
------------------------------------------------------------------------
PRIVATE FUNCTIONS
-------------------------------------------------------------------------
```

<a id="sym-1746539"></a>

## boost::sort::spin_detail::spinsort::spinsort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spinsort/spinsort.hpp, строка 404 · function

```
boost::sort::spin_detail::spinsort::spinsort(Iter_t first,Iter_t last,Compare comp=Compare ())
```

AST · строки 404–405

```
405 Инициализирует — : spinsort(first, last, comp, nullptr, 0)
405 Пустое тело функции.
```

<a id="sym-1746540"></a>

## boost::sort::spin_detail::spinsort::spinsort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spinsort/spinsort.hpp, строка 407 · function

```
boost::sort::spin_detail::spinsort::spinsort(Iter_t first,Iter_t last,Compare comp,range_buf range_aux)
```

AST · строки 407–408

```
408 Инициализирует — : spinsort(first, last, comp, range_aux.first, range_aux.size())
408 Пустое тело функции.
```

<a id="sym-1746541"></a>

## boost::sort::spin_detail::spinsort::~spinsort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spinsort/spinsort.hpp, строка 416 · function

```
boost::sort::spin_detail::spinsort::~spinsort(void)
```

AST · строки 416–424

```
418 Если (construct)
420   Вызывает destroy(range<value_t *>(ptr, ptr + nptr))
421   Записывает в construct значение false
422 Операция — ;
423 Если (owner and ptr != nullptr)
423   Вызывает std::free (ptr)
```

<a id="sym-1746542"></a>

## boost::sort::spin_detail::spinsort::spinsort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spinsort/spinsort.hpp, строка 445 · function

```
boost::sort::spin_detail::spinsort::spinsort(Iter_t first,Iter_t last,Compare comp,value_t * paux,size_t naux)
```

AST · строки 445–536

```
446 Инициализирует — : ptr(paux), nptr(naux), construct(false), owner(false)
448 Объявляет — range<Iter_t> range_input(first, last);
449 Вызывает assert(range_input.valid())
451 Объявляет — size_t nelem = range_input.size();
452 Записывает в owner значение construct = false
454 Записывает в nptr значение (nelem + 1) >> 1
455 Объявляет — size_t nelem_1 = nptr;
456 Объявляет — size_t nelem_2 = nelem - nelem_1;
458 Если (nelem <= (Sort_min << 1))
460   Вызывает insert_sort(range_input.first, range_input.last, comp)
461   Завершает вызов без значения
462 Операция — ;
465 Объявляет — bool sw = true;
466 Цикл — for (Iter_t it1 = first, it2 = first + 1; it2 != last and (sw = not comp(*it2, *it1)); it1 = it2++)
467   Операция — ;
468 Если (sw)
468   Завершает вызов без значения
471 Записывает в sw значение true
472 Цикл — for (Iter_t it1 = first, it2 = first + 1; it2 != last and (sw = comp(*it2, *it1)); it1 = it2++)
473   Операция — ;
474 Если (sw)
476   Объявляет — using std::swap;
477   Объявляет — size_t nelem2 = nelem >> 1;
478   Объявляет — Iter_t it1 = first, it2 = last - 1;
479   Цикл — for (size_t i = 0; i < nelem2; ++i)
480     Вызывает swap(*(it1++), *(it2--))
481   Завершает вызов без значения
482 Операция — ;
484 Если (ptr == nullptr)
486   Записывает в ptr значение reinterpret_cast <value_t*> (std::malloc (nptr * sizeof(value_t)))
489   Если (ptr == nullptr)
489     Выбрасывает исключение — throw std::bad_alloc();
490   Записывает в owner значение true
491 Операция — ;
492 Объявляет — range_buf range_aux(ptr, (ptr + nptr));
497 Объявляет — uint32_t nlevel = nbits64(((nelem + Sort_min - 1) / Sort_min) - 1) - 1;
498 Вызывает assert(nlevel != 0)
500 Если ((nlevel & 1) == 1)
507   Объявляет — range_it range_1(first, first + nelem_2), range_2(first + nelem_2, last);
509   Записывает в range_aux значение move_construct(range_aux, range_2)
510   Записывает в construct значение true
512   Вызывает range_sort(range_aux, range_2, comp, nlevel)
513   Объявляет — range_buf rng_bx(range_aux.first, range_aux.first + nelem_2);
515   Вызывает range_sort(range_1, rng_bx, comp, nlevel)
516   Вызывает merge_half(range_input, rng_bx, range_2, comp)
518 Иначе
525   Объявляет — range_it range_1(first, first + nelem_1), range_2(first + nelem_1, last);
527   Записывает в range_aux значение move_construct(range_aux, range_1)
528   Записывает в construct значение true
530   Вызывает range_sort(range_1, range_aux, comp, nlevel)
532   Записывает в range_1.last значение range_1.first + range_2.size()
533   Вызывает range_sort(range_1, range_2, comp, nlevel)
534   Вызывает merge_half(range_input, range_aux, range_2, comp)
535 Операция — ;
```

<a id="sym-1746543"></a>

## boost::sort::spinsort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spinsort/spinsort.hpp, строка 553 · function

```
void boost::sort::spinsort(Iter_t first,Iter_t last,Compare comp=Compare ())
```

AST · строки 553–556

```
555 Вызывает spin_detail::spinsort <Iter_t, Compare> (first, last, comp)
```

<a id="sym-1746544"></a>

## boost::sort::indirect_spinsort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spinsort/spinsort.hpp, строка 559 · function

```
void boost::sort::indirect_spinsort(Iter_t first,Iter_t last,Compare comp=Compare ())
```

AST · строки 559–565

```
562 Операция — typedef typename std::vector<Iter_t>::iterator itx_iter;
563 Операция — typedef common::less_ptr_no_null <Iter_t, Compare> itx_comp;
564 Вызывает common::indirect_sort (spinsort<itx_iter, itx_comp>, first, last, comp)
```

<a id="sym-1746545"></a>

## boost::sort::spreadsort::detail::cast_float_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/detail/float_sort.hpp, строка 37 · function

```
Cast_type boost::sort::spreadsort::detail::cast_float_iter(const RandomAccessIter & floatiter)
```

AST · строки 37–48

```
39 Операция — typedef typename std::iterator_traits<RandomAccessIter>::value_type Data_type;
42 Вызывает BOOST_STATIC_ASSERT(sizeof(Cast_type) == sizeof(Data_type))
43 Вызывает BOOST_STATIC_ASSERT(std::numeric_limits<Data_type>::is_iec559)
44 Вызывает BOOST_STATIC_ASSERT(std::numeric_limits<Cast_type>::is_integer)
45 Объявляет — Cast_type result;
46 Вызывает std::memcpy(&result, &(*floatiter), sizeof(Data_type))
47 Возвращает result
```

<a id="sym-1746546"></a>

## boost::sort::spreadsort::detail::is_sorted_or_find_extremes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/detail/float_sort.hpp, строка 54 · function

```
bool boost::sort::spreadsort::detail::is_sorted_or_find_extremes(RandomAccessIter current,RandomAccessIter last,Div_type & max,Div_type & min,Right_shift rshift)
```

AST · строки 54–70

```
57 Записывает в min значение max = rshift(*current, 0)
58 Объявляет — RandomAccessIter prev = current;
59 Объявляет — bool sorted = true;
60 Цикл с условием — while (++current < last)
61   Объявляет — Div_type value = rshift(*current, 0);
62   Обновляет sorted операцией &= с *current >= *prev
63   Записывает в prev значение current
64   Если (max < value)
65     Записывает в max значение value
66   Иначе
66     Если (value < min)
67       Записывает в min значение value
69 Возвращает sorted
```

<a id="sym-1746547"></a>

## boost::sort::spreadsort::detail::is_sorted_or_find_extremes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/detail/float_sort.hpp, строка 77 · function

```
bool boost::sort::spreadsort::detail::is_sorted_or_find_extremes(RandomAccessIter current,RandomAccessIter last,Div_type & max,Div_type & min,Right_shift rshift,Compare comp)
```

AST · строки 77–94

```
81 Записывает в min значение max = rshift(*current, 0)
82 Объявляет — RandomAccessIter prev = current;
83 Объявляет — bool sorted = true;
84 Цикл с условием — while (++current < last)
85   Объявляет — Div_type value = rshift(*current, 0);
86   Обновляет sorted операцией &= с !comp(*current, *prev)
87   Записывает в prev значение current
88   Если (max < value)
89     Записывает в max значение value
90   Иначе
90     Если (value < min)
91       Записывает в min значение value
93 Возвращает sorted
```

<a id="sym-1746548"></a>

## boost::sort::spreadsort::detail::inner_float_swap_loop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/detail/float_sort.hpp, строка 98 · function

```
void boost::sort::spreadsort::detail::inner_float_swap_loop(RandomAccessIter * bins,const RandomAccessIter & nextbinstart,unsigned ii,const unsigned log_divisor,const Div_type div_min)
```

AST · строки 98–128

```
102 Объявляет — RandomAccessIter * local_bin = bins + ii;
103 Цикл — for (RandomAccessIter current = *local_bin; current < nextbinstart; ++current)
105   Цикл — for (RandomAccessIter * target_bin = (bins + ((cast_float_iter<Div_type, RandomAccessIter>(current) >> log_divisor) - div_min)); target_bin != local_bin; target_bin = bins + ((cast_float_iter<Div_type, RandomAccessIter> (current) >> log_divisor) - div_min))
110     Объявляет — typename std::iterator_traits<RandomAccessIter>::value_type tmp;
111     Объявляет — RandomAccessIter b = (*target_bin)++;
112     Объявляет — RandomAccessIter * b_bin = bins + ((cast_float_iter<Div_type, RandomAccessIter>(b) >> log_divisor) - div_min);
116     Если (b_bin != local_bin)
117       Объявляет — RandomAccessIter c = (*b_bin)++;
118       Записывает в tmp значение *c
119       Записывает в *c значение *b
121     Иначе
122       Записывает в tmp значение *b
123     Записывает в *b значение *current
124     Записывает в *current значение tmp
127 Записывает в *local_bin значение nextbinstart
```

<a id="sym-1746549"></a>

## boost::sort::spreadsort::detail::float_swap_loop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/detail/float_sort.hpp, строка 131 · function

```
void boost::sort::spreadsort::detail::float_swap_loop(RandomAccessIter * bins,RandomAccessIter & nextbinstart,unsigned ii,const size_t * bin_sizes,const unsigned log_divisor,const Div_type div_min)
```

AST · строки 131–139

```
136 Обновляет nextbinstart операцией += с bin_sizes[ii]
137 Вызывает inner_float_swap_loop<RandomAccessIter, Div_type> (bins, nextbinstart, ii, log_divisor, div_min)
```

<a id="sym-1746550"></a>

## boost::sort::spreadsort::detail::is_sorted_or_find_extremes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/detail/float_sort.hpp, строка 145 · function

```
bool boost::sort::spreadsort::detail::is_sorted_or_find_extremes(RandomAccessIter current,RandomAccessIter last,Cast_type & max,Cast_type & min)
```

AST · строки 145–161

```
148 Записывает в min значение max = cast_float_iter<Cast_type, RandomAccessIter>(current)
149 Объявляет — RandomAccessIter prev = current;
150 Объявляет — bool sorted = true;
151 Цикл с условием — while (++current < last)
152   Объявляет — Cast_type value = cast_float_iter<Cast_type, RandomAccessIter>(current);
153   Обновляет sorted операцией &= с *current >= *prev
154   Записывает в prev значение current
155   Если (max < value)
156     Записывает в max значение value
157   Иначе
157     Если (value < min)
158       Записывает в min значение value
160 Возвращает sorted
```

<a id="sym-1746551"></a>

## boost::sort::spreadsort::detail::positive_float_sort_rec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/detail/float_sort.hpp, строка 166 · function

```
void boost::sort::spreadsort::detail::positive_float_sort_rec(RandomAccessIter first,RandomAccessIter last,std::vector<RandomAccessIter> & bin_cache,unsigned cache_offset,size_t * bin_sizes)
```

AST · строки 166–219

```
170 Объявляет — Div_type max, min;
171 Если (is_sorted_or_find_extremes<RandomAccessIter, Div_type>(first, last, max, min))
173   Завершает вызов без значения
174 Объявляет — unsigned log_divisor = get_log_divisor<float_log_mean_bin_size>( last - first, rough_log_2_size(Size_type(max - min)));
176 Объявляет — Div_type div_min = min >> log_divisor;
177 Объявляет — Div_type div_max = max >> log_divisor;
178 Объявляет — unsigned bin_count = unsigned(div_max - div_min) + 1;
179 Объявляет — unsigned cache_end;
180 Объявляет — RandomAccessIter * bins = size_bins(bin_sizes, bin_cache, cache_offset, cache_end, bin_count);
184 Цикл — for (RandomAccessIter current = first; current != last;)
185   Операция — bin_sizes[unsigned((cast_float_iter<Div_type, RandomAccessIter>( current++) >> log_divisor) - div_min)]++
187 Записывает в bins[0] значение first
188 Цикл — for (unsigned u = 0; u < bin_count - 1; u++)
189   Записывает в bins[u + 1] значение bins[u] + bin_sizes[u]
193 Объявляет — RandomAccessIter nextbinstart = first;
194 Цикл — for (unsigned u = 0; u < bin_count - 1; ++u)
195   Вызывает float_swap_loop<RandomAccessIter, Div_type> (bins, nextbinstart, u, bin_sizes, log_divisor, div_min)
197 Записывает в bins[bin_count - 1] значение last
200 Если (!log_divisor)
201   Завершает вызов без значения
204 Объявляет — size_t max_count = get_min_count<float_log_mean_bin_size, float_log_min_split_count, float_log_finishing_count>(log_divisor);
207 Объявляет — RandomAccessIter lastPos = first;
208 Цикл — for (unsigned u = cache_offset; u < cache_end; lastPos = bin_cache[u], ++u)
210   Объявляет — size_t count = bin_cache[u] - lastPos;
211   Если (count < 2)
212     Переходит к следующей итерации — continue;
213   Если (count < max_count)
214     Вызывает boost::sort::pdqsort(lastPos, bin_cache[u])
215   Иначе
216     Вызывает positive_float_sort_rec<RandomAccessIter, Div_type, Size_type> (lastPos, bin_cache[u], bin_cache, cache_end, bin_sizes)
```

<a id="sym-1746552"></a>

## boost::sort::spreadsort::detail::negative_float_sort_rec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/detail/float_sort.hpp, строка 225 · function

```
void boost::sort::spreadsort::detail::negative_float_sort_rec(RandomAccessIter first,RandomAccessIter last,std::vector<RandomAccessIter> & bin_cache,unsigned cache_offset,size_t * bin_sizes)
```

AST · строки 225–280

```
229 Объявляет — Div_type max, min;
230 Если (is_sorted_or_find_extremes<RandomAccessIter, Div_type>(first, last, max, min))
232   Завершает вызов без значения
234 Объявляет — unsigned log_divisor = get_log_divisor<float_log_mean_bin_size>( last - first, rough_log_2_size(Size_type(max - min)));
236 Объявляет — Div_type div_min = min >> log_divisor;
237 Объявляет — Div_type div_max = max >> log_divisor;
238 Объявляет — unsigned bin_count = unsigned(div_max - div_min) + 1;
239 Объявляет — unsigned cache_end;
240 Объявляет — RandomAccessIter * bins = size_bins(bin_sizes, bin_cache, cache_offset, cache_end, bin_count);
244 Цикл — for (RandomAccessIter current = first; current != last;)
245   Операция — bin_sizes[unsigned((cast_float_iter<Div_type, RandomAccessIter>( current++) >> log_divisor) - div_min)]++
247 Записывает в bins[bin_count - 1] значение first
248 Цикл — for (int ii = bin_count - 2; ii >= 0; --ii)
249   Записывает в bins[ii] значение bins[ii + 1] + bin_sizes[ii + 1]
252 Объявляет — RandomAccessIter nextbinstart = first;
254 Цикл — for (int ii = bin_count - 1; ii > 0; --ii)
255   Вызывает float_swap_loop<RandomAccessIter, Div_type> (bins, nextbinstart, ii, bin_sizes, log_divisor, div_min)
258 Записывает в bin_cache[cache_offset] значение last
261 Если (!log_divisor)
262   Завершает вызов без значения
265 Объявляет — size_t max_count = get_min_count<float_log_mean_bin_size, float_log_min_split_count, float_log_finishing_count>(log_divisor);
268 Объявляет — RandomAccessIter lastPos = first;
269 Цикл — for (int ii = cache_end - 1; ii >= static_cast<int>(cache_offset); lastPos = bin_cache[ii], --ii)
271   Объявляет — size_t count = bin_cache[ii] - lastPos;
272   Если (count < 2)
273     Переходит к следующей итерации — continue;
274   Если (count < max_count)
275     Вызывает boost::sort::pdqsort(lastPos, bin_cache[ii])
276   Иначе
277     Вызывает negative_float_sort_rec<RandomAccessIter, Div_type, Size_type> (lastPos, bin_cache[ii], bin_cache, cache_end, bin_sizes)
```

<a id="sym-1746553"></a>

## boost::sort::spreadsort::detail::negative_float_sort_rec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/detail/float_sort.hpp, строка 287 · function

```
void boost::sort::spreadsort::detail::negative_float_sort_rec(RandomAccessIter first,RandomAccessIter last,std::vector<RandomAccessIter> & bin_cache,unsigned cache_offset,size_t * bin_sizes,Right_shift rshift)
```

AST · строки 287–340

```
291 Объявляет — Div_type max, min;
292 Если (is_sorted_or_find_extremes(first, last, max, min, rshift))
293   Завершает вызов без значения
294 Объявляет — unsigned log_divisor = get_log_divisor<float_log_mean_bin_size>( last - first, rough_log_2_size(Size_type(max - min)));
296 Объявляет — Div_type div_min = min >> log_divisor;
297 Объявляет — Div_type div_max = max >> log_divisor;
298 Объявляет — unsigned bin_count = unsigned(div_max - div_min) + 1;
299 Объявляет — unsigned cache_end;
300 Объявляет — RandomAccessIter * bins = size_bins(bin_sizes, bin_cache, cache_offset, cache_end, bin_count);
304 Цикл — for (RandomAccessIter current = first; current != last;)
305   Операция — bin_sizes[unsigned(rshift(*(current++), log_divisor) - div_min)]++
306 Записывает в bins[bin_count - 1] значение first
307 Цикл — for (int ii = bin_count - 2; ii >= 0; --ii)
308   Записывает в bins[ii] значение bins[ii + 1] + bin_sizes[ii + 1]
311 Объявляет — RandomAccessIter nextbinstart = first;
313 Цикл — for (int ii = bin_count - 1; ii > 0; --ii)
314   Вызывает swap_loop<RandomAccessIter, Div_type, Right_shift> (bins, nextbinstart, ii, rshift, bin_sizes, log_divisor, div_min)
317 Записывает в bin_cache[cache_offset] значение last
320 Если (!log_divisor)
321   Завершает вызов без значения
324 Объявляет — size_t max_count = get_min_count<float_log_mean_bin_size, float_log_min_split_count, float_log_finishing_count>(log_divisor);
327 Объявляет — RandomAccessIter lastPos = first;
328 Цикл — for (int ii = cache_end - 1; ii >= static_cast<int>(cache_offset); lastPos = bin_cache[ii], --ii)
330   Объявляет — size_t count = bin_cache[ii] - lastPos;
331   Если (count < 2)
332     Переходит к следующей итерации — continue;
333   Если (count < max_count)
334     Вызывает boost::sort::pdqsort(lastPos, bin_cache[ii])
335   Иначе
336     Вызывает negative_float_sort_rec<RandomAccessIter, Div_type, Right_shift, Size_type> (lastPos, bin_cache[ii], bin_cache, cache_end, bin_sizes, rshift)
```

<a id="sym-1746554"></a>

## boost::sort::spreadsort::detail::negative_float_sort_rec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/detail/float_sort.hpp, строка 345 · function

```
void boost::sort::spreadsort::detail::negative_float_sort_rec(RandomAccessIter first,RandomAccessIter last,std::vector<RandomAccessIter> & bin_cache,unsigned cache_offset,size_t * bin_sizes,Right_shift rshift,Compare comp)
```

AST · строки 345–399

```
349 Объявляет — Div_type max, min;
350 Если (is_sorted_or_find_extremes(first, last, max, min, rshift, comp))
351   Завершает вызов без значения
352 Объявляет — unsigned log_divisor = get_log_divisor<float_log_mean_bin_size>( last - first, rough_log_2_size(Size_type(max - min)));
354 Объявляет — Div_type div_min = min >> log_divisor;
355 Объявляет — Div_type div_max = max >> log_divisor;
356 Объявляет — unsigned bin_count = unsigned(div_max - div_min) + 1;
357 Объявляет — unsigned cache_end;
358 Объявляет — RandomAccessIter * bins = size_bins(bin_sizes, bin_cache, cache_offset, cache_end, bin_count);
362 Цикл — for (RandomAccessIter current = first; current != last;)
363   Операция — bin_sizes[unsigned(rshift(*(current++), log_divisor) - div_min)]++
364 Записывает в bins[bin_count - 1] значение first
365 Цикл — for (int ii = bin_count - 2; ii >= 0; --ii)
366   Записывает в bins[ii] значение bins[ii + 1] + bin_sizes[ii + 1]
369 Объявляет — RandomAccessIter nextbinstart = first;
371 Цикл — for (int ii = bin_count - 1; ii > 0; --ii)
372   Вызывает swap_loop<RandomAccessIter, Div_type, Right_shift> (bins, nextbinstart, ii, rshift, bin_sizes, log_divisor, div_min)
375 Записывает в bin_cache[cache_offset] значение last
378 Если (!log_divisor)
379   Завершает вызов без значения
382 Объявляет — size_t max_count = get_min_count<float_log_mean_bin_size, float_log_min_split_count, float_log_finishing_count>(log_divisor);
385 Объявляет — RandomAccessIter lastPos = first;
386 Цикл — for (int ii = cache_end - 1; ii >= static_cast<int>(cache_offset); lastPos = bin_cache[ii], --ii)
388   Объявляет — size_t count = bin_cache[ii] - lastPos;
389   Если (count < 2)
390     Переходит к следующей итерации — continue;
391   Если (count < max_count)
392     Вызывает boost::sort::pdqsort(lastPos, bin_cache[ii], comp)
393   Иначе
394     Вызывает negative_float_sort_rec<RandomAccessIter, Div_type, Right_shift, Compare, Size_type>(lastPos, bin_cache[ii], bin_cache, cache_end, bin_sizes, rshift, comp)
```

<a id="sym-1746555"></a>

## boost::sort::spreadsort::detail::float_sort_rec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/detail/float_sort.hpp, строка 404 · function

```
void boost::sort::spreadsort::detail::float_sort_rec(RandomAccessIter first,RandomAccessIter last,std::vector<RandomAccessIter> & bin_cache,unsigned cache_offset,size_t * bin_sizes)
```

AST · строки 404–496

```
408 Объявляет — Div_type max, min;
409 Если (is_sorted_or_find_extremes<RandomAccessIter, Div_type>(first, last, max, min))
411   Завершает вызов без значения
412 Объявляет — unsigned log_divisor = get_log_divisor<float_log_mean_bin_size>( last - first, rough_log_2_size(Size_type(max/2 - min/2)) + 1);
414 Объявляет — Div_type div_min = min >> log_divisor;
415 Объявляет — Div_type div_max = max >> log_divisor;
416 Объявляет — unsigned bin_count = unsigned(div_max - div_min) + 1;
417 Объявляет — unsigned cache_end;
418 Объявляет — RandomAccessIter * bins = size_bins(bin_sizes, bin_cache, cache_offset, cache_end, bin_count);
422 Цикл — for (RandomAccessIter current = first; current != last;)
423   Операция — bin_sizes[unsigned((cast_float_iter<Div_type, RandomAccessIter>( current++) >> log_divisor) - div_min)]++
427 Объявляет — unsigned first_positive = (div_min < 0) ? unsigned(-div_min) : 0;
429 Если (cache_offset + first_positive > cache_end)
430   Записывает в first_positive значение cache_end - cache_offset
435 Если (first_positive > 0)
436   Записывает в bins[first_positive - 1] значение first
437   Цикл — for (int ii = first_positive - 2; ii >= 0; --ii)
438     Записывает в bins[ii] значение first + bin_sizes[ii + 1]
439     Обновляет bin_sizes[ii] операцией += с bin_sizes[ii + 1]
442   Если (first_positive < bin_count)
443     Записывает в bins[first_positive] значение first + bin_sizes[0]
444     Обновляет bin_sizes[first_positive] операцией += с bin_sizes[0]
447 Иначе
448   Записывает в bins[0] значение first
449 Цикл — for (unsigned u = first_positive; u < bin_count - 1; u++)
450   Записывает в bins[u + 1] значение first + bin_sizes[u]
451   Обновляет bin_sizes[u + 1] операцией += с bin_sizes[u]
455 Объявляет — RandomAccessIter nextbinstart = first;
456 Цикл — for (unsigned u = 0; u < bin_count; ++u)
457   Записывает в nextbinstart значение first + bin_sizes[u]
458   Вызывает inner_float_swap_loop<RandomAccessIter, Div_type> (bins, nextbinstart, u, log_divisor, div_min)
462 Если (!log_divisor)
463   Завершает вызов без значения
466 Объявляет — size_t max_count = get_min_count<float_log_mean_bin_size, float_log_min_split_count, float_log_finishing_count>(log_divisor);
469 Объявляет — RandomAccessIter lastPos = first;
470 Цикл — for (int ii = cache_offset + first_positive - 1; ii >= static_cast<int>(cache_offset); lastPos = bin_cache[ii--])
473   Объявляет — size_t count = bin_cache[ii] - lastPos;
474   Если (count < 2)
475     Переходит к следующей итерации — continue;
476   Если (count < max_count)
477     Вызывает boost::sort::pdqsort(lastPos, bin_cache[ii])
479   Иначе
480     Вызывает negative_float_sort_rec<RandomAccessIter, Div_type, Size_type> (lastPos, bin_cache[ii], bin_cache, cache_end, bin_sizes)
484 Цикл — for (unsigned u = cache_offset + first_positive; u < cache_end; lastPos = bin_cache[u], ++u)
486   Объявляет — size_t count = bin_cache[u] - lastPos;
487   Если (count < 2)
488     Переходит к следующей итерации — continue;
489   Если (count < max_count)
490     Вызывает boost::sort::pdqsort(lastPos, bin_cache[u])
492   Иначе
493     Вызывает positive_float_sort_rec<RandomAccessIter, Div_type, Size_type> (lastPos, bin_cache[u], bin_cache, cache_end, bin_sizes)
```

<a id="sym-1746556"></a>

## boost::sort::spreadsort::detail::float_sort_rec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/detail/float_sort.hpp, строка 502 · function

```
void boost::sort::spreadsort::detail::float_sort_rec(RandomAccessIter first,RandomAccessIter last,std::vector<RandomAccessIter> & bin_cache,unsigned cache_offset,size_t * bin_sizes,Right_shift rshift)
```

AST · строки 502–595

```
506 Объявляет — Div_type max, min;
507 Если (is_sorted_or_find_extremes(first, last, max, min, rshift))
508   Завершает вызов без значения
509 Объявляет — unsigned log_divisor = get_log_divisor<float_log_mean_bin_size>( last - first, rough_log_2_size(Size_type(max/2 - min/2)) + 1);
511 Объявляет — Div_type div_min = min >> log_divisor;
512 Объявляет — Div_type div_max = max >> log_divisor;
513 Объявляет — unsigned bin_count = unsigned(div_max - div_min) + 1;
514 Объявляет — unsigned cache_end;
515 Объявляет — RandomAccessIter * bins = size_bins(bin_sizes, bin_cache, cache_offset, cache_end, bin_count);
519 Цикл — for (RandomAccessIter current = first; current != last;)
520   Операция — bin_sizes[unsigned(rshift(*(current++), log_divisor) - div_min)]++
522 Объявляет — unsigned first_positive = (div_min < 0) ? unsigned(-div_min) : 0;
524 Если (cache_offset + first_positive > cache_end)
525   Записывает в first_positive значение cache_end - cache_offset
530 Если (first_positive > 0)
531   Записывает в bins[first_positive - 1] значение first
532   Цикл — for (int ii = first_positive - 2; ii >= 0; --ii)
533     Записывает в bins[ii] значение first + bin_sizes[ii + 1]
534     Обновляет bin_sizes[ii] операцией += с bin_sizes[ii + 1]
537   Если (static_cast<unsigned>(first_positive) < bin_count)
538     Записывает в bins[first_positive] значение first + bin_sizes[0]
539     Обновляет bin_sizes[first_positive] операцией += с bin_sizes[0]
542 Иначе
543   Записывает в bins[0] значение first
544 Цикл — for (unsigned u = first_positive; u < bin_count - 1; u++)
545   Записывает в bins[u + 1] значение first + bin_sizes[u]
546   Обновляет bin_sizes[u + 1] операцией += с bin_sizes[u]
550 Объявляет — RandomAccessIter next_bin_start = first;
551 Цикл — for (unsigned u = 0; u < bin_count; ++u)
552   Записывает в next_bin_start значение first + bin_sizes[u]
553   Вызывает inner_swap_loop<RandomAccessIter, Div_type, Right_shift> (bins, next_bin_start, u, rshift, log_divisor, div_min)
558 Если (!log_divisor)
559   Завершает вызов без значения
562 Объявляет — size_t max_count = get_min_count<float_log_mean_bin_size, float_log_min_split_count, float_log_finishing_count>(log_divisor);
565 Объявляет — RandomAccessIter lastPos = first;
566 Цикл — for (int ii = cache_offset + first_positive - 1; ii >= static_cast<int>(cache_offset); lastPos = bin_cache[ii--])
569   Объявляет — size_t count = bin_cache[ii] - lastPos;
570   Если (count < 2)
571     Переходит к следующей итерации — continue;
572   Если (count < max_count)
573     Вызывает boost::sort::pdqsort(lastPos, bin_cache[ii])
575   Иначе
576     Вызывает negative_float_sort_rec<RandomAccessIter, Div_type, Right_shift, Size_type>(lastPos, bin_cache[ii], bin_cache, cache_end, bin_sizes, rshift)
581 Цикл — for (unsigned u = cache_offset + first_positive; u < cache_end; lastPos = bin_cache[u], ++u)
583   Объявляет — size_t count = bin_cache[u] - lastPos;
584   Если (count < 2)
585     Переходит к следующей итерации — continue;
586   Если (count < max_count)
587     Вызывает boost::sort::pdqsort(lastPos, bin_cache[u])
589   Иначе
590     Вызывает spreadsort_rec<RandomAccessIter, Div_type, Right_shift, Size_type, float_log_mean_bin_size, float_log_min_split_count, float_log_finishing_count> (lastPos, bin_cache[u], bin_cache, cache_end, bin_sizes, rshift)
```

<a id="sym-1746557"></a>

## boost::sort::spreadsort::detail::float_sort_rec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/detail/float_sort.hpp, строка 600 · function

```
void boost::sort::spreadsort::detail::float_sort_rec(RandomAccessIter first,RandomAccessIter last,std::vector<RandomAccessIter> & bin_cache,unsigned cache_offset,size_t * bin_sizes,Right_shift rshift,Compare comp)
```

AST · строки 600–695

```
604 Объявляет — Div_type max, min;
605 Если (is_sorted_or_find_extremes(first, last, max, min, rshift, comp))
606   Завершает вызов без значения
607 Объявляет — unsigned log_divisor = get_log_divisor<float_log_mean_bin_size>( last - first, rough_log_2_size(Size_type(max/2 - min/2)) + 1);
609 Объявляет — Div_type div_min = min >> log_divisor;
610 Объявляет — Div_type div_max = max >> log_divisor;
611 Объявляет — unsigned bin_count = unsigned(div_max - div_min) + 1;
612 Объявляет — unsigned cache_end;
613 Объявляет — RandomAccessIter * bins = size_bins(bin_sizes, bin_cache, cache_offset, cache_end, bin_count);
617 Цикл — for (RandomAccessIter current = first; current != last;)
618   Операция — bin_sizes[unsigned(rshift(*(current++), log_divisor) - div_min)]++
620 Объявляет — unsigned first_positive = (div_min < 0) ? static_cast<unsigned>(-div_min) : 0;
623 Если (cache_offset + first_positive > cache_end)
624   Записывает в first_positive значение cache_end - cache_offset
629 Если (first_positive > 0)
630   Записывает в bins[first_positive - 1] значение first
631   Цикл — for (int ii = first_positive - 2; ii >= 0; --ii)
632     Записывает в bins[ii] значение first + bin_sizes[ii + 1]
633     Обновляет bin_sizes[ii] операцией += с bin_sizes[ii + 1]
636   Если (static_cast<unsigned>(first_positive) < bin_count)
637     Записывает в bins[first_positive] значение first + bin_sizes[0]
638     Обновляет bin_sizes[first_positive] операцией += с bin_sizes[0]
641 Иначе
642   Записывает в bins[0] значение first
643 Цикл — for (unsigned u = first_positive; u < bin_count - 1; u++)
644   Записывает в bins[u + 1] значение first + bin_sizes[u]
645   Обновляет bin_sizes[u + 1] операцией += с bin_sizes[u]
649 Объявляет — RandomAccessIter next_bin_start = first;
650 Цикл — for (unsigned u = 0; u < bin_count; ++u)
651   Записывает в next_bin_start значение first + bin_sizes[u]
652   Вызывает inner_swap_loop<RandomAccessIter, Div_type, Right_shift> (bins, next_bin_start, u, rshift, log_divisor, div_min)
657 Если (!log_divisor)
658   Завершает вызов без значения
661 Объявляет — size_t max_count = get_min_count<float_log_mean_bin_size, float_log_min_split_count, float_log_finishing_count>(log_divisor);
664 Объявляет — RandomAccessIter lastPos = first;
665 Цикл — for (int ii = cache_offset + first_positive - 1; ii >= static_cast<int>(cache_offset); lastPos = bin_cache[ii--])
668   Объявляет — size_t count = bin_cache[ii] - lastPos;
669   Если (count < 2)
670     Переходит к следующей итерации — continue;
671   Если (count < max_count)
672     Вызывает boost::sort::pdqsort(lastPos, bin_cache[ii], comp)
674   Иначе
675     Вызывает negative_float_sort_rec<RandomAccessIter, Div_type, Right_shift, Compare, Size_type>(lastPos, bin_cache[ii], bin_cache, cache_end, bin_sizes, rshift, comp)
681 Цикл — for (unsigned u = cache_offset + first_positive; u < cache_end; lastPos = bin_cache[u], ++u)
683   Объявляет — size_t count = bin_cache[u] - lastPos;
684   Если (count < 2)
685     Переходит к следующей итерации — continue;
686   Если (count < max_count)
687     Вызывает boost::sort::pdqsort(lastPos, bin_cache[u], comp)
689   Иначе
690     Вызывает spreadsort_rec<RandomAccessIter, Div_type, Right_shift, Compare, Size_type, float_log_mean_bin_size, float_log_min_split_count, float_log_finishing_count> (lastPos, bin_cache[u], bin_cache, cache_end, bin_sizes, rshift, comp)
```

<a id="sym-1746558"></a>

## boost::sort::spreadsort::detail::float_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/detail/float_sort.hpp, строка 704 · function

```
boost::sort::spreadsort::detail::float_sort(RandomAccessIter first,RandomAccessIter last)
```

AST · строки 704–710

```
706 Объявляет — size_t bin_sizes[1 << max_finishing_splits];
707 Объявляет — std::vector<RandomAccessIter> bin_cache;
708 Вызывает float_sort_rec<RandomAccessIter, boost::int32_t, boost::uint32_t> (first, last, bin_cache, 0, bin_sizes)
```

<a id="sym-1746559"></a>

## boost::sort::spreadsort::detail::float_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/detail/float_sort.hpp, строка 719 · function

```
boost::sort::spreadsort::detail::float_sort(RandomAccessIter first,RandomAccessIter last)
```

AST · строки 719–725

```
721 Объявляет — size_t bin_sizes[1 << max_finishing_splits];
722 Объявляет — std::vector<RandomAccessIter> bin_cache;
723 Вызывает float_sort_rec<RandomAccessIter, boost::int64_t, boost::uint64_t> (first, last, bin_cache, 0, bin_sizes)
```

<a id="sym-1746560"></a>

## boost::sort::spreadsort::detail::float_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/detail/float_sort.hpp, строка 735 · function

```
boost::disable_if_c<(sizeof (boost::uint64_t)==sizeof (typename std::iterator_traits<RandomAccessIter>::value_type)||sizeof (boost::uint32_t)==sizeof (typename std::iterator_traits<RandomAccessIter>::value_type))&& std::numeric_limits<typename std::iterator_traits<RandomAccessIter>::value_type>::is_iec559,void>::type boost::sort::spreadsort::detail::float_sort(RandomAccessIter first,RandomAccessIter last)
```

AST · строки 735–744

```
737 Вызывает BOOST_STATIC_ASSERT(!(sizeof(boost::uint64_t) == sizeof(typename std::iterator_traits<RandomAccessIter>::value_type) || sizeof(boost::uint32_t) == sizeof(typename std::iterator_traits<RandomAccessIter>::value_type)) || !std::numeric_limits<typename std::iterator_traits<RandomAccessIter>::value_type>::is_iec559)
743 Вызывает boost::sort::pdqsort(first, last)
```

<a id="sym-1746561"></a>

## boost::sort::spreadsort::detail::float_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/detail/float_sort.hpp, строка 764 · function

```
boost::sort::spreadsort::detail::float_sort(RandomAccessIter first,RandomAccessIter last,Div_type,Right_shift rshift)
```

AST · строки 764–771

```
767 Объявляет — size_t bin_sizes[1 << max_finishing_splits];
768 Объявляет — std::vector<RandomAccessIter> bin_cache;
769 Вызывает float_sort_rec<RandomAccessIter, Div_type, Right_shift, boost::uintmax_t> (first, last, bin_cache, 0, bin_sizes, rshift)
```

<a id="sym-1746562"></a>

## boost::sort::spreadsort::detail::boost::sort::pdqsort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/detail/float_sort.hpp, строка 780 · prototype

```
boost::sort::spreadsort::detail::boost::sort::pdqsort(first,last)
```

Реализация для этой записи пока не установлена.

<a id="sym-1746563"></a>

## boost::sort::spreadsort::detail::float_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/detail/float_sort.hpp, строка 803 · function

```
boost::sort::spreadsort::detail::float_sort(RandomAccessIter first,RandomAccessIter last,Div_type,Right_shift rshift,Compare comp)
```

AST · строки 803–811

```
806 Объявляет — size_t bin_sizes[1 << max_finishing_splits];
807 Объявляет — std::vector<RandomAccessIter> bin_cache;
808 Вызывает float_sort_rec<RandomAccessIter, Div_type, Right_shift, Compare, boost::uintmax_t> (first, last, bin_cache, 0, bin_sizes, rshift, comp)
```

<a id="sym-1746564"></a>

## boost::sort::spreadsort::detail::boost::sort::pdqsort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/detail/float_sort.hpp, строка 821 · prototype

```
boost::sort::spreadsort::detail::boost::sort::pdqsort(first,last,comp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1746565"></a>

## boost::sort::spreadsort::detail::is_sorted_or_find_extremes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/detail/integer_sort.hpp, строка 35 · function

```
bool boost::sort::spreadsort::detail::is_sorted_or_find_extremes(RandomAccessIter current,RandomAccessIter last,RandomAccessIter & max,RandomAccessIter & min)
```

AST · строки 35–56

```
38 Записывает в min значение max = current
40 Цикл с условием — while (!(*(current + 1) < *current))
42   Если (++current == last - 1)
43     Возвращает true
47 Записывает в max значение current
49 Цикл с условием — while (++current < last)
50   Если (*max < *current)
51     Записывает в max значение current
52   Иначе
52     Если (*current < *min)
53       Записывает в min значение current
55 Возвращает false
```

<a id="sym-1746566"></a>

## boost::sort::spreadsort::detail::is_sorted_or_find_extremes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/detail/integer_sort.hpp, строка 63 · function

```
bool boost::sort::spreadsort::detail::is_sorted_or_find_extremes(RandomAccessIter current,RandomAccessIter last,RandomAccessIter & max,RandomAccessIter & min,Compare comp)
```

AST · строки 63–82

```
66 Записывает в min значение max = current
67 Цикл с условием — while (!comp(*(current + 1), *current))
69   Если (++current == last - 1)
70     Возвращает true
74 Записывает в max значение current
75 Цикл с условием — while (++current < last)
76   Если (comp(*max, *current))
77     Записывает в max значение current
78   Иначе
78     Если (comp(*current, *min))
79       Записывает в min значение current
81 Возвращает false
```

<a id="sym-1746567"></a>

## boost::sort::spreadsort::detail::get_log_divisor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/detail/integer_sort.hpp, строка 87 · function

```
int boost::sort::spreadsort::detail::get_log_divisor(size_t count,int log_range)
```

AST · строки 87–103

```
89 Объявляет — int log_divisor;
92 Если ((log_divisor = log_range - rough_log_2_size(count)) <= 0 && log_range <= max_finishing_splits)
94   Записывает в log_divisor значение 0
95 Иначе
97   Обновляет log_divisor операцией += с log_mean_bin_size
99   Если ((log_range - log_divisor) > max_splits)
100     Записывает в log_divisor значение log_range - max_splits
102 Возвращает log_divisor
```

<a id="sym-1746568"></a>

## boost::sort::spreadsort::detail::spreadsort_rec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/detail/integer_sort.hpp, строка 108 · function

```
void boost::sort::spreadsort::detail::spreadsort_rec(RandomAccessIter first,RandomAccessIter last,std::vector<RandomAccessIter> & bin_cache,unsigned cache_offset,size_t * bin_sizes)
```

AST · строки 108–198

```
116 Объявляет — RandomAccessIter max, min;
117 Если (is_sorted_or_find_extremes(first, last, max, min))
118   Завершает вызов без значения
119 Объявляет — RandomAccessIter * target_bin;
120 Объявляет — unsigned log_divisor = get_log_divisor<int_log_mean_bin_size>( last - first, rough_log_2_size(Size_type((*max >> 0) - (*min >> 0))));
122 Объявляет — Div_type div_min = *min >> log_divisor;
123 Объявляет — Div_type div_max = *max >> log_divisor;
124 Объявляет — unsigned bin_count = unsigned(div_max - div_min) + 1;
125 Объявляет — unsigned cache_end;
126 Объявляет — RandomAccessIter * bins = size_bins(bin_sizes, bin_cache, cache_offset, cache_end, bin_count);
130 Цикл — for (RandomAccessIter current = first; current != last;)
131   Операция — bin_sizes[size_t((*(current++) >> log_divisor) - div_min)]++
133 Записывает в bins[0] значение first
134 Цикл — for (unsigned u = 0; u < bin_count - 1; u++)
135   Записывает в bins[u + 1] значение bins[u] + bin_sizes[u]
137 Объявляет — RandomAccessIter nextbinstart = first;
140 Цикл — for (unsigned u = 0; u < bin_count - 1; ++u)
141   Объявляет — RandomAccessIter * local_bin = bins + u;
142   Обновляет nextbinstart операцией += с bin_sizes[u]
144   Цикл — for (RandomAccessIter current = *local_bin; current < nextbinstart; ++current)
148     Цикл — for (target_bin = (bins + ((*current >> log_divisor) - div_min)); target_bin != local_bin; target_bin = bins + ((*current >> log_divisor) - div_min))
154       Объявляет — typename std::iterator_traits<RandomAccessIter>::value_type tmp;
155       Объявляет — RandomAccessIter b = (*target_bin)++;
156       Объявляет — RandomAccessIter * b_bin = bins + ((*b >> log_divisor) - div_min);
157       Если (b_bin != local_bin)
158         Объявляет — RandomAccessIter c = (*b_bin)++;
159         Записывает в tmp значение *c
160         Записывает в *c значение *b
162       Иначе
163         Записывает в tmp значение *b
164       Записывает в *b значение *current
165       Записывает в *current значение tmp
168   Записывает в *local_bin значение nextbinstart
170 Записывает в bins[bin_count - 1] значение last
173 Если (!log_divisor)
174   Завершает вызов без значения
176 Объявляет — size_t max_count = get_min_count<int_log_mean_bin_size, int_log_min_split_count, int_log_finishing_count>(log_divisor);
181 Объявляет — RandomAccessIter lastPos = first;
182 Цикл — for (unsigned u = cache_offset; u < cache_end; lastPos = bin_cache[u], ++u)
184   Объявляет — Size_type count = bin_cache[u] - lastPos;
186   Если (count < 2)
187     Переходит к следующей итерации — continue;
189   Если (count < max_count)
190     Вызывает boost::sort::pdqsort(lastPos, bin_cache[u])
191   Иначе
192     Вызывает spreadsort_rec<RandomAccessIter, Div_type, Size_type>(lastPos, bin_cache[u], bin_cache, cache_end, bin_sizes)
```

<a id="sym-1746569"></a>

## boost::sort::spreadsort::detail::inner_swap_loop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/detail/integer_sort.hpp, строка 202 · function

```
void boost::sort::spreadsort::detail::inner_swap_loop(RandomAccessIter * bins,const RandomAccessIter & next_bin_start,unsigned ii,Right_shift & rshift,const unsigned log_divisor,const Div_type div_min)
```

AST · строки 202–233

```
206 Объявляет — RandomAccessIter * local_bin = bins + ii;
207 Цикл — for (RandomAccessIter current = *local_bin; current < next_bin_start; ++current)
209   Цикл — for (RandomAccessIter * target_bin = (bins + (rshift(*current, log_divisor) - div_min)); target_bin != local_bin; target_bin = bins + (rshift(*current, log_divisor) - div_min))
213     Объявляет — typename std::iterator_traits<RandomAccessIter>::value_type tmp;
214     Объявляет — RandomAccessIter b = (*target_bin)++;
215     Объявляет — RandomAccessIter * b_bin = bins + (rshift(*b, log_divisor) - div_min);
219     Если (b_bin != local_bin)
220       Объявляет — RandomAccessIter c = (*b_bin)++;
221       Записывает в tmp значение *c
222       Записывает в *c значение *b
226     Иначе
227       Записывает в tmp значение *b
228     Записывает в *b значение *current
229     Записывает в *current значение tmp
232 Записывает в *local_bin значение next_bin_start
```

<a id="sym-1746570"></a>

## boost::sort::spreadsort::detail::swap_loop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/detail/integer_sort.hpp, строка 237 · function

```
void boost::sort::spreadsort::detail::swap_loop(RandomAccessIter * bins,RandomAccessIter & next_bin_start,unsigned ii,Right_shift & rshift,const size_t * bin_sizes,const unsigned log_divisor,const Div_type div_min)
```

AST · строки 237–245

```
242 Обновляет next_bin_start операцией += с bin_sizes[ii]
243 Вызывает inner_swap_loop<RandomAccessIter, Div_type, Right_shift>(bins, next_bin_start, ii, rshift, log_divisor, div_min)
```

<a id="sym-1746571"></a>

## boost::sort::spreadsort::detail::spreadsort_rec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/detail/integer_sort.hpp, строка 252 · function

```
void boost::sort::spreadsort::detail::spreadsort_rec(RandomAccessIter first,RandomAccessIter last,std::vector<RandomAccessIter> & bin_cache,unsigned cache_offset,size_t * bin_sizes,Right_shift rshift,Compare comp)
```

AST · строки 252–302

```
256 Объявляет — RandomAccessIter max, min;
257 Если (is_sorted_or_find_extremes(first, last, max, min, comp))
258   Завершает вызов без значения
259 Объявляет — unsigned log_divisor = get_log_divisor<log_mean_bin_size>(last - first, rough_log_2_size(Size_type(rshift(*max, 0) - rshift(*min, 0))));
261 Объявляет — Div_type div_min = rshift(*min, log_divisor);
262 Объявляет — Div_type div_max = rshift(*max, log_divisor);
263 Объявляет — unsigned bin_count = unsigned(div_max - div_min) + 1;
264 Объявляет — unsigned cache_end;
265 Объявляет — RandomAccessIter * bins = size_bins(bin_sizes, bin_cache, cache_offset, cache_end, bin_count);
269 Цикл — for (RandomAccessIter current = first; current != last;)
270   Операция — bin_sizes[unsigned(rshift(*(current++), log_divisor) - div_min)]++
271 Записывает в bins[0] значение first
272 Цикл — for (unsigned u = 0; u < bin_count - 1; u++)
273   Записывает в bins[u + 1] значение bins[u] + bin_sizes[u]
276 Объявляет — RandomAccessIter next_bin_start = first;
277 Цикл — for (unsigned u = 0; u < bin_count - 1; ++u)
278   Вызывает swap_loop<RandomAccessIter, Div_type, Right_shift>(bins, next_bin_start, u, rshift, bin_sizes, log_divisor, div_min)
280 Записывает в bins[bin_count - 1] значение last
283 Если (!log_divisor)
284   Завершает вызов без значения
287 Объявляет — size_t max_count = get_min_count<log_mean_bin_size, log_min_split_count, log_finishing_count>(log_divisor);
289 Объявляет — RandomAccessIter lastPos = first;
290 Цикл — for (unsigned u = cache_offset; u < cache_end; lastPos = bin_cache[u], ++u)
292   Объявляет — size_t count = bin_cache[u] - lastPos;
293   Если (count < 2)
294     Переходит к следующей итерации — continue;
295   Если (count < max_count)
296     Вызывает boost::sort::pdqsort(lastPos, bin_cache[u], comp)
297   Иначе
298     Вызывает spreadsort_rec<RandomAccessIter, Div_type, Right_shift, Compare, Size_type, log_mean_bin_size, log_min_split_count, log_finishing_count> (lastPos, bin_cache[u], bin_cache, cache_end, bin_sizes, rshift, comp)
```

<a id="sym-1746572"></a>

## boost::sort::spreadsort::detail::spreadsort_rec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/detail/integer_sort.hpp, строка 309 · function

```
void boost::sort::spreadsort::detail::spreadsort_rec(RandomAccessIter first,RandomAccessIter last,std::vector<RandomAccessIter> & bin_cache,unsigned cache_offset,size_t * bin_sizes,Right_shift rshift)
```

AST · строки 309–359

```
313 Объявляет — RandomAccessIter max, min;
314 Если (is_sorted_or_find_extremes(first, last, max, min))
315   Завершает вызов без значения
316 Объявляет — unsigned log_divisor = get_log_divisor<log_mean_bin_size>(last - first, rough_log_2_size(Size_type(rshift(*max, 0) - rshift(*min, 0))));
318 Объявляет — Div_type div_min = rshift(*min, log_divisor);
319 Объявляет — Div_type div_max = rshift(*max, log_divisor);
320 Объявляет — unsigned bin_count = unsigned(div_max - div_min) + 1;
321 Объявляет — unsigned cache_end;
322 Объявляет — RandomAccessIter * bins = size_bins(bin_sizes, bin_cache, cache_offset, cache_end, bin_count);
326 Цикл — for (RandomAccessIter current = first; current != last;)
327   Операция — bin_sizes[unsigned(rshift(*(current++), log_divisor) - div_min)]++
328 Записывает в bins[0] значение first
329 Цикл — for (unsigned u = 0; u < bin_count - 1; u++)
330   Записывает в bins[u + 1] значение bins[u] + bin_sizes[u]
333 Объявляет — RandomAccessIter nextbinstart = first;
334 Цикл — for (unsigned ii = 0; ii < bin_count - 1; ++ii)
335   Вызывает swap_loop<RandomAccessIter, Div_type, Right_shift>(bins, nextbinstart, ii, rshift, bin_sizes, log_divisor, div_min)
337 Записывает в bins[bin_count - 1] значение last
340 Если (!log_divisor)
341   Завершает вызов без значения
344 Объявляет — size_t max_count = get_min_count<log_mean_bin_size, log_min_split_count, log_finishing_count>(log_divisor);
346 Объявляет — RandomAccessIter lastPos = first;
347 Цикл — for (unsigned u = cache_offset; u < cache_end; lastPos = bin_cache[u], ++u)
349   Объявляет — size_t count = bin_cache[u] - lastPos;
350   Если (count < 2)
351     Переходит к следующей итерации — continue;
352   Если (count < max_count)
353     Вызывает boost::sort::pdqsort(lastPos, bin_cache[u])
354   Иначе
355     Вызывает spreadsort_rec<RandomAccessIter, Div_type, Right_shift, Size_type, log_mean_bin_size, log_min_split_count, log_finishing_count>(lastPos, bin_cache[u], bin_cache, cache_end, bin_sizes, rshift)
```

<a id="sym-1746573"></a>

## boost::sort::spreadsort::detail::integer_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/detail/integer_sort.hpp, строка 366 · function

```
boost::enable_if_c<sizeof (Div_type)<=sizeof (size_t),void>::type boost::sort::spreadsort::detail::integer_sort(RandomAccessIter first,RandomAccessIter last,Div_type)
```

AST · строки 366–372

```
368 Объявляет — size_t bin_sizes[1 << max_finishing_splits];
369 Объявляет — std::vector<RandomAccessIter> bin_cache;
370 Вызывает spreadsort_rec<RandomAccessIter, Div_type, size_t>(first, last, bin_cache, 0, bin_sizes)
```

<a id="sym-1746574"></a>

## boost::sort::spreadsort::detail::integer_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/detail/integer_sort.hpp, строка 379 · function

```
boost::enable_if_c<(sizeof (Div_type)> sizeof (size_t))&& sizeof (Div_type)<=sizeof (boost::uintmax_t),void>::type boost::sort::spreadsort::detail::integer_sort(RandomAccessIter first,RandomAccessIter last,Div_type)
```

AST · строки 379–385

```
381 Объявляет — size_t bin_sizes[1 << max_finishing_splits];
382 Объявляет — std::vector<RandomAccessIter> bin_cache;
383 Вызывает spreadsort_rec<RandomAccessIter, Div_type, boost::uintmax_t>(first, last, bin_cache, 0, bin_sizes)
```

<a id="sym-1746575"></a>

## boost::sort::spreadsort::detail::integer_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/detail/integer_sort.hpp, строка 391 · function

```
boost::sort::spreadsort::detail::integer_sort(RandomAccessIter first,RandomAccessIter last,Div_type)
```

Передаёт управление boost::sort::pdqsort с аргументами first, last. Сам вызов записан как отдельная инструкция.

AST · строки 391–394

```
393 Вызывает boost::sort::pdqsort(first, last)
```

<a id="sym-1746576"></a>

## boost::sort::spreadsort::detail::integer_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/detail/integer_sort.hpp, строка 403 · function

```
boost::enable_if_c<sizeof (Div_type)<=sizeof (size_t),void>::type boost::sort::spreadsort::detail::integer_sort(RandomAccessIter first,RandomAccessIter last,Div_type,Right_shift shift,Compare comp)
```

AST · строки 403–412

```
406 Объявляет — size_t bin_sizes[1 << max_finishing_splits];
407 Объявляет — std::vector<RandomAccessIter> bin_cache;
408 Вызывает spreadsort_rec<RandomAccessIter, Div_type, Right_shift, Compare, size_t, int_log_mean_bin_size, int_log_min_split_count, int_log_finishing_count> (first, last, bin_cache, 0, bin_sizes, shift, comp)
```

<a id="sym-1746577"></a>

## boost::sort::spreadsort::detail::integer_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/detail/integer_sort.hpp, строка 419 · function

```
boost::enable_if_c<(sizeof (Div_type)> sizeof (size_t))&& sizeof (Div_type)<=sizeof (boost::uintmax_t),void>::type boost::sort::spreadsort::detail::integer_sort(RandomAccessIter first,RandomAccessIter last,Div_type,Right_shift shift,Compare comp)
```

AST · строки 419–428

```
422 Объявляет — size_t bin_sizes[1 << max_finishing_splits];
423 Объявляет — std::vector<RandomAccessIter> bin_cache;
424 Вызывает spreadsort_rec<RandomAccessIter, Div_type, Right_shift, Compare, boost::uintmax_t, int_log_mean_bin_size, int_log_min_split_count, int_log_finishing_count> (first, last, bin_cache, 0, bin_sizes, shift, comp)
```

<a id="sym-1746578"></a>

## boost::sort::spreadsort::detail::integer_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/detail/integer_sort.hpp, строка 435 · function

```
boost::sort::spreadsort::detail::integer_sort(RandomAccessIter first,RandomAccessIter last,Div_type,Right_shift shift,Compare comp)
```

Передаёт управление boost::sort::pdqsort с аргументами first, last, comp. Сам вызов записан как отдельная инструкция.

AST · строки 435–439

```
438 Вызывает boost::sort::pdqsort(first, last, comp)
```

<a id="sym-1746579"></a>

## boost::sort::spreadsort::detail::integer_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/detail/integer_sort.hpp, строка 447 · function

```
boost::enable_if_c<sizeof (Div_type)<=sizeof (size_t),void>::type boost::sort::spreadsort::detail::integer_sort(RandomAccessIter first,RandomAccessIter last,Div_type,Right_shift shift)
```

AST · строки 447–456

```
450 Объявляет — size_t bin_sizes[1 << max_finishing_splits];
451 Объявляет — std::vector<RandomAccessIter> bin_cache;
452 Вызывает spreadsort_rec<RandomAccessIter, Div_type, Right_shift, size_t, int_log_mean_bin_size, int_log_min_split_count, int_log_finishing_count> (first, last, bin_cache, 0, bin_sizes, shift)
```

<a id="sym-1746580"></a>

## boost::sort::spreadsort::detail::integer_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/detail/integer_sort.hpp, строка 462 · function

```
boost::enable_if_c<(sizeof (Div_type)> sizeof (size_t))&& sizeof (Div_type)<=sizeof (boost::uintmax_t),void>::type boost::sort::spreadsort::detail::integer_sort(RandomAccessIter first,RandomAccessIter last,Div_type,Right_shift shift)
```

AST · строки 462–471

```
465 Объявляет — size_t bin_sizes[1 << max_finishing_splits];
466 Объявляет — std::vector<RandomAccessIter> bin_cache;
467 Вызывает spreadsort_rec<RandomAccessIter, Div_type, Right_shift, boost::uintmax_t, int_log_mean_bin_size, int_log_min_split_count, int_log_finishing_count> (first, last, bin_cache, 0, bin_sizes, shift)
```

<a id="sym-1746581"></a>

## boost::sort::spreadsort::detail::integer_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/detail/integer_sort.hpp, строка 477 · function

```
boost::sort::spreadsort::detail::integer_sort(RandomAccessIter first,RandomAccessIter last,Div_type,Right_shift shift)
```

Передаёт управление boost::sort::pdqsort с аргументами first, last. Сам вызов записан как отдельная инструкция.

AST · строки 477–481

```
480 Вызывает boost::sort::pdqsort(first, last)
```

<a id="sym-1746582"></a>

## boost::sort::spreadsort::detail::rough_log_2_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/detail/spreadsort_common.hpp, строка 35 · function

```
unsigned boost::sort::spreadsort::detail::rough_log_2_size(const T & input)
```

AST · строки 35–42

```
37 Объявляет — unsigned result = 0;
40 Цикл с условием — while ((result < (8*sizeof(T))) && (input >> result))
40   Операция — ++result
41 Возвращает result
```

<a id="sym-1746583"></a>

## boost::sort::spreadsort::detail::get_min_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/detail/spreadsort_common.hpp, строка 52 · function

```
size_t boost::sort::spreadsort::detail::get_min_count(unsigned log_range)
```

AST · строки 52–101

```
54 Объявляет — const size_t typed_one = 1;
55 Объявляет — const unsigned min_size = log_mean_bin_size + log_min_split_count;
57 Вызывает BOOST_STATIC_ASSERT(log_min_split_count <= max_splits && log_min_split_count > 0)
59 Вызывает BOOST_STATIC_ASSERT(max_splits > 1 && max_splits < (8 * sizeof(unsigned)))
61 Вызывает BOOST_STATIC_ASSERT(max_finishing_splits >= max_splits && max_finishing_splits < (8 * sizeof(unsigned)))
63 Вызывает BOOST_STATIC_ASSERT(log_mean_bin_size >= 0)
64 Вызывает BOOST_STATIC_ASSERT(log_finishing_count >= 0)
67 Если (log_finishing_count < min_size)
68   Если (log_range <= min_size && log_range <= max_splits)
70     Если (log_range <= log_finishing_count)
71       Возвращает typed_one << log_finishing_count
72     Возвращает typed_one << log_range
75 Объявляет — const unsigned base_iterations = max_splits - log_min_split_count;
77 Объявляет — const unsigned base_range = ((base_iterations + 1) * (max_splits + log_min_split_count))/2 + log_mean_bin_size;
82 Если (log_range < base_range)
83   Объявляет — unsigned result = log_min_split_count;
84   Цикл — for (unsigned offset = min_size; offset < log_range; offset += ++result)
85     Операция — ;
87   Если ((result + log_mean_bin_size) >= (8 * sizeof(size_t)))
88     Возвращает typed_one << ((8 * sizeof(size_t)) - 1)
89   Возвращает typed_one << (result + log_mean_bin_size)
92 Объявляет — unsigned remainder = log_range - base_range;
94 Объявляет — unsigned bit_length = ((((max_splits - 1) + remainder)/max_splits) + base_iterations + min_size);
97 Если (bit_length >= (8 * sizeof(size_t)))
98   Возвращает typed_one << ((8 * sizeof(size_t)) - 1)
100 Возвращает typed_one << bit_length
```

<a id="sym-1746584"></a>

## boost::sort::spreadsort::detail::size_bins

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/detail/spreadsort_common.hpp, строка 107 · function

```
RandomAccessIter * boost::sort::spreadsort::detail::size_bins(size_t * bin_sizes,std::vector<RandomAccessIter> & bin_cache,unsigned cache_offset,unsigned & cache_end,unsigned bin_count)
```

AST · строки 107–118

```
111 Цикл — for (size_t u = 0; u < bin_count; u++)
112   Записывает в bin_sizes[u] значение 0
114 Записывает в cache_end значение cache_offset + bin_count
115 Если (cache_end > bin_cache.size())
116   Вызывает bin_cache.resize(cache_end)
117 Возвращает &(bin_cache[cache_offset])
```

<a id="sym-1746585"></a>

## boost::sort::spreadsort::detail::update_offset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/detail/string_sort.hpp, строка 39 · function

```
void boost::sort::spreadsort::detail::update_offset(RandomAccessIter first,RandomAccessIter finish,size_t & char_offset)
```

AST · строки 39–74

```
42 Объявляет — const int char_size = sizeof(Unsigned_char_type);
43 Объявляет — size_t nextOffset = char_offset;
44 Объявляет — int step_size = max_step_size / char_size;
45 Цикл с условием — while (true)
46   Объявляет — RandomAccessIter curr = first;
47   Тело цикла — do
51     Если ((*curr).size() > char_offset)
52       Если ((*curr).size() <= (nextOffset + step_size))
53         Записывает в step_size значение (*curr).size() - nextOffset - 1
54         Если (step_size < 1)
55           Записывает в char_offset значение nextOffset
56           Завершает вызов без значения
59       Объявляет — const int step_byte_size = step_size * char_size;
60       Если (memcmp(curr->data() + nextOffset, first->data() + nextOffset, step_byte_size) != 0)
62         Если (step_size == 1)
63           Записывает в char_offset значение nextOffset
64           Завершает вызов без значения
66         Записывает в step_size значение (step_size > 4) ? 4 : 1
67         Переходит к следующей итерации — continue;
70     Операция — ++curr
47   Условие продолжения — (curr != finish)
72   Обновляет nextOffset операцией += с step_size
```

<a id="sym-1746586"></a>

## boost::sort::spreadsort::detail::update_offset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/detail/string_sort.hpp, строка 80 · function

```
void boost::sort::spreadsort::detail::update_offset(RandomAccessIter first,RandomAccessIter finish,size_t & char_offset,Get_char get_character,Get_length length)
```

AST · строки 80–97

```
83 Объявляет — size_t nextOffset = char_offset;
84 Цикл с условием — while (true)
85   Объявляет — RandomAccessIter curr = first;
86   Тело цикла — do
89     Если (length(*curr) > char_offset && (length(*curr) <= (nextOffset + 1) || get_character((*curr), nextOffset) != get_character((*first), nextOffset)))
91       Записывает в char_offset значение nextOffset
92       Завершает вызов без значения
86   Условие продолжения — (++curr != finish)
95   Операция — ++nextOffset
```

<a id="sym-1746587"></a>

## boost::sort::spreadsort::detail::offset_less_than::offset_less_than

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/detail/string_sort.hpp, строка 102 · function

```
boost::sort::spreadsort::detail::offset_less_than::offset_less_than(size_t char_offset)
```

AST · строки 102–102

```
102 Инициализирует — : fchar_offset(char_offset)
102 Пустое тело функции.
```

<a id="sym-1746588"></a>

## boost::sort::spreadsort::detail::offset_less_than::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/detail/string_sort.hpp, строка 103 · function

```
bool boost::sort::spreadsort::detail::offset_less_than::operator ()(const Data_type & x,const Data_type & y) const
```

AST · строки 103–115

```
105 Объявляет — size_t minSize = (std::min)(x.size(), y.size());
106 Цикл — for (size_t u = fchar_offset; u < minSize; ++u)
107   Вызывает BOOST_STATIC_ASSERT(sizeof(x[u]) == sizeof(Unsigned_char_type))
108   Если (static_cast<Unsigned_char_type>(x[u]) != static_cast<Unsigned_char_type>(y[u]))
110     Возвращает static_cast<Unsigned_char_type>(x[u]) < static_cast<Unsigned_char_type>(y[u])
114 Возвращает x.size() < y.size()
```

<a id="sym-1746589"></a>

## boost::sort::spreadsort::detail::offset_greater_than::offset_greater_than

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/detail/string_sort.hpp, строка 122 · function

```
boost::sort::spreadsort::detail::offset_greater_than::offset_greater_than(size_t char_offset)
```

AST · строки 122–122

```
122 Инициализирует — : fchar_offset(char_offset)
122 Пустое тело функции.
```

<a id="sym-1746590"></a>

## boost::sort::spreadsort::detail::offset_greater_than::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/detail/string_sort.hpp, строка 123 · function

```
bool boost::sort::spreadsort::detail::offset_greater_than::operator ()(const Data_type & x,const Data_type & y) const
```

AST · строки 123–135

```
125 Объявляет — size_t minSize = (std::min)(x.size(), y.size());
126 Цикл — for (size_t u = fchar_offset; u < minSize; ++u)
127   Вызывает BOOST_STATIC_ASSERT(sizeof(x[u]) == sizeof(Unsigned_char_type))
128   Если (static_cast<Unsigned_char_type>(x[u]) != static_cast<Unsigned_char_type>(y[u]))
130     Возвращает static_cast<Unsigned_char_type>(x[u]) > static_cast<Unsigned_char_type>(y[u])
134 Возвращает x.size() > y.size()
```

<a id="sym-1746591"></a>

## boost::sort::spreadsort::detail::offset_char_less_than::offset_char_less_than

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/detail/string_sort.hpp, строка 142 · function

```
boost::sort::spreadsort::detail::offset_char_less_than::offset_char_less_than(size_t char_offset)
```

AST · строки 142–142

```
142 Инициализирует — : fchar_offset(char_offset)
142 Пустое тело функции.
```

<a id="sym-1746592"></a>

## boost::sort::spreadsort::detail::offset_char_less_than::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/detail/string_sort.hpp, строка 143 · function

```
bool boost::sort::spreadsort::detail::offset_char_less_than::operator ()(const Data_type & x,const Data_type & y) const
```

AST · строки 143–152

```
145 Объявляет — size_t minSize = (std::min)(length(x), length(y));
146 Цикл — for (size_t u = fchar_offset; u < minSize; ++u)
147   Если (get_character(x, u) != get_character(y, u))
148     Возвращает get_character(x, u) < get_character(y, u)
151 Возвращает length(x) < length(y)
```

<a id="sym-1746593"></a>

## boost::sort::spreadsort::detail::string_sort_rec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/detail/string_sort.hpp, строка 161 · function

```
void boost::sort::spreadsort::detail::string_sort_rec(RandomAccessIter first,RandomAccessIter last,size_t char_offset,std::vector<RandomAccessIter> & bin_cache,unsigned cache_offset,size_t * bin_sizes)
```

AST · строки 161–261

```
166 Операция — typedef typename std::iterator_traits<RandomAccessIter>::value_type Data_type;
171 Цикл с условием — while ((*first).size() <= char_offset)
172   Если (++first == last)
173     Завершает вызов без значения
175 Объявляет — RandomAccessIter finish = last - 1;
177 Цикл — for (;(*finish).size() <= char_offset; --finish)
177   Операция — ;
178 Операция — ++finish
181 Вызывает update_offset<RandomAccessIter, Unsigned_char_type>(first, finish, char_offset)
184 Объявляет — const unsigned bin_count = (1 << (sizeof(Unsigned_char_type)*8));
186 Объявляет — const unsigned max_size = bin_count;
187 Объявляет — const unsigned membin_count = bin_count + 1;
188 Объявляет — unsigned cache_end;
189 Объявляет — RandomAccessIter * bins = size_bins(bin_sizes, bin_cache, cache_offset, cache_end, membin_count) + 1;
193 Цикл — for (RandomAccessIter current = first; current != last; ++current)
194   Если ((*current).size() <= char_offset)
195     Операция — bin_sizes[0]++
197   Иначе
198     Операция — bin_sizes[static_cast<Unsigned_char_type>((*current)[char_offset]) + 1]++
202 Записывает в bin_cache[cache_offset] значение first
203 Цикл — for (unsigned u = 0; u < membin_count - 1; u++)
204   Записывает в bin_cache[cache_offset + u + 1] значение bin_cache[cache_offset + u] + bin_sizes[u]
208 Объявляет — RandomAccessIter next_bin_start = first;
210 Объявляет — RandomAccessIter * local_bin = &(bin_cache[cache_offset]);
211 Обновляет next_bin_start операцией += с bin_sizes[0]
212 Объявляет — RandomAccessIter * target_bin;
214 Цикл — for (RandomAccessIter current = *local_bin; current < next_bin_start; ++current)
217   Цикл с условием — while ((*current).size() > char_offset)
218     Записывает в target_bin значение bins + static_cast<Unsigned_char_type>((*current)[char_offset])
220     Вызывает iter_swap(current, (*target_bin)++)
223 Записывает в *local_bin значение next_bin_start
226 Объявляет — unsigned last_bin = bin_count - 1;
227 Цикл — for (; last_bin && !bin_sizes[last_bin + 1]; --last_bin)
227   Операция — ;
229 Цикл — for (unsigned u = 0; u < last_bin; ++u)
230   Записывает в local_bin значение bins + u
231   Обновляет next_bin_start операцией += с bin_sizes[u + 1]
233   Цикл — for (RandomAccessIter current = *local_bin; current < next_bin_start; ++current)
236     Цикл — for (target_bin = bins + static_cast<Unsigned_char_type> ((*current)[char_offset]); target_bin != local_bin; target_bin = bins + static_cast<Unsigned_char_type> ((*current)[char_offset]))
239       Вызывает iter_swap(current, (*target_bin)++)
241   Записывает в *local_bin значение next_bin_start
243 Записывает в bins[last_bin] значение last
245 Объявляет — RandomAccessIter lastPos = bin_cache[cache_offset];
247 Цикл — for (unsigned u = cache_offset + 1; u < cache_offset + last_bin + 2; lastPos = bin_cache[u], ++u)
249   Объявляет — size_t count = bin_cache[u] - lastPos;
251   Если (count < 2)
252     Переходит к следующей итерации — continue;
254   Если (count < max_size)
255     Вызывает boost::sort::pdqsort(lastPos, bin_cache[u], offset_less_than<Data_type, Unsigned_char_type>(char_offset + 1))
257   Иначе
258     Вызывает string_sort_rec<RandomAccessIter, Unsigned_char_type>(lastPos, bin_cache[u], char_offset + 1, bin_cache, cache_end, bin_sizes)
```

<a id="sym-1746594"></a>

## boost::sort::spreadsort::detail::reverse_string_sort_rec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/detail/string_sort.hpp, строка 266 · function

```
void boost::sort::spreadsort::detail::reverse_string_sort_rec(RandomAccessIter first,RandomAccessIter last,size_t char_offset,std::vector<RandomAccessIter> & bin_cache,unsigned cache_offset,size_t * bin_sizes)
```

AST · строки 266–372

```
272 Операция — typedef typename std::iterator_traits<RandomAccessIter>::value_type Data_type;
276 Объявляет — RandomAccessIter curr = first;
278 Цикл с условием — while ((*curr).size() <= char_offset)
279   Если (++curr == last)
280     Завершает вызов без значения
283 Цикл с условием — while ((*(--last)).size() <= char_offset)
283   Операция — ;
284 Операция — ++last
287 Вызывает update_offset<RandomAccessIter, Unsigned_char_type>(curr, last, char_offset)
289 Объявляет — RandomAccessIter * target_bin;
291 Объявляет — const unsigned bin_count = (1 << (sizeof(Unsigned_char_type)*8));
293 Объявляет — const unsigned max_size = bin_count;
294 Объявляет — const unsigned membin_count = bin_count + 1;
295 Объявляет — const unsigned max_bin = bin_count - 1;
296 Объявляет — unsigned cache_end;
297 Объявляет — RandomAccessIter * bins = size_bins(bin_sizes, bin_cache, cache_offset, cache_end, membin_count);
299 Объявляет — RandomAccessIter * end_bin = &(bin_cache[cache_offset + max_bin]);
302 Цикл — for (RandomAccessIter current = first; current != last; ++current)
303   Если ((*current).size() <= char_offset)
304     Операция — bin_sizes[bin_count]++
306   Иначе
307     Операция — bin_sizes[max_bin - static_cast<Unsigned_char_type> ((*current)[char_offset])]++
311 Записывает в bin_cache[cache_offset] значение first
312 Цикл — for (unsigned u = 0; u < membin_count - 1; u++)
313   Записывает в bin_cache[cache_offset + u + 1] значение bin_cache[cache_offset + u] + bin_sizes[u]
317 Объявляет — RandomAccessIter next_bin_start = last;
319 Объявляет — RandomAccessIter * local_bin = &(bin_cache[cache_offset + bin_count]);
320 Объявляет — RandomAccessIter lastFull = *local_bin;
322 Цикл — for (RandomAccessIter current = *local_bin; current < next_bin_start; ++current)
325   Цикл с условием — while ((*current).size() > char_offset)
326     Записывает в target_bin значение end_bin - static_cast<Unsigned_char_type>((*current)[char_offset])
328     Вызывает iter_swap(current, (*target_bin)++)
331 Записывает в *local_bin значение next_bin_start
332 Записывает в next_bin_start значение first
335 Объявляет — unsigned last_bin = max_bin;
336 Цикл — for (; last_bin && !bin_sizes[last_bin]; --last_bin)
336   Операция — ;
338 Цикл — for (unsigned u = 0; u < last_bin; ++u)
339   Записывает в local_bin значение bins + u
340   Обновляет next_bin_start операцией += с bin_sizes[u]
342   Цикл — for (RandomAccessIter current = *local_bin; current < next_bin_start; ++current)
345     Цикл — for (target_bin = end_bin - static_cast<Unsigned_char_type>((*current)[char_offset]); target_bin != local_bin; target_bin = end_bin - static_cast<Unsigned_char_type>((*current)[char_offset]))
350       Вызывает iter_swap(current, (*target_bin)++)
352   Записывает в *local_bin значение next_bin_start
354 Записывает в bins[last_bin] значение lastFull
356 Объявляет — RandomAccessIter lastPos = first;
358 Цикл — for (unsigned u = cache_offset; u <= cache_offset + last_bin; lastPos = bin_cache[u], ++u)
360   Объявляет — size_t count = bin_cache[u] - lastPos;
362   Если (count < 2)
363     Переходит к следующей итерации — continue;
365   Если (count < max_size)
366     Вызывает boost::sort::pdqsort(lastPos, bin_cache[u], offset_greater_than<Data_type, Unsigned_char_type>(char_offset + 1))
368   Иначе
369     Вызывает reverse_string_sort_rec<RandomAccessIter, Unsigned_char_type> (lastPos, bin_cache[u], char_offset + 1, bin_cache, cache_end, bin_sizes)
```

<a id="sym-1746595"></a>

## boost::sort::spreadsort::detail::string_sort_rec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/detail/string_sort.hpp, строка 378 · function

```
void boost::sort::spreadsort::detail::string_sort_rec(RandomAccessIter first,RandomAccessIter last,size_t char_offset,std::vector<RandomAccessIter> & bin_cache,unsigned cache_offset,size_t * bin_sizes,Get_char get_character,Get_length length)
```

AST · строки 378–475

```
383 Операция — typedef typename std::iterator_traits<RandomAccessIter>::value_type Data_type;
388 Цикл с условием — while (length(*first) <= char_offset)
389   Если (++first == last)
390     Завершает вызов без значения
392 Объявляет — RandomAccessIter finish = last - 1;
394 Цикл — for (;length(*finish) <= char_offset; --finish)
394   Операция — ;
395 Операция — ++finish
396 Вызывает update_offset(first, finish, char_offset, get_character, length)
398 Объявляет — const unsigned bin_count = (1 << (sizeof(Unsigned_char_type)*8));
400 Объявляет — const unsigned max_size = bin_count;
401 Объявляет — const unsigned membin_count = bin_count + 1;
402 Объявляет — unsigned cache_end;
403 Объявляет — RandomAccessIter * bins = size_bins(bin_sizes, bin_cache, cache_offset, cache_end, membin_count) + 1;
407 Цикл — for (RandomAccessIter current = first; current != last; ++current)
408   Если (length(*current) <= char_offset)
409     Операция — bin_sizes[0]++
411   Иначе
412     Операция — bin_sizes[get_character((*current), char_offset) + 1]++
415 Записывает в bin_cache[cache_offset] значение first
416 Цикл — for (unsigned u = 0; u < membin_count - 1; u++)
417   Записывает в bin_cache[cache_offset + u + 1] значение bin_cache[cache_offset + u] + bin_sizes[u]
421 Объявляет — RandomAccessIter next_bin_start = first;
423 Объявляет — RandomAccessIter * local_bin = &(bin_cache[cache_offset]);
424 Обновляет next_bin_start операцией += с bin_sizes[0]
425 Объявляет — RandomAccessIter * target_bin;
427 Цикл — for (RandomAccessIter current = *local_bin; current < next_bin_start; ++current)
430   Цикл с условием — while (length(*current) > char_offset)
431     Записывает в target_bin значение bins + get_character((*current), char_offset)
432     Вызывает iter_swap(current, (*target_bin)++)
435 Записывает в *local_bin значение next_bin_start
438 Объявляет — unsigned last_bin = bin_count - 1;
439 Цикл — for (; last_bin && !bin_sizes[last_bin + 1]; --last_bin)
439   Операция — ;
441 Цикл — for (unsigned ii = 0; ii < last_bin; ++ii)
442   Записывает в local_bin значение bins + ii
443   Обновляет next_bin_start операцией += с bin_sizes[ii + 1]
445   Цикл — for (RandomAccessIter current = *local_bin; current < next_bin_start; ++current)
448     Цикл — for (target_bin = bins + get_character((*current), char_offset); target_bin != local_bin; target_bin = bins + get_character((*current), char_offset))
451       Вызывает iter_swap(current, (*target_bin)++)
453   Записывает в *local_bin значение next_bin_start
455 Записывает в bins[last_bin] значение last
458 Объявляет — RandomAccessIter lastPos = bin_cache[cache_offset];
460 Цикл — for (unsigned u = cache_offset + 1; u < cache_offset + last_bin + 2; lastPos = bin_cache[u], ++u)
462   Объявляет — size_t count = bin_cache[u] - lastPos;
464   Если (count < 2)
465     Переходит к следующей итерации — continue;
467   Если (count < max_size)
468     Вызывает boost::sort::pdqsort(lastPos, bin_cache[u], offset_char_less_than<Data_type, Get_char, Get_length>(char_offset + 1))
470   Иначе
471     Вызывает string_sort_rec<RandomAccessIter, Unsigned_char_type, Get_char, Get_length>(lastPos, bin_cache[u], char_offset + 1, bin_cache, cache_end, bin_sizes, get_character, length)
```

<a id="sym-1746596"></a>

## boost::sort::spreadsort::detail::string_sort_rec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/detail/string_sort.hpp, строка 481 · function

```
void boost::sort::spreadsort::detail::string_sort_rec(RandomAccessIter first,RandomAccessIter last,size_t char_offset,std::vector<RandomAccessIter> & bin_cache,unsigned cache_offset,size_t * bin_sizes,Get_char get_character,Get_length length,Compare comp)
```

AST · строки 481–576

```
489 Цикл с условием — while (length(*first) <= char_offset)
490   Если (++first == last)
491     Завершает вызов без значения
493 Объявляет — RandomAccessIter finish = last - 1;
495 Цикл — for (;length(*finish) <= char_offset; --finish)
495   Операция — ;
496 Операция — ++finish
497 Вызывает update_offset(first, finish, char_offset, get_character, length)
499 Объявляет — const unsigned bin_count = (1 << (sizeof(Unsigned_char_type)*8));
501 Объявляет — const unsigned max_size = bin_count;
502 Объявляет — const unsigned membin_count = bin_count + 1;
503 Объявляет — unsigned cache_end;
504 Объявляет — RandomAccessIter * bins = size_bins(bin_sizes, bin_cache, cache_offset, cache_end, membin_count) + 1;
508 Цикл — for (RandomAccessIter current = first; current != last; ++current)
509   Если (length(*current) <= char_offset)
510     Операция — bin_sizes[0]++
512   Иначе
513     Операция — bin_sizes[get_character((*current), char_offset) + 1]++
516 Записывает в bin_cache[cache_offset] значение first
517 Цикл — for (unsigned u = 0; u < membin_count - 1; u++)
518   Записывает в bin_cache[cache_offset + u + 1] значение bin_cache[cache_offset + u] + bin_sizes[u]
522 Объявляет — RandomAccessIter next_bin_start = first;
524 Объявляет — RandomAccessIter * local_bin = &(bin_cache[cache_offset]);
525 Обновляет next_bin_start операцией += с bin_sizes[0]
526 Объявляет — RandomAccessIter * target_bin;
528 Цикл — for (RandomAccessIter current = *local_bin; current < next_bin_start; ++current)
531   Цикл с условием — while (length(*current) > char_offset)
532     Записывает в target_bin значение bins + get_character((*current), char_offset)
533     Вызывает iter_swap(current, (*target_bin)++)
536 Записывает в *local_bin значение next_bin_start
539 Объявляет — unsigned last_bin = bin_count - 1;
540 Цикл — for (; last_bin && !bin_sizes[last_bin + 1]; --last_bin)
540   Операция — ;
542 Цикл — for (unsigned u = 0; u < last_bin; ++u)
543   Записывает в local_bin значение bins + u
544   Обновляет next_bin_start операцией += с bin_sizes[u + 1]
546   Цикл — for (RandomAccessIter current = *local_bin; current < next_bin_start; ++current)
549     Цикл — for (target_bin = bins + get_character((*current), char_offset); target_bin != local_bin; target_bin = bins + get_character((*current), char_offset))
552       Вызывает iter_swap(current, (*target_bin)++)
554   Записывает в *local_bin значение next_bin_start
556 Записывает в bins[last_bin] значение last
559 Объявляет — RandomAccessIter lastPos = bin_cache[cache_offset];
561 Цикл — for (unsigned u = cache_offset + 1; u < cache_offset + last_bin + 2; lastPos = bin_cache[u], ++u)
563   Объявляет — size_t count = bin_cache[u] - lastPos;
565   Если (count < 2)
566     Переходит к следующей итерации — continue;
568   Если (count < max_size)
569     Вызывает boost::sort::pdqsort(lastPos, bin_cache[u], comp)
570   Иначе
571     Вызывает string_sort_rec<RandomAccessIter, Unsigned_char_type, Get_char, Get_length, Compare> (lastPos, bin_cache[u], char_offset + 1, bin_cache, cache_end, bin_sizes, get_character, length, comp)
```

<a id="sym-1746597"></a>

## boost::sort::spreadsort::detail::reverse_string_sort_rec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/detail/string_sort.hpp, строка 582 · function

```
void boost::sort::spreadsort::detail::reverse_string_sort_rec(RandomAccessIter first,RandomAccessIter last,size_t char_offset,std::vector<RandomAccessIter> & bin_cache,unsigned cache_offset,size_t * bin_sizes,Get_char get_character,Get_length length,Compare comp)
```

AST · строки 582–681

```
589 Объявляет — RandomAccessIter curr = first;
591 Цикл с условием — while (length(*curr) <= char_offset)
592   Если (++curr == last)
593     Завершает вызов без значения
596 Цикл с условием — while (length(*(--last)) <= char_offset)
596   Операция — ;
597 Операция — ++last
600 Вызывает update_offset(curr, last, char_offset, get_character, length)
602 Объявляет — const unsigned bin_count = (1 << (sizeof(Unsigned_char_type)*8));
604 Объявляет — const unsigned max_size = bin_count;
605 Объявляет — const unsigned membin_count = bin_count + 1;
606 Объявляет — const unsigned max_bin = bin_count - 1;
607 Объявляет — unsigned cache_end;
608 Объявляет — RandomAccessIter * bins = size_bins(bin_sizes, bin_cache, cache_offset, cache_end, membin_count);
610 Объявляет — RandomAccessIter *end_bin = &(bin_cache[cache_offset + max_bin]);
613 Цикл — for (RandomAccessIter current = first; current != last; ++current)
614   Если (length(*current) <= char_offset)
615     Операция — bin_sizes[bin_count]++
617   Иначе
618     Операция — bin_sizes[max_bin - get_character((*current), char_offset)]++
621 Записывает в bin_cache[cache_offset] значение first
622 Цикл — for (unsigned u = 0; u < membin_count - 1; u++)
623   Записывает в bin_cache[cache_offset + u + 1] значение bin_cache[cache_offset + u] + bin_sizes[u]
627 Объявляет — RandomAccessIter next_bin_start = last;
629 Объявляет — RandomAccessIter * local_bin = &(bin_cache[cache_offset + bin_count]);
630 Объявляет — RandomAccessIter lastFull = *local_bin;
631 Объявляет — RandomAccessIter * target_bin;
633 Цикл — for (RandomAccessIter current = *local_bin; current < next_bin_start; ++current)
636   Цикл с условием — while (length(*current) > char_offset)
637     Записывает в target_bin значение end_bin - get_character((*current), char_offset)
638     Вызывает iter_swap(current, (*target_bin)++)
641 Записывает в *local_bin значение next_bin_start
642 Записывает в next_bin_start значение first
645 Объявляет — unsigned last_bin = max_bin;
646 Цикл — for (; last_bin && !bin_sizes[last_bin]; --last_bin)
646   Операция — ;
648 Цикл — for (unsigned u = 0; u < last_bin; ++u)
649   Записывает в local_bin значение bins + u
650   Обновляет next_bin_start операцией += с bin_sizes[u]
652   Цикл — for (RandomAccessIter current = *local_bin; current < next_bin_start; ++current)
655     Цикл — for (target_bin = end_bin - get_character((*current), char_offset); target_bin != local_bin; target_bin = end_bin - get_character((*current), char_offset))
658       Вызывает iter_swap(current, (*target_bin)++)
660   Записывает в *local_bin значение next_bin_start
662 Записывает в bins[last_bin] значение lastFull
664 Объявляет — RandomAccessIter lastPos = first;
666 Цикл — for (unsigned u = cache_offset; u <= cache_offset + last_bin; lastPos = bin_cache[u], ++u)
668   Объявляет — size_t count = bin_cache[u] - lastPos;
670   Если (count < 2)
671     Переходит к следующей итерации — continue;
673   Если (count < max_size)
674     Вызывает boost::sort::pdqsort(lastPos, bin_cache[u], comp)
675   Иначе
676     Вызывает reverse_string_sort_rec<RandomAccessIter, Unsigned_char_type, Get_char, Get_length, Compare> (lastPos, bin_cache[u], char_offset + 1, bin_cache, cache_end, bin_sizes, get_character, length, comp)
```

<a id="sym-1746598"></a>

## boost::sort::spreadsort::detail::string_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/detail/string_sort.hpp, строка 687 · function

```
boost::enable_if_c<sizeof (Unsigned_char_type)<=2,void>::type boost::sort::spreadsort::detail::string_sort(RandomAccessIter first,RandomAccessIter last,Unsigned_char_type)
```

AST · строки 687–694

```
690 Объявляет — size_t bin_sizes[(1 << (8 * sizeof(Unsigned_char_type))) + 1];
691 Объявляет — std::vector<RandomAccessIter> bin_cache;
692 Вызывает string_sort_rec<RandomAccessIter, Unsigned_char_type> (first, last, 0, bin_cache, 0, bin_sizes)
```

<a id="sym-1746599"></a>

## boost::sort::spreadsort::detail::string_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/detail/string_sort.hpp, строка 699 · function

```
boost::disable_if_c<sizeof (Unsigned_char_type)<=2,void>::type boost::sort::spreadsort::detail::string_sort(RandomAccessIter first,RandomAccessIter last,Unsigned_char_type)
```

Передаёт управление boost::sort::pdqsort с аргументами first, last. Сам вызов записан как отдельная инструкция.

AST · строки 699–704

```
703 Вызывает boost::sort::pdqsort(first, last)
```

<a id="sym-1746600"></a>

## boost::sort::spreadsort::detail::reverse_string_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/detail/string_sort.hpp, строка 710 · function

```
boost::enable_if_c<sizeof (Unsigned_char_type)<=2,void>::type boost::sort::spreadsort::detail::reverse_string_sort(RandomAccessIter first,RandomAccessIter last,Unsigned_char_type)
```

AST · строки 710–717

```
713 Объявляет — size_t bin_sizes[(1 << (8 * sizeof(Unsigned_char_type))) + 1];
714 Объявляет — std::vector<RandomAccessIter> bin_cache;
715 Вызывает reverse_string_sort_rec<RandomAccessIter, Unsigned_char_type> (first, last, 0, bin_cache, 0, bin_sizes)
```

<a id="sym-1746601"></a>

## boost::sort::spreadsort::detail::reverse_string_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/detail/string_sort.hpp, строка 722 · function

```
boost::disable_if_c<sizeof (Unsigned_char_type)<=2,void>::type boost::sort::spreadsort::detail::reverse_string_sort(RandomAccessIter first,RandomAccessIter last,Unsigned_char_type)
```

AST · строки 722–729

```
725 Операция — typedef typename std::iterator_traits<RandomAccessIter>::value_type Data_type;
728 Вызывает boost::sort::pdqsort(first, last, std::greater<Data_type>())
```

<a id="sym-1746602"></a>

## boost::sort::spreadsort::detail::string_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/detail/string_sort.hpp, строка 736 · function

```
boost::enable_if_c<sizeof (Unsigned_char_type)<=2,void>::type boost::sort::spreadsort::detail::string_sort(RandomAccessIter first,RandomAccessIter last,Get_char get_character,Get_length length,Unsigned_char_type)
```

AST · строки 736–743

```
739 Объявляет — size_t bin_sizes[(1 << (8 * sizeof(Unsigned_char_type))) + 1];
740 Объявляет — std::vector<RandomAccessIter> bin_cache;
741 Вызывает string_sort_rec<RandomAccessIter, Unsigned_char_type, Get_char, Get_length>(first, last, 0, bin_cache, 0, bin_sizes, get_character, length)
```

<a id="sym-1746603"></a>

## boost::sort::spreadsort::detail::string_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/detail/string_sort.hpp, строка 749 · function

```
boost::disable_if_c<sizeof (Unsigned_char_type)<=2,void>::type boost::sort::spreadsort::detail::string_sort(RandomAccessIter first,RandomAccessIter last,Get_char get_character,Get_length length,Unsigned_char_type)
```

Передаёт управление boost::sort::pdqsort с аргументами first, last. Сам вызов записан как отдельная инструкция.

AST · строки 749–754

```
753 Вызывает boost::sort::pdqsort(first, last)
```

<a id="sym-1746604"></a>

## boost::sort::spreadsort::detail::string_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/detail/string_sort.hpp, строка 761 · function

```
boost::enable_if_c<sizeof (Unsigned_char_type)<=2,void>::type boost::sort::spreadsort::detail::string_sort(RandomAccessIter first,RandomAccessIter last,Get_char get_character,Get_length length,Compare comp,Unsigned_char_type)
```

AST · строки 761–769

```
764 Объявляет — size_t bin_sizes[(1 << (8 * sizeof(Unsigned_char_type))) + 1];
765 Объявляет — std::vector<RandomAccessIter> bin_cache;
766 Вызывает string_sort_rec<RandomAccessIter, Unsigned_char_type, Get_char , Get_length, Compare> (first, last, 0, bin_cache, 0, bin_sizes, get_character, length, comp)
```

<a id="sym-1746605"></a>

## boost::sort::spreadsort::detail::string_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/detail/string_sort.hpp, строка 776 · function

```
boost::enable_if_c<(sizeof (Unsigned_char_type)>2),void>::type boost::sort::spreadsort::detail::string_sort(RandomAccessIter first,RandomAccessIter last,Get_char get_character,Get_length length,Compare comp,Unsigned_char_type)
```

Передаёт управление boost::sort::pdqsort с аргументами first, last, comp. Сам вызов записан как отдельная инструкция.

AST · строки 776–781

```
780 Вызывает boost::sort::pdqsort(first, last, comp)
```

<a id="sym-1746606"></a>

## boost::sort::spreadsort::detail::reverse_string_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/detail/string_sort.hpp, строка 788 · function

```
boost::enable_if_c<sizeof (Unsigned_char_type)<=2,void>::type boost::sort::spreadsort::detail::reverse_string_sort(RandomAccessIter first,RandomAccessIter last,Get_char get_character,Get_length length,Compare comp,Unsigned_char_type)
```

AST · строки 788–796

```
791 Объявляет — size_t bin_sizes[(1 << (8 * sizeof(Unsigned_char_type))) + 1];
792 Объявляет — std::vector<RandomAccessIter> bin_cache;
793 Вызывает reverse_string_sort_rec<RandomAccessIter, Unsigned_char_type, Get_char, Get_length, Compare> (first, last, 0, bin_cache, 0, bin_sizes, get_character, length, comp)
```

<a id="sym-1746607"></a>

## boost::sort::spreadsort::detail::reverse_string_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/detail/string_sort.hpp, строка 802 · function

```
boost::disable_if_c<sizeof (Unsigned_char_type)<=2,void>::type boost::sort::spreadsort::detail::reverse_string_sort(RandomAccessIter first,RandomAccessIter last,Get_char get_character,Get_length length,Compare comp,Unsigned_char_type)
```

Передаёт управление boost::sort::pdqsort с аргументами first, last, comp. Сам вызов записан как отдельная инструкция.

AST · строки 802–807

```
806 Вызывает boost::sort::pdqsort(first, last, comp)
```

<a id="sym-1746608"></a>

## boost::sort::spreadsort::float_mem_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/float_sort.hpp, строка 50 · function

```
Cast_type boost::sort::spreadsort::float_mem_cast(const Data_type & data)
```

AST · строки 50–59

```
53 Вызывает BOOST_STATIC_ASSERT(sizeof(Cast_type) == sizeof(Data_type))
54 Вызывает BOOST_STATIC_ASSERT(std::numeric_limits<Data_type>::is_iec559)
55 Вызывает BOOST_STATIC_ASSERT(std::numeric_limits<Cast_type>::is_integer)
56 Объявляет — Cast_type result;
57 Вызывает std::memcpy(&result, &data, sizeof(Cast_type))
58 Возвращает result
```

<a id="sym-1746609"></a>

## boost::sort::spreadsort::float_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/float_sort.hpp, строка 87 · function

```
void boost::sort::spreadsort::float_sort(RandomAccessIter first,RandomAccessIter last)
```

AST · строки 87–93

```
89 Если (last - first < detail::min_sort_size)
90   Вызывает boost::sort::pdqsort(first, last)
91 Иначе
92   Вызывает detail::float_sort(first, last)
```

<a id="sym-1746610"></a>

## boost::sort::spreadsort::float_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/float_sort.hpp, строка 102 · function

```
void boost::sort::spreadsort::float_sort(Range & range)
```

AST · строки 102–105

```
104 Вызывает float_sort(boost::begin(range), boost::end(range))
```

<a id="sym-1746611"></a>

## boost::sort::spreadsort::float_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/float_sort.hpp, строка 116 · function

```
void boost::sort::spreadsort::float_sort(RandomAccessIter first,RandomAccessIter last,Right_shift rshift)
```

AST · строки 116–123

```
119 Если (last - first < detail::min_sort_size)
120   Вызывает boost::sort::pdqsort(first, last)
121 Иначе
122   Вызывает detail::float_sort(first, last, rshift(*first, 0), rshift)
```

<a id="sym-1746612"></a>

## boost::sort::spreadsort::float_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/float_sort.hpp, строка 133 · function

```
void boost::sort::spreadsort::float_sort(Range & range,Right_shift rshift)
```

AST · строки 133–136

```
135 Вызывает float_sort(boost::begin(range), boost::end(range), rshift)
```

<a id="sym-1746613"></a>

## boost::sort::spreadsort::float_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/float_sort.hpp, строка 149 · function

```
void boost::sort::spreadsort::float_sort(RandomAccessIter first,RandomAccessIter last,Right_shift rshift,Compare comp)
```

AST · строки 149–156

```
152 Если (last - first < detail::min_sort_size)
153   Вызывает boost::sort::pdqsort(first, last, comp)
154 Иначе
155   Вызывает detail::float_sort(first, last, rshift(*first, 0), rshift, comp)
```

<a id="sym-1746614"></a>

## boost::sort::spreadsort::float_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/float_sort.hpp, строка 168 · function

```
void boost::sort::spreadsort::float_sort(Range & range,Right_shift rshift,Compare comp)
```

AST · строки 168–171

```
170 Вызывает float_sort(boost::begin(range), boost::end(range), rshift, comp)
```

<a id="sym-1746615"></a>

## boost::sort::spreadsort::integer_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/integer_sort.hpp, строка 76 · function

```
void boost::sort::spreadsort::integer_sort(RandomAccessIter first,RandomAccessIter last)
```

AST · строки 76–83

```
79 Если (last - first < detail::min_sort_size)
80   Вызывает boost::sort::pdqsort(first, last)
81 Иначе
82   Вызывает detail::integer_sort(first, last, *first >> 0)
```

<a id="sym-1746616"></a>

## boost::sort::spreadsort::integer_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/integer_sort.hpp, строка 120 · function

```
void boost::sort::spreadsort::integer_sort(Range & range)
```

AST · строки 120–123

```
122 Вызывает integer_sort(boost::begin(range), boost::end(range))
```

<a id="sym-1746617"></a>

## boost::sort::spreadsort::integer_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/integer_sort.hpp, строка 166 · function

```
void boost::sort::spreadsort::integer_sort(RandomAccessIter first,RandomAccessIter last,Right_shift shift,Compare comp)
```

AST · строки 166–172

```
168 Если (last - first < detail::min_sort_size)
169   Вызывает boost::sort::pdqsort(first, last, comp)
170 Иначе
171   Вызывает detail::integer_sort(first, last, shift(*first, 0), shift, comp)
```

<a id="sym-1746618"></a>

## boost::sort::spreadsort::integer_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/integer_sort.hpp, строка 213 · function

```
void boost::sort::spreadsort::integer_sort(Range & range,Right_shift shift,Compare comp)
```

AST · строки 213–216

```
215 Вызывает integer_sort(boost::begin(range), boost::end(range), shift, comp)
```

<a id="sym-1746619"></a>

## boost::sort::spreadsort::integer_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/integer_sort.hpp, строка 259 · function

```
void boost::sort::spreadsort::integer_sort(RandomAccessIter first,RandomAccessIter last,Right_shift shift)
```

AST · строки 259–265

```
261 Если (last - first < detail::min_sort_size)
262   Вызывает boost::sort::pdqsort(first, last)
263 Иначе
264   Вызывает detail::integer_sort(first, last, shift(*first, 0), shift)
```

<a id="sym-1746620"></a>

## boost::sort::spreadsort::integer_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/integer_sort.hpp, строка 306 · function

```
void boost::sort::spreadsort::integer_sort(Range & range,Right_shift shift)
```

AST · строки 306–309

```
308 Вызывает integer_sort(boost::begin(range), boost::end(range), shift)
```

<a id="sym-1746621"></a>

## boost::sort::spreadsort::spreadsort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/spreadsort.hpp, строка 61 · function

```
boost::enable_if_c<std::numeric_limits<typename std::iterator_traits<RandomAccessIter>::value_type>::is_integer,void>::type boost::sort::spreadsort::spreadsort(RandomAccessIter first,RandomAccessIter last)
```

Передаёт управление integer_sort с аргументами first, last. Сам вызов записан как отдельная инструкция.

AST · строки 61–64

```
63 Вызывает integer_sort(first, last)
```

<a id="sym-1746622"></a>

## boost::sort::spreadsort::spreadsort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/spreadsort.hpp, строка 89 · function

```
boost::sort::spreadsort::spreadsort(RandomAccessIter first,RandomAccessIter last)
```

Передаёт управление float_sort с аргументами first, last. Сам вызов записан как отдельная инструкция.

AST · строки 89–92

```
91 Вызывает float_sort(first, last)
```

<a id="sym-1746623"></a>

## boost::sort::spreadsort::spreadsort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/spreadsort.hpp, строка 115 · function

```
boost::enable_if_c<is_same<typename std::iterator_traits<RandomAccessIter>::value_type,typename std::string>::value,void>::type boost::sort::spreadsort::spreadsort(RandomAccessIter first,RandomAccessIter last)
```

Передаёт управление string_sort с аргументами first, last. Сам вызов записан как отдельная инструкция.

AST · строки 115–118

```
117 Вызывает string_sort(first, last)
```

<a id="sym-1746624"></a>

## boost::sort::spreadsort::spreadsort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/spreadsort.hpp, строка 141 · function

```
boost::sort::spreadsort::spreadsort(RandomAccessIter first,RandomAccessIter last)
```

AST · строки 141–145

```
143 Объявляет — boost::uint16_t unused = 0;
144 Вызывает string_sort(first, last, unused)
```

<a id="sym-1746625"></a>

## boost::sort::spreadsort::spreadsort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/spreadsort.hpp, строка 159 · function

```
void boost::sort::spreadsort::spreadsort(Range & range)
```

AST · строки 159–162

```
161 Вызывает spreadsort(boost::begin(range), boost::end(range))
```

<a id="sym-1746626"></a>

## boost::sort::spreadsort::string_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/string_sort.hpp, строка 74 · function

```
void boost::sort::spreadsort::string_sort(RandomAccessIter first,RandomAccessIter last,Unsigned_char_type unused)
```

AST · строки 74–82

```
78 Если (last - first < detail::min_sort_size)
79   Вызывает boost::sort::pdqsort(first, last)
80 Иначе
81   Вызывает detail::string_sort(first, last, unused)
```

<a id="sym-1746627"></a>

## boost::sort::spreadsort::string_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/string_sort.hpp, строка 121 · function

```
void boost::sort::spreadsort::string_sort(Range & range,Unsigned_char_type unused)
```

AST · строки 121–124

```
123 Вызывает string_sort(boost::begin(range), boost::end(range), unused)
```

<a id="sym-1746628"></a>

## boost::sort::spreadsort::string_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/string_sort.hpp, строка 165 · function

```
void boost::sort::spreadsort::string_sort(RandomAccessIter first,RandomAccessIter last)
```

AST · строки 165–169

```
167 Объявляет — unsigned char unused = '\0';
168 Вызывает string_sort(first, last, unused)
```

<a id="sym-1746629"></a>

## boost::sort::spreadsort::string_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/string_sort.hpp, строка 205 · function

```
void boost::sort::spreadsort::string_sort(Range & range)
```

AST · строки 205–208

```
207 Вызывает string_sort(boost::begin(range), boost::end(range))
```

<a id="sym-1746630"></a>

## boost::sort::spreadsort::reverse_string_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/string_sort.hpp, строка 258 · function

```
void boost::sort::spreadsort::reverse_string_sort(RandomAccessIter first,RandomAccessIter last,Compare comp,Unsigned_char_type unused)
```

AST · строки 258–266

```
262 Если (last - first < detail::min_sort_size)
263   Вызывает boost::sort::pdqsort(first, last, comp)
264 Иначе
265   Вызывает detail::reverse_string_sort(first, last, unused)
```

<a id="sym-1746631"></a>

## boost::sort::spreadsort::reverse_string_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/string_sort.hpp, строка 310 · function

```
void boost::sort::spreadsort::reverse_string_sort(Range & range,Compare comp,Unsigned_char_type unused)
```

AST · строки 310–313

```
312 Вызывает reverse_string_sort(boost::begin(range), boost::end(range), comp, unused)
```

<a id="sym-1746632"></a>

## boost::sort::spreadsort::reverse_string_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/string_sort.hpp, строка 357 · function

```
void boost::sort::spreadsort::reverse_string_sort(RandomAccessIter first,RandomAccessIter last,Compare comp)
```

AST · строки 357–362

```
360 Объявляет — unsigned char unused = '\0';
361 Вызывает reverse_string_sort(first, last, comp, unused)
```

<a id="sym-1746633"></a>

## boost::sort::spreadsort::reverse_string_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/string_sort.hpp, строка 401 · function

```
void boost::sort::spreadsort::reverse_string_sort(Range & range,Compare comp)
```

AST · строки 401–404

```
403 Вызывает reverse_string_sort(boost::begin(range), boost::end(range), comp)
```

<a id="sym-1746634"></a>

## boost::sort::spreadsort::string_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/string_sort.hpp, строка 450 · function

```
void boost::sort::spreadsort::string_sort(RandomAccessIter first,RandomAccessIter last,Get_char get_character,Get_length length)
```

AST · строки 450–465

```
454 Если (last - first < detail::min_sort_size)
455   Вызывает boost::sort::pdqsort(first, last)
456 Иначе
459   Цикл с условием — while (!length(*first))
460     Если (++first == last)
461       Завершает вызов без значения
463   Вызывает detail::string_sort(first, last, get_character, length, get_character((*first), 0))
```

<a id="sym-1746635"></a>

## boost::sort::spreadsort::string_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/string_sort.hpp, строка 506 · function

```
void boost::sort::spreadsort::string_sort(Range & range,Get_char get_character,Get_length length)
```

AST · строки 506–509

```
508 Вызывает string_sort(boost::begin(range), boost::end(range), get_character, length)
```

<a id="sym-1746636"></a>

## boost::sort::spreadsort::string_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/string_sort.hpp, строка 558 · function

```
void boost::sort::spreadsort::string_sort(RandomAccessIter first,RandomAccessIter last,Get_char get_character,Get_length length,Compare comp)
```

AST · строки 558–574

```
562 Если (last - first < detail::min_sort_size)
563   Вызывает boost::sort::pdqsort(first, last, comp)
564 Иначе
567   Цикл с условием — while (!length(*first))
568     Если (++first == last)
569       Завершает вызов без значения
571   Вызывает detail::string_sort(first, last, get_character, length, comp, get_character((*first), 0))
```

<a id="sym-1746637"></a>

## boost::sort::spreadsort::string_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/string_sort.hpp, строка 618 · function

```
void boost::sort::spreadsort::string_sort(Range & range,Get_char get_character,Get_length length,Compare comp)
```

AST · строки 618–622

```
621 Вызывает string_sort(boost::begin(range), boost::end(range), get_character, length, comp)
```

<a id="sym-1746638"></a>

## boost::sort::spreadsort::reverse_string_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/string_sort.hpp, строка 670 · function

```
void boost::sort::spreadsort::reverse_string_sort(RandomAccessIter first,RandomAccessIter last,Get_char get_character,Get_length length,Compare comp)
```

AST · строки 670–688

```
674 Если (last - first < detail::min_sort_size)
675   Вызывает boost::sort::pdqsort(first, last, comp)
676 Иначе
679   Цикл с условием — while (!length(*(--last)))
681     Если (first == last)
682       Завершает вызов без значения
685   Вызывает detail::reverse_string_sort(first, last + 1, get_character, length, comp, get_character((*last), 0))
```

<a id="sym-1746639"></a>

## boost::sort::spreadsort::reverse_string_sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/sort/spreadsort/string_sort.hpp, строка 733 · function

```
void boost::sort::spreadsort::reverse_string_sort(Range & range,Get_char get_character,Get_length length,Compare comp)
```

AST · строки 733–736

```
735 Вызывает reverse_string_sort(boost::begin(range), boost::end(range), get_character, length, comp)
```

<a id="sym-1746640"></a>

## boost::spirit::assign_action::act

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/actor/assign_actor.hpp, строка 46 · function

```
void boost::spirit::assign_action::act(T & ref_,ValueT const & value_) const
```

Выполняет присваивание ref_ из value_. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 46–49

```
48 Записывает в ref_ значение value_
```

<a id="sym-1746641"></a>

## boost::spirit::assign_action::act

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/actor/assign_actor.hpp, строка 54 · function

```
void boost::spirit::assign_action::act(T & ref_,IteratorT const & first_,IteratorT const & last_) const
```

AST · строки 54–68

```
60 Операция — typedef T value_type;
61 Ветка препроцессора — #ifndef BOOST_NO_TEMPLATED_ITERATOR_CONSTRUCTORS
62   Объявляет — value_type value(first_,last_);
63   Ветка препроцессора — #else
64     Объявляет — value_type value;
65     Вызывает std::copy(first_, last_, std::inserter(value, value.end()))
67 Записывает в ref_ значение value
```

<a id="sym-1746642"></a>

## boost::spirit::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/actor/assign_actor.hpp, строка 73 · function

```
ref_value_actor<T,assign_action> boost::spirit::assign(T & ref_)
```

AST · строки 73–76

```
75 Возвращает ref_value_actor<T,assign_action>(ref_)
```

<a id="sym-1746643"></a>

## boost::spirit::assign_a

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/actor/assign_actor.hpp, строка 79 · function

```
ref_value_actor<T,assign_action> boost::spirit::assign_a(T & ref_)
```

AST · строки 79–82

```
81 Возвращает ref_value_actor<T,assign_action>(ref_)
```

<a id="sym-1746644"></a>

## boost::spirit::assign_a

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/actor/assign_actor.hpp, строка 88 · function

```
ref_const_ref_actor<T,ValueT,assign_action> boost::spirit::assign_a(T & ref_,ValueT const & value_)
```

AST · строки 88–94

```
93 Возвращает ref_const_ref_actor<T,ValueT,assign_action>(ref_,value_)
```

<a id="sym-1746645"></a>

## boost::spirit::assign_key_action::act

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/actor/assign_key_actor.hpp, строка 26 · function

```
void boost::spirit::assign_key_action::act(T & ref_,ValueT const & value_,KeyT const & key_) const
```

AST · строки 26–29

```
28 Записывает в ref_[ key_ ] значение value_
```

<a id="sym-1746646"></a>

## boost::spirit::assign_key_action::act

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/actor/assign_key_actor.hpp, строка 36 · function

```
void boost::spirit::assign_key_action::act(T & ref_,ValueT const & value_,IteratorT const & first_,IteratorT const & last_) const
```

AST · строки 36–47

```
43 Операция — typedef typename T::key_type key_type;
44 Объявляет — key_type key(first_,last_);
46 Записывает в ref_[key] значение value_
```

<a id="sym-1746647"></a>

## boost::spirit::assign_key_a

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/actor/assign_key_actor.hpp, строка 55 · function

```
ref_const_ref_value_actor<T,ValueT,assign_key_action> boost::spirit::assign_key_a(T & ref_,ValueT const & value_)
```

AST · строки 55–61

```
57 Возвращает ref_const_ref_value_actor<T,ValueT,assign_key_action>( ref_, value_ )
```

<a id="sym-1746648"></a>

## boost::spirit::assign_key_a

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/actor/assign_key_actor.hpp, строка 74 · function

```
ref_const_ref_const_ref_actor<T,ValueT,KeyT,assign_key_action> boost::spirit::assign_key_a(T & ref_,ValueT const & value_,KeyT const & key_)
```

AST · строки 74–90

```
80 Возвращает ref_const_ref_const_ref_actor< T, ValueT, KeyT, assign_key_action >( ref_, value_, key_ )
```

<a id="sym-1746649"></a>

## boost::spirit::clear_action::act

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/actor/clear_actor.hpp, строка 41 · function

```
void boost::spirit::clear_action::act(T & ref_) const
```

Передаёт управление ref_.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает ref_.clear()
```

<a id="sym-1746650"></a>

## boost::spirit::clear_a

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/actor/clear_actor.hpp, строка 51 · function

```
ref_actor<T,clear_action> boost::spirit::clear_a(T & ref_)
```

AST · строки 51–54

```
53 Возвращает ref_actor<T,clear_action>(ref_)
```

<a id="sym-1746651"></a>

## boost::spirit::decrement_action::act

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/actor/decrement_actor.hpp, строка 41 · function

```
void boost::spirit::decrement_action::act(T & ref_) const
```

AST · строки 41–44

```
43 Операция — --ref_
```

<a id="sym-1746652"></a>

## boost::spirit::decrement_a

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/actor/decrement_actor.hpp, строка 51 · function

```
ref_actor<T,decrement_action> boost::spirit::decrement_a(T & ref_)
```

AST · строки 51–54

```
53 Возвращает ref_actor<T,decrement_action>(ref_)
```

<a id="sym-1746653"></a>

## boost::spirit::erase_action::act

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/actor/erase_actor.hpp, строка 46 · function

```
void boost::spirit::erase_action::act(T & ref_,KeyT const & key_) const
```

Передаёт управление ref_.erase с аргументами key_. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает ref_.erase(key_)
```

<a id="sym-1746654"></a>

## boost::spirit::erase_action::act

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/actor/erase_actor.hpp, строка 54 · function

```
void boost::spirit::erase_action::act(T & ref_,IteratorT const & first_,IteratorT const & last_) const
```

AST · строки 54–64

```
60 Операция — typedef typename T::key_type key_type;
61 Объявляет — key_type key(first_,last_);
63 Вызывает ref_.erase(key)
```

<a id="sym-1746655"></a>

## boost::spirit::erase_a

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/actor/erase_actor.hpp, строка 68 · function

```
ref_value_actor<T,erase_action> boost::spirit::erase_a(T & ref_)
```

AST · строки 68–71

```
70 Возвращает ref_value_actor<T,erase_action>(ref_)
```

<a id="sym-1746656"></a>

## boost::spirit::erase_a

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/actor/erase_actor.hpp, строка 77 · function

```
ref_const_ref_actor<T,KeyT,erase_action> boost::spirit::erase_a(T & ref_,KeyT const & key_)
```

AST · строки 77–83

```
82 Возвращает ref_const_ref_actor<T,KeyT,erase_action>(ref_,key_)
```

<a id="sym-1746657"></a>

## boost::spirit::increment_action::act

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/actor/increment_actor.hpp, строка 41 · function

```
void boost::spirit::increment_action::act(T & ref_) const
```

AST · строки 41–44

```
43 Операция — ++ref_
```

<a id="sym-1746658"></a>

## boost::spirit::increment_a

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/actor/increment_actor.hpp, строка 51 · function

```
ref_actor<T,increment_action> boost::spirit::increment_a(T & ref_)
```

AST · строки 51–54

```
53 Возвращает ref_actor<T,increment_action>(ref_)
```

<a id="sym-1746659"></a>

## boost::spirit::insert_at_action::act

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/actor/insert_at_actor.hpp, строка 49 · function

```
void boost::spirit::insert_at_action::act(T & ref_,ReferentT const & key_,ValueT const & value_) const
```

AST · строки 49–57

```
55 Операция — typedef typename T::value_type value_type;
56 Вызывает ref_.insert( value_type(key_, value_) )
```

<a id="sym-1746660"></a>

## boost::spirit::insert_at_action::act

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/actor/insert_at_actor.hpp, строка 64 · function

```
void boost::spirit::insert_at_action::act(T & ref_,ReferentT const & key_,IteratorT const & first_,IteratorT const & last_) const
```

AST · строки 64–77

```
71 Операция — typedef typename T::mapped_type mapped_type;
72 Операция — typedef typename T::value_type value_type;
74 Объявляет — mapped_type value(first_,last_);
75 Объявляет — value_type key_value(key_, value);
76 Вызывает ref_.insert( key_value )
```

<a id="sym-1746661"></a>

## boost::spirit::insert_at_a

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/actor/insert_at_actor.hpp, строка 85 · function

```
ref_const_ref_value_actor<T,ReferentT,insert_at_action> boost::spirit::insert_at_a(T & ref_,ReferentT const & key_)
```

AST · строки 85–95

```
90 Возвращает ref_const_ref_value_actor< T, ReferentT, insert_at_action >(ref_,key_)
```

<a id="sym-1746662"></a>

## boost::spirit::insert_at_a

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/actor/insert_at_actor.hpp, строка 103 · function

```
ref_const_ref_const_ref_actor<T,ReferentT,ValueT,insert_at_action> boost::spirit::insert_at_a(T & ref_,ReferentT const & key_,ValueT const & value_)
```

AST · строки 103–115

```
109 Возвращает ref_const_ref_const_ref_actor< T, ReferentT, ValueT, insert_at_action >(ref_,key_,value_)
```

<a id="sym-1746663"></a>

## boost::spirit::insert_key_action::act

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/actor/insert_key_actor.hpp, строка 45 · function

```
void boost::spirit::insert_key_action::act(T & ref_,ValueT const & value_,ReferentT const & key_) const
```

AST · строки 45–54

```
51 Операция — typedef typename T::value_type value_type;
52 Объявляет — value_type key_value(key_, value_);
53 Вызывает ref_.insert( key_value )
```

<a id="sym-1746664"></a>

## boost::spirit::insert_key_action::act

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/actor/insert_key_actor.hpp, строка 61 · function

```
void boost::spirit::insert_key_action::act(T & ref_,ValueT const & value_,IteratorT const & first_,IteratorT const & last_) const
```

AST · строки 61–74

```
68 Операция — typedef typename T::key_type key_type;
69 Операция — typedef typename T::value_type value_type;
71 Объявляет — key_type key(first_,last_);
72 Объявляет — value_type key_value(key, value_);
73 Вызывает ref_.insert( key_value )
```

<a id="sym-1746665"></a>

## boost::spirit::insert_key_a

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/actor/insert_key_actor.hpp, строка 81 · function

```
ref_const_ref_value_actor<T,ValueT,insert_key_action> boost::spirit::insert_key_a(T & ref_,ValueT const & value_)
```

AST · строки 81–91

```
86 Возвращает ref_const_ref_value_actor< T, ValueT, insert_key_action >(ref_,value_)
```

<a id="sym-1746666"></a>

## boost::spirit::push_back_action::act

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/actor/push_back_actor.hpp, строка 48 · function

```
void boost::spirit::push_back_action::act(T & ref_,ValueT const & value_) const
```

Передаёт управление ref_.push_back с аргументами  value_ . Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает ref_.push_back( value_ )
```

<a id="sym-1746667"></a>

## boost::spirit::push_back_action::act

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/actor/push_back_actor.hpp, строка 56 · function

```
void boost::spirit::push_back_action::act(T & ref_,IteratorT const & first_,IteratorT const & last_) const
```

AST · строки 56–66

```
62 Операция — typedef typename T::value_type value_type;
63 Объявляет — value_type value(first_,last_);
65 Вызывает ref_.push_back( value )
```

<a id="sym-1746668"></a>

## boost::spirit::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/actor/push_back_actor.hpp, строка 72 · function

```
ref_value_actor<T,push_back_action> boost::spirit::append(T & ref_)
```

AST · строки 72–75

```
74 Возвращает ref_value_actor<T,push_back_action>(ref_)
```

<a id="sym-1746669"></a>

## boost::spirit::push_back_a

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/actor/push_back_actor.hpp, строка 79 · function

```
ref_value_actor<T,push_back_action> boost::spirit::push_back_a(T & ref_)
```

AST · строки 79–82

```
81 Возвращает ref_value_actor<T,push_back_action>(ref_)
```

<a id="sym-1746670"></a>

## boost::spirit::push_back_a

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/actor/push_back_actor.hpp, строка 89 · function

```
ref_const_ref_actor<T,ValueT,push_back_action> boost::spirit::push_back_a(T & ref_,ValueT const & value_)
```

AST · строки 89–95

```
94 Возвращает ref_const_ref_actor<T,ValueT,push_back_action>(ref_,value_)
```

<a id="sym-1746671"></a>

## boost::spirit::push_front_action::act

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/actor/push_front_actor.hpp, строка 48 · function

```
void boost::spirit::push_front_action::act(T & ref_,ValueT const & value_) const
```

Передаёт управление ref_.push_front с аргументами  value_ . Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает ref_.push_front( value_ )
```

<a id="sym-1746672"></a>

## boost::spirit::push_front_action::act

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/actor/push_front_actor.hpp, строка 56 · function

```
void boost::spirit::push_front_action::act(T & ref_,IteratorT const & first_,IteratorT const & last_) const
```

AST · строки 56–66

```
62 Операция — typedef typename T::value_type value_type;
63 Объявляет — value_type value(first_,last_);
65 Вызывает ref_.push_front( value )
```

<a id="sym-1746673"></a>

## boost::spirit::push_front_a

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/actor/push_front_actor.hpp, строка 70 · function

```
ref_value_actor<T,push_front_action> boost::spirit::push_front_a(T & ref_)
```

AST · строки 70–73

```
72 Возвращает ref_value_actor<T,push_front_action>(ref_)
```

<a id="sym-1746674"></a>

## boost::spirit::push_front_a

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/actor/push_front_actor.hpp, строка 79 · function

```
ref_const_ref_actor<T,ValueT,push_front_action> boost::spirit::push_front_a(T & ref_,ValueT const & value_)
```

AST · строки 79–85

```
84 Возвращает ref_const_ref_actor<T,ValueT,push_front_action>(ref_,value_)
```

<a id="sym-1746675"></a>

## boost::spirit::ref_actor::ref_actor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/actor/ref_actor.hpp, строка 45 · function

```
boost::spirit::ref_actor::ref_actor(T & ref_)
```

AST · строки 45–46

```
46 Инициализирует — : ref(ref_)
46 Пустое тело функции.
```

<a id="sym-1746676"></a>

## boost::spirit::ref_actor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/actor/ref_actor.hpp, строка 50 · function

```
void boost::spirit::ref_actor::operator ()(T2 const &) const
```

Передаёт управление this->act с аргументами ref. Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает this->act(ref)
```

<a id="sym-1746677"></a>

## boost::spirit::ref_actor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/actor/ref_actor.hpp, строка 57 · function

```
void boost::spirit::ref_actor::operator ()(IteratorT const &,IteratorT const &) const
```

Передаёт управление this->act с аргументами ref. Сам вызов записан как отдельная инструкция.

AST · строки 57–63

```
62 Вызывает this->act(ref)
```

<a id="sym-1746678"></a>

## boost::spirit::ref_const_ref_actor::ref_const_ref_actor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/actor/ref_const_ref_actor.hpp, строка 47 · function

```
boost::spirit::ref_const_ref_actor::ref_const_ref_actor(T & ref_,ValueT const & value_ref_)
```

AST · строки 47–54

```
51 Инициализирует — : ref(ref_), value_ref(value_ref_)
54 Пустое тело функции.
```

<a id="sym-1746679"></a>

## boost::spirit::ref_const_ref_actor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/actor/ref_const_ref_actor.hpp, строка 58 · function

```
void boost::spirit::ref_const_ref_actor::operator ()(T2 const &) const
```

Передаёт управление this->act с аргументами ref,value_ref. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает this->act(ref,value_ref)
```

<a id="sym-1746680"></a>

## boost::spirit::ref_const_ref_actor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/actor/ref_const_ref_actor.hpp, строка 65 · function

```
void boost::spirit::ref_const_ref_actor::operator ()(IteratorT const &,IteratorT const &) const
```

Передаёт управление this->act с аргументами ref,value_ref. Сам вызов записан как отдельная инструкция.

AST · строки 65–71

```
70 Вызывает this->act(ref,value_ref)
```

<a id="sym-1746681"></a>

## boost::spirit::ref_const_ref_const_ref_actor::ref_const_ref_const_ref_actor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/actor/ref_const_ref_const_ref_a.hpp, строка 54 · function

```
boost::spirit::ref_const_ref_const_ref_actor::ref_const_ref_const_ref_actor(T & ref_,Value1T const & value1_ref_,Value2T const & value2_ref_)
```

AST · строки 54–63

```
59 Инициализирует — : ref(ref_), value1_ref(value1_ref_), value2_ref(value2_ref_)
63 Пустое тело функции.
```

<a id="sym-1746682"></a>

## boost::spirit::ref_const_ref_const_ref_actor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/actor/ref_const_ref_const_ref_a.hpp, строка 67 · function

```
void boost::spirit::ref_const_ref_const_ref_actor::operator ()(T2 const &) const
```

Передаёт управление this->act с аргументами ref,value1_ref,value2_ref. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает this->act(ref,value1_ref,value2_ref)
```

<a id="sym-1746683"></a>

## boost::spirit::ref_const_ref_const_ref_actor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/actor/ref_const_ref_const_ref_a.hpp, строка 74 · function

```
void boost::spirit::ref_const_ref_const_ref_actor::operator ()(IteratorT const &,IteratorT const &) const
```

Передаёт управление this->act с аргументами ref,value1_ref,value2_ref. Сам вызов записан как отдельная инструкция.

AST · строки 74–80

```
79 Вызывает this->act(ref,value1_ref,value2_ref)
```

<a id="sym-1746684"></a>

## boost::spirit::ref_const_ref_value_actor::ref_const_ref_value_actor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/actor/ref_const_ref_value_actor.hpp, строка 47 · function

```
boost::spirit::ref_const_ref_value_actor::ref_const_ref_value_actor(T & ref_,ValueT const & value_ref_)
```

AST · строки 47–54

```
51 Инициализирует — : ref(ref_), value_ref(value_ref_)
54 Пустое тело функции.
```

<a id="sym-1746685"></a>

## boost::spirit::ref_const_ref_value_actor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/actor/ref_const_ref_value_actor.hpp, строка 58 · function

```
void boost::spirit::ref_const_ref_value_actor::operator ()(T2 const & val_) const
```

Передаёт управление this->act с аргументами ref,value_ref,val_. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает this->act(ref,value_ref,val_)
```

<a id="sym-1746686"></a>

## boost::spirit::ref_const_ref_value_actor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/actor/ref_const_ref_value_actor.hpp, строка 65 · function

```
void boost::spirit::ref_const_ref_value_actor::operator ()(IteratorT const & first_,IteratorT const & last_) const
```

Передаёт управление this->act с аргументами ref,value_ref,first_,last_. Сам вызов записан как отдельная инструкция.

AST · строки 65–71

```
70 Вызывает this->act(ref,value_ref,first_,last_)
```

<a id="sym-1746687"></a>

## boost::spirit::ref_value_actor::ref_value_actor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/actor/ref_value_actor.hpp, строка 53 · function

```
boost::spirit::ref_value_actor::ref_value_actor(T & ref_)
```

AST · строки 53–54

```
54 Инициализирует — : ref(ref_)
54 Пустое тело функции.
```

<a id="sym-1746688"></a>

## boost::spirit::ref_value_actor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/actor/ref_value_actor.hpp, строка 58 · function

```
void boost::spirit::ref_value_actor::operator ()(T2 const & val_) const
```

Передаёт управление this->act с аргументами ref,val_. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает this->act(ref,val_)
```

<a id="sym-1746689"></a>

## boost::spirit::ref_value_actor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/actor/ref_value_actor.hpp, строка 65 · function

```
void boost::spirit::ref_value_actor::operator ()(IteratorT const & first_,IteratorT const & last_) const
```

Передаёт управление this->act с аргументами ref,first_,last_. Сам вызов записан как отдельная инструкция.

AST · строки 65–71

```
70 Вызывает this->act(ref,first_,last_)
```

<a id="sym-1746690"></a>

## boost::spirit::swap_actor::swap_actor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/actor/swap_actor.hpp, строка 47 · function

```
boost::spirit::swap_actor::swap_actor(T & ref_,T & swap_ref_)
```

AST · строки 47–51

```
50 Инициализирует — : ref(ref_), swap_ref(swap_ref_)
51 Пустое тело функции.
```

<a id="sym-1746691"></a>

## boost::spirit::swap_actor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/actor/swap_actor.hpp, строка 54 · function

```
void boost::spirit::swap_actor::operator ()(T2 const &) const
```

Передаёт управление ref.swap с аргументами swap_ref. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает ref.swap(swap_ref)
```

<a id="sym-1746692"></a>

## boost::spirit::swap_actor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/actor/swap_actor.hpp, строка 61 · function

```
void boost::spirit::swap_actor::operator ()(IteratorT const &,IteratorT const &) const
```

Передаёт управление ref.swap с аргументами swap_ref. Сам вызов записан как отдельная инструкция.

AST · строки 61–67

```
66 Вызывает ref.swap(swap_ref)
```

<a id="sym-1746693"></a>

## boost::spirit::swap_a

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/actor/swap_actor.hpp, строка 73 · function

```
swap_actor<T> boost::spirit::swap_a(T & ref_,T & swap_ref_)
```

AST · строки 73–79

```
78 Возвращает swap_actor<T>(ref_,swap_ref_)
```

<a id="sym-1746694"></a>

## boost::spirit::closure_context::closure_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/attribute/closure.hpp, строка 74 · function

```
boost::spirit::closure_context::closure_context(ClosureT const & clos)
```

AST · строки 74–75

```
75 Инициализирует — : frame(clos)
75 Пустое тело функции.
```

<a id="sym-1746695"></a>

## boost::spirit::closure_context::~closure_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/attribute/closure.hpp, строка 77 · function

```
boost::spirit::closure_context::~closure_context()
```

AST · строки 77–77

```
77 Пустое тело функции.
```

<a id="sym-1746696"></a>

## boost::spirit::closure_context::pre_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/attribute/closure.hpp, строка 80 · function

```
void boost::spirit::closure_context::pre_parse(ParserT const &,ScannerT const &)
```

AST · строки 80–80

```
80 Пустое тело функции.
```

<a id="sym-1746697"></a>

## boost::spirit::closure_context::post_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/attribute/closure.hpp, строка 83 · function

```
ResultT & boost::spirit::closure_context::post_parse(ResultT & hit,ParserT const &,ScannerT const &)
```

Границы Ctags · строки 83–84

```
84 Вызывает hit.value(frame[::phoenix::tuple_index_names::_1])
84 Возвращает hit
```

<a id="sym-1746698"></a>

## boost::spirit::init_closure_context::init_closure_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/attribute/closure.hpp, строка 114 · function

```
boost::spirit::init_closure_context::init_closure_context(ClosureT const & clos)
```

AST · строки 114–115

```
115 Инициализирует — : frame(clos.subject(), ::phoenix::convert_actors<tuple_t>(clos.init))
115 Пустое тело функции.
```

<a id="sym-1746699"></a>

## boost::spirit::init_closure_context::~init_closure_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/attribute/closure.hpp, строка 117 · function

```
boost::spirit::init_closure_context::~init_closure_context()
```

AST · строки 117–117

```
117 Пустое тело функции.
```

<a id="sym-1746700"></a>

## boost::spirit::init_closure_context::pre_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/attribute/closure.hpp, строка 120 · function

```
void boost::spirit::init_closure_context::pre_parse(ParserT const &,ScannerT const &)
```

AST · строки 120–120

```
120 Пустое тело функции.
```

<a id="sym-1746701"></a>

## boost::spirit::init_closure_context::post_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/attribute/closure.hpp, строка 123 · function

```
ResultT & boost::spirit::init_closure_context::post_parse(ResultT & hit,ParserT const &,ScannerT const &)
```

Границы Ctags · строки 123–124

```
124 Вызывает hit.value(frame[::phoenix::tuple_index_names::_1])
124 Возвращает hit
```

<a id="sym-1746702"></a>

## boost::spirit::init_closure_parser::init_closure_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/attribute/closure.hpp, строка 152 · function

```
boost::spirit::init_closure_parser::init_closure_parser(ParserT const & p,ActorTupleT const & init_)
```

AST · строки 152–153

```
153 Инициализирует — : base_t(p), init(init_)
153 Пустое тело функции.
```

<a id="sym-1746703"></a>

## boost::spirit::init_closure_parser::parse_main

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/attribute/closure.hpp, строка 157 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::init_closure_parser::parse_main(ScannerT const & scan) const
```

AST · строки 157–160

```
159 Возвращает this->subject().parse_main(scan)
```

<a id="sym-1746704"></a>

## boost::spirit::init_closure_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/attribute/closure.hpp, строка 164 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::init_closure_parser::parse(ScannerT const & scan) const
```

AST · строки 164–172

```
166 Операция — typedef init_closure_context<self_t> init_context_t;
167 Операция — typedef parser_scanner_linker<ScannerT> scanner_t;
168 Операция — typedef closure_context_linker<init_context_t> context_t;
169 Операция — typedef typename parser_result<self_t, ScannerT>::type result_t;
170 Вызывает BOOST_SPIRIT_CONTEXT_PARSE( scan, *this, scanner_t, context_t, result_t)
```

<a id="sym-1746705"></a>

## boost::spirit::closure::aux::aux_derived

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/attribute/closure.hpp, строка 250 · function

```
DerivedT2 & boost::spirit::closure::aux::aux_derived()
```

Границы Ctags · строки 250–251

```
251 Возвращает *static_cast<DerivedT2*>(this)
```

<a id="sym-1746706"></a>

## boost::spirit::closure::aux::aux_derived

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/attribute/closure.hpp, строка 253 · function

```
DerivedT2 const & boost::spirit::closure::aux::aux_derived() const
```

Границы Ctags · строки 253–254

```
254 Возвращает *static_cast<DerivedT2 const*>(this)
```

<a id="sym-1746707"></a>

## boost::spirit::closure::aux::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/attribute/closure.hpp, строка 264 · function

```
init_closure_parser<DerivedT2,::phoenix::tuple<typename::phoenix::as_actor<A>::type>> boost::spirit::closure::aux::operator ()(A const & a) const
```

AST · строки 264–275

```
266 Операция — typedef typename ::phoenix::as_actor<A>::type a_t;
267 Операция — typedef ::phoenix::tuple<a_t> actor_tuple_t;
269 Возвращает init_closure_parser<DerivedT2, actor_tuple_t>( aux_derived(), actor_tuple_t( ::phoenix::as_actor<A>::convert(a) ) )
```

<a id="sym-1746708"></a>

## boost::spirit::closure::aux::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/attribute/closure.hpp, строка 285 · function

```
boost::spirit::closure::aux::operator ()(A const & a,B const & b) const
```

AST · строки 285–298

```
287 Операция — typedef typename ::phoenix::as_actor<A>::type a_t;
288 Операция — typedef typename ::phoenix::as_actor<B>::type b_t;
289 Операция — typedef ::phoenix::tuple<a_t, b_t> actor_tuple_t;
291 Возвращает init_closure_parser<DerivedT2, actor_tuple_t>( aux_derived(), actor_tuple_t( ::phoenix::as_actor<A>::convert(a), ::phoenix::as_actor<B>::convert(b) ) )
```

<a id="sym-1746709"></a>

## boost::spirit::closure::aux::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/attribute/closure.hpp, строка 309 · function

```
boost::spirit::closure::aux::operator ()(A const & a,B const & b,C const & c) const
```

AST · строки 309–324

```
311 Операция — typedef typename ::phoenix::as_actor<A>::type a_t;
312 Операция — typedef typename ::phoenix::as_actor<B>::type b_t;
313 Операция — typedef typename ::phoenix::as_actor<C>::type c_t;
314 Операция — typedef ::phoenix::tuple<a_t, b_t, c_t> actor_tuple_t;
316 Возвращает init_closure_parser<DerivedT2, actor_tuple_t>( aux_derived(), actor_tuple_t( ::phoenix::as_actor<A>::convert(a), ::phoenix::as_actor<B>::convert(b), ::phoenix::as_actor<C>::convert(c) ) )
```

<a id="sym-1746710"></a>

## boost::spirit::closure::aux::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/attribute/closure.hpp, строка 340 · function

```
boost::spirit::closure::aux::operator ()(A const & a,B const & b,C const & c,D const & d) const
```

AST · строки 340–361

```
344 Операция — typedef typename ::phoenix::as_actor<A>::type a_t;
345 Операция — typedef typename ::phoenix::as_actor<B>::type b_t;
346 Операция — typedef typename ::phoenix::as_actor<C>::type c_t;
347 Операция — typedef typename ::phoenix::as_actor<D>::type d_t;
348 Операция — typedef ::phoenix::tuple< a_t, b_t, c_t, d_t > actor_tuple_t;
352 Возвращает init_closure_parser<DerivedT2, actor_tuple_t>( aux_derived(), actor_tuple_t( ::phoenix::as_actor<A>::convert(a), ::phoenix::as_actor<B>::convert(b), ::phoenix::as_actor<C>::convert(c), ::phoenix::as_actor<D>::convert(d) ) )
```

<a id="sym-1746711"></a>

## boost::spirit::closure::aux::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/attribute/closure.hpp, строка 376 · function

```
boost::spirit::closure::aux::operator ()(A const & a,B const & b,C const & c,D const & d,E const & e) const
```

AST · строки 376–399

```
380 Операция — typedef typename ::phoenix::as_actor<A>::type a_t;
381 Операция — typedef typename ::phoenix::as_actor<B>::type b_t;
382 Операция — typedef typename ::phoenix::as_actor<C>::type c_t;
383 Операция — typedef typename ::phoenix::as_actor<D>::type d_t;
384 Операция — typedef typename ::phoenix::as_actor<E>::type e_t;
385 Операция — typedef ::phoenix::tuple< a_t, b_t, c_t, d_t, e_t > actor_tuple_t;
389 Возвращает init_closure_parser<DerivedT2, actor_tuple_t>( aux_derived(), actor_tuple_t( ::phoenix::as_actor<A>::convert(a), ::phoenix::as_actor<B>::convert(b), ::phoenix::as_actor<C>::convert(c), ::phoenix::as_actor<D>::convert(d), ::phoenix::as_actor<E>::convert(e) ) )
```

<a id="sym-1746712"></a>

## boost::spirit::closure::aux::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/attribute/closure.hpp, строка 416 · function

```
boost::spirit::closure::aux::operator ()(A const & a,B const & b,C const & c,D const & d,E const & e,F const & f) const
```

AST · строки 416–442

```
421 Операция — typedef typename ::phoenix::as_actor<A>::type a_t;
422 Операция — typedef typename ::phoenix::as_actor<B>::type b_t;
423 Операция — typedef typename ::phoenix::as_actor<C>::type c_t;
424 Операция — typedef typename ::phoenix::as_actor<D>::type d_t;
425 Операция — typedef typename ::phoenix::as_actor<E>::type e_t;
426 Операция — typedef typename ::phoenix::as_actor<F>::type f_t;
427 Операция — typedef ::phoenix::tuple< a_t, b_t, c_t, d_t, e_t, f_t > actor_tuple_t;
431 Возвращает init_closure_parser<DerivedT2, actor_tuple_t>( aux_derived(), actor_tuple_t( ::phoenix::as_actor<A>::convert(a), ::phoenix::as_actor<B>::convert(b), ::phoenix::as_actor<C>::convert(c), ::phoenix::as_actor<D>::convert(d), ::phoenix::as_actor<E>::convert(e), ::phoenix::as_actor<F>::convert(f) ) )
```

<a id="sym-1746713"></a>

## boost::spirit::closure::aux::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/attribute/closure.hpp, строка 462 · function

```
boost::spirit::closure::aux::operator ()(A const & a,B const & b,C const & c,D const & d,E const & e,F const & f,G const & g) const
```

AST · строки 462–490

```
467 Операция — typedef typename ::phoenix::as_actor<A>::type a_t;
468 Операция — typedef typename ::phoenix::as_actor<B>::type b_t;
469 Операция — typedef typename ::phoenix::as_actor<C>::type c_t;
470 Операция — typedef typename ::phoenix::as_actor<D>::type d_t;
471 Операция — typedef typename ::phoenix::as_actor<E>::type e_t;
472 Операция — typedef typename ::phoenix::as_actor<F>::type f_t;
473 Операция — typedef typename ::phoenix::as_actor<G>::type g_t;
474 Операция — typedef ::phoenix::tuple< a_t, b_t, c_t, d_t, e_t, f_t, g_t > actor_tuple_t;
478 Возвращает init_closure_parser<DerivedT2, actor_tuple_t>( aux_derived(), actor_tuple_t( ::phoenix::as_actor<A>::convert(a), ::phoenix::as_actor<B>::convert(b), ::phoenix::as_actor<C>::convert(c), ::phoenix::as_actor<D>::convert(d), ::phoenix::as_actor<E>::convert(e), ::phoenix::as_actor<F>::convert(f), ::phoenix::as_actor<G>::convert(g) ) )
```

<a id="sym-1746714"></a>

## boost::spirit::closure::aux::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/attribute/closure.hpp, строка 509 · function

```
boost::spirit::closure::aux::operator ()(A const & a,B const & b,C const & c,D const & d,E const & e,F const & f,G const & g,H const & h) const
```

AST · строки 509–539

```
514 Операция — typedef typename ::phoenix::as_actor<A>::type a_t;
515 Операция — typedef typename ::phoenix::as_actor<B>::type b_t;
516 Операция — typedef typename ::phoenix::as_actor<C>::type c_t;
517 Операция — typedef typename ::phoenix::as_actor<D>::type d_t;
518 Операция — typedef typename ::phoenix::as_actor<E>::type e_t;
519 Операция — typedef typename ::phoenix::as_actor<F>::type f_t;
520 Операция — typedef typename ::phoenix::as_actor<G>::type g_t;
521 Операция — typedef typename ::phoenix::as_actor<H>::type h_t;
522 Операция — typedef ::phoenix::tuple< a_t, b_t, c_t, d_t, e_t, f_t, g_t, h_t > actor_tuple_t;
526 Возвращает init_closure_parser<DerivedT2, actor_tuple_t>( aux_derived(), actor_tuple_t( ::phoenix::as_actor<A>::convert(a), ::phoenix::as_actor<B>::convert(b), ::phoenix::as_actor<C>::convert(c), ::phoenix::as_actor<D>::convert(d), ::phoenix::as_actor<E>::convert(e), ::phoenix::as_actor<F>::convert(f), ::phoenix::as_actor<G>::convert(g), ::phoenix::as_actor<H>::convert(h) ) )
```

<a id="sym-1746715"></a>

## boost::spirit::closure::aux::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/attribute/closure.hpp, строка 559 · function

```
boost::spirit::closure::aux::operator ()(A const & a,B const & b,C const & c,D const & d,E const & e,F const & f,G const & g,H const & h,I const & i) const
```

AST · строки 559–591

```
564 Операция — typedef typename ::phoenix::as_actor<A>::type a_t;
565 Операция — typedef typename ::phoenix::as_actor<B>::type b_t;
566 Операция — typedef typename ::phoenix::as_actor<C>::type c_t;
567 Операция — typedef typename ::phoenix::as_actor<D>::type d_t;
568 Операция — typedef typename ::phoenix::as_actor<E>::type e_t;
569 Операция — typedef typename ::phoenix::as_actor<F>::type f_t;
570 Операция — typedef typename ::phoenix::as_actor<G>::type g_t;
571 Операция — typedef typename ::phoenix::as_actor<H>::type h_t;
572 Операция — typedef typename ::phoenix::as_actor<I>::type i_t;
573 Операция — typedef ::phoenix::tuple< a_t, b_t, c_t, d_t, e_t, f_t, g_t, h_t, i_t > actor_tuple_t;
577 Возвращает init_closure_parser<DerivedT2, actor_tuple_t>( aux_derived(), actor_tuple_t( ::phoenix::as_actor<A>::convert(a), ::phoenix::as_actor<B>::convert(b), ::phoenix::as_actor<C>::convert(c), ::phoenix::as_actor<D>::convert(d), ::phoenix::as_actor<E>::convert(e), ::phoenix::as_actor<F>::convert(f), ::phoenix::as_actor<G>::convert(g), ::phoenix::as_actor<H>::convert(h), ::phoenix::as_actor<I>::convert(i) ) )
```

<a id="sym-1746716"></a>

## boost::spirit::closure::aux::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/attribute/closure.hpp, строка 614 · function

```
boost::spirit::closure::aux::operator ()(A const & a,B const & b,C const & c,D const & d,E const & e,F const & f,G const & g,H const & h,I const & i,J const & j) const
```

AST · строки 614–648

```
619 Операция — typedef typename ::phoenix::as_actor<A>::type a_t;
620 Операция — typedef typename ::phoenix::as_actor<B>::type b_t;
621 Операция — typedef typename ::phoenix::as_actor<C>::type c_t;
622 Операция — typedef typename ::phoenix::as_actor<D>::type d_t;
623 Операция — typedef typename ::phoenix::as_actor<E>::type e_t;
624 Операция — typedef typename ::phoenix::as_actor<F>::type f_t;
625 Операция — typedef typename ::phoenix::as_actor<G>::type g_t;
626 Операция — typedef typename ::phoenix::as_actor<H>::type h_t;
627 Операция — typedef typename ::phoenix::as_actor<I>::type i_t;
628 Операция — typedef typename ::phoenix::as_actor<J>::type j_t;
629 Операция — typedef ::phoenix::tuple< a_t, b_t, c_t, d_t, e_t, f_t, g_t, h_t, i_t, j_t > actor_tuple_t;
633 Возвращает init_closure_parser<DerivedT2, actor_tuple_t>( aux_derived(), actor_tuple_t( ::phoenix::as_actor<A>::convert(a), ::phoenix::as_actor<B>::convert(b), ::phoenix::as_actor<C>::convert(c), ::phoenix::as_actor<D>::convert(d), ::phoenix::as_actor<E>::convert(e), ::phoenix::as_actor<F>::convert(f), ::phoenix::as_actor<G>::convert(g), ::phoenix::as_actor<H>::convert(h), ::phoenix::as_actor<I>::convert(i), ::phoenix::as_actor<J>::convert(j) ) )
```

<a id="sym-1746717"></a>

## boost::spirit::closure::aux::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/attribute/closure.hpp, строка 671 · function

```
boost::spirit::closure::aux::operator ()(A const & a,B const & b,C const & c,D const & d,E const & e,F const & f,G const & g,H const & h,I const & i,J const & j,K const & k) const
```

AST · строки 671–709

```
677 Операция — typedef typename ::phoenix::as_actor<A>::type a_t;
678 Операция — typedef typename ::phoenix::as_actor<B>::type b_t;
679 Операция — typedef typename ::phoenix::as_actor<C>::type c_t;
680 Операция — typedef typename ::phoenix::as_actor<D>::type d_t;
681 Операция — typedef typename ::phoenix::as_actor<E>::type e_t;
682 Операция — typedef typename ::phoenix::as_actor<F>::type f_t;
683 Операция — typedef typename ::phoenix::as_actor<G>::type g_t;
684 Операция — typedef typename ::phoenix::as_actor<H>::type h_t;
685 Операция — typedef typename ::phoenix::as_actor<I>::type i_t;
686 Операция — typedef typename ::phoenix::as_actor<J>::type j_t;
687 Операция — typedef typename ::phoenix::as_actor<K>::type k_t;
688 Операция — typedef ::phoenix::tuple< a_t, b_t, c_t, d_t, e_t, f_t, g_t, h_t, i_t, j_t, k_t > actor_tuple_t;
693 Возвращает init_closure_parser<DerivedT2, actor_tuple_t>( aux_derived(), actor_tuple_t( ::phoenix::as_actor<A>::convert(a), ::phoenix::as_actor<B>::convert(b), ::phoenix::as_actor<C>::convert(c), ::phoenix::as_actor<D>::convert(d), ::phoenix::as_actor<E>::convert(e), ::phoenix::as_actor<F>::convert(f), ::phoenix::as_actor<G>::convert(g), ::phoenix::as_actor<H>::convert(h), ::phoenix::as_actor<I>::convert(i), ::phoenix::as_actor<J>::convert(j), ::phoenix::as_actor<K>::convert(k) ) )
```

<a id="sym-1746718"></a>

## boost::spirit::closure::aux::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/attribute/closure.hpp, строка 733 · function

```
boost::spirit::closure::aux::operator ()(A const & a,B const & b,C const & c,D const & d,E const & e,F const & f,G const & g,H const & h,I const & i,J const & j,K const & k,L const & l) const
```

AST · строки 733–773

```
739 Операция — typedef typename ::phoenix::as_actor<A>::type a_t;
740 Операция — typedef typename ::phoenix::as_actor<B>::type b_t;
741 Операция — typedef typename ::phoenix::as_actor<C>::type c_t;
742 Операция — typedef typename ::phoenix::as_actor<D>::type d_t;
743 Операция — typedef typename ::phoenix::as_actor<E>::type e_t;
744 Операция — typedef typename ::phoenix::as_actor<F>::type f_t;
745 Операция — typedef typename ::phoenix::as_actor<G>::type g_t;
746 Операция — typedef typename ::phoenix::as_actor<H>::type h_t;
747 Операция — typedef typename ::phoenix::as_actor<I>::type i_t;
748 Операция — typedef typename ::phoenix::as_actor<J>::type j_t;
749 Операция — typedef typename ::phoenix::as_actor<K>::type k_t;
750 Операция — typedef typename ::phoenix::as_actor<L>::type l_t;
751 Операция — typedef ::phoenix::tuple< a_t, b_t, c_t, d_t, e_t, f_t, g_t, h_t, i_t, j_t, k_t, l_t > actor_tuple_t;
756 Возвращает init_closure_parser<DerivedT2, actor_tuple_t>( aux_derived(), actor_tuple_t( ::phoenix::as_actor<A>::convert(a), ::phoenix::as_actor<B>::convert(b), ::phoenix::as_actor<C>::convert(c), ::phoenix::as_actor<D>::convert(d), ::phoenix::as_actor<E>::convert(e), ::phoenix::as_actor<F>::convert(f), ::phoenix::as_actor<G>::convert(g), ::phoenix::as_actor<H>::convert(h), ::phoenix::as_actor<I>::convert(i), ::phoenix::as_actor<J>::convert(j), ::phoenix::as_actor<K>::convert(k), ::phoenix::as_actor<L>::convert(l) ) )
```

<a id="sym-1746719"></a>

## boost::spirit::closure::aux::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/attribute/closure.hpp, строка 800 · function

```
boost::spirit::closure::aux::operator ()(A const & a,B const & b,C const & c,D const & d,E const & e,F const & f,G const & g,H const & h,I const & i,J const & j,K const & k,L const & l,M const & m) const
```

AST · строки 800–842

```
806 Операция — typedef typename ::phoenix::as_actor<A>::type a_t;
807 Операция — typedef typename ::phoenix::as_actor<B>::type b_t;
808 Операция — typedef typename ::phoenix::as_actor<C>::type c_t;
809 Операция — typedef typename ::phoenix::as_actor<D>::type d_t;
810 Операция — typedef typename ::phoenix::as_actor<E>::type e_t;
811 Операция — typedef typename ::phoenix::as_actor<F>::type f_t;
812 Операция — typedef typename ::phoenix::as_actor<G>::type g_t;
813 Операция — typedef typename ::phoenix::as_actor<H>::type h_t;
814 Операция — typedef typename ::phoenix::as_actor<I>::type i_t;
815 Операция — typedef typename ::phoenix::as_actor<J>::type j_t;
816 Операция — typedef typename ::phoenix::as_actor<K>::type k_t;
817 Операция — typedef typename ::phoenix::as_actor<L>::type l_t;
818 Операция — typedef typename ::phoenix::as_actor<M>::type m_t;
819 Операция — typedef ::phoenix::tuple< a_t, b_t, c_t, d_t, e_t, f_t, g_t, h_t, i_t, j_t, k_t, l_t, m_t > actor_tuple_t;
824 Возвращает init_closure_parser<DerivedT2, actor_tuple_t>( aux_derived(), actor_tuple_t( ::phoenix::as_actor<A>::convert(a), ::phoenix::as_actor<B>::convert(b), ::phoenix::as_actor<C>::convert(c), ::phoenix::as_actor<D>::convert(d), ::phoenix::as_actor<E>::convert(e), ::phoenix::as_actor<F>::convert(f), ::phoenix::as_actor<G>::convert(g), ::phoenix::as_actor<H>::convert(h), ::phoenix::as_actor<I>::convert(i), ::phoenix::as_actor<J>::convert(j), ::phoenix::as_actor<K>::convert(k), ::phoenix::as_actor<L>::convert(l), ::phoenix::as_actor<M>::convert(m) ) )
```

<a id="sym-1746720"></a>

## boost::spirit::closure::aux::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/attribute/closure.hpp, строка 868 · function

```
boost::spirit::closure::aux::operator ()(A const & a,B const & b,C const & c,D const & d,E const & e,F const & f,G const & g,H const & h,I const & i,J const & j,K const & k,L const & l,M const & m,N const & n) const
```

AST · строки 868–912

```
874 Операция — typedef typename ::phoenix::as_actor<A>::type a_t;
875 Операция — typedef typename ::phoenix::as_actor<B>::type b_t;
876 Операция — typedef typename ::phoenix::as_actor<C>::type c_t;
877 Операция — typedef typename ::phoenix::as_actor<D>::type d_t;
878 Операция — typedef typename ::phoenix::as_actor<E>::type e_t;
879 Операция — typedef typename ::phoenix::as_actor<F>::type f_t;
880 Операция — typedef typename ::phoenix::as_actor<G>::type g_t;
881 Операция — typedef typename ::phoenix::as_actor<H>::type h_t;
882 Операция — typedef typename ::phoenix::as_actor<I>::type i_t;
883 Операция — typedef typename ::phoenix::as_actor<J>::type j_t;
884 Операция — typedef typename ::phoenix::as_actor<K>::type k_t;
885 Операция — typedef typename ::phoenix::as_actor<L>::type l_t;
886 Операция — typedef typename ::phoenix::as_actor<M>::type m_t;
887 Операция — typedef typename ::phoenix::as_actor<N>::type n_t;
888 Операция — typedef ::phoenix::tuple< a_t, b_t, c_t, d_t, e_t, f_t, g_t, h_t, i_t, j_t, k_t, l_t, m_t, n_t > actor_tuple_t;
893 Возвращает init_closure_parser<DerivedT2, actor_tuple_t>( aux_derived(), actor_tuple_t( ::phoenix::as_actor<A>::convert(a), ::phoenix::as_actor<B>::convert(b), ::phoenix::as_actor<C>::convert(c), ::phoenix::as_actor<D>::convert(d), ::phoenix::as_actor<E>::convert(e), ::phoenix::as_actor<F>::convert(f), ::phoenix::as_actor<G>::convert(g), ::phoenix::as_actor<H>::convert(h), ::phoenix::as_actor<I>::convert(i), ::phoenix::as_actor<J>::convert(j), ::phoenix::as_actor<K>::convert(k), ::phoenix::as_actor<L>::convert(l), ::phoenix::as_actor<M>::convert(m), ::phoenix::as_actor<N>::convert(n) ) )
```

<a id="sym-1746721"></a>

## boost::spirit::closure::aux::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/attribute/closure.hpp, строка 939 · function

```
boost::spirit::closure::aux::operator ()(A const & a,B const & b,C const & c,D const & d,E const & e,F const & f,G const & g,H const & h,I const & i,J const & j,K const & k,L const & l,M const & m,N const & n,O const & o) const
```

AST · строки 939–985

```
945 Операция — typedef typename ::phoenix::as_actor<A>::type a_t;
946 Операция — typedef typename ::phoenix::as_actor<B>::type b_t;
947 Операция — typedef typename ::phoenix::as_actor<C>::type c_t;
948 Операция — typedef typename ::phoenix::as_actor<D>::type d_t;
949 Операция — typedef typename ::phoenix::as_actor<E>::type e_t;
950 Операция — typedef typename ::phoenix::as_actor<F>::type f_t;
951 Операция — typedef typename ::phoenix::as_actor<G>::type g_t;
952 Операция — typedef typename ::phoenix::as_actor<H>::type h_t;
953 Операция — typedef typename ::phoenix::as_actor<I>::type i_t;
954 Операция — typedef typename ::phoenix::as_actor<J>::type j_t;
955 Операция — typedef typename ::phoenix::as_actor<K>::type k_t;
956 Операция — typedef typename ::phoenix::as_actor<L>::type l_t;
957 Операция — typedef typename ::phoenix::as_actor<M>::type m_t;
958 Операция — typedef typename ::phoenix::as_actor<N>::type n_t;
959 Операция — typedef typename ::phoenix::as_actor<O>::type o_t;
960 Операция — typedef ::phoenix::tuple< a_t, b_t, c_t, d_t, e_t, f_t, g_t, h_t, i_t, j_t, k_t, l_t, m_t, n_t, o_t > actor_tuple_t;
965 Возвращает init_closure_parser<DerivedT2, actor_tuple_t>( aux_derived(), actor_tuple_t( ::phoenix::as_actor<A>::convert(a), ::phoenix::as_actor<B>::convert(b), ::phoenix::as_actor<C>::convert(c), ::phoenix::as_actor<D>::convert(d), ::phoenix::as_actor<E>::convert(e), ::phoenix::as_actor<F>::convert(f), ::phoenix::as_actor<G>::convert(g), ::phoenix::as_actor<H>::convert(h), ::phoenix::as_actor<I>::convert(i), ::phoenix::as_actor<J>::convert(j), ::phoenix::as_actor<K>::convert(k), ::phoenix::as_actor<L>::convert(l), ::phoenix::as_actor<M>::convert(m), ::phoenix::as_actor<N>::convert(n), ::phoenix::as_actor<O>::convert(o) ) )
```

<a id="sym-1746722"></a>

## boost::spirit::closure::~closure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/attribute/closure.hpp, строка 993 · function

```
boost::spirit::closure::~closure()
```

AST · строки 993–993

```
993 Пустое тело функции.
```

<a id="sym-1746723"></a>

## boost::spirit::container_begin::container_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/attribute/closure.hpp, строка 1013 · function

```
boost::spirit::container_begin::container_begin(ActorT actor_)
```

AST · строки 1013–1014

```
1014 Инициализирует — : actor(actor_)
1014 Пустое тело функции.
```

<a id="sym-1746724"></a>

## boost::spirit::container_begin::eval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/attribute/closure.hpp, строка 1018 · function

```
::phoenix::actor_result<self_t,TupleT>::type boost::spirit::container_begin::eval(TupleT const &) const
```

AST · строки 1018–1019

```
1019 Возвращает actor().begin()
```

<a id="sym-1746725"></a>

## boost::spirit::container_end::container_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/attribute/closure.hpp, строка 1036 · function

```
boost::spirit::container_end::container_end(ActorT actor_)
```

AST · строки 1036–1037

```
1037 Инициализирует — : actor(actor_)
1037 Пустое тело функции.
```

<a id="sym-1746726"></a>

## boost::spirit::container_end::eval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/attribute/closure.hpp, строка 1041 · function

```
::phoenix::actor_result<self_t,TupleT>::type boost::spirit::container_end::eval(TupleT const &) const
```

AST · строки 1041–1042

```
1042 Возвращает actor().end()
```

<a id="sym-1746727"></a>

## boost::spirit::f_chseq_p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/attribute/closure.hpp, строка 1052 · function

```
boost::spirit::f_chseq_p(::phoenix::actor<BaseT> const & a)
```

AST · строки 1052–1061

```
1054 Операция — typedef ::phoenix::actor<container_begin< ::phoenix::actor<BaseT> > > container_begin_t;
1056 Операция — typedef ::phoenix::actor<container_end< ::phoenix::actor<BaseT> > > container_end_t;
1058 Операция — typedef f_chseq<container_begin_t, container_end_t> result_t;
1060 Возвращает result_t(container_begin_t(a), container_end_t(a))
```

<a id="sym-1746728"></a>

## boost::spirit::f_str_p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/attribute/closure.hpp, строка 1068 · function

```
boost::spirit::f_str_p(::phoenix::actor<BaseT> const & a)
```

AST · строки 1068–1077

```
1070 Операция — typedef ::phoenix::actor<container_begin< ::phoenix::actor<BaseT> > > container_begin_t;
1072 Операция — typedef ::phoenix::actor<container_end< ::phoenix::actor<BaseT> > > container_end_t;
1074 Операция — typedef f_strlit<container_begin_t, container_end_t> result_t;
1076 Возвращает result_t(container_begin_t(a), container_end_t(a))
```

<a id="sym-1746729"></a>

## boost::spirit::closure_context_linker::closure_context_linker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/attribute/closure_context.hpp, строка 36 · function

```
boost::spirit::closure_context_linker::closure_context_linker(ParserT const & p)
```

AST · строки 36–37

```
37 Инициализирует — : ContextT(p)
37 Пустое тело функции.
```

<a id="sym-1746730"></a>

## boost::spirit::closure_context_linker::pre_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/attribute/closure_context.hpp, строка 40 · function

```
void boost::spirit::closure_context_linker::pre_parse(ParserT const & p,ScannerT const & scan)
```

Передаёт управление ContextT::pre_parse с аргументами p, scan. Сам вызов записан как отдельная инструкция.

AST · строки 40–41

```
41 Вызывает ContextT::pre_parse(p, scan)
```

<a id="sym-1746731"></a>

## boost::spirit::closure_context_linker::post_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/attribute/closure_context.hpp, строка 45 · function

```
ResultT & boost::spirit::closure_context_linker::post_parse(ResultT & hit,ParserT const & p,ScannerT const & scan)
```

Возвращает результат ContextT::post_parse с аргументами hit, p, scan. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–46

```
46 Возвращает ContextT::post_parse(hit, p, scan)
```

<a id="sym-1746732"></a>

## boost::spirit::f_chlit::f_chlit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/attribute/parametric.hpp, строка 29 · function

```
boost::spirit::f_chlit::f_chlit(ChGenT chgen_)
```

AST · строки 29–30

```
30 Инициализирует — : chgen(chgen_)
30 Пустое тело функции.
```

<a id="sym-1746733"></a>

## boost::spirit::f_chlit::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/attribute/parametric.hpp, строка 33 · function

```
bool boost::spirit::f_chlit::test(T ch) const
```

AST · строки 33–34

```
34 Возвращает ch == chgen()
```

<a id="sym-1746734"></a>

## boost::spirit::f_ch_p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/attribute/parametric.hpp, строка 41 · function

```
f_chlit<ChGenT> boost::spirit::f_ch_p(ChGenT chgen)
```

AST · строки 41–42

```
42 Возвращает f_chlit<ChGenT>(chgen)
```

<a id="sym-1746735"></a>

## boost::spirit::f_range::f_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/attribute/parametric.hpp, строка 52 · function

```
boost::spirit::f_range::f_range(ChGenAT first_,ChGenBT last_)
```

AST · строки 52–54

```
53 Инициализирует — : first(first_), last(last_)
54 Пустое тело функции.
```

<a id="sym-1746736"></a>

## boost::spirit::f_range::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/attribute/parametric.hpp, строка 57 · function

```
bool boost::spirit::f_range::test(T ch) const
```

AST · строки 57–61

```
59 Вызывает BOOST_SPIRIT_ASSERT(first() <= last())
60 Возвращает (ch >= first()) && (ch <= last())
```

<a id="sym-1746737"></a>

## boost::spirit::f_range_p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/attribute/parametric.hpp, строка 69 · function

```
f_range<ChGenAT,ChGenBT> boost::spirit::f_range_p(ChGenAT first,ChGenBT last)
```

AST · строки 69–70

```
70 Возвращает f_range<ChGenAT, ChGenBT>(first, last)
```

<a id="sym-1746738"></a>

## boost::spirit::f_chseq::f_chseq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/attribute/parametric.hpp, строка 84 · function

```
boost::spirit::f_chseq::f_chseq(IterGenAT first_,IterGenBT last_)
```

AST · строки 84–85

```
85 Инициализирует — : first(first_), last(last_)
85 Пустое тело функции.
```

<a id="sym-1746739"></a>

## boost::spirit::f_chseq::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/attribute/parametric.hpp, строка 89 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::f_chseq::parse(ScannerT const & scan) const
```

AST · строки 89–93

```
91 Операция — typedef typename parser_result<self_t, ScannerT>::type result_t;
92 Возвращает impl::string_parser_parse<result_t>(first(), last(), scan)
```

<a id="sym-1746740"></a>

## boost::spirit::f_chseq_p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/attribute/parametric.hpp, строка 103 · function

```
f_chseq<IterGenAT,IterGenBT> boost::spirit::f_chseq_p(IterGenAT first,IterGenBT last)
```

AST · строки 103–104

```
104 Возвращает f_chseq<IterGenAT, IterGenBT>(first, last)
```

<a id="sym-1746741"></a>

## boost::spirit::f_strlit::f_strlit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/attribute/parametric.hpp, строка 118 · function

```
boost::spirit::f_strlit::f_strlit(IterGenAT first,IterGenBT last)
```

AST · строки 118–119

```
119 Инициализирует — : seq(first, last)
119 Пустое тело функции.
```

<a id="sym-1746742"></a>

## boost::spirit::f_strlit::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/attribute/parametric.hpp, строка 123 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::f_strlit::parse(ScannerT const & scan) const
```

AST · строки 123–128

```
125 Операция — typedef typename parser_result<self_t, ScannerT>::type result_t;
126 Возвращает impl::contiguous_parser_parse<result_t> (seq, scan, scan)
```

<a id="sym-1746743"></a>

## boost::spirit::f_str_p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/attribute/parametric.hpp, строка 137 · function

```
f_strlit<IterGenAT,IterGenBT> boost::spirit::f_str_p(IterGenAT first,IterGenBT last)
```

AST · строки 137–138

```
138 Возвращает f_strlit<IterGenAT, IterGenBT>(first, last)
```

<a id="sym-1746744"></a>

## boost::spirit::action::action

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/actions.hpp, строка 100 · function

```
boost::spirit::action::action(ParserT const & p,ActionT const & a)
```

AST · строки 100–102

```
101 Инициализирует — : base_t(p) , actor(a)
102 Пустое тело функции.
```

<a id="sym-1746745"></a>

## boost::spirit::action::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/actions.hpp, строка 106 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::action::parse(ScannerT const & scan) const
```

AST · строки 106–120

```
108 Операция — typedef typename ScannerT::iterator_t iterator_t;
109 Операция — typedef typename parser_result<self_t, ScannerT>::type result_t;
111 Вызывает ignore_unused(scan.at_end())
112 Объявляет — iterator_t save = scan.first;
113 Объявляет — result_t hit = this->subject().parse(scan);
114 Если (hit)
116   Объявляет — typename result_t::return_t val = hit.value();
117   Вызывает scan.do_action(actor, val, save, scan.first)
119 Возвращает hit
```

<a id="sym-1746746"></a>

## boost::spirit::action::predicate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/actions.hpp, строка 122 · function

```
ActionT const & boost::spirit::action::predicate() const
```

Границы Ctags · строки 122–122

```
122 Возвращает actor
```

<a id="sym-1746747"></a>

## boost::spirit::alternative::alternative

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/alternative.hpp, строка 56 · function

```
boost::spirit::alternative::alternative(A const & a,B const & b)
```

AST · строки 56–57

```
57 Инициализирует — : base_t(a, b)
57 Пустое тело функции.
```

<a id="sym-1746748"></a>

## boost::spirit::alternative::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/alternative.hpp, строка 61 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::alternative::parse(ScannerT const & scan) const
```

AST · строки 61–72

```
63 Операция — typedef typename parser_result<self_t, ScannerT>::type result_t;
64 Операция — typedef typename ScannerT::iterator_t iterator_t;
66 Объявляет — iterator_t save = scan.first;
67 Если (result_t hit = this->left().parse(scan))
68   Возвращает hit
69 Записывает в scan.first значение save
71 Возвращает this->right().parse(scan)
```

<a id="sym-1746749"></a>

## boost::spirit::alternative_parser_gen::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/alternative.hpp, строка 97 · function

```
alternative<typename as_parser<A>::type,typename as_parser<B>::type> boost::spirit::alternative_parser_gen::generate(A const & a,B const & b)
```

AST с фрагментами · строки 97–102

```
99 Возвращает alternative<BOOST_DEDUCED_TYPENAME as_parser<A>::type, BOOST_DEDUCED_TYPENAME as_parser<B>::type> (as_parser<A>::convert(a), as_parser<B>::convert(b))
```

<a id="sym-1746750"></a>

## boost::spirit::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/alternative.hpp, строка 107 · prototype

```
alternative<A,B> boost::spirit::operator |(parser<A> const & a,parser<B> const & b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1746751"></a>

## boost::spirit::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/alternative.hpp, строка 111 · prototype

```
alternative<A,chlit<char>> boost::spirit::operator |(parser<A> const & a,char b)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746854)

<a id="sym-1746752"></a>

## boost::spirit::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/alternative.hpp, строка 115 · prototype

```
alternative<chlit<char>,B> boost::spirit::operator |(char a,parser<B> const & b)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746855)

<a id="sym-1746753"></a>

## boost::spirit::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/alternative.hpp, строка 119 · prototype

```
alternative<A,strlit<char const * >> boost::spirit::operator |(parser<A> const & a,char const * b)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746856)

<a id="sym-1746754"></a>

## boost::spirit::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/alternative.hpp, строка 123 · prototype

```
alternative<strlit<char const * >,B> boost::spirit::operator |(char const * a,parser<B> const & b)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746857)

<a id="sym-1746755"></a>

## boost::spirit::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/alternative.hpp, строка 127 · prototype

```
alternative<A,chlit<wchar_t>> boost::spirit::operator |(parser<A> const & a,wchar_t b)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746858)

<a id="sym-1746756"></a>

## boost::spirit::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/alternative.hpp, строка 131 · prototype

```
alternative<chlit<wchar_t>,B> boost::spirit::operator |(wchar_t a,parser<B> const & b)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746859)

<a id="sym-1746757"></a>

## boost::spirit::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/alternative.hpp, строка 135 · prototype

```
alternative<A,strlit<wchar_t const * >> boost::spirit::operator |(parser<A> const & a,wchar_t const * b)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746860)

<a id="sym-1746758"></a>

## boost::spirit::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/alternative.hpp, строка 139 · prototype

```
alternative<strlit<wchar_t const * >,B> boost::spirit::operator |(wchar_t const * a,parser<B> const & b)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746861)

<a id="sym-1746759"></a>

## boost::spirit::unary::unary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/composite.hpp, строка 66 · function

```
boost::spirit::unary::unary(param_t subj_)
```

AST · строки 66–67

```
67 Инициализирует — : base_t(), subj(subj_)
67 Пустое тело функции.
```

<a id="sym-1746760"></a>

## boost::spirit::unary::unary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/composite.hpp, строка 69 · function

```
boost::spirit::unary::unary(BaseT const & base,param_t subj_)
```

AST · строки 69–70

```
70 Инициализирует — : base_t(base), subj(subj_)
70 Пустое тело функции.
```

<a id="sym-1746761"></a>

## boost::spirit::unary::subject

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/composite.hpp, строка 73 · function

```
return_t boost::spirit::unary::subject() const
```

AST · строки 73–74

```
74 Возвращает subj
```

<a id="sym-1746762"></a>

## boost::spirit::binary::binary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/composite.hpp, строка 127 · function

```
boost::spirit::binary::binary(left_param_t a,right_param_t b)
```

AST · строки 127–128

```
128 Инициализирует — : base_t(), subj(a, b)
128 Пустое тело функции.
```

<a id="sym-1746763"></a>

## boost::spirit::binary::left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/composite.hpp, строка 131 · function

```
left_return_t boost::spirit::binary::left() const
```

Возвращает результат subj.first без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–132

```
132 Возвращает subj.first()
```

<a id="sym-1746764"></a>

## boost::spirit::binary::right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/composite.hpp, строка 135 · function

```
right_return_t boost::spirit::binary::right() const
```

Возвращает результат subj.second без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–136

```
136 Возвращает subj.second()
```

<a id="sym-1746765"></a>

## boost::spirit::difference::difference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/difference.hpp, строка 53 · function

```
boost::spirit::difference::difference(A const & a,B const & b)
```

AST · строки 53–54

```
54 Инициализирует — : base_t(a, b)
54 Пустое тело функции.
```

<a id="sym-1746766"></a>

## boost::spirit::difference::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/difference.hpp, строка 58 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::difference::parse(ScannerT const & scan) const
```

AST · строки 58–75

```
60 Операция — typedef typename parser_result<self_t, ScannerT>::type result_t;
61 Операция — typedef typename ScannerT::iterator_t iterator_t;
62 Объявляет — iterator_t save = scan.first;
63 Если (result_t hl = this->left().parse(scan))
65   Вызывает std::swap(save, scan.first)
66   Объявляет — result_t hr = this->right().parse(scan);
67   Если (!hr || (hr.length() < hl.length()))
69     Записывает в scan.first значение save
70     Возвращает hl
74 Возвращает scan.no_match()
```

<a id="sym-1746767"></a>

## boost::spirit::difference_parser_gen::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/difference.hpp, строка 100 · function

```
difference<typename as_parser<A>::type,typename as_parser<B>::type> boost::spirit::difference_parser_gen::generate(A const & a,B const & b)
```

AST с фрагментами · строки 100–105

```
102 Возвращает difference<BOOST_DEDUCED_TYPENAME as_parser<A>::type, BOOST_DEDUCED_TYPENAME as_parser<B>::type> (as_parser<A>::convert(a), as_parser<B>::convert(b))
```

<a id="sym-1746768"></a>

## boost::spirit::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/difference.hpp, строка 110 · prototype

```
difference<A,B> boost::spirit::operator -(parser<A> const & a,parser<B> const & b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1746769"></a>

## boost::spirit::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/difference.hpp, строка 114 · prototype

```
difference<A,chlit<char>> boost::spirit::operator -(parser<A> const & a,char b)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746863)

<a id="sym-1746770"></a>

## boost::spirit::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/difference.hpp, строка 118 · prototype

```
difference<chlit<char>,B> boost::spirit::operator -(char a,parser<B> const & b)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746864)

<a id="sym-1746771"></a>

## boost::spirit::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/difference.hpp, строка 122 · prototype

```
difference<A,strlit<char const * >> boost::spirit::operator -(parser<A> const & a,char const * b)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746865)

<a id="sym-1746772"></a>

## boost::spirit::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/difference.hpp, строка 126 · prototype

```
difference<strlit<char const * >,B> boost::spirit::operator -(char const * a,parser<B> const & b)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746866)

<a id="sym-1746773"></a>

## boost::spirit::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/difference.hpp, строка 130 · prototype

```
difference<A,chlit<wchar_t>> boost::spirit::operator -(parser<A> const & a,wchar_t b)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746867)

<a id="sym-1746774"></a>

## boost::spirit::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/difference.hpp, строка 134 · prototype

```
difference<chlit<wchar_t>,B> boost::spirit::operator -(wchar_t a,parser<B> const & b)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746868)

<a id="sym-1746775"></a>

## boost::spirit::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/difference.hpp, строка 138 · prototype

```
difference<A,strlit<wchar_t const * >> boost::spirit::operator -(parser<A> const & a,wchar_t const * b)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746869)

<a id="sym-1746776"></a>

## boost::spirit::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/difference.hpp, строка 142 · prototype

```
difference<strlit<wchar_t const * >,B> boost::spirit::operator -(wchar_t const * a,parser<B> const & b)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746870)

<a id="sym-1746777"></a>

## boost::spirit::contiguous::contiguous

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/directives.hpp, строка 48 · function

```
boost::spirit::contiguous::contiguous(ParserT const & p)
```

AST · строки 48–49

```
49 Инициализирует — : base_t(p)
49 Пустое тело функции.
```

<a id="sym-1746778"></a>

## boost::spirit::contiguous::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/directives.hpp, строка 53 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::contiguous::parse(ScannerT const & scan) const
```

AST · строки 53–58

```
55 Операция — typedef typename parser_result<self_t, ScannerT>::type result_t;
56 Возвращает impl::contiguous_parser_parse<result_t> (this->subject(), scan, scan)
```

<a id="sym-1746779"></a>

## boost::spirit::lexeme_parser_gen::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/directives.hpp, строка 71 · function

```
contiguous<ParserT> boost::spirit::lexeme_parser_gen::generate(parser<ParserT> const & subject)
```

AST · строки 71–74

```
73 Возвращает contiguous<ParserT>(subject.derived())
```

<a id="sym-1746780"></a>

## boost::spirit::lexeme_parser_gen::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/directives.hpp, строка 78 · function

```
contiguous<ParserT> boost::spirit::lexeme_parser_gen::operator [](parser<ParserT> const & subject) const
```

AST · строки 78–81

```
80 Возвращает contiguous<ParserT>(subject.derived())
```

<a id="sym-1746781"></a>

## boost::spirit::inhibit_case_iteration_policy::inhibit_case_iteration_policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/directives.hpp, строка 120 · function

```
boost::spirit::inhibit_case_iteration_policy::inhibit_case_iteration_policy()
```

AST · строки 120–121

```
121 Инициализирует — : BaseT()
121 Пустое тело функции.
```

<a id="sym-1746782"></a>

## boost::spirit::inhibit_case_iteration_policy::inhibit_case_iteration_policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/directives.hpp, строка 124 · function

```
boost::spirit::inhibit_case_iteration_policy::inhibit_case_iteration_policy(PolicyT const & other)
```

AST · строки 124–125

```
125 Инициализирует — : BaseT(other)
125 Пустое тело функции.
```

<a id="sym-1746783"></a>

## boost::spirit::inhibit_case_iteration_policy::filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/directives.hpp, строка 128 · function

```
CharT boost::spirit::inhibit_case_iteration_policy::filter(CharT ch) const
```

Возвращает результат impl::tolower_ с аргументами ch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–129

```
129 Возвращает impl::tolower_(ch)
```

<a id="sym-1746784"></a>

## boost::spirit::inhibit_case::inhibit_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/directives.hpp, строка 154 · function

```
boost::spirit::inhibit_case::inhibit_case(ParserT const & p)
```

AST · строки 154–155

```
155 Инициализирует — : base_t(p)
155 Пустое тело функции.
```

<a id="sym-1746785"></a>

## boost::spirit::inhibit_case::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/directives.hpp, строка 159 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::inhibit_case::parse(ScannerT const & scan) const
```

AST · строки 159–164

```
161 Операция — typedef typename parser_result<self_t, ScannerT>::type result_t;
162 Возвращает impl::inhibit_case_parser_parse<result_t> (this->subject(), scan, scan)
```

<a id="sym-1746786"></a>

## boost::spirit::inhibit_case_parser_gen_base::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/directives.hpp, строка 176 · function

```
inhibit_case<strlit<char const * >> boost::spirit::inhibit_case_parser_gen_base::generate(char const * str)
```

AST · строки 176–177

```
177 Возвращает inhibit_case<strlit<char const*> >(str)
```

<a id="sym-1746787"></a>

## boost::spirit::inhibit_case_parser_gen_base::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/directives.hpp, строка 180 · function

```
inhibit_case<strlit<wchar_t const * >> boost::spirit::inhibit_case_parser_gen_base::generate(wchar_t const * str)
```

AST · строки 180–181

```
181 Возвращает inhibit_case<strlit<wchar_t const*> >(str)
```

<a id="sym-1746788"></a>

## boost::spirit::inhibit_case_parser_gen_base::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/directives.hpp, строка 184 · function

```
inhibit_case<chlit<char>> boost::spirit::inhibit_case_parser_gen_base::generate(char ch)
```

AST · строки 184–185

```
185 Возвращает inhibit_case<chlit<char> >(ch)
```

<a id="sym-1746789"></a>

## boost::spirit::inhibit_case_parser_gen_base::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/directives.hpp, строка 188 · function

```
inhibit_case<chlit<wchar_t>> boost::spirit::inhibit_case_parser_gen_base::generate(wchar_t ch)
```

AST · строки 188–189

```
189 Возвращает inhibit_case<chlit<wchar_t> >(ch)
```

<a id="sym-1746790"></a>

## boost::spirit::inhibit_case_parser_gen_base::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/directives.hpp, строка 193 · function

```
inhibit_case<ParserT> boost::spirit::inhibit_case_parser_gen_base::generate(parser<ParserT> const & subject)
```

AST · строки 193–194

```
194 Возвращает inhibit_case<ParserT>(subject.derived())
```

<a id="sym-1746791"></a>

## boost::spirit::inhibit_case_parser_gen_base::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/directives.hpp, строка 197 · function

```
inhibit_case<strlit<char const * >> boost::spirit::inhibit_case_parser_gen_base::operator [](char const * str) const
```

AST · строки 197–198

```
198 Возвращает inhibit_case<strlit<char const*> >(str)
```

<a id="sym-1746792"></a>

## boost::spirit::inhibit_case_parser_gen_base::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/directives.hpp, строка 201 · function

```
inhibit_case<strlit<wchar_t const * >> boost::spirit::inhibit_case_parser_gen_base::operator [](wchar_t const * str) const
```

AST · строки 201–202

```
202 Возвращает inhibit_case<strlit<wchar_t const*> >(str)
```

<a id="sym-1746793"></a>

## boost::spirit::inhibit_case_parser_gen_base::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/directives.hpp, строка 205 · function

```
inhibit_case<chlit<char>> boost::spirit::inhibit_case_parser_gen_base::operator [](char ch) const
```

AST · строки 205–206

```
206 Возвращает inhibit_case<chlit<char> >(ch)
```

<a id="sym-1746794"></a>

## boost::spirit::inhibit_case_parser_gen_base::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/directives.hpp, строка 209 · function

```
inhibit_case<chlit<wchar_t>> boost::spirit::inhibit_case_parser_gen_base::operator [](wchar_t ch) const
```

AST · строки 209–210

```
210 Возвращает inhibit_case<chlit<wchar_t> >(ch)
```

<a id="sym-1746795"></a>

## boost::spirit::inhibit_case_parser_gen_base::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/directives.hpp, строка 214 · function

```
inhibit_case<ParserT> boost::spirit::inhibit_case_parser_gen_base::operator [](parser<ParserT> const & subject) const
```

AST · строки 214–215

```
215 Возвращает inhibit_case<ParserT>(subject.derived())
```

<a id="sym-1746796"></a>

## boost::spirit::inhibit_case_parser_gen::inhibit_case_parser_gen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/directives.hpp, строка 221 · function

```
boost::spirit::inhibit_case_parser_gen::inhibit_case_parser_gen()
```

AST · строки 221–221

```
221 Пустое тело функции.
```

<a id="sym-1746797"></a>

## boost::spirit::longest_alternative::longest_alternative

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/directives.hpp, строка 270 · function

```
boost::spirit::longest_alternative::longest_alternative(A const & a,B const & b)
```

AST · строки 270–271

```
271 Инициализирует — : base_t(a, b)
271 Пустое тело функции.
```

<a id="sym-1746798"></a>

## boost::spirit::longest_alternative::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/directives.hpp, строка 275 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::longest_alternative::parse(ScannerT const & scan) const
```

AST · строки 275–294

```
277 Операция — typedef typename parser_result<self_t, ScannerT>::type result_t;
278 Объявляет — typename ScannerT::iterator_t save = scan.first;
279 Объявляет — result_t l = this->left().parse(scan);
280 Вызывает std::swap(scan.first, save)
281 Объявляет — result_t r = this->right().parse(scan);
283 Если (l || r)
285   Если (l.length() > r.length())
287     Записывает в scan.first значение save
288     Возвращает l
290   Возвращает r
293 Возвращает scan.no_match()
```

<a id="sym-1746799"></a>

## boost::spirit::longest_parser_gen::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/directives.hpp, строка 310 · function

```
impl::to_longest_alternative<alternative<A,B>>::result_t boost::spirit::longest_parser_gen::generate(alternative<A,B> const & alt)
```

AST · строки 310–314

```
312 Возвращает impl::to_longest_alternative<alternative<A, B> >:: convert(alt)
```

<a id="sym-1746800"></a>

## boost::spirit::longest_parser_gen::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/directives.hpp, строка 320 · function

```
longest_alternative<A,B> boost::spirit::longest_parser_gen::generate(A const & left,B const & right)
```

AST · строки 320–323

```
322 Возвращает longest_alternative<A, B>(left, right)
```

<a id="sym-1746801"></a>

## boost::spirit::longest_parser_gen::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/directives.hpp, строка 327 · function

```
impl::to_longest_alternative<alternative<A,B>>::result_t boost::spirit::longest_parser_gen::operator [](alternative<A,B> const & alt) const
```

AST · строки 327–331

```
329 Возвращает impl::to_longest_alternative<alternative<A, B> >:: convert(alt)
```

<a id="sym-1746802"></a>

## boost::spirit::shortest_alternative::shortest_alternative

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/directives.hpp, строка 352 · function

```
boost::spirit::shortest_alternative::shortest_alternative(A const & a,B const & b)
```

AST · строки 352–353

```
353 Инициализирует — : base_t(a, b)
353 Пустое тело функции.
```

<a id="sym-1746803"></a>

## boost::spirit::shortest_alternative::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/directives.hpp, строка 357 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::shortest_alternative::parse(ScannerT const & scan) const
```

AST · строки 357–376

```
359 Операция — typedef typename parser_result<self_t, ScannerT>::type result_t;
360 Объявляет — typename ScannerT::iterator_t save = scan.first;
361 Объявляет — result_t l = this->left().parse(scan);
362 Вызывает std::swap(scan.first, save)
363 Объявляет — result_t r = this->right().parse(scan);
365 Если (l || r)
367   Если ((l.length() < r.length() && l) || !r)
369     Записывает в scan.first значение save
370     Возвращает l
372   Возвращает r
375 Возвращает scan.no_match()
```

<a id="sym-1746804"></a>

## boost::spirit::shortest_parser_gen::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/directives.hpp, строка 392 · function

```
impl::to_shortest_alternative<alternative<A,B>>::result_t boost::spirit::shortest_parser_gen::generate(alternative<A,B> const & alt)
```

AST · строки 392–396

```
394 Возвращает impl::to_shortest_alternative<alternative<A, B> >:: convert(alt)
```

<a id="sym-1746805"></a>

## boost::spirit::shortest_parser_gen::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/directives.hpp, строка 402 · function

```
shortest_alternative<A,B> boost::spirit::shortest_parser_gen::generate(A const & left,B const & right)
```

AST · строки 402–405

```
404 Возвращает shortest_alternative<A, B>(left, right)
```

<a id="sym-1746806"></a>

## boost::spirit::shortest_parser_gen::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/directives.hpp, строка 409 · function

```
impl::to_shortest_alternative<alternative<A,B>>::result_t boost::spirit::shortest_parser_gen::operator [](alternative<A,B> const & alt) const
```

AST · строки 409–413

```
411 Возвращает impl::to_shortest_alternative<alternative<A, B> >:: convert(alt)
```

<a id="sym-1746807"></a>

## boost::spirit::min_bounded::min_bounded

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/directives.hpp, строка 441 · function

```
boost::spirit::min_bounded::min_bounded(ParserT const & p,BoundsT const & min__)
```

AST · строки 441–443

```
442 Инициализирует — : base_t(p) , min_(min__)
443 Пустое тело функции.
```

<a id="sym-1746808"></a>

## boost::spirit::min_bounded::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/directives.hpp, строка 447 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::min_bounded::parse(ScannerT const & scan) const
```

AST · строки 447–454

```
449 Операция — typedef typename parser_result<self_t, ScannerT>::type result_t;
450 Объявляет — result_t hit = this->subject().parse(scan);
451 Если (hit.has_valid_attribute() && hit.value() < min_)
452   Возвращает scan.no_match()
453 Возвращает hit
```

<a id="sym-1746809"></a>

## boost::spirit::min_bounded_gen::min_bounded_gen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/directives.hpp, строка 462 · function

```
boost::spirit::min_bounded_gen::min_bounded_gen(BoundsT const & min__)
```

AST · строки 462–463

```
463 Инициализирует — : min_(min__)
463 Пустое тело функции.
```

<a id="sym-1746810"></a>

## boost::spirit::min_bounded_gen::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/directives.hpp, строка 467 · function

```
min_bounded<DerivedT,BoundsT> boost::spirit::min_bounded_gen::operator [](parser<DerivedT> const & p) const
```

AST · строки 467–468

```
468 Возвращает min_bounded<DerivedT, BoundsT>(p.derived(), min_)
```

<a id="sym-1746811"></a>

## boost::spirit::min_limit_d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/directives.hpp, строка 475 · function

```
min_bounded_gen<BoundsT> boost::spirit::min_limit_d(BoundsT const & min_)
```

AST · строки 475–476

```
476 Возвращает min_bounded_gen<BoundsT>(min_)
```

<a id="sym-1746812"></a>

## boost::spirit::max_bounded::max_bounded

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/directives.hpp, строка 501 · function

```
boost::spirit::max_bounded::max_bounded(ParserT const & p,BoundsT const & max__)
```

AST · строки 501–503

```
502 Инициализирует — : base_t(p) , max_(max__)
503 Пустое тело функции.
```

<a id="sym-1746813"></a>

## boost::spirit::max_bounded::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/directives.hpp, строка 507 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::max_bounded::parse(ScannerT const & scan) const
```

AST · строки 507–514

```
509 Операция — typedef typename parser_result<self_t, ScannerT>::type result_t;
510 Объявляет — result_t hit = this->subject().parse(scan);
511 Если (hit.has_valid_attribute() && hit.value() > max_)
512   Возвращает scan.no_match()
513 Возвращает hit
```

<a id="sym-1746814"></a>

## boost::spirit::max_bounded_gen::max_bounded_gen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/directives.hpp, строка 522 · function

```
boost::spirit::max_bounded_gen::max_bounded_gen(BoundsT const & max__)
```

AST · строки 522–523

```
523 Инициализирует — : max_(max__)
523 Пустое тело функции.
```

<a id="sym-1746815"></a>

## boost::spirit::max_bounded_gen::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/directives.hpp, строка 527 · function

```
max_bounded<DerivedT,BoundsT> boost::spirit::max_bounded_gen::operator [](parser<DerivedT> const & p) const
```

AST · строки 527–528

```
528 Возвращает max_bounded<DerivedT, BoundsT>(p.derived(), max_)
```

<a id="sym-1746816"></a>

## boost::spirit::max_limit_d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/directives.hpp, строка 536 · function

```
max_bounded_gen<BoundsT> boost::spirit::max_limit_d(BoundsT const & max_)
```

AST · строки 536–537

```
537 Возвращает max_bounded_gen<BoundsT>(max_)
```

<a id="sym-1746817"></a>

## boost::spirit::bounded::bounded

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/directives.hpp, строка 562 · function

```
boost::spirit::bounded::bounded(ParserT const & p,BoundsT const & min__,BoundsT const & max__)
```

AST · строки 562–565

```
563 Инициализирует — : base_t(p) , min_(min__) , max_(max__)
565 Пустое тело функции.
```

<a id="sym-1746818"></a>

## boost::spirit::bounded::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/directives.hpp, строка 569 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::bounded::parse(ScannerT const & scan) const
```

AST · строки 569–577

```
571 Операция — typedef typename parser_result<self_t, ScannerT>::type result_t;
572 Объявляет — result_t hit = this->subject().parse(scan);
573 Если (hit.has_valid_attribute() && (hit.value() < min_ || hit.value() > max_))
575   Возвращает scan.no_match()
576 Возвращает hit
```

<a id="sym-1746819"></a>

## boost::spirit::bounded_gen::bounded_gen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/directives.hpp, строка 585 · function

```
boost::spirit::bounded_gen::bounded_gen(BoundsT const & min__,BoundsT const & max__)
```

AST · строки 585–587

```
586 Инициализирует — : min_(min__) , max_(max__)
587 Пустое тело функции.
```

<a id="sym-1746820"></a>

## boost::spirit::bounded_gen::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/directives.hpp, строка 591 · function

```
bounded<DerivedT,BoundsT> boost::spirit::bounded_gen::operator [](parser<DerivedT> const & p) const
```

AST · строки 591–592

```
592 Возвращает bounded<DerivedT, BoundsT>(p.derived(), min_, max_)
```

<a id="sym-1746821"></a>

## boost::spirit::limit_d

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/directives.hpp, строка 599 · function

```
bounded_gen<BoundsT> boost::spirit::limit_d(BoundsT const & min_,BoundsT const & max_)
```

AST · строки 599–600

```
600 Возвращает bounded_gen<BoundsT>(min_, max_)
```

<a id="sym-1746822"></a>

## boost::spirit::condition_parser::condition_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/epsilon.hpp, строка 48 · function

```
boost::spirit::condition_parser::condition_parser(CondT const & cond_)
```

AST · строки 48–48

```
48 Инициализирует — : cond(cond_)
48 Пустое тело функции.
```

<a id="sym-1746823"></a>

## boost::spirit::condition_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/epsilon.hpp, строка 52 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::condition_parser::parse(ScannerT const & scan) const
```

AST · строки 52–58

```
54 Если (positive_ == bool(cond()))
55   Возвращает scan.empty_match()
56 Иначе
57   Возвращает scan.no_match()
```

<a id="sym-1746824"></a>

## boost::spirit::condition_parser::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/epsilon.hpp, строка 61 · function

```
condition_parser<CondT,!positive_> boost::spirit::condition_parser::negate() const
```

AST · строки 61–62

```
62 Возвращает condition_parser<CondT, !positive_>(cond)
```

<a id="sym-1746825"></a>

## boost::spirit::operator ~

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/epsilon.hpp, строка 76 · function

```
condition_parser<CondT,false> boost::spirit::operator ~(condition_parser<CondT,true> const & p)
```

Возвращает результат p.negate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–77

```
77 Возвращает p.negate()
```

<a id="sym-1746826"></a>

## boost::spirit::operator ~

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/epsilon.hpp, строка 81 · function

```
condition_parser<CondT,true> boost::spirit::operator ~(condition_parser<CondT,false> const & p)
```

Возвращает результат p.negate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–82

```
82 Возвращает p.negate()
```

<a id="sym-1746827"></a>

## boost::spirit::operator ~

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/epsilon.hpp, строка 86 · function

```
condition_parser<CondT,!positive> boost::spirit::operator ~(condition_parser<CondT,positive> const & p)
```

Возвращает результат p.negate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–87

```
87 Возвращает p.negate()
```

<a id="sym-1746828"></a>

## boost::spirit::empty_match_parser::empty_match_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/epsilon.hpp, строка 116 · function

```
boost::spirit::empty_match_parser::empty_match_parser(SubjectT const & p)
```

AST · строки 116–116

```
116 Инициализирует — : base_t(p)
116 Пустое тело функции.
```

<a id="sym-1746829"></a>

## boost::spirit::empty_match_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/epsilon.hpp, строка 124 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::empty_match_parser::parse(ScannerT const & scan) const
```

AST · строки 124–142

```
126 Объявляет — typename ScannerT::iterator_t save(scan.first);
128 Операция — typedef typename no_actions_scanner<ScannerT>::policies_t policies_t;
131 Объявляет — bool matches = this->subject().parse( scan.change_policies(policies_t(scan)));
133 Если (matches)
135   Записывает в scan.first значение save
136   Возвращает scan.empty_match()
138 Иначе
140   Возвращает scan.no_match()
```

<a id="sym-1746830"></a>

## boost::spirit::empty_match_parser::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/epsilon.hpp, строка 145 · function

```
negated_empty_match_parser<SubjectT> boost::spirit::empty_match_parser::negate() const
```

AST · строки 145–146

```
146 Возвращает negated_empty_match_parser<SubjectT>(this->subject())
```

<a id="sym-1746831"></a>

## boost::spirit::negated_empty_match_parser::negated_empty_match_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/epsilon.hpp, строка 158 · function

```
boost::spirit::negated_empty_match_parser::negated_empty_match_parser(SubjectT const & p)
```

AST · строки 158–158

```
158 Инициализирует — : base_t(p)
158 Пустое тело функции.
```

<a id="sym-1746832"></a>

## boost::spirit::negated_empty_match_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/epsilon.hpp, строка 166 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::negated_empty_match_parser::parse(ScannerT const & scan) const
```

AST · строки 166–184

```
168 Объявляет — typename ScannerT::iterator_t save(scan.first);
170 Операция — typedef typename no_actions_scanner<ScannerT>::policies_t policies_t;
173 Объявляет — bool matches = this->subject().parse( scan.change_policies(policies_t(scan)));
175 Если (!matches)
177   Записывает в scan.first значение save
178   Возвращает scan.empty_match()
180 Иначе
182   Возвращает scan.no_match()
```

<a id="sym-1746833"></a>

## boost::spirit::negated_empty_match_parser::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/epsilon.hpp, строка 187 · function

```
empty_match_parser<SubjectT> boost::spirit::negated_empty_match_parser::negate() const
```

AST · строки 187–188

```
188 Возвращает empty_match_parser<SubjectT>(this->subject())
```

<a id="sym-1746834"></a>

## boost::spirit::empty_match_parser_gen::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/epsilon.hpp, строка 199 · function

```
empty_match_parser<SubjectT> boost::spirit::empty_match_parser_gen::generate(parser<SubjectT> const & subject)
```

AST · строки 199–200

```
200 Возвращает empty_match_parser<SubjectT>(subject.derived())
```

<a id="sym-1746835"></a>

## boost::spirit::negated_empty_match_parser_gen::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/epsilon.hpp, строка 211 · function

```
negated_empty_match_parser<SubjectT> boost::spirit::negated_empty_match_parser_gen::generate(parser<SubjectT> const & subject)
```

AST · строки 211–212

```
212 Возвращает negated_empty_match_parser<SubjectT>(subject.derived())
```

<a id="sym-1746836"></a>

## boost::spirit::operator ~

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/epsilon.hpp, строка 218 · function

```
negated_empty_match_parser<SubjectT> boost::spirit::operator ~(empty_match_parser<SubjectT> const & p)
```

Возвращает результат p.negate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–219

```
219 Возвращает p.negate()
```

<a id="sym-1746837"></a>

## boost::spirit::operator ~

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/epsilon.hpp, строка 223 · function

```
empty_match_parser<SubjectT> boost::spirit::operator ~(negated_empty_match_parser<SubjectT> const & p)
```

Возвращает результат p.negate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–224

```
224 Возвращает p.negate()
```

<a id="sym-1746838"></a>

## boost::spirit::epsilon_parser::epsilon_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/epsilon.hpp, строка 257 · function

```
boost::spirit::epsilon_parser::epsilon_parser()
```

AST · строки 257–257

```
257 Пустое тело функции.
```

<a id="sym-1746839"></a>

## boost::spirit::epsilon_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/epsilon.hpp, строка 261 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::epsilon_parser::parse(ScannerT const & scan) const
```

Возвращает результат scan.empty_match без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–262

```
262 Возвращает scan.empty_match()
```

<a id="sym-1746840"></a>

## boost::spirit::epsilon_parser::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/epsilon.hpp, строка 266 · function

```
impl::epsilon_selector<SubjectT>::type boost::spirit::epsilon_parser::operator ()(SubjectT const & subject) const
```

AST · строки 266–270

```
268 Операция — typedef typename impl::epsilon_selector<SubjectT>::type result_t;
269 Возвращает result_t(subject)
```

<a id="sym-1746841"></a>

## boost::spirit::exclusive_or::exclusive_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/exclusive_or.hpp, строка 48 · function

```
boost::spirit::exclusive_or::exclusive_or(A const & a,B const & b)
```

AST · строки 48–49

```
49 Инициализирует — : base_t(a, b)
49 Пустое тело функции.
```

<a id="sym-1746842"></a>

## boost::spirit::exclusive_or::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/exclusive_or.hpp, строка 53 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::exclusive_or::parse(ScannerT const & scan) const
```

AST · строки 53–71

```
55 Операция — typedef typename parser_result<self_t, ScannerT>::type result_t;
56 Операция — typedef typename ScannerT::iterator_t iterator_t;
58 Объявляет — iterator_t save = scan.first;
59 Объявляет — result_t l = this->left().parse(scan);
60 Вызывает std::swap(save, scan.first)
61 Объявляет — result_t r = this->right().parse(scan);
63 Если (l ? !bool(r) : bool(r))
65   Если (l)
66     Записывает в scan.first значение save
67   Возвращает l ? l : r
70 Возвращает scan.no_match()
```

<a id="sym-1746843"></a>

## boost::spirit::exclusive_or_parser_gen::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/exclusive_or.hpp, строка 92 · function

```
exclusive_or<typename as_parser<A>::type,typename as_parser<B>::type> boost::spirit::exclusive_or_parser_gen::generate(A const & a,B const & b)
```

AST с фрагментами · строки 92–97

```
94 Возвращает exclusive_or<BOOST_DEDUCED_TYPENAME as_parser<A>::type, BOOST_DEDUCED_TYPENAME as_parser<B>::type> (as_parser<A>::convert(a), as_parser<B>::convert(b))
```

<a id="sym-1746844"></a>

## boost::spirit::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/exclusive_or.hpp, строка 102 · prototype

```
exclusive_or<A,B> boost::spirit::operator ^(parser<A> const & a,parser<B> const & b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1746845"></a>

## boost::spirit::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/exclusive_or.hpp, строка 106 · prototype

```
exclusive_or<A,chlit<char>> boost::spirit::operator ^(parser<A> const & a,char b)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746884)

<a id="sym-1746846"></a>

## boost::spirit::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/exclusive_or.hpp, строка 110 · prototype

```
exclusive_or<chlit<char>,B> boost::spirit::operator ^(char a,parser<B> const & b)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746885)

<a id="sym-1746847"></a>

## boost::spirit::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/exclusive_or.hpp, строка 114 · prototype

```
exclusive_or<A,strlit<char const * >> boost::spirit::operator ^(parser<A> const & a,char const * b)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746886)

<a id="sym-1746848"></a>

## boost::spirit::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/exclusive_or.hpp, строка 118 · prototype

```
exclusive_or<strlit<char const * >,B> boost::spirit::operator ^(char const * a,parser<B> const & b)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746887)

<a id="sym-1746849"></a>

## boost::spirit::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/exclusive_or.hpp, строка 122 · prototype

```
exclusive_or<A,chlit<wchar_t>> boost::spirit::operator ^(parser<A> const & a,wchar_t b)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746888)

<a id="sym-1746850"></a>

## boost::spirit::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/exclusive_or.hpp, строка 126 · prototype

```
exclusive_or<chlit<wchar_t>,B> boost::spirit::operator ^(wchar_t a,parser<B> const & b)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746889)

<a id="sym-1746851"></a>

## boost::spirit::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/exclusive_or.hpp, строка 130 · prototype

```
exclusive_or<A,strlit<wchar_t const * >> boost::spirit::operator ^(parser<A> const & a,wchar_t const * b)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746890)

<a id="sym-1746852"></a>

## boost::spirit::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/exclusive_or.hpp, строка 134 · prototype

```
exclusive_or<strlit<wchar_t const * >,B> boost::spirit::operator ^(wchar_t const * a,parser<B> const & b)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746891)

<a id="sym-1746853"></a>

## boost::spirit::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/alternative.ipp, строка 25 · function

```
BOOST_SPIRIT_CLASSIC_NAMESPACE_BEGIN alternative<A,B> boost::spirit::operator |(parser<A> const & a,parser<B> const & b)
```

AST · строки 25–28

```
27 Возвращает alternative<A, B>(a.derived(), b.derived())
```

<a id="sym-1746854"></a>

## boost::spirit::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/alternative.ipp, строка 32 · function

```
alternative<A,chlit<char>> boost::spirit::operator |(parser<A> const & a,char b)
```

AST · строки 32–35

```
34 Возвращает alternative<A, chlit<char> >(a.derived(), b)
```

<a id="sym-1746855"></a>

## boost::spirit::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/alternative.ipp, строка 39 · function

```
alternative<chlit<char>,B> boost::spirit::operator |(char a,parser<B> const & b)
```

AST · строки 39–42

```
41 Возвращает alternative<chlit<char>, B>(a, b.derived())
```

<a id="sym-1746856"></a>

## boost::spirit::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/alternative.ipp, строка 46 · function

```
alternative<A,strlit<char const * >> boost::spirit::operator |(parser<A> const & a,char const * b)
```

AST · строки 46–49

```
48 Возвращает alternative<A, strlit<char const*> >(a.derived(), b)
```

<a id="sym-1746857"></a>

## boost::spirit::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/alternative.ipp, строка 53 · function

```
alternative<strlit<char const * >,B> boost::spirit::operator |(char const * a,parser<B> const & b)
```

AST · строки 53–56

```
55 Возвращает alternative<strlit<char const*>, B>(a, b.derived())
```

<a id="sym-1746858"></a>

## boost::spirit::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/alternative.ipp, строка 60 · function

```
alternative<A,chlit<wchar_t>> boost::spirit::operator |(parser<A> const & a,wchar_t b)
```

AST · строки 60–63

```
62 Возвращает alternative<A, chlit<wchar_t> >(a.derived(), b)
```

<a id="sym-1746859"></a>

## boost::spirit::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/alternative.ipp, строка 67 · function

```
alternative<chlit<wchar_t>,B> boost::spirit::operator |(wchar_t a,parser<B> const & b)
```

AST · строки 67–70

```
69 Возвращает alternative<chlit<wchar_t>, B>(a, b.derived())
```

<a id="sym-1746860"></a>

## boost::spirit::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/alternative.ipp, строка 74 · function

```
alternative<A,strlit<wchar_t const * >> boost::spirit::operator |(parser<A> const & a,wchar_t const * b)
```

AST · строки 74–77

```
76 Возвращает alternative<A, strlit<wchar_t const*> >(a.derived(), b)
```

<a id="sym-1746861"></a>

## boost::spirit::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/alternative.ipp, строка 81 · function

```
alternative<strlit<wchar_t const * >,B> boost::spirit::operator |(wchar_t const * a,parser<B> const & b)
```

AST · строки 81–84

```
83 Возвращает alternative<strlit<wchar_t const*>, B>(a, b.derived())
```

<a id="sym-1746862"></a>

## boost::spirit::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/difference.ipp, строка 25 · function

```
BOOST_SPIRIT_CLASSIC_NAMESPACE_BEGIN difference<A,B> boost::spirit::operator -(parser<A> const & a,parser<B> const & b)
```

AST · строки 25–28

```
27 Возвращает difference<A, B>(a.derived(), b.derived())
```

<a id="sym-1746863"></a>

## boost::spirit::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/difference.ipp, строка 32 · function

```
difference<A,chlit<char>> boost::spirit::operator -(parser<A> const & a,char b)
```

AST · строки 32–35

```
34 Возвращает difference<A, chlit<char> >(a.derived(), b)
```

<a id="sym-1746864"></a>

## boost::spirit::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/difference.ipp, строка 39 · function

```
difference<chlit<char>,B> boost::spirit::operator -(char a,parser<B> const & b)
```

AST · строки 39–42

```
41 Возвращает difference<chlit<char>, B>(a, b.derived())
```

<a id="sym-1746865"></a>

## boost::spirit::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/difference.ipp, строка 46 · function

```
difference<A,strlit<char const * >> boost::spirit::operator -(parser<A> const & a,char const * b)
```

AST · строки 46–49

```
48 Возвращает difference<A, strlit<char const*> >(a.derived(), b)
```

<a id="sym-1746866"></a>

## boost::spirit::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/difference.ipp, строка 53 · function

```
difference<strlit<char const * >,B> boost::spirit::operator -(char const * a,parser<B> const & b)
```

AST · строки 53–56

```
55 Возвращает difference<strlit<char const*>, B>(a, b.derived())
```

<a id="sym-1746867"></a>

## boost::spirit::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/difference.ipp, строка 60 · function

```
difference<A,chlit<wchar_t>> boost::spirit::operator -(parser<A> const & a,wchar_t b)
```

AST · строки 60–63

```
62 Возвращает difference<A, chlit<wchar_t> >(a.derived(), b)
```

<a id="sym-1746868"></a>

## boost::spirit::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/difference.ipp, строка 67 · function

```
difference<chlit<wchar_t>,B> boost::spirit::operator -(wchar_t a,parser<B> const & b)
```

AST · строки 67–70

```
69 Возвращает difference<chlit<wchar_t>, B>(a, b.derived())
```

<a id="sym-1746869"></a>

## boost::spirit::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/difference.ipp, строка 74 · function

```
difference<A,strlit<wchar_t const * >> boost::spirit::operator -(parser<A> const & a,wchar_t const * b)
```

AST · строки 74–77

```
76 Возвращает difference<A, strlit<wchar_t const*> >(a.derived(), b)
```

<a id="sym-1746870"></a>

## boost::spirit::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/difference.ipp, строка 81 · function

```
difference<strlit<wchar_t const * >,B> boost::spirit::operator -(wchar_t const * a,parser<B> const & b)
```

AST · строки 81–84

```
83 Возвращает difference<strlit<wchar_t const*>, B>(a, b.derived())
```

<a id="sym-1746871"></a>

## boost::spirit::impl::contiguous_parser_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/directives.ipp, строка 41 · function

```
RT boost::spirit::impl::contiguous_parser_parse(ST const & s,ScannerT const & scan,skipper_iteration_policy<BaseT> const &)
```

AST с фрагментами · строки 41–57

```
46 Операция — typedef scanner_policies< no_skipper_iteration_policy< BOOST_DEDUCED_TYPENAME ScannerT::iteration_policy_t>, BOOST_DEDUCED_TYPENAME ScannerT::match_policy_t, BOOST_DEDUCED_TYPENAME ScannerT::action_policy_t > policies_t;
53 Вызывает scan.skip(scan)
54 Объявляет — RT hit = s.parse(scan.change_policies(policies_t(scan)));
56 Возвращает hit
```

<a id="sym-1746872"></a>

## boost::spirit::impl::contiguous_parser_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/directives.ipp, строка 61 · function

```
RT boost::spirit::impl::contiguous_parser_parse(ST const & s,ScannerT const & scan,no_skipper_iteration_policy<BaseT> const &)
```

Возвращает результат s.parse с аргументами scan. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–67

```
66 Возвращает s.parse(scan)
```

<a id="sym-1746873"></a>

## boost::spirit::impl::contiguous_parser_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/directives.ipp, строка 71 · function

```
RT boost::spirit::impl::contiguous_parser_parse(ST const & s,ScannerT const & scan,iteration_policy const &)
```

Возвращает результат s.parse с аргументами scan. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–77

```
76 Возвращает s.parse(scan)
```

<a id="sym-1746874"></a>

## boost::spirit::impl::implicit_lexeme_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/directives.ipp, строка 85 · function

```
RT boost::spirit::impl::implicit_lexeme_parse(ParserT const & p,ScannerT const & scan,skipper_iteration_policy<BaseT> const &)
```

AST с фрагментами · строки 85–101

```
90 Операция — typedef scanner_policies< no_skipper_iteration_policy< BOOST_DEDUCED_TYPENAME ScannerT::iteration_policy_t>, BOOST_DEDUCED_TYPENAME ScannerT::match_policy_t, BOOST_DEDUCED_TYPENAME ScannerT::action_policy_t > policies_t;
97 Вызывает scan.skip(scan)
98 Объявляет — RT hit = p.parse_main(scan.change_policies(policies_t(scan)));
100 Возвращает hit
```

<a id="sym-1746875"></a>

## boost::spirit::impl::implicit_lexeme_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/directives.ipp, строка 109 · function

```
RT boost::spirit::impl::implicit_lexeme_parse(ParserT const & p,ScannerT const & scan,no_skipper_iteration_policy<BaseT> const &)
```

Возвращает результат p.parse_main с аргументами scan. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–115

```
114 Возвращает p.parse_main(scan)
```

<a id="sym-1746876"></a>

## boost::spirit::impl::implicit_lexeme_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/directives.ipp, строка 119 · function

```
RT boost::spirit::impl::implicit_lexeme_parse(ParserT const & p,ScannerT const & scan,iteration_policy const &)
```

Возвращает результат p.parse_main с аргументами scan. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–125

```
124 Возвращает p.parse_main(scan)
```

<a id="sym-1746877"></a>

## boost::spirit::impl::inhibit_case_parser_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/directives.ipp, строка 129 · function

```
RT boost::spirit::impl::inhibit_case_parser_parse(ST const & s,ScannerT const & scan,iteration_policy const &)
```

AST с фрагментами · строки 129–142

```
134 Операция — typedef scanner_policies< inhibit_case_iteration_policy< BOOST_DEDUCED_TYPENAME ScannerT::iteration_policy_t>, BOOST_DEDUCED_TYPENAME ScannerT::match_policy_t, BOOST_DEDUCED_TYPENAME ScannerT::action_policy_t > policies_t;
141 Возвращает s.parse(scan.change_policies(policies_t(scan)))
```

<a id="sym-1746878"></a>

## boost::spirit::impl::inhibit_case_parser_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/directives.ipp, строка 146 · function

```
RT boost::spirit::impl::inhibit_case_parser_parse(ST const & s,ScannerT const & scan,inhibit_case_iteration_policy<BaseT> const &)
```

Возвращает результат s.parse с аргументами scan. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–152

```
151 Возвращает s.parse(scan)
```

<a id="sym-1746879"></a>

## boost::spirit::impl::to_longest_alternative::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/directives.ipp, строка 159 · function

```
result_t const & boost::spirit::impl::to_longest_alternative::convert(T const & a)
```

AST · строки 159–160

```
160 Возвращает a
```

<a id="sym-1746880"></a>

## boost::spirit::impl::to_longest_alternative::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/directives.ipp, строка 171 · function

```
result_t boost::spirit::impl::to_longest_alternative::convert(alternative<A,B> const & alt)
```

AST · строки 171–176

```
173 Возвращает result_t( to_longest_alternative<A>::convert(alt.left()), to_longest_alternative<B>::convert(alt.right()))
```

<a id="sym-1746881"></a>

## boost::spirit::impl::to_shortest_alternative::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/directives.ipp, строка 184 · function

```
result_t const & boost::spirit::impl::to_shortest_alternative::convert(T const & a)
```

AST · строки 184–185

```
185 Возвращает a
```

<a id="sym-1746882"></a>

## boost::spirit::impl::to_shortest_alternative::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/directives.ipp, строка 196 · function

```
result_t boost::spirit::impl::to_shortest_alternative::convert(alternative<A,B> const & alt)
```

AST · строки 196–201

```
198 Возвращает result_t( to_shortest_alternative<A>::convert(alt.left()), to_shortest_alternative<B>::convert(alt.right()))
```

<a id="sym-1746883"></a>

## boost::spirit::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/exclusive_or.ipp, строка 25 · function

```
BOOST_SPIRIT_CLASSIC_NAMESPACE_BEGIN exclusive_or<A,B> boost::spirit::operator ^(parser<A> const & a,parser<B> const & b)
```

AST · строки 25–28

```
27 Возвращает exclusive_or<A, B>(a.derived(), b.derived())
```

<a id="sym-1746884"></a>

## boost::spirit::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/exclusive_or.ipp, строка 32 · function

```
exclusive_or<A,chlit<char>> boost::spirit::operator ^(parser<A> const & a,char b)
```

AST · строки 32–35

```
34 Возвращает exclusive_or<A, chlit<char> >(a.derived(), b)
```

<a id="sym-1746885"></a>

## boost::spirit::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/exclusive_or.ipp, строка 39 · function

```
exclusive_or<chlit<char>,B> boost::spirit::operator ^(char a,parser<B> const & b)
```

AST · строки 39–42

```
41 Возвращает exclusive_or<chlit<char>, B>(a, b.derived())
```

<a id="sym-1746886"></a>

## boost::spirit::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/exclusive_or.ipp, строка 46 · function

```
exclusive_or<A,strlit<char const * >> boost::spirit::operator ^(parser<A> const & a,char const * b)
```

AST · строки 46–49

```
48 Возвращает exclusive_or<A, strlit<char const*> >(a.derived(), b)
```

<a id="sym-1746887"></a>

## boost::spirit::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/exclusive_or.ipp, строка 53 · function

```
exclusive_or<strlit<char const * >,B> boost::spirit::operator ^(char const * a,parser<B> const & b)
```

AST · строки 53–56

```
55 Возвращает exclusive_or<strlit<char const*>, B>(a, b.derived())
```

<a id="sym-1746888"></a>

## boost::spirit::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/exclusive_or.ipp, строка 60 · function

```
exclusive_or<A,chlit<wchar_t>> boost::spirit::operator ^(parser<A> const & a,wchar_t b)
```

AST · строки 60–63

```
62 Возвращает exclusive_or<A, chlit<wchar_t> >(a.derived(), b)
```

<a id="sym-1746889"></a>

## boost::spirit::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/exclusive_or.ipp, строка 67 · function

```
exclusive_or<chlit<wchar_t>,B> boost::spirit::operator ^(wchar_t a,parser<B> const & b)
```

AST · строки 67–70

```
69 Возвращает exclusive_or<chlit<wchar_t>, B>(a, b.derived())
```

<a id="sym-1746890"></a>

## boost::spirit::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/exclusive_or.ipp, строка 74 · function

```
exclusive_or<A,strlit<wchar_t const * >> boost::spirit::operator ^(parser<A> const & a,wchar_t const * b)
```

AST · строки 74–77

```
76 Возвращает exclusive_or<A, strlit<wchar_t const*> >(a.derived(), b)
```

<a id="sym-1746891"></a>

## boost::spirit::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/exclusive_or.ipp, строка 81 · function

```
exclusive_or<strlit<wchar_t const * >,B> boost::spirit::operator ^(wchar_t const * a,parser<B> const & b)
```

AST · строки 81–84

```
83 Возвращает exclusive_or<strlit<wchar_t const*>, B>(a, b.derived())
```

<a id="sym-1746892"></a>

## boost::spirit::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/intersection.ipp, строка 25 · function

```
BOOST_SPIRIT_CLASSIC_NAMESPACE_BEGIN intersection<A,B> boost::spirit::operator &(parser<A> const & a,parser<B> const & b)
```

AST · строки 25–28

```
27 Возвращает intersection<A, B>(a.derived(), b.derived())
```

<a id="sym-1746893"></a>

## boost::spirit::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/intersection.ipp, строка 32 · function

```
intersection<A,chlit<char>> boost::spirit::operator &(parser<A> const & a,char b)
```

AST · строки 32–35

```
34 Возвращает intersection<A, chlit<char> >(a.derived(), b)
```

<a id="sym-1746894"></a>

## boost::spirit::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/intersection.ipp, строка 39 · function

```
intersection<chlit<char>,B> boost::spirit::operator &(char a,parser<B> const & b)
```

AST · строки 39–42

```
41 Возвращает intersection<chlit<char>, B>(a, b.derived())
```

<a id="sym-1746895"></a>

## boost::spirit::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/intersection.ipp, строка 46 · function

```
intersection<A,strlit<char const * >> boost::spirit::operator &(parser<A> const & a,char const * b)
```

AST · строки 46–49

```
48 Возвращает intersection<A, strlit<char const*> >(a.derived(), b)
```

<a id="sym-1746896"></a>

## boost::spirit::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/intersection.ipp, строка 53 · function

```
intersection<strlit<char const * >,B> boost::spirit::operator &(char const * a,parser<B> const & b)
```

AST · строки 53–56

```
55 Возвращает intersection<strlit<char const*>, B>(a, b.derived())
```

<a id="sym-1746897"></a>

## boost::spirit::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/intersection.ipp, строка 60 · function

```
intersection<A,chlit<wchar_t>> boost::spirit::operator &(parser<A> const & a,wchar_t b)
```

AST · строки 60–63

```
62 Возвращает intersection<A, chlit<wchar_t> >(a.derived(), b)
```

<a id="sym-1746898"></a>

## boost::spirit::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/intersection.ipp, строка 67 · function

```
intersection<chlit<wchar_t>,B> boost::spirit::operator &(wchar_t a,parser<B> const & b)
```

AST · строки 67–70

```
69 Возвращает intersection<chlit<wchar_t>, B>(a, b.derived())
```

<a id="sym-1746899"></a>

## boost::spirit::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/intersection.ipp, строка 74 · function

```
intersection<A,strlit<wchar_t const * >> boost::spirit::operator &(parser<A> const & a,wchar_t const * b)
```

AST · строки 74–77

```
76 Возвращает intersection<A, strlit<wchar_t const*> >(a.derived(), b)
```

<a id="sym-1746900"></a>

## boost::spirit::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/intersection.ipp, строка 81 · function

```
intersection<strlit<wchar_t const * >,B> boost::spirit::operator &(wchar_t const * a,parser<B> const & b)
```

AST · строки 81–84

```
83 Возвращает intersection<strlit<wchar_t const*>, B>(a, b.derived())
```

<a id="sym-1746901"></a>

## boost::spirit::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/kleene_star.ipp, строка 25 · function

```
BOOST_SPIRIT_CLASSIC_NAMESPACE_BEGIN kleene_star<S> boost::spirit::operator *(parser<S> const & a)
```

AST · строки 25–28

```
27 Возвращает kleene_star<S>(a.derived())
```

<a id="sym-1746902"></a>

## boost::spirit::operator %

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/list.ipp, строка 26 · function

```
BOOST_SPIRIT_CLASSIC_NAMESPACE_BEGIN sequence<A,kleene_star<sequence<B,A>>> boost::spirit::operator %(parser<A> const & a,parser<B> const & b)
```

AST · строки 26–29

```
28 Возвращает a.derived() >> *(b.derived() >> a.derived())
```

<a id="sym-1746903"></a>

## boost::spirit::operator %

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/list.ipp, строка 33 · function

```
sequence<A,kleene_star<sequence<chlit<char>,A>>> boost::spirit::operator %(parser<A> const & a,char b)
```

AST · строки 33–36

```
35 Возвращает a.derived() >> *(b >> a.derived())
```

<a id="sym-1746904"></a>

## boost::spirit::operator %

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/list.ipp, строка 40 · function

```
sequence<chlit<char>,kleene_star<sequence<B,chlit<char>>>> boost::spirit::operator %(char a,parser<B> const & b)
```

AST · строки 40–43

```
42 Возвращает a >> *(b.derived() >> a)
```

<a id="sym-1746905"></a>

## boost::spirit::operator %

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/list.ipp, строка 47 · function

```
sequence<A,kleene_star<sequence<strlit<char const * >,A>>> boost::spirit::operator %(parser<A> const & a,char const * b)
```

AST · строки 47–50

```
49 Возвращает a.derived() >> *(b >> a.derived())
```

<a id="sym-1746906"></a>

## boost::spirit::operator %

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/list.ipp, строка 55 · function

```
sequence<strlit<char const * >,kleene_star<sequence<B,strlit<char const * >>>> boost::spirit::operator %(char const * a,parser<B> const & b)
```

AST · строки 55–58

```
57 Возвращает a >> *(b.derived() >> a)
```

<a id="sym-1746907"></a>

## boost::spirit::operator %

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/list.ipp, строка 62 · function

```
sequence<A,kleene_star<sequence<chlit<wchar_t>,A>>> boost::spirit::operator %(parser<A> const & a,wchar_t b)
```

AST · строки 62–65

```
64 Возвращает a.derived() >> *(b >> a.derived())
```

<a id="sym-1746908"></a>

## boost::spirit::operator %

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/list.ipp, строка 69 · function

```
sequence<chlit<wchar_t>,kleene_star<sequence<B,chlit<wchar_t>>>> boost::spirit::operator %(wchar_t a,parser<B> const & b)
```

AST · строки 69–72

```
71 Возвращает a >> *(b.derived() >> a)
```

<a id="sym-1746909"></a>

## boost::spirit::operator %

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/list.ipp, строка 76 · function

```
sequence<A,kleene_star<sequence<strlit<wchar_t const * >,A>>> boost::spirit::operator %(parser<A> const & a,wchar_t const * b)
```

AST · строки 76–79

```
78 Возвращает a.derived() >> *(b >> a.derived())
```

<a id="sym-1746910"></a>

## boost::spirit::operator %

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/list.ipp, строка 84 · function

```
sequence<strlit<wchar_t const * >,kleene_star<sequence<B,strlit<wchar_t const * >>>> boost::spirit::operator %(wchar_t const * a,parser<B> const & b)
```

AST · строки 84–87

```
86 Возвращает a >> *(b.derived() >> a)
```

<a id="sym-1746911"></a>

## boost::spirit::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/optional.ipp, строка 25 · function

```
BOOST_SPIRIT_CLASSIC_NAMESPACE_BEGIN optional<S> boost::spirit::operator !(parser<S> const & a)
```

AST · строки 25–28

```
27 Возвращает optional<S>(a.derived())
```

<a id="sym-1746912"></a>

## boost::spirit::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/positive.ipp, строка 25 · function

```
BOOST_SPIRIT_CLASSIC_NAMESPACE_BEGIN positive<S> boost::spirit::operator +(parser<S> const & a)
```

AST · строки 25–28

```
27 Возвращает positive<S>(a.derived())
```

<a id="sym-1746913"></a>

## boost::spirit::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/sequence.ipp, строка 25 · function

```
BOOST_SPIRIT_CLASSIC_NAMESPACE_BEGIN sequence<A,B> boost::spirit::operator >>(parser<A> const & a,parser<B> const & b)
```

AST · строки 25–28

```
27 Возвращает sequence<A, B>(a.derived(), b.derived())
```

<a id="sym-1746914"></a>

## boost::spirit::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/sequence.ipp, строка 32 · function

```
sequence<A,chlit<char>> boost::spirit::operator >>(parser<A> const & a,char b)
```

AST · строки 32–35

```
34 Возвращает sequence<A, chlit<char> >(a.derived(), b)
```

<a id="sym-1746915"></a>

## boost::spirit::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/sequence.ipp, строка 39 · function

```
sequence<chlit<char>,B> boost::spirit::operator >>(char a,parser<B> const & b)
```

AST · строки 39–42

```
41 Возвращает sequence<chlit<char>, B>(a, b.derived())
```

<a id="sym-1746916"></a>

## boost::spirit::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/sequence.ipp, строка 46 · function

```
sequence<A,strlit<char const * >> boost::spirit::operator >>(parser<A> const & a,char const * b)
```

AST · строки 46–49

```
48 Возвращает sequence<A, strlit<char const*> >(a.derived(), b)
```

<a id="sym-1746917"></a>

## boost::spirit::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/sequence.ipp, строка 53 · function

```
sequence<strlit<char const * >,B> boost::spirit::operator >>(char const * a,parser<B> const & b)
```

AST · строки 53–56

```
55 Возвращает sequence<strlit<char const*>, B>(a, b.derived())
```

<a id="sym-1746918"></a>

## boost::spirit::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/sequence.ipp, строка 60 · function

```
sequence<A,chlit<wchar_t>> boost::spirit::operator >>(parser<A> const & a,wchar_t b)
```

AST · строки 60–63

```
62 Возвращает sequence<A, chlit<wchar_t> >(a.derived(), b)
```

<a id="sym-1746919"></a>

## boost::spirit::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/sequence.ipp, строка 67 · function

```
sequence<chlit<wchar_t>,B> boost::spirit::operator >>(wchar_t a,parser<B> const & b)
```

AST · строки 67–70

```
69 Возвращает sequence<chlit<wchar_t>, B>(a, b.derived())
```

<a id="sym-1746920"></a>

## boost::spirit::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/sequence.ipp, строка 74 · function

```
sequence<A,strlit<wchar_t const * >> boost::spirit::operator >>(parser<A> const & a,wchar_t const * b)
```

AST · строки 74–77

```
76 Возвращает sequence<A, strlit<wchar_t const*> >(a.derived(), b)
```

<a id="sym-1746921"></a>

## boost::spirit::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/sequence.ipp, строка 81 · function

```
sequence<strlit<wchar_t const * >,B> boost::spirit::operator >>(wchar_t const * a,parser<B> const & b)
```

AST · строки 81–84

```
83 Возвращает sequence<strlit<wchar_t const*>, B>(a, b.derived())
```

<a id="sym-1746922"></a>

## boost::spirit::operator &&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/sequential_and.ipp, строка 25 · function

```
BOOST_SPIRIT_CLASSIC_NAMESPACE_BEGIN sequence<A,B> boost::spirit::operator &&(parser<A> const & a,parser<B> const & b)
```

AST · строки 25–28

```
27 Возвращает sequence<A, B>(a.derived(), b.derived())
```

<a id="sym-1746923"></a>

## boost::spirit::operator &&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/sequential_and.ipp, строка 32 · function

```
sequence<A,chlit<char>> boost::spirit::operator &&(parser<A> const & a,char b)
```

AST · строки 32–35

```
34 Возвращает sequence<A, chlit<char> >(a.derived(), b)
```

<a id="sym-1746924"></a>

## boost::spirit::operator &&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/sequential_and.ipp, строка 39 · function

```
sequence<chlit<char>,B> boost::spirit::operator &&(char a,parser<B> const & b)
```

AST · строки 39–42

```
41 Возвращает sequence<chlit<char>, B>(a, b.derived())
```

<a id="sym-1746925"></a>

## boost::spirit::operator &&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/sequential_and.ipp, строка 46 · function

```
sequence<A,strlit<char const * >> boost::spirit::operator &&(parser<A> const & a,char const * b)
```

AST · строки 46–49

```
48 Возвращает sequence<A, strlit<char const*> >(a.derived(), b)
```

<a id="sym-1746926"></a>

## boost::spirit::operator &&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/sequential_and.ipp, строка 53 · function

```
sequence<strlit<char const * >,B> boost::spirit::operator &&(char const * a,parser<B> const & b)
```

AST · строки 53–56

```
55 Возвращает sequence<strlit<char const*>, B>(a, b.derived())
```

<a id="sym-1746927"></a>

## boost::spirit::operator &&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/sequential_and.ipp, строка 60 · function

```
sequence<A,chlit<wchar_t>> boost::spirit::operator &&(parser<A> const & a,wchar_t b)
```

AST · строки 60–63

```
62 Возвращает sequence<A, chlit<wchar_t> >(a.derived(), b)
```

<a id="sym-1746928"></a>

## boost::spirit::operator &&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/sequential_and.ipp, строка 67 · function

```
sequence<chlit<wchar_t>,B> boost::spirit::operator &&(wchar_t a,parser<B> const & b)
```

AST · строки 67–70

```
69 Возвращает sequence<chlit<wchar_t>, B>(a, b.derived())
```

<a id="sym-1746929"></a>

## boost::spirit::operator &&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/sequential_and.ipp, строка 74 · function

```
sequence<A,strlit<wchar_t const * >> boost::spirit::operator &&(parser<A> const & a,wchar_t const * b)
```

AST · строки 74–77

```
76 Возвращает sequence<A, strlit<wchar_t const*> >(a.derived(), b)
```

<a id="sym-1746930"></a>

## boost::spirit::operator &&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/sequential_and.ipp, строка 81 · function

```
sequence<strlit<wchar_t const * >,B> boost::spirit::operator &&(wchar_t const * a,parser<B> const & b)
```

AST · строки 81–84

```
83 Возвращает sequence<strlit<wchar_t const*>, B>(a, b.derived())
```

<a id="sym-1746931"></a>

## boost::spirit::operator ||

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/sequential_or.ipp, строка 25 · function

```
BOOST_SPIRIT_CLASSIC_NAMESPACE_BEGIN sequential_or<A,B> boost::spirit::operator ||(parser<A> const & a,parser<B> const & b)
```

AST · строки 25–28

```
27 Возвращает sequential_or<A, B>(a.derived(), b.derived())
```

<a id="sym-1746932"></a>

## boost::spirit::operator ||

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/sequential_or.ipp, строка 32 · function

```
sequential_or<A,chlit<char>> boost::spirit::operator ||(parser<A> const & a,char b)
```

AST · строки 32–35

```
34 Возвращает sequential_or<A, chlit<char> >(a.derived(), b)
```

<a id="sym-1746933"></a>

## boost::spirit::operator ||

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/sequential_or.ipp, строка 39 · function

```
sequential_or<chlit<char>,B> boost::spirit::operator ||(char a,parser<B> const & b)
```

AST · строки 39–42

```
41 Возвращает sequential_or<chlit<char>, B>(a, b.derived())
```

<a id="sym-1746934"></a>

## boost::spirit::operator ||

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/sequential_or.ipp, строка 46 · function

```
sequential_or<A,strlit<char const * >> boost::spirit::operator ||(parser<A> const & a,char const * b)
```

AST · строки 46–49

```
48 Возвращает sequential_or<A, strlit<char const*> >(a.derived(), b)
```

<a id="sym-1746935"></a>

## boost::spirit::operator ||

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/sequential_or.ipp, строка 53 · function

```
sequential_or<strlit<char const * >,B> boost::spirit::operator ||(char const * a,parser<B> const & b)
```

AST · строки 53–56

```
55 Возвращает sequential_or<strlit<char const*>, B>(a, b.derived())
```

<a id="sym-1746936"></a>

## boost::spirit::operator ||

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/sequential_or.ipp, строка 60 · function

```
sequential_or<A,chlit<wchar_t>> boost::spirit::operator ||(parser<A> const & a,wchar_t b)
```

AST · строки 60–63

```
62 Возвращает sequential_or<A, chlit<wchar_t> >(a.derived(), b)
```

<a id="sym-1746937"></a>

## boost::spirit::operator ||

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/sequential_or.ipp, строка 67 · function

```
sequential_or<chlit<wchar_t>,B> boost::spirit::operator ||(wchar_t a,parser<B> const & b)
```

AST · строки 67–70

```
69 Возвращает sequential_or<chlit<wchar_t>, B>(a, b.derived())
```

<a id="sym-1746938"></a>

## boost::spirit::operator ||

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/sequential_or.ipp, строка 74 · function

```
sequential_or<A,strlit<wchar_t const * >> boost::spirit::operator ||(parser<A> const & a,wchar_t const * b)
```

AST · строки 74–77

```
76 Возвращает sequential_or<A, strlit<wchar_t const*> >(a.derived(), b)
```

<a id="sym-1746939"></a>

## boost::spirit::operator ||

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/impl/sequential_or.ipp, строка 81 · function

```
sequential_or<strlit<wchar_t const * >,B> boost::spirit::operator ||(wchar_t const * a,parser<B> const & b)
```

AST · строки 81–84

```
83 Возвращает sequential_or<strlit<wchar_t const*>, B>(a, b.derived())
```

<a id="sym-1746940"></a>

## boost::spirit::intersection::intersection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/intersection.hpp, строка 51 · function

```
boost::spirit::intersection::intersection(A const & a,B const & b)
```

AST · строки 51–52

```
52 Инициализирует — : base_t(a, b)
52 Пустое тело функции.
```

<a id="sym-1746941"></a>

## boost::spirit::intersection::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/intersection.hpp, строка 56 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::intersection::parse(ScannerT const & scan) const
```

AST · строки 56–71

```
58 Операция — typedef typename parser_result<self_t, ScannerT>::type result_t;
59 Операция — typedef typename ScannerT::iterator_t iterator_t;
60 Объявляет — iterator_t save = scan.first;
61 Если (result_t hl = this->left().parse(scan))
63   Объявляет — ScannerT bscan(scan.first, scan.first, scan);
64   Записывает в scan.first значение save
65   Объявляет — result_t hr = this->right().parse(bscan);
66   Если (hl.length() == hr.length())
67     Возвращает hl
70 Возвращает scan.no_match()
```

<a id="sym-1746942"></a>

## boost::spirit::intersection_parser_gen::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/intersection.hpp, строка 92 · function

```
intersection<typename as_parser<A>::type,typename as_parser<B>::type> boost::spirit::intersection_parser_gen::generate(A const & a,B const & b)
```

AST с фрагментами · строки 92–97

```
94 Возвращает intersection<BOOST_DEDUCED_TYPENAME as_parser<A>::type, BOOST_DEDUCED_TYPENAME as_parser<B>::type> (as_parser<A>::convert(a), as_parser<B>::convert(b))
```

<a id="sym-1746943"></a>

## boost::spirit::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/intersection.hpp, строка 102 · prototype

```
intersection<A,B> boost::spirit::operator &(parser<A> const & a,parser<B> const & b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1746944"></a>

## boost::spirit::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/intersection.hpp, строка 106 · prototype

```
intersection<A,chlit<char>> boost::spirit::operator &(parser<A> const & a,char b)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746893)

<a id="sym-1746945"></a>

## boost::spirit::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/intersection.hpp, строка 110 · prototype

```
intersection<chlit<char>,B> boost::spirit::operator &(char a,parser<B> const & b)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746894)

<a id="sym-1746946"></a>

## boost::spirit::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/intersection.hpp, строка 114 · prototype

```
intersection<A,strlit<char const * >> boost::spirit::operator &(parser<A> const & a,char const * b)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746895)

<a id="sym-1746947"></a>

## boost::spirit::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/intersection.hpp, строка 118 · prototype

```
intersection<strlit<char const * >,B> boost::spirit::operator &(char const * a,parser<B> const & b)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746896)

<a id="sym-1746948"></a>

## boost::spirit::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/intersection.hpp, строка 122 · prototype

```
intersection<A,chlit<wchar_t>> boost::spirit::operator &(parser<A> const & a,wchar_t b)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746897)

<a id="sym-1746949"></a>

## boost::spirit::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/intersection.hpp, строка 126 · prototype

```
intersection<chlit<wchar_t>,B> boost::spirit::operator &(wchar_t a,parser<B> const & b)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746898)

<a id="sym-1746950"></a>

## boost::spirit::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/intersection.hpp, строка 130 · prototype

```
intersection<A,strlit<wchar_t const * >> boost::spirit::operator &(parser<A> const & a,wchar_t const * b)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746899)

<a id="sym-1746951"></a>

## boost::spirit::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/intersection.hpp, строка 134 · prototype

```
intersection<strlit<wchar_t const * >,B> boost::spirit::operator &(wchar_t const * a,parser<B> const & b)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746900)

<a id="sym-1746952"></a>

## boost::spirit::kleene_star::kleene_star

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/kleene_star.hpp, строка 51 · function

```
boost::spirit::kleene_star::kleene_star(S const & a)
```

AST · строки 51–52

```
52 Инициализирует — : base_t(a)
52 Пустое тело функции.
```

<a id="sym-1746953"></a>

## boost::spirit::kleene_star::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/kleene_star.hpp, строка 56 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::kleene_star::parse(ScannerT const & scan) const
```

AST · строки 56–75

```
58 Операция — typedef typename parser_result<self_t, ScannerT>::type result_t;
59 Операция — typedef typename ScannerT::iterator_t iterator_t;
60 Объявляет — result_t hit = scan.empty_match();
62 Цикл — for (;;)
64   Объявляет — iterator_t save = scan.first;
65   Если (result_t next = this->subject().parse(scan))
67     Вызывает scan.concat_match(hit, next)
69   Иначе
71     Записывает в scan.first значение save
72     Возвращает hit
```

<a id="sym-1746954"></a>

## boost::spirit::kleene_star_parser_gen::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/kleene_star.hpp, строка 92 · function

```
kleene_star<S> boost::spirit::kleene_star_parser_gen::generate(parser<S> const & a)
```

AST · строки 92–95

```
94 Возвращает kleene_star<S>(a.derived())
```

<a id="sym-1746955"></a>

## boost::spirit::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/kleene_star.hpp, строка 101 · prototype

```
kleene_star<S> boost::spirit::operator *(parser<S> const & a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1746956"></a>

## boost::spirit::operator %

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/list.hpp, строка 31 · prototype

```
BOOST_SPIRIT_CLASSIC_NAMESPACE_BEGIN sequence<A,kleene_star<sequence<B,A>>> boost::spirit::operator %(parser<A> const & a,parser<B> const & b)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746902)

<a id="sym-1746957"></a>

## boost::spirit::operator %

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/list.hpp, строка 35 · prototype

```
sequence<A,kleene_star<sequence<chlit<char>,A>>> boost::spirit::operator %(parser<A> const & a,char b)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746903)

<a id="sym-1746958"></a>

## boost::spirit::operator %

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/list.hpp, строка 39 · prototype

```
sequence<chlit<char>,kleene_star<sequence<B,chlit<char>>>> boost::spirit::operator %(char a,parser<B> const & b)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746904)

<a id="sym-1746959"></a>

## boost::spirit::operator %

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/list.hpp, строка 43 · prototype

```
sequence<A,kleene_star<sequence<strlit<char const * >,A>>> boost::spirit::operator %(parser<A> const & a,char const * b)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746905)

<a id="sym-1746960"></a>

## boost::spirit::operator %

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/list.hpp, строка 48 · prototype

```
sequence<strlit<char const * >,kleene_star<sequence<B,strlit<char const * >>>> boost::spirit::operator %(char const * a,parser<B> const & b)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746906)

<a id="sym-1746961"></a>

## boost::spirit::operator %

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/list.hpp, строка 52 · prototype

```
sequence<A,kleene_star<sequence<chlit<wchar_t>,A>>> boost::spirit::operator %(parser<A> const & a,wchar_t b)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746907)

<a id="sym-1746962"></a>

## boost::spirit::operator %

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/list.hpp, строка 56 · prototype

```
sequence<chlit<wchar_t>,kleene_star<sequence<B,chlit<wchar_t>>>> boost::spirit::operator %(wchar_t a,parser<B> const & b)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746908)

<a id="sym-1746963"></a>

## boost::spirit::operator %

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/list.hpp, строка 60 · prototype

```
sequence<A,kleene_star<sequence<strlit<wchar_t const * >,A>>> boost::spirit::operator %(parser<A> const & a,wchar_t const * b)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746909)

<a id="sym-1746964"></a>

## boost::spirit::operator %

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/list.hpp, строка 65 · prototype

```
sequence<strlit<wchar_t const * >,kleene_star<sequence<B,strlit<wchar_t const * >>>> boost::spirit::operator %(wchar_t const * a,parser<B> const & b)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746910)

<a id="sym-1746965"></a>

## boost::spirit::no_actions_action_policy::no_actions_action_policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/no_actions.hpp, строка 29 · function

```
boost::spirit::no_actions_action_policy::no_actions_action_policy()
```

AST · строки 29–31

```
29 Инициализирует — : BaseT()
31 Пустое тело функции.
```

<a id="sym-1746966"></a>

## boost::spirit::no_actions_action_policy::no_actions_action_policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/no_actions.hpp, строка 34 · function

```
boost::spirit::no_actions_action_policy::no_actions_action_policy(PolicyT const & other)
```

AST · строки 34–36

```
34 Инициализирует — : BaseT(other)
36 Пустое тело функции.
```

<a id="sym-1746967"></a>

## boost::spirit::no_actions_action_policy::do_action

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/no_actions.hpp, строка 40 · function

```
void boost::spirit::no_actions_action_policy::do_action(ActorT const &,AttrT &,IteratorT const &,IteratorT const &) const
```

AST · строки 40–45

```
45 Пустое тело функции.
```

<a id="sym-1746968"></a>

## boost::spirit::no_actions_parser::no_actions_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/no_actions.hpp, строка 115 · function

```
boost::spirit::no_actions_parser::no_actions_parser(ParserT const & p)
```

AST · строки 115–117

```
116 Инициализирует — : base_t(p)
117 Пустое тело функции.
```

<a id="sym-1746969"></a>

## boost::spirit::no_actions_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/no_actions.hpp, строка 121 · function

```
result<ScannerT>::type boost::spirit::no_actions_parser::parse(ScannerT const & scan) const
```

AST · строки 121–126

```
123 Операция — typedef typename no_actions_scanner<ScannerT>::policies_t policies_t;
125 Возвращает this->subject().parse(scan.change_policies(policies_t(scan)))
```

<a id="sym-1746970"></a>

## boost::spirit::no_actions_parser_gen::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/no_actions.hpp, строка 142 · function

```
no_actions_parser<ParserT> boost::spirit::no_actions_parser_gen::generate(parser<ParserT> const & subject)
```

AST · строки 142–145

```
144 Возвращает no_actions_parser<ParserT>(subject.derived())
```

<a id="sym-1746971"></a>

## boost::spirit::no_actions_parser_gen::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/no_actions.hpp, строка 149 · function

```
no_actions_parser<ParserT> boost::spirit::no_actions_parser_gen::operator [](parser<ParserT> const & subject) const
```

AST · строки 149–152

```
151 Возвращает no_actions_parser<ParserT>(subject.derived())
```

<a id="sym-1746972"></a>

## boost::spirit::optional::optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/optional.hpp, строка 46 · function

```
boost::spirit::optional::optional(S const & a)
```

AST · строки 46–47

```
47 Инициализирует — : base_t(a)
47 Пустое тело функции.
```

<a id="sym-1746973"></a>

## boost::spirit::optional::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/optional.hpp, строка 51 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::optional::parse(ScannerT const & scan) const
```

AST · строки 51–65

```
53 Операция — typedef typename parser_result<self_t, ScannerT>::type result_t;
54 Операция — typedef typename ScannerT::iterator_t iterator_t;
55 Объявляет — iterator_t save = scan.first;
56 Если (result_t r = this->subject().parse(scan))
58   Возвращает r
60 Иначе
62   Записывает в scan.first значение save
63   Возвращает scan.empty_match()
```

<a id="sym-1746974"></a>

## boost::spirit::optional_parser_gen::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/optional.hpp, строка 78 · function

```
optional<S> boost::spirit::optional_parser_gen::generate(parser<S> const & a)
```

AST · строки 78–81

```
80 Возвращает optional<S>(a.derived())
```

<a id="sym-1746975"></a>

## boost::spirit::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/optional.hpp, строка 86 · prototype

```
optional<S> boost::spirit::operator !(parser<S> const & a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1746976"></a>

## boost::spirit::positive::positive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/positive.hpp, строка 51 · function

```
boost::spirit::positive::positive(S const & a)
```

AST · строки 51–52

```
52 Инициализирует — : base_t(a)
52 Пустое тело функции.
```

<a id="sym-1746977"></a>

## boost::spirit::positive::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/positive.hpp, строка 56 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::positive::parse(ScannerT const & scan) const
```

AST · строки 56–79

```
58 Операция — typedef typename parser_result<self_t, ScannerT>::type result_t;
59 Операция — typedef typename ScannerT::iterator_t iterator_t;
60 Объявляет — result_t hit = this->subject().parse(scan);
62 Если (hit)
64   Цикл — for (;;)
66     Объявляет — iterator_t save = scan.first;
67     Если (result_t next = this->subject().parse(scan))
69       Вызывает scan.concat_match(hit, next)
71     Иначе
73       Записывает в scan.first значение save
74       Выходит из ближайшего цикла или switch — break;
78 Возвращает hit
```

<a id="sym-1746978"></a>

## boost::spirit::positive_parser_gen::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/positive.hpp, строка 96 · function

```
positive<S> boost::spirit::positive_parser_gen::generate(parser<S> const & a)
```

AST · строки 96–99

```
98 Возвращает positive<S>(a.derived())
```

<a id="sym-1746979"></a>

## boost::spirit::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/positive.hpp, строка 104 · prototype

```
positive<S> boost::spirit::operator +(parser<S> const & a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1746980"></a>

## boost::spirit::sequence::sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/sequence.hpp, строка 52 · function

```
boost::spirit::sequence::sequence(A const & a,B const & b)
```

AST · строки 52–53

```
53 Инициализирует — : base_t(a, b)
53 Пустое тело функции.
```

<a id="sym-1746981"></a>

## boost::spirit::sequence::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/sequence.hpp, строка 57 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::sequence::parse(ScannerT const & scan) const
```

AST · строки 57–67

```
59 Операция — typedef typename parser_result<self_t, ScannerT>::type result_t;
60 Если (result_t ma = this->left().parse(scan))
61   Если (result_t mb = this->right().parse(scan))
63     Вызывает scan.concat_match(ma, mb)
64     Возвращает ma
66 Возвращает scan.no_match()
```

<a id="sym-1746982"></a>

## boost::spirit::sequence_parser_gen::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/sequence.hpp, строка 92 · function

```
sequence<typename as_parser<A>::type,typename as_parser<B>::type> boost::spirit::sequence_parser_gen::generate(A const & a,B const & b)
```

AST с фрагментами · строки 92–97

```
94 Возвращает sequence<BOOST_DEDUCED_TYPENAME as_parser<A>::type, BOOST_DEDUCED_TYPENAME as_parser<B>::type> (as_parser<A>::convert(a), as_parser<B>::convert(b))
```

<a id="sym-1746983"></a>

## boost::spirit::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/sequence.hpp, строка 102 · prototype

```
sequence<A,B> boost::spirit::operator >>(parser<A> const & a,parser<B> const & b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1746984"></a>

## boost::spirit::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/sequence.hpp, строка 106 · prototype

```
sequence<A,chlit<char>> boost::spirit::operator >>(parser<A> const & a,char b)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746914)

<a id="sym-1746985"></a>

## boost::spirit::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/sequence.hpp, строка 110 · prototype

```
sequence<chlit<char>,B> boost::spirit::operator >>(char a,parser<B> const & b)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746915)

<a id="sym-1746986"></a>

## boost::spirit::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/sequence.hpp, строка 114 · prototype

```
sequence<A,strlit<char const * >> boost::spirit::operator >>(parser<A> const & a,char const * b)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746916)

<a id="sym-1746987"></a>

## boost::spirit::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/sequence.hpp, строка 118 · prototype

```
sequence<strlit<char const * >,B> boost::spirit::operator >>(char const * a,parser<B> const & b)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746917)

<a id="sym-1746988"></a>

## boost::spirit::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/sequence.hpp, строка 122 · prototype

```
sequence<A,chlit<wchar_t>> boost::spirit::operator >>(parser<A> const & a,wchar_t b)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746918)

<a id="sym-1746989"></a>

## boost::spirit::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/sequence.hpp, строка 126 · prototype

```
sequence<chlit<wchar_t>,B> boost::spirit::operator >>(wchar_t a,parser<B> const & b)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746919)

<a id="sym-1746990"></a>

## boost::spirit::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/sequence.hpp, строка 130 · prototype

```
sequence<A,strlit<wchar_t const * >> boost::spirit::operator >>(parser<A> const & a,wchar_t const * b)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746920)

<a id="sym-1746991"></a>

## boost::spirit::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/sequence.hpp, строка 134 · prototype

```
sequence<strlit<wchar_t const * >,B> boost::spirit::operator >>(wchar_t const * a,parser<B> const & b)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746921)

<a id="sym-1746992"></a>

## boost::spirit::operator &&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/sequential_and.hpp, строка 36 · prototype

```
BOOST_SPIRIT_CLASSIC_NAMESPACE_BEGIN sequence<A,B> boost::spirit::operator &&(parser<A> const & a,parser<B> const & b)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746922)

<a id="sym-1746993"></a>

## boost::spirit::operator &&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/sequential_and.hpp, строка 40 · prototype

```
sequence<A,chlit<char>> boost::spirit::operator &&(parser<A> const & a,char b)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746923)

<a id="sym-1746994"></a>

## boost::spirit::operator &&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/sequential_and.hpp, строка 44 · prototype

```
sequence<chlit<char>,B> boost::spirit::operator &&(char a,parser<B> const & b)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746924)

<a id="sym-1746995"></a>

## boost::spirit::operator &&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/sequential_and.hpp, строка 48 · prototype

```
sequence<A,strlit<char const * >> boost::spirit::operator &&(parser<A> const & a,char const * b)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746925)

<a id="sym-1746996"></a>

## boost::spirit::operator &&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/sequential_and.hpp, строка 52 · prototype

```
sequence<strlit<char const * >,B> boost::spirit::operator &&(char const * a,parser<B> const & b)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746926)

<a id="sym-1746997"></a>

## boost::spirit::operator &&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/sequential_and.hpp, строка 56 · prototype

```
sequence<A,chlit<wchar_t>> boost::spirit::operator &&(parser<A> const & a,wchar_t b)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746927)

<a id="sym-1746998"></a>

## boost::spirit::operator &&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/sequential_and.hpp, строка 60 · prototype

```
sequence<chlit<wchar_t>,B> boost::spirit::operator &&(wchar_t a,parser<B> const & b)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746928)

<a id="sym-1746999"></a>

## boost::spirit::operator &&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/sequential_and.hpp, строка 64 · prototype

```
sequence<A,strlit<wchar_t const * >> boost::spirit::operator &&(parser<A> const & a,wchar_t const * b)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746929)

<a id="sym-1747000"></a>

## boost::spirit::operator &&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/sequential_and.hpp, строка 68 · prototype

```
sequence<strlit<wchar_t const * >,B> boost::spirit::operator &&(wchar_t const * a,parser<B> const & b)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746930)

