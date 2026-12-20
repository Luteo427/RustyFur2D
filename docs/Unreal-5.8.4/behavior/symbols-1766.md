# Записи 1765001–1766000

[По модулям](README.md) · [Предыдущий том](symbols-1765.md) · [Следующий том](symbols-1767.md)

<a id="sym-1765001"></a>

## boost::unordered::node_handle_map::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 2260 · function

```
boost::unordered::node_handle_map::operator bool() const
```

Границы Ctags с фрагментами · строки 2260–2263

```
2262 Возвращает !this->operator!()
```

<a id="sym-1765002"></a>

## boost::unordered::node_handle_map::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 2265 · function

```
bool boost::unordered::node_handle_map::operator !() const
```

Выбирает возвращаемое выражение по условию ptr_. При истинном условии вычисляется 0, при ложном — 1.

AST · строки 2265–2265

```
2265 Возвращает ptr_ ? 0 : 1
```

<a id="sym-1765003"></a>

## boost::unordered::node_handle_map::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 2267 · function

```
BOOST_ATTRIBUTE_NODISCARD bool boost::unordered::node_handle_map::empty() const
```

Выбирает возвращаемое выражение по условию ptr_. При истинном условии вычисляется 0, при ложном — 1.

AST · строки 2267–2270

```
2269 Возвращает ptr_ ? 0 : 1
```

<a id="sym-1765004"></a>

## boost::unordered::node_handle_map::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 2272 · function

```
void boost::unordered::node_handle_map::swap(node_handle_map & n)
```

AST · строки 2272–2288

```
2278 Вызывает BOOST_ASSERT(!alloc_.has_value() || !n.alloc_.has_value() || boost::allocator_propagate_on_container_swap< value_allocator>::type::value || alloc_ == n.alloc_)
2282 Если (boost::allocator_propagate_on_container_swap< value_allocator>::type::value || !alloc_.has_value() || !n.alloc_.has_value())
2285   Вызывает boost::core::invoke_swap(alloc_, n.alloc_)
2287 Вызывает boost::core::invoke_swap(ptr_, n.ptr_)
```

<a id="sym-1765005"></a>

## boost::unordered::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 2292 · function

```
void boost::unordered::swap(node_handle_map<N,K,T,A> & x,node_handle_map<N,K,T,A> & y)
```

Передаёт управление x.swap с аргументами y. Сам вызов записан как отдельная инструкция.

AST · строки 2292–2296

```
2295 Вызывает x.swap(y)
```

<a id="sym-1765006"></a>

## boost::unordered::insert_return_type_map::insert_return_type_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 2305 · function

```
boost::unordered::insert_return_type_map::insert_return_type_map()
```

AST · строки 2305–2305

```
2305 Инициализирует — : position(), inserted(false), node()
2305 Пустое тело функции.
```

<a id="sym-1765007"></a>

## boost::unordered::insert_return_type_map::insert_return_type_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 2306 · prototype

```
boost::unordered::insert_return_type_map::insert_return_type_map(insert_return_type_map const &)
```

Явное объявление · строки 2306–2306

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1765008"></a>

## boost::unordered::insert_return_type_map::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 2307 · prototype

```
insert_return_type_map & boost::unordered::insert_return_type_map::operator =(insert_return_type_map const &)
```

Явное объявление · строки 2307–2307

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1765009"></a>

## boost::unordered::insert_return_type_map::insert_return_type_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 2309 · function

```
boost::unordered::insert_return_type_map::insert_return_type_map(insert_return_type_map && x)
```

AST · строки 2309–2314

```
2310 Инициализирует — : position(x.position), inserted(x.inserted), node(std::move(x.node))
2313 Пустое тело функции.
```

<a id="sym-1765010"></a>

## boost::unordered::insert_return_type_map::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 2316 · function

```
insert_return_type_map & boost::unordered::insert_return_type_map::operator =(insert_return_type_map && x)
```

Границы Ctags · строки 2316–2322

```
2318 Записывает в inserted значение x.inserted
2319 Записывает в position значение x.position
2320 Записывает в node значение std::move(x.node)
2321 Возвращает *this
```

<a id="sym-1765011"></a>

## boost::unordered::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 2326 · function

```
void boost::unordered::swap(insert_return_type_map<Iter,NodeType> & x,insert_return_type_map<Iter,NodeType> & y)
```

AST · строки 2326–2332

```
2329 Вызывает boost::core::invoke_swap(x.node, y.node)
2330 Вызывает boost::core::invoke_swap(x.inserted, y.inserted)
2331 Вызывает boost::core::invoke_swap(x.position, y.position)
```

<a id="sym-1765012"></a>

## boost::serialization::version::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 2339 · prototype

```
boost::serialization::version::BOOST_STATIC_CONSTANT(int,value=1)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1765013"></a>

## boost::serialization::version::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 2345 · prototype

```
boost::serialization::version::BOOST_STATIC_CONSTANT(int,value=1)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1765014"></a>

## boost::unordered::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map_fwd.hpp, строка 32 · prototype

```
bool boost::unordered::operator ==(unordered_map<K,T,H,P,A> const &,unordered_map<K,T,H,P,A> const &)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764939)

<a id="sym-1765015"></a>

## boost::unordered::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map_fwd.hpp, строка 35 · prototype

```
bool boost::unordered::operator !=(unordered_map<K,T,H,P,A> const &,unordered_map<K,T,H,P,A> const &)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764940)

<a id="sym-1765016"></a>

## boost::unordered::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map_fwd.hpp, строка 38 · prototype

```
void boost::unordered::swap(unordered_map<K,T,H,P,A> & m1,unordered_map<K,T,H,P,A> & m2)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764941)

<a id="sym-1765017"></a>

## boost::unordered::erase_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map_fwd.hpp, строка 42 · prototype

```
unordered_map<K,T,H,P,A>::size_type boost::unordered::erase_if(unordered_map<K,T,H,P,A> & c,Predicate pred)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764942)

<a id="sym-1765018"></a>

## boost::unordered::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map_fwd.hpp, строка 51 · prototype

```
bool boost::unordered::operator ==(unordered_multimap<K,T,H,P,A> const &,unordered_multimap<K,T,H,P,A> const &)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764987)

<a id="sym-1765019"></a>

## boost::unordered::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map_fwd.hpp, строка 54 · prototype

```
bool boost::unordered::operator !=(unordered_multimap<K,T,H,P,A> const &,unordered_multimap<K,T,H,P,A> const &)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764988)

<a id="sym-1765020"></a>

## boost::unordered::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map_fwd.hpp, строка 57 · prototype

```
void boost::unordered::swap(unordered_multimap<K,T,H,P,A> & m1,unordered_multimap<K,T,H,P,A> & m2)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764989)

<a id="sym-1765021"></a>

## boost::unordered::erase_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map_fwd.hpp, строка 61 · prototype

```
unordered_multimap<K,T,H,P,A>::size_type boost::unordered::erase_if(unordered_multimap<K,T,H,P,A> & c,Predicate pred)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764990)

<a id="sym-1765022"></a>

## boost::unordered::unordered_node_map::unordered_node_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 91 · function

```
boost::unordered::unordered_node_map::unordered_node_map()
```

AST · строки 91–91

```
91 Инициализирует — : unordered_node_map(0)
91 Пустое тело функции.
```

<a id="sym-1765023"></a>

## boost::unordered::unordered_node_map::unordered_node_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 93 · function

```
boost::unordered::unordered_node_map::unordered_node_map(size_type n,hasher const & h=hasher (),key_equal const & pred=key_equal (),allocator_type const & a=allocator_type ())
```

AST · строки 93–98

```
96 Инициализирует — : table_(n, h, pred, a)
97 Пустое тело функции.
```

<a id="sym-1765024"></a>

## boost::unordered::unordered_node_map::unordered_node_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 100 · function

```
boost::unordered::unordered_node_map::unordered_node_map(size_type n,allocator_type const & a)
```

AST · строки 100–103

```
101 Инициализирует — : unordered_node_map(n, hasher(), key_equal(), a)
102 Пустое тело функции.
```

<a id="sym-1765025"></a>

## boost::unordered::unordered_node_map::unordered_node_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 105 · function

```
boost::unordered::unordered_node_map::unordered_node_map(size_type n,hasher const & h,allocator_type const & a)
```

AST · строки 105–108

```
106 Инициализирует — : unordered_node_map(n, h, key_equal(), a)
107 Пустое тело функции.
```

<a id="sym-1765026"></a>

## boost::unordered::unordered_node_map::unordered_node_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 111 · function

```
boost::unordered::unordered_node_map::unordered_node_map(InputIterator f,InputIterator l,allocator_type const & a)
```

AST · строки 111–115

```
113 Инициализирует — : unordered_node_map(f, l, size_type(0), hasher(), key_equal(), a)
114 Пустое тело функции.
```

<a id="sym-1765027"></a>

## boost::unordered::unordered_node_map::unordered_node_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 117 · function

```
boost::unordered::unordered_node_map::unordered_node_map(allocator_type const & a)
```

AST · строки 117–120

```
118 Инициализирует — : unordered_node_map(0, a)
119 Пустое тело функции.
```

<a id="sym-1765028"></a>

## boost::unordered::unordered_node_map::unordered_node_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 123 · function

```
boost::unordered::unordered_node_map::unordered_node_map(Iterator first,Iterator last,size_type n=0,hasher const & h=hasher (),key_equal const & pred=key_equal (),allocator_type const & a=allocator_type ())
```

AST · строки 123–129

```
126 Инициализирует — : unordered_node_map(n, h, pred, a)
128 Вызывает this->insert(first, last)
```

<a id="sym-1765029"></a>

## boost::unordered::unordered_node_map::unordered_node_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 132 · function

```
boost::unordered::unordered_node_map::unordered_node_map(Iterator first,Iterator last,size_type n,allocator_type const & a)
```

AST · строки 132–136

```
134 Инициализирует — : unordered_node_map(first, last, n, hasher(), key_equal(), a)
135 Пустое тело функции.
```

<a id="sym-1765030"></a>

## boost::unordered::unordered_node_map::unordered_node_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 139 · function

```
boost::unordered::unordered_node_map::unordered_node_map(Iterator first,Iterator last,size_type n,hasher const & h,allocator_type const & a)
```

AST · строки 139–143

```
141 Инициализирует — : unordered_node_map(first, last, n, h, key_equal(), a)
142 Пустое тело функции.
```

<a id="sym-1765031"></a>

## boost::unordered::unordered_node_map::unordered_node_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 145 · function

```
boost::unordered::unordered_node_map::unordered_node_map(unordered_node_map const & other)
```

AST · строки 145–147

```
145 Инициализирует — : table_(other.table_)
146 Пустое тело функции.
```

<a id="sym-1765032"></a>

## boost::unordered::unordered_node_map::unordered_node_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 149 · function

```
boost::unordered::unordered_node_map::unordered_node_map(unordered_node_map const & other,allocator_type const & a)
```

AST · строки 149–153

```
151 Инициализирует — : table_(other.table_, a)
152 Пустое тело функции.
```

<a id="sym-1765033"></a>

## boost::unordered::unordered_node_map::unordered_node_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 155 · function

```
boost::unordered::unordered_node_map::unordered_node_map(unordered_node_map && other)
```

AST · строки 155–159

```
157 Инициализирует — : table_(std::move(other.table_))
158 Пустое тело функции.
```

<a id="sym-1765034"></a>

## boost::unordered::unordered_node_map::unordered_node_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 161 · function

```
boost::unordered::unordered_node_map::unordered_node_map(unordered_node_map && other,allocator_type const & al)
```

AST · строки 161–164

```
162 Инициализирует — : table_(std::move(other.table_), al)
163 Пустое тело функции.
```

<a id="sym-1765035"></a>

## boost::unordered::unordered_node_map::unordered_node_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 166 · function

```
boost::unordered::unordered_node_map::unordered_node_map(std::initializer_list<value_type> ilist,size_type n=0,hasher const & h=hasher (),key_equal const & pred=key_equal (),allocator_type const & a=allocator_type ())
```

AST · строки 166–172

```
170 Инициализирует — : unordered_node_map(ilist.begin(), ilist.end(), n, h, pred, a)
171 Пустое тело функции.
```

<a id="sym-1765036"></a>

## boost::unordered::unordered_node_map::unordered_node_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 174 · function

```
boost::unordered::unordered_node_map::unordered_node_map(std::initializer_list<value_type> il,allocator_type const & a)
```

AST · строки 174–178

```
176 Инициализирует — : unordered_node_map(il, size_type(0), hasher(), key_equal(), a)
177 Пустое тело функции.
```

<a id="sym-1765037"></a>

## boost::unordered::unordered_node_map::unordered_node_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 180 · function

```
boost::unordered::unordered_node_map::unordered_node_map(std::initializer_list<value_type> init,size_type n,allocator_type const & a)
```

AST · строки 180–184

```
182 Инициализирует — : unordered_node_map(init, n, hasher(), key_equal(), a)
183 Пустое тело функции.
```

<a id="sym-1765038"></a>

## boost::unordered::unordered_node_map::unordered_node_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 186 · function

```
boost::unordered::unordered_node_map::unordered_node_map(std::initializer_list<value_type> init,size_type n,hasher const & h,allocator_type const & a)
```

AST · строки 186–190

```
188 Инициализирует — : unordered_node_map(init, n, h, key_equal(), a)
189 Пустое тело функции.
```

<a id="sym-1765039"></a>

## boost::unordered::unordered_node_map::unordered_node_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 193 · function

```
boost::unordered::unordered_node_map::unordered_node_map(concurrent_node_map<Key,T,Hash,KeyEqual,Allocator> && other)
```

AST · строки 193–197

```
195 Инициализирует — : table_(std::move(other.table_))
196 Пустое тело функции.
```

<a id="sym-1765040"></a>

## boost::unordered::unordered_node_map::~unordered_node_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 199 · prototype

```
boost::unordered::unordered_node_map::~unordered_node_map()
```

Явное объявление · строки 199–199

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1765041"></a>

## boost::unordered::unordered_node_map::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 201 · function

```
unordered_node_map & boost::unordered::unordered_node_map::operator =(unordered_node_map const & other)
```

Границы Ctags · строки 201–205

```
203 Записывает в table_ значение other.table_
204 Возвращает *this
```

<a id="sym-1765042"></a>

## boost::unordered::unordered_node_map::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 207 · function

```
unordered_node_map & boost::unordered::unordered_node_map::operator =(unordered_node_map && other)
```

Границы Ctags · строки 207–212

```
210 Записывает в table_ значение std::move(other.table_)
211 Возвращает *this
```

<a id="sym-1765043"></a>

## boost::unordered::unordered_node_map::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 214 · function

```
unordered_node_map & boost::unordered::unordered_node_map::operator =(std::initializer_list<value_type> il)
```

Границы Ctags · строки 214–219

```
216 Вызывает this->clear()
217 Вызывает this->insert(il.begin(), il.end())
218 Возвращает *this
```

<a id="sym-1765044"></a>

## boost::unordered::unordered_node_map::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 221 · function

```
allocator_type boost::unordered::unordered_node_map::get_allocator() const
```

Возвращает результат table_.get_allocator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–224

```
223 Возвращает table_.get_allocator()
```

<a id="sym-1765045"></a>

## boost::unordered::unordered_node_map::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 229 · function

```
iterator boost::unordered::unordered_node_map::begin()
```

Возвращает результат table_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–229

```
229 Возвращает table_.begin()
```

<a id="sym-1765046"></a>

## boost::unordered::unordered_node_map::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 230 · function

```
const_iterator boost::unordered::unordered_node_map::begin() const
```

Возвращает результат table_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–230

```
230 Возвращает table_.begin()
```

<a id="sym-1765047"></a>

## boost::unordered::unordered_node_map::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 231 · function

```
const_iterator boost::unordered::unordered_node_map::cbegin() const
```

Возвращает результат table_.cbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 231–231

```
231 Возвращает table_.cbegin()
```

<a id="sym-1765048"></a>

## boost::unordered::unordered_node_map::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 233 · function

```
iterator boost::unordered::unordered_node_map::end()
```

Возвращает результат table_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–233

```
233 Возвращает table_.end()
```

<a id="sym-1765049"></a>

## boost::unordered::unordered_node_map::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 234 · function

```
const_iterator boost::unordered::unordered_node_map::end() const
```

Возвращает результат table_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–234

```
234 Возвращает table_.end()
```

<a id="sym-1765050"></a>

## boost::unordered::unordered_node_map::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 235 · function

```
const_iterator boost::unordered::unordered_node_map::cend() const
```

Возвращает результат table_.cend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–235

```
235 Возвращает table_.cend()
```

<a id="sym-1765051"></a>

## boost::unordered::unordered_node_map::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 240 · function

```
BOOST_ATTRIBUTE_NODISCARD bool boost::unordered::unordered_node_map::empty() const
```

Возвращает результат table_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–243

```
242 Возвращает table_.empty()
```

<a id="sym-1765052"></a>

## boost::unordered::unordered_node_map::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 245 · function

```
size_type boost::unordered::unordered_node_map::size() const
```

Возвращает результат table_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 245–245

```
245 Возвращает table_.size()
```

<a id="sym-1765053"></a>

## boost::unordered::unordered_node_map::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 247 · function

```
size_type boost::unordered::unordered_node_map::max_size() const
```

Возвращает результат table_.max_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–247

```
247 Возвращает table_.max_size()
```

<a id="sym-1765054"></a>

## boost::unordered::unordered_node_map::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 252 · function

```
void boost::unordered::unordered_node_map::clear()
```

Передаёт управление table_.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 252–252

```
252 Вызывает table_.clear()
```

<a id="sym-1765055"></a>

## boost::unordered::unordered_node_map::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 255 · function

```
decltype(table_.insert (std::forward<Ty> (value))) boost::unordered::unordered_node_map::insert(Ty && value)
```

AST · строки 255–259

```
258 Возвращает table_.insert(std::forward<Ty>(value))
```

<a id="sym-1765056"></a>

## boost::unordered::unordered_node_map::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 261 · function

```
BOOST_FORCEINLINE std::pair<iterator,bool> boost::unordered::unordered_node_map::insert(init_type && value)
```

Границы Ctags · строки 261–264

```
263 Возвращает table_.insert(std::move(value))
```

<a id="sym-1765057"></a>

## boost::unordered::unordered_node_map::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 267 · function

```
decltype(table_.insert (std::forward<Ty> (value)).first) boost::unordered::unordered_node_map::insert(const_iterator,Ty && value)
```

AST · строки 267–271

```
270 Возвращает table_.insert(std::forward<Ty>(value)).first
```

<a id="sym-1765058"></a>

## boost::unordered::unordered_node_map::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 273 · function

```
BOOST_FORCEINLINE iterator boost::unordered::unordered_node_map::insert(const_iterator,init_type && value)
```

AST · строки 273–276

```
275 Возвращает table_.insert(std::move(value)).first
```

<a id="sym-1765059"></a>

## boost::unordered::unordered_node_map::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 279 · function

```
BOOST_FORCEINLINE void boost::unordered::unordered_node_map::insert(InputIterator first,InputIterator last)
```

AST · строки 279–284

```
281 Цикл — for (auto pos = first; pos != last; ++pos)
282   Вызывает table_.emplace(*pos)
```

<a id="sym-1765060"></a>

## boost::unordered::unordered_node_map::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 286 · function

```
void boost::unordered::unordered_node_map::insert(std::initializer_list<value_type> ilist)
```

AST · строки 286–289

```
288 Вызывает this->insert(ilist.begin(), ilist.end())
```

<a id="sym-1765061"></a>

## boost::unordered::unordered_node_map::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 291 · function

```
insert_return_type boost::unordered::unordered_node_map::insert(node_type && nh)
```

AST · строки 291–308

```
293 Операция — using access = detail::foa::node_handle_access;
295 Если (nh.empty())
296   Возвращает {end(), false, node_type{}}
299 Вызывает BOOST_ASSERT(get_allocator() == nh.get_allocator())
301 Объявляет — auto itp = table_.insert(std::move(access::element(nh)));
302 Если (itp.second)
303   Вызывает access::reset(nh)
304   Возвращает {itp.first, true, node_type{}}
305 Иначе
306   Возвращает {itp.first, false, std::move(nh)}
```

<a id="sym-1765062"></a>

## boost::unordered::unordered_node_map::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 310 · function

```
iterator boost::unordered::unordered_node_map::insert(const_iterator,node_type && nh)
```

AST · строки 310–327

```
312 Операция — using access = detail::foa::node_handle_access;
314 Если (nh.empty())
315   Возвращает end()
318 Вызывает BOOST_ASSERT(get_allocator() == nh.get_allocator())
320 Объявляет — auto itp = table_.insert(std::move(access::element(nh)));
321 Если (itp.second)
322   Вызывает access::reset(nh)
323   Возвращает itp.first
324 Иначе
325   Возвращает itp.first
```

<a id="sym-1765063"></a>

## boost::unordered::unordered_node_map::insert_or_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 330 · function

```
std::pair<iterator,bool> boost::unordered::unordered_node_map::insert_or_assign(key_type const & key,M && obj)
```

AST · строки 330–338

```
332 Объявляет — auto ibp = table_.try_emplace(key, std::forward<M>(obj));
333 Если (ibp.second)
334   Возвращает ibp
336 Записывает в ibp.first->second значение std::forward<M>(obj)
337 Возвращает ibp
```

<a id="sym-1765064"></a>

## boost::unordered::unordered_node_map::insert_or_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 341 · function

```
std::pair<iterator,bool> boost::unordered::unordered_node_map::insert_or_assign(key_type && key,M && obj)
```

AST · строки 341–349

```
343 Объявляет — auto ibp = table_.try_emplace(std::move(key), std::forward<M>(obj));
344 Если (ibp.second)
345   Возвращает ibp
347 Записывает в ibp.first->second значение std::forward<M>(obj)
348 Возвращает ibp
```

<a id="sym-1765065"></a>

## boost::unordered::unordered_node_map::insert_or_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 355 · function

```
boost::unordered::unordered_node_map::insert_or_assign(K && k,M && obj)
```

AST · строки 355–363

```
357 Объявляет — auto ibp = table_.try_emplace(std::forward<K>(k), std::forward<M>(obj));
358 Если (ibp.second)
359   Возвращает ibp
361 Записывает в ibp.first->second значение std::forward<M>(obj)
362 Возвращает ibp
```

<a id="sym-1765066"></a>

## boost::unordered::unordered_node_map::insert_or_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 366 · function

```
iterator boost::unordered::unordered_node_map::insert_or_assign(const_iterator,key_type const & key,M && obj)
```

AST · строки 366–369

```
368 Возвращает this->insert_or_assign(key, std::forward<M>(obj)).first
```

<a id="sym-1765067"></a>

## boost::unordered::unordered_node_map::insert_or_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 372 · function

```
iterator boost::unordered::unordered_node_map::insert_or_assign(const_iterator,key_type && key,M && obj)
```

AST · строки 372–376

```
374 Возвращает this->insert_or_assign(std::move(key), std::forward<M>(obj)) .first
```

<a id="sym-1765068"></a>

## boost::unordered::unordered_node_map::insert_or_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 382 · function

```
std::enable_if<boost::unordered::detail::are_transparent<K,hasher,key_equal>::value,iterator>::type boost::unordered::unordered_node_map::insert_or_assign(const_iterator,K && k,M && obj)
```

AST · строки 382–386

```
384 Возвращает this->insert_or_assign(std::forward<K>(k), std::forward<M>(obj)) .first
```

<a id="sym-1765069"></a>

## boost::unordered::unordered_node_map::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 389 · function

```
BOOST_FORCEINLINE std::pair<iterator,bool> boost::unordered::unordered_node_map::emplace(Args &&...args)
```

Границы Ctags · строки 389–392

```
391 Возвращает table_.emplace(std::forward<Args>(args)...)
```

<a id="sym-1765070"></a>

## boost::unordered::unordered_node_map::emplace_hint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 395 · function

```
BOOST_FORCEINLINE iterator boost::unordered::unordered_node_map::emplace_hint(const_iterator,Args &&...args)
```

AST · строки 395–398

```
397 Возвращает table_.emplace(std::forward<Args>(args)...).first
```

<a id="sym-1765071"></a>

## boost::unordered::unordered_node_map::try_emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 401 · function

```
BOOST_FORCEINLINE std::pair<iterator,bool> boost::unordered::unordered_node_map::try_emplace(key_type const & key,Args &&...args)
```

Границы Ctags · строки 401–405

```
404 Возвращает table_.try_emplace(key, std::forward<Args>(args)...)
```

<a id="sym-1765072"></a>

## boost::unordered::unordered_node_map::try_emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 408 · function

```
BOOST_FORCEINLINE std::pair<iterator,bool> boost::unordered::unordered_node_map::try_emplace(key_type && key,Args &&...args)
```

Границы Ctags · строки 408–412

```
411 Возвращает table_.try_emplace(std::move(key), std::forward<Args>(args)...)
```

<a id="sym-1765073"></a>

## boost::unordered::unordered_node_map::try_emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 419 · function

```
boost::unordered::unordered_node_map::try_emplace(K && key,Args &&...args)
```

AST · строки 419–423

```
421 Возвращает table_.try_emplace( std::forward<K>(key), std::forward<Args>(args)...)
```

<a id="sym-1765074"></a>

## boost::unordered::unordered_node_map::try_emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 426 · function

```
BOOST_FORCEINLINE iterator boost::unordered::unordered_node_map::try_emplace(const_iterator,key_type const & key,Args &&...args)
```

AST · строки 426–430

```
429 Возвращает table_.try_emplace(key, std::forward<Args>(args)...).first
```

<a id="sym-1765075"></a>

## boost::unordered::unordered_node_map::try_emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 433 · function

```
BOOST_FORCEINLINE iterator boost::unordered::unordered_node_map::try_emplace(const_iterator,key_type && key,Args &&...args)
```

AST · строки 433–438

```
436 Возвращает table_.try_emplace(std::move(key), std::forward<Args>(args)...) .first
```

<a id="sym-1765076"></a>

## boost::unordered::unordered_node_map::try_emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 445 · function

```
BOOST_FORCEINLINE typename std::enable_if<boost::unordered::detail::transparent_non_iterable<K,unordered_node_map>::value,iterator>::type boost::unordered::unordered_node_map::try_emplace(const_iterator,K && key,Args &&...args)
```

AST · строки 445–450

```
447 Возвращает table_ .try_emplace(std::forward<K>(key), std::forward<Args>(args)...) .first
```

<a id="sym-1765077"></a>

## boost::unordered::unordered_node_map::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 452 · function

```
BOOST_FORCEINLINE typename table_type::erase_return_type boost::unordered::unordered_node_map::erase(iterator pos)
```

Возвращает результат table_.erase с аргументами pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 452–456

```
455 Возвращает table_.erase(pos)
```

<a id="sym-1765078"></a>

## boost::unordered::unordered_node_map::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 458 · function

```
BOOST_FORCEINLINE typename table_type::erase_return_type boost::unordered::unordered_node_map::erase(const_iterator pos)
```

Возвращает результат table_.erase с аргументами pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 458–462

```
461 Возвращает table_.erase(pos)
```

<a id="sym-1765079"></a>

## boost::unordered::unordered_node_map::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 464 · function

```
iterator boost::unordered::unordered_node_map::erase(const_iterator first,const_iterator last)
```

AST · строки 464–470

```
466 Цикл с условием — while (first != last)
467   Вызывает this->erase(first++)
469 Возвращает iterator{detail::foa::const_iterator_cast_tag{}, last}
```

<a id="sym-1765080"></a>

## boost::unordered::unordered_node_map::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 472 · function

```
BOOST_FORCEINLINE size_type boost::unordered::unordered_node_map::erase(key_type const & key)
```

Возвращает результат table_.erase с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 472–475

```
474 Возвращает table_.erase(key)
```

<a id="sym-1765081"></a>

## boost::unordered::unordered_node_map::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 481 · function

```
BOOST_FORCEINLINE typename std::enable_if<detail::transparent_non_iterable<K,unordered_node_map>::value,size_type>::type boost::unordered::unordered_node_map::erase(K const & key)
```

Возвращает результат table_.erase с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 481–484

```
483 Возвращает table_.erase(key)
```

<a id="sym-1765082"></a>

## boost::unordered::unordered_node_map::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 486 · function

```
void boost::unordered::unordered_node_map::swap(unordered_node_map & rhs)
```

Передаёт управление table_.swap с аргументами rhs.table_. Сам вызов записан как отдельная инструкция.

AST · строки 486–490

```
489 Вызывает table_.swap(rhs.table_)
```

<a id="sym-1765083"></a>

## boost::unordered::unordered_node_map::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 492 · function

```
node_type boost::unordered::unordered_node_map::extract(const_iterator pos)
```

AST · строки 492–500

```
494 Вызывает BOOST_ASSERT(pos != end())
495 Объявляет — node_type nh;
496 Объявляет — auto elem = table_.extract(pos);
497 Вызывает detail::foa::node_handle_emplacer(nh)( std::move(elem), get_allocator())
499 Возвращает nh
```

<a id="sym-1765084"></a>

## boost::unordered::unordered_node_map::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 502 · function

```
node_type boost::unordered::unordered_node_map::extract(key_type const & key)
```

AST · строки 502–506

```
504 Объявляет — auto pos = find(key);
505 Возвращает pos != end() ? extract(pos) : node_type()
```

<a id="sym-1765085"></a>

## boost::unordered::unordered_node_map::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 513 · function

```
std::enable_if<boost::unordered::detail::transparent_non_iterable<K,unordered_node_map>::value,node_type>::type boost::unordered::unordered_node_map::extract(K const & key)
```

AST · строки 513–517

```
515 Объявляет — auto pos = find(key);
516 Возвращает pos != end() ? extract(pos) : node_type()
```

<a id="sym-1765086"></a>

## boost::unordered::unordered_node_map::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 520 · function

```
void boost::unordered::unordered_node_map::merge(unordered_node_map<key_type,mapped_type,H2,P2,allocator_type> & source)
```

AST · строки 520–526

```
524 Вызывает BOOST_ASSERT(get_allocator() == source.get_allocator())
525 Вызывает table_.merge(source.table_)
```

<a id="sym-1765087"></a>

## boost::unordered::unordered_node_map::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 529 · function

```
void boost::unordered::unordered_node_map::merge(unordered_node_map<key_type,mapped_type,H2,P2,allocator_type> && source)
```

AST · строки 529–535

```
533 Вызывает BOOST_ASSERT(get_allocator() == source.get_allocator())
534 Вызывает table_.merge(std::move(source.table_))
```

<a id="sym-1765088"></a>

## boost::unordered::unordered_node_map::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 540 · function

```
mapped_type & boost::unordered::unordered_node_map::at(key_type const & key)
```

Границы Ctags · строки 540–551

```
542 Объявляет — auto pos = table_.find(key);
543 Если (pos != table_.end())
544   Возвращает pos->second
549 Вызывает boost::unordered::detail::throw_out_of_range( "key was not found in unordered_node_map")
```

<a id="sym-1765089"></a>

## boost::unordered::unordered_node_map::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 553 · function

```
mapped_type const & boost::unordered::unordered_node_map::at(key_type const & key) const
```

Границы Ctags · строки 553–561

```
555 Объявляет — auto pos = table_.find(key);
556 Если (pos != table_.end())
557   Возвращает pos->second
559 Вызывает boost::unordered::detail::throw_out_of_range( "key was not found in unordered_node_map")
```

<a id="sym-1765090"></a>

## boost::unordered::unordered_node_map::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 567 · function

```
std::enable_if<boost::unordered::detail::are_transparent<K,hasher,key_equal>::value,mapped_type &>::type boost::unordered::unordered_node_map::at(K && key)
```

AST · строки 567–575

```
569 Объявляет — auto pos = table_.find(std::forward<K>(key));
570 Если (pos != table_.end())
571   Возвращает pos->second
573 Вызывает boost::unordered::detail::throw_out_of_range( "key was not found in unordered_node_map")
```

<a id="sym-1765091"></a>

## boost::unordered::unordered_node_map::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 581 · function

```
std::enable_if<boost::unordered::detail::are_transparent<K,hasher,key_equal>::value,mapped_type const &>::type boost::unordered::unordered_node_map::at(K && key) const
```

AST · строки 581–589

```
583 Объявляет — auto pos = table_.find(std::forward<K>(key));
584 Если (pos != table_.end())
585   Возвращает pos->second
587 Вызывает boost::unordered::detail::throw_out_of_range( "key was not found in unordered_node_map")
```

<a id="sym-1765092"></a>

## boost::unordered::unordered_node_map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 591 · function

```
BOOST_FORCEINLINE mapped_type & boost::unordered::unordered_node_map::operator [](key_type const & key)
```

Границы Ctags · строки 591–594

```
593 Возвращает table_.try_emplace(key).first->second
```

<a id="sym-1765093"></a>

## boost::unordered::unordered_node_map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 596 · function

```
BOOST_FORCEINLINE mapped_type & boost::unordered::unordered_node_map::operator [](key_type && key)
```

Границы Ctags · строки 596–599

```
598 Возвращает table_.try_emplace(std::move(key)).first->second
```

<a id="sym-1765094"></a>

## boost::unordered::unordered_node_map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 605 · function

```
std::enable_if<boost::unordered::detail::are_transparent<K,hasher,key_equal>::value,mapped_type &>::type boost::unordered::unordered_node_map::operator [](K && key)
```

AST · строки 605–608

```
607 Возвращает table_.try_emplace(std::forward<K>(key)).first->second
```

<a id="sym-1765095"></a>

## boost::unordered::unordered_node_map::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 610 · function

```
BOOST_FORCEINLINE size_type boost::unordered::unordered_node_map::count(key_type const & key) const
```

AST · строки 610–614

```
612 Объявляет — auto pos = table_.find(key);
613 Возвращает pos != table_.end() ? 1 : 0
```

<a id="sym-1765096"></a>

## boost::unordered::unordered_node_map::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 619 · function

```
BOOST_FORCEINLINE typename std::enable_if<detail::are_transparent<K,hasher,key_equal>::value,size_type>::type boost::unordered::unordered_node_map::count(K const & key) const
```

AST · строки 619–623

```
621 Объявляет — auto pos = table_.find(key);
622 Возвращает pos != table_.end() ? 1 : 0
```

<a id="sym-1765097"></a>

## boost::unordered::unordered_node_map::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 625 · function

```
BOOST_FORCEINLINE iterator boost::unordered::unordered_node_map::find(key_type const & key)
```

Возвращает результат table_.find с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 625–628

```
627 Возвращает table_.find(key)
```

<a id="sym-1765098"></a>

## boost::unordered::unordered_node_map::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 630 · function

```
BOOST_FORCEINLINE const_iterator boost::unordered::unordered_node_map::find(key_type const & key) const
```

Возвращает результат table_.find с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 630–633

```
632 Возвращает table_.find(key)
```

<a id="sym-1765099"></a>

## boost::unordered::unordered_node_map::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 639 · function

```
BOOST_FORCEINLINE typename std::enable_if<boost::unordered::detail::are_transparent<K,hasher,key_equal>::value,iterator>::type boost::unordered::unordered_node_map::find(K const & key)
```

Возвращает результат table_.find с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 639–642

```
641 Возвращает table_.find(key)
```

<a id="sym-1765100"></a>

## boost::unordered::unordered_node_map::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 648 · function

```
BOOST_FORCEINLINE typename std::enable_if<boost::unordered::detail::are_transparent<K,hasher,key_equal>::value,const_iterator>::type boost::unordered::unordered_node_map::find(K const & key) const
```

Возвращает результат table_.find с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 648–651

```
650 Возвращает table_.find(key)
```

<a id="sym-1765101"></a>

## boost::unordered::unordered_node_map::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 653 · function

```
BOOST_FORCEINLINE bool boost::unordered::unordered_node_map::contains(key_type const & key) const
```

AST · строки 653–656

```
655 Возвращает this->find(key) != this->end()
```

<a id="sym-1765102"></a>

## boost::unordered::unordered_node_map::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 662 · function

```
BOOST_FORCEINLINE typename std::enable_if<boost::unordered::detail::are_transparent<K,hasher,key_equal>::value,bool>::type boost::unordered::unordered_node_map::contains(K const & key) const
```

AST · строки 662–665

```
664 Возвращает this->find(key) != this->end()
```

<a id="sym-1765103"></a>

## boost::unordered::unordered_node_map::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 667 · function

```
std::pair<iterator,iterator> boost::unordered::unordered_node_map::equal_range(key_type const & key)
```

AST · строки 667–677

```
669 Объявляет — auto pos = table_.find(key);
670 Если (pos == table_.end())
671   Возвращает {pos, pos}
674 Объявляет — auto next = pos;
675 Операция — ++next
676 Возвращает {pos, next}
```

<a id="sym-1765104"></a>

## boost::unordered::unordered_node_map::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 679 · function

```
std::pair<const_iterator,const_iterator> boost::unordered::unordered_node_map::equal_range(key_type const & key) const
```

AST · строки 679–690

```
682 Объявляет — auto pos = table_.find(key);
683 Если (pos == table_.end())
684   Возвращает {pos, pos}
687 Объявляет — auto next = pos;
688 Операция — ++next
689 Возвращает {pos, next}
```

<a id="sym-1765105"></a>

## boost::unordered::unordered_node_map::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 696 · function

```
std::enable_if<detail::are_transparent<K,hasher,key_equal>::value,std::pair<iterator,iterator>>::type boost::unordered::unordered_node_map::equal_range(K const & key)
```

AST · строки 696–706

```
698 Объявляет — auto pos = table_.find(key);
699 Если (pos == table_.end())
700   Возвращает {pos, pos}
703 Объявляет — auto next = pos;
704 Операция — ++next
705 Возвращает {pos, next}
```

<a id="sym-1765106"></a>

## boost::unordered::unordered_node_map::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 712 · function

```
std::enable_if<detail::are_transparent<K,hasher,key_equal>::value,std::pair<const_iterator,const_iterator>>::type boost::unordered::unordered_node_map::equal_range(K const & key) const
```

AST · строки 712–722

```
714 Объявляет — auto pos = table_.find(key);
715 Если (pos == table_.end())
716   Возвращает {pos, pos}
719 Объявляет — auto next = pos;
720 Операция — ++next
721 Возвращает {pos, next}
```

<a id="sym-1765107"></a>

## boost::unordered::unordered_node_map::bucket_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 727 · function

```
size_type boost::unordered::unordered_node_map::bucket_count() const
```

Возвращает результат table_.capacity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 727–727

```
727 Возвращает table_.capacity()
```

<a id="sym-1765108"></a>

## boost::unordered::unordered_node_map::load_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 729 · function

```
float boost::unordered::unordered_node_map::load_factor() const
```

Возвращает результат table_.load_factor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 729–729

```
729 Возвращает table_.load_factor()
```

<a id="sym-1765109"></a>

## boost::unordered::unordered_node_map::max_load_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 731 · function

```
float boost::unordered::unordered_node_map::max_load_factor() const
```

Возвращает результат table_.max_load_factor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 731–734

```
733 Возвращает table_.max_load_factor()
```

<a id="sym-1765110"></a>

## boost::unordered::unordered_node_map::max_load_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 736 · function

```
void boost::unordered::unordered_node_map::max_load_factor(float)
```

AST · строки 736–736

```
736 Пустое тело функции.
```

<a id="sym-1765111"></a>

## boost::unordered::unordered_node_map::max_load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 738 · function

```
size_type boost::unordered::unordered_node_map::max_load() const
```

Возвращает результат table_.max_load без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 738–738

```
738 Возвращает table_.max_load()
```

<a id="sym-1765112"></a>

## boost::unordered::unordered_node_map::rehash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 740 · function

```
void boost::unordered::unordered_node_map::rehash(size_type n)
```

Передаёт управление table_.rehash с аргументами n. Сам вызов записан как отдельная инструкция.

AST · строки 740–740

```
740 Вызывает table_.rehash(n)
```

<a id="sym-1765113"></a>

## boost::unordered::unordered_node_map::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 742 · function

```
void boost::unordered::unordered_node_map::reserve(size_type n)
```

Передаёт управление table_.reserve с аргументами n. Сам вызов записан как отдельная инструкция.

AST · строки 742–742

```
742 Вызывает table_.reserve(n)
```

<a id="sym-1765114"></a>

## boost::unordered::unordered_node_map::get_stats

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 747 · function

```
stats boost::unordered::unordered_node_map::get_stats() const
```

Возвращает результат table_.get_stats без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 747–747

```
747 Возвращает table_.get_stats()
```

<a id="sym-1765115"></a>

## boost::unordered::unordered_node_map::reset_stats

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 749 · function

```
void boost::unordered::unordered_node_map::reset_stats()
```

Передаёт управление table_.reset_stats без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 749–749

```
749 Вызывает table_.reset_stats()
```

<a id="sym-1765116"></a>

## boost::unordered::unordered_node_map::hash_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 755 · function

```
hasher boost::unordered::unordered_node_map::hash_function() const
```

Возвращает результат table_.hash_function без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 755–755

```
755 Возвращает table_.hash_function()
```

<a id="sym-1765117"></a>

## boost::unordered::unordered_node_map::key_eq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 757 · function

```
key_equal boost::unordered::unordered_node_map::key_eq() const
```

Возвращает результат table_.key_eq без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 757–757

```
757 Возвращает table_.key_eq()
```

<a id="sym-1765118"></a>

## boost::unordered::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 761 · function

```
bool boost::unordered::operator ==(unordered_node_map<Key,T,Hash,KeyEqual,Allocator> const & lhs,unordered_node_map<Key,T,Hash,KeyEqual,Allocator> const & rhs)
```

Результат определяет оператор == для левого операнда lhs.table_ и правого операнда rhs.table_.

AST · строки 761–766

```
765 Возвращает lhs.table_ == rhs.table_
```

<a id="sym-1765119"></a>

## boost::unordered::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 769 · function

```
bool boost::unordered::operator !=(unordered_node_map<Key,T,Hash,KeyEqual,Allocator> const & lhs,unordered_node_map<Key,T,Hash,KeyEqual,Allocator> const & rhs)
```

AST · строки 769–774

```
773 Возвращает !(lhs == rhs)
```

<a id="sym-1765120"></a>

## boost::unordered::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 777 · function

```
void boost::unordered::swap(unordered_node_map<Key,T,Hash,KeyEqual,Allocator> & lhs,unordered_node_map<Key,T,Hash,KeyEqual,Allocator> & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 777–782

```
781 Вызывает lhs.swap(rhs)
```

<a id="sym-1765121"></a>

## boost::unordered::erase_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 787 · function

```
unordered_node_map<Key,T,Hash,KeyEqual,Allocator>::size_type boost::unordered::erase_if(unordered_node_map<Key,T,Hash,KeyEqual,Allocator> & map,Pred pred)
```

Возвращает результат erase_if с аргументами map.table_, pred. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 787–791

```
790 Возвращает erase_if(map.table_, pred)
```

<a id="sym-1765122"></a>

## boost::unordered::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 795 · function

```
void boost::unordered::serialize(Archive & ar,unordered_node_map<Key,T,Hash,KeyEqual,Allocator> & map,unsigned int version)
```

Передаёт управление detail::serialize_container с аргументами ar, map, version. Сам вызов записан как отдельная инструкция.

AST · строки 795–800

```
799 Вызывает detail::serialize_container(ar, map, version)
```

<a id="sym-1765123"></a>

## boost::unordered::unordered_node_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 819 · prototype

```
boost::unordered::unordered_node_map(InputIterator,InputIterator,std::size_t=boost::unordered::detail::foa::default_bucket_count,Hash=Hash (),Pred=Pred (),Allocator=Allocator ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1765124"></a>

## boost::unordered::unordered_node_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 833 · prototype

```
boost::unordered::unordered_node_map(std::initializer_list<std::pair<Key,T>>,std::size_t=boost::unordered::detail::foa::default_bucket_count,Hash=Hash (),Pred=Pred (),Allocator=Allocator ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1765125"></a>

## boost::unordered::unordered_node_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 842 · prototype

```
boost::unordered::unordered_node_map(InputIterator,InputIterator,std::size_t,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765126"></a>

## boost::unordered::unordered_node_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 852 · prototype

```
boost::unordered::unordered_node_map(InputIterator,InputIterator,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765127"></a>

## boost::unordered::unordered_node_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 863 · prototype

```
boost::unordered::unordered_node_map(InputIterator,InputIterator,std::size_t,Hash,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765128"></a>

## boost::unordered::unordered_node_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 872 · prototype

```
boost::unordered::unordered_node_map(std::initializer_list<std::pair<Key,T>>,std::size_t,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765129"></a>

## boost::unordered::unordered_node_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 879 · prototype

```
boost::unordered::unordered_node_map(std::initializer_list<std::pair<Key,T>>,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765130"></a>

## boost::unordered::unordered_node_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map.hpp, строка 887 · prototype

```
boost::unordered::unordered_node_map(std::initializer_list<std::pair<Key,T>>,std::size_t,Hash,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765131"></a>

## boost::unordered::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map_fwd.hpp, строка 31 · prototype

```
bool boost::unordered::operator ==(unordered_node_map<Key,T,Hash,KeyEqual,Allocator> const & lhs,unordered_node_map<Key,T,Hash,KeyEqual,Allocator> const & rhs)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765118)

<a id="sym-1765132"></a>

## boost::unordered::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map_fwd.hpp, строка 36 · prototype

```
bool boost::unordered::operator !=(unordered_node_map<Key,T,Hash,KeyEqual,Allocator> const & lhs,unordered_node_map<Key,T,Hash,KeyEqual,Allocator> const & rhs)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765119)

<a id="sym-1765133"></a>

## boost::unordered::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_map_fwd.hpp, строка 41 · prototype

```
void boost::unordered::swap(unordered_node_map<Key,T,Hash,KeyEqual,Allocator> & lhs,unordered_node_map<Key,T,Hash,KeyEqual,Allocator> & rhs)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765120)

<a id="sym-1765134"></a>

## boost::unordered::unordered_node_set::unordered_node_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 89 · function

```
boost::unordered::unordered_node_set::unordered_node_set()
```

AST · строки 89–89

```
89 Инициализирует — : unordered_node_set(0)
89 Пустое тело функции.
```

<a id="sym-1765135"></a>

## boost::unordered::unordered_node_set::unordered_node_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 91 · function

```
boost::unordered::unordered_node_set::unordered_node_set(size_type n,hasher const & h=hasher (),key_equal const & pred=key_equal (),allocator_type const & a=allocator_type ())
```

AST · строки 91–96

```
94 Инициализирует — : table_(n, h, pred, a)
95 Пустое тело функции.
```

<a id="sym-1765136"></a>

## boost::unordered::unordered_node_set::unordered_node_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 98 · function

```
boost::unordered::unordered_node_set::unordered_node_set(size_type n,allocator_type const & a)
```

AST · строки 98–101

```
99 Инициализирует — : unordered_node_set(n, hasher(), key_equal(), a)
100 Пустое тело функции.
```

<a id="sym-1765137"></a>

## boost::unordered::unordered_node_set::unordered_node_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 103 · function

```
boost::unordered::unordered_node_set::unordered_node_set(size_type n,hasher const & h,allocator_type const & a)
```

AST · строки 103–106

```
104 Инициализирует — : unordered_node_set(n, h, key_equal(), a)
105 Пустое тело функции.
```

<a id="sym-1765138"></a>

## boost::unordered::unordered_node_set::unordered_node_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 109 · function

```
boost::unordered::unordered_node_set::unordered_node_set(InputIterator f,InputIterator l,allocator_type const & a)
```

AST · строки 109–113

```
111 Инициализирует — : unordered_node_set(f, l, size_type(0), hasher(), key_equal(), a)
112 Пустое тело функции.
```

<a id="sym-1765139"></a>

## boost::unordered::unordered_node_set::unordered_node_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 115 · function

```
boost::unordered::unordered_node_set::unordered_node_set(allocator_type const & a)
```

AST · строки 115–118

```
116 Инициализирует — : unordered_node_set(0, a)
117 Пустое тело функции.
```

<a id="sym-1765140"></a>

## boost::unordered::unordered_node_set::unordered_node_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 121 · function

```
boost::unordered::unordered_node_set::unordered_node_set(Iterator first,Iterator last,size_type n=0,hasher const & h=hasher (),key_equal const & pred=key_equal (),allocator_type const & a=allocator_type ())
```

AST · строки 121–127

```
124 Инициализирует — : unordered_node_set(n, h, pred, a)
126 Вызывает this->insert(first, last)
```

<a id="sym-1765141"></a>

## boost::unordered::unordered_node_set::unordered_node_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 130 · function

```
boost::unordered::unordered_node_set::unordered_node_set(InputIt first,InputIt last,size_type n,allocator_type const & a)
```

AST · строки 130–134

```
132 Инициализирует — : unordered_node_set(first, last, n, hasher(), key_equal(), a)
133 Пустое тело функции.
```

<a id="sym-1765142"></a>

## boost::unordered::unordered_node_set::unordered_node_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 137 · function

```
boost::unordered::unordered_node_set::unordered_node_set(Iterator first,Iterator last,size_type n,hasher const & h,allocator_type const & a)
```

AST · строки 137–141

```
139 Инициализирует — : unordered_node_set(first, last, n, h, key_equal(), a)
140 Пустое тело функции.
```

<a id="sym-1765143"></a>

## boost::unordered::unordered_node_set::unordered_node_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 143 · function

```
boost::unordered::unordered_node_set::unordered_node_set(unordered_node_set const & other)
```

AST · строки 143–145

```
143 Инициализирует — : table_(other.table_)
144 Пустое тело функции.
```

<a id="sym-1765144"></a>

## boost::unordered::unordered_node_set::unordered_node_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 147 · function

```
boost::unordered::unordered_node_set::unordered_node_set(unordered_node_set const & other,allocator_type const & a)
```

AST · строки 147–151

```
149 Инициализирует — : table_(other.table_, a)
150 Пустое тело функции.
```

<a id="sym-1765145"></a>

## boost::unordered::unordered_node_set::unordered_node_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 153 · function

```
boost::unordered::unordered_node_set::unordered_node_set(unordered_node_set && other)
```

AST · строки 153–157

```
155 Инициализирует — : table_(std::move(other.table_))
156 Пустое тело функции.
```

<a id="sym-1765146"></a>

## boost::unordered::unordered_node_set::unordered_node_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 159 · function

```
boost::unordered::unordered_node_set::unordered_node_set(unordered_node_set && other,allocator_type const & al)
```

AST · строки 159–162

```
160 Инициализирует — : table_(std::move(other.table_), al)
161 Пустое тело функции.
```

<a id="sym-1765147"></a>

## boost::unordered::unordered_node_set::unordered_node_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 164 · function

```
boost::unordered::unordered_node_set::unordered_node_set(std::initializer_list<value_type> ilist,size_type n=0,hasher const & h=hasher (),key_equal const & pred=key_equal (),allocator_type const & a=allocator_type ())
```

AST · строки 164–170

```
168 Инициализирует — : unordered_node_set(ilist.begin(), ilist.end(), n, h, pred, a)
169 Пустое тело функции.
```

<a id="sym-1765148"></a>

## boost::unordered::unordered_node_set::unordered_node_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 172 · function

```
boost::unordered::unordered_node_set::unordered_node_set(std::initializer_list<value_type> il,allocator_type const & a)
```

AST · строки 172–176

```
174 Инициализирует — : unordered_node_set(il, size_type(0), hasher(), key_equal(), a)
175 Пустое тело функции.
```

<a id="sym-1765149"></a>

## boost::unordered::unordered_node_set::unordered_node_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 178 · function

```
boost::unordered::unordered_node_set::unordered_node_set(std::initializer_list<value_type> init,size_type n,allocator_type const & a)
```

AST · строки 178–182

```
180 Инициализирует — : unordered_node_set(init, n, hasher(), key_equal(), a)
181 Пустое тело функции.
```

<a id="sym-1765150"></a>

## boost::unordered::unordered_node_set::unordered_node_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 184 · function

```
boost::unordered::unordered_node_set::unordered_node_set(std::initializer_list<value_type> init,size_type n,hasher const & h,allocator_type const & a)
```

AST · строки 184–188

```
186 Инициализирует — : unordered_node_set(init, n, h, key_equal(), a)
187 Пустое тело функции.
```

<a id="sym-1765151"></a>

## boost::unordered::unordered_node_set::unordered_node_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 191 · function

```
boost::unordered::unordered_node_set::unordered_node_set(concurrent_node_set<Key,Hash,KeyEqual,Allocator> && other)
```

AST · строки 191–195

```
193 Инициализирует — : table_(std::move(other.table_))
194 Пустое тело функции.
```

<a id="sym-1765152"></a>

## boost::unordered::unordered_node_set::~unordered_node_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 197 · prototype

```
boost::unordered::unordered_node_set::~unordered_node_set()
```

Явное объявление · строки 197–197

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1765153"></a>

## boost::unordered::unordered_node_set::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 199 · function

```
unordered_node_set & boost::unordered::unordered_node_set::operator =(unordered_node_set const & other)
```

Границы Ctags · строки 199–203

```
201 Записывает в table_ значение other.table_
202 Возвращает *this
```

<a id="sym-1765154"></a>

## boost::unordered::unordered_node_set::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 205 · function

```
unordered_node_set & boost::unordered::unordered_node_set::operator =(unordered_node_set && other)
```

Границы Ctags · строки 205–210

```
208 Записывает в table_ значение std::move(other.table_)
209 Возвращает *this
```

<a id="sym-1765155"></a>

## boost::unordered::unordered_node_set::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 212 · function

```
unordered_node_set & boost::unordered::unordered_node_set::operator =(std::initializer_list<value_type> il)
```

Границы Ctags · строки 212–217

```
214 Вызывает this->clear()
215 Вызывает this->insert(il.begin(), il.end())
216 Возвращает *this
```

<a id="sym-1765156"></a>

## boost::unordered::unordered_node_set::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 219 · function

```
allocator_type boost::unordered::unordered_node_set::get_allocator() const
```

Возвращает результат table_.get_allocator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–222

```
221 Возвращает table_.get_allocator()
```

<a id="sym-1765157"></a>

## boost::unordered::unordered_node_set::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 227 · function

```
iterator boost::unordered::unordered_node_set::begin()
```

Возвращает результат table_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–227

```
227 Возвращает table_.begin()
```

<a id="sym-1765158"></a>

## boost::unordered::unordered_node_set::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 228 · function

```
const_iterator boost::unordered::unordered_node_set::begin() const
```

Возвращает результат table_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–228

```
228 Возвращает table_.begin()
```

<a id="sym-1765159"></a>

## boost::unordered::unordered_node_set::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 229 · function

```
const_iterator boost::unordered::unordered_node_set::cbegin() const
```

Возвращает результат table_.cbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–229

```
229 Возвращает table_.cbegin()
```

<a id="sym-1765160"></a>

## boost::unordered::unordered_node_set::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 231 · function

```
iterator boost::unordered::unordered_node_set::end()
```

Возвращает результат table_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 231–231

```
231 Возвращает table_.end()
```

<a id="sym-1765161"></a>

## boost::unordered::unordered_node_set::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 232 · function

```
const_iterator boost::unordered::unordered_node_set::end() const
```

Возвращает результат table_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–232

```
232 Возвращает table_.end()
```

<a id="sym-1765162"></a>

## boost::unordered::unordered_node_set::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 233 · function

```
const_iterator boost::unordered::unordered_node_set::cend() const
```

Возвращает результат table_.cend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–233

```
233 Возвращает table_.cend()
```

<a id="sym-1765163"></a>

## boost::unordered::unordered_node_set::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 238 · function

```
BOOST_ATTRIBUTE_NODISCARD bool boost::unordered::unordered_node_set::empty() const
```

Возвращает результат table_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–241

```
240 Возвращает table_.empty()
```

<a id="sym-1765164"></a>

## boost::unordered::unordered_node_set::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 243 · function

```
size_type boost::unordered::unordered_node_set::size() const
```

Возвращает результат table_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 243–243

```
243 Возвращает table_.size()
```

<a id="sym-1765165"></a>

## boost::unordered::unordered_node_set::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 245 · function

```
size_type boost::unordered::unordered_node_set::max_size() const
```

Возвращает результат table_.max_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 245–245

```
245 Возвращает table_.max_size()
```

<a id="sym-1765166"></a>

## boost::unordered::unordered_node_set::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 250 · function

```
void boost::unordered::unordered_node_set::clear()
```

Передаёт управление table_.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 250–250

```
250 Вызывает table_.clear()
```

<a id="sym-1765167"></a>

## boost::unordered::unordered_node_set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 252 · function

```
BOOST_FORCEINLINE std::pair<iterator,bool> boost::unordered::unordered_node_set::insert(value_type const & value)
```

Возвращает результат table_.insert с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 252–256

```
255 Возвращает table_.insert(value)
```

<a id="sym-1765168"></a>

## boost::unordered::unordered_node_set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 258 · function

```
BOOST_FORCEINLINE std::pair<iterator,bool> boost::unordered::unordered_node_set::insert(value_type && value)
```

Границы Ctags · строки 258–261

```
260 Возвращает table_.insert(std::move(value))
```

<a id="sym-1765169"></a>

## boost::unordered::unordered_node_set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 267 · function

```
BOOST_FORCEINLINE typename std::enable_if<detail::transparent_non_iterable<K,unordered_node_set>::value,std::pair<iterator,bool>>::type boost::unordered::unordered_node_set::insert(K && k)
```

AST · строки 267–270

```
269 Возвращает table_.try_emplace(std::forward<K>(k))
```

<a id="sym-1765170"></a>

## boost::unordered::unordered_node_set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 272 · function

```
BOOST_FORCEINLINE iterator boost::unordered::unordered_node_set::insert(const_iterator,value_type const & value)
```

AST · строки 272–275

```
274 Возвращает table_.insert(value).first
```

<a id="sym-1765171"></a>

## boost::unordered::unordered_node_set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 277 · function

```
BOOST_FORCEINLINE iterator boost::unordered::unordered_node_set::insert(const_iterator,value_type && value)
```

AST · строки 277–280

```
279 Возвращает table_.insert(std::move(value)).first
```

<a id="sym-1765172"></a>

## boost::unordered::unordered_node_set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 286 · function

```
BOOST_FORCEINLINE typename std::enable_if<detail::transparent_non_iterable<K,unordered_node_set>::value,iterator>::type boost::unordered::unordered_node_set::insert(const_iterator,K && k)
```

AST · строки 286–289

```
288 Возвращает table_.try_emplace(std::forward<K>(k)).first
```

<a id="sym-1765173"></a>

## boost::unordered::unordered_node_set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 292 · function

```
void boost::unordered::unordered_node_set::insert(InputIterator first,InputIterator last)
```

AST · строки 292–297

```
294 Цикл — for (auto pos = first; pos != last; ++pos)
295   Вызывает table_.emplace(*pos)
```

<a id="sym-1765174"></a>

## boost::unordered::unordered_node_set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 299 · function

```
void boost::unordered::unordered_node_set::insert(std::initializer_list<value_type> ilist)
```

AST · строки 299–302

```
301 Вызывает this->insert(ilist.begin(), ilist.end())
```

<a id="sym-1765175"></a>

## boost::unordered::unordered_node_set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 304 · function

```
insert_return_type boost::unordered::unordered_node_set::insert(node_type && nh)
```

AST · строки 304–321

```
306 Операция — using access = detail::foa::node_handle_access;
308 Если (nh.empty())
309   Возвращает {end(), false, node_type{}}
312 Вызывает BOOST_ASSERT(get_allocator() == nh.get_allocator())
314 Объявляет — auto itp = table_.insert(std::move(access::element(nh)));
315 Если (itp.second)
316   Вызывает access::reset(nh)
317   Возвращает {itp.first, true, node_type{}}
318 Иначе
319   Возвращает {itp.first, false, std::move(nh)}
```

<a id="sym-1765176"></a>

## boost::unordered::unordered_node_set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 323 · function

```
iterator boost::unordered::unordered_node_set::insert(const_iterator,node_type && nh)
```

AST · строки 323–340

```
325 Операция — using access = detail::foa::node_handle_access;
327 Если (nh.empty())
328   Возвращает end()
331 Вызывает BOOST_ASSERT(get_allocator() == nh.get_allocator())
333 Объявляет — auto itp = table_.insert(std::move(access::element(nh)));
334 Если (itp.second)
335   Вызывает access::reset(nh)
336   Возвращает itp.first
337 Иначе
338   Возвращает itp.first
```

<a id="sym-1765177"></a>

## boost::unordered::unordered_node_set::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 343 · function

```
BOOST_FORCEINLINE std::pair<iterator,bool> boost::unordered::unordered_node_set::emplace(Args &&...args)
```

Границы Ctags · строки 343–346

```
345 Возвращает table_.emplace(std::forward<Args>(args)...)
```

<a id="sym-1765178"></a>

## boost::unordered::unordered_node_set::emplace_hint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 349 · function

```
BOOST_FORCEINLINE iterator boost::unordered::unordered_node_set::emplace_hint(const_iterator,Args &&...args)
```

AST · строки 349–352

```
351 Возвращает table_.emplace(std::forward<Args>(args)...).first
```

<a id="sym-1765179"></a>

## boost::unordered::unordered_node_set::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 354 · function

```
BOOST_FORCEINLINE typename table_type::erase_return_type boost::unordered::unordered_node_set::erase(const_iterator pos)
```

Возвращает результат table_.erase с аргументами pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 354–358

```
357 Возвращает table_.erase(pos)
```

<a id="sym-1765180"></a>

## boost::unordered::unordered_node_set::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 360 · function

```
iterator boost::unordered::unordered_node_set::erase(const_iterator first,const_iterator last)
```

AST · строки 360–366

```
362 Цикл с условием — while (first != last)
363   Вызывает this->erase(first++)
365 Возвращает iterator{detail::foa::const_iterator_cast_tag{}, last}
```

<a id="sym-1765181"></a>

## boost::unordered::unordered_node_set::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 368 · function

```
BOOST_FORCEINLINE size_type boost::unordered::unordered_node_set::erase(key_type const & key)
```

Возвращает результат table_.erase с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 368–371

```
370 Возвращает table_.erase(key)
```

<a id="sym-1765182"></a>

## boost::unordered::unordered_node_set::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 377 · function

```
BOOST_FORCEINLINE typename std::enable_if<detail::transparent_non_iterable<K,unordered_node_set>::value,size_type>::type boost::unordered::unordered_node_set::erase(K const & key)
```

Возвращает результат table_.erase с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 377–380

```
379 Возвращает table_.erase(key)
```

<a id="sym-1765183"></a>

## boost::unordered::unordered_node_set::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 382 · function

```
void boost::unordered::unordered_node_set::swap(unordered_node_set & rhs)
```

Передаёт управление table_.swap с аргументами rhs.table_. Сам вызов записан как отдельная инструкция.

AST · строки 382–386

```
385 Вызывает table_.swap(rhs.table_)
```

<a id="sym-1765184"></a>

## boost::unordered::unordered_node_set::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 388 · function

```
node_type boost::unordered::unordered_node_set::extract(const_iterator pos)
```

AST · строки 388–396

```
390 Вызывает BOOST_ASSERT(pos != end())
391 Объявляет — node_type nh;
392 Объявляет — auto elem = table_.extract(pos);
393 Вызывает detail::foa::node_handle_emplacer(nh)( std::move(elem), get_allocator())
395 Возвращает nh
```

<a id="sym-1765185"></a>

## boost::unordered::unordered_node_set::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 398 · function

```
node_type boost::unordered::unordered_node_set::extract(key_type const & key)
```

AST · строки 398–402

```
400 Объявляет — auto pos = find(key);
401 Возвращает pos != end() ? extract(pos) : node_type()
```

<a id="sym-1765186"></a>

## boost::unordered::unordered_node_set::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 409 · function

```
std::enable_if<boost::unordered::detail::transparent_non_iterable<K,unordered_node_set>::value,node_type>::type boost::unordered::unordered_node_set::extract(K const & key)
```

AST · строки 409–413

```
411 Объявляет — auto pos = find(key);
412 Возвращает pos != end() ? extract(pos) : node_type()
```

<a id="sym-1765187"></a>

## boost::unordered::unordered_node_set::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 416 · function

```
void boost::unordered::unordered_node_set::merge(unordered_node_set<key_type,H2,P2,allocator_type> & source)
```

AST · строки 416–420

```
418 Вызывает BOOST_ASSERT(get_allocator() == source.get_allocator())
419 Вызывает table_.merge(source.table_)
```

<a id="sym-1765188"></a>

## boost::unordered::unordered_node_set::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 423 · function

```
void boost::unordered::unordered_node_set::merge(unordered_node_set<key_type,H2,P2,allocator_type> && source)
```

AST · строки 423–427

```
425 Вызывает BOOST_ASSERT(get_allocator() == source.get_allocator())
426 Вызывает table_.merge(std::move(source.table_))
```

<a id="sym-1765189"></a>

## boost::unordered::unordered_node_set::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 432 · function

```
BOOST_FORCEINLINE size_type boost::unordered::unordered_node_set::count(key_type const & key) const
```

AST · строки 432–436

```
434 Объявляет — auto pos = table_.find(key);
435 Возвращает pos != table_.end() ? 1 : 0
```

<a id="sym-1765190"></a>

## boost::unordered::unordered_node_set::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 441 · function

```
BOOST_FORCEINLINE typename std::enable_if<detail::are_transparent<K,hasher,key_equal>::value,size_type>::type boost::unordered::unordered_node_set::count(K const & key) const
```

AST · строки 441–445

```
443 Объявляет — auto pos = table_.find(key);
444 Возвращает pos != table_.end() ? 1 : 0
```

<a id="sym-1765191"></a>

## boost::unordered::unordered_node_set::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 447 · function

```
BOOST_FORCEINLINE iterator boost::unordered::unordered_node_set::find(key_type const & key)
```

Возвращает результат table_.find с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 447–450

```
449 Возвращает table_.find(key)
```

<a id="sym-1765192"></a>

## boost::unordered::unordered_node_set::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 452 · function

```
BOOST_FORCEINLINE const_iterator boost::unordered::unordered_node_set::find(key_type const & key) const
```

Возвращает результат table_.find с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 452–455

```
454 Возвращает table_.find(key)
```

<a id="sym-1765193"></a>

## boost::unordered::unordered_node_set::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 461 · function

```
BOOST_FORCEINLINE typename std::enable_if<boost::unordered::detail::are_transparent<K,hasher,key_equal>::value,iterator>::type boost::unordered::unordered_node_set::find(K const & key)
```

Возвращает результат table_.find с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 461–464

```
463 Возвращает table_.find(key)
```

<a id="sym-1765194"></a>

## boost::unordered::unordered_node_set::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 470 · function

```
BOOST_FORCEINLINE typename std::enable_if<boost::unordered::detail::are_transparent<K,hasher,key_equal>::value,const_iterator>::type boost::unordered::unordered_node_set::find(K const & key) const
```

Возвращает результат table_.find с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 470–473

```
472 Возвращает table_.find(key)
```

<a id="sym-1765195"></a>

## boost::unordered::unordered_node_set::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 475 · function

```
BOOST_FORCEINLINE bool boost::unordered::unordered_node_set::contains(key_type const & key) const
```

AST · строки 475–478

```
477 Возвращает this->find(key) != this->end()
```

<a id="sym-1765196"></a>

## boost::unordered::unordered_node_set::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 484 · function

```
BOOST_FORCEINLINE typename std::enable_if<boost::unordered::detail::are_transparent<K,hasher,key_equal>::value,bool>::type boost::unordered::unordered_node_set::contains(K const & key) const
```

AST · строки 484–487

```
486 Возвращает this->find(key) != this->end()
```

<a id="sym-1765197"></a>

## boost::unordered::unordered_node_set::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 489 · function

```
std::pair<iterator,iterator> boost::unordered::unordered_node_set::equal_range(key_type const & key)
```

AST · строки 489–499

```
491 Объявляет — auto pos = table_.find(key);
492 Если (pos == table_.end())
493   Возвращает {pos, pos}
496 Объявляет — auto next = pos;
497 Операция — ++next
498 Возвращает {pos, next}
```

<a id="sym-1765198"></a>

## boost::unordered::unordered_node_set::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 501 · function

```
std::pair<const_iterator,const_iterator> boost::unordered::unordered_node_set::equal_range(key_type const & key) const
```

AST · строки 501–512

```
504 Объявляет — auto pos = table_.find(key);
505 Если (pos == table_.end())
506   Возвращает {pos, pos}
509 Объявляет — auto next = pos;
510 Операция — ++next
511 Возвращает {pos, next}
```

<a id="sym-1765199"></a>

## boost::unordered::unordered_node_set::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 518 · function

```
std::enable_if<detail::are_transparent<K,hasher,key_equal>::value,std::pair<iterator,iterator>>::type boost::unordered::unordered_node_set::equal_range(K const & key)
```

AST · строки 518–528

```
520 Объявляет — auto pos = table_.find(key);
521 Если (pos == table_.end())
522   Возвращает {pos, pos}
525 Объявляет — auto next = pos;
526 Операция — ++next
527 Возвращает {pos, next}
```

<a id="sym-1765200"></a>

## boost::unordered::unordered_node_set::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 534 · function

```
std::enable_if<detail::are_transparent<K,hasher,key_equal>::value,std::pair<const_iterator,const_iterator>>::type boost::unordered::unordered_node_set::equal_range(K const & key) const
```

AST · строки 534–544

```
536 Объявляет — auto pos = table_.find(key);
537 Если (pos == table_.end())
538   Возвращает {pos, pos}
541 Объявляет — auto next = pos;
542 Операция — ++next
543 Возвращает {pos, next}
```

<a id="sym-1765201"></a>

## boost::unordered::unordered_node_set::bucket_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 549 · function

```
size_type boost::unordered::unordered_node_set::bucket_count() const
```

Возвращает результат table_.capacity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 549–549

```
549 Возвращает table_.capacity()
```

<a id="sym-1765202"></a>

## boost::unordered::unordered_node_set::load_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 551 · function

```
float boost::unordered::unordered_node_set::load_factor() const
```

Возвращает результат table_.load_factor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 551–551

```
551 Возвращает table_.load_factor()
```

<a id="sym-1765203"></a>

## boost::unordered::unordered_node_set::max_load_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 553 · function

```
float boost::unordered::unordered_node_set::max_load_factor() const
```

Возвращает результат table_.max_load_factor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 553–556

```
555 Возвращает table_.max_load_factor()
```

<a id="sym-1765204"></a>

## boost::unordered::unordered_node_set::max_load_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 558 · function

```
void boost::unordered::unordered_node_set::max_load_factor(float)
```

AST · строки 558–558

```
558 Пустое тело функции.
```

<a id="sym-1765205"></a>

## boost::unordered::unordered_node_set::max_load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 560 · function

```
size_type boost::unordered::unordered_node_set::max_load() const
```

Возвращает результат table_.max_load без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 560–560

```
560 Возвращает table_.max_load()
```

<a id="sym-1765206"></a>

## boost::unordered::unordered_node_set::rehash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 562 · function

```
void boost::unordered::unordered_node_set::rehash(size_type n)
```

Передаёт управление table_.rehash с аргументами n. Сам вызов записан как отдельная инструкция.

AST · строки 562–562

```
562 Вызывает table_.rehash(n)
```

<a id="sym-1765207"></a>

## boost::unordered::unordered_node_set::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 564 · function

```
void boost::unordered::unordered_node_set::reserve(size_type n)
```

Передаёт управление table_.reserve с аргументами n. Сам вызов записан как отдельная инструкция.

AST · строки 564–564

```
564 Вызывает table_.reserve(n)
```

<a id="sym-1765208"></a>

## boost::unordered::unordered_node_set::get_stats

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 569 · function

```
stats boost::unordered::unordered_node_set::get_stats() const
```

Возвращает результат table_.get_stats без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 569–569

```
569 Возвращает table_.get_stats()
```

<a id="sym-1765209"></a>

## boost::unordered::unordered_node_set::reset_stats

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 571 · function

```
void boost::unordered::unordered_node_set::reset_stats()
```

Передаёт управление table_.reset_stats без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 571–571

```
571 Вызывает table_.reset_stats()
```

<a id="sym-1765210"></a>

## boost::unordered::unordered_node_set::hash_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 577 · function

```
hasher boost::unordered::unordered_node_set::hash_function() const
```

Возвращает результат table_.hash_function без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 577–577

```
577 Возвращает table_.hash_function()
```

<a id="sym-1765211"></a>

## boost::unordered::unordered_node_set::key_eq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 579 · function

```
key_equal boost::unordered::unordered_node_set::key_eq() const
```

Возвращает результат table_.key_eq без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 579–579

```
579 Возвращает table_.key_eq()
```

<a id="sym-1765212"></a>

## boost::unordered::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 583 · function

```
bool boost::unordered::operator ==(unordered_node_set<Key,Hash,KeyEqual,Allocator> const & lhs,unordered_node_set<Key,Hash,KeyEqual,Allocator> const & rhs)
```

Результат определяет оператор == для левого операнда lhs.table_ и правого операнда rhs.table_.

AST · строки 583–588

```
587 Возвращает lhs.table_ == rhs.table_
```

<a id="sym-1765213"></a>

## boost::unordered::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 591 · function

```
bool boost::unordered::operator !=(unordered_node_set<Key,Hash,KeyEqual,Allocator> const & lhs,unordered_node_set<Key,Hash,KeyEqual,Allocator> const & rhs)
```

AST · строки 591–596

```
595 Возвращает !(lhs == rhs)
```

<a id="sym-1765214"></a>

## boost::unordered::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 599 · function

```
void boost::unordered::swap(unordered_node_set<Key,Hash,KeyEqual,Allocator> & lhs,unordered_node_set<Key,Hash,KeyEqual,Allocator> & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 599–604

```
603 Вызывает lhs.swap(rhs)
```

<a id="sym-1765215"></a>

## boost::unordered::erase_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 609 · function

```
unordered_node_set<Key,Hash,KeyEqual,Allocator>::size_type boost::unordered::erase_if(unordered_node_set<Key,Hash,KeyEqual,Allocator> & set,Pred pred)
```

Возвращает результат erase_if с аргументами set.table_, pred. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 609–612

```
611 Возвращает erase_if(set.table_, pred)
```

<a id="sym-1765216"></a>

## boost::unordered::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 616 · function

```
void boost::unordered::serialize(Archive & ar,unordered_node_set<Key,Hash,KeyEqual,Allocator> & set,unsigned int version)
```

Передаёт управление detail::serialize_container с аргументами ar, set, version. Сам вызов записан как отдельная инструкция.

AST · строки 616–621

```
620 Вызывает detail::serialize_container(ar, set, version)
```

<a id="sym-1765217"></a>

## boost::unordered::unordered_node_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 639 · prototype

```
boost::unordered::unordered_node_set(InputIterator,InputIterator,std::size_t=boost::unordered::detail::foa::default_bucket_count,Hash=Hash (),Pred=Pred (),Allocator=Allocator ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1765218"></a>

## boost::unordered::unordered_node_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 651 · prototype

```
boost::unordered::unordered_node_set(std::initializer_list<T>,std::size_t=boost::unordered::detail::foa::default_bucket_count,Hash=Hash (),Pred=Pred (),Allocator=Allocator ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1765219"></a>

## boost::unordered::unordered_node_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 659 · prototype

```
boost::unordered::unordered_node_set(InputIterator,InputIterator,std::size_t,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765220"></a>

## boost::unordered::unordered_node_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 670 · prototype

```
boost::unordered::unordered_node_set(InputIterator,InputIterator,std::size_t,Hash,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765221"></a>

## boost::unordered::unordered_node_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 679 · prototype

```
boost::unordered::unordered_node_set(std::initializer_list<T>,std::size_t,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765222"></a>

## boost::unordered::unordered_node_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 685 · prototype

```
boost::unordered::unordered_node_set(std::initializer_list<T>,std::size_t,Hash,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765223"></a>

## boost::unordered::unordered_node_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 691 · prototype

```
boost::unordered::unordered_node_set(InputIterator,InputIterator,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765224"></a>

## boost::unordered::unordered_node_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set.hpp, строка 700 · prototype

```
boost::unordered::unordered_node_set(std::initializer_list<T>,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765225"></a>

## boost::unordered::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set_fwd.hpp, строка 31 · prototype

```
bool boost::unordered::operator ==(unordered_node_set<Key,Hash,KeyEqual,Allocator> const & lhs,unordered_node_set<Key,Hash,KeyEqual,Allocator> const & rhs)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765212)

<a id="sym-1765226"></a>

## boost::unordered::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set_fwd.hpp, строка 36 · prototype

```
bool boost::unordered::operator !=(unordered_node_set<Key,Hash,KeyEqual,Allocator> const & lhs,unordered_node_set<Key,Hash,KeyEqual,Allocator> const & rhs)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765213)

<a id="sym-1765227"></a>

## boost::unordered::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_node_set_fwd.hpp, строка 41 · prototype

```
void boost::unordered::swap(unordered_node_set<Key,Hash,KeyEqual,Allocator> & lhs,unordered_node_set<Key,Hash,KeyEqual,Allocator> & rhs)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765214)

<a id="sym-1765228"></a>

## boost::unordered::unordered_set::unordered_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 79 · prototype

```
boost::unordered::unordered_set::unordered_set()
```

[Разбор связанной реализации](symbols-1766.md#sym-1765414)

<a id="sym-1765229"></a>

## boost::unordered::unordered_set::unordered_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 81 · prototype

```
boost::unordered::unordered_set::unordered_set(size_type,const hasher &=hasher (),const key_equal &=key_equal (),const allocator_type &=allocator_type ())
```

[Разбор связанной реализации](symbols-1766.md#sym-1765415)

<a id="sym-1765230"></a>

## boost::unordered::unordered_set::unordered_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 86 · prototype

```
boost::unordered::unordered_set::unordered_set(InputIt,InputIt,size_type=boost::unordered::detail::default_bucket_count,const hasher &=hasher (),const key_equal &=key_equal (),const allocator_type &=allocator_type ())
```

[Разбор связанной реализации](symbols-1766.md#sym-1765416)

<a id="sym-1765231"></a>

## boost::unordered::unordered_set::unordered_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 91 · prototype

```
boost::unordered::unordered_set::unordered_set(unordered_set const &)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765417)

<a id="sym-1765232"></a>

## boost::unordered::unordered_set::unordered_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 93 · function

```
boost::unordered::unordered_set::unordered_set(unordered_set && other)
```

AST · строки 93–98

```
95 Инициализирует — : table_(other.table_, boost::unordered::detail::move_tag())
96 Пустое тело функции.
```

<a id="sym-1765233"></a>

## boost::unordered::unordered_set::unordered_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 100 · prototype

```
boost::unordered::unordered_set::unordered_set(allocator_type const &)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765418)

<a id="sym-1765234"></a>

## boost::unordered::unordered_set::unordered_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 102 · prototype

```
boost::unordered::unordered_set::unordered_set(unordered_set const &,allocator_type const &)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765419)

<a id="sym-1765235"></a>

## boost::unordered::unordered_set::unordered_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 104 · prototype

```
boost::unordered::unordered_set::unordered_set(unordered_set &&,allocator_type const &)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765420)

<a id="sym-1765236"></a>

## boost::unordered::unordered_set::unordered_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 106 · prototype

```
boost::unordered::unordered_set::unordered_set(std::initializer_list<value_type>,size_type=boost::unordered::detail::default_bucket_count,const hasher &=hasher (),const key_equal & l=key_equal (),const allocator_type &=allocator_type ())
```

[Разбор связанной реализации](symbols-1766.md#sym-1765421)

<a id="sym-1765237"></a>

## boost::unordered::unordered_set::unordered_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 111 · prototype

```
boost::unordered::unordered_set::unordered_set(size_type,const allocator_type &)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765422)

<a id="sym-1765238"></a>

## boost::unordered::unordered_set::unordered_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 113 · prototype

```
boost::unordered::unordered_set::unordered_set(size_type,const hasher &,const allocator_type &)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765423)

<a id="sym-1765239"></a>

## boost::unordered::unordered_set::unordered_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 116 · prototype

```
boost::unordered::unordered_set::unordered_set(InputIterator,InputIterator,const allocator_type &)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765424)

<a id="sym-1765240"></a>

## boost::unordered::unordered_set::unordered_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 119 · prototype

```
boost::unordered::unordered_set::unordered_set(InputIt,InputIt,size_type,const allocator_type &)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765425)

<a id="sym-1765241"></a>

## boost::unordered::unordered_set::unordered_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 122 · prototype

```
boost::unordered::unordered_set::unordered_set(InputIt,InputIt,size_type,const hasher &,const allocator_type &)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765426)

<a id="sym-1765242"></a>

## boost::unordered::unordered_set::unordered_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 125 · prototype

```
boost::unordered::unordered_set::unordered_set(std::initializer_list<value_type>,const allocator_type &)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765427)

<a id="sym-1765243"></a>

## boost::unordered::unordered_set::unordered_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 127 · prototype

```
boost::unordered::unordered_set::unordered_set(std::initializer_list<value_type>,size_type,const allocator_type &)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765428)

<a id="sym-1765244"></a>

## boost::unordered::unordered_set::unordered_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 130 · prototype

```
boost::unordered::unordered_set::unordered_set(std::initializer_list<value_type>,size_type,const hasher &,const allocator_type &)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765429)

<a id="sym-1765245"></a>

## boost::unordered::unordered_set::~unordered_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 135 · prototype

```
boost::unordered::unordered_set::~unordered_set()
```

[Разбор связанной реализации](symbols-1766.md#sym-1765430)

<a id="sym-1765246"></a>

## boost::unordered::unordered_set::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 139 · function

```
unordered_set & boost::unordered::unordered_set::operator =(unordered_set const & x)
```

Границы Ctags · строки 139–143

```
141 Вызывает table_.assign(x.table_, std::true_type())
142 Возвращает *this
```

<a id="sym-1765247"></a>

## boost::unordered::unordered_set::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 145 · function

```
unordered_set & boost::unordered::unordered_set::operator =(unordered_set && x)
```

Границы Ctags · строки 145–152

```
150 Вызывает table_.move_assign(x.table_, std::true_type())
151 Возвращает *this
```

<a id="sym-1765248"></a>

## boost::unordered::unordered_set::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 154 · prototype

```
unordered_set & boost::unordered::unordered_set::operator =(std::initializer_list<value_type>)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765249"></a>

## boost::unordered::unordered_set::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 156 · function

```
allocator_type boost::unordered::unordered_set::get_allocator() const
```

AST · строки 156–159

```
158 Возвращает allocator_type(table_.node_alloc())
```

<a id="sym-1765250"></a>

## boost::unordered::unordered_set::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 163 · function

```
iterator boost::unordered::unordered_set::begin()
```

AST · строки 163–163

```
163 Возвращает iterator(table_.begin())
```

<a id="sym-1765251"></a>

## boost::unordered::unordered_set::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 165 · function

```
const_iterator boost::unordered::unordered_set::begin() const
```

AST · строки 165–168

```
167 Возвращает const_iterator(table_.begin())
```

<a id="sym-1765252"></a>

## boost::unordered::unordered_set::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 170 · function

```
iterator boost::unordered::unordered_set::end()
```

Возвращает результат iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–170

```
170 Возвращает iterator()
```

<a id="sym-1765253"></a>

## boost::unordered::unordered_set::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 172 · function

```
const_iterator boost::unordered::unordered_set::end() const
```

Возвращает результат const_iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–172

```
172 Возвращает const_iterator()
```

<a id="sym-1765254"></a>

## boost::unordered::unordered_set::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 174 · function

```
const_iterator boost::unordered::unordered_set::cbegin() const
```

AST · строки 174–177

```
176 Возвращает const_iterator(table_.begin())
```

<a id="sym-1765255"></a>

## boost::unordered::unordered_set::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 179 · function

```
const_iterator boost::unordered::unordered_set::cend() const
```

Возвращает результат const_iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–179

```
179 Возвращает const_iterator()
```

<a id="sym-1765256"></a>

## boost::unordered::unordered_set::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 183 · function

```
BOOST_ATTRIBUTE_NODISCARD bool boost::unordered::unordered_set::empty() const
```

Результат определяет оператор == для левого операнда table_.size_ и правого операнда 0.

AST · строки 183–186

```
185 Возвращает table_.size_ == 0
```

<a id="sym-1765257"></a>

## boost::unordered::unordered_set::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 188 · function

```
size_type boost::unordered::unordered_set::size() const
```

AST · строки 188–188

```
188 Возвращает table_.size_
```

<a id="sym-1765258"></a>

## boost::unordered::unordered_set::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 190 · prototype

```
size_type boost::unordered::unordered_set::max_size() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1765259"></a>

## boost::unordered::unordered_set::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 194 · function

```
std::pair<iterator,bool> boost::unordered::unordered_set::emplace(Args &&...args)
```

AST · строки 194–199

```
196 Возвращает table_.emplace_unique( table::extractor::extract(detail::as_const(args)...), std::forward<Args>(args)...)
```

<a id="sym-1765260"></a>

## boost::unordered::unordered_set::emplace_hint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 202 · function

```
iterator boost::unordered::unordered_set::emplace_hint(const_iterator hint,Args &&...args)
```

AST · строки 202–207

```
204 Возвращает table_.emplace_hint_unique(hint, table::extractor::extract(detail::as_const(args)...), std::forward<Args>(args)...)
```

<a id="sym-1765261"></a>

## boost::unordered::unordered_set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 209 · function

```
std::pair<iterator,bool> boost::unordered::unordered_set::insert(value_type const & x)
```

Возвращает результат this->emplace с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–212

```
211 Возвращает this->emplace(x)
```

<a id="sym-1765262"></a>

## boost::unordered::unordered_set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 214 · function

```
std::pair<iterator,bool> boost::unordered::unordered_set::insert(value_type && x)
```

AST · строки 214–217

```
216 Возвращает this->emplace(std::move(x))
```

<a id="sym-1765263"></a>

## boost::unordered::unordered_set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 223 · function

```
boost::enable_if_c<detail::transparent_non_iterable<Key,unordered_set>::value,std::pair<iterator,bool>>::type boost::unordered::unordered_set::insert(Key && k)
```

AST · строки 223–226

```
225 Возвращает table_.try_emplace_unique(std::forward<Key>(k))
```

<a id="sym-1765264"></a>

## boost::unordered::unordered_set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 228 · function

```
iterator boost::unordered::unordered_set::insert(const_iterator hint,value_type const & x)
```

Возвращает результат this->emplace_hint с аргументами hint, x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–231

```
230 Возвращает this->emplace_hint(hint, x)
```

<a id="sym-1765265"></a>

## boost::unordered::unordered_set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 233 · function

```
iterator boost::unordered::unordered_set::insert(const_iterator hint,value_type && x)
```

AST · строки 233–236

```
235 Возвращает this->emplace_hint(hint, std::move(x))
```

<a id="sym-1765266"></a>

## boost::unordered::unordered_set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 242 · function

```
boost::enable_if_c<detail::transparent_non_iterable<Key,unordered_set>::value,iterator>::type boost::unordered::unordered_set::insert(const_iterator hint,Key && k)
```

AST · строки 242–245

```
244 Возвращает table_.try_emplace_hint_unique(hint, std::forward<Key>(k))
```

<a id="sym-1765267"></a>

## boost::unordered::unordered_set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 247 · prototype

```
void boost::unordered::unordered_set::insert(InputIt,InputIt)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765433)

<a id="sym-1765268"></a>

## boost::unordered::unordered_set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 249 · prototype

```
void boost::unordered::unordered_set::insert(std::initializer_list<value_type>)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765434)

<a id="sym-1765269"></a>

## boost::unordered::unordered_set::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 253 · function

```
node_type boost::unordered::unordered_set::extract(const_iterator position)
```

AST · строки 253–258

```
255 Возвращает node_type( table_.extract_by_iterator_unique(position), allocator_type(table_.node_alloc()))
```

<a id="sym-1765270"></a>

## boost::unordered::unordered_set::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 260 · function

```
node_type boost::unordered::unordered_set::extract(const key_type & k)
```

AST · строки 260–265

```
262 Возвращает node_type( table_.extract_by_key_impl(k), allocator_type(table_.node_alloc()))
```

<a id="sym-1765271"></a>

## boost::unordered::unordered_set::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 271 · function

```
boost::enable_if_c<detail::transparent_non_iterable<Key,unordered_set>::value,node_type>::type boost::unordered::unordered_set::extract(const Key & k)
```

AST · строки 271–276

```
273 Возвращает node_type( table_.extract_by_key_impl(k), allocator_type(table_.node_alloc()))
```

<a id="sym-1765272"></a>

## boost::unordered::unordered_set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 278 · function

```
insert_return_type boost::unordered::unordered_set::insert(node_type && np)
```

AST · строки 278–283

```
280 Объявляет — insert_return_type result;
281 Вызывает table_.move_insert_node_type_unique(np, result)
282 Возвращает result
```

<a id="sym-1765273"></a>

## boost::unordered::unordered_set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 285 · function

```
iterator boost::unordered::unordered_set::insert(const_iterator hint,node_type && np)
```

Возвращает результат table_.move_insert_node_type_with_hint_unique с аргументами hint, np. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 285–288

```
287 Возвращает table_.move_insert_node_type_with_hint_unique(hint, np)
```

<a id="sym-1765274"></a>

## boost::unordered::unordered_set::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 290 · prototype

```
iterator boost::unordered::unordered_set::erase(const_iterator)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765435)

<a id="sym-1765275"></a>

## boost::unordered::unordered_set::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 291 · prototype

```
size_type boost::unordered::unordered_set::erase(const key_type &)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765436)

<a id="sym-1765276"></a>

## boost::unordered::unordered_set::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 292 · prototype

```
iterator boost::unordered::unordered_set::erase(const_iterator,const_iterator)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765437)

<a id="sym-1765277"></a>

## boost::unordered::unordered_set::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 298 · function

```
boost::enable_if_c<detail::transparent_non_iterable<Key,unordered_set>::value,size_type>::type boost::unordered::unordered_set::erase(Key && k)
```

AST · строки 298–301

```
300 Возвращает table_.erase_key_unique_impl(std::forward<Key>(k))
```

<a id="sym-1765278"></a>

## boost::unordered::unordered_set::quick_erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 304 · function

```
BOOST_UNORDERED_DEPRECATED ("Use erase instead")void boost::unordered::unordered_set::quick_erase(const_iterator it)
```

Передаёт управление erase с аргументами it. Сам вызов записан как отдельная инструкция.

AST · строки 304–304

```
304 Вызывает erase(it)
```

<a id="sym-1765279"></a>

## boost::unordered::unordered_set::erase_return_void

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 306 · function

```
BOOST_UNORDERED_DEPRECATED ("Use erase instead")void boost::unordered::unordered_set::erase_return_void(const_iterator it)
```

Передаёт управление erase с аргументами it. Сам вызов записан как отдельная инструкция.

AST · строки 306–306

```
306 Вызывает erase(it)
```

<a id="sym-1765280"></a>

## boost::unordered::unordered_set::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 308 · prototype

```
void boost::unordered::unordered_set::swap(unordered_set &)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765438)

<a id="sym-1765281"></a>

## boost::unordered::unordered_set::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 312 · function

```
void boost::unordered::unordered_set::clear()
```

Передаёт управление table_.clear_impl без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 312–312

```
312 Вызывает table_.clear_impl()
```

<a id="sym-1765282"></a>

## boost::unordered::unordered_set::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 315 · prototype

```
void boost::unordered::unordered_set::merge(boost::unordered_set<T,H2,P2,A> & source)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765441)

<a id="sym-1765283"></a>

## boost::unordered::unordered_set::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 318 · prototype

```
void boost::unordered::unordered_set::merge(boost::unordered_set<T,H2,P2,A> && source)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765442)

<a id="sym-1765284"></a>

## boost::unordered::unordered_set::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 321 · prototype

```
void boost::unordered::unordered_set::merge(boost::unordered_multiset<T,H2,P2,A> & source)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765443)

<a id="sym-1765285"></a>

## boost::unordered::unordered_set::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 324 · prototype

```
void boost::unordered::unordered_set::merge(boost::unordered_multiset<T,H2,P2,A> && source)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765444)

<a id="sym-1765286"></a>

## boost::unordered::unordered_set::hash_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 328 · prototype

```
hasher boost::unordered::unordered_set::hash_function() const
```

[Разбор связанной реализации](symbols-1766.md#sym-1765439)

<a id="sym-1765287"></a>

## boost::unordered::unordered_set::key_eq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 329 · prototype

```
key_equal boost::unordered::unordered_set::key_eq() const
```

[Разбор связанной реализации](symbols-1766.md#sym-1765440)

<a id="sym-1765288"></a>

## boost::unordered::unordered_set::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 333 · prototype

```
const_iterator boost::unordered::unordered_set::find(const key_type &) const
```

[Разбор связанной реализации](symbols-1766.md#sym-1765445)

<a id="sym-1765289"></a>

## boost::unordered::unordered_set::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 338 · function

```
boost::enable_if_c<detail::are_transparent<Key,H,P>::value,const_iterator>::type boost::unordered::unordered_set::find(const Key & k) const
```

AST · строки 338–341

```
340 Возвращает const_iterator(table_.find(k))
```

<a id="sym-1765290"></a>

## boost::unordered::unordered_set::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 345 · prototype

```
const_iterator boost::unordered::unordered_set::find(CompatibleKey const &,CompatibleHash const &,CompatiblePredicate const &) const
```

[Разбор связанной реализации](symbols-1766.md#sym-1765446)

<a id="sym-1765291"></a>

## boost::unordered::unordered_set::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 348 · function

```
bool boost::unordered::unordered_set::contains(key_type const & k) const
```

AST · строки 348–351

```
350 Возвращает table_.find(k) != this->end()
```

<a id="sym-1765292"></a>

## boost::unordered::unordered_set::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 356 · function

```
boost::enable_if_c<detail::are_transparent<Key,H,P>::value,bool>::type boost::unordered::unordered_set::contains(const Key & k) const
```

AST · строки 356–359

```
358 Возвращает table_.find(k) != this->end()
```

<a id="sym-1765293"></a>

## boost::unordered::unordered_set::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 361 · prototype

```
size_type boost::unordered::unordered_set::count(const key_type &) const
```

[Разбор связанной реализации](symbols-1766.md#sym-1765447)

<a id="sym-1765294"></a>

## boost::unordered::unordered_set::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 366 · function

```
boost::enable_if_c<detail::are_transparent<Key,H,P>::value,size_type>::type boost::unordered::unordered_set::count(const Key & k) const
```

AST · строки 366–369

```
368 Возвращает table_.find(k) != this->end() ? 1 : 0
```

<a id="sym-1765295"></a>

## boost::unordered::unordered_set::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 371 · prototype

```
std::pair<const_iterator,const_iterator> boost::unordered::unordered_set::equal_range(const key_type &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1765296"></a>

## boost::unordered::unordered_set::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 377 · function

```
boost::enable_if_c<detail::are_transparent<Key,H,P>::value,std::pair<const_iterator,const_iterator>>::type boost::unordered::unordered_set::equal_range(Key const & k) const
```

AST · строки 377–386

```
379 Объявляет — iterator n = table_.find(k);
380 Объявляет — iterator m = n;
381 Если (m != this->end())
382   Операция — ++m
385 Возвращает std::make_pair(const_iterator(n), const_iterator(m))
```

<a id="sym-1765297"></a>

## boost::unordered::unordered_set::bucket_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 390 · function

```
size_type boost::unordered::unordered_set::bucket_count() const
```

Возвращает результат table_.bucket_count без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 390–390

```
390 Возвращает table_.bucket_count()
```

<a id="sym-1765298"></a>

## boost::unordered::unordered_set::max_bucket_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 392 · function

```
size_type boost::unordered::unordered_set::max_bucket_count() const
```

Возвращает результат table_.max_bucket_count без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 392–395

```
394 Возвращает table_.max_bucket_count()
```

<a id="sym-1765299"></a>

## boost::unordered::unordered_set::bucket_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 397 · prototype

```
size_type boost::unordered::unordered_set::bucket_size(size_type) const
```

[Разбор связанной реализации](symbols-1766.md#sym-1765449)

<a id="sym-1765300"></a>

## boost::unordered::unordered_set::bucket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 399 · function

```
size_type boost::unordered::unordered_set::bucket(const key_type & k) const
```

AST · строки 399–402

```
401 Возвращает table_.hash_to_bucket(table_.hash(k))
```

<a id="sym-1765301"></a>

## boost::unordered::unordered_set::bucket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 407 · function

```
boost::enable_if_c<detail::are_transparent<Key,H,P>::value,size_type>::type boost::unordered::unordered_set::bucket(Key && k) const
```

AST · строки 407–410

```
409 Возвращает table_.hash_to_bucket(table_.hash(std::forward<Key>(k)))
```

<a id="sym-1765302"></a>

## boost::unordered::unordered_set::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 412 · function

```
local_iterator boost::unordered::unordered_set::begin(size_type n)
```

AST · строки 412–415

```
414 Возвращает local_iterator(table_.begin(n))
```

<a id="sym-1765303"></a>

## boost::unordered::unordered_set::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 417 · function

```
const_local_iterator boost::unordered::unordered_set::begin(size_type n) const
```

AST · строки 417–420

```
419 Возвращает const_local_iterator(table_.begin(n))
```

<a id="sym-1765304"></a>

## boost::unordered::unordered_set::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 422 · function

```
local_iterator boost::unordered::unordered_set::end(size_type)
```

Возвращает результат local_iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 422–422

```
422 Возвращает local_iterator()
```

<a id="sym-1765305"></a>

## boost::unordered::unordered_set::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 424 · function

```
const_local_iterator boost::unordered::unordered_set::end(size_type) const
```

Возвращает результат const_local_iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 424–427

```
426 Возвращает const_local_iterator()
```

<a id="sym-1765306"></a>

## boost::unordered::unordered_set::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 429 · function

```
const_local_iterator boost::unordered::unordered_set::cbegin(size_type n) const
```

AST · строки 429–432

```
431 Возвращает const_local_iterator(table_.begin(n))
```

<a id="sym-1765307"></a>

## boost::unordered::unordered_set::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 434 · function

```
const_local_iterator boost::unordered::unordered_set::cend(size_type) const
```

Возвращает результат const_local_iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 434–437

```
436 Возвращает const_local_iterator()
```

<a id="sym-1765308"></a>

## boost::unordered::unordered_set::load_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 441 · prototype

```
float boost::unordered::unordered_set::load_factor() const
```

[Разбор связанной реализации](symbols-1766.md#sym-1765450)

<a id="sym-1765309"></a>

## boost::unordered::unordered_set::max_load_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 442 · function

```
float boost::unordered::unordered_set::max_load_factor() const
```

AST · строки 442–442

```
442 Возвращает table_.mlf_
```

<a id="sym-1765310"></a>

## boost::unordered::unordered_set::max_load_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 443 · prototype

```
void boost::unordered::unordered_set::max_load_factor(float)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765451)

<a id="sym-1765311"></a>

## boost::unordered::unordered_set::rehash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 444 · prototype

```
void boost::unordered::unordered_set::rehash(size_type)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765452)

<a id="sym-1765312"></a>

## boost::unordered::unordered_set::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 445 · prototype

```
void boost::unordered::unordered_set::reserve(size_type)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765453)

<a id="sym-1765313"></a>

## boost::unordered::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 456 · function

```
void boost::unordered::serialize(Archive & ar,unordered_set<K,H,P,A> & c,unsigned int version)
```

Передаёт управление detail::serialize_fca_container с аргументами ar, c, version. Сам вызов записан как отдельная инструкция.

AST · строки 456–460

```
459 Вызывает detail::serialize_fca_container(ar, c, version)
```

<a id="sym-1765314"></a>

## boost::unordered::unordered_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 475 · prototype

```
boost::unordered::unordered_set(InputIterator,InputIterator,std::size_t=boost::unordered::detail::default_bucket_count,Hash=Hash (),Pred=Pred (),Allocator=Allocator ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1765315"></a>

## boost::unordered::unordered_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 486 · prototype

```
boost::unordered::unordered_set(std::initializer_list<T>,std::size_t=boost::unordered::detail::default_bucket_count,Hash=Hash (),Pred=Pred (),Allocator=Allocator ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1765316"></a>

## boost::unordered::unordered_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 494 · prototype

```
boost::unordered::unordered_set(InputIterator,InputIterator,std::size_t,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765317"></a>

## boost::unordered::unordered_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 504 · prototype

```
boost::unordered::unordered_set(InputIterator,InputIterator,std::size_t,Hash,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765318"></a>

## boost::unordered::unordered_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 512 · prototype

```
boost::unordered::unordered_set(std::initializer_list<T>,std::size_t,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765319"></a>

## boost::unordered::unordered_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 518 · prototype

```
boost::unordered::unordered_set(std::initializer_list<T>,std::size_t,Hash,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765320"></a>

## boost::unordered::unordered_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 524 · prototype

```
boost::unordered::unordered_set(InputIterator,InputIterator,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765321"></a>

## boost::unordered::unordered_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 532 · prototype

```
boost::unordered::unordered_set(std::initializer_list<T>,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765322"></a>

## boost::unordered::unordered_multiset::unordered_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 576 · prototype

```
boost::unordered::unordered_multiset::unordered_multiset()
```

[Разбор связанной реализации](symbols-1766.md#sym-1765458)

<a id="sym-1765323"></a>

## boost::unordered::unordered_multiset::unordered_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 578 · prototype

```
boost::unordered::unordered_multiset::unordered_multiset(size_type,const hasher &=hasher (),const key_equal &=key_equal (),const allocator_type &=allocator_type ())
```

[Разбор связанной реализации](symbols-1766.md#sym-1765459)

<a id="sym-1765324"></a>

## boost::unordered::unordered_multiset::unordered_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 583 · prototype

```
boost::unordered::unordered_multiset::unordered_multiset(InputIt,InputIt,size_type=boost::unordered::detail::default_bucket_count,const hasher &=hasher (),const key_equal &=key_equal (),const allocator_type &=allocator_type ())
```

[Разбор связанной реализации](symbols-1766.md#sym-1765460)

<a id="sym-1765325"></a>

## boost::unordered::unordered_multiset::unordered_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 588 · prototype

```
boost::unordered::unordered_multiset::unordered_multiset(unordered_multiset const &)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765461)

<a id="sym-1765326"></a>

## boost::unordered::unordered_multiset::unordered_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 590 · function

```
boost::unordered::unordered_multiset::unordered_multiset(unordered_multiset && other)
```

AST · строки 590–595

```
592 Инициализирует — : table_(other.table_, boost::unordered::detail::move_tag())
593 Пустое тело функции.
```

<a id="sym-1765327"></a>

## boost::unordered::unordered_multiset::unordered_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 597 · prototype

```
boost::unordered::unordered_multiset::unordered_multiset(allocator_type const &)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765462)

<a id="sym-1765328"></a>

## boost::unordered::unordered_multiset::unordered_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 599 · prototype

```
boost::unordered::unordered_multiset::unordered_multiset(unordered_multiset const &,allocator_type const &)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765463)

<a id="sym-1765329"></a>

## boost::unordered::unordered_multiset::unordered_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 601 · prototype

```
boost::unordered::unordered_multiset::unordered_multiset(unordered_multiset &&,allocator_type const &)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765464)

<a id="sym-1765330"></a>

## boost::unordered::unordered_multiset::unordered_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 603 · prototype

```
boost::unordered::unordered_multiset::unordered_multiset(std::initializer_list<value_type>,size_type=boost::unordered::detail::default_bucket_count,const hasher &=hasher (),const key_equal & l=key_equal (),const allocator_type &=allocator_type ())
```

[Разбор связанной реализации](symbols-1766.md#sym-1765465)

<a id="sym-1765331"></a>

## boost::unordered::unordered_multiset::unordered_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 608 · prototype

```
boost::unordered::unordered_multiset::unordered_multiset(size_type,const allocator_type &)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765466)

<a id="sym-1765332"></a>

## boost::unordered::unordered_multiset::unordered_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 610 · prototype

```
boost::unordered::unordered_multiset::unordered_multiset(size_type,const hasher &,const allocator_type &)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765467)

<a id="sym-1765333"></a>

## boost::unordered::unordered_multiset::unordered_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 614 · prototype

```
boost::unordered::unordered_multiset::unordered_multiset(InputIterator,InputIterator,const allocator_type &)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765468)

<a id="sym-1765334"></a>

## boost::unordered::unordered_multiset::unordered_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 617 · prototype

```
boost::unordered::unordered_multiset::unordered_multiset(InputIt,InputIt,size_type,const allocator_type &)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765469)

<a id="sym-1765335"></a>

## boost::unordered::unordered_multiset::unordered_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 620 · prototype

```
boost::unordered::unordered_multiset::unordered_multiset(InputIt,InputIt,size_type,const hasher &,const allocator_type &)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765470)

<a id="sym-1765336"></a>

## boost::unordered::unordered_multiset::unordered_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 623 · prototype

```
boost::unordered::unordered_multiset::unordered_multiset(std::initializer_list<value_type>,const allocator_type &)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765471)

<a id="sym-1765337"></a>

## boost::unordered::unordered_multiset::unordered_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 626 · prototype

```
boost::unordered::unordered_multiset::unordered_multiset(std::initializer_list<value_type>,size_type,const allocator_type &)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765472)

<a id="sym-1765338"></a>

## boost::unordered::unordered_multiset::unordered_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 629 · prototype

```
boost::unordered::unordered_multiset::unordered_multiset(std::initializer_list<value_type>,size_type,const hasher &,const allocator_type &)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765473)

<a id="sym-1765339"></a>

## boost::unordered::unordered_multiset::~unordered_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 634 · prototype

```
boost::unordered::unordered_multiset::~unordered_multiset()
```

[Разбор связанной реализации](symbols-1766.md#sym-1765474)

<a id="sym-1765340"></a>

## boost::unordered::unordered_multiset::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 637 · function

```
unordered_multiset & boost::unordered::unordered_multiset::operator =(unordered_multiset const & x)
```

Границы Ctags · строки 637–641

```
639 Вызывает table_.assign(x.table_, std::false_type())
640 Возвращает *this
```

<a id="sym-1765341"></a>

## boost::unordered::unordered_multiset::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 643 · function

```
unordered_multiset & boost::unordered::unordered_multiset::operator =(unordered_multiset && x)
```

Границы Ctags · строки 643–650

```
648 Вызывает table_.move_assign(x.table_, std::false_type())
649 Возвращает *this
```

<a id="sym-1765342"></a>

## boost::unordered::unordered_multiset::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 652 · prototype

```
unordered_multiset & boost::unordered::unordered_multiset::operator =(std::initializer_list<value_type>)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765343"></a>

## boost::unordered::unordered_multiset::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 654 · function

```
allocator_type boost::unordered::unordered_multiset::get_allocator() const
```

AST · строки 654–657

```
656 Возвращает allocator_type(table_.node_alloc())
```

<a id="sym-1765344"></a>

## boost::unordered::unordered_multiset::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 661 · function

```
iterator boost::unordered::unordered_multiset::begin()
```

AST · строки 661–661

```
661 Возвращает iterator(table_.begin())
```

<a id="sym-1765345"></a>

## boost::unordered::unordered_multiset::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 663 · function

```
const_iterator boost::unordered::unordered_multiset::begin() const
```

AST · строки 663–666

```
665 Возвращает const_iterator(table_.begin())
```

<a id="sym-1765346"></a>

## boost::unordered::unordered_multiset::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 668 · function

```
iterator boost::unordered::unordered_multiset::end()
```

Возвращает результат iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 668–668

```
668 Возвращает iterator()
```

<a id="sym-1765347"></a>

## boost::unordered::unordered_multiset::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 670 · function

```
const_iterator boost::unordered::unordered_multiset::end() const
```

Возвращает результат const_iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 670–670

```
670 Возвращает const_iterator()
```

<a id="sym-1765348"></a>

## boost::unordered::unordered_multiset::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 672 · function

```
const_iterator boost::unordered::unordered_multiset::cbegin() const
```

AST · строки 672–675

```
674 Возвращает const_iterator(table_.begin())
```

<a id="sym-1765349"></a>

## boost::unordered::unordered_multiset::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 677 · function

```
const_iterator boost::unordered::unordered_multiset::cend() const
```

Возвращает результат const_iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 677–677

```
677 Возвращает const_iterator()
```

<a id="sym-1765350"></a>

## boost::unordered::unordered_multiset::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 681 · function

```
BOOST_ATTRIBUTE_NODISCARD bool boost::unordered::unordered_multiset::empty() const
```

Результат определяет оператор == для левого операнда table_.size_ и правого операнда 0.

AST · строки 681–684

```
683 Возвращает table_.size_ == 0
```

<a id="sym-1765351"></a>

## boost::unordered::unordered_multiset::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 686 · function

```
size_type boost::unordered::unordered_multiset::size() const
```

AST · строки 686–686

```
686 Возвращает table_.size_
```

<a id="sym-1765352"></a>

## boost::unordered::unordered_multiset::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 688 · prototype

```
size_type boost::unordered::unordered_multiset::max_size() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1765353"></a>

## boost::unordered::unordered_multiset::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 692 · function

```
iterator boost::unordered::unordered_multiset::emplace(Args &&...args)
```

AST · строки 692–697

```
694 Возвращает iterator(table_.emplace_equiv( boost::unordered::detail::func::construct_node_from_args( table_.node_alloc(), std::forward<Args>(args)...)))
```

<a id="sym-1765354"></a>

## boost::unordered::unordered_multiset::emplace_hint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 700 · function

```
iterator boost::unordered::unordered_multiset::emplace_hint(const_iterator hint,Args &&...args)
```

AST · строки 700–705

```
702 Возвращает iterator(table_.emplace_hint_equiv( hint, boost::unordered::detail::func::construct_node_from_args( table_.node_alloc(), std::forward<Args>(args)...)))
```

<a id="sym-1765355"></a>

## boost::unordered::unordered_multiset::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 707 · function

```
iterator boost::unordered::unordered_multiset::insert(value_type const & x)
```

Возвращает результат this->emplace с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 707–707

```
707 Возвращает this->emplace(x)
```

<a id="sym-1765356"></a>

## boost::unordered::unordered_multiset::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 709 · function

```
iterator boost::unordered::unordered_multiset::insert(value_type && x)
```

AST · строки 709–709

```
709 Возвращает this->emplace(std::move(x))
```

<a id="sym-1765357"></a>

## boost::unordered::unordered_multiset::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 711 · function

```
iterator boost::unordered::unordered_multiset::insert(const_iterator hint,value_type const & x)
```

Возвращает результат this->emplace_hint с аргументами hint, x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 711–714

```
713 Возвращает this->emplace_hint(hint, x)
```

<a id="sym-1765358"></a>

## boost::unordered::unordered_multiset::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 716 · function

```
iterator boost::unordered::unordered_multiset::insert(const_iterator hint,value_type && x)
```

AST · строки 716–719

```
718 Возвращает this->emplace_hint(hint, std::move(x))
```

<a id="sym-1765359"></a>

## boost::unordered::unordered_multiset::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 721 · prototype

```
void boost::unordered::unordered_multiset::insert(InputIt,InputIt)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765477)

<a id="sym-1765360"></a>

## boost::unordered::unordered_multiset::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 723 · prototype

```
void boost::unordered::unordered_multiset::insert(std::initializer_list<value_type>)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765478)

<a id="sym-1765361"></a>

## boost::unordered::unordered_multiset::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 727 · function

```
node_type boost::unordered::unordered_multiset::extract(const_iterator position)
```

AST · строки 727–731

```
729 Возвращает node_type( table_.extract_by_iterator_equiv(position), table_.node_alloc())
```

<a id="sym-1765362"></a>

## boost::unordered::unordered_multiset::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 733 · function

```
node_type boost::unordered::unordered_multiset::extract(const key_type & k)
```

AST · строки 733–736

```
735 Возвращает node_type(table_.extract_by_key_impl(k), table_.node_alloc())
```

<a id="sym-1765363"></a>

## boost::unordered::unordered_multiset::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 742 · function

```
boost::enable_if_c<detail::transparent_non_iterable<Key,unordered_multiset>::value,node_type>::type boost::unordered::unordered_multiset::extract(const Key & k)
```

AST · строки 742–745

```
744 Возвращает node_type(table_.extract_by_key_impl(k), table_.node_alloc())
```

<a id="sym-1765364"></a>

## boost::unordered::unordered_multiset::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 747 · function

```
iterator boost::unordered::unordered_multiset::insert(node_type && np)
```

Возвращает результат table_.move_insert_node_type_equiv с аргументами np. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 747–750

```
749 Возвращает table_.move_insert_node_type_equiv(np)
```

<a id="sym-1765365"></a>

## boost::unordered::unordered_multiset::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 752 · function

```
iterator boost::unordered::unordered_multiset::insert(const_iterator hint,node_type && np)
```

Возвращает результат table_.move_insert_node_type_with_hint_equiv с аргументами hint, np. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 752–755

```
754 Возвращает table_.move_insert_node_type_with_hint_equiv(hint, np)
```

<a id="sym-1765366"></a>

## boost::unordered::unordered_multiset::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 757 · prototype

```
iterator boost::unordered::unordered_multiset::erase(const_iterator)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765479)

<a id="sym-1765367"></a>

## boost::unordered::unordered_multiset::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 758 · prototype

```
size_type boost::unordered::unordered_multiset::erase(const key_type &)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765480)

<a id="sym-1765368"></a>

## boost::unordered::unordered_multiset::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 764 · function

```
boost::enable_if_c<detail::transparent_non_iterable<Key,unordered_multiset>::value,size_type>::type boost::unordered::unordered_multiset::erase(const Key & k)
```

Возвращает результат table_.erase_key_equiv_impl с аргументами k. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 764–767

```
766 Возвращает table_.erase_key_equiv_impl(k)
```

<a id="sym-1765369"></a>

## boost::unordered::unordered_multiset::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 769 · prototype

```
iterator boost::unordered::unordered_multiset::erase(const_iterator,const_iterator)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765481)

<a id="sym-1765370"></a>

## boost::unordered::unordered_multiset::quick_erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 771 · function

```
BOOST_UNORDERED_DEPRECATED ("Use erase instead")void boost::unordered::unordered_multiset::quick_erase(const_iterator it)
```

Передаёт управление erase с аргументами it. Сам вызов записан как отдельная инструкция.

AST · строки 771–771

```
771 Вызывает erase(it)
```

<a id="sym-1765371"></a>

## boost::unordered::unordered_multiset::erase_return_void

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 773 · function

```
BOOST_UNORDERED_DEPRECATED ("Use erase instead")void boost::unordered::unordered_multiset::erase_return_void(const_iterator it)
```

Передаёт управление erase с аргументами it. Сам вызов записан как отдельная инструкция.

AST · строки 773–773

```
773 Вызывает erase(it)
```

<a id="sym-1765372"></a>

## boost::unordered::unordered_multiset::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 775 · prototype

```
void boost::unordered::unordered_multiset::swap(unordered_multiset &)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765482)

<a id="sym-1765373"></a>

## boost::unordered::unordered_multiset::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 779 · function

```
void boost::unordered::unordered_multiset::clear()
```

Передаёт управление table_.clear_impl без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 779–779

```
779 Вызывает table_.clear_impl()
```

<a id="sym-1765374"></a>

## boost::unordered::unordered_multiset::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 782 · prototype

```
void boost::unordered::unordered_multiset::merge(boost::unordered_multiset<T,H2,P2,A> & source)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765485)

<a id="sym-1765375"></a>

## boost::unordered::unordered_multiset::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 785 · prototype

```
void boost::unordered::unordered_multiset::merge(boost::unordered_multiset<T,H2,P2,A> && source)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765486)

<a id="sym-1765376"></a>

## boost::unordered::unordered_multiset::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 788 · prototype

```
void boost::unordered::unordered_multiset::merge(boost::unordered_set<T,H2,P2,A> & source)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765487)

<a id="sym-1765377"></a>

## boost::unordered::unordered_multiset::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 791 · prototype

```
void boost::unordered::unordered_multiset::merge(boost::unordered_set<T,H2,P2,A> && source)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765488)

<a id="sym-1765378"></a>

## boost::unordered::unordered_multiset::hash_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 795 · prototype

```
hasher boost::unordered::unordered_multiset::hash_function() const
```

[Разбор связанной реализации](symbols-1766.md#sym-1765483)

<a id="sym-1765379"></a>

## boost::unordered::unordered_multiset::key_eq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 796 · prototype

```
key_equal boost::unordered::unordered_multiset::key_eq() const
```

[Разбор связанной реализации](symbols-1766.md#sym-1765484)

<a id="sym-1765380"></a>

## boost::unordered::unordered_multiset::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 800 · prototype

```
const_iterator boost::unordered::unordered_multiset::find(const key_type &) const
```

[Разбор связанной реализации](symbols-1766.md#sym-1765489)

<a id="sym-1765381"></a>

## boost::unordered::unordered_multiset::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 805 · function

```
boost::enable_if_c<detail::are_transparent<Key,H,P>::value,const_iterator>::type boost::unordered::unordered_multiset::find(const Key & k) const
```

Возвращает результат table_.find с аргументами k. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 805–808

```
807 Возвращает table_.find(k)
```

<a id="sym-1765382"></a>

## boost::unordered::unordered_multiset::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 812 · prototype

```
const_iterator boost::unordered::unordered_multiset::find(CompatibleKey const &,CompatibleHash const &,CompatiblePredicate const &) const
```

[Разбор связанной реализации](symbols-1766.md#sym-1765490)

<a id="sym-1765383"></a>

## boost::unordered::unordered_multiset::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 815 · function

```
bool boost::unordered::unordered_multiset::contains(const key_type & k) const
```

AST · строки 815–818

```
817 Возвращает table_.find(k) != this->end()
```

<a id="sym-1765384"></a>

## boost::unordered::unordered_multiset::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 823 · function

```
boost::enable_if_c<detail::are_transparent<Key,H,P>::value,bool>::type boost::unordered::unordered_multiset::contains(const Key & k) const
```

AST · строки 823–826

```
825 Возвращает table_.find(k) != this->end()
```

<a id="sym-1765385"></a>

## boost::unordered::unordered_multiset::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 828 · prototype

```
size_type boost::unordered::unordered_multiset::count(const key_type &) const
```

[Разбор связанной реализации](symbols-1766.md#sym-1765491)

<a id="sym-1765386"></a>

## boost::unordered::unordered_multiset::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 833 · function

```
boost::enable_if_c<detail::are_transparent<Key,H,P>::value,size_type>::type boost::unordered::unordered_multiset::count(const Key & k) const
```

Возвращает результат table_.group_count с аргументами k. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 833–836

```
835 Возвращает table_.group_count(k)
```

<a id="sym-1765387"></a>

## boost::unordered::unordered_multiset::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 838 · prototype

```
std::pair<const_iterator,const_iterator> boost::unordered::unordered_multiset::equal_range(const key_type &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1765388"></a>

## boost::unordered::unordered_multiset::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 844 · function

```
boost::enable_if_c<detail::are_transparent<Key,H,P>::value,std::pair<const_iterator,const_iterator>>::type boost::unordered::unordered_multiset::equal_range(const Key & k) const
```

AST · строки 844–849

```
846 Объявляет — iterator first = table_.find(k);
847 Объявляет — iterator last = table_.next_group(k, first);
848 Возвращает std::make_pair(const_iterator(first), const_iterator(last))
```

<a id="sym-1765389"></a>

## boost::unordered::unordered_multiset::bucket_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 853 · function

```
size_type boost::unordered::unordered_multiset::bucket_count() const
```

Возвращает результат table_.bucket_count без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 853–853

```
853 Возвращает table_.bucket_count()
```

<a id="sym-1765390"></a>

## boost::unordered::unordered_multiset::max_bucket_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 855 · function

```
size_type boost::unordered::unordered_multiset::max_bucket_count() const
```

Возвращает результат table_.max_bucket_count без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 855–858

```
857 Возвращает table_.max_bucket_count()
```

<a id="sym-1765391"></a>

## boost::unordered::unordered_multiset::bucket_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 860 · prototype

```
size_type boost::unordered::unordered_multiset::bucket_size(size_type) const
```

[Разбор связанной реализации](symbols-1766.md#sym-1765493)

<a id="sym-1765392"></a>

## boost::unordered::unordered_multiset::bucket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 862 · function

```
size_type boost::unordered::unordered_multiset::bucket(const key_type & k) const
```

AST · строки 862–865

```
864 Возвращает table_.hash_to_bucket(table_.hash(k))
```

<a id="sym-1765393"></a>

## boost::unordered::unordered_multiset::bucket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 870 · function

```
boost::enable_if_c<detail::are_transparent<Key,H,P>::value,size_type>::type boost::unordered::unordered_multiset::bucket(Key && k) const
```

AST · строки 870–873

```
872 Возвращает table_.hash_to_bucket(table_.hash(std::forward<Key>(k)))
```

<a id="sym-1765394"></a>

## boost::unordered::unordered_multiset::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 875 · function

```
local_iterator boost::unordered::unordered_multiset::begin(size_type n)
```

AST · строки 875–878

```
877 Возвращает local_iterator(table_.begin(n))
```

<a id="sym-1765395"></a>

## boost::unordered::unordered_multiset::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 880 · function

```
const_local_iterator boost::unordered::unordered_multiset::begin(size_type n) const
```

AST · строки 880–883

```
882 Возвращает const_local_iterator(table_.begin(n))
```

<a id="sym-1765396"></a>

## boost::unordered::unordered_multiset::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 885 · function

```
local_iterator boost::unordered::unordered_multiset::end(size_type)
```

Возвращает результат local_iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 885–885

```
885 Возвращает local_iterator()
```

<a id="sym-1765397"></a>

## boost::unordered::unordered_multiset::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 887 · function

```
const_local_iterator boost::unordered::unordered_multiset::end(size_type) const
```

Возвращает результат const_local_iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 887–890

```
889 Возвращает const_local_iterator()
```

<a id="sym-1765398"></a>

## boost::unordered::unordered_multiset::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 892 · function

```
const_local_iterator boost::unordered::unordered_multiset::cbegin(size_type n) const
```

AST · строки 892–895

```
894 Возвращает const_local_iterator(table_.begin(n))
```

<a id="sym-1765399"></a>

## boost::unordered::unordered_multiset::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 897 · function

```
const_local_iterator boost::unordered::unordered_multiset::cend(size_type) const
```

Возвращает результат const_local_iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 897–900

```
899 Возвращает const_local_iterator()
```

<a id="sym-1765400"></a>

## boost::unordered::unordered_multiset::load_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 904 · prototype

```
float boost::unordered::unordered_multiset::load_factor() const
```

[Разбор связанной реализации](symbols-1766.md#sym-1765494)

<a id="sym-1765401"></a>

## boost::unordered::unordered_multiset::max_load_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 905 · function

```
float boost::unordered::unordered_multiset::max_load_factor() const
```

AST · строки 905–905

```
905 Возвращает table_.mlf_
```

<a id="sym-1765402"></a>

## boost::unordered::unordered_multiset::max_load_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 906 · prototype

```
void boost::unordered::unordered_multiset::max_load_factor(float)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765495)

<a id="sym-1765403"></a>

## boost::unordered::unordered_multiset::rehash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 907 · prototype

```
void boost::unordered::unordered_multiset::rehash(size_type)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765496)

<a id="sym-1765404"></a>

## boost::unordered::unordered_multiset::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 908 · prototype

```
void boost::unordered::unordered_multiset::reserve(size_type)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765497)

<a id="sym-1765405"></a>

## boost::unordered::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 919 · function

```
void boost::unordered::serialize(Archive & ar,unordered_multiset<K,H,P,A> & c,unsigned int version)
```

Передаёт управление detail::serialize_fca_container с аргументами ar, c, version. Сам вызов записан как отдельная инструкция.

AST · строки 919–923

```
922 Вызывает detail::serialize_fca_container(ar, c, version)
```

<a id="sym-1765406"></a>

## boost::unordered::unordered_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 938 · prototype

```
boost::unordered::unordered_multiset(InputIterator,InputIterator,std::size_t=boost::unordered::detail::default_bucket_count,Hash=Hash (),Pred=Pred (),Allocator=Allocator ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1765407"></a>

## boost::unordered::unordered_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 950 · prototype

```
boost::unordered::unordered_multiset(std::initializer_list<T>,std::size_t=boost::unordered::detail::default_bucket_count,Hash=Hash (),Pred=Pred (),Allocator=Allocator ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1765408"></a>

## boost::unordered::unordered_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 958 · prototype

```
boost::unordered::unordered_multiset(InputIterator,InputIterator,std::size_t,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765409"></a>

## boost::unordered::unordered_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 969 · prototype

```
boost::unordered::unordered_multiset(InputIterator,InputIterator,std::size_t,Hash,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765410"></a>

## boost::unordered::unordered_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 978 · prototype

```
boost::unordered::unordered_multiset(std::initializer_list<T>,std::size_t,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765411"></a>

## boost::unordered::unordered_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 984 · prototype

```
boost::unordered::unordered_multiset(std::initializer_list<T>,std::size_t,Hash,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765412"></a>

## boost::unordered::unordered_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 990 · prototype

```
boost::unordered::unordered_multiset(InputIterator,InputIterator,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765413"></a>

## boost::unordered::unordered_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 999 · prototype

```
boost::unordered::unordered_multiset(std::initializer_list<T>,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765414"></a>

## boost::unordered::unordered_set::unordered_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1006 · function

```
boost::unordered::unordered_set::unordered_set()
```

AST · строки 1006–1008

```
1007 Пустое тело функции.
```

<a id="sym-1765415"></a>

## boost::unordered::unordered_set::unordered_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1011 · function

```
boost::unordered::unordered_set::unordered_set(size_type n,const hasher & hf,const key_equal & eql,const allocator_type & a)
```

AST · строки 1011–1015

```
1013 Инициализирует — : table_(n, hf, eql, a)
1014 Пустое тело функции.
```

<a id="sym-1765416"></a>

## boost::unordered::unordered_set::unordered_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1019 · function

```
boost::unordered::unordered_set::unordered_set(InputIt f,InputIt l,size_type n,const hasher & hf,const key_equal & eql,const allocator_type & a)
```

AST · строки 1019–1024

```
1021 Инициализирует — : table_(boost::unordered::detail::initial_size(f, l, n), hf, eql, a)
1023 Вызывает this->insert(f, l)
```

<a id="sym-1765417"></a>

## boost::unordered::unordered_set::unordered_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1027 · function

```
boost::unordered::unordered_set::unordered_set(unordered_set const & other)
```

AST · строки 1027–1035

```
1028 Инициализирует — : table_(other.table_, unordered_set::value_allocator_traits:: select_on_container_copy_construction(other.get_allocator()))
1032 Если (other.size())
1033   Вызывает table_.copy_buckets(other.table_, std::true_type())
```

<a id="sym-1765418"></a>

## boost::unordered::unordered_set::unordered_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1038 · function

```
boost::unordered::unordered_set::unordered_set(allocator_type const & a)
```

AST · строки 1038–1042

```
1039 Инициализирует — : table_(boost::unordered::detail::default_bucket_count, hasher(), key_equal(), a)
1041 Пустое тело функции.
```

<a id="sym-1765419"></a>

## boost::unordered::unordered_set::unordered_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1045 · function

```
boost::unordered::unordered_set::unordered_set(unordered_set const & other,allocator_type const & a)
```

AST · строки 1045–1052

```
1047 Инициализирует — : table_(other.table_, a)
1049 Если (other.table_.size_)
1050   Вызывает table_.copy_buckets(other.table_, std::true_type())
```

<a id="sym-1765420"></a>

## boost::unordered::unordered_set::unordered_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1055 · function

```
boost::unordered::unordered_set::unordered_set(unordered_set && other,allocator_type const & a)
```

AST · строки 1055–1060

```
1057 Инициализирует — : table_(other.table_, a, boost::unordered::detail::move_tag())
1059 Вызывает table_.move_construct_buckets(other.table_)
```

<a id="sym-1765421"></a>

## boost::unordered::unordered_set::unordered_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1063 · function

```
boost::unordered::unordered_set::unordered_set(std::initializer_list<value_type> list,size_type n,const hasher & hf,const key_equal & eql,const allocator_type & a)
```

AST · строки 1063–1071

```
1066 Инициализирует — : table_( boost::unordered::detail::initial_size(list.begin(), list.end(), n), hf, eql, a)
1070 Вызывает this->insert(list.begin(), list.end())
```

<a id="sym-1765422"></a>

## boost::unordered::unordered_set::unordered_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1074 · function

```
boost::unordered::unordered_set::unordered_set(size_type n,const allocator_type & a)
```

AST · строки 1074–1078

```
1076 Инициализирует — : table_(n, hasher(), key_equal(), a)
1077 Пустое тело функции.
```

<a id="sym-1765423"></a>

## boost::unordered::unordered_set::unordered_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1081 · function

```
boost::unordered::unordered_set::unordered_set(size_type n,const hasher & hf,const allocator_type & a)
```

AST · строки 1081–1085

```
1083 Инициализирует — : table_(n, hf, key_equal(), a)
1084 Пустое тело функции.
```

<a id="sym-1765424"></a>

## boost::unordered::unordered_set::unordered_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1089 · function

```
boost::unordered::unordered_set::unordered_set(InputIterator f,InputIterator l,const allocator_type & a)
```

AST · строки 1089–1096

```
1091 Инициализирует — : table_(boost::unordered::detail::initial_size( f, l, detail::default_bucket_count), hasher(), key_equal(), a)
1095 Вызывает this->insert(f, l)
```

<a id="sym-1765425"></a>

## boost::unordered::unordered_set::unordered_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1100 · function

```
boost::unordered::unordered_set::unordered_set(InputIt f,InputIt l,size_type n,const allocator_type & a)
```

AST · строки 1100–1106

```
1102 Инициализирует — : table_(boost::unordered::detail::initial_size(f, l, n), hasher(), key_equal(), a)
1105 Вызывает this->insert(f, l)
```

<a id="sym-1765426"></a>

## boost::unordered::unordered_set::unordered_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1110 · function

```
boost::unordered::unordered_set::unordered_set(InputIt f,InputIt l,size_type n,const hasher & hf,const allocator_type & a)
```

AST · строки 1110–1116

```
1112 Инициализирует — : table_( boost::unordered::detail::initial_size(f, l, n), hf, key_equal(), a)
1115 Вызывает this->insert(f, l)
```

<a id="sym-1765427"></a>

## boost::unordered::unordered_set::unordered_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1119 · function

```
boost::unordered::unordered_set::unordered_set(std::initializer_list<value_type> list,const allocator_type & a)
```

AST · строки 1119–1126

```
1121 Инициализирует — : table_(boost::unordered::detail::initial_size( list.begin(), list.end(), detail::default_bucket_count), hasher(), key_equal(), a)
1125 Вызывает this->insert(list.begin(), list.end())
```

<a id="sym-1765428"></a>

## boost::unordered::unordered_set::unordered_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1129 · function

```
boost::unordered::unordered_set::unordered_set(std::initializer_list<value_type> list,size_type n,const allocator_type & a)
```

AST · строки 1129–1137

```
1132 Инициализирует — : table_( boost::unordered::detail::initial_size(list.begin(), list.end(), n), hasher(), key_equal(), a)
1136 Вызывает this->insert(list.begin(), list.end())
```

<a id="sym-1765429"></a>

## boost::unordered::unordered_set::unordered_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1140 · function

```
boost::unordered::unordered_set::unordered_set(std::initializer_list<value_type> list,size_type n,const hasher & hf,const allocator_type & a)
```

AST · строки 1140–1148

```
1143 Инициализирует — : table_( boost::unordered::detail::initial_size(list.begin(), list.end(), n), hf, key_equal(), a)
1147 Вызывает this->insert(list.begin(), list.end())
```

<a id="sym-1765430"></a>

## boost::unordered::unordered_set::~unordered_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1151 · function

```
boost::unordered::unordered_set::~unordered_set()
```

AST · строки 1151–1153

```
1152 Пустое тело функции.
```

<a id="sym-1765431"></a>

## boost::unordered::unordered_set::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1156 · function

```
unordered_set<T,H,P,A> & boost::unordered::unordered_set::operator =(std::initializer_list<value_type> list)
```

Границы Ctags · строки 1156–1162

```
1159 Вызывает this->clear()
1160 Вызывает this->insert(list.begin(), list.end())
1161 Возвращает *this
```

<a id="sym-1765432"></a>

## boost::unordered::unordered_set::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1167 · function

```
std::size_t boost::unordered::unordered_set::max_size() const
```

AST · строки 1167–1176

```
1169 Объявляет — using namespace std;
1172 Возвращает boost::unordered::detail::double_to_size( ceil(static_cast<double>(table_.mlf_) * static_cast<double>(table_.max_bucket_count()))) - 1
```

<a id="sym-1765433"></a>

## boost::unordered::unordered_set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1182 · function

```
void boost::unordered::unordered_set::insert(InputIt first,InputIt last)
```

AST · строки 1182–1188

```
1184 Если (first != last)
1185   Вызывает table_.insert_range_unique( table::extractor::extract(*first), first, last)
```

<a id="sym-1765434"></a>

## boost::unordered::unordered_set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1191 · function

```
void boost::unordered::unordered_set::insert(std::initializer_list<value_type> list)
```

AST · строки 1191–1195

```
1194 Вызывает this->insert(list.begin(), list.end())
```

<a id="sym-1765435"></a>

## boost::unordered::unordered_set::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1199 · function

```
unordered_set<T,H,P,A>::iterator boost::unordered::unordered_set::erase(const_iterator position)
```

Возвращает результат table_.erase_node с аргументами position. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1199–1202

```
1201 Возвращает table_.erase_node(position)
```

<a id="sym-1765436"></a>

## boost::unordered::unordered_set::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1206 · function

```
unordered_set<T,H,P,A>::size_type boost::unordered::unordered_set::erase(const key_type & k)
```

Возвращает результат table_.erase_key_unique_impl с аргументами k. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1206–1209

```
1208 Возвращает table_.erase_key_unique_impl(k)
```

<a id="sym-1765437"></a>

## boost::unordered::unordered_set::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1213 · function

```
unordered_set<T,H,P,A>::iterator boost::unordered::unordered_set::erase(const_iterator first,const_iterator last)
```

Возвращает результат table_.erase_nodes_range с аргументами first, last. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1213–1216

```
1215 Возвращает table_.erase_nodes_range(first, last)
```

<a id="sym-1765438"></a>

## boost::unordered::unordered_set::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1219 · function

```
void boost::unordered::unordered_set::swap(unordered_set & other)
```

Передаёт управление table_.swap с аргументами other.table_. Сам вызов записан как отдельная инструкция.

AST · строки 1219–1225

```
1224 Вызывает table_.swap(other.table_)
```

<a id="sym-1765439"></a>

## boost::unordered::unordered_set::hash_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1231 · function

```
unordered_set<T,H,P,A>::hasher boost::unordered::unordered_set::hash_function() const
```

Возвращает результат table_.hash_function без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1231–1234

```
1233 Возвращает table_.hash_function()
```

<a id="sym-1765440"></a>

## boost::unordered::unordered_set::key_eq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1238 · function

```
unordered_set<T,H,P,A>::key_equal boost::unordered::unordered_set::key_eq() const
```

Возвращает результат table_.key_eq без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1238–1241

```
1240 Возвращает table_.key_eq()
```

<a id="sym-1765441"></a>

## boost::unordered::unordered_set::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1245 · function

```
void boost::unordered::unordered_set::merge(boost::unordered_set<T,H2,P2,A> & source)
```

Передаёт управление table_.merge_unique с аргументами source.table_. Сам вызов записан как отдельная инструкция.

AST · строки 1245–1249

```
1248 Вызывает table_.merge_unique(source.table_)
```

<a id="sym-1765442"></a>

## boost::unordered::unordered_set::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1253 · function

```
void boost::unordered::unordered_set::merge(boost::unordered_set<T,H2,P2,A> && source)
```

Передаёт управление table_.merge_unique с аргументами source.table_. Сам вызов записан как отдельная инструкция.

AST · строки 1253–1257

```
1256 Вызывает table_.merge_unique(source.table_)
```

<a id="sym-1765443"></a>

## boost::unordered::unordered_set::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1261 · function

```
void boost::unordered::unordered_set::merge(boost::unordered_multiset<T,H2,P2,A> & source)
```

Передаёт управление table_.merge_unique с аргументами source.table_. Сам вызов записан как отдельная инструкция.

AST · строки 1261–1265

```
1264 Вызывает table_.merge_unique(source.table_)
```

<a id="sym-1765444"></a>

## boost::unordered::unordered_set::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1269 · function

```
void boost::unordered::unordered_set::merge(boost::unordered_multiset<T,H2,P2,A> && source)
```

Передаёт управление table_.merge_unique с аргументами source.table_. Сам вызов записан как отдельная инструкция.

AST · строки 1269–1273

```
1272 Вызывает table_.merge_unique(source.table_)
```

<a id="sym-1765445"></a>

## boost::unordered::unordered_set::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1279 · function

```
unordered_set<T,H,P,A>::const_iterator boost::unordered::unordered_set::find(const key_type & k) const
```

AST · строки 1279–1282

```
1281 Возвращает const_iterator(table_.find(k))
```

<a id="sym-1765446"></a>

## boost::unordered::unordered_set::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1288 · function

```
unordered_set<T,H,P,A>::const_iterator boost::unordered::unordered_set::find(CompatibleKey const & k,CompatibleHash const & hash,CompatiblePredicate const & eq) const
```

Возвращает результат table_.transparent_find с аргументами k, hash, eq. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1288–1292

```
1291 Возвращает table_.transparent_find(k, hash, eq)
```

<a id="sym-1765447"></a>

## boost::unordered::unordered_set::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1296 · function

```
unordered_set<T,H,P,A>::size_type boost::unordered::unordered_set::count(const key_type & k) const
```

AST · строки 1296–1299

```
1298 Возвращает table_.find_node(k) ? 1 : 0
```

<a id="sym-1765448"></a>

## boost::unordered::unordered_set::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1304 · function

```
boost::unordered::unordered_set::equal_range(const key_type & k) const
```

AST · строки 1304–1312

```
1306 Объявляет — iterator first = table_.find(k);
1307 Объявляет — iterator second = first;
1308 Если (second != this->end())
1309   Операция — ++second
1311 Возвращает std::make_pair(first, second)
```

<a id="sym-1765449"></a>

## boost::unordered::unordered_set::bucket_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1316 · function

```
unordered_set<T,H,P,A>::size_type boost::unordered::unordered_set::bucket_size(size_type n) const
```

Возвращает результат table_.bucket_size с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1316–1319

```
1318 Возвращает table_.bucket_size(n)
```

<a id="sym-1765450"></a>

## boost::unordered::unordered_set::load_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1324 · function

```
float boost::unordered::unordered_set::load_factor() const
```

AST · строки 1324–1333

```
1326 Если (table_.size_ == 0)
1327   Возвращает 0.0f
1330 Вызывает BOOST_ASSERT(table_.bucket_count() != 0)
1331 Возвращает static_cast<float>(table_.size_) / static_cast<float>(table_.bucket_count())
```

<a id="sym-1765451"></a>

## boost::unordered::unordered_set::max_load_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1336 · function

```
void boost::unordered::unordered_set::max_load_factor(float m)
```

Передаёт управление table_.max_load_factor с аргументами m. Сам вызов записан как отдельная инструкция.

AST · строки 1336–1339

```
1338 Вызывает table_.max_load_factor(m)
```

<a id="sym-1765452"></a>

## boost::unordered::unordered_set::rehash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1342 · function

```
void boost::unordered::unordered_set::rehash(size_type n)
```

Передаёт управление table_.rehash с аргументами n. Сам вызов записан как отдельная инструкция.

AST · строки 1342–1345

```
1344 Вызывает table_.rehash(n)
```

<a id="sym-1765453"></a>

## boost::unordered::unordered_set::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1348 · function

```
void boost::unordered::unordered_set::reserve(size_type n)
```

Передаёт управление table_.reserve с аргументами n. Сам вызов записан как отдельная инструкция.

AST · строки 1348–1351

```
1350 Вызывает table_.reserve(n)
```

<a id="sym-1765454"></a>

## boost::unordered::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1354 · function

```
bool boost::unordered::operator ==(unordered_set<T,H,P,A> const & m1,unordered_set<T,H,P,A> const & m2)
```

AST · строки 1354–1364

```
1357 Ветка препроцессора — #if BOOST_WORKAROUND(BOOST_CODEGEARC, BOOST_TESTED_AT(0x0613))
1358   Операция — struct dummy { unordered_set<T, H, P, A> x; }
1363 Возвращает m1.table_.equals_unique(m2.table_)
```

<a id="sym-1765455"></a>

## boost::unordered::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1367 · function

```
bool boost::unordered::operator !=(unordered_set<T,H,P,A> const & m1,unordered_set<T,H,P,A> const & m2)
```

AST · строки 1367–1377

```
1370 Ветка препроцессора — #if BOOST_WORKAROUND(BOOST_CODEGEARC, BOOST_TESTED_AT(0x0613))
1371   Операция — struct dummy { unordered_set<T, H, P, A> x; }
1376 Возвращает !m1.table_.equals_unique(m2.table_)
```

<a id="sym-1765456"></a>

## boost::unordered::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1380 · function

```
void boost::unordered::swap(unordered_set<T,H,P,A> & m1,unordered_set<T,H,P,A> & m2)
```

AST · строки 1380–1390

```
1383 Ветка препроцессора — #if BOOST_WORKAROUND(BOOST_CODEGEARC, BOOST_TESTED_AT(0x0613))
1384   Операция — struct dummy { unordered_set<T, H, P, A> x; }
1389 Вызывает m1.swap(m2)
```

<a id="sym-1765457"></a>

## boost::unordered::erase_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1393 · function

```
unordered_set<K,H,P,A>::size_type boost::unordered::erase_if(unordered_set<K,H,P,A> & c,Predicate pred)
```

Возвращает результат detail::erase_if с аргументами c, pred. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1393–1397

```
1396 Возвращает detail::erase_if(c, pred)
```

<a id="sym-1765458"></a>

## boost::unordered::unordered_multiset::unordered_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1402 · function

```
boost::unordered::unordered_multiset::unordered_multiset()
```

AST · строки 1402–1404

```
1403 Пустое тело функции.
```

<a id="sym-1765459"></a>

## boost::unordered::unordered_multiset::unordered_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1407 · function

```
boost::unordered::unordered_multiset::unordered_multiset(size_type n,const hasher & hf,const key_equal & eql,const allocator_type & a)
```

AST · строки 1407–1411

```
1409 Инициализирует — : table_(n, hf, eql, a)
1410 Пустое тело функции.
```

<a id="sym-1765460"></a>

## boost::unordered::unordered_multiset::unordered_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1415 · function

```
boost::unordered::unordered_multiset::unordered_multiset(InputIt f,InputIt l,size_type n,const hasher & hf,const key_equal & eql,const allocator_type & a)
```

AST · строки 1415–1421

```
1418 Инициализирует — : table_(boost::unordered::detail::initial_size(f, l, n), hf, eql, a)
1420 Вызывает this->insert(f, l)
```

<a id="sym-1765461"></a>

## boost::unordered::unordered_multiset::unordered_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1424 · function

```
boost::unordered::unordered_multiset::unordered_multiset(unordered_multiset const & other)
```

AST · строки 1424–1433

```
1426 Инициализирует — : table_(other.table_, unordered_multiset::value_allocator_traits:: select_on_container_copy_construction(other.get_allocator()))
1430 Если (other.table_.size_)
1431   Вызывает table_.copy_buckets(other.table_, std::false_type())
```

<a id="sym-1765462"></a>

## boost::unordered::unordered_multiset::unordered_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1436 · function

```
boost::unordered::unordered_multiset::unordered_multiset(allocator_type const & a)
```

AST · строки 1436–1440

```
1437 Инициализирует — : table_(boost::unordered::detail::default_bucket_count, hasher(), key_equal(), a)
1439 Пустое тело функции.
```

<a id="sym-1765463"></a>

## boost::unordered::unordered_multiset::unordered_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1443 · function

```
boost::unordered::unordered_multiset::unordered_multiset(unordered_multiset const & other,allocator_type const & a)
```

AST · строки 1443–1450

```
1445 Инициализирует — : table_(other.table_, a)
1447 Если (other.table_.size_)
1448   Вызывает table_.copy_buckets(other.table_, std::false_type())
```

<a id="sym-1765464"></a>

## boost::unordered::unordered_multiset::unordered_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1453 · function

```
boost::unordered::unordered_multiset::unordered_multiset(unordered_multiset && other,allocator_type const & a)
```

AST · строки 1453–1458

```
1455 Инициализирует — : table_(other.table_, a, boost::unordered::detail::move_tag())
1457 Вызывает table_.move_construct_buckets(other.table_)
```

<a id="sym-1765465"></a>

## boost::unordered::unordered_multiset::unordered_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1461 · function

```
boost::unordered::unordered_multiset::unordered_multiset(std::initializer_list<value_type> list,size_type n,const hasher & hf,const key_equal & eql,const allocator_type & a)
```

AST · строки 1461–1469

```
1464 Инициализирует — : table_( boost::unordered::detail::initial_size(list.begin(), list.end(), n), hf, eql, a)
1468 Вызывает this->insert(list.begin(), list.end())
```

<a id="sym-1765466"></a>

## boost::unordered::unordered_multiset::unordered_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1472 · function

```
boost::unordered::unordered_multiset::unordered_multiset(size_type n,const allocator_type & a)
```

AST · строки 1472–1476

```
1474 Инициализирует — : table_(n, hasher(), key_equal(), a)
1475 Пустое тело функции.
```

<a id="sym-1765467"></a>

## boost::unordered::unordered_multiset::unordered_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1479 · function

```
boost::unordered::unordered_multiset::unordered_multiset(size_type n,const hasher & hf,const allocator_type & a)
```

AST · строки 1479–1483

```
1481 Инициализирует — : table_(n, hf, key_equal(), a)
1482 Пустое тело функции.
```

<a id="sym-1765468"></a>

## boost::unordered::unordered_multiset::unordered_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1487 · function

```
boost::unordered::unordered_multiset::unordered_multiset(InputIterator f,InputIterator l,const allocator_type & a)
```

AST · строки 1487–1494

```
1489 Инициализирует — : table_(boost::unordered::detail::initial_size( f, l, detail::default_bucket_count), hasher(), key_equal(), a)
1493 Вызывает this->insert(f, l)
```

<a id="sym-1765469"></a>

## boost::unordered::unordered_multiset::unordered_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1498 · function

```
boost::unordered::unordered_multiset::unordered_multiset(InputIt f,InputIt l,size_type n,const allocator_type & a)
```

AST · строки 1498–1504

```
1500 Инициализирует — : table_(boost::unordered::detail::initial_size(f, l, n), hasher(), key_equal(), a)
1503 Вызывает this->insert(f, l)
```

<a id="sym-1765470"></a>

## boost::unordered::unordered_multiset::unordered_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1508 · function

```
boost::unordered::unordered_multiset::unordered_multiset(InputIt f,InputIt l,size_type n,const hasher & hf,const allocator_type & a)
```

AST · строки 1508–1514

```
1510 Инициализирует — : table_( boost::unordered::detail::initial_size(f, l, n), hf, key_equal(), a)
1513 Вызывает this->insert(f, l)
```

<a id="sym-1765471"></a>

## boost::unordered::unordered_multiset::unordered_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1517 · function

```
boost::unordered::unordered_multiset::unordered_multiset(std::initializer_list<value_type> list,const allocator_type & a)
```

AST · строки 1517–1524

```
1519 Инициализирует — : table_(boost::unordered::detail::initial_size( list.begin(), list.end(), detail::default_bucket_count), hasher(), key_equal(), a)
1523 Вызывает this->insert(list.begin(), list.end())
```

<a id="sym-1765472"></a>

## boost::unordered::unordered_multiset::unordered_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1527 · function

```
boost::unordered::unordered_multiset::unordered_multiset(std::initializer_list<value_type> list,size_type n,const allocator_type & a)
```

AST · строки 1527–1535

```
1530 Инициализирует — : table_( boost::unordered::detail::initial_size(list.begin(), list.end(), n), hasher(), key_equal(), a)
1534 Вызывает this->insert(list.begin(), list.end())
```

<a id="sym-1765473"></a>

## boost::unordered::unordered_multiset::unordered_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1538 · function

```
boost::unordered::unordered_multiset::unordered_multiset(std::initializer_list<value_type> list,size_type n,const hasher & hf,const allocator_type & a)
```

AST · строки 1538–1546

```
1541 Инициализирует — : table_( boost::unordered::detail::initial_size(list.begin(), list.end(), n), hf, key_equal(), a)
1545 Вызывает this->insert(list.begin(), list.end())
```

<a id="sym-1765474"></a>

## boost::unordered::unordered_multiset::~unordered_multiset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1549 · function

```
boost::unordered::unordered_multiset::~unordered_multiset()
```

AST · строки 1549–1551

```
1550 Пустое тело функции.
```

<a id="sym-1765475"></a>

## boost::unordered::unordered_multiset::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1554 · function

```
unordered_multiset<T,H,P,A> & boost::unordered::unordered_multiset::operator =(std::initializer_list<value_type> list)
```

Границы Ctags · строки 1554–1560

```
1557 Вызывает this->clear()
1558 Вызывает this->insert(list.begin(), list.end())
1559 Возвращает *this
```

<a id="sym-1765476"></a>

## boost::unordered::unordered_multiset::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1565 · function

```
std::size_t boost::unordered::unordered_multiset::max_size() const
```

AST · строки 1565–1574

```
1567 Объявляет — using namespace std;
1570 Возвращает boost::unordered::detail::double_to_size( ceil(static_cast<double>(table_.mlf_) * static_cast<double>(table_.max_bucket_count()))) - 1
```

<a id="sym-1765477"></a>

## boost::unordered::unordered_multiset::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1580 · function

```
void boost::unordered::unordered_multiset::insert(InputIt first,InputIt last)
```

Передаёт управление table_.insert_range_equiv с аргументами first, last. Сам вызов записан как отдельная инструкция.

AST · строки 1580–1583

```
1582 Вызывает table_.insert_range_equiv(first, last)
```

<a id="sym-1765478"></a>

## boost::unordered::unordered_multiset::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1586 · function

```
void boost::unordered::unordered_multiset::insert(std::initializer_list<value_type> list)
```

AST · строки 1586–1590

```
1589 Вызывает this->insert(list.begin(), list.end())
```

<a id="sym-1765479"></a>

## boost::unordered::unordered_multiset::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1594 · function

```
unordered_multiset<T,H,P,A>::iterator boost::unordered::unordered_multiset::erase(const_iterator position)
```

AST · строки 1594–1598

```
1596 Вызывает BOOST_ASSERT(position != this->end())
1597 Возвращает table_.erase_node(position)
```

<a id="sym-1765480"></a>

## boost::unordered::unordered_multiset::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1602 · function

```
unordered_multiset<T,H,P,A>::size_type boost::unordered::unordered_multiset::erase(const key_type & k)
```

Возвращает результат table_.erase_key_equiv с аргументами k. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1602–1605

```
1604 Возвращает table_.erase_key_equiv(k)
```

<a id="sym-1765481"></a>

## boost::unordered::unordered_multiset::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1609 · function

```
unordered_multiset<T,H,P,A>::iterator boost::unordered::unordered_multiset::erase(const_iterator first,const_iterator last)
```

Возвращает результат table_.erase_nodes_range с аргументами first, last. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1609–1613

```
1612 Возвращает table_.erase_nodes_range(first, last)
```

<a id="sym-1765482"></a>

## boost::unordered::unordered_multiset::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1616 · function

```
void boost::unordered::unordered_multiset::swap(unordered_multiset & other)
```

Передаёт управление table_.swap с аргументами other.table_. Сам вызов записан как отдельная инструкция.

AST · строки 1616–1622

```
1621 Вызывает table_.swap(other.table_)
```

<a id="sym-1765483"></a>

## boost::unordered::unordered_multiset::hash_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1628 · function

```
unordered_multiset<T,H,P,A>::hasher boost::unordered::unordered_multiset::hash_function() const
```

Возвращает результат table_.hash_function без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1628–1631

```
1630 Возвращает table_.hash_function()
```

<a id="sym-1765484"></a>

## boost::unordered::unordered_multiset::key_eq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1635 · function

```
unordered_multiset<T,H,P,A>::key_equal boost::unordered::unordered_multiset::key_eq() const
```

Возвращает результат table_.key_eq без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1635–1638

```
1637 Возвращает table_.key_eq()
```

<a id="sym-1765485"></a>

## boost::unordered::unordered_multiset::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1642 · function

```
void boost::unordered::unordered_multiset::merge(boost::unordered_multiset<T,H2,P2,A> & source)
```

AST · строки 1642–1648

```
1645 Цикл с условием — while (!source.empty())
1646   Вызывает insert(source.extract(source.begin()))
```

<a id="sym-1765486"></a>

## boost::unordered::unordered_multiset::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1652 · function

```
void boost::unordered::unordered_multiset::merge(boost::unordered_multiset<T,H2,P2,A> && source)
```

AST · строки 1652–1658

```
1655 Цикл с условием — while (!source.empty())
1656   Вызывает insert(source.extract(source.begin()))
```

<a id="sym-1765487"></a>

## boost::unordered::unordered_multiset::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1662 · function

```
void boost::unordered::unordered_multiset::merge(boost::unordered_set<T,H2,P2,A> & source)
```

AST · строки 1662–1668

```
1665 Цикл с условием — while (!source.empty())
1666   Вызывает insert(source.extract(source.begin()))
```

<a id="sym-1765488"></a>

## boost::unordered::unordered_multiset::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1672 · function

```
void boost::unordered::unordered_multiset::merge(boost::unordered_set<T,H2,P2,A> && source)
```

AST · строки 1672–1678

```
1675 Цикл с условием — while (!source.empty())
1676   Вызывает insert(source.extract(source.begin()))
```

<a id="sym-1765489"></a>

## boost::unordered::unordered_multiset::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1684 · function

```
unordered_multiset<T,H,P,A>::const_iterator boost::unordered::unordered_multiset::find(const key_type & k) const
```

AST · строки 1684–1687

```
1686 Возвращает const_iterator(table_.find(k))
```

<a id="sym-1765490"></a>

## boost::unordered::unordered_multiset::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1693 · function

```
unordered_multiset<T,H,P,A>::const_iterator boost::unordered::unordered_multiset::find(CompatibleKey const & k,CompatibleHash const & hash,CompatiblePredicate const & eq) const
```

Возвращает результат table_.transparent_find с аргументами k, hash, eq. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1693–1697

```
1696 Возвращает table_.transparent_find(k, hash, eq)
```

<a id="sym-1765491"></a>

## boost::unordered::unordered_multiset::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1701 · function

```
unordered_multiset<T,H,P,A>::size_type boost::unordered::unordered_multiset::count(const key_type & k) const
```

Возвращает результат table_.group_count с аргументами k. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1701–1704

```
1703 Возвращает table_.group_count(k)
```

<a id="sym-1765492"></a>

## boost::unordered::unordered_multiset::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1709 · function

```
boost::unordered::unordered_multiset::equal_range(const key_type & k) const
```

AST · строки 1709–1714

```
1711 Объявляет — iterator n = table_.find(k);
1712 Возвращает std::make_pair(const_iterator(n), const_iterator(n == end() ? n : table_.next_group(k, n)))
```

<a id="sym-1765493"></a>

## boost::unordered::unordered_multiset::bucket_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1718 · function

```
unordered_multiset<T,H,P,A>::size_type boost::unordered::unordered_multiset::bucket_size(size_type n) const
```

Возвращает результат table_.bucket_size с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1718–1721

```
1720 Возвращает table_.bucket_size(n)
```

<a id="sym-1765494"></a>

## boost::unordered::unordered_multiset::load_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1726 · function

```
float boost::unordered::unordered_multiset::load_factor() const
```

AST · строки 1726–1735

```
1728 Если (table_.size_ == 0)
1729   Возвращает 0.0f
1732 Вызывает BOOST_ASSERT(table_.bucket_count() != 0)
1733 Возвращает static_cast<float>(table_.size_) / static_cast<float>(table_.bucket_count())
```

<a id="sym-1765495"></a>

## boost::unordered::unordered_multiset::max_load_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1738 · function

```
void boost::unordered::unordered_multiset::max_load_factor(float m)
```

Передаёт управление table_.max_load_factor с аргументами m. Сам вызов записан как отдельная инструкция.

AST · строки 1738–1741

```
1740 Вызывает table_.max_load_factor(m)
```

<a id="sym-1765496"></a>

## boost::unordered::unordered_multiset::rehash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1744 · function

```
void boost::unordered::unordered_multiset::rehash(size_type n)
```

Передаёт управление table_.rehash с аргументами n. Сам вызов записан как отдельная инструкция.

AST · строки 1744–1747

```
1746 Вызывает table_.rehash(n)
```

<a id="sym-1765497"></a>

## boost::unordered::unordered_multiset::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1750 · function

```
void boost::unordered::unordered_multiset::reserve(size_type n)
```

Передаёт управление table_.reserve с аргументами n. Сам вызов записан как отдельная инструкция.

AST · строки 1750–1753

```
1752 Вызывает table_.reserve(n)
```

<a id="sym-1765498"></a>

## boost::unordered::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1756 · function

```
bool boost::unordered::operator ==(unordered_multiset<T,H,P,A> const & m1,unordered_multiset<T,H,P,A> const & m2)
```

AST · строки 1756–1766

```
1759 Ветка препроцессора — #if BOOST_WORKAROUND(BOOST_CODEGEARC, BOOST_TESTED_AT(0x0613))
1760   Операция — struct dummy { unordered_multiset<T, H, P, A> x; }
1765 Возвращает m1.table_.equals_equiv(m2.table_)
```

<a id="sym-1765499"></a>

## boost::unordered::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1769 · function

```
bool boost::unordered::operator !=(unordered_multiset<T,H,P,A> const & m1,unordered_multiset<T,H,P,A> const & m2)
```

AST · строки 1769–1779

```
1772 Ветка препроцессора — #if BOOST_WORKAROUND(BOOST_CODEGEARC, BOOST_TESTED_AT(0x0613))
1773   Операция — struct dummy { unordered_multiset<T, H, P, A> x; }
1778 Возвращает !m1.table_.equals_equiv(m2.table_)
```

<a id="sym-1765500"></a>

## boost::unordered::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1782 · function

```
void boost::unordered::swap(unordered_multiset<T,H,P,A> & m1,unordered_multiset<T,H,P,A> & m2)
```

AST · строки 1782–1792

```
1785 Ветка препроцессора — #if BOOST_WORKAROUND(BOOST_CODEGEARC, BOOST_TESTED_AT(0x0613))
1786   Операция — struct dummy { unordered_multiset<T, H, P, A> x; }
1791 Вызывает m1.swap(m2)
```

<a id="sym-1765501"></a>

## boost::unordered::erase_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1795 · function

```
unordered_multiset<K,H,P,A>::size_type boost::unordered::erase_if(unordered_multiset<K,H,P,A> & c,Predicate pred)
```

Возвращает результат detail::erase_if с аргументами c, pred. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1795–1799

```
1798 Возвращает detail::erase_if(c, pred)
```

<a id="sym-1765502"></a>

## boost::unordered::node_handle_set::node_handle_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1829 · function

```
boost::unordered::node_handle_set::node_handle_set(node_pointer ptr,allocator_type const & a)
```

AST · строки 1829–1832

```
1830 Инициализирует — : ptr_(ptr), alloc_(a)
1831 Пустое тело функции.
```

<a id="sym-1765503"></a>

## boost::unordered::node_handle_set::node_handle_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1835 · function

```
boost::unordered::node_handle_set::node_handle_set()
```

AST · строки 1835–1835

```
1835 Инициализирует — : ptr_(), has_alloc_(false)
1835 Пустое тело функции.
```

<a id="sym-1765504"></a>

## boost::unordered::node_handle_set::node_handle_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1836 · prototype

```
boost::unordered::node_handle_set::node_handle_set(node_handle_set const &)
```

Явное объявление · строки 1836–1836

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1765505"></a>

## boost::unordered::node_handle_set::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1837 · prototype

```
node_handle_set & boost::unordered::node_handle_set::operator =(node_handle_set const &)
```

Явное объявление · строки 1837–1837

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1765506"></a>

## boost::unordered::node_handle_set::~node_handle_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1839 · function

```
boost::unordered::node_handle_set::~node_handle_set()
```

AST · строки 1839–1846

```
1841 Если (ptr_)
1842   Объявляет — node_allocator node_alloc(*alloc_);
1843   Объявляет — boost::unordered::detail::node_tmp<node_allocator> tmp( ptr_, node_alloc);
```

<a id="sym-1765507"></a>

## boost::unordered::node_handle_set::node_handle_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1848 · function

```
boost::unordered::node_handle_set::node_handle_set(node_handle_set && n)
```

AST · строки 1848–1853

```
1849 Инициализирует — : ptr_(n.ptr_), alloc_(std::move(n.alloc_))
1852 Записывает в n.ptr_ значение node_pointer()
```

<a id="sym-1765508"></a>

## boost::unordered::node_handle_set::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1855 · function

```
node_handle_set & boost::unordered::node_handle_set::operator =(node_handle_set && n)
```

Границы Ctags · строки 1855–1878

```
1857 Вызывает BOOST_ASSERT(!alloc_.has_value() || value_allocator_traits:: propagate_on_container_move_assignment::value || (n.alloc_.has_value() && alloc_ == n.alloc_))
1862 Если (ptr_)
1863   Объявляет — node_allocator node_alloc(*alloc_);
1864   Объявляет — boost::unordered::detail::node_tmp<node_allocator> tmp( ptr_, node_alloc);
1866   Записывает в ptr_ значение node_pointer()
1869 Если (!alloc_.has_value() || value_allocator_traits::propagate_on_container_move_assignment:: value)
1872   Записывает в alloc_ значение std::move(n.alloc_)
1874 Записывает в ptr_ значение n.ptr_
1875 Записывает в n.ptr_ значение node_pointer()
1877 Возвращает *this
```

<a id="sym-1765509"></a>

## boost::unordered::node_handle_set::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1880 · function

```
value_type & boost::unordered::node_handle_set::value() const
```

Возвращает результат ptr_->value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1880–1880

```
1880 Возвращает ptr_->value()
```

<a id="sym-1765510"></a>

## boost::unordered::node_handle_set::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1882 · function

```
allocator_type boost::unordered::node_handle_set::get_allocator() const
```

AST · строки 1882–1882

```
1882 Возвращает *alloc_
```

<a id="sym-1765511"></a>

## boost::unordered::node_handle_set::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1884 · function

```
boost::unordered::node_handle_set::operator bool() const
```

Границы Ctags с фрагментами · строки 1884–1887

```
1886 Возвращает !this->operator!()
```

<a id="sym-1765512"></a>

## boost::unordered::node_handle_set::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1889 · function

```
bool boost::unordered::node_handle_set::operator !() const
```

Выбирает возвращаемое выражение по условию ptr_. При истинном условии вычисляется 0, при ложном — 1.

AST · строки 1889–1889

```
1889 Возвращает ptr_ ? 0 : 1
```

<a id="sym-1765513"></a>

## boost::unordered::node_handle_set::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1891 · function

```
BOOST_ATTRIBUTE_NODISCARD bool boost::unordered::node_handle_set::empty() const
```

Выбирает возвращаемое выражение по условию ptr_. При истинном условии вычисляется 0, при ложном — 1.

AST · строки 1891–1894

```
1893 Возвращает ptr_ ? 0 : 1
```

<a id="sym-1765514"></a>

## boost::unordered::node_handle_set::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1896 · function

```
void boost::unordered::node_handle_set::swap(node_handle_set & n)
```

AST · строки 1896–1909

```
1900 Вызывает BOOST_ASSERT( !alloc_.has_value() || !n.alloc_.has_value() || value_allocator_traits::propagate_on_container_swap::value || alloc_ == n.alloc_)
1904 Если (value_allocator_traits::propagate_on_container_swap::value || !alloc_.has_value() || !n.alloc_.has_value())
1906   Вызывает boost::core::invoke_swap(alloc_, n.alloc_)
1908 Вызывает boost::core::invoke_swap(ptr_, n.ptr_)
```

<a id="sym-1765515"></a>

## boost::unordered::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1913 · function

```
void boost::unordered::swap(node_handle_set<N,T,A> & x,node_handle_set<N,T,A> & y)
```

Передаёт управление x.swap с аргументами y. Сам вызов записан как отдельная инструкция.

AST · строки 1913–1917

```
1916 Вызывает x.swap(y)
```

<a id="sym-1765516"></a>

## boost::unordered::insert_return_type_set::insert_return_type_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1926 · function

```
boost::unordered::insert_return_type_set::insert_return_type_set()
```

AST · строки 1926–1926

```
1926 Инициализирует — : position(), inserted(false), node()
1926 Пустое тело функции.
```

<a id="sym-1765517"></a>

## boost::unordered::insert_return_type_set::insert_return_type_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1927 · prototype

```
boost::unordered::insert_return_type_set::insert_return_type_set(insert_return_type_set const &)
```

Явное объявление · строки 1927–1927

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1765518"></a>

## boost::unordered::insert_return_type_set::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1928 · prototype

```
insert_return_type_set & boost::unordered::insert_return_type_set::operator =(insert_return_type_set const &)
```

Явное объявление · строки 1928–1928

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1765519"></a>

## boost::unordered::insert_return_type_set::insert_return_type_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1930 · function

```
boost::unordered::insert_return_type_set::insert_return_type_set(insert_return_type_set && x)
```

AST · строки 1930–1935

```
1931 Инициализирует — : position(x.position), inserted(x.inserted), node(std::move(x.node))
1934 Пустое тело функции.
```

<a id="sym-1765520"></a>

## boost::unordered::insert_return_type_set::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1937 · function

```
insert_return_type_set & boost::unordered::insert_return_type_set::operator =(insert_return_type_set && x)
```

Границы Ctags · строки 1937–1943

```
1939 Записывает в inserted значение x.inserted
1940 Записывает в position значение x.position
1941 Записывает в node значение std::move(x.node)
1942 Возвращает *this
```

<a id="sym-1765521"></a>

## boost::unordered::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1947 · function

```
void boost::unordered::swap(insert_return_type_set<Iter,NodeType> & x,insert_return_type_set<Iter,NodeType> & y)
```

AST · строки 1947–1953

```
1950 Вызывает boost::core::invoke_swap(x.node, y.node)
1951 Вызывает boost::core::invoke_swap(x.inserted, y.inserted)
1952 Вызывает boost::core::invoke_swap(x.position, y.position)
```

<a id="sym-1765522"></a>

## boost::serialization::version::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1960 · prototype

```
boost::serialization::version::BOOST_STATIC_CONSTANT(int,value=1)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1765523"></a>

## boost::serialization::version::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set.hpp, строка 1966 · prototype

```
boost::serialization::version::BOOST_STATIC_CONSTANT(int,value=1)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1765524"></a>

## boost::unordered::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set_fwd.hpp, строка 31 · prototype

```
bool boost::unordered::operator ==(unordered_set<T,H,P,A> const &,unordered_set<T,H,P,A> const &)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765454)

<a id="sym-1765525"></a>

## boost::unordered::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set_fwd.hpp, строка 34 · prototype

```
bool boost::unordered::operator !=(unordered_set<T,H,P,A> const &,unordered_set<T,H,P,A> const &)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765455)

<a id="sym-1765526"></a>

## boost::unordered::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set_fwd.hpp, строка 37 · prototype

```
void boost::unordered::swap(unordered_set<T,H,P,A> & m1,unordered_set<T,H,P,A> & m2)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765456)

<a id="sym-1765527"></a>

## boost::unordered::erase_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set_fwd.hpp, строка 41 · prototype

```
unordered_set<K,H,P,A>::size_type boost::unordered::erase_if(unordered_set<K,H,P,A> & c,Predicate pred)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765457)

<a id="sym-1765528"></a>

## boost::unordered::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set_fwd.hpp, строка 49 · prototype

```
bool boost::unordered::operator ==(unordered_multiset<T,H,P,A> const &,unordered_multiset<T,H,P,A> const &)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765498)

<a id="sym-1765529"></a>

## boost::unordered::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set_fwd.hpp, строка 52 · prototype

```
bool boost::unordered::operator !=(unordered_multiset<T,H,P,A> const &,unordered_multiset<T,H,P,A> const &)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765499)

<a id="sym-1765530"></a>

## boost::unordered::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set_fwd.hpp, строка 55 · prototype

```
void boost::unordered::swap(unordered_multiset<T,H,P,A> & m1,unordered_multiset<T,H,P,A> & m2)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765500)

<a id="sym-1765531"></a>

## boost::unordered::erase_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_set_fwd.hpp, строка 59 · prototype

```
unordered_multiset<K,H,P,A>::size_type boost::unordered::erase_if(unordered_multiset<K,H,P,A> & c,Predicate pred)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765501)

<a id="sym-1765532"></a>

## boost::urls::authority_view::authority_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/authority_view.hpp, строка 94 · prototype

```
boost::urls::authority_view::authority_view(detail::url_impl const & u)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765533"></a>

## boost::urls::authority_view::~authority_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/authority_view.hpp, строка 107 · prototype

```
boost::urls::authority_view::~authority_view()
```

Реализация для этой записи пока не установлена.

<a id="sym-1765534"></a>

## boost::urls::authority_view::authority_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/authority_view.hpp, строка 121 · prototype

```
boost::urls::authority_view::authority_view()
```

Комментарий исходника

```
Constructor

Default constructed authorities
refer to a string with zero length,
which is always valid. This matches
the grammar for a zero-length host.

@par Exception Safety
Throws nothing.

@par Specification
```

<a id="sym-1765535"></a>

## boost::urls::authority_view::authority_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/authority_view.hpp, строка 161 · prototype

```
boost::urls::authority_view::authority_view(core::string_view s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765536"></a>

## boost::urls::authority_view::authority_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/authority_view.hpp, строка 165 · prototype

```
boost::urls::authority_view::authority_view(authority_view const &)
```

Комментарий исходника

```
Constructor
```

<a id="sym-1765537"></a>

## boost::urls::authority_view::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/authority_view.hpp, строка 180 · prototype

```
authority_view & boost::urls::authority_view::operator =(authority_view const & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765538"></a>

## boost::urls::authority_view::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/authority_view.hpp, строка 205 · function

```
std::size_t boost::urls::authority_view::size() const
```

Возвращает результат u_.offset с аргументами id_end. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–208

```
207 Возвращает u_.offset(id_end)
```

<a id="sym-1765539"></a>

## boost::urls::authority_view::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/authority_view.hpp, строка 226 · function

```
bool boost::urls::authority_view::empty() const
```

AST · строки 226–229

```
228 Возвращает size() == 0
```

<a id="sym-1765540"></a>

## boost::urls::authority_view::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/authority_view.hpp, строка 243 · function

```
char const * boost::urls::authority_view::data() const
```

AST · строки 243–246

```
245 Возвращает u_.cs_
```

<a id="sym-1765541"></a>

## boost::urls::authority_view::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/authority_view.hpp, строка 273 · function

```
core::string_view boost::urls::authority_view::buffer() const
```

AST · строки 273–276

```
275 Возвращает core::string_view(data(), size())
```

<a id="sym-1765542"></a>

## boost::urls::authority_view::has_userinfo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/authority_view.hpp, строка 324 · prototype

```
bool boost::urls::authority_view::has_userinfo() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1765543"></a>

## boost::urls::authority_view::userinfo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/authority_view.hpp, строка 371 · function

```
BOOST_URL_STRTOK_RETURN boost::urls::authority_view::userinfo(BOOST_URL_STRTOK_ARG (token)) const
```

AST · строки 371–378

```
374 Объявляет — encoding_opts opt;
375 Записывает в opt.space_as_plus значение false
376 Возвращает encoded_userinfo().decode( opt, std::move(token))
```

<a id="sym-1765544"></a>

## boost::urls::authority_view::encoded_userinfo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/authority_view.hpp, строка 423 · prototype

```
pct_string_view boost::urls::authority_view::encoded_userinfo() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 376](symbols-1766.md#sym-1765543)

<a id="sym-1765545"></a>

## boost::urls::authority_view::user

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/authority_view.hpp, строка 473 · function

```
BOOST_URL_STRTOK_RETURN boost::urls::authority_view::user(BOOST_URL_STRTOK_ARG (token)) const
```

AST · строки 473–480

```
476 Объявляет — encoding_opts opt;
477 Записывает в opt.space_as_plus значение false
478 Возвращает encoded_user().decode( opt, std::move(token))
```

<a id="sym-1765546"></a>

## boost::urls::authority_view::encoded_user

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/authority_view.hpp, строка 526 · prototype

```
pct_string_view boost::urls::authority_view::encoded_user() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 478](symbols-1766.md#sym-1765545)

<a id="sym-1765547"></a>

## boost::urls::authority_view::has_password

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/authority_view.hpp, строка 569 · prototype

```
bool boost::urls::authority_view::has_password() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1765548"></a>

## boost::urls::authority_view::password

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/authority_view.hpp, строка 617 · function

```
BOOST_URL_STRTOK_RETURN boost::urls::authority_view::password(BOOST_URL_STRTOK_ARG (token)) const
```

AST · строки 617–624

```
620 Объявляет — encoding_opts opt;
621 Записывает в opt.space_as_plus значение false
622 Возвращает encoded_password().decode( opt, std::move(token))
```

<a id="sym-1765549"></a>

## boost::urls::authority_view::encoded_password

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/authority_view.hpp, строка 666 · prototype

```
pct_string_view boost::urls::authority_view::encoded_password() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 622](symbols-1766.md#sym-1765548)

<a id="sym-1765550"></a>

## boost::urls::authority_view::host_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/authority_view.hpp, строка 703 · function

```
urls::host_type boost::urls::authority_view::host_type() const
```

AST · строки 703–706

```
705 Возвращает u_.host_type_
```

<a id="sym-1765551"></a>

## boost::urls::authority_view::host

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/authority_view.hpp, строка 745 · function

```
BOOST_URL_STRTOK_RETURN boost::urls::authority_view::host(BOOST_URL_STRTOK_ARG (token)) const
```

AST · строки 745–752

```
748 Объявляет — encoding_opts opt;
749 Записывает в opt.space_as_plus значение false
750 Возвращает encoded_host().decode( opt, std::move(token))
```

<a id="sym-1765552"></a>

## boost::urls::authority_view::encoded_host

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/authority_view.hpp, строка 789 · prototype

```
pct_string_view boost::urls::authority_view::encoded_host() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 750](symbols-1766.md#sym-1765551)

<a id="sym-1765553"></a>

## boost::urls::authority_view::host_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/authority_view.hpp, строка 845 · function

```
BOOST_URL_STRTOK_RETURN boost::urls::authority_view::host_address(BOOST_URL_STRTOK_ARG (token)) const
```

AST · строки 845–852

```
848 Объявляет — encoding_opts opt;
849 Записывает в opt.space_as_plus значение false
850 Возвращает encoded_host_address().decode( opt, std::move(token))
```

<a id="sym-1765554"></a>

## boost::urls::authority_view::encoded_host_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/authority_view.hpp, строка 908 · prototype

```
pct_string_view boost::urls::authority_view::encoded_host_address() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 850](symbols-1766.md#sym-1765553)

<a id="sym-1765555"></a>

## boost::urls::authority_view::host_ipv4_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/authority_view.hpp, строка 949 · prototype

```
ipv4_address boost::urls::authority_view::host_ipv4_address() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1765556"></a>

## boost::urls::authority_view::host_ipv6_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/authority_view.hpp, строка 998 · prototype

```
ipv6_address boost::urls::authority_view::host_ipv6_address() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1765557"></a>

## boost::urls::authority_view::host_ipvfuture

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/authority_view.hpp, строка 1032 · prototype

```
core::string_view boost::urls::authority_view::host_ipvfuture() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1765558"></a>

## boost::urls::authority_view::host_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/authority_view.hpp, строка 1073 · function

```
BOOST_URL_STRTOK_RETURN boost::urls::authority_view::host_name(BOOST_URL_STRTOK_ARG (token)) const
```

AST · строки 1073–1080

```
1076 Объявляет — encoding_opts opt;
1077 Записывает в opt.space_as_plus значение false
1078 Возвращает encoded_host_name().decode( opt, std::move(token))
```

<a id="sym-1765559"></a>

## boost::urls::authority_view::encoded_host_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/authority_view.hpp, строка 1119 · prototype

```
pct_string_view boost::urls::authority_view::encoded_host_name() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1078](symbols-1766.md#sym-1765558)

<a id="sym-1765560"></a>

## boost::urls::authority_view::has_port

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/authority_view.hpp, строка 1162 · prototype

```
bool boost::urls::authority_view::has_port() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1765561"></a>

## boost::urls::authority_view::port

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/authority_view.hpp, строка 1199 · prototype

```
core::string_view boost::urls::authority_view::port() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1765562"></a>

## boost::urls::authority_view::port_number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/authority_view.hpp, строка 1236 · prototype

```
std::uint16_t boost::urls::authority_view::port_number() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1765563"></a>

## boost::urls::authority_view::encoded_host_and_port

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/authority_view.hpp, строка 1277 · prototype

```
pct_string_view boost::urls::authority_view::encoded_host_and_port() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1765564"></a>

## boost::urls::authority_view::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/authority_view.hpp, строка 1304 · prototype

```
int boost::urls::authority_view::compare(authority_view const & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1765565"></a>

## boost::urls::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/authority_view.hpp, строка 1323 · function

```
bool boost::urls::operator ==(authority_view const & a0,authority_view const & a1)
```

AST · строки 1323–1328

```
1327 Возвращает a0.compare(a1) == 0
```

<a id="sym-1765566"></a>

## boost::urls::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/authority_view.hpp, строка 1347 · function

```
bool boost::urls::operator !=(authority_view const & a0,authority_view const & a1)
```

AST · строки 1347–1352

```
1351 Возвращает ! (a0 == a1)
```

<a id="sym-1765567"></a>

## boost::urls::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/authority_view.hpp, строка 1371 · function

```
bool boost::urls::operator <(authority_view const & a0,authority_view const & a1)
```

AST · строки 1371–1376

```
1375 Возвращает a0.compare(a1) < 0
```

<a id="sym-1765568"></a>

## boost::urls::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/authority_view.hpp, строка 1395 · function

```
bool boost::urls::operator <=(authority_view const & a0,authority_view const & a1)
```

AST · строки 1395–1400

```
1399 Возвращает a0.compare(a1) <= 0
```

<a id="sym-1765569"></a>

## boost::urls::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/authority_view.hpp, строка 1419 · function

```
bool boost::urls::operator >(authority_view const & a0,authority_view const & a1)
```

AST · строки 1419–1424

```
1423 Возвращает a0.compare(a1) > 0
```

<a id="sym-1765570"></a>

## boost::urls::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/authority_view.hpp, строка 1443 · function

```
bool boost::urls::operator >=(authority_view const & a0,authority_view const & a1)
```

AST · строки 1443–1448

```
1447 Возвращает a0.compare(a1) >= 0
```

<a id="sym-1765571"></a>

## boost::urls::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/authority_view.hpp, строка 1472 · function

```
std::ostream & boost::urls::operator <<(std::ostream & os,authority_view const & a)
```

AST · строки 1472–1477

```
1476 Возвращает os << a.buffer()
```

<a id="sym-1765572"></a>

## boost::urls::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/authority_view.hpp, строка 1499 · prototype

```
std::ostream & boost::urls::operator <<(std::ostream & os,authority_view const & a)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765571)

<a id="sym-1765573"></a>

## boost::urls::parse_authority

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/authority_view.hpp, строка 1545 · prototype

```
BOOST_URL_DECL system::result<authority_view> boost::urls::parse_authority(core::string_view s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765574"></a>

## boost::urls::detail::make_decode_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/decode_view.hpp, строка 34 · prototype

```
decode_view boost::urls::detail::make_decode_view(Args &&...args)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765623)

<a id="sym-1765575"></a>

## boost::urls::decode_view::decode_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/decode_view.hpp, строка 90 · function

```
BOOST_CXX14_CONSTEXPR boost::urls::decode_view::decode_view(core::string_view s,std::size_t n,encoding_opts opt)
```

AST · строки 90–99

```
94 Инициализирует — : p_(s.data()) , n_(s.size()) , dn_(n) , space_as_plus_( opt.space_as_plus)
99 Пустое тело функции.
```

<a id="sym-1765576"></a>

## boost::urls::decode_view::decode_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/decode_view.hpp, строка 162 · prototype

```
BOOST_CXX14_CONSTEXPR boost::urls::decode_view::decode_view()
```

Явное объявление · строки 162–162

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1765577"></a>

## boost::urls::decode_view::decode_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/decode_view.hpp, строка 201 · function

```
BOOST_CXX14_CONSTEXPR boost::urls::decode_view::decode_view(pct_string_view s,encoding_opts opt={})
```

AST · строки 201–209

```
204 Инициализирует — : decode_view( detail::to_sv(s), s.decoded_size(), opt)
208 Пустое тело функции.
```

<a id="sym-1765578"></a>

## boost::urls::decode_view::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/decode_view.hpp, строка 233 · function

```
bool boost::urls::decode_view::empty() const
```

Результат определяет оператор == для левого операнда n_ и правого операнда 0.

AST · строки 233–236

```
235 Возвращает n_ == 0
```

<a id="sym-1765579"></a>

## boost::urls::decode_view::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/decode_view.hpp, строка 259 · function

```
size_type boost::urls::decode_view::size() const
```

AST · строки 259–262

```
261 Возвращает dn_
```

<a id="sym-1765580"></a>

## boost::urls::decode_view::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/decode_view.hpp, строка 280 · prototype

```
iterator boost::urls::decode_view::begin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1765581"></a>

## boost::urls::decode_view::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/decode_view.hpp, строка 298 · prototype

```
iterator boost::urls::decode_view::end() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1765582"></a>

## boost::urls::decode_view::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/decode_view.hpp, строка 321 · prototype

```
reference boost::urls::decode_view::front() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1765583"></a>

## boost::urls::decode_view::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/decode_view.hpp, строка 344 · prototype

```
reference boost::urls::decode_view::back() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1765584"></a>

## boost::urls::decode_view::starts_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/decode_view.hpp, строка 364 · prototype

```
BOOST_URL_DECL bool boost::urls::decode_view::starts_with(core::string_view s) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1765585"></a>

## boost::urls::decode_view::ends_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/decode_view.hpp, строка 384 · prototype

```
BOOST_URL_DECL bool boost::urls::decode_view::ends_with(core::string_view s) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1765586"></a>

## boost::urls::decode_view::starts_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/decode_view.hpp, строка 404 · prototype

```
BOOST_URL_DECL bool boost::urls::decode_view::starts_with(char ch) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1765587"></a>

## boost::urls::decode_view::ends_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/decode_view.hpp, строка 424 · prototype

```
BOOST_URL_DECL bool boost::urls::decode_view::ends_with(char ch) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1765588"></a>

## boost::urls::decode_view::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/decode_view.hpp, строка 439 · prototype

```
BOOST_URL_DECL const_iterator boost::urls::decode_view::find(char ch) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1765589"></a>

## boost::urls::decode_view::rfind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/decode_view.hpp, строка 454 · prototype

```
BOOST_URL_DECL const_iterator boost::urls::decode_view::rfind(char ch) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1765590"></a>

## boost::urls::decode_view::remove_prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/decode_view.hpp, строка 477 · prototype

```
BOOST_URL_DECL void boost::urls::decode_view::remove_prefix(size_type n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765591"></a>

## boost::urls::decode_view::remove_suffix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/decode_view.hpp, строка 500 · prototype

```
BOOST_URL_DECL void boost::urls::decode_view::remove_suffix(size_type n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765592"></a>

## boost::urls::decode_view::options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/decode_view.hpp, строка 507 · function

```
encoding_opts boost::urls::decode_view::options() const
```

AST · строки 507–512

```
509 Объявляет — encoding_opts opt;
510 Записывает в opt.space_as_plus значение space_as_plus_
511 Возвращает opt
```

<a id="sym-1765593"></a>

## boost::urls::decode_view::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/decode_view.hpp, строка 539 · prototype

```
BOOST_CXX14_CONSTEXPR int boost::urls::decode_view::compare(core::string_view other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1765594"></a>

## boost::urls::decode_view::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/decode_view.hpp, строка 560 · prototype

```
BOOST_CXX14_CONSTEXPR int boost::urls::decode_view::compare(decode_view other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1765595"></a>

## boost::urls::decode_view::decode_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/decode_view.hpp, строка 583 · function

```
BOOST_CXX14_CONSTEXPR int boost::urls::decode_view::decode_compare(decode_view s0,decode_view s1)
```

Возвращает результат s0.compare с аргументами s1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 583–586

```
585 Возвращает s0.compare(s1)
```

<a id="sym-1765596"></a>

## boost::urls::decode_view::decode_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/decode_view.hpp, строка 592 · function

```
BOOST_CXX14_CONSTEXPR int boost::urls::decode_view::decode_compare(decode_view s0,S const & s1)
```

Возвращает результат s0.compare с аргументами s1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 592–595

```
594 Возвращает s0.compare(s1)
```

<a id="sym-1765597"></a>

## boost::urls::decode_view::decode_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/decode_view.hpp, строка 601 · function

```
BOOST_CXX14_CONSTEXPR int boost::urls::decode_view::decode_compare(S const & s0,decode_view s1)
```

AST · строки 601–604

```
603 Возвращает -s1.compare(s0)
```

<a id="sym-1765598"></a>

## boost::urls::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/decode_view.hpp, строка 615 · function

```
BOOST_CXX14_CONSTEXPR auto boost::urls::operator ==(S0 const & lhs,S1 const & rhs)
```

AST · строки 615–621

```
620 Возвращает decode_compare(lhs, rhs) == 0
```

<a id="sym-1765599"></a>

## boost::urls::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/decode_view.hpp, строка 682 · function

```
BOOST_CXX14_CONSTEXPR auto boost::urls::operator !=(S0 const & lhs,S1 const & rhs)
```

AST · строки 682–688

```
687 Возвращает decode_compare(lhs, rhs) != 0
```

<a id="sym-1765600"></a>

## boost::urls::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/decode_view.hpp, строка 699 · function

```
BOOST_CXX14_CONSTEXPR bool boost::urls::operator !=(decode_view const & lhs,decode_view const & rhs)
```

AST · строки 699–704

```
703 Возвращает decode_compare(lhs, rhs) != 0
```

<a id="sym-1765601"></a>

## boost::urls::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/decode_view.hpp, строка 716 · function

```
BOOST_CXX14_CONSTEXPR bool boost::urls::operator !=(decode_view const & lhs,S const & rhs)
```

AST · строки 716–721

```
720 Возвращает decode_compare(lhs, rhs) != 0
```

<a id="sym-1765602"></a>

## boost::urls::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/decode_view.hpp, строка 733 · function

```
BOOST_CXX14_CONSTEXPR bool boost::urls::operator !=(S const & lhs,decode_view const & rhs)
```

AST · строки 733–738

```
737 Возвращает decode_compare(lhs, rhs) != 0
```

<a id="sym-1765603"></a>

## boost::urls::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/decode_view.hpp, строка 749 · function

```
BOOST_CXX14_CONSTEXPR auto boost::urls::operator <(S0 const & lhs,S1 const & rhs)
```

AST · строки 749–755

```
754 Возвращает decode_compare(lhs, rhs) < 0
```

<a id="sym-1765604"></a>

## boost::urls::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/decode_view.hpp, строка 766 · function

```
BOOST_CXX14_CONSTEXPR bool boost::urls::operator <(decode_view const & lhs,decode_view const & rhs)
```

AST · строки 766–771

```
770 Возвращает decode_compare(lhs, rhs) < 0
```

<a id="sym-1765605"></a>

## boost::urls::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/decode_view.hpp, строка 783 · function

```
BOOST_CXX14_CONSTEXPR bool boost::urls::operator <(decode_view const & lhs,S const & rhs)
```

AST · строки 783–788

```
787 Возвращает decode_compare(lhs, rhs) < 0
```

<a id="sym-1765606"></a>

## boost::urls::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/decode_view.hpp, строка 800 · function

```
BOOST_CXX14_CONSTEXPR bool boost::urls::operator <(S const & lhs,decode_view const & rhs)
```

AST · строки 800–805

```
804 Возвращает decode_compare(lhs, rhs) < 0
```

<a id="sym-1765607"></a>

## boost::urls::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/decode_view.hpp, строка 816 · function

```
BOOST_CXX14_CONSTEXPR auto boost::urls::operator <=(S0 const & lhs,S1 const & rhs)
```

AST · строки 816–822

```
821 Возвращает decode_compare(lhs, rhs) <= 0
```

<a id="sym-1765608"></a>

## boost::urls::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/decode_view.hpp, строка 833 · function

```
BOOST_CXX14_CONSTEXPR bool boost::urls::operator <=(decode_view const & lhs,decode_view const & rhs)
```

AST · строки 833–838

```
837 Возвращает decode_compare(lhs, rhs) <= 0
```

<a id="sym-1765609"></a>

## boost::urls::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/decode_view.hpp, строка 850 · function

```
BOOST_CXX14_CONSTEXPR bool boost::urls::operator <=(decode_view const & lhs,S const & rhs)
```

AST · строки 850–855

```
854 Возвращает decode_compare(lhs, rhs) <= 0
```

<a id="sym-1765610"></a>

## boost::urls::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/decode_view.hpp, строка 867 · function

```
BOOST_CXX14_CONSTEXPR bool boost::urls::operator <=(S const & lhs,decode_view const & rhs)
```

AST · строки 867–872

```
871 Возвращает decode_compare(lhs, rhs) <= 0
```

<a id="sym-1765611"></a>

## boost::urls::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/decode_view.hpp, строка 883 · function

```
BOOST_CXX14_CONSTEXPR auto boost::urls::operator >(S0 const & lhs,S1 const & rhs)
```

AST · строки 883–889

```
888 Возвращает decode_compare(lhs, rhs) > 0
```

<a id="sym-1765612"></a>

## boost::urls::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/decode_view.hpp, строка 900 · function

```
BOOST_CXX14_CONSTEXPR bool boost::urls::operator >(decode_view const & lhs,decode_view const & rhs)
```

AST · строки 900–905

```
904 Возвращает decode_compare(lhs, rhs) > 0
```

<a id="sym-1765613"></a>

## boost::urls::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/decode_view.hpp, строка 917 · function

```
BOOST_CXX14_CONSTEXPR bool boost::urls::operator >(decode_view const & lhs,S const & rhs)
```

AST · строки 917–922

```
921 Возвращает decode_compare(lhs, rhs) > 0
```

<a id="sym-1765614"></a>

## boost::urls::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/decode_view.hpp, строка 934 · function

```
BOOST_CXX14_CONSTEXPR bool boost::urls::operator >(S const & lhs,decode_view const & rhs)
```

AST · строки 934–939

```
938 Возвращает decode_compare(lhs, rhs) > 0
```

<a id="sym-1765615"></a>

## boost::urls::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/decode_view.hpp, строка 950 · function

```
BOOST_CXX14_CONSTEXPR auto boost::urls::operator >=(S0 const & lhs,S1 const & rhs)
```

AST · строки 950–956

```
955 Возвращает decode_compare(lhs, rhs) >= 0
```

<a id="sym-1765616"></a>

## boost::urls::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/decode_view.hpp, строка 967 · function

```
BOOST_CXX14_CONSTEXPR bool boost::urls::operator >=(decode_view const & lhs,decode_view const & rhs)
```

AST · строки 967–972

```
971 Возвращает decode_compare(lhs, rhs) >= 0
```

<a id="sym-1765617"></a>

## boost::urls::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/decode_view.hpp, строка 984 · function

```
BOOST_CXX14_CONSTEXPR bool boost::urls::operator >=(decode_view const & lhs,S const & rhs)
```

AST · строки 984–989

```
988 Возвращает decode_compare(lhs, rhs) >= 0
```

<a id="sym-1765618"></a>

## boost::urls::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/decode_view.hpp, строка 1001 · function

```
BOOST_CXX14_CONSTEXPR bool boost::urls::operator >=(S const & lhs,decode_view const & rhs)
```

AST · строки 1001–1006

```
1005 Возвращает decode_compare(lhs, rhs) >= 0
```

<a id="sym-1765619"></a>

## boost::urls::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/decode_view.hpp, строка 1022 · function

```
std::ostream & boost::urls::operator <<(std::ostream & os,decode_view const & s)
```

AST · строки 1022–1029

```
1027 Вызывает s.write(os)
1028 Возвращает os
```

<a id="sym-1765620"></a>

## boost::urls::decode_view::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/decode_view.hpp, строка 1034 · prototype

```
BOOST_URL_DECL void boost::urls::decode_view::write(std::ostream & os) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1765621"></a>

## boost::urls::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/decode_view.hpp, строка 1050 · prototype

```
std::ostream & boost::urls::operator <<(std::ostream & os,decode_view const & s)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765619)

<a id="sym-1765622"></a>

## boost::urls::pct_string_view::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/decode_view.hpp, строка 1058 · function

```
decode_view boost::urls::pct_string_view::operator *() const
```

Возвращает результат decode_view с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1058–1061

```
1060 Возвращает decode_view(*this)
```

<a id="sym-1765623"></a>

## boost::urls::detail::make_decode_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/decode_view.hpp, строка 1067 · function

```
decode_view boost::urls::detail::make_decode_view(Args &&...args)
```

AST · строки 1067–1072

```
1070 Возвращает decode_view( std::forward<Args>(args)...)
```

<a id="sym-1765624"></a>

## boost::urls::detail::any_params_iter::any_params_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_params_iter.hpp, строка 38 · function

```
boost::urls::detail::any_params_iter::any_params_iter(bool empty_,core::string_view s0_={},core::string_view s1_={})
```

AST · строки 38–46

```
42 Инициализирует — : s0(s0_) , s1(s1_) , empty(empty_)
45 Пустое тело функции.
```

<a id="sym-1765625"></a>

## boost::urls::detail::any_params_iter::~any_params_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_params_iter.hpp, строка 59 · prototype

```
BOOST_URL_DECL boost::urls::detail::any_params_iter::~any_params_iter()
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1765626"></a>

## boost::urls::detail::any_params_iter::rewind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_params_iter.hpp, строка 64 · prototype

```
void boost::urls::detail::any_params_iter::rewind()
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1765627"></a>

## boost::urls::detail::any_params_iter::measure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_params_iter.hpp, строка 73 · prototype

```
bool boost::urls::detail::any_params_iter::measure(std::size_t & n)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1765628"></a>

## boost::urls::detail::any_params_iter::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_params_iter.hpp, строка 80 · prototype

```
void boost::urls::detail::any_params_iter::copy(char * & dest,char const * end)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1765629"></a>

## boost::urls::detail::query_iter::query_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_params_iter.hpp, строка 99 · prototype

```
BOOST_URL_DECL boost::urls::detail::query_iter::query_iter(core::string_view s,bool ne=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765630"></a>

## boost::urls::detail::query_iter::rewind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_params_iter.hpp, строка 109 · prototype

```
void boost::urls::detail::query_iter::rewind()
```

Реализация для этой записи пока не установлена.

<a id="sym-1765631"></a>

## boost::urls::detail::query_iter::measure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_params_iter.hpp, строка 110 · prototype

```
bool boost::urls::detail::query_iter::measure(std::size_t &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765632"></a>

## boost::urls::detail::query_iter::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_params_iter.hpp, строка 111 · prototype

```
void boost::urls::detail::query_iter::copy(char * &,char const *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765633"></a>

## boost::urls::detail::query_iter::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_params_iter.hpp, строка 112 · prototype

```
void boost::urls::detail::query_iter::increment()
```

Реализация для этой записи пока не установлена.

<a id="sym-1765634"></a>

## boost::urls::detail::param_iter::param_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_params_iter.hpp, строка 128 · prototype

```
boost::urls::detail::param_iter::param_iter(param_view const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765635"></a>

## boost::urls::detail::param_iter::rewind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_params_iter.hpp, строка 135 · prototype

```
void boost::urls::detail::param_iter::rewind()
```

Реализация для этой записи пока не установлена.

<a id="sym-1765636"></a>

## boost::urls::detail::param_iter::measure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_params_iter.hpp, строка 136 · prototype

```
bool boost::urls::detail::param_iter::measure(std::size_t &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765637"></a>

## boost::urls::detail::param_iter::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_params_iter.hpp, строка 137 · prototype

```
void boost::urls::detail::param_iter::copy(char * &,char const *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765638"></a>

## boost::urls::detail::params_iter_base::measure_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_params_iter.hpp, строка 153 · prototype

```
BOOST_URL_DECL void boost::urls::detail::params_iter_base::measure_impl(std::size_t & n,param_view const & p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765639"></a>

## boost::urls::detail::params_iter_base::copy_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_params_iter.hpp, строка 161 · prototype

```
BOOST_URL_DECL void boost::urls::detail::params_iter_base::copy_impl(char * & dest,char const * end,param_view const & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765640"></a>

## boost::urls::detail::params_iter::BOOST_STATIC_ASSERT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_params_iter.hpp, строка 175 · prototype

```
boost::urls::detail::params_iter::BOOST_STATIC_ASSERT(std::is_convertible<typename std::iterator_traits<FwdIt>::reference,param_view>::value)
```

[Одноимённые определения макроса](macros.md#macro-143)

<a id="sym-1765641"></a>

## boost::urls::detail::params_iter::params_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_params_iter.hpp, строка 181 · function

```
boost::urls::detail::params_iter::params_iter(FwdIt first,FwdIt last)
```

AST · строки 181–190

```
184 Инициализирует — : any_params_iter( first == last) , it0_(first) , it_(first) , end_(last)
189 Пустое тело функции.
```

<a id="sym-1765642"></a>

## boost::urls::detail::params_iter::rewind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_params_iter.hpp, строка 198 · function

```
void boost::urls::detail::params_iter::rewind()
```

Выполняет присваивание it_ из it0_. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 198–201

```
200 Записывает в it_ значение it0_
```

<a id="sym-1765643"></a>

## boost::urls::detail::params_iter::measure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_params_iter.hpp, строка 204 · function

```
bool boost::urls::detail::params_iter::measure(std::size_t & n)
```

AST · строки 204–212

```
207 Если (it_ == end_)
208   Возвращает false
209 Вызывает measure_impl(n, param_view(*it_++))
211 Возвращает true
```

<a id="sym-1765644"></a>

## boost::urls::detail::params_iter::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_params_iter.hpp, строка 215 · function

```
void boost::urls::detail::params_iter::copy(char * & dest,char const * end)
```

AST · строки 215–221

```
219 Вызывает copy_impl(dest, end, param_view(*it_++))
```

<a id="sym-1765645"></a>

## boost::urls::detail::param_encoded_iter::param_encoded_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_params_iter.hpp, строка 237 · prototype

```
boost::urls::detail::param_encoded_iter::param_encoded_iter(param_pct_view const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765646"></a>

## boost::urls::detail::param_encoded_iter::rewind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_params_iter.hpp, строка 244 · prototype

```
void boost::urls::detail::param_encoded_iter::rewind()
```

Реализация для этой записи пока не установлена.

<a id="sym-1765647"></a>

## boost::urls::detail::param_encoded_iter::measure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_params_iter.hpp, строка 245 · prototype

```
bool boost::urls::detail::param_encoded_iter::measure(std::size_t &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765648"></a>

## boost::urls::detail::param_encoded_iter::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_params_iter.hpp, строка 246 · prototype

```
void boost::urls::detail::param_encoded_iter::copy(char * &,char const *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765649"></a>

## boost::urls::detail::params_encoded_iter_base::measure_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_params_iter.hpp, строка 263 · prototype

```
BOOST_URL_DECL void boost::urls::detail::params_encoded_iter_base::measure_impl(std::size_t & n,param_view const & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765650"></a>

## boost::urls::detail::params_encoded_iter_base::copy_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_params_iter.hpp, строка 270 · prototype

```
BOOST_URL_DECL void boost::urls::detail::params_encoded_iter_base::copy_impl(char * & dest,char const * end,param_view const & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765651"></a>

## boost::urls::detail::params_encoded_iter::BOOST_STATIC_ASSERT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_params_iter.hpp, строка 284 · prototype

```
boost::urls::detail::params_encoded_iter::BOOST_STATIC_ASSERT(std::is_convertible<typename std::iterator_traits<FwdIt>::reference,param_view>::value)
```

[Одноимённые определения макроса](macros.md#macro-143)

<a id="sym-1765652"></a>

## boost::urls::detail::params_encoded_iter::params_encoded_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_params_iter.hpp, строка 290 · function

```
boost::urls::detail::params_encoded_iter::params_encoded_iter(FwdIt first,FwdIt last)
```

AST · строки 290–299

```
293 Инициализирует — : any_params_iter( first == last) , it0_(first) , it_(first) , end_(last)
298 Пустое тело функции.
```

<a id="sym-1765653"></a>

## boost::urls::detail::params_encoded_iter::rewind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_params_iter.hpp, строка 307 · function

```
void boost::urls::detail::params_encoded_iter::rewind()
```

Выполняет присваивание it_ из it0_. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 307–310

```
309 Записывает в it_ значение it0_
```

<a id="sym-1765654"></a>

## boost::urls::detail::params_encoded_iter::measure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_params_iter.hpp, строка 313 · function

```
bool boost::urls::detail::params_encoded_iter::measure(std::size_t & n)
```

AST · строки 313–323

```
316 Если (it_ == end_)
317   Возвращает false
319 Вызывает measure_impl(n, param_pct_view( param_view(*it_++)))
322 Возвращает true
```

<a id="sym-1765655"></a>

## boost::urls::detail::params_encoded_iter::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_params_iter.hpp, строка 326 · function

```
void boost::urls::detail::params_encoded_iter::copy(char * & dest,char const * end)
```

AST · строки 326–333

```
331 Вызывает copy_impl(dest, end, param_view(*it_++))
```

<a id="sym-1765656"></a>

## boost::urls::detail::param_value_iter::param_value_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_params_iter.hpp, строка 347 · function

```
boost::urls::detail::param_value_iter::param_value_iter(std::size_t nk,core::string_view const & value,bool has_value)
```

AST · строки 347–357

```
351 Инициализирует — : any_params_iter( false, value) , nk_(nk) , has_value_(has_value)
356 Пустое тело функции.
```

<a id="sym-1765657"></a>

## boost::urls::detail::param_value_iter::rewind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_params_iter.hpp, строка 364 · prototype

```
void boost::urls::detail::param_value_iter::rewind()
```

Реализация для этой записи пока не установлена.

<a id="sym-1765658"></a>

## boost::urls::detail::param_value_iter::measure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_params_iter.hpp, строка 365 · prototype

```
bool boost::urls::detail::param_value_iter::measure(std::size_t &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765659"></a>

## boost::urls::detail::param_value_iter::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_params_iter.hpp, строка 366 · prototype

```
void boost::urls::detail::param_value_iter::copy(char * &,char const *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765660"></a>

## boost::urls::detail::param_encoded_value_iter::param_encoded_value_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_params_iter.hpp, строка 380 · function

```
boost::urls::detail::param_encoded_value_iter::param_encoded_value_iter(std::size_t nk,pct_string_view const & value,bool has_value)
```

AST · строки 380–390

```
384 Инициализирует — : any_params_iter( false, value) , nk_(nk) , has_value_(has_value)
389 Пустое тело функции.
```

<a id="sym-1765661"></a>

## boost::urls::detail::param_encoded_value_iter::rewind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_params_iter.hpp, строка 397 · prototype

```
void boost::urls::detail::param_encoded_value_iter::rewind()
```

Реализация для этой записи пока не установлена.

<a id="sym-1765662"></a>

## boost::urls::detail::param_encoded_value_iter::measure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_params_iter.hpp, строка 398 · prototype

```
bool boost::urls::detail::param_encoded_value_iter::measure(std::size_t &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765663"></a>

## boost::urls::detail::param_encoded_value_iter::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_params_iter.hpp, строка 399 · prototype

```
void boost::urls::detail::param_encoded_value_iter::copy(char * &,char const *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765664"></a>

## boost::urls::detail::make_params_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_params_iter.hpp, строка 406 · function

```
params_iter<FwdIt> boost::urls::detail::make_params_iter(FwdIt first,FwdIt last)
```

AST · строки 406–411

```
409 Возвращает params_iter< FwdIt>(first, last)
```

<a id="sym-1765665"></a>

## boost::urls::detail::make_params_encoded_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_params_iter.hpp, строка 415 · function

```
params_encoded_iter<FwdIt> boost::urls::detail::make_params_encoded_iter(FwdIt first,FwdIt last)
```

AST · строки 415–420

```
418 Возвращает params_encoded_iter< FwdIt>(first, last)
```

<a id="sym-1765666"></a>

## boost::urls::detail::any_segments_iter::any_segments_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_segments_iter.hpp, строка 28 · function

```
boost::urls::detail::any_segments_iter::any_segments_iter(core::string_view s_={})
```

AST · строки 28–32

```
30 Инициализирует — : s(s_)
31 Пустое тело функции.
```

<a id="sym-1765667"></a>

## boost::urls::detail::any_segments_iter::~any_segments_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_segments_iter.hpp, строка 34 · prototype

```
boost::urls::detail::any_segments_iter::~any_segments_iter()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1765668"></a>

## boost::urls::detail::any_segments_iter::rewind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_segments_iter.hpp, строка 60 · prototype

```
void boost::urls::detail::any_segments_iter::rewind()
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1765669"></a>

## boost::urls::detail::any_segments_iter::measure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_segments_iter.hpp, строка 66 · prototype

```
bool boost::urls::detail::any_segments_iter::measure(std::size_t & n)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1765670"></a>

## boost::urls::detail::any_segments_iter::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_segments_iter.hpp, строка 70 · prototype

```
void boost::urls::detail::any_segments_iter::copy(char * & dest,char const * end)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1765671"></a>

## boost::urls::detail::segment_iter::~segment_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_segments_iter.hpp, строка 86 · prototype

```
boost::urls::detail::segment_iter::~segment_iter()
```

Явное объявление · строки 86–86

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1765672"></a>

## boost::urls::detail::segment_iter::segment_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_segments_iter.hpp, строка 89 · prototype

```
boost::urls::detail::segment_iter::segment_iter(core::string_view s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765673"></a>

## boost::urls::detail::segment_iter::rewind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_segments_iter.hpp, строка 94 · prototype

```
void boost::urls::detail::segment_iter::rewind()
```

Реализация для этой записи пока не установлена.

<a id="sym-1765674"></a>

## boost::urls::detail::segment_iter::measure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_segments_iter.hpp, строка 95 · prototype

```
bool boost::urls::detail::segment_iter::measure(std::size_t &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765675"></a>

## boost::urls::detail::segment_iter::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_segments_iter.hpp, строка 96 · prototype

```
void boost::urls::detail::segment_iter::copy(char * &,char const *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765676"></a>

## boost::urls::detail::segments_iter_base::measure_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_segments_iter.hpp, строка 109 · prototype

```
BOOST_URL_DECL void boost::urls::detail::segments_iter_base::measure_impl(std::size_t &,core::string_view,bool)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765677"></a>

## boost::urls::detail::segments_iter_base::copy_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_segments_iter.hpp, строка 112 · prototype

```
BOOST_URL_DECL void boost::urls::detail::segments_iter_base::copy_impl(char * &,char const *,core::string_view,bool)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765678"></a>

## boost::urls::detail::segments_iter::BOOST_STATIC_ASSERT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_segments_iter.hpp, строка 123 · prototype

```
boost::urls::detail::segments_iter::BOOST_STATIC_ASSERT(std::is_convertible<typename std::iterator_traits<FwdIt>::reference,core::string_view>::value)
```

[Одноимённые определения макроса](macros.md#macro-143)

<a id="sym-1765679"></a>

## boost::urls::detail::segments_iter::segments_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_segments_iter.hpp, строка 129 · function

```
boost::urls::detail::segments_iter::segments_iter(FwdIt first,FwdIt last)
```

AST · строки 129–149

```
132 Инициализирует — : it_(first) , it0_(first) , end_(last)
136 Если (first != last)
138   Записывает в front значение *first
139   Объявляет — auto it = first;
140   Если (++it == last)
141     Записывает в fast_nseg значение 1
142   Иначе
143     Записывает в fast_nseg значение 2
145 Иначе
147   Записывает в fast_nseg значение 0
```

<a id="sym-1765680"></a>

## boost::urls::detail::segments_iter::rewind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_segments_iter.hpp, строка 157 · function

```
void boost::urls::detail::segments_iter::rewind()
```

Выполняет присваивание it_ из it0_. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 157–160

```
159 Записывает в it_ значение it0_
```

<a id="sym-1765681"></a>

## boost::urls::detail::segments_iter::measure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_segments_iter.hpp, строка 163 · function

```
bool boost::urls::detail::segments_iter::measure(std::size_t & n)
```

AST · строки 163–173

```
166 Если (it_ == end_)
167   Возвращает false
168 Вызывает measure_impl(n, detail::to_sv(*it_), encode_colons)
171 Операция — ++it_
172 Возвращает true
```

<a id="sym-1765682"></a>

## boost::urls::detail::segments_iter::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_segments_iter.hpp, строка 176 · function

```
void boost::urls::detail::segments_iter::copy(char * & dest,char const * end)
```

AST · строки 176–183

```
180 Вызывает copy_impl(dest, end, detail::to_sv(*it_++), encode_colons)
```

<a id="sym-1765683"></a>

## boost::urls::detail::segment_encoded_iter::~segment_encoded_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_segments_iter.hpp, строка 198 · prototype

```
boost::urls::detail::segment_encoded_iter::~segment_encoded_iter()
```

Явное объявление · строки 198–198

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1765684"></a>

## boost::urls::detail::segment_encoded_iter::segment_encoded_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_segments_iter.hpp, строка 201 · prototype

```
boost::urls::detail::segment_encoded_iter::segment_encoded_iter(pct_string_view const & s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765685"></a>

## boost::urls::detail::segment_encoded_iter::rewind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_segments_iter.hpp, строка 206 · prototype

```
void boost::urls::detail::segment_encoded_iter::rewind()
```

Реализация для этой записи пока не установлена.

<a id="sym-1765686"></a>

## boost::urls::detail::segment_encoded_iter::measure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_segments_iter.hpp, строка 207 · prototype

```
bool boost::urls::detail::segment_encoded_iter::measure(std::size_t &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765687"></a>

## boost::urls::detail::segment_encoded_iter::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_segments_iter.hpp, строка 208 · prototype

```
void boost::urls::detail::segment_encoded_iter::copy(char * &,char const *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765688"></a>

## boost::urls::detail::segments_encoded_iter_base::measure_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_segments_iter.hpp, строка 223 · prototype

```
BOOST_URL_DECL void boost::urls::detail::segments_encoded_iter_base::measure_impl(std::size_t &,core::string_view,bool)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765689"></a>

## boost::urls::detail::segments_encoded_iter_base::copy_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_segments_iter.hpp, строка 226 · prototype

```
BOOST_URL_DECL void boost::urls::detail::segments_encoded_iter_base::copy_impl(char * &,char const *,core::string_view,bool)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765690"></a>

## boost::urls::detail::segments_encoded_iter::BOOST_STATIC_ASSERT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_segments_iter.hpp, строка 237 · prototype

```
boost::urls::detail::segments_encoded_iter::BOOST_STATIC_ASSERT(std::is_convertible<typename std::iterator_traits<FwdIt>::reference,core::string_view>::value)
```

[Одноимённые определения макроса](macros.md#macro-143)

<a id="sym-1765691"></a>

## boost::urls::detail::segments_encoded_iter::segments_encoded_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_segments_iter.hpp, строка 243 · function

```
boost::urls::detail::segments_encoded_iter::segments_encoded_iter(FwdIt first,FwdIt last)
```

AST · строки 243–265

```
246 Инициализирует — : it_(first) , it0_(first) , end_(last)
250 Если (it_ != end_)
253   Записывает в front значение pct_string_view( detail::to_sv(*first))
255   Объявляет — auto it = first;
256   Если (++it == last)
257     Записывает в fast_nseg значение 1
258   Иначе
259     Записывает в fast_nseg значение 2
261 Иначе
263   Записывает в fast_nseg значение 0
```

<a id="sym-1765692"></a>

## boost::urls::detail::segments_encoded_iter::rewind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_segments_iter.hpp, строка 273 · function

```
void boost::urls::detail::segments_encoded_iter::rewind()
```

Выполняет присваивание it_ из it0_. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 273–276

```
275 Записывает в it_ значение it0_
```

<a id="sym-1765693"></a>

## boost::urls::detail::segments_encoded_iter::measure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_segments_iter.hpp, строка 279 · function

```
bool boost::urls::detail::segments_encoded_iter::measure(std::size_t & n)
```

AST · строки 279–290

```
282 Если (it_ == end_)
283   Возвращает false
285 Вызывает measure_impl(n, pct_string_view( detail::to_sv(*it_++)), encode_colons)
289 Возвращает true
```

<a id="sym-1765694"></a>

## boost::urls::detail::segments_encoded_iter::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_segments_iter.hpp, строка 293 · function

```
void boost::urls::detail::segments_encoded_iter::copy(char * & dest,char const * end)
```

AST · строки 293–300

```
297 Вызывает copy_impl(dest, end, detail::to_sv(*it_++), encode_colons)
```

<a id="sym-1765695"></a>

## boost::urls::detail::make_segments_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_segments_iter.hpp, строка 307 · function

```
segments_iter<FwdIt> boost::urls::detail::make_segments_iter(FwdIt first,FwdIt last)
```

AST · строки 307–312

```
310 Возвращает segments_iter< FwdIt>(first, last)
```

<a id="sym-1765696"></a>

## boost::urls::detail::make_segments_encoded_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/any_segments_iter.hpp, строка 316 · function

```
segments_encoded_iter<FwdIt> boost::urls::detail::make_segments_encoded_iter(FwdIt first,FwdIt last)
```

AST · строки 316–321

```
319 Возвращает segments_encoded_iter< FwdIt>(first, last)
```

<a id="sym-1765697"></a>

## boost::urls::detail::re_encoded_size_unsafe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/encode.hpp, строка 39 · function

```
std::size_t boost::urls::detail::re_encoded_size_unsafe(core::string_view s,CharSet const & unreserved)
```

AST · строки 39–70

```
43 Объявляет — std::size_t n = 0;
44 Объявляет — auto it = s.begin();
45 Объявляет — auto const end = s.end();
46 Цикл с условием — while(it != end)
48   Если (*it != '%')
50     Если ( unreserved(*it) )
51       Обновляет n операцией += с 1
52     Иначе
53       Обновляет n операцией += с 3
54     Операция — ++it
56   Иначе
58     Вызывает BOOST_ASSERT(end - it >= 3)
59     Вызывает BOOST_ASSERT( grammar::hexdig_value( it[1]) >= 0)
62     Вызывает BOOST_ASSERT( grammar::hexdig_value( it[2]) >= 0)
65     Обновляет n операцией += с 3
66     Обновляет it операцией += с 3
69 Возвращает n
```

<a id="sym-1765698"></a>

## boost::urls::detail::re_encode_unsafe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/encode.hpp, строка 76 · function

```
std::size_t boost::urls::detail::re_encode_unsafe(char * & dest_,char const * const end,core::string_view s,CharSet const & unreserved)
```

AST · строки 76–131

```
82 Объявляет — static constexpr bool lower_case = false;
83 Объявляет — char const* const hex = detail::hexdigs[lower_case];
84 Объявляет — auto const encode = [end, hex]( char*& dest, char c0) noexcept { auto c = static_cast<unsigned char>(c0); ignore_unused(end); *dest++ = '%'; BOOST_ASSERT(dest != end); *dest++ = hex[c>>4]; BOOST_ASSERT(dest != end); *dest++ = hex[c&0xf]; };
96 Вызывает ignore_unused(end)
98 Объявляет — auto dest = dest_;
99 Объявляет — auto const dest0 = dest;
100 Объявляет — auto const last = s.end();
101 Объявляет — std::size_t dn = 0;
102 Объявляет — auto it = s.begin();
103 Цикл с условием — while(it != last)
105   Вызывает BOOST_ASSERT(dest != end)
106   Если (*it != '%')
108     Если (unreserved(*it))
110       Записывает в *dest++ значение *it
112     Иначе
114       Вызывает encode(dest, *it)
115       Обновляет dn операцией += с 2
117     Операция — ++it
119   Иначе
121     Записывает в *dest++ значение *it++
122     Вызывает BOOST_ASSERT(dest != end)
123     Записывает в *dest++ значение *it++
124     Вызывает BOOST_ASSERT(dest != end)
125     Записывает в *dest++ значение *it++
126     Обновляет dn операцией += с 2
129 Записывает в dest_ значение dest
130 Возвращает dest - dest0 - dn
```

<a id="sym-1765699"></a>

## boost::urls::detail::re_encode_unsafe::__anon0857ae320102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/encode.hpp, строка 87 · function

```
boost::urls::detail::re_encode_unsafe::__anon0857ae320102( char*& dest, char c0)
```

Лямбда AST · строки 87–95

```
84 Захват лямбды — [end, hex]
88 Объявляет — auto c = static_cast<unsigned char>(c0);
89 Вызывает ignore_unused(end)
90 Записывает в *dest++ значение '%'
91 Вызывает BOOST_ASSERT(dest != end)
92 Записывает в *dest++ значение hex[c>>4]
93 Вызывает BOOST_ASSERT(dest != end)
94 Записывает в *dest++ значение hex[c&0xf]
```

<a id="sym-1765700"></a>

## boost::urls::detail::throw_system_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/except.hpp, строка 21 · prototype

```
BOOST_URL_DECL void BOOST_NORETURN boost::urls::detail::throw_system_error(system::error_code const & ec,source_location const & loc=BOOST_URL_POS)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765701"></a>

## boost::urls::detail::throw_errc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/except.hpp, строка 27 · prototype

```
BOOST_URL_DECL void BOOST_NORETURN boost::urls::detail::throw_errc(boost::system::errc::errc_t ev,source_location const & loc=BOOST_URL_POS)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765702"></a>

## boost::urls::detail::throw_invalid_argument

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/except.hpp, строка 35 · prototype

```
BOOST_URL_DECL void BOOST_NORETURN boost::urls::detail::throw_invalid_argument(source_location const & loc=BOOST_URL_POS)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765703"></a>

## boost::urls::detail::throw_length_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/except.hpp, строка 40 · prototype

```
BOOST_URL_DECL void BOOST_NORETURN boost::urls::detail::throw_length_error(source_location const & loc=BOOST_URL_POS)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765704"></a>

## boost::urls::detail::format_parse_context::format_parse_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/format_args.hpp, строка 36 · function

```
boost::urls::detail::format_parse_context::format_parse_context(char const * first,char const * last,std::size_t arg_id=0)
```

AST · строки 36–43

```
40 Инициализирует — : begin_( first ) , end_( last ) , arg_id_( arg_id )
43 Пустое тело функции.
```

<a id="sym-1765705"></a>

## boost::urls::detail::format_parse_context::format_parse_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/format_args.hpp, строка 46 · function

```
boost::urls::detail::format_parse_context::format_parse_context(core::string_view fmt,std::size_t arg_id=0)
```

AST · строки 46–53

```
49 Инициализирует — : format_parse_context( fmt.data(), fmt.data() + fmt.size(), arg_id )
53 Пустое тело функции.
```

<a id="sym-1765706"></a>

## boost::urls::detail::format_parse_context::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/format_args.hpp, строка 57 · function

```
char const * boost::urls::detail::format_parse_context::begin() const
```

AST · строки 57–60

```
59 Возвращает begin_
```

<a id="sym-1765707"></a>

## boost::urls::detail::format_parse_context::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/format_args.hpp, строка 64 · function

```
char const * boost::urls::detail::format_parse_context::end() const
```

AST · строки 64–67

```
66 Возвращает end_
```

<a id="sym-1765708"></a>

## boost::urls::detail::format_parse_context::advance_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/format_args.hpp, строка 71 · function

```
BOOST_CXX14_CONSTEXPR void boost::urls::detail::format_parse_context::advance_to(char const * it)
```

Выполняет присваивание begin_ из it. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 71–74

```
73 Записывает в begin_ значение it
```

<a id="sym-1765709"></a>

## boost::urls::detail::format_parse_context::next_arg_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/format_args.hpp, строка 77 · function

```
std::size_t boost::urls::detail::format_parse_context::next_arg_id()
```

AST · строки 77–80

```
79 Возвращает arg_id_++
```

<a id="sym-1765710"></a>

## boost::urls::detail::named_arg::named_arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/format_args.hpp, строка 94 · function

```
boost::urls::detail::named_arg::named_arg(core::string_view n,T const & v)
```

AST · строки 94–97

```
95 Инициализирует — : name(n) , value(v)
97 Пустое тело функции.
```

<a id="sym-1765711"></a>

## boost::urls::detail::format_arg::measure_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/format_args.hpp, строка 121 · prototype

```
void boost::urls::detail::format_arg::measure_impl(format_parse_context & pctx,measure_context & mctx,grammar::lut_chars const & cs,void const * a)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765748)

<a id="sym-1765712"></a>

## boost::urls::detail::format_arg::format_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/format_args.hpp, строка 130 · prototype

```
void boost::urls::detail::format_arg::format_impl(format_parse_context & pctx,format_context & fctx,grammar::lut_chars const & cs,void const * a)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765749)

<a id="sym-1765713"></a>

## boost::urls::detail::format_arg::format_arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/format_args.hpp, строка 138 · prototype

```
boost::urls::detail::format_arg::format_arg(A && a)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765745)

<a id="sym-1765714"></a>

## boost::urls::detail::format_arg::format_arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/format_args.hpp, строка 141 · prototype

```
boost::urls::detail::format_arg::format_arg(named_arg<A> && a)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765746)

<a id="sym-1765715"></a>

## boost::urls::detail::format_arg::format_arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/format_args.hpp, строка 144 · prototype

```
boost::urls::detail::format_arg::format_arg(core::string_view name,A && a)
```

[Разбор связанной реализации](symbols-1766.md#sym-1765747)

<a id="sym-1765716"></a>

## boost::urls::detail::format_arg::format_arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/format_args.hpp, строка 146 · function

```
boost::urls::detail::format_arg::format_arg()
```

AST · строки 146–148

```
147 Инициализирует — : format_arg(ignore_format{})
148 Пустое тело функции.
```

<a id="sym-1765717"></a>

## boost::urls::detail::format_arg::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/format_args.hpp, строка 151 · function

```
boost::urls::detail::format_arg::operator bool() const
```

Возвращает результат применения оператора ! к ignore_.

Границы Ctags · строки 151–154

```
153 Возвращает !ignore_
```

<a id="sym-1765718"></a>

## boost::urls::detail::format_arg::measure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/format_args.hpp, строка 157 · function

```
void boost::urls::detail::format_arg::measure(format_parse_context & pctx,measure_context & mctx,grammar::lut_chars const & cs)
```

Передаёт управление measure_ с аргументами  pctx, mctx, cs, arg_ . Сам вызов записан как отдельная инструкция.

AST · строки 157–163

```
162 Вызывает measure_( pctx, mctx, cs, arg_ )
```

<a id="sym-1765719"></a>

## boost::urls::detail::format_arg::format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/format_args.hpp, строка 166 · function

```
void boost::urls::detail::format_arg::format(format_parse_context & pctx,format_context & fctx,grammar::lut_chars const & cs)
```

Передаёт управление fmt_ с аргументами  pctx, fctx, cs, arg_ . Сам вызов записан как отдельная инструкция.

AST · строки 166–172

```
171 Вызывает fmt_( pctx, fctx, cs, arg_ )
```

<a id="sym-1765720"></a>

## boost::urls::detail::format_arg::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/format_args.hpp, строка 175 · function

```
core::string_view boost::urls::detail::format_arg::name() const
```

AST · строки 175–178

```
177 Возвращает name_
```

<a id="sym-1765721"></a>

## boost::urls::detail::format_arg::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/format_args.hpp, строка 181 · function

```
std::size_t boost::urls::detail::format_arg::value() const
```

AST · строки 181–184

```
183 Возвращает value_
```

<a id="sym-1765722"></a>

## boost::urls::detail::make_format_args

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/format_args.hpp, строка 190 · function

```
std::array<format_arg,sizeof...(Args)> boost::urls::detail::make_format_args(Args &&...args)
```

AST · строки 190–193

```
192 Возвращает {{ std::forward<Args>(args)... }}
```

<a id="sym-1765723"></a>

## boost::urls::detail::format_args::format_args

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/format_args.hpp, строка 202 · function

```
boost::urls::detail::format_args::format_args(detail::format_arg const * first,detail::format_arg const * last)
```

AST · строки 202–207

```
205 Инициализирует — : p_(first) , n_(static_cast<std::size_t>(last - first))
207 Пустое тело функции.
```

<a id="sym-1765724"></a>

## boost::urls::detail::format_args::format_args

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/format_args.hpp, строка 210 · function

```
boost::urls::detail::format_args::format_args(std::array<format_arg,N> const & store)
```

AST · строки 210–213

```
211 Инициализирует — : p_(store.data()) , n_(store.size())
213 Пустое тело функции.
```

<a id="sym-1765725"></a>

## boost::urls::detail::format_args::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/format_args.hpp, строка 216 · function

```
format_arg boost::urls::detail::format_args::get(std::size_t i) const
```

AST · строки 216–221

```
218 Если (i < n_)
219   Возвращает p_[i]
220 Возвращает {}
```

<a id="sym-1765726"></a>

## boost::urls::detail::format_args::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/format_args.hpp, строка 224 · function

```
format_arg boost::urls::detail::format_args::get(core::string_view name) const
```

AST · строки 224–232

```
226 Цикл — for (std::size_t i = 0; i < n_; ++i)
228   Если (p_[i].name() == name)
229     Возвращает p_[i]
231 Возвращает {}
```

<a id="sym-1765727"></a>

## boost::urls::detail::format_context::format_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/format_args.hpp, строка 242 · function

```
boost::urls::detail::format_context::format_context(char * out,format_args args)
```

AST · строки 242–247

```
245 Инициализирует — : args_( args ) , out_( out )
247 Пустое тело функции.
```

<a id="sym-1765728"></a>

## boost::urls::detail::format_context::args

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/format_args.hpp, строка 250 · function

```
format_args boost::urls::detail::format_context::args() const
```

AST · строки 250–253

```
252 Возвращает args_
```

<a id="sym-1765729"></a>

## boost::urls::detail::format_context::arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/format_args.hpp, строка 256 · function

```
format_arg boost::urls::detail::format_context::arg(std::size_t id) const
```

Возвращает результат args_.get с аргументами  id . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–259

```
258 Возвращает args_.get( id )
```

<a id="sym-1765730"></a>

## boost::urls::detail::format_context::arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/format_args.hpp, строка 262 · function

```
format_arg boost::urls::detail::format_context::arg(core::string_view name) const
```

Возвращает результат args_.get с аргументами  name . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 262–265

```
264 Возвращает args_.get( name )
```

<a id="sym-1765731"></a>

## boost::urls::detail::format_context::out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/format_args.hpp, строка 268 · function

```
char * boost::urls::detail::format_context::out()
```

AST · строки 268–271

```
270 Возвращает out_
```

<a id="sym-1765732"></a>

## boost::urls::detail::format_context::advance_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/format_args.hpp, строка 274 · function

```
void boost::urls::detail::format_context::advance_to(char * it)
```

Выполняет присваивание out_ из it. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 274–277

```
276 Записывает в out_ значение it
```

<a id="sym-1765733"></a>

## boost::urls::detail::measure_context::measure_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/format_args.hpp, строка 287 · function

```
boost::urls::detail::measure_context::measure_context(format_args args)
```

AST · строки 287–290

```
289 Инициализирует — : measure_context(0, args)
290 Пустое тело функции.
```

<a id="sym-1765734"></a>

## boost::urls::detail::measure_context::measure_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/format_args.hpp, строка 292 · function

```
boost::urls::detail::measure_context::measure_context(std::size_t out,format_args args)
```

AST · строки 292–297

```
295 Инициализирует — : args_( args ) , out_( out )
297 Пустое тело функции.
```

<a id="sym-1765735"></a>

## boost::urls::detail::measure_context::args

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/format_args.hpp, строка 300 · function

```
format_args boost::urls::detail::measure_context::args() const
```

AST · строки 300–303

```
302 Возвращает args_
```

<a id="sym-1765736"></a>

## boost::urls::detail::measure_context::arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/format_args.hpp, строка 306 · function

```
format_arg boost::urls::detail::measure_context::arg(std::size_t id) const
```

Возвращает результат args_.get с аргументами  id . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 306–309

```
308 Возвращает args_.get( id )
```

<a id="sym-1765737"></a>

## boost::urls::detail::measure_context::arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/format_args.hpp, строка 312 · function

```
format_arg boost::urls::detail::measure_context::arg(core::string_view name) const
```

Возвращает результат args_.get с аргументами  name . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 312–315

```
314 Возвращает args_.get( name )
```

<a id="sym-1765738"></a>

## boost::urls::detail::measure_context::out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/format_args.hpp, строка 318 · function

```
std::size_t boost::urls::detail::measure_context::out()
```

AST · строки 318–321

```
320 Возвращает out_
```

<a id="sym-1765739"></a>

## boost::urls::detail::measure_context::advance_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/format_args.hpp, строка 324 · function

```
void boost::urls::detail::measure_context::advance_to(std::size_t n)
```

Выполняет присваивание out_ из n. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 324–327

```
326 Записывает в out_ значение n
```

<a id="sym-1765740"></a>

## boost::urls::detail::get_uvalue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/impl/format_args.hpp, строка 24 · function

```
std::size_t boost::urls::detail::get_uvalue(A &&)
```

AST · строки 24–27

```
26 Возвращает 0
```

<a id="sym-1765741"></a>

## boost::urls::detail::get_uvalue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/impl/format_args.hpp, строка 38 · function

```
std::size_t boost::urls::detail::get_uvalue(A && a)
```

AST · строки 38–43

```
40 Если (a > 0)
41   Возвращает static_cast<std::size_t>(a)
42 Возвращает 0
```

<a id="sym-1765742"></a>

## boost::urls::detail::get_uvalue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/impl/format_args.hpp, строка 54 · function

```
std::size_t boost::urls::detail::get_uvalue(A && a)
```

AST · строки 54–57

```
56 Возвращает static_cast<std::size_t>(a)
```

<a id="sym-1765743"></a>

## boost::urls::detail::get_uvalue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/impl/format_args.hpp, строка 61 · prototype

```
BOOST_URL_DECL std::size_t boost::urls::detail::get_uvalue(core::string_view a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765744"></a>

## boost::urls::detail::get_uvalue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/impl/format_args.hpp, строка 65 · prototype

```
BOOST_URL_DECL std::size_t boost::urls::detail::get_uvalue(char a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765745"></a>

## boost::urls::detail::format_arg::format_arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/impl/format_args.hpp, строка 69 · function

```
boost::urls::detail::format_arg::format_arg(A && a)
```

AST · строки 69–75

```
70 Инициализирует — : arg_( &a ) , measure_( &measure_impl<A> ) , fmt_( &format_impl<A> ) , value_( get_uvalue(std::forward<A>(a) )) , ignore_( std::is_same<A, ignore_format>::value )
75 Пустое тело функции.
```

<a id="sym-1765746"></a>

## boost::urls::detail::format_arg::format_arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/impl/format_args.hpp, строка 79 · function

```
boost::urls::detail::format_arg::format_arg(named_arg<A> && a)
```

AST · строки 79–85

```
80 Инициализирует — : arg_( &a.value ) , measure_( &measure_impl<A> ) , fmt_( &format_impl<A> ) , name_( a.name ) , value_( get_uvalue(a.value))
85 Пустое тело функции.
```

<a id="sym-1765747"></a>

## boost::urls::detail::format_arg::format_arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/impl/format_args.hpp, строка 89 · function

```
boost::urls::detail::format_arg::format_arg(core::string_view name,A && a)
```

AST · строки 89–95

```
90 Инициализирует — : arg_( &a ) , measure_( &measure_impl<A> ) , fmt_( &format_impl<A> ) , name_( name ) , value_( get_uvalue(a) )
95 Пустое тело функции.
```

<a id="sym-1765748"></a>

## boost::urls::detail::format_arg::measure_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/impl/format_args.hpp, строка 103 · function

```
void boost::urls::detail::format_arg::measure_impl(format_parse_context & pctx,measure_context & mctx,grammar::lut_chars const & cs,void const * a)
```

AST · строки 103–116

```
109 Операция — using ref_t = typename std::remove_cv< typename std::remove_reference<A>::type>::type;
111 Объявляет — A const& ref = *static_cast<ref_t*>( const_cast<void*>( a ) );
113 Объявляет — formatter<ref_t> f;
114 Вызывает pctx.advance_to( f.parse(pctx) )
115 Вызывает mctx.advance_to( f.measure( ref, mctx, cs ) )
```

<a id="sym-1765749"></a>

## boost::urls::detail::format_arg::format_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/impl/format_args.hpp, строка 121 · function

```
void boost::urls::detail::format_arg::format_impl(format_parse_context & pctx,format_context & fctx,grammar::lut_chars const & cs,void const * a)
```

AST · строки 121–134

```
127 Операция — using ref_t = typename std::remove_cv< typename std::remove_reference<A>::type>::type;
129 Объявляет — A const& ref = *static_cast<ref_t*>( const_cast<void*>( a ) );
131 Объявляет — formatter<ref_t> f;
132 Вызывает pctx.advance_to( f.parse(pctx) )
133 Вызывает fctx.advance_to( f.format( ref, fctx, cs ) )
```

<a id="sym-1765750"></a>

## boost::urls::detail::formatter::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/impl/format_args.hpp, строка 143 · function

```
char const * boost::urls::detail::formatter::parse(format_parse_context & ctx) const
```

AST · строки 143–147

```
145 Возвращает parse_empty_spec( ctx.begin(), ctx.end())
```

<a id="sym-1765751"></a>

## boost::urls::detail::formatter::measure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/impl/format_args.hpp, строка 150 · function

```
std::size_t boost::urls::detail::formatter::measure(ignore_format,measure_context & ctx,grammar::lut_chars const &) const
```

Возвращает результат ctx.out без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–156

```
155 Возвращает ctx.out()
```

<a id="sym-1765752"></a>

## boost::urls::detail::formatter::format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/impl/format_args.hpp, строка 159 · function

```
char * boost::urls::detail::formatter::format(ignore_format,format_context & ctx,grammar::lut_chars const &) const
```

Возвращает результат ctx.out без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–165

```
164 Возвращает ctx.out()
```

<a id="sym-1765753"></a>

## boost::urls::detail::formatter::parse_empty_spec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/impl/format_args.hpp, строка 171 · function

```
char const * boost::urls::detail::formatter::parse_empty_spec(char const * it,char const * end)
```

AST · строки 171–186

```
176 Вызывает BOOST_ASSERT(it != end)
177 Вызывает ignore_unused(end)
180 Вызывает BOOST_ASSERT(*it == '}')
185 Возвращает it
```

<a id="sym-1765754"></a>

## boost::urls::detail::measure_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/impl/format_args.hpp, строка 191 · function

```
std::size_t boost::urls::detail::measure_one(char c,grammar::lut_chars const & unreserved)
```

AST · строки 191–198

```
196 Вызывает BOOST_ASSERT(! unreserved('%'))
197 Возвращает 1 + !unreserved(c) * 2
```

<a id="sym-1765755"></a>

## boost::urls::detail::encode_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/impl/format_args.hpp, строка 202 · function

```
void boost::urls::detail::encode_one(char * & out,char c,grammar::lut_chars const & unreserved)
```

AST · строки 202–217

```
208 Вызывает BOOST_ASSERT(! unreserved('%'))
209 Если (unreserved(c))
211   Записывает в *out++ значение c
212   Завершает вызов без значения
214 Записывает в *out++ значение '%'
215 Записывает в *out++ значение urls::detail::hexdigs[0][c>>4]
216 Записывает в *out++ значение urls::detail::hexdigs[0][c&0xf]
```

<a id="sym-1765756"></a>

## boost::urls::detail::get_width_from_args

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/impl/format_args.hpp, строка 222 · prototype

```
BOOST_URL_DECL void boost::urls::detail::get_width_from_args(std::size_t arg_idx,core::string_view arg_name,format_args args,std::size_t & w)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765757"></a>

## boost::urls::detail::formatter::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/impl/format_args.hpp, строка 242 · prototype

```
BOOST_URL_DECL char const * boost::urls::detail::formatter::parse(format_parse_context & ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765758"></a>

## boost::urls::detail::formatter::measure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/impl/format_args.hpp, строка 246 · prototype

```
BOOST_URL_DECL std::size_t boost::urls::detail::formatter::measure(core::string_view str,measure_context & ctx,grammar::lut_chars const & cs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1765759"></a>

## boost::urls::detail::formatter::format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/impl/format_args.hpp, строка 253 · prototype

```
BOOST_URL_DECL char * boost::urls::detail::formatter::format(core::string_view str,format_context & ctx,grammar::lut_chars const & cs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1765760"></a>

## boost::urls::detail::formatter::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/impl/format_args.hpp, строка 271 · function

```
char const * boost::urls::detail::formatter::parse(format_parse_context & ctx)
```

Возвращает результат impl_.parse с аргументами ctx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 271–274

```
273 Возвращает impl_.parse(ctx)
```

<a id="sym-1765761"></a>

## boost::urls::detail::formatter::measure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/impl/format_args.hpp, строка 277 · function

```
std::size_t boost::urls::detail::formatter::measure(core::string_view str,measure_context & ctx,grammar::lut_chars const & cs) const
```

Возвращает результат impl_.measure с аргументами str, ctx, cs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 277–283

```
282 Возвращает impl_.measure(str, ctx, cs)
```

<a id="sym-1765762"></a>

## boost::urls::detail::formatter::format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/impl/format_args.hpp, строка 286 · function

```
char * boost::urls::detail::formatter::format(core::string_view str,format_context & ctx,grammar::lut_chars const & cs) const
```

Возвращает результат impl_.format с аргументами str, ctx, cs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 286–289

```
288 Возвращает impl_.format(str, ctx, cs)
```

<a id="sym-1765763"></a>

## boost::urls::detail::formatter::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/impl/format_args.hpp, строка 299 · function

```
char const * boost::urls::detail::formatter::parse(format_parse_context & ctx)
```

Возвращает результат impl_.parse с аргументами ctx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 299–302

```
301 Возвращает impl_.parse(ctx)
```

<a id="sym-1765764"></a>

## boost::urls::detail::formatter::measure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/impl/format_args.hpp, строка 305 · function

```
std::size_t boost::urls::detail::formatter::measure(char c,measure_context & ctx,grammar::lut_chars const & cs) const
```

Возвращает результат impl_.measure с аргументами {&c, 1}, ctx, cs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 305–311

```
310 Возвращает impl_.measure({&c, 1}, ctx, cs)
```

<a id="sym-1765765"></a>

## boost::urls::detail::formatter::format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/impl/format_args.hpp, строка 314 · function

```
char * boost::urls::detail::formatter::format(char c,format_context & ctx,grammar::lut_chars const & cs) const
```

Возвращает результат impl_.format с аргументами {&c, 1}, ctx, cs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 314–320

```
319 Возвращает impl_.format({&c, 1}, ctx, cs)
```

<a id="sym-1765766"></a>

## boost::urls::detail::integer_formatter_impl::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/impl/format_args.hpp, строка 337 · prototype

```
BOOST_URL_DECL char const * boost::urls::detail::integer_formatter_impl::parse(format_parse_context & ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765767"></a>

## boost::urls::detail::integer_formatter_impl::measure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/impl/format_args.hpp, строка 341 · prototype

```
BOOST_URL_DECL std::size_t boost::urls::detail::integer_formatter_impl::measure(unsigned long long int v,measure_context & ctx,grammar::lut_chars const & cs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1765768"></a>

## boost::urls::detail::integer_formatter_impl::measure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/impl/format_args.hpp, строка 348 · prototype

```
BOOST_URL_DECL std::size_t boost::urls::detail::integer_formatter_impl::measure(long long int v,measure_context & ctx,grammar::lut_chars const & cs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1765769"></a>

## boost::urls::detail::integer_formatter_impl::format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/impl/format_args.hpp, строка 355 · prototype

```
BOOST_URL_DECL char * boost::urls::detail::integer_formatter_impl::format(unsigned long long int v,format_context & ctx,grammar::lut_chars const & cs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1765770"></a>

## boost::urls::detail::integer_formatter_impl::format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/impl/format_args.hpp, строка 362 · prototype

```
BOOST_URL_DECL char * boost::urls::detail::integer_formatter_impl::format(long long int v,format_context & ctx,grammar::lut_chars const & cs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1765771"></a>

## boost::urls::detail::formatter::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/impl/format_args.hpp, строка 391 · function

```
char const * boost::urls::detail::formatter::parse(format_parse_context & ctx)
```

Возвращает результат impl_.parse с аргументами ctx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 391–394

```
393 Возвращает impl_.parse(ctx)
```

<a id="sym-1765772"></a>

## boost::urls::detail::formatter::measure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/impl/format_args.hpp, строка 397 · function

```
std::size_t boost::urls::detail::formatter::measure(T v,measure_context & ctx,grammar::lut_chars const & cs) const
```

AST · строки 397–404

```
402 Возвращает impl_.measure( static_cast<base_value_type>(v), ctx, cs)
```

<a id="sym-1765773"></a>

## boost::urls::detail::formatter::format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/impl/format_args.hpp, строка 407 · function

```
char * boost::urls::detail::formatter::format(T v,format_context & ctx,grammar::lut_chars const & cs) const
```

AST · строки 407–411

```
409 Возвращает impl_.format( static_cast<base_value_type>(v), ctx, cs)
```

<a id="sym-1765774"></a>

## boost::urls::detail::get_optional_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/optional_string.hpp, строка 34 · function

```
std::enable_if<std::is_convertible<String,core::string_view>::value,optional_string>::type boost::urls::detail::get_optional_string(String const & s)
```

AST · строки 34–41

```
37 Объявляет — optional_string r;
38 Записывает в r.s значение s
39 Записывает в r.b значение true
40 Возвращает r
```

<a id="sym-1765775"></a>

## boost::urls::detail::get_optional_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/optional_string.hpp, строка 59 · function

```
std::enable_if<!std::is_convertible<OptionalString,core::string_view>::value,optional_string>::type boost::urls::detail::get_optional_string(OptionalString const & opt)
```

AST · строки 59–76

```
66 Операция — static_assert( is_dereferenceable<OptionalString>::value && std::is_constructible<bool, OptionalString>::value && !std::is_convertible<OptionalString, core::string_view>::value && std::is_convertible<typename std::decay<decltype(*std::declval<OptionalString>())>::type, core::string_view>::value, "OptionalString requirements not met");
72 Объявляет — optional_string r;
73 Записывает в r.s значение opt ? detail::to_sv(*opt) : core::string_view{}
74 Записывает в r.b значение static_cast<bool>(opt)
75 Возвращает r
```

<a id="sym-1765776"></a>

## boost::urls::detail::get_optional_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/optional_string.hpp, строка 80 · function

```
optional_string boost::urls::detail::get_optional_string(std::nullptr_t)
```

AST · строки 80–84

```
83 Возвращает {}
```

<a id="sym-1765777"></a>

## boost::urls::detail::get_optional_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/optional_string.hpp, строка 88 · function

```
optional_string boost::urls::detail::get_optional_string(no_value_t const &)
```

AST · строки 88–92

```
91 Возвращает {}
```

<a id="sym-1765778"></a>

## boost::urls::detail::params_iter_impl::params_iter_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/params_iter_impl.hpp, строка 33 · prototype

```
boost::urls::detail::params_iter_impl::params_iter_impl()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1765779"></a>

## boost::urls::detail::params_iter_impl::params_iter_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/params_iter_impl.hpp, строка 34 · prototype

```
boost::urls::detail::params_iter_impl::params_iter_impl(params_iter_impl const &)
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1765780"></a>

## boost::urls::detail::params_iter_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/params_iter_impl.hpp, строка 36 · prototype

```
params_iter_impl & boost::urls::detail::params_iter_impl::operator =(params_iter_impl const &)
```

Явное объявление · строки 36–36

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1765781"></a>

## boost::urls::detail::params_iter_impl::params_iter_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/params_iter_impl.hpp, строка 40 · prototype

```
boost::urls::detail::params_iter_impl::params_iter_impl(query_ref const &)
```

Комментарий исходника

```
begin
```

<a id="sym-1765782"></a>

## boost::urls::detail::params_iter_impl::params_iter_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/params_iter_impl.hpp, строка 44 · prototype

```
boost::urls::detail::params_iter_impl::params_iter_impl(query_ref const &,int)
```

Комментарий исходника

```
end
```

<a id="sym-1765783"></a>

## boost::urls::detail::params_iter_impl::params_iter_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/params_iter_impl.hpp, строка 49 · prototype

```
boost::urls::detail::params_iter_impl::params_iter_impl(query_ref const &,std::size_t,std::size_t)
```

Комментарий исходника

```
at index
```

<a id="sym-1765784"></a>

## boost::urls::detail::params_iter_impl::setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/params_iter_impl.hpp, строка 53 · prototype

```
void boost::urls::detail::params_iter_impl::setup()
```

Реализация для этой записи пока не установлена.

<a id="sym-1765785"></a>

## boost::urls::detail::params_iter_impl::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/params_iter_impl.hpp, строка 54 · prototype

```
void boost::urls::detail::params_iter_impl::increment()
```

Реализация для этой записи пока не установлена.

<a id="sym-1765786"></a>

## boost::urls::detail::params_iter_impl::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/params_iter_impl.hpp, строка 55 · prototype

```
void boost::urls::detail::params_iter_impl::decrement()
```

Реализация для этой записи пока не установлена.

<a id="sym-1765787"></a>

## boost::urls::detail::params_iter_impl::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/params_iter_impl.hpp, строка 57 · prototype

```
param_pct_view boost::urls::detail::params_iter_impl::dereference() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1765788"></a>

## boost::urls::detail::params_iter_impl::key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/params_iter_impl.hpp, строка 58 · prototype

```
pct_string_view boost::urls::detail::params_iter_impl::key() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1765789"></a>

## boost::urls::detail::params_iter_impl::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/params_iter_impl.hpp, строка 61 · function

```
auto boost::urls::detail::params_iter_impl::next() const
```

AST · строки 61–67

```
64 Объявляет — auto next = *this;
65 Вызывает next.increment()
66 Возвращает next
```

<a id="sym-1765790"></a>

## boost::urls::detail::params_iter_impl::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/params_iter_impl.hpp, строка 70 · function

```
bool boost::urls::detail::params_iter_impl::equal(params_iter_impl const & other) const
```

AST · строки 70–77

```
75 Вызывает BOOST_ASSERT(ref.alias_of(other.ref))
76 Возвращает index == other.index
```

<a id="sym-1765791"></a>

## boost::urls::detail::replacement_field_rule_t::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/replacement_field_rule.hpp, строка 29 · prototype

```
BOOST_URL_DECL system::result<value_type> boost::urls::detail::replacement_field_rule_t::parse(char const * & it,char const * end) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1765792"></a>

## boost::urls::detail::identifier_rule_t::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/replacement_field_rule.hpp, строка 45 · prototype

```
BOOST_URL_DECL system::result<value_type> boost::urls::detail::identifier_rule_t::parse(char const * & it,char const * end) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1765793"></a>

## boost::urls::detail::format_spec_rule_t::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/replacement_field_rule.hpp, строка 65 · prototype

```
system::result<value_type> boost::urls::detail::format_spec_rule_t::parse(char const * & it,char const * end) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1765794"></a>

## boost::urls::detail::segments_iter_impl::segments_iter_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/segments_iter_impl.hpp, строка 35 · prototype

```
boost::urls::detail::segments_iter_impl::segments_iter_impl()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1765795"></a>

## boost::urls::detail::segments_iter_impl::segments_iter_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/segments_iter_impl.hpp, строка 36 · prototype

```
boost::urls::detail::segments_iter_impl::segments_iter_impl(segments_iter_impl const &)
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1765796"></a>

## boost::urls::detail::segments_iter_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/segments_iter_impl.hpp, строка 38 · prototype

```
segments_iter_impl & boost::urls::detail::segments_iter_impl::operator =(segments_iter_impl const &)
```

Явное объявление · строки 38–38

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1765797"></a>

## boost::urls::detail::segments_iter_impl::segments_iter_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/segments_iter_impl.hpp, строка 42 · prototype

```
boost::urls::detail::segments_iter_impl::segments_iter_impl(detail::path_ref const &)
```

Комментарий исходника

```
begin
```

<a id="sym-1765798"></a>

## boost::urls::detail::segments_iter_impl::segments_iter_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/segments_iter_impl.hpp, строка 46 · prototype

```
boost::urls::detail::segments_iter_impl::segments_iter_impl(detail::path_ref const &,int)
```

Комментарий исходника

```
end
```

<a id="sym-1765799"></a>

## boost::urls::detail::segments_iter_impl::segments_iter_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/segments_iter_impl.hpp, строка 51 · prototype

```
boost::urls::detail::segments_iter_impl::segments_iter_impl(url_impl const & u_,std::size_t pos_,std::size_t i_)
```

Комментарий исходника

```
at index
```

<a id="sym-1765800"></a>

## boost::urls::detail::segments_iter_impl::update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/segments_iter_impl.hpp, строка 56 · prototype

```
void boost::urls::detail::segments_iter_impl::update()
```

Реализация для этой записи пока не установлена.

<a id="sym-1765801"></a>

## boost::urls::detail::segments_iter_impl::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/segments_iter_impl.hpp, строка 60 · prototype

```
BOOST_URL_DECL void boost::urls::detail::segments_iter_impl::increment()
```

Реализация для этой записи пока не установлена.

<a id="sym-1765802"></a>

## boost::urls::detail::segments_iter_impl::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/segments_iter_impl.hpp, строка 64 · prototype

```
BOOST_URL_DECL void boost::urls::detail::segments_iter_impl::decrement()
```

Реализация для этой записи пока не установлена.

<a id="sym-1765803"></a>

## boost::urls::detail::segments_iter_impl::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/segments_iter_impl.hpp, строка 67 · function

```
pct_string_view boost::urls::detail::segments_iter_impl::dereference() const
```

AST · строки 67–70

```
69 Возвращает s_
```

<a id="sym-1765804"></a>

## boost::urls::detail::segments_iter_impl::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/segments_iter_impl.hpp, строка 73 · function

```
bool boost::urls::detail::segments_iter_impl::equal(segments_iter_impl const & other) const
```

AST · строки 73–78

```
76 Вызывает BOOST_ASSERT(ref.alias_of(other.ref))
77 Возвращает index == other.index
```

<a id="sym-1765805"></a>

## boost::urls::detail::to_sv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/string_view.hpp, строка 26 · function

```
BOOST_CXX14_CONSTEXPR core::string_view boost::urls::detail::to_sv(T const & t)
```

Возвращает результат core::string_view с аргументами t. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает core::string_view(t)
```

<a id="sym-1765806"></a>

## boost::urls::detail::url_impl::url_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/url_impl.hpp, строка 57 · function

```
boost::urls::detail::url_impl::url_impl(from b)
```

AST · строки 57–61

```
59 Инициализирует — : from_(b)
60 Пустое тело функции.
```

<a id="sym-1765807"></a>

## boost::urls::detail::url_impl::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/url_impl.hpp, строка 64 · prototype

```
url_view boost::urls::detail::url_impl::construct() const
```

Комментарий исходника

```
in url_view.ipp
```

<a id="sym-1765808"></a>

## boost::urls::detail::url_impl::construct_authority

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/url_impl.hpp, строка 68 · prototype

```
authority_view boost::urls::detail::url_impl::construct_authority() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1765809"></a>

## boost::urls::detail::url_impl::len

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/url_impl.hpp, строка 70 · prototype

```
std::size_t boost::urls::detail::url_impl::len(int,int) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1765810"></a>

## boost::urls::detail::url_impl::len

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/url_impl.hpp, строка 71 · prototype

```
std::size_t boost::urls::detail::url_impl::len(int) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1765811"></a>

## boost::urls::detail::url_impl::offset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/url_impl.hpp, строка 72 · prototype

```
std::size_t boost::urls::detail::url_impl::offset(int) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1765812"></a>

## boost::urls::detail::url_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/url_impl.hpp, строка 73 · prototype

```
core::string_view boost::urls::detail::url_impl::get(int) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1765813"></a>

## boost::urls::detail::url_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/url_impl.hpp, строка 74 · prototype

```
core::string_view boost::urls::detail::url_impl::get(int,int) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1765814"></a>

## boost::urls::detail::url_impl::pct_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/url_impl.hpp, строка 75 · prototype

```
pct_string_view boost::urls::detail::url_impl::pct_get(int) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1765815"></a>

## boost::urls::detail::url_impl::pct_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/url_impl.hpp, строка 76 · prototype

```
pct_string_view boost::urls::detail::url_impl::pct_get(int,int) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1765816"></a>

## boost::urls::detail::url_impl::set_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/url_impl.hpp, строка 77 · prototype

```
void boost::urls::detail::url_impl::set_size(int,std::size_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765817"></a>

## boost::urls::detail::url_impl::split

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/url_impl.hpp, строка 78 · prototype

```
void boost::urls::detail::url_impl::split(int,std::size_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765818"></a>

## boost::urls::detail::url_impl::adjust_right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/url_impl.hpp, строка 79 · prototype

```
void boost::urls::detail::url_impl::adjust_right(int first,int last,std::size_t n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765819"></a>

## boost::urls::detail::url_impl::adjust_left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/url_impl.hpp, строка 80 · prototype

```
void boost::urls::detail::url_impl::adjust_left(int first,int last,std::size_t n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765820"></a>

## boost::urls::detail::url_impl::collapse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/url_impl.hpp, строка 81 · prototype

```
void boost::urls::detail::url_impl::collapse(int,int,std::size_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765821"></a>

## boost::urls::detail::url_impl::apply_scheme

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/url_impl.hpp, строка 83 · prototype

```
void boost::urls::detail::url_impl::apply_scheme(core::string_view)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765822"></a>

## boost::urls::detail::url_impl::apply_userinfo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/url_impl.hpp, строка 84 · prototype

```
void boost::urls::detail::url_impl::apply_userinfo(pct_string_view const &,pct_string_view const *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765823"></a>

## boost::urls::detail::url_impl::apply_host

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/url_impl.hpp, строка 86 · prototype

```
void boost::urls::detail::url_impl::apply_host(host_type,pct_string_view,unsigned char const *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765824"></a>

## boost::urls::detail::url_impl::apply_port

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/url_impl.hpp, строка 88 · prototype

```
void boost::urls::detail::url_impl::apply_port(core::string_view,unsigned short)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765825"></a>

## boost::urls::detail::url_impl::apply_authority

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/url_impl.hpp, строка 89 · prototype

```
void boost::urls::detail::url_impl::apply_authority(authority_view const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765826"></a>

## boost::urls::detail::url_impl::apply_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/url_impl.hpp, строка 90 · prototype

```
void boost::urls::detail::url_impl::apply_path(pct_string_view,std::size_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765827"></a>

## boost::urls::detail::url_impl::apply_query

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/url_impl.hpp, строка 91 · prototype

```
void boost::urls::detail::url_impl::apply_query(pct_string_view,std::size_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765828"></a>

## boost::urls::detail::url_impl::apply_frag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/url_impl.hpp, строка 92 · prototype

```
void boost::urls::detail::url_impl::apply_frag(pct_string_view)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765829"></a>

## boost::urls::detail::path_ref::path_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/url_impl.hpp, строка 109 · prototype

```
boost::urls::detail::path_ref::path_ref()
```

Явное объявление · строки 109–109

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1765830"></a>

## boost::urls::detail::path_ref::path_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/url_impl.hpp, строка 110 · prototype

```
boost::urls::detail::path_ref::path_ref(url_impl const & impl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765831"></a>

## boost::urls::detail::path_ref::path_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/url_impl.hpp, строка 111 · prototype

```
boost::urls::detail::path_ref::path_ref(core::string_view,std::size_t,std::size_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765832"></a>

## boost::urls::detail::path_ref::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/url_impl.hpp, строка 113 · prototype

```
pct_string_view boost::urls::detail::path_ref::buffer() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1765833"></a>

## boost::urls::detail::path_ref::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/url_impl.hpp, строка 114 · prototype

```
std::size_t boost::urls::detail::path_ref::size() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1765834"></a>

## boost::urls::detail::path_ref::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/url_impl.hpp, строка 115 · prototype

```
char const * boost::urls::detail::path_ref::data() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1765835"></a>

## boost::urls::detail::path_ref::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/url_impl.hpp, строка 116 · prototype

```
char const * boost::urls::detail::path_ref::end() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1765836"></a>

## boost::urls::detail::path_ref::nseg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/url_impl.hpp, строка 117 · prototype

```
std::size_t boost::urls::detail::path_ref::nseg() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1765837"></a>

## boost::urls::detail::path_ref::alias_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/url_impl.hpp, строка 120 · function

```
bool boost::urls::detail::path_ref::alias_of(url_impl const & impl) const
```

AST · строки 120–124

```
123 Возвращает impl_ == &impl
```

<a id="sym-1765838"></a>

## boost::urls::detail::path_ref::alias_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/url_impl.hpp, строка 127 · function

```
bool boost::urls::detail::path_ref::alias_of(path_ref const & ref) const
```

AST · строки 127–137

```
130 Если (impl_)
131   Возвращает impl_ == ref.impl_
132 Вызывает BOOST_ASSERT(data_ != ref.data_ || ( size_ == ref.size_ && nseg_ == ref.nseg_ && dn_ == ref.dn_))
136 Возвращает data_ == ref.data_
```

<a id="sym-1765839"></a>

## boost::urls::detail::query_ref::query_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/url_impl.hpp, строка 155 · prototype

```
boost::urls::detail::query_ref::query_ref(core::string_view s,std::size_t dn,std::size_t nparam)
```

Вхождение вызова · строки 155–159

```
155 В теле другой функции вызывается query_ref( core::string_view s, // buffer, no '?' std::size_t dn, // decoded size std::size_t nparam ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1765840"></a>

## boost::urls::detail::query_ref::query_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/url_impl.hpp, строка 160 · prototype

```
boost::urls::detail::query_ref::query_ref()
```

Явное объявление · строки 160–160

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1765841"></a>

## boost::urls::detail::query_ref::query_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/url_impl.hpp, строка 161 · prototype

```
boost::urls::detail::query_ref::query_ref(url_impl const & impl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765842"></a>

## boost::urls::detail::query_ref::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/url_impl.hpp, строка 162 · prototype

```
pct_string_view boost::urls::detail::query_ref::buffer() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1765843"></a>

## boost::urls::detail::query_ref::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/url_impl.hpp, строка 163 · prototype

```
std::size_t boost::urls::detail::query_ref::size() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1765844"></a>

## boost::urls::detail::query_ref::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/url_impl.hpp, строка 164 · prototype

```
char const * boost::urls::detail::query_ref::begin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1765845"></a>

## boost::urls::detail::query_ref::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/url_impl.hpp, строка 165 · prototype

```
char const * boost::urls::detail::query_ref::end() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1765846"></a>

## boost::urls::detail::query_ref::nparam

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/url_impl.hpp, строка 166 · prototype

```
std::size_t boost::urls::detail::query_ref::nparam() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1765847"></a>

## boost::urls::detail::query_ref::alias_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/url_impl.hpp, строка 169 · function

```
bool boost::urls::detail::query_ref::alias_of(url_impl const & impl) const
```

AST · строки 169–173

```
172 Возвращает impl_ == &impl
```

<a id="sym-1765848"></a>

## boost::urls::detail::query_ref::alias_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/url_impl.hpp, строка 176 · function

```
bool boost::urls::detail::query_ref::alias_of(query_ref const & ref) const
```

AST · строки 176–186

```
179 Если (impl_)
180   Возвращает impl_ == ref.impl_
181 Вызывает BOOST_ASSERT(data_ != ref.data_ || ( size_ == ref.size_ && nparam_ == ref.nparam_ && dn_ == ref.dn_))
185 Возвращает data_ == ref.data_
```

<a id="sym-1765849"></a>

## boost::urls::detail::vformat_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/vformat.hpp, строка 23 · prototype

```
BOOST_URL_DECL void boost::urls::detail::vformat_to(url_base & u,core::string_view fmt,format_args args)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 35](symbols-1766.md#sym-1765850)

<a id="sym-1765850"></a>

## boost::urls::detail::vformat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/detail/vformat.hpp, строка 30 · function

```
url boost::urls::detail::vformat(core::string_view fmt,format_args args)
```

AST · строки 30–37

```
34 Объявляет — url u;
35 Вызывает vformat_to(u, fmt, args)
36 Возвращает u
```

<a id="sym-1765851"></a>

## boost::urls::encoded_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/encode.hpp, строка 65 · prototype

```
std::size_t boost::urls::encoded_size(core::string_view s,CS const & unreserved,encoding_opts opt={})
```

[Разбор связанной реализации](symbols-1767.md#sym-1766234)

<a id="sym-1765852"></a>

## boost::urls::encode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/encode.hpp, строка 121 · prototype

```
std::size_t boost::urls::encode(char * dest,std::size_t size,core::string_view s,CS const & unreserved,encoding_opts opt={})
```

[Разбор связанной реализации](symbols-1767.md#sym-1766235)

<a id="sym-1765853"></a>

## boost::urls::encode_unsafe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/encode.hpp, строка 132 · prototype

```
std::size_t boost::urls::encode_unsafe(char * dest,std::size_t size,core::string_view s,CS const & unreserved,encoding_opts opt)
```

[Разбор связанной реализации](symbols-1767.md#sym-1766237)

<a id="sym-1765854"></a>

## boost::urls::encode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/encode.hpp, строка 187 · prototype

```
BOOST_URL_STRTOK_RETURN boost::urls::encode(core::string_view s,CS const & unreserved,encoding_opts opt={},StringToken && token={})
```

[Разбор связанной реализации](symbols-1767.md#sym-1766239)

<a id="sym-1765855"></a>

## boost::urls::encoding_opts::encoding_opts

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/encoding_opts.hpp, строка 78 · function

```
BOOST_CXX14_CONSTEXPR boost::urls::encoding_opts::encoding_opts(bool const space_as_plus=false,bool const lower_case=false,bool const disallow_null=false)
```

AST · строки 78–84

```
82 Инициализирует — : space_as_plus(space_as_plus) , lower_case(lower_case) , disallow_null(disallow_null)
84 Пустое тело функции.
```

<a id="sym-1765856"></a>

## boost::urls::error_types::generic_category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/error_types.hpp, строка 132 · prototype

```
error_category const & boost::urls::error_types::generic_category()
```

Реализация для этой записи пока не установлена.

<a id="sym-1765857"></a>

## boost::urls::error_types::system_category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/error_types.hpp, строка 175 · prototype

```
error_category const & boost::urls::error_types::system_category()
```

Реализация для этой записи пока не установлена.

<a id="sym-1765858"></a>

## boost::urls::format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/format.hpp, строка 144 · function

```
url boost::urls::format(core::string_view fmt,Args &&...args)
```

AST · строки 144–151

```
148 Возвращает detail::vformat( fmt, detail::make_format_args( std::forward<Args>(args)...))
```

<a id="sym-1765859"></a>

## boost::urls::format_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/format.hpp, строка 227 · function

```
void boost::urls::format_to(url_base & u,core::string_view fmt,Args &&...args)
```

AST · строки 227–235

```
232 Вызывает detail::vformat_to( u, fmt, detail::make_format_args( std::forward<Args>(args)...))
```

<a id="sym-1765860"></a>

## boost::urls::format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/format.hpp, строка 316 · function

```
url boost::urls::format(core::string_view fmt,std::initializer_list<format_arg> args)
```

AST · строки 316–323

```
320 Возвращает detail::vformat( fmt, detail::format_args( args.begin(), args.end()))
```

<a id="sym-1765861"></a>

## boost::urls::format_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/format.hpp, строка 408 · function

```
void boost::urls::format_to(url_base & u,core::string_view fmt,std::initializer_list<format_arg> args)
```

AST · строки 408–416

```
413 Вызывает detail::vformat_to( u, fmt, detail::format_args( args.begin(), args.end()))
```

<a id="sym-1765862"></a>

## boost::urls::arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/format.hpp, строка 449 · function

```
named_arg<T> boost::urls::arg(core::string_view name,T const & arg)
```

AST · строки 449–452

```
451 Возвращает {name, arg}
```

<a id="sym-1765863"></a>

## boost::urls::grammar::find_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/charset.hpp, строка 146 · function

```
char const * boost::urls::grammar::find_if(char const * const first,char const * const last,CS const & cs)
```

AST · строки 146–161

```
155 Операция — static_assert( is_charset<CS>::value, "CharSet requirements not met");
159 Возвращает detail::find_if(first, last, cs, detail::has_find_if<CS>{})
```

<a id="sym-1765864"></a>

## boost::urls::grammar::find_if_not

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/charset.hpp, строка 184 · function

```
char const * boost::urls::grammar::find_if_not(char const * const first,char const * const last,CS const & cs)
```

AST · строки 184–199

```
193 Операция — static_assert( is_charset<CS>::value, "CharSet requirements not met");
197 Возвращает detail::find_if_not(first, last, cs, detail::has_find_if_not<CS>{})
```

<a id="sym-1765865"></a>

## boost::urls::grammar::implementation_defined::charset_ref::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/charset.hpp, строка 211 · function

```
bool boost::urls::grammar::implementation_defined::charset_ref::operator ()(char ch) const
```

Возвращает результат cs_ с аргументами ch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–214

```
213 Возвращает cs_(ch)
```

<a id="sym-1765866"></a>

## boost::urls::grammar::implementation_defined::charset_ref::find_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/charset.hpp, строка 217 · function

```
char const * boost::urls::grammar::implementation_defined::charset_ref::find_if(char const * first,char const * last) const
```

Возвращает результат grammar::find_if с аргументами  first, last, cs_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–223

```
221 Возвращает grammar::find_if( first, last, cs_)
```

<a id="sym-1765867"></a>

## boost::urls::grammar::implementation_defined::charset_ref::find_if_not

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/charset.hpp, строка 226 · function

```
char const * boost::urls::grammar::implementation_defined::charset_ref::find_if_not(char const * first,char const * last) const
```

Возвращает результат grammar::find_if_not с аргументами  first, last, cs_ . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–232

```
230 Возвращает grammar::find_if_not( first, last, cs_ )
```

<a id="sym-1765868"></a>

## boost::urls::grammar::ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/charset.hpp, строка 262 · function

```
boost::urls::grammar::ref(CS const & cs)
```

AST · строки 262–265

```
264 Возвращает implementation_defined::charset_ref<CS>{cs}
```

<a id="sym-1765869"></a>

## boost::urls::grammar::to_lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/ci_string.hpp, строка 55 · function

```
char boost::urls::grammar::to_lower(char c)
```

Возвращает результат detail::to_lower с аргументами c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает detail::to_lower(c)
```

<a id="sym-1765870"></a>

## boost::urls::grammar::to_upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/ci_string.hpp, строка 85 · function

```
char boost::urls::grammar::to_upper(char c)
```

Возвращает результат detail::to_upper с аргументами c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает detail::to_upper(c)
```

<a id="sym-1765871"></a>

## boost::urls::grammar::ci_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/ci_string.hpp, строка 121 · prototype

```
BOOST_URL_DECL int boost::urls::grammar::ci_compare(core::string_view s0,core::string_view s1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765872"></a>

## boost::urls::grammar::ci_digest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/ci_string.hpp, строка 141 · prototype

```
BOOST_URL_DECL std::size_t boost::urls::grammar::ci_digest(core::string_view s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765873"></a>

## boost::urls::grammar::ci_is_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/ci_string.hpp, строка 168 · function

```
boost::urls::grammar::ci_is_equal(String0 const & s0,String1 const & s1)
```

AST · строки 168–184

```
180 Если ( detail::type_id<String0>() > detail::type_id<String1>())
182   Возвращает detail::ci_is_equal(s1, s0)
183 Возвращает detail::ci_is_equal(s0, s1)
```

<a id="sym-1765874"></a>

## boost::urls::grammar::ci_is_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/ci_string.hpp, строка 206 · function

```
bool boost::urls::grammar::ci_is_equal(core::string_view s0,core::string_view s1)
```

AST · строки 206–215

```
212 Если (s0.size() != s1.size())
213   Возвращает false
214 Возвращает detail::ci_is_equal(s0, s1)
```

<a id="sym-1765875"></a>

## boost::urls::grammar::ci_is_less

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/ci_string.hpp, строка 241 · function

```
bool boost::urls::grammar::ci_is_less(core::string_view s0,core::string_view s1)
```

AST · строки 241–248

```
245 Если (s0.size() != s1.size())
246   Возвращает s0.size() < s1.size()
247 Возвращает detail::ci_is_less(s0, s1)
```

<a id="sym-1765876"></a>

## boost::urls::grammar::implementation_defined::ci_hash::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/ci_string.hpp, строка 258 · function

```
std::size_t boost::urls::grammar::implementation_defined::ci_hash::operator ()(core::string_view s) const
```

Возвращает результат ci_digest с аргументами s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–262

```
261 Возвращает ci_digest(s)
```

<a id="sym-1765877"></a>

## boost::urls::grammar::implementation_defined::ci_equal::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/ci_string.hpp, строка 297 · function

```
bool boost::urls::grammar::implementation_defined::ci_equal::operator ()(String0 s0,String1 s1) const
```

Возвращает результат ci_is_equal с аргументами s0, s1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 297–302

```
301 Возвращает ci_is_equal(s0, s1)
```

<a id="sym-1765878"></a>

## boost::urls::grammar::implementation_defined::ci_less::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/ci_string.hpp, строка 334 · function

```
std::size_t boost::urls::grammar::implementation_defined::ci_less::operator ()(core::string_view s0,core::string_view s1) const
```

Возвращает результат ci_is_less с аргументами s0, s1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 334–339

```
338 Возвращает ci_is_less(s0, s1)
```

<a id="sym-1765879"></a>

## boost::urls::grammar::implementation_defined::ch_delim_rule::ch_delim_rule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/delim_rule.hpp, строка 30 · function

```
boost::urls::grammar::implementation_defined::ch_delim_rule::ch_delim_rule(char ch)
```

AST · строки 30–33

```
31 Инициализирует — : ch_(ch)
32 Пустое тело функции.
```

<a id="sym-1765880"></a>

## boost::urls::grammar::implementation_defined::ch_delim_rule::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/delim_rule.hpp, строка 37 · prototype

```
BOOST_URL_DECL system::result<value_type> boost::urls::grammar::implementation_defined::ch_delim_rule::parse(char const * & it,char const * end) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1765881"></a>

## boost::urls::grammar::delim_rule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/delim_rule.hpp, строка 81 · function

```
implementation_defined::ch_delim_rule boost::urls::grammar::delim_rule(char ch)
```

AST · строки 81–84

```
83 Возвращает {ch}
```

<a id="sym-1765882"></a>

## boost::urls::grammar::implementation_defined::cs_delim_rule::cs_delim_rule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/delim_rule.hpp, строка 95 · function

```
boost::urls::grammar::implementation_defined::cs_delim_rule::cs_delim_rule(CharSet const & cs)
```

AST · строки 95–99

```
97 Инициализирует — : cs_(cs)
98 Пустое тело функции.
```

<a id="sym-1765883"></a>

## boost::urls::grammar::implementation_defined::cs_delim_rule::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/delim_rule.hpp, строка 102 · function

```
system::result<value_type> boost::urls::grammar::implementation_defined::cs_delim_rule::parse(char const * & it,char const * end) const
```

AST · строки 102–120

```
106 Если (it == end)
109   Вызывает BOOST_URL_RETURN_EC( error::need_more)
112 Если (! cs_(*it))
115   Вызывает BOOST_URL_RETURN_EC( error::mismatch)
118 Возвращает core::string_view{ it++, 1 }
```

<a id="sym-1765884"></a>

## boost::urls::grammar::delim_rule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/delim_rule.hpp, строка 163 · function

```
std::enable_if<!std::is_convertible<CS,char>::value,implementation_defined::cs_delim_rule<CS>>::type boost::urls::grammar::delim_rule(CS const & cs)
```

AST · строки 163–175

```
170 Операция — static_assert( is_charset<CS>::value, "CharSet requirements not met");
174 Возвращает implementation_defined::cs_delim_rule<CS>(cs)
```

<a id="sym-1765885"></a>

## boost::urls::grammar::detail::find_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/detail/charset.hpp, строка 64 · function

```
char const * boost::urls::grammar::detail::find_if(char const * first,char const * const last,Pred const & pred,std::false_type)
```

AST · строки 64–77

```
70 Цикл с условием — while(first != last)
72   Если (pred(*first))
73     Выходит из ближайшего цикла или switch — break;
74   Операция — ++first
76 Возвращает first
```

<a id="sym-1765886"></a>

## boost::urls::grammar::detail::find_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/detail/charset.hpp, строка 81 · function

```
char const * boost::urls::grammar::detail::find_if(char const * first,char const * const last,Pred const & pred,std::true_type)
```

Возвращает результат pred.find_if с аргументами  first, last. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–89

```
87 Возвращает pred.find_if( first, last)
```

<a id="sym-1765887"></a>

## boost::urls::grammar::detail::find_if_not

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/detail/charset.hpp, строка 93 · function

```
char const * boost::urls::grammar::detail::find_if_not(char const * first,char const * const last,Pred const & pred,std::false_type)
```

AST · строки 93–106

```
99 Цикл с условием — while(first != last)
101   Если (! pred(*first))
102     Выходит из ближайшего цикла или switch — break;
103   Операция — ++first
105 Возвращает first
```

<a id="sym-1765888"></a>

## boost::urls::grammar::detail::find_if_not

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/detail/charset.hpp, строка 110 · function

```
char const * boost::urls::grammar::detail::find_if_not(char const * first,char const * const last,Pred const & pred,std::true_type)
```

Возвращает результат pred.find_if_not с аргументами  first, last. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–118

```
116 Возвращает pred.find_if_not( first, last)
```

<a id="sym-1765889"></a>

## boost::urls::grammar::detail::find_if_pred

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/detail/charset.hpp, строка 125 · function

```
char const * boost::urls::grammar::detail::find_if_pred(Pred const & pred,char const * first,char const * last)
```

AST · строки 125–148

```
130 Цикл с условием — while( last - first >= 16 )
132   Объявляет — unsigned char r[ 16 ] = {};
133   Цикл — for( int i = 0; i < 16; ++i )
134     Записывает в r[ i ] значение pred( first[ i ] )? 0xFF: 0x00
135   Объявляет — __m128i r2 = _mm_loadu_si128( (__m128i const*)r );
136   Объявляет — unsigned r3 = _mm_movemask_epi8( r2 );
137   Если ( r3 )
138     Возвращает first + boost::core::countr_zero( r3 )
139   Обновляет first операцией += с 16
141 Цикл с условием — while( first != last && ! pred(*first))
145   Операция — ++first
147 Возвращает first
```

<a id="sym-1765890"></a>

## boost::urls::grammar::detail::find_if_not_pred

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/detail/charset.hpp, строка 153 · function

```
char const * boost::urls::grammar::detail::find_if_not_pred(Pred const & pred,char const * first,char const * last)
```

AST · строки 153–176

```
158 Цикл с условием — while( last - first >= 16 )
160   Объявляет — unsigned char r[ 16 ] = {};
161   Цикл — for( int i = 0; i < 16; ++i )
162     Записывает в r[ i ] значение pred( first[ i ] )? 0x00: 0xFF
163   Объявляет — __m128i r2 = _mm_loadu_si128( (__m128i const*)r );
164   Объявляет — unsigned r3 = _mm_movemask_epi8( r2 );
165   Если ( r3 )
166     Возвращает first + boost::core::countr_zero( r3 )
167   Обновляет first операцией += с 16
169 Цикл с условием — while( first != last && pred(*first))
173   Операция — ++first
175 Возвращает first
```

<a id="sym-1765891"></a>

## boost::urls::grammar::detail::type_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/detail/ci_string.hpp, строка 75 · function

```
std::uintptr_t boost::urls::grammar::detail::type_id()
```

Возвращает результат std::uintptr_t с аргументами  &type_id_impl<T>::cid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–79

```
77 Возвращает std::uintptr_t( &type_id_impl<T>::cid)
```

<a id="sym-1765892"></a>

## boost::urls::grammar::detail::to_lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/detail/ci_string.hpp, строка 85 · function

```
char boost::urls::grammar::detail::to_lower(char c)
```

AST · строки 85–92

```
87 Возвращает (c >= 'A' && c <= 'Z') ? c + 'a' - 'A' : c
```

<a id="sym-1765893"></a>

## boost::urls::grammar::detail::to_upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/detail/ci_string.hpp, строка 96 · function

```
char boost::urls::grammar::detail::to_upper(char c)
```

AST · строки 96–103

```
98 Возвращает (c >= 'a' && c <= 'z') ? c - ('a' - 'A') : c
```

<a id="sym-1765894"></a>

## boost::urls::grammar::detail::ci_is_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/detail/ci_string.hpp, строка 109 · function

```
boost::urls::grammar::detail::ci_is_equal(S0 const & s0,S1 const & s1)
```

AST · строки 109–158

```
124 Операция — static_assert( is_char_range<S0>::value, "Type requirements not met");
127 Операция — static_assert( is_char_range<S1>::value, "Type requirements not met");
138 Вызывает BOOST_ASSERT( detail::type_id<S0>() <= detail::type_id<S1>())
142 Объявляет — auto it0 = s0.begin();
143 Объявляет — auto it1 = s1.begin();
144 Объявляет — auto const end0 = s0.end();
145 Объявляет — auto const end1 = s1.end();
146 Цикл — for(;;)
148   Если (it0 == end0)
149     Возвращает it1 == end1
150   Если (it1 == end1)
151     Возвращает false
152   Если ( to_lower(*it0) != to_lower(*it1))
154     Возвращает false
155   Операция — ++it0
156   Операция — ++it1
```

<a id="sym-1765895"></a>

## boost::urls::grammar::detail::ci_is_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/detail/ci_string.hpp, строка 164 · prototype

```
BOOST_URL_DECL bool boost::urls::grammar::detail::ci_is_equal(core::string_view s0,core::string_view s1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765896"></a>

## boost::urls::grammar::detail::ci_is_less

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/detail/ci_string.hpp, строка 170 · prototype

```
BOOST_URL_DECL bool boost::urls::grammar::detail::ci_is_less(core::string_view s0,core::string_view s1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1765897"></a>

## boost::urls::grammar::implementation_defined::aligned_storage_impl::addr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/detail/recycled.hpp, строка 25 · function

```
void * boost::urls::grammar::implementation_defined::aligned_storage_impl::addr()
```

AST · строки 25–28

```
27 Возвращает buf_
```

<a id="sym-1765898"></a>

## boost::urls::grammar::implementation_defined::aligned_storage_impl::addr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/detail/recycled.hpp, строка 30 · function

```
void const * boost::urls::grammar::implementation_defined::aligned_storage_impl::addr() const
```

AST · строки 30–33

```
32 Возвращает buf_
```

<a id="sym-1765899"></a>

## boost::urls::grammar::implementation_defined::nearest_pow2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/detail/recycled.hpp, строка 42 · function

```
std::size_t boost::urls::grammar::implementation_defined::nearest_pow2(std::size_t x,std::size_t f=0)
```

AST · строки 42–52

```
46 Возвращает (f <= (std::size_t(-1)/2)) ? ( x <= f ? f : nearest_pow2(x, 2 * f)) : x
```

<a id="sym-1765900"></a>

## boost::urls::grammar::implementation_defined::recycled_add_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/detail/recycled.hpp, строка 58 · prototype

```
BOOST_URL_DECL void boost::urls::grammar::implementation_defined::recycled_add_impl(std::size_t)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 73](symbols-1766.md#sym-1765902)

<a id="sym-1765901"></a>

## boost::urls::grammar::implementation_defined::recycled_remove_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/detail/recycled.hpp, строка 63 · prototype

```
BOOST_URL_DECL void boost::urls::grammar::implementation_defined::recycled_remove_impl(std::size_t)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 81](symbols-1766.md#sym-1765903)

<a id="sym-1765902"></a>

## boost::urls::grammar::implementation_defined::recycled_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/detail/recycled.hpp, строка 70 · function

```
void boost::urls::grammar::implementation_defined::recycled_add(std::size_t n)
```

Передаёт управление recycled_add_impl с аргументами n. Сам вызов записан как отдельная инструкция.

AST · строки 70–74

```
73 Вызывает recycled_add_impl(n)
```

<a id="sym-1765903"></a>

## boost::urls::grammar::implementation_defined::recycled_remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/detail/recycled.hpp, строка 78 · function

```
void boost::urls::grammar::implementation_defined::recycled_remove(std::size_t n)
```

Передаёт управление recycled_remove_impl с аргументами n. Сам вызов записан как отдельная инструкция.

AST · строки 78–82

```
81 Вызывает recycled_remove_impl(n)
```

<a id="sym-1765904"></a>

## boost::urls::grammar::implementation_defined::recycled_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/detail/recycled.hpp, строка 86 · function

```
void boost::urls::grammar::implementation_defined::recycled_add(std::size_t)
```

AST · строки 86–89

```
88 Пустое тело функции.
```

<a id="sym-1765905"></a>

## boost::urls::grammar::implementation_defined::recycled_remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/detail/recycled.hpp, строка 90 · function

```
void boost::urls::grammar::implementation_defined::recycled_remove(std::size_t)
```

AST · строки 90–93

```
92 Пустое тело функции.
```

<a id="sym-1765906"></a>

## boost::urls::grammar::detail::tuple_element_impl::tuple_element_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/detail/tuple.hpp, строка 46 · function

```
boost::urls::grammar::detail::tuple_element_impl::tuple_element_impl(T const & t)
```

AST · строки 46–50

```
47 Инициализирует — : empty_value<T>( empty_init, t)
49 Пустое тело функции.
```

<a id="sym-1765907"></a>

## boost::urls::grammar::detail::tuple_element_impl::tuple_element_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/detail/tuple.hpp, строка 53 · function

```
boost::urls::grammar::detail::tuple_element_impl::tuple_element_impl(T && t)
```

AST · строки 53–58

```
54 Инициализирует — : empty_value<T>( empty_init, std::move(t))
57 Пустое тело функции.
```

<a id="sym-1765908"></a>

## boost::urls::grammar::detail::tuple_element_impl::tuple_element_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/detail/tuple.hpp, строка 100 · function

```
boost::urls::grammar::detail::tuple_element_impl::tuple_element_impl(T & t_)
```

AST · строки 100–103

```
101 Инициализирует — : t(t_)
102 Пустое тело функции.
```

<a id="sym-1765909"></a>

## boost::urls::grammar::detail::tuple_element_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/detail/tuple.hpp, строка 106 · function

```
T & boost::urls::grammar::detail::tuple_element_impl::get() const
```

AST · строки 106–109

```
108 Возвращает t
```

<a id="sym-1765910"></a>

## boost::urls::grammar::detail::tuple_impl::tuple_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/detail/tuple.hpp, строка 123 · function

```
boost::urls::grammar::detail::tuple_impl::tuple_impl(Us &&...us)
```

AST · строки 123–127

```
124 Инициализирует — : tuple_element_impl<Is, Ts>( std::forward<Us>(us))...
126 Пустое тело функции.
```

<a id="sym-1765911"></a>

## boost::urls::grammar::detail::tuple::tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/detail/tuple.hpp, строка 146 · function

```
boost::urls::grammar::detail::tuple::tuple(Us &&...us)
```

AST файла · строки 146–150

```
147 Инициализирует — : tuple_impl<mp11::index_sequence_for< Ts...>, Ts...>{std::forward<Us>(us)...}
149 Пустое тело функции.
```

<a id="sym-1765912"></a>

## boost::urls::grammar::detail::tuple::tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/detail/tuple.hpp, строка 159 · function

```
boost::urls::grammar::detail::tuple::tuple(Us &&...us)
```

AST файла · строки 159–163

```
160 Инициализирует — : tuple_impl<mp11::index_sequence_for< Ts...>, Ts...>{std::forward<Us>(us)...}
162 Пустое тело функции.
```

<a id="sym-1765913"></a>

## boost::urls::grammar::detail::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/detail/tuple.hpp, строка 171 · function

```
T & boost::urls::grammar::detail::get(tuple_element_impl<I,T> & te)
```

Возвращает результат te.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–174

```
173 Возвращает te.get()
```

<a id="sym-1765914"></a>

## boost::urls::grammar::detail::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/detail/tuple.hpp, строка 179 · function

```
T const & boost::urls::grammar::detail::get(tuple_element_impl<I,T> const & te)
```

Возвращает результат te.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–182

```
181 Возвращает te.get()
```

<a id="sym-1765915"></a>

## boost::urls::grammar::detail::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/detail/tuple.hpp, строка 187 · function

```
T && boost::urls::grammar::detail::get(tuple_element_impl<I,T> && te)
```

AST · строки 187–190

```
189 Возвращает std::move(te.get())
```

<a id="sym-1765916"></a>

## boost::urls::grammar::detail::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/detail/tuple.hpp, строка 195 · function

```
T & boost::urls::grammar::detail::get(tuple_element_impl<I,T &> && te)
```

Возвращает результат te.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–198

```
197 Возвращает te.get()
```

<a id="sym-1765917"></a>

## boost::urls::grammar::hexdig_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/hexdig_chars.hpp, строка 168 · function

```
signed char boost::urls::grammar::hexdig_value(char ch)
```

AST · строки 168–195

```
173 Объявляет — signed char res;
174 Выбор ветви — switch(ch)
176   Ветка default
176     Записывает в res значение -1
176     Выходит из ближайшего цикла или switch — break;
177   Ветка '0'
177     Записывает в res значение 0
177     Выходит из ближайшего цикла или switch — break;
178   Ветка '1'
178     Записывает в res значение 1
178     Выходит из ближайшего цикла или switch — break;
179   Ветка '2'
179     Записывает в res значение 2
179     Выходит из ближайшего цикла или switch — break;
180   Ветка '3'
180     Записывает в res значение 3
180     Выходит из ближайшего цикла или switch — break;
181   Ветка '4'
181     Записывает в res значение 4
181     Выходит из ближайшего цикла или switch — break;
182   Ветка '5'
182     Записывает в res значение 5
182     Выходит из ближайшего цикла или switch — break;
183   Ветка '6'
183     Записывает в res значение 6
183     Выходит из ближайшего цикла или switch — break;
184   Ветка '7'
184     Записывает в res значение 7
184     Выходит из ближайшего цикла или switch — break;
185   Ветка '8'
185     Записывает в res значение 8
185     Выходит из ближайшего цикла или switch — break;
186   Ветка '9'
186     Записывает в res значение 9
186     Выходит из ближайшего цикла или switch — break;
187   Ветка 'a'
187   Ветка 'A'
187     Записывает в res значение 10
187     Выходит из ближайшего цикла или switch — break;
188   Ветка 'b'
188   Ветка 'B'
188     Записывает в res значение 11
188     Выходит из ближайшего цикла или switch — break;
189   Ветка 'c'
189   Ветка 'C'
189     Записывает в res значение 12
189     Выходит из ближайшего цикла или switch — break;
190   Ветка 'd'
190   Ветка 'D'
190     Записывает в res значение 13
190     Выходит из ближайшего цикла или switch — break;
191   Ветка 'e'
191   Ветка 'E'
191     Записывает в res значение 14
191     Выходит из ближайшего цикла или switch — break;
192   Ветка 'f'
192   Ветка 'F'
192     Записывает в res значение 15
192     Выходит из ближайшего цикла или switch — break;
194 Возвращает res
```

<a id="sym-1765918"></a>

## boost::urls::grammar::detail::error_cat_type::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/error.hpp, строка 43 · prototype

```
BOOST_URL_DECL const char * boost::urls::grammar::detail::error_cat_type::name() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1765919"></a>

## boost::urls::grammar::detail::error_cat_type::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/error.hpp, строка 47 · prototype

```
BOOST_URL_DECL std::string boost::urls::grammar::detail::error_cat_type::message(int) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1765920"></a>

## boost::urls::grammar::detail::error_cat_type::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/error.hpp, строка 51 · prototype

```
BOOST_URL_DECL char const * boost::urls::grammar::detail::error_cat_type::message(int,char *,std::size_t) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1765921"></a>

## boost::urls::grammar::detail::error_cat_type::default_error_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/error.hpp, строка 57 · prototype

```
BOOST_URL_DECL system::error_condition boost::urls::grammar::detail::error_cat_type::default_error_condition(int code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1765922"></a>

## boost::urls::grammar::detail::error_cat_type::error_cat_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/error.hpp, строка 60 · function

```
BOOST_SYSTEM_CONSTEXPR boost::urls::grammar::detail::error_cat_type::error_cat_type()
```

Границы Ctags · строки 60–63

```
62 Пустое тело функции.
```

<a id="sym-1765923"></a>

## boost::urls::grammar::detail::condition_cat_type::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/error.hpp, строка 71 · prototype

```
BOOST_URL_DECL const char * boost::urls::grammar::detail::condition_cat_type::name() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1765924"></a>

## boost::urls::grammar::detail::condition_cat_type::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/error.hpp, строка 75 · prototype

```
BOOST_URL_DECL std::string boost::urls::grammar::detail::condition_cat_type::message(int) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1765925"></a>

## boost::urls::grammar::detail::condition_cat_type::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/error.hpp, строка 79 · prototype

```
BOOST_URL_DECL char const * boost::urls::grammar::detail::condition_cat_type::message(int,char *,std::size_t) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1765926"></a>

## boost::urls::grammar::detail::condition_cat_type::condition_cat_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/error.hpp, строка 83 · function

```
BOOST_SYSTEM_CONSTEXPR boost::urls::grammar::detail::condition_cat_type::condition_cat_type()
```

Границы Ctags · строки 83–86

```
85 Пустое тело функции.
```

<a id="sym-1765927"></a>

## boost::urls::grammar::make_error_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/error.hpp, строка 99 · function

```
system::error_code boost::urls::grammar::make_error_code(error ev)
```

AST · строки 99–106

```
102 Возвращает system::error_code{ static_cast<std::underlying_type< error>::type>(ev), detail::error_cat}
```

<a id="sym-1765928"></a>

## boost::urls::grammar::make_error_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/error.hpp, строка 110 · function

```
system::error_condition boost::urls::grammar::make_error_condition(condition c)
```

AST · строки 110–117

```
113 Возвращает system::error_condition{ static_cast<std::underlying_type< condition>::type>(c), detail::condition_cat}
```

<a id="sym-1765929"></a>

## boost::urls::grammar::implementation_defined::not_empty_rule_t::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/not_empty_rule.hpp, строка 24 · function

```
system::result<value_type> boost::urls::grammar::implementation_defined::not_empty_rule_t::parse(char const * & it,char const * end) const
```

AST · строки 24–50

```
29 Если (it == end)
32   Вызывает BOOST_URL_RETURN_EC( error::mismatch)
35 Объявляет — auto const it0 = it;
36 Объявляет — auto rv = r_.parse(it, end);
37 Если ( !rv )
40   Возвращает rv
42 Если (it == it0)
45   Вызывает BOOST_URL_RETURN_EC( error::mismatch)
49 Возвращает rv
```

<a id="sym-1765930"></a>

## boost::urls::grammar::implementation_defined::optional_rule_t::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/optional_rule.hpp, строка 22 · function

```
system::result<value_type> boost::urls::grammar::implementation_defined::optional_rule_t::parse(char const * & it,char const * end) const
```

AST · строки 22–36

```
27 Если (it == end)
28   Возвращает boost::none
29 Объявляет — auto const it0 = it;
30 Объявляет — auto rv = this->get().parse(it, end);
32 Если (rv)
33   Возвращает value_type(*rv)
34 Записывает в it значение it0
35 Возвращает boost::none
```

<a id="sym-1765931"></a>

## boost::urls::grammar::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/parse.hpp, строка 23 · function

```
system::result<typename R::value_type> boost::urls::grammar::parse(char const * & it,char const * end,R const & r)
```

AST · строки 23–37

```
32 Операция — static_assert( is_rule<R>::value, "Rule requirements not met");
36 Возвращает r.parse(it, end)
```

<a id="sym-1765932"></a>

## boost::urls::grammar::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/parse.hpp, строка 42 · function

```
system::result<typename R::value_type> boost::urls::grammar::parse(core::string_view s,R const & r)
```

AST · строки 42–61

```
50 Операция — static_assert( is_rule<R>::value, "Rule requirements not met");
54 Объявляет — auto it = s.data();
55 Объявляет — auto const end = it + s.size();
56 Объявляет — auto rv = r.parse(it, end);
57 Если ( rv && it != end)
59   Возвращает error::leftover
60 Возвращает rv
```

<a id="sym-1765933"></a>

## boost::urls::grammar::range::any_rule::~any_rule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/range_rule.hpp, строка 44 · prototype

```
boost::urls::grammar::range::any_rule::~any_rule()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1765934"></a>

## boost::urls::grammar::range::any_rule::move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/range_rule.hpp, строка 48 · function

```
void boost::urls::grammar::range::any_rule::move(void * dest)
```

AST · строки 48–52

```
50 Операция — ::new(dest) any_rule( std::move(*this))
```

<a id="sym-1765935"></a>

## boost::urls::grammar::range::any_rule::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/range_rule.hpp, строка 56 · function

```
void boost::urls::grammar::range::any_rule::copy(void * dest) const
```

AST · строки 56–59

```
58 Операция — ::new(dest) any_rule(*this)
```

<a id="sym-1765936"></a>

## boost::urls::grammar::range::any_rule::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/range_rule.hpp, строка 63 · function

```
system::result<T> boost::urls::grammar::range::any_rule::first(char const * &,char const *) const
```

AST · строки 63–68

```
67 Возвращает system::error_code{}
```

<a id="sym-1765937"></a>

## boost::urls::grammar::range::any_rule::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/range_rule.hpp, строка 72 · function

```
system::result<T> boost::urls::grammar::range::any_rule::next(char const * &,char const *) const
```

AST · строки 72–77

```
76 Возвращает system::error_code{}
```

<a id="sym-1765938"></a>

## boost::urls::grammar::range::impl1::impl1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/range_rule.hpp, строка 90 · function

```
boost::urls::grammar::range::impl1::impl1(R const & next)
```

AST · строки 90–95

```
91 Инициализирует — : empty_value<R>( empty_init, next)
94 Пустое тело функции.
```

<a id="sym-1765939"></a>

## boost::urls::grammar::range::impl1::impl1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/range_rule.hpp, строка 98 · prototype

```
boost::urls::grammar::range::impl1::impl1(impl1 &&)
```

Явное объявление · строки 98–98

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1765940"></a>

## boost::urls::grammar::range::impl1::impl1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/range_rule.hpp, строка 99 · prototype

```
boost::urls::grammar::range::impl1::impl1(impl1 const &)
```

Явное объявление · строки 99–99

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1765941"></a>

## boost::urls::grammar::range::impl1::move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/range_rule.hpp, строка 102 · function

```
void boost::urls::grammar::range::impl1::move(void * dest)
```

AST · строки 102–107

```
105 Операция — ::new(dest) impl1( std::move(*this))
```

<a id="sym-1765942"></a>

## boost::urls::grammar::range::impl1::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/range_rule.hpp, строка 110 · function

```
void boost::urls::grammar::range::impl1::copy(void * dest) const
```

AST · строки 110–114

```
113 Операция — ::new(dest) impl1(*this)
```

<a id="sym-1765943"></a>

## boost::urls::grammar::range::impl1::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/range_rule.hpp, строка 117 · function

```
system::result<T> boost::urls::grammar::range::impl1::first(char const * & it,char const * end) const
```

AST · строки 117–124

```
122 Возвращает grammar::parse( it, end, this->get())
```

<a id="sym-1765944"></a>

## boost::urls::grammar::range::impl1::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/range_rule.hpp, строка 127 · function

```
system::result<T> boost::urls::grammar::range::impl1::next(char const * & it,char const * end) const
```

AST · строки 127–134

```
132 Возвращает grammar::parse( it, end, this->get())
```

<a id="sym-1765945"></a>

## boost::urls::grammar::range::impl1::impl1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/range_rule.hpp, строка 146 · function

```
boost::urls::grammar::range::impl1::impl1(R const & next)
```

AST · строки 146–149

```
148 Операция — ::new(p_->addr()) impl{next}
```

<a id="sym-1765946"></a>

## boost::urls::grammar::range::impl1::impl1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/range_rule.hpp, строка 160 · prototype

```
boost::urls::grammar::range::impl1::impl1(impl1 &&)
```

Явное объявление · строки 160–160

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1765947"></a>

## boost::urls::grammar::range::impl1::impl1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/range_rule.hpp, строка 161 · prototype

```
boost::urls::grammar::range::impl1::impl1(impl1 const &)
```

Явное объявление · строки 161–161

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1765948"></a>

## boost::urls::grammar::range::impl1::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/range_rule.hpp, строка 164 · function

```
impl const & boost::urls::grammar::range::impl1::get() const
```

AST · строки 164–168

```
166 Возвращает *reinterpret_cast< impl const*>(p_->addr())
```

<a id="sym-1765949"></a>

## boost::urls::grammar::range::impl1::~impl1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/range_rule.hpp, строка 170 · function

```
boost::urls::grammar::range::impl1::~impl1()
```

AST · строки 170–174

```
172 Если (p_)
173   Вызывает get().~impl()
```

<a id="sym-1765950"></a>

## boost::urls::grammar::range::impl1::move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/range_rule.hpp, строка 177 · function

```
void boost::urls::grammar::range::impl1::move(void * dest)
```

AST · строки 177–182

```
180 Операция — ::new(dest) impl1( std::move(*this))
```

<a id="sym-1765951"></a>

## boost::urls::grammar::range::impl1::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/range_rule.hpp, строка 185 · function

```
void boost::urls::grammar::range::impl1::copy(void * dest) const
```

AST · строки 185–189

```
188 Операция — ::new(dest) impl1(*this)
```

<a id="sym-1765952"></a>

## boost::urls::grammar::range::impl1::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/range_rule.hpp, строка 192 · function

```
system::result<T> boost::urls::grammar::range::impl1::first(char const * & it,char const * end) const
```

AST · строки 192–199

```
197 Возвращает grammar::parse( it, end, this->get().r)
```

<a id="sym-1765953"></a>

## boost::urls::grammar::range::impl1::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/range_rule.hpp, строка 202 · function

```
system::result<T> boost::urls::grammar::range::impl1::next(char const * & it,char const * end) const
```

AST · строки 202–209

```
207 Возвращает grammar::parse( it, end, this->get().r)
```

<a id="sym-1765954"></a>

## boost::urls::grammar::range::impl2::impl2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/range_rule.hpp, строка 223 · function

```
boost::urls::grammar::range::impl2::impl2(R0 const & first,R1 const & next)
```

AST · строки 223–231

```
226 Инициализирует — : empty_value<R0,0>( empty_init, first) , empty_value<R1,1>( empty_init, next)
230 Пустое тело функции.
```

<a id="sym-1765955"></a>

## boost::urls::grammar::range::impl2::impl2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/range_rule.hpp, строка 234 · prototype

```
boost::urls::grammar::range::impl2::impl2(impl2 &&)
```

Явное объявление · строки 234–234

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1765956"></a>

## boost::urls::grammar::range::impl2::impl2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/range_rule.hpp, строка 235 · prototype

```
boost::urls::grammar::range::impl2::impl2(impl2 const &)
```

Явное объявление · строки 235–235

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1765957"></a>

## boost::urls::grammar::range::impl2::move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/range_rule.hpp, строка 238 · function

```
void boost::urls::grammar::range::impl2::move(void * dest)
```

AST · строки 238–243

```
241 Операция — ::new(dest) impl2( std::move(*this))
```

<a id="sym-1765958"></a>

## boost::urls::grammar::range::impl2::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/range_rule.hpp, строка 246 · function

```
void boost::urls::grammar::range::impl2::copy(void * dest) const
```

AST · строки 246–250

```
249 Операция — ::new(dest) impl2(*this)
```

<a id="sym-1765959"></a>

## boost::urls::grammar::range::impl2::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/range_rule.hpp, строка 253 · function

```
system::result<T> boost::urls::grammar::range::impl2::first(char const * & it,char const * end) const
```

AST · строки 253–261

```
258 Возвращает grammar::parse(it, end, empty_value< R0,0>::get())
```

<a id="sym-1765960"></a>

## boost::urls::grammar::range::impl2::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/range_rule.hpp, строка 264 · function

```
system::result<T> boost::urls::grammar::range::impl2::next(char const * & it,char const * end) const
```

AST · строки 264–272

```
269 Возвращает grammar::parse(it, end, empty_value< R1,1>::get())
```

<a id="sym-1765961"></a>

## boost::urls::grammar::range::impl2::impl2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/range_rule.hpp, строка 284 · function

```
boost::urls::grammar::range::impl2::impl2(R0 const & first,R1 const & next)
```

AST · строки 284–290

```
288 Операция — ::new(p_->addr()) impl{ first, next}
```

<a id="sym-1765962"></a>

## boost::urls::grammar::range::impl2::impl2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/range_rule.hpp, строка 302 · prototype

```
boost::urls::grammar::range::impl2::impl2(impl2 &&)
```

Явное объявление · строки 302–302

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1765963"></a>

## boost::urls::grammar::range::impl2::impl2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/range_rule.hpp, строка 303 · prototype

```
boost::urls::grammar::range::impl2::impl2(impl2 const &)
```

Явное объявление · строки 303–303

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1765964"></a>

## boost::urls::grammar::range::impl2::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/range_rule.hpp, строка 306 · function

```
impl const & boost::urls::grammar::range::impl2::get() const
```

AST · строки 306–310

```
308 Возвращает *reinterpret_cast< impl const*>(p_->addr())
```

<a id="sym-1765965"></a>

## boost::urls::grammar::range::impl2::~impl2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/range_rule.hpp, строка 312 · function

```
boost::urls::grammar::range::impl2::~impl2()
```

AST · строки 312–316

```
314 Если (p_)
315   Вызывает get().~impl()
```

<a id="sym-1765966"></a>

## boost::urls::grammar::range::impl2::move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/range_rule.hpp, строка 319 · function

```
void boost::urls::grammar::range::impl2::move(void * dest)
```

AST · строки 319–324

```
322 Операция — ::new(dest) impl2( std::move(*this))
```

<a id="sym-1765967"></a>

## boost::urls::grammar::range::impl2::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/range_rule.hpp, строка 327 · function

```
void boost::urls::grammar::range::impl2::copy(void * dest) const
```

AST · строки 327–331

```
330 Операция — ::new(dest) impl2(*this)
```

<a id="sym-1765968"></a>

## boost::urls::grammar::range::impl2::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/range_rule.hpp, строка 334 · function

```
system::result<T> boost::urls::grammar::range::impl2::first(char const * & it,char const * end) const
```

AST · строки 334–341

```
339 Возвращает grammar::parse( it, end, get().first)
```

<a id="sym-1765969"></a>

## boost::urls::grammar::range::impl2::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/range_rule.hpp, строка 344 · function

```
system::result<T> boost::urls::grammar::range::impl2::next(char const * & it,char const * end) const
```

AST · строки 344–351

```
349 Возвращает grammar::parse( it, end, get().next)
```

<a id="sym-1765970"></a>

## boost::urls::grammar::range::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/range_rule.hpp, строка 373 · prototype

```
boost::urls::grammar::range::iterator::iterator()
```

Явное объявление · строки 373–373

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1765971"></a>

## boost::urls::grammar::range::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/range_rule.hpp, строка 374 · prototype

```
boost::urls::grammar::range::iterator::iterator(iterator const &)
```

Явное объявление · строки 374–374

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1765972"></a>

## boost::urls::grammar::range::iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/range_rule.hpp, строка 376 · prototype

```
iterator & boost::urls::grammar::range::iterator::operator =(iterator const &)
```

Явное объявление · строки 376–376

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1765973"></a>

## boost::urls::grammar::range::iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/range_rule.hpp, строка 380 · function

```
reference boost::urls::grammar::range::iterator::operator *() const
```

AST · строки 380–383

```
382 Возвращает *rv_
```

<a id="sym-1765974"></a>

## boost::urls::grammar::range::iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/range_rule.hpp, строка 386 · function

```
bool boost::urls::grammar::range::iterator::operator ==(iterator const & other) const
```

AST · строки 386–394

```
391 Вызывает BOOST_ASSERT(r_ == other.r_)
393 Возвращает p_ == other.p_
```

<a id="sym-1765975"></a>

## boost::urls::grammar::range::iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/range_rule.hpp, строка 397 · function

```
bool boost::urls::grammar::range::iterator::operator !=(iterator const & other) const
```

AST · строки 397–401

```
400 Возвращает !(*this == other)
```

<a id="sym-1765976"></a>

## boost::urls::grammar::range::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/range_rule.hpp, строка 404 · function

```
iterator & boost::urls::grammar::range::iterator::operator ++()
```

AST · строки 404–415

```
406 Вызывает BOOST_ASSERT( p_ != nullptr)
408 Объявляет — auto const end = r_->s_.data() + r_->s_.size();
411 Записывает в rv_ значение r_->get().next(p_, end)
412 Если ( !rv_ )
413   Записывает в p_ значение nullptr
414 Возвращает *this
```

<a id="sym-1765977"></a>

## boost::urls::grammar::range::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/range_rule.hpp, строка 418 · function

```
iterator boost::urls::grammar::range::iterator::operator ++(int)
```

AST · строки 418–423

```
420 Объявляет — auto tmp = *this;
421 Операция — ++*this
422 Возвращает tmp
```

<a id="sym-1765978"></a>

## boost::urls::grammar::range::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/range_rule.hpp, строка 432 · function

```
boost::urls::grammar::range::iterator::iterator(range<T> const & r)
```

AST · строки 432–443

```
434 Инициализирует — : r_(&r) , p_(r.s_.data())
437 Объявляет — auto const end = r_->s_.data() + r_->s_.size();
440 Записывает в rv_ значение r_->get().first(p_, end)
441 Если ( !rv_ )
442   Записывает в p_ значение nullptr
```

<a id="sym-1765979"></a>

## boost::urls::grammar::range::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/range_rule.hpp, строка 446 · function

```
boost::urls::grammar::range::iterator::iterator(range<T> const & r,int)
```

AST · строки 446–452

```
449 Инициализирует — : r_(&r) , p_(nullptr)
451 Пустое тело функции.
```

<a id="sym-1765980"></a>

## boost::urls::grammar::range::range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/range_rule.hpp, строка 460 · function

```
boost::urls::grammar::range::range(core::string_view s,std::size_t n,R const & next)
```

AST · строки 460–474

```
464 Инициализирует — : s_(s) , n_(n)
467 Вызывает BOOST_STATIC_ASSERT( sizeof(impl1<R, false>) <= BufferSize)
471 Операция — ::new(&get()) impl1<R, sizeof(impl1<R, true>) <= BufferSize>(next)
```

<a id="sym-1765981"></a>

## boost::urls::grammar::range::range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/range_rule.hpp, строка 482 · function

```
boost::urls::grammar::range::range(core::string_view s,std::size_t n,R0 const & first,R1 const & next)
```

AST · строки 482–498

```
487 Инициализирует — : s_(s) , n_(n)
490 Вызывает BOOST_STATIC_ASSERT( sizeof(impl2<R0, R1, false>) <= BufferSize)
494 Операция — ::new(&get()) impl2<R0, R1, sizeof(impl2<R0, R1, true> ) <= BufferSize>( first, next)
```

<a id="sym-1765982"></a>

## boost::urls::grammar::range::~range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/range_rule.hpp, строка 504 · function

```
boost::urls::grammar::range::~range()
```

AST · строки 504–507

```
506 Вызывает get().~any_rule()
```

<a id="sym-1765983"></a>

## boost::urls::grammar::range::range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/range_rule.hpp, строка 511 · function

```
boost::urls::grammar::range::range()
```

AST · строки 511–517

```
513 Операция — ::new(&get()) any_rule{}
514 Объявляет — char const* it = nullptr;
515 Вызывает get().first(it, nullptr)
516 Вызывает get().next(it, nullptr)
```

<a id="sym-1765984"></a>

## boost::urls::grammar::range::range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/range_rule.hpp, строка 521 · function

```
boost::urls::grammar::range::range(range && other)
```

AST · строки 521–531

```
523 Инициализирует — : s_(other.s_) , n_(other.n_)
526 Записывает в other.s_ значение {}
527 Записывает в other.n_ значение {}
528 Вызывает other.get().move(&get())
529 Вызывает other.get().~any_rule()
530 Операция — ::new(&other.get()) any_rule{}
```

<a id="sym-1765985"></a>

## boost::urls::grammar::range::range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/range_rule.hpp, строка 535 · function

```
boost::urls::grammar::range::range(range const & other)
```

AST · строки 535–541

```
537 Инициализирует — : s_(other.s_) , n_(other.n_)
540 Вызывает other.get().copy(&get())
```

<a id="sym-1765986"></a>

## boost::urls::grammar::range::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/range_rule.hpp, строка 546 · function

```
auto boost::urls::grammar::range::operator =(range && other)
```

AST · строки 546–562

```
550 Записывает в s_ значение other.s_
551 Записывает в n_ значение other.n_
552 Записывает в other.s_ значение {}
553 Записывает в other.n_ значение 0
557 Вызывает get().~any_rule()
558 Вызывает other.get().move(&get())
559 Вызывает other.get().~any_rule()
560 Операция — ::new(&other.get()) any_rule{}
561 Возвращает *this
```

<a id="sym-1765987"></a>

## boost::urls::grammar::range::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/range_rule.hpp, строка 567 · function

```
auto boost::urls::grammar::range::operator =(range const & other)
```

AST · строки 567–579

```
571 Записывает в s_ значение other.s_
572 Записывает в n_ значение other.n_
576 Вызывает get().~any_rule()
577 Вызывает other.get().copy(&get())
578 Возвращает *this
```

<a id="sym-1765988"></a>

## boost::urls::grammar::range::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/range_rule.hpp, строка 584 · function

```
auto boost::urls::grammar::range::begin() const
```

AST · строки 584–588

```
587 Возвращает { *this }
```

<a id="sym-1765989"></a>

## boost::urls::grammar::range::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/range_rule.hpp, строка 593 · function

```
auto boost::urls::grammar::range::end() const
```

AST · строки 593–597

```
596 Возвращает { *this, 0 }
```

<a id="sym-1765990"></a>

## boost::urls::grammar::implementation_defined::range_rule_t::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/range_rule.hpp, строка 604 · function

```
system::result<value_type> boost::urls::grammar::implementation_defined::range_rule_t::parse(char const * & it,char const * end) const
```

AST · строки 604–666

```
609 Операция — using T = typename R::value_type;
611 Объявляет — std::size_t n = 0;
612 Объявляет — auto const it0 = it;
613 Объявляет — auto it1 = it;
614 Объявляет — auto rv = (grammar::parse)( it, end, next_);
616 Если ( !rv )
618   Если (rv.error() != error::end_of_range)
621     Записывает в it значение it1
623   Если (n < N_)
626     Вызывает BOOST_URL_RETURN_EC( error::mismatch)
630   Возвращает range<T>( core::string_view(it0, it - it0), n, next_)
634 Цикл — for(;;)
636   Операция — ++n
637   Записывает в it1 значение it
638   Записывает в rv значение (grammar::parse)( it, end, next_)
640   Если ( !rv )
642     Если (rv.error() != error::end_of_range)
645       Записывает в it значение it1
647     Выходит из ближайшего цикла или switch — break;
649   Если (n >= M_)
652     Вызывает BOOST_URL_RETURN_EC( error::mismatch)
656 Если (n < N_)
659   Вызывает BOOST_URL_RETURN_EC( error::mismatch)
663 Возвращает range<T>( core::string_view(it0, it - it0), n, next_)
```

<a id="sym-1765991"></a>

## boost::urls::grammar::implementation_defined::range_rule_t::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/range_rule.hpp, строка 673 · function

```
system::result<range<typename R0::value_type>> boost::urls::grammar::implementation_defined::range_rule_t::parse(char const * & it,char const * end) const
```

AST · строки 673–736

```
679 Операция — using T = typename R0::value_type;
681 Объявляет — std::size_t n = 0;
682 Объявляет — auto const it0 = it;
683 Объявляет — auto it1 = it;
684 Объявляет — auto rv = (grammar::parse)( it, end, first_);
686 Если ( !rv )
688   Если (rv.error() != error::end_of_range)
691     Записывает в it значение it1
693   Если (n < N_)
696     Вызывает BOOST_URL_RETURN_EC( error::mismatch)
700   Возвращает range<T>( core::string_view(it0, it - it0), n, first_, next_)
704 Цикл — for(;;)
706   Операция — ++n
707   Записывает в it1 значение it
708   Записывает в rv значение (grammar::parse)( it, end, next_)
710   Если ( !rv )
712     Если (rv.error() != error::end_of_range)
715       Записывает в it значение it1
717     Выходит из ближайшего цикла или switch — break;
719   Если (n >= M_)
722     Вызывает BOOST_URL_RETURN_EC( error::mismatch)
726 Если (n < N_)
729   Вызывает BOOST_URL_RETURN_EC( error::mismatch)
733 Возвращает range<T>( core::string_view(it0, it - it0), n, first_, next_)
```

<a id="sym-1765992"></a>

## boost::urls::grammar::recycled::~recycled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/recycled.hpp, строка 23 · function

```
boost::urls::grammar::recycled::~recycled()
```

AST · строки 23–41

```
25 Объявляет — std::size_t n = 0;
29 Объявляет — auto it = head_;
30 Цикл с условием — while(it)
32   Операция — ++n
33   Объявляет — auto next = it->next;
34   Вызывает BOOST_ASSERT( it->refs == 0)
36   Операция — delete it
37   Записывает в it значение next
39 Вызывает implementation_defined::recycled_remove( sizeof(U) * n)
```

<a id="sym-1765993"></a>

## boost::urls::grammar::recycled::acquire

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/recycled.hpp, строка 46 · function

```
U * boost::urls::grammar::recycled::acquire()
```

AST · строки 46–71

```
49 Объявляет — U* p;
51 Ветка препроцессора — #if !defined(BOOST_URL_DISABLE_THREADS)
52   Объявляет — std::lock_guard< std::mutex> lock(m_);
55 Записывает в p значение head_
56 Если (p)
59   Записывает в head_ значение head_->next
60   Вызывает implementation_defined::recycled_remove( sizeof(U))
62   Операция — ++p->refs
64 Иначе
66   Записывает в p значение new U
69 Вызывает BOOST_ASSERT(p->refs == 1)
70 Возвращает p
```

<a id="sym-1765994"></a>

## boost::urls::grammar::recycled::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/recycled.hpp, строка 76 · function

```
void boost::urls::grammar::recycled::release(U * u)
```

AST · строки 76–90

```
78 Если (--u->refs != 0)
79   Завершает вызов без значения
81 Ветка препроцессора — #if !defined(BOOST_URL_DISABLE_THREADS)
82   Объявляет — std::lock_guard< std::mutex> lock(m_);
85 Записывает в u->next значение head_
86 Записывает в head_ значение u
88 Вызывает implementation_defined::recycled_add( sizeof(U))
```

<a id="sym-1765995"></a>

## boost::urls::grammar::recycled_ptr::~recycled_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/recycled.hpp, строка 96 · function

```
boost::urls::grammar::recycled_ptr::~recycled_ptr()
```

AST · строки 96–100

```
98 Если (p_)
99   Вызывает bin_->release(p_)
```

<a id="sym-1765996"></a>

## boost::urls::grammar::recycled_ptr::recycled_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/recycled.hpp, строка 104 · function

```
boost::urls::grammar::recycled_ptr::recycled_ptr(recycled<T> & bin)
```

AST · строки 104–109

```
106 Инициализирует — : bin_(&bin) , p_(bin.acquire())
108 Пустое тело функции.
```

<a id="sym-1765997"></a>

## boost::urls::grammar::recycled_ptr::recycled_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/recycled.hpp, строка 113 · function

```
boost::urls::grammar::recycled_ptr::recycled_ptr(recycled<T> & bin,std::nullptr_t)
```

AST · строки 113–118

```
116 Инициализирует — : bin_(&bin)
117 Пустое тело функции.
```

<a id="sym-1765998"></a>

## boost::urls::grammar::recycled_ptr::recycled_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/recycled.hpp, строка 122 · function

```
boost::urls::grammar::recycled_ptr::recycled_ptr()
```

AST · строки 122–126

```
123 Инициализирует — : recycled_ptr(nullptr)
125 Записывает в p_ значение bin_->acquire()
```

<a id="sym-1765999"></a>

## boost::urls::grammar::__anond6f419840102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/recycled.hpp, строка 133 · function

```
B & boost::urls::grammar::__anond6f419840102()
```

Лямбда AST · строки 133–137

```
132 Захват лямбды — []
135 Объявляет — static B r;
136 Возвращает r
```

<a id="sym-1766000"></a>

## boost::urls::grammar::recycled_ptr::recycled_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/url/grammar/impl/recycled.hpp, строка 130 · function

```
boost::urls::grammar::recycled_ptr::recycled_ptr(std::nullptr_t)
```

AST · строки 130–139

```
132 Инициализирует — : recycled_ptr([]() -> B& { // VFALCO need guaranteed constexpr-init static B r; return r; }(), nullptr)
138 Пустое тело функции.
```

