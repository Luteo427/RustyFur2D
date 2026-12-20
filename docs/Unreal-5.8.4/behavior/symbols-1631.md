# Записи 1630001–1631000

[По модулям](README.md) · [Предыдущий том](symbols-1630.md) · [Следующий том](symbols-1632.md)

<a id="sym-1630001"></a>

## boost::container::dtl::insert_emplace_proxy_arg1::insert_emplace_proxy_arg1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/advanced_insert_int.hpp, строка 476 · function

```
boost::container::dtl::insert_emplace_proxy_arg1::insert_emplace_proxy_arg1(const typename boost::container::allocator_traits<Allocator>::value_type & v)
```

AST · строки 476–478

```
477 Инициализирует — : insert_copy_proxy<Allocator>(v)
478 Пустое тело функции.
```

<a id="sym-1630002"></a>

## boost::container::binder1st::binder1st

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/algorithm.hpp, строка 39 · function

```
boost::container::binder1st::binder1st(const Func & func,const typename Func::first_argument_type & arg)
```

AST · строки 39–41

```
40 Инициализирует — : op(func), value(arg)
41 Пустое тело функции.
```

<a id="sym-1630003"></a>

## boost::container::binder1st::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/algorithm.hpp, строка 43 · function

```
result_type boost::container::binder1st::operator ()(const argument_type & arg) const
```

Возвращает результат op с аргументами value, arg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–44

```
44 Возвращает op(value, arg)
```

<a id="sym-1630004"></a>

## boost::container::binder1st::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/algorithm.hpp, строка 46 · function

```
result_type boost::container::binder1st::operator ()(argument_type & arg) const
```

Возвращает результат op с аргументами value, arg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–47

```
47 Возвращает op(value, arg)
```

<a id="sym-1630005"></a>

## boost::container::bind1st

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/algorithm.hpp, строка 55 · function

```
binder1st<Func> boost::container::bind1st(const Func & func,const T & arg)
```

AST · строки 55–56

```
56 Возвращает boost::container::binder1st<Func>(func, arg)
```

<a id="sym-1630006"></a>

## boost::container::binder2nd::binder2nd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/algorithm.hpp, строка 65 · function

```
boost::container::binder2nd::binder2nd(const Func & func,const typename Func::second_argument_type & arg)
```

AST · строки 65–67

```
66 Инициализирует — : op(func), value(arg)
67 Пустое тело функции.
```

<a id="sym-1630007"></a>

## boost::container::binder2nd::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/algorithm.hpp, строка 69 · function

```
result_type boost::container::binder2nd::operator ()(const argument_type & arg) const
```

Возвращает результат op с аргументами arg, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–70

```
70 Возвращает op(arg, value)
```

<a id="sym-1630008"></a>

## boost::container::binder2nd::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/algorithm.hpp, строка 72 · function

```
result_type boost::container::binder2nd::operator ()(argument_type & arg) const
```

Возвращает результат op с аргументами arg, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–73

```
73 Возвращает op(arg, value)
```

<a id="sym-1630009"></a>

## boost::container::bind2nd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/algorithm.hpp, строка 81 · function

```
binder2nd<Func> boost::container::bind2nd(const Func & func,const T & arg)
```

AST · строки 81–84

```
83 Возвращает (boost::container::binder2nd<Func>(func, arg))
```

<a id="sym-1630010"></a>

## boost::container::unary_negate::unary_negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/algorithm.hpp, строка 93 · function

```
boost::container::unary_negate::unary_negate(const Func & func)
```

AST · строки 93–95

```
94 Инициализирует — : m_func(func)
95 Пустое тело функции.
```

<a id="sym-1630011"></a>

## boost::container::unary_negate::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/algorithm.hpp, строка 97 · function

```
bool boost::container::unary_negate::operator ()(const typename Func::argument_type & arg) const
```

AST · строки 97–98

```
98 Возвращает !m_func(arg)
```

<a id="sym-1630012"></a>

## boost::container::not1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/algorithm.hpp, строка 105 · function

```
unary_negate<Func> boost::container::not1(const Func & func)
```

AST · строки 105–108

```
107 Возвращает boost::container::unary_negate<Func>(func)
```

<a id="sym-1630013"></a>

## boost::container::find_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/algorithm.hpp, строка 111 · function

```
InputIt boost::container::find_if(InputIt first,InputIt last,UnaryPredicate p)
```

AST · строки 111–119

```
113 Цикл — for (; first != last; ++first)
114   Если (p(*first))
115     Возвращает first
118 Возвращает last
```

<a id="sym-1630014"></a>

## boost::container::find_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/algorithm.hpp, строка 122 · function

```
ForwardIt1 boost::container::find_end(ForwardIt1 first1,ForwardIt1 last1,ForwardIt2 first2,ForwardIt2 last2,BinaryPredicate p)
```

AST · строки 122–147

```
126 Если (first2==last2)
127   Возвращает last1
129 Объявляет — ForwardIt1 ret = last1;
131 Цикл с условием — while (first1!=last1)
133   Объявляет — ForwardIt1 it1 = first1;
134   Объявляет — ForwardIt2 it2 = first2;
135   Цикл с условием — while ( p(*it1, *it2) )
136     Операция — ++it1
136     Операция — ++it2
137     Если (it2==last2)
138       Записывает в ret значение first1
139       Выходит из ближайшего цикла или switch — break;
141     Если (it1==last1)
142       Возвращает ret
144   Операция — ++first1
146 Возвращает ret
```

<a id="sym-1630015"></a>

## boost::container::find_first_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/algorithm.hpp, строка 150 · function

```
InputIt boost::container::find_first_of(InputIt first1,InputIt last1,ForwardIt first2,ForwardIt last2,BinaryPredicate p)
```

AST · строки 150–160

```
152 Цикл — for (; first1 != last1; ++first1)
153   Цикл — for (ForwardIt it = first2; it != last2; ++it)
154     Если (p(*first1, *it))
155       Возвращает first1
159 Возвращает last1
```

<a id="sym-1630016"></a>

## boost::container::search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/algorithm.hpp, строка 163 · function

```
ForwardIt1 boost::container::search(ForwardIt1 first1,ForwardIt1 last1,ForwardIt2 first2,ForwardIt2 last2,BinaryPredicate p)
```

AST · строки 163–180

```
166 Цикл — for (; ; ++first1)
167   Объявляет — ForwardIt1 it = first1;
168   Цикл — for (ForwardIt2 it2 = first2; ; ++it, ++it2)
169     Если (it2 == last2)
170       Возвращает first1
172     Если (it == last1)
173       Возвращает last1
175     Если (!p(*it, *it2))
176       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1630017"></a>

## boost::container::dtl::swap_alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/alloc_helpers.hpp, строка 30 · function

```
void boost::container::dtl::swap_alloc(AllocatorType &,AllocatorType &,dtl::false_type)
```

AST · строки 30–32

```
32 Пустое тело функции.
```

<a id="sym-1630018"></a>

## boost::container::dtl::swap_alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/alloc_helpers.hpp, строка 35 · function

```
void boost::container::dtl::swap_alloc(AllocatorType & l,AllocatorType & r,dtl::true_type)
```

Передаёт управление boost::adl_move_swap с аргументами l, r. Сам вызов записан как отдельная инструкция.

AST · строки 35–36

```
36 Вызывает boost::adl_move_swap(l, r)
```

<a id="sym-1630019"></a>

## boost::container::dtl::assign_alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/alloc_helpers.hpp, строка 39 · function

```
void boost::container::dtl::assign_alloc(AllocatorType &,const AllocatorType &,dtl::false_type)
```

AST · строки 39–41

```
41 Пустое тело функции.
```

<a id="sym-1630020"></a>

## boost::container::dtl::assign_alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/alloc_helpers.hpp, строка 44 · function

```
void boost::container::dtl::assign_alloc(AllocatorType & l,const AllocatorType & r,dtl::true_type)
```

Выполняет присваивание l из r. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 44–45

```
45 Записывает в l значение r
```

<a id="sym-1630021"></a>

## boost::container::dtl::move_alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/alloc_helpers.hpp, строка 48 · function

```
void boost::container::dtl::move_alloc(AllocatorType &,AllocatorType &,dtl::false_type)
```

AST · строки 48–50

```
50 Пустое тело функции.
```

<a id="sym-1630022"></a>

## boost::container::dtl::move_alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/alloc_helpers.hpp, строка 53 · function

```
void boost::container::dtl::move_alloc(AllocatorType & l,AllocatorType & r,dtl::true_type)
```

AST · строки 53–54

```
54 Записывает в l значение ::boost::move(r)
```

<a id="sym-1630023"></a>

## boost_cont_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/alloc_lib.h, строка 241 · prototype

```
size_t boost_cont_size(const void * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1630024"></a>

## boost_cont_malloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/alloc_lib.h, строка 243 · prototype

```
void * boost_cont_malloc(size_t bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1630025"></a>

## boost_cont_free

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/alloc_lib.h, строка 245 · prototype

```
void boost_cont_free(void * mem)
```

Реализация для этой записи пока не установлена.

<a id="sym-1630026"></a>

## boost_cont_memalign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/alloc_lib.h, строка 247 · prototype

```
void * boost_cont_memalign(size_t bytes,size_t alignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-1630027"></a>

## boost_cont_multialloc_nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/alloc_lib.h, строка 249 · prototype

```
int boost_cont_multialloc_nodes(size_t n_elements,size_t elem_size,size_t contiguous_elements,boost_cont_memchain * pchain)
```

Реализация для этой записи пока не установлена.

<a id="sym-1630028"></a>

## boost_cont_multialloc_arrays

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/alloc_lib.h, строка 252 · prototype

```
int boost_cont_multialloc_arrays(size_t n_elements,const size_t * sizes,size_t sizeof_element,size_t contiguous_elements,boost_cont_memchain * pchain)
```

Реализация для этой записи пока не установлена.

<a id="sym-1630029"></a>

## boost_cont_multidealloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/alloc_lib.h, строка 255 · prototype

```
void boost_cont_multidealloc(boost_cont_memchain * pchain)
```

Реализация для этой записи пока не установлена.

<a id="sym-1630030"></a>

## boost_cont_footprint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/alloc_lib.h, строка 257 · prototype

```
size_t boost_cont_footprint()
```

Реализация для этой записи пока не установлена.

<a id="sym-1630031"></a>

## boost_cont_allocated_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/alloc_lib.h, строка 259 · prototype

```
size_t boost_cont_allocated_memory()
```

Реализация для этой записи пока не установлена.

<a id="sym-1630032"></a>

## boost_cont_chunksize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/alloc_lib.h, строка 261 · prototype

```
size_t boost_cont_chunksize(const void * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1630033"></a>

## boost_cont_all_deallocated

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/alloc_lib.h, строка 263 · prototype

```
int boost_cont_all_deallocated()
```

Реализация для этой записи пока не установлена.

<a id="sym-1630034"></a>

## boost_cont_malloc_stats

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/alloc_lib.h, строка 265 · prototype

```
boost_cont_malloc_stats_t boost_cont_malloc_stats()
```

Реализация для этой записи пока не установлена.

<a id="sym-1630035"></a>

## boost_cont_in_use_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/alloc_lib.h, строка 267 · prototype

```
size_t boost_cont_in_use_memory()
```

Реализация для этой записи пока не установлена.

<a id="sym-1630036"></a>

## boost_cont_trim

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/alloc_lib.h, строка 269 · prototype

```
int boost_cont_trim(size_t pad)
```

Реализация для этой записи пока не установлена.

<a id="sym-1630037"></a>

## boost_cont_mallopt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/alloc_lib.h, строка 271 · prototype

```
int boost_cont_mallopt(int parameter_number,int parameter_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1630038"></a>

## boost_cont_grow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/alloc_lib.h, строка 273 · prototype

```
int boost_cont_grow(void * oldmem,size_t minbytes,size_t maxbytes,size_t * received)
```

Реализация для этой записи пока не установлена.

<a id="sym-1630039"></a>

## boost_cont_shrink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/alloc_lib.h, строка 276 · prototype

```
int boost_cont_shrink(void * oldmem,size_t minbytes,size_t maxbytes,size_t * received,int do_commit)
```

Реализация для этой записи пока не установлена.

<a id="sym-1630040"></a>

## boost_cont_alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/alloc_lib.h, строка 279 · prototype

```
void * boost_cont_alloc(size_t minbytes,size_t preferred_bytes,size_t * received_bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1630041"></a>

## boost_cont_malloc_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/alloc_lib.h, строка 282 · prototype

```
int boost_cont_malloc_check()
```

Реализация для этой записи пока не установлена.

<a id="sym-1630042"></a>

## boost_cont_allocation_command

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/alloc_lib.h, строка 284 · prototype

```
boost_cont_command_ret_t boost_cont_allocation_command(allocation_type command,size_t sizeof_object,size_t limit_objects,size_t preferred_objects,size_t * received_objects,void * reuse_ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1630043"></a>

## boost_cont_sync_create

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/alloc_lib.h, строка 293 · prototype

```
void * boost_cont_sync_create()
```

Реализация для этой записи пока не установлена.

<a id="sym-1630044"></a>

## boost_cont_sync_destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/alloc_lib.h, строка 295 · prototype

```
void boost_cont_sync_destroy(void * sync)
```

Реализация для этой записи пока не установлена.

<a id="sym-1630045"></a>

## boost_cont_sync_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/alloc_lib.h, строка 297 · prototype

```
int boost_cont_sync_lock(void * sync)
```

Реализация для этой записи пока не установлена.

<a id="sym-1630046"></a>

## boost_cont_sync_unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/alloc_lib.h, строка 299 · prototype

```
void boost_cont_sync_unlock(void * sync)
```

Реализация для этой записи пока не установлена.

<a id="sym-1630047"></a>

## boost_cont_global_sync_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/alloc_lib.h, строка 301 · prototype

```
int boost_cont_global_sync_lock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1630048"></a>

## boost_cont_global_sync_unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/alloc_lib.h, строка 303 · prototype

```
void boost_cont_global_sync_unlock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1630049"></a>

## boost::container::dtl::allocator_version_traits::allocate_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/allocator_version_traits.hpp, строка 49 · function

```
pointer boost::container::dtl::allocator_version_traits::allocate_one(Allocator & a)
```

Возвращает результат a.allocate_one без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–50

```
50 Возвращает a.allocate_one()
```

<a id="sym-1630050"></a>

## boost::container::dtl::allocator_version_traits::deallocate_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/allocator_version_traits.hpp, строка 52 · function

```
void boost::container::dtl::allocator_version_traits::deallocate_one(Allocator & a,const pointer & p)
```

Передаёт управление a.deallocate_one с аргументами p. Сам вызов записан как отдельная инструкция.

AST · строки 52–53

```
53 Вызывает a.deallocate_one(p)
```

<a id="sym-1630051"></a>

## boost::container::dtl::allocator_version_traits::allocate_individual

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/allocator_version_traits.hpp, строка 55 · function

```
void boost::container::dtl::allocator_version_traits::allocate_individual(Allocator & a,size_type n,multiallocation_chain & m)
```

Возвращает результат a.allocate_individual с аргументами n, m. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–56

```
56 Возвращает a.allocate_individual(n, m)
```

<a id="sym-1630052"></a>

## boost::container::dtl::allocator_version_traits::deallocate_individual

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/allocator_version_traits.hpp, строка 58 · function

```
void boost::container::dtl::allocator_version_traits::deallocate_individual(Allocator & a,multiallocation_chain & holder)
```

Передаёт управление a.deallocate_individual с аргументами holder. Сам вызов записан как отдельная инструкция.

AST · строки 58–59

```
59 Вызывает a.deallocate_individual(holder)
```

<a id="sym-1630053"></a>

## boost::container::dtl::allocator_version_traits::allocation_command

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/allocator_version_traits.hpp, строка 61 · function

```
pointer boost::container::dtl::allocator_version_traits::allocation_command(Allocator & a,allocation_type command,size_type limit_size,size_type & prefer_in_recvd_out_size,pointer & reuse)
```

Возвращает результат a.allocation_command с аргументами command, limit_size, prefer_in_recvd_out_size, reuse. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–63

```
63 Возвращает a.allocation_command(command, limit_size, prefer_in_recvd_out_size, reuse)
```

<a id="sym-1630054"></a>

## boost::container::dtl::allocator_version_traits::allocate_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/allocator_version_traits.hpp, строка 85 · function

```
pointer boost::container::dtl::allocator_version_traits::allocate_one(Allocator & a)
```

Возвращает результат a.allocate с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–86

```
86 Возвращает a.allocate(1)
```

<a id="sym-1630055"></a>

## boost::container::dtl::allocator_version_traits::deallocate_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/allocator_version_traits.hpp, строка 88 · function

```
void boost::container::dtl::allocator_version_traits::deallocate_one(Allocator & a,const pointer & p)
```

Передаёт управление a.deallocate с аргументами p, 1. Сам вызов записан как отдельная инструкция.

AST · строки 88–89

```
89 Вызывает a.deallocate(p, 1)
```

<a id="sym-1630056"></a>

## boost::container::dtl::allocator_version_traits::deallocate_individual

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/allocator_version_traits.hpp, строка 91 · function

```
void boost::container::dtl::allocator_version_traits::deallocate_individual(Allocator & a,multiallocation_chain & holder)
```

AST · строки 91–101

```
93 Объявляет — size_type n = holder.size();
94 Объявляет — typename multiallocation_chain::iterator it = holder.begin();
95 Цикл с условием — while(n)
96   Операция — --n
97   Объявляет — pointer p = boost::intrusive::pointer_traits<pointer>::pointer_to(*it);
98   Операция — ++it
99   Вызывает a.deallocate(p, 1)
```

<a id="sym-1630057"></a>

## boost::container::dtl::allocator_version_traits::allocate_individual_rollback::allocate_individual_rollback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/allocator_version_traits.hpp, строка 105 · function

```
boost::container::dtl::allocator_version_traits::allocate_individual_rollback::allocate_individual_rollback(Allocator & a,multiallocation_chain & chain)
```

AST · строки 105–107

```
106 Инициализирует — : mr_a(a), mp_chain(&chain)
107 Пустое тело функции.
```

<a id="sym-1630058"></a>

## boost::container::dtl::allocator_version_traits::allocate_individual_rollback::~allocate_individual_rollback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/allocator_version_traits.hpp, строка 109 · function

```
boost::container::dtl::allocator_version_traits::allocate_individual_rollback::~allocate_individual_rollback()
```

AST · строки 109–113

```
111 Если (mp_chain)
112   Вызывает allocator_version_traits::deallocate_individual(mr_a, *mp_chain)
```

<a id="sym-1630059"></a>

## boost::container::dtl::allocator_version_traits::allocate_individual_rollback::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/allocator_version_traits.hpp, строка 115 · function

```
void boost::container::dtl::allocator_version_traits::allocate_individual_rollback::release()
```

Выполняет присваивание mp_chain из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 115–118

```
117 Записывает в mp_chain значение 0
```

<a id="sym-1630060"></a>

## boost::container::dtl::allocator_version_traits::allocate_individual

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/allocator_version_traits.hpp, строка 124 · function

```
void boost::container::dtl::allocator_version_traits::allocate_individual(Allocator & a,size_type n,multiallocation_chain & m)
```

AST · строки 124–131

```
126 Объявляет — allocate_individual_rollback rollback(a, m);
127 Цикл с условием — while(n--)
128   Вызывает m.push_front(a.allocate(1))
130 Вызывает rollback.release()
```

<a id="sym-1630061"></a>

## boost::container::dtl::allocator_version_traits::allocation_command

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/allocator_version_traits.hpp, строка 133 · function

```
pointer boost::container::dtl::allocator_version_traits::allocation_command(Allocator & a,allocation_type command,size_type,size_type & prefer_in_recvd_out_size,pointer & reuse)
```

AST с фрагментами · строки 133–153

```
136 Объявляет — pointer ret = pointer();
137 Если (BOOST_UNLIKELY(!(command & allocate_new) && !(command & nothrow_allocation)))
138   Вызывает throw_logic_error("version 1 allocator without allocate_new flag")
140 Иначе
141   Операция — BOOST_CONTAINER_TRY{ ret = a.allocate(prefer_in_recvd_out_size)
144 Вложенное определение — BOOST_CONTAINER_CATCH(...){
149 Объявляет — BOOST_CONTAINER_CATCH_END reuse = pointer();
```

<a id="sym-1630062"></a>

## boost::container::pmr::list_node_traits::get_next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/block_list.hpp, строка 50 · function

```
node_ptr boost::container::pmr::list_node_traits::get_next(const_node_ptr n)
```

AST · строки 50–51

```
51 Возвращает n->next
```

<a id="sym-1630063"></a>

## boost::container::pmr::list_node_traits::get_previous

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/block_list.hpp, строка 53 · function

```
node_ptr boost::container::pmr::list_node_traits::get_previous(const_node_ptr n)
```

AST · строки 53–54

```
54 Возвращает n->previous
```

<a id="sym-1630064"></a>

## boost::container::pmr::list_node_traits::set_next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/block_list.hpp, строка 56 · function

```
void boost::container::pmr::list_node_traits::set_next(const node_ptr & n,const node_ptr & next)
```

Выполняет присваивание n->next из next. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 56–57

```
57 Записывает в n->next значение next
```

<a id="sym-1630065"></a>

## boost::container::pmr::list_node_traits::set_previous

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/block_list.hpp, строка 59 · function

```
void boost::container::pmr::list_node_traits::set_previous(const node_ptr & n,const node_ptr & previous)
```

Выполняет присваивание n->previous из previous. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 59–60

```
60 Записывает в n->previous значение previous
```

<a id="sym-1630066"></a>

## boost::container::pmr::block_list_base::block_list_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/block_list.hpp, строка 83 · function

```
boost::container::pmr::block_list_base::block_list_base()
```

Передаёт управление list_algo::init_header с аргументами &m_list. Сам вызов записан как отдельная инструкция.

AST · строки 83–84

```
84 Вызывает list_algo::init_header(&m_list)
```

<a id="sym-1630067"></a>

## boost::container::pmr::block_list_base::block_list_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/block_list.hpp, строка 87 · prototype

```
boost::container::pmr::block_list_base::block_list_base(const block_list_base &)
```

Явное объявление · строки 87–87

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1630068"></a>

## boost::container::pmr::block_list_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/block_list.hpp, строка 88 · prototype

```
block_list_base boost::container::pmr::block_list_base::operator =(const block_list_base &)
```

Явное объявление · строки 88–88

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1630069"></a>

## boost::container::pmr::block_list_base::block_list_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/block_list.hpp, строка 91 · prototype

```
boost::container::pmr::block_list_base::block_list_base(const block_list_base &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1630070"></a>

## boost::container::pmr::block_list_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/block_list.hpp, строка 92 · prototype

```
block_list_base boost::container::pmr::block_list_base::operator =(const block_list_base &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1630071"></a>

## boost::container::pmr::block_list_base::~block_list_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/block_list.hpp, строка 96 · function

```
boost::container::pmr::block_list_base::~block_list_base()
```

AST · строки 96–97

```
97 Пустое тело функции.
```

<a id="sym-1630072"></a>

## boost::container::pmr::block_list_base::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/block_list.hpp, строка 99 · function

```
void * boost::container::pmr::block_list_base::allocate(std::size_t size,memory_resource & mr)
```

AST · строки 99–108

```
101 Если ((size_t(-1) - header_size) < size)
102   Вызывает throw_bad_alloc()
103 Объявляет — void *p = mr.allocate(size+header_size);
104 Объявляет — block_list_header &mb = *::new((void*)p, boost_container_new_t()) DerivedFromBlockListHeader;
105 Записывает в mb.size значение size+header_size
106 Вызывает list_algo::link_after(&m_list, &mb)
107 Возвращает (char *)p + header_size
```

<a id="sym-1630073"></a>

## boost::container::pmr::block_list_base::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/block_list.hpp, строка 110 · function

```
void boost::container::pmr::block_list_base::deallocate(void * p,memory_resource & mr)
```

AST · строки 110–118

```
112 Объявляет — DerivedFromBlockListHeader *pheader = static_cast<DerivedFromBlockListHeader*> (static_cast<void*>((char*)p - header_size));
114 Вызывает list_algo::unlink(pheader)
115 Объявляет — const std::size_t size = pheader->size;
116 Вызывает static_cast<DerivedFromBlockListHeader*>(pheader)->~DerivedFromBlockListHeader()
117 Вызывает mr.deallocate(pheader, size, memory_resource::max_align)
```

<a id="sym-1630074"></a>

## boost::container::pmr::block_list_base::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/block_list.hpp, строка 120 · function

```
void boost::container::pmr::block_list_base::release(memory_resource & mr)
```

AST · строки 120–131

```
122 Объявляет — list_node *n = list_algo::node_traits::get_next(&m_list);
123 Цикл с условием — while(n != &m_list)
124   Объявляет — DerivedFromBlockListHeader &d = static_cast<DerivedFromBlockListHeader&>(*n);
125   Записывает в n значение list_algo::node_traits::get_next(n)
126   Объявляет — std::size_t size = d.size;
127   Вызывает d.~DerivedFromBlockListHeader()
128   Вызывает mr.deallocate(reinterpret_cast<char*>(&d), size, memory_resource::max_align)
130 Вызывает list_algo::init_header(&m_list)
```

<a id="sym-1630075"></a>

## boost::container::pmr::slist_node_traits::get_next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/block_slist.hpp, строка 51 · function

```
node_ptr boost::container::pmr::slist_node_traits::get_next(const_node_ptr n)
```

AST · строки 51–52

```
52 Возвращает n->next
```

<a id="sym-1630076"></a>

## boost::container::pmr::slist_node_traits::set_next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/block_slist.hpp, строка 54 · function

```
void boost::container::pmr::slist_node_traits::set_next(const node_ptr & n,const node_ptr & next)
```

Выполняет присваивание n->next из next. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 54–55

```
55 Записывает в n->next значение next
```

<a id="sym-1630077"></a>

## boost::container::pmr::block_slist_base::block_slist_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/block_slist.hpp, строка 77 · function

```
boost::container::pmr::block_slist_base::block_slist_base()
```

Передаёт управление slist_algo::init_header с аргументами &m_slist. Сам вызов записан как отдельная инструкция.

AST · строки 77–78

```
78 Вызывает slist_algo::init_header(&m_slist)
```

<a id="sym-1630078"></a>

## boost::container::pmr::block_slist_base::block_slist_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/block_slist.hpp, строка 81 · prototype

```
boost::container::pmr::block_slist_base::block_slist_base(const block_slist_base &)
```

Явное объявление · строки 81–81

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1630079"></a>

## boost::container::pmr::block_slist_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/block_slist.hpp, строка 82 · prototype

```
block_slist_base boost::container::pmr::block_slist_base::operator =(const block_slist_base &)
```

Явное объявление · строки 82–82

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1630080"></a>

## boost::container::pmr::block_slist_base::block_slist_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/block_slist.hpp, строка 85 · prototype

```
boost::container::pmr::block_slist_base::block_slist_base(const block_slist_base &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1630081"></a>

## boost::container::pmr::block_slist_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/block_slist.hpp, строка 86 · prototype

```
block_slist_base boost::container::pmr::block_slist_base::operator =(const block_slist_base &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1630082"></a>

## boost::container::pmr::block_slist_base::~block_slist_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/block_slist.hpp, строка 90 · function

```
boost::container::pmr::block_slist_base::~block_slist_base()
```

AST · строки 90–91

```
91 Пустое тело функции.
```

<a id="sym-1630083"></a>

## boost::container::pmr::block_slist_base::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/block_slist.hpp, строка 93 · function

```
void * boost::container::pmr::block_slist_base::allocate(std::size_t size,memory_resource & mr)
```

AST · строки 93–102

```
95 Если ((size_t(-1) - header_size) < size)
96   Вызывает throw_bad_alloc()
97 Объявляет — void *p = mr.allocate(size+header_size);
98 Объявляет — block_slist_header &mb = *::new((void*)p, boost_container_new_t()) DerivedFromBlockSlistHeader;
99 Записывает в mb.size значение size+header_size
100 Вызывает slist_algo::link_after(&m_slist, &mb)
101 Возвращает (char *)p + header_size
```

<a id="sym-1630084"></a>

## boost::container::pmr::block_slist_base::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/block_slist.hpp, строка 104 · function

```
void boost::container::pmr::block_slist_base::release(memory_resource & mr)
```

AST · строки 104–115

```
106 Объявляет — slist_node *n = slist_algo::node_traits::get_next(&m_slist);
107 Цикл с условием — while(n)
108   Объявляет — DerivedFromBlockSlistHeader &d = static_cast<DerivedFromBlockSlistHeader&>(*n);
109   Записывает в n значение slist_algo::node_traits::get_next(n)
110   Объявляет — std::size_t size = d.block_slist_header::size;
111   Вызывает d.~DerivedFromBlockSlistHeader()
112   Вызывает mr.deallocate(reinterpret_cast<char*>(&d), size, memory_resource::max_align)
114 Вызывает slist_algo::init_header(&m_slist)
```

<a id="sym-1630085"></a>

## boost::container::pmr::block_slist::block_slist

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/block_slist.hpp, строка 125 · function

```
boost::container::pmr::block_slist::block_slist(memory_resource & upstream_rsrc)
```

AST · строки 125–127

```
126 Инициализирует — : block_slist_base<>(), m_upstream_rsrc(upstream_rsrc)
127 Пустое тело функции.
```

<a id="sym-1630086"></a>

## boost::container::pmr::block_slist::block_slist

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/block_slist.hpp, строка 130 · prototype

```
boost::container::pmr::block_slist::block_slist(const block_slist &)
```

Явное объявление · строки 130–130

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1630087"></a>

## boost::container::pmr::block_slist::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/block_slist.hpp, строка 131 · prototype

```
block_slist boost::container::pmr::block_slist::operator =(const block_slist &)
```

Явное объявление · строки 131–131

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1630088"></a>

## boost::container::pmr::block_slist::block_slist

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/block_slist.hpp, строка 134 · prototype

```
boost::container::pmr::block_slist::block_slist(const block_slist &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1630089"></a>

## boost::container::pmr::block_slist::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/block_slist.hpp, строка 135 · prototype

```
block_slist boost::container::pmr::block_slist::operator =(const block_slist &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1630090"></a>

## boost::container::pmr::block_slist::~block_slist

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/block_slist.hpp, строка 139 · function

```
boost::container::pmr::block_slist::~block_slist()
```

Передаёт управление this->release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 139–140

```
140 Вызывает this->release()
```

<a id="sym-1630091"></a>

## boost::container::pmr::block_slist::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/block_slist.hpp, строка 142 · function

```
void * boost::container::pmr::block_slist::allocate(std::size_t size)
```

AST · строки 142–143

```
143 Возвращает this->block_slist_base<>::allocate(size, m_upstream_rsrc)
```

<a id="sym-1630092"></a>

## boost::container::pmr::block_slist::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/block_slist.hpp, строка 145 · function

```
void boost::container::pmr::block_slist::release()
```

Границы Ctags · строки 145–146

```
146 Возвращает this->block_slist_base<>::release(m_upstream_rsrc)
```

<a id="sym-1630093"></a>

## boost::container::pmr::block_slist::upstream_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/block_slist.hpp, строка 148 · function

```
memory_resource & boost::container::pmr::block_slist::upstream_resource() const
```

Границы Ctags · строки 148–149

```
149 Возвращает m_upstream_rsrc
```

<a id="sym-1630094"></a>

## boost::container::equal_to_value::equal_to_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/compare_functors.hpp, строка 35 · function

```
boost::container::equal_to_value::equal_to_value(const value_type & t)
```

AST · строки 35–37

```
36 Инициализирует — : t_(t)
37 Пустое тело функции.
```

<a id="sym-1630095"></a>

## boost::container::equal_to_value::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/compare_functors.hpp, строка 39 · function

```
bool boost::container::equal_to_value::operator ()(const value_type & t) const
```

Результат определяет оператор == для левого операнда t_ и правого операнда t.

AST · строки 39–40

```
40 Возвращает t_ == t
```

<a id="sym-1630096"></a>

## boost::container::value_to_node_compare::value_to_node_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/compare_functors.hpp, строка 50 · function

```
boost::container::value_to_node_compare::value_to_node_compare()
```

AST · строки 50–52

```
51 Инициализирует — : Pred()
52 Пустое тело функции.
```

<a id="sym-1630097"></a>

## boost::container::value_to_node_compare::value_to_node_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/compare_functors.hpp, строка 54 · function

```
boost::container::value_to_node_compare::value_to_node_compare(Pred pred)
```

AST · строки 54–56

```
55 Инициализирует — : Pred(pred)
56 Пустое тело функции.
```

<a id="sym-1630098"></a>

## boost::container::value_to_node_compare::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/compare_functors.hpp, строка 58 · function

```
Ret boost::container::value_to_node_compare::operator ()(const Node & a,const Node & b) const
```

AST · строки 58–59

```
59 Возвращает static_cast<const Pred&>(*this)(a.get_data(), b.get_data())
```

<a id="sym-1630099"></a>

## boost::container::value_to_node_compare::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/compare_functors.hpp, строка 61 · function

```
Ret boost::container::value_to_node_compare::operator ()(const Node & a) const
```

AST · строки 61–62

```
62 Возвращает static_cast<const Pred&>(*this)(a.get_data())
```

<a id="sym-1630100"></a>

## boost::container::value_to_node_compare::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/compare_functors.hpp, строка 64 · function

```
Ret boost::container::value_to_node_compare::operator ()(const Node & a,const Node & b)
```

AST · строки 64–65

```
65 Возвращает static_cast<Pred&>(*this)(a.get_data(), b.get_data())
```

<a id="sym-1630101"></a>

## boost::container::value_to_node_compare::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/compare_functors.hpp, строка 67 · function

```
Ret boost::container::value_to_node_compare::operator ()(const Node & a)
```

AST · строки 67–68

```
68 Возвращает static_cast<Pred&>(*this)(a.get_data())
```

<a id="sym-1630102"></a>

## boost::container::value_to_node_compare::predicate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/compare_functors.hpp, строка 70 · function

```
predicate_type & boost::container::value_to_node_compare::predicate()
```

Границы Ctags · строки 70–70

```
70 Возвращает static_cast<predicate_type&>(*this)
```

<a id="sym-1630103"></a>

## boost::container::value_to_node_compare::predicate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/compare_functors.hpp, строка 71 · function

```
const predicate_type & boost::container::value_to_node_compare::predicate() const
```

Границы Ctags · строки 71–71

```
71 Возвращает static_cast<predicate_type&>(*this)
```

<a id="sym-1630104"></a>

## boost::container::key_node_pred::key_node_pred

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/compare_functors.hpp, строка 78 · function

```
boost::container::key_node_pred::key_node_pred(const KeyPred & comp)
```

AST · строки 78–80

```
79 Инициализирует — : base_t(comp)
80 Пустое тело функции.
```

<a id="sym-1630105"></a>

## boost::container::key_node_pred::key_node_pred

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/compare_functors.hpp, строка 82 · function

```
boost::container::key_node_pred::key_node_pred()
```

AST · строки 82–83

```
83 Пустое тело функции.
```

<a id="sym-1630106"></a>

## boost::container::key_node_pred::key_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/compare_functors.hpp, строка 91 · function

```
const key_type & boost::container::key_node_pred::key_from(const Node & n)
```

Границы Ctags · строки 91–94

```
93 Возвращает key_of_value()(n.get_data())
```

<a id="sym-1630107"></a>

## boost::container::key_node_pred::key_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/compare_functors.hpp, строка 98 · function

```
const T & boost::container::key_node_pred::key_from(const T & t)
```

AST · строки 98–99

```
99 Возвращает t
```

<a id="sym-1630108"></a>

## boost::container::key_node_pred::key_pred

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/compare_functors.hpp, строка 101 · function

```
const key_predicate & boost::container::key_node_pred::key_pred() const
```

Границы Ctags · строки 101–102

```
102 Возвращает static_cast<const key_predicate &>(*this)
```

<a id="sym-1630109"></a>

## boost::container::key_node_pred::key_pred

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/compare_functors.hpp, строка 104 · function

```
key_predicate & boost::container::key_node_pred::key_pred()
```

Границы Ctags · строки 104–105

```
105 Возвращает static_cast<key_predicate &>(*this)
```

<a id="sym-1630110"></a>

## boost::container::key_node_pred::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/compare_functors.hpp, строка 107 · function

```
Ret boost::container::key_node_pred::operator ()(const key_type & key) const
```

AST · строки 107–108

```
108 Возвращает this->key_pred()(key)
```

<a id="sym-1630111"></a>

## boost::container::key_node_pred::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/compare_functors.hpp, строка 111 · function

```
Ret boost::container::key_node_pred::operator ()(const U & nonkey) const
```

AST · строки 111–112

```
112 Возвращает this->key_pred()(this->key_from(nonkey))
```

<a id="sym-1630112"></a>

## boost::container::key_node_pred::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/compare_functors.hpp, строка 114 · function

```
bool boost::container::key_node_pred::operator ()(const key_type & key1,const key_type & key2) const
```

AST · строки 114–115

```
115 Возвращает this->key_pred()(key1, key2)
```

<a id="sym-1630113"></a>

## boost::container::key_node_pred::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/compare_functors.hpp, строка 118 · function

```
bool boost::container::key_node_pred::operator ()(const key_type & key1,const U & nonkey2) const
```

AST · строки 118–119

```
119 Возвращает this->key_pred()(key1, this->key_from(nonkey2))
```

<a id="sym-1630114"></a>

## boost::container::key_node_pred::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/compare_functors.hpp, строка 122 · function

```
bool boost::container::key_node_pred::operator ()(const U & nonkey1,const key_type & key2) const
```

AST · строки 122–123

```
123 Возвращает this->key_pred()(this->key_from(nonkey1), key2)
```

<a id="sym-1630115"></a>

## boost::container::key_node_pred::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/compare_functors.hpp, строка 126 · function

```
bool boost::container::key_node_pred::operator ()(const U & nonkey1,const V & nonkey2) const
```

AST · строки 126–127

```
127 Возвращает this->key_pred()(this->key_from(nonkey1), this->key_from(nonkey2))
```

<a id="sym-1630116"></a>

## boost::container::construct_in_place

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/construct_in_place.hpp, строка 37 · function

```
BOOST_CONTAINER_FORCEINLINE void boost::container::construct_in_place(Allocator & a,T * dest,InpIt source)
```

AST · строки 37–38

```
38 Вызывает boost::container::allocator_traits<Allocator>::construct(a, dest, *source)
```

<a id="sym-1630117"></a>

## boost::container::construct_in_place

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/construct_in_place.hpp, строка 41 · function

```
BOOST_CONTAINER_FORCEINLINE void boost::container::construct_in_place(Allocator & a,T * dest,value_init_construct_iterator<U>)
```

AST · строки 41–44

```
43 Вызывает boost::container::allocator_traits<Allocator>::construct(a, dest)
```

<a id="sym-1630118"></a>

## boost::container::construct_in_place

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/construct_in_place.hpp, строка 50 · function

```
BOOST_CONTAINER_FORCEINLINE void boost::container::construct_in_place(Allocator & a,T * dest,default_init_construct_iterator<U>)
```

AST · строки 50–53

```
52 Вызывает boost::container::allocator_traits<Allocator>::construct(a, dest, default_init)
```

<a id="sym-1630119"></a>

## boost::container::construct_in_place

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/construct_in_place.hpp, строка 59 · function

```
BOOST_CONTAINER_FORCEINLINE void boost::container::construct_in_place(Allocator & a,T * dest,emplace_iterator<U,EF> ei)
```

Передаёт управление ei.construct_in_place с аргументами a, dest. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает ei.construct_in_place(a, dest)
```

<a id="sym-1630120"></a>

## boost::container::assign_in_place_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/construct_in_place.hpp, строка 72 · function

```
boost::container::assign_in_place_ref(T & t,BOOST_FWD_REF (U)u)
```

AST · строки 72–73

```
73 Записывает в t значение ::boost::forward<U>(u)
```

<a id="sym-1630121"></a>

## boost::container::assign_in_place_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/construct_in_place.hpp, строка 81 · function

```
boost::container::assign_in_place_ref(T & t,const U & u)
```

AST · строки 81–85

```
83 Вызывает assign_in_place_ref(t.first, u.first)
84 Вызывает assign_in_place_ref(t.second, u.second)
```

<a id="sym-1630122"></a>

## boost::container::assign_in_place_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/construct_in_place.hpp, строка 93 · function

```
boost::container::assign_in_place_ref(T & t,BOOST_RV_REF (U)u)
```

AST · строки 93–97

```
95 Вызывает assign_in_place_ref(t.first, ::boost::move(u.first))
96 Вызывает assign_in_place_ref(t.second, ::boost::move(u.second))
```

<a id="sym-1630123"></a>

## boost::container::assign_in_place

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/construct_in_place.hpp, строка 100 · function

```
BOOST_CONTAINER_FORCEINLINE void boost::container::assign_in_place(DstIt dest,InpIt source)
```

Передаёт управление assign_in_place_ref с аргументами *dest, *source. Сам вызов записан как отдельная инструкция.

AST · строки 100–101

```
101 Вызывает assign_in_place_ref(*dest, *source)
```

<a id="sym-1630124"></a>

## boost::container::assign_in_place

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/construct_in_place.hpp, строка 104 · function

```
BOOST_CONTAINER_FORCEINLINE void boost::container::assign_in_place(DstIt dest,value_init_construct_iterator<U>)
```

AST · строки 104–108

```
106 Объявляет — dtl::value_init<U> val;
107 Записывает в *dest значение boost::move(val.get())
```

<a id="sym-1630125"></a>

## boost::container::assign_in_place

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/construct_in_place.hpp, строка 114 · function

```
BOOST_CONTAINER_FORCEINLINE void boost::container::assign_in_place(DstIt dest,default_init_construct_iterator<U>)
```

AST · строки 114–118

```
116 Объявляет — U u;
117 Записывает в *dest значение boost::move(u)
```

<a id="sym-1630126"></a>

## boost::container::assign_in_place

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/construct_in_place.hpp, строка 124 · function

```
BOOST_CONTAINER_FORCEINLINE void boost::container::assign_in_place(DstIt dest,emplace_iterator<U,EF> ei)
```

Передаёт управление ei.assign_in_place с аргументами dest. Сам вызов записан как отдельная инструкция.

AST · строки 124–127

```
126 Вызывает ei.assign_in_place(dest)
```

<a id="sym-1630127"></a>

## boost::container::dtl::has_single_value::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/copy_move_algo.hpp, строка 185 · prototype

```
two boost::container::dtl::has_single_value::test(int,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1630128"></a>

## boost::container::dtl::has_single_value::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/copy_move_algo.hpp, строка 186 · prototype

```
char boost::container::dtl::has_single_value::test(int,const wrapper<U::single_value> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1630129"></a>

## boost::container::dtl::has_single_value::dummy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/copy_move_algo.hpp, строка 189 · function

```
void boost::container::dtl::has_single_value::dummy()
```

AST · строки 189–189

```
189 Пустое тело функции.
```

<a id="sym-1630130"></a>

## boost::container::dtl::memmove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/copy_move_algo.hpp, строка 222 · function

```
F boost::container::dtl::memmove(I f,I l,F r)
```

Границы Ctags · строки 222–235

```
224 Операция — typedef typename boost::container::iter_value<I>::type value_type;
225 Операция — typedef typename boost::container::iterator_traits<F>::difference_type r_difference_type;
226 Объявляет — value_type *const dest_raw = boost::movelib::iterator_to_raw_pointer(r);
227 Объявляет — const value_type *const beg_raw = boost::movelib::iterator_to_raw_pointer(f);
228 Объявляет — const value_type *const end_raw = boost::movelib::iterator_to_raw_pointer(l);
229 Если (BOOST_LIKELY(beg_raw != end_raw && dest_raw && beg_raw))
230   Объявляет — const std::size_t n = std::size_t(end_raw - beg_raw) ;
231   Вызывает std::memmove(dest_raw, beg_raw, sizeof(value_type)*n)
232   Обновляет r операцией += с static_cast<r_difference_type>(n)
234 Возвращает r
```

<a id="sym-1630131"></a>

## boost::container::dtl::memmove_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/copy_move_algo.hpp, строка 240 · function

```
F boost::container::dtl::memmove_n(I f,std::size_t n,F r)
```

AST · строки 240–253

```
242 Операция — typedef typename boost::container::iter_value<I>::type value_type;
243 Операция — typedef typename boost::container::iterator_traits<F>::difference_type r_difference_type;
244 Если (BOOST_LIKELY(n != 0))
245   Объявляет — void *dst = boost::movelib::iterator_to_raw_pointer(r);
246   Объявляет — const void *src = boost::movelib::iterator_to_raw_pointer(f);
247   Если (dst && src)
248     Вызывает std::memmove(dst, src, sizeof(value_type)*n)
249   Обновляет r операцией += с static_cast<r_difference_type>(n)
252 Возвращает r
```

<a id="sym-1630132"></a>

## boost::container::dtl::memmove_n_source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/copy_move_algo.hpp, строка 258 · function

```
I boost::container::dtl::memmove_n_source(I f,std::size_t n,F r)
```

AST · строки 258–270

```
260 Если (BOOST_LIKELY(n != 0))
261   Операция — typedef typename boost::container::iter_value<I>::type value_type;
262   Операция — typedef typename boost::container::iterator_traits<I>::difference_type i_difference_type;
263   Объявляет — void *dst = boost::movelib::iterator_to_raw_pointer(r);
264   Объявляет — const void *src = boost::movelib::iterator_to_raw_pointer(f);
265   Если (dst && src)
266     Вызывает std::memmove(dst, src, sizeof(value_type)*n)
267   Обновляет f операцией += с static_cast<i_difference_type>(n)
269 Возвращает f
```

<a id="sym-1630133"></a>

## boost::container::dtl::memmove_n_source_dest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/copy_move_algo.hpp, строка 275 · function

```
I boost::container::dtl::memmove_n_source_dest(I f,std::size_t n,F & r)
```

AST · строки 275–290

```
277 Операция — typedef typename boost::container::iter_value<I>::type value_type;
278 Операция — typedef typename boost::container::iterator_traits<F>::difference_type i_difference_type;
279 Операция — typedef typename boost::container::iterator_traits<F>::difference_type f_difference_type;
281 Если (BOOST_LIKELY(n != 0))
282   Объявляет — void *dst = boost::movelib::iterator_to_raw_pointer(r);
283   Объявляет — const void *src = boost::movelib::iterator_to_raw_pointer(f);
284   Если (dst && src)
285     Вызывает std::memmove(dst, src, sizeof(value_type)*n)
286   Обновляет f операцией += с i_difference_type(n)
287   Обновляет r операцией += с f_difference_type(n)
289 Возвращает f
```

<a id="sym-1630134"></a>

## boost::container::uninitialized_move_alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/copy_move_algo.hpp, строка 352 · function

```
dtl::disable_if_memtransfer_copy_constructible<I,F,F>::type boost::container::uninitialized_move_alloc(Allocator & a,I f,I l,F r)
```

AST с фрагментами · строки 352–369

```
354 Объявляет — F back = r;
355 Операция — BOOST_CONTAINER_TRY{ while (f != l) { allocator_traits<Allocator>::construct(a, boost::movelib::iterator_to_raw_pointer(r), boost::move(*f)); ++f; ++r; } }
361 Вложенное определение — BOOST_CONTAINER_CATCH(...){
367 Объявляет — BOOST_CONTAINER_CATCH_END return r;
```

<a id="sym-1630135"></a>

## boost::container::uninitialized_move_alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/copy_move_algo.hpp, строка 376 · function

```
dtl::enable_if_memtransfer_copy_constructible<I,F,F>::type boost::container::uninitialized_move_alloc(Allocator &,I f,I l,F r)
```

Возвращает результат dtl::memmove с аргументами f, l, r. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 376–377

```
377 Возвращает dtl::memmove(f, l, r)
```

<a id="sym-1630136"></a>

## boost::container::uninitialized_move_alloc_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/copy_move_algo.hpp, строка 397 · function

```
dtl::disable_if_memtransfer_copy_constructible<I,F,F>::type boost::container::uninitialized_move_alloc_n(Allocator & a,I f,std::size_t n,F r)
```

AST с фрагментами · строки 397–415

```
399 Объявляет — F back = r;
400 Операция — BOOST_CONTAINER_TRY{ while (n) { --n; allocator_traits<Allocator>::construct(a, boost::movelib::iterator_to_raw_pointer(r), boost::move(*f)); ++f; ++r; } }
407 Вложенное определение — BOOST_CONTAINER_CATCH(...){
413 Объявляет — BOOST_CONTAINER_CATCH_END return r;
```

<a id="sym-1630137"></a>

## boost::container::uninitialized_move_alloc_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/copy_move_algo.hpp, строка 422 · function

```
dtl::enable_if_memtransfer_copy_constructible<I,F,F>::type boost::container::uninitialized_move_alloc_n(Allocator &,I f,std::size_t n,F r)
```

Возвращает результат dtl::memmove_n с аргументами f, n, r. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 422–423

```
423 Возвращает dtl::memmove_n(f, n, r)
```

<a id="sym-1630138"></a>

## boost::container::uninitialized_move_alloc_n_source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/copy_move_algo.hpp, строка 443 · function

```
dtl::disable_if_memtransfer_copy_constructible<I,F,I>::type boost::container::uninitialized_move_alloc_n_source(Allocator & a,I f,std::size_t n,F r)
```

AST с фрагментами · строки 443–461

```
445 Объявляет — F back = r;
446 Операция — BOOST_CONTAINER_TRY{ while (n) { --n; allocator_traits<Allocator>::construct(a, boost::movelib::iterator_to_raw_pointer(r), boost::move(*f)); ++f; ++r; } }
453 Вложенное определение — BOOST_CONTAINER_CATCH(...){
459 Объявляет — BOOST_CONTAINER_CATCH_END return f;
```

<a id="sym-1630139"></a>

## boost::container::uninitialized_move_alloc_n_source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/copy_move_algo.hpp, строка 468 · function

```
dtl::enable_if_memtransfer_copy_constructible<I,F,I>::type boost::container::uninitialized_move_alloc_n_source(Allocator &,I f,std::size_t n,F r)
```

Возвращает результат dtl::memmove_n_source с аргументами f, n, r. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 468–469

```
469 Возвращает dtl::memmove_n_source(f, n, r)
```

<a id="sym-1630140"></a>

## boost::container::uninitialized_copy_alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/copy_move_algo.hpp, строка 489 · function

```
dtl::disable_if_memtransfer_copy_constructible<I,F,F>::type boost::container::uninitialized_copy_alloc(Allocator & a,I f,I l,F r)
```

AST с фрагментами · строки 489–506

```
491 Объявляет — F back = r;
492 Операция — BOOST_CONTAINER_TRY{ while (f != l) { allocator_traits<Allocator>::construct(a, boost::movelib::iterator_to_raw_pointer(r), *f); ++f; ++r; } }
498 Вложенное определение — BOOST_CONTAINER_CATCH(...){
504 Объявляет — BOOST_CONTAINER_CATCH_END return r;
```

<a id="sym-1630141"></a>

## boost::container::uninitialized_copy_alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/copy_move_algo.hpp, строка 513 · function

```
dtl::enable_if_memtransfer_copy_constructible<I,F,F>::type boost::container::uninitialized_copy_alloc(Allocator &,I f,I l,F r)
```

Возвращает результат dtl::memmove с аргументами f, l, r. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 513–514

```
514 Возвращает dtl::memmove(f, l, r)
```

<a id="sym-1630142"></a>

## boost::container::uninitialized_copy_alloc_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/copy_move_algo.hpp, строка 534 · function

```
dtl::disable_if_memtransfer_copy_constructible<I,F,F>::type boost::container::uninitialized_copy_alloc_n(Allocator & a,I f,std::size_t n,F r)
```

AST с фрагментами · строки 534–552

```
536 Объявляет — F back = r;
537 Операция — BOOST_CONTAINER_TRY{ while (n) { --n; allocator_traits<Allocator>::construct(a, boost::movelib::iterator_to_raw_pointer(r), *f); ++f; ++r; } }
544 Вложенное определение — BOOST_CONTAINER_CATCH(...){
550 Объявляет — BOOST_CONTAINER_CATCH_END return r;
```

<a id="sym-1630143"></a>

## boost::container::uninitialized_copy_alloc_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/copy_move_algo.hpp, строка 559 · function

```
dtl::enable_if_memtransfer_copy_constructible<I,F,F>::type boost::container::uninitialized_copy_alloc_n(Allocator &,I f,std::size_t n,F r)
```

Возвращает результат dtl::memmove_n с аргументами f, n, r. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 559–560

```
560 Возвращает dtl::memmove_n(f, n, r)
```

<a id="sym-1630144"></a>

## boost::container::uninitialized_copy_alloc_n_source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/copy_move_algo.hpp, строка 580 · function

```
dtl::disable_if_memtransfer_copy_constructible<I,F,I>::type boost::container::uninitialized_copy_alloc_n_source(Allocator & a,I f,std::size_t n,F r)
```

AST с фрагментами · строки 580–597

```
582 Объявляет — F back = r;
583 Операция — BOOST_CONTAINER_TRY{ while (n) { boost::container::construct_in_place(a, boost::movelib::iterator_to_raw_pointer(r), f); ++f; ++r; --n; } }
589 Вложенное определение — BOOST_CONTAINER_CATCH(...){
595 Объявляет — BOOST_CONTAINER_CATCH_END return f;
```

<a id="sym-1630145"></a>

## boost::container::uninitialized_copy_alloc_n_source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/copy_move_algo.hpp, строка 604 · function

```
dtl::enable_if_memtransfer_copy_constructible<I,F,I>::type boost::container::uninitialized_copy_alloc_n_source(Allocator &,I f,std::size_t n,F r)
```

Возвращает результат dtl::memmove_n_source с аргументами f, n, r. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 604–605

```
605 Возвращает dtl::memmove_n_source(f, n, r)
```

<a id="sym-1630146"></a>

## boost::container::uninitialized_value_init_alloc_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/copy_move_algo.hpp, строка 624 · function

```
dtl::disable_if_memzero_initializable<F,F>::type boost::container::uninitialized_value_init_alloc_n(Allocator & a,std::size_t n,F r)
```

AST с фрагментами · строки 624–642

```
626 Объявляет — F back = r;
627 Операция — BOOST_CONTAINER_TRY{ while (n) { --n; allocator_traits<Allocator>::construct(a, boost::movelib::iterator_to_raw_pointer(r)); ++r; } }
634 Вложенное определение — BOOST_CONTAINER_CATCH(...){
640 Объявляет — BOOST_CONTAINER_CATCH_END return r;
```

<a id="sym-1630147"></a>

## boost::container::uninitialized_value_init_alloc_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/copy_move_algo.hpp, строка 648 · function

```
dtl::enable_if_memzero_initializable<F,F>::type boost::container::uninitialized_value_init_alloc_n(Allocator &,std::size_t n,F r)
```

AST · строки 648–658

```
650 Операция — typedef typename boost::container::iterator_traits<F>::value_type value_type;
651 Операция — typedef typename boost::container::iterator_traits<F>::difference_type r_difference_type;
653 Если (BOOST_LIKELY(n != 0))
654   Вызывает std::memset((void*)boost::movelib::iterator_to_raw_pointer(r), 0, sizeof(value_type)*n)
655   Обновляет r операцией += с static_cast<r_difference_type>(n)
657 Возвращает r
```

<a id="sym-1630148"></a>

## boost::container::uninitialized_default_init_alloc_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/copy_move_algo.hpp, строка 676 · function

```
F boost::container::uninitialized_default_init_alloc_n(Allocator & a,std::size_t n,F r)
```

AST с фрагментами · строки 676–694

```
678 Объявляет — F back = r;
679 Операция — BOOST_CONTAINER_TRY{ while (n) { --n; allocator_traits<Allocator>::construct(a, boost::movelib::iterator_to_raw_pointer(r), default_init); ++r; } }
686 Вложенное определение — BOOST_CONTAINER_CATCH(...){
692 Объявляет — BOOST_CONTAINER_CATCH_END return r;
```

<a id="sym-1630149"></a>

## boost::container::uninitialized_fill_alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/copy_move_algo.hpp, строка 713 · function

```
void boost::container::uninitialized_fill_alloc(Allocator & a,F f,F l,const T & t)
```

AST с фрагментами · строки 713–729

```
715 Объявляет — F back = f;
716 Операция — BOOST_CONTAINER_TRY{ while (f != l) { allocator_traits<Allocator>::construct(a, boost::movelib::iterator_to_raw_pointer(f), t); ++f; } }
722 Вложенное определение — BOOST_CONTAINER_CATCH(...){
728 Операция — BOOST_CONTAINER_CATCH_END
```

<a id="sym-1630150"></a>

## boost::container::uninitialized_fill_alloc_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/copy_move_algo.hpp, строка 749 · function

```
F boost::container::uninitialized_fill_alloc_n(Allocator & a,const T & v,std::size_t n,F r)
```

AST с фрагментами · строки 749–767

```
751 Объявляет — F back = r;
752 Операция — BOOST_CONTAINER_TRY{ while (n) { --n; allocator_traits<Allocator>::construct(a, boost::movelib::iterator_to_raw_pointer(r), v); ++r; } }
759 Вложенное определение — BOOST_CONTAINER_CATCH(...){
765 Объявляет — BOOST_CONTAINER_CATCH_END return r;
```

<a id="sym-1630151"></a>

## boost::container::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/copy_move_algo.hpp, строка 779 · function

```
dtl::disable_if_memtransfer_copy_assignable<I,F,F>::type boost::container::copy(I f,I l,F r)
```

AST · строки 779–786

```
781 Цикл с условием — while (f != l)
782   Записывает в *r значение *f
783   Операция — ++f
783   Операция — ++r
785 Возвращает r
```

<a id="sym-1630152"></a>

## boost::container::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/copy_move_algo.hpp, строка 792 · function

```
dtl::enable_if_memtransfer_copy_assignable<I,F,F>::type boost::container::copy(I f,I l,F r)
```

Возвращает результат dtl::memmove с аргументами f, l, r. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 792–793

```
793 Возвращает dtl::memmove(f, l, r)
```

<a id="sym-1630153"></a>

## boost::container::copy_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/copy_move_algo.hpp, строка 806 · function

```
dtl::disable_if_memtransfer_copy_assignable<I,F,F>::type boost::container::copy_n(I f,U n,F r)
```

AST · строки 806–814

```
808 Цикл с условием — while (n)
809   Операция — --n
810   Записывает в *r значение *f
811   Операция — ++f
811   Операция — ++r
813 Возвращает r
```

<a id="sym-1630154"></a>

## boost::container::copy_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/copy_move_algo.hpp, строка 821 · function

```
dtl::enable_if_memtransfer_copy_assignable<I,F,F>::type boost::container::copy_n(I f,U n,F r)
```

Возвращает результат dtl::memmove_n с аргументами f, n, r. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 821–822

```
822 Возвращает dtl::memmove_n(f, n, r)
```

<a id="sym-1630155"></a>

## boost::container::copy_n_source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/copy_move_algo.hpp, строка 835 · function

```
dtl::disable_if_memtransfer_copy_assignable<I,F,I>::type boost::container::copy_n_source(I f,U n,F r)
```

AST · строки 835–843

```
837 Цикл с условием — while (n)
838   Операция — --n
839   Вызывает boost::container::assign_in_place(r, f)
840   Операция — ++f
840   Операция — ++r
842 Возвращает f
```

<a id="sym-1630156"></a>

## boost::container::copy_n_source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/copy_move_algo.hpp, строка 849 · function

```
dtl::enable_if_memtransfer_copy_assignable<I,F,I>::type boost::container::copy_n_source(I f,std::size_t n,F r)
```

Возвращает результат dtl::memmove_n_source с аргументами f, n, r. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 849–850

```
850 Возвращает dtl::memmove_n_source(f, n, r)
```

<a id="sym-1630157"></a>

## boost::container::copy_n_source_dest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/copy_move_algo.hpp, строка 862 · function

```
dtl::disable_if_memtransfer_copy_assignable<I,F,I>::type boost::container::copy_n_source_dest(I f,std::size_t n,F & r)
```

AST · строки 862–870

```
864 Цикл с условием — while (n)
865   Операция — --n
866   Записывает в *r значение *f
867   Операция — ++f
867   Операция — ++r
869 Возвращает f
```

<a id="sym-1630158"></a>

## boost::container::copy_n_source_dest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/copy_move_algo.hpp, строка 876 · function

```
dtl::enable_if_memtransfer_copy_assignable<I,F,I>::type boost::container::copy_n_source_dest(I f,std::size_t n,F & r)
```

Возвращает результат dtl::memmove_n_source_dest с аргументами f, n, r. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 876–877

```
877 Возвращает dtl::memmove_n_source_dest(f, n, r)
```

<a id="sym-1630159"></a>

## boost::container::move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/copy_move_algo.hpp, строка 889 · function

```
dtl::disable_if_memtransfer_copy_assignable<I,F,F>::type boost::container::move(I f,I l,F r)
```

AST · строки 889–896

```
891 Цикл с условием — while (f != l)
892   Записывает в *r значение ::boost::move(*f)
893   Операция — ++f
893   Операция — ++r
895 Возвращает r
```

<a id="sym-1630160"></a>

## boost::container::move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/copy_move_algo.hpp, строка 902 · function

```
dtl::enable_if_memtransfer_copy_assignable<I,F,F>::type boost::container::move(I f,I l,F r)
```

Возвращает результат dtl::memmove с аргументами f, l, r. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 902–903

```
903 Возвращает dtl::memmove(f, l, r)
```

<a id="sym-1630161"></a>

## boost::container::move_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/copy_move_algo.hpp, строка 916 · function

```
dtl::disable_if_memtransfer_copy_assignable<I,F,F>::type boost::container::move_n(I f,U n,F r)
```

AST · строки 916–924

```
918 Цикл с условием — while (n)
919   Операция — --n
920   Записывает в *r значение ::boost::move(*f)
921   Операция — ++f
921   Операция — ++r
923 Возвращает r
```

<a id="sym-1630162"></a>

## boost::container::move_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/copy_move_algo.hpp, строка 931 · function

```
dtl::enable_if_memtransfer_copy_assignable<I,F,F>::type boost::container::move_n(I f,U n,F r)
```

Возвращает результат dtl::memmove_n с аргументами f, n, r. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 931–932

```
932 Возвращает dtl::memmove_n(f, n, r)
```

<a id="sym-1630163"></a>

## boost::container::move_backward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/copy_move_algo.hpp, строка 945 · function

```
dtl::disable_if_memtransfer_copy_assignable<I,F,F>::type boost::container::move_backward(I f,I l,F r)
```

AST · строки 945–952

```
947 Цикл с условием — while (f != l)
948   Операция — --l
948   Операция — --r
949   Записывает в *r значение ::boost::move(*l)
951 Возвращает r
```

<a id="sym-1630164"></a>

## boost::container::move_backward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/copy_move_algo.hpp, строка 958 · function

```
dtl::enable_if_memtransfer_copy_assignable<I,F,F>::type boost::container::move_backward(I f,I l,F r)
```

AST · строки 958–967

```
960 Операция — typedef typename boost::container::iter_value<I>::type value_type;
961 Объявляет — const std::size_t n = boost::container::iterator_udistance(f, l);
962 Если (BOOST_LIKELY(n != 0))
963   Обновляет r операцией -= с n
964   Вызывает std::memmove((boost::movelib::iterator_to_raw_pointer)(r), (boost::movelib::iterator_to_raw_pointer)(f), sizeof(value_type)*n)
966 Возвращает r
```

<a id="sym-1630165"></a>

## boost::container::move_n_source_dest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/copy_move_algo.hpp, строка 980 · function

```
dtl::disable_if_memtransfer_copy_assignable<I,F,I>::type boost::container::move_n_source_dest(I f,U n,F & r)
```

AST · строки 980–988

```
982 Цикл с условием — while (n)
983   Операция — --n
984   Записывает в *r значение ::boost::move(*f)
985   Операция — ++f
985   Операция — ++r
987 Возвращает f
```

<a id="sym-1630166"></a>

## boost::container::move_n_source_dest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/copy_move_algo.hpp, строка 994 · function

```
dtl::enable_if_memtransfer_copy_assignable<I,F,I>::type boost::container::move_n_source_dest(I f,std::size_t n,F & r)
```

Возвращает результат dtl::memmove_n_source_dest с аргументами f, n, r. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 994–995

```
995 Возвращает dtl::memmove_n_source_dest(f, n, r)
```

<a id="sym-1630167"></a>

## boost::container::move_n_source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/copy_move_algo.hpp, строка 1008 · function

```
dtl::disable_if_memtransfer_copy_assignable<I,F,I>::type boost::container::move_n_source(I f,U n,F r)
```

AST · строки 1008–1016

```
1010 Цикл с условием — while (n)
1011   Операция — --n
1012   Записывает в *r значение ::boost::move(*f)
1013   Операция — ++f
1013   Операция — ++r
1015 Возвращает f
```

<a id="sym-1630168"></a>

## boost::container::move_n_source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/copy_move_algo.hpp, строка 1022 · function

```
dtl::enable_if_memtransfer_copy_assignable<I,F,I>::type boost::container::move_n_source(I f,std::size_t n,F r)
```

Возвращает результат dtl::memmove_n_source с аргументами f, n, r. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1022–1023

```
1023 Возвращает dtl::memmove_n_source(f, n, r)
```

<a id="sym-1630169"></a>

## boost::container::move_forward_overlapping

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/copy_move_algo.hpp, строка 1026 · function

```
F boost::container::move_forward_overlapping(F f,F l,F r)
```

AST · строки 1026–1029

```
1028 Возвращает (f != r) ? (move)(f, l, r) : l
```

<a id="sym-1630170"></a>

## boost::container::move_backward_overlapping

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/copy_move_algo.hpp, строка 1032 · function

```
B boost::container::move_backward_overlapping(B f,B l,B rl)
```

AST · строки 1032–1035

```
1034 Возвращает (l != rl) ? (move_backward)(f, l, rl) : f
```

<a id="sym-1630171"></a>

## boost::container::destroy_alloc_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/copy_move_algo.hpp, строка 1049 · function

```
dtl::disable_if_trivially_destructible<I,void>::type boost::container::destroy_alloc_n(Allocator & a,I f,U n)
```

AST · строки 1049–1056

```
1051 Цикл с условием — while(n)
1052   Операция — --n
1053   Вызывает allocator_traits<Allocator>::destroy(a, boost::movelib::iterator_to_raw_pointer(f))
1054   Операция — ++f
```

<a id="sym-1630172"></a>

## boost::container::destroy_alloc_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/copy_move_algo.hpp, строка 1063 · function

```
dtl::enable_if_trivially_destructible<I,void>::type boost::container::destroy_alloc_n(Allocator &,I,U)
```

AST · строки 1063–1064

```
1064 Пустое тело функции.
```

<a id="sym-1630173"></a>

## boost::container::destroy_alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/copy_move_algo.hpp, строка 1076 · function

```
dtl::disable_if_trivially_destructible<I,void>::type boost::container::destroy_alloc(Allocator & a,I f,I l)
```

AST · строки 1076–1082

```
1078 Цикл с условием — while(f != l)
1079   Вызывает allocator_traits<Allocator>::destroy(a, boost::movelib::iterator_to_raw_pointer(f))
1080   Операция — ++f
```

<a id="sym-1630174"></a>

## boost::container::destroy_alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/copy_move_algo.hpp, строка 1088 · function

```
dtl::enable_if_trivially_destructible<I,void>::type boost::container::destroy_alloc(Allocator &,I,I)
```

AST · строки 1088–1089

```
1089 Пустое тело функции.
```

<a id="sym-1630175"></a>

## boost::container::deep_swap_alloc_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/copy_move_algo.hpp, строка 1104 · function

```
dtl::disable_if_memtransfer_copy_assignable<F,G,void>::type boost::container::deep_swap_alloc_n(Allocator & a,F short_range_f,std::size_t n_i,G large_range_f,std::size_t n_j)
```

AST · строки 1104–1112

```
1106 Объявляет — std::size_t n = 0;
1107 Цикл — for (; n != n_i ; ++short_range_f, ++large_range_f, ++n)
1108   Вызывает boost::adl_move_swap(*short_range_f, *large_range_f)
1110 Вызывает boost::container::uninitialized_move_alloc_n(a, large_range_f, std::size_t(n_j - n_i), short_range_f)
1111 Вызывает boost::container::destroy_alloc_n(a, large_range_f, std::size_t(n_j - n_i))
```

<a id="sym-1630176"></a>

## boost::container::deep_swap_alloc_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/copy_move_algo.hpp, строка 1125 · function

```
dtl::enable_if_c<dtl::is_memtransfer_copy_assignable<F,G>::value && (MaxTmpBytes<=DeepSwapAllocNMaxStorage)&& false,void>::type boost::container::deep_swap_alloc_n(Allocator & a,F short_range_f,std::size_t n_i,G large_range_f,std::size_t n_j)
```

AST · строки 1125–1143

```
1127 Операция — typedef typename allocator_traits<Allocator>::value_type value_type;
1128 Операция — typedef typename dtl::aligned_storage <MaxTmpBytes, dtl::alignment_of<value_type>::value>::type storage_type;
1130 Объявляет — storage_type storage;
1132 Объявляет — const std::size_t n_i_bytes = sizeof(value_type)*n_i;
1133 Объявляет — void *const large_ptr = static_cast<void*>(boost::movelib::iterator_to_raw_pointer(large_range_f));
1134 Объявляет — void *const short_ptr = static_cast<void*>(boost::movelib::iterator_to_raw_pointer(short_range_f));
1135 Объявляет — void *const stora_ptr = static_cast<void*>(boost::movelib::iterator_to_raw_pointer(storage.data));
1136 Вызывает std::memcpy(stora_ptr, large_ptr, n_i_bytes)
1137 Вызывает std::memcpy(large_ptr, short_ptr, n_i_bytes)
1138 Вызывает std::memcpy(short_ptr, stora_ptr, n_i_bytes)
1139 Вызывает boost::container::iterator_uadvance(large_range_f, n_i)
1140 Вызывает boost::container::iterator_uadvance(short_range_f, n_i)
1141 Вызывает boost::container::uninitialized_move_alloc_n(a, large_range_f, std::size_t(n_j - n_i), short_range_f)
1142 Вызывает boost::container::destroy_alloc_n(a, large_range_f, std::size_t(n_j - n_i))
```

<a id="sym-1630177"></a>

## boost::container::deep_swap_alloc_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/copy_move_algo.hpp, строка 1154 · function

```
dtl::enable_if_c<dtl::is_memtransfer_copy_assignable<F,G>::value && true,void>::type boost::container::deep_swap_alloc_n(Allocator & a,F short_range_f,std::size_t n_i,G large_range_f,std::size_t n_j)
```

AST · строки 1154–1213

```
1156 Операция — typedef typename allocator_traits<Allocator>::value_type value_type;
1157 Операция — typedef typename dtl::aligned_storage <DeepSwapAllocNMaxStorage, dtl::alignment_of<value_type>::value>::type storage_type;
1159 Объявляет — storage_type storage;
1160 Объявляет — const std::size_t sizeof_storage = sizeof(storage);
1162 Объявляет — std::size_t n_i_bytes = sizeof(value_type)*n_i;
1163 Объявляет — char *large_ptr = static_cast<char*>(static_cast<void*>(boost::movelib::iterator_to_raw_pointer(large_range_f)));
1164 Объявляет — char *short_ptr = static_cast<char*>(static_cast<void*>(boost::movelib::iterator_to_raw_pointer(short_range_f)));
1165 Объявляет — char *stora_ptr = static_cast<char*>(static_cast<void*>(storage.data));
1167 Объявляет — std::size_t szt_times = n_i_bytes/sizeof_storage;
1168 Объявляет — const std::size_t szt_rem = n_i_bytes%sizeof_storage;
1171 Объявляет — const std::size_t Unroll = 4;
1172 Объявляет — std::size_t n = (szt_times + (Unroll-1))/Unroll;
1173 Объявляет — const std::size_t branch_number = (szt_times == 0)*Unroll + (szt_times % Unroll);
1174 Выбор ветви — switch(branch_number)
1175   Ветка 4
1176     Выходит из ближайшего цикла или switch — break;
1177   Ветка 0
1177     Тело цикла — do
1178       Вызывает std::memcpy(stora_ptr, large_ptr, sizeof_storage)
1179       Вызывает std::memcpy(large_ptr, short_ptr, sizeof_storage)
1180       Вызывает std::memcpy(short_ptr, stora_ptr, sizeof_storage)
1181       Обновляет large_ptr операцией += с sizeof_storage
1182       Обновляет short_ptr операцией += с sizeof_storage
1183       Операция — BOOST_FALLTHROUGH
1184       Ветка 3
1185         Вызывает std::memcpy(stora_ptr, large_ptr, sizeof_storage)
1186         Вызывает std::memcpy(large_ptr, short_ptr, sizeof_storage)
1187         Вызывает std::memcpy(short_ptr, stora_ptr, sizeof_storage)
1188         Обновляет large_ptr операцией += с sizeof_storage
1189         Обновляет short_ptr операцией += с sizeof_storage
1190         Операция — BOOST_FALLTHROUGH
1191       Ветка 2
1192         Вызывает std::memcpy(stora_ptr, large_ptr, sizeof_storage)
1193         Вызывает std::memcpy(large_ptr, short_ptr, sizeof_storage)
1194         Вызывает std::memcpy(short_ptr, stora_ptr, sizeof_storage)
1195         Обновляет large_ptr операцией += с sizeof_storage
1196         Обновляет short_ptr операцией += с sizeof_storage
1197         Операция — BOOST_FALLTHROUGH
1198       Ветка 1
1199         Вызывает std::memcpy(stora_ptr, large_ptr, sizeof_storage)
1200         Вызывает std::memcpy(large_ptr, short_ptr, sizeof_storage)
1201         Вызывает std::memcpy(short_ptr, stora_ptr, sizeof_storage)
1202         Обновляет large_ptr операцией += с sizeof_storage
1203         Обновляет short_ptr операцией += с sizeof_storage
1177     Условие продолжения — (--n)
1206 Вызывает std::memcpy(stora_ptr, large_ptr, szt_rem)
1207 Вызывает std::memcpy(large_ptr, short_ptr, szt_rem)
1208 Вызывает std::memcpy(short_ptr, stora_ptr, szt_rem)
1209 Вызывает boost::container::iterator_uadvance(large_range_f, n_i)
1210 Вызывает boost::container::iterator_uadvance(short_range_f, n_i)
1211 Вызывает boost::container::uninitialized_move_alloc_n(a, large_range_f, std::size_t(n_j - n_i), short_range_f)
1212 Вызывает boost::container::destroy_alloc_n(a, large_range_f, std::size_t(n_j - n_i))
```

<a id="sym-1630178"></a>

## boost::container::copy_assign_range_alloc_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/copy_move_algo.hpp, строка 1227 · function

```
void boost::container::copy_assign_range_alloc_n(Allocator & a,I inp_start,std::size_t n_i,O out_start,std::size_t n_o)
```

AST · строки 1227–1237

```
1229 Если (n_o < n_i)
1230   Записывает в inp_start значение boost::container::copy_n_source_dest(inp_start, n_o, out_start)
1231   Вызывает boost::container::uninitialized_copy_alloc_n(a, inp_start, std::size_t(n_i - n_o), out_start)
1233 Иначе
1234   Записывает в out_start значение boost::container::copy_n(inp_start, n_i, out_start)
1235   Вызывает boost::container::destroy_alloc_n(a, out_start, std::size_t(n_o - n_i))
```

<a id="sym-1630179"></a>

## boost::container::move_assign_range_alloc_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/copy_move_algo.hpp, строка 1250 · function

```
void boost::container::move_assign_range_alloc_n(Allocator & a,I inp_start,std::size_t n_i,O out_start,std::size_t n_o)
```

AST · строки 1250–1260

```
1252 Если (n_o < n_i)
1253   Записывает в inp_start значение boost::container::move_n_source_dest(inp_start, n_o, out_start)
1254   Вызывает boost::container::uninitialized_move_alloc_n(a, inp_start, std::size_t(n_i - n_o), out_start)
1256 Иначе
1257   Записывает в out_start значение boost::container::move_n(inp_start, n_i, out_start)
1258   Вызывает boost::container::destroy_alloc_n(a, out_start, std::size_t(n_o - n_i))
```

<a id="sym-1630180"></a>

## boost::container::uninitialized_move_and_insert_alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/copy_move_algo.hpp, строка 1290 · function

```
void boost::container::uninitialized_move_and_insert_alloc(Allocator & a,F first,F pos,F last,O d_first,std::size_t n,InsertionProxy insertion_proxy)
```

AST · строки 1290–1317

```
1299 Операция — typedef typename array_destructor<Allocator>::type array_destructor_t;
1302 Объявляет — array_destructor_t new_values_destroyer(d_first, d_first, a);
1306 Объявляет — O d_last = ::boost::container::uninitialized_move_alloc(a, first, pos, d_first);
1307 Вызывает new_values_destroyer.set_end(d_last)
1309 Вызывает insertion_proxy.uninitialized_copy_n_and_update(a, d_last, n)
1310 Обновляет d_last операцией += с n
1311 Вызывает new_values_destroyer.set_end(d_last)
1314 Операция — (void) ::boost::container::uninitialized_move_alloc(a, pos, last, d_last)
1316 Вызывает new_values_destroyer.release()
```

<a id="sym-1630181"></a>

## boost::container::expand_backward_and_insert_nonempty_middle_alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/copy_move_algo.hpp, строка 1328 · function

```
dtl::enable_if_c<dtl::is_single_value_proxy<InsertionProxy>::value,void>::type boost::container::expand_backward_and_insert_nonempty_middle_alloc(Allocator & a,F const first,F const pos,std::size_t const,InsertionProxy insertion_proxy)
```

AST · строки 1328–1347

```
1335 Вызывает BOOST_ASSERT(first != pos)
1337 Операция — typedef typename value_destructor<Allocator>::type value_destructor_t;
1338 Объявляет — F aux = first;
1338 Операция — --aux
1339 Вызывает allocator_traits<Allocator>::construct(a, boost::movelib::iterator_to_raw_pointer(aux), boost::move(*first))
1340 Объявляет — value_destructor_t on_exception(a, boost::movelib::iterator_to_raw_pointer(aux));
1342 Записывает в aux значение first
1342 Операция — ++aux
1343 Записывает в aux значение boost::container::move(aux, pos, first)
1345 Вызывает insertion_proxy.copy_n_and_update(a, aux, 1u)
1346 Вызывает on_exception.release()
```

<a id="sym-1630182"></a>

## boost::container::expand_backward_and_insert_nonempty_middle_alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/copy_move_algo.hpp, строка 1355 · function

```
dtl::disable_if_c<dtl::is_single_value_proxy<InsertionProxy>::value,void>::type boost::container::expand_backward_and_insert_nonempty_middle_alloc(Allocator & a,F first,F pos,std::size_t const n,InsertionProxy insertion_proxy)
```

AST · строки 1355–1389

```
1362 Вызывает BOOST_ASSERT(first != pos)
1363 Вызывает BOOST_ASSERT(n != 0)
1365 Операция — typedef typename array_destructor<Allocator>::type array_destructor_t;
1366 Объявляет — const std::size_t elems_before = iterator_udistance(first, pos);
1367 Если (elems_before >= n)
1370   Объявляет — F const first_less_n = first - n;
1371   Объявляет — F nxt = ::boost::container::uninitialized_move_alloc_n_source(a, first, n, first_less_n);
1372   Объявляет — array_destructor_t on_exception(first_less_n, first, a);
1374   Записывает в nxt значение boost::container::move(nxt, pos, first)
1376   Вызывает insertion_proxy.copy_n_and_update(a, nxt, n)
1377   Вызывает on_exception.release()
1379 Иначе
1382   Объявляет — F aux = ::boost::container::uninitialized_move_alloc(a, first, pos, first - n);
1383   Объявляет — array_destructor_t on_exception(first -n, aux, a);
1385   Вызывает insertion_proxy.uninitialized_copy_n_and_update(a, aux, std::size_t(n - elems_before))
1386   Вызывает insertion_proxy.copy_n_and_update(a, first, elems_before)
1387   Вызывает on_exception.release()
```

<a id="sym-1630183"></a>

## boost::container::expand_forward_and_insert_nonempty_middle_alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/copy_move_algo.hpp, строка 1398 · function

```
dtl::enable_if_c<dtl::is_single_value_proxy<InsertionProxy>::value,void>::type boost::container::expand_forward_and_insert_nonempty_middle_alloc(Allocator & a,F pos,F last,std::size_t const,InsertionProxy insertion_proxy)
```

AST · строки 1398–1416

```
1405 Вызывает BOOST_ASSERT(last != pos)
1407 Операция — typedef typename value_destructor<Allocator>::type value_destructor_t;
1408 Объявляет — F last_m_n = last;
1408 Операция — --last_m_n
1409 Вызывает allocator_traits<Allocator>::construct(a, boost::movelib::iterator_to_raw_pointer(last), boost::move(*last_m_n))
1410 Объявляет — value_destructor_t on_exception(a, boost::movelib::iterator_to_raw_pointer(last));
1412 Вызывает boost::container::move_backward(pos, last_m_n, last)
1414 Вызывает insertion_proxy.copy_n_and_update(a, pos, 1)
1415 Вызывает on_exception.release()
```

<a id="sym-1630184"></a>

## boost::container::expand_forward_and_insert_nonempty_middle_alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/copy_move_algo.hpp, строка 1424 · function

```
dtl::disable_if_c<dtl::is_single_value_proxy<InsertionProxy>::value,void>::type boost::container::expand_forward_and_insert_nonempty_middle_alloc(Allocator & a,F pos,F last,std::size_t const n,InsertionProxy insertion_proxy)
```

AST · строки 1424–1459

```
1431 Вызывает BOOST_ASSERT(last != pos)
1432 Вызывает BOOST_ASSERT(n != 0)
1434 Операция — typedef typename array_destructor<Allocator>::type array_destructor_t;
1435 Объявляет — const std::size_t elems_after = iterator_udistance(pos, last);
1436 Если (elems_after >= n)
1439   Объявляет — F const last_m_n = last - n;
1440   Объявляет — F const nxt = ::boost::container::uninitialized_move_alloc_n(a, last_m_n, n, last);
1441   Объявляет — array_destructor_t on_exception(last, nxt, a);
1443   Вызывает boost::container::move_backward(pos, last_m_n, last)
1445   Вызывает insertion_proxy.copy_n_and_update(a, pos, n)
1446   Вызывает on_exception.release()
1448 Иначе
1451   Объявляет — F new_last = ::boost::container::uninitialized_move_alloc(a, pos, last, pos + n);
1452   Объявляет — array_destructor_t on_exception(pos + n, new_last, a);
1454   Вызывает insertion_proxy.copy_n_and_update(a, pos, elems_after)
1456   Вызывает insertion_proxy.uninitialized_copy_n_and_update(a, last, std::size_t(n - elems_after))
1457   Вызывает on_exception.release()
```

<a id="sym-1630185"></a>

## boost::container::expand_forward_and_insert_alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/copy_move_algo.hpp, строка 1466 · function

```
void boost::container::expand_forward_and_insert_alloc(Allocator & a,F pos,F last,std::size_t const n,InsertionProxy insertion_proxy)
```

AST с фрагментами · строки 1466–1485

```
1473 Если (last == pos)
1474   Вызывает insertion_proxy.uninitialized_copy_n_and_update(a, last, n)
1476 Иначе
1477   Объявляет — const bool single_value = dtl::is_single_value_proxy<InsertionProxy>::value;
1478   Вызывает BOOST_IF_CONSTEXPR(!single_value)
1479   Если (BOOST_UNLIKELY(!n))
1480     Завершает вызов без значения
1483   Вызывает expand_forward_and_insert_nonempty_middle_alloc(a, pos, last, n, insertion_proxy)
```

<a id="sym-1630186"></a>

## boost::container::expand_backward_forward_and_insert_alloc_move_backward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/copy_move_algo.hpp, строка 1488 · function

```
void boost::container::expand_backward_forward_and_insert_alloc_move_backward(B const old_start,std::size_t const old_size,B const new_start,B const pos,std::size_t const n,InsertionProxy insertion_proxy,Allocator & a)
```

AST с фрагментами · строки 1488–1781

```
1497 Операция — typedef std::size_t size_type;
1498 Операция — typedef typename allocator_traits<Allocator>::value_type value_type;
1499 Объявляет — BOOST_STATIC_CONSTEXPR bool trivial_dctr_after_move = has_trivial_destructor_after_move<value_type>::value;
1500 Объявляет — BOOST_STATIC_CONSTEXPR bool trivial_dctr = dtl::is_trivially_destructible<value_type>::value;
1502 Операция — typedef typename dtl::if_c <trivial_dctr , dtl::null_scoped_destructor_n<Allocator, B> , dtl::scoped_destructor_n<Allocator, B> >::type array_destructor_t;
1509 Объявляет — B old_finish = make_iterator_uadvance(old_start, old_size);
1512 Объявляет — const size_type elemsbefore = static_cast<size_type>(iterator_udistance(old_start, pos));
1513 Объявляет — const size_type raw_before = static_cast<size_type>(iterator_udistance(new_start, old_start));
1514 Объявляет — const size_type before_plus_new = size_type(elemsbefore + n);
1517 Если (raw_before >= before_plus_new)
1520   Объявляет — array_destructor_t old_values_destroyer(old_start, a, old_size);
1529   Объявляет — B const new_elem_pos = ::boost::container::uninitialized_move_alloc(a, old_start, pos, new_start);
1530   Объявляет — array_destructor_t new_values_destroyer(new_start, a, elemsbefore);
1531   Вызывает insertion_proxy.uninitialized_copy_n_and_update(a, new_elem_pos, n)
1532   Вызывает new_values_destroyer.set_size(before_plus_new)
1533   Объявляет — const size_type new_size = size_type(old_size + n);
1536   Если (raw_before >= new_size)
1548     Если (before_plus_new != new_size)
1549       Объявляет — B new_start_end(make_iterator_uadvance(new_start, before_plus_new));
1550       Вызывает ::boost::container::uninitialized_move_alloc(a, pos, old_finish, new_start_end)
1553     Вызывает new_values_destroyer.release()
1557     Если (trivial_dctr_after_move)
1558       Вызывает old_values_destroyer.release()
1561   Иначе
1574     Вызывает BOOST_IF_CONSTEXPR(!trivial_dctr)
1577     Объявляет — const size_type raw_gap = raw_before - before_plus_new;
1578     Объявляет — B new_start_plus(make_iterator_uadvance(new_start, before_plus_new));
1579     Вызывает ::boost::container::uninitialized_move_alloc_n(a, pos, raw_gap, new_start_plus)
1580     Вызывает new_values_destroyer.release()
1581     Вызывает old_values_destroyer.increment_size_backwards(raw_before)
1583     Объявляет — B remaining_pos(make_iterator_uadvance(pos, raw_gap));
1584     Записывает в remaining_pos значение ::boost::container::move_forward_overlapping(remaining_pos, old_finish, old_start)
1585     Операция — (void)remaining_pos
1587     Если (!trivial_dctr_after_move)
1588       Вызывает boost::container::destroy_alloc(a, remaining_pos, old_finish)
1591     Операция — else { //If trivial destructor, we can uninitialized copy + copy in a single uninitialized copy ::boost::container::uninitialized_move_alloc_n (a, pos, static_cast<size_type>(old_finish - pos), make_iterator_uadvance(new_start, before_plus_new))
1595   Вызывает old_values_destroyer.release()
```

<a id="sym-1630187"></a>

## boost::container::expand_backward_forward_and_insert_alloc_move_forward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/copy_move_algo.hpp, строка 1788 · function

```
void boost::container::expand_backward_forward_and_insert_alloc_move_forward(B const old_start,std::size_t const old_size,B const new_start,B const pos,std::size_t const n,InsertionProxy insertion_proxy,Allocator & a)
```

AST с фрагментами · строки 1788–1959

```
1797 Операция — typedef std::size_t size_type;
1798 Операция — typedef typename allocator_traits<Allocator>::value_type value_type;
1799 Объявляет — BOOST_STATIC_CONSTEXPR bool trivial_dctr_after_move = has_trivial_destructor_after_move<value_type>::value;
1800 Объявляет — BOOST_STATIC_CONSTEXPR bool trivial_dctr = dtl::is_trivially_destructible<value_type>::value;
1802 Операция — typedef typename dtl::if_c <trivial_dctr , dtl::null_scoped_destructor_n<Allocator, B> , dtl::scoped_destructor_n<Allocator, B> >::type array_destructor_t;
1810 Объявляет — B const old_finish = make_iterator_uadvance(old_start, old_size);
1811 Объявляет — const size_type new_size = size_type(old_size + n);
1812 Объявляет — B const new_finish = make_iterator_uadvance(new_start, new_size);
1816 Объявляет — const size_type elemsafter = static_cast<size_type>(iterator_udistance(pos, old_finish));
1817 Объявляет — const size_type raw_after = static_cast<size_type>(iterator_udistance(old_finish, new_finish));
1819 Объявляет — const size_type after_plus_new = size_type(elemsafter + n);
1822 Если (raw_after >= after_plus_new)
1825   Объявляет — array_destructor_t old_values_destroyer(old_start, a, old_size);
1834   Объявляет — B new_elem_pos = new_finish - after_plus_new;
1835   Вызывает insertion_proxy.uninitialized_copy_n_and_update(a, new_elem_pos, n)
1836   Объявляет — array_destructor_t new_values_destroyer(new_elem_pos, a, n);
1837   Вызывает ::boost::container::uninitialized_move_alloc(a, pos, old_finish, new_elem_pos+n)
1838   Вызывает new_values_destroyer.set_size(after_plus_new)
1842   Если (raw_after >= new_size)
1854     Вызывает ::boost::container::uninitialized_move_alloc(a, old_start, pos, new_start)
1856     Вызывает new_values_destroyer.release()
1860     Если (trivial_dctr_after_move)
1861       Вызывает old_values_destroyer.release()
1864   Иначе
1877     Объявляет — const size_type raw_gap = raw_after - after_plus_new;
1878     Объявляет — B const pre_pos_raw = pos - raw_gap;
1879     Вызывает ::boost::container::uninitialized_move_alloc_n(a, pre_pos_raw, raw_gap, old_finish)
1880     Вызывает new_values_destroyer.release()
1881     Вызывает old_values_destroyer.increment_size(raw_after)
1883     Вызывает BOOST_ASSERT(old_start != old_finish)
1884     Вызывает boost::container::move_backward_overlapping(old_start, pre_pos_raw, old_finish)
1885     Вызывает old_values_destroyer.release()
1886     Если (!trivial_dctr_after_move)
1887       Вызывает boost::container::destroy_alloc(a, old_start, new_start)
1891 Иначе
1894   Объявляет — array_destructor_t old_values_destroyer(old_start, a, old_size);
1898   Если (raw_after > elemsafter)
1908     Объявляет — B p = new_finish - elemsafter;
1909     Вызывает ::boost::container::uninitialized_move_alloc(a, pos, old_finish, p)
1910     Объявляет — array_destructor_t new_values_destroyer(p, a, elemsafter);
1912     Объявляет — const size_type mid_n = size_type(raw_after - elemsafter);
1913     Объявляет — const size_type rest_new = size_type(n - mid_n);
1914     Объявляет — B new_rng_start = old_finish - rest_new;
1915     Вызывает insertion_proxy.copy_n_and_update(a, new_rng_start, rest_new)
1916     Вызывает insertion_proxy.uninitialized_copy_n_and_update(a, old_finish, mid_n)
1917     Вызывает new_values_destroyer.release()
1918     Вызывает old_values_destroyer.increment_size_backwards(raw_after)
1920     Записывает в p значение ::boost::container::move_backward_overlapping(old_start, pos, new_rng_start)
1924     Вызывает old_values_destroyer.release()
1925     Если (!trivial_dctr_after_move)
1926       Вызывает boost::container::destroy_alloc(a, old_start, p)
1929   Иначе
1939     Объявляет — const B old_end_pivot = old_finish - raw_after;
1940     Вызывает ::boost::container::uninitialized_move_alloc_n(a, old_end_pivot, raw_after, old_finish)
1942     Вызывает old_values_destroyer.increment_size_backwards(raw_after)
1945     Объявляет — B const new_end_pos = ::boost::container::move_backward_overlapping(pos, old_end_pivot, old_finish);
1946     Объявляет — B const new_beg_pos = new_end_pos - n;
1949     Вызывает insertion_proxy.copy_n_and_update(a, new_beg_pos, n)
1950     Объявляет — B const p = ::boost::container::move_backward_overlapping(old_start, pos, new_beg_pos);
1951     Вызывает old_values_destroyer.release()
1953     Если (!trivial_dctr_after_move)
1954       Операция — (void)p
1955       Вызывает boost::container::destroy_alloc(a, old_start, p)
```

<a id="sym-1630188"></a>

## boost::container::expand_backward_forward_and_insert_alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/copy_move_algo.hpp, строка 1962 · function

```
void boost::container::expand_backward_forward_and_insert_alloc(R const old_start,std::size_t const old_size,R const new_start,R const pos,std::size_t const n,InsertionProxy insertion_proxy,Allocator & a)
```

AST · строки 1962–1977

```
1971 Если (new_start < old_start)
1972   Вызывает expand_backward_forward_and_insert_alloc_move_backward(old_start, old_size, new_start, pos, n, insertion_proxy, a)
1974 Иначе
1975   Вызывает expand_backward_forward_and_insert_alloc_move_forward(old_start, old_size, new_start, pos, n, insertion_proxy, a)
```

<a id="sym-1630189"></a>

## boost::container::dtl::scoped_deallocator::priv_deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 48 · function

```
void boost::container::dtl::scoped_deallocator::priv_deallocate(version_1)
```

Передаёт управление m_alloc.deallocate с аргументами m_ptr, 1. Сам вызов записан как отдельная инструкция.

AST · строки 48–49

```
49 Вызывает m_alloc.deallocate(m_ptr, 1)
```

<a id="sym-1630190"></a>

## boost::container::dtl::scoped_deallocator::priv_deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 51 · function

```
void boost::container::dtl::scoped_deallocator::priv_deallocate(version_2)
```

Передаёт управление m_alloc.deallocate_one с аргументами m_ptr. Сам вызов записан как отдельная инструкция.

AST · строки 51–52

```
52 Вызывает m_alloc.deallocate_one(m_ptr)
```

<a id="sym-1630191"></a>

## boost::container::dtl::scoped_deallocator::scoped_deallocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 61 · function

```
boost::container::dtl::scoped_deallocator::scoped_deallocator(pointer p,Allocator & a)
```

AST · строки 61–63

```
62 Инициализирует — : m_ptr(p), m_alloc(a)
63 Пустое тело функции.
```

<a id="sym-1630192"></a>

## boost::container::dtl::scoped_deallocator::~scoped_deallocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 65 · function

```
boost::container::dtl::scoped_deallocator::~scoped_deallocator()
```

AST · строки 65–66

```
66 Если (m_ptr)
66   Вызывает priv_deallocate(alloc_version())
```

<a id="sym-1630193"></a>

## boost::container::dtl::scoped_deallocator::scoped_deallocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 68 · function

```
boost::container::dtl::scoped_deallocator::scoped_deallocator(BOOST_RV_REF (scoped_deallocator)o)
```

Передаёт управление o.release без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 68–70

```
70 Вызывает o.release()
```

<a id="sym-1630194"></a>

## boost::container::dtl::scoped_deallocator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 72 · function

```
pointer boost::container::dtl::scoped_deallocator::get() const
```

AST · строки 72–73

```
73 Возвращает m_ptr
```

<a id="sym-1630195"></a>

## boost::container::dtl::scoped_deallocator::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 75 · function

```
void boost::container::dtl::scoped_deallocator::set(const pointer & p)
```

Выполняет присваивание m_ptr из p. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 75–76

```
76 Записывает в m_ptr значение p
```

<a id="sym-1630196"></a>

## boost::container::dtl::scoped_deallocator::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 78 · function

```
void boost::container::dtl::scoped_deallocator::release()
```

Выполняет присваивание m_ptr из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 78–79

```
79 Записывает в m_ptr значение 0
```

<a id="sym-1630197"></a>

## boost::container::dtl::null_scoped_deallocator::null_scoped_deallocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 88 · function

```
boost::container::dtl::null_scoped_deallocator::null_scoped_deallocator(pointer,Allocator &,std::size_t)
```

AST · строки 88–89

```
89 Пустое тело функции.
```

<a id="sym-1630198"></a>

## boost::container::dtl::null_scoped_deallocator::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 91 · function

```
void boost::container::dtl::null_scoped_deallocator::release()
```

AST · строки 91–92

```
92 Пустое тело функции.
```

<a id="sym-1630199"></a>

## boost::container::dtl::null_scoped_deallocator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 94 · function

```
pointer boost::container::dtl::null_scoped_deallocator::get() const
```

Возвращает результат pointer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–95

```
95 Возвращает pointer()
```

<a id="sym-1630200"></a>

## boost::container::dtl::null_scoped_deallocator::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 97 · function

```
void boost::container::dtl::null_scoped_deallocator::set(const pointer &)
```

AST · строки 97–98

```
98 Пустое тело функции.
```

<a id="sym-1630201"></a>

## boost::container::dtl::scoped_array_deallocator::scoped_array_deallocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 110 · function

```
boost::container::dtl::scoped_array_deallocator::scoped_array_deallocator(pointer p,Allocator & a,std::size_t length)
```

AST · строки 110–111

```
111 Инициализирует — : m_ptr(p), m_alloc(a), m_length(length)
111 Пустое тело функции.
```

<a id="sym-1630202"></a>

## boost::container::dtl::scoped_array_deallocator::~scoped_array_deallocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 113 · function

```
boost::container::dtl::scoped_array_deallocator::~scoped_array_deallocator()
```

AST · строки 113–114

```
114 Если (m_ptr)
114   Вызывает m_alloc.deallocate(m_ptr, size_type(m_length))
```

<a id="sym-1630203"></a>

## boost::container::dtl::scoped_array_deallocator::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 116 · function

```
void boost::container::dtl::scoped_array_deallocator::release()
```

Выполняет присваивание m_ptr из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 116–117

```
117 Записывает в m_ptr значение 0
```

<a id="sym-1630204"></a>

## boost::container::dtl::null_scoped_array_deallocator::null_scoped_array_deallocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 131 · function

```
boost::container::dtl::null_scoped_array_deallocator::null_scoped_array_deallocator(pointer,Allocator &,std::size_t)
```

AST · строки 131–132

```
132 Пустое тело функции.
```

<a id="sym-1630205"></a>

## boost::container::dtl::null_scoped_array_deallocator::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 134 · function

```
void boost::container::dtl::null_scoped_array_deallocator::release()
```

AST · строки 134–135

```
135 Пустое тело функции.
```

<a id="sym-1630206"></a>

## boost::container::dtl::scoped_node_destroy_deallocator::scoped_node_destroy_deallocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 147 · function

```
boost::container::dtl::scoped_node_destroy_deallocator::scoped_node_destroy_deallocator(pointer p,Allocator & a)
```

AST · строки 147–148

```
148 Инициализирует — : m_ptr(p), m_alloc(a)
148 Пустое тело функции.
```

<a id="sym-1630207"></a>

## boost::container::dtl::scoped_node_destroy_deallocator::~scoped_node_destroy_deallocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 150 · function

```
boost::container::dtl::scoped_node_destroy_deallocator::~scoped_node_destroy_deallocator()
```

AST · строки 150–156

```
152 Если (m_ptr)
153   Вызывает boost::movelib::to_raw_pointer(m_ptr)->destructor(m_alloc)
154   Вызывает priv_deallocate(m_ptr, alloc_version())
```

<a id="sym-1630208"></a>

## boost::container::dtl::scoped_node_destroy_deallocator::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 158 · function

```
void boost::container::dtl::scoped_node_destroy_deallocator::release()
```

Выполняет присваивание m_ptr из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 158–159

```
159 Записывает в m_ptr значение 0
```

<a id="sym-1630209"></a>

## boost::container::dtl::scoped_node_destroy_deallocator::priv_deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 163 · function

```
void boost::container::dtl::scoped_node_destroy_deallocator::priv_deallocate(const pointer & p,version_1)
```

Передаёт управление AllocTraits::deallocate с аргументами m_alloc, p, 1. Сам вызов записан как отдельная инструкция.

AST · строки 163–164

```
164 Вызывает AllocTraits::deallocate(m_alloc, p, 1)
```

<a id="sym-1630210"></a>

## boost::container::dtl::scoped_node_destroy_deallocator::priv_deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 166 · function

```
void boost::container::dtl::scoped_node_destroy_deallocator::priv_deallocate(const pointer & p,version_2)
```

Передаёт управление m_alloc.deallocate_one с аргументами p. Сам вызов записан как отдельная инструкция.

AST · строки 166–167

```
167 Вызывает m_alloc.deallocate_one(p)
```

<a id="sym-1630211"></a>

## boost::container::dtl::scoped_destructor_n::scoped_destructor_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 183 · function

```
boost::container::dtl::scoped_destructor_n::scoped_destructor_n(Ptr p,Allocator & a,std::size_t n)
```

AST · строки 183–185

```
184 Инициализирует — : m_p(p), m_n(n), m_a(a)
185 Пустое тело функции.
```

<a id="sym-1630212"></a>

## boost::container::dtl::scoped_destructor_n::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 187 · function

```
void boost::container::dtl::scoped_destructor_n::release()
```

AST · строки 187–188

```
188 Записывает в m_p значение Ptr()
188 Записывает в m_n значение 0
```

<a id="sym-1630213"></a>

## boost::container::dtl::scoped_destructor_n::increment_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 190 · function

```
void boost::container::dtl::scoped_destructor_n::increment_size(std::size_t inc)
```

AST · строки 190–191

```
191 Обновляет m_n операцией += с inc
```

<a id="sym-1630214"></a>

## boost::container::dtl::scoped_destructor_n::increment_size_backwards

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 193 · function

```
void boost::container::dtl::scoped_destructor_n::increment_size_backwards(std::size_t inc)
```

AST · строки 193–194

```
194 Обновляет m_n операцией += с inc
194 Обновляет m_p операцией -= с std::ptrdiff_t(inc)
```

<a id="sym-1630215"></a>

## boost::container::dtl::scoped_destructor_n::shrink_forward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 196 · function

```
void boost::container::dtl::scoped_destructor_n::shrink_forward(std::size_t inc)
```

AST · строки 196–197

```
197 Обновляет m_n операцией -= с inc
197 Обновляет m_p операцией += с std::ptrdiff_t(inc)
```

<a id="sym-1630216"></a>

## boost::container::dtl::scoped_destructor_n::set_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 199 · function

```
void boost::container::dtl::scoped_destructor_n::set_size(std::size_t sz)
```

Выполняет присваивание m_n из sz. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 199–200

```
200 Записывает в m_n значение sz
```

<a id="sym-1630217"></a>

## boost::container::dtl::scoped_destructor_n::~scoped_destructor_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 202 · function

```
boost::container::dtl::scoped_destructor_n::~scoped_destructor_n()
```

AST · строки 202–212

```
204 Если (m_n)
205   Объявляет — value_type *raw_ptr = boost::movelib::iterator_to_raw_pointer(m_p);
206   Тело цикла — do
207     Операция — --m_n
208     Вызывает AllocTraits::destroy(m_a, raw_ptr)
209     Операция — ++raw_ptr
206   Условие продолжения — (m_n)
```

<a id="sym-1630218"></a>

## boost::container::dtl::null_scoped_destructor_n::null_scoped_destructor_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 228 · function

```
boost::container::dtl::null_scoped_destructor_n::null_scoped_destructor_n(Ptr,Allocator &,std::size_t)
```

AST · строки 228–229

```
229 Пустое тело функции.
```

<a id="sym-1630219"></a>

## boost::container::dtl::null_scoped_destructor_n::increment_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 231 · function

```
void boost::container::dtl::null_scoped_destructor_n::increment_size(std::size_t)
```

AST · строки 231–232

```
232 Пустое тело функции.
```

<a id="sym-1630220"></a>

## boost::container::dtl::null_scoped_destructor_n::increment_size_backwards

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 234 · function

```
void boost::container::dtl::null_scoped_destructor_n::increment_size_backwards(std::size_t)
```

AST · строки 234–235

```
235 Пустое тело функции.
```

<a id="sym-1630221"></a>

## boost::container::dtl::null_scoped_destructor_n::set_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 237 · function

```
void boost::container::dtl::null_scoped_destructor_n::set_size(std::size_t)
```

AST · строки 237–238

```
238 Пустое тело функции.
```

<a id="sym-1630222"></a>

## boost::container::dtl::null_scoped_destructor_n::shrink_forward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 240 · function

```
void boost::container::dtl::null_scoped_destructor_n::shrink_forward(std::size_t)
```

AST · строки 240–241

```
241 Пустое тело функции.
```

<a id="sym-1630223"></a>

## boost::container::dtl::null_scoped_destructor_n::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 243 · function

```
void boost::container::dtl::null_scoped_destructor_n::release()
```

AST · строки 243–244

```
244 Пустое тело функции.
```

<a id="sym-1630224"></a>

## boost::container::dtl::scoped_destructor_range::scoped_destructor_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 257 · function

```
boost::container::dtl::scoped_destructor_range::scoped_destructor_range(pointer p,pointer e,Allocator & a)
```

AST · строки 257–259

```
258 Инициализирует — : m_p(p), m_e(e), m_a(a)
259 Пустое тело функции.
```

<a id="sym-1630225"></a>

## boost::container::dtl::scoped_destructor_range::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 261 · function

```
void boost::container::dtl::scoped_destructor_range::release()
```

AST · строки 261–262

```
262 Записывает в m_p значение pointer()
262 Записывает в m_e значение pointer()
```

<a id="sym-1630226"></a>

## boost::container::dtl::scoped_destructor_range::set_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 264 · function

```
void boost::container::dtl::scoped_destructor_range::set_end(pointer e)
```

Выполняет присваивание m_e из e. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 264–265

```
265 Записывает в m_e значение e
```

<a id="sym-1630227"></a>

## boost::container::dtl::scoped_destructor_range::set_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 267 · function

```
void boost::container::dtl::scoped_destructor_range::set_begin(pointer b)
```

Выполняет присваивание m_p из b. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 267–268

```
268 Записывает в m_p значение b
```

<a id="sym-1630228"></a>

## boost::container::dtl::scoped_destructor_range::set_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 270 · function

```
void boost::container::dtl::scoped_destructor_range::set_range(pointer b,pointer e)
```

AST · строки 270–271

```
271 Записывает в m_p значение b
271 Записывает в m_e значение e
```

<a id="sym-1630229"></a>

## boost::container::dtl::scoped_destructor_range::~scoped_destructor_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 273 · function

```
boost::container::dtl::scoped_destructor_range::~scoped_destructor_range()
```

AST · строки 273–280

```
275 Цикл с условием — while(m_p != m_e)
276   Объявляет — value_type *raw_ptr = boost::movelib::to_raw_pointer(m_p);
277   Вызывает AllocTraits::destroy(m_a, raw_ptr)
278   Операция — ++m_p
```

<a id="sym-1630230"></a>

## boost::container::dtl::null_scoped_destructor_range::null_scoped_destructor_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 296 · function

```
boost::container::dtl::null_scoped_destructor_range::null_scoped_destructor_range(pointer,pointer,Allocator &)
```

AST · строки 296–297

```
297 Пустое тело функции.
```

<a id="sym-1630231"></a>

## boost::container::dtl::null_scoped_destructor_range::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 299 · function

```
void boost::container::dtl::null_scoped_destructor_range::release()
```

AST · строки 299–300

```
300 Пустое тело функции.
```

<a id="sym-1630232"></a>

## boost::container::dtl::null_scoped_destructor_range::set_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 302 · function

```
void boost::container::dtl::null_scoped_destructor_range::set_end(pointer)
```

AST · строки 302–303

```
303 Пустое тело функции.
```

<a id="sym-1630233"></a>

## boost::container::dtl::null_scoped_destructor_range::set_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 305 · function

```
void boost::container::dtl::null_scoped_destructor_range::set_begin(pointer)
```

AST · строки 305–306

```
306 Пустое тело функции.
```

<a id="sym-1630234"></a>

## boost::container::dtl::null_scoped_destructor_range::set_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 308 · function

```
void boost::container::dtl::null_scoped_destructor_range::set_range(pointer,pointer)
```

AST · строки 308–309

```
309 Пустое тело функции.
```

<a id="sym-1630235"></a>

## boost::container::dtl::scoped_destructor::scoped_destructor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 319 · function

```
boost::container::dtl::scoped_destructor::scoped_destructor(Allocator & a,value_type * pv)
```

AST · строки 319–321

```
320 Инициализирует — : pv_(pv), a_(a)
321 Пустое тело функции.
```

<a id="sym-1630236"></a>

## boost::container::dtl::scoped_destructor::~scoped_destructor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 323 · function

```
boost::container::dtl::scoped_destructor::~scoped_destructor()
```

AST · строки 323–328

```
325 Если (pv_)
326   Вызывает AllocTraits::destroy(a_, pv_)
```

<a id="sym-1630237"></a>

## boost::container::dtl::scoped_destructor::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 330 · function

```
void boost::container::dtl::scoped_destructor::release()
```

Выполняет присваивание pv_ из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 330–331

```
331 Записывает в pv_ значение 0
```

<a id="sym-1630238"></a>

## boost::container::dtl::scoped_destructor::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 334 · function

```
void boost::container::dtl::scoped_destructor::set(value_type * ptr)
```

Выполняет присваивание pv_ из ptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 334–334

```
334 Записывает в pv_ значение ptr
```

<a id="sym-1630239"></a>

## boost::container::dtl::scoped_destructor::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 336 · function

```
value_type * boost::container::dtl::scoped_destructor::get() const
```

AST · строки 336–336

```
336 Возвращает pv_
```

<a id="sym-1630240"></a>

## boost::container::dtl::null_scoped_destructor::null_scoped_destructor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 349 · function

```
boost::container::dtl::null_scoped_destructor::null_scoped_destructor(Allocator &,value_type *)
```

AST · строки 349–350

```
350 Пустое тело функции.
```

<a id="sym-1630241"></a>

## boost::container::dtl::null_scoped_destructor::~null_scoped_destructor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 352 · function

```
boost::container::dtl::null_scoped_destructor::~null_scoped_destructor()
```

AST · строки 352–353

```
353 Пустое тело функции.
```

<a id="sym-1630242"></a>

## boost::container::dtl::null_scoped_destructor::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 355 · function

```
void boost::container::dtl::null_scoped_destructor::release()
```

AST · строки 355–356

```
356 Пустое тело функции.
```

<a id="sym-1630243"></a>

## boost::container::dtl::null_scoped_destructor::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 358 · function

```
void boost::container::dtl::null_scoped_destructor::set(value_type *)
```

AST · строки 358–358

```
358 Пустое тело функции.
```

<a id="sym-1630244"></a>

## boost::container::dtl::null_scoped_destructor::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 360 · function

```
value_type * boost::container::dtl::null_scoped_destructor::get() const
```

AST · строки 360–360

```
360 Возвращает 0
```

<a id="sym-1630245"></a>

## boost::container::dtl::value_destructor::value_destructor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 371 · function

```
boost::container::dtl::value_destructor::value_destructor(Allocator & a,value_type & rv)
```

AST · строки 371–373

```
372 Инициализирует — : rv_(rv), a_(a)
373 Пустое тело функции.
```

<a id="sym-1630246"></a>

## boost::container::dtl::value_destructor::~value_destructor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 375 · function

```
boost::container::dtl::value_destructor::~value_destructor()
```

Передаёт управление AllocTraits::destroy с аргументами a_, &rv_. Сам вызов записан как отдельная инструкция.

AST · строки 375–378

```
377 Вызывает AllocTraits::destroy(a_, &rv_)
```

<a id="sym-1630247"></a>

## boost::container::dtl::allocator_node_destroyer::priv_deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 399 · function

```
void boost::container::dtl::allocator_node_destroyer::priv_deallocate(const pointer & p,version_1)
```

Передаёт управление AllocTraits::deallocate с аргументами a_,p, 1. Сам вызов записан как отдельная инструкция.

AST · строки 399–400

```
400 Вызывает AllocTraits::deallocate(a_,p, 1)
```

<a id="sym-1630248"></a>

## boost::container::dtl::allocator_node_destroyer::priv_deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 402 · function

```
void boost::container::dtl::allocator_node_destroyer::priv_deallocate(const pointer & p,version_2)
```

Передаёт управление a_.deallocate_one с аргументами p. Сам вызов записан как отдельная инструкция.

AST · строки 402–403

```
403 Вызывает a_.deallocate_one(p)
```

<a id="sym-1630249"></a>

## boost::container::dtl::allocator_node_destroyer::allocator_node_destroyer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 406 · function

```
boost::container::dtl::allocator_node_destroyer::allocator_node_destroyer(Allocator & a)
```

AST · строки 406–408

```
407 Инициализирует — : a_(a)
408 Пустое тело функции.
```

<a id="sym-1630250"></a>

## boost::container::dtl::allocator_node_destroyer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 410 · function

```
void boost::container::dtl::allocator_node_destroyer::operator ()(const pointer & p)
```

AST · строки 410–414

```
412 Вызывает boost::movelib::to_raw_pointer(p)->destructor(a_)
413 Вызывает this->priv_deallocate(p, alloc_version())
```

<a id="sym-1630251"></a>

## boost::container::dtl::scoped_node_destructor::scoped_node_destructor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 423 · function

```
boost::container::dtl::scoped_node_destructor::scoped_node_destructor(Allocator & a,value_type * pv)
```

AST · строки 423–425

```
424 Инициализирует — : pv_(pv), a_(a)
425 Пустое тело функции.
```

<a id="sym-1630252"></a>

## boost::container::dtl::scoped_node_destructor::~scoped_node_destructor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 427 · function

```
boost::container::dtl::scoped_node_destructor::~scoped_node_destructor()
```

AST · строки 427–432

```
429 Если (pv_)
430   Вызывает pv_->destructor(a_)
```

<a id="sym-1630253"></a>

## boost::container::dtl::scoped_node_destructor::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 434 · function

```
void boost::container::dtl::scoped_node_destructor::release()
```

Выполняет присваивание pv_ из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 434–435

```
435 Записывает в pv_ значение 0
```

<a id="sym-1630254"></a>

## boost::container::dtl::scoped_node_destructor::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 438 · function

```
void boost::container::dtl::scoped_node_destructor::set(value_type * ptr)
```

Выполняет присваивание pv_ из ptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 438–438

```
438 Записывает в pv_ значение ptr
```

<a id="sym-1630255"></a>

## boost::container::dtl::scoped_node_destructor::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 440 · function

```
value_type * boost::container::dtl::scoped_node_destructor::get() const
```

AST · строки 440–440

```
440 Возвращает pv_
```

<a id="sym-1630256"></a>

## boost::container::dtl::allocator_node_destroyer_and_chain_builder::allocator_node_destroyer_and_chain_builder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 460 · function

```
boost::container::dtl::allocator_node_destroyer_and_chain_builder::allocator_node_destroyer_and_chain_builder(Allocator & a,multiallocation_chain & c)
```

AST · строки 460–462

```
461 Инициализирует — : a_(a), c_(c)
462 Пустое тело функции.
```

<a id="sym-1630257"></a>

## boost::container::dtl::allocator_node_destroyer_and_chain_builder::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 464 · function

```
void boost::container::dtl::allocator_node_destroyer_and_chain_builder::operator ()(const typename Allocator::pointer & p)
```

AST · строки 464–468

```
466 Вызывает boost::movelib::to_raw_pointer(p)->destructor(a_)
467 Вызывает c_.push_back(p)
```

<a id="sym-1630258"></a>

## boost::container::dtl::allocator_multialloc_chain_node_deallocator::allocator_multialloc_chain_node_deallocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 483 · function

```
boost::container::dtl::allocator_multialloc_chain_node_deallocator::allocator_multialloc_chain_node_deallocator(Allocator & a)
```

AST · строки 483–485

```
484 Инициализирует — : a_(a), c_()
485 Пустое тело функции.
```

<a id="sym-1630259"></a>

## boost::container::dtl::allocator_multialloc_chain_node_deallocator::get_chain_builder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 487 · function

```
chain_builder boost::container::dtl::allocator_multialloc_chain_node_deallocator::get_chain_builder()
```

Возвращает результат chain_builder с аргументами a_, c_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 487–488

```
488 Возвращает chain_builder(a_, c_)
```

<a id="sym-1630260"></a>

## boost::container::dtl::allocator_multialloc_chain_node_deallocator::~allocator_multialloc_chain_node_deallocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/destroyers.hpp, строка 490 · function

```
boost::container::dtl::allocator_multialloc_chain_node_deallocator::~allocator_multialloc_chain_node_deallocator()
```

Передаёт управление a_.deallocate_individual с аргументами c_. Сам вызов записан как отдельная инструкция.

AST · строки 490–493

```
492 Вызывает a_.deallocate_individual(c_)
```

<a id="sym-1630261"></a>

## boost::container::dtl::is_constructible::X

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/dispatch_uses_allocator.hpp, строка 60 · prototype

```
decltype(,true_type ()) test (int) boost::container::dtl::is_constructible::X(boost::move_detail::declval<Args> ()...)
```

[Одноимённые определения макроса](macros.md#macro-2047)

<a id="sym-1630262"></a>

## boost::container::dtl::is_constructible::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/dispatch_uses_allocator.hpp, строка 63 · prototype

```
no_type boost::container::dtl::is_constructible::test(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1630263"></a>

## boost::container::dtl::dispatch_uses_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/dispatch_uses_allocator.hpp, строка 117 · function

```
boost::container::dtl::dispatch_uses_allocator(ConstructAlloc & construct_alloc,BOOST_FWD_REF (ArgAlloc)arg_alloc,T * p,BOOST_FWD_REF (Args)...args)
```

AST · строки 117–122

```
120 Операция — (void)arg_alloc
121 Вызывает allocator_traits<ConstructAlloc>::construct(construct_alloc, p, ::boost::forward<Args>(args)...)
```

<a id="sym-1630264"></a>

## boost::container::dtl::dispatch_uses_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/dispatch_uses_allocator.hpp, строка 135 · function

```
boost::container::dtl::dispatch_uses_allocator(ConstructAlloc & construct_alloc,BOOST_FWD_REF (ArgAlloc)arg_alloc,T * p,BOOST_FWD_REF (Args)...args)
```

AST · строки 135–141

```
138 Вызывает allocator_traits<ConstructAlloc>::construct ( construct_alloc, p, allocator_arg , ::boost::forward<ArgAlloc>(arg_alloc), ::boost::forward<Args>(args)...)
```

<a id="sym-1630265"></a>

## boost::container::dtl::dispatch_uses_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/dispatch_uses_allocator.hpp, строка 154 · function

```
boost::container::dtl::dispatch_uses_allocator(ConstructAlloc & construct_alloc,BOOST_FWD_REF (ArgAlloc)arg_alloc,T * p,BOOST_FWD_REF (Args)...args)
```

AST · строки 154–159

```
157 Вызывает allocator_traits<ConstructAlloc>::construct (construct_alloc, p, ::boost::forward<Args>(args)..., ::boost::forward<ArgAlloc>(arg_alloc))
```

<a id="sym-1630266"></a>

## boost::container::dtl::BOOST_MOVE_ITERATE_0TO9

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/dispatch_uses_allocator.hpp, строка 195 · function

```
BOOST_CONTAINER_SCOPED_ALLOCATOR_DISPATCH_USES_ALLOCATOR_CODE boost::container::dtl::BOOST_MOVE_ITERATE_0TO9(BOOST_CONTAINER_SCOPED_ALLOCATOR_DISPATCH_USES_ALLOCATOR_CODE)
```

Границы Ctags с фрагментами · строки 195–237

```
228 Вызывает dispatch_uses_allocator(construct_alloc, arg_alloc, dtl::addressof(p->first))
229 Операция — BOOST_CONTAINER_TRY{ dispatch_uses_allocator(construct_alloc, arg_alloc, dtl::addressof(p->second))
```

<a id="sym-1630267"></a>

## boost::container::dtl::BOOST_CONTAINER_DOC1ST

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/dispatch_uses_allocator.hpp, строка 243 · function

```
boost::container::dtl::BOOST_CONTAINER_DOC1ST(void,typename dtl::enable_if<dtl::is_pair<Pair> BOOST_MOVE_I void>::type)
```

AST с фрагментами · строки 243–258

```
249 Вызывает dispatch_uses_allocator(construct_alloc, arg_alloc, dtl::addressof(p->first), ::boost::forward<U>(x))
250 Операция — BOOST_CONTAINER_TRY{ dispatch_uses_allocator(construct_alloc, arg_alloc, dtl::addressof(p->second), ::boost::forward<V>(y))
```

<a id="sym-1630268"></a>

## boost::container::dtl::BOOST_CONTAINER_DOC1ST

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/dispatch_uses_allocator.hpp, строка 263 · function

```
boost::container::dtl::BOOST_CONTAINER_DOC1ST(void,typename dtl::enable_if<dtl::is_pair<Pair> BOOST_MOVE_I void>::type)
```

Передаёт управление dispatch_uses_allocator с аргументами construct_alloc, arg_alloc, p, x.first, x.second. Сам вызов записан как отдельная инструкция.

AST · строки 263–268

```
268 Вызывает dispatch_uses_allocator(construct_alloc, arg_alloc, p, x.first, x.second)
```

<a id="sym-1630269"></a>

## boost::container::dtl::dispatch_uses_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/dispatch_uses_allocator.hpp, строка 277 · function

```
dtl::enable_if_and<void,dtl::is_pair<Pair>,dtl::not_<boost::move_detail::is_reference<Pair2>>>::type boost::container::dtl::dispatch_uses_allocator(ConstructAlloc & construct_alloc,BOOST_FWD_REF (ArgAlloc)arg_alloc,Pair * p,BOOST_RV_REF_BEG Pair2 BOOST_RV_REF_END x)
```

AST · строки 277–281

```
281 Вызывает dispatch_uses_allocator(construct_alloc, arg_alloc, p, ::boost::move(x.first), ::boost::move(x.second))
```

<a id="sym-1630270"></a>

## boost::container::dtl::dispatch_uses_allocator_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/dispatch_uses_allocator.hpp, строка 316 · function

```
BOOST_MOVE_ITER2D_0TOMAX (9,BOOST_DISPATCH_USES_ALLOCATOR_PIECEWISE_CONSTRUCT_BOOST_TUPLE_CODE)void boost::container::dtl::dispatch_uses_allocator_index(ConstructAlloc & construct_alloc,BOOST_FWD_REF (ArgAlloc)arg_alloc,Pair * pair,Tuple<Args1...> & t1,Tuple<Args2...> & t2,index_tuple<Indexes1...>,index_tuple<Indexes2...>)
```

AST с фрагментами · строки 316–329

```
319 Операция — (void)t1
319 Операция — (void)t2
320 Вызывает dispatch_uses_allocator(construct_alloc, arg_alloc, dtl::addressof(pair->first), ::boost::forward<Args1>(get<Indexes1>(t1))...)
321 Операция — BOOST_CONTAINER_TRY{ dispatch_uses_allocator(construct_alloc, arg_alloc, dtl::addressof(pair->second), ::boost::forward<Args2>(get<Indexes2>(t2))...)
```

<a id="sym-1630271"></a>

## boost::container::dtl::dispatch_uses_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/dispatch_uses_allocator.hpp, строка 334 · function

```
dtl::enable_if<dtl::is_pair<Pair>,void>::type boost::container::dtl::dispatch_uses_allocator(ConstructAlloc & construct_alloc,BOOST_FWD_REF (ArgAlloc)arg_alloc,Pair * pair,piecewise_construct_t,Tuple<Args1...> t1,Tuple<Args2...> t2)
```

AST с фрагментами · строки 334–340

```
337 Фрагмент с неоднозначным синтаксисом — (dispatch_uses_allocator_index)( construct_alloc, arg_alloc, pair, t1, t2 , typename build_number_seq<sizeof...(Args1)>::type() , typename build_number_seq<sizeof...(Args2)>::type())
339 Операция — ;
```

<a id="sym-1630272"></a>

## boost::container::dtl::dispatch_uses_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/dispatch_uses_allocator.hpp, строка 415 · function

```
dtl::enable_if<dtl::is_pair<Pair>,void>::type boost::container::dtl::dispatch_uses_allocator(ConstructAlloc & construct_alloc,BOOST_FWD_REF (ArgAlloc)arg_alloc,Pair * p,try_emplace_t,BOOST_FWD_REF (KeyType)k,BOOST_FWD_REF (Args)...args)
```

AST с фрагментами · строки 415–427

```
418 Вызывает dispatch_uses_allocator(construct_alloc, arg_alloc, dtl::addressof(p->first), ::boost::forward<KeyType>(k))
419 Операция — BOOST_CONTAINER_TRY{ dispatch_uses_allocator(construct_alloc, arg_alloc, dtl::addressof(p->second), ::boost::forward<Args>(args)...)
```

<a id="sym-1630273"></a>

## boost::container::dlmalloc_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/dlmalloc.hpp, строка 35 · prototype

```
BOOST_CONTAINER_DECL size_t boost::container::dlmalloc_size(const void * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1630274"></a>

## boost::container::dlmalloc_malloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/dlmalloc.hpp, строка 37 · prototype

```
BOOST_CONTAINER_DECL void * boost::container::dlmalloc_malloc(size_t bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1630275"></a>

## boost::container::dlmalloc_free

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/dlmalloc.hpp, строка 39 · prototype

```
BOOST_CONTAINER_DECL void boost::container::dlmalloc_free(void * mem)
```

Реализация для этой записи пока не установлена.

<a id="sym-1630276"></a>

## boost::container::dlmalloc_memalign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/dlmalloc.hpp, строка 41 · prototype

```
BOOST_CONTAINER_DECL void * boost::container::dlmalloc_memalign(size_t bytes,size_t alignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-1630277"></a>

## boost::container::dlmalloc_multialloc_nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/dlmalloc.hpp, строка 43 · prototype

```
BOOST_CONTAINER_DECL int boost::container::dlmalloc_multialloc_nodes(size_t n_elements,size_t elem_size,size_t contiguous_elements,boost_cont_memchain * pchain)
```

Реализация для этой записи пока не установлена.

<a id="sym-1630278"></a>

## boost::container::dlmalloc_multialloc_arrays

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/dlmalloc.hpp, строка 46 · prototype

```
BOOST_CONTAINER_DECL int boost::container::dlmalloc_multialloc_arrays(size_t n_elements,const size_t * sizes,size_t sizeof_element,size_t contiguous_elements,boost_cont_memchain * pchain)
```

Реализация для этой записи пока не установлена.

<a id="sym-1630279"></a>

## boost::container::dlmalloc_multidealloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/dlmalloc.hpp, строка 49 · prototype

```
BOOST_CONTAINER_DECL void boost::container::dlmalloc_multidealloc(boost_cont_memchain * pchain)
```

Реализация для этой записи пока не установлена.

<a id="sym-1630280"></a>

## boost::container::dlmalloc_footprint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/dlmalloc.hpp, строка 51 · prototype

```
BOOST_CONTAINER_DECL size_t boost::container::dlmalloc_footprint()
```

Реализация для этой записи пока не установлена.

<a id="sym-1630281"></a>

## boost::container::dlmalloc_allocated_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/dlmalloc.hpp, строка 53 · prototype

```
BOOST_CONTAINER_DECL size_t boost::container::dlmalloc_allocated_memory()
```

Реализация для этой записи пока не установлена.

<a id="sym-1630282"></a>

## boost::container::dlmalloc_chunksize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/dlmalloc.hpp, строка 55 · prototype

```
BOOST_CONTAINER_DECL size_t boost::container::dlmalloc_chunksize(const void * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1630283"></a>

## boost::container::dlmalloc_all_deallocated

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/dlmalloc.hpp, строка 57 · prototype

```
BOOST_CONTAINER_DECL int boost::container::dlmalloc_all_deallocated()
```

Реализация для этой записи пока не установлена.

<a id="sym-1630284"></a>

## boost::container::dlmalloc_malloc_stats

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/dlmalloc.hpp, строка 59 · prototype

```
BOOST_CONTAINER_DECL boost_cont_malloc_stats_t boost::container::dlmalloc_malloc_stats()
```

Реализация для этой записи пока не установлена.

<a id="sym-1630285"></a>

## boost::container::dlmalloc_in_use_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/dlmalloc.hpp, строка 61 · prototype

```
BOOST_CONTAINER_DECL size_t boost::container::dlmalloc_in_use_memory()
```

Реализация для этой записи пока не установлена.

<a id="sym-1630286"></a>

## boost::container::dlmalloc_trim

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/dlmalloc.hpp, строка 63 · prototype

```
BOOST_CONTAINER_DECL int boost::container::dlmalloc_trim(size_t pad)
```

Реализация для этой записи пока не установлена.

<a id="sym-1630287"></a>

## boost::container::dlmalloc_mallopt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/dlmalloc.hpp, строка 65 · prototype

```
BOOST_CONTAINER_DECL int boost::container::dlmalloc_mallopt(int parameter_number,int parameter_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1630288"></a>

## boost::container::dlmalloc_grow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/dlmalloc.hpp, строка 67 · prototype

```
BOOST_CONTAINER_DECL int boost::container::dlmalloc_grow(void * oldmem,size_t minbytes,size_t maxbytes,size_t * received)
```

Реализация для этой записи пока не установлена.

<a id="sym-1630289"></a>

## boost::container::dlmalloc_shrink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/dlmalloc.hpp, строка 69 · prototype

```
BOOST_CONTAINER_DECL int boost::container::dlmalloc_shrink(void * oldmem,size_t minbytes,size_t maxbytes,size_t * received,int do_commit)
```

Реализация для этой записи пока не установлена.

<a id="sym-1630290"></a>

## boost::container::dlmalloc_alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/dlmalloc.hpp, строка 71 · prototype

```
BOOST_CONTAINER_DECL void * boost::container::dlmalloc_alloc(size_t minbytes,size_t preferred_bytes,size_t * received_bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1630291"></a>

## boost::container::dlmalloc_malloc_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/dlmalloc.hpp, строка 73 · prototype

```
BOOST_CONTAINER_DECL int boost::container::dlmalloc_malloc_check()
```

Реализация для этой записи пока не установлена.

<a id="sym-1630292"></a>

## boost::container::dlmalloc_allocation_command

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/dlmalloc.hpp, строка 75 · prototype

```
BOOST_CONTAINER_DECL boost_cont_command_ret_t boost::container::dlmalloc_allocation_command(allocation_type command,size_t sizeof_object,size_t limit_objects,size_t preferred_objects,size_t * received_objects,void * reuse_ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1630293"></a>

## boost::container::dlmalloc_mallopt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/dlmalloc.hpp, строка 84 · prototype

```
BOOST_CONTAINER_DECL int boost::container::dlmalloc_mallopt(int param_number,int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1630294"></a>

## boost::container::dlmalloc_sync_create

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/dlmalloc.hpp, строка 86 · prototype

```
BOOST_CONTAINER_DECL void * boost::container::dlmalloc_sync_create()
```

Реализация для этой записи пока не установлена.

<a id="sym-1630295"></a>

## boost::container::dlmalloc_sync_destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/dlmalloc.hpp, строка 88 · prototype

```
BOOST_CONTAINER_DECL void boost::container::dlmalloc_sync_destroy(void * sync)
```

Реализация для этой записи пока не установлена.

<a id="sym-1630296"></a>

## boost::container::dlmalloc_sync_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/dlmalloc.hpp, строка 90 · prototype

```
BOOST_CONTAINER_DECL bool boost::container::dlmalloc_sync_lock(void * sync)
```

Реализация для этой записи пока не установлена.

<a id="sym-1630297"></a>

## boost::container::dlmalloc_sync_unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/dlmalloc.hpp, строка 92 · prototype

```
BOOST_CONTAINER_DECL void boost::container::dlmalloc_sync_unlock(void * sync)
```

Реализация для этой записи пока не установлена.

<a id="sym-1630298"></a>

## boost::container::dlmalloc_global_sync_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/dlmalloc.hpp, строка 94 · prototype

```
BOOST_CONTAINER_DECL bool boost::container::dlmalloc_global_sync_lock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1630299"></a>

## boost::container::dlmalloc_global_sync_unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/dlmalloc.hpp, строка 96 · prototype

```
BOOST_CONTAINER_DECL void boost::container::dlmalloc_global_sync_unlock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1630300"></a>

## boost::container::dtl::BOOST_INTRUSIVE_INSTANTIATE_DEFAULT_TYPE_TMPLT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 131 · function

```
boost::container::dtl::BOOST_INTRUSIVE_INSTANTIATE_DEFAULT_TYPE_TMPLT(stored_allocator_type)
```

Границы Ctags · строки 131–155

```
142 Операция — typedef typename SequenceContainer::value_type value_type;
143 Операция — typedef typename SequenceContainer::size_type size_type;
145 Объявляет — value_type *const braw = boost::movelib::to_raw_pointer(dest.data());
146 Объявляет — value_type *const iraw = boost::movelib::iterator_to_raw_pointer(it);
149 Объявляет — value_type *const eraw = braw + dest.size();
150 Объявляет — size_type dest_unused_storage_size = 0;
151 Объявляет — value_type *const dest_unused_storage_addr = unused_storage<SequenceContainer>::get(dest, dest_unused_storage_size);
153 Вызывает boost::movelib::adaptive_merge (braw, iraw, eraw, comp, dest_unused_storage_addr, dest_unused_storage_size)
```

<a id="sym-1630301"></a>

## boost::container::dtl::flat_tree_container_inplace_merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 158 · function

```
void boost::container::dtl::flat_tree_container_inplace_merge(SequenceContainer & dest,typename SequenceContainer::iterator it,Compare comp,dtl::false_)
```

AST · строки 158–162

```
161 Вызывает boost::movelib::adaptive_merge(dest.begin(), it, dest.end(), comp)
```

<a id="sym-1630302"></a>

## boost::container::dtl::flat_tree_container_inplace_sort_ending

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 170 · function

```
void boost::container::dtl::flat_tree_container_inplace_sort_ending(SequenceContainer & dest,typename SequenceContainer::iterator it,Compare comp,dtl::true_)
```

AST · строки 170–186

```
173 Операция — typedef typename SequenceContainer::value_type value_type;
174 Операция — typedef typename SequenceContainer::size_type size_type;
176 Объявляет — value_type *const iraw = boost::movelib::iterator_to_raw_pointer(it);
179 Объявляет — value_type* const eraw = boost::movelib::to_raw_pointer(dest.data()) + dest.size();
181 Объявляет — size_type dest_unused_storage_size;
182 Объявляет — value_type* const dest_unused_storage_addr = unused_storage<SequenceContainer>::get(dest, dest_unused_storage_size);
184 Вызывает boost::movelib::adaptive_sort (iraw, eraw, comp, dest_unused_storage_addr, dest_unused_storage_size)
```

<a id="sym-1630303"></a>

## boost::container::dtl::flat_tree_container_inplace_sort_ending

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 189 · function

```
void boost::container::dtl::flat_tree_container_inplace_sort_ending(SequenceContainer & dest,typename SequenceContainer::iterator it,Compare comp,dtl::false_)
```

AST · строки 189–193

```
192 Вызывает boost::movelib::adaptive_sort(it, dest.end(), comp)
```

<a id="sym-1630304"></a>

## boost::container::dtl::flat_tree_merge_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 201 · function

```
void boost::container::dtl::flat_tree_merge_equal(SequenceContainer & dest,Iterator first,Iterator last,Compare comp,dtl::true_)
```

Передаёт управление dest.merge с аргументами first, last, comp. Сам вызов записан как отдельная инструкция.

AST · строки 201–205

```
204 Вызывает dest.merge(first, last, comp)
```

<a id="sym-1630305"></a>

## boost::container::dtl::flat_tree_merge_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 208 · function

```
void boost::container::dtl::flat_tree_merge_equal(SequenceContainer & dest,Iterator first,Iterator last,Compare comp,dtl::false_)
```

AST · строки 208–218

```
211 Если (first != last)
212   Операция — typedef typename SequenceContainer::iterator iterator;
213   Объявляет — iterator const it = dest.insert( dest.end(), first, last);
214   Вызывает BOOST_ASSERT((is_sorted)(it, dest.end(), comp))
215   Объявляет — dtl::bool_<is_contiguous_container<SequenceContainer>::value> contiguous_tag;
216   Вызывает (flat_tree_container_inplace_merge)(dest, it, comp, contiguous_tag)
```

<a id="sym-1630306"></a>

## boost::container::dtl::flat_tree_merge_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 226 · function

```
void boost::container::dtl::flat_tree_merge_unique(SequenceContainer & dest,Iterator first,Iterator last,Compare comp,dtl::true_)
```

Передаёт управление dest.merge_unique с аргументами first, last, comp. Сам вызов записан как отдельная инструкция.

AST · строки 226–230

```
229 Вызывает dest.merge_unique(first, last, comp)
```

<a id="sym-1630307"></a>

## boost::container::dtl::flat_tree_merge_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 233 · function

```
void boost::container::dtl::flat_tree_merge_unique(SequenceContainer & dest,Iterator first,Iterator last,Compare comp,dtl::false_)
```

AST · строки 233–250

```
236 Если (first != last)
237   Операция — typedef typename SequenceContainer::iterator iterator;
238   Операция — typedef typename SequenceContainer::size_type size_type;
239   Операция — typedef typename SequenceContainer::difference_type difference_type;
241   Объявляет — size_type const old_sz = dest.size();
242   Объявляет — iterator const first_new = dest.insert(dest.cend(), first, last);
244   Вызывает BOOST_ASSERT((is_sorted)(first_new, dest.end(), comp))
245   Объявляет — iterator e = boost::movelib::inplace_set_unique_difference(first_new, dest.end(), dest.begin(), first_new, comp);
246   Вызывает dest.erase(e, dest.end())
247   Объявляет — dtl::bool_<is_contiguous_container<SequenceContainer>::value> contiguous_tag;
248   Вызывает (flat_tree_container_inplace_merge)(dest, dest.begin() + difference_type(old_sz), comp, contiguous_tag)
```

<a id="sym-1630308"></a>

## boost::container::dtl::flat_tree_index_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 259 · function

```
SequenceContainer::size_type boost::container::dtl::flat_tree_index_of(SequenceContainer & cont,Iterator p,dtl::true_)
```

Возвращает результат cont.index_of с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 259–263

```
262 Возвращает cont.index_of(p)
```

<a id="sym-1630309"></a>

## boost::container::dtl::flat_tree_index_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 267 · function

```
SequenceContainer::size_type boost::container::dtl::flat_tree_index_of(SequenceContainer & cont,Iterator p,dtl::false_)
```

AST · строки 267–272

```
270 Операция — typedef typename SequenceContainer::size_type size_type;
271 Возвращает static_cast<size_type>(p - cont.begin())
```

<a id="sym-1630310"></a>

## boost::container::dtl::flat_tree_nth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 281 · function

```
Iterator boost::container::dtl::flat_tree_nth(SequenceContainer & cont,typename SequenceContainer::size_type n,dtl::true_)
```

Возвращает результат cont.nth с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–285

```
284 Возвращает cont.nth(n)
```

<a id="sym-1630311"></a>

## boost::container::dtl::flat_tree_nth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 289 · function

```
Iterator boost::container::dtl::flat_tree_nth(SequenceContainer & cont,typename SequenceContainer::size_type n,dtl::false_)
```

AST с фрагментами · строки 289–293

```
292 Возвращает cont.begin()+ typename SequenceContainer::difference_type(n)
```

<a id="sym-1630312"></a>

## boost::container::dtl::flat_tree_get_stored_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 302 · function

```
SequenceContainer::stored_allocator_type & boost::container::dtl::flat_tree_get_stored_allocator(SequenceContainer & cont,dtl::true_)
```

Возвращает результат cont.get_stored_allocator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–306

```
305 Возвращает cont.get_stored_allocator()
```

<a id="sym-1630313"></a>

## boost::container::dtl::flat_tree_get_stored_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 310 · function

```
const typename SequenceContainer::stored_allocator_type & boost::container::dtl::flat_tree_get_stored_allocator(const SequenceContainer & cont,dtl::true_)
```

Возвращает результат cont.get_stored_allocator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 310–314

```
313 Возвращает cont.get_stored_allocator()
```

<a id="sym-1630314"></a>

## boost::container::dtl::flat_tree_get_stored_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 318 · function

```
SequenceContainer::allocator_type boost::container::dtl::flat_tree_get_stored_allocator(SequenceContainer & cont,dtl::false_)
```

Возвращает результат cont.get_allocator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 318–322

```
321 Возвращает cont.get_allocator()
```

<a id="sym-1630315"></a>

## boost::container::dtl::flat_tree_sort_contiguous_to_adopt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 330 · function

```
void boost::container::dtl::flat_tree_sort_contiguous_to_adopt(SequenceContainer & tseq,BOOST_RV_REF (SequenceContainer)seq,Compare comp)
```

AST · строки 330–353

```
333 Операция — typedef typename SequenceContainer::value_type value_type;
334 Операция — typedef typename SequenceContainer::size_type size_type;
336 Объявляет — size_type tseq_unused_storage_size, seq_unused_storage_size;
337 Объявляет — value_type* const tseq_unused_storage_addr = unused_storage<SequenceContainer>::get(tseq, tseq_unused_storage_size);
339 Объявляет — value_type* const seq_unused_storage_addr = unused_storage<SequenceContainer>::get(seq, seq_unused_storage_size);
342 Вызывает tseq.clear()
343 Объявляет — const bool use_tseq_storage = tseq_unused_storage_size > seq_unused_storage_size;
345 Объявляет — value_type * const seq_beg = boost::movelib::iterator_to_raw_pointer(seq.data());
347 Вызывает boost::movelib::adaptive_sort ( seq_beg , seq_beg + seq.size() , comp , use_tseq_storage ? tseq_unused_storage_addr : seq_unused_storage_addr , use_tseq_storage ? tseq_unused_storage_size : seq_unused_storage_size)
```

<a id="sym-1630316"></a>

## boost::container::dtl::flat_tree_adopt_sequence_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 356 · function

```
void boost::container::dtl::flat_tree_adopt_sequence_equal(SequenceContainer & tseq,BOOST_RV_REF (SequenceContainer)seq,Compare comp,dtl::true_)
```

AST · строки 356–361

```
359 Вызывает flat_tree_sort_contiguous_to_adopt(tseq, boost::move(seq), comp)
360 Записывает в tseq значение boost::move(seq)
```

<a id="sym-1630317"></a>

## boost::container::dtl::flat_tree_adopt_sequence_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 364 · function

```
void boost::container::dtl::flat_tree_adopt_sequence_equal(SequenceContainer & tseq,BOOST_RV_REF (SequenceContainer)seq,Compare comp,dtl::false_)
```

AST · строки 364–369

```
367 Вызывает boost::movelib::adaptive_sort(seq.begin(), seq.end(), comp)
368 Записывает в tseq значение boost::move(seq)
```

<a id="sym-1630318"></a>

## boost::container::dtl::flat_tree_adopt_sequence_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 377 · function

```
void boost::container::dtl::flat_tree_adopt_sequence_unique(SequenceContainer & tseq,BOOST_RV_REF (SequenceContainer)seq,Compare comp,dtl::true_)
```

AST · строки 377–389

```
380 Операция — typedef typename SequenceContainer::value_type value_type;
381 Объявляет — value_type * const seq_beg = boost::movelib::iterator_to_raw_pointer(seq.data());
382 Вызывает boost::movelib::pdqsort ( seq_beg , seq_beg + seq.size() , comp)
386 Вызывает seq.erase(boost::movelib::unique (seq.begin(), seq.end(), boost::movelib::negate<Compare>(comp)), seq.cend())
388 Записывает в tseq значение boost::move(seq)
```

<a id="sym-1630319"></a>

## boost::container::dtl::flat_tree_adopt_sequence_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 392 · function

```
void boost::container::dtl::flat_tree_adopt_sequence_unique(SequenceContainer & tseq,BOOST_RV_REF (SequenceContainer)seq,Compare comp,dtl::false_)
```

AST · строки 392–399

```
395 Вызывает boost::movelib::pdqsort(seq.begin(), seq.end(), comp)
396 Вызывает seq.erase(boost::movelib::unique (seq.begin(), seq.end(), boost::movelib::negate<Compare>(comp)), seq.cend())
398 Записывает в tseq значение boost::move(seq)
```

<a id="sym-1630320"></a>

## boost::container::dtl::flat_tree_reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 408 · function

```
void boost::container::dtl::flat_tree_reserve(SequenceContainer & tseq,typename SequenceContainer::size_type cap,dtl::true_)
```

Передаёт управление tseq.reserve с аргументами cap. Сам вызов записан как отдельная инструкция.

AST · строки 408–411

```
410 Вызывает tseq.reserve(cap)
```

<a id="sym-1630321"></a>

## boost::container::dtl::flat_tree_reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 415 · function

```
void boost::container::dtl::flat_tree_reserve(SequenceContainer &,typename SequenceContainer::size_type,dtl::false_)
```

AST · строки 415–417

```
416 Пустое тело функции.
```

<a id="sym-1630322"></a>

## boost::container::dtl::flat_tree_capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 426 · function

```
SequenceContainer::size_type boost::container::dtl::flat_tree_capacity(const SequenceContainer & tseq,dtl::true_)
```

Возвращает результат tseq.capacity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 426–429

```
428 Возвращает tseq.capacity()
```

<a id="sym-1630323"></a>

## boost::container::dtl::flat_tree_capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 433 · function

```
SequenceContainer::size_type boost::container::dtl::flat_tree_capacity(const SequenceContainer & tseq,dtl::false_)
```

Возвращает результат tseq.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 433–436

```
435 Возвращает tseq.size()
```

<a id="sym-1630324"></a>

## boost::container::dtl::flat_tree_value_compare::flat_tree_value_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 452 · function

```
boost::container::dtl::flat_tree_value_compare::flat_tree_value_compare()
```

AST · строки 452–454

```
453 Инициализирует — : Compare()
454 Пустое тело функции.
```

<a id="sym-1630325"></a>

## boost::container::dtl::flat_tree_value_compare::flat_tree_value_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 456 · function

```
boost::container::dtl::flat_tree_value_compare::flat_tree_value_compare(const Compare & pred)
```

AST · строки 456–458

```
457 Инициализирует — : Compare(pred)
458 Пустое тело функции.
```

<a id="sym-1630326"></a>

## boost::container::dtl::flat_tree_value_compare::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 460 · function

```
bool boost::container::dtl::flat_tree_value_compare::operator ()(const Value & lhs,const Value & rhs) const
```

AST · строки 460–464

```
462 Объявляет — KeyOfValue key_extract;
463 Возвращает Compare::operator()(key_extract(lhs), key_extract(rhs))
```

<a id="sym-1630327"></a>

## boost::container::dtl::flat_tree_value_compare::get_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 466 · function

```
const Compare & boost::container::dtl::flat_tree_value_compare::get_comp() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 466–467

```
467 Возвращает *this
```

<a id="sym-1630328"></a>

## boost::container::dtl::flat_tree_value_compare::get_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 469 · function

```
Compare & boost::container::dtl::flat_tree_value_compare::get_comp()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 469–470

```
470 Возвращает *this
```

<a id="sym-1630329"></a>

## boost::container::dtl::flat_tree::Data::Data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 523 · function

```
boost::container::dtl::flat_tree::Data::Data()
```

AST · строки 523–525

```
524 Инициализирует — : value_compare(), m_seq()
525 Пустое тело функции.
```

<a id="sym-1630330"></a>

## boost::container::dtl::flat_tree::Data::Data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 527 · function

```
boost::container::dtl::flat_tree::Data::Data(const allocator_t & alloc)
```

AST · строки 527–529

```
528 Инициализирует — : value_compare(), m_seq(alloc)
529 Пустое тело функции.
```

<a id="sym-1630331"></a>

## boost::container::dtl::flat_tree::Data::Data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 531 · function

```
boost::container::dtl::flat_tree::Data::Data(const Compare & comp)
```

AST · строки 531–533

```
532 Инициализирует — : value_compare(comp), m_seq()
533 Пустое тело функции.
```

<a id="sym-1630332"></a>

## boost::container::dtl::flat_tree::Data::Data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 535 · function

```
boost::container::dtl::flat_tree::Data::Data(const Compare & comp,const allocator_t & alloc)
```

AST · строки 535–537

```
536 Инициализирует — : value_compare(comp), m_seq(alloc)
537 Пустое тело функции.
```

<a id="sym-1630333"></a>

## boost::container::dtl::flat_tree::Data::Data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 539 · function

```
boost::container::dtl::flat_tree::Data::Data(const Data & d)
```

AST · строки 539–541

```
540 Инициализирует — : value_compare(static_cast<const value_compare&>(d)), m_seq(d.m_seq)
541 Пустое тело функции.
```

<a id="sym-1630334"></a>

## boost::container::dtl::flat_tree::Data::Data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 543 · function

```
boost::container::dtl::flat_tree::Data::Data(BOOST_RV_REF (Data)d)
```

AST · строки 543–545

```
544 Инициализирует — : value_compare(boost::move(static_cast<value_compare&>(d))), m_seq(boost::move(d.m_seq))
545 Пустое тело функции.
```

<a id="sym-1630335"></a>

## boost::container::dtl::flat_tree::Data::Data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 547 · function

```
boost::container::dtl::flat_tree::Data::Data(const Data & d,const allocator_t & a)
```

AST · строки 547–549

```
548 Инициализирует — : value_compare(static_cast<const value_compare&>(d)), m_seq(d.m_seq, a)
549 Пустое тело функции.
```

<a id="sym-1630336"></a>

## boost::container::dtl::flat_tree::Data::Data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 551 · function

```
boost::container::dtl::flat_tree::Data::Data(BOOST_RV_REF (Data)d,const allocator_t & a)
```

AST · строки 551–553

```
552 Инициализирует — : value_compare(boost::move(static_cast<value_compare&>(d))), m_seq(boost::move(d.m_seq), a)
553 Пустое тело функции.
```

<a id="sym-1630337"></a>

## boost::container::dtl::flat_tree::Data::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 555 · function

```
Data & boost::container::dtl::flat_tree::Data::operator =(BOOST_COPY_ASSIGN_REF (Data)d)
```

Границы Ctags с фрагментами · строки 555–560

```
557 Вызывает this->value_compare::operator=(d)
558 Записывает в m_seq значение d.m_seq
559 Возвращает *this
```

<a id="sym-1630338"></a>

## boost::container::dtl::flat_tree::Data::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 562 · function

```
Data & boost::container::dtl::flat_tree::Data::operator =(BOOST_RV_REF (Data)d)
```

Границы Ctags с фрагментами · строки 562–567

```
564 Вызывает this->value_compare::operator=(boost::move(static_cast<value_compare &>(d))
565 Записывает в m_seq значение boost::move(d.m_seq)
566 Возвращает *this
```

<a id="sym-1630339"></a>

## boost::container::dtl::flat_tree::Data::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 569 · function

```
void boost::container::dtl::flat_tree::Data::swap(Data & d)
```

AST · строки 569–574

```
571 Объявляет — value_compare& mycomp = *this, & othercomp = d;
572 Вызывает boost::adl_move_swap(mycomp, othercomp)
573 Вызывает this->m_seq.swap(d.m_seq)
```

<a id="sym-1630340"></a>

## boost::container::dtl::flat_tree::flat_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 621 · function

```
boost::container::dtl::flat_tree::flat_tree()
```

AST · строки 621–623

```
622 Инициализирует — : m_data()
623 Пустое тело функции.
```

<a id="sym-1630341"></a>

## boost::container::dtl::flat_tree::flat_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 625 · function

```
boost::container::dtl::flat_tree::flat_tree(const Compare & comp)
```

AST · строки 625–627

```
626 Инициализирует — : m_data(comp)
627 Пустое тело функции.
```

<a id="sym-1630342"></a>

## boost::container::dtl::flat_tree::flat_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 629 · function

```
boost::container::dtl::flat_tree::flat_tree(const allocator_type & a)
```

AST · строки 629–631

```
630 Инициализирует — : m_data(a)
631 Пустое тело функции.
```

<a id="sym-1630343"></a>

## boost::container::dtl::flat_tree::flat_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 633 · function

```
boost::container::dtl::flat_tree::flat_tree(const Compare & comp,const allocator_type & a)
```

AST · строки 633–635

```
634 Инициализирует — : m_data(comp, a)
635 Пустое тело функции.
```

<a id="sym-1630344"></a>

## boost::container::dtl::flat_tree::flat_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 637 · function

```
boost::container::dtl::flat_tree::flat_tree(const flat_tree & x)
```

AST · строки 637–639

```
638 Инициализирует — : m_data(x.m_data)
639 Пустое тело функции.
```

<a id="sym-1630345"></a>

## boost::container::dtl::flat_tree::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 642 · function

```
boost::container::dtl::flat_tree::BOOST_NOEXCEPT_IF(boost::container::dtl::is_nothrow_move_constructible<Compare>::value)
```

AST · строки 642–644

```
643 Инициализирует — : m_data(boost::move(x.m_data))
644 Пустое тело функции.
```

<a id="sym-1630346"></a>

## boost::container::dtl::flat_tree::flat_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 646 · function

```
boost::container::dtl::flat_tree::flat_tree(const flat_tree & x,const allocator_type & a)
```

AST · строки 646–648

```
647 Инициализирует — : m_data(x.m_data, a)
648 Пустое тело функции.
```

<a id="sym-1630347"></a>

## boost::container::dtl::flat_tree::flat_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 650 · function

```
boost::container::dtl::flat_tree::flat_tree(BOOST_RV_REF (flat_tree)x,const allocator_type & a)
```

AST · строки 650–652

```
651 Инициализирует — : m_data(boost::move(x.m_data), a)
652 Пустое тело функции.
```

<a id="sym-1630348"></a>

## boost::container::dtl::flat_tree::flat_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 656 · function

```
boost::container::dtl::flat_tree::flat_tree(ordered_range_t,InputIterator first,InputIterator last)
```

AST · строки 656–661

```
657 Инициализирует — : m_data()
659 Вызывает this->m_data.m_seq.insert(this->m_data.m_seq.end(), first, last)
660 Вызывает BOOST_ASSERT((is_sorted)(this->m_data.m_seq.cbegin(), this->m_data.m_seq.cend(), this->priv_value_comp()))
```

<a id="sym-1630349"></a>

## boost::container::dtl::flat_tree::flat_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 665 · function

```
boost::container::dtl::flat_tree::flat_tree(ordered_range_t,InputIterator first,InputIterator last,const Compare & comp)
```

AST · строки 665–670

```
666 Инициализирует — : m_data(comp)
668 Вызывает this->m_data.m_seq.insert(this->m_data.m_seq.end(), first, last)
669 Вызывает BOOST_ASSERT((is_sorted)(this->m_data.m_seq.cbegin(), this->m_data.m_seq.cend(), this->priv_value_comp()))
```

<a id="sym-1630350"></a>

## boost::container::dtl::flat_tree::flat_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 674 · function

```
boost::container::dtl::flat_tree::flat_tree(ordered_range_t,InputIterator first,InputIterator last,const Compare & comp,const allocator_type & a)
```

AST · строки 674–679

```
675 Инициализирует — : m_data(comp, a)
677 Вызывает this->m_data.m_seq.insert(this->m_data.m_seq.end(), first, last)
678 Вызывает BOOST_ASSERT((is_sorted)(this->m_data.m_seq.cbegin(), this->m_data.m_seq.cend(), this->priv_value_comp()))
```

<a id="sym-1630351"></a>

## boost::container::dtl::flat_tree::flat_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 683 · function

```
boost::container::dtl::flat_tree::flat_tree(ordered_unique_range_t,InputIterator first,InputIterator last)
```

AST · строки 683–688

```
684 Инициализирует — : m_data()
686 Вызывает this->m_data.m_seq.insert(this->m_data.m_seq.end(), first, last)
687 Вызывает BOOST_ASSERT((is_sorted_and_unique)(this->m_data.m_seq.cbegin(), this->m_data.m_seq.cend(), this->priv_value_comp()))
```

<a id="sym-1630352"></a>

## boost::container::dtl::flat_tree::flat_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 692 · function

```
boost::container::dtl::flat_tree::flat_tree(ordered_unique_range_t,InputIterator first,InputIterator last,const Compare & comp)
```

AST · строки 692–697

```
693 Инициализирует — : m_data(comp)
695 Вызывает this->m_data.m_seq.insert(this->m_data.m_seq.end(), first, last)
696 Вызывает BOOST_ASSERT((is_sorted_and_unique)(this->m_data.m_seq.cbegin(), this->m_data.m_seq.cend(), this->priv_value_comp()))
```

<a id="sym-1630353"></a>

## boost::container::dtl::flat_tree::flat_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 701 · function

```
boost::container::dtl::flat_tree::flat_tree(ordered_unique_range_t,InputIterator first,InputIterator last,const Compare & comp,const allocator_type & a)
```

AST · строки 701–706

```
702 Инициализирует — : m_data(comp, a)
704 Вызывает this->m_data.m_seq.insert(this->m_data.m_seq.end(), first, last)
705 Вызывает BOOST_ASSERT((is_sorted_and_unique)(this->m_data.m_seq.cbegin(), this->m_data.m_seq.cend(), this->priv_value_comp()))
```

<a id="sym-1630354"></a>

## boost::container::dtl::flat_tree::flat_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 710 · function

```
boost::container::dtl::flat_tree::flat_tree(bool unique_insertion,InputIterator first,InputIterator last)
```

AST · строки 710–714

```
711 Инициализирует — : m_data()
713 Вызывает this->priv_range_insertion_construct(unique_insertion, first, last)
```

<a id="sym-1630355"></a>

## boost::container::dtl::flat_tree::flat_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 718 · function

```
boost::container::dtl::flat_tree::flat_tree(bool unique_insertion,InputIterator first,InputIterator last,const Compare & comp)
```

AST · строки 718–723

```
720 Инициализирует — : m_data(comp)
722 Вызывает this->priv_range_insertion_construct(unique_insertion, first, last)
```

<a id="sym-1630356"></a>

## boost::container::dtl::flat_tree::flat_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 727 · function

```
boost::container::dtl::flat_tree::flat_tree(bool unique_insertion,InputIterator first,InputIterator last,const allocator_type & a)
```

AST · строки 727–732

```
729 Инициализирует — : m_data(a)
731 Вызывает this->priv_range_insertion_construct(unique_insertion, first, last)
```

<a id="sym-1630357"></a>

## boost::container::dtl::flat_tree::flat_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 736 · function

```
boost::container::dtl::flat_tree::flat_tree(bool unique_insertion,InputIterator first,InputIterator last,const Compare & comp,const allocator_type & a)
```

AST · строки 736–741

```
738 Инициализирует — : m_data(comp, a)
740 Вызывает this->priv_range_insertion_construct(unique_insertion, first, last)
```

<a id="sym-1630358"></a>

## boost::container::dtl::flat_tree::~flat_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 743 · function

```
boost::container::dtl::flat_tree::~flat_tree()
```

AST · строки 743–745

```
744 Пустое тело функции.
```

<a id="sym-1630359"></a>

## boost::container::dtl::flat_tree::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 747 · function

```
flat_tree & boost::container::dtl::flat_tree::operator =(BOOST_COPY_ASSIGN_REF (flat_tree)x)
```

Границы Ctags · строки 747–748

```
748 Записывает в m_data значение x.m_data
748 Возвращает *this
```

<a id="sym-1630360"></a>

## boost::container::dtl::flat_tree::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 750 · function

```
flat_tree & boost::container::dtl::flat_tree::operator =(BOOST_RV_REF (flat_tree)x)
```

Границы Ctags · строки 750–754

```
754 Записывает в m_data значение boost::move(x.m_data)
754 Возвращает *this
```

<a id="sym-1630361"></a>

## boost::container::dtl::flat_tree::priv_value_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 756 · function

```
const value_compare & boost::container::dtl::flat_tree::priv_value_comp() const
```

Границы Ctags · строки 756–757

```
757 Возвращает static_cast<const value_compare &>(this->m_data)
```

<a id="sym-1630362"></a>

## boost::container::dtl::flat_tree::priv_value_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 759 · function

```
value_compare & boost::container::dtl::flat_tree::priv_value_comp()
```

Границы Ctags · строки 759–760

```
760 Возвращает static_cast<value_compare &>(this->m_data)
```

<a id="sym-1630363"></a>

## boost::container::dtl::flat_tree::priv_key_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 762 · function

```
const key_compare & boost::container::dtl::flat_tree::priv_key_comp() const
```

Границы Ctags · строки 762–763

```
763 Возвращает this->priv_value_comp().get_comp()
```

<a id="sym-1630364"></a>

## boost::container::dtl::flat_tree::priv_key_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 765 · function

```
key_compare & boost::container::dtl::flat_tree::priv_key_comp()
```

Границы Ctags · строки 765–766

```
766 Возвращает this->priv_value_comp().get_comp()
```

<a id="sym-1630365"></a>

## boost::container::dtl::flat_tree::key_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 776 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD Compare boost::container::dtl::flat_tree::key_comp() const
```

Возвращает результат this->m_data.get_comp без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 776–777

```
777 Возвращает this->m_data.get_comp()
```

<a id="sym-1630366"></a>

## boost::container::dtl::flat_tree::value_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 780 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD value_compare boost::container::dtl::flat_tree::value_comp() const
```

AST · строки 780–781

```
781 Возвращает this->m_data
```

<a id="sym-1630367"></a>

## boost::container::dtl::flat_tree::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 784 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD allocator_type boost::container::dtl::flat_tree::get_allocator() const
```

Возвращает результат this->m_data.m_seq.get_allocator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 784–785

```
785 Возвращает this->m_data.m_seq.get_allocator()
```

<a id="sym-1630368"></a>

## boost::container::dtl::flat_tree::get_stored_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 788 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD get_stored_allocator_const_return_t boost::container::dtl::flat_tree::get_stored_allocator() const
```

AST · строки 788–791

```
790 Возвращает flat_tree_get_stored_allocator(this->m_data.m_seq, dtl::bool_<has_stored_allocator_type>())
```

<a id="sym-1630369"></a>

## boost::container::dtl::flat_tree::get_stored_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 794 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD get_stored_allocator_noconst_return_t boost::container::dtl::flat_tree::get_stored_allocator()
```

AST · строки 794–797

```
796 Возвращает flat_tree_get_stored_allocator(this->m_data.m_seq, dtl::bool_<has_stored_allocator_type>())
```

<a id="sym-1630370"></a>

## boost::container::dtl::flat_tree::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 800 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD iterator boost::container::dtl::flat_tree::begin()
```

Возвращает результат this->m_data.m_seq.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 800–801

```
801 Возвращает this->m_data.m_seq.begin()
```

<a id="sym-1630371"></a>

## boost::container::dtl::flat_tree::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 804 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::dtl::flat_tree::begin() const
```

Возвращает результат this->cbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 804–805

```
805 Возвращает this->cbegin()
```

<a id="sym-1630372"></a>

## boost::container::dtl::flat_tree::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 808 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::dtl::flat_tree::cbegin() const
```

Возвращает результат this->m_data.m_seq.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 808–809

```
809 Возвращает this->m_data.m_seq.begin()
```

<a id="sym-1630373"></a>

## boost::container::dtl::flat_tree::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 812 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD iterator boost::container::dtl::flat_tree::end()
```

Возвращает результат this->m_data.m_seq.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 812–813

```
813 Возвращает this->m_data.m_seq.end()
```

<a id="sym-1630374"></a>

## boost::container::dtl::flat_tree::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 816 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::dtl::flat_tree::end() const
```

Возвращает результат this->cend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 816–817

```
817 Возвращает this->cend()
```

<a id="sym-1630375"></a>

## boost::container::dtl::flat_tree::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 820 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::dtl::flat_tree::cend() const
```

Возвращает результат this->m_data.m_seq.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 820–821

```
821 Возвращает this->m_data.m_seq.end()
```

<a id="sym-1630376"></a>

## boost::container::dtl::flat_tree::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 824 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD reverse_iterator boost::container::dtl::flat_tree::rbegin()
```

AST · строки 824–825

```
825 Возвращает reverse_iterator(this->end())
```

<a id="sym-1630377"></a>

## boost::container::dtl::flat_tree::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 828 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_reverse_iterator boost::container::dtl::flat_tree::rbegin() const
```

Возвращает результат this->crbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 828–829

```
829 Возвращает this->crbegin()
```

<a id="sym-1630378"></a>

## boost::container::dtl::flat_tree::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 832 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_reverse_iterator boost::container::dtl::flat_tree::crbegin() const
```

AST · строки 832–833

```
833 Возвращает const_reverse_iterator(this->cend())
```

<a id="sym-1630379"></a>

## boost::container::dtl::flat_tree::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 836 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD reverse_iterator boost::container::dtl::flat_tree::rend()
```

AST · строки 836–837

```
837 Возвращает reverse_iterator(this->begin())
```

<a id="sym-1630380"></a>

## boost::container::dtl::flat_tree::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 840 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_reverse_iterator boost::container::dtl::flat_tree::rend() const
```

Возвращает результат this->crend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 840–841

```
841 Возвращает this->crend()
```

<a id="sym-1630381"></a>

## boost::container::dtl::flat_tree::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 844 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_reverse_iterator boost::container::dtl::flat_tree::crend() const
```

AST · строки 844–845

```
845 Возвращает const_reverse_iterator(this->cbegin())
```

<a id="sym-1630382"></a>

## boost::container::dtl::flat_tree::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 848 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::dtl::flat_tree::empty() const
```

Возвращает результат this->m_data.m_seq.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 848–849

```
849 Возвращает this->m_data.m_seq.empty()
```

<a id="sym-1630383"></a>

## boost::container::dtl::flat_tree::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 852 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::dtl::flat_tree::size() const
```

Возвращает результат this->m_data.m_seq.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 852–853

```
853 Возвращает this->m_data.m_seq.size()
```

<a id="sym-1630384"></a>

## boost::container::dtl::flat_tree::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 856 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::dtl::flat_tree::max_size() const
```

Возвращает результат this->m_data.m_seq.max_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 856–857

```
857 Возвращает this->m_data.m_seq.max_size()
```

<a id="sym-1630385"></a>

## boost::container::dtl::flat_tree::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 859 · function

```
void boost::container::dtl::flat_tree::swap(flat_tree & other)
```

Передаёт управление this->m_data.swap с аргументами other.m_data. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 859–862

```
862 Вызывает this->m_data.swap(other.m_data)
```

<a id="sym-1630386"></a>

## boost::container::dtl::flat_tree::insert_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 866 · function

```
std::pair<iterator,bool> boost::container::dtl::flat_tree::insert_unique(const value_type & val)
```

AST · строки 866–875

```
868 Объявляет — std::pair<iterator,bool> ret;
869 Объявляет — insert_commit_data data;
870 Записывает в ret.second значение this->priv_insert_unique_prepare(KeyOfValue()(val), data)
871 Записывает в ret.first значение ret.second ? this->priv_insert_commit(data, val) : this->begin() + (data.position - this->cbegin())
874 Возвращает ret
```

<a id="sym-1630387"></a>

## boost::container::dtl::flat_tree::insert_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 877 · function

```
std::pair<iterator,bool> boost::container::dtl::flat_tree::insert_unique(BOOST_RV_REF (value_type)val)
```

AST · строки 877–886

```
879 Объявляет — std::pair<iterator,bool> ret;
880 Объявляет — insert_commit_data data;
881 Записывает в ret.second значение this->priv_insert_unique_prepare(KeyOfValue()(val), data)
882 Записывает в ret.first значение ret.second ? this->priv_insert_commit(data, boost::move(val)) : this->begin() + (data.position - this->cbegin())
885 Возвращает ret
```

<a id="sym-1630388"></a>

## boost::container::dtl::flat_tree::insert_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 888 · function

```
iterator boost::container::dtl::flat_tree::insert_equal(const value_type & val)
```

AST · строки 888–893

```
890 Объявляет — iterator i = this->upper_bound(KeyOfValue()(val));
891 Записывает в i значение this->m_data.m_seq.insert(i, val)
892 Возвращает i
```

<a id="sym-1630389"></a>

## boost::container::dtl::flat_tree::insert_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 895 · function

```
iterator boost::container::dtl::flat_tree::insert_equal(BOOST_RV_REF (value_type)mval)
```

AST · строки 895–900

```
897 Объявляет — iterator i = this->upper_bound(KeyOfValue()(mval));
898 Записывает в i значение this->m_data.m_seq.insert(i, boost::move(mval))
899 Возвращает i
```

<a id="sym-1630390"></a>

## boost::container::dtl::flat_tree::insert_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 902 · function

```
iterator boost::container::dtl::flat_tree::insert_unique(const_iterator hint,const value_type & val)
```

AST · строки 902–910

```
904 Вызывает BOOST_ASSERT(this->priv_in_range_or_end(hint))
905 Объявляет — insert_commit_data data;
906 Возвращает this->priv_insert_unique_prepare(hint, KeyOfValue()(val), data) ? this->priv_insert_commit(data, val) : this->begin() + (data.position - this->cbegin())
```

<a id="sym-1630391"></a>

## boost::container::dtl::flat_tree::insert_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 912 · function

```
iterator boost::container::dtl::flat_tree::insert_unique(const_iterator hint,BOOST_RV_REF (value_type)val)
```

AST · строки 912–920

```
914 Вызывает BOOST_ASSERT(this->priv_in_range_or_end(hint))
915 Объявляет — insert_commit_data data;
916 Возвращает this->priv_insert_unique_prepare(hint, KeyOfValue()(val), data) ? this->priv_insert_commit(data, boost::move(val)) : this->begin() + (data.position - this->cbegin())
```

<a id="sym-1630392"></a>

## boost::container::dtl::flat_tree::insert_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 922 · function

```
iterator boost::container::dtl::flat_tree::insert_equal(const_iterator hint,const value_type & val)
```

AST · строки 922–928

```
924 Вызывает BOOST_ASSERT(this->priv_in_range_or_end(hint))
925 Объявляет — insert_commit_data data;
926 Вызывает this->priv_insert_equal_prepare(hint, val, data)
927 Возвращает this->priv_insert_commit(data, val)
```

<a id="sym-1630393"></a>

## boost::container::dtl::flat_tree::insert_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 930 · function

```
iterator boost::container::dtl::flat_tree::insert_equal(const_iterator hint,BOOST_RV_REF (value_type)mval)
```

AST · строки 930–936

```
932 Вызывает BOOST_ASSERT(this->priv_in_range_or_end(hint))
933 Объявляет — insert_commit_data data;
934 Вызывает this->priv_insert_equal_prepare(hint, mval, data)
935 Возвращает this->priv_insert_commit(data, boost::move(mval))
```

<a id="sym-1630394"></a>

## boost::container::dtl::flat_tree::insert_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 939 · function

```
void boost::container::dtl::flat_tree::insert_unique(InIt first,InIt last)
```

AST · строки 939–963

```
941 Объявляет — dtl::bool_<is_contiguous_container<container_type>::value> contiguous_tag;
942 Объявляет — container_type &seq = this->m_data.m_seq;
943 Объявляет — value_compare &val_cmp = this->priv_value_comp();
946 Объявляет — typename container_type::iterator const it = seq.insert(seq.cend(), first, last);
949 Вызывает boost::movelib::pdqsort(it, seq.end(), val_cmp)
952 Объявляет — typename container_type::iterator const e = boost::movelib::inplace_set_unique_difference (it, seq.end(), seq.begin(), it, val_cmp);
956 Объявляет — const bool remaining = e != it;
957 Вызывает seq.erase(e, seq.cend())
958 Если (remaining)
961   Вызывает (flat_tree_container_inplace_merge)(seq, it, this->priv_value_comp(), contiguous_tag)
```

<a id="sym-1630395"></a>

## boost::container::dtl::flat_tree::insert_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 966 · function

```
void boost::container::dtl::flat_tree::insert_equal(InIt first,InIt last)
```

AST · строки 966–975

```
968 Если (first != last)
969   Объявляет — dtl::bool_<is_contiguous_container<container_type>::value> contiguous_tag;
970   Объявляет — container_type &seq = this->m_data.m_seq;
971   Объявляет — typename container_type::iterator const it = seq.insert(seq.cend(), first, last);
972   Вызывает (flat_tree_container_inplace_sort_ending)(seq, it, this->priv_value_comp(), contiguous_tag)
973   Вызывает (flat_tree_container_inplace_merge) (seq, it, this->priv_value_comp(), contiguous_tag)
```

<a id="sym-1630396"></a>

## boost::container::dtl::flat_tree::insert_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 980 · function

```
void boost::container::dtl::flat_tree::insert_equal(ordered_range_t,InIt first,InIt last)
```

AST · строки 980–985

```
982 Объявляет — const bool value = boost::container::dtl:: has_member_function_callable_with_merge_unique<container_type, InIt, InIt, value_compare>::value;
984 Вызывает (flat_tree_merge_equal)(this->m_data.m_seq, first, last, this->priv_value_comp(), dtl::bool_<value>())
```

<a id="sym-1630397"></a>

## boost::container::dtl::flat_tree::insert_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 988 · function

```
void boost::container::dtl::flat_tree::insert_unique(ordered_unique_range_t,InIt first,InIt last)
```

AST · строки 988–993

```
990 Объявляет — const bool value = boost::container::dtl:: has_member_function_callable_with_merge_unique<container_type, InIt, InIt, value_compare>::value;
992 Вызывает (flat_tree_merge_unique)(this->m_data.m_seq, first, last, this->priv_value_comp(), dtl::bool_<value>())
```

<a id="sym-1630398"></a>

## boost::container::dtl::flat_tree::emplace_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 998 · function

```
std::pair<iterator,bool> boost::container::dtl::flat_tree::emplace_unique(BOOST_FWD_REF (Args)...args)
```

AST · строки 998–1006

```
1000 Объявляет — typename dtl::aligned_storage<sizeof(value_type), dtl::alignment_of<value_type>::value>::type v;
1001 Объявляет — get_stored_allocator_noconst_return_t a = this->get_stored_allocator();
1002 Вызывает stored_allocator_traits::construct(a, (value_type *)(&v), ::boost::forward<Args>(args)... )
1003 Объявляет — value_type *pval = move_detail::launder_cast<value_type *>(&v);
1004 Объявляет — value_destructor<stored_allocator_type, value_type> d(a, *pval);
1005 Возвращает this->insert_unique(::boost::move(*pval))
```

<a id="sym-1630399"></a>

## boost::container::dtl::flat_tree::emplace_hint_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1009 · function

```
iterator boost::container::dtl::flat_tree::emplace_hint_unique(const_iterator hint,BOOST_FWD_REF (Args)...args)
```

AST · строки 1009–1018

```
1012 Объявляет — typename dtl::aligned_storage<sizeof(value_type), dtl::alignment_of<value_type>::value>::type v;
1013 Объявляет — get_stored_allocator_noconst_return_t a = this->get_stored_allocator();
1014 Вызывает stored_allocator_traits::construct(a, (value_type*)(&v), ::boost::forward<Args>(args)... )
1015 Объявляет — value_type *pval = move_detail::launder_cast<value_type *>(&v);
1016 Объявляет — value_destructor<stored_allocator_type, value_type> d(a, *pval);
1017 Возвращает this->insert_unique(hint, ::boost::move(*pval))
```

<a id="sym-1630400"></a>

## boost::container::dtl::flat_tree::emplace_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1021 · function

```
iterator boost::container::dtl::flat_tree::emplace_equal(BOOST_FWD_REF (Args)...args)
```

AST · строки 1021–1029

```
1023 Объявляет — typename dtl::aligned_storage<sizeof(value_type), dtl::alignment_of<value_type>::value>::type v;
1024 Объявляет — get_stored_allocator_noconst_return_t a = this->get_stored_allocator();
1025 Вызывает stored_allocator_traits::construct(a, (value_type*)(&v), ::boost::forward<Args>(args)... )
1026 Объявляет — value_type *pval = move_detail::launder_cast<value_type *>(&v);
1027 Объявляет — value_destructor<stored_allocator_type, value_type> d(a, *pval);
1028 Возвращает this->insert_equal(::boost::move(*pval))
```

<a id="sym-1630401"></a>

## boost::container::dtl::flat_tree::emplace_hint_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1032 · function

```
iterator boost::container::dtl::flat_tree::emplace_hint_equal(const_iterator hint,BOOST_FWD_REF (Args)...args)
```

AST · строки 1032–1041

```
1035 Объявляет — typename dtl::aligned_storage<sizeof(value_type), dtl::alignment_of<value_type>::value>::type v;
1036 Объявляет — get_stored_allocator_noconst_return_t a = this->get_stored_allocator();
1037 Вызывает stored_allocator_traits::construct(a, (value_type*)(&v), ::boost::forward<Args>(args)... )
1038 Объявляет — value_type *pval = move_detail::launder_cast<value_type *>(&v);
1039 Объявляет — value_destructor<stored_allocator_type, value_type> d(a, *pval);
1040 Возвращает this->insert_equal(hint, ::boost::move(*pval))
```

<a id="sym-1630402"></a>

## boost::container::dtl::flat_tree::try_emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1044 · function

```
std::pair<iterator,bool> boost::container::dtl::flat_tree::try_emplace(const_iterator hint,BOOST_FWD_REF (KeyType)key,BOOST_FWD_REF (Args)...args)
```

AST · строки 1044–1061

```
1047 Объявляет — std::pair<iterator,bool> ret;
1048 Объявляет — insert_commit_data data;
1049 Объявляет — const key_type & k = key;
1050 Записывает в ret.second значение hint == const_iterator() ? this->priv_insert_unique_prepare(k, data) : this->priv_insert_unique_prepare(hint, k, data)
1054 Если (!ret.second)
1055   Записывает в ret.first значение this->nth(size_type(data.position - this->cbegin()))
1057 Иначе
1058   Записывает в ret.first значение this->m_data.m_seq.emplace(data.position, try_emplace_t(), ::boost::forward<KeyType>(key), ::boost::forward<Args>(args)...)
1060 Возвращает ret
```

<a id="sym-1630403"></a>

## boost::container::dtl::flat_tree::BOOST_MOVE_ITERATE_0TO7

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1129 · function

```
boost::container::dtl::flat_tree::BOOST_MOVE_ITERATE_0TO7(BOOST_CONTAINER_FLAT_TREE_EMPLACE_CODE)
```

Границы Ctags · строки 1129–1151

```
1137 Объявляет — const key_type& k = key;
1138 Объявляет — std::pair<iterator,bool> ret;
1139 Объявляет — insert_commit_data data;
1140 Записывает в ret.second значение hint == const_iterator() ? this->priv_insert_unique_prepare(k, data) : this->priv_insert_unique_prepare(hint, k, data)
1143 Если (!ret.second)
1144   Записывает в ret.first значение this->nth(size_type(data.position - this->cbegin()))
1145   Записывает в ret.first->second значение boost::forward<M>(obj)
1147 Иначе
1148   Записывает в ret.first значение this->m_data.m_seq.emplace(data.position, boost::forward<KeyType>(key), boost::forward<M>(obj))
1150 Возвращает ret
```

<a id="sym-1630404"></a>

## boost::container::dtl::flat_tree::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1153 · function

```
size_type boost::container::dtl::flat_tree::erase(const key_type & k)
```

AST · строки 1153–1161

```
1155 Объявляет — std::pair<iterator,iterator > itp = this->equal_range(k);
1156 Объявляет — size_type ret = static_cast<size_type>(itp.second-itp.first);
1157 Если (ret)
1158   Вызывает this->m_data.m_seq.erase(itp.first, itp.second)
1160 Возвращает ret
```

<a id="sym-1630405"></a>

## boost::container::dtl::flat_tree::erase_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1163 · function

```
size_type boost::container::dtl::flat_tree::erase_unique(const key_type & k)
```

AST · строки 1163–1170

```
1165 Объявляет — const_iterator i = static_cast<const flat_tree &>(*this).find(k);
1166 Объявляет — size_type ret = static_cast<size_type>(i != this->cend());
1167 Если (ret)
1168   Вызывает this->erase(i)
1169 Возвращает ret
```

<a id="sym-1630406"></a>

## boost::container::dtl::flat_tree::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1178 · function

```
boost::container::dtl::flat_tree::erase(const K & k)
```

AST · строки 1178–1186

```
1180 Объявляет — std::pair<iterator, iterator > itp = this->equal_range(k);
1181 Объявляет — size_type ret = static_cast<size_type>(itp.second - itp.first);
1182 Если (ret)
1183   Вызывает this->m_data.m_seq.erase(itp.first, itp.second)
1185 Возвращает ret
```

<a id="sym-1630407"></a>

## boost::container::dtl::flat_tree::erase_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1194 · function

```
boost::container::dtl::flat_tree::erase_unique(const K & k)
```

AST · строки 1194–1201

```
1196 Объявляет — const_iterator i = static_cast<const flat_tree&>(*this).find(k);
1197 Объявляет — size_type ret = static_cast<size_type>(i != this->cend());
1198 Если (ret)
1199   Вызывает this->erase(i)
1200 Возвращает ret
```

<a id="sym-1630408"></a>

## boost::container::dtl::flat_tree::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1203 · function

```
iterator boost::container::dtl::flat_tree::erase(const_iterator position)
```

Возвращает результат this->m_data.m_seq.erase с аргументами position. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1203–1204

```
1204 Возвращает this->m_data.m_seq.erase(position)
```

<a id="sym-1630409"></a>

## boost::container::dtl::flat_tree::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1206 · function

```
iterator boost::container::dtl::flat_tree::erase(const_iterator first,const_iterator last)
```

Возвращает результат this->m_data.m_seq.erase с аргументами first, last. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1206–1207

```
1207 Возвращает this->m_data.m_seq.erase(first, last)
```

<a id="sym-1630410"></a>

## boost::container::dtl::flat_tree::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1209 · function

```
void boost::container::dtl::flat_tree::clear()
```

Передаёт управление this->m_data.m_seq.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1209–1210

```
1210 Вызывает this->m_data.m_seq.clear()
```

<a id="sym-1630411"></a>

## boost::container::dtl::flat_tree::shrink_to_fit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1218 · function

```
void boost::container::dtl::flat_tree::shrink_to_fit()
```

Передаёт управление this->m_data.m_seq.shrink_to_fit без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1218–1219

```
1219 Вызывает this->m_data.m_seq.shrink_to_fit()
```

<a id="sym-1630412"></a>

## boost::container::dtl::flat_tree::nth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1221 · function

```
iterator boost::container::dtl::flat_tree::nth(size_type n)
```

Границы Ctags · строки 1221–1226

```
1223 Объявляет — const bool value = boost::container::dtl:: has_member_function_callable_with_nth<container_type, size_type>::value;
1225 Возвращает flat_tree_nth<iterator>(this->m_data.m_seq, n, dtl::bool_<value>())
```

<a id="sym-1630413"></a>

## boost::container::dtl::flat_tree::nth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1229 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::dtl::flat_tree::nth(size_type n) const
```

Границы Ctags · строки 1229–1234

```
1231 Объявляет — const bool value = boost::container::dtl:: has_member_function_callable_with_nth<container_type, size_type>::value;
1233 Возвращает flat_tree_nth<const_iterator>(this->m_data.m_seq, n, dtl::bool_<value>())
```

<a id="sym-1630414"></a>

## boost::container::dtl::flat_tree::index_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1237 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::dtl::flat_tree::index_of(iterator p)
```

Границы Ctags · строки 1237–1242

```
1239 Объявляет — const bool value = boost::container::dtl:: has_member_function_callable_with_index_of<container_type, iterator>::value;
1241 Возвращает flat_tree_index_of(this->m_data.m_seq, p, dtl::bool_<value>())
```

<a id="sym-1630415"></a>

## boost::container::dtl::flat_tree::index_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1245 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::dtl::flat_tree::index_of(const_iterator p) const
```

AST · строки 1245–1250

```
1247 Объявляет — const bool value = boost::container::dtl:: has_member_function_callable_with_index_of<container_type, const_iterator>::value;
1249 Возвращает flat_tree_index_of(this->m_data.m_seq, p, dtl::bool_<value>())
```

<a id="sym-1630416"></a>

## boost::container::dtl::flat_tree::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1254 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD iterator boost::container::dtl::flat_tree::find(const key_type & k)
```

AST · строки 1254–1262

```
1256 Объявляет — iterator i = this->lower_bound(k);
1257 Объявляет — iterator end_it = this->end();
1258 Если (i != end_it && this->m_data.get_comp()(k, KeyOfValue()(*i)))
1259   Записывает в i значение end_it
1261 Возвращает i
```

<a id="sym-1630417"></a>

## boost::container::dtl::flat_tree::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1265 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::dtl::flat_tree::find(const key_type & k) const
```

AST · строки 1265–1274

```
1267 Объявляет — const_iterator i = this->lower_bound(k);
1269 Объявляет — const_iterator end_it = this->cend();
1270 Если (i != end_it && this->m_data.get_comp()(k, KeyOfValue()(*i)))
1271   Записывает в i значение end_it
1273 Возвращает i
```

<a id="sym-1630418"></a>

## boost::container::dtl::flat_tree::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1279 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD typename dtl::enable_if_transparent<key_compare,K,iterator>::type boost::container::dtl::flat_tree::find(const K & k)
```

AST · строки 1279–1287

```
1281 Объявляет — iterator i = this->lower_bound(k);
1282 Объявляет — iterator end_it = this->end();
1283 Если (i != end_it && this->m_data.get_comp()(k, KeyOfValue()(*i)))
1284   Записывает в i значение end_it
1286 Возвращает i
```

<a id="sym-1630419"></a>

## boost::container::dtl::flat_tree::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1292 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD typename dtl::enable_if_transparent<key_compare,K,const_iterator>::type boost::container::dtl::flat_tree::find(const K & k) const
```

AST · строки 1292–1301

```
1294 Объявляет — const_iterator i = this->lower_bound(k);
1296 Объявляет — const_iterator end_it = this->cend();
1297 Если (i != end_it && this->m_data.get_comp()(k, KeyOfValue()(*i)))
1298   Записывает в i значение end_it
1300 Возвращает i
```

<a id="sym-1630420"></a>

## boost::container::dtl::flat_tree::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1304 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::dtl::flat_tree::count(const key_type & k) const
```

AST · строки 1304–1309

```
1306 Объявляет — std::pair<const_iterator, const_iterator> p = this->equal_range(k);
1307 Объявляет — size_type n = size_type(p.second - p.first);
1308 Возвращает n
```

<a id="sym-1630421"></a>

## boost::container::dtl::flat_tree::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1314 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD typename dtl::enable_if_transparent<key_compare,K,size_type>::type boost::container::dtl::flat_tree::count(const K & k) const
```

AST · строки 1314–1319

```
1316 Объявляет — std::pair<const_iterator, const_iterator> p = this->equal_range(k);
1317 Объявляет — size_type n = size_type(p.second - p.first);
1318 Возвращает n
```

<a id="sym-1630422"></a>

## boost::container::dtl::flat_tree::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1321 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::dtl::flat_tree::contains(const key_type & x) const
```

AST · строки 1321–1322

```
1322 Возвращает this->find(x) != this->cend()
```

<a id="sym-1630423"></a>

## boost::container::dtl::flat_tree::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1327 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD typename dtl::enable_if_transparent<key_compare,K,bool>::type boost::container::dtl::flat_tree::contains(const K & x) const
```

AST · строки 1327–1328

```
1328 Возвращает this->find(x) != this->cend()
```

<a id="sym-1630424"></a>

## boost::container::dtl::flat_tree::merge_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1331 · function

```
void boost::container::dtl::flat_tree::merge_unique(flat_tree<Value,KeyOfValue,C2,AllocatorOrContainer> & source)
```

AST · строки 1331–1335

```
1333 Вызывает this->insert_unique( boost::make_move_iterator(source.begin()) , boost::make_move_iterator(source.end()))
```

<a id="sym-1630425"></a>

## boost::container::dtl::flat_tree::merge_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1338 · function

```
void boost::container::dtl::flat_tree::merge_equal(flat_tree<Value,KeyOfValue,C2,AllocatorOrContainer> & source)
```

AST · строки 1338–1342

```
1340 Вызывает this->insert_equal( boost::make_move_iterator(source.begin()) , boost::make_move_iterator(source.end()))
```

<a id="sym-1630426"></a>

## boost::container::dtl::flat_tree::merge_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1344 · function

```
void boost::container::dtl::flat_tree::merge_unique(flat_tree & source)
```

AST · строки 1344–1354

```
1346 Объявляет — const bool value = boost::container::dtl:: has_member_function_callable_with_merge_unique<container_type, iterator, iterator, value_compare>::value;
1348 Вызывает (flat_tree_merge_unique) ( this->m_data.m_seq , boost::make_move_iterator(source.m_data.m_seq.begin()) , boost::make_move_iterator(source.m_data.m_seq.end()) , this->priv_value_comp() , dtl::bool_<value>())
```

<a id="sym-1630427"></a>

## boost::container::dtl::flat_tree::merge_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1356 · function

```
void boost::container::dtl::flat_tree::merge_equal(flat_tree & source)
```

AST · строки 1356–1366

```
1358 Объявляет — const bool value = boost::container::dtl:: has_member_function_callable_with_merge<container_type, iterator, iterator, value_compare>::value;
1360 Вызывает (flat_tree_merge_equal) ( this->m_data.m_seq , boost::make_move_iterator(source.m_data.m_seq.begin()) , boost::make_move_iterator(source.m_data.m_seq.end()) , this->priv_value_comp() , dtl::bool_<value>())
```

<a id="sym-1630428"></a>

## boost::container::dtl::flat_tree::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1369 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD iterator boost::container::dtl::flat_tree::lower_bound(const key_type & k)
```

AST · строки 1369–1370

```
1370 Возвращает this->priv_lower_bound(this->begin(), this->end(), k)
```

<a id="sym-1630429"></a>

## boost::container::dtl::flat_tree::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1373 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::dtl::flat_tree::lower_bound(const key_type & k) const
```

AST · строки 1373–1374

```
1374 Возвращает this->priv_lower_bound(this->cbegin(), this->cend(), k)
```

<a id="sym-1630430"></a>

## boost::container::dtl::flat_tree::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1379 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD typename dtl::enable_if_transparent<key_compare,K,iterator>::type boost::container::dtl::flat_tree::lower_bound(const K & k)
```

AST · строки 1379–1380

```
1380 Возвращает this->priv_lower_bound(this->begin(), this->end(), k)
```

<a id="sym-1630431"></a>

## boost::container::dtl::flat_tree::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1385 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD typename dtl::enable_if_transparent<key_compare,K,const_iterator>::type boost::container::dtl::flat_tree::lower_bound(const K & k) const
```

AST · строки 1385–1386

```
1386 Возвращает this->priv_lower_bound(this->cbegin(), this->cend(), k)
```

<a id="sym-1630432"></a>

## boost::container::dtl::flat_tree::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1389 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD iterator boost::container::dtl::flat_tree::upper_bound(const key_type & k)
```

AST · строки 1389–1390

```
1390 Возвращает this->priv_upper_bound(this->begin(), this->end(), k)
```

<a id="sym-1630433"></a>

## boost::container::dtl::flat_tree::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1393 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const_iterator boost::container::dtl::flat_tree::upper_bound(const key_type & k) const
```

AST · строки 1393–1394

```
1394 Возвращает this->priv_upper_bound(this->cbegin(), this->cend(), k)
```

<a id="sym-1630434"></a>

## boost::container::dtl::flat_tree::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1399 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD typename dtl::enable_if_transparent<key_compare,K,iterator>::type boost::container::dtl::flat_tree::upper_bound(const K & k)
```

AST · строки 1399–1400

```
1400 Возвращает this->priv_upper_bound(this->begin(), this->end(), k)
```

<a id="sym-1630435"></a>

## boost::container::dtl::flat_tree::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1405 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD typename dtl::enable_if_transparent<key_compare,K,const_iterator>::type boost::container::dtl::flat_tree::upper_bound(const K & k) const
```

AST · строки 1405–1406

```
1406 Возвращает this->priv_upper_bound(this->cbegin(), this->cend(), k)
```

<a id="sym-1630436"></a>

## boost::container::dtl::flat_tree::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1409 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD std::pair<iterator,iterator> boost::container::dtl::flat_tree::equal_range(const key_type & k)
```

AST · строки 1409–1410

```
1410 Возвращает this->priv_equal_range(this->begin(), this->end(), k)
```

<a id="sym-1630437"></a>

## boost::container::dtl::flat_tree::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1413 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD std::pair<const_iterator,const_iterator> boost::container::dtl::flat_tree::equal_range(const key_type & k) const
```

AST · строки 1413–1414

```
1414 Возвращает this->priv_equal_range(this->cbegin(), this->cend(), k)
```

<a id="sym-1630438"></a>

## boost::container::dtl::flat_tree::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1419 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD typename dtl::enable_if_transparent<key_compare,K,std::pair<iterator,iterator>>::type boost::container::dtl::flat_tree::equal_range(const K & k)
```

AST · строки 1419–1420

```
1420 Возвращает this->priv_equal_range(this->begin(), this->end(), k)
```

<a id="sym-1630439"></a>

## boost::container::dtl::flat_tree::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1425 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD typename dtl::enable_if_transparent<key_compare,K,std::pair<const_iterator,const_iterator>>::type boost::container::dtl::flat_tree::equal_range(const K & k) const
```

AST · строки 1425–1426

```
1426 Возвращает this->priv_equal_range(this->cbegin(), this->cend(), k)
```

<a id="sym-1630440"></a>

## boost::container::dtl::flat_tree::lower_bound_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1430 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD std::pair<iterator,iterator> boost::container::dtl::flat_tree::lower_bound_range(const key_type & k)
```

AST · строки 1430–1431

```
1431 Возвращает this->priv_lower_bound_range(this->begin(), this->end(), k)
```

<a id="sym-1630441"></a>

## boost::container::dtl::flat_tree::lower_bound_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1434 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD std::pair<const_iterator,const_iterator> boost::container::dtl::flat_tree::lower_bound_range(const key_type & k) const
```

AST · строки 1434–1435

```
1435 Возвращает this->priv_lower_bound_range(this->cbegin(), this->cend(), k)
```

<a id="sym-1630442"></a>

## boost::container::dtl::flat_tree::lower_bound_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1440 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD typename dtl::enable_if_transparent<key_compare,K,std::pair<iterator,iterator>>::type boost::container::dtl::flat_tree::lower_bound_range(const K & k)
```

AST · строки 1440–1441

```
1441 Возвращает this->priv_lower_bound_range(this->begin(), this->end(), k)
```

<a id="sym-1630443"></a>

## boost::container::dtl::flat_tree::lower_bound_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1446 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD typename dtl::enable_if_transparent<key_compare,K,std::pair<const_iterator,const_iterator>>::type boost::container::dtl::flat_tree::lower_bound_range(const K & k) const
```

AST · строки 1446–1447

```
1447 Возвращает this->priv_lower_bound_range(this->cbegin(), this->cend(), k)
```

<a id="sym-1630444"></a>

## boost::container::dtl::flat_tree::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1450 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD size_type boost::container::dtl::flat_tree::capacity() const
```

AST · строки 1450–1455

```
1452 Объявляет — const bool value = boost::container::dtl:: has_member_function_callable_with_capacity<container_type>::value;
1454 Возвращает (flat_tree_capacity)(this->m_data.m_seq, dtl::bool_<value>())
```

<a id="sym-1630445"></a>

## boost::container::dtl::flat_tree::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1458 · function

```
void boost::container::dtl::flat_tree::reserve(size_type cnt)
```

AST · строки 1458–1463

```
1460 Объявляет — const bool value = boost::container::dtl:: has_member_function_callable_with_reserve<container_type, size_type>::value;
1462 Вызывает (flat_tree_reserve)(this->m_data.m_seq, cnt, dtl::bool_<value>())
```

<a id="sym-1630446"></a>

## boost::container::dtl::flat_tree::extract_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1466 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD container_type boost::container::dtl::flat_tree::extract_sequence()
```

Возвращает результат boost::move с аргументами m_data.m_seq. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1466–1467

```
1467 Возвращает boost::move(m_data.m_seq)
```

<a id="sym-1630447"></a>

## boost::container::dtl::flat_tree::get_sequence_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1470 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD container_type & boost::container::dtl::flat_tree::get_sequence_ref()
```

Границы Ctags · строки 1470–1471

```
1471 Возвращает m_data.m_seq
```

<a id="sym-1630448"></a>

## boost::container::dtl::flat_tree::get_sequence_cref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1474 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD const container_type & boost::container::dtl::flat_tree::get_sequence_cref() const
```

Границы Ctags · строки 1474–1475

```
1475 Возвращает m_data.m_seq
```

<a id="sym-1630449"></a>

## boost::container::dtl::flat_tree::adopt_sequence_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1477 · function

```
void boost::container::dtl::flat_tree::adopt_sequence_equal(BOOST_RV_REF (container_type)seq)
```

AST · строки 1477–1481

```
1479 Вызывает (flat_tree_adopt_sequence_equal)( m_data.m_seq, boost::move(seq), this->priv_value_comp() , dtl::bool_<is_contiguous_container<container_type>::value>())
```

<a id="sym-1630450"></a>

## boost::container::dtl::flat_tree::adopt_sequence_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1483 · function

```
void boost::container::dtl::flat_tree::adopt_sequence_unique(BOOST_RV_REF (container_type)seq)
```

AST · строки 1483–1487

```
1485 Вызывает (flat_tree_adopt_sequence_unique)(m_data.m_seq, boost::move(seq), this->priv_value_comp() , dtl::bool_<is_contiguous_container<container_type>::value>())
```

<a id="sym-1630451"></a>

## boost::container::dtl::flat_tree::adopt_sequence_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1489 · function

```
void boost::container::dtl::flat_tree::adopt_sequence_equal(ordered_range_t,BOOST_RV_REF (container_type)seq)
```

Границы Ctags · строки 1489–1493

```
1491 Вызывает BOOST_ASSERT((is_sorted)(seq.cbegin(), seq.cend(), this->priv_value_comp()))
1492 Записывает в m_data.m_seq значение boost::move(seq)
```

<a id="sym-1630452"></a>

## boost::container::dtl::flat_tree::adopt_sequence_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1495 · function

```
void boost::container::dtl::flat_tree::adopt_sequence_unique(ordered_unique_range_t,BOOST_RV_REF (container_type)seq)
```

Границы Ctags · строки 1495–1499

```
1497 Вызывает BOOST_ASSERT((is_sorted_and_unique)(seq.cbegin(), seq.cend(), this->priv_value_comp()))
1498 Записывает в m_data.m_seq значение boost::move(seq)
```

<a id="sym-1630453"></a>

## boost::container::dtl::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1502 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::dtl::operator ==(const flat_tree & x,const flat_tree & y)
```

AST · строки 1502–1505

```
1504 Возвращает x.size() == y.size() && ::boost::container::algo_equal(x.begin(), x.end(), y.begin())
```

<a id="sym-1630454"></a>

## boost::container::dtl::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1508 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::dtl::operator <(const flat_tree & x,const flat_tree & y)
```

AST · строки 1508–1511

```
1510 Возвращает ::boost::container::algo_lexicographical_compare(x.begin(), x.end(), y.begin(), y.end())
```

<a id="sym-1630455"></a>

## boost::container::dtl::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1514 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::dtl::operator !=(const flat_tree & x,const flat_tree & y)
```

AST · строки 1514–1515

```
1515 Возвращает !(x == y)
```

<a id="sym-1630456"></a>

## boost::container::dtl::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1518 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::dtl::operator >(const flat_tree & x,const flat_tree & y)
```

Результат определяет оператор < для левого операнда y и правого операнда x.

AST · строки 1518–1519

```
1519 Возвращает y < x
```

<a id="sym-1630457"></a>

## boost::container::dtl::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1522 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::dtl::operator <=(const flat_tree & x,const flat_tree & y)
```

AST · строки 1522–1523

```
1523 Возвращает !(y < x)
```

<a id="sym-1630458"></a>

## boost::container::dtl::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1526 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD bool boost::container::dtl::operator >=(const flat_tree & x,const flat_tree & y)
```

AST · строки 1526–1527

```
1527 Возвращает !(x < y)
```

<a id="sym-1630459"></a>

## boost::container::dtl::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1529 · function

```
void boost::container::dtl::swap(flat_tree & x,flat_tree & y)
```

Передаёт управление x.swap с аргументами y. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1529–1531

```
1531 Вызывает x.swap(y)
```

<a id="sym-1630460"></a>

## boost::container::dtl::flat_tree::priv_range_insertion_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1536 · function

```
void boost::container::dtl::flat_tree::priv_range_insertion_construct(bool unique_insertion,InputIterator first,InputIterator last)
```

AST · строки 1536–1548

```
1542 Если (unique_insertion)
1543   Вызывает this->insert_unique(first, last)
1545 Иначе
1546   Вызывает this->insert_equal (first, last)
```

<a id="sym-1630461"></a>

## boost::container::dtl::flat_tree::priv_in_range_or_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1550 · function

```
bool boost::container::dtl::flat_tree::priv_in_range_or_end(const_iterator pos) const
```

AST · строки 1550–1553

```
1552 Возвращает (this->begin() <= pos) && (pos <= this->end())
```

<a id="sym-1630462"></a>

## boost::container::dtl::flat_tree::priv_insert_equal_prepare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1556 · function

```
void boost::container::dtl::flat_tree::priv_insert_equal_prepare(const_iterator pos,const value_type & val,insert_commit_data & data)
```

AST · строки 1556–1583

```
1568 Объявляет — const value_compare &val_cmp = this->m_data;
1570 Если (pos == this->cend() || !val_cmp(*pos, val))
1571   Если (pos == this->cbegin() || !val_cmp(val, pos[-1]))
1572     Записывает в data.position значение pos
1574   Иначе
1575     Записывает в data.position значение this->priv_upper_bound(this->cbegin(), pos, KeyOfValue()(val))
1579 Иначе
1580   Записывает в data.position значение this->priv_lower_bound(pos, this->cend(), KeyOfValue()(val))
```

<a id="sym-1630463"></a>

## boost::container::dtl::flat_tree::priv_insert_unique_prepare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1585 · function

```
bool boost::container::dtl::flat_tree::priv_insert_unique_prepare(const_iterator b,const_iterator e,const key_type & k,insert_commit_data & commit_data)
```

AST · строки 1585–1591

```
1588 Объявляет — const key_compare &key_cmp = this->priv_key_comp();
1589 Записывает в commit_data.position значение this->priv_lower_bound(b, e, k)
1590 Возвращает commit_data.position == e || key_cmp(k, KeyOfValue()(*commit_data.position))
```

<a id="sym-1630464"></a>

## boost::container::dtl::flat_tree::priv_insert_unique_prepare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1593 · function

```
bool boost::container::dtl::flat_tree::priv_insert_unique_prepare(const key_type & k,insert_commit_data & commit_data)
```

AST · строки 1593–1595

```
1595 Возвращает this->priv_insert_unique_prepare(this->cbegin(), this->cend(), k, commit_data)
```

<a id="sym-1630465"></a>

## boost::container::dtl::flat_tree::priv_insert_unique_prepare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1597 · function

```
bool boost::container::dtl::flat_tree::priv_insert_unique_prepare(const_iterator pos,const key_type & k,insert_commit_data & commit_data)
```

AST · строки 1597–1638

```
1611 Объявляет — const key_compare &key_cmp = this->priv_key_comp();
1612 Объявляет — const const_iterator cend_it = this->cend();
1613 Если (pos == cend_it || key_cmp(k, KeyOfValue()(*pos)))
1614   Объявляет — const const_iterator cbeg = this->cbegin();
1615   Записывает в commit_data.position значение pos
1616   Если (pos == cbeg)
1617     Возвращает true
1619   Объявляет — const_iterator prev(pos);
1620   Операция — --prev
1621   Если (key_cmp(KeyOfValue()(*prev), k))
1622     Возвращает true
1624   Иначе
1624     Если (!key_cmp(k, KeyOfValue()(*prev)))
1625       Записывает в commit_data.position значение prev
1626       Возвращает false
1628     Иначе
1630       Возвращает this->priv_insert_unique_prepare(cbeg, prev, k, commit_data)
1633 Иначе
1636   Возвращает this->priv_insert_unique_prepare(pos, cend_it, k, commit_data)
```

<a id="sym-1630466"></a>

## boost::container::dtl::flat_tree::priv_insert_commit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1641 · function

```
iterator boost::container::dtl::flat_tree::priv_insert_commit(insert_commit_data & commit_data,BOOST_FWD_REF (Convertible)convertible)
```

AST · строки 1641–1647

```
1644 Возвращает this->m_data.m_seq.insert ( commit_data.position , boost::forward<Convertible>(convertible))
```

<a id="sym-1630467"></a>

## boost::container::dtl::flat_tree::priv_lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1650 · function

```
RanIt boost::container::dtl::flat_tree::priv_lower_bound(RanIt first,const RanIt last,const K & key) const
```

AST · строки 1650–1672

```
1653 Объявляет — const Compare &key_cmp = this->m_data.get_comp();
1654 Объявляет — KeyOfValue key_extract;
1655 Объявляет — size_type len = static_cast<size_type>(last - first);
1656 Объявляет — RanIt middle;
1658 Цикл с условием — while (len)
1659   Объявляет — size_type step = len >> 1;
1660   Записывает в middle значение first
1661   Обновляет middle операцией += с difference_type(step)
1663   Если (key_cmp(key_extract(*middle), key))
1664     Записывает в first значение ++middle
1665     Обновляет len операцией -= с step + 1
1667   Иначе
1668     Записывает в len значение step
1671 Возвращает first
```

<a id="sym-1630468"></a>

## boost::container::dtl::flat_tree::priv_upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1675 · function

```
RanIt boost::container::dtl::flat_tree::priv_upper_bound(RanIt first,const RanIt last,const K & key) const
```

AST · строки 1675–1697

```
1678 Объявляет — const Compare &key_cmp = this->m_data.get_comp();
1679 Объявляет — KeyOfValue key_extract;
1680 Объявляет — size_type len = static_cast<size_type>(last - first);
1681 Объявляет — RanIt middle;
1683 Цикл с условием — while (len)
1684   Объявляет — size_type step = len >> 1;
1685   Записывает в middle значение first
1686   Обновляет middle операцией += с difference_type(step)
1688   Если (key_cmp(key, key_extract(*middle)))
1689     Записывает в len значение step
1691   Иначе
1692     Записывает в first значение ++middle
1693     Обновляет len операцией -= с step + 1
1696 Возвращает first
```

<a id="sym-1630469"></a>

## boost::container::dtl::flat_tree::priv_equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1701 · function

```
std::pair<RanIt,RanIt> boost::container::dtl::flat_tree::priv_equal_range(RanIt first,RanIt last,const K & key) const
```

AST · строки 1701–1730

```
1703 Объявляет — const Compare &key_cmp = this->m_data.get_comp();
1704 Объявляет — KeyOfValue key_extract;
1705 Объявляет — size_type len = static_cast<size_type>(last - first);
1706 Объявляет — RanIt middle;
1708 Цикл с условием — while (len)
1709   Объявляет — size_type step = len >> 1;
1710   Записывает в middle значение first
1711   Обновляет middle операцией += с difference_type(step)
1713   Если (key_cmp(key_extract(*middle), key))
1714     Записывает в first значение ++middle
1715     Обновляет len операцией -= с step + 1
1717   Иначе
1717     Если (key_cmp(key, key_extract(*middle)))
1718       Записывает в len значение step
1720     Иначе
1722       Записывает в last значение first
1723       Обновляет last операцией += с difference_type(len)
1724       Объявляет — RanIt const first_ret = this->priv_lower_bound(first, middle, key);
1725       Возвращает std::pair<RanIt, RanIt> ( first_ret, this->priv_upper_bound(++middle, last, key))
1729 Возвращает std::pair<RanIt, RanIt>(first, first)
```

<a id="sym-1630470"></a>

## boost::container::dtl::flat_tree::priv_lower_bound_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/flat_tree.hpp, строка 1733 · function

```
std::pair<RanIt,RanIt> boost::container::dtl::flat_tree::priv_lower_bound_range(RanIt first,RanIt last,const K & k) const
```

AST · строки 1733–1742

```
1735 Объявляет — const Compare &key_cmp = this->m_data.get_comp();
1736 Объявляет — KeyOfValue key_extract;
1737 Объявляет — RanIt lb(this->priv_lower_bound(first, last, k)), ub(lb);
1738 Если (lb != last && !key_cmp(k, key_extract(*lb)))
1739   Операция — ++ub
1741 Возвращает std::pair<RanIt, RanIt>(lb, ub)
```

<a id="sym-1630471"></a>

## boost::container::detail::null_construction_guard::null_construction_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/guards_dended.hpp, строка 38 · function

```
boost::container::detail::null_construction_guard::null_construction_guard(Args &&...)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-1630472"></a>

## boost::container::detail::null_construction_guard::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/guards_dended.hpp, строка 51 · function

```
void boost::container::detail::null_construction_guard::release()
```

AST · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-1630473"></a>

## boost::container::detail::null_construction_guard::extend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/guards_dended.hpp, строка 52 · function

```
void boost::container::detail::null_construction_guard::extend()
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-1630474"></a>

## boost::container::detail::construction_guard::construction_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/guards_dended.hpp, строка 64 · function

```
boost::container::detail::construction_guard::construction_guard()
```

AST · строки 64–68

```
65 Инициализирует — : _alloc_ptr() , _elem_count() , _allocator()
68 Пустое тело функции.
```

<a id="sym-1630475"></a>

## boost::container::detail::construction_guard::construction_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/guards_dended.hpp, строка 70 · function

```
boost::container::detail::construction_guard::construction_guard(pointer alloc_ptr,Allocator & allocator)
```

AST · строки 70–74

```
71 Инициализирует — :_alloc_ptr(alloc_ptr) , _elem_count(0) , _allocator(&allocator)
74 Пустое тело функции.
```

<a id="sym-1630476"></a>

## boost::container::detail::construction_guard::construction_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/guards_dended.hpp, строка 76 · function

```
boost::container::detail::construction_guard::construction_guard(BOOST_RV_REF (construction_guard)rhs)
```

Выполняет присваивание rhs._elem_count из 0. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 76–82

```
81 Записывает в rhs._elem_count значение 0
```

<a id="sym-1630477"></a>

## boost::container::detail::construction_guard::~construction_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/guards_dended.hpp, строка 84 · function

```
boost::container::detail::construction_guard::~construction_guard()
```

AST · строки 84–90

```
86 Цикл с условием — while (_elem_count)
87   Операция — --_elem_count
88   Вызывает boost::container::allocator_traits<Allocator>::destroy(*_allocator, _alloc_ptr++)
```

<a id="sym-1630478"></a>

## boost::container::detail::construction_guard::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/guards_dended.hpp, строка 92 · function

```
void boost::container::detail::construction_guard::release()
```

Выполняет присваивание _elem_count из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 92–95

```
94 Записывает в _elem_count значение 0
```

<a id="sym-1630479"></a>

## boost::container::detail::construction_guard::extend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/guards_dended.hpp, строка 97 · function

```
void boost::container::detail::construction_guard::extend()
```

AST · строки 97–100

```
99 Операция — ++_elem_count
```

<a id="sym-1630480"></a>

## boost::container::detail::nand_construction_guard::nand_construction_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/guards_dended.hpp, строка 128 · function

```
boost::container::detail::nand_construction_guard::nand_construction_guard()
```

AST · строки 128–132

```
129 Инициализирует — : _src() , _dst() , _dst_released(false)
132 Пустое тело функции.
```

<a id="sym-1630481"></a>

## boost::container::detail::nand_construction_guard::nand_construction_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/guards_dended.hpp, строка 134 · function

```
boost::container::detail::nand_construction_guard::nand_construction_guard(pointer src,Allocator & src_alloc,pointer dst,Allocator & dst_alloc)
```

AST · строки 134–139

```
136 Инициализирует — :_src(src, src_alloc), _dst(dst, dst_alloc), _dst_released(false)
139 Пустое тело функции.
```

<a id="sym-1630482"></a>

## boost::container::detail::nand_construction_guard::extend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/guards_dended.hpp, строка 141 · function

```
void boost::container::detail::nand_construction_guard::extend()
```

AST · строки 141–145

```
143 Вызывает _src.extend()
144 Вызывает _dst.extend()
```

<a id="sym-1630483"></a>

## boost::container::detail::nand_construction_guard::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/guards_dended.hpp, строка 147 · function

```
void boost::container::detail::nand_construction_guard::release()
```

AST · строки 147–151

```
149 Вызывает _dst.release()
150 Записывает в _dst_released значение true
```

<a id="sym-1630484"></a>

## boost::container::detail::nand_construction_guard::~nand_construction_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/guards_dended.hpp, строка 153 · function

```
boost::container::detail::nand_construction_guard::~nand_construction_guard()
```

AST · строки 153–156

```
155 Если (! _dst_released)
155   Вызывает _src.release()
```

<a id="sym-1630485"></a>

## boost::container::detail::allocation_guard::allocation_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/guards_dended.hpp, строка 169 · function

```
boost::container::detail::allocation_guard::allocation_guard(pointer alloc_ptr,size_type alloc_size,Allocator & allocator)
```

AST · строки 169–173

```
170 Инициализирует — :_alloc_ptr(alloc_ptr), _alloc_size(alloc_size), _allocator(allocator)
173 Пустое тело функции.
```

<a id="sym-1630486"></a>

## boost::container::detail::allocation_guard::~allocation_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/guards_dended.hpp, строка 175 · function

```
boost::container::detail::allocation_guard::~allocation_guard()
```

AST · строки 175–181

```
177 Если (_alloc_ptr)
179   Вызывает boost::container::allocator_traits<Allocator>::deallocate(_allocator, _alloc_ptr, _alloc_size)
```

<a id="sym-1630487"></a>

## boost::container::detail::allocation_guard::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/guards_dended.hpp, строка 183 · function

```
void boost::container::detail::allocation_guard::release()
```

Выполняет присваивание _alloc_ptr из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 183–186

```
185 Записывает в _alloc_ptr значение 0
```

<a id="sym-1630488"></a>

## boost::container::dtl::unused_storage::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/is_contiguous_container.hpp, строка 67 · function

```
Container::value_type * boost::container::dtl::unused_storage::get(Container & c,typename Container::size_type & s)
```

Возвращает результат c.unused_storage с аргументами s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–68

```
68 Возвращает c.unused_storage(s)
```

<a id="sym-1630489"></a>

## boost::container::dtl::unused_storage::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/is_contiguous_container.hpp, строка 75 · function

```
Container::value_type * boost::container::dtl::unused_storage::get(Container &,typename Container::size_type & s)
```

AST · строки 75–79

```
77 Записывает в s значение 0
78 Возвращает 0
```

<a id="sym-1630490"></a>

## boost::container::dtl::is_sorted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/is_sorted.hpp, строка 26 · function

```
bool boost::container::dtl::is_sorted(ForwardIterator first,ForwardIterator last,Pred pred)
```

AST · строки 26–37

```
28 Если (first != last)
29   Объявляет — ForwardIterator next = first;
30   Цикл с условием — while (++next != last)
31     Если (pred(*next, *first))
32       Возвращает false
33     Операция — ++first
36 Возвращает true
```

<a id="sym-1630491"></a>

## boost::container::dtl::is_sorted_and_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/is_sorted.hpp, строка 40 · function

```
bool boost::container::dtl::is_sorted_and_unique(ForwardIterator first,ForwardIterator last,Pred pred)
```

AST · строки 40–51

```
42 Если (first != last)
43   Объявляет — ForwardIterator next = first;
44   Цикл с условием — while (++next != last)
45     Если (!pred(*first, *next))
46       Возвращает false
47     Операция — ++first
50 Возвращает true
```

<a id="sym-1630492"></a>

## boost::container::back_emplacer::back_emplacer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterator.hpp, строка 60 · function

```
boost::container::back_emplacer::back_emplacer(Container & x)
```

AST · строки 60–62

```
61 Инициализирует — : container(x)
62 Пустое тело функции.
```

<a id="sym-1630493"></a>

## boost::container::back_emplacer::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterator.hpp, строка 65 · function

```
back_emplacer & boost::container::back_emplacer::operator =(BOOST_FWD_REF (U)value)
```

Границы Ctags · строки 65–69

```
67 Вызывает container.emplace_back(boost::forward<U>(value))
68 Возвращает *this
```

<a id="sym-1630494"></a>

## boost::container::back_emplacer::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterator.hpp, строка 70 · function

```
back_emplacer & boost::container::back_emplacer::operator *()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 70–70

```
70 Возвращает *this
```

<a id="sym-1630495"></a>

## boost::container::back_emplacer::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterator.hpp, строка 71 · function

```
back_emplacer & boost::container::back_emplacer::operator ++()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 71–71

```
71 Возвращает *this
```

<a id="sym-1630496"></a>

## boost::container::back_emplacer::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterator.hpp, строка 72 · function

```
back_emplacer & boost::container::back_emplacer::operator ++(int)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 72–72

```
72 Возвращает *this
```

<a id="sym-1630497"></a>

## boost::container::constant_iterator::constant_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 51 · function

```
boost::container::constant_iterator::constant_iterator(const T & ref,std::size_t range_size)
```

AST · строки 51–52

```
52 Инициализирует — : m_ptr(&ref), m_num(range_size)
52 Пустое тело функции.
```

<a id="sym-1630498"></a>

## boost::container::constant_iterator::constant_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 55 · function

```
boost::container::constant_iterator::constant_iterator()
```

AST · строки 55–56

```
56 Инициализирует — : m_ptr(0), m_num(0)
56 Пустое тело функции.
```

<a id="sym-1630499"></a>

## boost::container::constant_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 58 · function

```
constant_iterator & boost::container::constant_iterator::operator ++()
```

Границы Ctags · строки 58–59

```
59 Вызывает increment()
59 Возвращает *this
```

<a id="sym-1630500"></a>

## boost::container::constant_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 61 · function

```
constant_iterator boost::container::constant_iterator::operator ++(int)
```

AST · строки 61–66

```
63 Объявляет — constant_iterator result (*this);
64 Вызывает increment()
65 Возвращает result
```

<a id="sym-1630501"></a>

## boost::container::constant_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 68 · function

```
constant_iterator & boost::container::constant_iterator::operator --()
```

Границы Ctags · строки 68–69

```
69 Вызывает decrement()
69 Возвращает *this
```

<a id="sym-1630502"></a>

## boost::container::constant_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 71 · function

```
constant_iterator boost::container::constant_iterator::operator --(int)
```

AST · строки 71–76

```
73 Объявляет — constant_iterator result (*this);
74 Вызывает decrement()
75 Возвращает result
```

<a id="sym-1630503"></a>

## boost::container::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 78 · function

```
bool boost::container::operator ==(const constant_iterator & i,const constant_iterator & i2)
```

Возвращает результат i.equal с аргументами i2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–79

```
79 Возвращает i.equal(i2)
```

<a id="sym-1630504"></a>

## boost::container::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 81 · function

```
bool boost::container::operator !=(const constant_iterator & i,const constant_iterator & i2)
```

AST · строки 81–82

```
82 Возвращает !(i == i2)
```

<a id="sym-1630505"></a>

## boost::container::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 84 · function

```
bool boost::container::operator <(const constant_iterator & i,const constant_iterator & i2)
```

Возвращает результат i.less с аргументами i2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–85

```
85 Возвращает i.less(i2)
```

<a id="sym-1630506"></a>

## boost::container::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 87 · function

```
bool boost::container::operator >(const constant_iterator & i,const constant_iterator & i2)
```

Результат определяет оператор < для левого операнда i2 и правого операнда i.

AST · строки 87–88

```
88 Возвращает i2 < i
```

<a id="sym-1630507"></a>

## boost::container::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 90 · function

```
bool boost::container::operator <=(const constant_iterator & i,const constant_iterator & i2)
```

AST · строки 90–91

```
91 Возвращает !(i > i2)
```

<a id="sym-1630508"></a>

## boost::container::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 93 · function

```
bool boost::container::operator >=(const constant_iterator & i,const constant_iterator & i2)
```

AST · строки 93–94

```
94 Возвращает !(i < i2)
```

<a id="sym-1630509"></a>

## boost::container::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 96 · function

```
std::ptrdiff_t boost::container::operator -(const constant_iterator & i,const constant_iterator & i2)
```

Возвращает результат i2.distance_to с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 96–97

```
97 Возвращает i2.distance_to(i)
```

<a id="sym-1630510"></a>

## boost::container::constant_iterator::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 100 · function

```
constant_iterator & boost::container::constant_iterator::operator +=(std::ptrdiff_t off)
```

Границы Ctags · строки 100–101

```
101 Вызывает this->advance(off)
101 Возвращает *this
```

<a id="sym-1630511"></a>

## boost::container::constant_iterator::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 103 · function

```
constant_iterator boost::container::constant_iterator::operator +(std::ptrdiff_t off) const
```

AST · строки 103–108

```
105 Объявляет — constant_iterator other(*this);
106 Вызывает other.advance(off)
107 Возвращает other
```

<a id="sym-1630512"></a>

## boost::container::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 110 · function

```
constant_iterator boost::container::operator +(std::ptrdiff_t off,const constant_iterator & right)
```

AST · строки 110–111

```
111 Возвращает right + off
```

<a id="sym-1630513"></a>

## boost::container::constant_iterator::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 113 · function

```
constant_iterator & boost::container::constant_iterator::operator -=(std::ptrdiff_t off)
```

Границы Ctags · строки 113–114

```
114 Вызывает this->advance(-off)
114 Возвращает *this
```

<a id="sym-1630514"></a>

## boost::container::constant_iterator::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 116 · function

```
constant_iterator boost::container::constant_iterator::operator -(std::ptrdiff_t off) const
```

AST · строки 116–117

```
117 Возвращает *this + (-off)
```

<a id="sym-1630515"></a>

## boost::container::constant_iterator::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 119 · function

```
const T & boost::container::constant_iterator::operator [] (std::ptrdiff_t) const
```

Возвращает результат dereference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 119–120

```
120 Возвращает dereference()
```

<a id="sym-1630516"></a>

## boost::container::constant_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 122 · function

```
const T & boost::container::constant_iterator::operator *() const
```

Возвращает результат dereference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 122–123

```
123 Возвращает dereference()
```

<a id="sym-1630517"></a>

## boost::container::constant_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 125 · function

```
const T * boost::container::constant_iterator::operator ->() const
```

AST · строки 125–126

```
126 Возвращает &(dereference())
```

<a id="sym-1630518"></a>

## boost::container::constant_iterator::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 129 · function

```
constant_iterator & boost::container::constant_iterator::operator +=(std::size_t off)
```

Границы Ctags · строки 129–130

```
130 Возвращает *this += std::ptrdiff_t(off)
```

<a id="sym-1630519"></a>

## boost::container::constant_iterator::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 132 · function

```
constant_iterator boost::container::constant_iterator::operator +(std::size_t off) const
```

AST · строки 132–133

```
133 Возвращает *this + std::ptrdiff_t(off)
```

<a id="sym-1630520"></a>

## boost::container::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 135 · function

```
constant_iterator boost::container::operator +(std::size_t off,const constant_iterator & right)
```

AST · строки 135–136

```
136 Возвращает std::ptrdiff_t(off) + right
```

<a id="sym-1630521"></a>

## boost::container::constant_iterator::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 138 · function

```
constant_iterator & boost::container::constant_iterator::operator -=(std::size_t off)
```

Границы Ctags · строки 138–139

```
139 Возвращает *this -= std::ptrdiff_t(off)
```

<a id="sym-1630522"></a>

## boost::container::constant_iterator::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 141 · function

```
constant_iterator boost::container::constant_iterator::operator -(std::size_t off) const
```

AST · строки 141–142

```
142 Возвращает *this - std::ptrdiff_t(off)
```

<a id="sym-1630523"></a>

## boost::container::constant_iterator::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 144 · function

```
const T & boost::container::constant_iterator::operator [] (std::size_t off) const
```

Границы Ctags · строки 144–145

```
145 Возвращает (*this)[std::ptrdiff_t(off)]
```

<a id="sym-1630524"></a>

## boost::container::constant_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 151 · function

```
void boost::container::constant_iterator::increment()
```

AST · строки 151–152

```
152 Операция — --m_num
```

<a id="sym-1630525"></a>

## boost::container::constant_iterator::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 154 · function

```
void boost::container::constant_iterator::decrement()
```

AST · строки 154–155

```
155 Операция — ++m_num
```

<a id="sym-1630526"></a>

## boost::container::constant_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 157 · function

```
bool boost::container::constant_iterator::equal(const this_type & other) const
```

Результат определяет оператор == для левого операнда m_num и правого операнда other.m_num.

AST · строки 157–158

```
158 Возвращает m_num == other.m_num
```

<a id="sym-1630527"></a>

## boost::container::constant_iterator::less

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 160 · function

```
bool boost::container::constant_iterator::less(const this_type & other) const
```

Результат определяет оператор < для левого операнда other.m_num и правого операнда m_num.

AST · строки 160–161

```
161 Возвращает other.m_num < m_num
```

<a id="sym-1630528"></a>

## boost::container::constant_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 163 · function

```
const T & boost::container::constant_iterator::dereference() const
```

Границы Ctags · строки 163–164

```
164 Возвращает *m_ptr
```

<a id="sym-1630529"></a>

## boost::container::constant_iterator::advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 166 · function

```
void boost::container::constant_iterator::advance(std::ptrdiff_t n)
```

AST · строки 166–167

```
167 Записывает в m_num значение std::size_t(std::ptrdiff_t(m_num) - n)
```

<a id="sym-1630530"></a>

## boost::container::constant_iterator::distance_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 169 · function

```
std::ptrdiff_t boost::container::constant_iterator::distance_to(const this_type & other) const
```

Возвращает результат std::ptrdiff_t с аргументами m_num - other.m_num. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–170

```
170 Возвращает std::ptrdiff_t(m_num - other.m_num)
```

<a id="sym-1630531"></a>

## boost::container::value_init_construct_iterator::value_init_construct_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 181 · function

```
boost::container::value_init_construct_iterator::value_init_construct_iterator(std::size_t range_size)
```

AST · строки 181–182

```
182 Инициализирует — : m_num(range_size)
182 Пустое тело функции.
```

<a id="sym-1630532"></a>

## boost::container::value_init_construct_iterator::value_init_construct_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 185 · function

```
boost::container::value_init_construct_iterator::value_init_construct_iterator()
```

AST · строки 185–186

```
186 Инициализирует — : m_num(0)
186 Пустое тело функции.
```

<a id="sym-1630533"></a>

## boost::container::value_init_construct_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 188 · function

```
value_init_construct_iterator & boost::container::value_init_construct_iterator::operator ++()
```

Границы Ctags · строки 188–189

```
189 Вызывает increment()
189 Возвращает *this
```

<a id="sym-1630534"></a>

## boost::container::value_init_construct_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 191 · function

```
value_init_construct_iterator boost::container::value_init_construct_iterator::operator ++(int)
```

AST · строки 191–196

```
193 Объявляет — value_init_construct_iterator result (*this);
194 Вызывает increment()
195 Возвращает result
```

<a id="sym-1630535"></a>

## boost::container::value_init_construct_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 198 · function

```
value_init_construct_iterator & boost::container::value_init_construct_iterator::operator --()
```

Границы Ctags · строки 198–199

```
199 Вызывает decrement()
199 Возвращает *this
```

<a id="sym-1630536"></a>

## boost::container::value_init_construct_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 201 · function

```
value_init_construct_iterator boost::container::value_init_construct_iterator::operator --(int)
```

AST · строки 201–206

```
203 Объявляет — value_init_construct_iterator result (*this);
204 Вызывает decrement()
205 Возвращает result
```

<a id="sym-1630537"></a>

## boost::container::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 208 · function

```
bool boost::container::operator ==(const value_init_construct_iterator & i,const value_init_construct_iterator & i2)
```

Возвращает результат i.equal с аргументами i2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–209

```
209 Возвращает i.equal(i2)
```

<a id="sym-1630538"></a>

## boost::container::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 211 · function

```
bool boost::container::operator !=(const value_init_construct_iterator & i,const value_init_construct_iterator & i2)
```

AST · строки 211–212

```
212 Возвращает !(i == i2)
```

<a id="sym-1630539"></a>

## boost::container::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 214 · function

```
bool boost::container::operator <(const value_init_construct_iterator & i,const value_init_construct_iterator & i2)
```

Возвращает результат i.less с аргументами i2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–215

```
215 Возвращает i.less(i2)
```

<a id="sym-1630540"></a>

## boost::container::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 217 · function

```
bool boost::container::operator >(const value_init_construct_iterator & i,const value_init_construct_iterator & i2)
```

Результат определяет оператор < для левого операнда i2 и правого операнда i.

AST · строки 217–218

```
218 Возвращает i2 < i
```

<a id="sym-1630541"></a>

## boost::container::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 220 · function

```
bool boost::container::operator <=(const value_init_construct_iterator & i,const value_init_construct_iterator & i2)
```

AST · строки 220–221

```
221 Возвращает !(i > i2)
```

<a id="sym-1630542"></a>

## boost::container::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 223 · function

```
bool boost::container::operator >=(const value_init_construct_iterator & i,const value_init_construct_iterator & i2)
```

AST · строки 223–224

```
224 Возвращает !(i < i2)
```

<a id="sym-1630543"></a>

## boost::container::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 226 · function

```
std::ptrdiff_t boost::container::operator -(const value_init_construct_iterator & i,const value_init_construct_iterator & i2)
```

Возвращает результат i2.distance_to с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 226–227

```
227 Возвращает i2.distance_to(i)
```

<a id="sym-1630544"></a>

## boost::container::value_init_construct_iterator::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 230 · function

```
value_init_construct_iterator & boost::container::value_init_construct_iterator::operator +=(std::ptrdiff_t off)
```

Границы Ctags · строки 230–231

```
231 Вызывает this->advance(off)
231 Возвращает *this
```

<a id="sym-1630545"></a>

## boost::container::value_init_construct_iterator::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 233 · function

```
value_init_construct_iterator boost::container::value_init_construct_iterator::operator +(std::ptrdiff_t off) const
```

AST · строки 233–238

```
235 Объявляет — value_init_construct_iterator other(*this);
236 Вызывает other.advance(off)
237 Возвращает other
```

<a id="sym-1630546"></a>

## boost::container::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 240 · function

```
value_init_construct_iterator boost::container::operator +(std::ptrdiff_t off,const value_init_construct_iterator & right)
```

AST · строки 240–241

```
241 Возвращает right + off
```

<a id="sym-1630547"></a>

## boost::container::value_init_construct_iterator::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 243 · function

```
value_init_construct_iterator & boost::container::value_init_construct_iterator::operator -=(std::ptrdiff_t off)
```

Границы Ctags · строки 243–244

```
244 Вызывает this->advance(-off)
244 Возвращает *this
```

<a id="sym-1630548"></a>

## boost::container::value_init_construct_iterator::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 246 · function

```
value_init_construct_iterator boost::container::value_init_construct_iterator::operator -(std::ptrdiff_t off) const
```

AST · строки 246–247

```
247 Возвращает *this + (-off)
```

<a id="sym-1630549"></a>

## boost::container::value_init_construct_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 259 · function

```
void boost::container::value_init_construct_iterator::increment()
```

AST · строки 259–260

```
260 Операция — --m_num
```

<a id="sym-1630550"></a>

## boost::container::value_init_construct_iterator::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 262 · function

```
void boost::container::value_init_construct_iterator::decrement()
```

AST · строки 262–263

```
263 Операция — ++m_num
```

<a id="sym-1630551"></a>

## boost::container::value_init_construct_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 265 · function

```
bool boost::container::value_init_construct_iterator::equal(const this_type & other) const
```

Результат определяет оператор == для левого операнда m_num и правого операнда other.m_num.

AST · строки 265–266

```
266 Возвращает m_num == other.m_num
```

<a id="sym-1630552"></a>

## boost::container::value_init_construct_iterator::less

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 268 · function

```
bool boost::container::value_init_construct_iterator::less(const this_type & other) const
```

Результат определяет оператор < для левого операнда other.m_num и правого операнда m_num.

AST · строки 268–269

```
269 Возвращает other.m_num < m_num
```

<a id="sym-1630553"></a>

## boost::container::value_init_construct_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 271 · function

```
const T & boost::container::value_init_construct_iterator::dereference() const
```

Границы Ctags · строки 271–275

```
273 Объявляет — static T dummy;
274 Возвращает dummy
```

<a id="sym-1630554"></a>

## boost::container::value_init_construct_iterator::advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 277 · function

```
void boost::container::value_init_construct_iterator::advance(std::ptrdiff_t n)
```

AST · строки 277–278

```
278 Записывает в m_num значение std::size_t(std::ptrdiff_t(m_num) - n)
```

<a id="sym-1630555"></a>

## boost::container::value_init_construct_iterator::distance_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 280 · function

```
std::ptrdiff_t boost::container::value_init_construct_iterator::distance_to(const this_type & other) const
```

Возвращает результат std::ptrdiff_t с аргументами m_num - other.m_num. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 280–281

```
281 Возвращает std::ptrdiff_t(m_num - other.m_num)
```

<a id="sym-1630556"></a>

## boost::container::default_init_construct_iterator::default_init_construct_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 292 · function

```
boost::container::default_init_construct_iterator::default_init_construct_iterator(std::size_t range_size)
```

AST · строки 292–293

```
293 Инициализирует — : m_num(range_size)
293 Пустое тело функции.
```

<a id="sym-1630557"></a>

## boost::container::default_init_construct_iterator::default_init_construct_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 296 · function

```
boost::container::default_init_construct_iterator::default_init_construct_iterator()
```

AST · строки 296–297

```
297 Инициализирует — : m_num(0)
297 Пустое тело функции.
```

<a id="sym-1630558"></a>

## boost::container::default_init_construct_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 299 · function

```
default_init_construct_iterator & boost::container::default_init_construct_iterator::operator ++()
```

Границы Ctags · строки 299–300

```
300 Вызывает increment()
300 Возвращает *this
```

<a id="sym-1630559"></a>

## boost::container::default_init_construct_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 302 · function

```
default_init_construct_iterator boost::container::default_init_construct_iterator::operator ++(int)
```

AST · строки 302–307

```
304 Объявляет — default_init_construct_iterator result (*this);
305 Вызывает increment()
306 Возвращает result
```

<a id="sym-1630560"></a>

## boost::container::default_init_construct_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 309 · function

```
default_init_construct_iterator & boost::container::default_init_construct_iterator::operator --()
```

Границы Ctags · строки 309–310

```
310 Вызывает decrement()
310 Возвращает *this
```

<a id="sym-1630561"></a>

## boost::container::default_init_construct_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 312 · function

```
default_init_construct_iterator boost::container::default_init_construct_iterator::operator --(int)
```

AST · строки 312–317

```
314 Объявляет — default_init_construct_iterator result (*this);
315 Вызывает decrement()
316 Возвращает result
```

<a id="sym-1630562"></a>

## boost::container::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 319 · function

```
bool boost::container::operator ==(const default_init_construct_iterator & i,const default_init_construct_iterator & i2)
```

Возвращает результат i.equal с аргументами i2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 319–320

```
320 Возвращает i.equal(i2)
```

<a id="sym-1630563"></a>

## boost::container::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 322 · function

```
bool boost::container::operator !=(const default_init_construct_iterator & i,const default_init_construct_iterator & i2)
```

AST · строки 322–323

```
323 Возвращает !(i == i2)
```

<a id="sym-1630564"></a>

## boost::container::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 325 · function

```
bool boost::container::operator <(const default_init_construct_iterator & i,const default_init_construct_iterator & i2)
```

Возвращает результат i.less с аргументами i2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 325–326

```
326 Возвращает i.less(i2)
```

<a id="sym-1630565"></a>

## boost::container::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 328 · function

```
bool boost::container::operator >(const default_init_construct_iterator & i,const default_init_construct_iterator & i2)
```

Результат определяет оператор < для левого операнда i2 и правого операнда i.

AST · строки 328–329

```
329 Возвращает i2 < i
```

<a id="sym-1630566"></a>

## boost::container::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 331 · function

```
bool boost::container::operator <=(const default_init_construct_iterator & i,const default_init_construct_iterator & i2)
```

AST · строки 331–332

```
332 Возвращает !(i > i2)
```

<a id="sym-1630567"></a>

## boost::container::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 334 · function

```
bool boost::container::operator >=(const default_init_construct_iterator & i,const default_init_construct_iterator & i2)
```

AST · строки 334–335

```
335 Возвращает !(i < i2)
```

<a id="sym-1630568"></a>

## boost::container::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 337 · function

```
std::ptrdiff_t boost::container::operator -(const default_init_construct_iterator & i,const default_init_construct_iterator & i2)
```

Возвращает результат i2.distance_to с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 337–338

```
338 Возвращает i2.distance_to(i)
```

<a id="sym-1630569"></a>

## boost::container::default_init_construct_iterator::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 341 · function

```
default_init_construct_iterator & boost::container::default_init_construct_iterator::operator +=(std::ptrdiff_t off)
```

Границы Ctags · строки 341–342

```
342 Вызывает this->advance(off)
342 Возвращает *this
```

<a id="sym-1630570"></a>

## boost::container::default_init_construct_iterator::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 344 · function

```
default_init_construct_iterator boost::container::default_init_construct_iterator::operator +(std::ptrdiff_t off) const
```

AST · строки 344–349

```
346 Объявляет — default_init_construct_iterator other(*this);
347 Вызывает other.advance(off)
348 Возвращает other
```

<a id="sym-1630571"></a>

## boost::container::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 351 · function

```
default_init_construct_iterator boost::container::operator +(std::ptrdiff_t off,const default_init_construct_iterator & right)
```

AST · строки 351–352

```
352 Возвращает right + off
```

<a id="sym-1630572"></a>

## boost::container::default_init_construct_iterator::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 354 · function

```
default_init_construct_iterator & boost::container::default_init_construct_iterator::operator -=(std::ptrdiff_t off)
```

Границы Ctags · строки 354–355

```
355 Вызывает this->advance(-off)
355 Возвращает *this
```

<a id="sym-1630573"></a>

## boost::container::default_init_construct_iterator::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 357 · function

```
default_init_construct_iterator boost::container::default_init_construct_iterator::operator -(std::ptrdiff_t off) const
```

AST · строки 357–358

```
358 Возвращает *this + (-off)
```

<a id="sym-1630574"></a>

## boost::container::default_init_construct_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 370 · function

```
void boost::container::default_init_construct_iterator::increment()
```

AST · строки 370–371

```
371 Операция — --m_num
```

<a id="sym-1630575"></a>

## boost::container::default_init_construct_iterator::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 373 · function

```
void boost::container::default_init_construct_iterator::decrement()
```

AST · строки 373–374

```
374 Операция — ++m_num
```

<a id="sym-1630576"></a>

## boost::container::default_init_construct_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 376 · function

```
bool boost::container::default_init_construct_iterator::equal(const this_type & other) const
```

Результат определяет оператор == для левого операнда m_num и правого операнда other.m_num.

AST · строки 376–377

```
377 Возвращает m_num == other.m_num
```

<a id="sym-1630577"></a>

## boost::container::default_init_construct_iterator::less

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 379 · function

```
bool boost::container::default_init_construct_iterator::less(const this_type & other) const
```

Результат определяет оператор < для левого операнда other.m_num и правого операнда m_num.

AST · строки 379–380

```
380 Возвращает other.m_num < m_num
```

<a id="sym-1630578"></a>

## boost::container::default_init_construct_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 382 · function

```
const T & boost::container::default_init_construct_iterator::dereference() const
```

Границы Ctags · строки 382–386

```
384 Объявляет — static T dummy;
385 Возвращает dummy
```

<a id="sym-1630579"></a>

## boost::container::default_init_construct_iterator::advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 388 · function

```
void boost::container::default_init_construct_iterator::advance(std::ptrdiff_t n)
```

AST · строки 388–389

```
389 Записывает в m_num значение std::size_t(std::ptrdiff_t(m_num) - n)
```

<a id="sym-1630580"></a>

## boost::container::default_init_construct_iterator::distance_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 391 · function

```
std::ptrdiff_t boost::container::default_init_construct_iterator::distance_to(const this_type & other) const
```

Возвращает результат std::ptrdiff_t с аргументами m_num - other.m_num. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 391–392

```
392 Возвращает std::ptrdiff_t(m_num - other.m_num)
```

<a id="sym-1630581"></a>

## boost::container::repeat_iterator::repeat_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 403 · function

```
boost::container::repeat_iterator::repeat_iterator(T & ref,std::size_t range_size)
```

AST · строки 403–404

```
404 Инициализирует — : m_ptr(&ref), m_num(range_size)
404 Пустое тело функции.
```

<a id="sym-1630582"></a>

## boost::container::repeat_iterator::repeat_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 407 · function

```
boost::container::repeat_iterator::repeat_iterator()
```

AST · строки 407–408

```
408 Инициализирует — : m_ptr(0), m_num(0)
408 Пустое тело функции.
```

<a id="sym-1630583"></a>

## boost::container::repeat_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 410 · function

```
this_type & boost::container::repeat_iterator::operator ++()
```

Границы Ctags · строки 410–411

```
411 Вызывает increment()
411 Возвращает *this
```

<a id="sym-1630584"></a>

## boost::container::repeat_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 413 · function

```
this_type boost::container::repeat_iterator::operator ++(int)
```

AST · строки 413–418

```
415 Объявляет — this_type result (*this);
416 Вызывает increment()
417 Возвращает result
```

<a id="sym-1630585"></a>

## boost::container::repeat_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 420 · function

```
this_type & boost::container::repeat_iterator::operator --()
```

Границы Ctags · строки 420–421

```
421 Вызывает increment()
421 Возвращает *this
```

<a id="sym-1630586"></a>

## boost::container::repeat_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 423 · function

```
this_type boost::container::repeat_iterator::operator --(int)
```

AST · строки 423–428

```
425 Объявляет — this_type result (*this);
426 Вызывает increment()
427 Возвращает result
```

<a id="sym-1630587"></a>

## boost::container::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 430 · function

```
bool boost::container::operator ==(const this_type & i,const this_type & i2)
```

Возвращает результат i.equal с аргументами i2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 430–431

```
431 Возвращает i.equal(i2)
```

<a id="sym-1630588"></a>

## boost::container::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 433 · function

```
bool boost::container::operator !=(const this_type & i,const this_type & i2)
```

AST · строки 433–434

```
434 Возвращает !(i == i2)
```

<a id="sym-1630589"></a>

## boost::container::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 436 · function

```
bool boost::container::operator <(const this_type & i,const this_type & i2)
```

Возвращает результат i.less с аргументами i2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 436–437

```
437 Возвращает i.less(i2)
```

<a id="sym-1630590"></a>

## boost::container::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 439 · function

```
bool boost::container::operator >(const this_type & i,const this_type & i2)
```

Результат определяет оператор < для левого операнда i2 и правого операнда i.

AST · строки 439–440

```
440 Возвращает i2 < i
```

<a id="sym-1630591"></a>

## boost::container::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 442 · function

```
bool boost::container::operator <=(const this_type & i,const this_type & i2)
```

AST · строки 442–443

```
443 Возвращает !(i > i2)
```

<a id="sym-1630592"></a>

## boost::container::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 445 · function

```
bool boost::container::operator >=(const this_type & i,const this_type & i2)
```

AST · строки 445–446

```
446 Возвращает !(i < i2)
```

<a id="sym-1630593"></a>

## boost::container::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 448 · function

```
std::ptrdiff_t boost::container::operator -(const this_type & i,const this_type & i2)
```

Возвращает результат i2.distance_to с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 448–449

```
449 Возвращает i2.distance_to(i)
```

<a id="sym-1630594"></a>

## boost::container::repeat_iterator::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 452 · function

```
this_type & boost::container::repeat_iterator::operator +=(std::ptrdiff_t off)
```

Границы Ctags · строки 452–453

```
453 Вызывает this->advance(off)
453 Возвращает *this
```

<a id="sym-1630595"></a>

## boost::container::repeat_iterator::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 455 · function

```
this_type boost::container::repeat_iterator::operator +(std::ptrdiff_t off) const
```

AST · строки 455–460

```
457 Объявляет — this_type other(*this);
458 Вызывает other.advance(off)
459 Возвращает other
```

<a id="sym-1630596"></a>

## boost::container::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 462 · function

```
this_type boost::container::operator +(std::ptrdiff_t off,const this_type & right)
```

AST · строки 462–463

```
463 Возвращает right + off
```

<a id="sym-1630597"></a>

## boost::container::repeat_iterator::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 465 · function

```
this_type & boost::container::repeat_iterator::operator -=(std::ptrdiff_t off)
```

Границы Ctags · строки 465–466

```
466 Вызывает this->advance(-off)
466 Возвращает *this
```

<a id="sym-1630598"></a>

## boost::container::repeat_iterator::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 468 · function

```
this_type boost::container::repeat_iterator::operator -(std::ptrdiff_t off) const
```

AST · строки 468–469

```
469 Возвращает *this + (-off)
```

<a id="sym-1630599"></a>

## boost::container::repeat_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 471 · function

```
T & boost::container::repeat_iterator::operator *() const
```

Возвращает результат dereference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 471–472

```
472 Возвращает dereference()
```

<a id="sym-1630600"></a>

## boost::container::repeat_iterator::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 474 · function

```
T & boost::container::repeat_iterator::operator [] (std::ptrdiff_t) const
```

Возвращает результат dereference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 474–475

```
475 Возвращает dereference()
```

<a id="sym-1630601"></a>

## boost::container::repeat_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 477 · function

```
T * boost::container::repeat_iterator::operator ->() const
```

AST · строки 477–478

```
478 Возвращает &(dereference())
```

<a id="sym-1630602"></a>

## boost::container::repeat_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 484 · function

```
void boost::container::repeat_iterator::increment()
```

AST · строки 484–485

```
485 Операция — --m_num
```

<a id="sym-1630603"></a>

## boost::container::repeat_iterator::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 487 · function

```
void boost::container::repeat_iterator::decrement()
```

AST · строки 487–488

```
488 Операция — ++m_num
```

<a id="sym-1630604"></a>

## boost::container::repeat_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 490 · function

```
bool boost::container::repeat_iterator::equal(const this_type & other) const
```

Результат определяет оператор == для левого операнда m_num и правого операнда other.m_num.

AST · строки 490–491

```
491 Возвращает m_num == other.m_num
```

<a id="sym-1630605"></a>

## boost::container::repeat_iterator::less

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 493 · function

```
bool boost::container::repeat_iterator::less(const this_type & other) const
```

Результат определяет оператор < для левого операнда other.m_num и правого операнда m_num.

AST · строки 493–494

```
494 Возвращает other.m_num < m_num
```

<a id="sym-1630606"></a>

## boost::container::repeat_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 496 · function

```
T & boost::container::repeat_iterator::dereference() const
```

Границы Ctags · строки 496–497

```
497 Возвращает *m_ptr
```

<a id="sym-1630607"></a>

## boost::container::repeat_iterator::advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 499 · function

```
void boost::container::repeat_iterator::advance(std::ptrdiff_t n)
```

AST · строки 499–500

```
500 Записывает в m_num значение std::size_t(std::ptrdiff_t(m_num - n))
```

<a id="sym-1630608"></a>

## boost::container::repeat_iterator::distance_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 502 · function

```
std::ptrdiff_t boost::container::repeat_iterator::distance_to(const this_type & other) const
```

Возвращает результат std::ptrdiff_t с аргументами m_num - other.m_num. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 502–503

```
503 Возвращает std::ptrdiff_t(m_num - other.m_num)
```

<a id="sym-1630609"></a>

## boost::container::emplace_iterator::emplace_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 515 · function

```
boost::container::emplace_iterator::emplace_iterator(EmplaceFunctor & e)
```

AST · строки 515–516

```
516 Инициализирует — : m_num(1), m_pe(&e)
516 Пустое тело функции.
```

<a id="sym-1630610"></a>

## boost::container::emplace_iterator::emplace_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 518 · function

```
boost::container::emplace_iterator::emplace_iterator()
```

AST · строки 518–519

```
519 Инициализирует — : m_num(0), m_pe(0)
519 Пустое тело функции.
```

<a id="sym-1630611"></a>

## boost::container::emplace_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 521 · function

```
this_type & boost::container::emplace_iterator::operator ++()
```

Границы Ctags · строки 521–522

```
522 Вызывает increment()
522 Возвращает *this
```

<a id="sym-1630612"></a>

## boost::container::emplace_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 524 · function

```
this_type boost::container::emplace_iterator::operator ++(int)
```

AST · строки 524–529

```
526 Объявляет — this_type result (*this);
527 Вызывает increment()
528 Возвращает result
```

<a id="sym-1630613"></a>

## boost::container::emplace_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 531 · function

```
this_type & boost::container::emplace_iterator::operator --()
```

Границы Ctags · строки 531–532

```
532 Вызывает decrement()
532 Возвращает *this
```

<a id="sym-1630614"></a>

## boost::container::emplace_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 534 · function

```
this_type boost::container::emplace_iterator::operator --(int)
```

AST · строки 534–539

```
536 Объявляет — this_type result (*this);
537 Вызывает decrement()
538 Возвращает result
```

<a id="sym-1630615"></a>

## boost::container::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 541 · function

```
bool boost::container::operator ==(const this_type & i,const this_type & i2)
```

Возвращает результат i.equal с аргументами i2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 541–542

```
542 Возвращает i.equal(i2)
```

<a id="sym-1630616"></a>

## boost::container::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 544 · function

```
bool boost::container::operator !=(const this_type & i,const this_type & i2)
```

AST · строки 544–545

```
545 Возвращает !(i == i2)
```

<a id="sym-1630617"></a>

## boost::container::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 547 · function

```
bool boost::container::operator <(const this_type & i,const this_type & i2)
```

Возвращает результат i.less с аргументами i2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 547–548

```
548 Возвращает i.less(i2)
```

<a id="sym-1630618"></a>

## boost::container::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 550 · function

```
bool boost::container::operator >(const this_type & i,const this_type & i2)
```

Результат определяет оператор < для левого операнда i2 и правого операнда i.

AST · строки 550–551

```
551 Возвращает i2 < i
```

<a id="sym-1630619"></a>

## boost::container::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 553 · function

```
bool boost::container::operator <=(const this_type & i,const this_type & i2)
```

AST · строки 553–554

```
554 Возвращает !(i > i2)
```

<a id="sym-1630620"></a>

## boost::container::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 556 · function

```
bool boost::container::operator >=(const this_type & i,const this_type & i2)
```

AST · строки 556–557

```
557 Возвращает !(i < i2)
```

<a id="sym-1630621"></a>

## boost::container::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 559 · function

```
difference_type boost::container::operator -(const this_type & i,const this_type & i2)
```

Возвращает результат i2.distance_to с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 559–560

```
560 Возвращает i2.distance_to(i)
```

<a id="sym-1630622"></a>

## boost::container::emplace_iterator::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 563 · function

```
this_type & boost::container::emplace_iterator::operator +=(difference_type off)
```

Границы Ctags · строки 563–564

```
564 Вызывает this->advance(off)
564 Возвращает *this
```

<a id="sym-1630623"></a>

## boost::container::emplace_iterator::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 566 · function

```
this_type boost::container::emplace_iterator::operator +(difference_type off) const
```

AST · строки 566–571

```
568 Объявляет — this_type other(*this);
569 Вызывает other.advance(off)
570 Возвращает other
```

<a id="sym-1630624"></a>

## boost::container::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 573 · function

```
this_type boost::container::operator +(difference_type off,const this_type & right)
```

AST · строки 573–574

```
574 Возвращает right + off
```

<a id="sym-1630625"></a>

## boost::container::emplace_iterator::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 576 · function

```
this_type & boost::container::emplace_iterator::operator -=(difference_type off)
```

Границы Ctags · строки 576–577

```
577 Вызывает this->advance(-off)
577 Возвращает *this
```

<a id="sym-1630626"></a>

## boost::container::emplace_iterator::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 579 · function

```
this_type boost::container::emplace_iterator::operator -(difference_type off) const
```

AST · строки 579–580

```
580 Возвращает *this + (-off)
```

<a id="sym-1630627"></a>

## boost::container::emplace_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 586 · prototype

```
const T & boost::container::emplace_iterator::operator *() const
```

Комментарий исходника

```
This pseudo-iterator's dereference operations have no sense since value is not
constructed until ::boost::container::construct_in_place is called.
So comment them to catch bad uses
```

<a id="sym-1630628"></a>

## boost::container::emplace_iterator::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 587 · prototype

```
const T & boost::container::emplace_iterator::operator [](difference_type) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1630629"></a>

## boost::container::emplace_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 588 · prototype

```
const T * boost::container::emplace_iterator::operator ->() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1630630"></a>

## boost::container::emplace_iterator::construct_in_place

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 592 · function

```
void boost::container::emplace_iterator::construct_in_place(Allocator & a,T * ptr)
```

AST · строки 592–593

```
593 Вызывает (*m_pe)(a, ptr)
```

<a id="sym-1630631"></a>

## boost::container::emplace_iterator::assign_in_place

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 596 · function

```
void boost::container::emplace_iterator::assign_in_place(DestIt dest)
```

AST · строки 596–597

```
597 Вызывает (*m_pe)(dest)
```

<a id="sym-1630632"></a>

## boost::container::emplace_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 603 · function

```
void boost::container::emplace_iterator::increment()
```

AST · строки 603–604

```
604 Операция — --m_num
```

<a id="sym-1630633"></a>

## boost::container::emplace_iterator::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 606 · function

```
void boost::container::emplace_iterator::decrement()
```

AST · строки 606–607

```
607 Операция — ++m_num
```

<a id="sym-1630634"></a>

## boost::container::emplace_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 609 · function

```
bool boost::container::emplace_iterator::equal(const this_type & other) const
```

Результат определяет оператор == для левого операнда m_num и правого операнда other.m_num.

AST · строки 609–610

```
610 Возвращает m_num == other.m_num
```

<a id="sym-1630635"></a>

## boost::container::emplace_iterator::less

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 612 · function

```
bool boost::container::emplace_iterator::less(const this_type & other) const
```

Результат определяет оператор < для левого операнда other.m_num и правого операнда m_num.

AST · строки 612–613

```
613 Возвращает other.m_num < m_num
```

<a id="sym-1630636"></a>

## boost::container::emplace_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 615 · function

```
const T & boost::container::emplace_iterator::dereference() const
```

Границы Ctags · строки 615–619

```
617 Объявляет — static T dummy;
618 Возвращает dummy
```

<a id="sym-1630637"></a>

## boost::container::emplace_iterator::advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 621 · function

```
void boost::container::emplace_iterator::advance(difference_type n)
```

AST · строки 621–622

```
622 Обновляет m_num операцией -= с n
```

<a id="sym-1630638"></a>

## boost::container::emplace_iterator::distance_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 624 · function

```
difference_type boost::container::emplace_iterator::distance_to(const this_type & other) const
```

Возвращает результат difference_type с аргументами m_num - other.m_num. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 624–625

```
625 Возвращает difference_type(m_num - other.m_num)
```

<a id="sym-1630639"></a>

## boost::container::emplace_functor::emplace_functor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 635 · function

```
boost::container::emplace_functor::emplace_functor(BOOST_FWD_REF (Args)...args)
```

Границы Ctags · строки 635–637

```
637 Пустое тело функции.
```

<a id="sym-1630640"></a>

## boost::container::emplace_functor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 640 · function

```
void boost::container::emplace_functor::operator ()(Allocator & a,T * ptr)
```

AST · строки 640–641

```
641 Вызывает emplace_functor::inplace_impl(a, ptr, index_tuple_t())
```

<a id="sym-1630641"></a>

## boost::container::emplace_functor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 644 · function

```
void boost::container::emplace_functor::operator ()(DestIt dest)
```

AST · строки 644–645

```
645 Вызывает emplace_functor::inplace_impl(dest, index_tuple_t())
```

<a id="sym-1630642"></a>

## boost::container::emplace_functor::inplace_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 649 · function

```
void boost::container::emplace_functor::inplace_impl(Allocator & a,T * ptr,const dtl::index_tuple<IdxPack...> &)
```

AST · строки 649–653

```
651 Вызывает allocator_traits<Allocator>::construct (a, ptr, ::boost::forward<Args>(dtl::get<IdxPack>(args_))...)
```

<a id="sym-1630643"></a>

## boost::container::emplace_functor::inplace_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 656 · function

```
void boost::container::emplace_functor::inplace_impl(DestIt dest,const dtl::index_tuple<IdxPack...> &)
```

AST · строки 656–661

```
658 Операция — typedef typename boost::container::iterator_traits<DestIt>::value_type value_type;
659 Объявляет — value_type && tmp= value_type(::boost::forward<Args>(dtl::get<IdxPack>(args_))...);
660 Записывает в *dest значение ::boost::move(tmp)
```

<a id="sym-1630644"></a>

## boost::container::dtl::has_iterator_category::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 721 · prototype

```
char boost::container::dtl::has_iterator_category::test(int,typename X::iterator_category *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1630645"></a>

## boost::container::dtl::has_iterator_category::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 724 · prototype

```
two boost::container::dtl::has_iterator_category::test(int,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1630646"></a>

## boost::container::dtl::iterator_from_iiterator::nat::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 824 · function

```
IIterator boost::container::dtl::iterator_from_iiterator::nat::get() const
```

Возвращает результат IIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 824–825

```
825 Возвращает IIterator()
```

<a id="sym-1630647"></a>

## boost::container::dtl::iterator_from_iiterator::iterator_from_iiterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 838 · function

```
boost::container::dtl::iterator_from_iiterator::iterator_from_iiterator()
```

AST · строки 838–840

```
839 Инициализирует — : m_iit()
840 Пустое тело функции.
```

<a id="sym-1630648"></a>

## boost::container::dtl::iterator_from_iiterator::iterator_from_iiterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 842 · function

```
boost::container::dtl::iterator_from_iiterator::iterator_from_iiterator(IIterator iit)
```

AST · строки 842–844

```
843 Инициализирует — : m_iit(iit)
844 Пустое тело функции.
```

<a id="sym-1630649"></a>

## boost::container::dtl::iterator_from_iiterator::iterator_from_iiterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 846 · function

```
boost::container::dtl::iterator_from_iiterator::iterator_from_iiterator(const iterator_from_iiterator & other)
```

AST · строки 846–848

```
847 Инициализирует — : m_iit(other.get())
848 Пустое тело функции.
```

<a id="sym-1630650"></a>

## boost::container::dtl::iterator_from_iiterator::iterator_from_iiterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 850 · function

```
boost::container::dtl::iterator_from_iiterator::iterator_from_iiterator(const nonconst_iterator & other)
```

AST · строки 850–852

```
851 Инициализирует — : m_iit(other.get())
852 Пустое тело функции.
```

<a id="sym-1630651"></a>

## boost::container::dtl::iterator_from_iiterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 854 · function

```
iterator_from_iiterator & boost::container::dtl::iterator_from_iiterator::operator =(const iterator_from_iiterator & other)
```

Границы Ctags · строки 854–855

```
855 Записывает в m_iit значение other.get()
855 Возвращает *this
```

<a id="sym-1630652"></a>

## boost::container::dtl::iterator_from_iiterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 857 · function

```
iterator_from_iiterator & boost::container::dtl::iterator_from_iiterator::operator ++()
```

Границы Ctags · строки 857–858

```
858 Операция — ++this->m_iit
858 Возвращает *this
```

<a id="sym-1630653"></a>

## boost::container::dtl::iterator_from_iiterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 860 · function

```
iterator_from_iiterator boost::container::dtl::iterator_from_iiterator::operator ++(int)
```

Границы Ctags · строки 860–865

```
862 Объявляет — iterator_from_iiterator result (*this);
863 Операция — ++this->m_iit
864 Возвращает result
```

<a id="sym-1630654"></a>

## boost::container::dtl::iterator_from_iiterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 867 · function

```
iterator_from_iiterator & boost::container::dtl::iterator_from_iiterator::operator --()
```

Границы Ctags · строки 867–872

```
870 Вызывает BOOST_CONTAINER_STATIC_ASSERT((is_bidirectional_iterator<iterator_from_iiterator>::value))
871 Операция — --this->m_iit
871 Возвращает *this
```

<a id="sym-1630655"></a>

## boost::container::dtl::iterator_from_iiterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 874 · function

```
iterator_from_iiterator boost::container::dtl::iterator_from_iiterator::operator --(int)
```

Границы Ctags · строки 874–879

```
876 Объявляет — iterator_from_iiterator result (*this);
877 Операция — --this->m_iit
878 Возвращает result
```

<a id="sym-1630656"></a>

## boost::container::dtl::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 881 · function

```
bool boost::container::dtl::operator ==(const iterator_from_iiterator & l,const iterator_from_iiterator & r)
```

Результат определяет оператор == для левого операнда l.m_iit и правого операнда r.m_iit.

Границы Ctags · строки 881–882

```
882 Возвращает l.m_iit == r.m_iit
```

<a id="sym-1630657"></a>

## boost::container::dtl::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 884 · function

```
bool boost::container::dtl::operator !=(const iterator_from_iiterator & l,const iterator_from_iiterator & r)
```

Результат определяет оператор != для левого операнда l.m_iit и правого операнда r.m_iit.

Границы Ctags · строки 884–885

```
885 Возвращает l.m_iit != r.m_iit
```

<a id="sym-1630658"></a>

## boost::container::dtl::iterator_from_iiterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 887 · function

```
reference boost::container::dtl::iterator_from_iiterator::operator *() const
```

Возвращает результат this->m_iit->get_data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 887–888

```
888 Возвращает this->m_iit->get_data()
```

<a id="sym-1630659"></a>

## boost::container::dtl::iterator_from_iiterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 890 · function

```
pointer boost::container::dtl::iterator_from_iiterator::operator ->() const
```

Границы Ctags с фрагментами · строки 890–891

```
891 Возвращает ::boost::intrusive::pointer_traits<pointer>::pointer_to(this->operator*())
```

<a id="sym-1630660"></a>

## boost::container::dtl::iterator_from_iiterator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/iterators.hpp, строка 893 · function

```
const IIterator & boost::container::dtl::iterator_from_iiterator::get() const
```

Границы Ctags · строки 893–894

```
894 Возвращает this->m_iit
```

<a id="sym-1630661"></a>

## boost::container::dtl::gcd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/math_functions.hpp, строка 45 · function

```
Integer boost::container::dtl::gcd(Integer A,Integer B)
```

AST · строки 45–55

```
47 Тело цикла — do
49   Объявляет — const Integer tmp(B);
50   Записывает в B значение A % B
51   Записывает в A значение tmp
47 Условие продолжения — (B != 0)
54 Возвращает A
```

<a id="sym-1630662"></a>

## boost::container::dtl::lcm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/math_functions.hpp, строка 64 · function

```
Integer boost::container::dtl::lcm(const Integer & A,const Integer & B)
```

AST · строки 64–70

```
66 Объявляет — Integer ret = A;
67 Обновляет ret операцией /= с gcd(A, B)
68 Обновляет ret операцией *= с B
69 Возвращает ret
```

<a id="sym-1630663"></a>

## boost::container::dtl::log2_ceil

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/math_functions.hpp, строка 73 · function

```
Integer boost::container::dtl::log2_ceil(const Integer & A)
```

AST · строки 73–83

```
75 Объявляет — Integer i = 0;
76 Объявляет — Integer power_of_2 = 1;
78 Цикл с условием — while(power_of_2 < A)
79   Обновляет power_of_2 операцией <<= с 1
80   Операция — ++i
82 Возвращает i
```

<a id="sym-1630664"></a>

## boost::container::dtl::upper_power_of_2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/math_functions.hpp, строка 86 · function

```
Integer boost::container::dtl::upper_power_of_2(const Integer & A)
```

AST · строки 86–94

```
88 Объявляет — Integer power_of_2 = 1;
90 Цикл с условием — while(power_of_2 < A)
91   Обновляет power_of_2 операцией <<= с 1
93 Возвращает power_of_2
```

<a id="sym-1630665"></a>

## boost::container::dtl::floor_log2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/math_functions.hpp, строка 126 · function

```
std::size_t boost::container::dtl::floor_log2(std::size_t x)
```

AST · строки 126–142

```
128 Объявляет — const std::size_t Bits = sizeof(std::size_t)*CHAR_BIT;
129 Объявляет — const bool Size_t_Bits_Power_2= !(Bits & (Bits-1));
130 Вызывает BOOST_CONTAINER_STATIC_ASSERT(((Size_t_Bits_Power_2)== true))
132 Объявляет — std::size_t n = x;
133 Объявляет — std::size_t log2 = 0;
135 Цикл — for(std::size_t shift = Bits >> 1; shift; shift >>= 1)
136   Объявляет — std::size_t tmp = n >> shift;
137   Если (tmp)
138     Операция — log2 += shift, n = tmp
141 Возвращает log2
```

<a id="sym-1630666"></a>

## boost::container::dtl::max_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/min_max.hpp, строка 26 · function

```
const T & boost::container::dtl::max_value(const T & a,const T & b)
```

Границы Ctags · строки 26–27

```
27 Возвращает a > b ? a : b
```

<a id="sym-1630667"></a>

## boost::container::dtl::min_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/min_max.hpp, строка 30 · function

```
const T & boost::container::dtl::min_value(const T & a,const T & b)
```

Границы Ctags · строки 30–31

```
31 Возвращает a < b ? a : b
```

<a id="sym-1630668"></a>

## boost::container::dtl::select1st::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/mpl.hpp, строка 72 · function

```
BOOST_CONTAINER_FORCEINLINE const type & boost::container::dtl::select1st::operator ()(const T & x) const
```

Границы Ctags · строки 72–73

```
73 Возвращает x.first
```

<a id="sym-1630669"></a>

## boost::container::dtl::select1st::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/mpl.hpp, строка 76 · function

```
BOOST_CONTAINER_FORCEINLINE type & boost::container::dtl::select1st::operator ()(T & x)
```

Границы Ctags · строки 76–77

```
77 Возвращает const_cast<type&>(x.first)
```

<a id="sym-1630670"></a>

## boost::container::dtl::ctad_declval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/mpl.hpp, строка 119 · prototype

```
T && boost::container::dtl::ctad_declval()
```

Реализация для этой записи пока не установлена.

<a id="sym-1630671"></a>

## boost::container::dtl::basic_multiallocation_chain::to_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 69 · function

```
node & boost::container::dtl::basic_multiallocation_chain::to_node(const VoidPointer & p)
```

Границы Ctags · строки 69–70

```
70 Возвращает *static_cast<node*>(static_cast<void*>(boost::movelib::to_raw_pointer(p)))
```

<a id="sym-1630672"></a>

## boost::container::dtl::basic_multiallocation_chain::from_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 72 · function

```
VoidPointer boost::container::dtl::basic_multiallocation_chain::from_node(node & n)
```

Возвращает результат node_ptr_traits::pointer_to с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–73

```
73 Возвращает node_ptr_traits::pointer_to(n)
```

<a id="sym-1630673"></a>

## boost::container::dtl::basic_multiallocation_chain::to_node_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 75 · function

```
node_ptr boost::container::dtl::basic_multiallocation_chain::to_node_ptr(const VoidPointer & p)
```

Возвращает результат node_ptr_traits::static_cast_from с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–76

```
76 Возвращает node_ptr_traits::static_cast_from(p)
```

<a id="sym-1630674"></a>

## boost::container::dtl::basic_multiallocation_chain::basic_multiallocation_chain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 87 · function

```
boost::container::dtl::basic_multiallocation_chain::basic_multiallocation_chain()
```

AST · строки 87–89

```
88 Инициализирует — : slist_impl_()
89 Пустое тело функции.
```

<a id="sym-1630675"></a>

## boost::container::dtl::basic_multiallocation_chain::basic_multiallocation_chain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 91 · function

```
boost::container::dtl::basic_multiallocation_chain::basic_multiallocation_chain(const void_pointer & b,const void_pointer & before_e,size_type n)
```

AST · строки 91–93

```
92 Инициализирует — : slist_impl_(to_node_ptr(b), to_node_ptr(before_e), n)
93 Пустое тело функции.
```

<a id="sym-1630676"></a>

## boost::container::dtl::basic_multiallocation_chain::basic_multiallocation_chain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 95 · function

```
boost::container::dtl::basic_multiallocation_chain::basic_multiallocation_chain(BOOST_RV_REF (basic_multiallocation_chain)other)
```

Границы Ctags · строки 95–97

```
97 Пустое тело функции.
```

<a id="sym-1630677"></a>

## boost::container::dtl::basic_multiallocation_chain::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 99 · function

```
basic_multiallocation_chain & boost::container::dtl::basic_multiallocation_chain::operator =(BOOST_RV_REF (basic_multiallocation_chain)other)
```

Границы Ctags · строки 99–103

```
101 Записывает в slist_impl_ значение ::boost::move(other.slist_impl_)
102 Возвращает *this
```

<a id="sym-1630678"></a>

## boost::container::dtl::basic_multiallocation_chain::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 105 · function

```
bool boost::container::dtl::basic_multiallocation_chain::empty() const
```

Возвращает результат slist_impl_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–106

```
106 Возвращает slist_impl_.empty()
```

<a id="sym-1630679"></a>

## boost::container::dtl::basic_multiallocation_chain::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 108 · function

```
size_type boost::container::dtl::basic_multiallocation_chain::size() const
```

Возвращает результат slist_impl_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–109

```
109 Возвращает slist_impl_.size()
```

<a id="sym-1630680"></a>

## boost::container::dtl::basic_multiallocation_chain::before_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 111 · function

```
iterator boost::container::dtl::basic_multiallocation_chain::before_begin()
```

Возвращает результат slist_impl_.before_begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–112

```
112 Возвращает slist_impl_.before_begin()
```

<a id="sym-1630681"></a>

## boost::container::dtl::basic_multiallocation_chain::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 114 · function

```
iterator boost::container::dtl::basic_multiallocation_chain::begin()
```

Возвращает результат slist_impl_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–115

```
115 Возвращает slist_impl_.begin()
```

<a id="sym-1630682"></a>

## boost::container::dtl::basic_multiallocation_chain::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 117 · function

```
iterator boost::container::dtl::basic_multiallocation_chain::end()
```

Возвращает результат slist_impl_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–118

```
118 Возвращает slist_impl_.end()
```

<a id="sym-1630683"></a>

## boost::container::dtl::basic_multiallocation_chain::last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 120 · function

```
iterator boost::container::dtl::basic_multiallocation_chain::last()
```

Возвращает результат slist_impl_.last без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–121

```
121 Возвращает slist_impl_.last()
```

<a id="sym-1630684"></a>

## boost::container::dtl::basic_multiallocation_chain::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 123 · function

```
void boost::container::dtl::basic_multiallocation_chain::clear()
```

Передаёт управление slist_impl_.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 123–124

```
124 Вызывает slist_impl_.clear()
```

<a id="sym-1630685"></a>

## boost::container::dtl::basic_multiallocation_chain::insert_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 126 · function

```
iterator boost::container::dtl::basic_multiallocation_chain::insert_after(iterator it,void_pointer m)
```

AST · строки 126–127

```
127 Возвращает slist_impl_.insert_after(it, to_node(m))
```

<a id="sym-1630686"></a>

## boost::container::dtl::basic_multiallocation_chain::push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 129 · function

```
void boost::container::dtl::basic_multiallocation_chain::push_front(const void_pointer & m)
```

AST · строки 129–130

```
130 Возвращает slist_impl_.push_front(to_node(m))
```

<a id="sym-1630687"></a>

## boost::container::dtl::basic_multiallocation_chain::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 132 · function

```
void boost::container::dtl::basic_multiallocation_chain::push_back(const void_pointer & m)
```

AST · строки 132–133

```
133 Возвращает slist_impl_.push_back(to_node(m))
```

<a id="sym-1630688"></a>

## boost::container::dtl::basic_multiallocation_chain::pop_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 135 · function

```
void_pointer boost::container::dtl::basic_multiallocation_chain::pop_front()
```

AST · строки 135–141

```
137 Объявляет — node & n = slist_impl_.front();
138 Объявляет — void_pointer ret = from_node(n);
139 Вызывает slist_impl_.pop_front()
140 Возвращает ret
```

<a id="sym-1630689"></a>

## boost::container::dtl::basic_multiallocation_chain::splice_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 143 · function

```
void boost::container::dtl::basic_multiallocation_chain::splice_after(iterator after_this,basic_multiallocation_chain & x,iterator before_b,iterator before_e,size_type n)
```

Передаёт управление slist_impl_.splice_after с аргументами after_this, x.slist_impl_, before_b, before_e, n. Сам вызов записан как отдельная инструкция.

AST · строки 143–144

```
144 Вызывает slist_impl_.splice_after(after_this, x.slist_impl_, before_b, before_e, n)
```

<a id="sym-1630690"></a>

## boost::container::dtl::basic_multiallocation_chain::splice_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 146 · function

```
void boost::container::dtl::basic_multiallocation_chain::splice_after(iterator after_this,basic_multiallocation_chain & x)
```

Передаёт управление slist_impl_.splice_after с аргументами after_this, x.slist_impl_. Сам вызов записан как отдельная инструкция.

AST · строки 146–147

```
147 Вызывает slist_impl_.splice_after(after_this, x.slist_impl_)
```

<a id="sym-1630691"></a>

## boost::container::dtl::basic_multiallocation_chain::erase_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 149 · function

```
void boost::container::dtl::basic_multiallocation_chain::erase_after(iterator before_b,iterator e,size_type n)
```

Передаёт управление slist_impl_.erase_after с аргументами before_b, e, n. Сам вызов записан как отдельная инструкция.

AST · строки 149–150

```
150 Вызывает slist_impl_.erase_after(before_b, e, n)
```

<a id="sym-1630692"></a>

## boost::container::dtl::basic_multiallocation_chain::incorporate_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 152 · function

```
void_pointer boost::container::dtl::basic_multiallocation_chain::incorporate_after(iterator after_this,const void_pointer & b,size_type unit_bytes,size_type num_units)
```

AST · строки 152–166

```
154 Операция — typedef typename boost::intrusive::pointer_traits<char_ptr> char_pointer_traits;
155 Объявляет — char_ptr elem = char_pointer_traits::static_cast_from(b);
156 Если (num_units)
157   Объявляет — char_ptr prev_elem = elem;
158   Обновляет elem операцией += с difference_type(unit_bytes)
159   Цикл — for(size_type i = 0; i != num_units-1u; ++i, elem += difference_type(unit_bytes))
160     Операция — ::new (boost::movelib::to_raw_pointer(prev_elem), boost_container_new_t()) void_pointer(elem)
161     Записывает в prev_elem значение elem
163   Вызывает slist_impl_.incorporate_after(after_this, to_node_ptr(b), to_node_ptr(prev_elem), num_units)
165 Возвращает elem
```

<a id="sym-1630693"></a>

## boost::container::dtl::basic_multiallocation_chain::incorporate_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 168 · function

```
void boost::container::dtl::basic_multiallocation_chain::incorporate_after(iterator after_this,void_pointer b,void_pointer before_e,size_type n)
```

AST · строки 168–169

```
169 Вызывает slist_impl_.incorporate_after(after_this, to_node_ptr(b), to_node_ptr(before_e), n)
```

<a id="sym-1630694"></a>

## boost::container::dtl::basic_multiallocation_chain::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 171 · function

```
void boost::container::dtl::basic_multiallocation_chain::swap(basic_multiallocation_chain & x)
```

Передаёт управление slist_impl_.swap с аргументами x.slist_impl_. Сам вызов записан как отдельная инструкция.

AST · строки 171–172

```
172 Вызывает slist_impl_.swap(x.slist_impl_)
```

<a id="sym-1630695"></a>

## boost::container::dtl::basic_multiallocation_chain::iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 174 · function

```
iterator boost::container::dtl::basic_multiallocation_chain::iterator_to(const void_pointer & p)
```

AST · строки 174–175

```
175 Возвращает slist_impl_t::s_iterator_to(to_node(p))
```

<a id="sym-1630696"></a>

## boost::container::dtl::basic_multiallocation_chain::extract_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 177 · function

```
pointer_pair boost::container::dtl::basic_multiallocation_chain::extract_data()
```

AST с фрагментами · строки 177–189

```
179 Если (BOOST_LIKELY(!slist_impl_.empty()))
180   Объявляет — pointer_pair ret (slist_impl_.begin().operator->() ,slist_impl_.last().operator->());
183   Вызывает slist_impl_.clear()
184   Возвращает ret
186 Иначе
187   Возвращает pointer_pair()
```

<a id="sym-1630697"></a>

## boost::container::dtl::multialloc_iterator::multialloc_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 203 · function

```
boost::container::dtl::multialloc_iterator::multialloc_iterator(const Iterator & it)
```

AST · строки 203–205

```
204 Инициализирует — : m_it(it)
205 Пустое тело функции.
```

<a id="sym-1630698"></a>

## boost::container::dtl::multialloc_iterator::multialloc_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 207 · function

```
boost::container::dtl::multialloc_iterator::multialloc_iterator()
```

AST · строки 207–209

```
208 Инициализирует — : m_it()
209 Пустое тело функции.
```

<a id="sym-1630699"></a>

## boost::container::dtl::multialloc_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 212 · function

```
multialloc_iterator & boost::container::dtl::multialloc_iterator::operator ++()
```

Границы Ctags · строки 212–213

```
213 Вызывает increment()
213 Возвращает *this
```

<a id="sym-1630700"></a>

## boost::container::dtl::multialloc_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 215 · function

```
multialloc_iterator boost::container::dtl::multialloc_iterator::operator ++(int)
```

AST · строки 215–220

```
217 Объявляет — multialloc_iterator result (*this);
218 Вызывает increment()
219 Возвращает result
```

<a id="sym-1630701"></a>

## boost::container::dtl::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 222 · function

```
bool boost::container::dtl::operator ==(const multialloc_iterator & i,const multialloc_iterator & i2)
```

Возвращает результат i.equal с аргументами i2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–223

```
223 Возвращает i.equal(i2)
```

<a id="sym-1630702"></a>

## boost::container::dtl::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 225 · function

```
bool boost::container::dtl::operator !=(const multialloc_iterator & i,const multialloc_iterator & i2)
```

AST · строки 225–226

```
226 Возвращает !(i == i2)
```

<a id="sym-1630703"></a>

## boost::container::dtl::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 228 · function

```
Iterator::difference_type boost::container::dtl::operator -(const multialloc_iterator & i,const multialloc_iterator & i2)
```

Возвращает результат i2.distance_to с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–229

```
229 Возвращает i2.distance_to(i)
```

<a id="sym-1630704"></a>

## boost::container::dtl::multialloc_iterator::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 232 · function

```
multialloc_iterator & boost::container::dtl::multialloc_iterator::operator +=(typename Iterator::difference_type off)
```

Границы Ctags · строки 232–233

```
233 Вызывает this->advance(off)
233 Возвращает *this
```

<a id="sym-1630705"></a>

## boost::container::dtl::multialloc_iterator::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 235 · function

```
multialloc_iterator boost::container::dtl::multialloc_iterator::operator +(typename Iterator::difference_type off) const
```

AST · строки 235–240

```
237 Объявляет — multialloc_iterator other(*this);
238 Вызывает other.advance(off)
239 Возвращает other
```

<a id="sym-1630706"></a>

## boost::container::dtl::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 242 · function

```
multialloc_iterator boost::container::dtl::operator +(typename Iterator::difference_type off,const multialloc_iterator & right)
```

AST · строки 242–243

```
243 Возвращает right + off
```

<a id="sym-1630707"></a>

## boost::container::dtl::multialloc_iterator::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 245 · function

```
multialloc_iterator & boost::container::dtl::multialloc_iterator::operator -=(typename Iterator::difference_type off)
```

Границы Ctags · строки 245–246

```
246 Вызывает this->advance(-off)
246 Возвращает *this
```

<a id="sym-1630708"></a>

## boost::container::dtl::multialloc_iterator::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 248 · function

```
multialloc_iterator boost::container::dtl::multialloc_iterator::operator -(typename Iterator::difference_type off) const
```

AST · строки 248–249

```
249 Возвращает *this + (-off)
```

<a id="sym-1630709"></a>

## boost::container::dtl::multialloc_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 251 · function

```
T & boost::container::dtl::multialloc_iterator::operator *() const
```

Границы Ctags с фрагментами · строки 251–252

```
252 Возвращает *this->operator->()
```

<a id="sym-1630710"></a>

## boost::container::dtl::multialloc_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 254 · function

```
T * boost::container::dtl::multialloc_iterator::operator ->() const
```

AST · строки 254–255

```
255 Возвращает static_cast<T*>(static_cast<void*>(boost::movelib::iterator_to_raw_pointer(m_it)))
```

<a id="sym-1630711"></a>

## boost::container::dtl::multialloc_iterator::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 257 · function

```
Iterator & boost::container::dtl::multialloc_iterator::base()
```

Границы Ctags · строки 257–258

```
258 Возвращает m_it
```

<a id="sym-1630712"></a>

## boost::container::dtl::multialloc_iterator::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 260 · function

```
const Iterator & boost::container::dtl::multialloc_iterator::base() const
```

Границы Ctags · строки 260–261

```
261 Возвращает m_it
```

<a id="sym-1630713"></a>

## boost::container::dtl::multialloc_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 266 · function

```
void boost::container::dtl::multialloc_iterator::increment()
```

AST · строки 266–267

```
267 Операция — ++m_it
```

<a id="sym-1630714"></a>

## boost::container::dtl::multialloc_iterator::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 269 · function

```
void boost::container::dtl::multialloc_iterator::decrement()
```

AST · строки 269–270

```
270 Операция — --m_it
```

<a id="sym-1630715"></a>

## boost::container::dtl::multialloc_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 272 · function

```
bool boost::container::dtl::multialloc_iterator::equal(const multialloc_iterator & other) const
```

Результат определяет оператор == для левого операнда m_it и правого операнда other.m_it.

AST · строки 272–273

```
273 Возвращает m_it == other.m_it
```

<a id="sym-1630716"></a>

## boost::container::dtl::multialloc_iterator::less

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 275 · function

```
bool boost::container::dtl::multialloc_iterator::less(const multialloc_iterator & other) const
```

Результат определяет оператор < для левого операнда other.m_it и правого операнда m_it.

AST · строки 275–276

```
276 Возвращает other.m_it < m_it
```

<a id="sym-1630717"></a>

## boost::container::dtl::multialloc_iterator::advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 278 · function

```
void boost::container::dtl::multialloc_iterator::advance(typename Iterator::difference_type n)
```

Передаёт управление boost::container::iterator_advance с аргументами m_it, n. Сам вызов записан как отдельная инструкция.

AST · строки 278–279

```
279 Вызывает boost::container::iterator_advance(m_it, n)
```

<a id="sym-1630718"></a>

## boost::container::dtl::multialloc_iterator::distance_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 281 · function

```
Iterator::difference_type boost::container::dtl::multialloc_iterator::distance_to(const multialloc_iterator & other) const
```

Возвращает результат boost::container::iterator_distance с аргументами other.m_it, m_it. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–282

```
282 Возвращает boost::container::iterator_distance(other.m_it, m_it)
```

<a id="sym-1630719"></a>

## boost::container::dtl::transform_multiallocation_chain::cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 303 · function

```
pointer boost::container::dtl::transform_multiallocation_chain::cast(const void_pointer & p)
```

Возвращает результат pointer_traits::static_cast_from с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 303–304

```
304 Возвращает pointer_traits::static_cast_from(p)
```

<a id="sym-1630720"></a>

## boost::container::dtl::transform_multiallocation_chain::transform_multiallocation_chain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 312 · function

```
boost::container::dtl::transform_multiallocation_chain::transform_multiallocation_chain()
```

AST · строки 312–314

```
313 Инициализирует — : MultiallocationChain()
314 Пустое тело функции.
```

<a id="sym-1630721"></a>

## boost::container::dtl::transform_multiallocation_chain::transform_multiallocation_chain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 316 · function

```
boost::container::dtl::transform_multiallocation_chain::transform_multiallocation_chain(BOOST_RV_REF (transform_multiallocation_chain)other)
```

Границы Ctags · строки 316–318

```
318 Пустое тело функции.
```

<a id="sym-1630722"></a>

## boost::container::dtl::transform_multiallocation_chain::transform_multiallocation_chain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 320 · function

```
boost::container::dtl::transform_multiallocation_chain::transform_multiallocation_chain(BOOST_RV_REF (MultiallocationChain)other)
```

Границы Ctags · строки 320–322

```
322 Пустое тело функции.
```

<a id="sym-1630723"></a>

## boost::container::dtl::transform_multiallocation_chain::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 324 · function

```
transform_multiallocation_chain & boost::container::dtl::transform_multiallocation_chain::operator =(BOOST_RV_REF (transform_multiallocation_chain)other)
```

Границы Ctags с фрагментами · строки 324–328

```
326 Возвращает static_cast<MultiallocationChain&> (this->MultiallocationChain::operator=(::boost::move(static_cast<MultiallocationChain&>(other))))
```

<a id="sym-1630724"></a>

## boost::container::dtl::transform_multiallocation_chain::push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 330 · function

```
void boost::container::dtl::transform_multiallocation_chain::push_front(const pointer & mem)
```

Передаёт управление this->MultiallocationChain::push_front с аргументами mem. Сам вызов записан как отдельная инструкция.

AST · строки 330–331

```
331 Вызывает this->MultiallocationChain::push_front(mem)
```

<a id="sym-1630725"></a>

## boost::container::dtl::transform_multiallocation_chain::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 333 · function

```
void boost::container::dtl::transform_multiallocation_chain::push_back(const pointer & mem)
```

Возвращает результат this->MultiallocationChain::push_back с аргументами mem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 333–334

```
334 Возвращает this->MultiallocationChain::push_back(mem)
```

<a id="sym-1630726"></a>

## boost::container::dtl::transform_multiallocation_chain::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 336 · function

```
void boost::container::dtl::transform_multiallocation_chain::swap(transform_multiallocation_chain & other_chain)
```

Передаёт управление this->MultiallocationChain::swap с аргументами other_chain. Сам вызов записан как отдельная инструкция.

AST · строки 336–337

```
337 Вызывает this->MultiallocationChain::swap(other_chain)
```

<a id="sym-1630727"></a>

## boost::container::dtl::transform_multiallocation_chain::splice_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 339 · function

```
void boost::container::dtl::transform_multiallocation_chain::splice_after(iterator after_this,transform_multiallocation_chain & x,iterator before_b,iterator before_e,size_type n)
```

AST · строки 339–340

```
340 Вызывает this->MultiallocationChain::splice_after(after_this.base(), x, before_b.base(), before_e.base(), n)
```

<a id="sym-1630728"></a>

## boost::container::dtl::transform_multiallocation_chain::incorporate_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 342 · function

```
void boost::container::dtl::transform_multiallocation_chain::incorporate_after(iterator after_this,pointer b,pointer before_e,size_type n)
```

AST · строки 342–343

```
343 Вызывает this->MultiallocationChain::incorporate_after(after_this.base(), b, before_e, n)
```

<a id="sym-1630729"></a>

## boost::container::dtl::transform_multiallocation_chain::pop_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 345 · function

```
pointer boost::container::dtl::transform_multiallocation_chain::pop_front()
```

AST · строки 345–346

```
346 Возвращает cast(this->MultiallocationChain::pop_front())
```

<a id="sym-1630730"></a>

## boost::container::dtl::transform_multiallocation_chain::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 348 · function

```
bool boost::container::dtl::transform_multiallocation_chain::empty() const
```

Возвращает результат this->MultiallocationChain::empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 348–349

```
349 Возвращает this->MultiallocationChain::empty()
```

<a id="sym-1630731"></a>

## boost::container::dtl::transform_multiallocation_chain::before_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 351 · function

```
iterator boost::container::dtl::transform_multiallocation_chain::before_begin()
```

AST · строки 351–352

```
352 Возвращает iterator(this->MultiallocationChain::before_begin())
```

<a id="sym-1630732"></a>

## boost::container::dtl::transform_multiallocation_chain::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 354 · function

```
iterator boost::container::dtl::transform_multiallocation_chain::begin()
```

AST · строки 354–355

```
355 Возвращает iterator(this->MultiallocationChain::begin())
```

<a id="sym-1630733"></a>

## boost::container::dtl::transform_multiallocation_chain::last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 357 · function

```
iterator boost::container::dtl::transform_multiallocation_chain::last()
```

AST · строки 357–358

```
358 Возвращает iterator(this->MultiallocationChain::last())
```

<a id="sym-1630734"></a>

## boost::container::dtl::transform_multiallocation_chain::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 360 · function

```
iterator boost::container::dtl::transform_multiallocation_chain::end()
```

AST · строки 360–361

```
361 Возвращает iterator(this->MultiallocationChain::end())
```

<a id="sym-1630735"></a>

## boost::container::dtl::transform_multiallocation_chain::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 363 · function

```
size_type boost::container::dtl::transform_multiallocation_chain::size() const
```

Возвращает результат this->MultiallocationChain::size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 363–364

```
364 Возвращает this->MultiallocationChain::size()
```

<a id="sym-1630736"></a>

## boost::container::dtl::transform_multiallocation_chain::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 366 · function

```
void boost::container::dtl::transform_multiallocation_chain::clear()
```

Передаёт управление this->MultiallocationChain::clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 366–367

```
367 Вызывает this->MultiallocationChain::clear()
```

<a id="sym-1630737"></a>

## boost::container::dtl::transform_multiallocation_chain::insert_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 369 · function

```
iterator boost::container::dtl::transform_multiallocation_chain::insert_after(iterator it,pointer m)
```

AST · строки 369–370

```
370 Возвращает iterator(this->MultiallocationChain::insert_after(it.base(), m))
```

<a id="sym-1630738"></a>

## boost::container::dtl::transform_multiallocation_chain::iterator_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 372 · function

```
iterator boost::container::dtl::transform_multiallocation_chain::iterator_to(const pointer & p)
```

AST · строки 372–373

```
373 Возвращает iterator(MultiallocationChain::iterator_to(p))
```

<a id="sym-1630739"></a>

## boost::container::dtl::transform_multiallocation_chain::extract_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/multiallocation_chain.hpp, строка 375 · function

```
pointer_pair boost::container::dtl::transform_multiallocation_chain::extract_data()
```

AST · строки 375–379

```
377 Объявляет — typename MultiallocationChain::pointer_pair data(this->MultiallocationChain::extract_data());
378 Возвращает pointer_pair(cast(data.first), cast(data.second))
```

<a id="sym-1630740"></a>

## boost_container_x86_cas_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/mutex.hpp, строка 86 · function

```
int boost_container_x86_cas_lock(int * sl)
```

AST · строки 86–95

```
87 Объявляет — int ret;
88 Объявляет — int val = 1;
89 Объявляет — int cmp = 0;
90 Операция — __asm__ __volatile__ ("lock; cmpxchgl %1, %2" : "=a" (ret) : "r" (val), "m" (*(sl)), "0"(cmp) : "memory", "cc")
94 Возвращает ret
```

<a id="sym-1630741"></a>

## boost_container_x86_clear_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/mutex.hpp, строка 97 · function

```
void boost_container_x86_clear_lock(int * sl)
```

AST · строки 97–105

```
98 Вызывает assert(*sl != 0)
99 Объявляет — int prev = 0;
100 Объявляет — int ret;
101 Операция — __asm__ __volatile__ ("lock; xchgl %0, %1" : "=r" (ret) : "m" (*(sl)), "0"(prev) : "memory")
```

<a id="sym-1630742"></a>

## SleepEx

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/mutex.hpp, строка 150 · prototype

```
BOOST_CONTAINERWINAPI_IMPORT boost::container_winapi::DWORD_ BOOST_CONTAINERWINAPI_WINAPI_CC SleepEx(boost::container_winapi::DWORD_ dwMilliseconds,boost::container_winapi::BOOL_ bAlertable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1630743"></a>

## boost_interprocess_spin_acquire_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/mutex.hpp, строка 175 · function

```
int boost_interprocess_spin_acquire_lock(int * sl)
```

AST · строки 175–184

```
176 Объявляет — int spins = 0;
177 Цикл с условием — while (*(volatile int *)sl != 0 || BOOST_CONTAINER_CAS_LOCK(sl))
179   Если ((++spins & BOOST_CONTAINER_SPINS_PER_YIELD) == 0)
180     Операция — SPIN_LOCK_YIELD
183 Возвращает 0
```

<a id="sym-1630744"></a>

## boost::container::dtl::null_mutex::null_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/mutex.hpp, строка 205 · prototype

```
boost::container::dtl::null_mutex::null_mutex(const null_mutex &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1630745"></a>

## boost::container::dtl::null_mutex::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/mutex.hpp, строка 206 · prototype

```
void boost::container::dtl::null_mutex::operator =(const null_mutex &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1630746"></a>

## boost::container::dtl::null_mutex::null_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/mutex.hpp, строка 209 · function

```
boost::container::dtl::null_mutex::null_mutex()
```

AST · строки 209–209

```
209 Пустое тело функции.
```

<a id="sym-1630747"></a>

## boost::container::dtl::null_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/mutex.hpp, строка 211 · function

```
void boost::container::dtl::null_mutex::lock()
```

AST · строки 211–211

```
211 Пустое тело функции.
```

<a id="sym-1630748"></a>

## boost::container::dtl::null_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/mutex.hpp, строка 212 · function

```
void boost::container::dtl::null_mutex::unlock()
```

AST · строки 212–212

```
212 Пустое тело функции.
```

<a id="sym-1630749"></a>

## boost::container::dtl::scoped_lock::scoped_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/mutex.hpp, строка 286 · function

```
boost::container::dtl::scoped_lock::scoped_lock(Mutex & m)
```

AST · строки 286–288

```
287 Инициализирует — : m_(m)
288 Вызывает m_.lock()
```

<a id="sym-1630750"></a>

## boost::container::dtl::scoped_lock::~scoped_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/mutex.hpp, строка 289 · function

```
boost::container::dtl::scoped_lock::~scoped_lock()
```

Передаёт управление m_.unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 289–290

```
290 Вызывает m_.unlock()
```

<a id="sym-1630751"></a>

## boost::container::dtl::grow_factor_ratio::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/next_capacity.hpp, строка 42 · function

```
SizeType boost::container::dtl::grow_factor_ratio::operator ()(const SizeType cur_cap,const SizeType add_min_cap,const SizeType max_cap) const
```

AST · строки 42–63

```
44 Объявляет — const SizeType overflow_limit = ((SizeType)-1) / Numerator;
46 Объявляет — SizeType new_cap = 0;
48 Если (cur_cap <= overflow_limit)
49   Записывает в new_cap значение SizeType(cur_cap * Numerator / Denominator)
51 Иначе
51   Если (Denominator == 1 || (SizeType(new_cap = cur_cap) / Denominator) > overflow_limit)
52     Записывает в new_cap значение (SizeType)-1
54   Иначе
55     Записывает в new_cap значение SizeType(new_cap*Numerator)
57 Возвращает max_value<SizeType> ( SizeType(Minimum) , max_value<SizeType> ( SizeType(cur_cap+add_min_cap) , min_value<SizeType>(max_cap, new_cap)) )
```

<a id="sym-1630752"></a>

## boost::container::clamp_by_stored_size_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/next_capacity.hpp, строка 81 · function

```
void boost::container::clamp_by_stored_size_type(SizeType &,SizeType)
```

AST · строки 81–82

```
82 Пустое тело функции.
```

<a id="sym-1630753"></a>

## boost::container::clamp_by_stored_size_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/next_capacity.hpp, строка 85 · function

```
void boost::container::clamp_by_stored_size_type(SizeType & s,SomeStoredSizeType)
```

AST · строки 85–89

```
87 Если (s >= SomeStoredSizeType(-1) )
88   Записывает в s значение SomeStoredSizeType(-1)
```

<a id="sym-1630754"></a>

## boost::container::base_node::base_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_alloc_holder.hpp, строка 93 · function

```
boost::container::base_node::base_node(Alloc & a,Args &&...args)
```

AST · строки 93–98

```
94 Инициализирует — : hook_type()
96 Вызывает ::boost::container::allocator_traits<Alloc>::construct (a, &this->get_real_data(), ::boost::forward<Args>(args)...)
```

<a id="sym-1630755"></a>

## boost::container::base_node::base_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_alloc_holder.hpp, строка 117 · function

```
boost::container::base_node::base_node(iterator_arg_t,Alloc & a,It it)
```

AST · строки 117–121

```
118 Инициализирует — : hook_type()
120 Вызывает ::boost::container::construct_in_place(a, &this->get_real_data(), it)
```

<a id="sym-1630756"></a>

## boost::container::base_node::get_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_alloc_holder.hpp, строка 123 · function

```
T & boost::container::base_node::get_data()
```

Границы Ctags · строки 123–124

```
124 Возвращает *move_detail::force_ptr<T*>(&this->m_storage)
```

<a id="sym-1630757"></a>

## boost::container::base_node::get_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_alloc_holder.hpp, строка 126 · function

```
const T & boost::container::base_node::get_data() const
```

Границы Ctags · строки 126–127

```
127 Возвращает *move_detail::launder_cast<const T*>(&this->m_storage)
```

<a id="sym-1630758"></a>

## boost::container::base_node::get_real_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_alloc_holder.hpp, строка 129 · function

```
internal_type & boost::container::base_node::get_real_data()
```

Границы Ctags · строки 129–130

```
130 Возвращает *move_detail::launder_cast<internal_type*>(&this->m_storage)
```

<a id="sym-1630759"></a>

## boost::container::base_node::get_real_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_alloc_holder.hpp, строка 132 · function

```
const internal_type & boost::container::base_node::get_real_data() const
```

Границы Ctags · строки 132–133

```
133 Возвращает *move_detail::launder_cast<const internal_type*>(&this->m_storage)
```

<a id="sym-1630760"></a>

## boost::container::base_node::destructor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_alloc_holder.hpp, строка 141 · function

```
void boost::container::base_node::destructor(Alloc & a)
```

AST · строки 141–146

```
143 Вызывает allocator_traits<Alloc>::destroy (a, &this->get_real_data())
145 Вызывает this->~base_node()
```

<a id="sym-1630761"></a>

## boost::container::base_node::do_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_alloc_holder.hpp, строка 151 · function

```
dtl::enable_if<dtl::is_pair<Pair>,void>::type boost::container::base_node::do_assign(const Pair & p)
```

AST · строки 151–156

```
153 Операция — typedef typename Pair::first_type first_type;
154 Записывает в const_cast<typename dtl::remove_const<first_type>::type &>(this->get_real_data().first) значение p.first
155 Записывает в this->get_real_data().second значение p.second
```

<a id="sym-1630762"></a>

## boost::container::base_node::do_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_alloc_holder.hpp, строка 161 · function

```
dtl::disable_if<dtl::is_pair<V>,void>::type boost::container::base_node::do_assign(const V & v)
```

AST · строки 161–162

```
162 Записывает в this->get_real_data() значение v
```

<a id="sym-1630763"></a>

## boost::container::base_node::do_move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_alloc_holder.hpp, строка 167 · function

```
dtl::enable_if<dtl::is_pair<Pair>,void>::type boost::container::base_node::do_move_assign(Pair & p)
```

AST · строки 167–172

```
169 Операция — typedef typename Pair::first_type first_type;
170 Записывает в const_cast<first_type&>(this->get_real_data().first) значение ::boost::move(p.first)
171 Записывает в this->get_real_data().second значение ::boost::move(p.second)
```

<a id="sym-1630764"></a>

## boost::container::base_node::do_move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_alloc_holder.hpp, строка 177 · function

```
dtl::disable_if<dtl::is_pair<V>,void>::type boost::container::base_node::do_move_assign(V & v)
```

AST · строки 177–178

```
178 Записывает в this->get_real_data() значение ::boost::move(v)
```

<a id="sym-1630765"></a>

## boost::container::base_node::base_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_alloc_holder.hpp, строка 181 · prototype

```
boost::container::base_node::base_node()
```

Реализация для этой записи пока не установлена.

<a id="sym-1630766"></a>

## boost::container::base_node::~base_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_alloc_holder.hpp, строка 183 · function

```
boost::container::base_node::~base_node()
```

AST · строки 183–184

```
184 Пустое тело функции.
```

<a id="sym-1630767"></a>

## boost::container::dtl::node_alloc_holder::node_alloc_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_alloc_holder.hpp, строка 261 · function

```
boost::container::dtl::node_alloc_holder::node_alloc_holder()
```

AST · строки 261–262

```
262 Пустое тело функции.
```

<a id="sym-1630768"></a>

## boost::container::dtl::node_alloc_holder::node_alloc_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_alloc_holder.hpp, строка 264 · function

```
boost::container::dtl::node_alloc_holder::node_alloc_holder(const intrusive_bucket_traits & bt)
```

AST · строки 264–266

```
265 Инициализирует — : m_icont(bt)
266 Пустое тело функции.
```

<a id="sym-1630769"></a>

## boost::container::dtl::node_alloc_holder::node_alloc_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_alloc_holder.hpp, строка 268 · function

```
boost::container::dtl::node_alloc_holder::node_alloc_holder(const ValAlloc & a)
```

AST · строки 268–270

```
269 Инициализирует — : NodeAlloc(a)
270 Пустое тело функции.
```

<a id="sym-1630770"></a>

## boost::container::dtl::node_alloc_holder::node_alloc_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_alloc_holder.hpp, строка 272 · function

```
boost::container::dtl::node_alloc_holder::node_alloc_holder(const intrusive_bucket_traits & bt,const ValAlloc & a)
```

AST · строки 272–275

```
273 Инициализирует — : NodeAlloc(a) , m_icont(bt)
275 Пустое тело функции.
```

<a id="sym-1630771"></a>

## boost::container::dtl::node_alloc_holder::node_alloc_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_alloc_holder.hpp, строка 278 · function

```
boost::container::dtl::node_alloc_holder::node_alloc_holder(const intrusive_key_compare & c,const ValAlloc & a)
```

AST · строки 278–280

```
279 Инициализирует — : NodeAlloc(a), m_icont(c)
280 Пустое тело функции.
```

<a id="sym-1630772"></a>

## boost::container::dtl::node_alloc_holder::node_alloc_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_alloc_holder.hpp, строка 282 · function

```
boost::container::dtl::node_alloc_holder::node_alloc_holder(const intrusive_bucket_traits & bt,const val_hasher & hf,const val_equal & eql,const ValAlloc & a)
```

AST · строки 282–287

```
283 Инициализирует — : NodeAlloc(a) , m_icont(bt , typename ICont::hasher(hf) , typename ICont::key_equal(eql))
287 Пустое тело функции.
```

<a id="sym-1630773"></a>

## boost::container::dtl::node_alloc_holder::node_alloc_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_alloc_holder.hpp, строка 289 · function

```
boost::container::dtl::node_alloc_holder::node_alloc_holder(const intrusive_bucket_traits & bt,const val_hasher & hf,const ValAlloc & a)
```

AST · строки 289–294

```
290 Инициализирует — : NodeAlloc(a) , m_icont(bt , typename ICont::hasher(hf) , typename ICont::key_equal())
294 Пустое тело функции.
```

<a id="sym-1630774"></a>

## boost::container::dtl::node_alloc_holder::node_alloc_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_alloc_holder.hpp, строка 296 · function

```
boost::container::dtl::node_alloc_holder::node_alloc_holder(const intrusive_bucket_traits & bt,const val_hasher & hf)
```

AST · строки 296–300

```
297 Инициализирует — : m_icont(bt , typename ICont::hasher(hf) , typename ICont::key_equal())
300 Пустое тело функции.
```

<a id="sym-1630775"></a>

## boost::container::dtl::node_alloc_holder::node_alloc_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_alloc_holder.hpp, строка 302 · function

```
boost::container::dtl::node_alloc_holder::node_alloc_holder(const node_alloc_holder & x)
```

AST · строки 302–304

```
303 Инициализирует — : NodeAlloc(NodeAllocTraits::select_on_container_copy_construction(x.node_alloc()))
304 Пустое тело функции.
```

<a id="sym-1630776"></a>

## boost::container::dtl::node_alloc_holder::node_alloc_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_alloc_holder.hpp, строка 306 · function

```
boost::container::dtl::node_alloc_holder::node_alloc_holder(const node_alloc_holder & x,const intrusive_key_compare & c)
```

AST · строки 306–309

```
307 Инициализирует — : NodeAlloc(NodeAllocTraits::select_on_container_copy_construction(x.node_alloc())) , m_icont(c)
309 Пустое тело функции.
```

<a id="sym-1630777"></a>

## boost::container::dtl::node_alloc_holder::node_alloc_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_alloc_holder.hpp, строка 311 · function

```
boost::container::dtl::node_alloc_holder::node_alloc_holder(const node_alloc_holder & x,const intrusive_bucket_traits & bt,const val_hasher & hf,const val_equal & eql)
```

AST · строки 311–316

```
312 Инициализирует — : NodeAlloc(NodeAllocTraits::select_on_container_copy_construction(x.node_alloc())) , m_icont( bt , typename ICont::hasher(hf) , typename ICont::key_equal(eql))
316 Пустое тело функции.
```

<a id="sym-1630778"></a>

## boost::container::dtl::node_alloc_holder::node_alloc_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_alloc_holder.hpp, строка 318 · function

```
boost::container::dtl::node_alloc_holder::node_alloc_holder(const val_hasher & hf,const intrusive_bucket_traits & bt,const val_equal & eql)
```

AST · строки 318–322

```
319 Инициализирует — : m_icont(bt , typename ICont::hasher(hf) , typename ICont::key_equal(eql))
322 Пустое тело функции.
```

<a id="sym-1630779"></a>

## boost::container::dtl::node_alloc_holder::node_alloc_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_alloc_holder.hpp, строка 324 · function

```
boost::container::dtl::node_alloc_holder::node_alloc_holder(BOOST_RV_REF (node_alloc_holder)x)
```

AST · строки 324–326

```
325 Инициализирует — : NodeAlloc(boost::move(BOOST_MOVE_TO_LV(x).node_alloc()))
326 Вызывает this->icont().swap(x.icont())
```

<a id="sym-1630780"></a>

## boost::container::dtl::node_alloc_holder::node_alloc_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_alloc_holder.hpp, строка 328 · function

```
boost::container::dtl::node_alloc_holder::node_alloc_holder(const intrusive_key_compare & c)
```

AST · строки 328–330

```
329 Инициализирует — : m_icont(c)
330 Пустое тело функции.
```

<a id="sym-1630781"></a>

## boost::container::dtl::node_alloc_holder::node_alloc_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_alloc_holder.hpp, строка 333 · function

```
boost::container::dtl::node_alloc_holder::node_alloc_holder(BOOST_RV_REF (node_alloc_holder)x,const intrusive_key_compare & c)
```

AST · строки 333–335

```
334 Инициализирует — : NodeAlloc(boost::move(BOOST_MOVE_TO_LV(x).node_alloc())), m_icont(c)
335 Вызывает this->icont().swap(x.icont())
```

<a id="sym-1630782"></a>

## boost::container::dtl::node_alloc_holder::node_alloc_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_alloc_holder.hpp, строка 337 · function

```
boost::container::dtl::node_alloc_holder::node_alloc_holder(BOOST_RV_REF (node_alloc_holder)x,const intrusive_bucket_traits & bt,const val_hasher & hf,const val_equal & eql)
```

AST · строки 337–342

```
338 Инициализирует — : NodeAlloc(boost::move(BOOST_MOVE_TO_LV(x).node_alloc())) , m_icont( bt , typename ICont::hasher(hf) , typename ICont::key_equal(eql))
342 Вызывает this->icont().swap(BOOST_MOVE_TO_LV(x).icont())
```

<a id="sym-1630783"></a>

## boost::container::dtl::node_alloc_holder::copy_assign_alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_alloc_holder.hpp, строка 344 · function

```
void boost::container::dtl::node_alloc_holder::copy_assign_alloc(const node_alloc_holder & x)
```

AST · строки 344–349

```
346 Объявляет — dtl::bool_<allocator_traits_type::propagate_on_container_copy_assignment::value> flag;
347 Вызывает dtl::assign_alloc( static_cast<NodeAlloc &>(*this) , static_cast<const NodeAlloc &>(x), flag)
```

<a id="sym-1630784"></a>

## boost::container::dtl::node_alloc_holder::move_assign_alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_alloc_holder.hpp, строка 351 · function

```
void boost::container::dtl::node_alloc_holder::move_assign_alloc(node_alloc_holder & x)
```

AST · строки 351–356

```
353 Объявляет — dtl::bool_<allocator_traits_type::propagate_on_container_move_assignment::value> flag;
354 Вызывает dtl::move_alloc( static_cast<NodeAlloc &>(*this) , static_cast<NodeAlloc &>(x), flag)
```

<a id="sym-1630785"></a>

## boost::container::dtl::node_alloc_holder::~node_alloc_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_alloc_holder.hpp, строка 358 · function

```
boost::container::dtl::node_alloc_holder::~node_alloc_holder()
```

AST · строки 358–359

```
359 Вызывает this->clear(alloc_version())
```

<a id="sym-1630786"></a>

## boost::container::dtl::node_alloc_holder::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_alloc_holder.hpp, строка 361 · function

```
size_type boost::container::dtl::node_alloc_holder::max_size() const
```

AST · строки 361–362

```
362 Возвращает allocator_traits_type::max_size(this->node_alloc())
```

<a id="sym-1630787"></a>

## boost::container::dtl::node_alloc_holder::allocate_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_alloc_holder.hpp, строка 364 · function

```
NodePtr boost::container::dtl::node_alloc_holder::allocate_one()
```

AST · строки 364–365

```
365 Возвращает AllocVersionTraits::allocate_one(this->node_alloc())
```

<a id="sym-1630788"></a>

## boost::container::dtl::node_alloc_holder::deallocate_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_alloc_holder.hpp, строка 367 · function

```
void boost::container::dtl::node_alloc_holder::deallocate_one(const NodePtr & p)
```

AST · строки 367–368

```
368 Вызывает AllocVersionTraits::deallocate_one(this->node_alloc(), p)
```

<a id="sym-1630789"></a>

## boost::container::dtl::node_alloc_holder::create_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_alloc_holder.hpp, строка 373 · function

```
NodePtr boost::container::dtl::node_alloc_holder::create_node(Args &&...args)
```

AST · строки 373–382

```
375 Объявляет — NodePtr p = this->allocate_one();
376 Объявляет — NodeAlloc &nalloc = this->node_alloc();
377 Объявляет — Deallocator node_deallocator(p, nalloc);
378 Операция — ::new(boost::movelib::iterator_to_raw_pointer(p), boost_container_new_t()) Node(nalloc, boost::forward<Args>(args)...)
380 Вызывает node_deallocator.release()
381 Возвращает (p)
```

<a id="sym-1630790"></a>

## boost::container::dtl::node_alloc_holder::BOOST_MOVE_ITERATE_0TO9

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_alloc_holder.hpp, строка 399 · function

```
boost::container::dtl::node_alloc_holder::BOOST_MOVE_ITERATE_0TO9(BOOST_CONTAINER_NODE_ALLOC_HOLDER_CONSTRUCT_IMPL)
```

Границы Ctags · строки 399–414

```
407 Объявляет — NodePtr p = this->allocate_one();
408 Объявляет — NodeAlloc &nalloc = this->node_alloc();
409 Объявляет — Deallocator node_deallocator(p, nalloc);
410 Операция — ::new(boost::movelib::iterator_to_raw_pointer(p), boost_container_new_t()) Node(iterator_arg_t(), nalloc, it)
412 Вызывает node_deallocator.release()
413 Возвращает (p)
```

<a id="sym-1630791"></a>

## boost::container::dtl::node_alloc_holder::create_node_from_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_alloc_holder.hpp, строка 417 · function

```
NodePtr boost::container::dtl::node_alloc_holder::create_node_from_key(BOOST_FWD_REF (KeyConvertible)key)
```

AST с фрагментами · строки 417–441

```
419 Объявляет — NodePtr p = this->allocate_one();
420 Операция — BOOST_CONTAINER_TRY{ ::new(boost::movelib::iterator_to_raw_pointer(p), boost_container_new_t()) Node
422 Объявляет — NodeAlloc &na = this->node_alloc();
423 Вызывает node_allocator_traits_type::construct (na, dtl::addressof(p->get_real_data().first), boost::forward<KeyConvertible>(key))
425 Операция — BOOST_CONTAINER_TRY{ node_allocator_traits_type::construct(na, dtl::addressof(p->get_real_data().second))
```

<a id="sym-1630792"></a>

## boost::container::dtl::node_alloc_holder::destroy_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_alloc_holder.hpp, строка 443 · function

```
void boost::container::dtl::node_alloc_holder::destroy_node(const NodePtr & nodep)
```

AST · строки 443–447

```
445 Вызывает boost::movelib::to_raw_pointer(nodep)->destructor(this->node_alloc())
446 Вызывает this->deallocate_one(nodep)
```

<a id="sym-1630793"></a>

## boost::container::dtl::node_alloc_holder::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_alloc_holder.hpp, строка 449 · function

```
void boost::container::dtl::node_alloc_holder::swap(node_alloc_holder & x)
```

AST · строки 449–454

```
451 Вызывает this->icont().swap(x.icont())
452 Объявляет — dtl::bool_<allocator_traits_type::propagate_on_container_swap::value> flag;
453 Вызывает dtl::swap_alloc(this->node_alloc(), x.node_alloc(), flag)
```

<a id="sym-1630794"></a>

## boost::container::dtl::node_alloc_holder::allocate_many_and_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_alloc_holder.hpp, строка 457 · function

```
void boost::container::dtl::node_alloc_holder::allocate_many_and_construct(FwdIterator beg,size_type n,Inserter inserter)
```

AST с фрагментами · строки 457–500

```
460 Если (n)
461   Операция — typedef typename node_allocator_version_traits_type::multiallocation_chain multiallocation_chain_t;
464   Операция — typedef typename multiallocation_chain_t::iterator multialloc_iterator_t;
465   Объявляет — multiallocation_chain_t chain;
466   Объявляет — NodeAlloc &nalloc = this->node_alloc();
467   Вызывает node_allocator_version_traits_type::allocate_individual(nalloc, n, chain)
468   Объявляет — multialloc_iterator_t itbeg = chain.begin();
469   Объявляет — multialloc_iterator_t itlast = chain.last();
470   Вызывает chain.clear()
472   Объявляет — Node *p = 0;
473   Операция — BOOST_CONTAINER_TRY{ Deallocator node_deallocator(NodePtr(), nalloc)
475   Объявляет — dtl::scoped_node_destructor<NodeAlloc> sdestructor(nalloc, 0);
476   Цикл с условием — while(n)
477     Операция — --n
478     Записывает в p значение boost::movelib::iterator_to_raw_pointer(itbeg)
479     Операция — ++itbeg
481     Операция — ::new(boost::movelib::iterator_to_raw_pointer(p), boost_container_new_t()) Node(iterator_arg_t(), nalloc, beg)
483     Вызывает sdestructor.set(p)
484     Операция — ++beg
487     Вызывает inserter(*p)
488     Вызывает sdestructor.release()
490   Вызывает sdestructor.release()
491   Вызывает node_deallocator.release()
493 Вложенное определение — BOOST_CONTAINER_CATCH(...){
```

<a id="sym-1630795"></a>

## boost::container::dtl::node_alloc_holder::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_alloc_holder.hpp, строка 502 · function

```
void boost::container::dtl::node_alloc_holder::clear(version_1)
```

AST · строки 502–503

```
503 Вызывает this->icont().clear_and_dispose(Destroyer(this->node_alloc()))
```

<a id="sym-1630796"></a>

## boost::container::dtl::node_alloc_holder::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_alloc_holder.hpp, строка 505 · function

```
void boost::container::dtl::node_alloc_holder::clear(version_2)
```

AST · строки 505–513

```
507 Объявляет — typename NodeAlloc::multiallocation_chain chain;
508 Объявляет — allocator_node_destroyer_and_chain_builder<NodeAlloc> builder(this->node_alloc(), chain);
509 Вызывает this->icont().clear_and_dispose(builder)
511 Если (!chain.empty())
512   Вызывает this->node_alloc().deallocate_individual(chain)
```

<a id="sym-1630797"></a>

## boost::container::dtl::node_alloc_holder::erase_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_alloc_holder.hpp, строка 515 · function

```
icont_iterator boost::container::dtl::node_alloc_holder::erase_range(const icont_iterator & first,const icont_iterator & last,version_1)
```

AST · строки 515–516

```
516 Возвращает this->icont().erase_and_dispose(first, last, Destroyer(this->node_alloc()))
```

<a id="sym-1630798"></a>

## boost::container::dtl::node_alloc_holder::erase_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_alloc_holder.hpp, строка 518 · function

```
icont_iterator boost::container::dtl::node_alloc_holder::erase_range(const icont_iterator & first,const icont_iterator & last,version_2)
```

AST · строки 518–526

```
520 Объявляет — NodeAlloc & nalloc = this->node_alloc();
521 Объявляет — typename NodeAlloc::multiallocation_chain chain;
522 Объявляет — allocator_node_destroyer_and_chain_builder<NodeAlloc> chain_builder(nalloc, chain);
523 Объявляет — icont_iterator ret_it = this->icont().erase_and_dispose(first, last, chain_builder);
524 Вызывает nalloc.deallocate_individual(chain)
525 Возвращает ret_it
```

<a id="sym-1630799"></a>

## boost::container::dtl::node_alloc_holder::erase_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_alloc_holder.hpp, строка 529 · function

```
size_type boost::container::dtl::node_alloc_holder::erase_key(const Key & k,version_1)
```

AST · строки 529–530

```
530 Возвращает this->icont().erase_and_dispose(k, Destroyer(this->node_alloc()))
```

<a id="sym-1630800"></a>

## boost::container::dtl::node_alloc_holder::erase_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_alloc_holder.hpp, строка 533 · function

```
size_type boost::container::dtl::node_alloc_holder::erase_key(const Key & k,version_2)
```

AST · строки 533–537

```
535 Объявляет — allocator_multialloc_chain_node_deallocator<NodeAlloc> chain_holder(this->node_alloc());
536 Возвращает this->icont().erase_and_dispose(k, chain_holder.get_chain_builder())
```

<a id="sym-1630801"></a>

## boost::container::dtl::node_alloc_holder::erase_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_alloc_holder.hpp, строка 540 · function

```
size_type boost::container::dtl::node_alloc_holder::erase_key(const Key & k,KeyCompare cmp,version_1)
```

AST · строки 540–543

```
542 Возвращает this->icont().erase_and_dispose(k, cmp, Destroyer(this->node_alloc()))
```

<a id="sym-1630802"></a>

## boost::container::dtl::node_alloc_holder::erase_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_alloc_holder.hpp, строка 546 · function

```
size_type boost::container::dtl::node_alloc_holder::erase_key(const Key & k,KeyCompare cmp,version_2)
```

AST · строки 546–550

```
548 Объявляет — allocator_multialloc_chain_node_deallocator<NodeAlloc> chain_holder(this->node_alloc());
549 Возвращает this->icont().erase_and_dispose(k, cmp, chain_holder.get_chain_builder())
```

<a id="sym-1630803"></a>

## boost::container::dtl::node_alloc_holder::cloner::cloner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_alloc_holder.hpp, строка 555 · function

```
boost::container::dtl::node_alloc_holder::cloner::cloner(node_alloc_holder & holder)
```

AST · строки 555–557

```
556 Инициализирует — : m_holder(holder)
557 Пустое тело функции.
```

<a id="sym-1630804"></a>

## boost::container::dtl::node_alloc_holder::cloner::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_alloc_holder.hpp, строка 559 · function

```
NodePtr boost::container::dtl::node_alloc_holder::cloner::operator ()(const Node & other) const
```

AST · строки 559–560

```
560 Возвращает m_holder.create_node(other.get_real_data())
```

<a id="sym-1630805"></a>

## boost::container::dtl::node_alloc_holder::move_cloner::move_cloner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_alloc_holder.hpp, строка 567 · function

```
boost::container::dtl::node_alloc_holder::move_cloner::move_cloner(node_alloc_holder & holder)
```

AST · строки 567–569

```
568 Инициализирует — : m_holder(holder)
569 Пустое тело функции.
```

<a id="sym-1630806"></a>

## boost::container::dtl::node_alloc_holder::move_cloner::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_alloc_holder.hpp, строка 571 · function

```
NodePtr boost::container::dtl::node_alloc_holder::move_cloner::operator ()(Node & other)
```

AST · строки 571–574

```
573 Возвращает m_holder.create_node(::boost::move(other.get_real_data()))
```

<a id="sym-1630807"></a>

## boost::container::dtl::node_alloc_holder::non_const_icont

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_alloc_holder.hpp, строка 579 · function

```
ICont & boost::container::dtl::node_alloc_holder::non_const_icont() const
```

Границы Ctags · строки 579–580

```
580 Возвращает const_cast<ICont&>(this->m_icont)
```

<a id="sym-1630808"></a>

## boost::container::dtl::node_alloc_holder::node_alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_alloc_holder.hpp, строка 582 · function

```
NodeAlloc & boost::container::dtl::node_alloc_holder::node_alloc()
```

Границы Ctags · строки 582–583

```
583 Возвращает static_cast<NodeAlloc &>(*this)
```

<a id="sym-1630809"></a>

## boost::container::dtl::node_alloc_holder::node_alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_alloc_holder.hpp, строка 585 · function

```
const NodeAlloc & boost::container::dtl::node_alloc_holder::node_alloc() const
```

Границы Ctags · строки 585–586

```
586 Возвращает static_cast<const NodeAlloc &>(*this)
```

<a id="sym-1630810"></a>

## boost::container::dtl::node_alloc_holder::icont

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_alloc_holder.hpp, строка 589 · function

```
ICont & boost::container::dtl::node_alloc_holder::icont()
```

Границы Ctags · строки 589–590

```
590 Возвращает this->m_icont
```

<a id="sym-1630811"></a>

## boost::container::dtl::node_alloc_holder::icont

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_alloc_holder.hpp, строка 592 · function

```
const ICont & boost::container::dtl::node_alloc_holder::icont() const
```

Границы Ctags · строки 592–593

```
593 Возвращает this->m_icont
```

<a id="sym-1630812"></a>

## boost::container::dtl::key_of_node::key_of_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_alloc_holder.hpp, строка 605 · function

```
boost::container::dtl::key_of_node::key_of_node()
```

AST · строки 605–606

```
606 Пустое тело функции.
```

<a id="sym-1630813"></a>

## boost::container::dtl::key_of_node::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_alloc_holder.hpp, строка 608 · function

```
const type & boost::container::dtl::key_of_node::operator ()(const Node & x) const
```

Границы Ctags с фрагментами · строки 608–609

```
609 Возвращает this->KeyOfValue::operator()(x.get_data())
```

<a id="sym-1630814"></a>

## boost::container::dtl::private_node_pool::private_node_pool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_pool.hpp, строка 50 · prototype

```
boost::container::dtl::private_node_pool::private_node_pool(const private_node_pool &)
```

Комментарий исходника

```
Non-copyable
```

<a id="sym-1630815"></a>

## boost::container::dtl::private_node_pool::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_pool.hpp, строка 51 · prototype

```
private_node_pool & boost::container::dtl::private_node_pool::operator =(const private_node_pool &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1630816"></a>

## boost::container::dtl::private_node_pool::private_node_pool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_pool.hpp, строка 58 · function

```
boost::container::dtl::private_node_pool::private_node_pool()
```

AST · строки 58–60

```
59 Инициализирует — : base_t(0, NodeSize, NodesPerBlock)
60 Пустое тело функции.
```

<a id="sym-1630817"></a>

## boost::container::dtl::shared_node_pool::shared_node_pool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_pool.hpp, строка 78 · function

```
boost::container::dtl::shared_node_pool::shared_node_pool()
```

AST · строки 78–79

```
79 Инициализирует — : private_node_allocator_t()
79 Пустое тело функции.
```

<a id="sym-1630818"></a>

## boost::container::dtl::shared_node_pool::~shared_node_pool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_pool.hpp, строка 82 · function

```
boost::container::dtl::shared_node_pool::~shared_node_pool()
```

AST · строки 82–83

```
83 Пустое тело функции.
```

<a id="sym-1630819"></a>

## boost::container::dtl::shared_node_pool::allocate_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_pool.hpp, строка 86 · function

```
void * boost::container::dtl::shared_node_pool::allocate_node()
```

AST · строки 86–92

```
89 Объявляет — scoped_lock<default_mutex> guard(mutex_);
91 Возвращает private_node_allocator_t::allocate_node()
```

<a id="sym-1630820"></a>

## boost::container::dtl::shared_node_pool::deallocate_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_pool.hpp, строка 95 · function

```
void boost::container::dtl::shared_node_pool::deallocate_node(void * ptr)
```

AST · строки 95–101

```
98 Объявляет — scoped_lock<default_mutex> guard(mutex_);
100 Вызывает private_node_allocator_t::deallocate_node(ptr)
```

<a id="sym-1630821"></a>

## boost::container::dtl::shared_node_pool::allocate_nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_pool.hpp, строка 105 · function

```
void boost::container::dtl::shared_node_pool::allocate_nodes(const std::size_t n,multiallocation_chain & chain)
```

AST · строки 105–111

```
108 Объявляет — scoped_lock<default_mutex> guard(mutex_);
110 Возвращает private_node_allocator_t::allocate_nodes(n, chain)
```

<a id="sym-1630822"></a>

## boost::container::dtl::shared_node_pool::deallocate_nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_pool.hpp, строка 113 · function

```
void boost::container::dtl::shared_node_pool::deallocate_nodes(multiallocation_chain & chain)
```

AST · строки 113–119

```
116 Объявляет — scoped_lock<default_mutex> guard(mutex_);
118 Вызывает private_node_allocator_t::deallocate_nodes(chain)
```

<a id="sym-1630823"></a>

## boost::container::dtl::shared_node_pool::deallocate_free_blocks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_pool.hpp, строка 122 · function

```
void boost::container::dtl::shared_node_pool::deallocate_free_blocks()
```

AST · строки 122–128

```
125 Объявляет — scoped_lock<default_mutex> guard(mutex_);
127 Вызывает private_node_allocator_t::deallocate_free_blocks()
```

<a id="sym-1630824"></a>

## boost::container::dtl::shared_node_pool::purge_blocks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_pool.hpp, строка 131 · function

```
void boost::container::dtl::shared_node_pool::purge_blocks()
```

AST · строки 131–137

```
134 Объявляет — scoped_lock<default_mutex> guard(mutex_);
136 Вызывает private_node_allocator_t::purge_blocks()
```

<a id="sym-1630825"></a>

## boost::container::dtl::shared_node_pool::num_free_nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_pool.hpp, строка 139 · function

```
std::size_t boost::container::dtl::shared_node_pool::num_free_nodes()
```

AST · строки 139–145

```
142 Объявляет — scoped_lock<default_mutex> guard(mutex_);
144 Возвращает private_node_allocator_t::num_free_nodes()
```

<a id="sym-1630826"></a>

## boost::container::dtl::private_node_pool_impl::private_node_pool_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_pool_impl.hpp, строка 47 · prototype

```
boost::container::dtl::private_node_pool_impl::private_node_pool_impl()
```

Комментарий исходника

```
Non-copyable
```

<a id="sym-1630827"></a>

## boost::container::dtl::private_node_pool_impl::private_node_pool_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_pool_impl.hpp, строка 48 · prototype

```
boost::container::dtl::private_node_pool_impl::private_node_pool_impl(const private_node_pool_impl &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1630828"></a>

## boost::container::dtl::private_node_pool_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_pool_impl.hpp, строка 49 · prototype

```
private_node_pool_impl & boost::container::dtl::private_node_pool_impl::operator =(const private_node_pool_impl &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1630829"></a>

## boost::container::dtl::private_node_pool_impl::get_rounded_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_pool_impl.hpp, строка 66 · function

```
size_type boost::container::dtl::private_node_pool_impl::get_rounded_size(size_type orig_size,size_type round_to)
```

AST · строки 66–67

```
67 Возвращает ((orig_size-1)/round_to+1)*round_to
```

<a id="sym-1630830"></a>

## boost::container::dtl::private_node_pool_impl::private_node_pool_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_pool_impl.hpp, строка 75 · function

```
boost::container::dtl::private_node_pool_impl::private_node_pool_impl(segment_manager_base_type * segment_mngr_base,size_type node_size,size_type nodes_per_block)
```

AST · строки 75–84

```
76 Инициализирует — : m_nodes_per_block(nodes_per_block) , m_real_node_size(lcm(node_size, size_type(alignment_of<node_t>::value))) //General purpose allocator , mp_segment_mngr_base(segment_mngr_base) , m_blocklist() , m_freelist() //Debug node count , m_allocated(0)
84 Пустое тело функции.
```

<a id="sym-1630831"></a>

## boost::container::dtl::private_node_pool_impl::~private_node_pool_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_pool_impl.hpp, строка 87 · function

```
boost::container::dtl::private_node_pool_impl::~private_node_pool_impl()
```

Передаёт управление this->purge_blocks без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 87–88

```
88 Вызывает this->purge_blocks()
```

<a id="sym-1630832"></a>

## boost::container::dtl::private_node_pool_impl::get_real_num_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_pool_impl.hpp, строка 90 · function

```
size_type boost::container::dtl::private_node_pool_impl::get_real_num_node() const
```

AST · строки 90–91

```
91 Возвращает m_nodes_per_block
```

<a id="sym-1630833"></a>

## boost::container::dtl::private_node_pool_impl::get_segment_manager_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_pool_impl.hpp, строка 94 · function

```
segment_manager_base_type * boost::container::dtl::private_node_pool_impl::get_segment_manager_base() const
```

Возвращает результат boost::movelib::to_raw_pointer с аргументами mp_segment_mngr_base. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–95

```
95 Возвращает boost::movelib::to_raw_pointer(mp_segment_mngr_base)
```

<a id="sym-1630834"></a>

## boost::container::dtl::private_node_pool_impl::allocate_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_pool_impl.hpp, строка 97 · function

```
void * boost::container::dtl::private_node_pool_impl::allocate_node()
```

Возвращает результат this->priv_alloc_node без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–98

```
98 Возвращает this->priv_alloc_node()
```

<a id="sym-1630835"></a>

## boost::container::dtl::private_node_pool_impl::deallocate_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_pool_impl.hpp, строка 101 · function

```
void boost::container::dtl::private_node_pool_impl::deallocate_node(void * ptr)
```

Передаёт управление this->priv_dealloc_node с аргументами ptr. Сам вызов записан как отдельная инструкция.

AST · строки 101–102

```
102 Вызывает this->priv_dealloc_node(ptr)
```

<a id="sym-1630836"></a>

## boost::container::dtl::private_node_pool_impl::allocate_nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_pool_impl.hpp, строка 105 · function

```
void boost::container::dtl::private_node_pool_impl::allocate_nodes(const size_type n,multiallocation_chain & chain)
```

AST · строки 105–133

```
108 Объявляет — size_type cur_nodes = m_freelist.size();
109 Если (cur_nodes < n)
110   Вызывает this->priv_alloc_block(((n - cur_nodes) - 1)/m_nodes_per_block + 1)
114 Операция — typedef typename free_nodes_t::iterator free_iterator;
115 Объявляет — free_iterator before_last_new_it = m_freelist.before_begin();
116 Цикл — for(size_type j = 0; j != n; ++j)
117   Операция — ++before_last_new_it
121 Объявляет — free_iterator first_node(m_freelist.begin());
122 Объявляет — free_iterator last_node (before_last_new_it);
125 Вызывает m_freelist.erase_after( m_freelist.before_begin() , ++free_iterator(before_last_new_it) , n)
131 Вызывает chain.incorporate_after(chain.before_begin(), &*first_node, &*last_node, n)
132 Обновляет m_allocated операцией += с n
```

<a id="sym-1630837"></a>

## boost::container::dtl::private_node_pool_impl::deallocate_nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_pool_impl.hpp, строка 135 · function

```
void boost::container::dtl::private_node_pool_impl::deallocate_nodes(multiallocation_chain & chain)
```

AST · строки 135–144

```
137 Операция — typedef typename multiallocation_chain::iterator iterator;
138 Объявляет — iterator it(chain.begin()), itend(chain.end());
139 Цикл с условием — while(it != itend)
140   Объявляет — void *pElem = &*it;
141   Операция — ++it
142   Вызывает this->priv_dealloc_node(pElem)
```

<a id="sym-1630838"></a>

## boost::container::dtl::private_node_pool_impl::deallocate_free_blocks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_pool_impl.hpp, строка 147 · function

```
void boost::container::dtl::private_node_pool_impl::deallocate_free_blocks()
```

AST · строки 147–206

```
149 Операция — typedef typename free_nodes_t::iterator nodelist_iterator;
150 Объявляет — typename blockslist_t::iterator bit(m_blocklist.before_begin()), it(m_blocklist.begin()), itend(m_blocklist.end());
153 Объявляет — free_nodes_t backup_list;
154 Объявляет — nodelist_iterator backup_list_last = backup_list.before_begin();
157 Объявляет — size_type blocksize = (get_rounded_size) (m_real_node_size*m_nodes_per_block, (size_type) alignment_of<node_t>::value);
160 Цикл с условием — while(it != itend)
163   Объявляет — free_nodes_t free_nodes;
164   Объявляет — nodelist_iterator last_it = free_nodes.before_begin();
165   Объявляет — const void *addr = get_block_from_hook(&*it, blocksize);
167   Вызывает m_freelist.remove_and_dispose_if (is_between(addr, blocksize), push_in_list(free_nodes, last_it))
172   Если (free_nodes.size() == m_nodes_per_block)
174     Вызывает free_nodes.clear()
175     Записывает в it значение m_blocklist.erase_after(bit)
176     Вызывает mp_segment_mngr_base->deallocate((void*)addr)
180   Иначе
182     Если (backup_list.empty() && !m_freelist.empty())
183       Записывает в backup_list_last значение last_it
186     Вызывает backup_list.splice_after ( backup_list.before_begin() , free_nodes , free_nodes.before_begin() , last_it , free_nodes.size())
192     Записывает в bit значение it
193     Операция — ++it
197 Вызывает BOOST_ASSERT(m_freelist.empty())
200 Вызывает m_freelist.splice_after ( m_freelist.before_begin() , backup_list , backup_list.before_begin() , backup_list_last , backup_list.size())
```

<a id="sym-1630839"></a>

## boost::container::dtl::private_node_pool_impl::num_free_nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_pool_impl.hpp, строка 208 · function

```
size_type boost::container::dtl::private_node_pool_impl::num_free_nodes()
```

Возвращает результат m_freelist.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–209

```
209 Возвращает m_freelist.size()
```

<a id="sym-1630840"></a>

## boost::container::dtl::private_node_pool_impl::purge_blocks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_pool_impl.hpp, строка 213 · function

```
void boost::container::dtl::private_node_pool_impl::purge_blocks()
```

AST · строки 213–228

```
216 Вызывает BOOST_ASSERT(m_allocated==0)
217 Объявляет — size_type blocksize = (get_rounded_size) (m_real_node_size*m_nodes_per_block, (size_type)alignment_of<node_t>::value);
221 Цикл с условием — while(!m_blocklist.empty())
222   Объявляет — void *addr = get_block_from_hook(&m_blocklist.front(), blocksize);
223   Вызывает m_blocklist.pop_front()
224   Вызывает mp_segment_mngr_base->deallocate((void*)addr)
227 Вызывает m_freelist.clear()
```

<a id="sym-1630841"></a>

## boost::container::dtl::private_node_pool_impl::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_pool_impl.hpp, строка 230 · function

```
void boost::container::dtl::private_node_pool_impl::swap(private_node_pool_impl & other)
```

AST · строки 230–238

```
232 Вызывает BOOST_ASSERT(m_nodes_per_block == other.m_nodes_per_block)
233 Вызывает BOOST_ASSERT(m_real_node_size == other.m_real_node_size)
234 Вызывает std::swap(mp_segment_mngr_base, other.mp_segment_mngr_base)
235 Вызывает m_blocklist.swap(other.m_blocklist)
236 Вызывает m_freelist.swap(other.m_freelist)
237 Вызывает std::swap(m_allocated, other.m_allocated)
```

<a id="sym-1630842"></a>

## boost::container::dtl::private_node_pool_impl::push_in_list::push_in_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_pool_impl.hpp, строка 244 · function

```
boost::container::dtl::private_node_pool_impl::push_in_list::push_in_list(free_nodes_t & l,typename free_nodes_t::iterator & it)
```

AST · строки 244–246

```
245 Инициализирует — : slist_(l), last_it_(it)
246 Пустое тело функции.
```

<a id="sym-1630843"></a>

## boost::container::dtl::private_node_pool_impl::push_in_list::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_pool_impl.hpp, строка 248 · function

```
void boost::container::dtl::private_node_pool_impl::push_in_list::operator ()(typename free_nodes_t::pointer p) const
```

AST · строки 248–254

```
250 Вызывает slist_.push_front(*p)
251 Если (slist_.size() == 1)
252   Операция — ++last_it_ = slist_.begin()
```

<a id="sym-1630844"></a>

## boost::container::dtl::private_node_pool_impl::is_between::is_between

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_pool_impl.hpp, строка 266 · function

```
boost::container::dtl::private_node_pool_impl::is_between::is_between(const void * addr,std::size_t size)
```

AST · строки 266–268

```
267 Инициализирует — : beg_(static_cast<const char *>(addr)), end_(beg_+size)
268 Пустое тело функции.
```

<a id="sym-1630845"></a>

## boost::container::dtl::private_node_pool_impl::is_between::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_pool_impl.hpp, строка 270 · function

```
bool boost::container::dtl::private_node_pool_impl::is_between::operator ()(typename free_nodes_t::const_reference v) const
```

AST · строки 270–274

```
272 Возвращает (beg_ <= reinterpret_cast<const char *>(&v) && end_ > reinterpret_cast<const char *>(&v))
```

<a id="sym-1630846"></a>

## boost::container::dtl::private_node_pool_impl::priv_alloc_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_pool_impl.hpp, строка 282 · function

```
node_t * boost::container::dtl::private_node_pool_impl::priv_alloc_node()
```

AST · строки 282–292

```
285 Если (m_freelist.empty())
286   Вызывает this->priv_alloc_block(1)
288 Объявляет — node_t *n = (node_t*)&m_freelist.front();
289 Вызывает m_freelist.pop_front()
290 Операция — ++m_allocated
291 Возвращает n
```

<a id="sym-1630847"></a>

## boost::container::dtl::private_node_pool_impl::priv_dealloc_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_pool_impl.hpp, строка 296 · function

```
void boost::container::dtl::private_node_pool_impl::priv_dealloc_node(void * pElem)
```

AST · строки 296–303

```
299 Объявляет — node_t * to_deallocate = static_cast<node_t*>(pElem);
300 Вызывает m_freelist.push_front(*to_deallocate)
301 Вызывает BOOST_ASSERT(m_allocated>0)
302 Операция — --m_allocated
```

<a id="sym-1630848"></a>

## boost::container::dtl::private_node_pool_impl::priv_alloc_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_pool_impl.hpp, строка 306 · function

```
void boost::container::dtl::private_node_pool_impl::priv_alloc_block(size_type num_blocks)
```

AST с фрагментами · строки 306–333

```
308 Вызывает BOOST_ASSERT(num_blocks > 0)
309 Объявляет — size_type blocksize = (get_rounded_size)(m_real_node_size*m_nodes_per_block, (size_type)alignment_of<node_t>::value);
312 Операция — BOOST_CONTAINER_TRY{ for(size_type i = 0; i != num_blocks; ++i){ //We allocate a new NodeBlock and put it as first //element in the free Node list char *pNode = reinterpret_cast<char*> (mp_segment_mngr_base->allocate(blocksize + sizeof(node_t))); char *pBlock = pNode; m_blocklist.push_front(get_block_hook(pBlock, blocksize)); //We initialize all Nodes in Node Block to insert //them in the free Node list for(size_type j = 0; j < m_nodes_per_block; ++j, pNode += m_real_node_size){ m_freelist.push_front(*new (pNode) node_t); } } }
328 Вложенное определение — BOOST_CONTAINER_CATCH(...){
```

<a id="sym-1630849"></a>

## boost::container::dtl::private_node_pool_impl::deallocate_free_chunks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_pool_impl.hpp, строка 336 · function

```
void boost::container::dtl::private_node_pool_impl::deallocate_free_chunks()
```

Передаёт управление this->deallocate_free_blocks без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 336–337

```
337 Вызывает this->deallocate_free_blocks()
```

<a id="sym-1630850"></a>

## boost::container::dtl::private_node_pool_impl::purge_chunks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_pool_impl.hpp, строка 340 · function

```
void boost::container::dtl::private_node_pool_impl::purge_chunks()
```

Передаёт управление this->purge_blocks без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 340–341

```
341 Вызывает this->purge_blocks()
```

<a id="sym-1630851"></a>

## boost::container::dtl::private_node_pool_impl::get_block_hook

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_pool_impl.hpp, строка 345 · function

```
node_t & boost::container::dtl::private_node_pool_impl::get_block_hook(void * block,size_type blocksize)
```

Границы Ctags · строки 345–348

```
347 Возвращает *move_detail::force_ptr<node_t*>(reinterpret_cast<char*>(block) + blocksize)
```

<a id="sym-1630852"></a>

## boost::container::dtl::private_node_pool_impl::get_block_from_hook

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/node_pool_impl.hpp, строка 351 · function

```
void * boost::container::dtl::private_node_pool_impl::get_block_from_hook(node_t * hook,size_type blocksize)
```

AST · строки 351–354

```
353 Возвращает (reinterpret_cast<char*>(hook) - blocksize)
```

<a id="sym-1630853"></a>

## boost::container::dtl::piecewise_construct_use::piecewise_construct_use

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/pair.hpp, строка 112 · function

```
boost::container::dtl::piecewise_construct_use::piecewise_construct_use()
```

AST · строки 112–113

```
113 Операция — (void)&::boost::container::piecewise_construct
```

<a id="sym-1630854"></a>

## boost::container::dtl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/pair.hpp, строка 119 · prototype

```
void boost::container::dtl::get(T)
```

Реализация для этой записи пока не установлена.

<a id="sym-1630855"></a>

## boost::container::dtl::pair::pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/pair.hpp, строка 165 · function

```
boost::container::dtl::pair::pair()
```

AST · строки 165–169

```
166 Инициализирует — : first(), second()
168 Вызывает BOOST_CONTAINER_STATIC_ASSERT((sizeof(std::pair<T1, T2>) == sizeof(pair<T1, T2>)))
```

<a id="sym-1630856"></a>

## boost::container::dtl::pair::pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/pair.hpp, строка 172 · function

```
boost::container::dtl::pair::pair(const pair & x)
```

AST · строки 172–176

```
173 Инициализирует — : first(x.first), second(x.second)
175 Вызывает BOOST_CONTAINER_STATIC_ASSERT((sizeof(std::pair<T1, T2>) == sizeof(pair<T1, T2>)))
```

<a id="sym-1630857"></a>

## boost::container::dtl::pair::pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/pair.hpp, строка 179 · function

```
boost::container::dtl::pair::pair(BOOST_RV_REF (pair)p)
```

Границы Ctags · строки 179–183

```
182 Вызывает BOOST_CONTAINER_STATIC_ASSERT((sizeof(std::pair<T1, T2>) == sizeof(pair<T1, T2>)))
```

<a id="sym-1630858"></a>

## boost::container::dtl::pair::pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/pair.hpp, строка 186 · function

```
boost::container::dtl::pair::pair(const pair<D,S> & p)
```

AST · строки 186–190

```
187 Инициализирует — : first(p.first), second(p.second)
189 Вызывает BOOST_CONTAINER_STATIC_ASSERT((sizeof(std::pair<T1, T2>) == sizeof(pair<T1, T2>)))
```

<a id="sym-1630859"></a>

## boost::container::dtl::pair::pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/pair.hpp, строка 193 · function

```
boost::container::dtl::pair::pair(BOOST_RV_REF_BEG pair<D,S> BOOST_RV_REF_END p)
```

AST · строки 193–197

```
194 Инициализирует — : first(::boost::move(BOOST_MOVE_TO_LV(p).first)), second(::boost::move(BOOST_MOVE_TO_LV(p).second))
196 Вызывает BOOST_CONTAINER_STATIC_ASSERT((sizeof(std::pair<T1, T2>) == sizeof(pair<T1, T2>)))
```

<a id="sym-1630860"></a>

## boost::container::dtl::pair::pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/pair.hpp, строка 200 · function

```
boost::container::dtl::pair::pair(const T1 & t1,const T2 & t2)
```

AST · строки 200–205

```
201 Инициализирует — : first(t1) , second(t2)
204 Вызывает BOOST_CONTAINER_STATIC_ASSERT((sizeof(std::pair<T1, T2>) == sizeof(pair<T1, T2>)))
```

<a id="sym-1630861"></a>

## boost::container::dtl::pair::pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/pair.hpp, строка 208 · function

```
boost::container::dtl::pair::pair(BOOST_FWD_REF (U)u,BOOST_FWD_REF (V)v)
```

Границы Ctags · строки 208–213

```
212 Вызывает BOOST_CONTAINER_STATIC_ASSERT((sizeof(std::pair<T1, T2>) == sizeof(pair<T1, T2>)))
```

<a id="sym-1630862"></a>

## boost::container::dtl::pair::pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/pair.hpp, строка 216 · function

```
boost::container::dtl::pair::pair(const std::pair<T1,T2> & x)
```

AST · строки 216–220

```
217 Инициализирует — : first(x.first), second(x.second)
219 Вызывает BOOST_CONTAINER_STATIC_ASSERT((sizeof(std::pair<T1, T2>) == sizeof(pair<T1, T2>)))
```

<a id="sym-1630863"></a>

## boost::container::dtl::pair::pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/pair.hpp, строка 223 · function

```
boost::container::dtl::pair::pair(const std::pair<D,S> & p)
```

AST · строки 223–227

```
224 Инициализирует — : first(p.first), second(p.second)
226 Вызывает BOOST_CONTAINER_STATIC_ASSERT((sizeof(std::pair<T1, T2>) == sizeof(pair<T1, T2>)))
```

<a id="sym-1630864"></a>

## boost::container::dtl::pair::pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/pair.hpp, строка 229 · function

```
boost::container::dtl::pair::pair(BOOST_RV_REF_BEG std::pair<T1,T2> BOOST_RV_REF_END p)
```

AST · строки 229–233

```
230 Инициализирует — : first(::boost::move(BOOST_MOVE_TO_LV(p).first)), second(::boost::move(BOOST_MOVE_TO_LV(p).second))
232 Вызывает BOOST_CONTAINER_STATIC_ASSERT((sizeof(std::pair<T1, T2>) == sizeof(pair<T1, T2>)))
```

<a id="sym-1630865"></a>

## boost::container::dtl::pair::pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/pair.hpp, строка 236 · function

```
boost::container::dtl::pair::pair(BOOST_RV_REF_BEG std::pair<D,S> BOOST_RV_REF_END p)
```

AST · строки 236–240

```
237 Инициализирует — : first(::boost::move(BOOST_MOVE_TO_LV(p).first)), second(::boost::move(BOOST_MOVE_TO_LV(p).second))
239 Вызывает BOOST_CONTAINER_STATIC_ASSERT((sizeof(std::pair<T1, T2>) == sizeof(pair<T1, T2>)))
```

<a id="sym-1630866"></a>

## boost::container::dtl::pair::pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/pair.hpp, строка 244 · function

```
boost::container::dtl::pair::pair(try_emplace_t,BOOST_FWD_REF (KeyType)k,Args &&...args)
```

Границы Ctags · строки 244–248

```
247 Вызывает BOOST_CONTAINER_STATIC_ASSERT((sizeof(std::pair<T1, T2>) == sizeof(pair<T1, T2>)))
```

<a id="sym-1630867"></a>

## boost::container::dtl::pair::pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/pair.hpp, строка 290 · function

```
boost::container::dtl::pair::pair(Tuple<Args1...> & t1,Tuple<Args2...> & t2,index_tuple<Indexes1...>,index_tuple<Indexes2...>)
```

AST · строки 290–293

```
291 Инициализирует — : first (::boost::forward<Args1>(get<Indexes1>(t1))...) , second(::boost::forward<Args2>(get<Indexes2>(t2))...)
293 Операция — (void) t1
293 Операция — (void)t2
```

<a id="sym-1630868"></a>

## boost::container::dtl::pair::pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/pair.hpp, строка 298 · function

```
boost::container::dtl::pair::pair(piecewise_construct_t,Tuple<Args1...> t1,Tuple<Args2...> t2)
```

AST · строки 298–302

```
299 Инициализирует — : pair(t1, t2, typename build_number_seq<sizeof...(Args1)>::type(), typename build_number_seq<sizeof...(Args2)>::type())
301 Вызывает BOOST_CONTAINER_STATIC_ASSERT((sizeof(std::pair<T1, T2>) == sizeof(pair<T1, T2>)))
```

<a id="sym-1630869"></a>

## boost::container::dtl::pair::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/pair.hpp, строка 364 · function

```
pair & boost::container::dtl::pair::operator =(BOOST_COPY_ASSIGN_REF (pair)p)
```

Границы Ctags · строки 364–369

```
366 Записывает в first значение p.first
367 Записывает в second значение p.second
368 Возвращает *this
```

<a id="sym-1630870"></a>

## boost::container::dtl::pair::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/pair.hpp, строка 372 · function

```
pair & boost::container::dtl::pair::operator =(BOOST_RV_REF (pair)p)
```

Границы Ctags · строки 372–377

```
374 Записывает в first значение ::boost::move(BOOST_MOVE_TO_LV(p).first)
375 Записывает в second значение ::boost::move(BOOST_MOVE_TO_LV(p).second)
376 Возвращает *this
```

<a id="sym-1630871"></a>

## boost::container::dtl::pair::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/pair.hpp, строка 385 · function

```
boost::container::dtl::pair::operator =(const pair<D,S> & p)
```

AST · строки 385–390

```
387 Записывает в first значение p.first
388 Записывает в second значение p.second
389 Возвращает *this
```

<a id="sym-1630872"></a>

## boost::container::dtl::pair::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/pair.hpp, строка 398 · function

```
boost::container::dtl::pair::operator =(BOOST_RV_REF_BEG pair<D,S> BOOST_RV_REF_END p)
```

AST · строки 398–403

```
400 Записывает в first значение ::boost::move(BOOST_MOVE_TO_LV(p).first)
401 Записывает в second значение ::boost::move(BOOST_MOVE_TO_LV(p).second)
402 Возвращает *this
```

<a id="sym-1630873"></a>

## boost::container::dtl::pair::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/pair.hpp, строка 405 · function

```
pair & boost::container::dtl::pair::operator =(const std::pair<T1,T2> & p)
```

Границы Ctags · строки 405–410

```
407 Записывает в first значение p.first
408 Записывает в second значение p.second
409 Возвращает *this
```

<a id="sym-1630874"></a>

## boost::container::dtl::pair::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/pair.hpp, строка 413 · function

```
pair & boost::container::dtl::pair::operator =(const std::pair<D,S> & p)
```

Границы Ctags · строки 413–418

```
415 Записывает в first значение ::boost::move(p.first)
416 Записывает в second значение ::boost::move(p.second)
417 Возвращает *this
```

<a id="sym-1630875"></a>

## boost::container::dtl::pair::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/pair.hpp, строка 421 · function

```
pair & boost::container::dtl::pair::operator =(BOOST_RV_REF_BEG std::pair<T1,T2> BOOST_RV_REF_END p)
```

Границы Ctags · строки 421–426

```
423 Записывает в first значение ::boost::move(BOOST_MOVE_TO_LV(p).first)
424 Записывает в second значение ::boost::move(BOOST_MOVE_TO_LV(p).second)
425 Возвращает *this
```

<a id="sym-1630876"></a>

## boost::container::dtl::pair::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/pair.hpp, строка 429 · function

```
pair & boost::container::dtl::pair::operator =(BOOST_RV_REF_BEG std::pair<D,S> BOOST_RV_REF_END p)
```

Границы Ctags · строки 429–434

```
431 Записывает в first значение ::boost::move(BOOST_MOVE_TO_LV(p).first)
432 Записывает в second значение ::boost::move(BOOST_MOVE_TO_LV(p).second)
433 Возвращает *this
```

<a id="sym-1630877"></a>

## boost::container::dtl::pair::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/pair.hpp, строка 437 · function

```
void boost::container::dtl::pair::swap(pair & p)
```

AST · строки 437–441

```
439 Вызывает ::boost::adl_move_swap(this->first, p.first)
440 Вызывает ::boost::adl_move_swap(this->second, p.second)
```

<a id="sym-1630878"></a>

## boost::container::dtl::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/pair.hpp, строка 445 · function

```
bool boost::container::dtl::operator ==(const pair<T1,T2> & x,const pair<T1,T2> & y)
```

AST · строки 445–446

```
446 Возвращает static_cast<bool>(x.first == y.first && x.second == y.second)
```

<a id="sym-1630879"></a>

## boost::container::dtl::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/pair.hpp, строка 449 · function

```
bool boost::container::dtl::operator <(const pair<T1,T2> & x,const pair<T1,T2> & y)
```

AST · строки 449–451

```
450 Возвращает static_cast<bool>(x.first < y.first || (!(y.first < x.first) && x.second < y.second))
```

<a id="sym-1630880"></a>

## boost::container::dtl::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/pair.hpp, строка 454 · function

```
bool boost::container::dtl::operator !=(const pair<T1,T2> & x,const pair<T1,T2> & y)
```

AST · строки 454–455

```
455 Возвращает static_cast<bool>(!(x == y))
```

<a id="sym-1630881"></a>

## boost::container::dtl::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/pair.hpp, строка 458 · function

```
bool boost::container::dtl::operator >(const pair<T1,T2> & x,const pair<T1,T2> & y)
```

Результат определяет оператор < для левого операнда y и правого операнда x.

AST · строки 458–459

```
459 Возвращает y < x
```

<a id="sym-1630882"></a>

## boost::container::dtl::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/pair.hpp, строка 462 · function

```
bool boost::container::dtl::operator >=(const pair<T1,T2> & x,const pair<T1,T2> & y)
```

AST · строки 462–463

```
463 Возвращает static_cast<bool>(!(x < y))
```

<a id="sym-1630883"></a>

## boost::container::dtl::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/pair.hpp, строка 466 · function

```
bool boost::container::dtl::operator <=(const pair<T1,T2> & x,const pair<T1,T2> & y)
```

AST · строки 466–467

```
467 Возвращает static_cast<bool>(!(y < x))
```

<a id="sym-1630884"></a>

## boost::container::dtl::make_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/pair.hpp, строка 470 · function

```
pair<T1,T2> boost::container::dtl::make_pair(T1 x,T2 y)
```

AST · строки 470–471

```
471 Возвращает pair<T1, T2>(x, y)
```

<a id="sym-1630885"></a>

## boost::container::dtl::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/pair.hpp, строка 474 · function

```
void boost::container::dtl::swap(pair<T1,T2> & x,pair<T1,T2> & y)
```

Передаёт управление x.swap с аргументами y. Сам вызов записан как отдельная инструкция.

AST · строки 474–475

```
475 Вызывает x.swap(y)
```

<a id="sym-1630886"></a>

## boost::container::pair_key_mapped_of_value::key_of_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/pair_key_mapped_of_value.hpp, строка 34 · function

```
const key_type & boost::container::pair_key_mapped_of_value::key_of_value(const Pair & p) const
```

Границы Ctags · строки 34–35

```
35 Возвращает p.first
```

<a id="sym-1630887"></a>

## boost::container::pair_key_mapped_of_value::mapped_of_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/pair_key_mapped_of_value.hpp, строка 38 · function

```
const mapped_type & boost::container::pair_key_mapped_of_value::mapped_of_value(const Pair & p) const
```

Границы Ctags · строки 38–39

```
39 Возвращает p.second
```

<a id="sym-1630888"></a>

## boost::container::pair_key_mapped_of_value::key_of_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/pair_key_mapped_of_value.hpp, строка 42 · function

```
key_type & boost::container::pair_key_mapped_of_value::key_of_value(Pair & p) const
```

Границы Ctags · строки 42–43

```
43 Возвращает const_cast<key_type&>(p.first)
```

<a id="sym-1630889"></a>

## boost::container::pair_key_mapped_of_value::mapped_of_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/pair_key_mapped_of_value.hpp, строка 46 · function

```
mapped_type & boost::container::pair_key_mapped_of_value::mapped_of_value(Pair & p) const
```

Границы Ctags · строки 46–47

```
47 Возвращает p.second
```

<a id="sym-1630890"></a>

## operator new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/placement_new.hpp, строка 18 · function

```
void * operator new(std::size_t,void * p,boost_container_new_t)
```

AST · строки 18–19

```
19 Возвращает p
```

<a id="sym-1630891"></a>

## operator delete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/placement_new.hpp, строка 21 · function

```
void operator delete(void *,void *,boost_container_new_t)
```

AST · строки 21–22

```
22 Пустое тело функции.
```

<a id="sym-1630892"></a>

## boost::container::dtl::fake_segment_manager::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/pool_common_alloc.hpp, строка 46 · function

```
void boost::container::dtl::fake_segment_manager::deallocate(void_pointer p)
```

Передаёт управление dlmalloc_free с аргументами p. Сам вызов записан как отдельная инструкция.

AST · строки 46–47

```
47 Вызывает dlmalloc_free(p)
```

<a id="sym-1630893"></a>

## boost::container::dtl::fake_segment_manager::deallocate_many

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/pool_common_alloc.hpp, строка 49 · function

```
void boost::container::dtl::fake_segment_manager::deallocate_many(multiallocation_chain & chain)
```

AST · строки 49–56

```
51 Объявляет — std::size_t size = chain.size();
52 Объявляет — multiallocation_chain::pointer_pair ptrs = chain.extract_data();
53 Объявляет — dlmalloc_memchain dlchain;
54 Вызывает BOOST_CONTAINER_MEMCHAIN_INIT_FROM(&dlchain, ptrs.first, ptrs.second, size)
55 Вызывает dlmalloc_multidealloc(&dlchain)
```

<a id="sym-1630894"></a>

## boost::container::dtl::fake_segment_manager::allocate_aligned

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/pool_common_alloc.hpp, строка 61 · function

```
void * boost::container::dtl::fake_segment_manager::allocate_aligned(std::size_t nbytes,std::size_t alignment)
```

AST · строки 61–67

```
63 Объявляет — void *ret = dlmalloc_memalign(nbytes, alignment);
64 Если (!ret)
65   Вызывает boost::container::throw_bad_alloc()
66 Возвращает ret
```

<a id="sym-1630895"></a>

## boost::container::dtl::fake_segment_manager::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/pool_common_alloc.hpp, строка 69 · function

```
void * boost::container::dtl::fake_segment_manager::allocate(std::size_t nbytes)
```

AST · строки 69–75

```
71 Объявляет — void *ret = dlmalloc_malloc(nbytes);
72 Если (!ret)
73   Вызывает boost::container::throw_bad_alloc()
74 Возвращает ret
```

<a id="sym-1630896"></a>

## boost::container::pmr::pool_resource::priv_limit_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/pool_resource.hpp, строка 54 · prototype

```
void boost::container::pmr::pool_resource::priv_limit_option(std::size_t & val,std::size_t min,std::size_t max)
```

Реализация для этой записи пока не установлена.

<a id="sym-1630897"></a>

## boost::container::pmr::pool_resource::priv_pool_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/pool_resource.hpp, строка 55 · prototype

```
std::size_t boost::container::pmr::pool_resource::priv_pool_index(std::size_t block_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1630898"></a>

## boost::container::pmr::pool_resource::priv_pool_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/pool_resource.hpp, строка 56 · prototype

```
std::size_t boost::container::pmr::pool_resource::priv_pool_block(std::size_t index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1630899"></a>

## boost::container::pmr::pool_resource::priv_fix_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/pool_resource.hpp, строка 58 · prototype

```
void boost::container::pmr::pool_resource::priv_fix_options()
```

Реализация для этой записи пока не установлена.

<a id="sym-1630900"></a>

## boost::container::pmr::pool_resource::priv_init_pools

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/pool_resource.hpp, строка 59 · prototype

```
void boost::container::pmr::pool_resource::priv_init_pools()
```

Реализация для этой записи пока не установлена.

<a id="sym-1630901"></a>

## boost::container::pmr::pool_resource::priv_constructor_body

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/pool_resource.hpp, строка 60 · prototype

```
void boost::container::pmr::pool_resource::priv_constructor_body()
```

Реализация для этой записи пока не установлена.

<a id="sym-1630902"></a>

## boost::container::pmr::pool_resource::pool_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/pool_resource.hpp, строка 77 · prototype

```
boost::container::pmr::pool_resource::pool_resource(const pool_options & opts,memory_resource * upstream)
```

Комментарий исходника

```
! <b>Requires</b>: `upstream` is the address of a valid memory resource.
!
! <b>Effects</b>: Constructs a pool resource object that will obtain memory
!   from upstream whenever the pool resource is unable to satisfy a memory
!   request from its own internal data structures. The resulting object will hold
!   a copy of upstream, but will not own the resource to which upstream points.
!   [ Note: The intention is that calls to upstream->allocate() will be
!   substantially fewer than calls to this->allocate() in most cases. - end note
!   The behavior of the pooling mechanism is tuned according to the value of
!   the opts argument.
!
! <b>Throws</b>: Nothing unless upstream->allocate() throws. It is unspecified if
!   or under what conditions this constructor calls upstream->allocate().
```

<a id="sym-1630903"></a>

## boost::container::pmr::pool_resource::pool_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/pool_resource.hpp, строка 92 · prototype

```
boost::container::pmr::pool_resource::pool_resource(const pool_resource &)
```

Явное объявление · строки 92–92

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1630904"></a>

## boost::container::pmr::pool_resource::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/pool_resource.hpp, строка 93 · prototype

```
pool_resource boost::container::pmr::pool_resource::operator =(const pool_resource &)
```

Явное объявление · строки 93–93

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1630905"></a>

## boost::container::pmr::pool_resource::pool_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/pool_resource.hpp, строка 96 · prototype

```
boost::container::pmr::pool_resource::pool_resource(const pool_resource &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1630906"></a>

## boost::container::pmr::pool_resource::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/pool_resource.hpp, строка 97 · prototype

```
pool_resource boost::container::pmr::pool_resource::operator =(const pool_resource &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1630907"></a>

## boost::container::pmr::pool_resource::~pool_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/pool_resource.hpp, строка 103 · prototype

```
boost::container::pmr::pool_resource::~pool_resource()
```

Комментарий исходника

```
! <b>Effects</b>: Calls
!   `this->release()`.
```

<a id="sym-1630908"></a>

## boost::container::pmr::pool_resource::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/pool_resource.hpp, строка 109 · prototype

```
void boost::container::pmr::pool_resource::release()
```

Комментарий исходника

```
! <b>Effects</b>: Calls Calls `upstream_resource()->deallocate()` as necessary
!   to release all allocated memory. [ Note: memory is released back to
!   `upstream_resource()` even if deallocate has not been called for some
!   of the allocated blocks. - end note ]
```

<a id="sym-1630909"></a>

## boost::container::pmr::pool_resource::upstream_resource

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/pool_resource.hpp, строка 113 · prototype

```
memory_resource * boost::container::pmr::pool_resource::upstream_resource() const
```

Комментарий исходника

```
! <b>Returns</b>: The value of the upstream argument provided to the
!   constructor of this object.
```

<a id="sym-1630910"></a>

## boost::container::pmr::pool_resource::options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/pool_resource.hpp, строка 119 · prototype

```
pool_options boost::container::pmr::pool_resource::options() const
```

Комментарий исходника

```
! <b>Returns</b>: The options that control the pooling behavior of this resource.
!   The values in the returned struct may differ from those supplied to the pool
!   resource constructor in that values of zero will be replaced with
!   implementation-defined defaults and sizes may be rounded to unspecified granularity.
```

<a id="sym-1630911"></a>

## boost::container::pmr::pool_resource::do_allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/pool_resource.hpp, строка 134 · prototype

```
void * boost::container::pmr::pool_resource::do_allocate(std::size_t bytes,std::size_t alignment)
```

Комментарий исходника

```
! <b>Returns</b>: A pointer to allocated storage with a size of at least `bytes`.
!   The size and alignment of the allocated memory shall meet the requirements for
!   a class derived from `memory_resource`.
!
! <b>Effects</b>: If the pool selected for a block of size bytes is unable to
!   satisfy the memory request from its own internal data structures, it will call
!   `upstream_resource()->allocate()` to obtain more memory. If `bytes` is larger
!   than that which the largest pool can handle, then memory will be allocated
!   using `upstream_resource()->allocate()`.
!
! <b>Throws</b>: Nothing unless `upstream_resource()->allocate()` throws.
```

<a id="sym-1630912"></a>

## boost::container::pmr::pool_resource::do_deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/pool_resource.hpp, строка 141 · prototype

```
void boost::container::pmr::pool_resource::do_deallocate(void * p,std::size_t bytes,std::size_t alignment)
```

Комментарий исходника

```
! <b>Effects</b>: Return the memory at p to the pool. It is unspecified if or under
!   what circumstances this operation will result in a call to
!   `upstream_resource()->deallocate()`.
!
! <b>Throws</b>: Nothing.
```

<a id="sym-1630913"></a>

## boost::container::pmr::pool_resource::pool_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/pool_resource.hpp, строка 148 · prototype

```
std::size_t boost::container::pmr::pool_resource::pool_count() const
```

Комментарий исходника

```
! <b>Returns</b>: The number of pools that will be used in the pool resource.
!
! <b>Note</b>: Non-standard extension.
```

<a id="sym-1630914"></a>

## boost::container::pmr::pool_resource::pool_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/pool_resource.hpp, строка 155 · prototype

```
std::size_t boost::container::pmr::pool_resource::pool_index(std::size_t bytes) const
```

Комментарий исходника

```
! <b>Returns</b>: The index of the pool that will be used to serve the allocation of `bytes`.
!   from the pool specified by `pool_index`. Returns `pool_count()` if `bytes` is bigger
!   than `options().largest_required_pool_block` (no pool will be used to serve this).
!
! <b>Note</b>: Non-standard extension.
```

<a id="sym-1630915"></a>

## boost::container::pmr::pool_resource::pool_next_blocks_per_chunk

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/pool_resource.hpp, строка 163 · prototype

```
std::size_t boost::container::pmr::pool_resource::pool_next_blocks_per_chunk(std::size_t pool_idx) const
```

Комментарий исходника

```
! <b>Requires</b>: `pool_idx < pool_index()`
!
! <b>Returns</b>: The number blocks that will be allocated in the next chunk
!   from the pool specified by `pool_idx`.
!
! <b>Note</b>: Non-standard extension.
```

<a id="sym-1630916"></a>

## boost::container::pmr::pool_resource::pool_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/pool_resource.hpp, строка 170 · prototype

```
std::size_t boost::container::pmr::pool_resource::pool_block(std::size_t pool_idx) const
```

Комментарий исходника

```
! <b>Requires</b>: `pool_idx < pool_index()`
!
! <b>Returns</b>: The number of bytes of the block that the specified `pool_idx` pool manages.
!
! <b>Note</b>: Non-standard extension.
```

<a id="sym-1630917"></a>

## boost::container::pmr::pool_resource::pool_cached_blocks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/pool_resource.hpp, строка 178 · prototype

```
std::size_t boost::container::pmr::pool_resource::pool_cached_blocks(std::size_t pool_idx) const
```

Комментарий исходника

```
! <b>Requires</b>: `pool_idx < pool_index()`
!
! <b>Returns</b>: The number of blocks that the specified `pool_idx` pool has cached
!   and will be served without calling the upstream_allocator.
!
! <b>Note</b>: Non-standard extension.
```

<a id="sym-1630918"></a>

## boost::container::dtl::singleton_default::object_creator::object_creator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/singleton.hpp, строка 84 · function

```
boost::container::dtl::singleton_default::object_creator::object_creator()
```

AST · строки 84–84

```
84 Вызывает singleton_default<T>::instance()
```

<a id="sym-1630919"></a>

## boost::container::dtl::singleton_default::object_creator::do_nothing

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/singleton.hpp, строка 85 · function

```
void boost::container::dtl::singleton_default::object_creator::do_nothing() const
```

AST · строки 85–85

```
85 Пустое тело функции.
```

<a id="sym-1630920"></a>

## boost::container::dtl::singleton_default::singleton_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/singleton.hpp, строка 89 · prototype

```
boost::container::dtl::singleton_default::singleton_default()
```

Реализация для этой записи пока не установлена.

<a id="sym-1630921"></a>

## boost::container::dtl::singleton_default::instance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/singleton.hpp, строка 96 · function

```
object_type & boost::container::dtl::singleton_default::instance()
```

Границы Ctags · строки 96–109

```
101 Объявляет — static object_type obj;
106 Вызывает create_object.do_nothing()
108 Возвращает obj
```

<a id="sym-1630922"></a>

## boost::container::dtl::thread_mutex::thread_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/thread_mutex.hpp, строка 50 · function

```
boost::container::dtl::thread_mutex::thread_mutex()
```

AST · строки 50–53

```
52 Вызывает BOOST_VERIFY(pthread_mutex_init(&m_mut, 0) == 0)
```

<a id="sym-1630923"></a>

## boost::container::dtl::thread_mutex::~thread_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/thread_mutex.hpp, строка 55 · function

```
boost::container::dtl::thread_mutex::~thread_mutex()
```

AST · строки 55–58

```
57 Вызывает BOOST_VERIFY(pthread_mutex_destroy(&m_mut) == 0)
```

<a id="sym-1630924"></a>

## boost::container::dtl::thread_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/thread_mutex.hpp, строка 60 · function

```
void boost::container::dtl::thread_mutex::lock()
```

AST · строки 60–63

```
62 Вызывает BOOST_VERIFY(pthread_mutex_lock( &m_mut) == 0)
```

<a id="sym-1630925"></a>

## boost::container::dtl::thread_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/thread_mutex.hpp, строка 65 · function

```
void boost::container::dtl::thread_mutex::unlock()
```

AST · строки 65–68

```
67 Вызывает BOOST_VERIFY(pthread_mutex_unlock(&m_mut) == 0)
```

<a id="sym-1630926"></a>

## boost::container::dtl::thread_mutex::thread_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/thread_mutex.hpp, строка 71 · prototype

```
boost::container::dtl::thread_mutex::thread_mutex(thread_mutex const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1630927"></a>

## boost::container::dtl::thread_mutex::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/thread_mutex.hpp, строка 72 · prototype

```
thread_mutex & boost::container::dtl::thread_mutex::operator =(thread_mutex const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1630928"></a>

## boost::container::dtl::InitializeCriticalSectionEx

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/thread_mutex.hpp, строка 107 · prototype

```
int __stdcall boost::container::dtl::InitializeCriticalSectionEx(::_RTL_CRITICAL_SECTION *,unsigned long,unsigned long)
```

Реализация для этой записи пока не установлена.

<a id="sym-1630929"></a>

## boost::container::dtl::EnterCriticalSection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/thread_mutex.hpp, строка 111 · prototype

```
void __stdcall boost::container::dtl::EnterCriticalSection(::_RTL_CRITICAL_SECTION *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1630930"></a>

## boost::container::dtl::LeaveCriticalSection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/thread_mutex.hpp, строка 112 · prototype

```
void __stdcall boost::container::dtl::LeaveCriticalSection(::_RTL_CRITICAL_SECTION *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1630931"></a>

## boost::container::dtl::DeleteCriticalSection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/thread_mutex.hpp, строка 113 · prototype

```
void __stdcall boost::container::dtl::DeleteCriticalSection(::_RTL_CRITICAL_SECTION *)
```

AST файла · строки 113–127

```
117 Объявляет — struct _RTL_CRITICAL_SECTION_DEBUG * DebugInfo;
118 Объявляет — long LockCount;
119 Объявляет — long RecursionCount;
120 Объявляет — void * OwningThread;
121 Объявляет — void * LockSemaphore;
122 Ветка препроцессора — #if defined(_WIN64)
123   Объявляет — unsigned __int64 SpinCount;
124   Ветка препроцессора — #else
125     Объявляет — unsigned long SpinCount;
```

<a id="sym-1630932"></a>

## boost::container::dtl::thread_mutex::thread_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/thread_mutex.hpp, строка 142 · function

```
boost::container::dtl::thread_mutex::thread_mutex()
```

AST · строки 142–149

```
144 Ветка препроцессора — #ifdef BOOST_PLAT_WINDOWS_UWP
145   Вызывает (InitializeCriticalSectionEx)(reinterpret_cast< ::_RTL_CRITICAL_SECTION* >(&m_crit_sect), 4000, 0)
146   Ветка препроцессора — #else
147     Вызывает (InitializeCriticalSection)(reinterpret_cast< ::_RTL_CRITICAL_SECTION* >(&m_crit_sect))
```

<a id="sym-1630933"></a>

## boost::container::dtl::thread_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/thread_mutex.hpp, строка 151 · function

```
void boost::container::dtl::thread_mutex::lock()
```

AST · строки 151–154

```
153 Вызывает (EnterCriticalSection)(reinterpret_cast< ::_RTL_CRITICAL_SECTION* >(&m_crit_sect))
```

<a id="sym-1630934"></a>

## boost::container::dtl::thread_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/thread_mutex.hpp, строка 156 · function

```
void boost::container::dtl::thread_mutex::unlock()
```

AST · строки 156–159

```
158 Вызывает (LeaveCriticalSection)(reinterpret_cast< ::_RTL_CRITICAL_SECTION* >(&m_crit_sect))
```

<a id="sym-1630935"></a>

## boost::container::dtl::thread_mutex::~thread_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/thread_mutex.hpp, строка 161 · function

```
boost::container::dtl::thread_mutex::~thread_mutex()
```

AST · строки 161–164

```
163 Вызывает (DeleteCriticalSection)(reinterpret_cast< ::_RTL_CRITICAL_SECTION* >(&m_crit_sect))
```

<a id="sym-1630936"></a>

## boost::container::dtl::thread_mutex::thread_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/thread_mutex.hpp, строка 167 · prototype

```
boost::container::dtl::thread_mutex::thread_mutex(thread_mutex const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1630937"></a>

## boost::container::dtl::thread_mutex::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/thread_mutex.hpp, строка 168 · prototype

```
thread_mutex & boost::container::dtl::thread_mutex::operator =(thread_mutex const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1630938"></a>

## boost::container::operator_arrow_proxy::operator_arrow_proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/transform_iterator.hpp, строка 36 · function

```
boost::container::operator_arrow_proxy::operator_arrow_proxy(const PseudoReference & px)
```

AST · строки 36–38

```
37 Инициализирует — : m_value(px)
38 Пустое тело функции.
```

<a id="sym-1630939"></a>

## boost::container::operator_arrow_proxy::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/transform_iterator.hpp, строка 42 · function

```
PseudoReference * boost::container::operator_arrow_proxy::operator ->() const
```

Применяет унарный оператор & к m_value и возвращает результат.

AST · строки 42–42

```
42 Возвращает &m_value
```

<a id="sym-1630940"></a>

## boost::container::operator_arrow_proxy::operator_arrow_proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/transform_iterator.hpp, строка 50 · function

```
boost::container::operator_arrow_proxy::operator_arrow_proxy(T & px)
```

AST · строки 50–52

```
51 Инициализирует — : m_value(px)
52 Пустое тело функции.
```

<a id="sym-1630941"></a>

## boost::container::operator_arrow_proxy::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/transform_iterator.hpp, строка 56 · function

```
T * boost::container::operator_arrow_proxy::operator ->() const
```

AST · строки 56–56

```
56 Возвращает const_cast<T*>(&m_value)
```

<a id="sym-1630942"></a>

## boost::container::transform_iterator::transform_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/transform_iterator.hpp, строка 72 · function

```
boost::container::transform_iterator::transform_iterator(const Iterator & it,const UnaryFunction & f=UnaryFunction ())
```

AST · строки 72–74

```
73 Инициализирует — : UnaryFunction(f), m_it(it)
74 Пустое тело функции.
```

<a id="sym-1630943"></a>

## boost::container::transform_iterator::transform_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/transform_iterator.hpp, строка 76 · function

```
boost::container::transform_iterator::transform_iterator()
```

AST · строки 76–78

```
77 Инициализирует — : UnaryFunction(), m_it()
78 Пустое тело функции.
```

<a id="sym-1630944"></a>

## boost::container::transform_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/transform_iterator.hpp, строка 81 · function

```
transform_iterator & boost::container::transform_iterator::operator ++()
```

Границы Ctags · строки 81–82

```
82 Вызывает increment()
82 Возвращает *this
```

<a id="sym-1630945"></a>

## boost::container::transform_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/transform_iterator.hpp, строка 84 · function

```
transform_iterator boost::container::transform_iterator::operator ++(int)
```

AST · строки 84–89

```
86 Объявляет — transform_iterator result (*this);
87 Вызывает increment()
88 Возвращает result
```

<a id="sym-1630946"></a>

## boost::container::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/transform_iterator.hpp, строка 91 · function

```
bool boost::container::operator ==(const transform_iterator & i,const transform_iterator & i2)
```

Возвращает результат i.equal с аргументами i2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–92

```
92 Возвращает i.equal(i2)
```

<a id="sym-1630947"></a>

## boost::container::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/transform_iterator.hpp, строка 94 · function

```
bool boost::container::operator !=(const transform_iterator & i,const transform_iterator & i2)
```

AST · строки 94–95

```
95 Возвращает !(i == i2)
```

<a id="sym-1630948"></a>

## boost::container::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/transform_iterator.hpp, строка 107 · function

```
Iterator::difference_type boost::container::operator -(const transform_iterator & i,const transform_iterator & i2)
```

Возвращает результат i2.distance_to с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–108

```
108 Возвращает i2.distance_to(i)
```

<a id="sym-1630949"></a>

## boost::container::transform_iterator::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/transform_iterator.hpp, строка 111 · function

```
transform_iterator & boost::container::transform_iterator::operator +=(typename Iterator::difference_type off)
```

Границы Ctags · строки 111–112

```
112 Вызывает this->advance(off)
112 Возвращает *this
```

<a id="sym-1630950"></a>

## boost::container::transform_iterator::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/transform_iterator.hpp, строка 114 · function

```
transform_iterator boost::container::transform_iterator::operator +(typename Iterator::difference_type off) const
```

AST · строки 114–119

```
116 Объявляет — transform_iterator other(*this);
117 Вызывает other.advance(off)
118 Возвращает other
```

<a id="sym-1630951"></a>

## boost::container::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/transform_iterator.hpp, строка 121 · function

```
transform_iterator boost::container::operator +(typename Iterator::difference_type off,const transform_iterator & right)
```

AST · строки 121–122

```
122 Возвращает right + off
```

<a id="sym-1630952"></a>

## boost::container::transform_iterator::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/transform_iterator.hpp, строка 124 · function

```
transform_iterator & boost::container::transform_iterator::operator -=(typename Iterator::difference_type off)
```

Границы Ctags · строки 124–125

```
125 Вызывает this->advance(-off)
125 Возвращает *this
```

<a id="sym-1630953"></a>

## boost::container::transform_iterator::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/transform_iterator.hpp, строка 127 · function

```
transform_iterator boost::container::transform_iterator::operator -(typename Iterator::difference_type off) const
```

AST · строки 127–128

```
128 Возвращает *this + (-off)
```

<a id="sym-1630954"></a>

## boost::container::transform_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/transform_iterator.hpp, строка 130 · function

```
UnaryFunction::result_type boost::container::transform_iterator::operator *() const
```

Возвращает результат dereference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–131

```
131 Возвращает dereference()
```

<a id="sym-1630955"></a>

## boost::container::transform_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/transform_iterator.hpp, строка 134 · function

```
operator_arrow_proxy<typename UnaryFunction::result_type> boost::container::transform_iterator::operator ->() const
```

AST · строки 134–135

```
135 Возвращает operator_arrow_proxy<typename UnaryFunction::result_type>(dereference())
```

<a id="sym-1630956"></a>

## boost::container::transform_iterator::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/transform_iterator.hpp, строка 137 · function

```
Iterator & boost::container::transform_iterator::base()
```

Границы Ctags · строки 137–138

```
138 Возвращает m_it
```

<a id="sym-1630957"></a>

## boost::container::transform_iterator::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/transform_iterator.hpp, строка 140 · function

```
const Iterator & boost::container::transform_iterator::base() const
```

Границы Ctags · строки 140–141

```
141 Возвращает m_it
```

<a id="sym-1630958"></a>

## boost::container::transform_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/transform_iterator.hpp, строка 146 · function

```
void boost::container::transform_iterator::increment()
```

AST · строки 146–147

```
147 Операция — ++m_it
```

<a id="sym-1630959"></a>

## boost::container::transform_iterator::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/transform_iterator.hpp, строка 149 · function

```
void boost::container::transform_iterator::decrement()
```

AST · строки 149–150

```
150 Операция — --m_it
```

<a id="sym-1630960"></a>

## boost::container::transform_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/transform_iterator.hpp, строка 152 · function

```
bool boost::container::transform_iterator::equal(const transform_iterator & other) const
```

Результат определяет оператор == для левого операнда m_it и правого операнда other.m_it.

AST · строки 152–153

```
153 Возвращает m_it == other.m_it
```

<a id="sym-1630961"></a>

## boost::container::transform_iterator::less

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/transform_iterator.hpp, строка 155 · function

```
bool boost::container::transform_iterator::less(const transform_iterator & other) const
```

Результат определяет оператор < для левого операнда other.m_it и правого операнда m_it.

AST · строки 155–156

```
156 Возвращает other.m_it < m_it
```

<a id="sym-1630962"></a>

## boost::container::transform_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/transform_iterator.hpp, строка 158 · function

```
UnaryFunction::result_type boost::container::transform_iterator::dereference() const
```

AST · строки 158–159

```
159 Возвращает UnaryFunction::operator()(*m_it)
```

<a id="sym-1630963"></a>

## boost::container::transform_iterator::advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/transform_iterator.hpp, строка 161 · function

```
void boost::container::transform_iterator::advance(typename Iterator::difference_type n)
```

Передаёт управление boost::container::iterator_advance с аргументами m_it, n. Сам вызов записан как отдельная инструкция.

AST · строки 161–162

```
162 Вызывает boost::container::iterator_advance(m_it, n)
```

<a id="sym-1630964"></a>

## boost::container::transform_iterator::distance_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/transform_iterator.hpp, строка 164 · function

```
Iterator::difference_type boost::container::transform_iterator::distance_to(const transform_iterator & other) const
```

Возвращает результат boost::container::iterator_distance с аргументами other.m_it, m_it. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–165

```
165 Возвращает boost::container::iterator_distance(other.m_it, m_it)
```

<a id="sym-1630965"></a>

## boost::container::make_transform_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/transform_iterator.hpp, строка 170 · function

```
transform_iterator<Iterator,UnaryFunc> boost::container::make_transform_iterator(Iterator it,UnaryFunc fun)
```

AST · строки 170–173

```
172 Возвращает transform_iterator<Iterator, UnaryFunc>(it, fun)
```

<a id="sym-1630966"></a>

## boost::container::dtl::insert_equal_end_hint_functor::insert_equal_end_hint_functor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 133 · function

```
boost::container::dtl::insert_equal_end_hint_functor::insert_equal_end_hint_functor(Icont & icont)
```

AST · строки 133–135

```
134 Инициализирует — : icont_(icont)
135 Пустое тело функции.
```

<a id="sym-1630967"></a>

## boost::container::dtl::insert_equal_end_hint_functor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 137 · function

```
void boost::container::dtl::insert_equal_end_hint_functor::operator ()(Node & n)
```

AST · строки 137–138

```
138 Вызывает this->icont_.insert_equal(this->icont_.cend(), n)
```

<a id="sym-1630968"></a>

## boost::container::dtl::push_back_functor::push_back_functor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 147 · function

```
boost::container::dtl::push_back_functor::push_back_functor(Icont & icont)
```

AST · строки 147–149

```
148 Инициализирует — : icont_(icont)
149 Пустое тело функции.
```

<a id="sym-1630969"></a>

## boost::container::dtl::push_back_functor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 151 · function

```
void boost::container::dtl::push_back_functor::operator ()(Node & n)
```

Передаёт управление this->icont_.push_back с аргументами n. Сам вызов записан как отдельная инструкция.

AST · строки 151–152

```
152 Вызывает this->icont_.push_back(n)
```

<a id="sym-1630970"></a>

## boost::container::dtl::intrusive_tree_proxy::rebalance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 269 · function

```
void boost::container::dtl::intrusive_tree_proxy::rebalance(Icont &)
```

AST · строки 269–269

```
269 Пустое тело функции.
```

<a id="sym-1630971"></a>

## boost::container::dtl::intrusive_tree_proxy::rebalance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 276 · function

```
void boost::container::dtl::intrusive_tree_proxy::rebalance(Icont & c)
```

Передаёт управление c.rebalance без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 276–277

```
277 Вызывает c.rebalance()
```

<a id="sym-1630972"></a>

## boost::container::dtl::RecyclingCloner::RecyclingCloner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 296 · function

```
boost::container::dtl::RecyclingCloner::RecyclingCloner(AllocHolder & holder,intrusive_container & itree)
```

AST · строки 296–298

```
297 Инициализирует — : m_holder(holder), m_icont(itree)
298 Пустое тело функции.
```

<a id="sym-1630973"></a>

## boost::container::dtl::RecyclingCloner::do_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 300 · function

```
void boost::container::dtl::RecyclingCloner::do_assign(node_ptr_type p,node_t & other,bool_<true>)
```

AST · строки 300–301

```
301 Вызывает p->do_move_assign(other.get_real_data())
```

<a id="sym-1630974"></a>

## boost::container::dtl::RecyclingCloner::do_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 303 · function

```
void boost::container::dtl::RecyclingCloner::do_assign(node_ptr_type p,const node_t & other,bool_<false>)
```

AST · строки 303–304

```
304 Вызывает p->do_assign(other.get_real_data())
```

<a id="sym-1630975"></a>

## boost::container::dtl::RecyclingCloner::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 306 · function

```
node_ptr_type boost::container::dtl::RecyclingCloner::operator () (typename dtl::if_c<DoMove,node_t &,const node_t &>::type other) const
```

AST с фрагментами · строки 306–329

```
309 Если (node_ptr_type p = m_icont.unlink_leftmost_without_rebalance())
311   Операция — BOOST_CONTAINER_TRY{ //This can throw this->do_assign(p, other, bool_<DoMove>())
314   Возвращает p
316 Вложенное определение — BOOST_CONTAINER_CATCH(...){
326 Операция — else{ return m_holder.create_node(boost::move(other.get_real_data())); }
```

<a id="sym-1630976"></a>

## boost::container::dtl::tree::tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 467 · function

```
boost::container::dtl::tree::tree()
```

AST · строки 467–469

```
468 Инициализирует — : AllocHolder()
469 Пустое тело функции.
```

<a id="sym-1630977"></a>

## boost::container::dtl::tree::tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 471 · function

```
boost::container::dtl::tree::tree(const key_compare & comp)
```

AST · строки 471–473

```
472 Инициализирует — : AllocHolder(ValComp(comp))
473 Пустое тело функции.
```

<a id="sym-1630978"></a>

## boost::container::dtl::tree::tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 475 · function

```
boost::container::dtl::tree::tree(const key_compare & comp,const allocator_type & a)
```

AST · строки 475–477

```
476 Инициализирует — : AllocHolder(ValComp(comp), a)
477 Пустое тело функции.
```

<a id="sym-1630979"></a>

## boost::container::dtl::tree::tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 479 · function

```
boost::container::dtl::tree::tree(const allocator_type & a)
```

AST · строки 479–481

```
480 Инициализирует — : AllocHolder(a)
481 Пустое тело функции.
```

<a id="sym-1630980"></a>

## boost::container::dtl::tree::tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 484 · function

```
boost::container::dtl::tree::tree(bool unique_insertion,InputIterator first,InputIterator last)
```

AST · строки 484–489

```
485 Инициализирует — : AllocHolder(value_compare(key_compare()))
487 Вызывает this->tree_construct(unique_insertion, first, last)
```

<a id="sym-1630981"></a>

## boost::container::dtl::tree::tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 492 · function

```
boost::container::dtl::tree::tree(bool unique_insertion,InputIterator first,InputIterator last,const key_compare & comp)
```

AST · строки 492–497

```
493 Инициализирует — : AllocHolder(value_compare(comp))
495 Вызывает this->tree_construct(unique_insertion, first, last)
```

<a id="sym-1630982"></a>

## boost::container::dtl::tree::tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 500 · function

```
boost::container::dtl::tree::tree(bool unique_insertion,InputIterator first,InputIterator last,const key_compare & comp,const allocator_type & a)
```

AST · строки 500–505

```
501 Инициализирует — : AllocHolder(value_compare(comp), a)
503 Вызывает this->tree_construct(unique_insertion, first, last)
```

<a id="sym-1630983"></a>

## boost::container::dtl::tree::tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 509 · function

```
boost::container::dtl::tree::tree(ordered_range_t,InputIterator first,InputIterator last)
```

AST · строки 509–513

```
510 Инициализирует — : AllocHolder(value_compare(key_compare()))
512 Вызывает this->tree_construct(ordered_range_t(), first, last)
```

<a id="sym-1630984"></a>

## boost::container::dtl::tree::tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 516 · function

```
boost::container::dtl::tree::tree(ordered_range_t,InputIterator first,InputIterator last,const key_compare & comp)
```

AST · строки 516–520

```
517 Инициализирует — : AllocHolder(value_compare(comp))
519 Вызывает this->tree_construct(ordered_range_t(), first, last)
```

<a id="sym-1630985"></a>

## boost::container::dtl::tree::tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 523 · function

```
boost::container::dtl::tree::tree(ordered_range_t,InputIterator first,InputIterator last,const key_compare & comp,const allocator_type & a)
```

AST · строки 523–528

```
525 Инициализирует — : AllocHolder(value_compare(comp), a)
527 Вызывает this->tree_construct(ordered_range_t(), first, last)
```

<a id="sym-1630986"></a>

## boost::container::dtl::tree::tree_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 533 · function

```
void boost::container::dtl::tree::tree_construct(bool unique_insertion,InputIterator first,InputIterator last)
```

AST · строки 533–547

```
538 Если (unique_insertion)
539   Объявляет — const const_iterator end_it(this->cend());
540   Цикл — for ( ; first != last; ++first)
541     Вызывает this->insert_unique_hint_convertible(end_it, *first)
544 Иначе
545   Вызывает this->tree_construct_non_unique(first, last)
```

<a id="sym-1630987"></a>

## boost::container::dtl::tree::tree_construct_non_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 550 · function

```
void boost::container::dtl::tree::tree_construct_non_unique(InputIterator first,InputIterator last,typename dtl::enable_if_or<void,dtl::is_same<alloc_version,version_1>,dtl::is_input_iterator<InputIterator>>::type * =0)
```

Границы Ctags · строки 550–567

```
563 Объявляет — const const_iterator end_it(this->cend());
564 Цикл — for ( ; first != last; ++first)
565   Вызывает this->insert_equal_hint_convertible(end_it, *first)
```

<a id="sym-1630988"></a>

## boost::container::dtl::tree::tree_construct_non_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 570 · function

```
void boost::container::dtl::tree::tree_construct_non_unique(InputIterator first,InputIterator last,typename dtl::disable_if_or<void,dtl::is_same<alloc_version,version_1>,dtl::is_input_iterator<InputIterator>>::type * =0)
```

Границы Ctags · строки 570–584

```
581 Вызывает this->allocate_many_and_construct ( first, boost::container::iterator_udistance(first, last) , insert_equal_end_hint_functor<Node, Icont>(this->icont()))
```

<a id="sym-1630989"></a>

## boost::container::dtl::tree::tree_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 587 · function

```
void boost::container::dtl::tree::tree_construct(ordered_range_t,InputIterator first,InputIterator last,typename dtl::disable_if_or<void,dtl::is_same<alloc_version,version_1>,dtl::is_input_iterator<InputIterator>>::type * =0)
```

Границы Ctags · строки 587–602

```
598 Вызывает this->allocate_many_and_construct ( first, boost::container::iterator_udistance(first, last) , dtl::push_back_functor<Node, Icont>(this->icont()))
```

<a id="sym-1630990"></a>

## boost::container::dtl::tree::tree_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 605 · function

```
void boost::container::dtl::tree::tree_construct(ordered_range_t,InputIterator first,InputIterator last,typename dtl::enable_if_or<void,dtl::is_same<alloc_version,version_1>,dtl::is_input_iterator<InputIterator>>::type * =0)
```

Границы Ctags · строки 605–618

```
615 Цикл — for ( ; first != last; ++first)
616   Вызывает this->push_back_impl(*first)
```

<a id="sym-1630991"></a>

## boost::container::dtl::tree::tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 622 · function

```
boost::container::dtl::tree::tree(const tree & x)
```

AST с фрагментами · строки 622–627

```
623 Инициализирует — : AllocHolder(x, x.value_comp())
625 Вызывает this->icont().clone_from (x.icont(), typename AllocHolder::cloner(*this), Destroyer(this->node_alloc()))
```

<a id="sym-1630992"></a>

## boost::container::dtl::tree::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 630 · function

```
boost::container::dtl::tree::BOOST_NOEXCEPT_IF(boost::container::dtl::is_nothrow_move_constructible<Compare>::value)
```

AST · строки 630–632

```
631 Инициализирует — : AllocHolder(BOOST_MOVE_BASE(AllocHolder, x), x.value_comp())
632 Пустое тело функции.
```

<a id="sym-1630993"></a>

## boost::container::dtl::tree::tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 634 · function

```
boost::container::dtl::tree::tree(const tree & x,const allocator_type & a)
```

AST с фрагментами · строки 634–640

```
635 Инициализирует — : AllocHolder(x.value_comp(), a)
637 Вызывает this->icont().clone_from (x.icont(), typename AllocHolder::cloner(*this), Destroyer(this->node_alloc()))
```

<a id="sym-1630994"></a>

## boost::container::dtl::tree::tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 642 · function

```
boost::container::dtl::tree::tree(BOOST_RV_REF (tree)x,const allocator_type & a)
```

Границы Ctags с фрагментами · строки 642–653

```
645 Если (this->node_alloc() == x.node_alloc())
646   Вызывает this->icont().swap(x.icont())
648 Иначе
649   Вызывает this->icont().clone_from (boost::move(x.icont()), typename AllocHolder::move_cloner(*this), Destroyer(this->node_alloc()))
```

<a id="sym-1630995"></a>

## boost::container::dtl::tree::~tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 655 · function

```
boost::container::dtl::tree::~tree()
```

AST · строки 655–656

```
656 Пустое тело функции.
```

<a id="sym-1630996"></a>

## boost::container::dtl::tree::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 658 · function

```
tree & boost::container::dtl::tree::operator =(BOOST_COPY_ASSIGN_REF (tree)x)
```

Границы Ctags · строки 658–687

```
660 Если (BOOST_LIKELY(this != &x))
661   Объявляет — NodeAlloc &this_alloc = this->get_stored_allocator();
662   Объявляет — const NodeAlloc &x_alloc = x.get_stored_allocator();
663   Объявляет — dtl::bool_<allocator_traits<NodeAlloc>:: propagate_on_container_copy_assignment::value> flag;
665   Если (flag && this_alloc != x_alloc)
666     Вызывает this->clear()
668   Вызывает this->AllocHolder::copy_assign_alloc(x)
672   Объявляет — Icont other_tree(::boost::move(this->icont()));
675   Вызывает this->icont().clone_from (x.icont() , RecyclingCloner<AllocHolder, false>(*this, other_tree) , Destroyer(this->node_alloc()))
681   Объявляет — NodePtr p;
682   Цикл с условием — while((p = other_tree.unlink_leftmost_without_rebalance()))
683     Вызывает AllocHolder::destroy_node(p)
686 Возвращает *this
```

<a id="sym-1630997"></a>

## boost::container::dtl::tree::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 689 · function

```
tree & boost::container::dtl::tree::operator =(BOOST_RV_REF (tree)x)
```

Границы Ctags · строки 689–704

```
694 Если (BOOST_LIKELY(this != &x))
697   Объявляет — const bool can_steal_resources_alloc = allocator_traits_type::propagate_on_container_move_assignment::value || allocator_traits_type::is_always_equal::value;
700   Объявляет — dtl::bool_<can_steal_resources_alloc> flag;
701   Вызывает this->priv_move_assign(boost::move(x), flag)
703 Возвращает *this
```

<a id="sym-1630998"></a>

## boost::container::dtl::tree::value_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 709 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD value_compare boost::container::dtl::tree::value_comp() const
```

AST · строки 709–710

```
710 Возвращает value_compare(this->key_comp())
```

<a id="sym-1630999"></a>

## boost::container::dtl::tree::key_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 713 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD key_compare boost::container::dtl::tree::key_comp() const
```

AST · строки 713–714

```
714 Возвращает this->icont().key_comp()
```

<a id="sym-1631000"></a>

## boost::container::dtl::tree::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/container/detail/tree.hpp, строка 717 · function

```
BOOST_CONTAINER_ATTRIBUTE_NODISCARD allocator_type boost::container::dtl::tree::get_allocator() const
```

AST · строки 717–718

```
718 Возвращает allocator_type(this->node_alloc())
```

