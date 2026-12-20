# Записи 1764001–1765000

[По модулям](README.md) · [Предыдущий том](symbols-1764.md) · [Следующий том](symbols-1766.md)

<a id="sym-1764001"></a>

## boost::unordered::detail::foa::element_type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/element_type.hpp, строка 42 · function

```
element_type & boost::unordered::detail::foa::element_type::operator =(element_type && rhs)
```

Границы Ctags · строки 42–49

```
44 Если (this!=&rhs)
45   Записывает в p значение rhs.p
46   Записывает в rhs.p значение nullptr
48 Возвращает *this
```

<a id="sym-1764002"></a>

## boost::unordered::detail::foa::element_type::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/element_type.hpp, строка 51 · function

```
void boost::unordered::detail::foa::element_type::swap(element_type & rhs)
```

AST · строки 51–56

```
53 Объявляет — auto tmp=p;
54 Записывает в p значение rhs.p
55 Записывает в rhs.p значение tmp
```

<a id="sym-1764003"></a>

## boost::unordered::detail::foa::flat_map_types::value_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/flat_map_types.hpp, строка 33 · function

```
value_type & boost::unordered::detail::foa::flat_map_types::value_from(element_type & x)
```

Границы Ctags · строки 33–33

```
33 Возвращает x
```

<a id="sym-1764004"></a>

## boost::unordered::detail::foa::flat_map_types::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/flat_map_types.hpp, строка 36 · function

```
raw_key_type const & boost::unordered::detail::foa::flat_map_types::extract(std::pair<K,V> const & kv)
```

Границы Ctags · строки 36–39

```
38 Возвращает kv.first
```

<a id="sym-1764005"></a>

## boost::unordered::detail::foa::flat_map_types::move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/flat_map_types.hpp, строка 41 · function

```
moved_type boost::unordered::detail::foa::flat_map_types::move(init_type & x)
```

AST · строки 41–44

```
43 Возвращает {std::move(x.first), std::move(x.second)}
```

<a id="sym-1764006"></a>

## boost::unordered::detail::foa::flat_map_types::move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/flat_map_types.hpp, строка 46 · function

```
moved_type boost::unordered::detail::foa::flat_map_types::move(element_type & x)
```

AST · строки 46–51

```
49 Возвращает {std::move(const_cast<raw_key_type&>(x.first)), std::move(const_cast<raw_mapped_type&>(x.second))}
```

<a id="sym-1764007"></a>

## boost::unordered::detail::foa::flat_map_types::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/flat_map_types.hpp, строка 54 · function

```
void boost::unordered::detail::foa::flat_map_types::construct(A & al,init_type * p,Args &&...args)
```

AST · строки 54–58

```
56 Вызывает constructibility_checker::check(al, p, std::forward<Args>(args)...)
57 Вызывает boost::allocator_construct(al, p, std::forward<Args>(args)...)
```

<a id="sym-1764008"></a>

## boost::unordered::detail::foa::flat_map_types::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/flat_map_types.hpp, строка 61 · function

```
void boost::unordered::detail::foa::flat_map_types::construct(A & al,value_type * p,Args &&...args)
```

AST · строки 61–65

```
63 Вызывает constructibility_checker::check(al, p, std::forward<Args>(args)...)
64 Вызывает boost::allocator_construct(al, p, std::forward<Args>(args)...)
```

<a id="sym-1764009"></a>

## boost::unordered::detail::foa::flat_map_types::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/flat_map_types.hpp, строка 68 · function

```
void boost::unordered::detail::foa::flat_map_types::construct(A & al,key_type * p,Args &&...args)
```

AST · строки 68–72

```
70 Вызывает constructibility_checker::check(al, p, std::forward<Args>(args)...)
71 Вызывает boost::allocator_construct(al, p, std::forward<Args>(args)...)
```

<a id="sym-1764010"></a>

## boost::unordered::detail::foa::flat_map_types::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/flat_map_types.hpp, строка 74 · function

```
void boost::unordered::detail::foa::flat_map_types::destroy(A & al,init_type * p)
```

Передаёт управление boost::allocator_destroy с аргументами al, p. Сам вызов записан как отдельная инструкция.

AST · строки 74–77

```
76 Вызывает boost::allocator_destroy(al, p)
```

<a id="sym-1764011"></a>

## boost::unordered::detail::foa::flat_map_types::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/flat_map_types.hpp, строка 79 · function

```
void boost::unordered::detail::foa::flat_map_types::destroy(A & al,value_type * p)
```

Передаёт управление boost::allocator_destroy с аргументами al, p. Сам вызов записан как отдельная инструкция.

AST · строки 79–82

```
81 Вызывает boost::allocator_destroy(al, p)
```

<a id="sym-1764012"></a>

## boost::unordered::detail::foa::flat_map_types::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/flat_map_types.hpp, строка 84 · function

```
void boost::unordered::detail::foa::flat_map_types::destroy(A & al,key_type * p)
```

Передаёт управление boost::allocator_destroy с аргументами al, p. Сам вызов записан как отдельная инструкция.

AST · строки 84–87

```
86 Вызывает boost::allocator_destroy(al, p)
```

<a id="sym-1764013"></a>

## boost::unordered::detail::foa::flat_set_types::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/flat_set_types.hpp, строка 22 · function

```
Key const & boost::unordered::detail::foa::flat_set_types::extract(value_type const & key)
```

Границы Ctags · строки 22–22

```
22 Возвращает key
```

<a id="sym-1764014"></a>

## boost::unordered::detail::foa::flat_set_types::value_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/flat_set_types.hpp, строка 29 · function

```
Key & boost::unordered::detail::foa::flat_set_types::value_from(element_type & x)
```

Границы Ctags · строки 29–29

```
29 Возвращает x
```

<a id="sym-1764015"></a>

## boost::unordered::detail::foa::flat_set_types::move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/flat_set_types.hpp, строка 31 · function

```
element_type && boost::unordered::detail::foa::flat_set_types::move(element_type & x)
```

Возвращает результат std::move с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 31–31

```
31 Возвращает std::move(x)
```

<a id="sym-1764016"></a>

## boost::unordered::detail::foa::flat_set_types::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/flat_set_types.hpp, строка 34 · function

```
void boost::unordered::detail::foa::flat_set_types::construct(A & al,value_type * p,Args &&...args)
```

AST · строки 34–38

```
36 Вызывает constructibility_checker::check(al, p, std::forward<Args>(args)...)
37 Вызывает boost::allocator_construct(al, p, std::forward<Args>(args)...)
```

<a id="sym-1764017"></a>

## boost::unordered::detail::foa::flat_set_types::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/flat_set_types.hpp, строка 40 · function

```
void boost::unordered::detail::foa::flat_set_types::destroy(A & al,value_type * p)
```

Передаёт управление boost::allocator_destroy с аргументами al, p. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает boost::allocator_destroy(al, p)
```

<a id="sym-1764018"></a>

## boost::unordered::detail::foa::node_handle_base::move_assign_allocator_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/node_handle.hpp, строка 59 · function

```
void boost::unordered::detail::foa::node_handle_base::move_assign_allocator_if(node_handle_base && nh)
```

AST · строки 59–63

```
61 Вызывает move_assign_allocator_if( std::integral_constant<bool,B>{}, std::move(nh))
```

<a id="sym-1764019"></a>

## boost::unordered::detail::foa::node_handle_base::move_assign_allocator_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/node_handle.hpp, строка 65 · function

```
void boost::unordered::detail::foa::node_handle_base::move_assign_allocator_if(std::true_type,node_handle_base && nh)
```

AST · строки 65–69

```
68 Записывает в al() значение std::move(nh.al())
```

<a id="sym-1764020"></a>

## boost::unordered::detail::foa::node_handle_base::move_assign_allocator_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/node_handle.hpp, строка 71 · function

```
void boost::unordered::detail::foa::node_handle_base::move_assign_allocator_if(std::false_type,node_handle_base &&)
```

AST · строки 71–74

```
73 Пустое тело функции.
```

<a id="sym-1764021"></a>

## boost::unordered::detail::foa::node_handle_base::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/node_handle.hpp, строка 77 · function

```
node_value_type & boost::unordered::detail::foa::node_handle_base::data()
```

Границы Ctags · строки 77–80

```
79 Возвращает *(p_.p)
```

<a id="sym-1764022"></a>

## boost::unordered::detail::foa::node_handle_base::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/node_handle.hpp, строка 82 · function

```
node_value_type const & boost::unordered::detail::foa::node_handle_base::data() const
```

Границы Ctags · строки 82–85

```
84 Возвращает *(p_.p)
```

<a id="sym-1764023"></a>

## boost::unordered::detail::foa::node_handle_base::element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/node_handle.hpp, строка 87 · function

```
element_type & boost::unordered::detail::foa::node_handle_base::element()
```

Границы Ctags · строки 87–91

```
89 Вызывает BOOST_ASSERT(!empty())
90 Возвращает p_
```

<a id="sym-1764024"></a>

## boost::unordered::detail::foa::node_handle_base::element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/node_handle.hpp, строка 93 · function

```
element_type const & boost::unordered::detail::foa::node_handle_base::element() const
```

Границы Ctags · строки 93–97

```
95 Вызывает BOOST_ASSERT(!empty())
96 Возвращает p_
```

<a id="sym-1764025"></a>

## boost::unordered::detail::foa::node_handle_base::al

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/node_handle.hpp, строка 99 · function

```
Allocator & boost::unordered::detail::foa::node_handle_base::al()
```

Границы Ctags · строки 99–103

```
101 Вызывает BOOST_ASSERT(!empty())
102 Возвращает a_.t_
```

<a id="sym-1764026"></a>

## boost::unordered::detail::foa::node_handle_base::al

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/node_handle.hpp, строка 105 · function

```
Allocator const & boost::unordered::detail::foa::node_handle_base::al() const
```

Границы Ctags · строки 105–109

```
107 Вызывает BOOST_ASSERT(!empty())
108 Возвращает a_.t_
```

<a id="sym-1764027"></a>

## boost::unordered::detail::foa::node_handle_base::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/node_handle.hpp, строка 111 · function

```
void boost::unordered::detail::foa::node_handle_base::emplace(element_type && x,Allocator a)
```

AST · строки 111–118

```
113 Вызывает BOOST_ASSERT(empty())
114 Объявляет — auto* p=x.p;
115 Записывает в p_.p значение p
116 Операция — new(&a_.t_)Allocator(a)
117 Записывает в x.p значение nullptr
```

<a id="sym-1764028"></a>

## boost::unordered::detail::foa::node_handle_base::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/node_handle.hpp, строка 120 · function

```
void boost::unordered::detail::foa::node_handle_base::reset()
```

AST · строки 120–124

```
122 Вызывает a_.t_.~Allocator()
123 Записывает в p_.p значение nullptr
```

<a id="sym-1764029"></a>

## boost::unordered::detail::foa::node_handle_base::node_handle_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/node_handle.hpp, строка 127 · function

```
boost::unordered::detail::foa::node_handle_base::node_handle_base()
```

AST · строки 127–127

```
127 Инициализирует — :p_{nullptr}
127 Пустое тело функции.
```

<a id="sym-1764030"></a>

## boost::unordered::detail::foa::node_handle_base::node_handle_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/node_handle.hpp, строка 129 · function

```
boost::unordered::detail::foa::node_handle_base::node_handle_base(node_handle_base && nh)
```

AST · строки 129–136

```
131 Записывает в p_.p значение nullptr
132 Если (!nh.empty())
133   Вызывает emplace(std::move(nh.p_),nh.al())
134   Вызывает nh.reset()
```

<a id="sym-1764031"></a>

## boost::unordered::detail::foa::node_handle_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/node_handle.hpp, строка 138 · function

```
node_handle_base & boost::unordered::detail::foa::node_handle_base::operator =(node_handle_base && nh)
```

Границы Ctags · строки 138–175

```
140 Если (this!=&nh)
141   Если (empty())
142     Если (nh.empty())
144     Иначе
145       Вызывает emplace(std::move(nh.p_),std::move(nh.al()))
146       Вызывает nh.reset()
148   Иначе
149     Если (nh.empty())
150       Вызывает type_policy::destroy(al(),&p_)
151       Вызывает reset()
152     Иначе
153       Объявляет — bool const pocma= boost::allocator_propagate_on_container_move_assignment< Allocator>::type::value;
157       Вызывает BOOST_ASSERT(pocma||al()==nh.al())
159       Вызывает type_policy::destroy(al(),&p_)
160       Вызывает move_assign_allocator_if<pocma>(std::move(nh))
162       Записывает в p_ значение std::move(nh.p_)
163       Вызывает nh.reset()
166 Иначе
167   Если (empty())
169   Иначе
170     Вызывает type_policy::destroy(al(),&p_)
171     Вызывает reset()
174 Возвращает *this
```

<a id="sym-1764032"></a>

## boost::unordered::detail::foa::node_handle_base::~node_handle_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/node_handle.hpp, строка 177 · function

```
boost::unordered::detail::foa::node_handle_base::~node_handle_base()
```

AST · строки 177–183

```
179 Если (!empty())
180   Вызывает type_policy::destroy(al(),&p_)
181   Вызывает reset()
```

<a id="sym-1764033"></a>

## boost::unordered::detail::foa::node_handle_base::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/node_handle.hpp, строка 185 · function

```
allocator_type boost::unordered::detail::foa::node_handle_base::get_allocator() const
```

AST · строки 185–194

```
187 Ветка препроцессора — #if defined(BOOST_GCC)
191   Если (empty())
191     Вызывает __builtin_unreachable()
193 Возвращает al()
```

<a id="sym-1764034"></a>

## boost::unordered::detail::foa::node_handle_base::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/node_handle.hpp, строка 196 · function

```
boost::unordered::detail::foa::node_handle_base::operator bool() const
```

Границы Ctags · строки 196–196

```
196 Возвращает !empty()
```

<a id="sym-1764035"></a>

## boost::unordered::detail::foa::node_handle_base::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/node_handle.hpp, строка 197 · function

```
BOOST_ATTRIBUTE_NODISCARD bool boost::unordered::detail::foa::node_handle_base::empty() const
```

Результат определяет оператор == для левого операнда p_.p и правого операнда nullptr.

AST · строки 197–197

```
197 Возвращает p_.p==nullptr
```

<a id="sym-1764036"></a>

## boost::unordered::detail::foa::node_handle_base::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/node_handle.hpp, строка 199 · function

```
void boost::unordered::detail::foa::node_handle_base::swap(node_handle_base & nh)
```

AST · строки 199–228

```
203 Если (this!=&nh)
204   Если (empty())
205     Если (nh.empty())
207     Иначе
208       Вызывает emplace(std::move(nh.p_), nh.al())
209       Вызывает nh.reset()
211   Иначе
212     Если (nh.empty())
213       Вызывает nh.emplace(std::move(p_),al())
214       Вызывает reset()
215     Иначе
216       Объявляет — bool const pocs= boost::allocator_propagate_on_container_swap< Allocator>::type::value;
220       Вызывает BOOST_ASSERT(pocs || al()==nh.al())
222       Объявляет — using std::swap;
223       Вызывает p_.swap(nh.p_)
224       Если (pocs)
224         Вызывает swap(al(),nh.al())
```

<a id="sym-1764037"></a>

## boost::unordered::detail::foa::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/node_handle.hpp, строка 231 · function

```
void boost::unordered::detail::foa::swap(node_handle_base & lhs,node_handle_base & rhs)
```

Возвращает результат lhs.swap с аргументами rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 231–235

```
234 Возвращает lhs.swap(rhs)
```

<a id="sym-1764038"></a>

## boost::unordered::detail::foa::node_handle_access::element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/node_handle.hpp, строка 262 · function

```
element_type<TypePolicy,Allocator> & boost::unordered::detail::foa::node_handle_access::element(node_type<TypePolicy,Allocator> & nh)
```

Возвращает результат nh.element без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 262–265

```
264 Возвращает nh.element()
```

<a id="sym-1764039"></a>

## boost::unordered::detail::foa::node_handle_access::element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/node_handle.hpp, строка 269 · function

```
element_type<TypePolicy,Allocator> const & boost::unordered::detail::foa::node_handle_access::element(node_type<TypePolicy,Allocator> const & nh)
```

Возвращает результат nh.element без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 269–272

```
271 Возвращает nh.element()
```

<a id="sym-1764040"></a>

## boost::unordered::detail::foa::node_handle_access::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/node_handle.hpp, строка 275 · function

```
void boost::unordered::detail::foa::node_handle_access::emplace(node_type<TypePolicy,Allocator> & nh,element_type<TypePolicy,Allocator> && x,Allocator a)
```

AST · строки 275–280

```
279 Вызывает nh.emplace(std::move(x), a)
```

<a id="sym-1764041"></a>

## boost::unordered::detail::foa::node_handle_access::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/node_handle.hpp, строка 283 · function

```
void boost::unordered::detail::foa::node_handle_access::reset(node_type<TypePolicy,Allocator> & nh)
```

Передаёт управление nh.reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 283–286

```
285 Вызывает nh.reset()
```

<a id="sym-1764042"></a>

## boost::unordered::detail::foa::node_handle_emplacer_class::node_handle_emplacer_class

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/node_handle.hpp, строка 299 · function

```
boost::unordered::detail::foa::node_handle_emplacer_class::node_handle_emplacer_class(node_type & nh_)
```

AST · строки 299–299

```
299 Инициализирует — : nh(nh_)
299 Пустое тело функции.
```

<a id="sym-1764043"></a>

## boost::unordered::detail::foa::node_handle_emplacer_class::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/node_handle.hpp, строка 301 · function

```
void boost::unordered::detail::foa::node_handle_emplacer_class::operator ()(element_type && x,Allocator a)
```

AST · строки 301–304

```
303 Вызывает access::emplace(nh, std::move(x), a)
```

<a id="sym-1764044"></a>

## boost::unordered::detail::foa::node_handle_emplacer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/node_handle.hpp, строка 309 · function

```
node_handle_emplacer_class<TypePolicy,Allocator> boost::unordered::detail::foa::node_handle_emplacer(node_handle_base<TypePolicy,Allocator> & nh)
```

AST · строки 309–312

```
311 Возвращает {nh}
```

<a id="sym-1764045"></a>

## boost::unordered::detail::foa::node_map_handle::node_map_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/node_map_handle.hpp, строка 33 · prototype

```
boost::unordered::detail::foa::node_map_handle::node_map_handle()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1764046"></a>

## boost::unordered::detail::foa::node_map_handle::node_map_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/node_map_handle.hpp, строка 34 · prototype

```
boost::unordered::detail::foa::node_map_handle::node_map_handle(node_map_handle && nh)
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1764047"></a>

## boost::unordered::detail::foa::node_map_handle::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/node_map_handle.hpp, строка 36 · prototype

```
node_map_handle & boost::unordered::detail::foa::node_map_handle::operator =(node_map_handle &&)
```

Явное объявление · строки 36–36

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1764048"></a>

## boost::unordered::detail::foa::node_map_handle::key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/node_map_handle.hpp, строка 38 · function

```
key_type & boost::unordered::detail::foa::node_map_handle::key() const
```

Границы Ctags · строки 38–42

```
40 Вызывает BOOST_ASSERT(!this->empty())
41 Возвращает const_cast<key_type&>(this->data().first)
```

<a id="sym-1764049"></a>

## boost::unordered::detail::foa::node_map_handle::mapped

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/node_map_handle.hpp, строка 44 · function

```
mapped_type & boost::unordered::detail::foa::node_map_handle::mapped() const
```

Границы Ctags · строки 44–48

```
46 Вызывает BOOST_ASSERT(!this->empty())
47 Возвращает const_cast<mapped_type&>(this->data().second)
```

<a id="sym-1764050"></a>

## boost::unordered::detail::foa::node_map_types::value_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/node_map_types.hpp, строка 37 · function

```
value_type & boost::unordered::detail::foa::node_map_types::value_from(element_type const & x)
```

Границы Ctags · строки 37–40

```
39 Возвращает *(x.p)
```

<a id="sym-1764051"></a>

## boost::unordered::detail::foa::node_map_types::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/node_map_types.hpp, строка 43 · function

```
raw_key_type const & boost::unordered::detail::foa::node_map_types::extract(std::pair<K,V> const & kv)
```

Границы Ctags · строки 43–46

```
45 Возвращает kv.first
```

<a id="sym-1764052"></a>

## boost::unordered::detail::foa::node_map_types::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/node_map_types.hpp, строка 48 · function

```
raw_key_type const & boost::unordered::detail::foa::node_map_types::extract(element_type const & kv)
```

Границы Ctags · строки 48–51

```
50 Возвращает kv.p->first
```

<a id="sym-1764053"></a>

## boost::unordered::detail::foa::node_map_types::move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/node_map_types.hpp, строка 53 · function

```
element_type && boost::unordered::detail::foa::node_map_types::move(element_type & x)
```

Возвращает результат std::move с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 53–53

```
53 Возвращает std::move(x)
```

<a id="sym-1764054"></a>

## boost::unordered::detail::foa::node_map_types::move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/node_map_types.hpp, строка 54 · function

```
moved_type boost::unordered::detail::foa::node_map_types::move(init_type & x)
```

AST · строки 54–57

```
56 Возвращает {std::move(x.first), std::move(x.second)}
```

<a id="sym-1764055"></a>

## boost::unordered::detail::foa::node_map_types::move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/node_map_types.hpp, строка 59 · function

```
moved_type boost::unordered::detail::foa::node_map_types::move(value_type & x)
```

AST · строки 59–63

```
61 Возвращает {std::move(const_cast<raw_key_type&>(x.first)), std::move(const_cast<raw_mapped_type&>(x.second))}
```

<a id="sym-1764056"></a>

## boost::unordered::detail::foa::node_map_types::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/node_map_types.hpp, строка 66 · function

```
void boost::unordered::detail::foa::node_map_types::construct(A &,element_type * p,element_type && x)
```

AST · строки 66–70

```
68 Записывает в p->p значение x.p
69 Записывает в x.p значение nullptr
```

<a id="sym-1764057"></a>

## boost::unordered::detail::foa::node_map_types::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/node_map_types.hpp, строка 73 · function

```
void boost::unordered::detail::foa::node_map_types::construct(A & al,element_type * p,element_type const & copy)
```

AST · строки 73–77

```
76 Вызывает construct(al, p, detail::as_const(*copy.p))
```

<a id="sym-1764058"></a>

## boost::unordered::detail::foa::node_map_types::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/node_map_types.hpp, строка 80 · function

```
void boost::unordered::detail::foa::node_map_types::construct(A & al,init_type * p,Args &&...args)
```

AST · строки 80–84

```
82 Вызывает constructibility_checker::check(al, p, std::forward<Args>(args)...)
83 Вызывает boost::allocator_construct(al, p, std::forward<Args>(args)...)
```

<a id="sym-1764059"></a>

## boost::unordered::detail::foa::node_map_types::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/node_map_types.hpp, строка 87 · function

```
void boost::unordered::detail::foa::node_map_types::construct(A & al,value_type * p,Args &&...args)
```

AST · строки 87–91

```
89 Вызывает constructibility_checker::check(al, p, std::forward<Args>(args)...)
90 Вызывает boost::allocator_construct(al, p, std::forward<Args>(args)...)
```

<a id="sym-1764060"></a>

## boost::unordered::detail::foa::node_map_types::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/node_map_types.hpp, строка 94 · function

```
void boost::unordered::detail::foa::node_map_types::construct(A & al,key_type * p,Args &&...args)
```

AST · строки 94–98

```
96 Вызывает constructibility_checker::check(al, p, std::forward<Args>(args)...)
97 Вызывает boost::allocator_construct(al, p, std::forward<Args>(args)...)
```

<a id="sym-1764061"></a>

## boost::unordered::detail::foa::node_map_types::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/node_map_types.hpp, строка 101 · function

```
void boost::unordered::detail::foa::node_map_types::construct(A & al,element_type * p,Args &&...args)
```

AST с фрагментами · строки 101–118

```
103 Записывает в p->p значение boost::allocator_allocate(al, 1)
104 Операция — BOOST_TRY { auto address = boost::to_address(p->p); constructibility_checker::check( al, address, std::forward<Args>(args)...); boost::allocator_construct( al, address, std::forward<Args>(args)...)
```

<a id="sym-1764062"></a>

## boost::unordered::detail::foa::node_map_types::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/node_map_types.hpp, строка 120 · function

```
void boost::unordered::detail::foa::node_map_types::destroy(A & al,value_type * p)
```

Передаёт управление boost::allocator_destroy с аргументами al, p. Сам вызов записан как отдельная инструкция.

AST · строки 120–123

```
122 Вызывает boost::allocator_destroy(al, p)
```

<a id="sym-1764063"></a>

## boost::unordered::detail::foa::node_map_types::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/node_map_types.hpp, строка 125 · function

```
void boost::unordered::detail::foa::node_map_types::destroy(A & al,init_type * p)
```

Передаёт управление boost::allocator_destroy с аргументами al, p. Сам вызов записан как отдельная инструкция.

AST · строки 125–128

```
127 Вызывает boost::allocator_destroy(al, p)
```

<a id="sym-1764064"></a>

## boost::unordered::detail::foa::node_map_types::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/node_map_types.hpp, строка 130 · function

```
void boost::unordered::detail::foa::node_map_types::destroy(A & al,key_type * p)
```

Передаёт управление boost::allocator_destroy с аргументами al, p. Сам вызов записан как отдельная инструкция.

AST · строки 130–133

```
132 Вызывает boost::allocator_destroy(al, p)
```

<a id="sym-1764065"></a>

## boost::unordered::detail::foa::node_map_types::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/node_map_types.hpp, строка 136 · function

```
void boost::unordered::detail::foa::node_map_types::destroy(A & al,element_type * p)
```

AST · строки 136–142

```
138 Если (p->p)
139   Вызывает destroy(al, boost::to_address(p->p))
140   Вызывает boost::allocator_deallocate(al, p->p, 1)
```

<a id="sym-1764066"></a>

## boost::unordered::detail::foa::node_set_handle::node_set_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/node_set_handle.hpp, строка 32 · prototype

```
boost::unordered::detail::foa::node_set_handle::node_set_handle()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1764067"></a>

## boost::unordered::detail::foa::node_set_handle::node_set_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/node_set_handle.hpp, строка 33 · prototype

```
boost::unordered::detail::foa::node_set_handle::node_set_handle(node_set_handle && nh)
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1764068"></a>

## boost::unordered::detail::foa::node_set_handle::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/node_set_handle.hpp, строка 34 · prototype

```
node_set_handle & boost::unordered::detail::foa::node_set_handle::operator =(node_set_handle &&)
```

Явное объявление · строки 34–34

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1764069"></a>

## boost::unordered::detail::foa::node_set_handle::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/node_set_handle.hpp, строка 36 · function

```
value_type & boost::unordered::detail::foa::node_set_handle::value() const
```

Границы Ctags · строки 36–40

```
38 Вызывает BOOST_ASSERT(!this->empty())
39 Возвращает const_cast<value_type&>(this->data())
```

<a id="sym-1764070"></a>

## boost::unordered::detail::foa::node_set_types::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/node_set_types.hpp, строка 27 · function

```
Key const & boost::unordered::detail::foa::node_set_types::extract(value_type const & key)
```

Границы Ctags · строки 27–27

```
27 Возвращает key
```

<a id="sym-1764071"></a>

## boost::unordered::detail::foa::node_set_types::value_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/node_set_types.hpp, строка 34 · function

```
value_type & boost::unordered::detail::foa::node_set_types::value_from(element_type const & x)
```

Границы Ctags · строки 34–34

```
34 Возвращает *x.p
```

<a id="sym-1764072"></a>

## boost::unordered::detail::foa::node_set_types::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/node_set_types.hpp, строка 35 · function

```
Key const & boost::unordered::detail::foa::node_set_types::extract(element_type const & k)
```

Границы Ctags · строки 35–35

```
35 Возвращает *k.p
```

<a id="sym-1764073"></a>

## boost::unordered::detail::foa::node_set_types::move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/node_set_types.hpp, строка 36 · function

```
element_type && boost::unordered::detail::foa::node_set_types::move(element_type & x)
```

Возвращает результат std::move с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 36–36

```
36 Возвращает std::move(x)
```

<a id="sym-1764074"></a>

## boost::unordered::detail::foa::node_set_types::move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/node_set_types.hpp, строка 37 · function

```
value_type && boost::unordered::detail::foa::node_set_types::move(value_type & x)
```

Возвращает результат std::move с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 37–37

```
37 Возвращает std::move(x)
```

<a id="sym-1764075"></a>

## boost::unordered::detail::foa::node_set_types::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/node_set_types.hpp, строка 40 · function

```
void boost::unordered::detail::foa::node_set_types::construct(A & al,element_type * p,element_type const & copy)
```

AST · строки 40–44

```
43 Вызывает construct(al, p, detail::as_const(*copy.p))
```

<a id="sym-1764076"></a>

## boost::unordered::detail::foa::node_set_types::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/node_set_types.hpp, строка 47 · function

```
void boost::unordered::detail::foa::node_set_types::construct(Allocator &,element_type * p,element_type && x)
```

AST · строки 47–52

```
50 Записывает в p->p значение x.p
51 Записывает в x.p значение nullptr
```

<a id="sym-1764077"></a>

## boost::unordered::detail::foa::node_set_types::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/node_set_types.hpp, строка 55 · function

```
void boost::unordered::detail::foa::node_set_types::construct(A & al,value_type * p,Args &&...args)
```

AST · строки 55–59

```
57 Вызывает constructibility_checker::check(al, p, std::forward<Args>(args)...)
58 Вызывает boost::allocator_construct(al, p, std::forward<Args>(args)...)
```

<a id="sym-1764078"></a>

## boost::unordered::detail::foa::node_set_types::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/node_set_types.hpp, строка 62 · function

```
void boost::unordered::detail::foa::node_set_types::construct(A & al,element_type * p,Args &&...args)
```

AST с фрагментами · строки 62–79

```
64 Записывает в p->p значение boost::allocator_allocate(al, 1)
65 Операция — BOOST_TRY { auto address = boost::to_address(p->p); constructibility_checker::check( al, address, std::forward<Args>(args)...); boost::allocator_construct( al, address, std::forward<Args>(args)...)
```

<a id="sym-1764079"></a>

## boost::unordered::detail::foa::node_set_types::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/node_set_types.hpp, строка 81 · function

```
void boost::unordered::detail::foa::node_set_types::destroy(A & al,value_type * p)
```

Передаёт управление boost::allocator_destroy с аргументами al, p. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает boost::allocator_destroy(al, p)
```

<a id="sym-1764080"></a>

## boost::unordered::detail::foa::node_set_types::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/node_set_types.hpp, строка 87 · function

```
void boost::unordered::detail::foa::node_set_types::destroy(A & al,element_type * p)
```

AST · строки 87–93

```
89 Если (p->p)
90   Вызывает destroy(al, boost::to_address(p->p))
91   Вызывает boost::allocator_deallocate(al, p->p, 1)
```

<a id="sym-1764081"></a>

## boost::unordered::detail::foa::entry_trace::entry_trace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/reentrancy_check.hpp, строка 30 · function

```
boost::unordered::detail::foa::entry_trace::entry_trace(const void * px_)
```

AST · строки 30–36

```
30 Инициализирует — :px{px_}
32 Если (px)
33   Вызывает BOOST_ASSERT_MSG(!find(px),"reentrancy not allowed")
34   Записывает в header() значение this
```

<a id="sym-1764082"></a>

## boost::unordered::detail::foa::entry_trace::entry_trace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/reentrancy_check.hpp, строка 39 · prototype

```
boost::unordered::detail::foa::entry_trace::entry_trace(const entry_trace &)
```

Комментарий исходника

```
not used but VS in pre-C++17 mode needs to see it for RVO
```

<a id="sym-1764083"></a>

## boost::unordered::detail::foa::entry_trace::~entry_trace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/reentrancy_check.hpp, строка 41 · function

```
boost::unordered::detail::foa::entry_trace::~entry_trace()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 41–41

```
41 Вызывает clear()
```

<a id="sym-1764084"></a>

## boost::unordered::detail::foa::entry_trace::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/reentrancy_check.hpp, строка 43 · function

```
void boost::unordered::detail::foa::entry_trace::clear()
```

AST · строки 43–49

```
45 Если (px)
46   Записывает в header() значение next
47   Записывает в px значение nullptr
```

<a id="sym-1764085"></a>

## boost::unordered::detail::foa::entry_trace::header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/reentrancy_check.hpp, строка 52 · function

```
entry_trace * & boost::unordered::detail::foa::entry_trace::header()
```

Границы Ctags · строки 52–56

```
54 Объявляет — thread_local entry_trace *pe=nullptr;
55 Возвращает pe
```

<a id="sym-1764086"></a>

## boost::unordered::detail::foa::entry_trace::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/reentrancy_check.hpp, строка 58 · function

```
bool boost::unordered::detail::foa::entry_trace::find(const void * px)
```

AST · строки 58–64

```
60 Цикл — for(auto pe=header();pe;pe=pe->next)
61   Если (pe->px==px)
61     Возвращает true
63 Возвращает false
```

<a id="sym-1764087"></a>

## boost::unordered::detail::foa::reentrancy_checked::reentrancy_checked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/reentrancy_check.hpp, строка 74 · function

```
boost::unordered::detail::foa::reentrancy_checked::reentrancy_checked(const void * px,Args &&...args)
```

AST · строки 74–75

```
74 Инициализирует — : tr{px},lck{std::forward<Args>(args)...}
75 Пустое тело функции.
```

<a id="sym-1764088"></a>

## boost::unordered::detail::foa::reentrancy_checked::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/reentrancy_check.hpp, строка 77 · function

```
void boost::unordered::detail::foa::reentrancy_checked::unlock()
```

AST · строки 77–81

```
79 Вызывает lck.unlock()
80 Вызывает tr.clear()
```

<a id="sym-1764089"></a>

## boost::unordered::detail::foa::reentrancy_bichecked::reentrancy_bichecked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/reentrancy_check.hpp, строка 91 · function

```
boost::unordered::detail::foa::reentrancy_bichecked::reentrancy_bichecked(const void * px,const void * py,Args &&...args)
```

AST · строки 91–92

```
91 Инициализирует — : tr1{px},tr2{py!=px?py:nullptr},lck{std::forward<Args>(args)...}
92 Пустое тело функции.
```

<a id="sym-1764090"></a>

## boost::unordered::detail::foa::reentrancy_bichecked::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/reentrancy_check.hpp, строка 94 · function

```
void boost::unordered::detail::foa::reentrancy_bichecked::unlock()
```

AST · строки 94–99

```
96 Вызывает lck.unlock()
97 Вызывает tr2.clear()
98 Вызывает tr1.clear()
```

<a id="sym-1764091"></a>

## boost::unordered::detail::foa::rw_spinlock::yield

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/rw_spinlock.hpp, строка 36 · function

```
void boost::unordered::detail::foa::rw_spinlock::yield(unsigned k)
```

AST · строки 36–70

```
38 Объявляет — unsigned const sleep_every = 1024;
40 Обновляет k операцией %= с sleep_every
42 Если ( k < 5 )
49   Объявляет — unsigned const pause_count = 1u << k;
51   Цикл — for( unsigned i = 0; i < pause_count; ++i )
53     Вызывает boost::core::sp_thread_pause()
56 Иначе
56   Если ( k < sleep_every - 1 )
61     Вызывает boost::core::sp_thread_yield()
63   Иначе
68     Вызывает boost::core::sp_thread_sleep()
```

<a id="sym-1764092"></a>

## boost::unordered::detail::foa::rw_spinlock::try_lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/rw_spinlock.hpp, строка 74 · function

```
bool boost::unordered::detail::foa::rw_spinlock::try_lock_shared()
```

AST · строки 74–86

```
76 Объявляет — std::uint32_t st = state_.load( std::memory_order_relaxed );
78 Если ( st >= reader_lock_count_mask )
81   Возвращает false
84 Объявляет — std::uint32_t newst = st + 1;
85 Возвращает state_.compare_exchange_strong( st, newst, std::memory_order_acquire, std::memory_order_relaxed )
```

<a id="sym-1764093"></a>

## boost::unordered::detail::foa::rw_spinlock::lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/rw_spinlock.hpp, строка 88 · function

```
void boost::unordered::detail::foa::rw_spinlock::lock_shared()
```

AST · строки 88–102

```
90 Цикл — for( unsigned k = 0; ; ++k )
92   Объявляет — std::uint32_t st = state_.load( std::memory_order_relaxed );
94   Если ( st < reader_lock_count_mask )
96     Объявляет — std::uint32_t newst = st + 1;
97     Если ( state_.compare_exchange_weak( st, newst, std::memory_order_acquire, std::memory_order_relaxed ) )
97       Завершает вызов без значения
100   Вызывает yield( k )
```

<a id="sym-1764094"></a>

## boost::unordered::detail::foa::rw_spinlock::unlock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/rw_spinlock.hpp, строка 104 · function

```
void boost::unordered::detail::foa::rw_spinlock::unlock_shared()
```

Передаёт управление state_.fetch_sub с аргументами  1, std::memory_order_release . Сам вызов записан как отдельная инструкция.

AST · строки 104–112

```
108 Вызывает state_.fetch_sub( 1, std::memory_order_release )
```

<a id="sym-1764095"></a>

## boost::unordered::detail::foa::rw_spinlock::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/rw_spinlock.hpp, строка 114 · function

```
bool boost::unordered::detail::foa::rw_spinlock::try_lock()
```

AST · строки 114–132

```
116 Объявляет — std::uint32_t st = state_.load( std::memory_order_relaxed );
118 Если ( st & locked_exclusive_mask )
121   Возвращает false
124 Если ( st & reader_lock_count_mask )
127   Возвращает false
130 Объявляет — std::uint32_t newst = locked_exclusive_mask;
131 Возвращает state_.compare_exchange_strong( st, newst, std::memory_order_acquire, std::memory_order_relaxed )
```

<a id="sym-1764096"></a>

## boost::unordered::detail::foa::rw_spinlock::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/rw_spinlock.hpp, строка 134 · function

```
void boost::unordered::detail::foa::rw_spinlock::lock()
```

AST · строки 134–165

```
136 Цикл — for( unsigned k = 0; ; ++k )
138   Объявляет — std::uint32_t st = state_.load( std::memory_order_relaxed );
140   Если ( st & locked_exclusive_mask )
144   Иначе
144     Если ( ( st & reader_lock_count_mask ) == 0 )
148       Объявляет — std::uint32_t newst = locked_exclusive_mask;
149       Если ( state_.compare_exchange_weak( st, newst, std::memory_order_acquire, std::memory_order_relaxed ) )
149         Завершает вызов без значения
151     Иначе
151       Если ( st & writer_pending_mask )
155       Иначе
159         Объявляет — std::uint32_t newst = st | writer_pending_mask;
160         Вызывает state_.compare_exchange_weak( st, newst, std::memory_order_relaxed, std::memory_order_relaxed )
163   Вызывает yield( k )
```

<a id="sym-1764097"></a>

## boost::unordered::detail::foa::rw_spinlock::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/rw_spinlock.hpp, строка 167 · function

```
void boost::unordered::detail::foa::rw_spinlock::unlock()
```

Передаёт управление state_.store с аргументами  0, std::memory_order_release . Сам вызов записан как отдельная инструкция.

AST · строки 167–171

```
170 Вызывает state_.store( 0, std::memory_order_release )
```

<a id="sym-1764098"></a>

## boost::unordered::detail::foa::plain_integral::operator Integral

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 39 · function

```
boost::unordered::detail::foa::plain_integral::operator Integral() const
```

Границы Ctags · строки 39–39

```
39 Возвращает n
```

<a id="sym-1764099"></a>

## boost::unordered::detail::foa::plain_integral::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 40 · function

```
void boost::unordered::detail::foa::plain_integral::operator =(Integral m)
```

Выполняет присваивание n из m. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 40–40

```
40 Записывает в n значение m
```

<a id="sym-1764100"></a>

## boost::unordered::detail::foa::plain_integral::operator |=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 43 · function

```
void boost::unordered::detail::foa::plain_integral::operator |=(Integral m)
```

AST · строки 43–43

```
43 Записывает в n значение static_cast<Integral>(n|m)
```

<a id="sym-1764101"></a>

## boost::unordered::detail::foa::plain_integral::operator &=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 44 · function

```
void boost::unordered::detail::foa::plain_integral::operator &=(Integral m)
```

AST · строки 44–44

```
44 Записывает в n значение static_cast<Integral>(n&m)
```

<a id="sym-1764102"></a>

## boost::unordered::detail::foa::plain_integral::operator |=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 46 · function

```
void boost::unordered::detail::foa::plain_integral::operator |=(Integral m)
```

AST · строки 46–46

```
46 Обновляет n операцией |= с m
```

<a id="sym-1764103"></a>

## boost::unordered::detail::foa::plain_integral::operator &=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 47 · function

```
void boost::unordered::detail::foa::plain_integral::operator &=(Integral m)
```

AST · строки 47–47

```
47 Обновляет n операцией &= с m
```

<a id="sym-1764104"></a>

## boost::unordered::detail::foa::table_iterator::table_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 111 · function

```
boost::unordered::detail::foa::table_iterator::table_iterator()
```

AST · строки 111–111

```
111 Инициализирует — :pc_{nullptr},p_{nullptr}
111 Пустое тело функции.
```

<a id="sym-1764105"></a>

## boost::unordered::detail::foa::table_iterator::table_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 113 · function

```
boost::unordered::detail::foa::table_iterator::table_iterator(const table_iterator<TypePolicy,GroupPtr,Const2> & x)
```

AST · строки 113–114

```
113 Инициализирует — : pc_{x.pc_},p_{x.p_}
114 Пустое тело функции.
```

<a id="sym-1764106"></a>

## boost::unordered::detail::foa::table_iterator::table_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 115 · function

```
boost::unordered::detail::foa::table_iterator::table_iterator(const_iterator_cast_tag,const table_iterator<TypePolicy,GroupPtr,true> & x)
```

AST · строки 115–117

```
116 Инициализирует — : pc_{x.pc_},p_{x.p_}
117 Пустое тело функции.
```

<a id="sym-1764107"></a>

## boost::unordered::detail::foa::table_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 119 · function

```
reference boost::unordered::detail::foa::table_iterator::operator *() const
```

AST · строки 119–120

```
120 Возвращает type_policy::value_from(*p())
```

<a id="sym-1764108"></a>

## boost::unordered::detail::foa::table_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 121 · function

```
pointer boost::unordered::detail::foa::table_iterator::operator ->() const
```

AST · строки 121–122

```
122 Возвращает std::addressof(type_policy::value_from(*p()))
```

<a id="sym-1764109"></a>

## boost::unordered::detail::foa::table_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 123 · function

```
table_iterator & boost::unordered::detail::foa::table_iterator::operator ++()
```

Границы Ctags · строки 123–123

```
123 Вызывает increment()
123 Возвращает *this
```

<a id="sym-1764110"></a>

## boost::unordered::detail::foa::table_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 124 · function

```
table_iterator boost::unordered::detail::foa::table_iterator::operator ++(int)
```

AST · строки 124–125

```
125 Объявляет — auto x=*this;
125 Вызывает increment()
125 Возвращает x
```

<a id="sym-1764111"></a>

## boost::unordered::detail::foa::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 126 · function

```
bool boost::unordered::detail::foa::operator ==(const table_iterator & x,const table_iterator & y)
```

AST · строки 126–128

```
128 Возвращает x.p()==y.p()
```

<a id="sym-1764112"></a>

## boost::unordered::detail::foa::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 129 · function

```
bool boost::unordered::detail::foa::operator !=(const table_iterator & x,const table_iterator & y)
```

AST · строки 129–131

```
131 Возвращает !(x==y)
```

<a id="sym-1764113"></a>

## boost::unordered::detail::foa::table_iterator::table_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 138 · function

```
boost::unordered::detail::foa::table_iterator::table_iterator(group_type * pg,std::size_t n,const table_element_type * ptet)
```

AST · строки 138–142

```
138 Инициализирует — : pc_{to_pointer<char_pointer>( reinterpret_cast<unsigned char*>(const_cast<group_type*>(pg))+n)}, p_{to_pointer<table_element_pointer>(const_cast<table_element_type*>(ptet))}
142 Пустое тело функции.
```

<a id="sym-1764114"></a>

## boost::unordered::detail::foa::table_iterator::pc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 144 · function

```
unsigned char * boost::unordered::detail::foa::table_iterator::pc() const
```

Возвращает результат boost::to_address с аргументами pc_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–144

```
144 Возвращает boost::to_address(pc_)
```

<a id="sym-1764115"></a>

## boost::unordered::detail::foa::table_iterator::p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 145 · function

```
table_element_type * boost::unordered::detail::foa::table_iterator::p() const
```

Возвращает результат boost::to_address с аргументами p_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–145

```
145 Возвращает boost::to_address(p_)
```

<a id="sym-1764116"></a>

## boost::unordered::detail::foa::table_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 147 · function

```
void boost::unordered::detail::foa::table_iterator::increment()
```

AST · строки 147–151

```
149 Вызывает BOOST_ASSERT(p()!=nullptr)
150 Вызывает increment(std::integral_constant<bool,regular_layout>{})
```

<a id="sym-1764117"></a>

## boost::unordered::detail::foa::table_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 153 · function

```
void boost::unordered::detail::foa::table_iterator::increment(std::true_type)
```

AST · строки 153–186

```
155 Операция — using diff_type= typename boost::pointer_traits<char_pointer>::difference_type;
158 Цикл — for(;;)
159   Операция — ++p_
160   Если (reinterpret_cast<uintptr_t>(pc())%sizeof(group_type)==N-1)
161     Обновляет pc_ операцией += с static_cast<diff_type>(sizeof(group_type)-(N-1))
162     Выходит из ближайшего цикла или switch — break;
164   Операция — ++pc_
165   Если (!group_type::is_occupied(pc()))
165     Переходит к следующей итерации — continue;
166   Если (BOOST_UNLIKELY(group_type::is_sentinel(pc())))
166     Записывает в p_ значение nullptr
167   Завершает вызов без значения
170 Цикл — for(;;)
171   Объявляет — int mask=reinterpret_cast<group_type*>(pc())->match_occupied();
172   Если (mask!=0)
173     Объявляет — auto n=unchecked_countr_zero(mask);
174     Если (BOOST_UNLIKELY(reinterpret_cast<group_type*>(pc())->is_sentinel(n)))
175       Записывает в p_ значение nullptr
177     Иначе
178       Обновляет pc_ операцией += с static_cast<diff_type>(n)
179       Обновляет p_ операцией += с static_cast<diff_type>(n)
181     Завершает вызов без значения
183   Обновляет pc_ операцией += с static_cast<diff_type>(sizeof(group_type))
184   Обновляет p_ операцией += с static_cast<diff_type>(N)
```

<a id="sym-1764118"></a>

## boost::unordered::detail::foa::table_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 188 · function

```
void boost::unordered::detail::foa::table_iterator::increment(std::false_type)
```

AST · строки 188–215

```
190 Операция — using diff_type= typename boost::pointer_traits<char_pointer>::difference_type;
193 Объявляет — std::size_t n0=reinterpret_cast<uintptr_t>(pc())%sizeof(group_type);
194 Обновляет pc_ операцией -= с static_cast<diff_type>(n0)
196 Объявляет — int mask=( reinterpret_cast<group_type*>(pc())->match_occupied()>>(n0+1))<<(n0+1);
198 Если (!mask)
199   Тело цикла — do
200     Обновляет pc_ операцией += с sizeof(group_type)
201     Обновляет p_ операцией += с N
199   Условие продолжения — ((mask=reinterpret_cast<group_type*>(pc())->match_occupied())==0)
206 Объявляет — auto n=unchecked_countr_zero(mask);
207 Если (BOOST_UNLIKELY(reinterpret_cast<group_type*>(pc())->is_sentinel(n)))
208   Записывает в p_ значение nullptr
210 Иначе
211   Обновляет pc_ операцией += с static_cast<diff_type>(n)
212   Обновляет p_ операцией -= с static_cast<diff_type>(n0)
213   Обновляет p_ операцией += с static_cast<diff_type>(n)
```

<a id="sym-1764119"></a>

## boost::unordered::detail::foa::serialization_track

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 218 · function

```
void boost::unordered::detail::foa::serialization_track(Archive & ar,const table_iterator & x)
```

AST · строки 218–224

```
220 Если (x.p())
221   Вызывает track_address(ar,x.pc_)
222   Вызывает track_address(ar,x.p_)
```

<a id="sym-1764120"></a>

## boost::unordered::detail::foa::table_iterator::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 229 · function

```
void boost::unordered::detail::foa::table_iterator::serialize(Archive & ar,unsigned int)
```

AST · строки 229–234

```
231 Если (!p())
231   Записывает в pc_ значение nullptr
232 Вызывает serialize_tracked_address(ar,pc_)
233 Вызывает serialize_tracked_address(ar,p_)
```

<a id="sym-1764121"></a>

## boost::unordered::detail::foa::table_erase_return_type::table_erase_return_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 255 · prototype

```
boost::unordered::detail::foa::table_erase_return_type::table_erase_return_type(const table_erase_return_type &)
```

Комментарий исходника

```
can't delete it because VS in pre-C++17 mode needs to see it for RVO
```

<a id="sym-1764122"></a>

## boost::unordered::detail::foa::table_erase_return_type::operator iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 257 · function

```
boost::unordered::detail::foa::table_erase_return_type::operator iterator() const
```

Границы Ctags · строки 257–262

```
259 Объявляет — auto it=pos;
260 Вызывает it.increment()
261 Возвращает iterator(const_iterator_cast_tag{},it)
```

<a id="sym-1764123"></a>

## boost::unordered::detail::foa::table_erase_return_type::operator const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 268 · function

```
boost::unordered::detail::foa::table_erase_return_type::operator const_iterator() const
```

Границы Ctags с фрагментами · строки 268–268

```
268 Возвращает this->operator iterator()
```

<a id="sym-1764124"></a>

## boost::unordered::detail::foa::table_erase_return_type::table_erase_return_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 273 · function

```
boost::unordered::detail::foa::table_erase_return_type::table_erase_return_type(const_iterator pos_)
```

AST · строки 273–273

```
273 Инициализирует — :pos{pos_}
273 Пустое тело функции.
```

<a id="sym-1764125"></a>

## boost::unordered::detail::foa::table_erase_return_type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 274 · prototype

```
table_erase_return_type & boost::unordered::detail::foa::table_erase_return_type::operator =(const table_erase_return_type &)
```

Явное объявление · строки 274–274

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1764126"></a>

## boost::unordered::detail::foa::table::table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 368 · function

```
boost::unordered::detail::foa::table::table(std::size_t n=default_bucket_count,const Hash & h_=Hash (),const Pred & pred_=Pred (),const Allocator & al_=Allocator ())
```

AST · строки 368–372

```
370 Инициализирует — : super{n,h_,pred_,al_}
372 Пустое тело функции.
```

<a id="sym-1764127"></a>

## boost::unordered::detail::foa::table::table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 374 · prototype

```
boost::unordered::detail::foa::table::table(const table & x)
```

Явное объявление · строки 374–374

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1764128"></a>

## boost::unordered::detail::foa::table::table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 375 · prototype

```
boost::unordered::detail::foa::table::table(table && x)
```

Явное объявление · строки 375–375

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1764129"></a>

## boost::unordered::detail::foa::table::table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 376 · function

```
boost::unordered::detail::foa::table::table(const table & x,const Allocator & al_)
```

AST · строки 376–376

```
376 Инициализирует — :super{x,al_}
376 Пустое тело функции.
```

<a id="sym-1764130"></a>

## boost::unordered::detail::foa::table::table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 377 · function

```
boost::unordered::detail::foa::table::table(table && x,const Allocator & al_)
```

AST · строки 377–377

```
377 Инициализирует — :super{std::move(x),al_}
377 Пустое тело функции.
```

<a id="sym-1764131"></a>

## boost::unordered::detail::foa::table::table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 378 · function

```
boost::unordered::detail::foa::table::table(compatible_concurrent_table && x)
```

AST · строки 378–379

```
378 Инициализирует — : table(std::move(x),x.exclusive_access())
379 Пустое тело функции.
```

<a id="sym-1764132"></a>

## boost::unordered::detail::foa::table::~table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 380 · prototype

```
boost::unordered::detail::foa::table::~table()
```

Явное объявление · строки 380–380

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1764133"></a>

## boost::unordered::detail::foa::table::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 382 · prototype

```
table & boost::unordered::detail::foa::table::operator =(const table & x)
```

Явное объявление · строки 382–382

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1764134"></a>

## boost::unordered::detail::foa::table::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 383 · prototype

```
table & boost::unordered::detail::foa::table::operator =(table && x)
```

Явное объявление · строки 383–383

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1764135"></a>

## boost::unordered::detail::foa::table::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 387 · function

```
iterator boost::unordered::detail::foa::table::begin()
```

AST · строки 387–393

```
389 Объявляет — iterator it{this->arrays.groups(),0,this->arrays.elements()};
390 Если (this->arrays.elements()&& !(this->arrays.groups()[0].match_occupied()&0x1))
391   Операция — ++it
392 Возвращает it
```

<a id="sym-1764136"></a>

## boost::unordered::detail::foa::table::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 395 · function

```
const_iterator boost::unordered::detail::foa::table::begin() const
```

AST · строки 395–396

```
396 Возвращает const_cast<table*>(this)->begin()
```

<a id="sym-1764137"></a>

## boost::unordered::detail::foa::table::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 397 · function

```
iterator boost::unordered::detail::foa::table::end()
```

AST · строки 397–397

```
397 Возвращает {}
```

<a id="sym-1764138"></a>

## boost::unordered::detail::foa::table::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 398 · function

```
const_iterator boost::unordered::detail::foa::table::end() const
```

AST · строки 398–398

```
398 Возвращает const_cast<table*>(this)->end()
```

<a id="sym-1764139"></a>

## boost::unordered::detail::foa::table::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 399 · function

```
const_iterator boost::unordered::detail::foa::table::cbegin() const
```

Возвращает результат begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 399–399

```
399 Возвращает begin()
```

<a id="sym-1764140"></a>

## boost::unordered::detail::foa::table::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 400 · function

```
const_iterator boost::unordered::detail::foa::table::cend() const
```

Возвращает результат end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 400–400

```
400 Возвращает end()
```

<a id="sym-1764141"></a>

## boost::unordered::detail::foa::table::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 407 · function

```
BOOST_FORCEINLINE std::pair<iterator,bool> boost::unordered::detail::foa::table::emplace(Args &&...args)
```

Границы Ctags · строки 407–412

```
409 Объявляет — alloc_cted_insert_type<type_policy,Allocator,Args...> x( this->al(),std::forward<Args>(args)...);
411 Возвращает emplace_impl(type_policy::move(x.value()))
```

<a id="sym-1764142"></a>

## boost::unordered::detail::foa::table::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 419 · function

```
BOOST_FORCEINLINE typename std::enable_if<detail::is_similar_to_any<T,value_type,init_type>::value,std::pair<iterator,bool>>::type boost::unordered::detail::foa::table::emplace(T && x)
```

AST · строки 419–422

```
421 Возвращает emplace_impl(std::forward<T>(x))
```

<a id="sym-1764143"></a>

## boost::unordered::detail::foa::table::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 429 · function

```
BOOST_FORCEINLINE typename std::enable_if<is_emplace_kv_able<table,K>::value,std::pair<iterator,bool>>::type boost::unordered::detail::foa::table::emplace(K && k,V && v)
```

AST · строки 429–435

```
431 Объявляет — alloc_cted_or_fwded_key_type<type_policy, Allocator, K&&> x( this->al(), std::forward<K>(k));
433 Возвращает emplace_impl( try_emplace_args_t{}, x.move_or_fwd(), std::forward<V>(v))
```

<a id="sym-1764144"></a>

## boost::unordered::detail::foa::table::try_emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 438 · function

```
BOOST_FORCEINLINE std::pair<iterator,bool> boost::unordered::detail::foa::table::try_emplace(Key && x,Args &&...args)
```

Границы Ctags · строки 438–443

```
441 Возвращает emplace_impl( try_emplace_args_t{},std::forward<Key>(x),std::forward<Args>(args)...)
```

<a id="sym-1764145"></a>

## boost::unordered::detail::foa::table::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 446 · function

```
BOOST_FORCEINLINE std::pair<iterator,bool> boost::unordered::detail::foa::table::insert(const init_type & x)
```

Возвращает результат emplace_impl с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 446–446

```
446 Возвращает emplace_impl(x)
```

<a id="sym-1764146"></a>

## boost::unordered::detail::foa::table::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 449 · function

```
BOOST_FORCEINLINE std::pair<iterator,bool> boost::unordered::detail::foa::table::insert(init_type && x)
```

AST · строки 449–449

```
449 Возвращает emplace_impl(std::move(x))
```

<a id="sym-1764147"></a>

## boost::unordered::detail::foa::table::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 455 · function

```
BOOST_FORCEINLINE std::pair<iterator,bool> boost::unordered::detail::foa::table::insert(const value_type & x)
```

Возвращает результат emplace_impl с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 455–455

```
455 Возвращает emplace_impl(x)
```

<a id="sym-1764148"></a>

## boost::unordered::detail::foa::table::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 459 · function

```
BOOST_FORCEINLINE std::pair<iterator,bool> boost::unordered::detail::foa::table::insert(value_type && x)
```

AST · строки 459–459

```
459 Возвращает emplace_impl(std::move(x))
```

<a id="sym-1764149"></a>

## boost::unordered::detail::foa::table::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 467 · function

```
BOOST_FORCEINLINE typename std::enable_if<!std::is_same<T,value_type>::value,std::pair<iterator,bool>>::type boost::unordered::detail::foa::table::insert(element_type && x)
```

AST · строки 467–467

```
467 Возвращает emplace_impl(std::move(x))
```

<a id="sym-1764150"></a>

## boost::unordered::detail::foa::table::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 474 · function

```
erase_return_type boost::unordered::detail::foa::table::erase(iterator pos)
```

AST · строки 474–475

```
475 Возвращает erase(const_iterator(pos))
```

<a id="sym-1764151"></a>

## boost::unordered::detail::foa::table::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 478 · function

```
BOOST_FORCEINLINE erase_return_type boost::unordered::detail::foa::table::erase(const_iterator pos)
```

AST · строки 478–482

```
480 Вызывает super::erase(pos.pc(),pos.p())
481 Возвращает {pos}
```

<a id="sym-1764152"></a>

## boost::unordered::detail::foa::table::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 486 · function

```
boost::unordered::detail::foa::table::erase(Key && x)
```

AST · строки 486–496

```
490 Объявляет — auto it=find(x);
491 Если (it!=end())
492   Вызывает erase(it)
493   Возвращает 1
495 Иначе
495   Возвращает 0
```

<a id="sym-1764153"></a>

## boost::unordered::detail::foa::table::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 498 · function

```
void boost::unordered::detail::foa::table::swap(table & x)
```

Передаёт управление super::swap с аргументами x. Сам вызов записан как отдельная инструкция.

AST · строки 498–502

```
501 Вызывает super::swap(x)
```

<a id="sym-1764154"></a>

## boost::unordered::detail::foa::table::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 506 · function

```
element_type boost::unordered::detail::foa::table::extract(const_iterator pos)
```

AST · строки 506–512

```
508 Вызывает BOOST_ASSERT(pos!=end())
509 Объявляет — erase_on_exit e{*this,pos};
510 Операция — (void)e
511 Возвращает std::move(*pos.p())
```

<a id="sym-1764155"></a>

## boost::unordered::detail::foa::table::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 516 · function

```
void boost::unordered::detail::foa::table::merge(table<TypePolicy,Hash2,Pred2,Allocator> & x)
```

AST · строки 516–522

```
518 Вызывает x.for_all_elements([&,this](group_type* pg,unsigned int n,element_type* p){ erase_on_exit e{x,{pg,n,p}}; if(!emplace_impl(type_policy::move(*p)).second)e.rollback(); })
```

<a id="sym-1764156"></a>

## boost::unordered::detail::foa::table::merge::__anon398db4660102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 518 · function

```
boost::unordered::detail::foa::table::merge::__anon398db4660102(group_type* pg,unsigned int n,element_type* p)
```

Лямбда AST · строки 518–521

```
518 Захват лямбды — [&,this]
519 Объявляет — erase_on_exit e{x,{pg,n,p}};
520 Если (!emplace_impl(type_policy::move(*p)).second)
520   Вызывает e.rollback()
```

<a id="sym-1764157"></a>

## boost::unordered::detail::foa::table::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 525 · function

```
void boost::unordered::detail::foa::table::merge(table<TypePolicy,Hash2,Pred2,Allocator> && x)
```

Передаёт управление merge с аргументами x. Сам вызов записан как отдельная инструкция.

AST · строки 525–525

```
525 Вызывает merge(x)
```

<a id="sym-1764158"></a>

## boost::unordered::detail::foa::table::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 531 · function

```
BOOST_FORCEINLINE iterator boost::unordered::detail::foa::table::find(const Key & x)
```

AST · строки 531–534

```
533 Возвращает make_iterator(super::find(x))
```

<a id="sym-1764159"></a>

## boost::unordered::detail::foa::table::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 537 · function

```
BOOST_FORCEINLINE const_iterator boost::unordered::detail::foa::table::find(const Key & x) const
```

AST · строки 537–540

```
539 Возвращает const_cast<table*>(this)->find(x)
```

<a id="sym-1764160"></a>

## boost::unordered::detail::foa::erase_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 555 · function

```
std::size_t boost::unordered::detail::foa::erase_if(table & x,Predicate & pr)
```

Границы Ctags · строки 555–571

```
557 Операция — using value_reference=typename std::conditional< std::is_same<key_type,value_type>::value, const_reference, reference >::type;
563 Объявляет — std::size_t s=x.size();
564 Вызывает x.for_all_elements( [&](group_type* pg,unsigned int n,element_type* p){ if(pr(const_cast<value_reference>(type_policy::value_from(*p)))){ x.super::erase(pg,n,p); } })
570 Возвращает std::size_t(s-x.size())
```

<a id="sym-1764161"></a>

## boost::unordered::detail::foa::table::erase_if::__anon398db4660202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 565 · function

```
boost::unordered::detail::foa::table::erase_if::__anon398db4660202(group_type* pg,unsigned int n,element_type* p)
```

Лямбда AST · строки 565–569

```
565 Захват лямбды — [&]
566 Если (pr(const_cast<value_reference>(type_policy::value_from(*p))))
567   Вызывает x.super::erase(pg,n,p)
```

<a id="sym-1764162"></a>

## boost::unordered::detail::foa::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 573 · function

```
bool boost::unordered::detail::foa::operator ==(const table & x,const table & y)
```

AST · строки 573–576

```
575 Возвращает static_cast<const super&>(x)==static_cast<const super&>(y)
```

<a id="sym-1764163"></a>

## boost::unordered::detail::foa::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 578 · function

```
bool boost::unordered::detail::foa::operator !=(const table & x,const table & y)
```

AST · строки 578–578

```
578 Возвращает !(x==y)
```

<a id="sym-1764164"></a>

## boost::unordered::detail::foa::table::__anon398db4660302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 585 · function

```
boost::unordered::detail::foa::table::__anon398db4660302
```

Лямбда AST · строки 585–589

```
585 Захват лямбды — [&x]
585 Возвращает arrays_type{ x.arrays.groups_size_index,x.arrays.groups_size_mask, to_pointer<group_type_pointer>( reinterpret_cast<group_type*>(x.arrays.groups())), x.arrays.elements_}
```

<a id="sym-1764165"></a>

## boost::unordered::detail::foa::table::table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 582 · function

```
boost::unordered::detail::foa::table::table(compatible_concurrent_table && x,arrays_holder<ArraysType,Allocator> && ah)
```

AST · строки 582–597

```
582 Инициализирует — : super{ std::move(x.h()),std::move(x.pred()),std::move(x.al()), [&x]{return arrays_type{ x.arrays.groups_size_index,x.arrays.groups_size_mask, to_pointer<group_type_pointer>( reinterpret_cast<group_type*>(x.arrays.groups())), x.arrays.elements_};}, size_ctrl_type{x.size_ctrl.ml,x.size_ctrl.size}}
592 Вызывает compatible_concurrent_table::arrays_type::delete_group_access(x.al(),x.arrays)
593 Записывает в x.arrays значение ah.release()
594 Записывает в x.size_ctrl.ml значение x.initial_max_load()
595 Записывает в x.size_ctrl.size значение 0
596 Вызывает BOOST_UNORDERED_SWAP_STATS(this->cstats,x.cstats)
```

<a id="sym-1764166"></a>

## boost::unordered::detail::foa::table::table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 600 · function

```
boost::unordered::detail::foa::table::table(compatible_concurrent_table && x,ExclusiveLockGuard)
```

AST · строки 600–602

```
600 Инициализирует — : table(std::move(x),x.make_empty_arrays())
602 Пустое тело функции.
```

<a id="sym-1764167"></a>

## boost::unordered::detail::foa::table::erase_on_exit::erase_on_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 606 · function

```
boost::unordered::detail::foa::table::erase_on_exit::erase_on_exit(table & x_,const_iterator it_)
```

AST · строки 606–606

```
606 Инициализирует — :x(x_),it(it_)
606 Пустое тело функции.
```

<a id="sym-1764168"></a>

## boost::unordered::detail::foa::table::erase_on_exit::~erase_on_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 607 · function

```
boost::unordered::detail::foa::table::erase_on_exit::~erase_on_exit()
```

AST · строки 607–607

```
607 Если (!rollback_)
607   Вызывает x.erase(it)
```

<a id="sym-1764169"></a>

## boost::unordered::detail::foa::table::erase_on_exit::rollback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 609 · function

```
void boost::unordered::detail::foa::table::erase_on_exit::rollback()
```

Выполняет присваивание rollback_ из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 609–609

```
609 Записывает в rollback_ значение true
```

<a id="sym-1764170"></a>

## boost::unordered::detail::foa::table::make_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 616 · function

```
iterator boost::unordered::detail::foa::table::make_iterator(const locator & l)
```

AST · строки 616–619

```
618 Возвращает {l.pg,l.n,l.p}
```

<a id="sym-1764171"></a>

## boost::unordered::detail::foa::table::emplace_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/table.hpp, строка 622 · function

```
BOOST_FORCEINLINE std::pair<iterator,bool> boost::unordered::detail::foa::table::emplace_impl(Args &&...args)
```

Границы Ctags · строки 622–647

```
624 Объявляет — const auto &k=this->key_from(std::forward<Args>(args)...);
625 Объявляет — auto hash=this->hash_for(k);
626 Объявляет — auto pos0=this->position_for(hash);
627 Объявляет — auto loc=super::find(k,pos0,hash);
629 Если (loc)
630   Возвращает {make_iterator(loc),false}
632 Если (BOOST_LIKELY(this->size_ctrl.size<this->size_ctrl.ml))
633   Возвращает { make_iterator( this->unchecked_emplace_at(pos0,hash,std::forward<Args>(args)...)), true }
639 Иначе
640   Возвращает { make_iterator( this->unchecked_emplace_with_rehash( hash,std::forward<Args>(args)...)), true }
```

<a id="sym-1764172"></a>

## boost::unordered::detail::foa::tuple_rotate_right_aux

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/tuple_rotate_right.hpp, строка 30 · function

```
tuple_rotate_right_return_type<Offset,Tuple> boost::unordered::detail::foa::tuple_rotate_right_aux(mp11::index_sequence<Is...>,Tuple && x)
```

AST · строки 30–35

```
32 Возвращает tuple_rotate_right_return_type<Offset,Tuple>{ std::get<(Is+sizeof...(Is)-Offset)%sizeof...(Is)>( std::forward<Tuple>(x))...}
```

<a id="sym-1764173"></a>

## boost::unordered::detail::foa::tuple_rotate_right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/tuple_rotate_right.hpp, строка 38 · function

```
tuple_rotate_right_return_type<Offset,Tuple> boost::unordered::detail::foa::tuple_rotate_right(Tuple && x)
```

AST · строки 38–46

```
40 Операция — using RawTuple=typename std::remove_cv< typename std::remove_reference<Tuple>::type>::type;
43 Возвращает tuple_rotate_right_aux<Offset>( mp11::make_index_sequence<std::tuple_size<RawTuple>::value>{}, std::forward<Tuple>(x))
```

<a id="sym-1764174"></a>

## boost::unordered::detail::foa::map_types_constructibility::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/types_constructibility.hpp, строка 68 · function

```
void boost::unordered::detail::foa::map_types_constructibility::check(A &,X *,Args &&...)
```

AST · строки 68–71

```
69 Пустое тело функции.
```

<a id="sym-1764175"></a>

## boost::unordered::detail::foa::map_types_constructibility::check_key_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/types_constructibility.hpp, строка 73 · function

```
void boost::unordered::detail::foa::map_types_constructibility::check_key_type()
```

AST · строки 73–76

```
75 Операция — (void)check_key_type_t<key_type, Args...>{}
```

<a id="sym-1764176"></a>

## boost::unordered::detail::foa::map_types_constructibility::check_mapped_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/types_constructibility.hpp, строка 77 · function

```
void boost::unordered::detail::foa::map_types_constructibility::check_mapped_type()
```

AST · строки 77–80

```
79 Операция — (void)check_mapped_type_t<mapped_type, Args...>{}
```

<a id="sym-1764177"></a>

## boost::unordered::detail::foa::map_types_constructibility::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/types_constructibility.hpp, строка 83 · function

```
void boost::unordered::detail::foa::map_types_constructibility::check(std::allocator<value_type> &,key_type *,Arg &&)
```

AST · строки 83–86

```
85 Вызывает check_key_type<Arg&&>()
```

<a id="sym-1764178"></a>

## boost::unordered::detail::foa::map_types_constructibility::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/types_constructibility.hpp, строка 89 · function

```
void boost::unordered::detail::foa::map_types_constructibility::check(std::allocator<value_type> &,value_type *,Arg1 &&,Arg2 &&)
```

AST · строки 89–94

```
92 Вызывает check_key_type<Arg1&&>()
93 Вызывает check_mapped_type<Arg2&&>()
```

<a id="sym-1764179"></a>

## boost::unordered::detail::foa::map_types_constructibility::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/types_constructibility.hpp, строка 96 · function

```
void boost::unordered::detail::foa::map_types_constructibility::check(std::allocator<value_type> &,value_type *,const std::pair<Arg1,Arg2> &)
```

AST · строки 96–101

```
99 Вызывает check_key_type<const Arg1&>()
100 Вызывает check_mapped_type<const Arg2&>()
```

<a id="sym-1764180"></a>

## boost::unordered::detail::foa::map_types_constructibility::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/types_constructibility.hpp, строка 103 · function

```
void boost::unordered::detail::foa::map_types_constructibility::check(std::allocator<value_type> &,value_type *,std::pair<Arg1,Arg2> &&)
```

AST · строки 103–108

```
106 Вызывает check_key_type<Arg1&&>()
107 Вызывает check_mapped_type<Arg2&&>()
```

<a id="sym-1764181"></a>

## boost::unordered::detail::foa::map_types_constructibility::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/types_constructibility.hpp, строка 110 · function

```
void boost::unordered::detail::foa::map_types_constructibility::check(std::allocator<value_type> &,value_type *,std::piecewise_construct_t,std::tuple<Args1...> &&,std::tuple<Args2...> &&)
```

AST · строки 110–116

```
114 Вызывает check_key_type<Args1&&...>()
115 Вызывает check_mapped_type<Args2&&...>()
```

<a id="sym-1764182"></a>

## boost::unordered::detail::foa::map_types_constructibility::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/types_constructibility.hpp, строка 119 · function

```
void boost::unordered::detail::foa::map_types_constructibility::check(std::allocator<value_type> &,init_type *,Arg1 &&,Arg2 &&)
```

AST · строки 119–124

```
122 Вызывает check_key_type<Arg1&&>()
123 Вызывает check_mapped_type<Arg2&&>()
```

<a id="sym-1764183"></a>

## boost::unordered::detail::foa::map_types_constructibility::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/types_constructibility.hpp, строка 126 · function

```
void boost::unordered::detail::foa::map_types_constructibility::check(std::allocator<value_type> &,init_type *,const std::pair<Arg1,Arg2> &)
```

AST · строки 126–131

```
129 Вызывает check_key_type<const Arg1&>()
130 Вызывает check_mapped_type<const Arg2&>()
```

<a id="sym-1764184"></a>

## boost::unordered::detail::foa::map_types_constructibility::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/types_constructibility.hpp, строка 133 · function

```
void boost::unordered::detail::foa::map_types_constructibility::check(std::allocator<value_type> &,init_type *,std::pair<Arg1,Arg2> &&)
```

AST · строки 133–138

```
136 Вызывает check_key_type<Arg1&&>()
137 Вызывает check_mapped_type<Arg2&&>()
```

<a id="sym-1764185"></a>

## boost::unordered::detail::foa::map_types_constructibility::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/types_constructibility.hpp, строка 140 · function

```
void boost::unordered::detail::foa::map_types_constructibility::check(std::allocator<value_type> &,init_type *,std::piecewise_construct_t,std::tuple<Args1...> &&,std::tuple<Args2...> &&)
```

AST · строки 140–146

```
144 Вызывает check_key_type<Args1&&...>()
145 Вызывает check_mapped_type<Args2&&...>()
```

<a id="sym-1764186"></a>

## boost::unordered::detail::foa::set_types_constructibility::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/types_constructibility.hpp, строка 156 · function

```
void boost::unordered::detail::foa::set_types_constructibility::check(A &,X *,Args &&...)
```

AST · строки 156–159

```
157 Пустое тело функции.
```

<a id="sym-1764187"></a>

## boost::unordered::detail::foa::set_types_constructibility::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/foa/types_constructibility.hpp, строка 162 · function

```
void boost::unordered::detail::foa::set_types_constructibility::check(std::allocator<value_type> &,key_type *,Args &&...)
```

AST · строки 162–165

```
164 Операция — (void)check_key_type_t<key_type, Args&&...>{}
```

<a id="sym-1764188"></a>

## boost::unordered::detail::no_key::no_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 106 · function

```
boost::unordered::detail::no_key::no_key()
```

AST · строки 106–106

```
106 Пустое тело функции.
```

<a id="sym-1764189"></a>

## boost::unordered::detail::no_key::no_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 107 · function

```
boost::unordered::detail::no_key::no_key(T const &)
```

AST · строки 107–107

```
107 Пустое тело функции.
```

<a id="sym-1764190"></a>

## boost::unordered::detail::func::ignore_unused_variable_warning

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 115 · function

```
void boost::unordered::detail::func::ignore_unused_variable_warning(T const &)
```

AST · строки 115–117

```
116 Пустое тело функции.
```

<a id="sym-1764191"></a>

## boost::unordered::detail::insert_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 155 · function

```
boost::unordered::detail::enable_if_forward<I,std::size_t>::type boost::unordered::detail::insert_size(I i,I j)
```

AST · строки 155–158

```
157 Возвращает static_cast<std::size_t>(std::distance(i, j))
```

<a id="sym-1764192"></a>

## boost::unordered::detail::insert_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 163 · function

```
boost::unordered::detail::disable_if_forward<I,std::size_t>::type boost::unordered::detail::insert_size(I,I)
```

AST · строки 163–166

```
165 Возвращает 1
```

<a id="sym-1764193"></a>

## boost::unordered::detail::initial_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 169 · function

```
std::size_t boost::unordered::detail::initial_size(I i,I j,std::size_t num_buckets=boost::unordered::detail::default_bucket_count)
```

AST · строки 169–175

```
173 Возвращает (std::max)( boost::unordered::detail::insert_size(i, j), num_buckets)
```

<a id="sym-1764194"></a>

## boost::unordered::detail::compressed_base::compressed_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 183 · function

```
boost::unordered::detail::compressed_base::compressed_base(T const & x)
```

AST · строки 183–185

```
183 Инициализирует — : empty_value<T>(boost::empty_init_t(), x)
184 Пустое тело функции.
```

<a id="sym-1764195"></a>

## boost::unordered::detail::compressed_base::compressed_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 186 · function

```
boost::unordered::detail::compressed_base::compressed_base(T & x,move_tag)
```

AST · строки 186–189

```
187 Инициализирует — : empty_value<T>(boost::empty_init_t(), std::move(x))
188 Пустое тело функции.
```

<a id="sym-1764196"></a>

## boost::unordered::detail::compressed_base::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 191 · function

```
T & boost::unordered::detail::compressed_base::get()
```

Границы Ctags · строки 191–191

```
191 Возвращает empty_value<T>::get()
```

<a id="sym-1764197"></a>

## boost::unordered::detail::compressed_base::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 192 · function

```
T const & boost::unordered::detail::compressed_base::get() const
```

Границы Ctags · строки 192–192

```
192 Возвращает empty_value<T>::get()
```

<a id="sym-1764198"></a>

## boost::unordered::detail::generate_base::generate_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 200 · function

```
boost::unordered::detail::generate_base::generate_base()
```

AST · строки 200–200

```
200 Инициализирует — : type()
200 Пустое тело функции.
```

<a id="sym-1764199"></a>

## boost::unordered::detail::compressed::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 214 · function

```
first_type & boost::unordered::detail::compressed::first()
```

Границы Ctags · строки 214–214

```
214 Возвращает static_cast<base1*>(this)->get()
```

<a id="sym-1764200"></a>

## boost::unordered::detail::compressed::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 216 · function

```
first_type const & boost::unordered::detail::compressed::first() const
```

Границы Ctags · строки 216–219

```
218 Возвращает static_cast<base1 const*>(this)->get()
```

<a id="sym-1764201"></a>

## boost::unordered::detail::compressed::second

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 221 · function

```
second_type & boost::unordered::detail::compressed::second()
```

Границы Ctags · строки 221–221

```
221 Возвращает static_cast<base2*>(this)->get()
```

<a id="sym-1764202"></a>

## boost::unordered::detail::compressed::second

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 223 · function

```
second_type const & boost::unordered::detail::compressed::second() const
```

Границы Ctags · строки 223–226

```
225 Возвращает static_cast<base2 const*>(this)->get()
```

<a id="sym-1764203"></a>

## boost::unordered::detail::compressed::compressed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 229 · function

```
boost::unordered::detail::compressed::compressed(First const & x1,Second const & x2)
```

AST · строки 229–231

```
229 Инициализирует — : base1(x1), base2(x2)
230 Пустое тело функции.
```

<a id="sym-1764204"></a>

## boost::unordered::detail::compressed::compressed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 233 · function

```
boost::unordered::detail::compressed::compressed(compressed const & x)
```

AST · строки 233–233

```
233 Инициализирует — : base1(x.first()), base2(x.second())
233 Пустое тело функции.
```

<a id="sym-1764205"></a>

## boost::unordered::detail::compressed::compressed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 235 · function

```
boost::unordered::detail::compressed::compressed(compressed & x,move_tag m)
```

AST · строки 235–238

```
236 Инициализирует — : base1(x.first(), m), base2(x.second(), m)
237 Пустое тело функции.
```

<a id="sym-1764206"></a>

## boost::unordered::detail::compressed::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 240 · function

```
void boost::unordered::detail::compressed::assign(compressed const & x)
```

AST · строки 240–244

```
242 Записывает в first() значение x.first()
243 Записывает в second() значение x.second()
```

<a id="sym-1764207"></a>

## boost::unordered::detail::compressed::move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 246 · function

```
void boost::unordered::detail::compressed::move_assign(compressed & x)
```

AST · строки 246–250

```
248 Записывает в first() значение std::move(x.first())
249 Записывает в second() значение std::move(x.second())
```

<a id="sym-1764208"></a>

## boost::unordered::detail::compressed::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 252 · function

```
void boost::unordered::detail::compressed::swap(compressed & x)
```

AST · строки 252–256

```
254 Вызывает boost::core::invoke_swap(first(), x.first())
255 Вызывает boost::core::invoke_swap(second(), x.second())
```

<a id="sym-1764209"></a>

## boost::unordered::detail::compressed::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 261 · prototype

```
compressed & boost::unordered::detail::compressed::operator =(compressed const &)
```

Комментарий исходника

```
Prevent assignment just to make use of assign or
move_assign explicit.
```

<a id="sym-1764210"></a>

## boost::unordered::detail::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 292 · prototype

```
std::add_lvalue_reference<T>::type boost::unordered::detail::make()
```

Реализация для этой записи пока не установлена.

<a id="sym-1764211"></a>

## boost::unordered::detail::choose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 301 · prototype

```
choice1 boost::unordered::detail::choose()
```

Реализация для этой записи пока не установлена.

<a id="sym-1764212"></a>

## boost::unordered::detail::private_type::operator ,

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 308 · prototype

```
private_type const & boost::unordered::detail::private_type::operator ,(int) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1764213"></a>

## boost::unordered::detail::is_private_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 311 · prototype

```
no_type boost::unordered::detail::is_private_type(T const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1764214"></a>

## boost::unordered::detail::is_private_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 312 · prototype

```
yes_type boost::unordered::detail::is_private_type(private_type const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1764215"></a>

## boost::unordered::detail::convert_from_anything::convert_from_anything

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 316 · prototype

```
boost::unordered::detail::convert_from_anything::convert_from_anything(T const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1764216"></a>

## boost::unordered::detail::func::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 340 · function

```
void boost::unordered::detail::func::destroy(T * x)
```

AST · строки 340–340

```
340 Вызывает x->~T()
```

<a id="sym-1764217"></a>

## boost::unordered::detail::value_base::value_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 358 · function

```
boost::unordered::detail::value_base::value_base()
```

AST · строки 358–358

```
358 Инициализирует — : data_()
358 Пустое тело функции.
```

<a id="sym-1764218"></a>

## boost::unordered::detail::value_base::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 360 · function

```
void * boost::unordered::detail::value_base::address()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 360–360

```
360 Возвращает this
```

<a id="sym-1764219"></a>

## boost::unordered::detail::value_base::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 362 · function

```
value_type & boost::unordered::detail::value_base::value()
```

Границы Ctags · строки 362–362

```
362 Возвращает *(ValueType*)this
```

<a id="sym-1764220"></a>

## boost::unordered::detail::value_base::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 364 · function

```
value_type const & boost::unordered::detail::value_base::value() const
```

Границы Ctags · строки 364–364

```
364 Возвращает *(ValueType const*)this
```

<a id="sym-1764221"></a>

## boost::unordered::detail::value_base::value_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 366 · function

```
value_type * boost::unordered::detail::value_base::value_ptr()
```

AST · строки 366–366

```
366 Возвращает (ValueType*)this
```

<a id="sym-1764222"></a>

## boost::unordered::detail::value_base::value_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 368 · function

```
value_type const * boost::unordered::detail::value_base::value_ptr() const
```

AST · строки 368–368

```
368 Возвращает (ValueType const*)this
```

<a id="sym-1764223"></a>

## boost::unordered::detail::value_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 371 · prototype

```
value_base & boost::unordered::detail::value_base::operator =(value_base const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1764224"></a>

## boost::unordered::detail::optional::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 383 · function

```
void boost::unordered::detail::optional::destroy()
```

AST · строки 383–389

```
385 Если (has_value_)
386   Вызывает boost::unordered::detail::func::destroy(value_.value_ptr())
387   Записывает в has_value_ значение false
```

<a id="sym-1764225"></a>

## boost::unordered::detail::optional::move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 391 · function

```
void boost::unordered::detail::optional::move(optional<T> & x)
```

AST · строки 391–398

```
393 Вызывает BOOST_ASSERT(!has_value_ && x.has_value_)
394 Операция — new (value_.value_ptr()) T(std::move(x.value_.value()))
395 Вызывает boost::unordered::detail::func::destroy(x.value_.value_ptr())
396 Записывает в has_value_ значение true
397 Записывает в x.has_value_ значение false
```

<a id="sym-1764226"></a>

## boost::unordered::detail::optional::optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 401 · function

```
boost::unordered::detail::optional::optional()
```

AST · строки 401–401

```
401 Инициализирует — : has_value_(false)
401 Пустое тело функции.
```

<a id="sym-1764227"></a>

## boost::unordered::detail::optional::optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 403 · prototype

```
boost::unordered::detail::optional::optional(optional const &)
```

Явное объявление · строки 403–403

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1764228"></a>

## boost::unordered::detail::optional::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 404 · prototype

```
optional & boost::unordered::detail::optional::operator =(optional const &)
```

Явное объявление · строки 404–404

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1764229"></a>

## boost::unordered::detail::optional::optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 406 · function

```
boost::unordered::detail::optional::optional(optional<T> && x)
```

AST · строки 406–411

```
406 Инициализирует — : has_value_(false)
408 Если (x.has_value_)
409   Вызывает move(x)
```

<a id="sym-1764230"></a>

## boost::unordered::detail::optional::optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 413 · function

```
boost::unordered::detail::optional::optional(T const & x)
```

AST · строки 413–416

```
413 Инициализирует — : has_value_(true)
415 Операция — new (value_.value_ptr()) T(x)
```

<a id="sym-1764231"></a>

## boost::unordered::detail::optional::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 418 · function

```
optional & boost::unordered::detail::optional::operator =(optional<T> && x)
```

Границы Ctags · строки 418–425

```
420 Вызывает destroy()
421 Если (x.has_value_)
422   Вызывает move(x)
424 Возвращает *this
```

<a id="sym-1764232"></a>

## boost::unordered::detail::optional::~optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 427 · function

```
boost::unordered::detail::optional::~optional()
```

Передаёт управление destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 427–427

```
427 Вызывает destroy()
```

<a id="sym-1764233"></a>

## boost::unordered::detail::optional::has_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 429 · function

```
bool boost::unordered::detail::optional::has_value() const
```

AST · строки 429–429

```
429 Возвращает has_value_
```

<a id="sym-1764234"></a>

## boost::unordered::detail::optional::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 430 · function

```
T & boost::unordered::detail::optional::operator *()
```

Возвращает результат value_.value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 430–430

```
430 Возвращает value_.value()
```

<a id="sym-1764235"></a>

## boost::unordered::detail::optional::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 431 · function

```
T const & boost::unordered::detail::optional::operator *() const
```

Возвращает результат value_.value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 431–431

```
431 Возвращает value_.value()
```

<a id="sym-1764236"></a>

## boost::unordered::detail::optional::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 432 · function

```
T * boost::unordered::detail::optional::operator ->()
```

Возвращает результат value_.value_ptr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 432–432

```
432 Возвращает value_.value_ptr()
```

<a id="sym-1764237"></a>

## boost::unordered::detail::optional::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 433 · function

```
T const * boost::unordered::detail::optional::operator ->() const
```

Возвращает результат value_.value_ptr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 433–433

```
433 Возвращает value_.value_ptr()
```

<a id="sym-1764238"></a>

## boost::unordered::detail::optional::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 435 · function

```
bool boost::unordered::detail::optional::operator ==(optional<T> const & x) const
```

AST · строки 435–439

```
437 Возвращает has_value_ ? x.has_value_ && value_.value() == x.value_.value() : !x.has_value_
```

<a id="sym-1764239"></a>

## boost::unordered::detail::optional::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 441 · function

```
bool boost::unordered::detail::optional::operator !=(optional<T> const & x) const
```

AST · строки 441–441

```
441 Возвращает !((*this) == x)
```

<a id="sym-1764240"></a>

## boost::unordered::detail::optional::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 443 · function

```
void boost::unordered::detail::optional::swap(optional<T> & x)
```

AST · строки 443–454

```
445 Если (has_value_ != x.has_value_)
446   Если (has_value_)
447     Вызывает x.move(*this)
448   Иначе
449     Вызывает move(x)
451 Иначе
451   Если (has_value_)
452     Вызывает boost::core::invoke_swap(value_.value(), x.value_.value())
```

<a id="sym-1764241"></a>

## boost::unordered::detail::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 456 · function

```
void boost::unordered::detail::swap(optional<T> & x,optional<T> & y)
```

Передаёт управление x.swap с аргументами y. Сам вызов записан как отдельная инструкция.

AST · строки 456–456

```
456 Вызывает x.swap(y)
```

<a id="sym-1764242"></a>

## boost::unordered::detail::func::use_piecewise::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 493 · prototype

```
choice1::type boost::unordered::detail::func::use_piecewise::test(choice1,std::piecewise_construct_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1764243"></a>

## boost::unordered::detail::func::use_piecewise::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 495 · prototype

```
choice2::type boost::unordered::detail::func::use_piecewise::test(choice2,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1764244"></a>

## boost::unordered::detail::func::construct_from_args

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 508 · function

```
void boost::unordered::detail::func::construct_from_args(Alloc & alloc,T * address,Args &&...args)
```

AST · строки 508–513

```
511 Вызывает boost::allocator_construct( alloc, address, std::forward<Args>(args)...)
```

<a id="sym-1764245"></a>

## boost::unordered::detail::func::detect_std_tuple::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 521 · prototype

```
choice1::type boost::unordered::detail::func::detect_std_tuple::test(choice1,std::tuple<Args...> const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1764246"></a>

## boost::unordered::detail::func::detect_std_tuple::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 523 · prototype

```
choice2::type boost::unordered::detail::func::detect_std_tuple::test(choice2,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1764247"></a>

## boost::unordered::detail::func::to_std_tuple_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 537 · function

```
std::tuple<typename std::add_lvalue_reference<Args>::type...> boost::unordered::detail::func::to_std_tuple_impl(boost::mp11::mp_list<Args...>,Tuple<TupleArgs...> & tuple,boost::mp11::index_sequence<Is...>)
```

AST · строки 537–544

```
540 Операция — (void)tuple
541 Объявляет — using std::get;
542 Возвращает std::tuple<typename std::add_lvalue_reference<Args>::type...>( get<Is>(tuple)...)
```

<a id="sym-1764248"></a>

## boost::unordered::detail::func::to_std_tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 554 · function

```
boost::mp11::mp_transform<add_lvalue_reference_t,boost::mp11::mp_remove<std::tuple<Args...>,boost::tuples::null_type>> boost::unordered::detail::func::to_std_tuple(Tuple<Args...> & tuple)
```

AST · строки 554–562

```
556 Операция — using list = boost::mp11::mp_remove<boost::mp11::mp_list<Args...>, boost::tuples::null_type>;
558 Операция — using list_size = boost::mp11::mp_size<list>;
559 Операция — using index_seq = boost::mp11::make_index_sequence<list_size::value>;
561 Возвращает to_std_tuple_impl(list{}, tuple, index_seq{})
```

<a id="sym-1764249"></a>

## boost::unordered::detail::func::construct_from_args

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 570 · function

```
boost::unordered::detail::func::construct_from_args(Alloc & alloc,std::pair<A,B> * address,A0 &&,A1 && a1,A2 && a2)
```

AST · строки 570–575

```
573 Вызывает boost::allocator_construct(alloc, address, std::piecewise_construct, to_std_tuple(a1), to_std_tuple(a2))
```

<a id="sym-1764250"></a>

## boost::unordered::detail::node_constructor::node_constructor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 601 · function

```
boost::unordered::detail::node_constructor::node_constructor(node_allocator & n)
```

AST · строки 601–601

```
601 Инициализирует — : alloc_(n), node_()
601 Пустое тело функции.
```

<a id="sym-1764251"></a>

## boost::unordered::detail::node_constructor::~node_constructor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 603 · prototype

```
boost::unordered::detail::node_constructor::~node_constructor()
```

[Разбор связанной реализации](symbols-1765.md#sym-1764256)

<a id="sym-1764252"></a>

## boost::unordered::detail::node_constructor::create_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 605 · prototype

```
void boost::unordered::detail::node_constructor::create_node()
```

[Разбор связанной реализации](symbols-1765.md#sym-1764257)

<a id="sym-1764253"></a>

## boost::unordered::detail::node_constructor::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 608 · function

```
node_pointer boost::unordered::detail::node_constructor::release()
```

AST · строки 608–614

```
610 Вызывает BOOST_ASSERT(node_)
611 Объявляет — node_pointer p = node_;
612 Записывает в node_ значение node_pointer()
613 Возвращает p
```

<a id="sym-1764254"></a>

## boost::unordered::detail::node_constructor::node_constructor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 617 · prototype

```
boost::unordered::detail::node_constructor::node_constructor(node_constructor const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1764255"></a>

## boost::unordered::detail::node_constructor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 618 · prototype

```
node_constructor & boost::unordered::detail::node_constructor::operator =(node_constructor const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1764256"></a>

## boost::unordered::detail::node_constructor::~node_constructor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 621 · function

```
boost::unordered::detail::node_constructor::~node_constructor()
```

AST · строки 621–627

```
623 Если (node_)
624   Вызывает boost::unordered::detail::func::destroy(boost::to_address(node_))
625   Вызывает node_allocator_traits::deallocate(alloc_, node_, 1)
```

<a id="sym-1764257"></a>

## boost::unordered::detail::node_constructor::create_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 629 · function

```
void boost::unordered::detail::node_constructor::create_node()
```

AST · строки 629–634

```
631 Вызывает BOOST_ASSERT(!node_)
632 Записывает в node_ значение node_allocator_traits::allocate(alloc_, 1)
633 Операция — new ((void*)boost::to_address(node_)) node()
```

<a id="sym-1764258"></a>

## boost::unordered::detail::node_tmp::node_tmp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 647 · function

```
boost::unordered::detail::node_tmp::node_tmp(node_pointer n,NodeAlloc & a)
```

AST · строки 647–647

```
647 Инициализирует — : alloc_(a), node_(n)
647 Пустое тело функции.
```

<a id="sym-1764259"></a>

## boost::unordered::detail::node_tmp::~node_tmp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 649 · prototype

```
boost::unordered::detail::node_tmp::~node_tmp()
```

[Разбор связанной реализации](symbols-1765.md#sym-1764261)

<a id="sym-1764260"></a>

## boost::unordered::detail::node_tmp::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 652 · function

```
node_pointer boost::unordered::detail::node_tmp::release()
```

AST · строки 652–657

```
654 Объявляет — node_pointer p = node_;
655 Записывает в node_ значение node_pointer()
656 Возвращает p
```

<a id="sym-1764261"></a>

## boost::unordered::detail::node_tmp::~node_tmp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 660 · function

```
boost::unordered::detail::node_tmp::~node_tmp()
```

AST · строки 660–667

```
662 Если (node_)
663   Объявляет — value_allocator val_alloc(alloc_);
664   Вызывает boost::allocator_destroy(val_alloc, node_->value_ptr())
665   Вызывает boost::allocator_deallocate(alloc_, node_, 1)
```

<a id="sym-1764262"></a>

## boost::unordered::detail::func::construct_node_from_args

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 682 · function

```
boost::allocator_pointer<Alloc>::type boost::unordered::detail::func::construct_node_from_args(Alloc & alloc,Args &&...args)
```

AST · строки 682–696

```
684 Операция — typedef typename boost::allocator_value_type<Alloc>::type node;
685 Операция — typedef typename node::value_type value_type;
686 Операция — typedef typename boost::allocator_rebind<Alloc, value_type>::type value_allocator;
689 Объявляет — value_allocator val_alloc(alloc);
691 Объявляет — node_constructor<Alloc> a(alloc);
692 Вызывает a.create_node()
693 Вызывает construct_from_args( val_alloc, a.node_->value_ptr(), std::forward<Args>(args)...)
695 Возвращает a.release()
```

<a id="sym-1764263"></a>

## boost::unordered::detail::func::construct_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 699 · function

```
boost::allocator_pointer<Alloc>::type boost::unordered::detail::func::construct_node(Alloc & alloc,U && x)
```

AST · строки 699–715

```
702 Объявляет — node_constructor<Alloc> a(alloc);
703 Вызывает a.create_node()
705 Операция — typedef typename boost::allocator_value_type<Alloc>::type node;
706 Операция — typedef typename node::value_type value_type;
707 Операция — typedef typename boost::allocator_rebind<Alloc, value_type>::type value_allocator;
710 Объявляет — value_allocator val_alloc(alloc);
712 Вызывает boost::allocator_construct( val_alloc, a.node_->value_ptr(), std::forward<U>(x))
714 Возвращает a.release()
```

<a id="sym-1764264"></a>

## boost::unordered::detail::func::construct_node_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 719 · function

```
boost::allocator_pointer<Alloc>::type boost::unordered::detail::func::construct_node_pair(Alloc & alloc,Key && k)
```

AST · строки 719–736

```
721 Объявляет — node_constructor<Alloc> a(alloc);
722 Вызывает a.create_node()
724 Операция — typedef typename boost::allocator_value_type<Alloc>::type node;
725 Операция — typedef typename node::value_type value_type;
726 Операция — typedef typename boost::allocator_rebind<Alloc, value_type>::type value_allocator;
729 Объявляет — value_allocator val_alloc(alloc);
731 Вызывает boost::allocator_construct(val_alloc, a.node_->value_ptr(), std::piecewise_construct, std::forward_as_tuple(std::forward<Key>(k)), std::forward_as_tuple())
735 Возвращает a.release()
```

<a id="sym-1764265"></a>

## boost::unordered::detail::func::construct_node_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 740 · function

```
boost::allocator_pointer<Alloc>::type boost::unordered::detail::func::construct_node_pair(Alloc & alloc,Key && k,Mapped && m)
```

AST · строки 740–757

```
742 Объявляет — node_constructor<Alloc> a(alloc);
743 Вызывает a.create_node()
745 Операция — typedef typename boost::allocator_value_type<Alloc>::type node;
746 Операция — typedef typename node::value_type value_type;
747 Операция — typedef typename boost::allocator_rebind<Alloc, value_type>::type value_allocator;
750 Объявляет — value_allocator val_alloc(alloc);
752 Вызывает boost::allocator_construct(val_alloc, a.node_->value_ptr(), std::piecewise_construct, std::forward_as_tuple(std::forward<Key>(k)), std::forward_as_tuple(std::forward<Mapped>(m)))
756 Возвращает a.release()
```

<a id="sym-1764266"></a>

## boost::unordered::detail::func::construct_node_pair_from_args

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 761 · function

```
boost::allocator_pointer<Alloc>::type boost::unordered::detail::func::construct_node_pair_from_args(Alloc & alloc,Key && k,Args &&...args)
```

AST · строки 761–779

```
763 Объявляет — node_constructor<Alloc> a(alloc);
764 Вызывает a.create_node()
766 Операция — typedef typename boost::allocator_value_type<Alloc>::type node;
767 Операция — typedef typename node::value_type value_type;
768 Операция — typedef typename boost::allocator_rebind<Alloc, value_type>::type value_allocator;
771 Объявляет — value_allocator val_alloc(alloc);
773 Вызывает boost::allocator_construct(val_alloc, a.node_->value_ptr(), std::piecewise_construct, std::forward_as_tuple(std::forward<Key>(k)), std::forward_as_tuple(std::forward<Args>(args)...))
778 Возвращает a.release()
```

<a id="sym-1764267"></a>

## boost::unordered::detail::func::construct_node_from_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 783 · function

```
boost::allocator_pointer<Alloc>::type boost::unordered::detail::func::construct_node_from_key(T *,Alloc & alloc,Key && k)
```

AST · строки 783–786

```
785 Возвращает construct_node(alloc, std::forward<Key>(k))
```

<a id="sym-1764268"></a>

## boost::unordered::detail::func::construct_node_from_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 790 · function

```
boost::allocator_pointer<Alloc>::type boost::unordered::detail::func::construct_node_from_key(std::pair<T const,V> *,Alloc & alloc,Key && k)
```

AST · строки 790–793

```
792 Возвращает construct_node_pair(alloc, std::forward<Key>(k))
```

<a id="sym-1764269"></a>

## boost::unordered::detail::launder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 823 · function

```
T * boost::unordered::detail::launder(T * p)
```

Возвращает результат __builtin_launder с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 823–826

```
825 Возвращает __builtin_launder(p)
```

<a id="sym-1764270"></a>

## boost::unordered::detail::functions::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 845 · prototype

```
functions & boost::unordered::detail::functions::operator =(functions const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1764271"></a>

## boost::unordered::detail::functions::functions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 854 · function

```
boost::unordered::detail::functions::functions(H const & hf,P const & eq)
```

AST · строки 854–857

```
854 Инициализирует — : current_(0)
856 Вызывает construct_functions(current_, hf, eq)
```

<a id="sym-1764272"></a>

## boost::unordered::detail::functions::functions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 859 · function

```
boost::unordered::detail::functions::functions(functions const & bf)
```

AST · строки 859–862

```
859 Инициализирует — : current_(0)
861 Вызывает construct_functions(current_, bf.current_functions())
```

<a id="sym-1764273"></a>

## boost::unordered::detail::functions::functions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 864 · function

```
boost::unordered::detail::functions::functions(functions & bf,boost::unordered::detail::move_tag)
```

AST · строки 864–869

```
865 Инициализирует — : current_(0)
867 Вызывает construct_functions(current_, bf.current_functions(), std::integral_constant<bool, nothrow_move_constructible>())
```

<a id="sym-1764274"></a>

## boost::unordered::detail::functions::~functions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 871 · function

```
boost::unordered::detail::functions::~functions()
```

AST · строки 871–875

```
873 Вызывает BOOST_ASSERT(!(current_ & 2))
874 Вызывает destroy_functions(current_)
```

<a id="sym-1764275"></a>

## boost::unordered::detail::functions::hash_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 877 · function

```
H const & boost::unordered::detail::functions::hash_function() const
```

Границы Ctags · строки 877–877

```
877 Возвращает current_functions().first()
```

<a id="sym-1764276"></a>

## boost::unordered::detail::functions::key_eq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 879 · function

```
P const & boost::unordered::detail::functions::key_eq() const
```

Границы Ctags · строки 879–879

```
879 Возвращает current_functions().second()
```

<a id="sym-1764277"></a>

## boost::unordered::detail::functions::current_functions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 881 · function

```
function_pair const & boost::unordered::detail::functions::current_functions() const
```

Границы Ctags · строки 881–886

```
883 Возвращает *::boost::unordered::detail::launder( static_cast<function_pair const*>( static_cast<void const*>(funcs_[current_ & 1].address())))
```

<a id="sym-1764278"></a>

## boost::unordered::detail::functions::current_functions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 888 · function

```
function_pair & boost::unordered::detail::functions::current_functions()
```

Границы Ctags · строки 888–893

```
890 Возвращает *::boost::unordered::detail::launder( static_cast<function_pair*>( static_cast<void*>(funcs_[current_ & 1].address())))
```

<a id="sym-1764279"></a>

## boost::unordered::detail::functions::construct_spare_functions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 895 · function

```
void boost::unordered::detail::functions::construct_spare_functions(function_pair const & f)
```

AST · строки 895–900

```
897 Вызывает BOOST_ASSERT(!(current_ & 2))
898 Вызывает construct_functions(current_ ^ 1, f)
899 Обновляет current_ операцией |= с 2
```

<a id="sym-1764280"></a>

## boost::unordered::detail::functions::cleanup_spare_functions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 902 · function

```
void boost::unordered::detail::functions::cleanup_spare_functions()
```

AST · строки 902–908

```
904 Если (current_ & 2)
905   Записывает в current_ значение static_cast<unsigned char>(current_ & 1)
906   Вызывает destroy_functions(current_ ^ 1)
```

<a id="sym-1764281"></a>

## boost::unordered::detail::functions::switch_functions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 910 · function

```
void boost::unordered::detail::functions::switch_functions()
```

AST · строки 910–915

```
912 Вызывает BOOST_ASSERT(current_ & 2)
913 Вызывает destroy_functions(static_cast<unsigned char>(current_ & 1))
914 Обновляет current_ операцией ^= с 3
```

<a id="sym-1764282"></a>

## boost::unordered::detail::functions::construct_functions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 918 · function

```
void boost::unordered::detail::functions::construct_functions(unsigned char which,H const & hf,P const & eq)
```

AST · строки 918–922

```
920 Вызывает BOOST_ASSERT(!(which & 2))
921 Операция — new ((void*)&funcs_[which]) function_pair(hf, eq)
```

<a id="sym-1764283"></a>

## boost::unordered::detail::functions::construct_functions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 924 · function

```
void boost::unordered::detail::functions::construct_functions(unsigned char which,function_pair const & f,std::false_type={})
```

AST · строки 924–929

```
927 Вызывает BOOST_ASSERT(!(which & 2))
928 Операция — new ((void*)&funcs_[which]) function_pair(f)
```

<a id="sym-1764284"></a>

## boost::unordered::detail::functions::construct_functions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 931 · function

```
void boost::unordered::detail::functions::construct_functions(unsigned char which,function_pair & f,std::true_type)
```

AST · строки 931–937

```
934 Вызывает BOOST_ASSERT(!(which & 2))
935 Операция — new ((void*)&funcs_[which]) function_pair(f, boost::unordered::detail::move_tag())
```

<a id="sym-1764285"></a>

## boost::unordered::detail::functions::destroy_functions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 939 · function

```
void boost::unordered::detail::functions::destroy_functions(unsigned char which)
```

AST · строки 939–944

```
941 Вызывает BOOST_ASSERT(!(which & 2))
942 Вызывает boost::unordered::detail::func::destroy( (function_pair*)(&funcs_[which]))
```

<a id="sym-1764286"></a>

## boost::unordered::detail::double_to_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 955 · function

```
std::size_t boost::unordered::detail::double_to_size(double f)
```

AST · строки 955–961

```
957 Возвращает f >= static_cast<double>( (std::numeric_limits<std::size_t>::max)()) ? (std::numeric_limits<std::size_t>::max)() : static_cast<std::size_t>(f)
```

<a id="sym-1764287"></a>

## boost::unordered::detail::iterator_detail::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 979 · function

```
boost::unordered::detail::iterator_detail::iterator::iterator()
```

AST · строки 979–979

```
979 Инициализирует — : p(), itb()
979 Пустое тело функции.
```

<a id="sym-1764288"></a>

## boost::unordered::detail::iterator_detail::iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 981 · function

```
reference boost::unordered::detail::iterator_detail::iterator::operator *() const
```

Возвращает результат dereference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 981–981

```
981 Возвращает dereference()
```

<a id="sym-1764289"></a>

## boost::unordered::detail::iterator_detail::iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 982 · function

```
pointer boost::unordered::detail::iterator_detail::iterator::operator ->() const
```

AST · строки 982–986

```
984 Объявляет — pointer x = std::addressof(p->value());
985 Возвращает x
```

<a id="sym-1764290"></a>

## boost::unordered::detail::iterator_detail::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 988 · function

```
iterator & boost::unordered::detail::iterator_detail::iterator::operator ++()
```

Границы Ctags · строки 988–992

```
990 Вызывает increment()
991 Возвращает *this
```

<a id="sym-1764291"></a>

## boost::unordered::detail::iterator_detail::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 994 · function

```
iterator boost::unordered::detail::iterator_detail::iterator::operator ++(int)
```

AST · строки 994–999

```
996 Объявляет — iterator old = *this;
997 Вызывает increment()
998 Возвращает old
```

<a id="sym-1764292"></a>

## boost::unordered::detail::iterator_detail::iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1001 · function

```
bool boost::unordered::detail::iterator_detail::iterator::operator ==(iterator const & other) const
```

Возвращает результат equal с аргументами other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1001–1004

```
1003 Возвращает equal(other)
```

<a id="sym-1764293"></a>

## boost::unordered::detail::iterator_detail::iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1006 · function

```
bool boost::unordered::detail::iterator_detail::iterator::operator !=(iterator const & other) const
```

AST · строки 1006–1009

```
1008 Возвращает !equal(other)
```

<a id="sym-1764294"></a>

## boost::unordered::detail::iterator_detail::iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1011 · function

```
bool boost::unordered::detail::iterator_detail::iterator::operator ==(boost::unordered::detail::iterator_detail::c_iterator<Node,Bucket> const & other) const
```

Возвращает результат equal с аргументами other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1011–1016

```
1015 Возвращает equal(other)
```

<a id="sym-1764295"></a>

## boost::unordered::detail::iterator_detail::iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1018 · function

```
bool boost::unordered::detail::iterator_detail::iterator::operator !=(boost::unordered::detail::iterator_detail::c_iterator<Node,Bucket> const & other) const
```

AST · строки 1018–1023

```
1022 Возвращает !equal(other)
```

<a id="sym-1764296"></a>

## boost::unordered::detail::iterator_detail::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1035 · function

```
boost::unordered::detail::iterator_detail::iterator::iterator(node_pointer p_,bucket_iterator itb_)
```

AST · строки 1035–1035

```
1035 Инициализирует — : p(p_), itb(itb_)
1035 Пустое тело функции.
```

<a id="sym-1764297"></a>

## boost::unordered::detail::iterator_detail::iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1037 · function

```
value_type & boost::unordered::detail::iterator_detail::iterator::dereference() const
```

Возвращает результат p->value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1037–1037

```
1037 Возвращает p->value()
```

<a id="sym-1764298"></a>

## boost::unordered::detail::iterator_detail::iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1039 · function

```
bool boost::unordered::detail::iterator_detail::iterator::equal(const iterator & x) const
```

AST · строки 1039–1039

```
1039 Возвращает (p == x.p)
```

<a id="sym-1764299"></a>

## boost::unordered::detail::iterator_detail::iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1041 · function

```
bool boost::unordered::detail::iterator_detail::iterator::equal(const boost::unordered::detail::iterator_detail::c_iterator<Node,Bucket> & x) const
```

AST · строки 1041–1046

```
1045 Возвращает (p == x.p)
```

<a id="sym-1764300"></a>

## boost::unordered::detail::iterator_detail::iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1048 · function

```
void boost::unordered::detail::iterator_detail::iterator::increment()
```

AST · строки 1048–1054

```
1050 Записывает в p значение p->next
1051 Если (!p)
1052   Записывает в p значение (++itb)->next
```

<a id="sym-1764301"></a>

## boost::unordered::detail::iterator_detail::serialization_track

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1057 · function

```
void boost::unordered::detail::iterator_detail::serialization_track(Archive & ar,const iterator & x)
```

AST · строки 1057–1063

```
1059 Если (x.p)
1060   Вызывает track_address(ar, x.p)
1061   Вызывает serialization_track(ar, x.itb)
```

<a id="sym-1764302"></a>

## boost::unordered::detail::iterator_detail::iterator::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1067 · function

```
void boost::unordered::detail::iterator_detail::iterator::serialize(Archive & ar,unsigned int)
```

AST · строки 1067–1073

```
1069 Если (!p)
1070   Записывает в itb значение bucket_iterator()
1071 Вызывает serialize_tracked_address(ar, p)
1072 Операция — ar& core::make_nvp("bucket_iterator", itb)
```

<a id="sym-1764303"></a>

## boost::unordered::detail::iterator_detail::c_iterator::c_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1086 · function

```
boost::unordered::detail::iterator_detail::c_iterator::c_iterator()
```

AST · строки 1086–1086

```
1086 Инициализирует — : p(), itb()
1086 Пустое тело функции.
```

<a id="sym-1764304"></a>

## boost::unordered::detail::iterator_detail::c_iterator::c_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1087 · function

```
boost::unordered::detail::iterator_detail::c_iterator::c_iterator(iterator<Node,Bucket> it)
```

AST · строки 1087–1087

```
1087 Инициализирует — : p(it.p), itb(it.itb)
1087 Пустое тело функции.
```

<a id="sym-1764305"></a>

## boost::unordered::detail::iterator_detail::c_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1089 · function

```
reference boost::unordered::detail::iterator_detail::c_iterator::operator *() const
```

Возвращает результат dereference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1089–1089

```
1089 Возвращает dereference()
```

<a id="sym-1764306"></a>

## boost::unordered::detail::iterator_detail::c_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1090 · function

```
pointer boost::unordered::detail::iterator_detail::c_iterator::operator ->() const
```

AST · строки 1090–1094

```
1092 Объявляет — pointer x = std::addressof(p->value());
1093 Возвращает x
```

<a id="sym-1764307"></a>

## boost::unordered::detail::iterator_detail::c_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1096 · function

```
c_iterator & boost::unordered::detail::iterator_detail::c_iterator::operator ++()
```

Границы Ctags · строки 1096–1100

```
1098 Вызывает increment()
1099 Возвращает *this
```

<a id="sym-1764308"></a>

## boost::unordered::detail::iterator_detail::c_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1102 · function

```
c_iterator boost::unordered::detail::iterator_detail::c_iterator::operator ++(int)
```

AST · строки 1102–1107

```
1104 Объявляет — c_iterator old = *this;
1105 Вызывает increment()
1106 Возвращает old
```

<a id="sym-1764309"></a>

## boost::unordered::detail::iterator_detail::c_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1109 · function

```
bool boost::unordered::detail::iterator_detail::c_iterator::operator ==(c_iterator const & other) const
```

Возвращает результат equal с аргументами other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1109–1112

```
1111 Возвращает equal(other)
```

<a id="sym-1764310"></a>

## boost::unordered::detail::iterator_detail::c_iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1114 · function

```
bool boost::unordered::detail::iterator_detail::c_iterator::operator !=(c_iterator const & other) const
```

AST · строки 1114–1117

```
1116 Возвращает !equal(other)
```

<a id="sym-1764311"></a>

## boost::unordered::detail::iterator_detail::c_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1119 · function

```
bool boost::unordered::detail::iterator_detail::c_iterator::operator ==(boost::unordered::detail::iterator_detail::iterator<Node,Bucket> const & other) const
```

Возвращает результат equal с аргументами other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1119–1124

```
1123 Возвращает equal(other)
```

<a id="sym-1764312"></a>

## boost::unordered::detail::iterator_detail::c_iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1126 · function

```
bool boost::unordered::detail::iterator_detail::c_iterator::operator !=(boost::unordered::detail::iterator_detail::iterator<Node,Bucket> const & other) const
```

AST · строки 1126–1131

```
1130 Возвращает !equal(other)
```

<a id="sym-1764313"></a>

## boost::unordered::detail::iterator_detail::c_iterator::c_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1143 · function

```
boost::unordered::detail::iterator_detail::c_iterator::c_iterator(node_pointer p_,bucket_iterator itb_)
```

AST · строки 1143–1145

```
1143 Инициализирует — : p(p_), itb(itb_)
1144 Пустое тело функции.
```

<a id="sym-1764314"></a>

## boost::unordered::detail::iterator_detail::c_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1147 · function

```
value_type const & boost::unordered::detail::iterator_detail::c_iterator::dereference() const
```

Возвращает результат p->value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1147–1147

```
1147 Возвращает p->value()
```

<a id="sym-1764315"></a>

## boost::unordered::detail::iterator_detail::c_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1149 · function

```
bool boost::unordered::detail::iterator_detail::c_iterator::equal(const c_iterator & x) const
```

AST · строки 1149–1149

```
1149 Возвращает (p == x.p)
```

<a id="sym-1764316"></a>

## boost::unordered::detail::iterator_detail::c_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1151 · function

```
void boost::unordered::detail::iterator_detail::c_iterator::increment()
```

AST · строки 1151–1157

```
1153 Записывает в p значение p->next
1154 Если (!p)
1155   Записывает в p значение (++itb)->next
```

<a id="sym-1764317"></a>

## boost::unordered::detail::iterator_detail::serialization_track

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1160 · function

```
void boost::unordered::detail::iterator_detail::serialization_track(Archive & ar,const c_iterator & x)
```

AST · строки 1160–1166

```
1162 Если (x.p)
1163   Вызывает track_address(ar, x.p)
1164   Вызывает serialization_track(ar, x.itb)
```

<a id="sym-1764318"></a>

## boost::unordered::detail::iterator_detail::c_iterator::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1170 · function

```
void boost::unordered::detail::iterator_detail::c_iterator::serialize(Archive & ar,unsigned int)
```

AST · строки 1170–1176

```
1172 Если (!p)
1173   Записывает в itb значение bucket_iterator()
1174 Вызывает serialize_tracked_address(ar, p)
1175 Операция — ar& core::make_nvp("bucket_iterator", itb)
```

<a id="sym-1764319"></a>

## boost::unordered::detail::table::table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1187 · prototype

```
boost::unordered::detail::table::table(table const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1764320"></a>

## boost::unordered::detail::table::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1188 · prototype

```
table & boost::unordered::detail::table::operator =(table const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1764321"></a>

## boost::unordered::detail::table::bucket_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1247 · function

```
size_type boost::unordered::detail::table::bucket_count() const
```

Возвращает результат buckets_.bucket_count без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1247–1247

```
1247 Возвращает buckets_.bucket_count()
```

<a id="sym-1764322"></a>

## boost::unordered::detail::table::next_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1250 · function

```
iterator boost::unordered::detail::table::next_group(Key const & k,c_iterator n) const
```

AST · строки 1250–1257

```
1252 Объявляет — c_iterator last = this->end();
1253 Цикл с условием — while (n != last && this->key_eq()(k, extractor::extract(*n)))
1254   Операция — ++n
1256 Возвращает iterator(n.p, n.itb)
```

<a id="sym-1764323"></a>

## boost::unordered::detail::table::group_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1259 · function

```
std::size_t boost::unordered::detail::table::group_count(Key const & k) const
```

AST · строки 1259–1279

```
1261 Если (size_ == 0)
1262   Возвращает 0
1264 Объявляет — std::size_t c = 0;
1265 Объявляет — std::size_t const key_hash = this->hash(k);
1266 Объявляет — bucket_iterator itb = buckets_.at(buckets_.position(key_hash));
1268 Объявляет — bool found = false;
1270 Цикл — for (node_pointer pos = itb->next; pos; pos = pos->next)
1271   Если (this->key_eq()(k, this->get_key(pos)))
1272     Операция — ++c
1273     Записывает в found значение true
1274   Иначе
1274     Если (found)
1275       Выходит из ближайшего цикла или switch — break;
1278 Возвращает c
```

<a id="sym-1764324"></a>

## boost::unordered::detail::table::node_alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1281 · function

```
node_allocator_type const & boost::unordered::detail::table::node_alloc() const
```

Возвращает результат buckets_.get_node_allocator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1281–1284

```
1283 Возвращает buckets_.get_node_allocator()
```

<a id="sym-1764325"></a>

## boost::unordered::detail::table::node_alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1286 · function

```
node_allocator_type & boost::unordered::detail::table::node_alloc()
```

Возвращает результат buckets_.get_node_allocator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1286–1289

```
1288 Возвращает buckets_.get_node_allocator()
```

<a id="sym-1764326"></a>

## boost::unordered::detail::table::max_bucket_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1291 · function

```
std::size_t boost::unordered::detail::table::max_bucket_count() const
```

AST · строки 1291–1296

```
1293 Операция — typedef typename bucket_array_type::size_policy size_policy;
1294 Возвращает size_policy::size(size_policy::size_index( boost::allocator_max_size(this->node_alloc())))
```

<a id="sym-1764327"></a>

## boost::unordered::detail::table::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1298 · function

```
iterator boost::unordered::detail::table::begin() const
```

AST · строки 1298–1306

```
1300 Если (size_ == 0)
1301   Возвращает end()
1304 Объявляет — bucket_iterator itb = buckets_.begin();
1305 Возвращает iterator(itb->next, itb)
```

<a id="sym-1764328"></a>

## boost::unordered::detail::table::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1308 · function

```
iterator boost::unordered::detail::table::end() const
```

Возвращает результат iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1308–1308

```
1308 Возвращает iterator()
```

<a id="sym-1764329"></a>

## boost::unordered::detail::table::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1310 · function

```
l_iterator boost::unordered::detail::table::begin(std::size_t bucket_index) const
```

Возвращает результат buckets_.begin с аргументами bucket_index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1310–1313

```
1312 Возвращает buckets_.begin(bucket_index)
```

<a id="sym-1764330"></a>

## boost::unordered::detail::table::hash_to_bucket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1315 · function

```
std::size_t boost::unordered::detail::table::hash_to_bucket(std::size_t hash_value) const
```

Возвращает результат buckets_.position с аргументами hash_value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1315–1318

```
1317 Возвращает buckets_.position(hash_value)
```

<a id="sym-1764331"></a>

## boost::unordered::detail::table::bucket_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1320 · function

```
std::size_t boost::unordered::detail::table::bucket_size(std::size_t index) const
```

AST · строки 1320–1332

```
1322 Объявляет — std::size_t count = 0;
1323 Если (size_ > 0)
1324   Объявляет — bucket_iterator itb = buckets_.at(index);
1325   Объявляет — node_pointer n = itb->next;
1326   Цикл с условием — while (n)
1327     Операция — ++count
1328     Записывает в n значение n->next
1331 Возвращает count
```

<a id="sym-1764332"></a>

## boost::unordered::detail::table::recalculate_max_load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1337 · function

```
void boost::unordered::detail::table::recalculate_max_load()
```

AST · строки 1337–1351

```
1341 Объявляет — std::size_t const bc = buckets_.bucket_count();
1347 Записывает в max_load_ значение bc == 0 ? 0 : boost::unordered::detail::double_to_size( static_cast<double>(mlf_) * static_cast<double>(bc))
```

<a id="sym-1764333"></a>

## boost::unordered::detail::table::max_load_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1353 · function

```
void boost::unordered::detail::table::max_load_factor(float z)
```

AST · строки 1353–1358

```
1355 Вызывает BOOST_ASSERT(z > 0)
1356 Записывает в mlf_ значение (std::max)(z, minimum_max_load_factor)
1357 Вызывает recalculate_max_load()
```

<a id="sym-1764334"></a>

## boost::unordered::detail::table::table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1363 · function

```
boost::unordered::detail::table::table()
```

AST · строки 1363–1367

```
1364 Инициализирует — : functions(hasher(), key_equal()), size_(0), mlf_(1.0f), max_load_(0)
1366 Пустое тело функции.
```

<a id="sym-1764335"></a>

## boost::unordered::detail::table::table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1369 · function

```
boost::unordered::detail::table::table(std::size_t num_buckets,hasher const & hf,key_equal const & eq,value_allocator const & a)
```

AST · строки 1369–1375

```
1371 Инициализирует — : functions(hf, eq), size_(0), mlf_(1.0f), max_load_(0), buckets_(num_buckets, a)
1374 Вызывает recalculate_max_load()
```

<a id="sym-1764336"></a>

## boost::unordered::detail::table::table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1377 · function

```
boost::unordered::detail::table::table(table const & x,value_allocator const & a)
```

AST · строки 1377–1382

```
1378 Инициализирует — : functions(x), size_(0), mlf_(x.mlf_), max_load_(0), buckets_(x.size_, a)
1381 Вызывает recalculate_max_load()
```

<a id="sym-1764337"></a>

## boost::unordered::detail::table::table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1384 · function

```
boost::unordered::detail::table::table(table & x,boost::unordered::detail::move_tag m)
```

AST · строки 1384–1390

```
1385 Инициализирует — : functions(x, m), size_(x.size_), mlf_(x.mlf_), max_load_(x.max_load_), buckets_(std::move(x.buckets_))
1388 Записывает в x.size_ значение 0
1389 Записывает в x.max_load_ значение 0
```

<a id="sym-1764338"></a>

## boost::unordered::detail::table::table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1392 · function

```
boost::unordered::detail::table::table(table & x,value_allocator const & a,boost::unordered::detail::move_tag m)
```

AST · строки 1392–1398

```
1394 Инициализирует — : functions(x, m), size_(0), mlf_(x.mlf_), max_load_(0), buckets_(x.bucket_count(), a)
1397 Вызывает recalculate_max_load()
```

<a id="sym-1764339"></a>

## boost::unordered::detail::table::swap_allocators

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1403 · function

```
void boost::unordered::detail::table::swap_allocators(table & other,std::false_type)
```

AST · строки 1403–1411

```
1405 Вызывает boost::unordered::detail::func::ignore_unused_variable_warning(other)
1410 Вызывает BOOST_ASSERT(node_alloc() == other.node_alloc())
```

<a id="sym-1764340"></a>

## boost::unordered::detail::table::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1414 · function

```
void boost::unordered::detail::table::swap(table & x,std::false_type)
```

AST с фрагментами · строки 1414–1435

```
1416 Если (this == &x)
1417   Завершает вызов без значения
1420 Вызывает this->construct_spare_functions(x.current_functions())
1421 Операция — BOOST_TRY { x.construct_spare_functions(this->current_functions())
```

<a id="sym-1764341"></a>

## boost::unordered::detail::table::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1438 · function

```
void boost::unordered::detail::table::swap(table & x,std::true_type)
```

AST · строки 1438–1445

```
1440 Вызывает buckets_.swap(x.buckets_)
1441 Вызывает boost::core::invoke_swap(size_, x.size_)
1442 Вызывает std::swap(mlf_, x.mlf_)
1443 Вызывает std::swap(max_load_, x.max_load_)
1444 Вызывает this->current_functions().swap(x.current_functions())
```

<a id="sym-1764342"></a>

## boost::unordered::detail::table::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1450 · function

```
void boost::unordered::detail::table::swap(table & x)
```

AST · строки 1450–1456

```
1452 Вызывает BOOST_ASSERT(boost::allocator_propagate_on_container_swap< node_allocator_type>::type::value || node_alloc() == x.node_alloc())
1455 Вызывает swap(x, std::integral_constant<bool, functions::nothrow_swappable>())
```

<a id="sym-1764343"></a>

## boost::unordered::detail::table::move_buckets_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1461 · function

```
void boost::unordered::detail::table::move_buckets_from(table & other)
```

AST · строки 1461–1470

```
1463 Записывает в buckets_ значение std::move(other.buckets_)
1465 Записывает в size_ значение other.size_
1466 Записывает в max_load_ значение other.max_load_
1468 Записывает в other.size_ значение 0
1469 Записывает в other.max_load_ значение 0
```

<a id="sym-1764344"></a>

## boost::unordered::detail::table::move_construct_buckets

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1473 · function

```
void boost::unordered::detail::table::move_construct_buckets(table & src)
```

AST · строки 1473–1499

```
1475 Если (this->node_alloc() == src.node_alloc())
1476   Вызывает move_buckets_from(src)
1477   Завершает вызов без значения
1480 Если (src.size_ == 0)
1481   Завершает вызов без значения
1484 Вызывает BOOST_ASSERT(buckets_.bucket_count() == src.buckets_.bucket_count())
1486 Вызывает this->reserve(src.size_)
1487 Цикл — for (iterator pos = src.begin(); pos != src.end(); ++pos)
1488   Объявляет — node_tmp b(detail::func::construct_node( this->node_alloc(), std::move(pos.p->value())), this->node_alloc());
1492   Объявляет — const_key_type& k = this->get_key(b.node_);
1493   Объявляет — std::size_t key_hash = this->hash(k);
1495   Объявляет — bucket_iterator itb = buckets_.at(buckets_.position(key_hash));
1496   Вызывает buckets_.insert_node(itb, b.release())
1497   Операция — ++size_
```

<a id="sym-1764345"></a>

## boost::unordered::detail::table::~table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1504 · function

```
boost::unordered::detail::table::~table()
```

Передаёт управление delete_buckets без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1504–1504

```
1504 Вызывает delete_buckets()
```

<a id="sym-1764346"></a>

## boost::unordered::detail::table::delete_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1506 · function

```
void boost::unordered::detail::table::delete_node(node_pointer p)
```

AST · строки 1506–1514

```
1508 Объявляет — node_allocator_type alloc = this->node_alloc();
1510 Объявляет — value_allocator val_alloc(alloc);
1511 Вызывает boost::allocator_destroy(val_alloc, p->value_ptr())
1512 Вызывает boost::unordered::detail::func::destroy(boost::to_address(p))
1513 Вызывает boost::allocator_deallocate(alloc, p, 1)
```

<a id="sym-1764347"></a>

## boost::unordered::detail::table::delete_buckets

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1516 · function

```
void boost::unordered::detail::table::delete_buckets()
```

AST · строки 1516–1529

```
1518 Объявляет — iterator pos = begin(), last = this->end();
1519 Цикл — for (; pos != last;)
1520   Объявляет — node_pointer p = pos.p;
1521   Объявляет — bucket_iterator itb = pos.itb;
1522   Операция — ++pos
1523   Вызывает buckets_.extract_node(itb, p)
1524   Вызывает delete_node(p)
1525   Операция — --size_
1528 Вызывает buckets_.clear()
```

<a id="sym-1764348"></a>

## boost::unordered::detail::table::clear_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1534 · prototype

```
void boost::unordered::detail::table::clear_impl()
```

[Разбор связанной реализации](symbols-1765.md#sym-1764409)

<a id="sym-1764349"></a>

## boost::unordered::detail::table::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1540 · function

```
void boost::unordered::detail::table::assign(table const & x,UniqueType is_unique)
```

AST · строки 1540–1549

```
1542 Операция — typedef typename boost::allocator_propagate_on_container_copy_assignment< node_allocator_type>::type pocca;
1546 Если (this != &x)
1547   Вызывает assign(x, is_unique, std::integral_constant<bool, pocca::value>())
```

<a id="sym-1764350"></a>

## boost::unordered::detail::table::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1552 · function

```
void boost::unordered::detail::table::assign(table const & x,UniqueType is_unique,std::false_type)
```

AST с фрагментами · строки 1552–1572

```
1555 Вызывает this->construct_spare_functions(x.current_functions())
1556 Операция — BOOST_TRY { mlf_ = x.mlf_
1559 Вызывает recalculate_max_load()
1561 Вызывает this->reserve_for_insert(x.size_)
1562 Вызывает this->clear_impl()
```

<a id="sym-1764351"></a>

## boost::unordered::detail::table::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1575 · function

```
void boost::unordered::detail::table::assign(table const & x,UniqueType is_unique,std::true_type)
```

AST · строки 1575–1600

```
1577 Если (node_alloc() == x.node_alloc())
1578   Вызывает buckets_.reset_allocator(x.node_alloc())
1579   Вызывает assign(x, is_unique, std::false_type())
1580 Иначе
1581   Объявляет — bucket_array_type new_buckets(x.size_, x.node_alloc());
1582   Вызывает this->construct_spare_functions(x.current_functions())
1583   Вызывает this->switch_functions()
1587   Вызывает delete_buckets()
1588   Вызывает buckets_.reset_allocator(x.node_alloc())
1589   Записывает в buckets_ значение std::move(new_buckets)
1592   Записывает в mlf_ значение x.mlf_
1593   Вызывает reserve(x.size_)
1596   Если (x.size_)
1597     Вызывает copy_buckets(x, is_unique)
```

<a id="sym-1764352"></a>

## boost::unordered::detail::table::move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1603 · function

```
void boost::unordered::detail::table::move_assign(table & x,UniqueType is_unique)
```

AST · строки 1603–1611

```
1605 Если (this != &x)
1606   Вызывает move_assign(x, is_unique, std::integral_constant<bool, boost::allocator_propagate_on_container_move_assignment< node_allocator_type>::type::value>())
```

<a id="sym-1764353"></a>

## boost::unordered::detail::table::move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1615 · function

```
void boost::unordered::detail::table::move_assign(table & x,UniqueType,std::true_type)
```

AST · строки 1615–1628

```
1617 Если (!functions::nothrow_move_assignable)
1618   Вызывает this->construct_spare_functions(x.current_functions())
1619   Вызывает this->switch_functions()
1620 Иначе
1621   Вызывает this->current_functions().move_assign(x.current_functions())
1623 Вызывает delete_buckets()
1625 Вызывает buckets_.reset_allocator(x.buckets_.get_node_allocator())
1626 Записывает в mlf_ значение x.mlf_
1627 Вызывает move_buckets_from(x)
```

<a id="sym-1764354"></a>

## boost::unordered::detail::table::move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1632 · function

```
void boost::unordered::detail::table::move_assign(table & x,UniqueType is_unique,std::false_type)
```

AST · строки 1632–1639

```
1634 Если (node_alloc() == x.node_alloc())
1635   Вызывает move_assign_equal_alloc(x)
1636 Иначе
1637   Вызывает move_assign_realloc(x, is_unique)
```

<a id="sym-1764355"></a>

## boost::unordered::detail::table::move_assign_equal_alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1641 · function

```
void boost::unordered::detail::table::move_assign_equal_alloc(table & x)
```

AST · строки 1641–1652

```
1643 Если (!functions::nothrow_move_assignable)
1644   Вызывает this->construct_spare_functions(x.current_functions())
1645   Вызывает this->switch_functions()
1646 Иначе
1647   Вызывает this->current_functions().move_assign(x.current_functions())
1649 Вызывает delete_buckets()
1650 Записывает в mlf_ значение x.mlf_
1651 Вызывает move_buckets_from(x)
```

<a id="sym-1764356"></a>

## boost::unordered::detail::table::move_assign_realloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1655 · function

```
void boost::unordered::detail::table::move_assign_realloc(table & x,UniqueType is_unique)
```

AST с фрагментами · строки 1655–1675

```
1657 Вызывает this->construct_spare_functions(x.current_functions())
1658 Операция — BOOST_TRY { mlf_ = x.mlf_
1661 Вызывает recalculate_max_load()
1662 Если (x.size_ > 0)
1663   Вызывает this->reserve_for_insert(x.size_)
1665 Вызывает this->clear_impl()
```

<a id="sym-1764357"></a>

## boost::unordered::detail::table::get_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1679 · function

```
const_key_type & boost::unordered::detail::table::get_key(node_pointer n) const
```

Границы Ctags · строки 1679–1682

```
1681 Возвращает extractor::extract(n->value())
```

<a id="sym-1764358"></a>

## boost::unordered::detail::table::hash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1684 · function

```
std::size_t boost::unordered::detail::table::hash(Key const & k) const
```

AST · строки 1684–1687

```
1686 Возвращает this->hash_function()(k)
```

<a id="sym-1764359"></a>

## boost::unordered::detail::table::find_node_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1692 · function

```
node_pointer boost::unordered::detail::table::find_node_impl(Key const & x,bucket_iterator itb) const
```

AST · строки 1692–1705

```
1694 Объявляет — node_pointer p = node_pointer();
1695 Если (itb != buckets_.end())
1696   Объявляет — key_equal const& pred = this->key_eq();
1697   Записывает в p значение itb->next
1698   Цикл — for (; p; p = p->next)
1699     Если (pred(x, extractor::extract(p->value())))
1700       Выходит из ближайшего цикла или switch — break;
1704 Возвращает p
```

<a id="sym-1764360"></a>

## boost::unordered::detail::table::find_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1707 · function

```
node_pointer boost::unordered::detail::table::find_node(Key const & k) const
```

AST · строки 1707–1711

```
1709 Объявляет — std::size_t const key_hash = this->hash(k);
1710 Возвращает find_node_impl(k, buckets_.at(buckets_.position(key_hash)))
```

<a id="sym-1764361"></a>

## boost::unordered::detail::table::find_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1713 · function

```
node_pointer boost::unordered::detail::table::find_node(const_key_type & k,bucket_iterator itb) const
```

Возвращает результат find_node_impl с аргументами k, itb. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1713–1716

```
1715 Возвращает find_node_impl(k, itb)
```

<a id="sym-1764362"></a>

## boost::unordered::detail::table::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1718 · function

```
iterator boost::unordered::detail::table::find(Key const & k) const
```

AST · строки 1718–1722

```
1720 Возвращает this->transparent_find( k, this->hash_function(), this->key_eq())
```

<a id="sym-1764363"></a>

## boost::unordered::detail::table::transparent_find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1725 · function

```
iterator boost::unordered::detail::table::transparent_find(Key const & k,Hash const & h,Pred const & pred) const
```

AST · строки 1725–1739

```
1728 Если (size_ > 0)
1729   Объявляет — std::size_t const key_hash = h(k);
1730   Объявляет — bucket_iterator itb = buckets_.at(buckets_.position(key_hash));
1731   Цикл — for (node_pointer p = itb->next; p; p = p->next)
1732     Если (BOOST_LIKELY(pred(k, extractor::extract(p->value()))))
1733       Возвращает iterator(p, itb)
1738 Возвращает this->end()
```

<a id="sym-1764364"></a>

## boost::unordered::detail::table::find_prev

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1742 · function

```
node_pointer * boost::unordered::detail::table::find_prev(Key const & key,bucket_iterator itb)
```

AST · строки 1742–1755

```
1744 Если (size_ > 0)
1745   Объявляет — key_equal pred = this->key_eq();
1746   Цикл — for (node_pointer* pp = std::addressof(itb->next); *pp; pp = std::addressof((*pp)->next))
1748     Если (pred(key, extractor::extract((*pp)->value())))
1749       Возвращает pp
1753 Операция — typedef node_pointer* node_pointer_pointer;
1754 Возвращает node_pointer_pointer()
```

<a id="sym-1764365"></a>

## boost::unordered::detail::table::extract_by_key_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1759 · function

```
node_pointer boost::unordered::detail::table::extract_by_key_impl(Key const & k)
```

AST · строки 1759–1770

```
1761 Объявляет — iterator it = this->find(k);
1762 Если (it == this->end())
1763   Возвращает node_pointer()
1766 Вызывает buckets_.extract_node(it.itb, it.p)
1767 Операция — --size_
1769 Возвращает it.p
```

<a id="sym-1764366"></a>

## boost::unordered::detail::table::transfer_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1773 · function

```
void boost::unordered::detail::table::transfer_node(node_pointer p,bucket_type &,bucket_array_type & new_buckets)
```

AST · строки 1773–1780

```
1776 Объявляет — const_key_type& key = extractor::extract(p->value());
1777 Объявляет — std::size_t const h = this->hash(key);
1778 Объявляет — bucket_iterator itnewb = new_buckets.at(new_buckets.position(h));
1779 Вызывает new_buckets.insert_node(itnewb, p)
```

<a id="sym-1764367"></a>

## boost::unordered::detail::table::min_buckets

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1782 · function

```
std::size_t boost::unordered::detail::table::min_buckets(std::size_t num_elements,float mlf)
```

AST · строки 1782–1791

```
1784 Объявляет — std::size_t num_buckets = static_cast<std::size_t>( std::ceil(static_cast<float>(num_elements) / mlf));
1787 Если (num_buckets == 0 && num_elements > 0)
1788   Записывает в num_buckets значение 1
1790 Возвращает num_buckets
```

<a id="sym-1764368"></a>

## boost::unordered::detail::table::rehash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1793 · prototype

```
void boost::unordered::detail::table::rehash(std::size_t)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764410)

<a id="sym-1764369"></a>

## boost::unordered::detail::table::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1794 · prototype

```
void boost::unordered::detail::table::reserve(std::size_t)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764411)

<a id="sym-1764370"></a>

## boost::unordered::detail::table::reserve_for_insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1795 · prototype

```
void boost::unordered::detail::table::reserve_for_insert(std::size_t)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764412)

<a id="sym-1764371"></a>

## boost::unordered::detail::table::rehash_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1796 · prototype

```
void boost::unordered::detail::table::rehash_impl(std::size_t)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764413)

<a id="sym-1764372"></a>

## boost::unordered::detail::table::equals_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1803 · function

```
bool boost::unordered::detail::table::equals_unique(table const & other) const
```

AST · строки 1803–1821

```
1805 Если (this->size_ != other.size_)
1806   Возвращает false
1808 Объявляет — c_iterator pos = this->begin();
1809 Объявляет — c_iterator last = this->end();
1811 Цикл с условием — while (pos != last)
1812   Объявляет — node_pointer p = pos.p;
1813   Объявляет — node_pointer p2 = other.find_node(this->get_key(p));
1814   Если (!p2 || !(p->value() == p2->value()))
1815     Возвращает false
1817   Операция — ++pos
1820 Возвращает true
```

<a id="sym-1764373"></a>

## boost::unordered::detail::table::emplace_hint_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1826 · function

```
iterator boost::unordered::detail::table::emplace_hint_unique(c_iterator hint,const_key_type & k,Args &&...args)
```

AST · строки 1826–1834

```
1829 Если (hint.p && this->key_eq()(k, this->get_key(hint.p)))
1830   Возвращает iterator(hint.p, hint.itb)
1831 Иначе
1832   Возвращает emplace_unique(k, std::forward<Args>(args)...).first
```

<a id="sym-1764374"></a>

## boost::unordered::detail::table::emplace_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1837 · function

```
emplace_return boost::unordered::detail::table::emplace_unique(const_key_type & k,Args &&...args)
```

AST · строки 1837–1861

```
1839 Объявляет — std::size_t key_hash = this->hash(k);
1840 Объявляет — bucket_iterator itb = buckets_.at(buckets_.position(key_hash));
1841 Объявляет — node_pointer pos = this->find_node_impl(k, itb);
1843 Если (pos)
1844   Возвращает emplace_return(iterator(pos, itb), false)
1845 Иначе
1846   Объявляет — node_tmp b(boost::unordered::detail::func::construct_node_from_args( this->node_alloc(), std::forward<Args>(args)...), this->node_alloc());
1850   Если (size_ + 1 > max_load_)
1851     Вызывает reserve(size_ + 1)
1852     Записывает в itb значение buckets_.at(buckets_.position(key_hash))
1855   Объявляет — node_pointer p = b.release();
1856   Вызывает buckets_.insert_node(itb, p)
1857   Операция — ++size_
1859   Возвращает emplace_return(iterator(p, itb), true)
```

<a id="sym-1764375"></a>

## boost::unordered::detail::table::emplace_hint_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1864 · function

```
iterator boost::unordered::detail::table::emplace_hint_unique(c_iterator hint,no_key,Args &&...args)
```

AST · строки 1864–1892

```
1866 Объявляет — node_tmp b(boost::unordered::detail::func::construct_node_from_args( this->node_alloc(), std::forward<Args>(args)...), this->node_alloc());
1870 Объявляет — const_key_type& k = this->get_key(b.node_);
1871 Если (hint.p && this->key_eq()(k, this->get_key(hint.p)))
1872   Возвращает iterator(hint.p, hint.itb)
1875 Объявляет — std::size_t const key_hash = this->hash(k);
1876 Объявляет — bucket_iterator itb = buckets_.at(buckets_.position(key_hash));
1878 Объявляет — node_pointer p = this->find_node_impl(k, itb);
1879 Если (p)
1880   Возвращает iterator(p, itb)
1883 Если (size_ + 1 > max_load_)
1884   Вызывает this->reserve(size_ + 1)
1885   Записывает в itb значение buckets_.at(buckets_.position(key_hash))
1888 Записывает в p значение b.release()
1889 Вызывает buckets_.insert_node(itb, p)
1890 Операция — ++size_
1891 Возвращает iterator(p, itb)
```

<a id="sym-1764376"></a>

## boost::unordered::detail::table::emplace_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1895 · function

```
emplace_return boost::unordered::detail::table::emplace_unique(no_key,Args &&...args)
```

AST · строки 1895–1921

```
1897 Объявляет — node_tmp b(boost::unordered::detail::func::construct_node_from_args( this->node_alloc(), std::forward<Args>(args)...), this->node_alloc());
1901 Объявляет — const_key_type& k = this->get_key(b.node_);
1902 Объявляет — std::size_t key_hash = this->hash(k);
1904 Объявляет — bucket_iterator itb = buckets_.at(buckets_.position(key_hash));
1905 Объявляет — node_pointer pos = this->find_node_impl(k, itb);
1907 Если (pos)
1908   Возвращает emplace_return(iterator(pos, itb), false)
1909 Иначе
1910   Если (size_ + 1 > max_load_)
1911     Вызывает reserve(size_ + 1)
1912     Записывает в itb значение buckets_.at(buckets_.position(key_hash))
1915   Объявляет — node_pointer p = b.release();
1916   Вызывает buckets_.insert_node(itb, p)
1917   Операция — ++size_
1919   Возвращает emplace_return(iterator(p, itb), true)
```

<a id="sym-1764377"></a>

## boost::unordered::detail::table::emplace_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1924 · function

```
emplace_return boost::unordered::detail::table::emplace_unique(converting_key,K && k,V && v)
```

AST · строки 1924–1931

```
1926 Операция — using alloc_cted = allocator_constructed<node_allocator_type, typename Types::key_type>;
1928 Объявляет — alloc_cted key(this->node_alloc(), std::forward<K>(k));
1929 Возвращает emplace_unique( key.value(), std::move(key.value()), std::forward<V>(v))
```

<a id="sym-1764378"></a>

## boost::unordered::detail::table::try_emplace_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1933 · function

```
emplace_return boost::unordered::detail::table::try_emplace_unique(Key && k)
```

AST · строки 1933–1962

```
1935 Объявляет — std::size_t key_hash = this->hash(k);
1936 Объявляет — bucket_iterator itb = buckets_.at(buckets_.position(key_hash));
1938 Объявляет — node_pointer pos = this->find_node_impl(k, itb);
1940 Если (pos)
1941   Возвращает emplace_return(iterator(pos, itb), false)
1942 Иначе
1943   Объявляет — node_allocator_type alloc = node_alloc();
1945   Объявляет — value_type* dispatch = BOOST_NULLPTR;
1947   Объявляет — node_tmp tmp(detail::func::construct_node_from_key( dispatch, alloc, std::forward<Key>(k)), alloc);
1951   Если (size_ + 1 > max_load_)
1952     Вызывает reserve(size_ + 1)
1953     Записывает в itb значение buckets_.at(buckets_.position(key_hash))
1956   Объявляет — node_pointer p = tmp.release();
1957   Вызывает buckets_.insert_node(itb, p)
1959   Операция — ++size_
1960   Возвращает emplace_return(iterator(p, itb), true)
```

<a id="sym-1764379"></a>

## boost::unordered::detail::table::try_emplace_hint_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1965 · function

```
iterator boost::unordered::detail::table::try_emplace_hint_unique(c_iterator hint,Key && k)
```

AST · строки 1965–1972

```
1967 Если (hint.p && this->key_eq()(extractor::extract(*hint), k))
1968   Возвращает iterator(hint.p, hint.itb)
1969 Иначе
1970   Возвращает try_emplace_unique(k).first
```

<a id="sym-1764380"></a>

## boost::unordered::detail::table::try_emplace_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 1975 · function

```
emplace_return boost::unordered::detail::table::try_emplace_unique(Key && k,Args &&...args)
```

AST · строки 1975–2001

```
1977 Объявляет — std::size_t key_hash = this->hash(k);
1978 Объявляет — bucket_iterator itb = buckets_.at(buckets_.position(key_hash));
1980 Объявляет — node_pointer pos = this->find_node_impl(k, itb);
1982 Если (pos)
1983   Возвращает emplace_return(iterator(pos, itb), false)
1986 Объявляет — node_tmp b( boost::unordered::detail::func::construct_node_pair_from_args( this->node_alloc(), k, std::forward<Args>(args)...), this->node_alloc());
1991 Если (size_ + 1 > max_load_)
1992   Вызывает reserve(size_ + 1)
1993   Записывает в itb значение buckets_.at(buckets_.position(key_hash))
1996 Записывает в pos значение b.release()
1998 Вызывает buckets_.insert_node(itb, pos)
1999 Операция — ++size_
2000 Возвращает emplace_return(iterator(pos, itb), true)
```

<a id="sym-1764381"></a>

## boost::unordered::detail::table::try_emplace_hint_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 2004 · function

```
iterator boost::unordered::detail::table::try_emplace_hint_unique(c_iterator hint,Key && k,Args &&...args)
```

AST · строки 2004–2012

```
2007 Если (hint.p && this->key_eq()(hint->first, k))
2008   Возвращает iterator(hint.p, hint.itb)
2009 Иначе
2010   Возвращает try_emplace_unique(k, std::forward<Args>(args)...).first
```

<a id="sym-1764382"></a>

## boost::unordered::detail::table::insert_or_assign_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 2015 · function

```
emplace_return boost::unordered::detail::table::insert_or_assign_unique(Key && k,M && obj)
```

AST · строки 2015–2041

```
2017 Объявляет — std::size_t key_hash = this->hash(k);
2018 Объявляет — bucket_iterator itb = buckets_.at(buckets_.position(key_hash));
2020 Объявляет — node_pointer p = this->find_node_impl(k, itb);
2021 Если (p)
2022   Записывает в p->value().second значение std::forward<M>(obj)
2023   Возвращает emplace_return(iterator(p, itb), false)
2026 Объявляет — node_tmp b( boost::unordered::detail::func::construct_node_pair( this->node_alloc(), std::forward<Key>(k), std::forward<M>(obj)), node_alloc());
2031 Если (size_ + 1 > max_load_)
2032   Вызывает reserve(size_ + 1)
2033   Записывает в itb значение buckets_.at(buckets_.position(key_hash))
2036 Записывает в p значение b.release()
2038 Вызывает buckets_.insert_node(itb, p)
2039 Операция — ++size_
2040 Возвращает emplace_return(iterator(p, itb), true)
```

<a id="sym-1764383"></a>

## boost::unordered::detail::table::move_insert_node_type_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 2044 · function

```
void boost::unordered::detail::table::move_insert_node_type_unique(NodeType & np,InsertReturnType & result)
```

AST · строки 2044–2077

```
2047 Если (!np)
2048   Записывает в result.position значение this->end()
2049   Записывает в result.inserted значение false
2050   Завершает вызов без значения
2053 Объявляет — const_key_type& k = this->get_key(np.ptr_);
2054 Объявляет — std::size_t const key_hash = this->hash(k);
2055 Объявляет — bucket_iterator itb = buckets_.at(buckets_.position(key_hash));
2056 Объявляет — node_pointer p = this->find_node_impl(k, itb);
2058 Если (p)
2059   Объявляет — iterator pos(p, itb);
2060   Записывает в result.node значение std::move(np)
2061   Записывает в result.position значение pos
2062   Записывает в result.inserted значение false
2063   Завершает вызов без значения
2066 Вызывает this->reserve_for_insert(size_ + 1)
2068 Записывает в p значение np.ptr_
2069 Записывает в itb значение buckets_.at(buckets_.position(key_hash))
2071 Вызывает buckets_.insert_node(itb, p)
2072 Записывает в np.ptr_ значение node_pointer()
2073 Операция — ++size_
2075 Записывает в result.position значение iterator(p, itb)
2076 Записывает в result.inserted значение true
```

<a id="sym-1764384"></a>

## boost::unordered::detail::table::move_insert_node_type_with_hint_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 2080 · function

```
iterator boost::unordered::detail::table::move_insert_node_type_with_hint_unique(c_iterator hint,NodeType & np)
```

AST · строки 2080–2110

```
2083 Если (!np)
2084   Возвращает this->end()
2087 Объявляет — const_key_type& k = this->get_key(np.ptr_);
2088 Если (hint.p && this->key_eq()(k, this->get_key(hint.p)))
2089   Возвращает iterator(hint.p, hint.itb)
2092 Объявляет — std::size_t const key_hash = this->hash(k);
2093 Объявляет — bucket_iterator itb = buckets_.at(buckets_.position(key_hash));
2094 Объявляет — node_pointer p = this->find_node_impl(k, itb);
2095 Если (p)
2096   Возвращает iterator(p, itb)
2099 Записывает в p значение np.ptr_
2101 Если (size_ + 1 > max_load_)
2102   Вызывает this->reserve(size_ + 1)
2103   Записывает в itb значение buckets_.at(buckets_.position(key_hash))
2106 Вызывает buckets_.insert_node(itb, p)
2107 Операция — ++size_
2108 Записывает в np.ptr_ значение node_pointer()
2109 Возвращает iterator(p, itb)
```

<a id="sym-1764385"></a>

## boost::unordered::detail::table::merge_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 2113 · function

```
void boost::unordered::detail::table::merge_unique(boost::unordered::detail::table<Types2> & other)
```

AST · строки 2113–2145

```
2115 Операция — typedef boost::unordered::detail::table<Types2> other_table;
2116 Вызывает BOOST_UNORDERED_STATIC_ASSERT( (std::is_same<node_type, typename other_table::node_type>::value))
2118 Вызывает BOOST_ASSERT(this->node_alloc() == other.node_alloc())
2120 Если (other.size_ == 0)
2121   Завершает вызов без значения
2124 Вызывает this->reserve_for_insert(size_ + other.size_)
2126 Объявляет — iterator last = other.end();
2127 Цикл — for (iterator pos = other.begin(); pos != last;)
2128   Объявляет — const_key_type& key = other.get_key(pos.p);
2129   Объявляет — std::size_t const key_hash = this->hash(key);
2131   Объявляет — bucket_iterator itb = buckets_.at(buckets_.position(key_hash));
2133   Если (this->find_node_impl(key, itb))
2134     Операция — ++pos
2135     Переходит к следующей итерации — continue;
2138   Объявляет — iterator old = pos;
2139   Операция — ++pos
2141   Объявляет — node_pointer p = other.extract_by_iterator_unique(old);
2142   Вызывает buckets_.insert_node(itb, p)
2143   Операция — ++size_
```

<a id="sym-1764386"></a>

## boost::unordered::detail::table::insert_range_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 2154 · function

```
void boost::unordered::detail::table::insert_range_unique(no_key,InputIt i,InputIt j)
```

AST · строки 2154–2181

```
2156 Объявляет — hasher const& hf = this->hash_function();
2157 Объявляет — node_allocator_type alloc = this->node_alloc();
2159 Цикл — for (; i != j; ++i)
2160   Объявляет — node_tmp tmp(detail::func::construct_node(alloc, *i), alloc);
2162   Объявляет — value_type const& value = tmp.node_->value();
2163   Объявляет — const_key_type& key = extractor::extract(value);
2164   Объявляет — std::size_t const h = hf(key);
2166   Объявляет — bucket_iterator itb = buckets_.at(buckets_.position(h));
2167   Объявляет — node_pointer it = find_node_impl(key, itb);
2168   Если (it)
2169     Переходит к следующей итерации — continue;
2172   Если (size_ + 1 > max_load_)
2173     Вызывает reserve(size_ + 1)
2174     Записывает в itb значение buckets_.at(buckets_.position(h))
2177   Объявляет — node_pointer nptr = tmp.release();
2178   Вызывает buckets_.insert_node(itb, nptr)
2179   Операция — ++size_
```

<a id="sym-1764387"></a>

## boost::unordered::detail::table::extract_by_iterator_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 2186 · function

```
node_pointer boost::unordered::detail::table::extract_by_iterator_unique(c_iterator i)
```

AST · строки 2186–2195

```
2188 Объявляет — node_pointer p = i.p;
2189 Объявляет — bucket_iterator itb = i.itb;
2191 Вызывает buckets_.extract_node(itb, p)
2192 Операция — --size_
2194 Возвращает p
```

<a id="sym-1764388"></a>

## boost::unordered::detail::table::erase_key_unique_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 2201 · function

```
std::size_t boost::unordered::detail::table::erase_key_unique_impl(Key const & k)
```

AST · строки 2201–2214

```
2203 Объявляет — bucket_iterator itb = buckets_.at(buckets_.position(this->hash(k)));
2204 Объявляет — node_pointer* pp = this->find_prev(k, itb);
2205 Если (!pp)
2206   Возвращает 0
2209 Объявляет — node_pointer p = *pp;
2210 Вызывает buckets_.extract_node_after(itb, pp)
2211 Вызывает this->delete_node(p)
2212 Операция — --size_
2213 Возвращает 1
```

<a id="sym-1764389"></a>

## boost::unordered::detail::table::erase_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 2216 · function

```
iterator boost::unordered::detail::table::erase_node(c_iterator pos)
```

AST · строки 2216–2232

```
2218 Объявляет — c_iterator next = pos;
2219 Операция — ++next
2221 Объявляет — bucket_iterator itb = pos.itb;
2222 Объявляет — node_pointer* pp = std::addressof(itb->next);
2223 Цикл с условием — while (*pp != pos.p)
2224   Записывает в pp значение std::addressof((*pp)->next)
2227 Вызывает buckets_.extract_node_after(itb, pp)
2228 Вызывает this->delete_node(pos.p)
2229 Операция — --size_
2231 Возвращает iterator(next.p, next.itb)
```

<a id="sym-1764390"></a>

## boost::unordered::detail::table::erase_nodes_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 2234 · function

```
iterator boost::unordered::detail::table::erase_nodes_range(c_iterator first,c_iterator last)
```

AST · строки 2234–2271

```
2236 Если (first == last)
2237   Возвращает iterator(last.p, last.itb)
2244 Объявляет — bucket_iterator itb = first.itb;
2245 Объявляет — node_pointer* pp = std::addressof(itb->next);
2246 Цикл с условием — while (*pp != first.p)
2247   Записывает в pp значение std::addressof((*pp)->next)
2250 Цикл с условием — while (*pp != last.p)
2251   Объявляет — node_pointer p = *pp;
2252   Записывает в *pp значение (*pp)->next
2254   Вызывает this->delete_node(p)
2255   Операция — --size_
2257   Объявляет — bool const at_end = !(*pp);
2258   Объявляет — bool const is_empty_bucket = !itb->next;
2260   Если (at_end)
2261     Если (is_empty_bucket)
2262       Вызывает buckets_.unlink_bucket(itb++)
2263     Иначе
2264       Операция — ++itb
2266     Записывает в pp значение std::addressof(itb->next)
2270 Возвращает iterator(last.p, last.itb)
```

<a id="sym-1764391"></a>

## boost::unordered::detail::table::copy_buckets

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 2276 · function

```
void boost::unordered::detail::table::copy_buckets(table const & src,std::true_type)
```

AST · строки 2276–2295

```
2278 Вызывает BOOST_ASSERT(size_ == 0)
2280 Вызывает this->reserve_for_insert(src.size_)
2282 Цикл — for (iterator pos = src.begin(); pos != src.end(); ++pos)
2283   Объявляет — value_type const& value = *pos;
2284   Объявляет — const_key_type& key = extractor::extract(value);
2285   Объявляет — std::size_t const key_hash = this->hash(key);
2287   Объявляет — bucket_iterator itb = buckets_.at(buckets_.position(key_hash));
2289   Объявляет — node_allocator_type alloc = this->node_alloc();
2290   Объявляет — node_tmp tmp(detail::func::construct_node(alloc, value), alloc);
2292   Вызывает buckets_.insert_node(itb, tmp.release())
2293   Операция — ++size_
```

<a id="sym-1764392"></a>

## boost::unordered::detail::table::move_assign_buckets

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 2297 · function

```
void boost::unordered::detail::table::move_assign_buckets(table & src,std::true_type)
```

AST · строки 2297–2318

```
2299 Вызывает BOOST_ASSERT(size_ == 0)
2300 Вызывает BOOST_ASSERT(max_load_ >= src.size_)
2302 Объявляет — iterator last = src.end();
2303 Объявляет — node_allocator_type alloc = this->node_alloc();
2305 Цикл — for (iterator pos = src.begin(); pos != last; ++pos)
2306   Объявляет — value_type value = std::move(*pos);
2307   Объявляет — const_key_type& key = extractor::extract(value);
2308   Объявляет — std::size_t const key_hash = this->hash(key);
2310   Объявляет — bucket_iterator itb = buckets_.at(buckets_.position(key_hash));
2312   Объявляет — node_tmp tmp( detail::func::construct_node(alloc, std::move(value)), alloc);
2315   Вызывает buckets_.insert_node(itb, tmp.release())
2316   Операция — ++size_
```

<a id="sym-1764393"></a>

## boost::unordered::detail::table::equals_equiv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 2325 · function

```
bool boost::unordered::detail::table::equals_equiv(table const & other) const
```

AST · строки 2325–2349

```
2327 Если (this->size_ != other.size_)
2328   Возвращает false
2330 Объявляет — iterator last = this->end();
2331 Цикл — for (iterator n1 = this->begin(); n1 != last;)
2332   Объявляет — const_key_type& k = extractor::extract(*n1);
2333   Объявляет — iterator n2 = other.find(k);
2334   Если (n2 == other.end())
2335     Возвращает false
2338   Объявляет — iterator end1 = this->next_group(k, n1);
2339   Объявляет — iterator end2 = other.next_group(k, n2);
2341   Если (!group_equals_equiv(n1, end1, n2, end2))
2342     Возвращает false
2345   Записывает в n1 значение end1
2348 Возвращает true
```

<a id="sym-1764394"></a>

## boost::unordered::detail::table::group_equals_equiv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 2351 · function

```
bool boost::unordered::detail::table::group_equals_equiv(iterator n1,iterator end1,iterator n2,iterator end2)
```

AST · строки 2351–2398

```
2354 Цикл — for (;;)
2355   Если (*n1 != *n2)
2356     Выходит из ближайшего цикла или switch — break;
2358   Операция — ++n1
2359   Операция — ++n2
2361   Если (n1 == end1)
2362     Возвращает n2 == end2
2364   Если (n2 == end2)
2365     Возвращает false
2368 Цикл — for (iterator n1a = n1, n2a = n2;;)
2369   Операция — ++n1a
2370   Операция — ++n2a
2372   Если (n1a == end1)
2373     Если (n2a == end2)
2374       Выходит из ближайшего цикла или switch — break;
2375     Иначе
2376       Возвращает false
2379   Если (n2a == end2)
2380     Возвращает false
2383 Объявляет — iterator start = n1;
2384 Цикл — for (; n1 != end1; ++n1)
2385   Объявляет — value_type const& v = *n1;
2386   Если (!find_equiv(start, n1, v))
2387     Объявляет — std::size_t matches = count_equal_equiv(n2, end2, v);
2388     Если (!matches)
2389       Возвращает false
2391     Объявляет — iterator t = n1;
2392     Если (matches != 1 + count_equal_equiv(++t, end1, v))
2393       Возвращает false
2397 Возвращает true
```

<a id="sym-1764395"></a>

## boost::unordered::detail::table::find_equiv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 2400 · function

```
bool boost::unordered::detail::table::find_equiv(iterator n,iterator last,value_type const & v)
```

AST · строки 2400–2406

```
2402 Цикл — for (; n != last; ++n)
2403   Если (*n == v)
2404     Возвращает true
2405 Возвращает false
```

<a id="sym-1764396"></a>

## boost::unordered::detail::table::count_equal_equiv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 2408 · function

```
std::size_t boost::unordered::detail::table::count_equal_equiv(iterator n,iterator last,value_type const & v)
```

AST · строки 2408–2416

```
2411 Объявляет — std::size_t count = 0;
2412 Цикл — for (; n != last; ++n)
2413   Если (*n == v)
2414     Операция — ++count
2415 Возвращает count
```

<a id="sym-1764397"></a>

## boost::unordered::detail::table::emplace_equiv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 2420 · function

```
iterator boost::unordered::detail::table::emplace_equiv(node_pointer n)
```

AST · строки 2420–2436

```
2422 Объявляет — node_tmp a(n, this->node_alloc());
2423 Объявляет — const_key_type& k = this->get_key(a.node_);
2424 Объявляет — std::size_t key_hash = this->hash(k);
2425 Объявляет — bucket_iterator itb = buckets_.at(buckets_.position(key_hash));
2426 Объявляет — node_pointer hint = this->find_node_impl(k, itb);
2428 Если (size_ + 1 > max_load_)
2429   Вызывает this->reserve(size_ + 1)
2430   Записывает в itb значение buckets_.at(buckets_.position(key_hash))
2432 Объявляет — node_pointer p = a.release();
2433 Вызывает buckets_.insert_node_hint(itb, p, hint)
2434 Операция — ++size_
2435 Возвращает iterator(p, itb)
```

<a id="sym-1764398"></a>

## boost::unordered::detail::table::emplace_hint_equiv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 2438 · function

```
iterator boost::unordered::detail::table::emplace_hint_equiv(c_iterator hint,node_pointer n)
```

AST · строки 2438–2467

```
2440 Объявляет — node_tmp a(n, this->node_alloc());
2441 Объявляет — const_key_type& k = this->get_key(a.node_);
2442 Объявляет — bucket_iterator itb = hint.itb;
2443 Объявляет — node_pointer p = hint.p;
2445 Объявляет — std::size_t key_hash = 0u;
2447 Объявляет — bool const needs_rehash = (size_ + 1 > max_load_);
2448 Объявляет — bool const usable_hint = (p && this->key_eq()(k, this->get_key(p)));
2450 Если (!usable_hint)
2451   Записывает в key_hash значение this->hash(k)
2452   Записывает в itb значение buckets_.at(buckets_.position(key_hash))
2453   Записывает в p значение this->find_node_impl(k, itb)
2454 Иначе
2454   Если (usable_hint && needs_rehash)
2455     Записывает в key_hash значение this->hash(k)
2458 Если (needs_rehash)
2459   Вызывает this->reserve(size_ + 1)
2460   Записывает в itb значение buckets_.at(buckets_.position(key_hash))
2463 Вызывает a.release()
2464 Вызывает buckets_.insert_node_hint(itb, n, p)
2465 Операция — ++size_
2466 Возвращает iterator(n, itb)
```

<a id="sym-1764399"></a>

## boost::unordered::detail::table::emplace_no_rehash_equiv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 2469 · function

```
void boost::unordered::detail::table::emplace_no_rehash_equiv(node_pointer n)
```

AST · строки 2469–2480

```
2471 Вызывает BOOST_ASSERT(size_ + 1 <= max_load_)
2472 Объявляет — node_tmp a(n, this->node_alloc());
2473 Объявляет — const_key_type& k = this->get_key(a.node_);
2474 Объявляет — std::size_t key_hash = this->hash(k);
2475 Объявляет — bucket_iterator itb = buckets_.at(buckets_.position(key_hash));
2476 Объявляет — node_pointer hint = this->find_node_impl(k, itb);
2477 Объявляет — node_pointer p = a.release();
2478 Вызывает buckets_.insert_node_hint(itb, p, hint)
2479 Операция — ++size_
```

<a id="sym-1764400"></a>

## boost::unordered::detail::table::move_insert_node_type_equiv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 2483 · function

```
iterator boost::unordered::detail::table::move_insert_node_type_equiv(NodeType & np)
```

AST · строки 2483–2504

```
2485 Объявляет — iterator result;
2487 Если (np)
2488   Вызывает this->reserve_for_insert(size_ + 1)
2490   Объявляет — const_key_type& k = this->get_key(np.ptr_);
2491   Объявляет — std::size_t key_hash = this->hash(k);
2493   Объявляет — bucket_iterator itb = buckets_.at(buckets_.position(key_hash));
2495   Объявляет — node_pointer hint = this->find_node_impl(k, itb);
2496   Вызывает buckets_.insert_node_hint(itb, np.ptr_, hint)
2497   Операция — ++size_
2499   Записывает в result значение iterator(np.ptr_, itb)
2500   Записывает в np.ptr_ значение node_pointer()
2503 Возвращает result
```

<a id="sym-1764401"></a>

## boost::unordered::detail::table::move_insert_node_type_with_hint_equiv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 2507 · function

```
iterator boost::unordered::detail::table::move_insert_node_type_with_hint_equiv(c_iterator hint,NodeType & np)
```

AST · строки 2507–2534

```
2510 Объявляет — iterator result;
2511 Если (np)
2512   Объявляет — bucket_iterator itb = hint.itb;
2513   Объявляет — node_pointer pos = hint.p;
2514   Объявляет — const_key_type& k = this->get_key(np.ptr_);
2515   Объявляет — std::size_t key_hash = this->hash(k);
2516   Если (size_ + 1 > max_load_)
2517     Вызывает this->reserve(size_ + 1)
2518     Записывает в itb значение buckets_.at(buckets_.position(key_hash))
2521   Если (hint.p && this->key_eq()(k, this->get_key(hint.p)))
2522   Иначе
2523     Записывает в itb значение buckets_.at(buckets_.position(key_hash))
2524     Записывает в pos значение this->find_node_impl(k, itb)
2526   Вызывает buckets_.insert_node_hint(itb, np.ptr_, pos)
2527   Операция — ++size_
2528   Записывает в result значение iterator(np.ptr_, itb)
2530   Записывает в np.ptr_ значение node_pointer()
2533 Возвращает result
```

<a id="sym-1764402"></a>

## boost::unordered::detail::table::insert_range_equiv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 2543 · function

```
boost::unordered::detail::enable_if_forward<I,void>::type boost::unordered::detail::table::insert_range_equiv(I i,I j)
```

AST · строки 2543–2562

```
2545 Если (i == j)
2546   Завершает вызов без значения
2548 Объявляет — std::size_t distance = static_cast<std::size_t>(std::distance(i, j));
2549 Если (distance == 1)
2550   Вызывает emplace_equiv(boost::unordered::detail::func::construct_node( this->node_alloc(), *i))
2552 Иначе
2554   Вызывает this->reserve_for_insert(size_ + distance)
2556   Цикл — for (; i != j; ++i)
2557     Вызывает emplace_no_rehash_equiv( boost::unordered::detail::func::construct_node( this->node_alloc(), *i))
```

<a id="sym-1764403"></a>

## boost::unordered::detail::table::insert_range_equiv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 2566 · function

```
boost::unordered::detail::disable_if_forward<I,void>::type boost::unordered::detail::table::insert_range_equiv(I i,I j)
```

AST · строки 2566–2572

```
2568 Цикл — for (; i != j; ++i)
2569   Вызывает emplace_equiv(boost::unordered::detail::func::construct_node( this->node_alloc(), *i))
```

<a id="sym-1764404"></a>

## boost::unordered::detail::table::extract_by_iterator_equiv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 2577 · function

```
node_pointer boost::unordered::detail::table::extract_by_iterator_equiv(c_iterator n)
```

AST · строки 2577–2584

```
2579 Объявляет — node_pointer p = n.p;
2580 Объявляет — bucket_iterator itb = n.itb;
2581 Вызывает buckets_.extract_node(itb, p)
2582 Операция — --size_
2583 Возвращает p
```

<a id="sym-1764405"></a>

## boost::unordered::detail::table::erase_key_equiv_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 2591 · function

```
std::size_t boost::unordered::detail::table::erase_key_equiv_impl(Key const & k)
```

AST · строки 2591–2612

```
2593 Объявляет — std::size_t deleted_count = 0;
2595 Объявляет — bucket_iterator itb = buckets_.at(buckets_.position(this->hash(k)));
2596 Объявляет — node_pointer* pp = this->find_prev(k, itb);
2597 Если (pp)
2598   Цикл с условием — while (*pp && this->key_eq()(this->get_key(*pp), k))
2599     Объявляет — node_pointer p = *pp;
2600     Записывает в *pp значение (*pp)->next
2602     Вызывает this->delete_node(p)
2603     Операция — --size_
2604     Операция — ++deleted_count
2607   Если (!itb->next)
2608     Вызывает buckets_.unlink_bucket(itb)
2611 Возвращает deleted_count
```

<a id="sym-1764406"></a>

## boost::unordered::detail::table::erase_key_equiv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 2614 · function

```
std::size_t boost::unordered::detail::table::erase_key_equiv(const_key_type & k)
```

Возвращает результат this->erase_key_equiv_impl с аргументами k. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2614–2617

```
2616 Возвращает this->erase_key_equiv_impl(k)
```

<a id="sym-1764407"></a>

## boost::unordered::detail::table::copy_buckets

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 2622 · function

```
void boost::unordered::detail::table::copy_buckets(table const & src,std::false_type)
```

AST · строки 2622–2641

```
2624 Вызывает BOOST_ASSERT(size_ == 0)
2626 Вызывает this->reserve_for_insert(src.size_)
2628 Объявляет — iterator last = src.end();
2629 Цикл — for (iterator pos = src.begin(); pos != last; ++pos)
2630   Объявляет — value_type const& value = *pos;
2631   Объявляет — const_key_type& key = extractor::extract(value);
2632   Объявляет — std::size_t const key_hash = this->hash(key);
2634   Объявляет — bucket_iterator itb = buckets_.at(buckets_.position(key_hash));
2635   Объявляет — node_allocator_type alloc = this->node_alloc();
2636   Объявляет — node_tmp tmp(detail::func::construct_node(alloc, value), alloc);
2637   Объявляет — node_pointer hint = this->find_node_impl(key, itb);
2638   Вызывает buckets_.insert_node_hint(itb, tmp.release(), hint)
2639   Операция — ++size_
```

<a id="sym-1764408"></a>

## boost::unordered::detail::table::move_assign_buckets

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 2643 · function

```
void boost::unordered::detail::table::move_assign_buckets(table & src,std::false_type)
```

AST · строки 2643–2665

```
2645 Вызывает BOOST_ASSERT(size_ == 0)
2646 Вызывает BOOST_ASSERT(max_load_ >= src.size_)
2648 Объявляет — iterator last = src.end();
2649 Объявляет — node_allocator_type alloc = this->node_alloc();
2651 Цикл — for (iterator pos = src.begin(); pos != last; ++pos)
2652   Объявляет — value_type value = std::move(*pos);
2653   Объявляет — const_key_type& key = extractor::extract(value);
2654   Объявляет — std::size_t const key_hash = this->hash(key);
2656   Объявляет — bucket_iterator itb = buckets_.at(buckets_.position(key_hash));
2658   Объявляет — node_pointer hint = this->find_node_impl(key, itb);
2659   Объявляет — node_tmp tmp( detail::func::construct_node(alloc, std::move(value)), alloc);
2662   Вызывает buckets_.insert_node_hint(itb, tmp.release(), hint)
2663   Операция — ++size_
```

<a id="sym-1764409"></a>

## boost::unordered::detail::table::clear_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 2671 · function

```
void boost::unordered::detail::table::clear_impl()
```

AST · строки 2671–2686

```
2673 Объявляет — bucket_iterator itb = buckets_.begin(), last = buckets_.end();
2674 Цикл — for (; itb != last;)
2675   Объявляет — bucket_iterator next_itb = itb;
2676   Операция — ++next_itb
2677   Объявляет — node_pointer* pp = std::addressof(itb->next);
2678   Цикл с условием — while (*pp)
2679     Объявляет — node_pointer p = *pp;
2680     Вызывает buckets_.extract_node_after(itb, pp)
2681     Вызывает this->delete_node(p)
2682     Операция — --size_
2684   Записывает в itb значение next_itb
```

<a id="sym-1764410"></a>

## boost::unordered::detail::table::rehash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 2694 · function

```
void boost::unordered::detail::table::rehash(std::size_t num_buckets)
```

AST · строки 2694–2702

```
2696 Записывает в num_buckets значение buckets_.bucket_count_for( (std::max)(min_buckets(size_, mlf_), num_buckets))
2699 Если (num_buckets != this->bucket_count())
2700   Вызывает this->rehash_impl(num_buckets)
```

<a id="sym-1764411"></a>

## boost::unordered::detail::table::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 2705 · function

```
void boost::unordered::detail::table::reserve(std::size_t num_elements)
```

AST · строки 2705–2709

```
2707 Объявляет — std::size_t num_buckets = min_buckets(num_elements, mlf_);
2708 Вызывает this->rehash(num_buckets)
```

<a id="sym-1764412"></a>

## boost::unordered::detail::table::reserve_for_insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 2712 · function

```
void boost::unordered::detail::table::reserve_for_insert(std::size_t num_elements)
```

AST · строки 2712–2720

```
2714 Если (num_elements > max_load_)
2715   Объявляет — std::size_t const num_buckets = static_cast<std::size_t>( 1.0f + std::ceil(static_cast<float>(num_elements) / mlf_));
2718   Вызывает this->rehash_impl(num_buckets)
```

<a id="sym-1764413"></a>

## boost::unordered::detail::table::rehash_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 2723 · function

```
void boost::unordered::detail::table::rehash_impl(std::size_t num_buckets)
```

AST с фрагментами · строки 2723–2765

```
2725 Объявляет — bucket_array_type new_buckets( num_buckets, buckets_.get_allocator());
2728 Операция — BOOST_TRY { boost::unordered::detail::span<bucket_type> bspan = buckets_.raw()
2732 Объявляет — bucket_type* pos = bspan.data;
2733 Объявляет — std::size_t size = bspan.size;
2734 Объявляет — bucket_type* last = pos + size;
2736 Цикл — for (; pos != last; ++pos)
2737   Объявляет — bucket_type& b = *pos;
2738   Цикл — for (node_pointer p = b.next; p;)
2739     Объявляет — node_pointer next_p = p->next;
2740     Вызывает transfer_node(p, b, new_buckets)
2741     Записывает в p значение next_p
2742     Записывает в b.next значение p
```

<a id="sym-1764414"></a>

## boost::unordered::detail::is_key::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 2785 · prototype

```
choice1::type boost::unordered::detail::is_key::test(T2 const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1764415"></a>

## boost::unordered::detail::is_key::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 2786 · prototype

```
choice2::type boost::unordered::detail::is_key::test(Key const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1764416"></a>

## boost::unordered::detail::set_extractor::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 2802 · function

```
key_type const & boost::unordered::detail::set_extractor::extract(value_type const & v)
```

Границы Ctags · строки 2802–2802

```
2802 Возвращает v
```

<a id="sym-1764417"></a>

## boost::unordered::detail::set_extractor::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 2804 · function

```
key_type const & boost::unordered::detail::set_extractor::extract(value_type && v)
```

Границы Ctags · строки 2804–2804

```
2804 Возвращает v
```

<a id="sym-1764418"></a>

## boost::unordered::detail::set_extractor::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 2806 · function

```
no_key boost::unordered::detail::set_extractor::extract()
```

Возвращает результат no_key без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2806–2806

```
2806 Возвращает no_key()
```

<a id="sym-1764419"></a>

## boost::unordered::detail::set_extractor::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 2808 · function

```
no_key boost::unordered::detail::set_extractor::extract(Arg const &)
```

Возвращает результат no_key без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2808–2811

```
2810 Возвращает no_key()
```

<a id="sym-1764420"></a>

## boost::unordered::detail::set_extractor::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 2814 · function

```
no_key boost::unordered::detail::set_extractor::extract(Arg1 const &,Arg2 const &,Args const &...)
```

Возвращает результат no_key без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2814–2817

```
2816 Возвращает no_key()
```

<a id="sym-1764421"></a>

## boost::unordered::detail::map_extractor::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 2826 · function

```
key_type const & boost::unordered::detail::map_extractor::extract(value_type const & v)
```

Границы Ctags · строки 2826–2826

```
2826 Возвращает v.first
```

<a id="sym-1764422"></a>

## boost::unordered::detail::map_extractor::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 2829 · function

```
key_type const & boost::unordered::detail::map_extractor::extract(std::pair<key_type,Second> const & v)
```

Границы Ctags · строки 2829–2832

```
2831 Возвращает v.first
```

<a id="sym-1764423"></a>

## boost::unordered::detail::map_extractor::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 2835 · function

```
key_type const & boost::unordered::detail::map_extractor::extract(std::pair<key_type const,Second> const & v)
```

Границы Ctags · строки 2835–2839

```
2838 Возвращает v.first
```

<a id="sym-1764424"></a>

## boost::unordered::detail::map_extractor::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 2842 · function

```
key_type const & boost::unordered::detail::map_extractor::extract(key_type const & k,Arg1 const &)
```

Границы Ctags · строки 2842–2845

```
2844 Возвращает k
```

<a id="sym-1764425"></a>

## boost::unordered::detail::map_extractor::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 2847 · function

```
no_key boost::unordered::detail::map_extractor::extract()
```

Возвращает результат no_key без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2847–2847

```
2847 Возвращает no_key()
```

<a id="sym-1764426"></a>

## boost::unordered::detail::map_extractor::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 2849 · function

```
no_key boost::unordered::detail::map_extractor::extract(Arg const &)
```

Возвращает результат no_key без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2849–2852

```
2851 Возвращает no_key()
```

<a id="sym-1764427"></a>

## boost::unordered::detail::map_extractor::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 2859 · function

```
std::conditional<(is_similar<Arg1,key_type>::value||is_complete_and_move_constructible<key_type>::value),converting_key,no_key>::type boost::unordered::detail::map_extractor::extract(Arg1 const &,Arg2 const &)
```

AST · строки 2859–2862

```
2861 Возвращает {}
```

<a id="sym-1764428"></a>

## boost::unordered::detail::map_extractor::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 2865 · function

```
no_key boost::unordered::detail::map_extractor::extract(Arg1 const &,Arg2 const &,Arg3 const &,Args const &...)
```

Возвращает результат no_key без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2865–2869

```
2868 Возвращает no_key()
```

<a id="sym-1764429"></a>

## boost::unordered::detail::map_extractor::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 2872 · function

```
no_key boost::unordered::detail::map_extractor::extract(std::piecewise_construct_t,Tuple<> const &,T2 const &)
```

Возвращает результат no_key без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2872–2876

```
2875 Возвращает no_key()
```

<a id="sym-1764430"></a>

## boost::unordered::detail::map_extractor::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 2880 · function

```
boost::unordered::detail::map_extractor::extract(std::piecewise_construct_t,Tuple<T,Args...> const & k,T2 const &)
```

AST с фрагментами · строки 2880–2888

```
2886 Объявляет — using std::get;
2887 Возвращает typename is_key<key_type, T>::type(get<0>(k))
```

<a id="sym-1764431"></a>

## boost::unordered::detail::erase_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/implementation.hpp, строка 2892 · function

```
Container::size_type boost::unordered::detail::erase_if(Container & c,Predicate & pred)
```

AST · строки 2892–2908

```
2894 Операция — typedef typename Container::size_type size_type;
2895 Операция — typedef typename Container::iterator iterator;
2897 Объявляет — size_type const size = c.size();
2899 Цикл — for (iterator pos = c.begin(), last = c.end(); pos != last;)
2900   Если (pred(*pos))
2901     Записывает в pos значение c.erase(pos)
2902   Иначе
2903     Операция — ++pos
2907 Возвращает (size - c.size())
```

<a id="sym-1764432"></a>

## boost::unordered::detail::mulx64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/mulx.hpp, строка 25 · function

```
boost::uint64_t boost::unordered::detail::mulx64(boost::uint64_t x,boost::uint64_t y)
```

AST · строки 25–30

```
27 Объявляет — boost::uint64_t r2;
28 Объявляет — boost::uint64_t r = _umul128( x, y, &r2 );
29 Возвращает r ^ r2
```

<a id="sym-1764433"></a>

## boost::unordered::detail::mulx32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/mulx.hpp, строка 81 · function

```
boost::uint32_t boost::unordered::detail::mulx32(boost::uint32_t x,boost::uint32_t y)
```

AST · строки 81–94

```
83 Объявляет — boost::uint64_t r = (boost::uint64_t)x * y;
85 Ветка препроцессора — #if defined(__MSVC_RUNTIME_CHECKS)
87   Возвращает (boost::uint32_t)(r & UINT32_MAX) ^ (boost::uint32_t)(r >> 32)
89   Ветка препроцессора — #else
91     Возвращает (boost::uint32_t)r ^ (boost::uint32_t)(r >> 32)
```

<a id="sym-1764434"></a>

## boost::unordered::detail::mulx

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/mulx.hpp, строка 106 · function

```
std::size_t boost::unordered::detail::mulx(std::size_t x)
```

AST · строки 106–119

```
108 Ветка препроцессора — #if defined(BOOST_UNORDERED_64B_ARCHITECTURE)
111   Возвращает (std::size_t)mulx64( (boost::uint64_t)x, 0x9E3779B97F4A7C15ull )
113   Ветка препроцессора — #else /* 32 bits assumed */
116     Возвращает mulx32( x, 0xE817FB2Du )
```

<a id="sym-1764435"></a>

## boost::unordered::detail::narrow_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/narrow_cast.hpp, строка 22 · function

```
To boost::unordered::detail::narrow_cast(From x)
```

AST с фрагментами · строки 22–38

```
24 Вызывает BOOST_UNORDERED_STATIC_ASSERT(std::is_integral<From>::value)
25 Вызывает BOOST_UNORDERED_STATIC_ASSERT(std::is_integral<To>::value)
26 Вызывает BOOST_UNORDERED_STATIC_ASSERT(sizeof(From)>=sizeof(To))
28 Возвращает static_cast<To>( x #if defined(__MSVC_RUNTIME_CHECKS) /* Avoids VS's "Run-Time Check Failure #1 - A cast to a smaller data type
     * has caused a loss of data." */ &static_cast<typename std::make_unsigned<To>::type>(~static_cast<To>(0)) #endif )
```

<a id="sym-1764436"></a>

## boost::unordered::detail::opt_storage::opt_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/opt_storage.hpp, строка 20 · function

```
boost::unordered::detail::opt_storage::opt_storage()
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-1764437"></a>

## boost::unordered::detail::opt_storage::~opt_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/opt_storage.hpp, строка 21 · function

```
boost::unordered::detail::opt_storage::~opt_storage()
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-1764438"></a>

## boost::unordered::detail::opt_storage::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/opt_storage.hpp, строка 23 · function

```
T * boost::unordered::detail::opt_storage::address()
```

Возвращает результат std::addressof с аргументами t_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает std::addressof(t_)
```

<a id="sym-1764439"></a>

## boost::unordered::detail::opt_storage::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/opt_storage.hpp, строка 24 · function

```
T const * boost::unordered::detail::opt_storage::address() const
```

Возвращает результат std::addressof с аргументами t_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает std::addressof(t_)
```

<a id="sym-1764440"></a>

## boost::unordered::detail::prime_fmod_size::position

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/prime_fmod.hpp, строка 71 · function

```
std::size_t boost::unordered::detail::prime_fmod_size::position(std::size_t hash)
```

AST · строки 71–74

```
73 Возвращает hash % Size
```

<a id="sym-1764441"></a>

## boost::unordered::detail::prime_fmod_size::size_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/prime_fmod.hpp, строка 121 · function

```
std::size_t boost::unordered::detail::prime_fmod_size::size_index(std::size_t n)
```

AST · строки 121–130

```
123 Объявляет — std::size_t i = 0;
124 Цикл — for (; i < (sizes_len - 1); ++i)
125   Если (sizes[i] >= n)
126     Выходит из ближайшего цикла или switch — break;
129 Возвращает i
```

<a id="sym-1764442"></a>

## boost::unordered::detail::prime_fmod_size::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/prime_fmod.hpp, строка 132 · function

```
std::size_t boost::unordered::detail::prime_fmod_size::size(std::size_t size_index)
```

Возвращает результат индексирования sizes значением size_index. Проверка допустимости индекса внутри оператора [] зависит от типа sizes.

AST · строки 132–135

```
134 Возвращает sizes[size_index]
```

<a id="sym-1764443"></a>

## boost::unordered::detail::prime_fmod_size::get_remainder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/prime_fmod.hpp, строка 147 · function

```
boost::uint64_t boost::unordered::detail::prime_fmod_size::get_remainder(boost::uint64_t fractional,boost::uint32_t d)
```

AST · строки 147–166

```
150 Ветка препроцессора — #if defined(_MSC_VER)
153   Возвращает __umulh(fractional, d)
154   Ветка препроцессора — #elif defined(BOOST_HAS_INT128)
155     Возвращает static_cast<boost::uint64_t>( ((boost::uint128_type)fractional * d) >> 64)
157     Ветка препроцессора — #else
161       Объявляет — boost::uint64_t r1 = (fractional & UINT32_MAX) * d;
162       Объявляет — boost::uint64_t r2 = (fractional >> 32) * d;
163       Обновляет r2 операцией += с r1 >> 32
164       Возвращает r2 >> 32
```

<a id="sym-1764444"></a>

## boost::unordered::detail::prime_fmod_size::fast_modulo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/prime_fmod.hpp, строка 168 · function

```
boost::uint32_t boost::unordered::detail::prime_fmod_size::fast_modulo(boost::uint32_t a,boost::uint64_t M,boost::uint32_t d)
```

AST · строки 168–173

```
171 Объявляет — boost::uint64_t fractional = M * a;
172 Возвращает (boost::uint32_t)(get_remainder(fractional, d))
```

<a id="sym-1764445"></a>

## boost::unordered::detail::prime_fmod_size::position

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/prime_fmod.hpp, строка 176 · function

```
std::size_t boost::unordered::detail::prime_fmod_size::position(std::size_t hash,std::size_t size_index)
```

AST · строки 176–191

```
179 Ветка препроцессора — #if defined(BOOST_UNORDERED_FCA_HAS_64B_SIZE_T)
180   Объявляет — std::size_t sizes_under_32bit = inv_sizes32_len;
181   Если (BOOST_LIKELY(size_index < sizes_under_32bit))
182     Возвращает fast_modulo(narrow_cast<boost::uint32_t>(hash) + narrow_cast<boost::uint32_t>(hash >> 32), inv_sizes32[size_index], boost::uint32_t(sizes[size_index]))
185   Иначе
186     Возвращает positions[size_index - sizes_under_32bit](hash)
188   Ветка препроцессора — #else
189     Возвращает positions[size_index](hash)
```

<a id="sym-1764446"></a>

## boost::unordered::detail::serialization_version::serialization_version

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/serialization_version.hpp, строка 31 · function

```
boost::unordered::detail::serialization_version::serialization_version()
```

AST · строки 31–32

```
31 Инициализирует — : value(boost::serialization::version<serialization_version>::value)
32 Пустое тело функции.
```

<a id="sym-1764447"></a>

## boost::unordered::detail::serialization_version::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/serialization_version.hpp, строка 34 · function

```
serialization_version & boost::unordered::detail::serialization_version::operator =(unsigned int x)
```

Границы Ctags · строки 34–34

```
34 Записывает в value значение x
34 Возвращает *this
```

<a id="sym-1764448"></a>

## boost::unordered::detail::serialization_version::operator unsigned int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/serialization_version.hpp, строка 36 · function

```
boost::unordered::detail::serialization_version::operator unsigned int() const
```

Границы Ctags · строки 36–36

```
36 Возвращает value
```

<a id="sym-1764449"></a>

## boost::unordered::detail::serialization_version::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/serialization_version.hpp, строка 42 · function

```
void boost::unordered::detail::serialization_version::serialize(Archive & ar,unsigned int version)
```

Передаёт управление core::split_member с аргументами ar,*this,version. Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает core::split_member(ar,*this,version)
```

<a id="sym-1764450"></a>

## boost::unordered::detail::serialization_version::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/serialization_version.hpp, строка 48 · function

```
void boost::unordered::detail::serialization_version::save(Archive &,unsigned int) const
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-1764451"></a>

## boost::unordered::detail::serialization_version::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/serialization_version.hpp, строка 51 · function

```
void boost::unordered::detail::serialization_version::load(Archive &,unsigned int version)
```

Выполняет присваивание this->value из version. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 51–54

```
53 Записывает в this->value значение version
```

<a id="sym-1764452"></a>

## boost::serialization::version::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/serialization_version.hpp, строка 67 · prototype

```
boost::serialization::version::BOOST_STATIC_CONSTANT(int,value=version<T>::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1764453"></a>

## boost::unordered::detail::adapt_insert_return_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/serialize_container.hpp, строка 37 · function

```
std::pair<Iterator,bool> boost::unordered::detail::adapt_insert_return_type(Iterator it)
```

AST · строки 37–40

```
39 Возвращает std::pair<Iterator,bool>(it,true)
```

<a id="sym-1764454"></a>

## boost::unordered::detail::adapt_insert_return_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/serialize_container.hpp, строка 43 · function

```
std::pair<Iterator,bool> boost::unordered::detail::adapt_insert_return_type(std::pair<Iterator,bool> p)
```

AST · строки 43–46

```
45 Возвращает p
```

<a id="sym-1764455"></a>

## boost::unordered::detail::load_or_save_unordered_set::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/serialize_container.hpp, строка 53 · function

```
void boost::unordered::detail::load_or_save_unordered_set::operator ()(Archive & ar,const Set & x,unsigned int) const
```

AST · строки 53–69

```
55 Операция — typedef typename Set::value_type value_type;
56 Операция — typedef typename Set::const_iterator const_iterator;
58 Объявляет — const std::size_t s=x.size();
59 Объявляет — const serialization_version<value_type> value_version;
61 Операция — ar<<core::make_nvp("count",s)
62 Операция — ar<<core::make_nvp("value_version",value_version)
64 Цикл — for(const_iterator first=x.begin(),last=x.end();first!=last;++first)
65   Вызывает core::save_construct_data_adl(ar,std::addressof(*first),value_version)
66   Операция — ar<<core::make_nvp("item",*first)
67   Вызывает serialization_track(ar,first)
```

<a id="sym-1764456"></a>

## boost::unordered::detail::load_or_save_unordered_set::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/serialize_container.hpp, строка 75 · function

```
void boost::unordered::detail::load_or_save_unordered_set::operator ()(Archive & ar,Set & x,unsigned int) const
```

AST · строки 75–99

```
77 Операция — typedef typename Set::value_type value_type;
78 Операция — typedef typename Set::iterator iterator;
80 Объявляет — std::size_t s;
81 Объявляет — serialization_version<value_type> value_version;
83 Операция — ar>>core::make_nvp("count",s)
84 Операция — ar>>core::make_nvp("value_version",value_version)
86 Вызывает x.clear()
87 Вызывает x.reserve(s)
89 Цикл — for(std::size_t n=0;n<s;++n)
90   Объявляет — archive_constructed<value_type> value("item",ar,value_version);
92   Объявляет — std::pair<iterator,bool> p=adapt_insert_return_type( x.insert(std::move(value.get())));
94   Если (!p.second)
94     Вызывает throw_exception(bad_archive_exception())
95   Вызывает ar.reset_object_address( std::addressof(*p.first),std::addressof(value.get()))
97   Вызывает serialization_track(ar,p.first)
```

<a id="sym-1764457"></a>

## boost::unordered::detail::load_or_save_unordered_map::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/serialize_container.hpp, строка 107 · function

```
void boost::unordered::detail::load_or_save_unordered_map::operator ()(Archive & ar,const Map & x,unsigned int) const
```

AST · строки 107–138

```
109 Операция — typedef typename std::remove_const< typename Map::key_type>::type key_type;
111 Операция — typedef typename std::remove_const< typename Map::mapped_type>::type mapped_type;
113 Операция — typedef typename Map::const_iterator const_iterator;
115 Объявляет — const std::size_t s=x.size();
116 Объявляет — const serialization_version<key_type> key_version;
117 Объявляет — const serialization_version<mapped_type> mapped_version;
119 Операция — ar<<core::make_nvp("count",s)
120 Операция — ar<<core::make_nvp("key_version",key_version)
121 Операция — ar<<core::make_nvp("mapped_version",mapped_version)
123 Цикл — for(const_iterator first=x.begin(),last=x.end();first!=last;++first)
130   Вызывает core::save_construct_data_adl( ar,std::addressof(first->first),key_version)
132   Операция — ar<<core::make_nvp("key",first->first)
133   Вызывает core::save_construct_data_adl( ar,std::addressof(first->second),mapped_version)
135   Операция — ar<<core::make_nvp("mapped",first->second)
136   Вызывает serialization_track(ar,first)
```

<a id="sym-1764458"></a>

## boost::unordered::detail::load_or_save_unordered_map::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/serialize_container.hpp, строка 144 · function

```
void boost::unordered::detail::load_or_save_unordered_map::operator ()(Archive & ar,Map & x,unsigned int) const
```

AST · строки 144–176

```
146 Операция — typedef typename std::remove_const< typename Map::key_type>::type key_type;
148 Операция — typedef typename std::remove_const< typename Map::mapped_type>::type mapped_type;
150 Операция — typedef typename Map::iterator iterator;
152 Объявляет — std::size_t s;
153 Объявляет — serialization_version<key_type> key_version;
154 Объявляет — serialization_version<mapped_type> mapped_version;
156 Операция — ar>>core::make_nvp("count",s)
157 Операция — ar>>core::make_nvp("key_version",key_version)
158 Операция — ar>>core::make_nvp("mapped_version",mapped_version)
160 Вызывает x.clear()
161 Вызывает x.reserve(s)
163 Цикл — for(std::size_t n=0;n<s;++n)
164   Объявляет — archive_constructed<key_type> key("key",ar,key_version);
165   Объявляет — archive_constructed<mapped_type> mapped("mapped",ar,mapped_version);
167   Объявляет — std::pair<iterator,bool> p=adapt_insert_return_type( x.emplace(std::move(key.get()),std::move(mapped.get())));
169   Если (!p.second)
169     Вызывает throw_exception(bad_archive_exception())
170   Вызывает ar.reset_object_address( std::addressof(p.first->first),std::addressof(key.get()))
172   Вызывает ar.reset_object_address( std::addressof(p.first->second),std::addressof(mapped.get()))
174   Вызывает serialization_track(ar,p.first)
```

<a id="sym-1764459"></a>

## boost::unordered::detail::serialize_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/serialize_container.hpp, строка 191 · function

```
void boost::unordered::detail::serialize_container(Archive & ar,Container & x,unsigned int version)
```

AST · строки 191–198

```
193 Вызывает load_or_save_container< Container, std::is_same< typename Container::key_type,typename Container::value_type>::value, Archive::is_saving::value>()(ar,x,version)
```

<a id="sym-1764460"></a>

## boost::unordered::detail::load_or_save_fca_container::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/serialize_fca_container.hpp, строка 118 · function

```
void boost::unordered::detail::load_or_save_fca_container::operator ()(Archive & ar,Container & x,unsigned int version) const
```

Передаёт управление serialize_container с аргументами ar,x,version. Сам вызов записан как отдельная инструкция.

AST · строки 118–121

```
120 Вызывает serialize_container(ar,x,version)
```

<a id="sym-1764461"></a>

## boost::unordered::detail::load_or_save_fca_container::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/serialize_fca_container.hpp, строка 128 · function

```
void boost::unordered::detail::load_or_save_fca_container::operator ()(Archive & ar,Container & x,unsigned int version) const
```

AST · строки 128–142

```
130 Если (version==0)
131   Ветка препроцессора — #if defined(BOOST_UNORDERED_ENABLE_SERIALIZATION_COMPATIBILITY_V0)
132     Вызывает boost::serialization::stl::load_unordered_collection< Archive,Container,archive_input<Archive,Container> >(ar,x)
135     Ветка препроцессора — #else
136       Вызывает throw_exception(legacy_archive_exception())
139 Иначе
140   Вызывает serialize_container(ar,x,version)
```

<a id="sym-1764462"></a>

## boost::unordered::detail::serialize_fca_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/serialize_fca_container.hpp, строка 146 · function

```
void boost::unordered::detail::serialize_fca_container(Archive & ar,Container & x,unsigned int version)
```

AST · строки 146–150

```
148 Вызывает load_or_save_fca_container<Container,Archive::is_saving::value>()( ar,x,version)
```

<a id="sym-1764463"></a>

## boost::unordered::detail::serialization_tracker::serialization_tracker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/serialize_tracked_address.hpp, строка 38 · function

```
boost::unordered::detail::serialization_tracker::serialization_tracker()
```

AST · строки 38–38

```
38 Вызывает throw_exception(bad_archive_exception())
```

<a id="sym-1764464"></a>

## boost::unordered::detail::serialization_tracker::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/serialize_tracked_address.hpp, строка 41 · function

```
void boost::unordered::detail::serialization_tracker::serialize(Archive &,unsigned int)
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-1764465"></a>

## boost::unordered::detail::track_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/serialize_tracked_address.hpp, строка 45 · function

```
void boost::unordered::detail::track_address(Archive & ar,Ptr p)
```

AST · строки 45–58

```
47 Операция — typedef typename boost::pointer_traits<Ptr> ptr_traits;
48 Операция — typedef typename std::remove_const< typename ptr_traits::element_type>::type element_type;
51 Если (p)
52   Операция — ar&core::make_nvp( "address", *reinterpret_cast<serialization_tracker<element_type>*>( const_cast<element_type*>( boost::to_address(p))))
```

<a id="sym-1764466"></a>

## boost::unordered::detail::serialize_tracked_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/serialize_tracked_address.hpp, строка 61 · function

```
void boost::unordered::detail::serialize_tracked_address(Archive & ar,Ptr & p,std::true_type)
```

AST · строки 61–74

```
63 Операция — typedef typename boost::pointer_traits<Ptr> ptr_traits;
64 Операция — typedef typename std::remove_const< typename ptr_traits::element_type>::type element_type;
66 Операция — typedef serialization_tracker<element_type> tracker;
68 Объявляет — tracker* pt= const_cast<tracker*>( reinterpret_cast<const tracker*>( const_cast<const element_type*>( boost::to_address(p))));
73 Операция — ar<<core::make_nvp("pointer",pt)
```

<a id="sym-1764467"></a>

## boost::unordered::detail::serialize_tracked_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/serialize_tracked_address.hpp, строка 77 · function

```
void boost::unordered::detail::serialize_tracked_address(Archive & ar,Ptr & p,std::false_type)
```

AST · строки 77–90

```
79 Операция — typedef typename boost::pointer_traits<Ptr> ptr_traits;
80 Операция — typedef typename std::remove_const< typename ptr_traits::element_type>::type element_type;
82 Операция — typedef serialization_tracker<element_type> tracker;
84 Объявляет — tracker* pt;
85 Операция — ar>>core::make_nvp("pointer",pt)
86 Объявляет — element_type* pn=const_cast<element_type*>( reinterpret_cast<const element_type*>( const_cast<const tracker*>(pt)));
89 Записывает в p значение pn?ptr_traits::pointer_to(*pn):0
```

<a id="sym-1764468"></a>

## boost::unordered::detail::serialize_tracked_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/serialize_tracked_address.hpp, строка 93 · function

```
void boost::unordered::detail::serialize_tracked_address(Archive & ar,Ptr & p)
```

AST · строки 93–98

```
95 Вызывает serialize_tracked_address( ar,p, std::integral_constant<bool,Archive::is_saving::value>())
```

<a id="sym-1764469"></a>

## boost::unordered::detail::throw_out_of_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/throw_exception.hpp, строка 20 · function

```
BOOST_NOINLINE BOOST_NORETURN void boost::unordered::detail::throw_out_of_range(char const * message)
```

AST · строки 20–24

```
23 Вызывает boost::throw_exception(std::out_of_range(message))
```

<a id="sym-1764470"></a>

## boost::unordered::detail::as_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/type_traits.hpp, строка 225 · function

```
std::add_const<T>::type & boost::unordered::detail::as_const(T & t)
```

Границы Ctags · строки 225–228

```
227 Возвращает t
```

<a id="sym-1764471"></a>

## boost::unordered::detail::as_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/type_traits.hpp, строка 229 · prototype

```
void boost::unordered::detail::as_const(const T &&)
```

Явное объявление · строки 229–229

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1764472"></a>

## boost::unordered::detail::xmx

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/detail/xmx.hpp, строка 44 · function

```
std::size_t boost::unordered::detail::xmx(std::size_t x)
```

AST · строки 44–65

```
46 Ветка препроцессора — #if defined(BOOST_UNORDERED_64B_ARCHITECTURE)
48   Объявляет — boost::uint64_t z=(boost::uint64_t)x;
50   Обновляет z операцией ^= с z>>23
51   Обновляет z операцией *= с 0xff51afd7ed558ccdull
52   Обновляет z операцией ^= с z>>23
54   Возвращает (std::size_t)z
56   Ветка препроцессора — #else /* 32 bits assumed */
58     Обновляет x операцией ^= с x>>18
59     Обновляет x операцией *= с 0x56b5aaadu
60     Обновляет x операцией ^= с x>>16
62     Возвращает x
```

<a id="sym-1764473"></a>

## boost::unordered::unordered_flat_map::unordered_flat_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 84 · function

```
boost::unordered::unordered_flat_map::unordered_flat_map()
```

AST · строки 84–84

```
84 Инициализирует — : unordered_flat_map(0)
84 Пустое тело функции.
```

<a id="sym-1764474"></a>

## boost::unordered::unordered_flat_map::unordered_flat_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 86 · function

```
boost::unordered::unordered_flat_map::unordered_flat_map(size_type n,hasher const & h=hasher (),key_equal const & pred=key_equal (),allocator_type const & a=allocator_type ())
```

AST · строки 86–91

```
89 Инициализирует — : table_(n, h, pred, a)
90 Пустое тело функции.
```

<a id="sym-1764475"></a>

## boost::unordered::unordered_flat_map::unordered_flat_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 93 · function

```
boost::unordered::unordered_flat_map::unordered_flat_map(size_type n,allocator_type const & a)
```

AST · строки 93–96

```
94 Инициализирует — : unordered_flat_map(n, hasher(), key_equal(), a)
95 Пустое тело функции.
```

<a id="sym-1764476"></a>

## boost::unordered::unordered_flat_map::unordered_flat_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 98 · function

```
boost::unordered::unordered_flat_map::unordered_flat_map(size_type n,hasher const & h,allocator_type const & a)
```

AST · строки 98–101

```
99 Инициализирует — : unordered_flat_map(n, h, key_equal(), a)
100 Пустое тело функции.
```

<a id="sym-1764477"></a>

## boost::unordered::unordered_flat_map::unordered_flat_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 104 · function

```
boost::unordered::unordered_flat_map::unordered_flat_map(InputIterator f,InputIterator l,allocator_type const & a)
```

AST · строки 104–108

```
106 Инициализирует — : unordered_flat_map(f, l, size_type(0), hasher(), key_equal(), a)
107 Пустое тело функции.
```

<a id="sym-1764478"></a>

## boost::unordered::unordered_flat_map::unordered_flat_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 110 · function

```
boost::unordered::unordered_flat_map::unordered_flat_map(allocator_type const & a)
```

AST · строки 110–113

```
111 Инициализирует — : unordered_flat_map(0, a)
112 Пустое тело функции.
```

<a id="sym-1764479"></a>

## boost::unordered::unordered_flat_map::unordered_flat_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 116 · function

```
boost::unordered::unordered_flat_map::unordered_flat_map(Iterator first,Iterator last,size_type n=0,hasher const & h=hasher (),key_equal const & pred=key_equal (),allocator_type const & a=allocator_type ())
```

AST · строки 116–122

```
119 Инициализирует — : unordered_flat_map(n, h, pred, a)
121 Вызывает this->insert(first, last)
```

<a id="sym-1764480"></a>

## boost::unordered::unordered_flat_map::unordered_flat_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 125 · function

```
boost::unordered::unordered_flat_map::unordered_flat_map(Iterator first,Iterator last,size_type n,allocator_type const & a)
```

AST · строки 125–129

```
127 Инициализирует — : unordered_flat_map(first, last, n, hasher(), key_equal(), a)
128 Пустое тело функции.
```

<a id="sym-1764481"></a>

## boost::unordered::unordered_flat_map::unordered_flat_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 132 · function

```
boost::unordered::unordered_flat_map::unordered_flat_map(Iterator first,Iterator last,size_type n,hasher const & h,allocator_type const & a)
```

AST · строки 132–136

```
134 Инициализирует — : unordered_flat_map(first, last, n, h, key_equal(), a)
135 Пустое тело функции.
```

<a id="sym-1764482"></a>

## boost::unordered::unordered_flat_map::unordered_flat_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 138 · function

```
boost::unordered::unordered_flat_map::unordered_flat_map(unordered_flat_map const & other)
```

AST · строки 138–140

```
138 Инициализирует — : table_(other.table_)
139 Пустое тело функции.
```

<a id="sym-1764483"></a>

## boost::unordered::unordered_flat_map::unordered_flat_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 142 · function

```
boost::unordered::unordered_flat_map::unordered_flat_map(unordered_flat_map const & other,allocator_type const & a)
```

AST · строки 142–146

```
144 Инициализирует — : table_(other.table_, a)
145 Пустое тело функции.
```

<a id="sym-1764484"></a>

## boost::unordered::unordered_flat_map::unordered_flat_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 148 · function

```
boost::unordered::unordered_flat_map::unordered_flat_map(unordered_flat_map && other)
```

AST · строки 148–152

```
150 Инициализирует — : table_(std::move(other.table_))
151 Пустое тело функции.
```

<a id="sym-1764485"></a>

## boost::unordered::unordered_flat_map::unordered_flat_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 154 · function

```
boost::unordered::unordered_flat_map::unordered_flat_map(unordered_flat_map && other,allocator_type const & al)
```

AST · строки 154–157

```
155 Инициализирует — : table_(std::move(other.table_), al)
156 Пустое тело функции.
```

<a id="sym-1764486"></a>

## boost::unordered::unordered_flat_map::unordered_flat_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 159 · function

```
boost::unordered::unordered_flat_map::unordered_flat_map(std::initializer_list<value_type> ilist,size_type n=0,hasher const & h=hasher (),key_equal const & pred=key_equal (),allocator_type const & a=allocator_type ())
```

AST · строки 159–165

```
163 Инициализирует — : unordered_flat_map(ilist.begin(), ilist.end(), n, h, pred, a)
164 Пустое тело функции.
```

<a id="sym-1764487"></a>

## boost::unordered::unordered_flat_map::unordered_flat_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 167 · function

```
boost::unordered::unordered_flat_map::unordered_flat_map(std::initializer_list<value_type> il,allocator_type const & a)
```

AST · строки 167–171

```
169 Инициализирует — : unordered_flat_map(il, size_type(0), hasher(), key_equal(), a)
170 Пустое тело функции.
```

<a id="sym-1764488"></a>

## boost::unordered::unordered_flat_map::unordered_flat_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 173 · function

```
boost::unordered::unordered_flat_map::unordered_flat_map(std::initializer_list<value_type> init,size_type n,allocator_type const & a)
```

AST · строки 173–177

```
175 Инициализирует — : unordered_flat_map(init, n, hasher(), key_equal(), a)
176 Пустое тело функции.
```

<a id="sym-1764489"></a>

## boost::unordered::unordered_flat_map::unordered_flat_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 179 · function

```
boost::unordered::unordered_flat_map::unordered_flat_map(std::initializer_list<value_type> init,size_type n,hasher const & h,allocator_type const & a)
```

AST · строки 179–183

```
181 Инициализирует — : unordered_flat_map(init, n, h, key_equal(), a)
182 Пустое тело функции.
```

<a id="sym-1764490"></a>

## boost::unordered::unordered_flat_map::unordered_flat_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 186 · function

```
boost::unordered::unordered_flat_map::unordered_flat_map(concurrent_flat_map<Key,T,Hash,KeyEqual,Allocator> && other)
```

AST · строки 186–190

```
188 Инициализирует — : table_(std::move(other.table_))
189 Пустое тело функции.
```

<a id="sym-1764491"></a>

## boost::unordered::unordered_flat_map::~unordered_flat_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 192 · prototype

```
boost::unordered::unordered_flat_map::~unordered_flat_map()
```

Явное объявление · строки 192–192

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1764492"></a>

## boost::unordered::unordered_flat_map::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 194 · function

```
unordered_flat_map & boost::unordered::unordered_flat_map::operator =(unordered_flat_map const & other)
```

Границы Ctags · строки 194–198

```
196 Записывает в table_ значение other.table_
197 Возвращает *this
```

<a id="sym-1764493"></a>

## boost::unordered::unordered_flat_map::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 200 · function

```
unordered_flat_map & boost::unordered::unordered_flat_map::operator =(unordered_flat_map && other)
```

Границы Ctags · строки 200–205

```
203 Записывает в table_ значение std::move(other.table_)
204 Возвращает *this
```

<a id="sym-1764494"></a>

## boost::unordered::unordered_flat_map::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 207 · function

```
unordered_flat_map & boost::unordered::unordered_flat_map::operator =(std::initializer_list<value_type> il)
```

Границы Ctags · строки 207–212

```
209 Вызывает this->clear()
210 Вызывает this->insert(il.begin(), il.end())
211 Возвращает *this
```

<a id="sym-1764495"></a>

## boost::unordered::unordered_flat_map::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 214 · function

```
allocator_type boost::unordered::unordered_flat_map::get_allocator() const
```

Возвращает результат table_.get_allocator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–217

```
216 Возвращает table_.get_allocator()
```

<a id="sym-1764496"></a>

## boost::unordered::unordered_flat_map::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 222 · function

```
iterator boost::unordered::unordered_flat_map::begin()
```

Возвращает результат table_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–222

```
222 Возвращает table_.begin()
```

<a id="sym-1764497"></a>

## boost::unordered::unordered_flat_map::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 223 · function

```
const_iterator boost::unordered::unordered_flat_map::begin() const
```

Возвращает результат table_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–223

```
223 Возвращает table_.begin()
```

<a id="sym-1764498"></a>

## boost::unordered::unordered_flat_map::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 224 · function

```
const_iterator boost::unordered::unordered_flat_map::cbegin() const
```

Возвращает результат table_.cbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–224

```
224 Возвращает table_.cbegin()
```

<a id="sym-1764499"></a>

## boost::unordered::unordered_flat_map::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 226 · function

```
iterator boost::unordered::unordered_flat_map::end()
```

Возвращает результат table_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–226

```
226 Возвращает table_.end()
```

<a id="sym-1764500"></a>

## boost::unordered::unordered_flat_map::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 227 · function

```
const_iterator boost::unordered::unordered_flat_map::end() const
```

Возвращает результат table_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–227

```
227 Возвращает table_.end()
```

<a id="sym-1764501"></a>

## boost::unordered::unordered_flat_map::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 228 · function

```
const_iterator boost::unordered::unordered_flat_map::cend() const
```

Возвращает результат table_.cend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–228

```
228 Возвращает table_.cend()
```

<a id="sym-1764502"></a>

## boost::unordered::unordered_flat_map::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 233 · function

```
BOOST_ATTRIBUTE_NODISCARD bool boost::unordered::unordered_flat_map::empty() const
```

Возвращает результат table_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–236

```
235 Возвращает table_.empty()
```

<a id="sym-1764503"></a>

## boost::unordered::unordered_flat_map::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 238 · function

```
size_type boost::unordered::unordered_flat_map::size() const
```

Возвращает результат table_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–238

```
238 Возвращает table_.size()
```

<a id="sym-1764504"></a>

## boost::unordered::unordered_flat_map::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 240 · function

```
size_type boost::unordered::unordered_flat_map::max_size() const
```

Возвращает результат table_.max_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–240

```
240 Возвращает table_.max_size()
```

<a id="sym-1764505"></a>

## boost::unordered::unordered_flat_map::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 245 · function

```
void boost::unordered::unordered_flat_map::clear()
```

Передаёт управление table_.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 245–245

```
245 Вызывает table_.clear()
```

<a id="sym-1764506"></a>

## boost::unordered::unordered_flat_map::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 248 · function

```
decltype(table_.insert (std::forward<Ty> (value))) boost::unordered::unordered_flat_map::insert(Ty && value)
```

AST · строки 248–252

```
251 Возвращает table_.insert(std::forward<Ty>(value))
```

<a id="sym-1764507"></a>

## boost::unordered::unordered_flat_map::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 254 · function

```
BOOST_FORCEINLINE std::pair<iterator,bool> boost::unordered::unordered_flat_map::insert(init_type && value)
```

Границы Ctags · строки 254–257

```
256 Возвращает table_.insert(std::move(value))
```

<a id="sym-1764508"></a>

## boost::unordered::unordered_flat_map::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 260 · function

```
decltype(table_.insert (std::forward<Ty> (value)).first) boost::unordered::unordered_flat_map::insert(const_iterator,Ty && value)
```

AST · строки 260–264

```
263 Возвращает table_.insert(std::forward<Ty>(value)).first
```

<a id="sym-1764509"></a>

## boost::unordered::unordered_flat_map::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 266 · function

```
BOOST_FORCEINLINE iterator boost::unordered::unordered_flat_map::insert(const_iterator,init_type && value)
```

AST · строки 266–269

```
268 Возвращает table_.insert(std::move(value)).first
```

<a id="sym-1764510"></a>

## boost::unordered::unordered_flat_map::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 272 · function

```
BOOST_FORCEINLINE void boost::unordered::unordered_flat_map::insert(InputIterator first,InputIterator last)
```

AST · строки 272–277

```
274 Цикл — for (auto pos = first; pos != last; ++pos)
275   Вызывает table_.emplace(*pos)
```

<a id="sym-1764511"></a>

## boost::unordered::unordered_flat_map::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 279 · function

```
void boost::unordered::unordered_flat_map::insert(std::initializer_list<value_type> ilist)
```

AST · строки 279–282

```
281 Вызывает this->insert(ilist.begin(), ilist.end())
```

<a id="sym-1764512"></a>

## boost::unordered::unordered_flat_map::insert_or_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 285 · function

```
std::pair<iterator,bool> boost::unordered::unordered_flat_map::insert_or_assign(key_type const & key,M && obj)
```

AST · строки 285–293

```
287 Объявляет — auto ibp = table_.try_emplace(key, std::forward<M>(obj));
288 Если (ibp.second)
289   Возвращает ibp
291 Записывает в ibp.first->second значение std::forward<M>(obj)
292 Возвращает ibp
```

<a id="sym-1764513"></a>

## boost::unordered::unordered_flat_map::insert_or_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 296 · function

```
std::pair<iterator,bool> boost::unordered::unordered_flat_map::insert_or_assign(key_type && key,M && obj)
```

AST · строки 296–304

```
298 Объявляет — auto ibp = table_.try_emplace(std::move(key), std::forward<M>(obj));
299 Если (ibp.second)
300   Возвращает ibp
302 Записывает в ibp.first->second значение std::forward<M>(obj)
303 Возвращает ibp
```

<a id="sym-1764514"></a>

## boost::unordered::unordered_flat_map::insert_or_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 310 · function

```
boost::unordered::unordered_flat_map::insert_or_assign(K && k,M && obj)
```

AST · строки 310–318

```
312 Объявляет — auto ibp = table_.try_emplace(std::forward<K>(k), std::forward<M>(obj));
313 Если (ibp.second)
314   Возвращает ibp
316 Записывает в ibp.first->second значение std::forward<M>(obj)
317 Возвращает ibp
```

<a id="sym-1764515"></a>

## boost::unordered::unordered_flat_map::insert_or_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 321 · function

```
iterator boost::unordered::unordered_flat_map::insert_or_assign(const_iterator,key_type const & key,M && obj)
```

AST · строки 321–324

```
323 Возвращает this->insert_or_assign(key, std::forward<M>(obj)).first
```

<a id="sym-1764516"></a>

## boost::unordered::unordered_flat_map::insert_or_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 327 · function

```
iterator boost::unordered::unordered_flat_map::insert_or_assign(const_iterator,key_type && key,M && obj)
```

AST · строки 327–331

```
329 Возвращает this->insert_or_assign(std::move(key), std::forward<M>(obj)) .first
```

<a id="sym-1764517"></a>

## boost::unordered::unordered_flat_map::insert_or_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 337 · function

```
std::enable_if<boost::unordered::detail::are_transparent<K,hasher,key_equal>::value,iterator>::type boost::unordered::unordered_flat_map::insert_or_assign(const_iterator,K && k,M && obj)
```

AST · строки 337–341

```
339 Возвращает this->insert_or_assign(std::forward<K>(k), std::forward<M>(obj)) .first
```

<a id="sym-1764518"></a>

## boost::unordered::unordered_flat_map::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 344 · function

```
BOOST_FORCEINLINE std::pair<iterator,bool> boost::unordered::unordered_flat_map::emplace(Args &&...args)
```

Границы Ctags · строки 344–347

```
346 Возвращает table_.emplace(std::forward<Args>(args)...)
```

<a id="sym-1764519"></a>

## boost::unordered::unordered_flat_map::emplace_hint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 350 · function

```
BOOST_FORCEINLINE iterator boost::unordered::unordered_flat_map::emplace_hint(const_iterator,Args &&...args)
```

AST · строки 350–353

```
352 Возвращает table_.emplace(std::forward<Args>(args)...).first
```

<a id="sym-1764520"></a>

## boost::unordered::unordered_flat_map::try_emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 356 · function

```
BOOST_FORCEINLINE std::pair<iterator,bool> boost::unordered::unordered_flat_map::try_emplace(key_type const & key,Args &&...args)
```

Границы Ctags · строки 356–360

```
359 Возвращает table_.try_emplace(key, std::forward<Args>(args)...)
```

<a id="sym-1764521"></a>

## boost::unordered::unordered_flat_map::try_emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 363 · function

```
BOOST_FORCEINLINE std::pair<iterator,bool> boost::unordered::unordered_flat_map::try_emplace(key_type && key,Args &&...args)
```

Границы Ctags · строки 363–367

```
366 Возвращает table_.try_emplace(std::move(key), std::forward<Args>(args)...)
```

<a id="sym-1764522"></a>

## boost::unordered::unordered_flat_map::try_emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 374 · function

```
boost::unordered::unordered_flat_map::try_emplace(K && key,Args &&...args)
```

AST · строки 374–378

```
376 Возвращает table_.try_emplace( std::forward<K>(key), std::forward<Args>(args)...)
```

<a id="sym-1764523"></a>

## boost::unordered::unordered_flat_map::try_emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 381 · function

```
BOOST_FORCEINLINE iterator boost::unordered::unordered_flat_map::try_emplace(const_iterator,key_type const & key,Args &&...args)
```

AST · строки 381–385

```
384 Возвращает table_.try_emplace(key, std::forward<Args>(args)...).first
```

<a id="sym-1764524"></a>

## boost::unordered::unordered_flat_map::try_emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 388 · function

```
BOOST_FORCEINLINE iterator boost::unordered::unordered_flat_map::try_emplace(const_iterator,key_type && key,Args &&...args)
```

AST · строки 388–393

```
391 Возвращает table_.try_emplace(std::move(key), std::forward<Args>(args)...) .first
```

<a id="sym-1764525"></a>

## boost::unordered::unordered_flat_map::try_emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 400 · function

```
BOOST_FORCEINLINE typename std::enable_if<boost::unordered::detail::transparent_non_iterable<K,unordered_flat_map>::value,iterator>::type boost::unordered::unordered_flat_map::try_emplace(const_iterator,K && key,Args &&...args)
```

AST · строки 400–405

```
402 Возвращает table_ .try_emplace(std::forward<K>(key), std::forward<Args>(args)...) .first
```

<a id="sym-1764526"></a>

## boost::unordered::unordered_flat_map::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 407 · function

```
BOOST_FORCEINLINE typename table_type::erase_return_type boost::unordered::unordered_flat_map::erase(iterator pos)
```

Возвращает результат table_.erase с аргументами pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 407–411

```
410 Возвращает table_.erase(pos)
```

<a id="sym-1764527"></a>

## boost::unordered::unordered_flat_map::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 413 · function

```
BOOST_FORCEINLINE typename table_type::erase_return_type boost::unordered::unordered_flat_map::erase(const_iterator pos)
```

Возвращает результат table_.erase с аргументами pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 413–417

```
416 Возвращает table_.erase(pos)
```

<a id="sym-1764528"></a>

## boost::unordered::unordered_flat_map::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 419 · function

```
iterator boost::unordered::unordered_flat_map::erase(const_iterator first,const_iterator last)
```

AST · строки 419–425

```
421 Цикл с условием — while (first != last)
422   Вызывает this->erase(first++)
424 Возвращает iterator{detail::foa::const_iterator_cast_tag{}, last}
```

<a id="sym-1764529"></a>

## boost::unordered::unordered_flat_map::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 427 · function

```
BOOST_FORCEINLINE size_type boost::unordered::unordered_flat_map::erase(key_type const & key)
```

Возвращает результат table_.erase с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 427–430

```
429 Возвращает table_.erase(key)
```

<a id="sym-1764530"></a>

## boost::unordered::unordered_flat_map::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 436 · function

```
BOOST_FORCEINLINE typename std::enable_if<detail::transparent_non_iterable<K,unordered_flat_map>::value,size_type>::type boost::unordered::unordered_flat_map::erase(K const & key)
```

Возвращает результат table_.erase с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 436–439

```
438 Возвращает table_.erase(key)
```

<a id="sym-1764531"></a>

## boost::unordered::unordered_flat_map::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 441 · function

```
void boost::unordered::unordered_flat_map::swap(unordered_flat_map & rhs)
```

Передаёт управление table_.swap с аргументами rhs.table_. Сам вызов записан как отдельная инструкция.

AST · строки 441–445

```
444 Вызывает table_.swap(rhs.table_)
```

<a id="sym-1764532"></a>

## boost::unordered::unordered_flat_map::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 448 · function

```
void boost::unordered::unordered_flat_map::merge(unordered_flat_map<key_type,mapped_type,H2,P2,allocator_type> & source)
```

Передаёт управление table_.merge с аргументами source.table_. Сам вызов записан как отдельная инструкция.

AST · строки 448–453

```
452 Вызывает table_.merge(source.table_)
```

<a id="sym-1764533"></a>

## boost::unordered::unordered_flat_map::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 456 · function

```
void boost::unordered::unordered_flat_map::merge(unordered_flat_map<key_type,mapped_type,H2,P2,allocator_type> && source)
```

AST · строки 456–461

```
460 Вызывает table_.merge(std::move(source.table_))
```

<a id="sym-1764534"></a>

## boost::unordered::unordered_flat_map::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 466 · function

```
mapped_type & boost::unordered::unordered_flat_map::at(key_type const & key)
```

Границы Ctags · строки 466–477

```
468 Объявляет — auto pos = table_.find(key);
469 Если (pos != table_.end())
470   Возвращает pos->second
475 Вызывает boost::unordered::detail::throw_out_of_range( "key was not found in unordered_flat_map")
```

<a id="sym-1764535"></a>

## boost::unordered::unordered_flat_map::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 479 · function

```
mapped_type const & boost::unordered::unordered_flat_map::at(key_type const & key) const
```

Границы Ctags · строки 479–487

```
481 Объявляет — auto pos = table_.find(key);
482 Если (pos != table_.end())
483   Возвращает pos->second
485 Вызывает boost::unordered::detail::throw_out_of_range( "key was not found in unordered_flat_map")
```

<a id="sym-1764536"></a>

## boost::unordered::unordered_flat_map::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 493 · function

```
std::enable_if<boost::unordered::detail::are_transparent<K,hasher,key_equal>::value,mapped_type &>::type boost::unordered::unordered_flat_map::at(K && key)
```

AST · строки 493–501

```
495 Объявляет — auto pos = table_.find(std::forward<K>(key));
496 Если (pos != table_.end())
497   Возвращает pos->second
499 Вызывает boost::unordered::detail::throw_out_of_range( "key was not found in unordered_flat_map")
```

<a id="sym-1764537"></a>

## boost::unordered::unordered_flat_map::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 507 · function

```
std::enable_if<boost::unordered::detail::are_transparent<K,hasher,key_equal>::value,mapped_type const &>::type boost::unordered::unordered_flat_map::at(K && key) const
```

AST · строки 507–515

```
509 Объявляет — auto pos = table_.find(std::forward<K>(key));
510 Если (pos != table_.end())
511   Возвращает pos->second
513 Вызывает boost::unordered::detail::throw_out_of_range( "key was not found in unordered_flat_map")
```

<a id="sym-1764538"></a>

## boost::unordered::unordered_flat_map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 517 · function

```
BOOST_FORCEINLINE mapped_type & boost::unordered::unordered_flat_map::operator [](key_type const & key)
```

Границы Ctags · строки 517–520

```
519 Возвращает table_.try_emplace(key).first->second
```

<a id="sym-1764539"></a>

## boost::unordered::unordered_flat_map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 522 · function

```
BOOST_FORCEINLINE mapped_type & boost::unordered::unordered_flat_map::operator [](key_type && key)
```

Границы Ctags · строки 522–525

```
524 Возвращает table_.try_emplace(std::move(key)).first->second
```

<a id="sym-1764540"></a>

## boost::unordered::unordered_flat_map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 531 · function

```
std::enable_if<boost::unordered::detail::are_transparent<K,hasher,key_equal>::value,mapped_type &>::type boost::unordered::unordered_flat_map::operator [](K && key)
```

AST · строки 531–534

```
533 Возвращает table_.try_emplace(std::forward<K>(key)).first->second
```

<a id="sym-1764541"></a>

## boost::unordered::unordered_flat_map::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 536 · function

```
BOOST_FORCEINLINE size_type boost::unordered::unordered_flat_map::count(key_type const & key) const
```

AST · строки 536–540

```
538 Объявляет — auto pos = table_.find(key);
539 Возвращает pos != table_.end() ? 1 : 0
```

<a id="sym-1764542"></a>

## boost::unordered::unordered_flat_map::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 545 · function

```
BOOST_FORCEINLINE typename std::enable_if<detail::are_transparent<K,hasher,key_equal>::value,size_type>::type boost::unordered::unordered_flat_map::count(K const & key) const
```

AST · строки 545–549

```
547 Объявляет — auto pos = table_.find(key);
548 Возвращает pos != table_.end() ? 1 : 0
```

<a id="sym-1764543"></a>

## boost::unordered::unordered_flat_map::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 551 · function

```
BOOST_FORCEINLINE iterator boost::unordered::unordered_flat_map::find(key_type const & key)
```

Возвращает результат table_.find с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 551–554

```
553 Возвращает table_.find(key)
```

<a id="sym-1764544"></a>

## boost::unordered::unordered_flat_map::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 556 · function

```
BOOST_FORCEINLINE const_iterator boost::unordered::unordered_flat_map::find(key_type const & key) const
```

Возвращает результат table_.find с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 556–559

```
558 Возвращает table_.find(key)
```

<a id="sym-1764545"></a>

## boost::unordered::unordered_flat_map::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 565 · function

```
BOOST_FORCEINLINE typename std::enable_if<boost::unordered::detail::are_transparent<K,hasher,key_equal>::value,iterator>::type boost::unordered::unordered_flat_map::find(K const & key)
```

Возвращает результат table_.find с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 565–568

```
567 Возвращает table_.find(key)
```

<a id="sym-1764546"></a>

## boost::unordered::unordered_flat_map::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 574 · function

```
BOOST_FORCEINLINE typename std::enable_if<boost::unordered::detail::are_transparent<K,hasher,key_equal>::value,const_iterator>::type boost::unordered::unordered_flat_map::find(K const & key) const
```

Возвращает результат table_.find с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 574–577

```
576 Возвращает table_.find(key)
```

<a id="sym-1764547"></a>

## boost::unordered::unordered_flat_map::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 579 · function

```
BOOST_FORCEINLINE bool boost::unordered::unordered_flat_map::contains(key_type const & key) const
```

AST · строки 579–582

```
581 Возвращает this->find(key) != this->end()
```

<a id="sym-1764548"></a>

## boost::unordered::unordered_flat_map::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 588 · function

```
BOOST_FORCEINLINE typename std::enable_if<boost::unordered::detail::are_transparent<K,hasher,key_equal>::value,bool>::type boost::unordered::unordered_flat_map::contains(K const & key) const
```

AST · строки 588–591

```
590 Возвращает this->find(key) != this->end()
```

<a id="sym-1764549"></a>

## boost::unordered::unordered_flat_map::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 593 · function

```
std::pair<iterator,iterator> boost::unordered::unordered_flat_map::equal_range(key_type const & key)
```

AST · строки 593–603

```
595 Объявляет — auto pos = table_.find(key);
596 Если (pos == table_.end())
597   Возвращает {pos, pos}
600 Объявляет — auto next = pos;
601 Операция — ++next
602 Возвращает {pos, next}
```

<a id="sym-1764550"></a>

## boost::unordered::unordered_flat_map::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 605 · function

```
std::pair<const_iterator,const_iterator> boost::unordered::unordered_flat_map::equal_range(key_type const & key) const
```

AST · строки 605–616

```
608 Объявляет — auto pos = table_.find(key);
609 Если (pos == table_.end())
610   Возвращает {pos, pos}
613 Объявляет — auto next = pos;
614 Операция — ++next
615 Возвращает {pos, next}
```

<a id="sym-1764551"></a>

## boost::unordered::unordered_flat_map::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 622 · function

```
std::enable_if<detail::are_transparent<K,hasher,key_equal>::value,std::pair<iterator,iterator>>::type boost::unordered::unordered_flat_map::equal_range(K const & key)
```

AST · строки 622–632

```
624 Объявляет — auto pos = table_.find(key);
625 Если (pos == table_.end())
626   Возвращает {pos, pos}
629 Объявляет — auto next = pos;
630 Операция — ++next
631 Возвращает {pos, next}
```

<a id="sym-1764552"></a>

## boost::unordered::unordered_flat_map::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 638 · function

```
std::enable_if<detail::are_transparent<K,hasher,key_equal>::value,std::pair<const_iterator,const_iterator>>::type boost::unordered::unordered_flat_map::equal_range(K const & key) const
```

AST · строки 638–648

```
640 Объявляет — auto pos = table_.find(key);
641 Если (pos == table_.end())
642   Возвращает {pos, pos}
645 Объявляет — auto next = pos;
646 Операция — ++next
647 Возвращает {pos, next}
```

<a id="sym-1764553"></a>

## boost::unordered::unordered_flat_map::bucket_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 653 · function

```
size_type boost::unordered::unordered_flat_map::bucket_count() const
```

Возвращает результат table_.capacity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 653–653

```
653 Возвращает table_.capacity()
```

<a id="sym-1764554"></a>

## boost::unordered::unordered_flat_map::load_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 655 · function

```
float boost::unordered::unordered_flat_map::load_factor() const
```

Возвращает результат table_.load_factor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 655–655

```
655 Возвращает table_.load_factor()
```

<a id="sym-1764555"></a>

## boost::unordered::unordered_flat_map::max_load_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 657 · function

```
float boost::unordered::unordered_flat_map::max_load_factor() const
```

Возвращает результат table_.max_load_factor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 657–660

```
659 Возвращает table_.max_load_factor()
```

<a id="sym-1764556"></a>

## boost::unordered::unordered_flat_map::max_load_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 662 · function

```
void boost::unordered::unordered_flat_map::max_load_factor(float)
```

AST · строки 662–662

```
662 Пустое тело функции.
```

<a id="sym-1764557"></a>

## boost::unordered::unordered_flat_map::max_load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 664 · function

```
size_type boost::unordered::unordered_flat_map::max_load() const
```

Возвращает результат table_.max_load без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 664–664

```
664 Возвращает table_.max_load()
```

<a id="sym-1764558"></a>

## boost::unordered::unordered_flat_map::rehash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 666 · function

```
void boost::unordered::unordered_flat_map::rehash(size_type n)
```

Передаёт управление table_.rehash с аргументами n. Сам вызов записан как отдельная инструкция.

AST · строки 666–666

```
666 Вызывает table_.rehash(n)
```

<a id="sym-1764559"></a>

## boost::unordered::unordered_flat_map::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 668 · function

```
void boost::unordered::unordered_flat_map::reserve(size_type n)
```

Передаёт управление table_.reserve с аргументами n. Сам вызов записан как отдельная инструкция.

AST · строки 668–668

```
668 Вызывает table_.reserve(n)
```

<a id="sym-1764560"></a>

## boost::unordered::unordered_flat_map::get_stats

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 673 · function

```
stats boost::unordered::unordered_flat_map::get_stats() const
```

Возвращает результат table_.get_stats без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 673–673

```
673 Возвращает table_.get_stats()
```

<a id="sym-1764561"></a>

## boost::unordered::unordered_flat_map::reset_stats

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 675 · function

```
void boost::unordered::unordered_flat_map::reset_stats()
```

Передаёт управление table_.reset_stats без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 675–675

```
675 Вызывает table_.reset_stats()
```

<a id="sym-1764562"></a>

## boost::unordered::unordered_flat_map::hash_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 681 · function

```
hasher boost::unordered::unordered_flat_map::hash_function() const
```

Возвращает результат table_.hash_function без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 681–681

```
681 Возвращает table_.hash_function()
```

<a id="sym-1764563"></a>

## boost::unordered::unordered_flat_map::key_eq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 683 · function

```
key_equal boost::unordered::unordered_flat_map::key_eq() const
```

Возвращает результат table_.key_eq без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 683–683

```
683 Возвращает table_.key_eq()
```

<a id="sym-1764564"></a>

## boost::unordered::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 687 · function

```
bool boost::unordered::operator ==(unordered_flat_map<Key,T,Hash,KeyEqual,Allocator> const & lhs,unordered_flat_map<Key,T,Hash,KeyEqual,Allocator> const & rhs)
```

Результат определяет оператор == для левого операнда lhs.table_ и правого операнда rhs.table_.

AST · строки 687–692

```
691 Возвращает lhs.table_ == rhs.table_
```

<a id="sym-1764565"></a>

## boost::unordered::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 695 · function

```
bool boost::unordered::operator !=(unordered_flat_map<Key,T,Hash,KeyEqual,Allocator> const & lhs,unordered_flat_map<Key,T,Hash,KeyEqual,Allocator> const & rhs)
```

AST · строки 695–700

```
699 Возвращает !(lhs == rhs)
```

<a id="sym-1764566"></a>

## boost::unordered::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 703 · function

```
void boost::unordered::swap(unordered_flat_map<Key,T,Hash,KeyEqual,Allocator> & lhs,unordered_flat_map<Key,T,Hash,KeyEqual,Allocator> & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 703–708

```
707 Вызывает lhs.swap(rhs)
```

<a id="sym-1764567"></a>

## boost::unordered::erase_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 713 · function

```
unordered_flat_map<Key,T,Hash,KeyEqual,Allocator>::size_type boost::unordered::erase_if(unordered_flat_map<Key,T,Hash,KeyEqual,Allocator> & map,Pred pred)
```

Возвращает результат erase_if с аргументами map.table_, pred. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 713–717

```
716 Возвращает erase_if(map.table_, pred)
```

<a id="sym-1764568"></a>

## boost::unordered::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 721 · function

```
void boost::unordered::serialize(Archive & ar,unordered_flat_map<Key,T,Hash,KeyEqual,Allocator> & map,unsigned int version)
```

Передаёт управление detail::serialize_container с аргументами ar, map, version. Сам вызов записан как отдельная инструкция.

AST · строки 721–726

```
725 Вызывает detail::serialize_container(ar, map, version)
```

<a id="sym-1764569"></a>

## boost::unordered::unordered_flat_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 745 · prototype

```
boost::unordered::unordered_flat_map(InputIterator,InputIterator,std::size_t=boost::unordered::detail::foa::default_bucket_count,Hash=Hash (),Pred=Pred (),Allocator=Allocator ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1764570"></a>

## boost::unordered::unordered_flat_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 759 · prototype

```
boost::unordered::unordered_flat_map(std::initializer_list<std::pair<Key,T>>,std::size_t=boost::unordered::detail::foa::default_bucket_count,Hash=Hash (),Pred=Pred (),Allocator=Allocator ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1764571"></a>

## boost::unordered::unordered_flat_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 768 · prototype

```
boost::unordered::unordered_flat_map(InputIterator,InputIterator,std::size_t,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1764572"></a>

## boost::unordered::unordered_flat_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 778 · prototype

```
boost::unordered::unordered_flat_map(InputIterator,InputIterator,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1764573"></a>

## boost::unordered::unordered_flat_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 789 · prototype

```
boost::unordered::unordered_flat_map(InputIterator,InputIterator,std::size_t,Hash,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1764574"></a>

## boost::unordered::unordered_flat_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 798 · prototype

```
boost::unordered::unordered_flat_map(std::initializer_list<std::pair<Key,T>>,std::size_t,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1764575"></a>

## boost::unordered::unordered_flat_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 805 · prototype

```
boost::unordered::unordered_flat_map(std::initializer_list<std::pair<Key,T>>,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1764576"></a>

## boost::unordered::unordered_flat_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map.hpp, строка 813 · prototype

```
boost::unordered::unordered_flat_map(std::initializer_list<std::pair<Key,T>>,std::size_t,Hash,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1764577"></a>

## boost::unordered::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map_fwd.hpp, строка 31 · prototype

```
bool boost::unordered::operator ==(unordered_flat_map<Key,T,Hash,KeyEqual,Allocator> const & lhs,unordered_flat_map<Key,T,Hash,KeyEqual,Allocator> const & rhs)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764564)

<a id="sym-1764578"></a>

## boost::unordered::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map_fwd.hpp, строка 36 · prototype

```
bool boost::unordered::operator !=(unordered_flat_map<Key,T,Hash,KeyEqual,Allocator> const & lhs,unordered_flat_map<Key,T,Hash,KeyEqual,Allocator> const & rhs)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764565)

<a id="sym-1764579"></a>

## boost::unordered::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_map_fwd.hpp, строка 41 · prototype

```
void boost::unordered::swap(unordered_flat_map<Key,T,Hash,KeyEqual,Allocator> & lhs,unordered_flat_map<Key,T,Hash,KeyEqual,Allocator> & rhs)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764566)

<a id="sym-1764580"></a>

## boost::unordered::unordered_flat_set::unordered_flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 80 · function

```
boost::unordered::unordered_flat_set::unordered_flat_set()
```

AST · строки 80–80

```
80 Инициализирует — : unordered_flat_set(0)
80 Пустое тело функции.
```

<a id="sym-1764581"></a>

## boost::unordered::unordered_flat_set::unordered_flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 82 · function

```
boost::unordered::unordered_flat_set::unordered_flat_set(size_type n,hasher const & h=hasher (),key_equal const & pred=key_equal (),allocator_type const & a=allocator_type ())
```

AST · строки 82–87

```
85 Инициализирует — : table_(n, h, pred, a)
86 Пустое тело функции.
```

<a id="sym-1764582"></a>

## boost::unordered::unordered_flat_set::unordered_flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 89 · function

```
boost::unordered::unordered_flat_set::unordered_flat_set(size_type n,allocator_type const & a)
```

AST · строки 89–92

```
90 Инициализирует — : unordered_flat_set(n, hasher(), key_equal(), a)
91 Пустое тело функции.
```

<a id="sym-1764583"></a>

## boost::unordered::unordered_flat_set::unordered_flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 94 · function

```
boost::unordered::unordered_flat_set::unordered_flat_set(size_type n,hasher const & h,allocator_type const & a)
```

AST · строки 94–97

```
95 Инициализирует — : unordered_flat_set(n, h, key_equal(), a)
96 Пустое тело функции.
```

<a id="sym-1764584"></a>

## boost::unordered::unordered_flat_set::unordered_flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 100 · function

```
boost::unordered::unordered_flat_set::unordered_flat_set(InputIterator f,InputIterator l,allocator_type const & a)
```

AST · строки 100–104

```
102 Инициализирует — : unordered_flat_set(f, l, size_type(0), hasher(), key_equal(), a)
103 Пустое тело функции.
```

<a id="sym-1764585"></a>

## boost::unordered::unordered_flat_set::unordered_flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 106 · function

```
boost::unordered::unordered_flat_set::unordered_flat_set(allocator_type const & a)
```

AST · строки 106–109

```
107 Инициализирует — : unordered_flat_set(0, a)
108 Пустое тело функции.
```

<a id="sym-1764586"></a>

## boost::unordered::unordered_flat_set::unordered_flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 112 · function

```
boost::unordered::unordered_flat_set::unordered_flat_set(Iterator first,Iterator last,size_type n=0,hasher const & h=hasher (),key_equal const & pred=key_equal (),allocator_type const & a=allocator_type ())
```

AST · строки 112–118

```
115 Инициализирует — : unordered_flat_set(n, h, pred, a)
117 Вызывает this->insert(first, last)
```

<a id="sym-1764587"></a>

## boost::unordered::unordered_flat_set::unordered_flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 121 · function

```
boost::unordered::unordered_flat_set::unordered_flat_set(InputIt first,InputIt last,size_type n,allocator_type const & a)
```

AST · строки 121–125

```
123 Инициализирует — : unordered_flat_set(first, last, n, hasher(), key_equal(), a)
124 Пустое тело функции.
```

<a id="sym-1764588"></a>

## boost::unordered::unordered_flat_set::unordered_flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 128 · function

```
boost::unordered::unordered_flat_set::unordered_flat_set(Iterator first,Iterator last,size_type n,hasher const & h,allocator_type const & a)
```

AST · строки 128–132

```
130 Инициализирует — : unordered_flat_set(first, last, n, h, key_equal(), a)
131 Пустое тело функции.
```

<a id="sym-1764589"></a>

## boost::unordered::unordered_flat_set::unordered_flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 134 · function

```
boost::unordered::unordered_flat_set::unordered_flat_set(unordered_flat_set const & other)
```

AST · строки 134–136

```
134 Инициализирует — : table_(other.table_)
135 Пустое тело функции.
```

<a id="sym-1764590"></a>

## boost::unordered::unordered_flat_set::unordered_flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 138 · function

```
boost::unordered::unordered_flat_set::unordered_flat_set(unordered_flat_set const & other,allocator_type const & a)
```

AST · строки 138–142

```
140 Инициализирует — : table_(other.table_, a)
141 Пустое тело функции.
```

<a id="sym-1764591"></a>

## boost::unordered::unordered_flat_set::unordered_flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 144 · function

```
boost::unordered::unordered_flat_set::unordered_flat_set(unordered_flat_set && other)
```

AST · строки 144–148

```
146 Инициализирует — : table_(std::move(other.table_))
147 Пустое тело функции.
```

<a id="sym-1764592"></a>

## boost::unordered::unordered_flat_set::unordered_flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 150 · function

```
boost::unordered::unordered_flat_set::unordered_flat_set(unordered_flat_set && other,allocator_type const & al)
```

AST · строки 150–153

```
151 Инициализирует — : table_(std::move(other.table_), al)
152 Пустое тело функции.
```

<a id="sym-1764593"></a>

## boost::unordered::unordered_flat_set::unordered_flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 155 · function

```
boost::unordered::unordered_flat_set::unordered_flat_set(std::initializer_list<value_type> ilist,size_type n=0,hasher const & h=hasher (),key_equal const & pred=key_equal (),allocator_type const & a=allocator_type ())
```

AST · строки 155–161

```
159 Инициализирует — : unordered_flat_set(ilist.begin(), ilist.end(), n, h, pred, a)
160 Пустое тело функции.
```

<a id="sym-1764594"></a>

## boost::unordered::unordered_flat_set::unordered_flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 163 · function

```
boost::unordered::unordered_flat_set::unordered_flat_set(std::initializer_list<value_type> il,allocator_type const & a)
```

AST · строки 163–167

```
165 Инициализирует — : unordered_flat_set(il, size_type(0), hasher(), key_equal(), a)
166 Пустое тело функции.
```

<a id="sym-1764595"></a>

## boost::unordered::unordered_flat_set::unordered_flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 169 · function

```
boost::unordered::unordered_flat_set::unordered_flat_set(std::initializer_list<value_type> init,size_type n,allocator_type const & a)
```

AST · строки 169–173

```
171 Инициализирует — : unordered_flat_set(init, n, hasher(), key_equal(), a)
172 Пустое тело функции.
```

<a id="sym-1764596"></a>

## boost::unordered::unordered_flat_set::unordered_flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 175 · function

```
boost::unordered::unordered_flat_set::unordered_flat_set(std::initializer_list<value_type> init,size_type n,hasher const & h,allocator_type const & a)
```

AST · строки 175–179

```
177 Инициализирует — : unordered_flat_set(init, n, h, key_equal(), a)
178 Пустое тело функции.
```

<a id="sym-1764597"></a>

## boost::unordered::unordered_flat_set::unordered_flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 182 · function

```
boost::unordered::unordered_flat_set::unordered_flat_set(concurrent_flat_set<Key,Hash,KeyEqual,Allocator> && other)
```

AST · строки 182–186

```
184 Инициализирует — : table_(std::move(other.table_))
185 Пустое тело функции.
```

<a id="sym-1764598"></a>

## boost::unordered::unordered_flat_set::~unordered_flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 188 · prototype

```
boost::unordered::unordered_flat_set::~unordered_flat_set()
```

Явное объявление · строки 188–188

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1764599"></a>

## boost::unordered::unordered_flat_set::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 190 · function

```
unordered_flat_set & boost::unordered::unordered_flat_set::operator =(unordered_flat_set const & other)
```

Границы Ctags · строки 190–194

```
192 Записывает в table_ значение other.table_
193 Возвращает *this
```

<a id="sym-1764600"></a>

## boost::unordered::unordered_flat_set::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 196 · function

```
unordered_flat_set & boost::unordered::unordered_flat_set::operator =(unordered_flat_set && other)
```

Границы Ctags · строки 196–201

```
199 Записывает в table_ значение std::move(other.table_)
200 Возвращает *this
```

<a id="sym-1764601"></a>

## boost::unordered::unordered_flat_set::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 203 · function

```
unordered_flat_set & boost::unordered::unordered_flat_set::operator =(std::initializer_list<value_type> il)
```

Границы Ctags · строки 203–208

```
205 Вызывает this->clear()
206 Вызывает this->insert(il.begin(), il.end())
207 Возвращает *this
```

<a id="sym-1764602"></a>

## boost::unordered::unordered_flat_set::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 210 · function

```
allocator_type boost::unordered::unordered_flat_set::get_allocator() const
```

Возвращает результат table_.get_allocator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–213

```
212 Возвращает table_.get_allocator()
```

<a id="sym-1764603"></a>

## boost::unordered::unordered_flat_set::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 218 · function

```
iterator boost::unordered::unordered_flat_set::begin()
```

Возвращает результат table_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–218

```
218 Возвращает table_.begin()
```

<a id="sym-1764604"></a>

## boost::unordered::unordered_flat_set::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 219 · function

```
const_iterator boost::unordered::unordered_flat_set::begin() const
```

Возвращает результат table_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–219

```
219 Возвращает table_.begin()
```

<a id="sym-1764605"></a>

## boost::unordered::unordered_flat_set::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 220 · function

```
const_iterator boost::unordered::unordered_flat_set::cbegin() const
```

Возвращает результат table_.cbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 220–220

```
220 Возвращает table_.cbegin()
```

<a id="sym-1764606"></a>

## boost::unordered::unordered_flat_set::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 222 · function

```
iterator boost::unordered::unordered_flat_set::end()
```

Возвращает результат table_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–222

```
222 Возвращает table_.end()
```

<a id="sym-1764607"></a>

## boost::unordered::unordered_flat_set::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 223 · function

```
const_iterator boost::unordered::unordered_flat_set::end() const
```

Возвращает результат table_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–223

```
223 Возвращает table_.end()
```

<a id="sym-1764608"></a>

## boost::unordered::unordered_flat_set::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 224 · function

```
const_iterator boost::unordered::unordered_flat_set::cend() const
```

Возвращает результат table_.cend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–224

```
224 Возвращает table_.cend()
```

<a id="sym-1764609"></a>

## boost::unordered::unordered_flat_set::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 229 · function

```
BOOST_ATTRIBUTE_NODISCARD bool boost::unordered::unordered_flat_set::empty() const
```

Возвращает результат table_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–232

```
231 Возвращает table_.empty()
```

<a id="sym-1764610"></a>

## boost::unordered::unordered_flat_set::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 234 · function

```
size_type boost::unordered::unordered_flat_set::size() const
```

Возвращает результат table_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–234

```
234 Возвращает table_.size()
```

<a id="sym-1764611"></a>

## boost::unordered::unordered_flat_set::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 236 · function

```
size_type boost::unordered::unordered_flat_set::max_size() const
```

Возвращает результат table_.max_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 236–236

```
236 Возвращает table_.max_size()
```

<a id="sym-1764612"></a>

## boost::unordered::unordered_flat_set::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 241 · function

```
void boost::unordered::unordered_flat_set::clear()
```

Передаёт управление table_.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 241–241

```
241 Вызывает table_.clear()
```

<a id="sym-1764613"></a>

## boost::unordered::unordered_flat_set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 243 · function

```
BOOST_FORCEINLINE std::pair<iterator,bool> boost::unordered::unordered_flat_set::insert(value_type const & value)
```

Возвращает результат table_.insert с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 243–247

```
246 Возвращает table_.insert(value)
```

<a id="sym-1764614"></a>

## boost::unordered::unordered_flat_set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 249 · function

```
BOOST_FORCEINLINE std::pair<iterator,bool> boost::unordered::unordered_flat_set::insert(value_type && value)
```

Границы Ctags · строки 249–252

```
251 Возвращает table_.insert(std::move(value))
```

<a id="sym-1764615"></a>

## boost::unordered::unordered_flat_set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 258 · function

```
BOOST_FORCEINLINE typename std::enable_if<detail::transparent_non_iterable<K,unordered_flat_set>::value,std::pair<iterator,bool>>::type boost::unordered::unordered_flat_set::insert(K && k)
```

AST · строки 258–261

```
260 Возвращает table_.try_emplace(std::forward<K>(k))
```

<a id="sym-1764616"></a>

## boost::unordered::unordered_flat_set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 263 · function

```
BOOST_FORCEINLINE iterator boost::unordered::unordered_flat_set::insert(const_iterator,value_type const & value)
```

AST · строки 263–266

```
265 Возвращает table_.insert(value).first
```

<a id="sym-1764617"></a>

## boost::unordered::unordered_flat_set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 268 · function

```
BOOST_FORCEINLINE iterator boost::unordered::unordered_flat_set::insert(const_iterator,value_type && value)
```

AST · строки 268–271

```
270 Возвращает table_.insert(std::move(value)).first
```

<a id="sym-1764618"></a>

## boost::unordered::unordered_flat_set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 277 · function

```
BOOST_FORCEINLINE typename std::enable_if<detail::transparent_non_iterable<K,unordered_flat_set>::value,iterator>::type boost::unordered::unordered_flat_set::insert(const_iterator,K && k)
```

AST · строки 277–280

```
279 Возвращает table_.try_emplace(std::forward<K>(k)).first
```

<a id="sym-1764619"></a>

## boost::unordered::unordered_flat_set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 283 · function

```
void boost::unordered::unordered_flat_set::insert(InputIterator first,InputIterator last)
```

AST · строки 283–288

```
285 Цикл — for (auto pos = first; pos != last; ++pos)
286   Вызывает table_.emplace(*pos)
```

<a id="sym-1764620"></a>

## boost::unordered::unordered_flat_set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 290 · function

```
void boost::unordered::unordered_flat_set::insert(std::initializer_list<value_type> ilist)
```

AST · строки 290–293

```
292 Вызывает this->insert(ilist.begin(), ilist.end())
```

<a id="sym-1764621"></a>

## boost::unordered::unordered_flat_set::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 296 · function

```
BOOST_FORCEINLINE std::pair<iterator,bool> boost::unordered::unordered_flat_set::emplace(Args &&...args)
```

Границы Ctags · строки 296–299

```
298 Возвращает table_.emplace(std::forward<Args>(args)...)
```

<a id="sym-1764622"></a>

## boost::unordered::unordered_flat_set::emplace_hint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 302 · function

```
BOOST_FORCEINLINE iterator boost::unordered::unordered_flat_set::emplace_hint(const_iterator,Args &&...args)
```

AST · строки 302–305

```
304 Возвращает table_.emplace(std::forward<Args>(args)...).first
```

<a id="sym-1764623"></a>

## boost::unordered::unordered_flat_set::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 307 · function

```
BOOST_FORCEINLINE typename table_type::erase_return_type boost::unordered::unordered_flat_set::erase(const_iterator pos)
```

Возвращает результат table_.erase с аргументами pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 307–311

```
310 Возвращает table_.erase(pos)
```

<a id="sym-1764624"></a>

## boost::unordered::unordered_flat_set::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 313 · function

```
iterator boost::unordered::unordered_flat_set::erase(const_iterator first,const_iterator last)
```

AST · строки 313–319

```
315 Цикл с условием — while (first != last)
316   Вызывает this->erase(first++)
318 Возвращает iterator{detail::foa::const_iterator_cast_tag{}, last}
```

<a id="sym-1764625"></a>

## boost::unordered::unordered_flat_set::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 321 · function

```
BOOST_FORCEINLINE size_type boost::unordered::unordered_flat_set::erase(key_type const & key)
```

Возвращает результат table_.erase с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 321–324

```
323 Возвращает table_.erase(key)
```

<a id="sym-1764626"></a>

## boost::unordered::unordered_flat_set::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 330 · function

```
BOOST_FORCEINLINE typename std::enable_if<detail::transparent_non_iterable<K,unordered_flat_set>::value,size_type>::type boost::unordered::unordered_flat_set::erase(K const & key)
```

Возвращает результат table_.erase с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 330–333

```
332 Возвращает table_.erase(key)
```

<a id="sym-1764627"></a>

## boost::unordered::unordered_flat_set::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 335 · function

```
void boost::unordered::unordered_flat_set::swap(unordered_flat_set & rhs)
```

Передаёт управление table_.swap с аргументами rhs.table_. Сам вызов записан как отдельная инструкция.

AST · строки 335–339

```
338 Вызывает table_.swap(rhs.table_)
```

<a id="sym-1764628"></a>

## boost::unordered::unordered_flat_set::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 342 · function

```
void boost::unordered::unordered_flat_set::merge(unordered_flat_set<key_type,H2,P2,allocator_type> & source)
```

Передаёт управление table_.merge с аргументами source.table_. Сам вызов записан как отдельная инструкция.

AST · строки 342–345

```
344 Вызывает table_.merge(source.table_)
```

<a id="sym-1764629"></a>

## boost::unordered::unordered_flat_set::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 348 · function

```
void boost::unordered::unordered_flat_set::merge(unordered_flat_set<key_type,H2,P2,allocator_type> && source)
```

AST · строки 348–351

```
350 Вызывает table_.merge(std::move(source.table_))
```

<a id="sym-1764630"></a>

## boost::unordered::unordered_flat_set::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 356 · function

```
BOOST_FORCEINLINE size_type boost::unordered::unordered_flat_set::count(key_type const & key) const
```

AST · строки 356–360

```
358 Объявляет — auto pos = table_.find(key);
359 Возвращает pos != table_.end() ? 1 : 0
```

<a id="sym-1764631"></a>

## boost::unordered::unordered_flat_set::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 365 · function

```
BOOST_FORCEINLINE typename std::enable_if<detail::are_transparent<K,hasher,key_equal>::value,size_type>::type boost::unordered::unordered_flat_set::count(K const & key) const
```

AST · строки 365–369

```
367 Объявляет — auto pos = table_.find(key);
368 Возвращает pos != table_.end() ? 1 : 0
```

<a id="sym-1764632"></a>

## boost::unordered::unordered_flat_set::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 371 · function

```
BOOST_FORCEINLINE iterator boost::unordered::unordered_flat_set::find(key_type const & key)
```

Возвращает результат table_.find с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 371–374

```
373 Возвращает table_.find(key)
```

<a id="sym-1764633"></a>

## boost::unordered::unordered_flat_set::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 376 · function

```
BOOST_FORCEINLINE const_iterator boost::unordered::unordered_flat_set::find(key_type const & key) const
```

Возвращает результат table_.find с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 376–379

```
378 Возвращает table_.find(key)
```

<a id="sym-1764634"></a>

## boost::unordered::unordered_flat_set::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 385 · function

```
BOOST_FORCEINLINE typename std::enable_if<boost::unordered::detail::are_transparent<K,hasher,key_equal>::value,iterator>::type boost::unordered::unordered_flat_set::find(K const & key)
```

Возвращает результат table_.find с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 385–388

```
387 Возвращает table_.find(key)
```

<a id="sym-1764635"></a>

## boost::unordered::unordered_flat_set::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 394 · function

```
BOOST_FORCEINLINE typename std::enable_if<boost::unordered::detail::are_transparent<K,hasher,key_equal>::value,const_iterator>::type boost::unordered::unordered_flat_set::find(K const & key) const
```

Возвращает результат table_.find с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 394–397

```
396 Возвращает table_.find(key)
```

<a id="sym-1764636"></a>

## boost::unordered::unordered_flat_set::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 399 · function

```
BOOST_FORCEINLINE bool boost::unordered::unordered_flat_set::contains(key_type const & key) const
```

AST · строки 399–402

```
401 Возвращает this->find(key) != this->end()
```

<a id="sym-1764637"></a>

## boost::unordered::unordered_flat_set::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 408 · function

```
BOOST_FORCEINLINE typename std::enable_if<boost::unordered::detail::are_transparent<K,hasher,key_equal>::value,bool>::type boost::unordered::unordered_flat_set::contains(K const & key) const
```

AST · строки 408–411

```
410 Возвращает this->find(key) != this->end()
```

<a id="sym-1764638"></a>

## boost::unordered::unordered_flat_set::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 413 · function

```
std::pair<iterator,iterator> boost::unordered::unordered_flat_set::equal_range(key_type const & key)
```

AST · строки 413–423

```
415 Объявляет — auto pos = table_.find(key);
416 Если (pos == table_.end())
417   Возвращает {pos, pos}
420 Объявляет — auto next = pos;
421 Операция — ++next
422 Возвращает {pos, next}
```

<a id="sym-1764639"></a>

## boost::unordered::unordered_flat_set::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 425 · function

```
std::pair<const_iterator,const_iterator> boost::unordered::unordered_flat_set::equal_range(key_type const & key) const
```

AST · строки 425–436

```
428 Объявляет — auto pos = table_.find(key);
429 Если (pos == table_.end())
430   Возвращает {pos, pos}
433 Объявляет — auto next = pos;
434 Операция — ++next
435 Возвращает {pos, next}
```

<a id="sym-1764640"></a>

## boost::unordered::unordered_flat_set::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 442 · function

```
std::enable_if<detail::are_transparent<K,hasher,key_equal>::value,std::pair<iterator,iterator>>::type boost::unordered::unordered_flat_set::equal_range(K const & key)
```

AST · строки 442–452

```
444 Объявляет — auto pos = table_.find(key);
445 Если (pos == table_.end())
446   Возвращает {pos, pos}
449 Объявляет — auto next = pos;
450 Операция — ++next
451 Возвращает {pos, next}
```

<a id="sym-1764641"></a>

## boost::unordered::unordered_flat_set::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 458 · function

```
std::enable_if<detail::are_transparent<K,hasher,key_equal>::value,std::pair<const_iterator,const_iterator>>::type boost::unordered::unordered_flat_set::equal_range(K const & key) const
```

AST · строки 458–468

```
460 Объявляет — auto pos = table_.find(key);
461 Если (pos == table_.end())
462   Возвращает {pos, pos}
465 Объявляет — auto next = pos;
466 Операция — ++next
467 Возвращает {pos, next}
```

<a id="sym-1764642"></a>

## boost::unordered::unordered_flat_set::bucket_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 473 · function

```
size_type boost::unordered::unordered_flat_set::bucket_count() const
```

Возвращает результат table_.capacity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 473–473

```
473 Возвращает table_.capacity()
```

<a id="sym-1764643"></a>

## boost::unordered::unordered_flat_set::load_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 475 · function

```
float boost::unordered::unordered_flat_set::load_factor() const
```

Возвращает результат table_.load_factor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 475–475

```
475 Возвращает table_.load_factor()
```

<a id="sym-1764644"></a>

## boost::unordered::unordered_flat_set::max_load_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 477 · function

```
float boost::unordered::unordered_flat_set::max_load_factor() const
```

Возвращает результат table_.max_load_factor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 477–480

```
479 Возвращает table_.max_load_factor()
```

<a id="sym-1764645"></a>

## boost::unordered::unordered_flat_set::max_load_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 482 · function

```
void boost::unordered::unordered_flat_set::max_load_factor(float)
```

AST · строки 482–482

```
482 Пустое тело функции.
```

<a id="sym-1764646"></a>

## boost::unordered::unordered_flat_set::max_load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 484 · function

```
size_type boost::unordered::unordered_flat_set::max_load() const
```

Возвращает результат table_.max_load без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 484–484

```
484 Возвращает table_.max_load()
```

<a id="sym-1764647"></a>

## boost::unordered::unordered_flat_set::rehash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 486 · function

```
void boost::unordered::unordered_flat_set::rehash(size_type n)
```

Передаёт управление table_.rehash с аргументами n. Сам вызов записан как отдельная инструкция.

AST · строки 486–486

```
486 Вызывает table_.rehash(n)
```

<a id="sym-1764648"></a>

## boost::unordered::unordered_flat_set::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 488 · function

```
void boost::unordered::unordered_flat_set::reserve(size_type n)
```

Передаёт управление table_.reserve с аргументами n. Сам вызов записан как отдельная инструкция.

AST · строки 488–488

```
488 Вызывает table_.reserve(n)
```

<a id="sym-1764649"></a>

## boost::unordered::unordered_flat_set::get_stats

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 493 · function

```
stats boost::unordered::unordered_flat_set::get_stats() const
```

Возвращает результат table_.get_stats без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 493–493

```
493 Возвращает table_.get_stats()
```

<a id="sym-1764650"></a>

## boost::unordered::unordered_flat_set::reset_stats

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 495 · function

```
void boost::unordered::unordered_flat_set::reset_stats()
```

Передаёт управление table_.reset_stats без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 495–495

```
495 Вызывает table_.reset_stats()
```

<a id="sym-1764651"></a>

## boost::unordered::unordered_flat_set::hash_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 501 · function

```
hasher boost::unordered::unordered_flat_set::hash_function() const
```

Возвращает результат table_.hash_function без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 501–501

```
501 Возвращает table_.hash_function()
```

<a id="sym-1764652"></a>

## boost::unordered::unordered_flat_set::key_eq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 503 · function

```
key_equal boost::unordered::unordered_flat_set::key_eq() const
```

Возвращает результат table_.key_eq без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 503–503

```
503 Возвращает table_.key_eq()
```

<a id="sym-1764653"></a>

## boost::unordered::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 507 · function

```
bool boost::unordered::operator ==(unordered_flat_set<Key,Hash,KeyEqual,Allocator> const & lhs,unordered_flat_set<Key,Hash,KeyEqual,Allocator> const & rhs)
```

Результат определяет оператор == для левого операнда lhs.table_ и правого операнда rhs.table_.

AST · строки 507–512

```
511 Возвращает lhs.table_ == rhs.table_
```

<a id="sym-1764654"></a>

## boost::unordered::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 515 · function

```
bool boost::unordered::operator !=(unordered_flat_set<Key,Hash,KeyEqual,Allocator> const & lhs,unordered_flat_set<Key,Hash,KeyEqual,Allocator> const & rhs)
```

AST · строки 515–520

```
519 Возвращает !(lhs == rhs)
```

<a id="sym-1764655"></a>

## boost::unordered::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 523 · function

```
void boost::unordered::swap(unordered_flat_set<Key,Hash,KeyEqual,Allocator> & lhs,unordered_flat_set<Key,Hash,KeyEqual,Allocator> & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 523–528

```
527 Вызывает lhs.swap(rhs)
```

<a id="sym-1764656"></a>

## boost::unordered::erase_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 533 · function

```
unordered_flat_set<Key,Hash,KeyEqual,Allocator>::size_type boost::unordered::erase_if(unordered_flat_set<Key,Hash,KeyEqual,Allocator> & set,Pred pred)
```

Возвращает результат erase_if с аргументами set.table_, pred. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 533–536

```
535 Возвращает erase_if(set.table_, pred)
```

<a id="sym-1764657"></a>

## boost::unordered::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 540 · function

```
void boost::unordered::serialize(Archive & ar,unordered_flat_set<Key,Hash,KeyEqual,Allocator> & set,unsigned int version)
```

Передаёт управление detail::serialize_container с аргументами ar, set, version. Сам вызов записан как отдельная инструкция.

AST · строки 540–545

```
544 Вызывает detail::serialize_container(ar, set, version)
```

<a id="sym-1764658"></a>

## boost::unordered::unordered_flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 563 · prototype

```
boost::unordered::unordered_flat_set(InputIterator,InputIterator,std::size_t=boost::unordered::detail::foa::default_bucket_count,Hash=Hash (),Pred=Pred (),Allocator=Allocator ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1764659"></a>

## boost::unordered::unordered_flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 575 · prototype

```
boost::unordered::unordered_flat_set(std::initializer_list<T>,std::size_t=boost::unordered::detail::foa::default_bucket_count,Hash=Hash (),Pred=Pred (),Allocator=Allocator ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1764660"></a>

## boost::unordered::unordered_flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 583 · prototype

```
boost::unordered::unordered_flat_set(InputIterator,InputIterator,std::size_t,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1764661"></a>

## boost::unordered::unordered_flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 594 · prototype

```
boost::unordered::unordered_flat_set(InputIterator,InputIterator,std::size_t,Hash,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1764662"></a>

## boost::unordered::unordered_flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 603 · prototype

```
boost::unordered::unordered_flat_set(std::initializer_list<T>,std::size_t,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1764663"></a>

## boost::unordered::unordered_flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 609 · prototype

```
boost::unordered::unordered_flat_set(std::initializer_list<T>,std::size_t,Hash,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1764664"></a>

## boost::unordered::unordered_flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 615 · prototype

```
boost::unordered::unordered_flat_set(InputIterator,InputIterator,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1764665"></a>

## boost::unordered::unordered_flat_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set.hpp, строка 624 · prototype

```
boost::unordered::unordered_flat_set(std::initializer_list<T>,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1764666"></a>

## boost::unordered::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set_fwd.hpp, строка 31 · prototype

```
bool boost::unordered::operator ==(unordered_flat_set<Key,Hash,KeyEqual,Allocator> const & lhs,unordered_flat_set<Key,Hash,KeyEqual,Allocator> const & rhs)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764653)

<a id="sym-1764667"></a>

## boost::unordered::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set_fwd.hpp, строка 36 · prototype

```
bool boost::unordered::operator !=(unordered_flat_set<Key,Hash,KeyEqual,Allocator> const & lhs,unordered_flat_set<Key,Hash,KeyEqual,Allocator> const & rhs)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764654)

<a id="sym-1764668"></a>

## boost::unordered::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_flat_set_fwd.hpp, строка 41 · prototype

```
void boost::unordered::swap(unordered_flat_set<Key,Hash,KeyEqual,Allocator> & lhs,unordered_flat_set<Key,Hash,KeyEqual,Allocator> & rhs)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764655)

<a id="sym-1764669"></a>

## boost::unordered::unordered_map::unordered_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 83 · prototype

```
boost::unordered::unordered_map::unordered_map()
```

[Разбор связанной реализации](symbols-1765.md#sym-1764888)

<a id="sym-1764670"></a>

## boost::unordered::unordered_map::unordered_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 85 · prototype

```
boost::unordered::unordered_map::unordered_map(size_type,const hasher &=hasher (),const key_equal &=key_equal (),const allocator_type &=allocator_type ())
```

[Разбор связанной реализации](symbols-1765.md#sym-1764889)

<a id="sym-1764671"></a>

## boost::unordered::unordered_map::unordered_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 90 · prototype

```
boost::unordered::unordered_map::unordered_map(InputIt,InputIt,size_type=boost::unordered::detail::default_bucket_count,const hasher &=hasher (),const key_equal &=key_equal (),const allocator_type &=allocator_type ())
```

[Разбор связанной реализации](symbols-1765.md#sym-1764890)

<a id="sym-1764672"></a>

## boost::unordered::unordered_map::unordered_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 95 · prototype

```
boost::unordered::unordered_map::unordered_map(unordered_map const &)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764891)

<a id="sym-1764673"></a>

## boost::unordered::unordered_map::unordered_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 97 · function

```
boost::unordered::unordered_map::unordered_map(unordered_map && other)
```

AST · строки 97–102

```
99 Инициализирует — : table_(other.table_, boost::unordered::detail::move_tag())
100 Пустое тело функции.
```

<a id="sym-1764674"></a>

## boost::unordered::unordered_map::unordered_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 104 · prototype

```
boost::unordered::unordered_map::unordered_map(allocator_type const &)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764892)

<a id="sym-1764675"></a>

## boost::unordered::unordered_map::unordered_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 106 · prototype

```
boost::unordered::unordered_map::unordered_map(unordered_map const &,allocator_type const &)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764893)

<a id="sym-1764676"></a>

## boost::unordered::unordered_map::unordered_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 108 · prototype

```
boost::unordered::unordered_map::unordered_map(unordered_map &&,allocator_type const &)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764894)

<a id="sym-1764677"></a>

## boost::unordered::unordered_map::unordered_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 110 · prototype

```
boost::unordered::unordered_map::unordered_map(std::initializer_list<value_type>,size_type=boost::unordered::detail::default_bucket_count,const hasher &=hasher (),const key_equal & l=key_equal (),const allocator_type &=allocator_type ())
```

[Разбор связанной реализации](symbols-1765.md#sym-1764895)

<a id="sym-1764678"></a>

## boost::unordered::unordered_map::unordered_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 115 · prototype

```
boost::unordered::unordered_map::unordered_map(size_type,const allocator_type &)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764896)

<a id="sym-1764679"></a>

## boost::unordered::unordered_map::unordered_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 117 · prototype

```
boost::unordered::unordered_map::unordered_map(size_type,const hasher &,const allocator_type &)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764897)

<a id="sym-1764680"></a>

## boost::unordered::unordered_map::unordered_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 120 · prototype

```
boost::unordered::unordered_map::unordered_map(InputIterator,InputIterator,const allocator_type &)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764898)

<a id="sym-1764681"></a>

## boost::unordered::unordered_map::unordered_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 123 · prototype

```
boost::unordered::unordered_map::unordered_map(InputIt,InputIt,size_type,const allocator_type &)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764899)

<a id="sym-1764682"></a>

## boost::unordered::unordered_map::unordered_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 126 · prototype

```
boost::unordered::unordered_map::unordered_map(InputIt,InputIt,size_type,const hasher &,const allocator_type &)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764900)

<a id="sym-1764683"></a>

## boost::unordered::unordered_map::unordered_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 129 · prototype

```
boost::unordered::unordered_map::unordered_map(std::initializer_list<value_type>,const allocator_type &)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764901)

<a id="sym-1764684"></a>

## boost::unordered::unordered_map::unordered_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 131 · prototype

```
boost::unordered::unordered_map::unordered_map(std::initializer_list<value_type>,size_type,const allocator_type &)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764902)

<a id="sym-1764685"></a>

## boost::unordered::unordered_map::unordered_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 134 · prototype

```
boost::unordered::unordered_map::unordered_map(std::initializer_list<value_type>,size_type,const hasher &,const allocator_type &)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764903)

<a id="sym-1764686"></a>

## boost::unordered::unordered_map::~unordered_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 139 · prototype

```
boost::unordered::unordered_map::~unordered_map()
```

[Разбор связанной реализации](symbols-1765.md#sym-1764904)

<a id="sym-1764687"></a>

## boost::unordered::unordered_map::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 143 · function

```
unordered_map & boost::unordered::unordered_map::operator =(unordered_map const & x)
```

Границы Ctags · строки 143–147

```
145 Вызывает table_.assign(x.table_, std::true_type())
146 Возвращает *this
```

<a id="sym-1764688"></a>

## boost::unordered::unordered_map::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 149 · function

```
unordered_map & boost::unordered::unordered_map::operator =(unordered_map && x)
```

Границы Ctags · строки 149–156

```
154 Вызывает table_.move_assign(x.table_, std::true_type())
155 Возвращает *this
```

<a id="sym-1764689"></a>

## boost::unordered::unordered_map::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 158 · prototype

```
unordered_map & boost::unordered::unordered_map::operator =(std::initializer_list<value_type>)
```

Реализация для этой записи пока не установлена.

<a id="sym-1764690"></a>

## boost::unordered::unordered_map::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 160 · function

```
allocator_type boost::unordered::unordered_map::get_allocator() const
```

AST · строки 160–163

```
162 Возвращает allocator_type(table_.node_alloc())
```

<a id="sym-1764691"></a>

## boost::unordered::unordered_map::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 167 · function

```
iterator boost::unordered::unordered_map::begin()
```

Возвращает результат table_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–167

```
167 Возвращает table_.begin()
```

<a id="sym-1764692"></a>

## boost::unordered::unordered_map::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 169 · function

```
const_iterator boost::unordered::unordered_map::begin() const
```

AST · строки 169–172

```
171 Возвращает const_iterator(table_.begin())
```

<a id="sym-1764693"></a>

## boost::unordered::unordered_map::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 174 · function

```
iterator boost::unordered::unordered_map::end()
```

Возвращает результат iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–174

```
174 Возвращает iterator()
```

<a id="sym-1764694"></a>

## boost::unordered::unordered_map::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 176 · function

```
const_iterator boost::unordered::unordered_map::end() const
```

Возвращает результат const_iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–176

```
176 Возвращает const_iterator()
```

<a id="sym-1764695"></a>

## boost::unordered::unordered_map::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 178 · function

```
const_iterator boost::unordered::unordered_map::cbegin() const
```

AST · строки 178–181

```
180 Возвращает const_iterator(table_.begin())
```

<a id="sym-1764696"></a>

## boost::unordered::unordered_map::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 183 · function

```
const_iterator boost::unordered::unordered_map::cend() const
```

Возвращает результат const_iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–183

```
183 Возвращает const_iterator()
```

<a id="sym-1764697"></a>

## boost::unordered::unordered_map::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 187 · function

```
BOOST_ATTRIBUTE_NODISCARD bool boost::unordered::unordered_map::empty() const
```

Результат определяет оператор == для левого операнда table_.size_ и правого операнда 0.

AST · строки 187–190

```
189 Возвращает table_.size_ == 0
```

<a id="sym-1764698"></a>

## boost::unordered::unordered_map::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 192 · function

```
size_type boost::unordered::unordered_map::size() const
```

AST · строки 192–192

```
192 Возвращает table_.size_
```

<a id="sym-1764699"></a>

## boost::unordered::unordered_map::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 194 · prototype

```
size_type boost::unordered::unordered_map::max_size() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1764700"></a>

## boost::unordered::unordered_map::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 198 · function

```
std::pair<iterator,bool> boost::unordered::unordered_map::emplace(Args &&...args)
```

AST · строки 198–203

```
200 Возвращает table_.emplace_unique( table::extractor::extract(detail::as_const(args)...), std::forward<Args>(args)...)
```

<a id="sym-1764701"></a>

## boost::unordered::unordered_map::emplace_hint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 206 · function

```
iterator boost::unordered::unordered_map::emplace_hint(const_iterator hint,Args &&...args)
```

AST · строки 206–211

```
208 Возвращает table_.emplace_hint_unique(hint, table::extractor::extract(detail::as_const(args)...), std::forward<Args>(args)...)
```

<a id="sym-1764702"></a>

## boost::unordered::unordered_map::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 213 · function

```
std::pair<iterator,bool> boost::unordered::unordered_map::insert(value_type const & x)
```

Возвращает результат this->emplace с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–216

```
215 Возвращает this->emplace(x)
```

<a id="sym-1764703"></a>

## boost::unordered::unordered_map::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 218 · function

```
std::pair<iterator,bool> boost::unordered::unordered_map::insert(value_type && x)
```

AST · строки 218–221

```
220 Возвращает this->emplace(std::move(x))
```

<a id="sym-1764704"></a>

## boost::unordered::unordered_map::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 226 · function

```
boost::enable_if<std::is_constructible<value_type,P2 &&>,std::pair<iterator,bool>>::type boost::unordered::unordered_map::insert(P2 && obj)
```

AST · строки 226–229

```
228 Возвращает this->emplace(std::forward<P2>(obj))
```

<a id="sym-1764705"></a>

## boost::unordered::unordered_map::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 231 · function

```
iterator boost::unordered::unordered_map::insert(const_iterator hint,value_type const & x)
```

Возвращает результат this->emplace_hint с аргументами hint, x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 231–234

```
233 Возвращает this->emplace_hint(hint, x)
```

<a id="sym-1764706"></a>

## boost::unordered::unordered_map::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 236 · function

```
iterator boost::unordered::unordered_map::insert(const_iterator hint,value_type && x)
```

AST · строки 236–239

```
238 Возвращает this->emplace_hint(hint, std::move(x))
```

<a id="sym-1764707"></a>

## boost::unordered::unordered_map::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 244 · function

```
boost::enable_if<std::is_constructible<value_type,P2 &&>,iterator>::type boost::unordered::unordered_map::insert(const_iterator hint,P2 && obj)
```

AST · строки 244–247

```
246 Возвращает this->emplace_hint(hint, std::forward<P2>(obj))
```

<a id="sym-1764708"></a>

## boost::unordered::unordered_map::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 249 · prototype

```
void boost::unordered::unordered_map::insert(InputIt,InputIt)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764907)

<a id="sym-1764709"></a>

## boost::unordered::unordered_map::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 251 · prototype

```
void boost::unordered::unordered_map::insert(std::initializer_list<value_type>)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764908)

<a id="sym-1764710"></a>

## boost::unordered::unordered_map::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 255 · function

```
node_type boost::unordered::unordered_map::extract(const_iterator position)
```

AST · строки 255–260

```
257 Возвращает node_type( table_.extract_by_iterator_unique(position), allocator_type(table_.node_alloc()))
```

<a id="sym-1764711"></a>

## boost::unordered::unordered_map::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 262 · function

```
node_type boost::unordered::unordered_map::extract(const key_type & k)
```

AST · строки 262–267

```
264 Возвращает node_type( table_.extract_by_key_impl(k), allocator_type(table_.node_alloc()))
```

<a id="sym-1764712"></a>

## boost::unordered::unordered_map::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 273 · function

```
boost::enable_if_c<detail::transparent_non_iterable<Key,unordered_map>::value,node_type>::type boost::unordered::unordered_map::extract(Key && k)
```

AST · строки 273–278

```
275 Возвращает node_type( table_.extract_by_key_impl(std::forward<Key>(k)), allocator_type(table_.node_alloc()))
```

<a id="sym-1764713"></a>

## boost::unordered::unordered_map::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 280 · function

```
insert_return_type boost::unordered::unordered_map::insert(node_type && np)
```

AST · строки 280–285

```
282 Объявляет — insert_return_type result;
283 Вызывает table_.move_insert_node_type_unique((node_type&)np, result)
284 Возвращает result
```

<a id="sym-1764714"></a>

## boost::unordered::unordered_map::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 287 · function

```
iterator boost::unordered::unordered_map::insert(const_iterator hint,node_type && np)
```

Возвращает результат table_.move_insert_node_type_with_hint_unique с аргументами hint, np. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 287–290

```
289 Возвращает table_.move_insert_node_type_with_hint_unique(hint, np)
```

<a id="sym-1764715"></a>

## boost::unordered::unordered_map::try_emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 293 · function

```
std::pair<iterator,bool> boost::unordered::unordered_map::try_emplace(key_type const & k,Args &&...args)
```

AST · строки 293–296

```
295 Возвращает table_.try_emplace_unique(k, std::forward<Args>(args)...)
```

<a id="sym-1764716"></a>

## boost::unordered::unordered_map::try_emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 299 · function

```
std::pair<iterator,bool> boost::unordered::unordered_map::try_emplace(key_type && k,Args &&...args)
```

AST · строки 299–303

```
301 Возвращает table_.try_emplace_unique( std::move(k), std::forward<Args>(args)...)
```

<a id="sym-1764717"></a>

## boost::unordered::unordered_map::try_emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 309 · function

```
boost::enable_if_c<detail::transparent_non_iterable<Key,unordered_map>::value,std::pair<iterator,bool>>::type boost::unordered::unordered_map::try_emplace(Key && k,Args &&...args)
```

AST · строки 309–313

```
311 Возвращает table_.try_emplace_unique( std::forward<Key>(k), std::forward<Args>(args)...)
```

<a id="sym-1764718"></a>

## boost::unordered::unordered_map::try_emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 316 · function

```
iterator boost::unordered::unordered_map::try_emplace(const_iterator hint,key_type const & k,Args &&...args)
```

AST · строки 316–321

```
319 Возвращает table_.try_emplace_hint_unique( hint, k, std::forward<Args>(args)...)
```

<a id="sym-1764719"></a>

## boost::unordered::unordered_map::try_emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 324 · function

```
iterator boost::unordered::unordered_map::try_emplace(const_iterator hint,key_type && k,Args &&...args)
```

AST · строки 324–328

```
326 Возвращает table_.try_emplace_hint_unique( hint, std::move(k), std::forward<Args>(args)...)
```

<a id="sym-1764720"></a>

## boost::unordered::unordered_map::try_emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 334 · function

```
boost::enable_if_c<detail::transparent_non_iterable<Key,unordered_map>::value,iterator>::type boost::unordered::unordered_map::try_emplace(const_iterator hint,Key && k,Args &&...args)
```

AST · строки 334–338

```
336 Возвращает table_.try_emplace_hint_unique( hint, std::forward<Key>(k), std::forward<Args>(args)...)
```

<a id="sym-1764721"></a>

## boost::unordered::unordered_map::insert_or_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 341 · function

```
std::pair<iterator,bool> boost::unordered::unordered_map::insert_or_assign(key_type const & k,M && obj)
```

AST · строки 341–344

```
343 Возвращает table_.insert_or_assign_unique(k, std::forward<M>(obj))
```

<a id="sym-1764722"></a>

## boost::unordered::unordered_map::insert_or_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 347 · function

```
std::pair<iterator,bool> boost::unordered::unordered_map::insert_or_assign(key_type && k,M && obj)
```

AST · строки 347–351

```
349 Возвращает table_.insert_or_assign_unique( std::move(k), std::forward<M>(obj))
```

<a id="sym-1764723"></a>

## boost::unordered::unordered_map::insert_or_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 356 · function

```
boost::enable_if_c<detail::are_transparent<Key,H,P>::value,std::pair<iterator,bool>>::type boost::unordered::unordered_map::insert_or_assign(Key && k,M && obj)
```

AST · строки 356–360

```
358 Возвращает table_.insert_or_assign_unique( std::forward<Key>(k), std::forward<M>(obj))
```

<a id="sym-1764724"></a>

## boost::unordered::unordered_map::insert_or_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 363 · function

```
iterator boost::unordered::unordered_map::insert_or_assign(const_iterator,key_type const & k,M && obj)
```

AST · строки 363–366

```
365 Возвращает table_.insert_or_assign_unique(k, std::forward<M>(obj)).first
```

<a id="sym-1764725"></a>

## boost::unordered::unordered_map::insert_or_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 369 · function

```
iterator boost::unordered::unordered_map::insert_or_assign(const_iterator,key_type && k,M && obj)
```

AST · строки 369–374

```
371 Возвращает table_ .insert_or_assign_unique(std::move(k), std::forward<M>(obj)) .first
```

<a id="sym-1764726"></a>

## boost::unordered::unordered_map::insert_or_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 379 · function

```
boost::enable_if_c<detail::are_transparent<Key,H,P>::value,iterator>::type boost::unordered::unordered_map::insert_or_assign(const_iterator,Key && k,M && obj)
```

AST · строки 379–384

```
381 Возвращает table_ .insert_or_assign_unique(std::forward<Key>(k), std::forward<M>(obj)) .first
```

<a id="sym-1764727"></a>

## boost::unordered::unordered_map::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 386 · prototype

```
iterator boost::unordered::unordered_map::erase(iterator)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764909)

<a id="sym-1764728"></a>

## boost::unordered::unordered_map::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 387 · prototype

```
iterator boost::unordered::unordered_map::erase(const_iterator)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764910)

<a id="sym-1764729"></a>

## boost::unordered::unordered_map::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 388 · prototype

```
size_type boost::unordered::unordered_map::erase(const key_type &)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764911)

<a id="sym-1764730"></a>

## boost::unordered::unordered_map::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 389 · prototype

```
iterator boost::unordered::unordered_map::erase(const_iterator,const_iterator)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764912)

<a id="sym-1764731"></a>

## boost::unordered::unordered_map::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 395 · function

```
boost::enable_if_c<detail::transparent_non_iterable<Key,unordered_map>::value,size_type>::type boost::unordered::unordered_map::erase(Key && k)
```

AST · строки 395–398

```
397 Возвращает table_.erase_key_unique_impl(std::forward<Key>(k))
```

<a id="sym-1764732"></a>

## boost::unordered::unordered_map::quick_erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 401 · function

```
BOOST_UNORDERED_DEPRECATED ("Use erase instead")void boost::unordered::unordered_map::quick_erase(const_iterator it)
```

Передаёт управление erase с аргументами it. Сам вызов записан как отдельная инструкция.

AST · строки 401–401

```
401 Вызывает erase(it)
```

<a id="sym-1764733"></a>

## boost::unordered::unordered_map::erase_return_void

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 403 · function

```
BOOST_UNORDERED_DEPRECATED ("Use erase instead")void boost::unordered::unordered_map::erase_return_void(const_iterator it)
```

Передаёт управление erase с аргументами it. Сам вызов записан как отдельная инструкция.

AST · строки 403–403

```
403 Вызывает erase(it)
```

<a id="sym-1764734"></a>

## boost::unordered::unordered_map::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 405 · prototype

```
void boost::unordered::unordered_map::swap(unordered_map &)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764913)

<a id="sym-1764735"></a>

## boost::unordered::unordered_map::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 409 · function

```
void boost::unordered::unordered_map::clear()
```

Передаёт управление table_.clear_impl без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 409–409

```
409 Вызывает table_.clear_impl()
```

<a id="sym-1764736"></a>

## boost::unordered::unordered_map::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 412 · prototype

```
void boost::unordered::unordered_map::merge(boost::unordered_map<K,T,H2,P2,A> & source)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764914)

<a id="sym-1764737"></a>

## boost::unordered::unordered_map::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 415 · prototype

```
void boost::unordered::unordered_map::merge(boost::unordered_map<K,T,H2,P2,A> && source)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764915)

<a id="sym-1764738"></a>

## boost::unordered::unordered_map::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 418 · prototype

```
void boost::unordered::unordered_map::merge(boost::unordered_multimap<K,T,H2,P2,A> & source)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764916)

<a id="sym-1764739"></a>

## boost::unordered::unordered_map::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 421 · prototype

```
void boost::unordered::unordered_map::merge(boost::unordered_multimap<K,T,H2,P2,A> && source)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764917)

<a id="sym-1764740"></a>

## boost::unordered::unordered_map::hash_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 425 · prototype

```
hasher boost::unordered::unordered_map::hash_function() const
```

[Разбор связанной реализации](symbols-1765.md#sym-1764918)

<a id="sym-1764741"></a>

## boost::unordered::unordered_map::key_eq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 426 · prototype

```
key_equal boost::unordered::unordered_map::key_eq() const
```

[Разбор связанной реализации](symbols-1765.md#sym-1764919)

<a id="sym-1764742"></a>

## boost::unordered::unordered_map::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 430 · prototype

```
iterator boost::unordered::unordered_map::find(const key_type &)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764920)

<a id="sym-1764743"></a>

## boost::unordered::unordered_map::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 431 · prototype

```
const_iterator boost::unordered::unordered_map::find(const key_type &) const
```

[Разбор связанной реализации](symbols-1765.md#sym-1764921)

<a id="sym-1764744"></a>

## boost::unordered::unordered_map::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 436 · function

```
boost::enable_if_c<detail::are_transparent<Key,H,P>::value,iterator>::type boost::unordered::unordered_map::find(const Key & key)
```

Возвращает результат table_.find с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 436–439

```
438 Возвращает table_.find(key)
```

<a id="sym-1764745"></a>

## boost::unordered::unordered_map::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 444 · function

```
boost::enable_if_c<detail::are_transparent<Key,H,P>::value,const_iterator>::type boost::unordered::unordered_map::find(const Key & key) const
```

AST · строки 444–447

```
446 Возвращает const_iterator(table_.find(key))
```

<a id="sym-1764746"></a>

## boost::unordered::unordered_map::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 451 · prototype

```
iterator boost::unordered::unordered_map::find(CompatibleKey const &,CompatibleHash const &,CompatiblePredicate const &)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764922)

<a id="sym-1764747"></a>

## boost::unordered::unordered_map::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 456 · prototype

```
const_iterator boost::unordered::unordered_map::find(CompatibleKey const &,CompatibleHash const &,CompatiblePredicate const &) const
```

[Разбор связанной реализации](symbols-1765.md#sym-1764923)

<a id="sym-1764748"></a>

## boost::unordered::unordered_map::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 459 · function

```
bool boost::unordered::unordered_map::contains(const key_type & k) const
```

AST · строки 459–462

```
461 Возвращает table_.find(k) != this->end()
```

<a id="sym-1764749"></a>

## boost::unordered::unordered_map::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 467 · function

```
boost::enable_if_c<detail::are_transparent<Key,H,P>::value,bool>::type boost::unordered::unordered_map::contains(const Key & k) const
```

AST · строки 467–470

```
469 Возвращает table_.find(k) != this->end()
```

<a id="sym-1764750"></a>

## boost::unordered::unordered_map::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 472 · prototype

```
size_type boost::unordered::unordered_map::count(const key_type &) const
```

[Разбор связанной реализации](symbols-1765.md#sym-1764924)

<a id="sym-1764751"></a>

## boost::unordered::unordered_map::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 477 · function

```
boost::enable_if_c<detail::are_transparent<Key,H,P>::value,size_type>::type boost::unordered::unordered_map::count(const Key & k) const
```

AST · строки 477–480

```
479 Возвращает (table_.find(k) != this->end() ? 1 : 0)
```

<a id="sym-1764752"></a>

## boost::unordered::unordered_map::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 482 · prototype

```
std::pair<iterator,iterator> boost::unordered::unordered_map::equal_range(const key_type &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1764753"></a>

## boost::unordered::unordered_map::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 483 · prototype

```
std::pair<const_iterator,const_iterator> boost::unordered::unordered_map::equal_range(const key_type &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1764754"></a>

## boost::unordered::unordered_map::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 489 · function

```
boost::enable_if_c<detail::are_transparent<Key,H,P>::value,std::pair<iterator,iterator>>::type boost::unordered::unordered_map::equal_range(const Key & key)
```

AST · строки 489–498

```
491 Объявляет — iterator first = table_.find(key);
492 Объявляет — iterator last = first;
493 Если (last != this->end())
494   Операция — ++last
497 Возвращает std::make_pair(first, last)
```

<a id="sym-1764755"></a>

## boost::unordered::unordered_map::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 503 · function

```
boost::enable_if_c<detail::are_transparent<Key,H,P>::value,std::pair<const_iterator,const_iterator>>::type boost::unordered::unordered_map::equal_range(const Key & key) const
```

AST · строки 503–512

```
505 Объявляет — iterator first = table_.find(key);
506 Объявляет — iterator last = first;
507 Если (last != this->end())
508   Операция — ++last
511 Возвращает std::make_pair(first, last)
```

<a id="sym-1764756"></a>

## boost::unordered::unordered_map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 514 · prototype

```
mapped_type & boost::unordered::unordered_map::operator [](const key_type &)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764927)

<a id="sym-1764757"></a>

## boost::unordered::unordered_map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 515 · prototype

```
mapped_type & boost::unordered::unordered_map::operator [](key_type &&)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764928)

<a id="sym-1764758"></a>

## boost::unordered::unordered_map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 520 · prototype

```
boost::enable_if_c<detail::are_transparent<Key,H,P>::value,mapped_type &>::type boost::unordered::unordered_map::operator [](Key && k)
```

Реализация для этой записи пока не установлена.

<a id="sym-1764759"></a>

## boost::unordered::unordered_map::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 522 · prototype

```
mapped_type & boost::unordered::unordered_map::at(const key_type &)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764930)

<a id="sym-1764760"></a>

## boost::unordered::unordered_map::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 523 · prototype

```
mapped_type const & boost::unordered::unordered_map::at(const key_type &) const
```

[Разбор связанной реализации](symbols-1765.md#sym-1764931)

<a id="sym-1764761"></a>

## boost::unordered::unordered_map::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 528 · prototype

```
boost::enable_if_c<detail::are_transparent<Key,H,P>::value,mapped_type &>::type boost::unordered::unordered_map::at(Key && k)
```

Реализация для этой записи пока не установлена.

<a id="sym-1764762"></a>

## boost::unordered::unordered_map::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 533 · prototype

```
boost::enable_if_c<detail::are_transparent<Key,H,P>::value,mapped_type const &>::type boost::unordered::unordered_map::at(Key && k) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1764763"></a>

## boost::unordered::unordered_map::bucket_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 537 · function

```
size_type boost::unordered::unordered_map::bucket_count() const
```

Возвращает результат table_.bucket_count без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 537–537

```
537 Возвращает table_.bucket_count()
```

<a id="sym-1764764"></a>

## boost::unordered::unordered_map::max_bucket_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 539 · function

```
size_type boost::unordered::unordered_map::max_bucket_count() const
```

Возвращает результат table_.max_bucket_count без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 539–542

```
541 Возвращает table_.max_bucket_count()
```

<a id="sym-1764765"></a>

## boost::unordered::unordered_map::bucket_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 544 · prototype

```
size_type boost::unordered::unordered_map::bucket_size(size_type) const
```

[Разбор связанной реализации](symbols-1765.md#sym-1764934)

<a id="sym-1764766"></a>

## boost::unordered::unordered_map::bucket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 546 · function

```
size_type boost::unordered::unordered_map::bucket(const key_type & k) const
```

AST · строки 546–549

```
548 Возвращает table_.hash_to_bucket(table_.hash(k))
```

<a id="sym-1764767"></a>

## boost::unordered::unordered_map::bucket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 554 · function

```
boost::enable_if_c<detail::are_transparent<Key,H,P>::value,size_type>::type boost::unordered::unordered_map::bucket(Key && k) const
```

AST · строки 554–557

```
556 Возвращает table_.hash_to_bucket(table_.hash(std::forward<Key>(k)))
```

<a id="sym-1764768"></a>

## boost::unordered::unordered_map::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 559 · function

```
local_iterator boost::unordered::unordered_map::begin(size_type n)
```

Возвращает результат table_.begin с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 559–559

```
559 Возвращает table_.begin(n)
```

<a id="sym-1764769"></a>

## boost::unordered::unordered_map::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 561 · function

```
const_local_iterator boost::unordered::unordered_map::begin(size_type n) const
```

AST · строки 561–564

```
563 Возвращает const_local_iterator(table_.begin(n))
```

<a id="sym-1764770"></a>

## boost::unordered::unordered_map::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 566 · function

```
local_iterator boost::unordered::unordered_map::end(size_type)
```

Возвращает результат local_iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 566–566

```
566 Возвращает local_iterator()
```

<a id="sym-1764771"></a>

## boost::unordered::unordered_map::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 567 · function

```
const_local_iterator boost::unordered::unordered_map::end(size_type) const
```

Возвращает результат const_local_iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 567–570

```
569 Возвращает const_local_iterator()
```

<a id="sym-1764772"></a>

## boost::unordered::unordered_map::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 572 · function

```
const_local_iterator boost::unordered::unordered_map::cbegin(size_type n) const
```

AST · строки 572–575

```
574 Возвращает const_local_iterator(table_.begin(n))
```

<a id="sym-1764773"></a>

## boost::unordered::unordered_map::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 577 · function

```
const_local_iterator boost::unordered::unordered_map::cend(size_type) const
```

Возвращает результат const_local_iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 577–580

```
579 Возвращает const_local_iterator()
```

<a id="sym-1764774"></a>

## boost::unordered::unordered_map::load_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 584 · prototype

```
float boost::unordered::unordered_map::load_factor() const
```

[Разбор связанной реализации](symbols-1765.md#sym-1764935)

<a id="sym-1764775"></a>

## boost::unordered::unordered_map::max_load_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 585 · function

```
float boost::unordered::unordered_map::max_load_factor() const
```

AST · строки 585–585

```
585 Возвращает table_.mlf_
```

<a id="sym-1764776"></a>

## boost::unordered::unordered_map::max_load_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 586 · prototype

```
void boost::unordered::unordered_map::max_load_factor(float)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764936)

<a id="sym-1764777"></a>

## boost::unordered::unordered_map::rehash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 587 · prototype

```
void boost::unordered::unordered_map::rehash(size_type)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764937)

<a id="sym-1764778"></a>

## boost::unordered::unordered_map::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 588 · prototype

```
void boost::unordered::unordered_map::reserve(size_type)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764938)

<a id="sym-1764779"></a>

## boost::unordered::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 599 · function

```
void boost::unordered::serialize(Archive & ar,unordered_map<K,T,H,P,A> & m,unsigned int version)
```

Передаёт управление detail::serialize_fca_container с аргументами ar, m, version. Сам вызов записан как отдельная инструкция.

AST · строки 599–603

```
602 Вызывает detail::serialize_fca_container(ar, m, version)
```

<a id="sym-1764780"></a>

## boost::unordered::unordered_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 618 · prototype

```
boost::unordered::unordered_map(InputIterator,InputIterator,std::size_t=boost::unordered::detail::default_bucket_count,Hash=Hash (),Pred=Pred (),Allocator=Allocator ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1764781"></a>

## boost::unordered::unordered_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 632 · prototype

```
boost::unordered::unordered_map(std::initializer_list<std::pair<Key,T>>,std::size_t=boost::unordered::detail::default_bucket_count,Hash=Hash (),Pred=Pred (),Allocator=Allocator ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1764782"></a>

## boost::unordered::unordered_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 640 · prototype

```
boost::unordered::unordered_map(InputIterator,InputIterator,std::size_t,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1764783"></a>

## boost::unordered::unordered_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 650 · prototype

```
boost::unordered::unordered_map(InputIterator,InputIterator,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1764784"></a>

## boost::unordered::unordered_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 661 · prototype

```
boost::unordered::unordered_map(InputIterator,InputIterator,std::size_t,Hash,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1764785"></a>

## boost::unordered::unordered_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 669 · prototype

```
boost::unordered::unordered_map(std::initializer_list<std::pair<Key,T>>,std::size_t,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1764786"></a>

## boost::unordered::unordered_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 676 · prototype

```
boost::unordered::unordered_map(std::initializer_list<std::pair<Key,T>>,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1764787"></a>

## boost::unordered::unordered_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 684 · prototype

```
boost::unordered::unordered_map(std::initializer_list<std::pair<Key,T>>,std::size_t,Hash,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1764788"></a>

## boost::unordered::unordered_multimap::unordered_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 733 · prototype

```
boost::unordered::unordered_multimap::unordered_multimap()
```

[Разбор связанной реализации](symbols-1765.md#sym-1764943)

<a id="sym-1764789"></a>

## boost::unordered::unordered_multimap::unordered_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 735 · prototype

```
boost::unordered::unordered_multimap::unordered_multimap(size_type,const hasher &=hasher (),const key_equal &=key_equal (),const allocator_type &=allocator_type ())
```

[Разбор связанной реализации](symbols-1765.md#sym-1764944)

<a id="sym-1764790"></a>

## boost::unordered::unordered_multimap::unordered_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 740 · prototype

```
boost::unordered::unordered_multimap::unordered_multimap(InputIt,InputIt,size_type=boost::unordered::detail::default_bucket_count,const hasher &=hasher (),const key_equal &=key_equal (),const allocator_type &=allocator_type ())
```

[Разбор связанной реализации](symbols-1765.md#sym-1764945)

<a id="sym-1764791"></a>

## boost::unordered::unordered_multimap::unordered_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 745 · prototype

```
boost::unordered::unordered_multimap::unordered_multimap(unordered_multimap const &)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764946)

<a id="sym-1764792"></a>

## boost::unordered::unordered_multimap::unordered_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 747 · function

```
boost::unordered::unordered_multimap::unordered_multimap(unordered_multimap && other)
```

AST · строки 747–752

```
749 Инициализирует — : table_(other.table_, boost::unordered::detail::move_tag())
750 Пустое тело функции.
```

<a id="sym-1764793"></a>

## boost::unordered::unordered_multimap::unordered_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 754 · prototype

```
boost::unordered::unordered_multimap::unordered_multimap(allocator_type const &)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764947)

<a id="sym-1764794"></a>

## boost::unordered::unordered_multimap::unordered_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 756 · prototype

```
boost::unordered::unordered_multimap::unordered_multimap(unordered_multimap const &,allocator_type const &)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764948)

<a id="sym-1764795"></a>

## boost::unordered::unordered_multimap::unordered_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 758 · prototype

```
boost::unordered::unordered_multimap::unordered_multimap(unordered_multimap &&,allocator_type const &)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764949)

<a id="sym-1764796"></a>

## boost::unordered::unordered_multimap::unordered_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 760 · prototype

```
boost::unordered::unordered_multimap::unordered_multimap(std::initializer_list<value_type>,size_type=boost::unordered::detail::default_bucket_count,const hasher &=hasher (),const key_equal & l=key_equal (),const allocator_type &=allocator_type ())
```

[Разбор связанной реализации](symbols-1765.md#sym-1764950)

<a id="sym-1764797"></a>

## boost::unordered::unordered_multimap::unordered_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 765 · prototype

```
boost::unordered::unordered_multimap::unordered_multimap(size_type,const allocator_type &)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764951)

<a id="sym-1764798"></a>

## boost::unordered::unordered_multimap::unordered_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 767 · prototype

```
boost::unordered::unordered_multimap::unordered_multimap(size_type,const hasher &,const allocator_type &)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764952)

<a id="sym-1764799"></a>

## boost::unordered::unordered_multimap::unordered_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 771 · prototype

```
boost::unordered::unordered_multimap::unordered_multimap(InputIterator,InputIterator,const allocator_type &)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764953)

<a id="sym-1764800"></a>

## boost::unordered::unordered_multimap::unordered_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 774 · prototype

```
boost::unordered::unordered_multimap::unordered_multimap(InputIt,InputIt,size_type,const allocator_type &)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764954)

<a id="sym-1764801"></a>

## boost::unordered::unordered_multimap::unordered_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 777 · prototype

```
boost::unordered::unordered_multimap::unordered_multimap(InputIt,InputIt,size_type,const hasher &,const allocator_type &)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764955)

<a id="sym-1764802"></a>

## boost::unordered::unordered_multimap::unordered_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 780 · prototype

```
boost::unordered::unordered_multimap::unordered_multimap(std::initializer_list<value_type>,const allocator_type &)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764956)

<a id="sym-1764803"></a>

## boost::unordered::unordered_multimap::unordered_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 783 · prototype

```
boost::unordered::unordered_multimap::unordered_multimap(std::initializer_list<value_type>,size_type,const allocator_type &)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764957)

<a id="sym-1764804"></a>

## boost::unordered::unordered_multimap::unordered_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 786 · prototype

```
boost::unordered::unordered_multimap::unordered_multimap(std::initializer_list<value_type>,size_type,const hasher &,const allocator_type &)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764958)

<a id="sym-1764805"></a>

## boost::unordered::unordered_multimap::~unordered_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 791 · prototype

```
boost::unordered::unordered_multimap::~unordered_multimap()
```

[Разбор связанной реализации](symbols-1765.md#sym-1764959)

<a id="sym-1764806"></a>

## boost::unordered::unordered_multimap::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 795 · function

```
unordered_multimap & boost::unordered::unordered_multimap::operator =(unordered_multimap const & x)
```

Границы Ctags · строки 795–799

```
797 Вызывает table_.assign(x.table_, std::false_type())
798 Возвращает *this
```

<a id="sym-1764807"></a>

## boost::unordered::unordered_multimap::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 801 · function

```
unordered_multimap & boost::unordered::unordered_multimap::operator =(unordered_multimap && x)
```

Границы Ctags · строки 801–808

```
806 Вызывает table_.move_assign(x.table_, std::false_type())
807 Возвращает *this
```

<a id="sym-1764808"></a>

## boost::unordered::unordered_multimap::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 810 · prototype

```
unordered_multimap & boost::unordered::unordered_multimap::operator =(std::initializer_list<value_type>)
```

Реализация для этой записи пока не установлена.

<a id="sym-1764809"></a>

## boost::unordered::unordered_multimap::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 812 · function

```
allocator_type boost::unordered::unordered_multimap::get_allocator() const
```

AST · строки 812–815

```
814 Возвращает allocator_type(table_.node_alloc())
```

<a id="sym-1764810"></a>

## boost::unordered::unordered_multimap::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 819 · function

```
iterator boost::unordered::unordered_multimap::begin()
```

AST · строки 819–819

```
819 Возвращает iterator(table_.begin())
```

<a id="sym-1764811"></a>

## boost::unordered::unordered_multimap::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 821 · function

```
const_iterator boost::unordered::unordered_multimap::begin() const
```

AST · строки 821–824

```
823 Возвращает const_iterator(table_.begin())
```

<a id="sym-1764812"></a>

## boost::unordered::unordered_multimap::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 826 · function

```
iterator boost::unordered::unordered_multimap::end()
```

Возвращает результат iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 826–826

```
826 Возвращает iterator()
```

<a id="sym-1764813"></a>

## boost::unordered::unordered_multimap::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 828 · function

```
const_iterator boost::unordered::unordered_multimap::end() const
```

Возвращает результат const_iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 828–828

```
828 Возвращает const_iterator()
```

<a id="sym-1764814"></a>

## boost::unordered::unordered_multimap::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 830 · function

```
const_iterator boost::unordered::unordered_multimap::cbegin() const
```

AST · строки 830–833

```
832 Возвращает const_iterator(table_.begin())
```

<a id="sym-1764815"></a>

## boost::unordered::unordered_multimap::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 835 · function

```
const_iterator boost::unordered::unordered_multimap::cend() const
```

Возвращает результат const_iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 835–835

```
835 Возвращает const_iterator()
```

<a id="sym-1764816"></a>

## boost::unordered::unordered_multimap::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 839 · function

```
BOOST_ATTRIBUTE_NODISCARD bool boost::unordered::unordered_multimap::empty() const
```

Результат определяет оператор == для левого операнда table_.size_ и правого операнда 0.

AST · строки 839–842

```
841 Возвращает table_.size_ == 0
```

<a id="sym-1764817"></a>

## boost::unordered::unordered_multimap::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 844 · function

```
size_type boost::unordered::unordered_multimap::size() const
```

AST · строки 844–844

```
844 Возвращает table_.size_
```

<a id="sym-1764818"></a>

## boost::unordered::unordered_multimap::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 846 · prototype

```
size_type boost::unordered::unordered_multimap::max_size() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1764819"></a>

## boost::unordered::unordered_multimap::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 850 · function

```
iterator boost::unordered::unordered_multimap::emplace(Args &&...args)
```

AST · строки 850–855

```
852 Возвращает iterator(table_.emplace_equiv( boost::unordered::detail::func::construct_node_from_args( table_.node_alloc(), std::forward<Args>(args)...)))
```

<a id="sym-1764820"></a>

## boost::unordered::unordered_multimap::emplace_hint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 858 · function

```
iterator boost::unordered::unordered_multimap::emplace_hint(const_iterator hint,Args &&...args)
```

AST · строки 858–863

```
860 Возвращает iterator(table_.emplace_hint_equiv( hint, boost::unordered::detail::func::construct_node_from_args( table_.node_alloc(), std::forward<Args>(args)...)))
```

<a id="sym-1764821"></a>

## boost::unordered::unordered_multimap::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 865 · function

```
iterator boost::unordered::unordered_multimap::insert(value_type const & x)
```

Возвращает результат this->emplace с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 865–865

```
865 Возвращает this->emplace(x)
```

<a id="sym-1764822"></a>

## boost::unordered::unordered_multimap::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 867 · function

```
iterator boost::unordered::unordered_multimap::insert(value_type && x)
```

AST · строки 867–867

```
867 Возвращает this->emplace(std::move(x))
```

<a id="sym-1764823"></a>

## boost::unordered::unordered_multimap::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 872 · function

```
boost::enable_if<std::is_constructible<value_type,P2 &&>,iterator>::type boost::unordered::unordered_multimap::insert(P2 && obj)
```

AST · строки 872–875

```
874 Возвращает this->emplace(std::forward<P2>(obj))
```

<a id="sym-1764824"></a>

## boost::unordered::unordered_multimap::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 877 · function

```
iterator boost::unordered::unordered_multimap::insert(const_iterator hint,value_type const & x)
```

Возвращает результат this->emplace_hint с аргументами hint, x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 877–880

```
879 Возвращает this->emplace_hint(hint, x)
```

<a id="sym-1764825"></a>

## boost::unordered::unordered_multimap::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 882 · function

```
iterator boost::unordered::unordered_multimap::insert(const_iterator hint,value_type && x)
```

AST · строки 882–885

```
884 Возвращает this->emplace_hint(hint, std::move(x))
```

<a id="sym-1764826"></a>

## boost::unordered::unordered_multimap::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 890 · function

```
boost::enable_if<std::is_constructible<value_type,P2 &&>,iterator>::type boost::unordered::unordered_multimap::insert(const_iterator hint,P2 && obj)
```

AST · строки 890–893

```
892 Возвращает this->emplace_hint(hint, std::forward<P2>(obj))
```

<a id="sym-1764827"></a>

## boost::unordered::unordered_multimap::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 895 · prototype

```
void boost::unordered::unordered_multimap::insert(InputIt,InputIt)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764962)

<a id="sym-1764828"></a>

## boost::unordered::unordered_multimap::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 897 · prototype

```
void boost::unordered::unordered_multimap::insert(std::initializer_list<value_type>)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764963)

<a id="sym-1764829"></a>

## boost::unordered::unordered_multimap::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 901 · function

```
node_type boost::unordered::unordered_multimap::extract(const_iterator position)
```

AST · строки 901–905

```
903 Возвращает node_type( table_.extract_by_iterator_equiv(position), table_.node_alloc())
```

<a id="sym-1764830"></a>

## boost::unordered::unordered_multimap::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 907 · function

```
node_type boost::unordered::unordered_multimap::extract(const key_type & k)
```

AST · строки 907–910

```
909 Возвращает node_type(table_.extract_by_key_impl(k), table_.node_alloc())
```

<a id="sym-1764831"></a>

## boost::unordered::unordered_multimap::extract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 916 · function

```
boost::enable_if_c<detail::transparent_non_iterable<Key,unordered_multimap>::value,node_type>::type boost::unordered::unordered_multimap::extract(const Key & k)
```

AST · строки 916–919

```
918 Возвращает node_type(table_.extract_by_key_impl(k), table_.node_alloc())
```

<a id="sym-1764832"></a>

## boost::unordered::unordered_multimap::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 921 · function

```
iterator boost::unordered::unordered_multimap::insert(node_type && np)
```

Возвращает результат table_.move_insert_node_type_equiv с аргументами np. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 921–924

```
923 Возвращает table_.move_insert_node_type_equiv(np)
```

<a id="sym-1764833"></a>

## boost::unordered::unordered_multimap::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 926 · function

```
iterator boost::unordered::unordered_multimap::insert(const_iterator hint,node_type && np)
```

Возвращает результат table_.move_insert_node_type_with_hint_equiv с аргументами hint, np. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 926–929

```
928 Возвращает table_.move_insert_node_type_with_hint_equiv(hint, np)
```

<a id="sym-1764834"></a>

## boost::unordered::unordered_multimap::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 931 · prototype

```
iterator boost::unordered::unordered_multimap::erase(iterator)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764964)

<a id="sym-1764835"></a>

## boost::unordered::unordered_multimap::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 932 · prototype

```
iterator boost::unordered::unordered_multimap::erase(const_iterator)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764965)

<a id="sym-1764836"></a>

## boost::unordered::unordered_multimap::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 933 · prototype

```
size_type boost::unordered::unordered_multimap::erase(const key_type &)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764966)

<a id="sym-1764837"></a>

## boost::unordered::unordered_multimap::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 934 · prototype

```
iterator boost::unordered::unordered_multimap::erase(const_iterator,const_iterator)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764967)

<a id="sym-1764838"></a>

## boost::unordered::unordered_multimap::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 940 · function

```
boost::enable_if_c<detail::transparent_non_iterable<Key,unordered_multimap>::value,size_type>::type boost::unordered::unordered_multimap::erase(Key && k)
```

AST · строки 940–943

```
942 Возвращает table_.erase_key_equiv_impl(std::forward<Key>(k))
```

<a id="sym-1764839"></a>

## boost::unordered::unordered_multimap::quick_erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 946 · function

```
BOOST_UNORDERED_DEPRECATED ("Use erase instead")void boost::unordered::unordered_multimap::quick_erase(const_iterator it)
```

Передаёт управление erase с аргументами it. Сам вызов записан как отдельная инструкция.

AST · строки 946–946

```
946 Вызывает erase(it)
```

<a id="sym-1764840"></a>

## boost::unordered::unordered_multimap::erase_return_void

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 948 · function

```
BOOST_UNORDERED_DEPRECATED ("Use erase instead")void boost::unordered::unordered_multimap::erase_return_void(const_iterator it)
```

Передаёт управление erase с аргументами it. Сам вызов записан как отдельная инструкция.

AST · строки 948–948

```
948 Вызывает erase(it)
```

<a id="sym-1764841"></a>

## boost::unordered::unordered_multimap::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 950 · prototype

```
void boost::unordered::unordered_multimap::swap(unordered_multimap &)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764968)

<a id="sym-1764842"></a>

## boost::unordered::unordered_multimap::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 954 · function

```
void boost::unordered::unordered_multimap::clear()
```

Передаёт управление table_.clear_impl без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 954–954

```
954 Вызывает table_.clear_impl()
```

<a id="sym-1764843"></a>

## boost::unordered::unordered_multimap::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 957 · prototype

```
void boost::unordered::unordered_multimap::merge(boost::unordered_multimap<K,T,H2,P2,A> & source)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764971)

<a id="sym-1764844"></a>

## boost::unordered::unordered_multimap::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 960 · prototype

```
void boost::unordered::unordered_multimap::merge(boost::unordered_multimap<K,T,H2,P2,A> && source)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764972)

<a id="sym-1764845"></a>

## boost::unordered::unordered_multimap::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 963 · prototype

```
void boost::unordered::unordered_multimap::merge(boost::unordered_map<K,T,H2,P2,A> & source)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764973)

<a id="sym-1764846"></a>

## boost::unordered::unordered_multimap::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 966 · prototype

```
void boost::unordered::unordered_multimap::merge(boost::unordered_map<K,T,H2,P2,A> && source)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764974)

<a id="sym-1764847"></a>

## boost::unordered::unordered_multimap::hash_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 970 · prototype

```
hasher boost::unordered::unordered_multimap::hash_function() const
```

[Разбор связанной реализации](symbols-1765.md#sym-1764969)

<a id="sym-1764848"></a>

## boost::unordered::unordered_multimap::key_eq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 971 · prototype

```
key_equal boost::unordered::unordered_multimap::key_eq() const
```

[Разбор связанной реализации](symbols-1765.md#sym-1764970)

<a id="sym-1764849"></a>

## boost::unordered::unordered_multimap::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 975 · prototype

```
iterator boost::unordered::unordered_multimap::find(const key_type &)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764975)

<a id="sym-1764850"></a>

## boost::unordered::unordered_multimap::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 976 · prototype

```
const_iterator boost::unordered::unordered_multimap::find(const key_type &) const
```

[Разбор связанной реализации](symbols-1765.md#sym-1764976)

<a id="sym-1764851"></a>

## boost::unordered::unordered_multimap::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 981 · function

```
boost::enable_if_c<detail::are_transparent<Key,H,P>::value,iterator>::type boost::unordered::unordered_multimap::find(const Key & key)
```

Возвращает результат table_.find с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 981–984

```
983 Возвращает table_.find(key)
```

<a id="sym-1764852"></a>

## boost::unordered::unordered_multimap::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 989 · function

```
boost::enable_if_c<detail::are_transparent<Key,H,P>::value,const_iterator>::type boost::unordered::unordered_multimap::find(const Key & key) const
```

AST · строки 989–992

```
991 Возвращает const_iterator(table_.find(key))
```

<a id="sym-1764853"></a>

## boost::unordered::unordered_multimap::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 996 · prototype

```
iterator boost::unordered::unordered_multimap::find(CompatibleKey const &,CompatibleHash const &,CompatiblePredicate const &)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764977)

<a id="sym-1764854"></a>

## boost::unordered::unordered_multimap::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1001 · prototype

```
const_iterator boost::unordered::unordered_multimap::find(CompatibleKey const &,CompatibleHash const &,CompatiblePredicate const &) const
```

[Разбор связанной реализации](symbols-1765.md#sym-1764978)

<a id="sym-1764855"></a>

## boost::unordered::unordered_multimap::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1004 · function

```
bool boost::unordered::unordered_multimap::contains(key_type const & k) const
```

AST · строки 1004–1007

```
1006 Возвращает table_.find(k) != this->end()
```

<a id="sym-1764856"></a>

## boost::unordered::unordered_multimap::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1012 · function

```
boost::enable_if_c<detail::are_transparent<Key,H,P>::value,bool>::type boost::unordered::unordered_multimap::contains(const Key & k) const
```

AST · строки 1012–1015

```
1014 Возвращает table_.find(k) != this->end()
```

<a id="sym-1764857"></a>

## boost::unordered::unordered_multimap::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1017 · prototype

```
size_type boost::unordered::unordered_multimap::count(const key_type &) const
```

[Разбор связанной реализации](symbols-1765.md#sym-1764979)

<a id="sym-1764858"></a>

## boost::unordered::unordered_multimap::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1022 · function

```
boost::enable_if_c<detail::are_transparent<Key,H,P>::value,size_type>::type boost::unordered::unordered_multimap::count(const Key & k) const
```

Возвращает результат table_.group_count с аргументами k. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1022–1025

```
1024 Возвращает table_.group_count(k)
```

<a id="sym-1764859"></a>

## boost::unordered::unordered_multimap::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1027 · prototype

```
std::pair<iterator,iterator> boost::unordered::unordered_multimap::equal_range(const key_type &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1764860"></a>

## boost::unordered::unordered_multimap::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1028 · prototype

```
std::pair<const_iterator,const_iterator> boost::unordered::unordered_multimap::equal_range(const key_type &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1764861"></a>

## boost::unordered::unordered_multimap::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1034 · function

```
boost::enable_if_c<detail::are_transparent<Key,H,P>::value,std::pair<iterator,iterator>>::type boost::unordered::unordered_multimap::equal_range(const Key & key)
```

AST · строки 1034–1038

```
1036 Объявляет — iterator p = table_.find(key);
1037 Возвращает std::make_pair(p, table_.next_group(key, p))
```

<a id="sym-1764862"></a>

## boost::unordered::unordered_multimap::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1043 · function

```
boost::enable_if_c<detail::are_transparent<Key,H,P>::value,std::pair<const_iterator,const_iterator>>::type boost::unordered::unordered_multimap::equal_range(const Key & key) const
```

AST · строки 1043–1048

```
1045 Объявляет — iterator p = table_.find(key);
1046 Возвращает std::make_pair( const_iterator(p), const_iterator(table_.next_group(key, p)))
```

<a id="sym-1764863"></a>

## boost::unordered::unordered_multimap::bucket_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1052 · function

```
size_type boost::unordered::unordered_multimap::bucket_count() const
```

Возвращает результат table_.bucket_count без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1052–1052

```
1052 Возвращает table_.bucket_count()
```

<a id="sym-1764864"></a>

## boost::unordered::unordered_multimap::max_bucket_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1054 · function

```
size_type boost::unordered::unordered_multimap::max_bucket_count() const
```

Возвращает результат table_.max_bucket_count без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1054–1057

```
1056 Возвращает table_.max_bucket_count()
```

<a id="sym-1764865"></a>

## boost::unordered::unordered_multimap::bucket_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1059 · prototype

```
size_type boost::unordered::unordered_multimap::bucket_size(size_type) const
```

[Разбор связанной реализации](symbols-1765.md#sym-1764982)

<a id="sym-1764866"></a>

## boost::unordered::unordered_multimap::bucket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1061 · function

```
size_type boost::unordered::unordered_multimap::bucket(const key_type & k) const
```

AST · строки 1061–1064

```
1063 Возвращает table_.hash_to_bucket(table_.hash(k))
```

<a id="sym-1764867"></a>

## boost::unordered::unordered_multimap::bucket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1069 · function

```
boost::enable_if_c<detail::are_transparent<Key,H,P>::value,size_type>::type boost::unordered::unordered_multimap::bucket(Key && k) const
```

AST · строки 1069–1072

```
1071 Возвращает table_.hash_to_bucket(table_.hash(std::forward<Key>(k)))
```

<a id="sym-1764868"></a>

## boost::unordered::unordered_multimap::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1074 · function

```
local_iterator boost::unordered::unordered_multimap::begin(size_type n)
```

AST · строки 1074–1077

```
1076 Возвращает local_iterator(table_.begin(n))
```

<a id="sym-1764869"></a>

## boost::unordered::unordered_multimap::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1079 · function

```
const_local_iterator boost::unordered::unordered_multimap::begin(size_type n) const
```

AST · строки 1079–1082

```
1081 Возвращает const_local_iterator(table_.begin(n))
```

<a id="sym-1764870"></a>

## boost::unordered::unordered_multimap::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1084 · function

```
local_iterator boost::unordered::unordered_multimap::end(size_type)
```

Возвращает результат local_iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1084–1084

```
1084 Возвращает local_iterator()
```

<a id="sym-1764871"></a>

## boost::unordered::unordered_multimap::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1086 · function

```
const_local_iterator boost::unordered::unordered_multimap::end(size_type) const
```

Возвращает результат const_local_iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1086–1089

```
1088 Возвращает const_local_iterator()
```

<a id="sym-1764872"></a>

## boost::unordered::unordered_multimap::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1091 · function

```
const_local_iterator boost::unordered::unordered_multimap::cbegin(size_type n) const
```

AST · строки 1091–1094

```
1093 Возвращает const_local_iterator(table_.begin(n))
```

<a id="sym-1764873"></a>

## boost::unordered::unordered_multimap::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1096 · function

```
const_local_iterator boost::unordered::unordered_multimap::cend(size_type) const
```

Возвращает результат const_local_iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1096–1099

```
1098 Возвращает const_local_iterator()
```

<a id="sym-1764874"></a>

## boost::unordered::unordered_multimap::load_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1103 · prototype

```
float boost::unordered::unordered_multimap::load_factor() const
```

[Разбор связанной реализации](symbols-1765.md#sym-1764983)

<a id="sym-1764875"></a>

## boost::unordered::unordered_multimap::max_load_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1104 · function

```
float boost::unordered::unordered_multimap::max_load_factor() const
```

AST · строки 1104–1104

```
1104 Возвращает table_.mlf_
```

<a id="sym-1764876"></a>

## boost::unordered::unordered_multimap::max_load_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1105 · prototype

```
void boost::unordered::unordered_multimap::max_load_factor(float)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764984)

<a id="sym-1764877"></a>

## boost::unordered::unordered_multimap::rehash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1106 · prototype

```
void boost::unordered::unordered_multimap::rehash(size_type)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764985)

<a id="sym-1764878"></a>

## boost::unordered::unordered_multimap::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1107 · prototype

```
void boost::unordered::unordered_multimap::reserve(size_type)
```

[Разбор связанной реализации](symbols-1765.md#sym-1764986)

<a id="sym-1764879"></a>

## boost::unordered::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1118 · function

```
void boost::unordered::serialize(Archive & ar,unordered_multimap<K,T,H,P,A> & m,unsigned int version)
```

Передаёт управление detail::serialize_fca_container с аргументами ar, m, version. Сам вызов записан как отдельная инструкция.

AST · строки 1118–1122

```
1121 Вызывает detail::serialize_fca_container(ar, m, version)
```

<a id="sym-1764880"></a>

## boost::unordered::unordered_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1137 · prototype

```
boost::unordered::unordered_multimap(InputIterator,InputIterator,std::size_t=boost::unordered::detail::default_bucket_count,Hash=Hash (),Pred=Pred (),Allocator=Allocator ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1764881"></a>

## boost::unordered::unordered_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1151 · prototype

```
boost::unordered::unordered_multimap(std::initializer_list<std::pair<Key,T>>,std::size_t=boost::unordered::detail::default_bucket_count,Hash=Hash (),Pred=Pred (),Allocator=Allocator ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1764882"></a>

## boost::unordered::unordered_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1159 · prototype

```
boost::unordered::unordered_multimap(InputIterator,InputIterator,std::size_t,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1764883"></a>

## boost::unordered::unordered_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1169 · prototype

```
boost::unordered::unordered_multimap(InputIterator,InputIterator,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1764884"></a>

## boost::unordered::unordered_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1180 · prototype

```
boost::unordered::unordered_multimap(InputIterator,InputIterator,std::size_t,Hash,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1764885"></a>

## boost::unordered::unordered_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1189 · prototype

```
boost::unordered::unordered_multimap(std::initializer_list<std::pair<Key,T>>,std::size_t,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1764886"></a>

## boost::unordered::unordered_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1196 · prototype

```
boost::unordered::unordered_multimap(std::initializer_list<std::pair<Key,T>>,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1764887"></a>

## boost::unordered::unordered_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1204 · prototype

```
boost::unordered::unordered_multimap(std::initializer_list<std::pair<Key,T>>,std::size_t,Hash,Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1764888"></a>

## boost::unordered::unordered_map::unordered_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1213 · function

```
boost::unordered::unordered_map::unordered_map()
```

AST · строки 1213–1215

```
1214 Пустое тело функции.
```

<a id="sym-1764889"></a>

## boost::unordered::unordered_map::unordered_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1218 · function

```
boost::unordered::unordered_map::unordered_map(size_type n,const hasher & hf,const key_equal & eql,const allocator_type & a)
```

AST · строки 1218–1222

```
1220 Инициализирует — : table_(n, hf, eql, a)
1221 Пустое тело функции.
```

<a id="sym-1764890"></a>

## boost::unordered::unordered_map::unordered_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1226 · function

```
boost::unordered::unordered_map::unordered_map(InputIt f,InputIt l,size_type n,const hasher & hf,const key_equal & eql,const allocator_type & a)
```

AST · строки 1226–1232

```
1229 Инициализирует — : table_(boost::unordered::detail::initial_size(f, l, n), hf, eql, a)
1231 Вызывает this->insert(f, l)
```

<a id="sym-1764891"></a>

## boost::unordered::unordered_map::unordered_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1235 · function

```
boost::unordered::unordered_map::unordered_map(unordered_map const & other)
```

AST · строки 1235–1243

```
1236 Инициализирует — : table_(other.table_, unordered_map::value_allocator_traits:: select_on_container_copy_construction(other.get_allocator()))
1240 Если (other.size())
1241   Вызывает table_.copy_buckets(other.table_, std::true_type())
```

<a id="sym-1764892"></a>

## boost::unordered::unordered_map::unordered_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1246 · function

```
boost::unordered::unordered_map::unordered_map(allocator_type const & a)
```

AST · строки 1246–1250

```
1247 Инициализирует — : table_(boost::unordered::detail::default_bucket_count, hasher(), key_equal(), a)
1249 Пустое тело функции.
```

<a id="sym-1764893"></a>

## boost::unordered::unordered_map::unordered_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1253 · function

```
boost::unordered::unordered_map::unordered_map(unordered_map const & other,allocator_type const & a)
```

AST · строки 1253–1260

```
1255 Инициализирует — : table_(other.table_, a)
1257 Если (other.table_.size_)
1258   Вызывает table_.copy_buckets(other.table_, std::true_type())
```

<a id="sym-1764894"></a>

## boost::unordered::unordered_map::unordered_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1263 · function

```
boost::unordered::unordered_map::unordered_map(unordered_map && other,allocator_type const & a)
```

AST · строки 1263–1268

```
1265 Инициализирует — : table_(other.table_, a, boost::unordered::detail::move_tag())
1267 Вызывает table_.move_construct_buckets(other.table_)
```

<a id="sym-1764895"></a>

## boost::unordered::unordered_map::unordered_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1271 · function

```
boost::unordered::unordered_map::unordered_map(std::initializer_list<value_type> list,size_type n,const hasher & hf,const key_equal & eql,const allocator_type & a)
```

AST · строки 1271–1279

```
1274 Инициализирует — : table_( boost::unordered::detail::initial_size(list.begin(), list.end(), n), hf, eql, a)
1278 Вызывает this->insert(list.begin(), list.end())
```

<a id="sym-1764896"></a>

## boost::unordered::unordered_map::unordered_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1282 · function

```
boost::unordered::unordered_map::unordered_map(size_type n,const allocator_type & a)
```

AST · строки 1282–1286

```
1284 Инициализирует — : table_(n, hasher(), key_equal(), a)
1285 Пустое тело функции.
```

<a id="sym-1764897"></a>

## boost::unordered::unordered_map::unordered_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1289 · function

```
boost::unordered::unordered_map::unordered_map(size_type n,const hasher & hf,const allocator_type & a)
```

AST · строки 1289–1293

```
1291 Инициализирует — : table_(n, hf, key_equal(), a)
1292 Пустое тело функции.
```

<a id="sym-1764898"></a>

## boost::unordered::unordered_map::unordered_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1297 · function

```
boost::unordered::unordered_map::unordered_map(InputIterator f,InputIterator l,const allocator_type & a)
```

AST · строки 1297–1304

```
1299 Инициализирует — : table_(boost::unordered::detail::initial_size( f, l, detail::default_bucket_count), hasher(), key_equal(), a)
1303 Вызывает this->insert(f, l)
```

<a id="sym-1764899"></a>

## boost::unordered::unordered_map::unordered_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1308 · function

```
boost::unordered::unordered_map::unordered_map(InputIt f,InputIt l,size_type n,const allocator_type & a)
```

AST · строки 1308–1314

```
1310 Инициализирует — : table_(boost::unordered::detail::initial_size(f, l, n), hasher(), key_equal(), a)
1313 Вызывает this->insert(f, l)
```

<a id="sym-1764900"></a>

## boost::unordered::unordered_map::unordered_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1318 · function

```
boost::unordered::unordered_map::unordered_map(InputIt f,InputIt l,size_type n,const hasher & hf,const allocator_type & a)
```

AST · строки 1318–1324

```
1320 Инициализирует — : table_( boost::unordered::detail::initial_size(f, l, n), hf, key_equal(), a)
1323 Вызывает this->insert(f, l)
```

<a id="sym-1764901"></a>

## boost::unordered::unordered_map::unordered_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1327 · function

```
boost::unordered::unordered_map::unordered_map(std::initializer_list<value_type> list,const allocator_type & a)
```

AST · строки 1327–1334

```
1329 Инициализирует — : table_(boost::unordered::detail::initial_size( list.begin(), list.end(), detail::default_bucket_count), hasher(), key_equal(), a)
1333 Вызывает this->insert(list.begin(), list.end())
```

<a id="sym-1764902"></a>

## boost::unordered::unordered_map::unordered_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1337 · function

```
boost::unordered::unordered_map::unordered_map(std::initializer_list<value_type> list,size_type n,const allocator_type & a)
```

AST · строки 1337–1345

```
1340 Инициализирует — : table_( boost::unordered::detail::initial_size(list.begin(), list.end(), n), hasher(), key_equal(), a)
1344 Вызывает this->insert(list.begin(), list.end())
```

<a id="sym-1764903"></a>

## boost::unordered::unordered_map::unordered_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1348 · function

```
boost::unordered::unordered_map::unordered_map(std::initializer_list<value_type> list,size_type n,const hasher & hf,const allocator_type & a)
```

AST · строки 1348–1356

```
1351 Инициализирует — : table_( boost::unordered::detail::initial_size(list.begin(), list.end(), n), hf, key_equal(), a)
1355 Вызывает this->insert(list.begin(), list.end())
```

<a id="sym-1764904"></a>

## boost::unordered::unordered_map::~unordered_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1359 · function

```
boost::unordered::unordered_map::~unordered_map()
```

AST · строки 1359–1361

```
1360 Пустое тело функции.
```

<a id="sym-1764905"></a>

## boost::unordered::unordered_map::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1364 · function

```
unordered_map<K,T,H,P,A> & boost::unordered::unordered_map::operator =(std::initializer_list<value_type> list)
```

Границы Ctags · строки 1364–1370

```
1367 Вызывает this->clear()
1368 Вызывает this->insert(list.begin(), list.end())
1369 Возвращает *this
```

<a id="sym-1764906"></a>

## boost::unordered::unordered_map::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1375 · function

```
std::size_t boost::unordered::unordered_map::max_size() const
```

AST · строки 1375–1384

```
1377 Объявляет — using namespace std;
1380 Возвращает boost::unordered::detail::double_to_size( ceil(static_cast<double>(table_.mlf_) * static_cast<double>(table_.max_bucket_count()))) - 1
```

<a id="sym-1764907"></a>

## boost::unordered::unordered_map::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1390 · function

```
void boost::unordered::unordered_map::insert(InputIt first,InputIt last)
```

AST · строки 1390–1396

```
1392 Если (first != last)
1393   Вызывает table_.insert_range_unique( table::extractor::extract(*first), first, last)
```

<a id="sym-1764908"></a>

## boost::unordered::unordered_map::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1399 · function

```
void boost::unordered::unordered_map::insert(std::initializer_list<value_type> list)
```

AST · строки 1399–1403

```
1402 Вызывает this->insert(list.begin(), list.end())
```

<a id="sym-1764909"></a>

## boost::unordered::unordered_map::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1407 · function

```
unordered_map<K,T,H,P,A>::iterator boost::unordered::unordered_map::erase(iterator position)
```

Возвращает результат table_.erase_node с аргументами position. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1407–1410

```
1409 Возвращает table_.erase_node(position)
```

<a id="sym-1764910"></a>

## boost::unordered::unordered_map::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1414 · function

```
unordered_map<K,T,H,P,A>::iterator boost::unordered::unordered_map::erase(const_iterator position)
```

Возвращает результат table_.erase_node с аргументами position. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1414–1417

```
1416 Возвращает table_.erase_node(position)
```

<a id="sym-1764911"></a>

## boost::unordered::unordered_map::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1421 · function

```
unordered_map<K,T,H,P,A>::size_type boost::unordered::unordered_map::erase(const key_type & k)
```

Возвращает результат table_.erase_key_unique_impl с аргументами k. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1421–1424

```
1423 Возвращает table_.erase_key_unique_impl(k)
```

<a id="sym-1764912"></a>

## boost::unordered::unordered_map::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1428 · function

```
unordered_map<K,T,H,P,A>::iterator boost::unordered::unordered_map::erase(const_iterator first,const_iterator last)
```

Возвращает результат table_.erase_nodes_range с аргументами first, last. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1428–1432

```
1431 Возвращает table_.erase_nodes_range(first, last)
```

<a id="sym-1764913"></a>

## boost::unordered::unordered_map::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1435 · function

```
void boost::unordered::unordered_map::swap(unordered_map & other)
```

Передаёт управление table_.swap с аргументами other.table_. Сам вызов записан как отдельная инструкция.

AST · строки 1435–1441

```
1440 Вызывает table_.swap(other.table_)
```

<a id="sym-1764914"></a>

## boost::unordered::unordered_map::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1445 · function

```
void boost::unordered::unordered_map::merge(boost::unordered_map<K,T,H2,P2,A> & source)
```

Передаёт управление table_.merge_unique с аргументами source.table_. Сам вызов записан как отдельная инструкция.

AST · строки 1445–1449

```
1448 Вызывает table_.merge_unique(source.table_)
```

<a id="sym-1764915"></a>

## boost::unordered::unordered_map::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1453 · function

```
void boost::unordered::unordered_map::merge(boost::unordered_map<K,T,H2,P2,A> && source)
```

Передаёт управление table_.merge_unique с аргументами source.table_. Сам вызов записан как отдельная инструкция.

AST · строки 1453–1457

```
1456 Вызывает table_.merge_unique(source.table_)
```

<a id="sym-1764916"></a>

## boost::unordered::unordered_map::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1461 · function

```
void boost::unordered::unordered_map::merge(boost::unordered_multimap<K,T,H2,P2,A> & source)
```

Передаёт управление table_.merge_unique с аргументами source.table_. Сам вызов записан как отдельная инструкция.

AST · строки 1461–1465

```
1464 Вызывает table_.merge_unique(source.table_)
```

<a id="sym-1764917"></a>

## boost::unordered::unordered_map::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1469 · function

```
void boost::unordered::unordered_map::merge(boost::unordered_multimap<K,T,H2,P2,A> && source)
```

Передаёт управление table_.merge_unique с аргументами source.table_. Сам вызов записан как отдельная инструкция.

AST · строки 1469–1473

```
1472 Вызывает table_.merge_unique(source.table_)
```

<a id="sym-1764918"></a>

## boost::unordered::unordered_map::hash_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1479 · function

```
unordered_map<K,T,H,P,A>::hasher boost::unordered::unordered_map::hash_function() const
```

Возвращает результат table_.hash_function без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1479–1482

```
1481 Возвращает table_.hash_function()
```

<a id="sym-1764919"></a>

## boost::unordered::unordered_map::key_eq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1486 · function

```
unordered_map<K,T,H,P,A>::key_equal boost::unordered::unordered_map::key_eq() const
```

Возвращает результат table_.key_eq без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1486–1489

```
1488 Возвращает table_.key_eq()
```

<a id="sym-1764920"></a>

## boost::unordered::unordered_map::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1495 · function

```
unordered_map<K,T,H,P,A>::iterator boost::unordered::unordered_map::find(const key_type & k)
```

AST · строки 1495–1498

```
1497 Возвращает iterator(table_.find(k))
```

<a id="sym-1764921"></a>

## boost::unordered::unordered_map::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1502 · function

```
unordered_map<K,T,H,P,A>::const_iterator boost::unordered::unordered_map::find(const key_type & k) const
```

AST · строки 1502–1505

```
1504 Возвращает const_iterator(table_.find(k))
```

<a id="sym-1764922"></a>

## boost::unordered::unordered_map::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1511 · function

```
unordered_map<K,T,H,P,A>::iterator boost::unordered::unordered_map::find(CompatibleKey const & k,CompatibleHash const & hash,CompatiblePredicate const & eq)
```

Возвращает результат table_.transparent_find с аргументами k, hash, eq. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1511–1515

```
1514 Возвращает table_.transparent_find(k, hash, eq)
```

<a id="sym-1764923"></a>

## boost::unordered::unordered_map::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1521 · function

```
unordered_map<K,T,H,P,A>::const_iterator boost::unordered::unordered_map::find(CompatibleKey const & k,CompatibleHash const & hash,CompatiblePredicate const & eq) const
```

Возвращает результат table_.transparent_find с аргументами k, hash, eq. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1521–1525

```
1524 Возвращает table_.transparent_find(k, hash, eq)
```

<a id="sym-1764924"></a>

## boost::unordered::unordered_map::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1529 · function

```
unordered_map<K,T,H,P,A>::size_type boost::unordered::unordered_map::count(const key_type & k) const
```

AST · строки 1529–1532

```
1531 Возвращает table_.find_node(k) ? 1 : 0
```

<a id="sym-1764925"></a>

## boost::unordered::unordered_map::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1537 · function

```
boost::unordered::unordered_map::equal_range(const key_type & k)
```

AST · строки 1537–1545

```
1539 Объявляет — iterator first = table_.find(k);
1540 Объявляет — iterator second = first;
1541 Если (second != this->end())
1542   Операция — ++second
1544 Возвращает std::make_pair(first, second)
```

<a id="sym-1764926"></a>

## boost::unordered::unordered_map::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1550 · function

```
boost::unordered::unordered_map::equal_range(const key_type & k) const
```

AST · строки 1550–1558

```
1552 Объявляет — iterator first = table_.find(k);
1553 Объявляет — iterator second = first;
1554 Если (second != this->end())
1555   Операция — ++second
1557 Возвращает std::make_pair(const_iterator(first), const_iterator(second))
```

<a id="sym-1764927"></a>

## boost::unordered::unordered_map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1562 · function

```
unordered_map<K,T,H,P,A>::mapped_type & boost::unordered::unordered_map::operator [](const key_type & k)
```

AST · строки 1562–1565

```
1564 Возвращает table_.try_emplace_unique(k).first->second
```

<a id="sym-1764928"></a>

## boost::unordered::unordered_map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1569 · function

```
unordered_map<K,T,H,P,A>::mapped_type & boost::unordered::unordered_map::operator [](key_type && k)
```

AST · строки 1569–1572

```
1571 Возвращает table_.try_emplace_unique(std::move(k)).first->second
```

<a id="sym-1764929"></a>

## boost::unordered::unordered_map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1578 · function

```
boost::unordered::unordered_map::operator [](Key && k)
```

AST · строки 1578–1581

```
1580 Возвращает table_.try_emplace_unique(std::forward<Key>(k)).first->second
```

<a id="sym-1764930"></a>

## boost::unordered::unordered_map::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1585 · function

```
unordered_map<K,T,H,P,A>::mapped_type & boost::unordered::unordered_map::at(const key_type & k)
```

AST · строки 1585–1597

```
1587 Операция — typedef typename table::node_pointer node_pointer;
1589 Если (table_.size_)
1590   Объявляет — node_pointer p = table_.find_node(k);
1591   Если (p)
1592     Возвращает p->value().second
1595 Вызывает boost::unordered::detail::throw_out_of_range( "Unable to find key in unordered_map.")
```

<a id="sym-1764931"></a>

## boost::unordered::unordered_map::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1601 · function

```
unordered_map<K,T,H,P,A>::mapped_type const & boost::unordered::unordered_map::at(const key_type & k) const
```

AST · строки 1601–1613

```
1603 Операция — typedef typename table::node_pointer node_pointer;
1605 Если (table_.size_)
1606   Объявляет — node_pointer p = table_.find_node(k);
1607   Если (p)
1608     Возвращает p->value().second
1611 Вызывает boost::unordered::detail::throw_out_of_range( "Unable to find key in unordered_map.")
```

<a id="sym-1764932"></a>

## boost::unordered::unordered_map::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1619 · function

```
boost::unordered::unordered_map::at(Key && k)
```

AST · строки 1619–1631

```
1621 Операция — typedef typename table::node_pointer node_pointer;
1623 Если (table_.size_)
1624   Объявляет — node_pointer p = table_.find_node(std::forward<Key>(k));
1625   Если (p)
1626     Возвращает p->value().second
1629 Вызывает boost::unordered::detail::throw_out_of_range( "Unable to find key in unordered_map.")
```

<a id="sym-1764933"></a>

## boost::unordered::unordered_map::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1637 · function

```
boost::unordered::unordered_map::at(Key && k) const
```

AST · строки 1637–1649

```
1639 Операция — typedef typename table::node_pointer node_pointer;
1641 Если (table_.size_)
1642   Объявляет — node_pointer p = table_.find_node(std::forward<Key>(k));
1643   Если (p)
1644     Возвращает p->value().second
1647 Вызывает boost::unordered::detail::throw_out_of_range( "Unable to find key in unordered_map.")
```

<a id="sym-1764934"></a>

## boost::unordered::unordered_map::bucket_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1653 · function

```
unordered_map<K,T,H,P,A>::size_type boost::unordered::unordered_map::bucket_size(size_type n) const
```

Возвращает результат table_.bucket_size с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1653–1656

```
1655 Возвращает table_.bucket_size(n)
```

<a id="sym-1764935"></a>

## boost::unordered::unordered_map::load_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1661 · function

```
float boost::unordered::unordered_map::load_factor() const
```

AST · строки 1661–1670

```
1663 Если (table_.size_ == 0)
1664   Возвращает 0.0f
1667 Вызывает BOOST_ASSERT(table_.bucket_count() != 0)
1668 Возвращает static_cast<float>(table_.size_) / static_cast<float>(table_.bucket_count())
```

<a id="sym-1764936"></a>

## boost::unordered::unordered_map::max_load_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1673 · function

```
void boost::unordered::unordered_map::max_load_factor(float m)
```

Передаёт управление table_.max_load_factor с аргументами m. Сам вызов записан как отдельная инструкция.

AST · строки 1673–1676

```
1675 Вызывает table_.max_load_factor(m)
```

<a id="sym-1764937"></a>

## boost::unordered::unordered_map::rehash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1679 · function

```
void boost::unordered::unordered_map::rehash(size_type n)
```

Передаёт управление table_.rehash с аргументами n. Сам вызов записан как отдельная инструкция.

AST · строки 1679–1682

```
1681 Вызывает table_.rehash(n)
```

<a id="sym-1764938"></a>

## boost::unordered::unordered_map::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1685 · function

```
void boost::unordered::unordered_map::reserve(size_type n)
```

Передаёт управление table_.reserve с аргументами n. Сам вызов записан как отдельная инструкция.

AST · строки 1685–1688

```
1687 Вызывает table_.reserve(n)
```

<a id="sym-1764939"></a>

## boost::unordered::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1691 · function

```
bool boost::unordered::operator ==(unordered_map<K,T,H,P,A> const & m1,unordered_map<K,T,H,P,A> const & m2)
```

AST · строки 1691–1701

```
1694 Ветка препроцессора — #if BOOST_WORKAROUND(BOOST_CODEGEARC, BOOST_TESTED_AT(0x0613))
1695   Операция — struct dummy { unordered_map<K, T, H, P, A> x; }
1700 Возвращает m1.table_.equals_unique(m2.table_)
```

<a id="sym-1764940"></a>

## boost::unordered::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1704 · function

```
bool boost::unordered::operator !=(unordered_map<K,T,H,P,A> const & m1,unordered_map<K,T,H,P,A> const & m2)
```

AST · строки 1704–1714

```
1707 Ветка препроцессора — #if BOOST_WORKAROUND(BOOST_CODEGEARC, BOOST_TESTED_AT(0x0613))
1708   Операция — struct dummy { unordered_map<K, T, H, P, A> x; }
1713 Возвращает !m1.table_.equals_unique(m2.table_)
```

<a id="sym-1764941"></a>

## boost::unordered::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1717 · function

```
void boost::unordered::swap(unordered_map<K,T,H,P,A> & m1,unordered_map<K,T,H,P,A> & m2)
```

AST · строки 1717–1727

```
1720 Ветка препроцессора — #if BOOST_WORKAROUND(BOOST_CODEGEARC, BOOST_TESTED_AT(0x0613))
1721   Операция — struct dummy { unordered_map<K, T, H, P, A> x; }
1726 Вызывает m1.swap(m2)
```

<a id="sym-1764942"></a>

## boost::unordered::erase_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1730 · function

```
unordered_map<K,T,H,P,A>::size_type boost::unordered::erase_if(unordered_map<K,T,H,P,A> & c,Predicate pred)
```

Возвращает результат detail::erase_if с аргументами c, pred. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1730–1734

```
1733 Возвращает detail::erase_if(c, pred)
```

<a id="sym-1764943"></a>

## boost::unordered::unordered_multimap::unordered_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1739 · function

```
boost::unordered::unordered_multimap::unordered_multimap()
```

AST · строки 1739–1741

```
1740 Пустое тело функции.
```

<a id="sym-1764944"></a>

## boost::unordered::unordered_multimap::unordered_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1744 · function

```
boost::unordered::unordered_multimap::unordered_multimap(size_type n,const hasher & hf,const key_equal & eql,const allocator_type & a)
```

AST · строки 1744–1748

```
1746 Инициализирует — : table_(n, hf, eql, a)
1747 Пустое тело функции.
```

<a id="sym-1764945"></a>

## boost::unordered::unordered_multimap::unordered_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1752 · function

```
boost::unordered::unordered_multimap::unordered_multimap(InputIt f,InputIt l,size_type n,const hasher & hf,const key_equal & eql,const allocator_type & a)
```

AST · строки 1752–1758

```
1755 Инициализирует — : table_(boost::unordered::detail::initial_size(f, l, n), hf, eql, a)
1757 Вызывает this->insert(f, l)
```

<a id="sym-1764946"></a>

## boost::unordered::unordered_multimap::unordered_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1761 · function

```
boost::unordered::unordered_multimap::unordered_multimap(unordered_multimap const & other)
```

AST · строки 1761–1770

```
1763 Инициализирует — : table_(other.table_, unordered_multimap::value_allocator_traits:: select_on_container_copy_construction(other.get_allocator()))
1767 Если (other.table_.size_)
1768   Вызывает table_.copy_buckets(other.table_, std::false_type())
```

<a id="sym-1764947"></a>

## boost::unordered::unordered_multimap::unordered_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1773 · function

```
boost::unordered::unordered_multimap::unordered_multimap(allocator_type const & a)
```

AST · строки 1773–1778

```
1775 Инициализирует — : table_(boost::unordered::detail::default_bucket_count, hasher(), key_equal(), a)
1777 Пустое тело функции.
```

<a id="sym-1764948"></a>

## boost::unordered::unordered_multimap::unordered_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1781 · function

```
boost::unordered::unordered_multimap::unordered_multimap(unordered_multimap const & other,allocator_type const & a)
```

AST · строки 1781–1788

```
1783 Инициализирует — : table_(other.table_, a)
1785 Если (other.table_.size_)
1786   Вызывает table_.copy_buckets(other.table_, std::false_type())
```

<a id="sym-1764949"></a>

## boost::unordered::unordered_multimap::unordered_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1791 · function

```
boost::unordered::unordered_multimap::unordered_multimap(unordered_multimap && other,allocator_type const & a)
```

AST · строки 1791–1796

```
1793 Инициализирует — : table_(other.table_, a, boost::unordered::detail::move_tag())
1795 Вызывает table_.move_construct_buckets(other.table_)
```

<a id="sym-1764950"></a>

## boost::unordered::unordered_multimap::unordered_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1799 · function

```
boost::unordered::unordered_multimap::unordered_multimap(std::initializer_list<value_type> list,size_type n,const hasher & hf,const key_equal & eql,const allocator_type & a)
```

AST · строки 1799–1807

```
1802 Инициализирует — : table_( boost::unordered::detail::initial_size(list.begin(), list.end(), n), hf, eql, a)
1806 Вызывает this->insert(list.begin(), list.end())
```

<a id="sym-1764951"></a>

## boost::unordered::unordered_multimap::unordered_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1810 · function

```
boost::unordered::unordered_multimap::unordered_multimap(size_type n,const allocator_type & a)
```

AST · строки 1810–1814

```
1812 Инициализирует — : table_(n, hasher(), key_equal(), a)
1813 Пустое тело функции.
```

<a id="sym-1764952"></a>

## boost::unordered::unordered_multimap::unordered_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1817 · function

```
boost::unordered::unordered_multimap::unordered_multimap(size_type n,const hasher & hf,const allocator_type & a)
```

AST · строки 1817–1821

```
1819 Инициализирует — : table_(n, hf, key_equal(), a)
1820 Пустое тело функции.
```

<a id="sym-1764953"></a>

## boost::unordered::unordered_multimap::unordered_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1825 · function

```
boost::unordered::unordered_multimap::unordered_multimap(InputIterator f,InputIterator l,const allocator_type & a)
```

AST · строки 1825–1832

```
1827 Инициализирует — : table_(boost::unordered::detail::initial_size( f, l, detail::default_bucket_count), hasher(), key_equal(), a)
1831 Вызывает this->insert(f, l)
```

<a id="sym-1764954"></a>

## boost::unordered::unordered_multimap::unordered_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1836 · function

```
boost::unordered::unordered_multimap::unordered_multimap(InputIt f,InputIt l,size_type n,const allocator_type & a)
```

AST · строки 1836–1842

```
1838 Инициализирует — : table_(boost::unordered::detail::initial_size(f, l, n), hasher(), key_equal(), a)
1841 Вызывает this->insert(f, l)
```

<a id="sym-1764955"></a>

## boost::unordered::unordered_multimap::unordered_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1846 · function

```
boost::unordered::unordered_multimap::unordered_multimap(InputIt f,InputIt l,size_type n,const hasher & hf,const allocator_type & a)
```

AST · строки 1846–1852

```
1848 Инициализирует — : table_( boost::unordered::detail::initial_size(f, l, n), hf, key_equal(), a)
1851 Вызывает this->insert(f, l)
```

<a id="sym-1764956"></a>

## boost::unordered::unordered_multimap::unordered_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1855 · function

```
boost::unordered::unordered_multimap::unordered_multimap(std::initializer_list<value_type> list,const allocator_type & a)
```

AST · строки 1855–1862

```
1857 Инициализирует — : table_(boost::unordered::detail::initial_size( list.begin(), list.end(), detail::default_bucket_count), hasher(), key_equal(), a)
1861 Вызывает this->insert(list.begin(), list.end())
```

<a id="sym-1764957"></a>

## boost::unordered::unordered_multimap::unordered_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1865 · function

```
boost::unordered::unordered_multimap::unordered_multimap(std::initializer_list<value_type> list,size_type n,const allocator_type & a)
```

AST · строки 1865–1873

```
1868 Инициализирует — : table_( boost::unordered::detail::initial_size(list.begin(), list.end(), n), hasher(), key_equal(), a)
1872 Вызывает this->insert(list.begin(), list.end())
```

<a id="sym-1764958"></a>

## boost::unordered::unordered_multimap::unordered_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1876 · function

```
boost::unordered::unordered_multimap::unordered_multimap(std::initializer_list<value_type> list,size_type n,const hasher & hf,const allocator_type & a)
```

AST · строки 1876–1884

```
1879 Инициализирует — : table_( boost::unordered::detail::initial_size(list.begin(), list.end(), n), hf, key_equal(), a)
1883 Вызывает this->insert(list.begin(), list.end())
```

<a id="sym-1764959"></a>

## boost::unordered::unordered_multimap::~unordered_multimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1887 · function

```
boost::unordered::unordered_multimap::~unordered_multimap()
```

AST · строки 1887–1889

```
1888 Пустое тело функции.
```

<a id="sym-1764960"></a>

## boost::unordered::unordered_multimap::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1893 · function

```
unordered_multimap<K,T,H,P,A> & boost::unordered::unordered_multimap::operator =(std::initializer_list<value_type> list)
```

AST · строки 1893–1899

```
1896 Вызывает this->clear()
1897 Вызывает this->insert(list.begin(), list.end())
1898 Возвращает *this
```

<a id="sym-1764961"></a>

## boost::unordered::unordered_multimap::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1904 · function

```
std::size_t boost::unordered::unordered_multimap::max_size() const
```

AST · строки 1904–1913

```
1906 Объявляет — using namespace std;
1909 Возвращает boost::unordered::detail::double_to_size( ceil(static_cast<double>(table_.mlf_) * static_cast<double>(table_.max_bucket_count()))) - 1
```

<a id="sym-1764962"></a>

## boost::unordered::unordered_multimap::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1919 · function

```
void boost::unordered::unordered_multimap::insert(InputIt first,InputIt last)
```

Передаёт управление table_.insert_range_equiv с аргументами first, last. Сам вызов записан как отдельная инструкция.

AST · строки 1919–1922

```
1921 Вызывает table_.insert_range_equiv(first, last)
```

<a id="sym-1764963"></a>

## boost::unordered::unordered_multimap::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1925 · function

```
void boost::unordered::unordered_multimap::insert(std::initializer_list<value_type> list)
```

AST · строки 1925–1929

```
1928 Вызывает this->insert(list.begin(), list.end())
```

<a id="sym-1764964"></a>

## boost::unordered::unordered_multimap::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1933 · function

```
unordered_multimap<K,T,H,P,A>::iterator boost::unordered::unordered_multimap::erase(iterator position)
```

AST · строки 1933–1937

```
1935 Вызывает BOOST_ASSERT(position != this->end())
1936 Возвращает table_.erase_node(position)
```

<a id="sym-1764965"></a>

## boost::unordered::unordered_multimap::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1941 · function

```
unordered_multimap<K,T,H,P,A>::iterator boost::unordered::unordered_multimap::erase(const_iterator position)
```

AST · строки 1941–1945

```
1943 Вызывает BOOST_ASSERT(position != this->end())
1944 Возвращает table_.erase_node(position)
```

<a id="sym-1764966"></a>

## boost::unordered::unordered_multimap::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1949 · function

```
unordered_multimap<K,T,H,P,A>::size_type boost::unordered::unordered_multimap::erase(const key_type & k)
```

Возвращает результат table_.erase_key_equiv с аргументами k. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1949–1952

```
1951 Возвращает table_.erase_key_equiv(k)
```

<a id="sym-1764967"></a>

## boost::unordered::unordered_multimap::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1956 · function

```
unordered_multimap<K,T,H,P,A>::iterator boost::unordered::unordered_multimap::erase(const_iterator first,const_iterator last)
```

Возвращает результат table_.erase_nodes_range с аргументами first, last. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1956–1960

```
1959 Возвращает table_.erase_nodes_range(first, last)
```

<a id="sym-1764968"></a>

## boost::unordered::unordered_multimap::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1963 · function

```
void boost::unordered::unordered_multimap::swap(unordered_multimap & other)
```

Передаёт управление table_.swap с аргументами other.table_. Сам вызов записан как отдельная инструкция.

AST · строки 1963–1969

```
1968 Вызывает table_.swap(other.table_)
```

<a id="sym-1764969"></a>

## boost::unordered::unordered_multimap::hash_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1975 · function

```
unordered_multimap<K,T,H,P,A>::hasher boost::unordered::unordered_multimap::hash_function() const
```

Возвращает результат table_.hash_function без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1975–1978

```
1977 Возвращает table_.hash_function()
```

<a id="sym-1764970"></a>

## boost::unordered::unordered_multimap::key_eq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1982 · function

```
unordered_multimap<K,T,H,P,A>::key_equal boost::unordered::unordered_multimap::key_eq() const
```

Возвращает результат table_.key_eq без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1982–1985

```
1984 Возвращает table_.key_eq()
```

<a id="sym-1764971"></a>

## boost::unordered::unordered_multimap::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1989 · function

```
void boost::unordered::unordered_multimap::merge(boost::unordered_multimap<K,T,H2,P2,A> & source)
```

AST · строки 1989–1995

```
1992 Цикл с условием — while (!source.empty())
1993   Вызывает insert(source.extract(source.begin()))
```

<a id="sym-1764972"></a>

## boost::unordered::unordered_multimap::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 1999 · function

```
void boost::unordered::unordered_multimap::merge(boost::unordered_multimap<K,T,H2,P2,A> && source)
```

AST · строки 1999–2005

```
2002 Цикл с условием — while (!source.empty())
2003   Вызывает insert(source.extract(source.begin()))
```

<a id="sym-1764973"></a>

## boost::unordered::unordered_multimap::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 2009 · function

```
void boost::unordered::unordered_multimap::merge(boost::unordered_map<K,T,H2,P2,A> & source)
```

AST · строки 2009–2015

```
2012 Цикл с условием — while (!source.empty())
2013   Вызывает insert(source.extract(source.begin()))
```

<a id="sym-1764974"></a>

## boost::unordered::unordered_multimap::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 2019 · function

```
void boost::unordered::unordered_multimap::merge(boost::unordered_map<K,T,H2,P2,A> && source)
```

AST · строки 2019–2025

```
2022 Цикл с условием — while (!source.empty())
2023   Вызывает insert(source.extract(source.begin()))
```

<a id="sym-1764975"></a>

## boost::unordered::unordered_multimap::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 2031 · function

```
unordered_multimap<K,T,H,P,A>::iterator boost::unordered::unordered_multimap::find(const key_type & k)
```

AST · строки 2031–2034

```
2033 Возвращает iterator(table_.find(k))
```

<a id="sym-1764976"></a>

## boost::unordered::unordered_multimap::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 2038 · function

```
unordered_multimap<K,T,H,P,A>::const_iterator boost::unordered::unordered_multimap::find(const key_type & k) const
```

AST · строки 2038–2041

```
2040 Возвращает const_iterator(table_.find(k))
```

<a id="sym-1764977"></a>

## boost::unordered::unordered_multimap::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 2047 · function

```
unordered_multimap<K,T,H,P,A>::iterator boost::unordered::unordered_multimap::find(CompatibleKey const & k,CompatibleHash const & hash,CompatiblePredicate const & eq)
```

Возвращает результат table_.transparent_find с аргументами k, hash, eq. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2047–2051

```
2050 Возвращает table_.transparent_find(k, hash, eq)
```

<a id="sym-1764978"></a>

## boost::unordered::unordered_multimap::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 2057 · function

```
unordered_multimap<K,T,H,P,A>::const_iterator boost::unordered::unordered_multimap::find(CompatibleKey const & k,CompatibleHash const & hash,CompatiblePredicate const & eq) const
```

Возвращает результат table_.transparent_find с аргументами k, hash, eq. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2057–2061

```
2060 Возвращает table_.transparent_find(k, hash, eq)
```

<a id="sym-1764979"></a>

## boost::unordered::unordered_multimap::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 2065 · function

```
unordered_multimap<K,T,H,P,A>::size_type boost::unordered::unordered_multimap::count(const key_type & k) const
```

Возвращает результат table_.group_count с аргументами k. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2065–2068

```
2067 Возвращает table_.group_count(k)
```

<a id="sym-1764980"></a>

## boost::unordered::unordered_multimap::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 2073 · function

```
boost::unordered::unordered_multimap::equal_range(const key_type & k)
```

AST · строки 2073–2077

```
2075 Объявляет — iterator n = table_.find(k);
2076 Возвращает std::make_pair(n, (n == end() ? n : table_.next_group(k, n)))
```

<a id="sym-1764981"></a>

## boost::unordered::unordered_multimap::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 2082 · function

```
boost::unordered::unordered_multimap::equal_range(const key_type & k) const
```

AST · строки 2082–2087

```
2084 Объявляет — iterator n = table_.find(k);
2085 Возвращает std::make_pair(const_iterator(n), const_iterator(n == end() ? n : table_.next_group(k, n)))
```

<a id="sym-1764982"></a>

## boost::unordered::unordered_multimap::bucket_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 2091 · function

```
unordered_multimap<K,T,H,P,A>::size_type boost::unordered::unordered_multimap::bucket_size(size_type n) const
```

Возвращает результат table_.bucket_size с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2091–2094

```
2093 Возвращает table_.bucket_size(n)
```

<a id="sym-1764983"></a>

## boost::unordered::unordered_multimap::load_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 2099 · function

```
float boost::unordered::unordered_multimap::load_factor() const
```

AST · строки 2099–2108

```
2101 Если (table_.size_ == 0)
2102   Возвращает 0.0f
2105 Вызывает BOOST_ASSERT(table_.bucket_count() != 0)
2106 Возвращает static_cast<float>(table_.size_) / static_cast<float>(table_.bucket_count())
```

<a id="sym-1764984"></a>

## boost::unordered::unordered_multimap::max_load_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 2111 · function

```
void boost::unordered::unordered_multimap::max_load_factor(float m)
```

Передаёт управление table_.max_load_factor с аргументами m. Сам вызов записан как отдельная инструкция.

AST · строки 2111–2114

```
2113 Вызывает table_.max_load_factor(m)
```

<a id="sym-1764985"></a>

## boost::unordered::unordered_multimap::rehash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 2117 · function

```
void boost::unordered::unordered_multimap::rehash(size_type n)
```

Передаёт управление table_.rehash с аргументами n. Сам вызов записан как отдельная инструкция.

AST · строки 2117–2120

```
2119 Вызывает table_.rehash(n)
```

<a id="sym-1764986"></a>

## boost::unordered::unordered_multimap::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 2123 · function

```
void boost::unordered::unordered_multimap::reserve(size_type n)
```

Передаёт управление table_.reserve с аргументами n. Сам вызов записан как отдельная инструкция.

AST · строки 2123–2126

```
2125 Вызывает table_.reserve(n)
```

<a id="sym-1764987"></a>

## boost::unordered::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 2129 · function

```
bool boost::unordered::operator ==(unordered_multimap<K,T,H,P,A> const & m1,unordered_multimap<K,T,H,P,A> const & m2)
```

AST · строки 2129–2139

```
2132 Ветка препроцессора — #if BOOST_WORKAROUND(BOOST_CODEGEARC, BOOST_TESTED_AT(0x0613))
2133   Операция — struct dummy { unordered_multimap<K, T, H, P, A> x; }
2138 Возвращает m1.table_.equals_equiv(m2.table_)
```

<a id="sym-1764988"></a>

## boost::unordered::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 2142 · function

```
bool boost::unordered::operator !=(unordered_multimap<K,T,H,P,A> const & m1,unordered_multimap<K,T,H,P,A> const & m2)
```

AST · строки 2142–2152

```
2145 Ветка препроцессора — #if BOOST_WORKAROUND(BOOST_CODEGEARC, BOOST_TESTED_AT(0x0613))
2146   Операция — struct dummy { unordered_multimap<K, T, H, P, A> x; }
2151 Возвращает !m1.table_.equals_equiv(m2.table_)
```

<a id="sym-1764989"></a>

## boost::unordered::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 2155 · function

```
void boost::unordered::swap(unordered_multimap<K,T,H,P,A> & m1,unordered_multimap<K,T,H,P,A> & m2)
```

AST · строки 2155–2165

```
2158 Ветка препроцессора — #if BOOST_WORKAROUND(BOOST_CODEGEARC, BOOST_TESTED_AT(0x0613))
2159   Операция — struct dummy { unordered_multimap<K, T, H, P, A> x; }
2164 Вызывает m1.swap(m2)
```

<a id="sym-1764990"></a>

## boost::unordered::erase_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 2168 · function

```
unordered_multimap<K,T,H,P,A>::size_type boost::unordered::erase_if(unordered_multimap<K,T,H,P,A> & c,Predicate pred)
```

Возвращает результат detail::erase_if с аргументами c, pred. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2168–2172

```
2171 Возвращает detail::erase_if(c, pred)
```

<a id="sym-1764991"></a>

## boost::unordered::node_handle_map::node_handle_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 2200 · function

```
boost::unordered::node_handle_map::node_handle_map(node_pointer ptr,allocator_type const & a)
```

AST · строки 2200–2203

```
2201 Инициализирует — : ptr_(ptr), alloc_(a)
2202 Пустое тело функции.
```

<a id="sym-1764992"></a>

## boost::unordered::node_handle_map::node_handle_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 2206 · function

```
boost::unordered::node_handle_map::node_handle_map()
```

AST · строки 2206–2206

```
2206 Инициализирует — : ptr_(), alloc_()
2206 Пустое тело функции.
```

<a id="sym-1764993"></a>

## boost::unordered::node_handle_map::node_handle_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 2207 · prototype

```
boost::unordered::node_handle_map::node_handle_map(node_handle_map const &)
```

Явное объявление · строки 2207–2207

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1764994"></a>

## boost::unordered::node_handle_map::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 2208 · prototype

```
node_handle_map & boost::unordered::node_handle_map::operator =(node_handle_map const &)
```

Явное объявление · строки 2208–2208

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1764995"></a>

## boost::unordered::node_handle_map::~node_handle_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 2210 · function

```
boost::unordered::node_handle_map::~node_handle_map()
```

AST · строки 2210–2217

```
2212 Если (ptr_)
2213   Объявляет — node_allocator node_alloc(*alloc_);
2214   Объявляет — boost::unordered::detail::node_tmp<node_allocator> tmp( ptr_, node_alloc);
```

<a id="sym-1764996"></a>

## boost::unordered::node_handle_map::node_handle_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 2219 · function

```
boost::unordered::node_handle_map::node_handle_map(node_handle_map && n)
```

AST · строки 2219–2224

```
2220 Инициализирует — : ptr_(n.ptr_), alloc_(std::move(n.alloc_))
2223 Записывает в n.ptr_ значение node_pointer()
```

<a id="sym-1764997"></a>

## boost::unordered::node_handle_map::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 2226 · function

```
node_handle_map & boost::unordered::node_handle_map::operator =(node_handle_map && n)
```

Границы Ctags · строки 2226–2249

```
2228 Вызывает BOOST_ASSERT(!alloc_.has_value() || boost::allocator_propagate_on_container_move_assignment< value_allocator>::type::value || (n.alloc_.has_value() && alloc_ == n.alloc_))
2233 Если (ptr_)
2234   Объявляет — node_allocator node_alloc(*alloc_);
2235   Объявляет — boost::unordered::detail::node_tmp<node_allocator> tmp( ptr_, node_alloc);
2237   Записывает в ptr_ значение node_pointer()
2240 Если (!alloc_.has_value() || boost::allocator_propagate_on_container_move_assignment< value_allocator>::type::value)
2243   Записывает в alloc_ значение std::move(n.alloc_)
2245 Записывает в ptr_ значение n.ptr_
2246 Записывает в n.ptr_ значение node_pointer()
2248 Возвращает *this
```

<a id="sym-1764998"></a>

## boost::unordered::node_handle_map::key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 2251 · function

```
key_type & boost::unordered::node_handle_map::key() const
```

Границы Ctags · строки 2251–2254

```
2253 Возвращает const_cast<key_type&>(ptr_->value().first)
```

<a id="sym-1764999"></a>

## boost::unordered::node_handle_map::mapped

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 2256 · function

```
mapped_type & boost::unordered::node_handle_map::mapped() const
```

Границы Ctags · строки 2256–2256

```
2256 Возвращает ptr_->value().second
```

<a id="sym-1765000"></a>

## boost::unordered::node_handle_map::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/unordered/unordered_map.hpp, строка 2258 · function

```
allocator_type boost::unordered::node_handle_map::get_allocator() const
```

AST · строки 2258–2258

```
2258 Возвращает *alloc_
```

