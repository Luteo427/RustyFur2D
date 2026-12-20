# Записи 1670001–1671000

[По модулям](README.md) · [Предыдущий том](symbols-1670.md) · [Следующий том](symbols-1672.md)

<a id="sym-1670001"></a>

## boost::interprocess::ipcdetail::cache_impl::get_node_pool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 186 · function

```
NodePool * boost::interprocess::ipcdetail::cache_impl::get_node_pool() const
```

Возвращает результат ipcdetail::to_raw_pointer с аргументами mp_node_pool. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–187

```
187 Возвращает ipcdetail::to_raw_pointer(mp_node_pool)
```

<a id="sym-1670002"></a>

## boost::interprocess::ipcdetail::cache_impl::get_segment_manager

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 189 · function

```
segment_manager * boost::interprocess::ipcdetail::cache_impl::get_segment_manager() const
```

Возвращает результат mp_node_pool->get_segment_manager без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–190

```
190 Возвращает mp_node_pool->get_segment_manager()
```

<a id="sym-1670003"></a>

## boost::interprocess::ipcdetail::cache_impl::get_max_cached_nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 192 · function

```
size_type boost::interprocess::ipcdetail::cache_impl::get_max_cached_nodes() const
```

AST · строки 192–193

```
193 Возвращает m_max_cached_nodes
```

<a id="sym-1670004"></a>

## boost::interprocess::ipcdetail::cache_impl::cached_allocation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 195 · function

```
void * boost::interprocess::ipcdetail::cache_impl::cached_allocation()
```

AST · строки 195–203

```
198 Если (m_cached_nodes.empty())
199   Вызывает mp_node_pool->allocate_nodes(m_max_cached_nodes/2, m_cached_nodes)
201 Объявляет — void *ret = ipcdetail::to_raw_pointer(m_cached_nodes.pop_front());
202 Возвращает ret
```

<a id="sym-1670005"></a>

## boost::interprocess::ipcdetail::cache_impl::cached_allocation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 205 · function

```
void boost::interprocess::ipcdetail::cache_impl::cached_allocation(size_type n,multiallocation_chain & chain)
```

AST с фрагментами · строки 205–224

```
207 Объявляет — size_type count = n, allocated(0);
208 Операция — BOOST_INTERPROCESS_TRY{ //If don't have any cached node, we have to get a new list of free nodes from the pool while(!m_cached_nodes.empty() && count--){ void *ret = ipcdetail::to_raw_pointer(m_cached_nodes.pop_front()); chain.push_back(ret); ++allocated; } if(allocated != n){ mp_node_pool->allocate_nodes(n - allocated, chain); } }
220 Вложенное определение — BOOST_INTERPROCESS_CATCH(...){
```

<a id="sym-1670006"></a>

## boost::interprocess::ipcdetail::cache_impl::cached_deallocation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 226 · function

```
void boost::interprocess::ipcdetail::cache_impl::cached_deallocation(void * ptr)
```

AST · строки 226–237

```
229 Если (m_cached_nodes.size() >= m_max_cached_nodes)
234   Вызывает this->priv_deallocate_n_nodes(m_cached_nodes.size() - m_max_cached_nodes/2)
236 Вызывает m_cached_nodes.push_front(ptr)
```

<a id="sym-1670007"></a>

## boost::interprocess::ipcdetail::cache_impl::cached_deallocation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 239 · function

```
void boost::interprocess::ipcdetail::cache_impl::cached_deallocation(multiallocation_chain & chain)
```

AST · строки 239–251

```
241 Вызывает m_cached_nodes.splice_after(m_cached_nodes.before_begin(), chain)
244 Если (m_cached_nodes.size() >= m_max_cached_nodes)
249   Вызывает this->priv_deallocate_n_nodes(m_cached_nodes.size() - m_max_cached_nodes/2)
```

<a id="sym-1670008"></a>

## boost::interprocess::ipcdetail::cache_impl::set_max_cached_nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 255 · function

```
void boost::interprocess::ipcdetail::cache_impl::set_max_cached_nodes(size_type newmax)
```

AST · строки 255–259

```
257 Записывает в m_max_cached_nodes значение newmax
258 Вызывает this->priv_deallocate_remaining_nodes()
```

<a id="sym-1670009"></a>

## boost::interprocess::ipcdetail::cache_impl::deallocate_all_cached_nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 263 · function

```
void boost::interprocess::ipcdetail::cache_impl::deallocate_all_cached_nodes()
```

AST · строки 263–267

```
265 Если (m_cached_nodes.empty())
265   Завершает вызов без значения
266 Вызывает mp_node_pool->deallocate_nodes(m_cached_nodes)
```

<a id="sym-1670010"></a>

## boost::interprocess::ipcdetail::cache_impl::priv_deallocate_remaining_nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 272 · function

```
void boost::interprocess::ipcdetail::cache_impl::priv_deallocate_remaining_nodes()
```

AST · строки 272–277

```
274 Если (m_cached_nodes.size() > m_max_cached_nodes)
275   Вызывает priv_deallocate_n_nodes(m_cached_nodes.size()-m_max_cached_nodes)
```

<a id="sym-1670011"></a>

## boost::interprocess::ipcdetail::cache_impl::priv_deallocate_n_nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 280 · function

```
void boost::interprocess::ipcdetail::cache_impl::priv_deallocate_n_nodes(size_type n)
```

AST · строки 280–295

```
286 Объявляет — size_type count(n);
287 Объявляет — typename multiallocation_chain::iterator it(m_cached_nodes.before_begin());
288 Цикл с условием — while(count--)
289   Операция — ++it
291 Объявляет — multiallocation_chain chain;
292 Вызывает chain.splice_after(chain.before_begin(), m_cached_nodes, m_cached_nodes.before_begin(), it, n)
294 Вызывает mp_node_pool->deallocate_nodes(chain)
```

<a id="sym-1670012"></a>

## boost::interprocess::ipcdetail::cache_impl::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 298 · function

```
void boost::interprocess::ipcdetail::cache_impl::swap(cache_impl & other)
```

AST · строки 298–303

```
300 Вызывает ::boost::adl_move_swap(mp_node_pool, other.mp_node_pool)
301 Вызывает ::boost::adl_move_swap(m_cached_nodes, other.m_cached_nodes)
302 Вызывает ::boost::adl_move_swap(m_max_cached_nodes, other.m_max_cached_nodes)
```

<a id="sym-1670013"></a>

## boost::interprocess::ipcdetail::array_allocation_impl::derived

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 309 · function

```
const Derived * boost::interprocess::ipcdetail::array_allocation_impl::derived() const
```

AST · строки 309–310

```
310 Возвращает static_cast<const Derived*>(this)
```

<a id="sym-1670014"></a>

## boost::interprocess::ipcdetail::array_allocation_impl::derived

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 311 · function

```
Derived * boost::interprocess::ipcdetail::array_allocation_impl::derived()
```

AST · строки 311–312

```
312 Возвращает static_cast<Derived*>(this)
```

<a id="sym-1670015"></a>

## boost::interprocess::ipcdetail::array_allocation_impl::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 338 · function

```
size_type boost::interprocess::ipcdetail::array_allocation_impl::size(const pointer & p) const
```

AST · строки 338–341

```
340 Возвращает (size_type)this->derived()->get_segment_manager()->size(ipcdetail::to_raw_pointer(p))/sizeof(T)
```

<a id="sym-1670016"></a>

## boost::interprocess::ipcdetail::array_allocation_impl::allocation_command

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 343 · function

```
pointer boost::interprocess::ipcdetail::array_allocation_impl::allocation_command(boost::interprocess::allocation_type command,size_type limit_size,size_type & prefer_in_recvd_out_size,pointer & reuse)
```

AST · строки 343–351

```
346 Объявляет — value_type *reuse_raw = ipcdetail::to_raw_pointer(reuse);
347 Объявляет — pointer const p = this->derived()->get_segment_manager()->allocation_command (command, limit_size, prefer_in_recvd_out_size, reuse_raw);
349 Записывает в reuse значение reuse_raw
350 Возвращает p
```

<a id="sym-1670017"></a>

## boost::interprocess::ipcdetail::array_allocation_impl::allocate_many

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 359 · function

```
void boost::interprocess::ipcdetail::array_allocation_impl::allocate_many(size_type elem_size,size_type num_elements,multiallocation_chain & chain)
```

AST · строки 359–365

```
361 Если (size_overflows<sizeof(T)>(elem_size))
362   Выбрасывает исключение — throw bad_alloc();
364 Вызывает this->derived()->get_segment_manager()->allocate_many(elem_size*sizeof(T), num_elements, chain)
```

<a id="sym-1670018"></a>

## boost::interprocess::ipcdetail::array_allocation_impl::allocate_many

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 370 · function

```
void boost::interprocess::ipcdetail::array_allocation_impl::allocate_many(const size_type * elem_sizes,size_type n_elements,multiallocation_chain & chain)
```

AST · строки 370–373

```
372 Вызывает this->derived()->get_segment_manager()->allocate_many(elem_sizes, n_elements, sizeof(T), chain)
```

<a id="sym-1670019"></a>

## boost::interprocess::ipcdetail::array_allocation_impl::deallocate_many

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 381 · function

```
void boost::interprocess::ipcdetail::array_allocation_impl::deallocate_many(multiallocation_chain & chain)
```

AST · строки 381–382

```
382 Вызывает this->derived()->get_segment_manager()->deallocate_many(chain)
```

<a id="sym-1670020"></a>

## boost::interprocess::ipcdetail::array_allocation_impl::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 386 · function

```
size_type boost::interprocess::ipcdetail::array_allocation_impl::max_size() const
```

AST · строки 386–387

```
387 Возвращает this->derived()->get_segment_manager()->get_size()/sizeof(T)
```

<a id="sym-1670021"></a>

## boost::interprocess::ipcdetail::array_allocation_impl::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 391 · function

```
pointer boost::interprocess::ipcdetail::array_allocation_impl::address(reference value) const
```

AST · строки 391–392

```
392 Возвращает pointer(boost::container::dtl::addressof(value))
```

<a id="sym-1670022"></a>

## boost::interprocess::ipcdetail::array_allocation_impl::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 396 · function

```
const_pointer boost::interprocess::ipcdetail::array_allocation_impl::address(const_reference value) const
```

AST · строки 396–397

```
397 Возвращает const_pointer(boost::container::dtl::addressof(value))
```

<a id="sym-1670023"></a>

## boost::interprocess::ipcdetail::array_allocation_impl::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 403 · function

```
void boost::interprocess::ipcdetail::array_allocation_impl::construct(const pointer & ptr,BOOST_FWD_REF (P)p)
```

AST · строки 403–404

```
404 Операция — ::new((void*)ipcdetail::to_raw_pointer(ptr), boost_container_new_t()) value_type(::boost::forward<P>(p))
```

<a id="sym-1670024"></a>

## boost::interprocess::ipcdetail::array_allocation_impl::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 408 · function

```
void boost::interprocess::ipcdetail::array_allocation_impl::destroy(const pointer & ptr)
```

AST · строки 408–409

```
409 Вызывает BOOST_ASSERT(ptr != 0)
409 Вызывает (*ptr).~value_type()
```

<a id="sym-1670025"></a>

## boost::interprocess::ipcdetail::node_pool_allocation_impl::derived

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 420 · function

```
const Derived * boost::interprocess::ipcdetail::node_pool_allocation_impl::derived() const
```

AST · строки 420–421

```
421 Возвращает static_cast<const Derived*>(this)
```

<a id="sym-1670026"></a>

## boost::interprocess::ipcdetail::node_pool_allocation_impl::derived

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 422 · function

```
Derived * boost::interprocess::ipcdetail::node_pool_allocation_impl::derived()
```

AST · строки 422–423

```
423 Возвращает static_cast<Derived*>(this)
```

<a id="sym-1670027"></a>

## boost::interprocess::ipcdetail::node_pool_allocation_impl::node_pool::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 452 · function

```
type * boost::interprocess::ipcdetail::node_pool_allocation_impl::node_pool::get(void * p)
```

AST · строки 452–453

```
453 Возвращает static_cast<type*>(p)
```

<a id="sym-1670028"></a>

## boost::interprocess::ipcdetail::node_pool_allocation_impl::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 459 · function

```
pointer boost::interprocess::ipcdetail::node_pool_allocation_impl::allocate(size_type count,cvoid_pointer hint=0)
```

AST · строки 459–475

```
461 Операция — (void)hint
462 Операция — typedef typename node_pool<0>::type node_pool_t;
463 Объявляет — node_pool_t *pool = node_pool<0>::get(this->derived()->get_node_pool());
464 Если (size_overflows<sizeof(T)>(count))
465   Выбрасывает исключение — throw bad_alloc();
467 Иначе
467   Если (Version == 1 && count == 1)
468     Возвращает pointer(static_cast<value_type*> (pool->allocate_node()))
471   Иначе
472     Возвращает pointer(static_cast<value_type*> (pool->get_segment_manager()->allocate(count*sizeof(T))))
```

<a id="sym-1670029"></a>

## boost::interprocess::ipcdetail::node_pool_allocation_impl::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 478 · function

```
void boost::interprocess::ipcdetail::node_pool_allocation_impl::deallocate(const pointer & ptr,size_type count)
```

AST · строки 478–487

```
480 Операция — (void)count
481 Операция — typedef typename node_pool<0>::type node_pool_t;
482 Объявляет — node_pool_t *pool = node_pool<0>::get(this->derived()->get_node_pool());
483 Если (Version == 1 && count == 1)
484   Вызывает pool->deallocate_node(ipcdetail::to_raw_pointer(ptr))
485 Иначе
486   Вызывает pool->get_segment_manager()->deallocate((void*)ipcdetail::to_raw_pointer(ptr))
```

<a id="sym-1670030"></a>

## boost::interprocess::ipcdetail::node_pool_allocation_impl::allocate_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 492 · function

```
pointer boost::interprocess::ipcdetail::node_pool_allocation_impl::allocate_one()
```

AST · строки 492–497

```
494 Операция — typedef typename node_pool<0>::type node_pool_t;
495 Объявляет — node_pool_t *pool = node_pool<0>::get(this->derived()->get_node_pool());
496 Возвращает pointer(static_cast<value_type*>(pool->allocate_node()))
```

<a id="sym-1670031"></a>

## boost::interprocess::ipcdetail::node_pool_allocation_impl::allocate_individual

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 505 · function

```
void boost::interprocess::ipcdetail::node_pool_allocation_impl::allocate_individual(size_type num_elements,multiallocation_chain & chain)
```

AST · строки 505–510

```
507 Операция — typedef typename node_pool<0>::type node_pool_t;
508 Объявляет — node_pool_t *pool = node_pool<0>::get(this->derived()->get_node_pool());
509 Вызывает pool->allocate_nodes(num_elements, chain)
```

<a id="sym-1670032"></a>

## boost::interprocess::ipcdetail::node_pool_allocation_impl::deallocate_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 515 · function

```
void boost::interprocess::ipcdetail::node_pool_allocation_impl::deallocate_one(const pointer & p)
```

AST · строки 515–520

```
517 Операция — typedef typename node_pool<0>::type node_pool_t;
518 Объявляет — node_pool_t *pool = node_pool<0>::get(this->derived()->get_node_pool());
519 Вызывает pool->deallocate_node(ipcdetail::to_raw_pointer(p))
```

<a id="sym-1670033"></a>

## boost::interprocess::ipcdetail::node_pool_allocation_impl::deallocate_individual

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 528 · function

```
void boost::interprocess::ipcdetail::node_pool_allocation_impl::deallocate_individual(multiallocation_chain & chain)
```

AST · строки 528–532

```
530 Вызывает node_pool<0>::get(this->derived()->get_node_pool())->deallocate_nodes (chain)
```

<a id="sym-1670034"></a>

## boost::interprocess::ipcdetail::node_pool_allocation_impl::deallocate_free_blocks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 535 · function

```
void boost::interprocess::ipcdetail::node_pool_allocation_impl::deallocate_free_blocks()
```

AST · строки 535–536

```
536 Вызывает node_pool<0>::get(this->derived()->get_node_pool())->deallocate_free_blocks()
```

<a id="sym-1670035"></a>

## boost::interprocess::ipcdetail::node_pool_allocation_impl::deallocate_free_chunks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 540 · function

```
void boost::interprocess::ipcdetail::node_pool_allocation_impl::deallocate_free_chunks()
```

AST · строки 540–541

```
541 Вызывает node_pool<0>::get(this->derived()->get_node_pool())->deallocate_free_blocks()
```

<a id="sym-1670036"></a>

## boost::interprocess::ipcdetail::cached_allocator_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 549 · prototype

```
cached_allocator_impl & boost::interprocess::ipcdetail::cached_allocator_impl::operator =(const cached_allocator_impl & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1670037"></a>

## boost::interprocess::ipcdetail::cached_allocator_impl::cached_allocator_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 571 · function

```
boost::interprocess::ipcdetail::cached_allocator_impl::cached_allocator_impl(segment_manager * segment_mngr,size_type max_cached_nodes)
```

AST · строки 571–573

```
572 Инициализирует — : m_cache(segment_mngr, max_cached_nodes)
573 Пустое тело функции.
```

<a id="sym-1670038"></a>

## boost::interprocess::ipcdetail::cached_allocator_impl::cached_allocator_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 575 · function

```
boost::interprocess::ipcdetail::cached_allocator_impl::cached_allocator_impl(const cached_allocator_impl & other)
```

AST · строки 575–577

```
576 Инициализирует — : m_cache(other.m_cache)
577 Пустое тело функции.
```

<a id="sym-1670039"></a>

## boost::interprocess::ipcdetail::cached_allocator_impl::cached_allocator_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 583 · function

```
boost::interprocess::ipcdetail::cached_allocator_impl::cached_allocator_impl(const cached_allocator_impl<T2,NodePool2,Version> & other)
```

AST · строки 583–587

```
586 Инициализирует — : m_cache(other.get_segment_manager(), other.get_max_cached_nodes())
587 Пустое тело функции.
```

<a id="sym-1670040"></a>

## boost::interprocess::ipcdetail::cached_allocator_impl::get_node_pool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 591 · function

```
node_pool_t * boost::interprocess::ipcdetail::cached_allocator_impl::get_node_pool() const
```

Возвращает результат m_cache.get_node_pool без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 591–592

```
592 Возвращает m_cache.get_node_pool()
```

<a id="sym-1670041"></a>

## boost::interprocess::ipcdetail::cached_allocator_impl::get_segment_manager

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 596 · function

```
segment_manager * boost::interprocess::ipcdetail::cached_allocator_impl::get_segment_manager() const
```

Возвращает результат m_cache.get_segment_manager без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 596–597

```
597 Возвращает m_cache.get_segment_manager()
```

<a id="sym-1670042"></a>

## boost::interprocess::ipcdetail::cached_allocator_impl::set_max_cached_nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 601 · function

```
void boost::interprocess::ipcdetail::cached_allocator_impl::set_max_cached_nodes(size_type newmax)
```

Передаёт управление m_cache.set_max_cached_nodes с аргументами newmax. Сам вызов записан как отдельная инструкция.

AST · строки 601–602

```
602 Вызывает m_cache.set_max_cached_nodes(newmax)
```

<a id="sym-1670043"></a>

## boost::interprocess::ipcdetail::cached_allocator_impl::get_max_cached_nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 606 · function

```
size_type boost::interprocess::ipcdetail::cached_allocator_impl::get_max_cached_nodes() const
```

Возвращает результат m_cache.get_max_cached_nodes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 606–607

```
607 Возвращает m_cache.get_max_cached_nodes()
```

<a id="sym-1670044"></a>

## boost::interprocess::ipcdetail::cached_allocator_impl::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 611 · function

```
pointer boost::interprocess::ipcdetail::cached_allocator_impl::allocate(size_type count,cvoid_pointer hint=0)
```

AST · строки 611–625

```
613 Операция — (void)hint
614 Объявляет — void * ret;
615 Если (size_overflows<sizeof(T)>(count))
616   Выбрасывает исключение — throw bad_alloc();
618 Иначе
618   Если (Version == 1 && count == 1)
619     Записывает в ret значение m_cache.cached_allocation()
621   Иначе
622     Записывает в ret значение this->get_segment_manager()->allocate(count*sizeof(T))
624 Возвращает pointer(static_cast<T*>(ret))
```

<a id="sym-1670045"></a>

## boost::interprocess::ipcdetail::cached_allocator_impl::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 628 · function

```
void boost::interprocess::ipcdetail::cached_allocator_impl::deallocate(const pointer & ptr,size_type count)
```

AST · строки 628–637

```
630 Операция — (void)count
631 Если (Version == 1 && count == 1)
632   Вызывает m_cache.cached_deallocation(ipcdetail::to_raw_pointer(ptr))
634 Иначе
635   Вызывает this->get_segment_manager()->deallocate((void*)ipcdetail::to_raw_pointer(ptr))
```

<a id="sym-1670046"></a>

## boost::interprocess::ipcdetail::cached_allocator_impl::allocate_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 642 · function

```
pointer boost::interprocess::ipcdetail::cached_allocator_impl::allocate_one()
```

AST · строки 642–643

```
643 Возвращает pointer(static_cast<value_type*>(this->m_cache.cached_allocation()))
```

<a id="sym-1670047"></a>

## boost::interprocess::ipcdetail::cached_allocator_impl::allocate_individual

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 651 · function

```
void boost::interprocess::ipcdetail::cached_allocator_impl::allocate_individual(size_type num_elements,multiallocation_chain & chain)
```

Передаёт управление this->m_cache.cached_allocation с аргументами num_elements, chain. Сам вызов записан как отдельная инструкция.

AST · строки 651–652

```
652 Вызывает this->m_cache.cached_allocation(num_elements, chain)
```

<a id="sym-1670048"></a>

## boost::interprocess::ipcdetail::cached_allocator_impl::deallocate_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 657 · function

```
void boost::interprocess::ipcdetail::cached_allocator_impl::deallocate_one(const pointer & p)
```

AST · строки 657–658

```
658 Вызывает this->m_cache.cached_deallocation(ipcdetail::to_raw_pointer(p))
```

<a id="sym-1670049"></a>

## boost::interprocess::ipcdetail::cached_allocator_impl::deallocate_individual

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 666 · function

```
void boost::interprocess::ipcdetail::cached_allocator_impl::deallocate_individual(multiallocation_chain & chain)
```

Передаёт управление m_cache.cached_deallocation с аргументами chain. Сам вызов записан как отдельная инструкция.

AST · строки 666–667

```
667 Вызывает m_cache.cached_deallocation(chain)
```

<a id="sym-1670050"></a>

## boost::interprocess::ipcdetail::cached_allocator_impl::deallocate_free_blocks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 670 · function

```
void boost::interprocess::ipcdetail::cached_allocator_impl::deallocate_free_blocks()
```

AST · строки 670–671

```
671 Вызывает m_cache.get_node_pool()->deallocate_free_blocks()
```

<a id="sym-1670051"></a>

## boost::interprocess::ipcdetail::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 675 · function

```
void boost::interprocess::ipcdetail::swap(cached_allocator_impl & alloc1,cached_allocator_impl & alloc2)
```

AST · строки 675–676

```
676 Вызывает ::boost::adl_move_swap(alloc1.m_cache, alloc2.m_cache)
```

<a id="sym-1670052"></a>

## boost::interprocess::ipcdetail::cached_allocator_impl::deallocate_cache

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 678 · function

```
void boost::interprocess::ipcdetail::cached_allocator_impl::deallocate_cache()
```

Передаёт управление m_cache.deallocate_all_cached_nodes без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 678–679

```
679 Вызывает m_cache.deallocate_all_cached_nodes()
```

<a id="sym-1670053"></a>

## boost::interprocess::ipcdetail::cached_allocator_impl::deallocate_free_chunks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 682 · function

```
void boost::interprocess::ipcdetail::cached_allocator_impl::deallocate_free_chunks()
```

AST · строки 682–683

```
683 Вызывает m_cache.get_node_pool()->deallocate_free_blocks()
```

<a id="sym-1670054"></a>

## boost::interprocess::ipcdetail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 694 · function

```
bool boost::interprocess::ipcdetail::operator ==(const cached_allocator_impl<T,N,V> & alloc1,const cached_allocator_impl<T,N,V> & alloc2)
```

AST · строки 694–696

```
696 Возвращает alloc1.get_node_pool() == alloc2.get_node_pool()
```

<a id="sym-1670055"></a>

## boost::interprocess::ipcdetail::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 701 · function

```
bool boost::interprocess::ipcdetail::operator !=(const cached_allocator_impl<T,N,V> & alloc1,const cached_allocator_impl<T,N,V> & alloc2)
```

AST · строки 701–703

```
703 Возвращает alloc1.get_node_pool() != alloc2.get_node_pool()
```

<a id="sym-1670056"></a>

## boost::interprocess::ipcdetail::shared_pool_impl::shared_pool_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 728 · function

```
boost::interprocess::ipcdetail::shared_pool_impl::shared_pool_impl(segment_manager * segment_mngr)
```

AST · строки 728–730

```
729 Инициализирует — : private_node_allocator_t(segment_mngr)
730 Пустое тело функции.
```

<a id="sym-1670057"></a>

## boost::interprocess::ipcdetail::shared_pool_impl::~shared_pool_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 733 · function

```
boost::interprocess::ipcdetail::shared_pool_impl::~shared_pool_impl()
```

AST · строки 733–734

```
734 Пустое тело функции.
```

<a id="sym-1670058"></a>

## boost::interprocess::ipcdetail::shared_pool_impl::allocate_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 737 · function

```
void * boost::interprocess::ipcdetail::shared_pool_impl::allocate_node()
```

AST · строки 737–743

```
740 Объявляет — boost::interprocess::scoped_lock<mutex_type> guard(m_header);
742 Возвращает private_node_allocator_t::allocate_node()
```

<a id="sym-1670059"></a>

## boost::interprocess::ipcdetail::shared_pool_impl::deallocate_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 746 · function

```
void boost::interprocess::ipcdetail::shared_pool_impl::deallocate_node(void * ptr)
```

AST · строки 746–752

```
749 Объявляет — boost::interprocess::scoped_lock<mutex_type> guard(m_header);
751 Вызывает private_node_allocator_t::deallocate_node(ptr)
```

<a id="sym-1670060"></a>

## boost::interprocess::ipcdetail::shared_pool_impl::allocate_nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 756 · function

```
void boost::interprocess::ipcdetail::shared_pool_impl::allocate_nodes(const size_type n,multiallocation_chain & chain)
```

AST · строки 756–762

```
759 Объявляет — boost::interprocess::scoped_lock<mutex_type> guard(m_header);
761 Вызывает private_node_allocator_t::allocate_nodes(n, chain)
```

<a id="sym-1670061"></a>

## boost::interprocess::ipcdetail::shared_pool_impl::deallocate_nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 765 · function

```
void boost::interprocess::ipcdetail::shared_pool_impl::deallocate_nodes(multiallocation_chain & nodes,size_type num)
```

AST · строки 765–771

```
768 Объявляет — boost::interprocess::scoped_lock<mutex_type> guard(m_header);
770 Вызывает private_node_allocator_t::deallocate_nodes(nodes, num)
```

<a id="sym-1670062"></a>

## boost::interprocess::ipcdetail::shared_pool_impl::deallocate_nodes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 774 · function

```
void boost::interprocess::ipcdetail::shared_pool_impl::deallocate_nodes(multiallocation_chain & chain)
```

AST · строки 774–780

```
777 Объявляет — boost::interprocess::scoped_lock<mutex_type> guard(m_header);
779 Вызывает private_node_allocator_t::deallocate_nodes(chain)
```

<a id="sym-1670063"></a>

## boost::interprocess::ipcdetail::shared_pool_impl::deallocate_free_blocks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 783 · function

```
void boost::interprocess::ipcdetail::shared_pool_impl::deallocate_free_blocks()
```

AST · строки 783–789

```
786 Объявляет — boost::interprocess::scoped_lock<mutex_type> guard(m_header);
788 Вызывает private_node_allocator_t::deallocate_free_blocks()
```

<a id="sym-1670064"></a>

## boost::interprocess::ipcdetail::shared_pool_impl::purge_blocks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 794 · function

```
void boost::interprocess::ipcdetail::shared_pool_impl::purge_blocks()
```

AST · строки 794–800

```
797 Объявляет — boost::interprocess::scoped_lock<mutex_type> guard(m_header);
799 Вызывает private_node_allocator_t::purge_blocks()
```

<a id="sym-1670065"></a>

## boost::interprocess::ipcdetail::shared_pool_impl::inc_ref_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 803 · function

```
size_type boost::interprocess::ipcdetail::shared_pool_impl::inc_ref_count()
```

AST · строки 803–809

```
806 Объявляет — boost::interprocess::scoped_lock<mutex_type> guard(m_header);
808 Возвращает ++m_header.m_usecount
```

<a id="sym-1670066"></a>

## boost::interprocess::ipcdetail::shared_pool_impl::dec_ref_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 812 · function

```
size_type boost::interprocess::ipcdetail::shared_pool_impl::dec_ref_count()
```

AST · строки 812–819

```
815 Объявляет — boost::interprocess::scoped_lock<mutex_type> guard(m_header);
817 Вызывает BOOST_ASSERT(m_header.m_usecount > 0)
818 Возвращает --m_header.m_usecount
```

<a id="sym-1670067"></a>

## boost::interprocess::ipcdetail::shared_pool_impl::deallocate_free_chunks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 822 · function

```
void boost::interprocess::ipcdetail::shared_pool_impl::deallocate_free_chunks()
```

AST · строки 822–828

```
825 Объявляет — boost::interprocess::scoped_lock<mutex_type> guard(m_header);
827 Вызывает private_node_allocator_t::deallocate_free_blocks()
```

<a id="sym-1670068"></a>

## boost::interprocess::ipcdetail::shared_pool_impl::purge_chunks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 831 · function

```
void boost::interprocess::ipcdetail::shared_pool_impl::purge_chunks()
```

AST · строки 831–837

```
834 Объявляет — boost::interprocess::scoped_lock<mutex_type> guard(m_header);
836 Вызывает private_node_allocator_t::purge_blocks()
```

<a id="sym-1670069"></a>

## boost::interprocess::ipcdetail::shared_pool_impl::header_t::header_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/allocator_common.hpp, строка 846 · function

```
boost::interprocess::ipcdetail::shared_pool_impl::header_t::header_t()
```

AST · строки 846–847

```
847 Инициализирует — : m_usecount(0)
847 Пустое тело функции.
```

<a id="sym-1670070"></a>

## boost::interprocess::ipcdetail::private_node_pool::private_node_pool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/node_pool.hpp, строка 54 · prototype

```
boost::interprocess::ipcdetail::private_node_pool::private_node_pool()
```

Комментарий исходника

```
Non-copyable
```

<a id="sym-1670071"></a>

## boost::interprocess::ipcdetail::private_node_pool::private_node_pool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/node_pool.hpp, строка 55 · prototype

```
boost::interprocess::ipcdetail::private_node_pool::private_node_pool(const private_node_pool &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1670072"></a>

## boost::interprocess::ipcdetail::private_node_pool::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/node_pool.hpp, строка 56 · prototype

```
private_node_pool & boost::interprocess::ipcdetail::private_node_pool::operator =(const private_node_pool &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1670073"></a>

## boost::interprocess::ipcdetail::private_node_pool::private_node_pool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/node_pool.hpp, строка 67 · function

```
boost::interprocess::ipcdetail::private_node_pool::private_node_pool(segment_manager * segment_mngr)
```

AST · строки 67–69

```
68 Инициализирует — : base_t(segment_mngr, NodeSize, NodesPerBlock)
69 Пустое тело функции.
```

<a id="sym-1670074"></a>

## boost::interprocess::ipcdetail::private_node_pool::get_segment_manager

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/node_pool.hpp, строка 72 · function

```
segment_manager * boost::interprocess::ipcdetail::private_node_pool::get_segment_manager() const
```

AST · строки 72–73

```
73 Возвращает static_cast<segment_manager*>(base_t::get_segment_manager_base())
```

<a id="sym-1670075"></a>

## boost::interprocess::ipcdetail::shared_node_pool::shared_node_pool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/detail/node_pool.hpp, строка 100 · function

```
boost::interprocess::ipcdetail::shared_node_pool::shared_node_pool(SegmentManager * segment_mgnr)
```

AST · строки 100–102

```
101 Инициализирует — : base_t(segment_mgnr)
102 Пустое тело функции.
```

<a id="sym-1670076"></a>

## boost::interprocess::ipcdetail::node_allocator_base::node_pool::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/node_allocator.hpp, строка 78 · function

```
type * boost::interprocess::ipcdetail::node_allocator_base::node_pool::get(void * p)
```

AST · строки 78–79

```
79 Возвращает static_cast<type*>(p)
```

<a id="sym-1670077"></a>

## boost::interprocess::ipcdetail::node_allocator_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/node_allocator.hpp, строка 117 · prototype

```
node_allocator_base & boost::interprocess::ipcdetail::node_allocator_base::operator =(const node_allocator_base<Version2,T2,SegmentManager2,N2> &)
```

Комментарий исходника

```
!Not assignable from related node_allocator_base
```

<a id="sym-1670078"></a>

## boost::interprocess::ipcdetail::node_allocator_base::node_allocator_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/node_allocator.hpp, строка 128 · function

```
boost::interprocess::ipcdetail::node_allocator_base::node_allocator_base(segment_manager * segment_mngr)
```

AST · строки 128–129

```
129 Инициализирует — : mp_node_pool(ipcdetail::get_or_create_node_pool<typename node_pool<0>::type>(segment_mngr))
129 Пустое тело функции.
```

<a id="sym-1670079"></a>

## boost::interprocess::ipcdetail::node_allocator_base::node_allocator_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/node_allocator.hpp, строка 133 · function

```
boost::interprocess::ipcdetail::node_allocator_base::node_allocator_base(const node_allocator_base & other)
```

AST · строки 133–137

```
134 Инициализирует — : mp_node_pool(other.get_node_pool())
136 Вызывает node_pool<0>::get(ipcdetail::to_raw_pointer(mp_node_pool))->inc_ref_count()
```

<a id="sym-1670080"></a>

## boost::interprocess::ipcdetail::node_allocator_base::node_allocator_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/node_allocator.hpp, строка 143 · function

```
boost::interprocess::ipcdetail::node_allocator_base::node_allocator_base(const node_allocator_base<Version,T2,SegmentManager,NodesPerBlock> & other)
```

AST · строки 143–145

```
145 Инициализирует — : mp_node_pool(ipcdetail::get_or_create_node_pool<typename node_pool<0>::type>(other.get_segment_manager()))
145 Пустое тело функции.
```

<a id="sym-1670081"></a>

## boost::interprocess::ipcdetail::node_allocator_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/node_allocator.hpp, строка 148 · function

```
node_allocator_base & boost::interprocess::ipcdetail::node_allocator_base::operator =(const node_allocator_base & other)
```

Границы Ctags · строки 148–153

```
150 Объявляет — node_allocator_base c(other);
151 Вызывает boost::adl_move_swap(*this, c)
152 Возвращает *this
```

<a id="sym-1670082"></a>

## boost::interprocess::ipcdetail::node_allocator_base::~node_allocator_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/node_allocator.hpp, строка 157 · function

```
boost::interprocess::ipcdetail::node_allocator_base::~node_allocator_base()
```

AST · строки 157–158

```
158 Вызывает ipcdetail::destroy_node_pool_if_last_link(node_pool<0>::get(ipcdetail::to_raw_pointer(mp_node_pool)))
```

<a id="sym-1670083"></a>

## boost::interprocess::ipcdetail::node_allocator_base::get_node_pool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/node_allocator.hpp, строка 162 · function

```
void * boost::interprocess::ipcdetail::node_allocator_base::get_node_pool() const
```

Возвращает результат ipcdetail::to_raw_pointer с аргументами mp_node_pool. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–163

```
163 Возвращает ipcdetail::to_raw_pointer(mp_node_pool)
```

<a id="sym-1670084"></a>

## boost::interprocess::ipcdetail::node_allocator_base::get_segment_manager

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/node_allocator.hpp, строка 167 · function

```
segment_manager * boost::interprocess::ipcdetail::node_allocator_base::get_segment_manager() const
```

AST · строки 167–168

```
168 Возвращает node_pool<0>::get(ipcdetail::to_raw_pointer(mp_node_pool))->get_segment_manager()
```

<a id="sym-1670085"></a>

## boost::interprocess::ipcdetail::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/node_allocator.hpp, строка 172 · function

```
void boost::interprocess::ipcdetail::swap(self_t & alloc1,self_t & alloc2)
```

Передаёт управление boost::adl_move_swap с аргументами alloc1.mp_node_pool, alloc2.mp_node_pool. Сам вызов записан как отдельная инструкция.

AST · строки 172–173

```
173 Вызывает boost::adl_move_swap(alloc1.mp_node_pool, alloc2.mp_node_pool)
```

<a id="sym-1670086"></a>

## boost::interprocess::ipcdetail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/node_allocator.hpp, строка 184 · function

```
bool boost::interprocess::ipcdetail::operator ==(const node_allocator_base<V,T,S,NPC> & alloc1,const node_allocator_base<V,T,S,NPC> & alloc2)
```

AST · строки 184–186

```
186 Возвращает alloc1.get_node_pool() == alloc2.get_node_pool()
```

<a id="sym-1670087"></a>

## boost::interprocess::ipcdetail::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/node_allocator.hpp, строка 191 · function

```
bool boost::interprocess::ipcdetail::operator !=(const node_allocator_base<V,T,S,NPC> & alloc1,const node_allocator_base<V,T,S,NPC> & alloc2)
```

AST · строки 191–193

```
193 Возвращает alloc1.get_node_pool() != alloc2.get_node_pool()
```

<a id="sym-1670088"></a>

## boost::interprocess::ipcdetail::node_allocator_v1::node_allocator_v1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/node_allocator.hpp, строка 217 · function

```
boost::interprocess::ipcdetail::node_allocator_v1::node_allocator_v1(SegmentManager * segment_mngr)
```

AST · строки 217–219

```
218 Инициализирует — : base_t(segment_mngr)
219 Пустое тело функции.
```

<a id="sym-1670089"></a>

## boost::interprocess::ipcdetail::node_allocator_v1::node_allocator_v1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/node_allocator.hpp, строка 222 · function

```
boost::interprocess::ipcdetail::node_allocator_v1::node_allocator_v1(const node_allocator_v1<T2,SegmentManager,NodesPerBlock> & other)
```

AST · строки 222–225

```
224 Инициализирует — : base_t(other)
225 Пустое тело функции.
```

<a id="sym-1670090"></a>

## boost::interprocess::node_allocator::node_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/node_allocator.hpp, строка 267 · function

```
boost::interprocess::node_allocator::node_allocator(SegmentManager * segment_mngr)
```

AST · строки 267–269

```
268 Инициализирует — : base_t(segment_mngr)
269 Пустое тело функции.
```

<a id="sym-1670091"></a>

## boost::interprocess::node_allocator::node_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/node_allocator.hpp, строка 272 · function

```
boost::interprocess::node_allocator::node_allocator(const node_allocator<T2,SegmentManager,NodesPerBlock> & other)
```

AST · строки 272–275

```
274 Инициализирует — : base_t(other)
275 Пустое тело функции.
```

<a id="sym-1670092"></a>

## boost::interprocess::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/node_allocator.hpp, строка 437 · prototype

```
bool boost::interprocess::operator ==(const node_allocator<T,S,NPC> & alloc1,const node_allocator<T,S,NPC> & alloc2)
```

Комментарий исходника

```
!Equality test for same type
!of node_allocator
```

<a id="sym-1670093"></a>

## boost::interprocess::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/node_allocator.hpp, строка 443 · prototype

```
bool boost::interprocess::operator !=(const node_allocator<T,S,NPC> & alloc1,const node_allocator<T,S,NPC> & alloc2)
```

Комментарий исходника

```
!Inequality test for same type
!of node_allocator
```

<a id="sym-1670094"></a>

## boost::interprocess::ipcdetail::private_adaptive_pool_base::node_pool::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/private_adaptive_pool.hpp, строка 127 · function

```
type * boost::interprocess::ipcdetail::private_adaptive_pool_base::node_pool::get(void * p)
```

AST · строки 127–128

```
128 Возвращает static_cast<type*>(p)
```

<a id="sym-1670095"></a>

## boost::interprocess::ipcdetail::private_adaptive_pool_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/private_adaptive_pool.hpp, строка 134 · prototype

```
private_adaptive_pool_base & boost::interprocess::ipcdetail::private_adaptive_pool_base::operator =(const private_adaptive_pool_base<Version2,T2,MemoryAlgorithm2,N2,F2,OP2> &)
```

Комментарий исходника

```
!Not assignable from related private_adaptive_pool_base
```

<a id="sym-1670096"></a>

## boost::interprocess::ipcdetail::private_adaptive_pool_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/private_adaptive_pool.hpp, строка 138 · prototype

```
private_adaptive_pool_base & boost::interprocess::ipcdetail::private_adaptive_pool_base::operator =(const private_adaptive_pool_base &)
```

Комментарий исходника

```
!Not assignable from other private_adaptive_pool_base
```

<a id="sym-1670097"></a>

## boost::interprocess::ipcdetail::private_adaptive_pool_base::private_adaptive_pool_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/private_adaptive_pool.hpp, строка 143 · function

```
boost::interprocess::ipcdetail::private_adaptive_pool_base::private_adaptive_pool_base(segment_manager * segment_mngr)
```

AST · строки 143–145

```
144 Инициализирует — : m_node_pool(segment_mngr)
145 Пустое тело функции.
```

<a id="sym-1670098"></a>

## boost::interprocess::ipcdetail::private_adaptive_pool_base::private_adaptive_pool_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/private_adaptive_pool.hpp, строка 148 · function

```
boost::interprocess::ipcdetail::private_adaptive_pool_base::private_adaptive_pool_base(const private_adaptive_pool_base & other)
```

AST · строки 148–150

```
149 Инициализирует — : m_node_pool(other.get_segment_manager())
150 Пустое тело функции.
```

<a id="sym-1670099"></a>

## boost::interprocess::ipcdetail::private_adaptive_pool_base::private_adaptive_pool_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/private_adaptive_pool.hpp, строка 154 · function

```
boost::interprocess::ipcdetail::private_adaptive_pool_base::private_adaptive_pool_base(const private_adaptive_pool_base<Version,T2,SegmentManager,NodesPerBlock,MaxFreeBlocks,OverheadPercent> & other)
```

AST · строки 154–158

```
157 Инициализирует — : m_node_pool(other.get_segment_manager())
158 Пустое тело функции.
```

<a id="sym-1670100"></a>

## boost::interprocess::ipcdetail::private_adaptive_pool_base::~private_adaptive_pool_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/private_adaptive_pool.hpp, строка 161 · function

```
boost::interprocess::ipcdetail::private_adaptive_pool_base::~private_adaptive_pool_base()
```

AST · строки 161–162

```
162 Пустое тело функции.
```

<a id="sym-1670101"></a>

## boost::interprocess::ipcdetail::private_adaptive_pool_base::get_segment_manager

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/private_adaptive_pool.hpp, строка 165 · function

```
segment_manager * boost::interprocess::ipcdetail::private_adaptive_pool_base::get_segment_manager() const
```

Возвращает результат m_node_pool.get_segment_manager без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–166

```
166 Возвращает m_node_pool.get_segment_manager()
```

<a id="sym-1670102"></a>

## boost::interprocess::ipcdetail::private_adaptive_pool_base::get_node_pool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/private_adaptive_pool.hpp, строка 169 · function

```
node_pool_t * boost::interprocess::ipcdetail::private_adaptive_pool_base::get_node_pool() const
```

AST · строки 169–170

```
170 Возвращает const_cast<node_pool_t*>(&m_node_pool)
```

<a id="sym-1670103"></a>

## boost::interprocess::ipcdetail::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/private_adaptive_pool.hpp, строка 174 · function

```
void boost::interprocess::ipcdetail::swap(self_t & alloc1,self_t & alloc2)
```

Передаёт управление boost::adl_move_swap с аргументами alloc1.m_node_pool, alloc2.m_node_pool. Сам вызов записан как отдельная инструкция.

AST · строки 174–175

```
175 Вызывает boost::adl_move_swap(alloc1.m_node_pool, alloc2.m_node_pool)
```

<a id="sym-1670104"></a>

## boost::interprocess::ipcdetail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/private_adaptive_pool.hpp, строка 185 · function

```
bool boost::interprocess::ipcdetail::operator ==(const private_adaptive_pool_base<V,T,S,NodesPerBlock,F,OP> & alloc1,const private_adaptive_pool_base<V,T,S,NodesPerBlock,F,OP> & alloc2)
```

AST · строки 185–187

```
187 Возвращает &alloc1 == &alloc2
```

<a id="sym-1670105"></a>

## boost::interprocess::ipcdetail::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/private_adaptive_pool.hpp, строка 191 · function

```
bool boost::interprocess::ipcdetail::operator !=(const private_adaptive_pool_base<V,T,S,NodesPerBlock,F,OP> & alloc1,const private_adaptive_pool_base<V,T,S,NodesPerBlock,F,OP> & alloc2)
```

AST · строки 191–193

```
193 Возвращает &alloc1 != &alloc2
```

<a id="sym-1670106"></a>

## boost::interprocess::ipcdetail::private_adaptive_pool_v1::private_adaptive_pool_v1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/private_adaptive_pool.hpp, строка 221 · function

```
boost::interprocess::ipcdetail::private_adaptive_pool_v1::private_adaptive_pool_v1(SegmentManager * segment_mngr)
```

AST · строки 221–223

```
222 Инициализирует — : base_t(segment_mngr)
223 Пустое тело функции.
```

<a id="sym-1670107"></a>

## boost::interprocess::ipcdetail::private_adaptive_pool_v1::private_adaptive_pool_v1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/private_adaptive_pool.hpp, строка 226 · function

```
boost::interprocess::ipcdetail::private_adaptive_pool_v1::private_adaptive_pool_v1(const private_adaptive_pool_v1<T2,SegmentManager,NodesPerBlock,MaxFreeBlocks,OverheadPercent> & other)
```

AST · строки 226–229

```
228 Инициализирует — : base_t(other)
229 Пустое тело функции.
```

<a id="sym-1670108"></a>

## boost::interprocess::private_adaptive_pool::private_adaptive_pool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/private_adaptive_pool.hpp, строка 281 · function

```
boost::interprocess::private_adaptive_pool::private_adaptive_pool(SegmentManager * segment_mngr)
```

AST · строки 281–283

```
282 Инициализирует — : base_t(segment_mngr)
283 Пустое тело функции.
```

<a id="sym-1670109"></a>

## boost::interprocess::private_adaptive_pool::private_adaptive_pool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/private_adaptive_pool.hpp, строка 286 · function

```
boost::interprocess::private_adaptive_pool::private_adaptive_pool(const private_adaptive_pool<T2,SegmentManager,NodesPerBlock,MaxFreeBlocks,OverheadPercent> & other)
```

AST · строки 286–289

```
288 Инициализирует — : base_t(other)
289 Пустое тело функции.
```

<a id="sym-1670110"></a>

## boost::interprocess::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/private_adaptive_pool.hpp, строка 452 · prototype

```
bool boost::interprocess::operator ==(const private_adaptive_pool<T,S,NodesPerBlock,F,OP> & alloc1,const private_adaptive_pool<T,S,NodesPerBlock,F,OP> & alloc2)
```

Комментарий исходника

```
!Equality test for same type
!of private_adaptive_pool
```

<a id="sym-1670111"></a>

## boost::interprocess::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/private_adaptive_pool.hpp, строка 458 · prototype

```
bool boost::interprocess::operator !=(const private_adaptive_pool<T,S,NodesPerBlock,F,OP> & alloc1,const private_adaptive_pool<T,S,NodesPerBlock,F,OP> & alloc2)
```

Комментарий исходника

```
!Inequality test for same type
!of private_adaptive_pool
```

<a id="sym-1670112"></a>

## boost::interprocess::ipcdetail::private_node_allocator_base::node_pool::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/private_node_allocator.hpp, строка 119 · function

```
type * boost::interprocess::ipcdetail::private_node_allocator_base::node_pool::get(void * p)
```

AST · строки 119–120

```
120 Возвращает static_cast<type*>(p)
```

<a id="sym-1670113"></a>

## boost::interprocess::ipcdetail::private_node_allocator_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/private_node_allocator.hpp, строка 126 · prototype

```
private_node_allocator_base & boost::interprocess::ipcdetail::private_node_allocator_base::operator =(const private_node_allocator_base<Version2,T2,MemoryAlgorithm2,N2> &)
```

Комментарий исходника

```
!Not assignable from related private_node_allocator_base
```

<a id="sym-1670114"></a>

## boost::interprocess::ipcdetail::private_node_allocator_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/private_node_allocator.hpp, строка 130 · prototype

```
private_node_allocator_base & boost::interprocess::ipcdetail::private_node_allocator_base::operator =(const private_node_allocator_base &)
```

Комментарий исходника

```
!Not assignable from other private_node_allocator_base
```

<a id="sym-1670115"></a>

## boost::interprocess::ipcdetail::private_node_allocator_base::private_node_allocator_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/private_node_allocator.hpp, строка 135 · function

```
boost::interprocess::ipcdetail::private_node_allocator_base::private_node_allocator_base(segment_manager * segment_mngr)
```

AST · строки 135–137

```
136 Инициализирует — : m_node_pool(segment_mngr)
137 Пустое тело функции.
```

<a id="sym-1670116"></a>

## boost::interprocess::ipcdetail::private_node_allocator_base::private_node_allocator_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/private_node_allocator.hpp, строка 140 · function

```
boost::interprocess::ipcdetail::private_node_allocator_base::private_node_allocator_base(const private_node_allocator_base & other)
```

AST · строки 140–142

```
141 Инициализирует — : m_node_pool(other.get_segment_manager())
142 Пустое тело функции.
```

<a id="sym-1670117"></a>

## boost::interprocess::ipcdetail::private_node_allocator_base::private_node_allocator_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/private_node_allocator.hpp, строка 146 · function

```
boost::interprocess::ipcdetail::private_node_allocator_base::private_node_allocator_base(const private_node_allocator_base<Version,T2,SegmentManager,NodesPerBlock> & other)
```

AST · строки 146–150

```
149 Инициализирует — : m_node_pool(other.get_segment_manager())
150 Пустое тело функции.
```

<a id="sym-1670118"></a>

## boost::interprocess::ipcdetail::private_node_allocator_base::~private_node_allocator_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/private_node_allocator.hpp, строка 153 · function

```
boost::interprocess::ipcdetail::private_node_allocator_base::~private_node_allocator_base()
```

AST · строки 153–154

```
154 Пустое тело функции.
```

<a id="sym-1670119"></a>

## boost::interprocess::ipcdetail::private_node_allocator_base::get_segment_manager

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/private_node_allocator.hpp, строка 157 · function

```
segment_manager * boost::interprocess::ipcdetail::private_node_allocator_base::get_segment_manager() const
```

Возвращает результат m_node_pool.get_segment_manager без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–158

```
158 Возвращает m_node_pool.get_segment_manager()
```

<a id="sym-1670120"></a>

## boost::interprocess::ipcdetail::private_node_allocator_base::get_node_pool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/private_node_allocator.hpp, строка 161 · function

```
node_pool_t * boost::interprocess::ipcdetail::private_node_allocator_base::get_node_pool() const
```

AST · строки 161–162

```
162 Возвращает const_cast<node_pool_t*>(&m_node_pool)
```

<a id="sym-1670121"></a>

## boost::interprocess::ipcdetail::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/private_node_allocator.hpp, строка 166 · function

```
void boost::interprocess::ipcdetail::swap(self_t & alloc1,self_t & alloc2)
```

Передаёт управление boost::adl_move_swap с аргументами alloc1.m_node_pool, alloc2.m_node_pool. Сам вызов записан как отдельная инструкция.

AST · строки 166–167

```
167 Вызывает boost::adl_move_swap(alloc1.m_node_pool, alloc2.m_node_pool)
```

<a id="sym-1670122"></a>

## boost::interprocess::ipcdetail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/private_node_allocator.hpp, строка 177 · function

```
bool boost::interprocess::ipcdetail::operator ==(const private_node_allocator_base<V,T,S,NPC> & alloc1,const private_node_allocator_base<V,T,S,NPC> & alloc2)
```

AST · строки 177–179

```
179 Возвращает &alloc1 == &alloc2
```

<a id="sym-1670123"></a>

## boost::interprocess::ipcdetail::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/private_node_allocator.hpp, строка 183 · function

```
bool boost::interprocess::ipcdetail::operator !=(const private_node_allocator_base<V,T,S,NPC> & alloc1,const private_node_allocator_base<V,T,S,NPC> & alloc2)
```

AST · строки 183–185

```
185 Возвращает &alloc1 != &alloc2
```

<a id="sym-1670124"></a>

## boost::interprocess::ipcdetail::private_node_allocator_v1::private_node_allocator_v1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/private_node_allocator.hpp, строка 209 · function

```
boost::interprocess::ipcdetail::private_node_allocator_v1::private_node_allocator_v1(SegmentManager * segment_mngr)
```

AST · строки 209–211

```
210 Инициализирует — : base_t(segment_mngr)
211 Пустое тело функции.
```

<a id="sym-1670125"></a>

## boost::interprocess::ipcdetail::private_node_allocator_v1::private_node_allocator_v1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/private_node_allocator.hpp, строка 214 · function

```
boost::interprocess::ipcdetail::private_node_allocator_v1::private_node_allocator_v1(const private_node_allocator_v1<T2,SegmentManager,NodesPerBlock> & other)
```

AST · строки 214–217

```
216 Инициализирует — : base_t(other)
217 Пустое тело функции.
```

<a id="sym-1670126"></a>

## boost::interprocess::private_node_allocator::private_node_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/private_node_allocator.hpp, строка 258 · function

```
boost::interprocess::private_node_allocator::private_node_allocator(SegmentManager * segment_mngr)
```

AST · строки 258–260

```
259 Инициализирует — : base_t(segment_mngr)
260 Пустое тело функции.
```

<a id="sym-1670127"></a>

## boost::interprocess::private_node_allocator::private_node_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/private_node_allocator.hpp, строка 263 · function

```
boost::interprocess::private_node_allocator::private_node_allocator(const private_node_allocator<T2,SegmentManager,NodesPerBlock> & other)
```

AST · строки 263–266

```
265 Инициализирует — : base_t(other)
266 Пустое тело функции.
```

<a id="sym-1670128"></a>

## boost::interprocess::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/private_node_allocator.hpp, строка 429 · prototype

```
bool boost::interprocess::operator ==(const private_node_allocator<T,S,NodesPerBlock,F,OP> & alloc1,const private_node_allocator<T,S,NodesPerBlock,F,OP> & alloc2)
```

Комментарий исходника

```
!Equality test for same type
!of private_node_allocator
```

<a id="sym-1670129"></a>

## boost::interprocess::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/allocators/private_node_allocator.hpp, строка 435 · prototype

```
bool boost::interprocess::operator !=(const private_node_allocator<T,S,NodesPerBlock,F,OP> & alloc1,const private_node_allocator<T,S,NodesPerBlock,F,OP> & alloc2)
```

Комментарий исходника

```
!Inequality test for same type
!of private_node_allocator
```

<a id="sym-1670130"></a>

## boost::interprocess::ipcdetail::raw_mapped_region_creator::create_posix_mapped_region

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/anonymous_shared_memory.hpp, строка 54 · function

```
mapped_region boost::interprocess::ipcdetail::raw_mapped_region_creator::create_posix_mapped_region(void * address,std::size_t size)
```

AST · строки 54–60

```
56 Объявляет — mapped_region region;
57 Записывает в region.m_base значение address
58 Записывает в region.m_size значение size
59 Возвращает region
```

<a id="sym-1670131"></a>

## boost::interprocess::anonymous_shared_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/anonymous_shared_memory.hpp, строка 73 · function

```
mapped_region boost::interprocess::anonymous_shared_memory(std::size_t size,void * address=0)
```

Границы Ctags · строки 73–111

```
76 Объявляет — int flags;
77 Объявляет — int fd = -1;
79 Ветка препроцессора — #if defined(MAP_ANONYMOUS) //Use MAP_ANONYMOUS
80   Записывает в flags значение MAP_ANONYMOUS | MAP_SHARED
81   Ветка препроцессора — #elif !defined(MAP_ANONYMOUS) && defined(MAP_ANON) //use MAP_ANON
82     Записывает в flags значение MAP_ANON | MAP_SHARED
83     Ветка препроцессора — #else // Use "/dev/zero"
84       Записывает в fd значение open("/dev/zero", O_RDWR)
85       Записывает в flags значение MAP_SHARED
86       Если (fd == -1)
87         Объявляет — error_info err = system_error_code();
88         Выбрасывает исключение — throw interprocess_exception(err);
93 Записывает в address значение mmap( address , size , PROT_READ|PROT_WRITE , flags , fd , 0)
100 Если (address == MAP_FAILED)
101   Если (fd != -1)
102     Вызывает close(fd)
103   Объявляет — error_info err = system_error_code();
104   Выбрасывает исключение — throw interprocess_exception(err);
107 Если (fd != -1)
108   Вызывает close(fd)
110 Возвращает ipcdetail::raw_mapped_region_creator::create_posix_mapped_region(address, size)
```

<a id="sym-1670132"></a>

## boost::interprocess::ipcdetail::atomic_inc32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/atomic.hpp, строка 45 · prototype

```
boost::uint32_t boost::interprocess::ipcdetail::atomic_inc32(volatile boost::uint32_t * mem)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1671.md#sym-1670138) · [вариант 2](symbols-1671.md#sym-1670144) · [вариант 3](symbols-1671.md#sym-1670150) · [вариант 4](symbols-1671.md#sym-1670156) · [вариант 5](symbols-1671.md#sym-1670161) · [вариант 6](symbols-1671.md#sym-1670168) · [вариант 7](symbols-1671.md#sym-1670174) · [вариант 8](symbols-1671.md#sym-1670180)

Комментарий исходника

```
! Atomically increment an boost::uint32_t by 1
! "mem": pointer to the object
! Returns the old value pointed to by mem
```

<a id="sym-1670133"></a>

## boost::interprocess::ipcdetail::atomic_read32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/atomic.hpp, строка 48 · prototype

```
boost::uint32_t boost::interprocess::ipcdetail::atomic_read32(volatile boost::uint32_t * mem)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1671.md#sym-1670139) · [вариант 2](symbols-1671.md#sym-1670146) · [вариант 3](symbols-1671.md#sym-1670152) · [вариант 4](symbols-1671.md#sym-1670158) · [вариант 5](symbols-1671.md#sym-1670162) · [вариант 6](symbols-1671.md#sym-1670170) · [вариант 7](symbols-1671.md#sym-1670176) · [вариант 8](symbols-1671.md#sym-1670182)

Комментарий исходника

```
! Atomically read an boost::uint32_t from memory
```

<a id="sym-1670134"></a>

## boost::interprocess::ipcdetail::atomic_write32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/atomic.hpp, строка 53 · prototype

```
void boost::interprocess::ipcdetail::atomic_write32(volatile boost::uint32_t * mem,boost::uint32_t val)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1671.md#sym-1670140) · [вариант 2](symbols-1671.md#sym-1670147) · [вариант 3](symbols-1671.md#sym-1670153) · [вариант 4](symbols-1671.md#sym-1670159) · [вариант 5](symbols-1671.md#sym-1670163) · [вариант 6](symbols-1671.md#sym-1670172) · [вариант 7](symbols-1671.md#sym-1670178) · [вариант 8](symbols-1671.md#sym-1670184)

Комментарий исходника

```
! Atomically set an boost::uint32_t in memory
! "mem": pointer to the object
! "param": val value that the object will assume
```

<a id="sym-1670135"></a>

## boost::interprocess::ipcdetail::atomic_cas32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/atomic.hpp, строка 61 · prototype

```
boost::uint32_t boost::interprocess::ipcdetail::atomic_cas32(volatile boost::uint32_t * mem,boost::uint32_t with,boost::uint32_t cmp)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1671.md#sym-1670141) · [вариант 2](symbols-1671.md#sym-1670142) · [вариант 3](symbols-1671.md#sym-1670149) · [вариант 4](symbols-1671.md#sym-1670155) · [вариант 5](symbols-1671.md#sym-1670164) · [вариант 6](symbols-1671.md#sym-1670171) · [вариант 7](symbols-1671.md#sym-1670177) · [вариант 8](symbols-1671.md#sym-1670183)

Комментарий исходника

```
! Compare an boost::uint32_t's value with "cmp".
! If they are the same swap the value with "with"
! "mem": pointer to the value
! "with": what to swap it with
! "cmp": the value to compare it to
! Returns the old value of *mem
```

<a id="sym-1670136"></a>

## _ReadWriteBarrier

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/atomic.hpp, строка 73 · prototype

```
void _ReadWriteBarrier(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1670137"></a>

## boost::interprocess::ipcdetail::atomic_dec32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/atomic.hpp, строка 96 · function

```
boost::uint32_t boost::interprocess::ipcdetail::atomic_dec32(volatile boost::uint32_t * mem)
```

AST · строки 96–97

```
97 Возвращает (boost::uint32_t)winapi::interlocked_decrement(reinterpret_cast<volatile long*>(mem)) + 1
```

<a id="sym-1670138"></a>

## boost::interprocess::ipcdetail::atomic_inc32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/atomic.hpp, строка 102 · function

```
boost::uint32_t boost::interprocess::ipcdetail::atomic_inc32(volatile boost::uint32_t * mem)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_DETAIL_ATOMIC_HPP
#if defined (BOOST_INTERPROCESS_WINDOWS)
```

AST · строки 102–103

```
103 Возвращает (boost::uint32_t)winapi::interlocked_increment(reinterpret_cast<volatile long*>(mem))-1
```

<a id="sym-1670139"></a>

## boost::interprocess::ipcdetail::atomic_read32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/atomic.hpp, строка 106 · function

```
boost::uint32_t boost::interprocess::ipcdetail::atomic_read32(volatile boost::uint32_t * mem)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_DETAIL_ATOMIC_HPP
#if defined (BOOST_INTERPROCESS_WINDOWS)
```

AST · строки 106–111

```
108 Объявляет — const boost::uint32_t val = *mem;
109 Операция — BOOST_INTERPROCESS_READ_WRITE_BARRIER
110 Возвращает val
```

<a id="sym-1670140"></a>

## boost::interprocess::ipcdetail::atomic_write32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/atomic.hpp, строка 116 · function

```
void boost::interprocess::ipcdetail::atomic_write32(volatile boost::uint32_t * mem,boost::uint32_t val)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_DETAIL_ATOMIC_HPP
#if defined (BOOST_INTERPROCESS_WINDOWS)
```

AST · строки 116–117

```
117 Вызывает winapi::interlocked_exchange(reinterpret_cast<volatile long*>(mem), (long)val)
```

<a id="sym-1670141"></a>

## boost::interprocess::ipcdetail::atomic_cas32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/atomic.hpp, строка 125 · function

```
boost::uint32_t boost::interprocess::ipcdetail::atomic_cas32(volatile boost::uint32_t * mem,boost::uint32_t with,boost::uint32_t cmp)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_DETAIL_ATOMIC_HPP
#if defined (BOOST_INTERPROCESS_WINDOWS)
```

AST · строки 125–127

```
127 Возвращает (boost::uint32_t)winapi::interlocked_compare_exchange(reinterpret_cast<volatile long*>(mem), (long)with, (long)cmp)
```

<a id="sym-1670142"></a>

## boost::interprocess::ipcdetail::atomic_cas32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/atomic.hpp, строка 145 · function

```
boost::uint32_t boost::interprocess::ipcdetail::atomic_cas32(volatile boost::uint32_t * mem,boost::uint32_t with,boost::uint32_t cmp)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_DETAIL_ATOMIC_HPP
#if defined (BOOST_INTERPROCESS_WINDOWS) → #elif defined(__GNUC__) && (defined(__i386__) || defined(__x86_64__)) && !defined(_CRAYC)
```

AST · строки 145–157

```
148 Объявляет — boost::uint32_t prev = cmp;
150 Операция — __asm__ __volatile__ ( "lock\n\t" "cmpxchg %2,%0" : "+m"(*mem), "+a"(prev) : "r"(with) : "cc")
156 Возвращает prev
```

<a id="sym-1670143"></a>

## boost::interprocess::ipcdetail::atomic_add32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/atomic.hpp, строка 163 · function

```
boost::uint32_t boost::interprocess::ipcdetail::atomic_add32(volatile boost::uint32_t * mem,boost::uint32_t val)
```

AST · строки 163–181

```
169 Объявляет — boost::uint32_t r;
171 Операция — asm volatile ( "lock\n\t" "xadd %1, %0": "+m"( *mem ), "=r"( r ): // outputs (%0, %1) "1"( val ): // inputs (%2 == %1) "memory", "cc" // clobbers )
180 Возвращает r
```

<a id="sym-1670144"></a>

## boost::interprocess::ipcdetail::atomic_inc32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/atomic.hpp, строка 186 · function

```
boost::uint32_t boost::interprocess::ipcdetail::atomic_inc32(volatile boost::uint32_t * mem)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_DETAIL_ATOMIC_HPP
#if defined (BOOST_INTERPROCESS_WINDOWS) → #elif defined(__GNUC__) && (defined(__i386__) || defined(__x86_64__)) && !defined(_CRAYC)
```

Возвращает результат atomic_add32 с аргументами mem, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–187

```
187 Возвращает atomic_add32(mem, 1)
```

<a id="sym-1670145"></a>

## boost::interprocess::ipcdetail::atomic_dec32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/atomic.hpp, строка 192 · function

```
boost::uint32_t boost::interprocess::ipcdetail::atomic_dec32(volatile boost::uint32_t * mem)
```

AST · строки 192–193

```
193 Возвращает atomic_add32(mem, (boost::uint32_t)-1)
```

<a id="sym-1670146"></a>

## boost::interprocess::ipcdetail::atomic_read32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/atomic.hpp, строка 196 · function

```
boost::uint32_t boost::interprocess::ipcdetail::atomic_read32(volatile boost::uint32_t * mem)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_DETAIL_ATOMIC_HPP
#if defined (BOOST_INTERPROCESS_WINDOWS) → #elif defined(__GNUC__) && (defined(__i386__) || defined(__x86_64__)) && !defined(_CRAYC)
```

AST · строки 196–201

```
198 Объявляет — const boost::uint32_t val = *mem;
199 Операция — __asm__ __volatile__ ( "" ::: "memory" )
200 Возвращает val
```

<a id="sym-1670147"></a>

## boost::interprocess::ipcdetail::atomic_write32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/atomic.hpp, строка 206 · function

```
void boost::interprocess::ipcdetail::atomic_write32(volatile boost::uint32_t * mem,boost::uint32_t val)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_DETAIL_ATOMIC_HPP
#if defined (BOOST_INTERPROCESS_WINDOWS) → #elif defined(__GNUC__) && (defined(__i386__) || defined(__x86_64__)) && !defined(_CRAYC)
```

AST · строки 206–214

```
208 Операция — __asm__ __volatile__ ( "xchgl %0, %1" : "+r" (val), "+m" (*mem) :: "memory" )
```

<a id="sym-1670148"></a>

## boost::interprocess::ipcdetail::atomic_add32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/atomic.hpp, строка 230 · function

```
boost::uint32_t boost::interprocess::ipcdetail::atomic_add32(volatile boost::uint32_t * mem,boost::uint32_t val)
```

AST с фрагментами · строки 230–246

```
232 Объявляет — boost::uint32_t prev, temp;
234 Операция — asm volatile ( BOOST_INTERPROCESS_DETAIL_PPC_ASM_LABEL("1")
237 Операция — "lwarx  %0,0,%2\n\t" "add    %1,%0,%3\n\t" "stwcx. %1,0,%2\n\t" BOOST_INTERPROCESS_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-12") : "=&r" (prev), "=&r" (temp) : "b" (mem), "r" (val) : "cc", "memory"
245 Возвращает prev
```

<a id="sym-1670149"></a>

## boost::interprocess::ipcdetail::atomic_cas32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/atomic.hpp, строка 254 · function

```
boost::uint32_t boost::interprocess::ipcdetail::atomic_cas32(volatile boost::uint32_t * mem,boost::uint32_t with,boost::uint32_t cmp)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_DETAIL_ATOMIC_HPP
#if defined (BOOST_INTERPROCESS_WINDOWS) → #elif defined(__GNUC__) && (defined(__i386__) || defined(__x86_64__)) && !defined(_CRAYC) → #elif defined(__GNUC__) && (defined(__PPC__) || defined(__ppc__))
```

AST с фрагментами · строки 254–273

```
257 Объявляет — boost::uint32_t prev;
259 Операция — asm volatile ( BOOST_INTERPROCESS_DETAIL_PPC_ASM_LABEL("1")
262 Вызывает "lwarx  %0,0,%1\n\t" "cmpw   %0,%3\n\t" BOOST_INTERPROCESS_DETAIL_PPC_ASM_JUMP("bne-", "2f", "+12")
265 Операция — "stwcx. %2,0,%1\n\t"
266 Вызывает BOOST_INTERPROCESS_DETAIL_PPC_ASM_JUMP("bne-", "1b", "-16")
267 Операция — BOOST_INTERPROCESS_DETAIL_PPC_ASM_LABEL("2") : "=&r"(prev) : "b" (mem), "r" (with), "r" (cmp) : "cc", "memory"
272 Возвращает prev
```

<a id="sym-1670150"></a>

## boost::interprocess::ipcdetail::atomic_inc32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/atomic.hpp, строка 278 · function

```
boost::uint32_t boost::interprocess::ipcdetail::atomic_inc32(volatile boost::uint32_t * mem)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_DETAIL_ATOMIC_HPP
#if defined (BOOST_INTERPROCESS_WINDOWS) → #elif defined(__GNUC__) && (defined(__i386__) || defined(__x86_64__)) && !defined(_CRAYC) → #elif defined(__GNUC__) && (defined(__PPC__) || defined(__ppc__))
```

Возвращает результат atomic_add32 с аргументами mem, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 278–279

```
279 Возвращает atomic_add32(mem, 1)
```

<a id="sym-1670151"></a>

## boost::interprocess::ipcdetail::atomic_dec32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/atomic.hpp, строка 284 · function

```
boost::uint32_t boost::interprocess::ipcdetail::atomic_dec32(volatile boost::uint32_t * mem)
```

AST · строки 284–285

```
285 Возвращает atomic_add32(mem, boost::uint32_t(-1u))
```

<a id="sym-1670152"></a>

## boost::interprocess::ipcdetail::atomic_read32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/atomic.hpp, строка 288 · function

```
boost::uint32_t boost::interprocess::ipcdetail::atomic_read32(volatile boost::uint32_t * mem)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_DETAIL_ATOMIC_HPP
#if defined (BOOST_INTERPROCESS_WINDOWS) → #elif defined(__GNUC__) && (defined(__i386__) || defined(__x86_64__)) && !defined(_CRAYC) → #elif defined(__GNUC__) && (defined(__PPC__) || defined(__ppc__))
```

AST · строки 288–293

```
290 Объявляет — const boost::uint32_t val = *mem;
291 Операция — __asm__ __volatile__ ( "" ::: "memory" )
292 Возвращает val
```

<a id="sym-1670153"></a>

## boost::interprocess::ipcdetail::atomic_write32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/atomic.hpp, строка 298 · function

```
void boost::interprocess::ipcdetail::atomic_write32(volatile boost::uint32_t * mem,boost::uint32_t val)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_DETAIL_ATOMIC_HPP
#if defined (BOOST_INTERPROCESS_WINDOWS) → #elif defined(__GNUC__) && (defined(__i386__) || defined(__x86_64__)) && !defined(_CRAYC) → #elif defined(__GNUC__) && (defined(__PPC__) || defined(__ppc__))
```

AST · строки 298–299

```
299 Записывает в *mem значение val
```

<a id="sym-1670154"></a>

## boost::interprocess::ipcdetail::atomic_add32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/atomic.hpp, строка 317 · function

```
boost::uint32_t boost::interprocess::ipcdetail::atomic_add32(volatile boost::uint32_t * mem,boost::uint32_t val)
```

AST · строки 317–318

```
318 Возвращает atomic_add_32_nv(reinterpret_cast<volatile ::uint32_t*>(mem), (int32_t)val) - val
```

<a id="sym-1670155"></a>

## boost::interprocess::ipcdetail::atomic_cas32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/atomic.hpp, строка 326 · function

```
boost::uint32_t boost::interprocess::ipcdetail::atomic_cas32(volatile boost::uint32_t * mem,boost::uint32_t with,boost::uint32_t cmp)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_DETAIL_ATOMIC_HPP
#if defined (BOOST_INTERPROCESS_WINDOWS) → #elif defined(__GNUC__) && (defined(__i386__) || defined(__x86_64__)) && !defined(_CRAYC) → #elif defined(__GNUC__) && (defined(__PPC__) || defined(__ppc__)) → #elif (defined(sun) || defined(__sun))
```

AST · строки 326–328

```
328 Возвращает atomic_cas_32(reinterpret_cast<volatile ::uint32_t*>(mem), cmp, with)
```

<a id="sym-1670156"></a>

## boost::interprocess::ipcdetail::atomic_inc32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/atomic.hpp, строка 333 · function

```
boost::uint32_t boost::interprocess::ipcdetail::atomic_inc32(volatile boost::uint32_t * mem)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_DETAIL_ATOMIC_HPP
#if defined (BOOST_INTERPROCESS_WINDOWS) → #elif defined(__GNUC__) && (defined(__i386__) || defined(__x86_64__)) && !defined(_CRAYC) → #elif defined(__GNUC__) && (defined(__PPC__) || defined(__ppc__)) → #elif (defined(sun) || defined(__sun))
```

AST · строки 333–334

```
334 Возвращает atomic_add_32_nv(reinterpret_cast<volatile ::uint32_t*>(mem), 1) - 1
```

<a id="sym-1670157"></a>

## boost::interprocess::ipcdetail::atomic_dec32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/atomic.hpp, строка 339 · function

```
boost::uint32_t boost::interprocess::ipcdetail::atomic_dec32(volatile boost::uint32_t * mem)
```

AST · строки 339–340

```
340 Возвращает atomic_add_32_nv(reinterpret_cast<volatile ::uint32_t*>(mem), (boost::uint32_t)-1) + 1
```

<a id="sym-1670158"></a>

## boost::interprocess::ipcdetail::atomic_read32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/atomic.hpp, строка 343 · function

```
boost::uint32_t boost::interprocess::ipcdetail::atomic_read32(volatile boost::uint32_t * mem)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_DETAIL_ATOMIC_HPP
#if defined (BOOST_INTERPROCESS_WINDOWS) → #elif defined(__GNUC__) && (defined(__i386__) || defined(__x86_64__)) && !defined(_CRAYC) → #elif defined(__GNUC__) && (defined(__PPC__) || defined(__ppc__)) → #elif (defined(sun) || defined(__sun))
```

AST · строки 343–344

```
344 Возвращает *mem
```

<a id="sym-1670159"></a>

## boost::interprocess::ipcdetail::atomic_write32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/atomic.hpp, строка 349 · function

```
void boost::interprocess::ipcdetail::atomic_write32(volatile boost::uint32_t * mem,boost::uint32_t val)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_DETAIL_ATOMIC_HPP
#if defined (BOOST_INTERPROCESS_WINDOWS) → #elif defined(__GNUC__) && (defined(__i386__) || defined(__x86_64__)) && !defined(_CRAYC) → #elif defined(__GNUC__) && (defined(__PPC__) || defined(__ppc__)) → #elif (defined(sun) || defined(__sun))
```

AST · строки 349–350

```
350 Записывает в *mem значение val
```

<a id="sym-1670160"></a>

## boost::interprocess::ipcdetail::atomic_dec32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/atomic.hpp, строка 369 · function

```
boost::uint32_t boost::interprocess::ipcdetail::atomic_dec32(volatile boost::uint32_t * mem)
```

AST · строки 369–370

```
370 Объявляет — boost::uint32_t old_val = __ATOMIC_DECREMENT_LONG(mem);
370 Вызывает __MB()
370 Возвращает old_val
```

<a id="sym-1670161"></a>

## boost::interprocess::ipcdetail::atomic_inc32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/atomic.hpp, строка 376 · function

```
boost::uint32_t boost::interprocess::ipcdetail::atomic_inc32(volatile boost::uint32_t * mem)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_DETAIL_ATOMIC_HPP
#if defined (BOOST_INTERPROCESS_WINDOWS) → #elif defined(__GNUC__) && (defined(__i386__) || defined(__x86_64__)) && !defined(_CRAYC) → #elif defined(__GNUC__) && (defined(__PPC__) || defined(__ppc__)) → #elif (defined(sun) || defined(__sun)) → #elif defined(__osf__) && defined(__DECCXX)
```

AST · строки 376–377

```
377 Вызывает __MB()
377 Возвращает __ATOMIC_INCREMENT_LONG(mem)
```

<a id="sym-1670162"></a>

## boost::interprocess::ipcdetail::atomic_read32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/atomic.hpp, строка 392 · function

```
boost::uint32_t boost::interprocess::ipcdetail::atomic_read32(volatile boost::uint32_t * mem)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_DETAIL_ATOMIC_HPP
#if defined (BOOST_INTERPROCESS_WINDOWS) → #elif defined(__GNUC__) && (defined(__i386__) || defined(__x86_64__)) && !defined(_CRAYC) → #elif defined(__GNUC__) && (defined(__PPC__) || defined(__ppc__)) → #elif (defined(sun) || defined(__sun)) → #elif defined(__osf__) && defined(__DECCXX)
```

AST · строки 392–393

```
393 Объявляет — boost::uint32_t old_val = *mem;
393 Вызывает __MB()
393 Возвращает old_val
```

<a id="sym-1670163"></a>

## boost::interprocess::ipcdetail::atomic_write32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/atomic.hpp, строка 399 · function

```
void boost::interprocess::ipcdetail::atomic_write32(volatile boost::uint32_t * mem,boost::uint32_t val)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_DETAIL_ATOMIC_HPP
#if defined (BOOST_INTERPROCESS_WINDOWS) → #elif defined(__GNUC__) && (defined(__i386__) || defined(__x86_64__)) && !defined(_CRAYC) → #elif defined(__GNUC__) && (defined(__PPC__) || defined(__ppc__)) → #elif (defined(sun) || defined(__sun)) → #elif defined(__osf__) && defined(__DECCXX)
```

AST · строки 399–400

```
400 Вызывает __MB()
400 Записывает в *mem значение val
```

<a id="sym-1670164"></a>

## boost::interprocess::ipcdetail::atomic_cas32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/atomic.hpp, строка 409 · function

```
boost::uint32_t boost::interprocess::ipcdetail::atomic_cas32(volatile boost::uint32_t * mem,boost::uint32_t with,boost::uint32_t cmp)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_DETAIL_ATOMIC_HPP
#if defined (BOOST_INTERPROCESS_WINDOWS) → #elif defined(__GNUC__) && (defined(__i386__) || defined(__x86_64__)) && !defined(_CRAYC) → #elif defined(__GNUC__) && (defined(__PPC__) || defined(__ppc__)) → #elif (defined(sun) || defined(__sun)) → #elif defined(__osf__) && defined(__DECCXX)
```

AST с фрагментами · строки 409–445

```
435 Возвращает asm( "10: ldl_l %v0,(%a0) ;" // load prev value from mem and lock mem "    cmpeq %v0,%a2,%t0 ;" // compare with given value "    beq %t0,20f ;" // if not equal, we're done "    mb ;" // memory barrier "    mov %a1,%t0 ;" // load new value into scratch register "    stl_c %t0,(%a0) ;" // store new value to locked mem (overwriting scratch) "    beq %t0,10b ;" // store failed because lock has been stolen, retry "20: ", mem, with, cmp)
```

<a id="sym-1670165"></a>

## boost::interprocess::ipcdetail::lwarxu

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/atomic.hpp, строка 470 · function

```
boost::uint32_t boost::interprocess::ipcdetail::lwarxu(volatile boost::uint32_t * mem)
```

AST · строки 470–473

```
472 Возвращает static_cast<boost::uint32_t>(__lwarx(reinterpret_cast<volatile int*>(mem)))
```

<a id="sym-1670166"></a>

## boost::interprocess::ipcdetail::stwcxu

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/atomic.hpp, строка 479 · function

```
bool boost::interprocess::ipcdetail::stwcxu(volatile boost::uint32_t * mem,boost::uint32_t val)
```

AST · строки 479–482

```
481 Возвращает (__stwcx(reinterpret_cast<volatile int*>(mem), static_cast<int>(val)) != 0)
```

<a id="sym-1670167"></a>

## boost::interprocess::ipcdetail::atomic_add32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/atomic.hpp, строка 487 · function

```
boost::uint32_t boost::interprocess::ipcdetail::atomic_add32(volatile boost::uint32_t * mem,boost::uint32_t val)
```

AST · строки 487–496

```
490 Объявляет — boost::uint32_t oldValue;
491 Тело цикла — do
493   Записывает в oldValue значение lwarxu(mem)
491 Условие продолжения — (!stwcxu(mem, oldValue+val))
495 Возвращает oldValue
```

<a id="sym-1670168"></a>

## boost::interprocess::ipcdetail::atomic_inc32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/atomic.hpp, строка 501 · function

```
boost::uint32_t boost::interprocess::ipcdetail::atomic_inc32(volatile boost::uint32_t * mem)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_DETAIL_ATOMIC_HPP
#if defined (BOOST_INTERPROCESS_WINDOWS) → #elif defined(__GNUC__) && (defined(__i386__) || defined(__x86_64__)) && !defined(_CRAYC) → #elif defined(__GNUC__) && (defined(__PPC__) || defined(__ppc__)) → #elif (defined(sun) || defined(__sun)) → #elif defined(__osf__) && defined(__DECCXX) → #elif defined(__IBMCPP__) && (__IBMCPP__ >= 800) && defined(_AIX)
```

Возвращает результат atomic_add32 с аргументами mem, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 501–502

```
502 Возвращает atomic_add32(mem, 1)
```

<a id="sym-1670169"></a>

## boost::interprocess::ipcdetail::atomic_dec32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/atomic.hpp, строка 507 · function

```
boost::uint32_t boost::interprocess::ipcdetail::atomic_dec32(volatile boost::uint32_t * mem)
```

AST · строки 507–508

```
508 Возвращает atomic_add32(mem, (boost::uint32_t)-1)
```

<a id="sym-1670170"></a>

## boost::interprocess::ipcdetail::atomic_read32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/atomic.hpp, строка 511 · function

```
boost::uint32_t boost::interprocess::ipcdetail::atomic_read32(volatile boost::uint32_t * mem)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_DETAIL_ATOMIC_HPP
#if defined (BOOST_INTERPROCESS_WINDOWS) → #elif defined(__GNUC__) && (defined(__i386__) || defined(__x86_64__)) && !defined(_CRAYC) → #elif defined(__GNUC__) && (defined(__PPC__) || defined(__ppc__)) → #elif (defined(sun) || defined(__sun)) → #elif defined(__osf__) && defined(__DECCXX) → #elif defined(__IBMCPP__) && (__IBMCPP__ >= 800) && defined(_AIX)
```

AST · строки 511–512

```
512 Возвращает *mem
```

<a id="sym-1670171"></a>

## boost::interprocess::ipcdetail::atomic_cas32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/atomic.hpp, строка 520 · function

```
boost::uint32_t boost::interprocess::ipcdetail::atomic_cas32(volatile boost::uint32_t * mem,boost::uint32_t with,boost::uint32_t cmp)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_DETAIL_ATOMIC_HPP
#if defined (BOOST_INTERPROCESS_WINDOWS) → #elif defined(__GNUC__) && (defined(__i386__) || defined(__x86_64__)) && !defined(_CRAYC) → #elif defined(__GNUC__) && (defined(__PPC__) || defined(__ppc__)) → #elif (defined(sun) || defined(__sun)) → #elif defined(__osf__) && defined(__DECCXX) → #elif defined(__IBMCPP__) && (__IBMCPP__ >= 800) && defined(_AIX)
```

AST · строки 520–531

```
523 Объявляет — boost::uint32_t oldValue;
524 Объявляет — boost::uint32_t valueToStore;
525 Тело цикла — do
527   Записывает в oldValue значение lwarxu(mem)
525 Условие продолжения — (!stwcxu(mem, (oldValue == with) ? cmp : oldValue))
530 Возвращает oldValue
```

<a id="sym-1670172"></a>

## boost::interprocess::ipcdetail::atomic_write32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/atomic.hpp, строка 536 · function

```
void boost::interprocess::ipcdetail::atomic_write32(volatile boost::uint32_t * mem,boost::uint32_t val)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_DETAIL_ATOMIC_HPP
#if defined (BOOST_INTERPROCESS_WINDOWS) → #elif defined(__GNUC__) && (defined(__i386__) || defined(__x86_64__)) && !defined(_CRAYC) → #elif defined(__GNUC__) && (defined(__PPC__) || defined(__ppc__)) → #elif (defined(sun) || defined(__sun)) → #elif defined(__osf__) && defined(__DECCXX) → #elif defined(__IBMCPP__) && (__IBMCPP__ >= 800) && defined(_AIX)
```

AST · строки 536–537

```
537 Записывает в *mem значение val
```

<a id="sym-1670173"></a>

## boost::interprocess::ipcdetail::atomic_add32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/atomic.hpp, строка 553 · function

```
boost::uint32_t boost::interprocess::ipcdetail::atomic_add32(volatile boost::uint32_t * mem,boost::uint32_t val)
```

AST · строки 553–555

```
555 Возвращает __sync_fetch_and_add(const_cast<boost::uint32_t *>(mem), val)
```

<a id="sym-1670174"></a>

## boost::interprocess::ipcdetail::atomic_inc32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/atomic.hpp, строка 560 · function

```
boost::uint32_t boost::interprocess::ipcdetail::atomic_inc32(volatile boost::uint32_t * mem)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_DETAIL_ATOMIC_HPP
#if defined (BOOST_INTERPROCESS_WINDOWS) → #elif defined(__GNUC__) && (defined(__i386__) || defined(__x86_64__)) && !defined(_CRAYC) → #elif defined(__GNUC__) && (defined(__PPC__) || defined(__ppc__)) → #elif (defined(sun) || defined(__sun)) → #elif defined(__osf__) && defined(__DECCXX) → #elif defined(__IBMCPP__) && (__IBMCPP__ >= 800) && defined(_AIX) → #elif defined(__GNUC__) && ( __GNUC__ * 100 + __GNUC_MINOR__ >= 401 )
```

Возвращает результат atomic_add32 с аргументами mem, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 560–561

```
561 Возвращает atomic_add32(mem, 1)
```

<a id="sym-1670175"></a>

## boost::interprocess::ipcdetail::atomic_dec32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/atomic.hpp, строка 566 · function

```
boost::uint32_t boost::interprocess::ipcdetail::atomic_dec32(volatile boost::uint32_t * mem)
```

AST · строки 566–567

```
567 Возвращает atomic_add32(mem, (boost::uint32_t)-1)
```

<a id="sym-1670176"></a>

## boost::interprocess::ipcdetail::atomic_read32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/atomic.hpp, строка 570 · function

```
boost::uint32_t boost::interprocess::ipcdetail::atomic_read32(volatile boost::uint32_t * mem)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_DETAIL_ATOMIC_HPP
#if defined (BOOST_INTERPROCESS_WINDOWS) → #elif defined(__GNUC__) && (defined(__i386__) || defined(__x86_64__)) && !defined(_CRAYC) → #elif defined(__GNUC__) && (defined(__PPC__) || defined(__ppc__)) → #elif (defined(sun) || defined(__sun)) → #elif defined(__osf__) && defined(__DECCXX) → #elif defined(__IBMCPP__) && (__IBMCPP__ >= 800) && defined(_AIX) → #elif defined(__GNUC__) && ( __GNUC__ * 100 + __GNUC_MINOR__ >= 401 )
```

AST · строки 570–571

```
571 Объявляет — boost::uint32_t old_val = *mem;
571 Вызывает __sync_synchronize()
571 Возвращает old_val
```

<a id="sym-1670177"></a>

## boost::interprocess::ipcdetail::atomic_cas32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/atomic.hpp, строка 579 · function

```
boost::uint32_t boost::interprocess::ipcdetail::atomic_cas32(volatile boost::uint32_t * mem,boost::uint32_t with,boost::uint32_t cmp)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_DETAIL_ATOMIC_HPP
#if defined (BOOST_INTERPROCESS_WINDOWS) → #elif defined(__GNUC__) && (defined(__i386__) || defined(__x86_64__)) && !defined(_CRAYC) → #elif defined(__GNUC__) && (defined(__PPC__) || defined(__ppc__)) → #elif (defined(sun) || defined(__sun)) → #elif defined(__osf__) && defined(__DECCXX) → #elif defined(__IBMCPP__) && (__IBMCPP__ >= 800) && defined(_AIX) → #elif defined(__GNUC__) && ( __GNUC__ * 100 + __GNUC_MINOR__ >= 401 )
```

AST · строки 579–581

```
581 Возвращает __sync_val_compare_and_swap(const_cast<boost::uint32_t *>(mem), cmp, with)
```

<a id="sym-1670178"></a>

## boost::interprocess::ipcdetail::atomic_write32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/atomic.hpp, строка 586 · function

```
void boost::interprocess::ipcdetail::atomic_write32(volatile boost::uint32_t * mem,boost::uint32_t val)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_DETAIL_ATOMIC_HPP
#if defined (BOOST_INTERPROCESS_WINDOWS) → #elif defined(__GNUC__) && (defined(__i386__) || defined(__x86_64__)) && !defined(_CRAYC) → #elif defined(__GNUC__) && (defined(__PPC__) || defined(__ppc__)) → #elif (defined(sun) || defined(__sun)) → #elif defined(__osf__) && defined(__DECCXX) → #elif defined(__IBMCPP__) && (__IBMCPP__ >= 800) && defined(_AIX) → #elif defined(__GNUC__) && ( __GNUC__ * 100 + __GNUC_MINOR__ >= 401 )
```

AST · строки 586–587

```
587 Вызывает __sync_synchronize()
587 Записывает в *mem значение val
```

<a id="sym-1670179"></a>

## boost::interprocess::ipcdetail::atomic_add32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/atomic.hpp, строка 606 · function

```
boost::uint32_t boost::interprocess::ipcdetail::atomic_add32(volatile boost::uint32_t * mem,boost::uint32_t val)
```

AST · строки 606–608

```
608 Возвращает ::vxAtomic32Add( vx_atomic_cast(mem), val)
```

<a id="sym-1670180"></a>

## boost::interprocess::ipcdetail::atomic_inc32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/atomic.hpp, строка 613 · function

```
boost::uint32_t boost::interprocess::ipcdetail::atomic_inc32(volatile boost::uint32_t * mem)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_DETAIL_ATOMIC_HPP
#if defined (BOOST_INTERPROCESS_WINDOWS) → #elif defined(__GNUC__) && (defined(__i386__) || defined(__x86_64__)) && !defined(_CRAYC) → #elif defined(__GNUC__) && (defined(__PPC__) || defined(__ppc__)) → #elif (defined(sun) || defined(__sun)) → #elif defined(__osf__) && defined(__DECCXX) → #elif defined(__IBMCPP__) && (__IBMCPP__ >= 800) && defined(_AIX) → #elif defined(__GNUC__) && ( __GNUC__ * 100 + __GNUC_MINOR__ >= 401 ) → #elif defined(__VXWORKS__)
```

AST · строки 613–614

```
614 Возвращает ::vxAtomic32Inc( vx_atomic_cast(mem) )
```

<a id="sym-1670181"></a>

## boost::interprocess::ipcdetail::atomic_dec32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/atomic.hpp, строка 619 · function

```
boost::uint32_t boost::interprocess::ipcdetail::atomic_dec32(volatile boost::uint32_t * mem)
```

AST · строки 619–620

```
620 Возвращает ::vxAtomic32Dec( vx_atomic_cast(mem) )
```

<a id="sym-1670182"></a>

## boost::interprocess::ipcdetail::atomic_read32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/atomic.hpp, строка 623 · function

```
boost::uint32_t boost::interprocess::ipcdetail::atomic_read32(volatile boost::uint32_t * mem)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_DETAIL_ATOMIC_HPP
#if defined (BOOST_INTERPROCESS_WINDOWS) → #elif defined(__GNUC__) && (defined(__i386__) || defined(__x86_64__)) && !defined(_CRAYC) → #elif defined(__GNUC__) && (defined(__PPC__) || defined(__ppc__)) → #elif (defined(sun) || defined(__sun)) → #elif defined(__osf__) && defined(__DECCXX) → #elif defined(__IBMCPP__) && (__IBMCPP__ >= 800) && defined(_AIX) → #elif defined(__GNUC__) && ( __GNUC__ * 100 + __GNUC_MINOR__ >= 401 ) → #elif defined(__VXWORKS__)
```

AST · строки 623–624

```
624 Возвращает ::vxAtomic32Get( vx_atomic_cast(mem) )
```

<a id="sym-1670183"></a>

## boost::interprocess::ipcdetail::atomic_cas32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/atomic.hpp, строка 632 · function

```
boost::uint32_t boost::interprocess::ipcdetail::atomic_cas32(volatile boost::uint32_t * mem,boost::uint32_t with,boost::uint32_t cmp)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_DETAIL_ATOMIC_HPP
#if defined (BOOST_INTERPROCESS_WINDOWS) → #elif defined(__GNUC__) && (defined(__i386__) || defined(__x86_64__)) && !defined(_CRAYC) → #elif defined(__GNUC__) && (defined(__PPC__) || defined(__ppc__)) → #elif (defined(sun) || defined(__sun)) → #elif defined(__osf__) && defined(__DECCXX) → #elif defined(__IBMCPP__) && (__IBMCPP__ >= 800) && defined(_AIX) → #elif defined(__GNUC__) && ( __GNUC__ * 100 + __GNUC_MINOR__ >= 401 ) → #elif defined(__VXWORKS__)
```

AST · строки 632–634

```
634 Возвращает ::vxAtomic32Cas( vx_atomic_cast(mem), cmp, with)
```

<a id="sym-1670184"></a>

## boost::interprocess::ipcdetail::atomic_write32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/atomic.hpp, строка 639 · function

```
void boost::interprocess::ipcdetail::atomic_write32(volatile boost::uint32_t * mem,boost::uint32_t val)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_DETAIL_ATOMIC_HPP
#if defined (BOOST_INTERPROCESS_WINDOWS) → #elif defined(__GNUC__) && (defined(__i386__) || defined(__x86_64__)) && !defined(_CRAYC) → #elif defined(__GNUC__) && (defined(__PPC__) || defined(__ppc__)) → #elif (defined(sun) || defined(__sun)) → #elif defined(__osf__) && defined(__DECCXX) → #elif defined(__IBMCPP__) && (__IBMCPP__ >= 800) && defined(_AIX) → #elif defined(__GNUC__) && ( __GNUC__ * 100 + __GNUC_MINOR__ >= 401 ) → #elif defined(__VXWORKS__)
```

AST · строки 639–640

```
640 Вызывает ::vxAtomic32Set( vx_atomic_cast(mem), val)
```

<a id="sym-1670185"></a>

## boost::interprocess::ipcdetail::atomic_add_unless32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/atomic.hpp, строка 657 · function

```
bool boost::interprocess::ipcdetail::atomic_add_unless32(volatile boost::uint32_t * mem,boost::uint32_t value,boost::uint32_t unless_this)
```

AST · строки 657–665

```
660 Объявляет — boost::uint32_t old, c(atomic_read32(mem));
661 Цикл с условием — while(c != unless_this && (old = atomic_cas32(mem, c + value, c)) != c)
662   Записывает в c значение old
664 Возвращает c != unless_this
```

<a id="sym-1670186"></a>

## boost::interprocess::char_wchar_holder::char_wchar_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/char_wchar_holder.hpp, строка 34 · function

```
boost::interprocess::char_wchar_holder::char_wchar_holder()
```

AST · строки 34–38

```
35 Инициализирует — : m_str(), m_is_wide()
37 Записывает в m_str.n значение 0
```

<a id="sym-1670187"></a>

## boost::interprocess::char_wchar_holder::char_wchar_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/char_wchar_holder.hpp, строка 40 · function

```
boost::interprocess::char_wchar_holder::char_wchar_holder(const char * nstr)
```

AST · строки 40–45

```
41 Инициализирует — : m_str(), m_is_wide()
43 Записывает в m_str.n значение new char [std::strlen(nstr)+1]
44 Вызывает std::strcpy(m_str.n, nstr)
```

<a id="sym-1670188"></a>

## boost::interprocess::char_wchar_holder::char_wchar_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/char_wchar_holder.hpp, строка 47 · function

```
boost::interprocess::char_wchar_holder::char_wchar_holder(const wchar_t * wstr)
```

AST · строки 47–52

```
48 Инициализирует — : m_str(), m_is_wide(true)
50 Записывает в m_str.w значение new wchar_t [std::wcslen(wstr)+1]
51 Вызывает std::wcscpy(m_str.w, wstr)
```

<a id="sym-1670189"></a>

## boost::interprocess::char_wchar_holder::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/char_wchar_holder.hpp, строка 54 · function

```
char_wchar_holder & boost::interprocess::char_wchar_holder::operator =(const char * nstr)
```

Границы Ctags · строки 54–62

```
56 Объявляет — char *tmp = new char [std::strlen(nstr)+1];
57 Вызывает this->delete_mem()
58 Записывает в m_str.n значение tmp
59 Вызывает std::strcpy(m_str.n, nstr)
60 Записывает в m_is_wide значение false
61 Возвращает *this
```

<a id="sym-1670190"></a>

## boost::interprocess::char_wchar_holder::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/char_wchar_holder.hpp, строка 64 · function

```
char_wchar_holder & boost::interprocess::char_wchar_holder::operator =(const wchar_t * wstr)
```

Границы Ctags · строки 64–72

```
66 Объявляет — wchar_t *tmp = new wchar_t [std::wcslen(wstr)+1];
67 Вызывает this->delete_mem()
68 Записывает в m_str.w значение tmp
69 Вызывает std::wcscpy(m_str.w, wstr)
70 Записывает в m_is_wide значение true
71 Возвращает *this
```

<a id="sym-1670191"></a>

## boost::interprocess::char_wchar_holder::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/char_wchar_holder.hpp, строка 74 · function

```
char_wchar_holder & boost::interprocess::char_wchar_holder::operator =(const char_wchar_holder & other)
```

Границы Ctags · строки 74–81

```
76 Если (other.m_is_wide)
77   Записывает в *this значение other.getw()
78 Иначе
79   Записывает в *this значение other.getn()
80 Возвращает *this
```

<a id="sym-1670192"></a>

## boost::interprocess::char_wchar_holder::~char_wchar_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/char_wchar_holder.hpp, строка 83 · function

```
boost::interprocess::char_wchar_holder::~char_wchar_holder()
```

Передаёт управление this->delete_mem без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 83–86

```
85 Вызывает this->delete_mem()
```

<a id="sym-1670193"></a>

## boost::interprocess::char_wchar_holder::getw

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/char_wchar_holder.hpp, строка 88 · function

```
wchar_t * boost::interprocess::char_wchar_holder::getw() const
```

Выбирает возвращаемое выражение по условию m_is_wide. При истинном условии вычисляется m_str.w, при ложном — 0.

AST · строки 88–89

```
89 Возвращает m_is_wide ? m_str.w : 0
```

<a id="sym-1670194"></a>

## boost::interprocess::char_wchar_holder::getn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/char_wchar_holder.hpp, строка 91 · function

```
char * boost::interprocess::char_wchar_holder::getn() const
```

AST · строки 91–92

```
92 Возвращает !m_is_wide ? m_str.n : 0
```

<a id="sym-1670195"></a>

## boost::interprocess::char_wchar_holder::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/char_wchar_holder.hpp, строка 94 · function

```
void boost::interprocess::char_wchar_holder::swap(char_wchar_holder & other)
```

AST · строки 94–104

```
96 Объявляет — char_wchar tmp;
97 Вызывает std::memcpy(&tmp, &m_str, sizeof(char_wchar))
98 Вызывает std::memcpy(&m_str, &other.m_str, sizeof(char_wchar))
99 Вызывает std::memcpy(&other.m_str, &tmp, sizeof(char_wchar))
101 Объявляет — bool b_tmp(m_is_wide);
102 Записывает в m_is_wide значение other.m_is_wide
103 Записывает в other.m_is_wide значение b_tmp
```

<a id="sym-1670196"></a>

## boost::interprocess::char_wchar_holder::delete_mem

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/char_wchar_holder.hpp, строка 108 · function

```
void boost::interprocess::char_wchar_holder::delete_mem()
```

AST · строки 108–114

```
110 Если (m_is_wide)
111   Операция — delete [] m_str.w
112 Иначе
113   Операция — delete [] m_str.n
```

<a id="sym-1670197"></a>

## boost::interprocess::ipcdetail::lock_locking_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/file_locking_helpers.hpp, строка 68 · function

```
bool boost::interprocess::ipcdetail::lock_locking_file(int fd)
```

AST · строки 68–75

```
70 Объявляет — int ret = 0;
71 Цикл с условием — while(ret != 0 && errno == EDEADLK)
72   Записывает в ret значение _locking(fd, _LK_LOCK, 1/*lock_file_contents_length()*/)
74 Возвращает 0 == ret
```

<a id="sym-1670198"></a>

## boost::interprocess::ipcdetail::try_lock_locking_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/file_locking_helpers.hpp, строка 77 · function

```
bool boost::interprocess::ipcdetail::try_lock_locking_file(int fd)
```

AST · строки 77–80

```
79 Возвращает 0 == _locking(fd, _LK_NBLCK , 1)
```

<a id="sym-1670199"></a>

## boost::interprocess::ipcdetail::open_or_create_and_lock_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/file_locking_helpers.hpp, строка 82 · function

```
int boost::interprocess::ipcdetail::open_or_create_and_lock_file(const char * name)
```

AST · строки 82–105

```
84 Объявляет — permissions p;
85 Вызывает p.set_unrestricted()
86 Цикл с условием — while(1)
87   Объявляет — file_handle_t handle = create_or_open_file(name, read_write, p);
88   Объявляет — int fd = _open_osfhandle((intptr_t)handle, _O_TEXT);
89   Если (fd < 0)
90     Вызывает close_file(handle)
91     Возвращает fd
93   Если (!try_lock_locking_file(fd))
94     Вызывает _close(fd)
95     Возвращает -1
97   Объявляет — struct _stat s;
98   Если (0 == _stat(name, &s))
99     Возвращает fd
101   Иначе
102     Вызывает _close(fd)
```

<a id="sym-1670200"></a>

## boost::interprocess::ipcdetail::try_open_and_lock_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/file_locking_helpers.hpp, строка 107 · function

```
int boost::interprocess::ipcdetail::try_open_and_lock_file(const char * name)
```

AST · строки 107–120

```
109 Объявляет — file_handle_t handle = open_existing_file(name, read_write);
110 Объявляет — int fd = _open_osfhandle((intptr_t)handle, _O_TEXT);
111 Если (fd < 0)
112   Вызывает close_file(handle)
113   Возвращает fd
115 Если (!try_lock_locking_file(fd))
116   Вызывает _close(fd)
117   Возвращает -1
119 Возвращает fd
```

<a id="sym-1670201"></a>

## boost::interprocess::ipcdetail::close_lock_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/file_locking_helpers.hpp, строка 122 · function

```
void boost::interprocess::ipcdetail::close_lock_file(int fd)
```

Передаёт управление _close с аргументами fd. Сам вызов записан как отдельная инструкция.

AST · строки 122–123

```
123 Вызывает _close(fd)
```

<a id="sym-1670202"></a>

## boost::interprocess::ipcdetail::is_valid_fd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/file_locking_helpers.hpp, строка 125 · function

```
bool boost::interprocess::ipcdetail::is_valid_fd(int fd)
```

AST · строки 125–129

```
127 Объявляет — struct _stat s;
128 Возвращает EBADF != _fstat(fd, &s)
```

<a id="sym-1670203"></a>

## boost::interprocess::ipcdetail::is_normal_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/file_locking_helpers.hpp, строка 131 · function

```
bool boost::interprocess::ipcdetail::is_normal_file(int fd)
```

AST · строки 131–139

```
133 Если (_isatty(fd))
134   Возвращает false
135 Объявляет — struct _stat s;
136 Если (0 != _fstat(fd, &s))
137   Возвращает false
138 Возвращает 0 != (s.st_mode & _S_IFREG)
```

<a id="sym-1670204"></a>

## boost::interprocess::ipcdetail::get_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/file_locking_helpers.hpp, строка 141 · function

```
std::size_t boost::interprocess::ipcdetail::get_size(int fd)
```

AST · строки 141–147

```
143 Объявляет — struct _stat s;
144 Если (0 != _fstat(fd, &s))
145   Возвращает 0u
146 Возвращает (std::size_t)s.st_size
```

<a id="sym-1670205"></a>

## boost::interprocess::ipcdetail::fill_file_serial_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/file_locking_helpers.hpp, строка 149 · function

```
bool boost::interprocess::ipcdetail::fill_file_serial_id(int fd,locking_file_serial_id & id)
```

AST · строки 149–160

```
151 Объявляет — winapi::interprocess_by_handle_file_information info;
152 Если (!winapi::get_file_information_by_handle((void*)_get_osfhandle(fd), &info))
153   Возвращает false
154 Записывает в id.fd значение fd
155 Записывает в id.dwVolumeSerialNumber значение info.dwVolumeSerialNumber
156 Записывает в id.nFileIndexHigh значение info.nFileIndexHigh
157 Записывает в id.nFileIndexLow значение info.nFileIndexLow
158 Записывает в id.modules_attached_to_gmem_count значение 1
159 Возвращает true
```

<a id="sym-1670206"></a>

## boost::interprocess::ipcdetail::compare_file_serial

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/file_locking_helpers.hpp, строка 162 · function

```
bool boost::interprocess::ipcdetail::compare_file_serial(int fd,const locking_file_serial_id & id)
```

AST · строки 162–171

```
164 Объявляет — winapi::interprocess_by_handle_file_information info;
165 Если (!winapi::get_file_information_by_handle((void*)_get_osfhandle(fd), &info))
166   Возвращает false
168 Возвращает id.dwVolumeSerialNumber == info.dwVolumeSerialNumber && id.nFileIndexHigh == info.nFileIndexHigh && id.nFileIndexLow == info.nFileIndexLow
```

<a id="sym-1670207"></a>

## boost::interprocess::ipcdetail::file_wrapper::file_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/file_wrapper.hpp, строка 43 · prototype

```
boost::interprocess::ipcdetail::file_wrapper::file_wrapper()
```

[Разбор связанной реализации](symbols-1671.md#sym-1670226)

Комментарий исходника

```
!Default constructor.
!Represents an empty file_wrapper.
```

<a id="sym-1670208"></a>

## boost::interprocess::ipcdetail::file_wrapper::file_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/file_wrapper.hpp, строка 47 · function

```
boost::interprocess::ipcdetail::file_wrapper::file_wrapper(create_only_t,const char * name,mode_t mode,const permissions & perm=permissions ())
```

Передаёт управление this->priv_open_or_create с аргументами ipcdetail::DoCreate, name, mode, perm. Сам вызов записан как отдельная инструкция.

AST · строки 47–48

```
48 Вызывает this->priv_open_or_create(ipcdetail::DoCreate, name, mode, perm)
```

<a id="sym-1670209"></a>

## boost::interprocess::ipcdetail::file_wrapper::file_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/file_wrapper.hpp, строка 53 · function

```
boost::interprocess::ipcdetail::file_wrapper::file_wrapper(open_or_create_t,const char * name,mode_t mode,const permissions & perm=permissions ())
```

Передаёт управление this->priv_open_or_create с аргументами ipcdetail::DoOpenOrCreate, name, mode, perm. Сам вызов записан как отдельная инструкция.

AST · строки 53–54

```
54 Вызывает this->priv_open_or_create(ipcdetail::DoOpenOrCreate, name, mode, perm)
```

<a id="sym-1670210"></a>

## boost::interprocess::ipcdetail::file_wrapper::file_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/file_wrapper.hpp, строка 58 · function

```
boost::interprocess::ipcdetail::file_wrapper::file_wrapper(open_only_t,const char * name,mode_t mode)
```

AST · строки 58–59

```
59 Вызывает this->priv_open_or_create(ipcdetail::DoOpen, name, mode, permissions())
```

<a id="sym-1670211"></a>

## boost::interprocess::ipcdetail::file_wrapper::file_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/file_wrapper.hpp, строка 68 · function

```
boost::interprocess::ipcdetail::file_wrapper::file_wrapper(create_only_t,const wchar_t * name,mode_t mode,const permissions & perm=permissions ())
```

Передаёт управление this->priv_open_or_create с аргументами ipcdetail::DoCreate, name, mode, perm. Сам вызов записан как отдельная инструкция.

AST · строки 68–69

```
69 Вызывает this->priv_open_or_create(ipcdetail::DoCreate, name, mode, perm)
```

<a id="sym-1670212"></a>

## boost::interprocess::ipcdetail::file_wrapper::file_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/file_wrapper.hpp, строка 77 · function

```
boost::interprocess::ipcdetail::file_wrapper::file_wrapper(open_or_create_t,const wchar_t * name,mode_t mode,const permissions & perm=permissions ())
```

Передаёт управление this->priv_open_or_create с аргументами ipcdetail::DoOpenOrCreate, name, mode, perm. Сам вызов записан как отдельная инструкция.

AST · строки 77–78

```
78 Вызывает this->priv_open_or_create(ipcdetail::DoOpenOrCreate, name, mode, perm)
```

<a id="sym-1670213"></a>

## boost::interprocess::ipcdetail::file_wrapper::file_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/file_wrapper.hpp, строка 85 · function

```
boost::interprocess::ipcdetail::file_wrapper::file_wrapper(open_only_t,const wchar_t * name,mode_t mode)
```

AST · строки 85–86

```
86 Вызывает this->priv_open_or_create(ipcdetail::DoOpen, name, mode, permissions())
```

<a id="sym-1670214"></a>

## boost::interprocess::ipcdetail::file_wrapper::file_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/file_wrapper.hpp, строка 92 · function

```
boost::interprocess::ipcdetail::file_wrapper::file_wrapper(BOOST_RV_REF (file_wrapper)moved)
```

Передаёт управление this->swap с аргументами moved. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 92–94

```
94 Вызывает this->swap(moved)
```

<a id="sym-1670215"></a>

## boost::interprocess::ipcdetail::file_wrapper::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/file_wrapper.hpp, строка 99 · function

```
file_wrapper & boost::interprocess::ipcdetail::file_wrapper::operator =(BOOST_RV_REF (file_wrapper)moved)
```

Границы Ctags · строки 99–104

```
101 Объявляет — file_wrapper tmp(boost::move(moved));
102 Вызывает this->swap(tmp)
103 Возвращает *this
```

<a id="sym-1670216"></a>

## boost::interprocess::ipcdetail::file_wrapper::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/file_wrapper.hpp, строка 108 · prototype

```
void boost::interprocess::ipcdetail::file_wrapper::swap(file_wrapper & other)
```

[Разбор связанной реализации](symbols-1671.md#sym-1670229)

Комментарий исходника

```
!Swaps to file_wrappers.
!Does not throw
```

<a id="sym-1670217"></a>

## boost::interprocess::ipcdetail::file_wrapper::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/file_wrapper.hpp, строка 112 · prototype

```
bool boost::interprocess::ipcdetail::file_wrapper::remove(const char * name)
```

[Разбор связанной реализации](symbols-1671.md#sym-1670233)

Комментарий исходника

```
!Erases a file from the system.
!Returns false on error. Never throws
```

<a id="sym-1670218"></a>

## boost::interprocess::ipcdetail::file_wrapper::truncate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/file_wrapper.hpp, строка 115 · prototype

```
void boost::interprocess::ipcdetail::file_wrapper::truncate(offset_t length)
```

[Разбор связанной реализации](symbols-1671.md#sym-1670234)

Комментарий исходника

```
!Sets the size of the file
```

<a id="sym-1670219"></a>

## boost::interprocess::ipcdetail::file_wrapper::~file_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/file_wrapper.hpp, строка 119 · prototype

```
boost::interprocess::ipcdetail::file_wrapper::~file_wrapper()
```

[Разбор связанной реализации](symbols-1671.md#sym-1670227)

Комментарий исходника

```
!Closes the
!file
```

<a id="sym-1670220"></a>

## boost::interprocess::ipcdetail::file_wrapper::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/file_wrapper.hpp, строка 123 · prototype

```
const char * boost::interprocess::ipcdetail::file_wrapper::get_name() const
```

Комментарий исходника

```
!Returns the name of the file
!used in the constructor
```

<a id="sym-1670221"></a>

## boost::interprocess::ipcdetail::file_wrapper::get_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/file_wrapper.hpp, строка 127 · prototype

```
bool boost::interprocess::ipcdetail::file_wrapper::get_size(offset_t & size) const
```

[Разбор связанной реализации](symbols-1671.md#sym-1670228)

Комментарий исходника

```
!Returns the name of the file
!used in the constructor
```

<a id="sym-1670222"></a>

## boost::interprocess::ipcdetail::file_wrapper::get_mode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/file_wrapper.hpp, строка 131 · prototype

```
mode_t boost::interprocess::ipcdetail::file_wrapper::get_mode() const
```

[Разбор связанной реализации](symbols-1671.md#sym-1670231)

Комментарий исходника

```
!Returns access mode
!used in the constructor
```

<a id="sym-1670223"></a>

## boost::interprocess::ipcdetail::file_wrapper::get_mapping_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/file_wrapper.hpp, строка 135 · prototype

```
mapping_handle_t boost::interprocess::ipcdetail::file_wrapper::get_mapping_handle() const
```

[Разбор связанной реализации](symbols-1671.md#sym-1670230)

Комментарий исходника

```
!Get mapping handle
!to use with mapped_region
```

<a id="sym-1670224"></a>

## boost::interprocess::ipcdetail::file_wrapper::priv_close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/file_wrapper.hpp, строка 139 · prototype

```
void boost::interprocess::ipcdetail::file_wrapper::priv_close()
```

[Разбор связанной реализации](symbols-1671.md#sym-1670235)

Комментарий исходника

```
!Closes a previously opened file mapping. Never throws.
```

<a id="sym-1670225"></a>

## boost::interprocess::ipcdetail::file_wrapper::priv_open_or_create

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/file_wrapper.hpp, строка 142 · prototype

```
bool boost::interprocess::ipcdetail::file_wrapper::priv_open_or_create(ipcdetail::create_enum_t type,const CharT * filename,mode_t mode,const permissions & perm)
```

[Разбор связанной реализации](symbols-1671.md#sym-1670232)

Комментарий исходника

```
!Closes a previously opened file mapping. Never throws.
```

<a id="sym-1670226"></a>

## boost::interprocess::ipcdetail::file_wrapper::file_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/file_wrapper.hpp, строка 148 · function

```
boost::interprocess::ipcdetail::file_wrapper::file_wrapper()
```

AST · строки 148–151

```
149 Инициализирует — : m_handle(file_handle_t(ipcdetail::invalid_file())) , m_mode(read_only)
151 Пустое тело функции.
```

<a id="sym-1670227"></a>

## boost::interprocess::ipcdetail::file_wrapper::~file_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/file_wrapper.hpp, строка 153 · function

```
boost::interprocess::ipcdetail::file_wrapper::~file_wrapper()
```

Передаёт управление this->priv_close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 153–154

```
154 Вызывает this->priv_close()
```

<a id="sym-1670228"></a>

## boost::interprocess::ipcdetail::file_wrapper::get_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/file_wrapper.hpp, строка 156 · function

```
bool boost::interprocess::ipcdetail::file_wrapper::get_size(offset_t & size) const
```

AST · строки 156–157

```
157 Возвращает get_file_size((file_handle_t)m_handle, size)
```

<a id="sym-1670229"></a>

## boost::interprocess::ipcdetail::file_wrapper::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/file_wrapper.hpp, строка 159 · function

```
void boost::interprocess::ipcdetail::file_wrapper::swap(file_wrapper & other)
```

AST · строки 159–163

```
161 Вызывает (simple_swap)(m_handle, other.m_handle)
162 Вызывает (simple_swap)(m_mode, other.m_mode)
```

<a id="sym-1670230"></a>

## boost::interprocess::ipcdetail::file_wrapper::get_mapping_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/file_wrapper.hpp, строка 165 · function

```
mapping_handle_t boost::interprocess::ipcdetail::file_wrapper::get_mapping_handle() const
```

Возвращает результат mapping_handle_from_file_handle с аргументами m_handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–166

```
166 Возвращает mapping_handle_from_file_handle(m_handle)
```

<a id="sym-1670231"></a>

## boost::interprocess::ipcdetail::file_wrapper::get_mode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/file_wrapper.hpp, строка 168 · function

```
mode_t boost::interprocess::ipcdetail::file_wrapper::get_mode() const
```

AST · строки 168–169

```
169 Возвращает m_mode
```

<a id="sym-1670232"></a>

## boost::interprocess::ipcdetail::file_wrapper::priv_open_or_create

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/file_wrapper.hpp, строка 172 · function

```
bool boost::interprocess::ipcdetail::file_wrapper::priv_open_or_create(ipcdetail::create_enum_t type,const CharT * filename,mode_t mode,const permissions & perm)
```

AST · строки 172–206

```
175 Если (mode != read_only && mode != read_write)
176   Объявляет — error_info err(mode_error);
177   Выбрасывает исключение — throw interprocess_exception(err);
181 Выбор ветви — switch(type)
182   Ветка ipcdetail::DoOpen
183     Записывает в m_handle значение open_existing_file(filename, mode)
184     Выходит из ближайшего цикла или switch — break;
185   Ветка ipcdetail::DoCreate
186     Записывает в m_handle значение create_new_file(filename, mode, perm)
187     Выходит из ближайшего цикла или switch — break;
188   Ветка ipcdetail::DoOpenOrCreate
189     Записывает в m_handle значение create_or_open_file(filename, mode, perm)
190     Выходит из ближайшего цикла или switch — break;
191   Ветка default
193     Объявляет — error_info err = other_error;
194     Выбрасывает исключение — throw interprocess_exception(err);
199 Если (m_handle == invalid_file())
200   Объявляет — error_info err = system_error_code();
201   Выбрасывает исключение — throw interprocess_exception(err);
204 Записывает в m_mode значение mode
205 Возвращает true
```

<a id="sym-1670233"></a>

## boost::interprocess::ipcdetail::file_wrapper::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/file_wrapper.hpp, строка 208 · function

```
bool boost::interprocess::ipcdetail::file_wrapper::remove(const char * filename)
```

Возвращает результат delete_file с аргументами filename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–209

```
209 Возвращает delete_file(filename)
```

<a id="sym-1670234"></a>

## boost::interprocess::ipcdetail::file_wrapper::truncate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/file_wrapper.hpp, строка 211 · function

```
void boost::interprocess::ipcdetail::file_wrapper::truncate(offset_t length)
```

AST · строки 211–217

```
213 Если (!truncate_file(m_handle, (std::size_t)length))
214   Объявляет — error_info err(system_error_code());
215   Выбрасывает исключение — throw interprocess_exception(err);
```

<a id="sym-1670235"></a>

## boost::interprocess::ipcdetail::file_wrapper::priv_close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/file_wrapper.hpp, строка 219 · function

```
void boost::interprocess::ipcdetail::file_wrapper::priv_close()
```

AST · строки 219–225

```
221 Если (m_handle != invalid_file())
222   Вызывает close_file(m_handle)
223   Записывает в m_handle значение invalid_file()
```

<a id="sym-1670236"></a>

## boost::interprocess::ipcdetail::intermodule_singleton_helpers::get_pid_creation_time_str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/intermodule_singleton_common.hpp, строка 46 · function

```
void boost::interprocess::ipcdetail::intermodule_singleton_helpers::get_pid_creation_time_str(std::string & s)
```

AST · строки 46–55

```
48 Объявляет — std::stringstream stream;
49 Операция — stream << get_current_process_id() << '_'
50 Объявляет — const unsigned long long total_microsecs = get_current_process_creation_time();
51 Объявляет — const unsigned long secs = static_cast<unsigned long>(total_microsecs/1000000ul);
52 Объявляет — const unsigned long usecs = static_cast<unsigned long>(total_microsecs%1000000ul);
53 Операция — stream << secs << '.' << usecs
54 Записывает в s значение stream.str()
```

<a id="sym-1670237"></a>

## boost::interprocess::ipcdetail::intermodule_singleton_helpers::get_map_base_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/intermodule_singleton_common.hpp, строка 57 · function

```
const char * boost::interprocess::ipcdetail::intermodule_singleton_helpers::get_map_base_name()
```

AST · строки 57–58

```
58 Возвращает "bip.gmem.map."
```

<a id="sym-1670238"></a>

## boost::interprocess::ipcdetail::intermodule_singleton_helpers::get_map_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/intermodule_singleton_common.hpp, строка 60 · function

```
void boost::interprocess::ipcdetail::intermodule_singleton_helpers::get_map_name(std::string & map_name)
```

AST · строки 60–64

```
62 Вызывает get_pid_creation_time_str(map_name)
63 Вызывает map_name.insert(0, get_map_base_name())
```

<a id="sym-1670239"></a>

## boost::interprocess::ipcdetail::intermodule_singleton_helpers::get_map_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/intermodule_singleton_common.hpp, строка 66 · function

```
std::size_t boost::interprocess::ipcdetail::intermodule_singleton_helpers::get_map_size()
```

AST · строки 66–67

```
67 Возвращает 65536
```

<a id="sym-1670240"></a>

## boost::interprocess::ipcdetail::intermodule_singleton_common::initialize_singleton_logic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/intermodule_singleton_common.hpp, строка 101 · function

```
void boost::interprocess::ipcdetail::intermodule_singleton_common::initialize_singleton_logic(void * & ptr,volatile boost::uint32_t & this_module_singleton_initialized,singleton_constructor_t constructor,bool phoenix)
```

AST с фрагментами · строки 101–183

```
105 Если (atomic_read32(&this_module_singleton_initialized) != Initialized)
108   Объявляет — ::boost::uint32_t previous_module_singleton_initialized = atomic_cas32 (&this_module_singleton_initialized, Initializing, Uninitialized);
112   Если (previous_module_singleton_initialized == Destroyed)
115     Если (phoenix)
116       Вызывает atomic_cas32(&this_module_singleton_initialized, Uninitialized, Destroyed)
117       Записывает в previous_module_singleton_initialized значение atomic_cas32 (&this_module_singleton_initialized, Initializing, Uninitialized)
121     Иначе
122       Выбрасывает исключение — throw interprocess_exception("Boost.Interprocess: Dead reference on non-Phoenix singleton of type");
125   Если (previous_module_singleton_initialized == Uninitialized)
126     Операция — BOOST_INTERPROCESS_TRY{ //Now initialize the global map, this function must solve concurrency //issues between threads of several modules initialize_global_map_handle()
133     Объявляет — ThreadSafeGlobalMap *const pmap = get_map_ptr();
134     Объявляет — void *tmp = constructor(*pmap);
138     Вызывает atomic_inc32(&this_module_singleton_count)
141     Вызывает atomic_write32(&this_module_singleton_initialized, Initializing)
143     Записывает в ptr значение tmp
146     Вызывает atomic_write32(&this_module_singleton_initialized, Initialized)
148   Вложенное определение — BOOST_INTERPROCESS_CATCH(...){
156   Объявляет — else if(previous_module_singleton_initialized == Initializing)
157   Объявляет — spin_wait swait;
158   Цикл с условием — while(1)
159     Записывает в previous_module_singleton_initialized значение atomic_read32(&this_module_singleton_initialized)
160     Если (previous_module_singleton_initialized >= Initialized)
162       Выходит из ближайшего цикла или switch — break;
164     Иначе
164       Если (previous_module_singleton_initialized == Initializing)
165         Вызывает swait.yield()
167       Иначе
169         Вызывает BOOST_ASSERT(0)
173   Объявляет — else if(previous_module_singleton_initialized == Initialized)
178   Операция — else{//(previous_module_singleton_initialized > Initialized) throw interprocess_exception("boost::interprocess::intermodule_singleton initialization failed")
```

<a id="sym-1670241"></a>

## boost::interprocess::ipcdetail::intermodule_singleton_common::finalize_singleton_logic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/intermodule_singleton_common.hpp, строка 185 · function

```
void boost::interprocess::ipcdetail::intermodule_singleton_common::finalize_singleton_logic(void * & ptr,volatile boost::uint32_t & this_module_singleton_initialized,singleton_destructor_t destructor)
```

AST · строки 185–209

```
188 Если (ptr)
192   Объявляет — ThreadSafeGlobalMap * const pmap = get_map_ptr();
193   Вызывает destructor(ptr, *pmap)
194   Записывает в ptr значение 0
198   Вызывает atomic_write32(&this_module_singleton_initialized, Destroyed)
205   Если (1 == atomic_dec32(&this_module_singleton_count))
206     Вызывает destroy_global_map_handle()
```

<a id="sym-1670242"></a>

## boost::interprocess::ipcdetail::intermodule_singleton_common::get_map_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/intermodule_singleton_common.hpp, строка 212 · function

```
ThreadSafeGlobalMap * boost::interprocess::ipcdetail::intermodule_singleton_common::get_map_ptr()
```

AST · строки 212–215

```
214 Возвращает static_cast<ThreadSafeGlobalMap *>(static_cast<void*>(mem_holder.map_mem))
```

<a id="sym-1670243"></a>

## boost::interprocess::ipcdetail::intermodule_singleton_common::initialize_global_map_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/intermodule_singleton_common.hpp, строка 217 · function

```
void boost::interprocess::ipcdetail::intermodule_singleton_common::initialize_global_map_handle()
```

AST с фрагментами · строки 217–266

```
220 Объявляет — spin_wait swait;
221 Цикл с условием — while(1)
223   Объявляет — ::boost::uint32_t tmp = atomic_cas32(&this_module_map_initialized, Initializing, Uninitialized);
224   Если (tmp == Initialized || tmp == Broken)
225     Выходит из ближайшего цикла или switch — break;
227   Иначе
227     Если (tmp == Destroyed)
228       Записывает в tmp значение atomic_cas32(&this_module_map_initialized, Uninitialized, Destroyed)
229       Переходит к следующей итерации — continue;
232     Иначе
232       Если (tmp == Initializing)
233         Вызывает swait.yield()
235       Иначе
237         Операция — BOOST_INTERPROCESS_TRY{ //Remove old global map from the system intermodule_singleton_helpers::thread_safe_global_map_dependant<ThreadSafeGlobalMap>::remove_old_gmem()
241         Объявляет — ThreadSafeGlobalMap * const pmap = get_map_ptr();
242         Вызывает intermodule_singleton_helpers::thread_safe_global_map_dependant <ThreadSafeGlobalMap>::construct_map(static_cast<void*>(pmap))
246         Объявляет — typename intermodule_singleton_helpers::thread_safe_global_map_dependant<ThreadSafeGlobalMap>:: lock_file_logic f(*pmap);
250         Если (f.retry())
251           Вызывает pmap->~ThreadSafeGlobalMap()
252           Вызывает atomic_write32(&this_module_map_initialized, Destroyed)
254         Иначе
256           Вызывает atomic_write32(&this_module_map_initialized, Initialized)
257           Выходит из ближайшего цикла или switch — break;
260   Вложенное определение — BOOST_INTERPROCESS_CATCH(...){
```

<a id="sym-1670244"></a>

## boost::interprocess::ipcdetail::intermodule_singleton_common::destroy_global_map_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/intermodule_singleton_common.hpp, строка 268 · function

```
void boost::interprocess::ipcdetail::intermodule_singleton_common::destroy_global_map_handle()
```

AST · строки 268–282

```
270 Если (!atomic_read32(&this_module_singleton_count))
274   Объявляет — ThreadSafeGlobalMap * const pmap = get_map_ptr();
275   Объявляет — typename intermodule_singleton_helpers::thread_safe_global_map_dependant<ThreadSafeGlobalMap>:: unlink_map_logic f(*pmap);
277   Вызывает pmap->~ThreadSafeGlobalMap()
278   Вызывает atomic_write32(&this_module_map_initialized, Destroyed)
280   Вызывает intermodule_singleton_helpers::thread_safe_global_map_dependant<ThreadSafeGlobalMap>::remove_old_gmem()
```

<a id="sym-1670245"></a>

## boost::interprocess::ipcdetail::ref_count_ptr::ref_count_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/intermodule_singleton_common.hpp, строка 315 · function

```
boost::interprocess::ipcdetail::ref_count_ptr::ref_count_ptr(void * p,boost::uint32_t count)
```

AST · строки 315–317

```
316 Инициализирует — : ptr(p), singleton_ref_count(count)
317 Пустое тело функции.
```

<a id="sym-1670246"></a>

## boost::interprocess::ipcdetail::intermodule_singleton_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/intermodule_singleton_common.hpp, строка 333 · function

```
C & boost::interprocess::ipcdetail::intermodule_singleton_impl::get()
```

Границы Ctags · строки 333–341

```
335 Если (!this_module_singleton_ptr)
336   Если (lifetime.dummy_function())
337     Вызывает atentry_work()
340 Возвращает *static_cast<C*>(this_module_singleton_ptr)
```

<a id="sym-1670247"></a>

## boost::interprocess::ipcdetail::intermodule_singleton_impl::atentry_work

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/intermodule_singleton_common.hpp, строка 345 · function

```
void boost::interprocess::ipcdetail::intermodule_singleton_impl::atentry_work()
```

AST · строки 345–349

```
347 Вызывает intermodule_singleton_common<ThreadSafeGlobalMap>::initialize_singleton_logic (this_module_singleton_ptr, this_module_singleton_initialized, singleton_constructor, Phoenix)
```

<a id="sym-1670248"></a>

## boost::interprocess::ipcdetail::intermodule_singleton_impl::atexit_work

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/intermodule_singleton_common.hpp, строка 351 · function

```
void boost::interprocess::ipcdetail::intermodule_singleton_impl::atexit_work()
```

AST · строки 351–355

```
353 Вызывает intermodule_singleton_common<ThreadSafeGlobalMap>::finalize_singleton_logic (this_module_singleton_ptr, this_module_singleton_initialized, singleton_destructor)
```

<a id="sym-1670249"></a>

## boost::interprocess::ipcdetail::intermodule_singleton_impl::lifetime_type_lazy::dummy_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/intermodule_singleton_common.hpp, строка 369 · function

```
bool boost::interprocess::ipcdetail::intermodule_singleton_impl::lifetime_type_lazy::dummy_function()
```

Результат определяет оператор == для левого операнда m_dummy и правого операнда 0.

AST · строки 369–370

```
370 Возвращает m_dummy == 0
```

<a id="sym-1670250"></a>

## boost::interprocess::ipcdetail::intermodule_singleton_impl::lifetime_type_lazy::~lifetime_type_lazy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/intermodule_singleton_common.hpp, строка 372 · function

```
boost::interprocess::ipcdetail::intermodule_singleton_impl::lifetime_type_lazy::~lifetime_type_lazy()
```

AST · строки 372–377

```
373 Пустое тело функции.
```

<a id="sym-1670251"></a>

## boost::interprocess::ipcdetail::intermodule_singleton_impl::lifetime_type_static::lifetime_type_static

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/intermodule_singleton_common.hpp, строка 387 · function

```
boost::interprocess::ipcdetail::intermodule_singleton_impl::lifetime_type_static::lifetime_type_static()
```

Передаёт управление atentry_work без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 387–388

```
388 Вызывает atentry_work()
```

<a id="sym-1670252"></a>

## boost::interprocess::ipcdetail::intermodule_singleton_impl::init_atomic_func::init_atomic_func

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/intermodule_singleton_common.hpp, строка 401 · function

```
boost::interprocess::ipcdetail::intermodule_singleton_impl::init_atomic_func::init_atomic_func(ThreadSafeGlobalMap & m)
```

AST · строки 401–403

```
402 Инициализирует — : m_map(m), ret_ptr()
403 Пустое тело функции.
```

<a id="sym-1670253"></a>

## boost::interprocess::ipcdetail::intermodule_singleton_impl::init_atomic_func::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/intermodule_singleton_common.hpp, строка 405 · function

```
void boost::interprocess::ipcdetail::intermodule_singleton_impl::init_atomic_func::operator ()()
```

AST с фрагментами · строки 405–428

```
407 Объявляет — ref_count_ptr *rcount = intermodule_singleton_helpers::thread_safe_global_map_dependant <ThreadSafeGlobalMap>::find(m_map, typeid(C).name());
409 Если (!rcount)
410   Объявляет — C *p = new C;
411   Операция — BOOST_INTERPROCESS_TRY{ ref_count_ptr val(p, 0u)
413   Записывает в rcount значение intermodule_singleton_helpers::thread_safe_global_map_dependant <ThreadSafeGlobalMap>::insert(m_map, typeid(C).name(), val)
416 Вложенное определение — BOOST_INTERPROCESS_CATCH(...){
424 Вызывает std::atexit(&atexit_work)
426 Вызывает atomic_inc32(&rcount->singleton_ref_count)
427 Записывает в ret_ptr значение rcount->ptr
```

<a id="sym-1670254"></a>

## boost::interprocess::ipcdetail::intermodule_singleton_impl::init_atomic_func::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/intermodule_singleton_common.hpp, строка 429 · function

```
void * boost::interprocess::ipcdetail::intermodule_singleton_impl::init_atomic_func::data() const
```

AST · строки 429–430

```
430 Возвращает ret_ptr
```

<a id="sym-1670255"></a>

## boost::interprocess::ipcdetail::intermodule_singleton_impl::fini_atomic_func::fini_atomic_func

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/intermodule_singleton_common.hpp, строка 441 · function

```
boost::interprocess::ipcdetail::intermodule_singleton_impl::fini_atomic_func::fini_atomic_func(ThreadSafeGlobalMap & m)
```

AST · строки 441–443

```
442 Инициализирует — : m_map(m)
443 Пустое тело функции.
```

<a id="sym-1670256"></a>

## boost::interprocess::ipcdetail::intermodule_singleton_impl::fini_atomic_func::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/intermodule_singleton_common.hpp, строка 445 · function

```
void boost::interprocess::ipcdetail::intermodule_singleton_impl::fini_atomic_func::operator ()()
```

AST · строки 445–463

```
447 Объявляет — ref_count_ptr *rcount = intermodule_singleton_helpers::thread_safe_global_map_dependant <ThreadSafeGlobalMap>::find(m_map, typeid(C).name());
450 Вызывает BOOST_ASSERT(rcount)
451 Вызывает BOOST_ASSERT(rcount->singleton_ref_count > 0)
453 Если (atomic_dec32(&rcount->singleton_ref_count) == 1)
455   Вызывает BOOST_ASSERT(rcount->ptr != 0)
456   Объявляет — C *pc = static_cast<C*>(rcount->ptr);
458   Объявляет — bool destroyed = intermodule_singleton_helpers::thread_safe_global_map_dependant <ThreadSafeGlobalMap>::erase(m_map, typeid(C).name());
460   Операция — (void)destroyed
460   Вызывает BOOST_ASSERT(destroyed == true)
461   Операция — delete pc
```

<a id="sym-1670257"></a>

## boost::interprocess::ipcdetail::intermodule_singleton_impl::singleton_constructor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/intermodule_singleton_common.hpp, строка 470 · function

```
void * boost::interprocess::ipcdetail::intermodule_singleton_impl::singleton_constructor(ThreadSafeGlobalMap & map)
```

AST · строки 470–476

```
472 Объявляет — init_atomic_func f(map);
473 Вызывает intermodule_singleton_helpers::thread_safe_global_map_dependant <ThreadSafeGlobalMap>::atomic_func(map, f)
475 Возвращает f.data()
```

<a id="sym-1670258"></a>

## boost::interprocess::ipcdetail::intermodule_singleton_impl::singleton_destructor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/intermodule_singleton_common.hpp, строка 479 · function

```
void boost::interprocess::ipcdetail::intermodule_singleton_impl::singleton_destructor(void * p,ThreadSafeGlobalMap & map)
```

AST · строки 479–484

```
480 Операция — (void)p
481 Объявляет — fini_atomic_func f(map);
482 Вызывает intermodule_singleton_helpers::thread_safe_global_map_dependant <ThreadSafeGlobalMap>::atomic_func(map, f)
```

<a id="sym-1670259"></a>

## boost::interprocess::ipcdetail::interprocess_tester::dont_close_on_destruction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/interprocess_tester.hpp, строка 30 · function

```
void boost::interprocess::ipcdetail::interprocess_tester::dont_close_on_destruction(T & t)
```

Передаёт управление t.dont_close_on_destruction без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 30–31

```
31 Вызывает t.dont_close_on_destruction()
```

<a id="sym-1670260"></a>

## boost::interprocess::ipcdetail::basic_managed_global_memory::get_this_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_global_memory.hpp, строка 81 · function

```
basic_managed_global_memory * boost::interprocess::ipcdetail::basic_managed_global_memory::get_this_pointer()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 81–82

```
82 Возвращает this
```

<a id="sym-1670261"></a>

## boost::interprocess::ipcdetail::basic_managed_global_memory::basic_managed_global_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_global_memory.hpp, строка 94 · function

```
boost::interprocess::ipcdetail::basic_managed_global_memory::basic_managed_global_memory(open_or_create_t,const char * name,size_type size,const void * addr=0,const permissions & perm=permissions ())
```

AST · строки 94–101

```
97 Инициализирует — : base_t() , base2_t(open_or_create_t(), name, size, read_write, addr, create_open_func_t(get_this_pointer(), DoOpenOrCreate), perm)
101 Пустое тело функции.
```

<a id="sym-1670262"></a>

## boost::interprocess::ipcdetail::basic_managed_global_memory::basic_managed_global_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_global_memory.hpp, строка 103 · function

```
boost::interprocess::ipcdetail::basic_managed_global_memory::basic_managed_global_memory(open_only_t,const char * name,const void * addr=0)
```

AST · строки 103–109

```
105 Инициализирует — : base_t() , base2_t(open_only_t(), name, read_write, addr, create_open_func_t(get_this_pointer(), DoOpen))
109 Пустое тело функции.
```

<a id="sym-1670263"></a>

## boost::interprocess::ipcdetail::basic_managed_memory_impl::basic_managed_memory_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_memory_impl.hpp, строка 75 · prototype

```
boost::interprocess::ipcdetail::basic_managed_memory_impl::basic_managed_memory_impl(const basic_managed_memory_impl &)
```

Комментарий исходника

```
Non-copyable
```

<a id="sym-1670264"></a>

## boost::interprocess::ipcdetail::basic_managed_memory_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_memory_impl.hpp, строка 76 · prototype

```
basic_managed_memory_impl & boost::interprocess::ipcdetail::basic_managed_memory_impl::operator =(const basic_managed_memory_impl &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1670265"></a>

## boost::interprocess::ipcdetail::basic_managed_memory_impl::grow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_memory_impl.hpp, строка 113 · function

```
bool boost::interprocess::ipcdetail::basic_managed_memory_impl::grow(const CharT * filename,size_type extra_bytes)
```

AST с фрагментами · строки 113–133

```
115 Операция — typedef typename ManagedMemory::device_type device_type;
117 Операция — BOOST_INTERPROCESS_TRY{ offset_t old_size; { device_type f(open_or_create, filename, read_write); if(!f.get_size(old_size)) return false; f.truncate(old_size + static_cast<offset_t>(extra_bytes)); } ManagedMemory managed_memory(open_only, filename); //Grow always works managed_memory.self_t::grow(extra_bytes)
```

<a id="sym-1670266"></a>

## boost::interprocess::ipcdetail::basic_managed_memory_impl::shrink_to_fit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_memory_impl.hpp, строка 136 · function

```
bool boost::interprocess::ipcdetail::basic_managed_memory_impl::shrink_to_fit(const CharT * filename)
```

AST с фрагментами · строки 136–156

```
138 Операция — typedef typename ManagedMemory::device_type device_type;
139 Объявляет — size_type new_size;
140 Операция — BOOST_INTERPROCESS_TRY{ ManagedMemory managed_memory(open_only, filename)
142 Вызывает managed_memory.get_size()
143 Вызывает managed_memory.self_t::shrink_to_fit()
144 Записывает в new_size значение managed_memory.get_size()
```

<a id="sym-1670267"></a>

## boost::interprocess::ipcdetail::basic_managed_memory_impl::basic_managed_memory_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_memory_impl.hpp, строка 159 · function

```
boost::interprocess::ipcdetail::basic_managed_memory_impl::basic_managed_memory_impl()
```

AST · строки 159–160

```
160 Инициализирует — : mp_header(0)
160 Пустое тело функции.
```

<a id="sym-1670268"></a>

## boost::interprocess::ipcdetail::basic_managed_memory_impl::~basic_managed_memory_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_memory_impl.hpp, строка 163 · function

```
boost::interprocess::ipcdetail::basic_managed_memory_impl::~basic_managed_memory_impl()
```

Передаёт управление this->close_impl без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 163–164

```
164 Вызывает this->close_impl()
```

<a id="sym-1670269"></a>

## boost::interprocess::ipcdetail::basic_managed_memory_impl::create_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_memory_impl.hpp, строка 167 · function

```
bool boost::interprocess::ipcdetail::basic_managed_memory_impl::create_impl(void * addr,size_type size)
```

AST с фрагментами · строки 167–186

```
169 Если (mp_header)
169   Возвращает false
172 Если (size < segment_manager::get_min_size())
173   Возвращает false
177 Операция — BOOST_INTERPROCESS_TRY{ //Let's construct the allocator in memory BOOST_ASSERT((0 == (std::size_t)addr % boost::move_detail::alignment_of<segment_manager>::value))
180 Записывает в mp_header значение ::new(addr, boost_container_new_t()) segment_manager(size)
```

<a id="sym-1670270"></a>

## boost::interprocess::ipcdetail::basic_managed_memory_impl::open_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_memory_impl.hpp, строка 189 · function

```
bool boost::interprocess::ipcdetail::basic_managed_memory_impl::open_impl(void * addr,size_type)
```

AST · строки 189–194

```
191 Если (mp_header)
191   Возвращает false
192 Записывает в mp_header значение static_cast<segment_manager*>(addr)
193 Возвращает true
```

<a id="sym-1670271"></a>

## boost::interprocess::ipcdetail::basic_managed_memory_impl::close_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_memory_impl.hpp, строка 197 · function

```
bool boost::interprocess::ipcdetail::basic_managed_memory_impl::close_impl()
```

AST · строки 197–202

```
199 Объявляет — bool ret = mp_header != 0;
200 Записывает в mp_header значение 0
201 Возвращает ret
```

<a id="sym-1670272"></a>

## boost::interprocess::ipcdetail::basic_managed_memory_impl::destroy_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_memory_impl.hpp, строка 205 · function

```
bool boost::interprocess::ipcdetail::basic_managed_memory_impl::destroy_impl()
```

AST · строки 205–212

```
207 Если (mp_header == 0)
208   Возвращает false
209 Вызывает mp_header->~segment_manager()
210 Вызывает this->close_impl()
211 Возвращает true
```

<a id="sym-1670273"></a>

## boost::interprocess::ipcdetail::basic_managed_memory_impl::grow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_memory_impl.hpp, строка 215 · function

```
void boost::interprocess::ipcdetail::basic_managed_memory_impl::grow(size_type extra_bytes)
```

Передаёт управление mp_header->grow с аргументами extra_bytes. Сам вызов записан как отдельная инструкция.

AST · строки 215–216

```
216 Вызывает mp_header->grow(extra_bytes)
```

<a id="sym-1670274"></a>

## boost::interprocess::ipcdetail::basic_managed_memory_impl::shrink_to_fit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_memory_impl.hpp, строка 218 · function

```
void boost::interprocess::ipcdetail::basic_managed_memory_impl::shrink_to_fit()
```

Передаёт управление mp_header->shrink_to_fit без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 218–219

```
219 Вызывает mp_header->shrink_to_fit()
```

<a id="sym-1670275"></a>

## boost::interprocess::ipcdetail::basic_managed_memory_impl::get_segment_manager

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_memory_impl.hpp, строка 224 · function

```
segment_manager * boost::interprocess::ipcdetail::basic_managed_memory_impl::get_segment_manager() const
```

AST · строки 224–225

```
225 Возвращает mp_header
```

<a id="sym-1670276"></a>

## boost::interprocess::ipcdetail::basic_managed_memory_impl::get_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_memory_impl.hpp, строка 228 · function

```
void * boost::interprocess::ipcdetail::basic_managed_memory_impl::get_address() const
```

AST · строки 228–229

```
229 Возвращает reinterpret_cast<char*>(mp_header) - Offset
```

<a id="sym-1670277"></a>

## boost::interprocess::ipcdetail::basic_managed_memory_impl::get_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_memory_impl.hpp, строка 232 · function

```
size_type boost::interprocess::ipcdetail::basic_managed_memory_impl::get_size() const
```

AST · строки 232–233

```
233 Возвращает mp_header->get_size() + Offset
```

<a id="sym-1670278"></a>

## boost::interprocess::ipcdetail::basic_managed_memory_impl::get_free_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_memory_impl.hpp, строка 237 · function

```
size_type boost::interprocess::ipcdetail::basic_managed_memory_impl::get_free_memory() const
```

Возвращает результат mp_header->get_free_memory без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–238

```
238 Возвращает mp_header->get_free_memory()
```

<a id="sym-1670279"></a>

## boost::interprocess::ipcdetail::basic_managed_memory_impl::all_memory_deallocated

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_memory_impl.hpp, строка 242 · function

```
bool boost::interprocess::ipcdetail::basic_managed_memory_impl::all_memory_deallocated()
```

Возвращает результат mp_header->all_memory_deallocated без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–243

```
243 Возвращает mp_header->all_memory_deallocated()
```

<a id="sym-1670280"></a>

## boost::interprocess::ipcdetail::basic_managed_memory_impl::check_sanity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_memory_impl.hpp, строка 247 · function

```
bool boost::interprocess::ipcdetail::basic_managed_memory_impl::check_sanity()
```

Возвращает результат mp_header->check_sanity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–248

```
248 Возвращает mp_header->check_sanity()
```

<a id="sym-1670281"></a>

## boost::interprocess::ipcdetail::basic_managed_memory_impl::zero_free_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_memory_impl.hpp, строка 252 · function

```
void boost::interprocess::ipcdetail::basic_managed_memory_impl::zero_free_memory()
```

Передаёт управление mp_header->zero_free_memory без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 252–253

```
253 Вызывает mp_header->zero_free_memory()
```

<a id="sym-1670282"></a>

## boost::interprocess::ipcdetail::basic_managed_memory_impl::get_handle_from_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_memory_impl.hpp, строка 257 · function

```
handle_t boost::interprocess::ipcdetail::basic_managed_memory_impl::get_handle_from_address(const void * ptr) const
```

AST · строки 257–261

```
259 Возвращает (handle_t)(reinterpret_cast<const char*>(ptr) - reinterpret_cast<const char*>(this->get_address()))
```

<a id="sym-1670283"></a>

## boost::interprocess::ipcdetail::basic_managed_memory_impl::belongs_to_segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_memory_impl.hpp, строка 264 · function

```
bool boost::interprocess::ipcdetail::basic_managed_memory_impl::belongs_to_segment(const void * ptr) const
```

AST · строки 264–268

```
266 Возвращает ptr >= this->get_address() && ptr < (reinterpret_cast<const char*>(this->get_address()) + this->get_size())
```

<a id="sym-1670284"></a>

## boost::interprocess::ipcdetail::basic_managed_memory_impl::get_address_from_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_memory_impl.hpp, строка 272 · function

```
void * boost::interprocess::ipcdetail::basic_managed_memory_impl::get_address_from_handle(handle_t offset) const
```

AST · строки 272–273

```
273 Возвращает reinterpret_cast<char*>(this->get_address()) + offset
```

<a id="sym-1670285"></a>

## boost::interprocess::ipcdetail::basic_managed_memory_impl::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_memory_impl.hpp, строка 278 · function

```
void * boost::interprocess::ipcdetail::basic_managed_memory_impl::allocate(size_type nbytes)
```

Возвращает результат mp_header->allocate с аргументами nbytes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 278–279

```
279 Возвращает mp_header->allocate(nbytes)
```

<a id="sym-1670286"></a>

## boost::interprocess::ipcdetail::basic_managed_memory_impl::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_memory_impl.hpp, строка 284 · function

```
void * boost::interprocess::ipcdetail::basic_managed_memory_impl::allocate(size_type nbytes,const std::nothrow_t & tag)
```

Возвращает результат mp_header->allocate с аргументами nbytes, tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 284–285

```
285 Возвращает mp_header->allocate(nbytes, tag)
```

<a id="sym-1670287"></a>

## boost::interprocess::ipcdetail::basic_managed_memory_impl::allocate_aligned

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_memory_impl.hpp, строка 290 · function

```
void * boost::interprocess::ipcdetail::basic_managed_memory_impl::allocate_aligned(size_type nbytes,size_type alignment,const std::nothrow_t & tag)
```

Возвращает результат mp_header->allocate_aligned с аргументами nbytes, alignment, tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 290–291

```
291 Возвращает mp_header->allocate_aligned(nbytes, alignment, tag)
```

<a id="sym-1670288"></a>

## boost::interprocess::ipcdetail::basic_managed_memory_impl::allocation_command

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_memory_impl.hpp, строка 294 · function

```
T * boost::interprocess::ipcdetail::basic_managed_memory_impl::allocation_command(boost::interprocess::allocation_type command,size_type limit_size,size_type & prefer_in_recvd_out_size,T * & reuse)
```

Возвращает результат mp_header->allocation_command с аргументами command, limit_size, prefer_in_recvd_out_size, reuse. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 294–296

```
296 Возвращает mp_header->allocation_command(command, limit_size, prefer_in_recvd_out_size, reuse)
```

<a id="sym-1670289"></a>

## boost::interprocess::ipcdetail::basic_managed_memory_impl::allocate_aligned

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_memory_impl.hpp, строка 301 · function

```
void * boost::interprocess::ipcdetail::basic_managed_memory_impl::allocate_aligned(size_type nbytes,size_type alignment)
```

Возвращает результат mp_header->allocate_aligned с аргументами nbytes, alignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 301–302

```
302 Возвращает mp_header->allocate_aligned(nbytes, alignment)
```

<a id="sym-1670290"></a>

## boost::interprocess::ipcdetail::basic_managed_memory_impl::allocate_many

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_memory_impl.hpp, строка 310 · function

```
void boost::interprocess::ipcdetail::basic_managed_memory_impl::allocate_many(size_type elem_bytes,size_type n_elements,multiallocation_chain & chain)
```

Передаёт управление mp_header->allocate_many с аргументами elem_bytes, n_elements, chain. Сам вызов записан как отдельная инструкция.

AST · строки 310–311

```
311 Вызывает mp_header->allocate_many(elem_bytes, n_elements, chain)
```

<a id="sym-1670291"></a>

## boost::interprocess::ipcdetail::basic_managed_memory_impl::allocate_many

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_memory_impl.hpp, строка 315 · function

```
void boost::interprocess::ipcdetail::basic_managed_memory_impl::allocate_many(const size_type * element_lengths,size_type n_elements,size_type sizeof_element,multiallocation_chain & chain)
```

Передаёт управление mp_header->allocate_many с аргументами element_lengths, n_elements, sizeof_element, chain. Сам вызов записан как отдельная инструкция.

AST · строки 315–316

```
316 Вызывает mp_header->allocate_many(element_lengths, n_elements, sizeof_element, chain)
```

<a id="sym-1670292"></a>

## boost::interprocess::ipcdetail::basic_managed_memory_impl::allocate_many

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_memory_impl.hpp, строка 320 · function

```
void boost::interprocess::ipcdetail::basic_managed_memory_impl::allocate_many(const std::nothrow_t & tag,size_type elem_bytes,size_type n_elements,multiallocation_chain & chain)
```

Передаёт управление mp_header->allocate_many с аргументами tag, elem_bytes, n_elements, chain. Сам вызов записан как отдельная инструкция.

AST · строки 320–321

```
321 Вызывает mp_header->allocate_many(tag, elem_bytes, n_elements, chain)
```

<a id="sym-1670293"></a>

## boost::interprocess::ipcdetail::basic_managed_memory_impl::allocate_many

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_memory_impl.hpp, строка 326 · function

```
void boost::interprocess::ipcdetail::basic_managed_memory_impl::allocate_many(const std::nothrow_t & tag,const size_type * elem_sizes,size_type n_elements,size_type sizeof_element,multiallocation_chain & chain)
```

Передаёт управление mp_header->allocate_many с аргументами tag, elem_sizes, n_elements, sizeof_element, chain. Сам вызов записан как отдельная инструкция.

AST · строки 326–327

```
327 Вызывает mp_header->allocate_many(tag, elem_sizes, n_elements, sizeof_element, chain)
```

<a id="sym-1670294"></a>

## boost::interprocess::ipcdetail::basic_managed_memory_impl::deallocate_many

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_memory_impl.hpp, строка 331 · function

```
void boost::interprocess::ipcdetail::basic_managed_memory_impl::deallocate_many(multiallocation_chain & chain)
```

Передаёт управление mp_header->deallocate_many с аргументами chain. Сам вызов записан как отдельная инструкция.

AST · строки 331–332

```
332 Вызывает mp_header->deallocate_many(chain)
```

<a id="sym-1670295"></a>

## boost::interprocess::ipcdetail::basic_managed_memory_impl::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_memory_impl.hpp, строка 337 · function

```
void boost::interprocess::ipcdetail::basic_managed_memory_impl::deallocate(void * addr)
```

AST · строки 337–338

```
338 Если (mp_header)
338   Вызывает mp_header->deallocate(addr)
```

<a id="sym-1670296"></a>

## boost::interprocess::ipcdetail::basic_managed_memory_impl::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_memory_impl.hpp, строка 344 · function

```
std::pair<T *,size_type> boost::interprocess::ipcdetail::basic_managed_memory_impl::find(char_ptr_holder_t name)
```

AST · строки 344–345

```
345 Возвращает mp_header->template find<T>(name)
```

<a id="sym-1670297"></a>

## boost::interprocess::ipcdetail::basic_managed_memory_impl::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_memory_impl.hpp, строка 365 · function

```
segment_manager::construct_proxy::type boost::interprocess::ipcdetail::basic_managed_memory_impl::construct(char_ptr_holder_t name)
```

AST · строки 365–366

```
366 Возвращает mp_header->template construct<T>(name)
```

<a id="sym-1670298"></a>

## boost::interprocess::ipcdetail::basic_managed_memory_impl::find_or_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_memory_impl.hpp, строка 386 · function

```
segment_manager::construct_proxy::type boost::interprocess::ipcdetail::basic_managed_memory_impl::find_or_construct(char_ptr_holder_t name)
```

AST · строки 386–387

```
387 Возвращает mp_header->template find_or_construct<T>(name)
```

<a id="sym-1670299"></a>

## boost::interprocess::ipcdetail::basic_managed_memory_impl::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_memory_impl.hpp, строка 407 · function

```
segment_manager::construct_proxy::type boost::interprocess::ipcdetail::basic_managed_memory_impl::construct(char_ptr_holder_t name,const std::nothrow_t & tag)
```

AST · строки 407–408

```
408 Возвращает mp_header->template construct<T>(name, tag)
```

<a id="sym-1670300"></a>

## boost::interprocess::ipcdetail::basic_managed_memory_impl::find_or_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_memory_impl.hpp, строка 428 · function

```
segment_manager::construct_proxy::type boost::interprocess::ipcdetail::basic_managed_memory_impl::find_or_construct(char_ptr_holder_t name,const std::nothrow_t & tag)
```

AST · строки 428–429

```
429 Возвращает mp_header->template find_or_construct<T>(name, tag)
```

<a id="sym-1670301"></a>

## boost::interprocess::ipcdetail::basic_managed_memory_impl::construct_it

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_memory_impl.hpp, строка 449 · function

```
segment_manager::construct_iter_proxy::type boost::interprocess::ipcdetail::basic_managed_memory_impl::construct_it(char_ptr_holder_t name)
```

AST · строки 449–450

```
450 Возвращает mp_header->template construct_it<T>(name)
```

<a id="sym-1670302"></a>

## boost::interprocess::ipcdetail::basic_managed_memory_impl::find_or_construct_it

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_memory_impl.hpp, строка 472 · function

```
segment_manager::construct_iter_proxy::type boost::interprocess::ipcdetail::basic_managed_memory_impl::find_or_construct_it(char_ptr_holder_t name)
```

AST · строки 472–473

```
473 Возвращает mp_header->template find_or_construct_it<T>(name)
```

<a id="sym-1670303"></a>

## boost::interprocess::ipcdetail::basic_managed_memory_impl::construct_it

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_memory_impl.hpp, строка 493 · function

```
segment_manager::construct_iter_proxy::type boost::interprocess::ipcdetail::basic_managed_memory_impl::construct_it(char_ptr_holder_t name,const std::nothrow_t & tag)
```

AST · строки 493–494

```
494 Возвращает mp_header->template construct_it<T>(name, tag)
```

<a id="sym-1670304"></a>

## boost::interprocess::ipcdetail::basic_managed_memory_impl::find_or_construct_it

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_memory_impl.hpp, строка 516 · function

```
segment_manager::construct_iter_proxy::type boost::interprocess::ipcdetail::basic_managed_memory_impl::find_or_construct_it(char_ptr_holder_t name,const std::nothrow_t & tag)
```

AST · строки 516–517

```
517 Возвращает mp_header->template find_or_construct_it<T>(name, tag)
```

<a id="sym-1670305"></a>

## boost::interprocess::ipcdetail::basic_managed_memory_impl::atomic_func

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_memory_impl.hpp, строка 523 · function

```
void boost::interprocess::ipcdetail::basic_managed_memory_impl::atomic_func(Func & f)
```

Передаёт управление mp_header->atomic_func с аргументами f. Сам вызов записан как отдельная инструкция.

AST · строки 523–524

```
524 Вызывает mp_header->atomic_func(f)
```

<a id="sym-1670306"></a>

## boost::interprocess::ipcdetail::basic_managed_memory_impl::try_atomic_func

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_memory_impl.hpp, строка 532 · function

```
bool boost::interprocess::ipcdetail::basic_managed_memory_impl::try_atomic_func(Func & f)
```

Возвращает результат mp_header->try_atomic_func с аргументами f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 532–533

```
533 Возвращает mp_header->try_atomic_func(f)
```

<a id="sym-1670307"></a>

## boost::interprocess::ipcdetail::basic_managed_memory_impl::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_memory_impl.hpp, строка 566 · function

```
bool boost::interprocess::ipcdetail::basic_managed_memory_impl::destroy(const CharType * name)
```

AST · строки 566–567

```
567 Возвращает mp_header->template destroy<T>(name)
```

<a id="sym-1670308"></a>

## boost::interprocess::ipcdetail::basic_managed_memory_impl::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_memory_impl.hpp, строка 586 · function

```
bool boost::interprocess::ipcdetail::basic_managed_memory_impl::destroy(const unique_instance_t * const)
```

AST · строки 586–587

```
587 Возвращает mp_header->template destroy<T>(unique_instance)
```

<a id="sym-1670309"></a>

## boost::interprocess::ipcdetail::basic_managed_memory_impl::destroy_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_memory_impl.hpp, строка 606 · function

```
void boost::interprocess::ipcdetail::basic_managed_memory_impl::destroy_ptr(const T * ptr)
```

AST · строки 606–607

```
607 Вызывает mp_header->template destroy_ptr<T>(ptr)
```

<a id="sym-1670310"></a>

## boost::interprocess::ipcdetail::basic_managed_memory_impl::get_instance_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_memory_impl.hpp, строка 612 · function

```
const char_type * boost::interprocess::ipcdetail::basic_managed_memory_impl::get_instance_name(const T * ptr)
```

Возвращает результат segment_manager::get_instance_name с аргументами ptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 612–613

```
613 Возвращает segment_manager::get_instance_name(ptr)
```

<a id="sym-1670311"></a>

## boost::interprocess::ipcdetail::basic_managed_memory_impl::get_instance_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_memory_impl.hpp, строка 618 · function

```
instance_type boost::interprocess::ipcdetail::basic_managed_memory_impl::get_instance_type(const T * ptr)
```

Возвращает результат segment_manager::get_instance_type с аргументами ptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 618–619

```
619 Возвращает segment_manager::get_instance_type(ptr)
```

<a id="sym-1670312"></a>

## boost::interprocess::ipcdetail::basic_managed_memory_impl::get_instance_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_memory_impl.hpp, строка 624 · function

```
size_type boost::interprocess::ipcdetail::basic_managed_memory_impl::get_instance_length(const T * ptr)
```

Возвращает результат segment_manager::get_instance_length с аргументами ptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 624–625

```
625 Возвращает segment_manager::get_instance_length(ptr)
```

<a id="sym-1670313"></a>

## boost::interprocess::ipcdetail::basic_managed_memory_impl::reserve_named_objects

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_memory_impl.hpp, строка 630 · function

```
void boost::interprocess::ipcdetail::basic_managed_memory_impl::reserve_named_objects(size_type num)
```

Передаёт управление mp_header->reserve_named_objects с аргументами num. Сам вызов записан как отдельная инструкция.

AST · строки 630–631

```
631 Вызывает mp_header->reserve_named_objects(num)
```

<a id="sym-1670314"></a>

## boost::interprocess::ipcdetail::basic_managed_memory_impl::reserve_unique_objects

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_memory_impl.hpp, строка 636 · function

```
void boost::interprocess::ipcdetail::basic_managed_memory_impl::reserve_unique_objects(size_type num)
```

Передаёт управление mp_header->reserve_unique_objects с аргументами num. Сам вызов записан как отдельная инструкция.

AST · строки 636–637

```
637 Вызывает mp_header->reserve_unique_objects(num)
```

<a id="sym-1670315"></a>

## boost::interprocess::ipcdetail::basic_managed_memory_impl::shrink_to_fit_indexes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_memory_impl.hpp, строка 641 · function

```
void boost::interprocess::ipcdetail::basic_managed_memory_impl::shrink_to_fit_indexes()
```

Передаёт управление mp_header->shrink_to_fit_indexes без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 641–642

```
642 Вызывает mp_header->shrink_to_fit_indexes()
```

<a id="sym-1670316"></a>

## boost::interprocess::ipcdetail::basic_managed_memory_impl::get_num_named_objects

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_memory_impl.hpp, строка 646 · function

```
size_type boost::interprocess::ipcdetail::basic_managed_memory_impl::get_num_named_objects()
```

Возвращает результат mp_header->get_num_named_objects без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 646–647

```
647 Возвращает mp_header->get_num_named_objects()
```

<a id="sym-1670317"></a>

## boost::interprocess::ipcdetail::basic_managed_memory_impl::get_num_unique_objects

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_memory_impl.hpp, строка 651 · function

```
size_type boost::interprocess::ipcdetail::basic_managed_memory_impl::get_num_unique_objects()
```

Возвращает результат mp_header->get_num_unique_objects без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 651–652

```
652 Возвращает mp_header->get_num_unique_objects()
```

<a id="sym-1670318"></a>

## boost::interprocess::ipcdetail::basic_managed_memory_impl::named_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_memory_impl.hpp, строка 656 · function

```
const_named_iterator boost::interprocess::ipcdetail::basic_managed_memory_impl::named_begin() const
```

Возвращает результат mp_header->named_begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 656–657

```
657 Возвращает mp_header->named_begin()
```

<a id="sym-1670319"></a>

## boost::interprocess::ipcdetail::basic_managed_memory_impl::named_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_memory_impl.hpp, строка 661 · function

```
const_named_iterator boost::interprocess::ipcdetail::basic_managed_memory_impl::named_end() const
```

Возвращает результат mp_header->named_end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 661–662

```
662 Возвращает mp_header->named_end()
```

<a id="sym-1670320"></a>

## boost::interprocess::ipcdetail::basic_managed_memory_impl::unique_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_memory_impl.hpp, строка 666 · function

```
const_unique_iterator boost::interprocess::ipcdetail::basic_managed_memory_impl::unique_begin() const
```

Возвращает результат mp_header->unique_begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 666–667

```
667 Возвращает mp_header->unique_begin()
```

<a id="sym-1670321"></a>

## boost::interprocess::ipcdetail::basic_managed_memory_impl::unique_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_memory_impl.hpp, строка 671 · function

```
const_unique_iterator boost::interprocess::ipcdetail::basic_managed_memory_impl::unique_end() const
```

Возвращает результат mp_header->unique_end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 671–672

```
672 Возвращает mp_header->unique_end()
```

<a id="sym-1670322"></a>

## boost::interprocess::ipcdetail::basic_managed_memory_impl::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_memory_impl.hpp, строка 686 · function

```
allocator<T>::type boost::interprocess::ipcdetail::basic_managed_memory_impl::get_allocator()
```

AST · строки 686–687

```
687 Возвращает mp_header->template get_allocator<T>()
```

<a id="sym-1670323"></a>

## boost::interprocess::ipcdetail::basic_managed_memory_impl::get_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_memory_impl.hpp, строка 701 · function

```
deleter<T>::type boost::interprocess::ipcdetail::basic_managed_memory_impl::get_deleter()
```

AST · строки 701–702

```
702 Возвращает mp_header->template get_deleter<T>()
```

<a id="sym-1670324"></a>

## boost::interprocess::ipcdetail::basic_managed_memory_impl::find_no_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_memory_impl.hpp, строка 709 · function

```
std::pair<T *,size_type> boost::interprocess::ipcdetail::basic_managed_memory_impl::find_no_lock(char_ptr_holder_t name)
```

AST · строки 709–710

```
710 Возвращает mp_header->template find_no_lock<T>(name)
```

<a id="sym-1670325"></a>

## boost::interprocess::ipcdetail::basic_managed_memory_impl::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_memory_impl.hpp, строка 716 · function

```
void boost::interprocess::ipcdetail::basic_managed_memory_impl::swap(basic_managed_memory_impl & other)
```

AST · строки 716–717

```
717 Вызывает (simple_swap)(mp_header, other.mp_header)
```

<a id="sym-1670326"></a>

## boost::interprocess::ipcdetail::create_open_func::create_open_func

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_memory_impl.hpp, строка 730 · function

```
boost::interprocess::ipcdetail::create_open_func::create_open_func(BasicManagedMemoryImpl * const frontend,create_enum_t type)
```

AST · строки 730–731

```
731 Инициализирует — : m_frontend(frontend), m_type(type)
731 Пустое тело функции.
```

<a id="sym-1670327"></a>

## boost::interprocess::ipcdetail::create_open_func::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_memory_impl.hpp, строка 733 · function

```
bool boost::interprocess::ipcdetail::create_open_func::operator ()(void * addr,std::size_t size,bool created) const
```

AST · строки 733–747

```
735 Если ( ((m_type == DoOpen) && created) || ((m_type == DoCreate) && !created) || //Check for overflow size_type(-1) < size )
739   Возвращает false
741 Иначе
741   Если (created)
742     Возвращает m_frontend->create_impl(addr, static_cast<size_type>(size))
744   Иначе
745     Возвращает m_frontend->open_impl (addr, static_cast<size_type>(size))
```

<a id="sym-1670328"></a>

## boost::interprocess::ipcdetail::create_open_func::get_min_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_memory_impl.hpp, строка 749 · function

```
std::size_t boost::interprocess::ipcdetail::create_open_func::get_min_size()
```

AST · строки 749–760

```
751 Объявляет — const size_type sz = BasicManagedMemoryImpl::segment_manager::get_min_size();
752 Если (sz > std::size_t(-1))
754   Вызывает BOOST_ASSERT(false)
755   Возвращает std::size_t(-1)
757 Иначе
758   Возвращает static_cast<std::size_t>(sz)
```

<a id="sym-1670329"></a>

## boost::interprocess::ipcdetail::managed_open_or_create_impl_device_holder::get_device

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_open_or_create_impl.hpp, строка 49 · function

```
DeviceAbstraction & boost::interprocess::ipcdetail::managed_open_or_create_impl_device_holder::get_device()
```

Границы Ctags · строки 49–50

```
50 Объявляет — static DeviceAbstraction dev;
50 Возвращает dev
```

<a id="sym-1670330"></a>

## boost::interprocess::ipcdetail::managed_open_or_create_impl_device_holder::get_device

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_open_or_create_impl.hpp, строка 52 · function

```
const DeviceAbstraction & boost::interprocess::ipcdetail::managed_open_or_create_impl_device_holder::get_device() const
```

Границы Ctags · строки 52–53

```
53 Объявляет — static DeviceAbstraction dev;
53 Возвращает dev
```

<a id="sym-1670331"></a>

## boost::interprocess::ipcdetail::managed_open_or_create_impl_device_holder::get_device

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_open_or_create_impl.hpp, строка 60 · function

```
DeviceAbstraction & boost::interprocess::ipcdetail::managed_open_or_create_impl_device_holder::get_device()
```

Границы Ctags · строки 60–61

```
61 Возвращает dev
```

<a id="sym-1670332"></a>

## boost::interprocess::ipcdetail::managed_open_or_create_impl_device_holder::get_device

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_open_or_create_impl.hpp, строка 63 · function

```
const DeviceAbstraction & boost::interprocess::ipcdetail::managed_open_or_create_impl_device_holder::get_device() const
```

Границы Ctags · строки 63–64

```
64 Возвращает dev
```

<a id="sym-1670333"></a>

## boost::interprocess::ipcdetail::managed_open_or_create_impl::managed_open_or_create_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_open_or_create_impl.hpp, строка 99 · function

```
boost::interprocess::ipcdetail::managed_open_or_create_impl::managed_open_or_create_impl()
```

AST · строки 99–100

```
100 Пустое тело функции.
```

<a id="sym-1670334"></a>

## boost::interprocess::ipcdetail::managed_open_or_create_impl::managed_open_or_create_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_open_or_create_impl.hpp, строка 103 · function

```
boost::interprocess::ipcdetail::managed_open_or_create_impl::managed_open_or_create_impl(create_only_t,const DeviceId & id,std::size_t size,mode_t mode,const void * addr,const permissions & perm)
```

AST · строки 103–118

```
110 Вызывает priv_open_or_create ( DoCreate , id , size , mode , addr , perm , null_mapped_region_function())
```

<a id="sym-1670335"></a>

## boost::interprocess::ipcdetail::managed_open_or_create_impl::managed_open_or_create_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_open_or_create_impl.hpp, строка 121 · function

```
boost::interprocess::ipcdetail::managed_open_or_create_impl::managed_open_or_create_impl(open_only_t,const DeviceId & id,mode_t mode,const void * addr)
```

AST · строки 121–134

```
126 Вызывает priv_open_or_create ( DoOpen , id , 0 , mode , addr , permissions() , null_mapped_region_function())
```

<a id="sym-1670336"></a>

## boost::interprocess::ipcdetail::managed_open_or_create_impl::managed_open_or_create_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_open_or_create_impl.hpp, строка 137 · function

```
boost::interprocess::ipcdetail::managed_open_or_create_impl::managed_open_or_create_impl(open_or_create_t,const DeviceId & id,std::size_t size,mode_t mode,const void * addr,const permissions & perm)
```

AST · строки 137–152

```
144 Вызывает priv_open_or_create ( DoOpenOrCreate , id , size , mode , addr , perm , null_mapped_region_function())
```

<a id="sym-1670337"></a>

## boost::interprocess::ipcdetail::managed_open_or_create_impl::managed_open_or_create_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_open_or_create_impl.hpp, строка 155 · function

```
boost::interprocess::ipcdetail::managed_open_or_create_impl::managed_open_or_create_impl(create_only_t,const DeviceId & id,std::size_t size,mode_t mode,const void * addr,const ConstructFunc & construct_func,const permissions & perm)
```

AST · строки 155–171

```
163 Вызывает priv_open_or_create (DoCreate , id , size , mode , addr , perm , construct_func)
```

<a id="sym-1670338"></a>

## boost::interprocess::ipcdetail::managed_open_or_create_impl::managed_open_or_create_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_open_or_create_impl.hpp, строка 174 · function

```
boost::interprocess::ipcdetail::managed_open_or_create_impl::managed_open_or_create_impl(open_only_t,const DeviceId & id,mode_t mode,const void * addr,const ConstructFunc & construct_func)
```

AST · строки 174–188

```
180 Вызывает priv_open_or_create ( DoOpen , id , 0 , mode , addr , permissions() , construct_func)
```

<a id="sym-1670339"></a>

## boost::interprocess::ipcdetail::managed_open_or_create_impl::managed_open_or_create_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_open_or_create_impl.hpp, строка 191 · function

```
boost::interprocess::ipcdetail::managed_open_or_create_impl::managed_open_or_create_impl(open_or_create_t,const DeviceId & id,std::size_t size,mode_t mode,const void * addr,const ConstructFunc & construct_func,const permissions & perm)
```

AST · строки 191–207

```
199 Вызывает priv_open_or_create ( DoOpenOrCreate , id , size , mode , addr , perm , construct_func)
```

<a id="sym-1670340"></a>

## boost::interprocess::ipcdetail::managed_open_or_create_impl::managed_open_or_create_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_open_or_create_impl.hpp, строка 210 · function

```
boost::interprocess::ipcdetail::managed_open_or_create_impl::managed_open_or_create_impl(std::size_t size,void * addr,const ConstructFunc & construct_func)
```

AST · строки 210–216

```
212 Вызывает priv_map_anonymous ( size , addr , construct_func)
```

<a id="sym-1670341"></a>

## boost::interprocess::ipcdetail::managed_open_or_create_impl::managed_open_or_create_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_open_or_create_impl.hpp, строка 218 · function

```
boost::interprocess::ipcdetail::managed_open_or_create_impl::managed_open_or_create_impl(BOOST_RV_REF (managed_open_or_create_impl)moved)
```

Передаёт управление this->swap с аргументами moved. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 218–219

```
219 Вызывает this->swap(moved)
```

<a id="sym-1670342"></a>

## boost::interprocess::ipcdetail::managed_open_or_create_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_open_or_create_impl.hpp, строка 221 · function

```
managed_open_or_create_impl & boost::interprocess::ipcdetail::managed_open_or_create_impl::operator =(BOOST_RV_REF (managed_open_or_create_impl)moved)
```

Границы Ctags · строки 221–226

```
223 Объявляет — managed_open_or_create_impl tmp(boost::move(moved));
224 Вызывает this->swap(tmp)
225 Возвращает *this
```

<a id="sym-1670343"></a>

## boost::interprocess::ipcdetail::managed_open_or_create_impl::~managed_open_or_create_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_open_or_create_impl.hpp, строка 228 · function

```
boost::interprocess::ipcdetail::managed_open_or_create_impl::~managed_open_or_create_impl()
```

AST · строки 228–229

```
229 Пустое тело функции.
```

<a id="sym-1670344"></a>

## boost::interprocess::ipcdetail::managed_open_or_create_impl::get_user_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_open_or_create_impl.hpp, строка 231 · function

```
std::size_t boost::interprocess::ipcdetail::managed_open_or_create_impl::get_user_size() const
```

AST · строки 231–232

```
232 Возвращает m_mapped_region.get_size() - ManagedOpenOrCreateUserOffset
```

<a id="sym-1670345"></a>

## boost::interprocess::ipcdetail::managed_open_or_create_impl::get_user_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_open_or_create_impl.hpp, строка 234 · function

```
void * boost::interprocess::ipcdetail::managed_open_or_create_impl::get_user_address() const
```

AST · строки 234–235

```
235 Возвращает static_cast<char*>(m_mapped_region.get_address()) + ManagedOpenOrCreateUserOffset
```

<a id="sym-1670346"></a>

## boost::interprocess::ipcdetail::managed_open_or_create_impl::get_real_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_open_or_create_impl.hpp, строка 237 · function

```
std::size_t boost::interprocess::ipcdetail::managed_open_or_create_impl::get_real_size() const
```

Возвращает результат m_mapped_region.get_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–238

```
238 Возвращает m_mapped_region.get_size()
```

<a id="sym-1670347"></a>

## boost::interprocess::ipcdetail::managed_open_or_create_impl::get_real_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_open_or_create_impl.hpp, строка 240 · function

```
void * boost::interprocess::ipcdetail::managed_open_or_create_impl::get_real_address() const
```

Возвращает результат m_mapped_region.get_address без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–241

```
241 Возвращает m_mapped_region.get_address()
```

<a id="sym-1670348"></a>

## boost::interprocess::ipcdetail::managed_open_or_create_impl::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_open_or_create_impl.hpp, строка 243 · function

```
void boost::interprocess::ipcdetail::managed_open_or_create_impl::swap(managed_open_or_create_impl & other)
```

Передаёт управление this->m_mapped_region.swap с аргументами other.m_mapped_region. Сам вызов записан как отдельная инструкция.

AST · строки 243–246

```
245 Вызывает this->m_mapped_region.swap(other.m_mapped_region)
```

<a id="sym-1670349"></a>

## boost::interprocess::ipcdetail::managed_open_or_create_impl::flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_open_or_create_impl.hpp, строка 248 · function

```
bool boost::interprocess::ipcdetail::managed_open_or_create_impl::flush()
```

Возвращает результат m_mapped_region.flush без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 248–249

```
249 Возвращает m_mapped_region.flush()
```

<a id="sym-1670350"></a>

## boost::interprocess::ipcdetail::managed_open_or_create_impl::get_mapped_region

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_open_or_create_impl.hpp, строка 251 · function

```
const mapped_region & boost::interprocess::ipcdetail::managed_open_or_create_impl::get_mapped_region() const
```

Границы Ctags · строки 251–252

```
252 Возвращает m_mapped_region
```

<a id="sym-1670351"></a>

## boost::interprocess::ipcdetail::managed_open_or_create_impl::get_device

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_open_or_create_impl.hpp, строка 254 · function

```
DeviceAbstraction & boost::interprocess::ipcdetail::managed_open_or_create_impl::get_device()
```

Возвращает результат this->DevHolder::get_device без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 254–255

```
255 Возвращает this->DevHolder::get_device()
```

<a id="sym-1670352"></a>

## boost::interprocess::ipcdetail::managed_open_or_create_impl::get_device

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_open_or_create_impl.hpp, строка 257 · function

```
const DeviceAbstraction & boost::interprocess::ipcdetail::managed_open_or_create_impl::get_device() const
```

Возвращает результат this->DevHolder::get_device без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 257–258

```
258 Возвращает this->DevHolder::get_device()
```

<a id="sym-1670353"></a>

## boost::interprocess::ipcdetail::managed_open_or_create_impl::truncate_device

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_open_or_create_impl.hpp, строка 264 · function

```
void boost::interprocess::ipcdetail::managed_open_or_create_impl::truncate_device(DeviceAbstraction &,offset_t,false_)
```

AST · строки 264–265

```
265 Пустое тело функции.
```

<a id="sym-1670354"></a>

## boost::interprocess::ipcdetail::managed_open_or_create_impl::truncate_device

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_open_or_create_impl.hpp, строка 268 · function

```
void boost::interprocess::ipcdetail::managed_open_or_create_impl::truncate_device(DeviceAbstraction & dev,offset_t size,true_)
```

Передаёт управление dev.truncate с аргументами size. Сам вызов записан как отдельная инструкция.

AST · строки 268–269

```
269 Вызывает dev.truncate(size)
```

<a id="sym-1670355"></a>

## boost::interprocess::ipcdetail::managed_open_or_create_impl::check_offset_t_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_open_or_create_impl.hpp, строка 273 · function

```
bool boost::interprocess::ipcdetail::managed_open_or_create_impl::check_offset_t_size(std::size_t,false_)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 273–274

```
274 Возвращает true
```

<a id="sym-1670356"></a>

## boost::interprocess::ipcdetail::managed_open_or_create_impl::check_offset_t_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_open_or_create_impl.hpp, строка 277 · function

```
bool boost::interprocess::ipcdetail::managed_open_or_create_impl::check_offset_t_size(std::size_t size,true_)
```

AST · строки 277–278

```
278 Возвращает size == std::size_t(offset_t(size))
```

<a id="sym-1670357"></a>

## boost::interprocess::ipcdetail::managed_open_or_create_impl::create_device

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_open_or_create_impl.hpp, строка 282 · function

```
void boost::interprocess::ipcdetail::managed_open_or_create_impl::create_device(DeviceAbstraction & dev,const DeviceId & id,std::size_t size,const permissions & perm,false_)
```

AST · строки 282–286

```
284 Объявляет — DeviceAbstraction tmp(create_only, id, read_write, size, perm);
285 Вызывает tmp.swap(dev)
```

<a id="sym-1670358"></a>

## boost::interprocess::ipcdetail::managed_open_or_create_impl::create_device

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_open_or_create_impl.hpp, строка 289 · function

```
void boost::interprocess::ipcdetail::managed_open_or_create_impl::create_device(DeviceAbstraction & dev,const DeviceId & id,std::size_t,const permissions & perm,true_)
```

AST · строки 289–293

```
291 Объявляет — DeviceAbstraction tmp(create_only, id, read_write, perm);
292 Вызывает tmp.swap(dev)
```

<a id="sym-1670359"></a>

## boost::interprocess::ipcdetail::managed_open_or_create_impl::do_create_else_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_open_or_create_impl.hpp, строка 296 · function

```
bool boost::interprocess::ipcdetail::managed_open_or_create_impl::do_create_else_open(DeviceAbstraction & dev,const DeviceId & id,std::size_t size,const permissions & perm)
```

AST с фрагментами · строки 296–348

```
307 Объявляет — spin_wait swait;
308 Объявляет — unsigned tries = 0;
309 Цикл с условием — while(1)
310   Операция — BOOST_INTERPROCESS_TRY{ create_device<FileBased>(dev, id, size, perm, file_like_t())
312   Возвращает true
314 Вложенное определение — BOOST_INTERPROCESS_CATCH(interprocess_exception &ex){
342 Вложенное определение — BOOST_INTERPROCESS_CATCH(...){
344 Объявляет — BOOST_INTERPROCESS_CATCH_END swait.yield();
```

<a id="sym-1670360"></a>

## boost::interprocess::ipcdetail::managed_open_or_create_impl::do_map_after_create

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_open_or_create_impl.hpp, строка 351 · function

```
void boost::interprocess::ipcdetail::managed_open_or_create_impl::do_map_after_create(DeviceAbstraction & dev,mapped_region & final_region,std::size_t size,const void * addr,ConstructFunc construct_func)
```

AST с фрагментами · строки 351–393

```
355 Операция — BOOST_INTERPROCESS_TRY{ //If this throws, we are lost truncate_device<FileBased>(dev, static_cast<offset_t>(size), file_like_t())
360 Объявляет — mapped_region region(dev, read_write, 0, 0, addr);
361 Объявляет — boost::uint32_t *patomic_word = 0;
362 Записывает в patomic_word значение static_cast<boost::uint32_t*>(region.get_address())
363 Объявляет — boost::uint32_t previous = atomic_cas32(patomic_word, InitializingSegment, UninitializedSegment);
365 Если (previous == UninitializedSegment)
366   Операция — BOOST_INTERPROCESS_TRY{ construct_func( static_cast<char*>(region.get_address()) + ManagedOpenOrCreateUserOffset , size - ManagedOpenOrCreateUserOffset, true)
370   Вызывает final_region.swap(region)
372 Вложенное определение — BOOST_INTERPROCESS_CATCH(...){
375 Объявляет — BOOST_INTERPROCESS_CATCH_END atomic_write32(patomic_word, InitializedSegment);
```

<a id="sym-1670361"></a>

## boost::interprocess::ipcdetail::managed_open_or_create_impl::do_map_after_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_open_or_create_impl.hpp, строка 396 · function

```
void boost::interprocess::ipcdetail::managed_open_or_create_impl::do_map_after_open(DeviceAbstraction & dev,mapped_region & final_region,const void * addr,ConstructFunc construct_func,bool ronly,bool cow)
```

AST · строки 396–467

```
401 Объявляет — const usduration TimeoutSec(usduration_from_seconds(MaxInitializeTimeSec));
403 Если (FileBased)
404   Объявляет — offset_t filesize = 0;
405   Объявляет — spin_wait swait;
409   Объявляет — ustime ustime_start = microsec_clock<ustime>::universal_time();
411   Цикл с условием — while(1)
412     Если (!get_file_size(file_handle_from_mapping_handle(dev.get_mapping_handle()), filesize))
413       Объявляет — error_info err = system_error_code();
414       Выбрасывает исключение — throw interprocess_exception(err);
416     Если (filesize != 0)
417       Выходит из ближайшего цикла или switch — break;
418     Иначе
421       Объявляет — const usduration elapsed(microsec_clock<ustime>::universal_time() - ustime_start);
422       Если (elapsed > TimeoutSec)
423         Выбрасывает исключение — throw interprocess_exception(error_info(corrupted_error));
425       Вызывает swait.yield()
429   Если (filesize == 1)
430     Выбрасывает исключение — throw interprocess_exception(error_info(corrupted_error));
434 Объявляет — mapped_region region(dev, ronly ? read_only : (cow ? copy_on_write : read_write), 0, 0, addr);
436 Объявляет — boost::uint32_t *patomic_word = static_cast<boost::uint32_t*>(region.get_address());
437 Объявляет — boost::uint32_t value = atomic_read32(patomic_word);
439 Если (value != InitializedSegment)
440   Объявляет — ustime ustime_start = microsec_clock<ustime>::universal_time();
441   Объявляет — spin_wait swait;
442   Цикл с условием — while ((value = atomic_read32(patomic_word)) != InitializedSegment)
443     Если (value == CorruptedSegment)
444       Выбрасывает исключение — throw interprocess_exception(error_info(corrupted_error));
448     Объявляет — const usduration elapsed(microsec_clock<ustime>::universal_time() - ustime_start);
449     Если (elapsed > TimeoutSec)
450       Выбрасывает исключение — throw interprocess_exception(error_info(corrupted_error));
452     Вызывает swait.yield()
456   Объявляет — mapped_region null_map;
457   Вызывает region.swap(null_map)
459   Объявляет — mapped_region final_size_map(dev, ronly ? read_only : (cow ? copy_on_write : read_write), 0, 0, addr);
460   Вызывает final_size_map.swap(region)
462 Вызывает construct_func( static_cast<char*>(region.get_address()) + ManagedOpenOrCreateUserOffset , region.get_size() - ManagedOpenOrCreateUserOffset , false)
466 Вызывает final_region.swap(region)
```

<a id="sym-1670362"></a>

## boost::interprocess::ipcdetail::managed_open_or_create_impl::priv_open_or_create

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_open_or_create_impl.hpp, строка 470 · function

```
void boost::interprocess::ipcdetail::managed_open_or_create_impl::priv_open_or_create(create_enum_t type,const DeviceId & id,std::size_t size,mode_t mode,const void * addr,const permissions & perm,ConstructFunc construct_func)
```

AST · строки 470–521

```
478 Если (type != DoOpen)
480   Объявляет — const std::size_t func_min_size = construct_func.get_min_size();
481   Если ( (std::size_t(-1) - ManagedOpenOrCreateUserOffset) < func_min_size || size < (func_min_size + ManagedOpenOrCreateUserOffset) )
483     Выбрасывает исключение — throw interprocess_exception(error_info(size_error));
486   Если (!check_offset_t_size<FileBased>(size, file_like_t()))
487     Выбрасывает исключение — throw interprocess_exception(error_info(size_error));
492 Объявляет — DeviceAbstraction dev;
493 Операция — (void)mode
494 Объявляет — bool created = false;
495 Объявляет — bool ronly = false;
496 Объявляет — bool cow = false;
497 Если (type == DoOpen)
498   Объявляет — DeviceAbstraction tmp(open_only, id, mode == read_write ? read_write : read_only);
499   Вызывает tmp.swap(dev)
500   Записывает в ronly значение mode == read_only
501   Записывает в cow значение mode == copy_on_write
503 Иначе
503   Если (type == DoCreate)
504     Вызывает create_device<FileBased>(dev, id, size, perm, file_like_t())
505     Записывает в created значение true
507   Иначе
508     Записывает в created значение this->do_create_else_open(dev, id, size, perm)
511 Если (created)
512   Вызывает this->do_map_after_create(dev, m_mapped_region, size, addr, construct_func)
514 Иначе
515   Вызывает this->do_map_after_open(dev, m_mapped_region, addr, construct_func, ronly, cow)
518 Если (StoreDevice)
519   Записывает в this->DevHolder::get_device() значение boost::move(dev)
```

<a id="sym-1670363"></a>

## boost::interprocess::ipcdetail::managed_open_or_create_impl::priv_map_anonymous

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_open_or_create_impl.hpp, строка 524 · function

```
void boost::interprocess::ipcdetail::managed_open_or_create_impl::priv_map_anonymous(std::size_t size,void * addr,ConstructFunc construct_func)
```

AST с фрагментами · строки 524–552

```
529 Объявляет — mapped_region region = anonymous_shared_memory(size, addr);
531 Объявляет — boost::uint32_t *patomic_word = 0;
532 Записывает в patomic_word значение static_cast<boost::uint32_t*>(region.get_address())
533 Объявляет — boost::uint32_t previous = atomic_cas32(patomic_word, InitializingSegment, UninitializedSegment);
535 Если (previous == UninitializedSegment)
536   Операция — BOOST_INTERPROCESS_TRY{ construct_func( static_cast<char*>(region.get_address()) + ManagedOpenOrCreateUserOffset , size - ManagedOpenOrCreateUserOffset, true)
540   Вызывает m_mapped_region.swap(region)
542 Вложенное определение — BOOST_INTERPROCESS_CATCH(...){
545 Объявляет — BOOST_INTERPROCESS_CATCH_END atomic_write32(patomic_word, InitializedSegment);
```

<a id="sym-1670364"></a>

## boost::interprocess::ipcdetail::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_open_or_create_impl.hpp, строка 554 · function

```
void boost::interprocess::ipcdetail::swap(managed_open_or_create_impl & left,managed_open_or_create_impl & right)
```

Передаёт управление left.swap с аргументами right. Сам вызов записан как отдельная инструкция.

AST · строки 554–557

```
556 Вызывает left.swap(right)
```

<a id="sym-1670365"></a>

## boost::interprocess::ipcdetail::managed_open_or_create_impl::dont_close_on_destruction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/managed_open_or_create_impl.hpp, строка 561 · function

```
void boost::interprocess::ipcdetail::managed_open_or_create_impl::dont_close_on_destruction()
```

Передаёт управление interprocess_tester::dont_close_on_destruction с аргументами m_mapped_region. Сам вызов записан как отдельная инструкция.

AST · строки 561–562

```
562 Вызывает interprocess_tester::dont_close_on_destruction(m_mapped_region)
```

<a id="sym-1670366"></a>

## boost::interprocess::ipcdetail::gcd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/math_functions.hpp, строка 43 · function

```
Integer boost::interprocess::ipcdetail::gcd(Integer A,Integer B)
```

AST · строки 43–53

```
45 Тело цикла — do
47   Объявляет — const Integer tmp(B);
48   Записывает в B значение A % B
49   Записывает в A значение tmp
45 Условие продолжения — (B != 0)
52 Возвращает A
```

<a id="sym-1670367"></a>

## boost::interprocess::ipcdetail::lcm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/math_functions.hpp, строка 62 · function

```
Integer boost::interprocess::ipcdetail::lcm(const Integer & A,const Integer & B)
```

AST · строки 62–68

```
64 Объявляет — Integer ret = A;
65 Обновляет ret операцией /= с gcd(A, B)
66 Обновляет ret операцией *= с B
67 Возвращает ret
```

<a id="sym-1670368"></a>

## boost::interprocess::ipcdetail::log2_ceil

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/math_functions.hpp, строка 71 · function

```
Integer boost::interprocess::ipcdetail::log2_ceil(const Integer & A)
```

AST · строки 71–81

```
73 Объявляет — Integer i = 0;
74 Объявляет — Integer power_of_2 = 1;
76 Цикл с условием — while(power_of_2 < A)
77   Обновляет power_of_2 операцией <<= с 1
78   Операция — ++i
80 Возвращает i
```

<a id="sym-1670369"></a>

## boost::interprocess::ipcdetail::upper_power_of_2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/math_functions.hpp, строка 84 · function

```
Integer boost::interprocess::ipcdetail::upper_power_of_2(const Integer & A)
```

AST · строки 84–92

```
86 Объявляет — Integer power_of_2 = 1;
88 Цикл с условием — while(power_of_2 < A)
89   Обновляет power_of_2 операцией <<= с 1
91 Возвращает power_of_2
```

<a id="sym-1670370"></a>

## boost::interprocess::ipcdetail::floor_log2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/math_functions.hpp, строка 96 · function

```
std::size_t boost::interprocess::ipcdetail::floor_log2(std::size_t x)
```

AST · строки 96–112

```
98 Объявляет — const std::size_t Bits = sizeof(std::size_t)*CHAR_BIT;
99 Объявляет — const bool Size_t_Bits_Power_2= !(Bits & (Bits-1));
100 Вызывает BOOST_INTERPROCESS_STATIC_ASSERT(((Size_t_Bits_Power_2)== true))
102 Объявляет — std::size_t n = x;
103 Объявляет — std::size_t log2 = 0;
105 Цикл — for(std::size_t shift = Bits >> 1; shift; shift >>= 1)
106   Объявляет — std::size_t tmp = n >> shift;
107   Если (tmp)
108     Операция — log2 += shift, n = tmp
111 Возвращает log2
```

<a id="sym-1670371"></a>

## boost::interprocess::max_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/min_max.hpp, строка 31 · function

```
const T & boost::interprocess::max_value(const T & a,const T & b)
```

Границы Ctags · строки 31–32

```
32 Возвращает a > b ? a : b
```

<a id="sym-1670372"></a>

## boost::interprocess::min_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/min_max.hpp, строка 35 · function

```
const T & boost::interprocess::min_value(const T & a,const T & b)
```

Границы Ctags · строки 35–36

```
36 Возвращает a < b ? a : b
```

<a id="sym-1670373"></a>

## boost::interprocess::ipcdetail::named_construct_placement_destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/named_proxy.hpp, строка 46 · function

```
void boost::interprocess::ipcdetail::named_construct_placement_destroy(void * mem,std::size_t num)
```

AST · строки 46–51

```
48 Объявляет — T* memory = static_cast<T*>(mem);
49 Цикл — for(std::size_t destroyed = 0; destroyed < num; ++destroyed)
50   Вызывает (memory++)->~T()
```

<a id="sym-1670374"></a>

## boost::interprocess::ipcdetail::CtorArgN::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/named_proxy.hpp, строка 64 · function

```
self_t & boost::interprocess::ipcdetail::CtorArgN::operator ++()
```

Границы Ctags · строки 64–68

```
66 Вызывает this->do_increment(IsIterator(), index_tuple_t())
67 Возвращает *this
```

<a id="sym-1670375"></a>

## boost::interprocess::ipcdetail::CtorArgN::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/named_proxy.hpp, строка 70 · function

```
self_t boost::interprocess::ipcdetail::CtorArgN::operator ++(int)
```

AST · строки 70–70

```
70 Возвращает ++*this
70 Операция — *this
```

<a id="sym-1670376"></a>

## boost::interprocess::ipcdetail::CtorArgN::CtorArgN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/named_proxy.hpp, строка 72 · function

```
boost::interprocess::ipcdetail::CtorArgN::CtorArgN(Args &&...args)
```

AST · строки 72–74

```
73 Инициализирует — : args_(args...)
74 Пустое тело функции.
```

<a id="sym-1670377"></a>

## boost::interprocess::ipcdetail::CtorArgN::construct_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/named_proxy.hpp, строка 76 · function

```
void boost::interprocess::ipcdetail::CtorArgN::construct_n(void * mem,std::size_t num)
```

AST с фрагментами · строки 76–90

```
78 Объявляет — std::size_t constructed = 0;
79 Операция — BOOST_INTERPROCESS_TRY{ T* memory = static_cast<T*>(mem)
81 Цикл — for(constructed = 0; constructed < num; ++constructed)
82   Вызывает this->construct(memory++, IsIterator(), index_tuple_t())
83   Вызывает this->do_increment(IsIterator(), index_tuple_t())
```

<a id="sym-1670378"></a>

## boost::interprocess::ipcdetail::CtorArgN::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/named_proxy.hpp, строка 94 · function

```
void boost::interprocess::ipcdetail::CtorArgN::construct(void * mem,true_,const index_tuple<IdxPack...> &)
```

AST · строки 94–95

```
95 Операция — ::new((void*)mem, boost_container_new_t())T(*boost::forward<Args>((get<IdxPack>)(args_))...)
```

<a id="sym-1670379"></a>

## boost::interprocess::ipcdetail::CtorArgN::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/named_proxy.hpp, строка 98 · function

```
void boost::interprocess::ipcdetail::CtorArgN::construct(void * mem,false_,const index_tuple<IdxPack...> &)
```

AST · строки 98–99

```
99 Операция — ::new((void*)mem, boost_container_new_t())T(boost::forward<Args>((get<IdxPack>)(args_))...)
```

<a id="sym-1670380"></a>

## boost::interprocess::ipcdetail::CtorArgN::do_increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/named_proxy.hpp, строка 102 · function

```
void boost::interprocess::ipcdetail::CtorArgN::do_increment(true_,const index_tuple<IdxPack...> &)
```

AST · строки 102–105

```
104 Вызывает this->expansion_helper(++(get<IdxPack>)(args_)...)
```

<a id="sym-1670381"></a>

## boost::interprocess::ipcdetail::CtorArgN::expansion_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/named_proxy.hpp, строка 108 · function

```
void boost::interprocess::ipcdetail::CtorArgN::expansion_helper(ExpansionArgs &&...)
```

AST · строки 108–109

```
109 Пустое тело функции.
```

<a id="sym-1670382"></a>

## boost::interprocess::ipcdetail::CtorArgN::do_increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/named_proxy.hpp, строка 112 · function

```
void boost::interprocess::ipcdetail::CtorArgN::do_increment(false_,const index_tuple<IdxPack...> &)
```

AST · строки 112–113

```
113 Пустое тело функции.
```

<a id="sym-1670383"></a>

## boost::interprocess::ipcdetail::named_proxy::named_proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/named_proxy.hpp, строка 135 · function

```
boost::interprocess::ipcdetail::named_proxy::named_proxy(SegmentManager * mngr,const char_type * name,bool find,bool dothrow)
```

AST · строки 135–138

```
136 Инициализирует — : mp_name(name), mp_mngr(mngr), m_num(1) , m_find(find), m_dothrow(dothrow)
138 Пустое тело функции.
```

<a id="sym-1670384"></a>

## boost::interprocess::ipcdetail::named_proxy::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/named_proxy.hpp, строка 141 · function

```
T * boost::interprocess::ipcdetail::named_proxy::operator ()(Args &&...args) const
```

AST · строки 141–146

```
143 Объявляет — CtorArgN<T, is_iterator, Args...> &&ctor_obj = CtorArgN<T, is_iterator, Args...> (boost::forward<Args>(args)...);
145 Возвращает mp_mngr->generic_construct(ctor_obj, mp_name, m_num, m_find, m_dothrow)
```

<a id="sym-1670385"></a>

## boost::interprocess::ipcdetail::named_proxy::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/named_proxy.hpp, строка 149 · function

```
const named_proxy & boost::interprocess::ipcdetail::named_proxy::operator [](std::size_t num) const
```

Границы Ctags · строки 149–150

```
150 Обновляет m_num операцией *= с num
150 Возвращает *this
```

<a id="sym-1670386"></a>

## boost::interprocess::ipcdetail::named_proxy::named_proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/named_proxy.hpp, строка 245 · function

```
boost::interprocess::ipcdetail::named_proxy::named_proxy(SegmentManager * mngr,const char_type * name,bool find,bool dothrow)
```

AST · строки 245–248

```
246 Инициализирует — : mp_name(name), mp_mngr(mngr), m_num(1) , m_find(find), m_dothrow(dothrow)
248 Пустое тело функции.
```

<a id="sym-1670387"></a>

## boost::interprocess::ipcdetail::named_proxy::BOOST_MOVE_ITERATE_0TO9

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/named_proxy.hpp, строка 263 · function

```
boost::interprocess::ipcdetail::named_proxy::BOOST_MOVE_ITERATE_0TO9(BOOST_INTERPROCESS_NAMED_PROXY_CALL_OPERATOR) const
```

Границы Ctags · строки 263–285

```
285 Обновляет m_num операцией *= с num
285 Возвращает *this
```

<a id="sym-1670388"></a>

## boost::interprocess::nothrow::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/nothrow.hpp, строка 32 · function

```
const std::nothrow_t & boost::interprocess::nothrow::get()
```

Границы Ctags · строки 32–32

```
32 Возвращает *pnothrow
```

<a id="sym-1670389"></a>

## boost::interprocess::ipcdetail::mapping_handle_from_file_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_file_functions.hpp, строка 83 · function

```
mapping_handle_t boost::interprocess::ipcdetail::mapping_handle_from_file_handle(file_handle_t hnd)
```

AST · строки 83–89

```
85 Объявляет — mapping_handle_t ret;
86 Записывает в ret.handle значение hnd
87 Записывает в ret.is_shm значение false
88 Возвращает ret
```

<a id="sym-1670390"></a>

## boost::interprocess::ipcdetail::mapping_handle_from_shm_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_file_functions.hpp, строка 91 · function

```
mapping_handle_t boost::interprocess::ipcdetail::mapping_handle_from_shm_handle(file_handle_t hnd)
```

AST · строки 91–97

```
93 Объявляет — mapping_handle_t ret;
94 Записывает в ret.handle значение hnd
95 Записывает в ret.is_shm значение true
96 Возвращает ret
```

<a id="sym-1670391"></a>

## boost::interprocess::ipcdetail::file_handle_from_mapping_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_file_functions.hpp, строка 99 · function

```
file_handle_t boost::interprocess::ipcdetail::file_handle_from_mapping_handle(mapping_handle_t hnd)
```

AST · строки 99–100

```
100 Возвращает hnd.handle
```

<a id="sym-1670392"></a>

## boost::interprocess::ipcdetail::create_directory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_file_functions.hpp, строка 103 · function

```
bool boost::interprocess::ipcdetail::create_directory(const CharT * path)
```

Возвращает результат winapi::create_directory с аргументами path. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–104

```
104 Возвращает winapi::create_directory(path)
```

<a id="sym-1670393"></a>

## boost::interprocess::ipcdetail::open_or_create_directory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_file_functions.hpp, строка 107 · function

```
bool boost::interprocess::ipcdetail::open_or_create_directory(const CharT * path)
```

AST · строки 107–112

```
110 Возвращает create_directory(path) || error_info(system_error_code()).get_error_code() == already_exists_error
```

<a id="sym-1670394"></a>

## boost::interprocess::ipcdetail::open_or_create_shared_directory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_file_functions.hpp, строка 115 · function

```
bool boost::interprocess::ipcdetail::open_or_create_shared_directory(const CharT * path)
```

Возвращает результат open_or_create_directory с аргументами path. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает open_or_create_directory(path)
```

<a id="sym-1670395"></a>

## boost::interprocess::ipcdetail::remove_directory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_file_functions.hpp, строка 121 · function

```
bool boost::interprocess::ipcdetail::remove_directory(const CharT * path)
```

Возвращает результат winapi::remove_directory с аргументами path. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–122

```
122 Возвращает winapi::remove_directory(path)
```

<a id="sym-1670396"></a>

## boost::interprocess::ipcdetail::get_temporary_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_file_functions.hpp, строка 124 · function

```
bool boost::interprocess::ipcdetail::get_temporary_path(char * buffer,std::size_t buf_len,std::size_t & required_len)
```

AST · строки 124–139

```
126 Записывает в required_len значение 0
129 Объявляет — unsigned long ulbuflen = static_cast<unsigned long>(buf_len);
130 Если (buf_len != ulbuflen)
131   Возвращает false
133 Записывает в required_len значение winapi::get_temp_path(ulbuflen, buffer)
134 Объявляет — const bool ret = required_len && (buf_len > required_len);
135 Если (ret && buffer[required_len-1] == '\\')
136   Записывает в buffer[required_len-1] значение '\0'
138 Возвращает ret
```

<a id="sym-1670397"></a>

## boost::interprocess::ipcdetail::get_temporary_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_file_functions.hpp, строка 141 · function

```
bool boost::interprocess::ipcdetail::get_temporary_path(wchar_t * buffer,std::size_t buf_len,std::size_t & required_len)
```

AST · строки 141–156

```
143 Записывает в required_len значение 0
146 Объявляет — unsigned long ulbuflen = static_cast<unsigned long>(buf_len);
147 Если (buf_len != ulbuflen)
148   Возвращает false
150 Записывает в required_len значение winapi::get_temp_path(ulbuflen, buffer)
151 Объявляет — const bool ret = !(buf_len < required_len);
152 Если (ret && buffer[required_len-1] == L'\\')
153   Записывает в buffer[required_len-1] значение L'\0'
155 Возвращает ret
```

<a id="sym-1670398"></a>

## boost::interprocess::ipcdetail::create_new_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_file_functions.hpp, строка 159 · function

```
file_handle_t boost::interprocess::ipcdetail::create_new_file(const CharT * name,mode_t mode,const permissions & perm=permissions (),bool temporary=false)
```

AST · строки 159–166

```
162 Объявляет — unsigned long attr = temporary ? winapi::file_attribute_temporary : 0;
163 Возвращает winapi::create_file ( name, (unsigned int)mode, winapi::create_new, attr , (winapi::interprocess_security_attributes*)perm.get_permissions())
```

<a id="sym-1670399"></a>

## boost::interprocess::ipcdetail::create_or_open_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_file_functions.hpp, строка 169 · function

```
file_handle_t boost::interprocess::ipcdetail::create_or_open_file(const CharT * name,mode_t mode,const permissions & perm=permissions (),bool temporary=false)
```

AST · строки 169–176

```
172 Объявляет — unsigned long attr = temporary ? winapi::file_attribute_temporary : 0;
173 Возвращает winapi::create_file ( name, (unsigned int)mode, winapi::open_always, attr , (winapi::interprocess_security_attributes*)perm.get_permissions())
```

<a id="sym-1670400"></a>

## boost::interprocess::ipcdetail::open_existing_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_file_functions.hpp, строка 179 · function

```
file_handle_t boost::interprocess::ipcdetail::open_existing_file(const CharT * name,mode_t mode,bool temporary=false)
```

AST · строки 179–185

```
182 Объявляет — unsigned long attr = temporary ? winapi::file_attribute_temporary : 0;
183 Возвращает winapi::create_file (name, (unsigned int)mode, winapi::open_existing, attr, 0)
```

<a id="sym-1670401"></a>

## boost::interprocess::ipcdetail::delete_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_file_functions.hpp, строка 187 · function

```
bool boost::interprocess::ipcdetail::delete_file(const char * name)
```

Возвращает результат winapi::unlink_file с аргументами name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–188

```
188 Возвращает winapi::unlink_file(name)
```

<a id="sym-1670402"></a>

## boost::interprocess::ipcdetail::delete_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_file_functions.hpp, строка 190 · function

```
bool boost::interprocess::ipcdetail::delete_file(const wchar_t * name)
```

Возвращает результат winapi::unlink_file с аргументами name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–191

```
191 Возвращает winapi::unlink_file(name)
```

<a id="sym-1670403"></a>

## boost::interprocess::ipcdetail::truncate_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_file_functions.hpp, строка 193 · function

```
bool boost::interprocess::ipcdetail::truncate_file(file_handle_t hnd,std::size_t size)
```

AST · строки 193–236

```
195 Объявляет — offset_t filesize;
196 Если (!winapi::get_file_size(hnd, filesize))
197   Возвращает false
199 Операция — typedef ::boost::move_detail::make_unsigned<offset_t>::type uoffset_t;
200 Объявляет — const uoffset_t max_filesize = uoffset_t(-1)/2u;
201 Объявляет — const uoffset_t uoff_size = uoffset_t(size);
203 Если (uoff_size > max_filesize)
204   Вызывает winapi::set_last_error(winapi::error_file_too_large)
205   Возвращает false
208 Если (offset_t(size) > filesize)
209   Если (!winapi::set_file_pointer(hnd, filesize, 0, winapi::file_begin))
210     Возвращает false
214   Цикл — for(std::size_t remaining = size - std::size_t(filesize), write_size = 0 ;remaining > 0 ;remaining -= write_size)
217     Объявляет — const std::size_t DataSize = 512;
218     Объявляет — static char data [DataSize];
219     Записывает в write_size значение DataSize < remaining ? DataSize : remaining
220     Объявляет — unsigned long written;
221     Вызывает winapi::write_file(hnd, data, (unsigned long)write_size, &written, 0)
222     Если (written != write_size)
223       Возвращает false
227 Иначе
228   Если (!winapi::set_file_pointer(hnd, static_cast<unsigned long>(size), 0, winapi::file_begin))
229     Возвращает false
231   Если (!winapi::set_end_of_file(hnd))
232     Возвращает false
235 Возвращает true
```

<a id="sym-1670404"></a>

## boost::interprocess::ipcdetail::get_file_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_file_functions.hpp, строка 238 · function

```
bool boost::interprocess::ipcdetail::get_file_size(file_handle_t hnd,offset_t & size)
```

Возвращает результат winapi::get_file_size с аргументами hnd, size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–239

```
239 Возвращает winapi::get_file_size(hnd, size)
```

<a id="sym-1670405"></a>

## boost::interprocess::ipcdetail::set_file_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_file_functions.hpp, строка 241 · function

```
bool boost::interprocess::ipcdetail::set_file_pointer(file_handle_t hnd,offset_t off,file_pos_t pos)
```

AST · строки 241–242

```
242 Возвращает winapi::set_file_pointer(hnd, off, 0, (unsigned long) pos)
```

<a id="sym-1670406"></a>

## boost::interprocess::ipcdetail::get_file_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_file_functions.hpp, строка 244 · function

```
bool boost::interprocess::ipcdetail::get_file_pointer(file_handle_t hnd,offset_t & off)
```

Возвращает результат winapi::set_file_pointer с аргументами hnd, 0, &off, winapi::file_current. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–245

```
245 Возвращает winapi::set_file_pointer(hnd, 0, &off, winapi::file_current)
```

<a id="sym-1670407"></a>

## boost::interprocess::ipcdetail::write_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_file_functions.hpp, строка 247 · function

```
bool boost::interprocess::ipcdetail::write_file(file_handle_t hnd,const void * data,std::size_t numdata)
```

AST · строки 247–251

```
249 Объявляет — unsigned long written;
250 Возвращает 0 != winapi::write_file(hnd, data, (unsigned long)numdata, &written, 0)
```

<a id="sym-1670408"></a>

## boost::interprocess::ipcdetail::invalid_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_file_functions.hpp, строка 253 · function

```
file_handle_t boost::interprocess::ipcdetail::invalid_file()
```

AST · строки 253–254

```
254 Возвращает winapi::invalid_handle_value
```

<a id="sym-1670409"></a>

## boost::interprocess::ipcdetail::close_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_file_functions.hpp, строка 256 · function

```
bool boost::interprocess::ipcdetail::close_file(file_handle_t hnd)
```

AST · строки 256–257

```
257 Возвращает 0 != winapi::close_handle(hnd)
```

<a id="sym-1670410"></a>

## boost::interprocess::ipcdetail::acquire_file_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_file_functions.hpp, строка 259 · function

```
bool boost::interprocess::ipcdetail::acquire_file_lock(file_handle_t hnd)
```

AST · строки 259–267

```
261 Объявляет — static winapi::interprocess_overlapped overlapped;
262 Объявляет — const unsigned long len = ((unsigned long)-1);
265 Возвращает winapi::lock_file_ex (hnd, winapi::lockfile_exclusive_lock, 0, len, len, &overlapped)
```

<a id="sym-1670411"></a>

## boost::interprocess::ipcdetail::try_acquire_file_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_file_functions.hpp, строка 269 · function

```
bool boost::interprocess::ipcdetail::try_acquire_file_lock(file_handle_t hnd,bool & acquired)
```

AST · строки 269–283

```
271 Объявляет — const unsigned long len = ((unsigned long)-1);
272 Объявляет — winapi::interprocess_overlapped overlapped;
273 Вызывает std::memset(&overlapped, 0, sizeof(overlapped))
274 Если (!winapi::lock_file_ex (hnd, winapi::lockfile_exclusive_lock | winapi::lockfile_fail_immediately, 0, len, len, &overlapped))
277   Возвращает winapi::get_last_error() == winapi::error_lock_violation ? acquired = false, true : false
281 Записывает в acquired значение true
282 Возвращает true
```

<a id="sym-1670412"></a>

## boost::interprocess::ipcdetail::release_file_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_file_functions.hpp, строка 285 · function

```
bool boost::interprocess::ipcdetail::release_file_lock(file_handle_t hnd)
```

AST · строки 285–291

```
287 Объявляет — const unsigned long len = ((unsigned long)-1);
288 Объявляет — winapi::interprocess_overlapped overlapped;
289 Вызывает std::memset(&overlapped, 0, sizeof(overlapped))
290 Возвращает winapi::unlock_file_ex(hnd, 0, len, len, &overlapped)
```

<a id="sym-1670413"></a>

## boost::interprocess::ipcdetail::acquire_file_lock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_file_functions.hpp, строка 293 · function

```
bool boost::interprocess::ipcdetail::acquire_file_lock_sharable(file_handle_t hnd)
```

AST · строки 293–299

```
295 Объявляет — const unsigned long len = ((unsigned long)-1);
296 Объявляет — winapi::interprocess_overlapped overlapped;
297 Вызывает std::memset(&overlapped, 0, sizeof(overlapped))
298 Возвращает winapi::lock_file_ex(hnd, 0, 0, len, len, &overlapped)
```

<a id="sym-1670414"></a>

## boost::interprocess::ipcdetail::try_acquire_file_lock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_file_functions.hpp, строка 301 · function

```
bool boost::interprocess::ipcdetail::try_acquire_file_lock_sharable(file_handle_t hnd,bool & acquired)
```

AST · строки 301–314

```
303 Объявляет — const unsigned long len = ((unsigned long)-1);
304 Объявляет — winapi::interprocess_overlapped overlapped;
305 Вызывает std::memset(&overlapped, 0, sizeof(overlapped))
306 Если (!winapi::lock_file_ex (hnd, winapi::lockfile_fail_immediately, 0, len, len, &overlapped))
308   Возвращает winapi::get_last_error() == winapi::error_lock_violation ? acquired = false, true : false
312 Записывает в acquired значение true
313 Возвращает true
```

<a id="sym-1670415"></a>

## boost::interprocess::ipcdetail::release_file_lock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_file_functions.hpp, строка 316 · function

```
bool boost::interprocess::ipcdetail::release_file_lock_sharable(file_handle_t hnd)
```

Возвращает результат release_file_lock с аргументами hnd. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 316–317

```
317 Возвращает release_file_lock(hnd)
```

<a id="sym-1670416"></a>

## boost::interprocess::ipcdetail::os_file_traits::any_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_file_functions.hpp, строка 325 · function

```
const char * boost::interprocess::ipcdetail::os_file_traits::any_file()
```

AST · строки 325–326

```
326 Возвращает "\\*.*"
```

<a id="sym-1670417"></a>

## boost::interprocess::ipcdetail::os_file_traits::backslash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_file_functions.hpp, строка 328 · function

```
const char * boost::interprocess::ipcdetail::os_file_traits::backslash()
```

AST · строки 328–329

```
329 Возвращает "\\"
```

<a id="sym-1670418"></a>

## boost::interprocess::ipcdetail::os_file_traits::dot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_file_functions.hpp, строка 331 · function

```
char boost::interprocess::ipcdetail::os_file_traits::dot()
```

AST · строки 331–332

```
332 Возвращает '.'
```

<a id="sym-1670419"></a>

## boost::interprocess::ipcdetail::os_file_traits::cmp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_file_functions.hpp, строка 336 · function

```
int boost::interprocess::ipcdetail::os_file_traits::cmp(const char * a,const char * b)
```

Возвращает результат std::strcmp с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 336–337

```
337 Возвращает std::strcmp(a, b)
```

<a id="sym-1670420"></a>

## boost::interprocess::ipcdetail::os_file_traits::any_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_file_functions.hpp, строка 343 · function

```
const wchar_t * boost::interprocess::ipcdetail::os_file_traits::any_file()
```

AST · строки 343–344

```
344 Возвращает L"\\*.*"
```

<a id="sym-1670421"></a>

## boost::interprocess::ipcdetail::os_file_traits::backslash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_file_functions.hpp, строка 346 · function

```
const wchar_t * boost::interprocess::ipcdetail::os_file_traits::backslash()
```

AST · строки 346–347

```
347 Возвращает L"\\"
```

<a id="sym-1670422"></a>

## boost::interprocess::ipcdetail::os_file_traits::dot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_file_functions.hpp, строка 349 · function

```
wchar_t boost::interprocess::ipcdetail::os_file_traits::dot()
```

AST · строки 349–350

```
350 Возвращает L'.'
```

<a id="sym-1670423"></a>

## boost::interprocess::ipcdetail::os_file_traits::cmp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_file_functions.hpp, строка 354 · function

```
int boost::interprocess::ipcdetail::os_file_traits::cmp(const wchar_t * a,const wchar_t * b)
```

Возвращает результат std::wcscmp с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 354–355

```
355 Возвращает std::wcscmp(a, b)
```

<a id="sym-1670424"></a>

## boost::interprocess::ipcdetail::delete_subdirectories_recursive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_file_functions.hpp, строка 359 · function

```
bool boost::interprocess::ipcdetail::delete_subdirectories_recursive(const std::basic_string<CharT> & refcstrRootDirectory,const CharT * dont_delete_this,unsigned int count)
```

AST · строки 359–423

```
362 Объявляет — bool bSubdirectory = false;
364 Объявляет — void * hFile;
365 Объявляет — std::basic_string<CharT> strFilePath;
366 Объявляет — std::basic_string<CharT> strPattern;
367 Операция — typedef os_file_traits<CharT> traits_t;
368 Объявляет — typename traits_t::win32_find_data_t FileInformation;
371 Записывает в strPattern значение refcstrRootDirectory + traits_t::any_file()
372 Записывает в hFile значение winapi::find_first_file(strPattern.c_str(), &FileInformation)
373 Если (hFile != winapi::invalid_handle_value)
374   Тело цикла — do
376     Если (FileInformation.cFileName[0] != traits_t::dot() && !(dont_delete_this && count == 0 && traits_t::cmp(dont_delete_this, FileInformation.cFileName) == 0))
378       Вызывает strFilePath.erase()
379       Записывает в strFilePath значение refcstrRootDirectory + traits_t::backslash() + FileInformation.cFileName
382       Если (FileInformation.dwFileAttributes & winapi::file_attribute_directory)
384         Если (!delete_subdirectories_recursive(strFilePath, dont_delete_this, count+1))
385           Вызывает winapi::find_close(hFile)
386           Возвращает false
390       Иначе
395         Вызывает winapi::unlink_file(strFilePath.c_str())
374   Условие продолжения — (winapi::find_next_file(hFile, &FileInformation) == 1)
402   Вызывает winapi::find_close(hFile)
405   Если (winapi::get_last_error() != winapi::error_no_more_files)
406     Возвращает false
408   Иначе
411     Если (!bSubdirectory && count)
417       Если (winapi::remove_directory(refcstrRootDirectory.c_str()) == 0)
418         Возвращает false
422 Возвращает true
```

<a id="sym-1670425"></a>

## boost::interprocess::ipcdetail::delete_subdirectories

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_file_functions.hpp, строка 427 · function

```
bool boost::interprocess::ipcdetail::delete_subdirectories(const std::basic_string<CharT> & refcstrRootDirectory,const CharT * dont_delete_this)
```

Возвращает результат delete_subdirectories_recursive с аргументами refcstrRootDirectory, dont_delete_this, 0u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 427–430

```
429 Возвращает delete_subdirectories_recursive(refcstrRootDirectory, dont_delete_this, 0u)
```

<a id="sym-1670426"></a>

## boost::interprocess::ipcdetail::for_each_file_in_dir

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_file_functions.hpp, строка 434 · function

```
bool boost::interprocess::ipcdetail::for_each_file_in_dir(const char * dir,Function f)
```

AST · строки 434–467

```
436 Объявляет — void * hFile;
437 Объявляет — winapi::win32_find_data_a FileInformation;
440 Объявляет — std::string str(dir);
441 Объявляет — const std::size_t base_root_dir_len = str.size();
444 Обновляет str операцией += с "\\*.*"
445 Записывает в hFile значение winapi::find_first_file(str.c_str(), &FileInformation)
446 Если (hFile != winapi::invalid_handle_value)
447   Тело цикла — do
448     Вызывает str.erase(base_root_dir_len)
450     Если (FileInformation.cFileName[0] != '.')
451       Обновляет str операцией += с "\\"
451       Обновляет str операцией += с FileInformation.cFileName
453       Если (!(FileInformation.dwFileAttributes & winapi::file_attribute_directory))
454         Вызывает f(str.c_str(), FileInformation.cFileName)
447   Условие продолжения — (winapi::find_next_file(hFile, &FileInformation) == 1)
461   Вызывает winapi::find_close(hFile)
462   Если (winapi::get_last_error() != winapi::error_no_more_files)
463     Возвращает false
466 Возвращает true
```

<a id="sym-1670427"></a>

## boost::interprocess::ipcdetail::get_temporary_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_file_functions.hpp, строка 824 · function

```
std::string boost::interprocess::ipcdetail::get_temporary_path()
```

AST · строки 824–835

```
826 Объявляет — std::size_t required_len = 0;
827 Вызывает get_temporary_path((char*)0, 0, required_len)
828 Объявляет — std::string ret_str(required_len, char(0));
829 Вызывает get_temporary_path(&ret_str[0], ret_str.size(), required_len)
830 Цикл с условием — while(!ret_str.empty() && !ret_str[ret_str.size()-1])
831   Вызывает ret_str.erase(ret_str.size()-1)
834 Возвращает ret_str
```

<a id="sym-1670428"></a>

## boost::interprocess::ipcdetail::get_temporary_wpath

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_file_functions.hpp, строка 839 · function

```
std::wstring boost::interprocess::ipcdetail::get_temporary_wpath()
```

AST · строки 839–850

```
841 Объявляет — std::size_t required_len = 0;
842 Вызывает get_temporary_path((wchar_t*)0, 0, required_len)
843 Объявляет — std::wstring ret_str(required_len, char(0));
844 Вызывает get_temporary_path(&ret_str[0], ret_str.size(), required_len)
845 Цикл с условием — while(!ret_str.empty() && !ret_str[ret_str.size()-1])
846   Вызывает ret_str.erase(ret_str.size()-1)
849 Возвращает ret_str
```

<a id="sym-1670429"></a>

## boost::interprocess::ipcdetail::OS_thread_t::OS_thread_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_thread_functions.hpp, строка 87 · function

```
boost::interprocess::ipcdetail::OS_thread_t::OS_thread_t()
```

AST · строки 87–89

```
88 Инициализирует — : m_handle()
89 Пустое тело функции.
```

<a id="sym-1670430"></a>

## boost::interprocess::ipcdetail::OS_thread_t::handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_thread_functions.hpp, строка 92 · function

```
void * boost::interprocess::ipcdetail::OS_thread_t::handle() const
```

AST · строки 92–93

```
93 Возвращает m_handle
```

<a id="sym-1670431"></a>

## boost::interprocess::ipcdetail::get_current_process_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_thread_functions.hpp, строка 101 · function

```
OS_process_id_t boost::interprocess::ipcdetail::get_current_process_id()
```

Возвращает результат winapi::get_current_process_id без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–102

```
102 Возвращает winapi::get_current_process_id()
```

<a id="sym-1670432"></a>

## boost::interprocess::ipcdetail::get_invalid_process_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_thread_functions.hpp, строка 104 · function

```
OS_process_id_t boost::interprocess::ipcdetail::get_invalid_process_id()
```

Возвращает результат OS_process_id_t с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–105

```
105 Возвращает OS_process_id_t(0)
```

<a id="sym-1670433"></a>

## boost::interprocess::ipcdetail::get_current_thread_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_thread_functions.hpp, строка 108 · function

```
OS_thread_id_t boost::interprocess::ipcdetail::get_current_thread_id()
```

Возвращает результат winapi::get_current_thread_id без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–109

```
109 Возвращает winapi::get_current_thread_id()
```

<a id="sym-1670434"></a>

## boost::interprocess::ipcdetail::get_invalid_thread_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_thread_functions.hpp, строка 111 · function

```
OS_thread_id_t boost::interprocess::ipcdetail::get_invalid_thread_id()
```

Возвращает результат OS_thread_id_t с аргументами 0xffffffff. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–112

```
112 Возвращает OS_thread_id_t(0xffffffff)
```

<a id="sym-1670435"></a>

## boost::interprocess::ipcdetail::equal_thread_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_thread_functions.hpp, строка 114 · function

```
bool boost::interprocess::ipcdetail::equal_thread_id(OS_thread_id_t id1,OS_thread_id_t id2)
```

Результат определяет оператор == для левого операнда id1 и правого операнда id2.

AST · строки 114–115

```
115 Возвращает id1 == id2
```

<a id="sym-1670436"></a>

## boost::interprocess::ipcdetail::get_system_tick_ns

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_thread_functions.hpp, строка 118 · function

```
unsigned long boost::interprocess::ipcdetail::get_system_tick_ns()
```

AST · строки 118–124

```
120 Объявляет — unsigned long curres, ignore1, ignore2;
121 Вызывает winapi::query_timer_resolution(&ignore1, &ignore2, &curres)
123 Возвращает (curres - 1ul)*100ul
```

<a id="sym-1670437"></a>

## boost::interprocess::ipcdetail::get_system_tick_us

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_thread_functions.hpp, строка 127 · function

```
unsigned long boost::interprocess::ipcdetail::get_system_tick_us()
```

AST · строки 127–133

```
129 Объявляет — unsigned long curres, ignore1, ignore2;
130 Вызывает winapi::query_timer_resolution(&ignore1, &ignore2, &curres)
132 Возвращает (curres - 1ul)/10ul + 1ul
```

<a id="sym-1670438"></a>

## boost::interprocess::ipcdetail::get_system_tick_in_highres_counts

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_thread_functions.hpp, строка 137 · function

```
unsigned long boost::interprocess::ipcdetail::get_system_tick_in_highres_counts()
```

AST · строки 137–153

```
139 Объявляет — __int64 freq;
140 Объявляет — unsigned long curres, ignore1, ignore2;
141 Вызывает winapi::query_timer_resolution(&ignore1, &ignore2, &curres)
143 Если (!winapi::query_performance_frequency(&freq))
145   Возвращает (curres-1ul)/10000ul + 1ul
147 Иначе
149   Объявляет — __int64 count_fs = (1000000000000000LL - 1LL)/freq + 1LL;
150   Объявляет — __int64 tick_counts = (static_cast<__int64>(curres)*100000000LL - 1LL)/count_fs + 1LL;
151   Возвращает static_cast<unsigned long>(tick_counts)
```

<a id="sym-1670439"></a>

## boost::interprocess::ipcdetail::get_current_system_highres_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_thread_functions.hpp, строка 155 · function

```
OS_highres_count_t boost::interprocess::ipcdetail::get_current_system_highres_count()
```

AST · строки 155–162

```
157 Объявляет — __int64 count;
158 Если (!winapi::query_performance_counter(&count))
159   Записывает в count значение winapi::get_tick_count()
161 Возвращает (OS_highres_count_t)count
```

<a id="sym-1670440"></a>

## boost::interprocess::ipcdetail::get_current_system_highres_rand

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_thread_functions.hpp, строка 164 · function

```
unsigned boost::interprocess::ipcdetail::get_current_system_highres_rand()
```

AST · строки 164–168

```
166 Объявляет — unsigned __int64 count = (unsigned __int64) get_current_system_highres_count();
167 Возвращает static_cast<unsigned>(count + (count >> 32u))
```

<a id="sym-1670441"></a>

## boost::interprocess::ipcdetail::zero_highres_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_thread_functions.hpp, строка 170 · function

```
void boost::interprocess::ipcdetail::zero_highres_count(OS_highres_count_t & count)
```

Выполняет присваивание count из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 170–171

```
171 Записывает в count значение 0
```

<a id="sym-1670442"></a>

## boost::interprocess::ipcdetail::is_highres_count_zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_thread_functions.hpp, строка 173 · function

```
bool boost::interprocess::ipcdetail::is_highres_count_zero(const OS_highres_count_t & count)
```

Результат определяет оператор == для левого операнда count и правого операнда 0.

AST · строки 173–174

```
174 Возвращает count == 0
```

<a id="sym-1670443"></a>

## boost::interprocess::ipcdetail::ostream_highres_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_thread_functions.hpp, строка 177 · function

```
Ostream & boost::interprocess::ipcdetail::ostream_highres_count(Ostream & ostream,const OS_highres_count_t & count)
```

Границы Ctags · строки 177–181

```
179 Операция — ostream << count
180 Возвращает ostream
```

<a id="sym-1670444"></a>

## boost::interprocess::ipcdetail::system_highres_count_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_thread_functions.hpp, строка 183 · function

```
OS_highres_count_t boost::interprocess::ipcdetail::system_highres_count_subtract(const OS_highres_count_t & l,const OS_highres_count_t & r)
```

AST · строки 183–184

```
184 Возвращает l - r
```

<a id="sym-1670445"></a>

## boost::interprocess::ipcdetail::system_highres_count_less

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_thread_functions.hpp, строка 186 · function

```
bool boost::interprocess::ipcdetail::system_highres_count_less(const OS_highres_count_t & l,const OS_highres_count_t & r)
```

Результат определяет оператор < для левого операнда l и правого операнда r.

AST · строки 186–187

```
187 Возвращает l < r
```

<a id="sym-1670446"></a>

## boost::interprocess::ipcdetail::system_highres_count_less_ul

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_thread_functions.hpp, строка 189 · function

```
bool boost::interprocess::ipcdetail::system_highres_count_less_ul(const OS_highres_count_t & l,unsigned long r)
```

AST · строки 189–190

```
190 Возвращает l < static_cast<OS_highres_count_t>(r)
```

<a id="sym-1670447"></a>

## boost::interprocess::ipcdetail::thread_sleep_tick

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_thread_functions.hpp, строка 192 · function

```
void boost::interprocess::ipcdetail::thread_sleep_tick()
```

Передаёт управление winapi::sleep_tick без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 192–193

```
193 Вызывает winapi::sleep_tick()
```

<a id="sym-1670448"></a>

## boost::interprocess::ipcdetail::thread_yield

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_thread_functions.hpp, строка 195 · function

```
void boost::interprocess::ipcdetail::thread_yield()
```

Передаёт управление winapi::sched_yield без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 195–196

```
196 Вызывает winapi::sched_yield()
```

<a id="sym-1670449"></a>

## boost::interprocess::ipcdetail::thread_sleep_ms

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_thread_functions.hpp, строка 198 · function

```
void boost::interprocess::ipcdetail::thread_sleep_ms(unsigned int ms)
```

Передаёт управление winapi::sleep с аргументами ms. Сам вызов записан как отдельная инструкция.

AST · строки 198–199

```
199 Вызывает winapi::sleep(ms)
```

<a id="sym-1670450"></a>

## boost::interprocess::ipcdetail::get_current_systemwide_thread_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_thread_functions.hpp, строка 202 · function

```
OS_systemwide_thread_id_t boost::interprocess::ipcdetail::get_current_systemwide_thread_id()
```

Возвращает результат get_current_thread_id без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202–205

```
204 Возвращает get_current_thread_id()
```

<a id="sym-1670451"></a>

## boost::interprocess::ipcdetail::systemwide_thread_id_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_thread_functions.hpp, строка 207 · function

```
void boost::interprocess::ipcdetail::systemwide_thread_id_copy(const volatile OS_systemwide_thread_id_t & from,volatile OS_systemwide_thread_id_t & to)
```

Выполняет присваивание to из from. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 207–211

```
210 Записывает в to значение from
```

<a id="sym-1670452"></a>

## boost::interprocess::ipcdetail::equal_systemwide_thread_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_thread_functions.hpp, строка 213 · function

```
bool boost::interprocess::ipcdetail::equal_systemwide_thread_id(const OS_systemwide_thread_id_t & id1,const OS_systemwide_thread_id_t & id2)
```

Возвращает результат equal_thread_id с аргументами id1, id2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–216

```
215 Возвращает equal_thread_id(id1, id2)
```

<a id="sym-1670453"></a>

## boost::interprocess::ipcdetail::get_invalid_systemwide_thread_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_thread_functions.hpp, строка 218 · function

```
OS_systemwide_thread_id_t boost::interprocess::ipcdetail::get_invalid_systemwide_thread_id()
```

Возвращает результат get_invalid_thread_id без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–221

```
220 Возвращает get_invalid_thread_id()
```

<a id="sym-1670454"></a>

## boost::interprocess::ipcdetail::get_current_process_creation_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_thread_functions.hpp, строка 223 · function

```
unsigned long long boost::interprocess::ipcdetail::get_current_process_creation_time()
```

AST · строки 223–235

```
225 Объявляет — winapi::interprocess_filetime CreationTime, ExitTime, KernelTime, UserTime;
227 Вызывает winapi::get_process_times ( winapi::get_current_process(), &CreationTime, &ExitTime, &KernelTime, &UserTime)
230 Объявляет — unsigned long long microsecs = CreationTime.dwHighDateTime;
231 Обновляет microsecs операцией <<= с 32u
232 Обновляет microsecs операцией |= с CreationTime.dwLowDateTime
233 Обновляет microsecs операцией /= с 10u
234 Возвращает microsecs
```

<a id="sym-1670455"></a>

## boost::interprocess::ipcdetail::get_num_cores

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_thread_functions.hpp, строка 237 · function

```
unsigned int boost::interprocess::ipcdetail::get_num_cores()
```

AST · строки 237–243

```
239 Объявляет — winapi::interprocess_system_info sysinfo;
240 Вызывает winapi::get_system_info( &sysinfo )
242 Возвращает static_cast<unsigned>(sysinfo.dwNumberOfProcessors)
```

<a id="sym-1670456"></a>

## boost::interprocess::ipcdetail::get_pid_str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_thread_functions.hpp, строка 542 · function

```
void boost::interprocess::ipcdetail::get_pid_str(pid_str_t & pid_str,OS_process_id_t pid)
```

AST · строки 542–546

```
544 Объявляет — bufferstream bstream(pid_str, sizeof(pid_str));
545 Операция — bstream << pid << std::ends
```

<a id="sym-1670457"></a>

## boost::interprocess::ipcdetail::get_pid_str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_thread_functions.hpp, строка 548 · function

```
void boost::interprocess::ipcdetail::get_pid_str(pid_str_t & pid_str)
```

AST · строки 548–549

```
549 Вызывает get_pid_str(pid_str, get_current_process_id())
```

<a id="sym-1670458"></a>

## boost::interprocess::ipcdetail::thread_create

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_thread_functions.hpp, строка 553 · function

```
int boost::interprocess::ipcdetail::thread_create(OS_thread_t * thread,boost::ipwinapiext::LPTHREAD_START_ROUTINE_ start_routine,void * arg)
```

AST · строки 553–564

```
555 Объявляет — void* h = boost::ipwinapiext::CreateThread(0, 0, start_routine, arg, 0, 0);
557 Если ( h != 0 )
558   Записывает в thread->m_handle значение h
559   Возвращает 0
561 Иначе
562   Возвращает 1
```

<a id="sym-1670459"></a>

## boost::interprocess::ipcdetail::thread_join

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_thread_functions.hpp, строка 566 · function

```
void boost::interprocess::ipcdetail::thread_join(OS_thread_t thread)
```

AST · строки 566–578

```
569 Объявляет — unsigned long ret = winapi::wait_for_single_object( thread.handle(), winapi::infinite_time );
570 Вызывает assert(0 == ret)
571 Операция — (void)ret
574 Объявляет — bool ret = winapi::close_handle(thread.handle());
575 Вызывает assert(true == ret)
576 Операция — (void)ret
```

<a id="sym-1670460"></a>

## boost::interprocess::ipcdetail::abstract_thread::~abstract_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_thread_functions.hpp, строка 585 · function

```
boost::interprocess::ipcdetail::abstract_thread::~abstract_thread()
```

AST · строки 585–585

```
585 Пустое тело функции.
```

<a id="sym-1670461"></a>

## boost::interprocess::ipcdetail::abstract_thread::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_thread_functions.hpp, строка 586 · prototype

```
void boost::interprocess::ipcdetail::abstract_thread::run()
```

Явное объявление · строки 586–586

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1670462"></a>

## boost::interprocess::ipcdetail::os_thread_func_ptr_deleter::os_thread_func_ptr_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_thread_functions.hpp, строка 593 · function

```
boost::interprocess::ipcdetail::os_thread_func_ptr_deleter::os_thread_func_ptr_deleter(T * p)
```

AST · строки 593–595

```
594 Инициализирует — : m_p(p)
595 Пустое тело функции.
```

<a id="sym-1670463"></a>

## boost::interprocess::ipcdetail::os_thread_func_ptr_deleter::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_thread_functions.hpp, строка 597 · function

```
T * boost::interprocess::ipcdetail::os_thread_func_ptr_deleter::release()
```

AST · строки 597–598

```
598 Объявляет — T *p = m_p;
598 Записывает в m_p значение 0
598 Возвращает p
```

<a id="sym-1670464"></a>

## boost::interprocess::ipcdetail::os_thread_func_ptr_deleter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_thread_functions.hpp, строка 600 · function

```
T * boost::interprocess::ipcdetail::os_thread_func_ptr_deleter::get() const
```

AST · строки 600–601

```
601 Возвращает m_p
```

<a id="sym-1670465"></a>

## boost::interprocess::ipcdetail::os_thread_func_ptr_deleter::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_thread_functions.hpp, строка 603 · function

```
T * boost::interprocess::ipcdetail::os_thread_func_ptr_deleter::operator ->() const
```

AST · строки 603–604

```
604 Возвращает m_p
```

<a id="sym-1670466"></a>

## boost::interprocess::ipcdetail::os_thread_func_ptr_deleter::~os_thread_func_ptr_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_thread_functions.hpp, строка 606 · function

```
boost::interprocess::ipcdetail::os_thread_func_ptr_deleter::~os_thread_func_ptr_deleter()
```

AST · строки 606–607

```
607 Операция — delete m_p
```

<a id="sym-1670467"></a>

## boost::interprocess::ipcdetail::launch_thread_routine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_thread_functions.hpp, строка 615 · function

```
boost::winapi::DWORD_ __stdcall boost::interprocess::ipcdetail::launch_thread_routine(boost::winapi::LPVOID_ pv)
```

AST · строки 615–620

```
617 Объявляет — os_thread_func_ptr_deleter<abstract_thread> pt( static_cast<abstract_thread *>( pv ) );
618 Вызывает pt->run()
619 Возвращает 0
```

<a id="sym-1670468"></a>

## boost::interprocess::ipcdetail::launch_thread_routine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_thread_functions.hpp, строка 624 · prototype

```
void * boost::interprocess::ipcdetail::launch_thread_routine(void * pv)
```

[Разбор связанной реализации](symbols-1671.md#sym-1670469)

<a id="sym-1670469"></a>

## boost::interprocess::ipcdetail::launch_thread_routine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_thread_functions.hpp, строка 626 · function

```
void * boost::interprocess::ipcdetail::launch_thread_routine(void * pv)
```

AST · строки 626–631

```
628 Объявляет — os_thread_func_ptr_deleter<abstract_thread> pt( static_cast<abstract_thread *>( pv ) );
629 Вызывает pt->run()
630 Возвращает 0
```

<a id="sym-1670470"></a>

## boost::interprocess::ipcdetail::launch_thread_impl::launch_thread_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_thread_functions.hpp, строка 640 · function

```
boost::interprocess::ipcdetail::launch_thread_impl::launch_thread_impl(F f)
```

AST · строки 640–642

```
641 Инициализирует — : f_( f )
642 Пустое тело функции.
```

<a id="sym-1670471"></a>

## boost::interprocess::ipcdetail::launch_thread_impl::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_thread_functions.hpp, строка 644 · function

```
void boost::interprocess::ipcdetail::launch_thread_impl::run()
```

Передаёт управление f_ без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 644–645

```
645 Вызывает f_()
```

<a id="sym-1670472"></a>

## boost::interprocess::ipcdetail::thread_launch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/os_thread_functions.hpp, строка 652 · function

```
int boost::interprocess::ipcdetail::thread_launch(OS_thread_t & pt,F f)
```

AST · строки 652–662

```
654 Объявляет — os_thread_func_ptr_deleter<abstract_thread> p( new launch_thread_impl<F>( f ) );
656 Объявляет — int r = thread_create(&pt, launch_thread_routine, p.get());
657 Если ( r == 0 )
658   Вызывает p.release()
661 Возвращает r
```

<a id="sym-1670473"></a>

## boost::interprocess::ipcdetail::pointer_type_imp::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/pointer_type.hpp, строка 37 · prototype

```
two boost::interprocess::ipcdetail::pointer_type_imp::test(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1670474"></a>

## boost::interprocess::ipcdetail::pointer_type_imp::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/pointer_type.hpp, строка 38 · prototype

```
char boost::interprocess::ipcdetail::pointer_type_imp::test(typename U::pointer * =0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1670475"></a>

## boost::interprocess::ipcdetail::intermodule_singleton_helpers::create_tmp_subdir_and_get_pid_based_filepath

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/portable_intermodule_singleton.hpp, строка 47 · function

```
void boost::interprocess::ipcdetail::intermodule_singleton_helpers::create_tmp_subdir_and_get_pid_based_filepath(const char * subdir_name,const char * file_prefix,OS_process_id_t pid,std::string & s,bool creation_time=false)
```

AST · строки 47–71

```
52 Вызывает create_shared_dir_and_clean_old(s)
53 Обновляет s операцией += с "/"
54 Обновляет s операцией += с subdir_name
55 Если (!open_or_create_shared_directory(s.c_str()))
56   Объявляет — error_info err = system_error_code();
57   Выбрасывает исключение — throw interprocess_exception(err);
59 Обновляет s операцией += с "/"
60 Обновляет s операцией += с file_prefix
61 Если (creation_time)
62   Объявляет — std::string sstamp;
63   Вызывает get_pid_creation_time_str(sstamp)
64   Обновляет s операцией += с sstamp
66 Иначе
67   Объявляет — pid_str_t pid_str;
68   Вызывает get_pid_str(pid_str, pid)
69   Обновляет s операцией += с pid_str
```

<a id="sym-1670476"></a>

## boost::interprocess::ipcdetail::intermodule_singleton_helpers::check_if_filename_complies_with_pid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/portable_intermodule_singleton.hpp, строка 73 · function

```
bool boost::interprocess::ipcdetail::intermodule_singleton_helpers::check_if_filename_complies_with_pid(const char * filename,const char * prefix,OS_process_id_t pid,std::string & file_suffix,bool creation_time=false)
```

AST · строки 73–109

```
77 Объявляет — std::string fname(filename);
78 Объявляет — std::string fprefix(prefix);
79 Если (fname.size() <= fprefix.size())
80   Возвращает false
82 Вызывает fname.resize(fprefix.size())
83 Если (fname != fprefix)
84   Возвращает false
88 Записывает в fname значение filename
89 Вызывает fname.erase(0, fprefix.size())
90 Объявляет — pid_str_t pid_str;
91 Вызывает get_pid_str(pid_str, pid)
92 Записывает в file_suffix значение pid_str
93 Если (creation_time)
94   Объявляет — std::size_t p = fname.find('_');
95   Если (p == std::string::npos)
96     Возвращает false
98   Объявляет — std::string save_suffix(fname);
99   Вызывает fname.erase(p)
100   Вызывает fname.swap(file_suffix)
101   Объявляет — bool ret = (file_suffix == fname);
102   Вызывает file_suffix.swap(save_suffix)
103   Возвращает ret
105 Иначе
106   Вызывает fname.swap(file_suffix)
107   Возвращает (file_suffix == fname)
```

<a id="sym-1670477"></a>

## boost::interprocess::ipcdetail::intermodule_singleton_helpers::thread_safe_global_map_dependant::get_lock_file_subdir_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/portable_intermodule_singleton.hpp, строка 118 · function

```
const char * boost::interprocess::ipcdetail::intermodule_singleton_helpers::thread_safe_global_map_dependant::get_lock_file_subdir_name()
```

AST · строки 118–119

```
119 Возвращает "gmem"
```

<a id="sym-1670478"></a>

## boost::interprocess::ipcdetail::intermodule_singleton_helpers::thread_safe_global_map_dependant::get_lock_file_base_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/portable_intermodule_singleton.hpp, строка 121 · function

```
const char * boost::interprocess::ipcdetail::intermodule_singleton_helpers::thread_safe_global_map_dependant::get_lock_file_base_name()
```

AST · строки 121–122

```
122 Возвращает "lck"
```

<a id="sym-1670479"></a>

## boost::interprocess::ipcdetail::intermodule_singleton_helpers::thread_safe_global_map_dependant::create_and_get_singleton_lock_file_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/portable_intermodule_singleton.hpp, строка 124 · function

```
void boost::interprocess::ipcdetail::intermodule_singleton_helpers::thread_safe_global_map_dependant::create_and_get_singleton_lock_file_path(std::string & s)
```

AST · строки 124–128

```
126 Вызывает create_tmp_subdir_and_get_pid_based_filepath (get_lock_file_subdir_name(), get_lock_file_base_name(), get_current_process_id(), s, true)
```

<a id="sym-1670480"></a>

## boost::interprocess::ipcdetail::intermodule_singleton_helpers::thread_safe_global_map_dependant::gmem_erase_func::gmem_erase_func

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/portable_intermodule_singleton.hpp, строка 132 · function

```
boost::interprocess::ipcdetail::intermodule_singleton_helpers::thread_safe_global_map_dependant::gmem_erase_func::gmem_erase_func(const char * shm_name,const char * singleton_lock_file_path,managed_global_memory & shm)
```

AST · строки 132–134

```
133 Инициализирует — :shm_name_(shm_name), singleton_lock_file_path_(singleton_lock_file_path), shm_(shm)
134 Пустое тело функции.
```

<a id="sym-1670481"></a>

## boost::interprocess::ipcdetail::intermodule_singleton_helpers::thread_safe_global_map_dependant::gmem_erase_func::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/portable_intermodule_singleton.hpp, строка 136 · function

```
void boost::interprocess::ipcdetail::intermodule_singleton_helpers::thread_safe_global_map_dependant::gmem_erase_func::operator ()()
```

AST · строки 136–144

```
138 Объявляет — locking_file_serial_id *pserial_id = shm_.find<locking_file_serial_id>("lock_file_fd").first;
139 Если (pserial_id)
140   Записывает в pserial_id->fd значение GMemMarkToBeRemoved
142 Вызывает delete_file(singleton_lock_file_path_)
143 Вызывает shared_memory_object::remove(shm_name_)
```

<a id="sym-1670482"></a>

## boost::interprocess::ipcdetail::intermodule_singleton_helpers::thread_safe_global_map_dependant::apply_gmem_erase_logic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/portable_intermodule_singleton.hpp, строка 152 · function

```
void boost::interprocess::ipcdetail::intermodule_singleton_helpers::thread_safe_global_map_dependant::apply_gmem_erase_logic(const char * filepath,const char * filename)
```

AST с фрагментами · строки 152–188

```
154 Объявляет — int fd = GMemMarkToBeRemoved;
155 Фрагмент с неоднозначным синтаксисом — BOOST_INTERPROCESS_TRY{ std::string str;
158 Если (check_if_filename_complies_with_pid (filename, get_lock_file_base_name(), get_current_process_id(), str, true))
160   Завершает вызов без значения
163 Записывает в fd значение try_open_and_lock_file(filepath)
164 Если (fd < 0)
165   Завершает вызов без значения
169 Вызывает str.insert(0, get_map_base_name())
170 Операция — BOOST_INTERPROCESS_TRY{ managed_global_memory shm(open_only, str.c_str())
172 Объявляет — gmem_erase_func func(str.c_str(), filepath, shm);
173 Вызывает shm.try_atomic_func(func)
```

<a id="sym-1670483"></a>

## boost::interprocess::ipcdetail::intermodule_singleton_helpers::thread_safe_global_map_dependant::remove_old_gmem

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/portable_intermodule_singleton.hpp, строка 192 · function

```
bool boost::interprocess::ipcdetail::intermodule_singleton_helpers::thread_safe_global_map_dependant::remove_old_gmem()
```

AST · строки 192–199

```
194 Объявляет — std::string refcstrRootDirectory;
195 Вызывает get_shared_dir(refcstrRootDirectory)
196 Обновляет refcstrRootDirectory операцией += с "/"
197 Обновляет refcstrRootDirectory операцией += с get_lock_file_subdir_name()
198 Возвращает for_each_file_in_dir(refcstrRootDirectory.c_str(), apply_gmem_erase_logic)
```

<a id="sym-1670484"></a>

## boost::interprocess::ipcdetail::intermodule_singleton_helpers::thread_safe_global_map_dependant::lock_file_logic::lock_file_logic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/portable_intermodule_singleton.hpp, строка 203 · function

```
boost::interprocess::ipcdetail::intermodule_singleton_helpers::thread_safe_global_map_dependant::lock_file_logic::lock_file_logic(managed_global_memory & shm)
```

AST · строки 203–205

```
204 Инициализирует — : mshm(shm)
205 Вызывает shm.atomic_func(*this)
```

<a id="sym-1670485"></a>

## boost::interprocess::ipcdetail::intermodule_singleton_helpers::thread_safe_global_map_dependant::lock_file_logic::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/portable_intermodule_singleton.hpp, строка 207 · function

```
void boost::interprocess::ipcdetail::intermodule_singleton_helpers::thread_safe_global_map_dependant::lock_file_logic::operator ()(void)
```

AST · строки 207–271

```
209 Записывает в retry_with_new_map значение false
212 Объявляет — locking_file_serial_id *pserial_id = mshm.find<locking_file_serial_id>("lock_file_fd").first;
215 Объявляет — int fd;
217 Если (!pserial_id)
218   Записывает в fd значение GMemNotPresent
221 Иначе
222   Записывает в fd значение pserial_id->fd
225 Если (fd == GMemNotPresent)
226   Объявляет — std::string lck_str;
228   Вызывает create_and_get_singleton_lock_file_path(lck_str)
230   Объявляет — int fd_lockfile = open_or_create_and_lock_file(lck_str.c_str());
234   Если (fd_lockfile < 0)
235     Вызывает this->register_lock_file(GMemMarkToBeRemoved)
236     Объявляет — std::string s;
237     Вызывает get_map_name(s)
238     Вызывает shared_memory_object::remove(s.c_str())
239     Записывает в retry_with_new_map значение true
242   Иначе
243     Вызывает this->register_lock_file(fd_lockfile)
249 Иначе
249   Если (fd == GMemMarkToBeRemoved)
250     Записывает в retry_with_new_map значение true
256   Иначе
256     Если (!is_valid_fd(fd) || !is_normal_file(fd) || 0 != get_size(fd) || !compare_file_serial(fd, *pserial_id))
260       Записывает в pserial_id->fd значение GMemMarkToBeRemoved
261       Объявляет — std::string s;
262       Вызывает get_map_name(s)
263       Вызывает shared_memory_object::remove(s.c_str())
264       Записывает в retry_with_new_map значение true
266     Иначе
269       Вызывает atomic_inc32(&pserial_id->modules_attached_to_gmem_count)
```

<a id="sym-1670486"></a>

## boost::interprocess::ipcdetail::intermodule_singleton_helpers::thread_safe_global_map_dependant::lock_file_logic::retry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/portable_intermodule_singleton.hpp, строка 273 · function

```
bool boost::interprocess::ipcdetail::intermodule_singleton_helpers::thread_safe_global_map_dependant::lock_file_logic::retry() const
```

AST · строки 273–273

```
273 Возвращает retry_with_new_map
```

<a id="sym-1670487"></a>

## boost::interprocess::ipcdetail::intermodule_singleton_helpers::thread_safe_global_map_dependant::lock_file_logic::register_lock_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/portable_intermodule_singleton.hpp, строка 276 · function

```
locking_file_serial_id * boost::interprocess::ipcdetail::intermodule_singleton_helpers::thread_safe_global_map_dependant::lock_file_logic::register_lock_file(int fd)
```

AST · строки 276–281

```
278 Объявляет — locking_file_serial_id *pinfo = mshm.construct<locking_file_serial_id>("lock_file_fd")();
279 Вызывает fill_file_serial_id(fd, *pinfo)
280 Возвращает pinfo
```

<a id="sym-1670488"></a>

## boost::interprocess::ipcdetail::intermodule_singleton_helpers::thread_safe_global_map_dependant::construct_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/portable_intermodule_singleton.hpp, строка 287 · function

```
void boost::interprocess::ipcdetail::intermodule_singleton_helpers::thread_safe_global_map_dependant::construct_map(void * addr)
```

AST · строки 287–294

```
289 Объявляет — std::string s;
290 Вызывает intermodule_singleton_helpers::get_map_name(s)
291 Объявляет — const char *MapName = s.c_str();
292 Объявляет — const std::size_t MapSize = intermodule_singleton_helpers::get_map_size();
292 Операция — ;
293 Операция — ::new (addr)managed_global_memory(open_or_create, MapName, MapSize)
```

<a id="sym-1670489"></a>

## boost::interprocess::ipcdetail::intermodule_singleton_helpers::thread_safe_global_map_dependant::unlink_map_logic::unlink_map_logic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/portable_intermodule_singleton.hpp, строка 298 · function

```
boost::interprocess::ipcdetail::intermodule_singleton_helpers::thread_safe_global_map_dependant::unlink_map_logic::unlink_map_logic(managed_global_memory & mshm)
```

AST · строки 298–300

```
299 Инициализирует — : mshm_(mshm)
300 Вызывает mshm.atomic_func(*this)
```

<a id="sym-1670490"></a>

## boost::interprocess::ipcdetail::intermodule_singleton_helpers::thread_safe_global_map_dependant::unlink_map_logic::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/portable_intermodule_singleton.hpp, строка 302 · function

```
void boost::interprocess::ipcdetail::intermodule_singleton_helpers::thread_safe_global_map_dependant::unlink_map_logic::operator ()()
```

AST · строки 302–320

```
304 Объявляет — locking_file_serial_id *pserial_id = mshm_.find<locking_file_serial_id> ("lock_file_fd").first;
307 Вызывает BOOST_ASSERT(0 != pserial_id)
308 Если (1 == atomic_dec32(&pserial_id->modules_attached_to_gmem_count))
309   Объявляет — int fd = pserial_id->fd;
310   Если (fd > 0)
311     Записывает в pserial_id->fd значение GMemMarkToBeRemoved
312     Объявляет — std::string s;
313     Вызывает create_and_get_singleton_lock_file_path(s)
314     Вызывает delete_file(s.c_str())
315     Вызывает close_lock_file(fd)
316     Вызывает intermodule_singleton_helpers::get_map_name(s)
317     Вызывает shared_memory_object::remove(s.c_str())
```

<a id="sym-1670491"></a>

## boost::interprocess::ipcdetail::intermodule_singleton_helpers::thread_safe_global_map_dependant::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/portable_intermodule_singleton.hpp, строка 326 · function

```
ref_count_ptr * boost::interprocess::ipcdetail::intermodule_singleton_helpers::thread_safe_global_map_dependant::find(managed_global_memory & map,const char * name)
```

AST · строки 326–329

```
328 Возвращает map.find<ref_count_ptr>(name).first
```

<a id="sym-1670492"></a>

## boost::interprocess::ipcdetail::intermodule_singleton_helpers::thread_safe_global_map_dependant::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/portable_intermodule_singleton.hpp, строка 331 · function

```
ref_count_ptr * boost::interprocess::ipcdetail::intermodule_singleton_helpers::thread_safe_global_map_dependant::insert(managed_global_memory & map,const char * name,const ref_count_ptr & ref)
```

AST · строки 331–334

```
333 Возвращает map.construct<ref_count_ptr>(name)(ref)
```

<a id="sym-1670493"></a>

## boost::interprocess::ipcdetail::intermodule_singleton_helpers::thread_safe_global_map_dependant::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/portable_intermodule_singleton.hpp, строка 336 · function

```
bool boost::interprocess::ipcdetail::intermodule_singleton_helpers::thread_safe_global_map_dependant::erase(managed_global_memory & map,const char * name)
```

AST · строки 336–339

```
338 Возвращает map.destroy<ref_count_ptr>(name)
```

<a id="sym-1670494"></a>

## boost::interprocess::ipcdetail::intermodule_singleton_helpers::thread_safe_global_map_dependant::atomic_func

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/portable_intermodule_singleton.hpp, строка 342 · function

```
void boost::interprocess::ipcdetail::intermodule_singleton_helpers::thread_safe_global_map_dependant::atomic_func(managed_global_memory & map,F & f)
```

Передаёт управление map.atomic_func с аргументами f. Сам вызов записан как отдельная инструкция.

AST · строки 342–345

```
344 Вызывает map.atomic_func(f)
```

<a id="sym-1670495"></a>

## boost::interprocess::ipcdetail::robust_emulation_helpers::mutex_traits::take_ownership

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/robust_emulation.hpp, строка 46 · function

```
void boost::interprocess::ipcdetail::robust_emulation_helpers::mutex_traits::take_ownership(T & t)
```

Передаёт управление t.take_ownership без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 46–47

```
47 Вызывает t.take_ownership()
```

<a id="sym-1670496"></a>

## boost::interprocess::ipcdetail::robust_emulation_helpers::remove_if_can_lock_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/robust_emulation.hpp, строка 50 · function

```
void boost::interprocess::ipcdetail::robust_emulation_helpers::remove_if_can_lock_file(const char * file_path)
```

AST · строки 50–61

```
52 Объявляет — file_handle_t fhnd = open_existing_file(file_path, read_write);
54 Если (fhnd != invalid_file())
55   Объявляет — bool acquired;
56   Если (try_acquire_file_lock(fhnd, acquired) && acquired)
57     Вызывает delete_file(file_path)
59   Вызывает close_file(fhnd)
```

<a id="sym-1670497"></a>

## boost::interprocess::ipcdetail::robust_emulation_helpers::robust_lock_subdir_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/robust_emulation.hpp, строка 63 · function

```
const char * boost::interprocess::ipcdetail::robust_emulation_helpers::robust_lock_subdir_path()
```

AST · строки 63–64

```
64 Возвращает "robust"
```

<a id="sym-1670498"></a>

## boost::interprocess::ipcdetail::robust_emulation_helpers::robust_lock_prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/robust_emulation.hpp, строка 66 · function

```
const char * boost::interprocess::ipcdetail::robust_emulation_helpers::robust_lock_prefix()
```

AST · строки 66–67

```
67 Возвращает "lck"
```

<a id="sym-1670499"></a>

## boost::interprocess::ipcdetail::robust_emulation_helpers::robust_lock_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/robust_emulation.hpp, строка 69 · function

```
void boost::interprocess::ipcdetail::robust_emulation_helpers::robust_lock_path(std::string & s)
```

AST · строки 69–74

```
71 Вызывает get_shared_dir(s)
72 Обновляет s операцией += с "/"
73 Обновляет s операцией += с robust_lock_subdir_path()
```

<a id="sym-1670500"></a>

## boost::interprocess::ipcdetail::robust_emulation_helpers::create_and_get_robust_lock_file_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/robust_emulation.hpp, строка 76 · function

```
void boost::interprocess::ipcdetail::robust_emulation_helpers::create_and_get_robust_lock_file_path(std::string & s,OS_process_id_t pid)
```

AST · строки 76–80

```
78 Вызывает intermodule_singleton_helpers::create_tmp_subdir_and_get_pid_based_filepath (robust_lock_subdir_path(), robust_lock_prefix(), pid, s)
```

<a id="sym-1670501"></a>

## boost::interprocess::ipcdetail::robust_emulation_helpers::robust_mutex_lock_file::robust_mutex_lock_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/robust_emulation.hpp, строка 93 · function

```
boost::interprocess::ipcdetail::robust_emulation_helpers::robust_mutex_lock_file::robust_mutex_lock_file()
```

AST · строки 93–142

```
95 Объявляет — permissions p;
96 Вызывает p.set_unrestricted()
98 Вызывает remove_old_robust_lock_files()
100 Вызывает create_and_get_robust_lock_file_path(fname, get_current_process_id())
103 Записывает в fd значение create_or_open_file(fname.c_str(), read_write, p)
105 Если (fd == invalid_file())
106   Выбрасывает исключение — throw interprocess_exception(other_error, "Robust emulation robust_mutex_lock_file constructor failed: could not open or create file");
117 Цикл с условием — while(1)
118   Объявляет — bool acquired;
119   Если (!try_acquire_file_lock(fd, acquired) || !acquired )
120     Выбрасывает исключение — throw interprocess_exception(other_error, "Robust emulation robust_mutex_lock_file constructor failed: try_acquire_file_lock");
125   Объявляет — file_handle_t fd2 = create_new_file(fname.c_str(), read_write, p);
126   Если (fd2 != invalid_file())
127     Вызывает close_file(fd)
128     Записывает в fd значение fd2
129     Переходит к следующей итерации — continue;
132   Иначе
132     Если (error_info(system_error_code()).get_error_code() == already_exists_error)
134       Выходит из ближайшего цикла или switch — break;
137     Иначе
138       Вызывает close_file(fd)
139       Выбрасывает исключение — throw interprocess_exception(other_error, "Robust emulation robust_mutex_lock_file constructor failed: create_file filed with unexpected error");
```

<a id="sym-1670502"></a>

## boost::interprocess::ipcdetail::robust_emulation_helpers::robust_mutex_lock_file::~robust_mutex_lock_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/robust_emulation.hpp, строка 144 · function

```
boost::interprocess::ipcdetail::robust_emulation_helpers::robust_mutex_lock_file::~robust_mutex_lock_file()
```

AST · строки 144–153

```
149 Вызывает close_file(fd)
152 Вызывает delete_file(fname.c_str())
```

<a id="sym-1670503"></a>

## boost::interprocess::ipcdetail::robust_emulation_helpers::robust_mutex_lock_file::other_process_lock_remover::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/robust_emulation.hpp, строка 160 · function

```
void boost::interprocess::ipcdetail::robust_emulation_helpers::robust_mutex_lock_file::other_process_lock_remover::operator ()(const char * filepath,const char * filename)
```

AST · строки 160–168

```
162 Объявляет — std::string pid_str;
164 Если (!intermodule_singleton_helpers::check_if_filename_complies_with_pid (filename, robust_lock_prefix(), get_current_process_id(), pid_str))
166   Вызывает remove_if_can_lock_file(filepath)
```

<a id="sym-1670504"></a>

## boost::interprocess::ipcdetail::robust_emulation_helpers::robust_mutex_lock_file::remove_old_robust_lock_files

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/robust_emulation.hpp, строка 171 · function

```
bool boost::interprocess::ipcdetail::robust_emulation_helpers::robust_mutex_lock_file::remove_old_robust_lock_files()
```

AST · строки 171–176

```
173 Объявляет — std::string refcstrRootDirectory;
174 Вызывает robust_lock_path(refcstrRootDirectory)
175 Возвращает for_each_file_in_dir(refcstrRootDirectory.c_str(), other_process_lock_remover())
```

<a id="sym-1670505"></a>

## boost::interprocess::ipcdetail::robust_spin_mutex::robust_spin_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/robust_emulation.hpp, строка 194 · prototype

```
boost::interprocess::ipcdetail::robust_spin_mutex::robust_spin_mutex()
```

[Разбор связанной реализации](symbols-1671.md#sym-1670517)

<a id="sym-1670506"></a>

## boost::interprocess::ipcdetail::robust_spin_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/robust_emulation.hpp, строка 195 · prototype

```
void boost::interprocess::ipcdetail::robust_spin_mutex::lock()
```

[Разбор связанной реализации](symbols-1671.md#sym-1670518)

<a id="sym-1670507"></a>

## boost::interprocess::ipcdetail::robust_spin_mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/robust_emulation.hpp, строка 196 · prototype

```
bool boost::interprocess::ipcdetail::robust_spin_mutex::try_lock()
```

[Разбор связанной реализации](symbols-1671.md#sym-1670519)

<a id="sym-1670508"></a>

## boost::interprocess::ipcdetail::robust_spin_mutex::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/robust_emulation.hpp, строка 198 · prototype

```
bool boost::interprocess::ipcdetail::robust_spin_mutex::timed_lock(const TimePoint & abs_time)
```

[Разбор связанной реализации](symbols-1671.md#sym-1670520)

<a id="sym-1670509"></a>

## boost::interprocess::ipcdetail::robust_spin_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/robust_emulation.hpp, строка 199 · prototype

```
void boost::interprocess::ipcdetail::robust_spin_mutex::unlock()
```

[Разбор связанной реализации](symbols-1671.md#sym-1670527)

<a id="sym-1670510"></a>

## boost::interprocess::ipcdetail::robust_spin_mutex::consistent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/robust_emulation.hpp, строка 200 · prototype

```
void boost::interprocess::ipcdetail::robust_spin_mutex::consistent()
```

[Разбор связанной реализации](symbols-1671.md#sym-1670525)

<a id="sym-1670511"></a>

## boost::interprocess::ipcdetail::robust_spin_mutex::previous_owner_dead

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/robust_emulation.hpp, строка 201 · prototype

```
bool boost::interprocess::ipcdetail::robust_spin_mutex::previous_owner_dead()
```

[Разбор связанной реализации](symbols-1671.md#sym-1670526)

<a id="sym-1670512"></a>

## boost::interprocess::ipcdetail::robust_spin_mutex::lock_own_unique_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/robust_emulation.hpp, строка 205 · prototype

```
bool boost::interprocess::ipcdetail::robust_spin_mutex::lock_own_unique_file()
```

[Разбор связанной реализации](symbols-1671.md#sym-1670528)

<a id="sym-1670513"></a>

## boost::interprocess::ipcdetail::robust_spin_mutex::robust_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/robust_emulation.hpp, строка 206 · prototype

```
bool boost::interprocess::ipcdetail::robust_spin_mutex::robust_check()
```

[Разбор связанной реализации](symbols-1671.md#sym-1670522)

<a id="sym-1670514"></a>

## boost::interprocess::ipcdetail::robust_spin_mutex::check_if_owner_dead_and_take_ownership_atomically

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/robust_emulation.hpp, строка 207 · prototype

```
bool boost::interprocess::ipcdetail::robust_spin_mutex::check_if_owner_dead_and_take_ownership_atomically()
```

[Разбор связанной реализации](symbols-1671.md#sym-1670523)

<a id="sym-1670515"></a>

## boost::interprocess::ipcdetail::robust_spin_mutex::is_owner_dead

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/robust_emulation.hpp, строка 208 · prototype

```
bool boost::interprocess::ipcdetail::robust_spin_mutex::is_owner_dead(boost::uint32_t own)
```

[Разбор связанной реализации](symbols-1671.md#sym-1670524)

<a id="sym-1670516"></a>

## boost::interprocess::ipcdetail::robust_spin_mutex::owner_to_filename

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/robust_emulation.hpp, строка 209 · prototype

```
void boost::interprocess::ipcdetail::robust_spin_mutex::owner_to_filename(boost::uint32_t own,std::string & s)
```

[Разбор связанной реализации](symbols-1671.md#sym-1670521)

<a id="sym-1670517"></a>

## boost::interprocess::ipcdetail::robust_spin_mutex::robust_spin_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/robust_emulation.hpp, строка 219 · function

```
boost::interprocess::ipcdetail::robust_spin_mutex::robust_spin_mutex()
```

AST · строки 219–221

```
220 Инициализирует — : mtx(), owner((boost::uint32_t)get_invalid_process_id()), state(correct_state)
221 Пустое тело функции.
```

<a id="sym-1670518"></a>

## boost::interprocess::ipcdetail::robust_spin_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/robust_emulation.hpp, строка 224 · function

```
void boost::interprocess::ipcdetail::robust_spin_mutex::lock()
```

Передаёт управление try_based_lock с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 224–225

```
225 Вызывает try_based_lock(*this)
```

<a id="sym-1670519"></a>

## boost::interprocess::ipcdetail::robust_spin_mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/robust_emulation.hpp, строка 228 · function

```
bool boost::interprocess::ipcdetail::robust_spin_mutex::try_lock()
```

AST · строки 228–251

```
231 Если (atomic_read32(&this->state) == broken_state)
232   Выбрасывает исключение — throw interprocess_exception(lock_error, "Broken id");
235 Если (!this->lock_own_unique_file())
236   Выбрасывает исключение — throw interprocess_exception(lock_error, "Broken id");
239 Если (mtx.try_lock())
240   Вызывает atomic_write32(&this->owner, static_cast<boost::uint32_t>(get_current_process_id()))
241   Возвращает true
243 Иначе
244   Если (!this->robust_check())
245     Возвращает false
247   Иначе
248     Возвращает true
```

<a id="sym-1670520"></a>

## boost::interprocess::ipcdetail::robust_spin_mutex::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/robust_emulation.hpp, строка 255 · function

```
bool boost::interprocess::ipcdetail::robust_spin_mutex::timed_lock(const TimePoint & abs_time)
```

Возвращает результат try_based_timed_lock с аргументами *this, abs_time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 255–257

```
257 Возвращает try_based_timed_lock(*this, abs_time)
```

<a id="sym-1670521"></a>

## boost::interprocess::ipcdetail::robust_spin_mutex::owner_to_filename

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/robust_emulation.hpp, строка 260 · function

```
void boost::interprocess::ipcdetail::robust_spin_mutex::owner_to_filename(boost::uint32_t own,std::string & s)
```

AST · строки 260–263

```
262 Вызывает robust_emulation_helpers::create_and_get_robust_lock_file_path(s, (OS_process_id_t)own)
```

<a id="sym-1670522"></a>

## boost::interprocess::ipcdetail::robust_spin_mutex::robust_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/robust_emulation.hpp, строка 266 · function

```
bool boost::interprocess::ipcdetail::robust_spin_mutex::robust_check()
```

AST · строки 266–276

```
271 Если (!this->check_if_owner_dead_and_take_ownership_atomically())
272   Возвращает false
274 Вызывает atomic_write32(&this->state, fixing_state)
275 Возвращает true
```

<a id="sym-1670523"></a>

## boost::interprocess::ipcdetail::robust_spin_mutex::check_if_owner_dead_and_take_ownership_atomically

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/robust_emulation.hpp, строка 279 · function

```
bool boost::interprocess::ipcdetail::robust_spin_mutex::check_if_owner_dead_and_take_ownership_atomically()
```

AST · строки 279–297

```
281 Объявляет — boost::uint32_t cur_owner = static_cast<boost::uint32_t>(get_current_process_id());
282 Объявляет — boost::uint32_t old_owner = atomic_read32(&this->owner), old_owner2;
285 Тело цикла — do
287   Если (!this->is_owner_dead(old_owner))
288     Возвращает false
291   Записывает в old_owner2 значение old_owner
292   Записывает в old_owner значение atomic_cas32(&this->owner, cur_owner, old_owner)
285 Условие продолжения — (old_owner2 != old_owner)
295 Вызывает mutex_traits_t::take_ownership(mtx)
296 Возвращает true
```

<a id="sym-1670524"></a>

## boost::interprocess::ipcdetail::robust_spin_mutex::is_owner_dead

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/robust_emulation.hpp, строка 300 · function

```
bool boost::interprocess::ipcdetail::robust_spin_mutex::is_owner_dead(boost::uint32_t own)
```

AST · строки 300–335

```
303 Если (own == static_cast<boost::uint32_t>(get_invalid_process_id()))
304   Возвращает true
308 Объявляет — std::string file;
309 Вызывает this->owner_to_filename(own, file)
312 Объявляет — file_handle_t fhnd = open_existing_file(file.c_str(), read_write);
314 Если (fhnd != invalid_file())
316   Объявляет — bool acquired;
317   Если (try_acquire_file_lock(fhnd, acquired) && acquired)
319     Вызывает delete_file(file.c_str())
320     Вызывает close_file(fhnd)
321     Возвращает true
324   Вызывает close_file(fhnd)
326 Иначе
330   Если (error_info(system_error_code()).get_error_code() == not_found_error)
331     Возвращает true
334 Возвращает false
```

<a id="sym-1670525"></a>

## boost::interprocess::ipcdetail::robust_spin_mutex::consistent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/robust_emulation.hpp, строка 338 · function

```
void boost::interprocess::ipcdetail::robust_spin_mutex::consistent()
```

AST · строки 338–348

```
342 Если (atomic_read32(&this->state) != fixing_state && atomic_read32(&this->owner) != (boost::uint32_t)get_current_process_id())
344   Выбрасывает исключение — throw interprocess_exception(lock_error, "Broken id");
347 Вызывает atomic_write32(&this->state, correct_state)
```

<a id="sym-1670526"></a>

## boost::interprocess::ipcdetail::robust_spin_mutex::previous_owner_dead

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/robust_emulation.hpp, строка 351 · function

```
bool boost::interprocess::ipcdetail::robust_spin_mutex::previous_owner_dead()
```

AST · строки 351–355

```
354 Возвращает atomic_read32(&this->state) == fixing_state
```

<a id="sym-1670527"></a>

## boost::interprocess::ipcdetail::robust_spin_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/robust_emulation.hpp, строка 358 · function

```
void boost::interprocess::ipcdetail::robust_spin_mutex::unlock()
```

AST · строки 358–369

```
363 Если (atomic_read32(&this->state) == fixing_state)
364   Вызывает atomic_write32(&this->state, broken_state)
367 Вызывает atomic_write32(&this->owner, static_cast<boost::uint32_t>(get_invalid_process_id()))
368 Вызывает mtx.unlock()
```

<a id="sym-1670528"></a>

## boost::interprocess::ipcdetail::robust_spin_mutex::lock_own_unique_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/robust_emulation.hpp, строка 372 · function

```
bool boost::interprocess::ipcdetail::robust_spin_mutex::lock_own_unique_file()
```

AST · строки 372–379

```
375 Объявляет — robust_emulation_helpers::robust_mutex_lock_file* dummy = &ipcdetail::intermodule_singleton <robust_emulation_helpers::robust_mutex_lock_file>::get();
378 Возвращает dummy != 0
```

<a id="sym-1670529"></a>

## boost::interprocess::ipcdetail::mem_algo_deallocator::mem_algo_deallocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 64 · function

```
boost::interprocess::ipcdetail::mem_algo_deallocator::mem_algo_deallocator(void * ptr,MemoryAlgorithm & algo)
```

AST · строки 64–66

```
65 Инициализирует — : m_ptr(ptr), m_algo(algo)
66 Пустое тело функции.
```

<a id="sym-1670530"></a>

## boost::interprocess::ipcdetail::mem_algo_deallocator::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 68 · function

```
void boost::interprocess::ipcdetail::mem_algo_deallocator::release()
```

Выполняет присваивание m_ptr из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 68–69

```
69 Записывает в m_ptr значение 0
```

<a id="sym-1670531"></a>

## boost::interprocess::ipcdetail::mem_algo_deallocator::~mem_algo_deallocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 71 · function

```
boost::interprocess::ipcdetail::mem_algo_deallocator::~mem_algo_deallocator()
```

AST · строки 71–72

```
72 Если (m_ptr)
72   Вызывает m_algo.deallocate(m_ptr)
```

<a id="sym-1670532"></a>

## boost::interprocess::ipcdetail::block_header::block_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 93 · function

```
boost::interprocess::ipcdetail::block_header::block_header(size_type val_bytes,size_type val_alignment,unsigned char al_type,std::size_t szof_char,std::size_t num_char)
```

AST · строки 93–103

```
99 Инициализирует — : m_value_bytes(val_bytes) , m_num_char((unsigned short)num_char) , m_value_alignment((unsigned char)val_alignment) , m_alloc_type_sizeof_char( (unsigned char)((al_type << 5u) | ((unsigned char)szof_char & 0x1F)) )
103 Пустое тело функции.
```

<a id="sym-1670533"></a>

## boost::interprocess::ipcdetail::block_header::total_anonymous_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 106 · function

```
size_type boost::interprocess::ipcdetail::block_header::total_anonymous_size() const
```

AST · строки 106–109

```
108 Возвращает this->value_offset() + m_value_bytes
```

<a id="sym-1670534"></a>

## boost::interprocess::ipcdetail::block_header::total_named_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 112 · function

```
size_type boost::interprocess::ipcdetail::block_header::total_named_size(std::size_t namelen) const
```

AST · строки 112–117

```
114 Операция — (void)namelen
115 Вызывает BOOST_ASSERT(namelen == m_num_char)
116 Возвращает name_offset() + (m_num_char+1u)*sizeof_char()
```

<a id="sym-1670535"></a>

## boost::interprocess::ipcdetail::block_header::total_named_size_with_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 120 · function

```
size_type boost::interprocess::ipcdetail::block_header::total_named_size_with_header(std::size_t namelen) const
```

AST · строки 120–127

```
122 Вызывает BOOST_ASSERT(namelen == m_num_char)
123 Возвращает get_rounded_size ( size_type(sizeof(Header)) , size_type(::boost::container::dtl::alignment_of<block_header<size_type> >::value)) + this->template total_named_size<0, char>(namelen)
```

<a id="sym-1670536"></a>

## boost::interprocess::ipcdetail::block_header::value_bytes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 129 · function

```
size_type boost::interprocess::ipcdetail::block_header::value_bytes() const
```

AST · строки 129–130

```
130 Возвращает m_value_bytes
```

<a id="sym-1670537"></a>

## boost::interprocess::ipcdetail::block_header::alloc_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 132 · function

```
unsigned char boost::interprocess::ipcdetail::block_header::alloc_type() const
```

AST · строки 132–133

```
133 Возвращает (m_alloc_type_sizeof_char >> 5u)&(unsigned char)0x7
```

<a id="sym-1670538"></a>

## boost::interprocess::ipcdetail::block_header::sizeof_char

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 135 · function

```
unsigned char boost::interprocess::ipcdetail::block_header::sizeof_char() const
```

AST · строки 135–136

```
136 Возвращает m_alloc_type_sizeof_char & (unsigned char)0x1F
```

<a id="sym-1670539"></a>

## boost::interprocess::ipcdetail::block_header::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 139 · function

```
CharType * boost::interprocess::ipcdetail::block_header::name() const
```

AST · строки 139–143

```
141 Возвращает const_cast<CharType*>(move_detail::force_ptr<const CharType*> (reinterpret_cast<const char*>(this) + name_offset()))
```

<a id="sym-1670540"></a>

## boost::interprocess::ipcdetail::block_header::name_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 145 · function

```
unsigned short boost::interprocess::ipcdetail::block_header::name_length() const
```

AST · строки 145–146

```
146 Возвращает m_num_char
```

<a id="sym-1670541"></a>

## boost::interprocess::ipcdetail::block_header::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 148 · function

```
void * boost::interprocess::ipcdetail::block_header::value() const
```

AST · строки 148–151

```
150 Возвращает const_cast<char*>((reinterpret_cast<const char*>(this) + this->value_offset()))
```

<a id="sym-1670542"></a>

## boost::interprocess::ipcdetail::block_header::block_header_from_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 154 · function

```
block_header * boost::interprocess::ipcdetail::block_header::block_header_from_value(T * value)
```

AST · строки 154–167

```
157 Объявляет — const std::size_t algn = ::boost::container::dtl::alignment_of<T>::value;
158 Объявляет — block_header* hdr = const_cast<block_header*> (move_detail::force_ptr<const block_header*>(reinterpret_cast<const char*>(value) - get_rounded_size(sizeof(block_header), algn)));
164 Вызывает BOOST_ASSERT(hdr->m_value_alignment == algn)
165 Вызывает BOOST_ASSERT(hdr->m_value_bytes % sizeof(T) == 0)
166 Возвращает hdr
```

<a id="sym-1670543"></a>

## boost::interprocess::ipcdetail::block_header::from_first_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 170 · function

```
block_header * boost::interprocess::ipcdetail::block_header::from_first_header(Header * header)
```

AST · строки 170–178

```
172 Объявляет — block_header * hdr = move_detail::force_ptr<block_header*>(reinterpret_cast<char*>(header) + get_rounded_size( size_type(sizeof(Header)) , size_type(::boost::container::dtl::alignment_of<block_header >::value)));
177 Возвращает hdr
```

<a id="sym-1670544"></a>

## boost::interprocess::ipcdetail::block_header::from_first_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 181 · function

```
const block_header * boost::interprocess::ipcdetail::block_header::from_first_header(const Header * header)
```

AST · строки 181–182

```
182 Возвращает from_first_header(const_cast<Header*>(header))
```

<a id="sym-1670545"></a>

## boost::interprocess::ipcdetail::block_header::to_first_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 185 · function

```
Header * boost::interprocess::ipcdetail::block_header::to_first_header(block_header * bheader)
```

AST · строки 185–193

```
187 Объявляет — Header * hdr = move_detail::force_ptr<Header*>(reinterpret_cast<char*>(bheader) - get_rounded_size( size_type(sizeof(Header)) , size_type(::boost::container::dtl::alignment_of<block_header >::value)));
192 Возвращает hdr
```

<a id="sym-1670546"></a>

## boost::interprocess::ipcdetail::block_header::front_space_without_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 196 · function

```
size_type boost::interprocess::ipcdetail::block_header::front_space_without_header()
```

AST · строки 196–197

```
197 Возвращает 0u
```

<a id="sym-1670547"></a>

## boost::interprocess::ipcdetail::block_header::front_space_with_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 200 · function

```
size_type boost::interprocess::ipcdetail::block_header::front_space_with_header()
```

AST · строки 200–201

```
201 Возвращает 0u
```

<a id="sym-1670548"></a>

## boost::interprocess::ipcdetail::block_header::store_name_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 203 · function

```
void boost::interprocess::ipcdetail::block_header::store_name_length(std::size_t)
```

AST · строки 203–204

```
204 Пустое тело функции.
```

<a id="sym-1670549"></a>

## boost::interprocess::ipcdetail::block_header::value_offset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 207 · function

```
size_type boost::interprocess::ipcdetail::block_header::value_offset() const
```

AST · строки 207–210

```
209 Возвращает get_rounded_size(size_type(sizeof(block_header)), size_type(m_value_alignment))
```

<a id="sym-1670550"></a>

## boost::interprocess::ipcdetail::block_header::name_offset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 212 · function

```
size_type boost::interprocess::ipcdetail::block_header::name_offset() const
```

AST · строки 212–215

```
214 Возвращает this->value_offset() + get_rounded_size(size_type(m_value_bytes), size_type(sizeof_char()))
```

<a id="sym-1670551"></a>

## boost::interprocess::ipcdetail::block_header::block_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 267 · function

```
boost::interprocess::ipcdetail::block_header::block_header(size_type val_bytes,size_type,unsigned char al_type,std::size_t,std::size_t)
```

AST · строки 267–275

```
273 Инициализирует — : m_alloc_type(al_type & 3u) , m_value_bytes(val_bytes & (~size_type(0) >> 2u))
275 Пустое тело функции.
```

<a id="sym-1670552"></a>

## boost::interprocess::ipcdetail::block_header::total_anonymous_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 278 · function

```
size_type boost::interprocess::ipcdetail::block_header::total_anonymous_size() const
```

AST с фрагментами · строки 278–283

```
280 Объявляет — BOOST_CONSTEXPR_OR_CONST std::size_t block_header_prefix = sg_offsets_without_header<TypeAlignment, block_header>::block_header_prefix;
282 Возвращает block_header_prefix + this->value_offset() + m_value_bytes
```

<a id="sym-1670553"></a>

## boost::interprocess::ipcdetail::block_header::total_named_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 286 · function

```
size_type boost::interprocess::ipcdetail::block_header::total_named_size(std::size_t namelen) const
```

AST с фрагментами · строки 286–293

```
288 Объявляет — BOOST_CONSTEXPR_OR_CONST std::size_t block_header_prefix = sg_offsets_without_header<TypeAlignment, block_header>::block_header_prefix;
290 Возвращает block_header_prefix + name_offset< ::boost::move_detail::alignment_of<CharType>::value>() + (namelen + 1u) * sizeof(CharType)
```

<a id="sym-1670554"></a>

## boost::interprocess::ipcdetail::block_header::total_named_size_with_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 296 · function

```
size_type boost::interprocess::ipcdetail::block_header::total_named_size_with_header(std::size_t namelen) const
```

AST · строки 296–302

```
298 Операция — typedef sg_offsets_with_header<TypeAlignment, block_header, Header> offsets_t;
299 Возвращает offsets_t::block_header_prefix + name_offset< ::boost::move_detail::alignment_of<CharType>::value>() + (namelen + 1u) * sizeof(CharType)
```

<a id="sym-1670555"></a>

## boost::interprocess::ipcdetail::block_header::value_bytes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 304 · function

```
size_type boost::interprocess::ipcdetail::block_header::value_bytes() const
```

AST · строки 304–305

```
305 Возвращает m_value_bytes
```

<a id="sym-1670556"></a>

## boost::interprocess::ipcdetail::block_header::alloc_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 307 · function

```
unsigned char boost::interprocess::ipcdetail::block_header::alloc_type() const
```

AST · строки 307–308

```
308 Возвращает m_alloc_type
```

<a id="sym-1670557"></a>

## boost::interprocess::ipcdetail::block_header::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 311 · function

```
CharType * boost::interprocess::ipcdetail::block_header::name() const
```

AST · строки 311–316

```
313 Возвращает const_cast<CharType*>(move_detail::force_ptr<const CharType*> (reinterpret_cast<const char*>(this) + this->template name_offset< ::boost::move_detail::alignment_of<CharType>::value>()))
```

<a id="sym-1670558"></a>

## boost::interprocess::ipcdetail::block_header::name_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 318 · function

```
name_len_t boost::interprocess::ipcdetail::block_header::name_length() const
```

AST · строки 318–324

```
320 Если (m_alloc_type == anonymous_type)
321   Возвращает 0
322 Возвращает *(move_detail::force_ptr<const name_len_t*> (reinterpret_cast<const char*>(this) + this->name_length_offset()))
```

<a id="sym-1670559"></a>

## boost::interprocess::ipcdetail::block_header::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 326 · function

```
void * boost::interprocess::ipcdetail::block_header::value() const
```

AST · строки 326–327

```
327 Возвращает const_cast<char*>((reinterpret_cast<const char*>(this) + this->value_offset()))
```

<a id="sym-1670560"></a>

## boost::interprocess::ipcdetail::block_header::block_header_from_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 330 · function

```
block_header * boost::interprocess::ipcdetail::block_header::block_header_from_value(T * value)
```

AST · строки 330–341

```
332 Вызывает BOOST_ASSERT(is_ptr_aligned(value, ::boost::container::dtl::alignment_of<T>::value))
333 Объявляет — block_header* hdr = const_cast<block_header*> (move_detail::force_ptr<const block_header*> (reinterpret_cast<const char*>(value) - value_offset()));
339 Вызывает BOOST_ASSERT(hdr->m_value_bytes % sizeof(T) == 0)
340 Возвращает hdr
```

<a id="sym-1670561"></a>

## boost::interprocess::ipcdetail::block_header::from_first_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 344 · function

```
block_header * boost::interprocess::ipcdetail::block_header::from_first_header(Header * header)
```

AST · строки 344–352

```
346 Вызывает BOOST_ASSERT(is_ptr_aligned(header))
347 Объявляет — block_header * const hdr = move_detail::force_ptr<block_header*>( reinterpret_cast<char*>(header) + sm_between_headers<block_header, Header>::value);
350 Вызывает BOOST_ASSERT(is_ptr_aligned(hdr))
351 Возвращает hdr
```

<a id="sym-1670562"></a>

## boost::interprocess::ipcdetail::block_header::from_first_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 355 · function

```
const block_header * boost::interprocess::ipcdetail::block_header::from_first_header(const Header * header)
```

AST · строки 355–356

```
356 Возвращает from_first_header(const_cast<Header*>(header))
```

<a id="sym-1670563"></a>

## boost::interprocess::ipcdetail::block_header::to_first_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 359 · function

```
Header * boost::interprocess::ipcdetail::block_header::to_first_header(block_header * bheader)
```

AST · строки 359–367

```
361 Вызывает BOOST_ASSERT(is_ptr_aligned(bheader))
362 Объявляет — Header * hdr = move_detail::force_ptr<Header*>( reinterpret_cast<char*>(bheader) - sm_between_headers<block_header, Header>::value);
365 Вызывает BOOST_ASSERT(is_ptr_aligned(hdr))
366 Возвращает hdr
```

<a id="sym-1670564"></a>

## boost::interprocess::ipcdetail::block_header::front_space_with_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 370 · function

```
size_type boost::interprocess::ipcdetail::block_header::front_space_with_header()
```

AST · строки 370–371

```
371 Возвращает sg_offsets_with_header<TypeAlignment, block_header, Header>::front_space
```

<a id="sym-1670565"></a>

## boost::interprocess::ipcdetail::block_header::front_space_without_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 374 · function

```
size_type boost::interprocess::ipcdetail::block_header::front_space_without_header()
```

AST · строки 374–375

```
375 Возвращает sg_offsets_without_header<TypeAlignment, block_header>::front_space
```

<a id="sym-1670566"></a>

## boost::interprocess::ipcdetail::block_header::store_name_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 377 · function

```
void boost::interprocess::ipcdetail::block_header::store_name_length(name_len_t namelen)
```

AST · строки 377–382

```
379 Операция — ::new( reinterpret_cast<char*>(this) + this->name_length_offset() , boost_container_new_t() ) name_len_t(namelen)
```

<a id="sym-1670567"></a>

## boost::interprocess::ipcdetail::block_header::value_offset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 386 · function

```
size_type boost::interprocess::ipcdetail::block_header::value_offset()
```

AST · строки 386–387

```
387 Возвращает size_type(sizeof(block_header))
```

<a id="sym-1670568"></a>

## boost::interprocess::ipcdetail::block_header::name_offset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 390 · function

```
size_type boost::interprocess::ipcdetail::block_header::name_offset() const
```

AST · строки 390–391

```
391 Возвращает get_rounded_size(this->name_length_offset()+sizeof(name_len_t), CharAlign)
```

<a id="sym-1670569"></a>

## boost::interprocess::ipcdetail::block_header::name_length_offset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 393 · function

```
size_type boost::interprocess::ipcdetail::block_header::name_length_offset() const
```

AST · строки 393–396

```
395 Возвращает this->value_offset() + get_rounded_size(m_value_bytes, ::boost::move_detail::alignment_of<name_len_t>::value)
```

<a id="sym-1670570"></a>

## boost::interprocess::ipcdetail::intrusive_compare_key::intrusive_compare_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 411 · function

```
boost::interprocess::ipcdetail::intrusive_compare_key::intrusive_compare_key(const CharT * str_,std::size_t len_)
```

AST · строки 411–413

```
412 Инициализирует — : mp_str(str_), m_len(len_)
413 Пустое тело функции.
```

<a id="sym-1670571"></a>

## boost::interprocess::ipcdetail::intrusive_compare_key::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 415 · function

```
const CharT * boost::interprocess::ipcdetail::intrusive_compare_key::str() const
```

AST · строки 415–418

```
417 Возвращает mp_str
```

<a id="sym-1670572"></a>

## boost::interprocess::ipcdetail::intrusive_compare_key::len

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 420 · function

```
std::size_t boost::interprocess::ipcdetail::intrusive_compare_key::len() const
```

AST · строки 420–423

```
422 Возвращает m_len
```

<a id="sym-1670573"></a>

## boost::interprocess::ipcdetail::instance_t::instance_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 434 · function

```
boost::interprocess::ipcdetail::instance_t::instance_t()
```

AST · строки 434–434

```
434 Пустое тело функции.
```

<a id="sym-1670574"></a>

## boost::interprocess::ipcdetail::intrusive_value_type_impl::intrusive_value_type_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 459 · prototype

```
boost::interprocess::ipcdetail::intrusive_value_type_impl::intrusive_value_type_impl(const intrusive_value_type_impl &)
```

Комментарий исходника

```
Non-copyable
```

<a id="sym-1670575"></a>

## boost::interprocess::ipcdetail::intrusive_value_type_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 460 · prototype

```
intrusive_value_type_impl & boost::interprocess::ipcdetail::intrusive_value_type_impl::operator =(const intrusive_value_type_impl &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1670576"></a>

## boost::interprocess::ipcdetail::intrusive_value_type_impl::intrusive_value_type_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 467 · function

```
boost::interprocess::ipcdetail::intrusive_value_type_impl::intrusive_value_type_impl()
```

AST · строки 467–467

```
467 Пустое тело функции.
```

<a id="sym-1670577"></a>

## boost::interprocess::ipcdetail::intrusive_value_type_impl::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 469 · function

```
CharType * boost::interprocess::ipcdetail::intrusive_value_type_impl::name() const
```

AST · строки 469–470

```
470 Возвращает get_block_header()->template name<CharType>()
```

<a id="sym-1670578"></a>

## boost::interprocess::ipcdetail::intrusive_value_type_impl::name_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 472 · function

```
unsigned short boost::interprocess::ipcdetail::intrusive_value_type_impl::name_length() const
```

AST · строки 472–473

```
473 Возвращает get_block_header()->name_length()
```

<a id="sym-1670579"></a>

## boost::interprocess::ipcdetail::intrusive_value_type_impl::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 475 · function

```
void * boost::interprocess::ipcdetail::intrusive_value_type_impl::value() const
```

AST · строки 475–476

```
476 Возвращает get_block_header()->value()
```

<a id="sym-1670580"></a>

## boost::interprocess::ipcdetail::intrusive_value_type_impl::get_block_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 479 · function

```
const block_header_t * boost::interprocess::ipcdetail::intrusive_value_type_impl::get_block_header() const
```

Возвращает результат block_header_t::from_first_header с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 479–480

```
480 Возвращает block_header_t::from_first_header(this)
```

<a id="sym-1670581"></a>

## boost::interprocess::ipcdetail::char_ptr_holder::char_ptr_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 487 · function

```
boost::interprocess::ipcdetail::char_ptr_holder::char_ptr_holder(const CharType * name)
```

AST · строки 487–489

```
488 Инициализирует — : m_name(name)
489 Пустое тело функции.
```

<a id="sym-1670582"></a>

## boost::interprocess::ipcdetail::char_ptr_holder::char_ptr_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 491 · function

```
boost::interprocess::ipcdetail::char_ptr_holder::char_ptr_holder(const anonymous_instance_t *)
```

AST · строки 491–493

```
492 Инициализирует — : m_name(static_cast<CharType*>(0))
493 Пустое тело функции.
```

<a id="sym-1670583"></a>

## boost::interprocess::ipcdetail::char_ptr_holder::char_ptr_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 495 · function

```
boost::interprocess::ipcdetail::char_ptr_holder::char_ptr_holder(const unique_instance_t *)
```

AST · строки 495–497

```
496 Инициализирует — : m_name(reinterpret_cast<CharType*>(-1))
497 Пустое тело функции.
```

<a id="sym-1670584"></a>

## boost::interprocess::ipcdetail::char_ptr_holder::operator const CharType*

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 499 · function

```
boost::interprocess::ipcdetail::char_ptr_holder::operator const CharType*()
```

Границы Ctags · строки 499–500

```
500 Возвращает m_name
```

<a id="sym-1670585"></a>

## boost::interprocess::ipcdetail::char_ptr_holder::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 502 · function

```
const CharType * boost::interprocess::ipcdetail::char_ptr_holder::get() const
```

AST · строки 502–503

```
503 Возвращает m_name
```

<a id="sym-1670586"></a>

## boost::interprocess::ipcdetail::char_ptr_holder::is_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 505 · function

```
bool boost::interprocess::ipcdetail::char_ptr_holder::is_unique() const
```

AST · строки 505–506

```
506 Возвращает m_name == reinterpret_cast<CharType*>(-1)
```

<a id="sym-1670587"></a>

## boost::interprocess::ipcdetail::char_ptr_holder::is_anonymous

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 508 · function

```
bool boost::interprocess::ipcdetail::char_ptr_holder::is_anonymous() const
```

AST · строки 508–509

```
509 Возвращает m_name == static_cast<CharType*>(0)
```

<a id="sym-1670588"></a>

## boost::interprocess::ipcdetail::index_key::index_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 535 · function

```
boost::interprocess::ipcdetail::index_key::index_key(const char_type * nm,size_type length)
```

AST · строки 535–537

```
536 Инициализирует — : mp_str(nm), m_len(length)
537 Пустое тело функции.
```

<a id="sym-1670589"></a>

## boost::interprocess::ipcdetail::index_key::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 540 · function

```
bool boost::interprocess::ipcdetail::index_key::operator <(const index_key & right) const
```

AST · строки 540–546

```
542 Возвращает (m_len < right.m_len) || (m_len == right.m_len && std::char_traits<char_type>::compare (to_raw_pointer(mp_str),to_raw_pointer(right.mp_str), m_len) < 0)
```

<a id="sym-1670590"></a>

## boost::interprocess::ipcdetail::index_key::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 549 · function

```
bool boost::interprocess::ipcdetail::index_key::operator ==(const index_key & right) const
```

AST · строки 549–554

```
551 Возвращает m_len == right.m_len && std::char_traits<char_type>::compare (to_raw_pointer(mp_str), to_raw_pointer(right.mp_str), m_len) == 0
```

<a id="sym-1670591"></a>

## boost::interprocess::ipcdetail::index_key::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 556 · function

```
void boost::interprocess::ipcdetail::index_key::name(const CharT * nm)
```

Выполняет присваивание mp_str из nm. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 556–557

```
557 Записывает в mp_str значение nm
```

<a id="sym-1670592"></a>

## boost::interprocess::ipcdetail::index_key::name_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 559 · function

```
void boost::interprocess::ipcdetail::index_key::name_length(size_type len)
```

Выполняет присваивание m_len из len. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 559–560

```
560 Записывает в m_len значение len
```

<a id="sym-1670593"></a>

## boost::interprocess::ipcdetail::index_key::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 562 · function

```
const CharT * boost::interprocess::ipcdetail::index_key::name() const
```

Возвращает результат to_raw_pointer с аргументами mp_str. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 562–563

```
563 Возвращает to_raw_pointer(mp_str)
```

<a id="sym-1670594"></a>

## boost::interprocess::ipcdetail::index_key::name_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 565 · function

```
size_type boost::interprocess::ipcdetail::index_key::name_length() const
```

AST · строки 565–566

```
566 Возвращает m_len
```

<a id="sym-1670595"></a>

## boost::interprocess::ipcdetail::index_data::index_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 576 · function

```
boost::interprocess::ipcdetail::index_data::index_data(void * ptr)
```

AST · строки 576–576

```
576 Инициализирует — : m_ptr(ptr)
576 Пустое тело функции.
```

<a id="sym-1670596"></a>

## boost::interprocess::ipcdetail::index_data::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 578 · function

```
void * boost::interprocess::ipcdetail::index_data::value() const
```

AST · строки 578–579

```
579 Возвращает static_cast<void*>(to_raw_pointer(m_ptr))
```

<a id="sym-1670597"></a>

## boost::interprocess::ipcdetail::segment_manager_iterator_value_adaptor::segment_manager_iterator_value_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 616 · function

```
boost::interprocess::ipcdetail::segment_manager_iterator_value_adaptor::segment_manager_iterator_value_adaptor(const typename Iterator::value_type & val)
```

AST · строки 616–618

```
617 Инициализирует — : m_val(&val)
618 Пустое тело функции.
```

<a id="sym-1670598"></a>

## boost::interprocess::ipcdetail::segment_manager_iterator_value_adaptor::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 620 · function

```
const char_type * boost::interprocess::ipcdetail::segment_manager_iterator_value_adaptor::name() const
```

Возвращает результат m_val->name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 620–621

```
621 Возвращает m_val->name()
```

<a id="sym-1670599"></a>

## boost::interprocess::ipcdetail::segment_manager_iterator_value_adaptor::name_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 623 · function

```
unsigned short boost::interprocess::ipcdetail::segment_manager_iterator_value_adaptor::name_length() const
```

Возвращает результат m_val->name_length без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 623–624

```
624 Возвращает m_val->name_length()
```

<a id="sym-1670600"></a>

## boost::interprocess::ipcdetail::segment_manager_iterator_value_adaptor::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 626 · function

```
const void * boost::interprocess::ipcdetail::segment_manager_iterator_value_adaptor::value() const
```

Возвращает результат m_val->value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 626–627

```
627 Возвращает m_val->value()
```

<a id="sym-1670601"></a>

## boost::interprocess::ipcdetail::segment_manager_iterator_value_adaptor::segment_manager_iterator_value_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 643 · function

```
boost::interprocess::ipcdetail::segment_manager_iterator_value_adaptor::segment_manager_iterator_value_adaptor(const typename Iterator::value_type & val)
```

AST · строки 643–645

```
644 Инициализирует — : m_val(&val)
645 Пустое тело функции.
```

<a id="sym-1670602"></a>

## boost::interprocess::ipcdetail::segment_manager_iterator_value_adaptor::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 647 · function

```
const char_type * boost::interprocess::ipcdetail::segment_manager_iterator_value_adaptor::name() const
```

Возвращает результат m_val->first.name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 647–648

```
648 Возвращает m_val->first.name()
```

<a id="sym-1670603"></a>

## boost::interprocess::ipcdetail::segment_manager_iterator_value_adaptor::name_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 650 · function

```
size_type boost::interprocess::ipcdetail::segment_manager_iterator_value_adaptor::name_length() const
```

Возвращает результат m_val->first.name_length без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 650–651

```
651 Возвращает m_val->first.name_length()
```

<a id="sym-1670604"></a>

## boost::interprocess::ipcdetail::segment_manager_iterator_value_adaptor::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 653 · function

```
const void * boost::interprocess::ipcdetail::segment_manager_iterator_value_adaptor::value() const
```

AST · строки 653–657

```
655 Возвращает move_detail::force_ptr<block_header<size_type>*> (to_raw_pointer(m_val->second.m_ptr))->value()
```

<a id="sym-1670605"></a>

## boost::interprocess::ipcdetail::segment_manager_iterator_transform::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 667 · function

```
result_type boost::interprocess::ipcdetail::segment_manager_iterator_transform::operator ()(const T & arg) const
```

Возвращает результат result_type с аргументами arg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 667–668

```
668 Возвращает result_type(arg)
```

<a id="sym-1670606"></a>

## boost::interprocess::ipcdetail::null_or_bad_alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 673 · function

```
T * boost::interprocess::ipcdetail::null_or_bad_alloc(bool dothrow)
```

AST · строки 673–678

```
675 Если (dothrow)
676   Выбрасывает исключение — throw bad_alloc();
677 Возвращает 0
```

<a id="sym-1670607"></a>

## boost::interprocess::ipcdetail::null_or_already_exists

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 681 · function

```
T * boost::interprocess::ipcdetail::null_or_already_exists(bool dothrow)
```

AST · строки 681–686

```
683 Если (dothrow)
684   Выбрасывает исключение — throw interprocess_exception(already_exists_error);
685 Возвращает 0
```

<a id="sym-1670608"></a>

## boost::interprocess::ipcdetail_really_deep_namespace::dummy::dummy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/segment_manager_helper.hpp, строка 701 · function

```
boost::interprocess::ipcdetail_really_deep_namespace::dummy::dummy()
```

AST · строки 701–705

```
703 Операция — (void)anonymous_instance
704 Операция — (void)unique_instance
```

<a id="sym-1670609"></a>

## boost::interprocess::ipcdetail::shared_dir_constants::dir_separator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/shared_dir_helpers.hpp, строка 43 · function

```
char boost::interprocess::ipcdetail::shared_dir_constants::dir_separator()
```

AST · строки 43–44

```
44 Возвращает '/'
```

<a id="sym-1670610"></a>

## boost::interprocess::ipcdetail::shared_dir_constants::dir_interprocess

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/shared_dir_helpers.hpp, строка 46 · function

```
const char * boost::interprocess::ipcdetail::shared_dir_constants::dir_interprocess()
```

AST · строки 46–47

```
47 Возвращает "/boost_interprocess"
```

<a id="sym-1670611"></a>

## boost::interprocess::ipcdetail::shared_dir_constants::dir_separator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/shared_dir_helpers.hpp, строка 53 · function

```
wchar_t boost::interprocess::ipcdetail::shared_dir_constants::dir_separator()
```

AST · строки 53–54

```
54 Возвращает L'/'
```

<a id="sym-1670612"></a>

## boost::interprocess::ipcdetail::shared_dir_constants::dir_interprocess

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/shared_dir_helpers.hpp, строка 56 · function

```
const wchar_t * boost::interprocess::ipcdetail::shared_dir_constants::dir_interprocess()
```

AST · строки 56–57

```
57 Возвращает L"/boost_interprocess"
```

<a id="sym-1670613"></a>

## boost::interprocess::ipcdetail::windows_bootstamp::windows_bootstamp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/shared_dir_helpers.hpp, строка 66 · function

```
boost::interprocess::ipcdetail::windows_bootstamp::windows_bootstamp()
```

AST · строки 66–73

```
69 Если (!winapi::get_last_bootup_time(stamp))
70   Объявляет — error_info err = system_error_code();
71   Выбрасывает исключение — throw interprocess_exception(err);
```

<a id="sym-1670614"></a>

## boost::interprocess::ipcdetail::get_bootstamp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/shared_dir_helpers.hpp, строка 80 · function

```
void boost::interprocess::ipcdetail::get_bootstamp(std::basic_string<CharT> & s,bool add=false)
```

AST · строки 80–89

```
82 Объявляет — const windows_bootstamp<CharT> &bootstamp = windows_intermodule_singleton<windows_bootstamp<CharT> >::get();
83 Если (add)
84   Обновляет s операцией += с bootstamp.stamp
86 Иначе
87   Записывает в s значение bootstamp.stamp
```

<a id="sym-1670615"></a>

## boost::interprocess::ipcdetail::get_bootstamp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/shared_dir_helpers.hpp, строка 91 · function

```
void boost::interprocess::ipcdetail::get_bootstamp(std::string & s,bool add=false)
```

AST · строки 91–124

```
94 Объявляет — int request[2] = { CTL_KERN, KERN_BOOTTIME };
95 Объявляет — struct ::timeval result;
96 Объявляет — std::size_t result_len = sizeof result;
98 Если (::sysctl (request, 2, &result, &result_len, 0, 0) < 0)
99   Завершает вызов без значения
101 Объявляет — char bootstamp_str[256];
103 Объявляет — const char Characters [] = { '0', '1', '2', '3', '4', '5', '6', '7' , '8', '9', 'A', 'B', 'C', 'D', 'E', 'F' };
107 Объявляет — std::size_t char_counter = 0;
109 Объявляет — boost::uint32_t fields[2] = { boost::uint32_t(result.tv_sec), boost::uint32_t(result.tv_usec) };
110 Цикл — for(std::size_t field = 0; field != 2; ++field)
111   Цикл — for(std::size_t i = 0; i != sizeof(fields[0]); ++i)
112     Объявляет — const char *ptr = (const char *)&fields[field];
113     Записывает в bootstamp_str[char_counter++] значение Characters[(ptr[i]&0xF0)>>4]
114     Записывает в bootstamp_str[char_counter++] значение Characters[(ptr[i]&0x0F)]
117 Записывает в bootstamp_str[char_counter] значение 0
118 Если (add)
119   Обновляет s операцией += с bootstamp_str
121 Иначе
122   Записывает в s значение bootstamp_str
```

<a id="sym-1670616"></a>

## boost::interprocess::ipcdetail::get_shared_dir_root

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/shared_dir_helpers.hpp, строка 131 · function

```
void boost::interprocess::ipcdetail::get_shared_dir_root(std::basic_string<CharT> & dir_path)
```

AST · строки 131–146

```
133 Ветка препроцессора — #if defined (BOOST_INTERPROCESS_WINDOWS)
134   Вызывает winapi::get_shared_documents_folder(dir_path)
135   Ветка препроцессора — #else
136     Записывает в dir_path значение "/tmp"
140 Если (dir_path.empty())
141   Объявляет — error_info err = system_error_code();
142   Выбрасывает исключение — throw interprocess_exception(err);
145 Обновляет dir_path операцией += с shared_dir_constants<CharT>::dir_interprocess()
```

<a id="sym-1670617"></a>

## boost::interprocess::ipcdetail::get_shared_dir

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/shared_dir_helpers.hpp, строка 156 · prototype

```
void boost::interprocess::ipcdetail::get_shared_dir(std::string & shared_dir)
```

[Разбор связанной реализации](symbols-1671.md#sym-1670619)

Комментарий исходника

```
When BOOST_INTERPROCESS_SHARED_DIR_FUNC is defined, users have to implement
get_shared_dir
```

<a id="sym-1670618"></a>

## boost::interprocess::ipcdetail::get_shared_dir

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/shared_dir_helpers.hpp, строка 160 · prototype

```
void boost::interprocess::ipcdetail::get_shared_dir(std::wstring & shared_dir)
```

[Разбор связанной реализации](symbols-1671.md#sym-1670620)

Комментарий исходника

```
When BOOST_INTERPROCESS_SHARED_DIR_FUNC is defined, users have to implement
get_shared_dir
```

<a id="sym-1670619"></a>

## boost::interprocess::ipcdetail::get_shared_dir

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/shared_dir_helpers.hpp, строка 166 · function

```
void boost::interprocess::ipcdetail::get_shared_dir(std::string & shared_dir)
```

Выполняет присваивание shared_dir из BOOST_INTERPROCESS_SHARED_DIR_PATH. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 166–169

```
168 Записывает в shared_dir значение BOOST_INTERPROCESS_SHARED_DIR_PATH
```

<a id="sym-1670620"></a>

## boost::interprocess::ipcdetail::get_shared_dir

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/shared_dir_helpers.hpp, строка 175 · function

```
void boost::interprocess::ipcdetail::get_shared_dir(std::wstring & shared_dir)
```

Выполняет присваивание shared_dir из BOOST_INTERPROCESS_SHARED_DIR_WPATH. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 175–178

```
177 Записывает в shared_dir значение BOOST_INTERPROCESS_SHARED_DIR_WPATH
```

<a id="sym-1670621"></a>

## boost::interprocess::ipcdetail::get_shared_dir

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/shared_dir_helpers.hpp, строка 183 · function

```
void boost::interprocess::ipcdetail::get_shared_dir(std::basic_string<CharT> & shared_dir)
```

AST · строки 183–190

```
185 Вызывает get_shared_dir_root(shared_dir)
186 Ветка препроцессора — #if defined(BOOST_INTERPROCESS_HAS_KERNEL_BOOTTIME)
187   Обновляет shared_dir операцией += с shared_dir_constants<CharT>::dir_separator()
188   Вызывает get_bootstamp(shared_dir, true)
```

<a id="sym-1670622"></a>

## boost::interprocess::ipcdetail::shared_filepath

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/shared_dir_helpers.hpp, строка 194 · function

```
void boost::interprocess::ipcdetail::shared_filepath(const CharT * filename,std::basic_string<CharT> & filepath)
```

AST · строки 194–199

```
196 Вызывает get_shared_dir(filepath)
197 Обновляет filepath операцией += с shared_dir_constants<CharT>::dir_separator()
198 Обновляет filepath операцией += с filename
```

<a id="sym-1670623"></a>

## boost::interprocess::ipcdetail::create_shared_dir_and_clean_old

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/shared_dir_helpers.hpp, строка 202 · function

```
void boost::interprocess::ipcdetail::create_shared_dir_and_clean_old(std::basic_string<CharT> & shared_dir)
```

AST · строки 202–233

```
204 Ветка препроцессора — #if defined(BOOST_INTERPROCESS_SHARED_DIR_PATH) || defined(BOOST_INTERPROCESS_SHARED_DIR_FUNC)
205   Вызывает get_shared_dir(shared_dir)
206   Ветка препроцессора — #else
208     Объявляет — std::basic_string<CharT> root_shared_dir;
209     Вызывает get_shared_dir_root(root_shared_dir)
212     Если (!open_or_create_shared_directory(root_shared_dir.c_str()))
213       Объявляет — error_info info(system_error_code());
214       Выбрасывает исключение — throw interprocess_exception(info);
217     Ветка препроцессора — #if defined(BOOST_INTERPROCESS_HAS_KERNEL_BOOTTIME)
218       Вызывает get_shared_dir(shared_dir)
221       Если (!open_or_create_shared_directory(shared_dir.c_str()))
222         Объявляет — error_info info(system_error_code());
223         Выбрасывает исключение — throw interprocess_exception(info);
226       Объявляет — std::basic_string<CharT> subdir = shared_dir;
227       Вызывает subdir.erase(0, root_shared_dir.size()+1)
228       Вызывает delete_subdirectories(root_shared_dir, subdir.c_str())
229       Ветка препроцессора — #else
230         Записывает в shared_dir значение root_shared_dir
```

<a id="sym-1670624"></a>

## boost::interprocess::ipcdetail::create_shared_dir_cleaning_old_and_get_filepath

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/shared_dir_helpers.hpp, строка 236 · function

```
void boost::interprocess::ipcdetail::create_shared_dir_cleaning_old_and_get_filepath(const CharT * filename,std::basic_string<CharT> & shared_dir)
```

AST · строки 236–241

```
238 Вызывает create_shared_dir_and_clean_old(shared_dir)
239 Обновляет shared_dir операцией += с shared_dir_constants<CharT>::dir_separator()
240 Обновляет shared_dir операцией += с filename
```

<a id="sym-1670625"></a>

## boost::interprocess::ipcdetail::add_leading_slash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/shared_dir_helpers.hpp, строка 244 · function

```
void boost::interprocess::ipcdetail::add_leading_slash(const CharT * name,std::basic_string<CharT> & new_name)
```

AST · строки 244–250

```
246 Если (name[0] != shared_dir_constants<CharT>::dir_separator())
247   Записывает в new_name значение shared_dir_constants<CharT>::dir_separator()
249 Обновляет new_name операцией += с name
```

<a id="sym-1670626"></a>

## boost::interprocess::simple_swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/simple_swap.hpp, строка 24 · function

```
void boost::interprocess::simple_swap(T & x,T & y)
```

AST · строки 24–25

```
25 Объявляет — T tmp(x);
25 Записывает в x значение y
25 Записывает в y значение tmp
```

<a id="sym-1670627"></a>

## boost::interprocess::ipcdetail::interprocess_gmtime

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/timed_utils.hpp, строка 93 · function

```
std::tm * boost::interprocess::ipcdetail::interprocess_gmtime(const std::time_t * t,std::tm * result)
```

AST · строки 93–106

```
96 Ветка препроцессора — #if defined(__VMS) && __INITIAL_POINTER_SIZE == 64
97   Объявляет — std::tm tmp;
98   Если (!gmtime_r(t,&tmp))
99     Записывает в result значение 0
100   Иначе
101     Записывает в *result значение tmp
102   Ветка препроцессора — #else
103     Записывает в result значение gmtime_r(t, result)
105 Возвращает result
```

<a id="sym-1670628"></a>

## boost::interprocess::ipcdetail::interprocess_gmtime

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/timed_utils.hpp, строка 118 · function

```
std::tm * boost::interprocess::ipcdetail::interprocess_gmtime(const std::time_t * t,std::tm * result)
```

AST · строки 118–122

```
120 Записывает в result значение std::gmtime(t)
121 Возвращает result
```

<a id="sym-1670629"></a>

## boost::interprocess::ipcdetail::file_time_to_microseconds

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/timed_utils.hpp, строка 138 · function

```
boost::uint64_t boost::interprocess::ipcdetail::file_time_to_microseconds(const boost::winapi::FILETIME_ & ft)
```

AST · строки 138–149

```
142 Объявляет — const boost::uint64_t shift = 116444736000000000ULL;
145 Объявляет — boost::uint64_t ft_as_integer = (static_cast< boost::uint64_t >(ft.dwHighDateTime) << 32) | static_cast< boost::uint64_t >(ft.dwLowDateTime);
147 Обновляет ft_as_integer операцией -= с shift
148 Возвращает (ft_as_integer / 10U)
```

<a id="sym-1670630"></a>

## boost::interprocess::ipcdetail::universal_time_u64_us

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/timed_utils.hpp, строка 152 · function

```
boost::uint64_t boost::interprocess::ipcdetail::universal_time_u64_us()
```

AST · строки 152–168

```
154 Ветка препроцессора — #ifdef BOOST_HAS_GETTIMEOFDAY
155   Объявляет — timeval tv;
156   Вызывает gettimeofday(&tv, 0)
157   Объявляет — boost::uint64_t micros = boost::uint64_t(tv.tv_sec)*1000000u;
158   Обновляет micros операцией += с (boost::uint64_t)tv.tv_usec
159   Ветка препроцессора — #elif defined(BOOST_HAS_FTIME)
160     Объявляет — boost::winapi::FILETIME_ ft;
161     Вызывает boost::winapi::GetSystemTimeAsFileTime(&ft)
162     Объявляет — boost::uint64_t micros = file_time_to_microseconds(ft);
164     Ветка препроцессора — #else
165       Операция — #error "Unsupported date-time error: neither gettimeofday nor FILETIME support is detected"
167 Возвращает micros
```

<a id="sym-1670631"></a>

## boost::interprocess::ipcdetail::microsec_clock::universal_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/timed_utils.hpp, строка 185 · function

```
time_point boost::interprocess::ipcdetail::microsec_clock::universal_time()
```

AST · строки 185–222

```
187 Ветка препроцессора — #ifdef BOOST_HAS_GETTIMEOFDAY
188   Объявляет — timeval tv;
189   Вызывает gettimeofday(&tv, 0)
190   Объявляет — std::time_t t = tv.tv_sec;
191   Объявляет — boost::uint32_t sub_sec = static_cast<boost::uint32_t>(tv.tv_usec);
192   Ветка препроцессора — #elif defined(BOOST_HAS_FTIME)
193     Объявляет — boost::winapi::FILETIME_ ft;
194     Вызывает boost::winapi::GetSystemTimeAsFileTime(&ft)
195     Объявляет — boost::uint64_t micros = file_time_to_microseconds(ft);
197     Объявляет — std::time_t t = static_cast<std::time_t>(micros / 1000000UL);
199     Объявляет — boost::uint32_t sub_sec = static_cast<boost::uint32_t>(micros % 1000000UL);
200     Ветка препроцессора — #else
201       Операция — #error "Unsupported date-time error: neither gettimeofday nor FILETIME support is detected"
204 Объявляет — std::tm curr;
205 Объявляет — std::tm* curr_ptr = interprocess_gmtime(&t, &curr);
206 Объявляет — date_type d(static_cast< typename date_type::year_type::value_type >(curr_ptr->tm_year + 1900), static_cast< typename date_type::month_type::value_type >(curr_ptr->tm_mon + 1), static_cast< typename date_type::day_type::value_type >(curr_ptr->tm_mday));
214 Объявляет — unsigned adjust = static_cast< unsigned >(resolution_traits_type::res_adjust() / 1000000);
216 Объявляет — time_duration_type td(static_cast< typename time_duration_type::hour_type >(curr_ptr->tm_hour), static_cast< typename time_duration_type::min_type >(curr_ptr->tm_min), static_cast< typename time_duration_type::sec_type >(curr_ptr->tm_sec), static_cast< typename time_duration_type::fractional_seconds_type >(sub_sec * adjust) );
221 Возвращает time_point(d,td)
```

<a id="sym-1670632"></a>

## boost::interprocess::ipcdetail::microsec_clock::universal_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/timed_utils.hpp, строка 231 · function

```
time_point boost::interprocess::ipcdetail::microsec_clock::universal_time()
```

Возвращает результат TimePoint::clock::now без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 231–232

```
232 Возвращает TimePoint::clock::now()
```

<a id="sym-1670633"></a>

## boost::interprocess::ipcdetail::is_pos_infinity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/timed_utils.hpp, строка 237 · function

```
bool boost::interprocess::ipcdetail::is_pos_infinity(const TimePoint & abs_time,typename enable_if_ptime<TimePoint>::type * =0)
```

Возвращает результат abs_time.is_pos_infinity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–240

```
239 Возвращает abs_time.is_pos_infinity()
```

<a id="sym-1670634"></a>

## boost::interprocess::ipcdetail::is_pos_infinity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/timed_utils.hpp, строка 243 · function

```
bool boost::interprocess::ipcdetail::is_pos_infinity(const TimePoint &,typename disable_if_ptime<TimePoint>::type * =0)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 243–246

```
245 Возвращает false
```

<a id="sym-1670635"></a>

## boost::interprocess::ipcdetail::duration_to_milliseconds

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/timed_utils.hpp, строка 251 · function

```
boost::uint64_t boost::interprocess::ipcdetail::duration_to_milliseconds(const Duration & abs_time,typename enable_if_ptime_duration<Duration>::type * =0)
```

AST · строки 251–254

```
253 Возвращает static_cast<boost::uint64_t>(abs_time.total_milliseconds())
```

<a id="sym-1670636"></a>

## boost::interprocess::ipcdetail::duration_to_milliseconds

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/timed_utils.hpp, строка 257 · function

```
boost::uint64_t boost::interprocess::ipcdetail::duration_to_milliseconds(const Duration & d,typename enable_if_duration<Duration>::type * =0)
```

AST · строки 257–261

```
259 Объявляет — const double factor = double(Duration::period::num)*1000.0/double(Duration::period::den);
260 Возвращает static_cast<boost::uint64_t>(double(d.count())*factor)
```

<a id="sym-1670637"></a>

## boost::interprocess::ipcdetail::duration_to_milliseconds

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/timed_utils.hpp, строка 264 · function

```
boost::uint64_t boost::interprocess::ipcdetail::duration_to_milliseconds(const Duration & d,typename enable_if_usduration<Duration>::type * =0)
```

AST · строки 264–267

```
266 Возвращает d.get_microsecs()/1000u
```

<a id="sym-1670638"></a>

## boost::interprocess::ipcdetail::is_same::is_same_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/type_traits.hpp, строка 140 · prototype

```
yes_type boost::interprocess::ipcdetail::is_same::is_same_tester(V *,V *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1670639"></a>

## boost::interprocess::ipcdetail::is_same::is_same_tester

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/type_traits.hpp, строка 141 · prototype

```
no_type boost::interprocess::ipcdetail::is_same::is_same_tester(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1670640"></a>

## boost::interprocess::ipcdetail::to_raw_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/utilities.hpp, строка 44 · function

```
T * boost::interprocess::ipcdetail::to_raw_pointer(T * p)
```

AST · строки 44–45

```
45 Возвращает p
```

<a id="sym-1670641"></a>

## boost::interprocess::ipcdetail::to_raw_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/utilities.hpp, строка 49 · function

```
boost::intrusive::pointer_traits<Pointer>::element_type * boost::interprocess::ipcdetail::to_raw_pointer(const Pointer & p)
```

AST с фрагментами · строки 49–50

```
50 Возвращает boost::interprocess::ipcdetail::to_raw_pointer(p.operator->())
```

<a id="sym-1670642"></a>

## boost::interprocess::ipcdetail::get_rounded_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/utilities.hpp, строка 54 · function

```
SizeType boost::interprocess::ipcdetail::get_rounded_size(SizeType orig_size,SizeType round_to)
```

AST · строки 54–57

```
56 Возвращает ((orig_size-1)/round_to+1)*round_to
```

<a id="sym-1670643"></a>

## boost::interprocess::ipcdetail::get_truncated_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/utilities.hpp, строка 61 · function

```
SizeType boost::interprocess::ipcdetail::get_truncated_size(SizeType orig_size,SizeType multiple)
```

AST · строки 61–64

```
63 Возвращает orig_size/multiple*multiple
```

<a id="sym-1670644"></a>

## boost::interprocess::ipcdetail::get_rounded_size_po2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/utilities.hpp, строка 68 · function

```
SizeType boost::interprocess::ipcdetail::get_rounded_size_po2(SizeType orig_size,SizeType round_to)
```

AST · строки 68–71

```
70 Возвращает ((orig_size-1)&(~(round_to-1))) + round_to
```

<a id="sym-1670645"></a>

## boost::interprocess::ipcdetail::get_truncated_size_po2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/utilities.hpp, строка 75 · function

```
SizeType boost::interprocess::ipcdetail::get_truncated_size_po2(SizeType orig_size,SizeType multiple)
```

AST · строки 75–78

```
77 Возвращает (orig_size & (~(multiple-1)))
```

<a id="sym-1670646"></a>

## boost::interprocess::addressof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/utilities.hpp, строка 127 · function

```
BOOST_INTERPROCESS_FORCEINLINE T * boost::interprocess::addressof(T & v)
```

AST · строки 127–131

```
129 Возвращает reinterpret_cast<T*>( &const_cast<char&>(reinterpret_cast<const volatile char &>(v)))
```

<a id="sym-1670647"></a>

## boost::interprocess::multiplication_overflows

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/utilities.hpp, строка 140 · function

```
bool boost::interprocess::multiplication_overflows(SizeType a,SizeType b)
```

AST · строки 140–148

```
142 Объявляет — const SizeType sqrt_size_max = sqrt_size_type_max<SizeType>::value;
143 Возвращает //Fast runtime check ( (a | b) > sqrt_size_max && //Slow division check b && a > SizeType(-1)/b )
```

<a id="sym-1670648"></a>

## boost::interprocess::size_overflows

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/utilities.hpp, строка 151 · function

```
BOOST_INTERPROCESS_FORCEINLINE bool boost::interprocess::size_overflows(SizeType count)
```

AST · строки 151–157

```
154 Вызывает BOOST_INTERPROCESS_STATIC_ASSERT(SztSizeOfType <= SizeType(-1))
156 Возвращает multiplication_overflows(SizeType(SztSizeOfType), count)
```

<a id="sym-1670649"></a>

## boost::interprocess::pointer_offset_caster::pointer_offset_caster

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/utilities.hpp, строка 166 · function

```
BOOST_INTERPROCESS_FORCEINLINE boost::interprocess::pointer_offset_caster::pointer_offset_caster(OffsetType off)
```

Границы Ctags · строки 166–168

```
168 Пустое тело функции.
```

<a id="sym-1670650"></a>

## boost::interprocess::pointer_offset_caster::pointer_offset_caster

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/utilities.hpp, строка 170 · function

```
BOOST_INTERPROCESS_FORCEINLINE boost::interprocess::pointer_offset_caster::pointer_offset_caster(const volatile T * p)
```

Границы Ctags · строки 170–172

```
172 Пустое тело функции.
```

<a id="sym-1670651"></a>

## boost::interprocess::pointer_offset_caster::offset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/utilities.hpp, строка 174 · function

```
BOOST_INTERPROCESS_FORCEINLINE OffsetType boost::interprocess::pointer_offset_caster::offset() const
```

AST · строки 174–175

```
175 Возвращает m_offset
```

<a id="sym-1670652"></a>

## boost::interprocess::pointer_offset_caster::pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/utilities.hpp, строка 177 · function

```
BOOST_INTERPROCESS_FORCEINLINE T * boost::interprocess::pointer_offset_caster::pointer() const
```

AST · строки 177–178

```
178 Возвращает reinterpret_cast<T*>(m_offset)
```

<a id="sym-1670653"></a>

## boost::interprocess::sum_overflows

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/utilities.hpp, строка 186 · function

```
bool boost::interprocess::sum_overflows(SizeType a,SizeType b)
```

AST · строки 186–187

```
187 Возвращает SizeType(-1) - a < b
```

<a id="sym-1670654"></a>

## boost::interprocess::value_eraser::value_eraser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/utilities.hpp, строка 194 · function

```
boost::interprocess::value_eraser::value_eraser(Cont & cont,typename Cont::iterator it)
```

AST · строки 194–195

```
195 Инициализирует — : m_cont(cont), m_index_it(it), m_erase(true)
195 Пустое тело функции.
```

<a id="sym-1670655"></a>

## boost::interprocess::value_eraser::~value_eraser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/utilities.hpp, строка 196 · function

```
boost::interprocess::value_eraser::~value_eraser()
```

AST · строки 196–197

```
197 Если (m_erase)
197   Вызывает m_cont.erase(m_index_it)
```

<a id="sym-1670656"></a>

## boost::interprocess::value_eraser::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/utilities.hpp, строка 199 · function

```
BOOST_INTERPROCESS_FORCEINLINE void boost::interprocess::value_eraser::release()
```

Выполняет присваивание m_erase из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 199–199

```
199 Записывает в m_erase значение false
```

<a id="sym-1670657"></a>

## boost::interprocess::is_ptr_aligned

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/utilities.hpp, строка 208 · function

```
bool boost::interprocess::is_ptr_aligned(T * ptr)
```

AST · строки 208–211

```
210 Возвращает (((std::size_t)ptr) % ::boost::container::dtl::alignment_of<T>::value) == 0
```

<a id="sym-1670658"></a>

## boost::interprocess::is_ptr_aligned

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/utilities.hpp, строка 213 · function

```
bool boost::interprocess::is_ptr_aligned(const volatile void * ptr,std::size_t align)
```

AST · строки 213–216

```
215 Возвращает (((std::size_t)ptr) % align) == 0
```

<a id="sym-1670659"></a>

## SetLastError

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 324 · prototype

```
BOOST_SYMBOL_IMPORT BOOST_WINAPI_DETAIL_VOID BOOST_WINAPI_WINAPI_CC SetLastError(boost::winapi::DWORD_ dwErrCode)
```

[Одноимённые определения макроса](macros.md#macro-1850)

Комментарий исходника

```
Error handling
```

<a id="sym-1670660"></a>

## GetFileType

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 327 · prototype

```
BOOST_SYMBOL_IMPORT boost::winapi::DWORD_ BOOST_WINAPI_WINAPI_CC GetFileType(boost::winapi::HANDLE_ hTemplateFile)
```

Комментарий исходника

```
File management
```

<a id="sym-1670661"></a>

## FlushFileBuffers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 328 · prototype

```
BOOST_SYMBOL_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC FlushFileBuffers(boost::winapi::HANDLE_ hFile)
```

Реализация для этой записи пока не установлена.

<a id="sym-1670662"></a>

## CreateThread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 332 · prototype

```
BOOST_SYMBOL_IMPORT boost::winapi::HANDLE_ BOOST_WINAPI_WINAPI_CC CreateThread(::_SECURITY_ATTRIBUTES * lpThreadAttributes,boost::winapi::SIZE_T_ dwStackSize,boost::ipwinapiext::LPTHREAD_START_ROUTINE_ lpStartAddress,boost::winapi::LPVOID_ lpParameter,boost::winapi::DWORD_ dwCreationFlags,boost::winapi::LPDWORD_ lpThreadId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1670663"></a>

## VirtualLock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 342 · prototype

```
BOOST_SYMBOL_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC VirtualLock(boost::winapi::LPVOID_ lpAddress,boost::winapi::SIZE_T_ dwSize)
```

Комментарий исходника

```
Virtual Memory
```

<a id="sym-1670664"></a>

## VirtualUnlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 343 · prototype

```
BOOST_SYMBOL_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC VirtualUnlock(boost::winapi::LPVOID_ lpAddress,boost::winapi::SIZE_T_ dwSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1670665"></a>

## VirtualProtect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 344 · prototype

```
BOOST_SYMBOL_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC VirtualProtect(boost::winapi::LPVOID_ lpAddress,boost::winapi::SIZE_T_ dwSize,boost::winapi::DWORD_ flNewProtect,boost::winapi::PDWORD_ lpflOldProtect)
```

Реализация для этой записи пока не установлена.

<a id="sym-1670666"></a>

## BOOST_WINAPI_DETAIL_DECLARE_HANDLE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 347 · prototype

```
BOOST_WINAPI_DETAIL_DECLARE_HANDLE(HKEY)
```

[Одноимённые определения макроса](macros.md#macro-154)

Комментарий исходника

```
registry.hpp
```

<a id="sym-1670667"></a>

## RegOpenKeyExA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 350 · prototype

```
BOOST_SYMBOL_IMPORT boost::ipwinapiext::LSTATUS BOOST_WINAPI_WINAPI_CC RegOpenKeyExA(::HKEY hKey,const char * lpSubKey,boost::winapi::DWORD_ ulOptions,boost::winapi::DWORD_ samDesired,::HKEY * phkResult)
```

Реализация для этой записи пока не установлена.

<a id="sym-1670668"></a>

## RegOpenKeyExW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 352 · prototype

```
BOOST_SYMBOL_IMPORT boost::ipwinapiext::LSTATUS BOOST_WINAPI_WINAPI_CC RegOpenKeyExW(::HKEY hKey,const wchar_t * lpSubKey,boost::winapi::DWORD_ ulOptions,boost::winapi::DWORD_ samDesired,::HKEY * phkResult)
```

Реализация для этой записи пока не установлена.

<a id="sym-1670669"></a>

## RegQueryValueExA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 354 · prototype

```
BOOST_SYMBOL_IMPORT boost::ipwinapiext::LSTATUS BOOST_WINAPI_WINAPI_CC RegQueryValueExA(::HKEY hKey,const char * lpValueName,boost::winapi::DWORD_ * lpReserved,boost::winapi::DWORD_ * lpType,boost::winapi::BYTE_ * lpData,boost::winapi::DWORD_ * lpcbData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1670670"></a>

## RegQueryValueExW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 356 · prototype

```
BOOST_SYMBOL_IMPORT boost::ipwinapiext::LSTATUS BOOST_WINAPI_WINAPI_CC RegQueryValueExW(::HKEY hKey,const wchar_t * lpValueName,boost::winapi::DWORD_ * lpReserved,boost::winapi::DWORD_ * lpType,boost::winapi::BYTE_ * lpData,boost::winapi::DWORD_ * lpcbData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1670671"></a>

## RegCloseKey

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 358 · prototype

```
BOOST_SYMBOL_IMPORT boost::ipwinapiext::LSTATUS BOOST_WINAPI_WINAPI_CC RegCloseKey(::HKEY hKey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1670672"></a>

## OpenEventLogA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 362 · prototype

```
BOOST_SYMBOL_IMPORT boost::winapi::HANDLE_ BOOST_WINAPI_WINAPI_CC OpenEventLogA(const char * lpUNCServerName,const char * lpSourceName)
```

Комментарий исходника

```
Event Log
```

<a id="sym-1670673"></a>

## OpenEventLogW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 363 · prototype

```
BOOST_SYMBOL_IMPORT boost::winapi::HANDLE_ BOOST_WINAPI_WINAPI_CC OpenEventLogW(const wchar_t * lpUNCServerName,const wchar_t * lpSourceName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1670674"></a>

## CloseEventLog

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 364 · prototype

```
BOOST_SYMBOL_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC CloseEventLog(boost::winapi::HANDLE_ hEventLog)
```

Реализация для этой записи пока не установлена.

<a id="sym-1670675"></a>

## ReadEventLogA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 365 · prototype

```
BOOST_SYMBOL_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC ReadEventLogA(boost::winapi::HANDLE_ hEventLog,boost::winapi::DWORD_ dwReadFlags,boost::winapi::DWORD_ dwRecordOffset,void * lpBuffer,boost::winapi::DWORD_ nNumberOfBytesToRead,boost::winapi::DWORD_ * pnBytesRead,boost::winapi::DWORD_ * pnMinNumberOfBytesNeeded)
```

Реализация для этой записи пока не установлена.

<a id="sym-1670676"></a>

## ReadEventLogW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 368 · prototype

```
BOOST_SYMBOL_IMPORT boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC ReadEventLogW(boost::winapi::HANDLE_ hEventLog,boost::winapi::DWORD_ dwReadFlags,boost::winapi::DWORD_ dwRecordOffset,void * lpBuffer,boost::winapi::DWORD_ nNumberOfBytesToRead,boost::winapi::DWORD_ * pnBytesRead,boost::winapi::DWORD_ * pnMinNumberOfBytesNeeded)
```

Реализация для этой записи пока не установлена.

<a id="sym-1670677"></a>

## boost::ipwinapiext::CreateThread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 384 · function

```
BOOST_FORCEINLINE boost::winapi::HANDLE_ boost::ipwinapiext::CreateThread(boost::winapi::SECURITY_ATTRIBUTES_ * lpThreadAttributes,boost::winapi::SIZE_T_ dwStackSize,boost::ipwinapiext::LPTHREAD_START_ROUTINE_ lpStartAddress,boost::winapi::LPVOID_ lpParameter,boost::winapi::DWORD_ dwCreationFlags,boost::winapi::LPDWORD_ lpThreadId)
```

Границы Ctags · строки 384–396

```
393 Возвращает ::CreateThread( reinterpret_cast< ::_SECURITY_ATTRIBUTES* >(lpThreadAttributes) , dwStackSize, lpStartAddress , lpParameter, dwCreationFlags, lpThreadId)
```

<a id="sym-1670678"></a>

## boost::ipwinapiext::SetLastError

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 399 · function

```
BOOST_FORCEINLINE BOOST_WINAPI_DETAIL_VOID boost::ipwinapiext::SetLastError(boost::winapi::DWORD_ dwErrCode)
```

AST · строки 399–400

```
400 Вызывает ::SetLastError(dwErrCode)
```

<a id="sym-1670679"></a>

## boost::ipwinapiext::GetFileType

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 403 · function

```
BOOST_FORCEINLINE boost::winapi::DWORD_ boost::ipwinapiext::GetFileType(boost::winapi::HANDLE_ hTemplateFile)
```

Границы Ctags · строки 403–404

```
404 Возвращает ::GetFileType(hTemplateFile)
```

<a id="sym-1670680"></a>

## boost::ipwinapiext::FlushFileBuffers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 406 · function

```
BOOST_FORCEINLINE boost::winapi::BOOL_ boost::ipwinapiext::FlushFileBuffers(boost::winapi::HANDLE_ hFile)
```

Границы Ctags · строки 406–407

```
407 Возвращает ::FlushFileBuffers(hFile)
```

<a id="sym-1670681"></a>

## boost::ipwinapiext::VirtualLock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 410 · function

```
BOOST_FORCEINLINE boost::winapi::BOOL_ boost::ipwinapiext::VirtualLock(boost::winapi::LPVOID_ lpAddress,boost::winapi::SIZE_T_ dwSize)
```

Границы Ctags · строки 410–411

```
411 Возвращает ::VirtualLock(lpAddress, dwSize)
```

<a id="sym-1670682"></a>

## boost::ipwinapiext::VirtualUnlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 413 · function

```
BOOST_FORCEINLINE boost::winapi::BOOL_ boost::ipwinapiext::VirtualUnlock(boost::winapi::LPVOID_ lpAddress,boost::winapi::SIZE_T_ dwSize)
```

Границы Ctags · строки 413–414

```
414 Возвращает ::VirtualUnlock(lpAddress, dwSize)
```

<a id="sym-1670683"></a>

## boost::ipwinapiext::VirtualProtect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 416 · function

```
BOOST_FORCEINLINE boost::winapi::BOOL_ boost::ipwinapiext::VirtualProtect(boost::winapi::LPVOID_ lpAddress,boost::winapi::SIZE_T_ dwSize,boost::winapi::DWORD_ flNewProtect,boost::winapi::PDWORD_ lpflOldProtect)
```

Границы Ctags · строки 416–418

```
418 Возвращает ::VirtualProtect(lpAddress, dwSize, flNewProtect, lpflOldProtect)
```

<a id="sym-1670684"></a>

## boost::ipwinapiext::RegOpenKeyExA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 421 · function

```
BOOST_FORCEINLINE boost::ipwinapiext::LSTATUS boost::ipwinapiext::RegOpenKeyExA(boost::ipwinapiext::HKEY_ hKey,const char * lpSubKey,boost::winapi::DWORD_ ulOptions,boost::winapi::DWORD_ samDesired,boost::ipwinapiext::HKEY_ * phkResult)
```

Границы Ctags · строки 421–425

```
424 Возвращает ::RegOpenKeyExA(reinterpret_cast< ::HKEY >(hKey), lpSubKey, ulOptions, samDesired, reinterpret_cast< ::HKEY* >(phkResult))
```

<a id="sym-1670685"></a>

## boost::ipwinapiext::RegOpenKeyExW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 427 · function

```
BOOST_FORCEINLINE boost::ipwinapiext::LSTATUS boost::ipwinapiext::RegOpenKeyExW(boost::ipwinapiext::HKEY_ hKey,const wchar_t * lpSubKey,boost::winapi::DWORD_ ulOptions,boost::winapi::DWORD_ samDesired,boost::ipwinapiext::HKEY_ * phkResult)
```

Границы Ctags · строки 427–431

```
430 Возвращает ::RegOpenKeyExW(reinterpret_cast< ::HKEY >(hKey), lpSubKey, ulOptions, samDesired, reinterpret_cast< ::HKEY* >(phkResult))
```

<a id="sym-1670686"></a>

## boost::ipwinapiext::RegQueryValueExA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 433 · function

```
BOOST_FORCEINLINE boost::ipwinapiext::LSTATUS boost::ipwinapiext::RegQueryValueExA(boost::ipwinapiext::HKEY_ hKey,const char * lpValueName,boost::winapi::DWORD_ * lpReserved,boost::winapi::DWORD_ * lpType,boost::winapi::BYTE_ * lpData,boost::winapi::DWORD_ * lpcbData)
```

Границы Ctags · строки 433–437

```
436 Возвращает ::RegQueryValueExA(reinterpret_cast< ::HKEY >(hKey), lpValueName, lpReserved, lpType, lpData, lpcbData)
```

<a id="sym-1670687"></a>

## boost::ipwinapiext::RegQueryValueExW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 439 · function

```
BOOST_FORCEINLINE boost::ipwinapiext::LSTATUS boost::ipwinapiext::RegQueryValueExW(boost::ipwinapiext::HKEY_ hKey,const wchar_t * lpValueName,boost::winapi::DWORD_ * lpReserved,boost::winapi::DWORD_ * lpType,boost::winapi::BYTE_ * lpData,boost::winapi::DWORD_ * lpcbData)
```

Границы Ctags · строки 439–443

```
442 Возвращает ::RegQueryValueExW(reinterpret_cast< ::HKEY >(hKey), lpValueName, lpReserved, lpType, lpData, lpcbData)
```

<a id="sym-1670688"></a>

## boost::ipwinapiext::RegCloseKey

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 445 · function

```
BOOST_FORCEINLINE boost::ipwinapiext::LSTATUS boost::ipwinapiext::RegCloseKey(boost::ipwinapiext::HKEY_ hKey)
```

Границы Ctags · строки 445–448

```
447 Возвращает ::RegCloseKey(reinterpret_cast< ::HKEY >(hKey))
```

<a id="sym-1670689"></a>

## boost::ipwinapiext::GetSystemInfo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 450 · function

```
BOOST_FORCEINLINE void boost::ipwinapiext::GetSystemInfo(boost::winapi::LPSYSTEM_INFO_ lpSystemInfo)
```

AST · строки 450–451

```
451 Возвращает ::GetSystemInfo(reinterpret_cast< ::_SYSTEM_INFO* >(lpSystemInfo))
```

<a id="sym-1670690"></a>

## boost::interprocess::winapi::get_last_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 659 · function

```
unsigned long boost::interprocess::winapi::get_last_error()
```

Возвращает результат GetLastError без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 659–660

```
660 Возвращает GetLastError()
```

<a id="sym-1670691"></a>

## boost::interprocess::winapi::set_last_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 662 · function

```
void boost::interprocess::winapi::set_last_error(unsigned long err)
```

Возвращает результат SetLastError с аргументами err. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 662–663

```
663 Возвращает SetLastError(err)
```

<a id="sym-1670692"></a>

## boost::interprocess::winapi::format_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 665 · function

```
unsigned long boost::interprocess::winapi::format_message(unsigned long dwFlags,const void * lpSource,unsigned long dwMessageId,unsigned long dwLanguageId,char * lpBuffer,unsigned long nSize,std::va_list * Arguments)
```

AST · строки 665–672

```
670 Возвращает FormatMessageA (dwFlags, lpSource, dwMessageId, dwLanguageId, lpBuffer, nSize, Arguments)
```

<a id="sym-1670693"></a>

## boost::interprocess::winapi::local_free

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 675 · function

```
void * boost::interprocess::winapi::local_free(void * hmem)
```

Возвращает результат LocalFree с аргументами hmem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 675–676

```
676 Возвращает LocalFree(hmem)
```

<a id="sym-1670694"></a>

## boost::interprocess::winapi::make_lang_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 678 · function

```
unsigned long boost::interprocess::winapi::make_lang_id(unsigned long p,unsigned long s)
```

AST · строки 678–683

```
680 Объявляет — const unsigned short s_us = (unsigned short)s;
681 Объявляет — const unsigned short p_us = (unsigned short)p;
682 Возвращает (unsigned long)((s_us << 10) | p_us)
```

<a id="sym-1670695"></a>

## boost::interprocess::winapi::sched_yield

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 685 · function

```
void boost::interprocess::winapi::sched_yield()
```

AST · строки 685–690

```
687 Если (!SwitchToThread())
688   Вызывает Sleep(0)
```

<a id="sym-1670696"></a>

## boost::interprocess::winapi::sleep_tick

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 692 · function

```
void boost::interprocess::winapi::sleep_tick()
```

Передаёт управление Sleep с аргументами 1. Сам вызов записан как отдельная инструкция.

AST · строки 692–693

```
693 Вызывает Sleep(1)
```

<a id="sym-1670697"></a>

## boost::interprocess::winapi::sleep

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 695 · function

```
void boost::interprocess::winapi::sleep(unsigned long ms)
```

Передаёт управление Sleep с аргументами ms. Сам вызов записан как отдельная инструкция.

AST · строки 695–696

```
696 Вызывает Sleep(ms)
```

<a id="sym-1670698"></a>

## boost::interprocess::winapi::get_current_thread_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 698 · function

```
unsigned long boost::interprocess::winapi::get_current_thread_id()
```

Возвращает результат GetCurrentThreadId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 698–699

```
699 Возвращает GetCurrentThreadId()
```

<a id="sym-1670699"></a>

## boost::interprocess::winapi::get_process_times

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 701 · function

```
bool boost::interprocess::winapi::get_process_times(void * hProcess,interprocess_filetime * lpCreationTime,interprocess_filetime * lpExitTime,interprocess_filetime * lpKernelTime,interprocess_filetime * lpUserTime)
```

AST · строки 701–705

```
705 Возвращает 0 != GetProcessTimes(hProcess, lpCreationTime, lpExitTime, lpKernelTime, lpUserTime)
```

<a id="sym-1670700"></a>

## boost::interprocess::winapi::get_current_process_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 707 · function

```
unsigned long boost::interprocess::winapi::get_current_process_id()
```

Возвращает результат GetCurrentProcessId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 707–708

```
708 Возвращает GetCurrentProcessId()
```

<a id="sym-1670701"></a>

## boost::interprocess::winapi::close_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 710 · function

```
bool boost::interprocess::winapi::close_handle(void * handle)
```

AST · строки 710–711

```
711 Возвращает CloseHandle(handle) != 0
```

<a id="sym-1670702"></a>

## boost::interprocess::winapi::find_first_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 713 · function

```
void * boost::interprocess::winapi::find_first_file(const char * lpFileName,win32_find_data_a * lpFindFileData)
```

Возвращает результат FindFirstFileA с аргументами lpFileName, lpFindFileData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 713–714

```
714 Возвращает FindFirstFileA(lpFileName, lpFindFileData)
```

<a id="sym-1670703"></a>

## boost::interprocess::winapi::find_first_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 716 · function

```
void * boost::interprocess::winapi::find_first_file(const wchar_t * lpFileName,win32_find_data_w * lpFindFileData)
```

Возвращает результат FindFirstFileW с аргументами lpFileName, lpFindFileData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 716–717

```
717 Возвращает FindFirstFileW(lpFileName, lpFindFileData)
```

<a id="sym-1670704"></a>

## boost::interprocess::winapi::find_next_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 719 · function

```
bool boost::interprocess::winapi::find_next_file(void * hFindFile,win32_find_data_a * lpFindFileData)
```

AST · строки 719–720

```
720 Возвращает FindNextFileA(hFindFile, lpFindFileData) != 0
```

<a id="sym-1670705"></a>

## boost::interprocess::winapi::find_next_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 722 · function

```
bool boost::interprocess::winapi::find_next_file(void * hFindFile,win32_find_data_w * lpFindFileData)
```

AST · строки 722–723

```
723 Возвращает FindNextFileW(hFindFile, lpFindFileData) != 0
```

<a id="sym-1670706"></a>

## boost::interprocess::winapi::find_close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 725 · function

```
bool boost::interprocess::winapi::find_close(void * handle)
```

AST · строки 725–726

```
726 Возвращает FindClose(handle) != 0
```

<a id="sym-1670707"></a>

## boost::interprocess::winapi::duplicate_current_process_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 728 · function

```
bool boost::interprocess::winapi::duplicate_current_process_handle(void * hSourceHandle,void ** lpTargetHandle)
```

AST · строки 728–735

```
731 Возвращает 0 != DuplicateHandle ( GetCurrentProcess(), hSourceHandle, GetCurrentProcess() , lpTargetHandle, 0, 0 , duplicate_same_access)
```

<a id="sym-1670708"></a>

## boost::interprocess::winapi::get_file_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 737 · function

```
unsigned long boost::interprocess::winapi::get_file_type(void * hFile)
```

Возвращает результат GetFileType с аргументами hFile. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 737–740

```
739 Возвращает GetFileType(hFile)
```

<a id="sym-1670709"></a>

## boost::interprocess::winapi::open_or_create_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 750 · function

```
void * boost::interprocess::winapi::open_or_create_mutex(const char * name,bool initial_owner,interprocess_security_attributes * attr)
```

AST · строки 750–751

```
751 Возвращает CreateMutexA(attr, (int)initial_owner, name)
```

<a id="sym-1670710"></a>

## boost::interprocess::winapi::open_or_create_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 753 · function

```
void * boost::interprocess::winapi::open_or_create_mutex(const wchar_t * name,bool initial_owner,interprocess_security_attributes * attr)
```

AST · строки 753–754

```
754 Возвращает CreateMutexW(attr, (int)initial_owner, name)
```

<a id="sym-1670711"></a>

## boost::interprocess::winapi::wait_for_single_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 756 · function

```
unsigned long boost::interprocess::winapi::wait_for_single_object(void * handle,unsigned long time)
```

Возвращает результат WaitForSingleObject с аргументами handle, time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 756–757

```
757 Возвращает WaitForSingleObject(handle, time)
```

<a id="sym-1670712"></a>

## boost::interprocess::winapi::release_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 759 · function

```
int boost::interprocess::winapi::release_mutex(void * handle)
```

Возвращает результат ReleaseMutex с аргументами handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 759–760

```
760 Возвращает ReleaseMutex(handle)
```

<a id="sym-1670713"></a>

## boost::interprocess::winapi::unmap_view_of_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 762 · function

```
int boost::interprocess::winapi::unmap_view_of_file(void * address)
```

Возвращает результат UnmapViewOfFile с аргументами address. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 762–763

```
763 Возвращает UnmapViewOfFile(address)
```

<a id="sym-1670714"></a>

## boost::interprocess::winapi::open_or_create_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 765 · function

```
void * boost::interprocess::winapi::open_or_create_semaphore(const char * name,long initial_count,long maximum_count,interprocess_security_attributes * attr)
```

Возвращает результат CreateSemaphoreA с аргументами attr, initial_count, maximum_count, name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 765–766

```
766 Возвращает CreateSemaphoreA(attr, initial_count, maximum_count, name)
```

<a id="sym-1670715"></a>

## boost::interprocess::winapi::open_or_create_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 768 · function

```
void * boost::interprocess::winapi::open_or_create_semaphore(const wchar_t * name,long initial_count,long maximum_count,interprocess_security_attributes * attr)
```

Возвращает результат CreateSemaphoreW с аргументами attr, initial_count, maximum_count, name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 768–769

```
769 Возвращает CreateSemaphoreW(attr, initial_count, maximum_count, name)
```

<a id="sym-1670716"></a>

## boost::interprocess::winapi::open_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 771 · function

```
void * boost::interprocess::winapi::open_semaphore(const char * name)
```

Возвращает результат OpenSemaphoreA с аргументами semaphore_all_access, 0, name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 771–772

```
772 Возвращает OpenSemaphoreA(semaphore_all_access, 0, name)
```

<a id="sym-1670717"></a>

## boost::interprocess::winapi::open_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 774 · function

```
void * boost::interprocess::winapi::open_semaphore(const wchar_t * name)
```

Возвращает результат OpenSemaphoreW с аргументами semaphore_all_access, 0, name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 774–775

```
775 Возвращает OpenSemaphoreW(semaphore_all_access, 0, name)
```

<a id="sym-1670718"></a>

## boost::interprocess::winapi::release_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 777 · function

```
int boost::interprocess::winapi::release_semaphore(void * handle,long release_count,long * prev_count)
```

Возвращает результат ReleaseSemaphore с аргументами handle, release_count, prev_count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 777–778

```
778 Возвращает ReleaseSemaphore(handle, release_count, prev_count)
```

<a id="sym-1670719"></a>

## boost::interprocess::winapi::interprocess_all_access_security::interprocess_all_access_security

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 787 · function

```
boost::interprocess::winapi::interprocess_all_access_security::interprocess_all_access_security()
```

AST · строки 787–798

```
788 Инициализирует — : initialized(false)
790 Если (!boost::winapi::InitializeSecurityDescriptor(&sd, security_descriptor_revision))
791   Завершает вызов без значения
792 Если (!boost::winapi::SetSecurityDescriptorDacl(&sd, true, 0, false))
793   Завершает вызов без значения
794 Записывает в sa.lpSecurityDescriptor значение &sd
795 Записывает в sa.nLength значение sizeof(interprocess_security_attributes)
796 Записывает в sa.bInheritHandle значение false
797 Записывает в initialized значение true
```

<a id="sym-1670720"></a>

## boost::interprocess::winapi::interprocess_all_access_security::get_attributes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 800 · function

```
interprocess_security_attributes * boost::interprocess::winapi::interprocess_all_access_security::get_attributes()
```

Применяет унарный оператор & к sa и возвращает результат.

AST · строки 800–801

```
801 Возвращает &sa
```

<a id="sym-1670721"></a>

## boost::interprocess::winapi::create_file_mapping

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 804 · function

```
void * boost::interprocess::winapi::create_file_mapping(void * handle,unsigned long access,::boost::ulong_long_type file_offset,const char * name,interprocess_security_attributes * psec)
```

AST · строки 804–809

```
806 Объявляет — const boost::winapi::DWORD_ high_size = boost::winapi::DWORD_(file_offset >> 32);
807 Объявляет — const boost::winapi::DWORD_ low_size = boost::winapi::DWORD_(file_offset);
808 Возвращает CreateFileMappingA (handle, psec, access, high_size, low_size, name)
```

<a id="sym-1670722"></a>

## boost::interprocess::winapi::create_file_mapping

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 811 · function

```
void * boost::interprocess::winapi::create_file_mapping(void * handle,unsigned long access,::boost::ulong_long_type file_offset,const wchar_t * name,interprocess_security_attributes * psec)
```

AST · строки 811–816

```
813 Объявляет — const boost::winapi::DWORD_ high_size = boost::winapi::DWORD_(file_offset >> 32);
814 Объявляет — const boost::winapi::DWORD_ low_size = boost::winapi::DWORD_(file_offset);
815 Возвращает CreateFileMappingW (handle, psec, access, high_size, low_size, name)
```

<a id="sym-1670723"></a>

## boost::interprocess::winapi::open_file_mapping

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 818 · function

```
void * boost::interprocess::winapi::open_file_mapping(unsigned long access,const char * name)
```

AST · строки 818–819

```
819 Возвращает OpenFileMappingA (access, 0, name)
```

<a id="sym-1670724"></a>

## boost::interprocess::winapi::open_file_mapping

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 821 · function

```
void * boost::interprocess::winapi::open_file_mapping(unsigned long access,const wchar_t * name)
```

AST · строки 821–822

```
822 Возвращает OpenFileMappingW (access, 0, name)
```

<a id="sym-1670725"></a>

## boost::interprocess::winapi::map_view_of_file_ex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 824 · function

```
void * boost::interprocess::winapi::map_view_of_file_ex(void * handle,unsigned long file_access,::boost::ulong_long_type offset,std::size_t numbytes,void * base_addr)
```

AST · строки 824–829

```
826 Объявляет — const boost::winapi::DWORD_ offset_low = boost::winapi::DWORD_(offset & ((::boost::ulong_long_type)0xFFFFFFFF));
827 Объявляет — const boost::winapi::DWORD_ offset_high = boost::winapi::DWORD_(offset >> 32);
828 Возвращает MapViewOfFileEx(handle, file_access, offset_high, offset_low, numbytes, base_addr)
```

<a id="sym-1670726"></a>

## boost::interprocess::winapi::create_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 832 · function

```
void * boost::interprocess::winapi::create_file(const CharT * name,unsigned long access,unsigned long creation_flags,unsigned long attributes,interprocess_security_attributes * psec)
```

AST · строки 832–848

```
834 Цикл — for (unsigned int attempt(0); attempt < error_sharing_violation_tries; ++attempt)
835   Объявляет — void * const handle = boost::winapi::create_file(name, access, file_share_read | file_share_write | file_share_delete, psec, creation_flags, attributes, 0);
838   Объявляет — bool const invalid(invalid_handle_value == handle);
839   Если (!invalid)
840     Возвращает handle
842   Если (error_sharing_violation != get_last_error())
843     Возвращает handle
845   Вызывает sleep(error_sharing_violation_sleep_ms)
847 Возвращает invalid_handle_value
```

<a id="sym-1670727"></a>

## boost::interprocess::winapi::get_system_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 850 · function

```
void boost::interprocess::winapi::get_system_info(interprocess_system_info * info)
```

Передаёт управление boost::ipwinapiext::GetSystemInfo с аргументами info. Сам вызов записан как отдельная инструкция.

AST · строки 850–851

```
851 Вызывает boost::ipwinapiext::GetSystemInfo(info)
```

<a id="sym-1670728"></a>

## boost::interprocess::winapi::flush_view_of_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 853 · function

```
bool boost::interprocess::winapi::flush_view_of_file(void * base_addr,std::size_t numbytes)
```

AST · строки 853–854

```
854 Возвращает 0 != boost::winapi::FlushViewOfFile(base_addr, numbytes)
```

<a id="sym-1670729"></a>

## boost::interprocess::winapi::virtual_unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 856 · function

```
bool boost::interprocess::winapi::virtual_unlock(void * base_addr,std::size_t numbytes)
```

AST · строки 856–857

```
857 Возвращает 0 != boost::ipwinapiext::VirtualUnlock(base_addr, numbytes)
```

<a id="sym-1670730"></a>

## boost::interprocess::winapi::virtual_protect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 859 · function

```
bool boost::interprocess::winapi::virtual_protect(void * base_addr,std::size_t numbytes,unsigned long flNewProtect,unsigned long & lpflOldProtect)
```

AST · строки 859–860

```
860 Возвращает 0 != boost::ipwinapiext::VirtualProtect(base_addr, numbytes, flNewProtect, &lpflOldProtect)
```

<a id="sym-1670731"></a>

## boost::interprocess::winapi::flush_file_buffers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 862 · function

```
bool boost::interprocess::winapi::flush_file_buffers(void * handle)
```

AST · строки 862–863

```
863 Возвращает 0 != boost::ipwinapiext::FlushFileBuffers(handle)
```

<a id="sym-1670732"></a>

## boost::interprocess::winapi::get_file_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 865 · function

```
bool boost::interprocess::winapi::get_file_size(void * handle,__int64 & size)
```

AST · строки 865–866

```
866 Возвращает 0 != boost::winapi::GetFileSizeEx(handle, (boost::winapi::LARGE_INTEGER_*)&size)
```

<a id="sym-1670733"></a>

## boost::interprocess::winapi::create_directory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 869 · function

```
bool boost::interprocess::winapi::create_directory(const CharT * name)
```

AST · строки 869–873

```
871 Объявляет — interprocess_all_access_security sec;
872 Возвращает 0 != boost::winapi::create_directory(name, sec.get_attributes())
```

<a id="sym-1670734"></a>

## boost::interprocess::winapi::remove_directory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 876 · function

```
bool boost::interprocess::winapi::remove_directory(const CharT * lpPathName)
```

AST · строки 876–877

```
877 Возвращает 0 != boost::winapi::remove_directory(lpPathName)
```

<a id="sym-1670735"></a>

## boost::interprocess::winapi::get_temp_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 880 · function

```
unsigned long boost::interprocess::winapi::get_temp_path(unsigned long length,CharT * buffer)
```

Возвращает результат boost::winapi::get_temp_path с аргументами length, buffer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 880–881

```
881 Возвращает boost::winapi::get_temp_path(length, buffer)
```

<a id="sym-1670736"></a>

## boost::interprocess::winapi::set_end_of_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 883 · function

```
int boost::interprocess::winapi::set_end_of_file(void * handle)
```

AST · строки 883–884

```
884 Возвращает 0 != boost::winapi::SetEndOfFile(handle)
```

<a id="sym-1670737"></a>

## boost::interprocess::winapi::set_file_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 886 · function

```
bool boost::interprocess::winapi::set_file_pointer(void * handle,__int64 distance,__int64 * new_file_pointer,unsigned long move_method)
```

AST · строки 886–896

```
888 Объявляет — boost::winapi::LONG_ highPart = boost::winapi::LONG_(distance >> 32u);
889 Объявляет — boost::winapi::DWORD_ r = boost::winapi::SetFilePointer(handle, (long)distance, &highPart, move_method);
890 Объявляет — bool br = r != boost::winapi::INVALID_SET_FILE_POINTER_ || boost::winapi::GetLastError() != 0;
891 Если (br && new_file_pointer)
892   Записывает в *new_file_pointer значение (__int64)r + ((__int64)highPart << 32)
895 Возвращает br
```

<a id="sym-1670738"></a>

## boost::interprocess::winapi::lock_file_ex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 898 · function

```
bool boost::interprocess::winapi::lock_file_ex(void * hnd,unsigned long flags,unsigned long reserved,unsigned long size_low,unsigned long size_high,interprocess_overlapped * overlapped)
```

AST · строки 898–899

```
899 Возвращает 0 != boost::winapi::LockFileEx(hnd, flags, reserved, size_low, size_high, overlapped)
```

<a id="sym-1670739"></a>

## boost::interprocess::winapi::unlock_file_ex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 901 · function

```
bool boost::interprocess::winapi::unlock_file_ex(void * hnd,unsigned long reserved,unsigned long size_low,unsigned long size_high,interprocess_overlapped * overlapped)
```

AST · строки 901–902

```
902 Возвращает 0 != boost::winapi::UnlockFileEx(hnd, reserved, size_low, size_high, overlapped)
```

<a id="sym-1670740"></a>

## boost::interprocess::winapi::write_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 904 · function

```
bool boost::interprocess::winapi::write_file(void * hnd,const void * buffer,unsigned long bytes_to_write,unsigned long * bytes_written,interprocess_overlapped * overlapped)
```

AST · строки 904–905

```
905 Возвращает 0 != boost::winapi::WriteFile(hnd, buffer, bytes_to_write, bytes_written, overlapped)
```

<a id="sym-1670741"></a>

## boost::interprocess::winapi::read_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 907 · function

```
bool boost::interprocess::winapi::read_file(void * hnd,void * buffer,unsigned long bytes_to_read,unsigned long * bytes_read,interprocess_overlapped * overlapped)
```

AST · строки 907–908

```
908 Возвращает 0 != boost::winapi::ReadFile(hnd, buffer, bytes_to_read, bytes_read, overlapped)
```

<a id="sym-1670742"></a>

## boost::interprocess::winapi::get_file_information_by_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 910 · function

```
bool boost::interprocess::winapi::get_file_information_by_handle(void * hnd,interprocess_by_handle_file_information * info)
```

AST · строки 910–911

```
911 Возвращает 0 != boost::winapi::GetFileInformationByHandle(hnd, info)
```

<a id="sym-1670743"></a>

## boost::interprocess::winapi::interlocked_increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 913 · function

```
long boost::interprocess::winapi::interlocked_increment(long volatile * addr)
```

AST · строки 913–914

```
914 Возвращает BOOST_INTERLOCKED_INCREMENT(const_cast<long*>(addr))
```

<a id="sym-1670744"></a>

## boost::interprocess::winapi::interlocked_decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 916 · function

```
long boost::interprocess::winapi::interlocked_decrement(long volatile * addr)
```

AST · строки 916–917

```
917 Возвращает BOOST_INTERLOCKED_DECREMENT(const_cast<long*>(addr))
```

<a id="sym-1670745"></a>

## boost::interprocess::winapi::interlocked_compare_exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 919 · function

```
long boost::interprocess::winapi::interlocked_compare_exchange(long volatile * addr,long val1,long val2)
```

AST · строки 919–920

```
920 Возвращает BOOST_INTERLOCKED_COMPARE_EXCHANGE(const_cast<long*>(addr), val1, val2)
```

<a id="sym-1670746"></a>

## boost::interprocess::winapi::interlocked_exchange_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 922 · function

```
long boost::interprocess::winapi::interlocked_exchange_add(long volatile * addend,long value)
```

AST · строки 922–923

```
923 Возвращает BOOST_INTERLOCKED_EXCHANGE_ADD(const_cast<long*>(addend), value)
```

<a id="sym-1670747"></a>

## boost::interprocess::winapi::interlocked_exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 925 · function

```
long boost::interprocess::winapi::interlocked_exchange(long volatile * addend,long value)
```

AST · строки 925–926

```
926 Возвращает BOOST_INTERLOCKED_EXCHANGE(const_cast<long*>(addend), value)
```

<a id="sym-1670748"></a>

## boost::interprocess::winapi::load_library

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 929 · function

```
hmodule boost::interprocess::winapi::load_library(const char * name)
```

Возвращает результат boost::winapi::LoadLibraryA с аргументами name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 929–930

```
930 Возвращает boost::winapi::LoadLibraryA(name)
```

<a id="sym-1670749"></a>

## boost::interprocess::winapi::free_library

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 932 · function

```
bool boost::interprocess::winapi::free_library(hmodule module)
```

AST · строки 932–933

```
933 Возвращает 0 != boost::winapi::FreeLibrary(module)
```

<a id="sym-1670750"></a>

## boost::interprocess::winapi::get_proc_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 935 · function

```
farproc_t boost::interprocess::winapi::get_proc_address(hmodule module,const char * name)
```

Возвращает результат boost::winapi::GetProcAddress с аргументами module, name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 935–936

```
936 Возвращает boost::winapi::GetProcAddress(module, name)
```

<a id="sym-1670751"></a>

## boost::interprocess::winapi::get_current_process

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 938 · function

```
void * boost::interprocess::winapi::get_current_process()
```

Возвращает результат boost::winapi::GetCurrentProcess без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 938–939

```
939 Возвращает boost::winapi::GetCurrentProcess()
```

<a id="sym-1670752"></a>

## boost::interprocess::winapi::get_module_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 941 · function

```
hmodule boost::interprocess::winapi::get_module_handle(const char * name)
```

Возвращает результат boost::winapi::GetModuleHandleA с аргументами name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 941–942

```
942 Возвращает boost::winapi::GetModuleHandleA(name)
```

<a id="sym-1670753"></a>

## boost::interprocess::winapi::reg_open_key_ex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 944 · function

```
long boost::interprocess::winapi::reg_open_key_ex(hkey hKey,const char * lpSubKey,unsigned long ulOptions,unsigned long samDesired,hkey * phkResult)
```

Возвращает результат boost::ipwinapiext::RegOpenKeyExA с аргументами hKey, lpSubKey, ulOptions, samDesired, phkResult. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 944–945

```
945 Возвращает boost::ipwinapiext::RegOpenKeyExA(hKey, lpSubKey, ulOptions, samDesired, phkResult)
```

<a id="sym-1670754"></a>

## boost::interprocess::winapi::reg_open_key_ex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 947 · function

```
long boost::interprocess::winapi::reg_open_key_ex(hkey hKey,const wchar_t * lpSubKey,unsigned long ulOptions,unsigned long samDesired,hkey * phkResult)
```

Возвращает результат boost::ipwinapiext::RegOpenKeyExW с аргументами hKey, lpSubKey, ulOptions, samDesired, phkResult. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 947–948

```
948 Возвращает boost::ipwinapiext::RegOpenKeyExW(hKey, lpSubKey, ulOptions, samDesired, phkResult)
```

<a id="sym-1670755"></a>

## boost::interprocess::winapi::reg_query_value_ex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 951 · function

```
long boost::interprocess::winapi::reg_query_value_ex(hkey hKey,const char * lpValueName,unsigned long * lpReserved,unsigned long * lpType,unsigned char * lpData,unsigned long * lpcbData)
```

Возвращает результат boost::ipwinapiext::RegQueryValueExA с аргументами hKey, lpValueName, lpReserved, lpType, lpData, lpcbData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 951–952

```
952 Возвращает boost::ipwinapiext::RegQueryValueExA(hKey, lpValueName, lpReserved, lpType, lpData, lpcbData)
```

<a id="sym-1670756"></a>

## boost::interprocess::winapi::reg_query_value_ex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 954 · function

```
long boost::interprocess::winapi::reg_query_value_ex(hkey hKey,const wchar_t * lpValueName,unsigned long * lpReserved,unsigned long * lpType,unsigned char * lpData,unsigned long * lpcbData)
```

Возвращает результат boost::ipwinapiext::RegQueryValueExW с аргументами hKey, lpValueName, lpReserved, lpType, lpData, lpcbData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 954–955

```
955 Возвращает boost::ipwinapiext::RegQueryValueExW(hKey, lpValueName, lpReserved, lpType, lpData, lpcbData)
```

<a id="sym-1670757"></a>

## boost::interprocess::winapi::reg_close_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 957 · function

```
long boost::interprocess::winapi::reg_close_key(hkey hKey)
```

Возвращает результат boost::ipwinapiext::RegCloseKey с аргументами hKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 957–958

```
958 Возвращает boost::ipwinapiext::RegCloseKey(hKey)
```

<a id="sym-1670758"></a>

## boost::interprocess::winapi::initialize_object_attributes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 960 · function

```
void boost::interprocess::winapi::initialize_object_attributes(object_attributes_t * pobject_attr,unicode_string_t * name,unsigned long attr,void * rootdir,void * security_descr)
```

AST · строки 960–971

```
965 Записывает в pobject_attr->Length значение sizeof(object_attributes_t)
966 Записывает в pobject_attr->RootDirectory значение rootdir
967 Записывает в pobject_attr->Attributes значение attr
968 Записывает в pobject_attr->ObjectName значение name
969 Записывает в pobject_attr->SecurityDescriptor значение security_descr
970 Записывает в pobject_attr->SecurityQualityOfService значение 0
```

<a id="sym-1670759"></a>

## boost::interprocess::winapi::rtl_init_empty_unicode_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 973 · function

```
void boost::interprocess::winapi::rtl_init_empty_unicode_string(unicode_string_t * ucStr,wchar_t * buf,unsigned short bufSize)
```

AST · строки 973–978

```
975 Записывает в ucStr->Buffer значение buf
976 Записывает в ucStr->Length значение 0
977 Записывает в ucStr->MaximumLength значение bufSize
```

<a id="sym-1670760"></a>

## boost::interprocess::winapi::function_address_holder::get_module_from_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 1005 · function

```
hmodule boost::interprocess::winapi::function_address_holder::get_module_from_id(unsigned int id)
```

AST · строки 1005–1011

```
1007 Вызывает BOOST_ASSERT(id < (unsigned int)NumModule)
1008 Объявляет — hmodule addr = get_module_handle(ModuleNames[id]);
1009 Вызывает BOOST_ASSERT(addr)
1010 Возвращает addr
```

<a id="sym-1670761"></a>

## boost::interprocess::winapi::function_address_holder::get_module

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 1013 · function

```
hmodule boost::interprocess::winapi::function_address_holder::get_module(const unsigned int id)
```

AST · строки 1013–1030

```
1015 Вызывает BOOST_ASSERT(id < (unsigned int)NumModule)
1016 Цикл — for(unsigned i = 0; ModuleStates[id] < 2; ++i)
1017   Если (interlocked_compare_exchange(&ModuleStates[id], 1, 0) == 0)
1018     Записывает в ModuleAddresses[id] значение get_module_from_id(id)
1019     Вызывает interlocked_increment(&ModuleStates[id])
1020     Выходит из ближайшего цикла или switch — break;
1022   Иначе
1022     Если (i & 1)
1023       Вызывает sched_yield()
1025     Иначе
1026       Вызывает sleep_tick()
1029 Возвращает ModuleAddresses[id]
```

<a id="sym-1670762"></a>

## boost::interprocess::winapi::function_address_holder::get_address_from_dll

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 1032 · function

```
farproc_t boost::interprocess::winapi::function_address_holder::get_address_from_dll(const unsigned int id)
```

AST · строки 1032–1038

```
1034 Вызывает BOOST_ASSERT(id < (unsigned int)NumFunction)
1035 Объявляет — farproc_t addr = get_proc_address(get_module(FunctionModules[id]), FunctionNames[id]);
1036 Вызывает BOOST_ASSERT(addr)
1037 Возвращает addr
```

<a id="sym-1670763"></a>

## boost::interprocess::winapi::function_address_holder::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 1041 · function

```
farproc_t boost::interprocess::winapi::function_address_holder::get(const unsigned int id)
```

AST · строки 1041–1058

```
1043 Вызывает BOOST_ASSERT(id < (unsigned int)NumFunction)
1044 Цикл — for(unsigned i = 0; FunctionStates[id] < 2; ++i)
1045   Если (interlocked_compare_exchange(&FunctionStates[id], 1, 0) == 0)
1046     Записывает в FunctionAddresses[id] значение get_address_from_dll(id)
1047     Вызывает interlocked_increment(&FunctionStates[id])
1048     Выходит из ближайшего цикла или switch — break;
1050   Иначе
1050     Если (i & 1)
1051       Вызывает sched_yield()
1053     Иначе
1054       Вызывает sleep_tick()
1057 Возвращает FunctionAddresses[id]
```

<a id="sym-1670764"></a>

## boost::interprocess::winapi::library_unloader::library_unloader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 1115 · function

```
boost::interprocess::winapi::library_unloader::library_unloader(hmodule module)
```

AST · строки 1115–1115

```
1115 Инициализирует — : lib_(module)
1115 Пустое тело функции.
```

<a id="sym-1670765"></a>

## boost::interprocess::winapi::library_unloader::~library_unloader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 1116 · function

```
boost::interprocess::winapi::library_unloader::~library_unloader()
```

Передаёт управление free_library с аргументами lib_. Сам вызов записан как отдельная инструкция.

AST · строки 1116–1116

```
1116 Вызывает free_library(lib_)
```

<a id="sym-1670766"></a>

## boost::interprocess::winapi::get_system_time_of_day_information

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 1120 · function

```
bool boost::interprocess::winapi::get_system_time_of_day_information(system_timeofday_information & info)
```

AST · строки 1120–1130

```
1122 Объявляет — NtQuerySystemInformation_t pNtQuerySystemInformation = reinterpret_cast<NtQuerySystemInformation_t> (dll_func::get(dll_func::NtQuerySystemInformation));
1124 Объявляет — unsigned long res;
1125 Объявляет — long status = pNtQuerySystemInformation(system_time_of_day_information, &info, sizeof(info), &res);
1126 Если (status)
1127   Возвращает false
1129 Возвращает true
```

<a id="sym-1670767"></a>

## boost::interprocess::winapi::get_boot_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 1132 · function

```
bool boost::interprocess::winapi::get_boot_time(unsigned char (& bootstamp)[BootstampLength])
```

AST · строки 1132–1141

```
1134 Объявляет — system_timeofday_information info;
1135 Объявляет — bool ret = get_system_time_of_day_information(info);
1136 Если (!ret)
1137   Возвращает false
1139 Вызывает std::memcpy(&bootstamp[0], &info.Reserved1, sizeof(bootstamp))
1140 Возвращает true
```

<a id="sym-1670768"></a>

## boost::interprocess::winapi::get_boot_and_system_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 1143 · function

```
bool boost::interprocess::winapi::get_boot_and_system_time(unsigned char (& bootsystemstamp)[BootAndSystemstampLength])
```

AST · строки 1143–1152

```
1145 Объявляет — system_timeofday_information info;
1146 Объявляет — bool ret = get_system_time_of_day_information(info);
1147 Если (!ret)
1148   Возвращает false
1150 Вызывает std::memcpy(&bootsystemstamp[0], &info.Reserved1, sizeof(bootsystemstamp))
1151 Возвращает true
```

<a id="sym-1670769"></a>

## boost::interprocess::winapi::buffer_to_wide_str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 1156 · function

```
void boost::interprocess::winapi::buffer_to_wide_str(const void * buf,std::size_t length,wchar_t * str)
```

AST · строки 1156–1167

```
1158 Объявляет — const wchar_t Characters [] = { L'0', L'1', L'2', L'3', L'4', L'5', L'6', L'7' , L'8', L'9', L'A', L'B', L'C', L'D', L'E', L'F' };
1161 Объявляет — std::size_t char_counter = 0;
1162 Объявляет — const char *chbuf = static_cast<const char *>(buf);
1163 Цикл — for(std::size_t i = 0; i != length; ++i)
1164   Записывает в str[char_counter++] значение Characters[(chbuf[i]&0xF0)>>4]
1165   Записывает в str[char_counter++] значение Characters[(chbuf[i]&0x0F)]
```

<a id="sym-1670770"></a>

## boost::interprocess::winapi::buffer_to_narrow_str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 1171 · function

```
void boost::interprocess::winapi::buffer_to_narrow_str(const void * buf,std::size_t length,char * str)
```

AST · строки 1171–1182

```
1173 Объявляет — const char Characters [] = { '0', '1', '2', '3', '4', '5', '6', '7' , '8', '9', 'A', 'B', 'C', 'D', 'E', 'F' };
1176 Объявляет — std::size_t char_counter = 0;
1177 Объявляет — const char *chbuf = static_cast<const char *>(buf);
1178 Цикл — for(std::size_t i = 0; i != length; ++i)
1179   Записывает в str[char_counter++] значение Characters[(chbuf[i]&0xF0)>>4]
1180   Записывает в str[char_counter++] значение Characters[(chbuf[i]&0x0F)]
```

<a id="sym-1670771"></a>

## boost::interprocess::winapi::get_boot_time_str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 1184 · function

```
bool boost::interprocess::winapi::get_boot_time_str(char * bootstamp_str,std::size_t & s)
```

AST · строки 1184–1198

```
1187 Если (s < (BootstampLength*2))
1188   Возвращает false
1189 Объявляет — system_timeofday_information info;
1190 Объявляет — bool ret = get_system_time_of_day_information(info);
1191 Если (!ret)
1192   Возвращает false
1195 Вызывает buffer_to_narrow_str(info.Reserved1, BootstampLength, bootstamp_str)
1196 Записывает в s значение BootstampLength*2
1197 Возвращает true
```

<a id="sym-1670772"></a>

## boost::interprocess::winapi::get_boot_and_system_time_wstr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 1200 · function

```
bool boost::interprocess::winapi::get_boot_and_system_time_wstr(wchar_t * bootsystemstamp,std::size_t & s)
```

AST · строки 1200–1214

```
1203 Если (s < (BootAndSystemstampLength*2))
1204   Возвращает false
1205 Объявляет — system_timeofday_information info;
1206 Объявляет — bool ret = get_system_time_of_day_information(info);
1207 Если (!ret)
1208   Возвращает false
1211 Вызывает buffer_to_wide_str(&info.Reserved1[0], BootAndSystemstampLength, bootsystemstamp)
1212 Записывает в s значение BootAndSystemstampLength*2
1213 Возвращает true
```

<a id="sym-1670773"></a>

## boost::interprocess::winapi::handle_closer::handle_closer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 1219 · prototype

```
boost::interprocess::winapi::handle_closer::handle_closer(const handle_closer &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1670774"></a>

## boost::interprocess::winapi::handle_closer::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 1220 · prototype

```
handle_closer & boost::interprocess::winapi::handle_closer::operator =(const handle_closer &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1670775"></a>

## boost::interprocess::winapi::handle_closer::handle_closer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 1222 · function

```
boost::interprocess::winapi::handle_closer::handle_closer(void * handle)
```

AST · строки 1222–1222

```
1222 Инициализирует — : handle_(handle)
1222 Пустое тело функции.
```

<a id="sym-1670776"></a>

## boost::interprocess::winapi::handle_closer::~handle_closer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 1223 · function

```
boost::interprocess::winapi::handle_closer::~handle_closer()
```

Передаёт управление close_handle с аргументами handle_. Сам вызов записан как отдельная инструкция.

AST · строки 1223–1224

```
1224 Вызывает close_handle(handle_)
```

<a id="sym-1670777"></a>

## boost::interprocess::winapi::nt_query_mem_deleter::nt_query_mem_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 1246 · function

```
boost::interprocess::winapi::nt_query_mem_deleter::nt_query_mem_deleter(unsigned long object_name_info_size)
```

AST · строки 1246–1249

```
1247 Инициализирует — : m_size(static_cast<unsigned long>(object_name_info_size + rename_offset + rename_suffix)) , m_buf(new char [m_size])
1249 Пустое тело функции.
```

<a id="sym-1670778"></a>

## boost::interprocess::winapi::nt_query_mem_deleter::~nt_query_mem_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 1251 · function

```
boost::interprocess::winapi::nt_query_mem_deleter::~nt_query_mem_deleter()
```

AST · строки 1251–1254

```
1253 Операция — delete[]m_buf
```

<a id="sym-1670779"></a>

## boost::interprocess::winapi::nt_query_mem_deleter::realloc_mem

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 1256 · function

```
void boost::interprocess::winapi::nt_query_mem_deleter::realloc_mem(std::size_t num_bytes)
```

AST · строки 1256–1263

```
1258 Обновляет num_bytes операцией += с rename_suffix + rename_offset
1259 Объявляет — char *buf = m_buf;
1260 Записывает в m_buf значение new char[num_bytes]
1261 Операция — delete[]buf
1262 Записывает в m_size значение num_bytes
```

<a id="sym-1670780"></a>

## boost::interprocess::winapi::nt_query_mem_deleter::query_mem

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 1265 · function

```
ntquery_mem_t * boost::interprocess::winapi::nt_query_mem_deleter::query_mem() const
```

AST · строки 1265–1266

```
1266 Возвращает static_cast<ntquery_mem_t *>(static_cast<void*>(m_buf))
```

<a id="sym-1670781"></a>

## boost::interprocess::winapi::nt_query_mem_deleter::object_name_information_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 1268 · function

```
unsigned long boost::interprocess::winapi::nt_query_mem_deleter::object_name_information_size() const
```

AST · строки 1268–1271

```
1270 Возвращает static_cast<unsigned long>(m_size - rename_offset - SystemTimeOfDayInfoLength*2)
```

<a id="sym-1670782"></a>

## boost::interprocess::winapi::nt_query_mem_deleter::file_rename_information_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 1273 · function

```
unsigned long boost::interprocess::winapi::nt_query_mem_deleter::file_rename_information_size() const
```

AST · строки 1273–1274

```
1274 Возвращает static_cast<unsigned long>(m_size)
```

<a id="sym-1670783"></a>

## boost::interprocess::winapi::c_heap_deleter::c_heap_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 1284 · function

```
boost::interprocess::winapi::c_heap_deleter::c_heap_deleter(std::size_t size)
```

AST · строки 1284–1286

```
1285 Инициализирует — : m_buf(::malloc(size))
1286 Пустое тело функции.
```

<a id="sym-1670784"></a>

## boost::interprocess::winapi::c_heap_deleter::~c_heap_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 1288 · function

```
boost::interprocess::winapi::c_heap_deleter::~c_heap_deleter()
```

AST · строки 1288–1291

```
1290 Если (m_buf)
1290   Вызывает ::free(m_buf)
```

<a id="sym-1670785"></a>

## boost::interprocess::winapi::c_heap_deleter::realloc_mem

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 1293 · function

```
void boost::interprocess::winapi::c_heap_deleter::realloc_mem(std::size_t num_bytes)
```

AST · строки 1293–1300

```
1295 Объявляет — void *oldBuf = m_buf;
1296 Записывает в m_buf значение ::realloc(m_buf, num_bytes)
1297 Если (!m_buf)
1298   Вызывает free(oldBuf)
```

<a id="sym-1670786"></a>

## boost::interprocess::winapi::c_heap_deleter::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 1302 · function

```
void * boost::interprocess::winapi::c_heap_deleter::get() const
```

AST · строки 1302–1303

```
1303 Возвращает m_buf
```

<a id="sym-1670787"></a>

## boost::interprocess::winapi::unlink_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 1310 · function

```
bool boost::interprocess::winapi::unlink_file(const CharT * filename)
```

AST с фрагментами · строки 1310–1425

```
1327 Операция — BOOST_INTERPROCESS_TRY{ NtSetInformationFile_t pNtSetInformationFile = reinterpret_cast<NtSetInformationFile_t>(dll_func::get(dll_func::NtSetInformationFile))
1331 Объявляет — NtQueryObject_t pNtQueryObject = reinterpret_cast<NtQueryObject_t>(dll_func::get(dll_func::NtQueryObject));
1334 Объявляет — void *fh = create_file(filename, generic_read | delete_access, open_existing, 0, 0);
1335 Если (fh == invalid_handle_value)
1336   Возвращает false
1339 Объявляет — handle_closer h_closer(fh);
1342 Объявляет — unsigned long size;
1343 Объявляет — const std::size_t initial_string_mem = 512u;
1345 Объявляет — nt_query_mem_deleter nt_query_mem(sizeof(ntquery_mem_t)+initial_string_mem);
1347 Если (pNtQueryObject(fh, object_name_information, nt_query_mem.query_mem(), nt_query_mem.object_name_information_size(), &size))
1349   Вызывает nt_query_mem.realloc_mem(size)
1350   Если (pNtQueryObject(fh, object_name_information, nt_query_mem.query_mem(), nt_query_mem.object_name_information_size(), &size))
1351     Возвращает false
1354 Объявляет — ntquery_mem_t *pmem = nt_query_mem.query_mem();
1355 Объявляет — file_rename_information_t *pfri = &pmem->ren.info;
1356 Объявляет — const std::size_t RenMaxNumChars = std::size_t(((char*)(pmem) + nt_query_mem.file_rename_information_size()) - (char*)&pmem->ren.info.FileName[0])/sizeof(wchar_t);
1360 Вызывает std::memmove(pmem->ren.info.FileName, pmem->name.Name.Buffer, pmem->name.Name.Length)
1361 Объявляет — std::size_t filename_string_length = pmem->name.Name.Length/sizeof(wchar_t);
1364 Цикл — for(std::size_t i = filename_string_length; i != 0; --filename_string_length)
1365   Если (pmem->ren.info.FileName[--i] == L'\\')
1366     Выходит из ближайшего цикла или switch — break;
1370 Объявляет — std::size_t s = RenMaxNumChars - filename_string_length;
1371 Если (!get_boot_and_system_time_wstr(&pfri->FileName[filename_string_length], s))
1372   Возвращает false
1374 Обновляет filename_string_length операцией += с s
1379 Объявляет — const unsigned long pid = get_current_process_id();
1380 Вызывает buffer_to_wide_str(&pid, sizeof(pid), &pfri->FileName[filename_string_length])
1381 Обновляет filename_string_length операцией += с sizeof(pid)*2
1383 Объявляет — static volatile boost::uint32_t u32_count = 0;
1384 Вызывает interlocked_decrement(reinterpret_cast<volatile long*>(&u32_count))
1385 Вызывает buffer_to_wide_str(const_cast<const boost::uint32_t *>(&u32_count), sizeof(boost::uint32_t), &pfri->FileName[filename_string_length])
1386 Обновляет filename_string_length операцией += с sizeof(boost::uint32_t)*2
1389 Записывает в pfri->FileNameLength значение static_cast<unsigned long>(sizeof(wchar_t)*(filename_string_length))
1390 Записывает в pfri->Replace значение 1
1391 Записывает в pfri->RootDir значение 0
1394 Объявляет — io_status_block_t io;
1395 Если (0 != pNtSetInformationFile(fh, &io, pfri, nt_query_mem.file_rename_information_size(), file_rename_information))
1396   Возвращает false
1403 Объявляет — NtOpenFile_t pNtOpenFile = reinterpret_cast<NtOpenFile_t>(dll_func::get(dll_func::NtOpenFile));
1404 Объявляет — NtClose_t pNtClose = reinterpret_cast<NtClose_t>(dll_func::get(dll_func::NtClose));
1405 Объявляет — const wchar_t empty_str [] = L"";
1406 Объявляет — unicode_string_t ustring = { sizeof(empty_str) - sizeof (wchar_t) //length in bytes without null , sizeof(empty_str) //total size in bytes of memory allocated for Buffer. , const_cast<wchar_t*>(empty_str) };
1410 Объявляет — object_attributes_t object_attr;
1411 Вызывает initialize_object_attributes(&object_attr, &ustring, 0, fh, 0)
1412 Объявляет — void* fh2 = 0;
1413 Объявляет — io_status_block_t io;
1414 Вызывает pNtOpenFile( &fh2, delete_flag, &object_attr, &io , file_share_read | file_share_write | file_share_delete, file_delete_on_close)
1416 Вызывает pNtClose(fh2)
1418 Возвращает true
```

<a id="sym-1670788"></a>

## boost::interprocess::winapi::reg_closer::reg_closer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 1430 · function

```
boost::interprocess::winapi::reg_closer::reg_closer(hkey key)
```

AST · строки 1430–1430

```
1430 Инициализирует — : key_(key)
1430 Пустое тело функции.
```

<a id="sym-1670789"></a>

## boost::interprocess::winapi::reg_closer::~reg_closer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 1431 · function

```
boost::interprocess::winapi::reg_closer::~reg_closer()
```

Передаёт управление reg_close_key с аргументами key_. Сам вызов записан как отдельная инструкция.

AST · строки 1431–1431

```
1431 Вызывает reg_close_key(key_)
```

<a id="sym-1670790"></a>

## boost::interprocess::winapi::get_registry_value_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 1435 · function

```
bool boost::interprocess::winapi::get_registry_value_buffer(hkey key_type,const CharT * subkey_name,const CharT * value_name,void * buf,std::size_t & buflen)
```

AST · строки 1435–1455

```
1437 Объявляет — bool bret = false;
1438 Объявляет — hkey key;
1439 Если (reg_open_key_ex( key_type , subkey_name , 0 , key_query_value , &key) == 0)
1444   Объявляет — reg_closer key_closer(key);
1447   Объявляет — unsigned long size = static_cast<unsigned long>(buflen);
1448   Объявляет — unsigned long type;
1449   Записывает в buflen значение 0
1450   Записывает в bret значение 0 == reg_query_value_ex( key, value_name, 0, &type, (unsigned char*)buf, &size)
1451   Если (bret)
1452     Записывает в buflen значение (std::size_t)size
1454 Возвращает bret
```

<a id="sym-1670791"></a>

## boost::interprocess::winapi::get_registry_value_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 1458 · function

```
bool boost::interprocess::winapi::get_registry_value_string(hkey key_type,const CharT * subkey_name,const CharT * value_name,std::basic_string<CharT> & s)
```

AST · строки 1458–1486

```
1460 Объявляет — bool bret = false;
1461 Вызывает s.clear()
1462 Объявляет — hkey key;
1463 Если (reg_open_key_ex( key_type , subkey_name , 0 , key_query_value , &key) == 0)
1468   Объявляет — reg_closer key_closer(key);
1471   Объявляет — unsigned long size;
1472   Объявляет — unsigned long type;
1473   Объявляет — long err = reg_query_value_ex( key, value_name, 0, &type, 0, &size);
1474   Если ((reg_sz == type || reg_expand_sz == type) && !err)
1476     Вызывает s.resize(size/sizeof(CharT))
1477     Записывает в err значение reg_query_value_ex( key, value_name, 0, &type, (unsigned char*)(&s[0]), &size)
1478     Если (!err)
1479       Вызывает s.erase(s.end()-1)
1480       Записывает в bret значение true
1482     Операция — (void)err
1485 Возвращает bret
```

<a id="sym-1670792"></a>

## boost::interprocess::winapi::get_shared_documents_folder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 1489 · function

```
void boost::interprocess::winapi::get_shared_documents_folder(std::basic_string<CharT> & s)
```

Передаёт управление get_registry_value_string с аргументами  hkey_local_machine , "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Shell Folders" , "Common AppData" , s. Сам вызов записан как отдельная инструкция.

AST · строки 1489–1495

```
1491 Вызывает get_registry_value_string( hkey_local_machine , "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Shell Folders" , "Common AppData" , s)
```

<a id="sym-1670793"></a>

## boost::interprocess::winapi::get_shared_documents_folder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 1497 · function

```
void boost::interprocess::winapi::get_shared_documents_folder(std::wstring & s)
```

Передаёт управление get_registry_value_string с аргументами  hkey_local_machine , L"SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Shell Folders" , L"Common AppData" , s. Сам вызов записан как отдельная инструкция.

AST · строки 1497–1503

```
1499 Вызывает get_registry_value_string( hkey_local_machine , L"SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Shell Folders" , L"Common AppData" , s)
```

<a id="sym-1670794"></a>

## boost::interprocess::winapi::get_registry_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 1506 · function

```
void boost::interprocess::winapi::get_registry_value(const CharT * folder,const CharT * value_key,std::vector<unsigned char> & s)
```

AST · строки 1506–1533

```
1508 Вызывает s.clear()
1509 Объявляет — hkey key;
1510 Если (reg_open_key_ex( hkey_local_machine , folder , 0 , key_query_value , &key) == 0)
1515   Объявляет — reg_closer key_closer(key);
1518   Объявляет — unsigned long size;
1519   Объявляет — unsigned long type;
1520   Объявляет — const char *const reg_value = value_key;
1522   Объявляет — long err = reg_query_value_ex( key, reg_value, 0, &type, 0, &size);
1523   Если (!err)
1525     Вызывает s.resize(size)
1527     Записывает в err значение reg_query_value_ex( key, reg_value, 0, &type, (unsigned char*)(&s[0]), &size)
1528     Если (!err)
1529       Вызывает s.erase(s.end()-1)
1530     Операция — (void)err
```

<a id="sym-1670795"></a>

## boost::interprocess::winapi::is_directory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 1535 · function

```
bool boost::interprocess::winapi::is_directory(const char * path)
```

AST · строки 1535–1541

```
1537 Объявляет — unsigned long attrib = GetFileAttributesA(path);
1539 Возвращает (attrib != invalid_file_attributes && (attrib & file_attribute_directory))
```

<a id="sym-1670796"></a>

## boost::interprocess::winapi::get_file_mapping_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 1543 · function

```
bool boost::interprocess::winapi::get_file_mapping_size(void * file_mapping_hnd,__int64 & size)
```

AST · строки 1543–1553

```
1545 Объявляет — NtQuerySection_t pNtQuerySection = reinterpret_cast<NtQuerySection_t>(dll_func::get(dll_func::NtQuerySection));
1548 Объявляет — interprocess_section_basic_information info;
1549 Объявляет — long ntstatus = pNtQuerySection(file_mapping_hnd, section_basic_information, &info, sizeof(info), 0);
1551 Записывает в size значение info.section_size
1552 Возвращает !ntstatus
```

<a id="sym-1670797"></a>

## boost::interprocess::winapi::get_semaphore_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 1555 · function

```
bool boost::interprocess::winapi::get_semaphore_info(void * handle,long & count,long & limit)
```

AST · строки 1555–1565

```
1557 Объявляет — winapi::interprocess_semaphore_basic_information info;
1558 Объявляет — winapi::NtQuerySemaphore_t pNtQuerySemaphore = reinterpret_cast<winapi::NtQuerySemaphore_t>(dll_func::get(winapi::dll_func::NtQuerySemaphore));
1560 Объявляет — unsigned int ret_len;
1561 Объявляет — long status = pNtQuerySemaphore(handle, winapi::semaphore_basic_information, &info, sizeof(info), &ret_len);
1562 Записывает в count значение (long)info.count
1563 Записывает в limit значение (long)info.limit
1564 Возвращает !status
```

<a id="sym-1670798"></a>

## boost::interprocess::winapi::query_timer_resolution

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 1567 · function

```
bool boost::interprocess::winapi::query_timer_resolution(unsigned long * lowres,unsigned long * highres,unsigned long * curres)
```

AST · строки 1567–1572

```
1569 Объявляет — winapi::NtQueryTimerResolution_t pNtQueryTimerResolution = reinterpret_cast<winapi::NtQueryTimerResolution_t>(dll_func::get(winapi::dll_func::NtQueryTimerResolution));
1571 Возвращает !pNtQueryTimerResolution(lowres, highres, curres)
```

<a id="sym-1670799"></a>

## boost::interprocess::winapi::query_performance_counter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 1574 · function

```
bool boost::interprocess::winapi::query_performance_counter(__int64 * lpPerformanceCount)
```

AST · строки 1574–1577

```
1576 Возвращает 0 != boost::winapi::QueryPerformanceCounter(reinterpret_cast<boost::winapi::LARGE_INTEGER_*>(lpPerformanceCount))
```

<a id="sym-1670800"></a>

## boost::interprocess::winapi::query_performance_frequency

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 1579 · function

```
bool boost::interprocess::winapi::query_performance_frequency(__int64 * lpFrequency)
```

AST · строки 1579–1582

```
1581 Возвращает 0 != boost::winapi::QueryPerformanceFrequency(reinterpret_cast<boost::winapi::LARGE_INTEGER_*>(lpFrequency))
```

<a id="sym-1670801"></a>

## boost::interprocess::winapi::get_tick_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 1584 · function

```
unsigned long boost::interprocess::winapi::get_tick_count()
```

Возвращает результат GetTickCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1584–1585

```
1585 Возвращает GetTickCount()
```

<a id="sym-1670802"></a>

## boost::interprocess::winapi::winapi_traits::cmp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 1594 · function

```
int boost::interprocess::winapi::winapi_traits::cmp(const char * a,const char * b)
```

Возвращает результат std::strcmp с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1594–1595

```
1595 Возвращает std::strcmp(a, b)
```

<a id="sym-1670803"></a>

## boost::interprocess::winapi::winapi_traits::cmp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 1601 · function

```
int boost::interprocess::winapi::winapi_traits::cmp(const wchar_t * a,const wchar_t * b)
```

Возвращает результат std::wcscmp с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1601–1602

```
1602 Возвращает std::wcscmp(a, b)
```

<a id="sym-1670804"></a>

## boost::interprocess::winapi::get_last_bootup_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 1609 · function

```
bool boost::interprocess::winapi::get_last_bootup_time(std::string & stamp)
```

AST · строки 1609–1637

```
1611 Объявляет — unsigned dword_val = 0;
1612 Объявляет — std::size_t dword_size = sizeof(dword_val);
1613 Объявляет — bool b_ret = get_registry_value_buffer( hkey_local_machine , "SYSTEM\\CurrentControlSet\\Control\\Session Manager\\Memory Management\\PrefetchParameters" , "BootId", &dword_val, dword_size);
1616 Если (b_ret)
1618   Объявляет — char dword_str[sizeof(dword_val)*2u+1];
1619   Вызывает buffer_to_narrow_str(&dword_val, dword_size, dword_str)
1620   Записывает в dword_str[sizeof(dword_val)*2] значение '\0'
1621   Записывает в stamp значение dword_str
1623   Записывает в b_ret значение get_registry_value_buffer( hkey_local_machine , "SYSTEM\\CurrentControlSet\\Control\\Session Manager\\Power" , "HybridBootAnimationTime", &dword_val, dword_size)
1627   Если (b_ret)
1629     Вызывает buffer_to_narrow_str(&dword_val, dword_size, dword_str)
1630     Записывает в dword_str[sizeof(dword_val)*2] значение '\0'
1631     Обновляет stamp операцией += с "_"
1632     Обновляет stamp операцией += с dword_str
1634   Записывает в b_ret значение true
1636 Возвращает b_ret
```

<a id="sym-1670805"></a>

## boost::interprocess::winapi::get_last_bootup_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 1639 · function

```
bool boost::interprocess::winapi::get_last_bootup_time(std::wstring & stamp)
```

AST · строки 1639–1667

```
1641 Объявляет — unsigned dword_val = 0;
1642 Объявляет — std::size_t dword_size = sizeof(dword_val);
1643 Объявляет — bool b_ret = get_registry_value_buffer( hkey_local_machine , L"SYSTEM\\CurrentControlSet\\Control\\Session Manager\\Memory Management\\PrefetchParameters" , L"BootId", &dword_val, dword_size);
1646 Если (b_ret)
1648   Объявляет — wchar_t dword_str[sizeof(dword_val)*2u+1];
1649   Вызывает buffer_to_wide_str(&dword_val, dword_size, dword_str)
1650   Записывает в dword_str[sizeof(dword_val)*2] значение L'\0'
1651   Записывает в stamp значение dword_str
1653   Записывает в b_ret значение get_registry_value_buffer( hkey_local_machine , L"SYSTEM\\CurrentControlSet\\Control\\Session Manager\\Power" , L"HybridBootAnimationTime", &dword_val, dword_size)
1657   Если (b_ret)
1659     Вызывает buffer_to_wide_str(&dword_val, dword_size, dword_str)
1660     Записывает в dword_str[sizeof(dword_val)*2] значение L'\0'
1661     Обновляет stamp операцией += с L"_"
1662     Обновляет stamp операцией += с dword_str
1664   Записывает в b_ret значение true
1666 Возвращает b_ret
```

<a id="sym-1670806"></a>

## boost::interprocess::winapi::eventlog_handle_closer::eventlog_handle_closer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 1708 · prototype

```
boost::interprocess::winapi::eventlog_handle_closer::eventlog_handle_closer(const handle_closer &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1670807"></a>

## boost::interprocess::winapi::eventlog_handle_closer::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 1709 · prototype

```
eventlog_handle_closer & boost::interprocess::winapi::eventlog_handle_closer::operator =(const eventlog_handle_closer &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1670808"></a>

## boost::interprocess::winapi::eventlog_handle_closer::eventlog_handle_closer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 1711 · function

```
boost::interprocess::winapi::eventlog_handle_closer::eventlog_handle_closer(void * handle)
```

AST · строки 1711–1711

```
1711 Инициализирует — : handle_(handle)
1711 Пустое тело функции.
```

<a id="sym-1670809"></a>

## boost::interprocess::winapi::eventlog_handle_closer::~eventlog_handle_closer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 1712 · function

```
boost::interprocess::winapi::eventlog_handle_closer::~eventlog_handle_closer()
```

Передаёт управление CloseEventLog с аргументами handle_. Сам вызов записан как отдельная инструкция.

AST · строки 1712–1713

```
1713 Вызывает CloseEventLog(handle_)
```

<a id="sym-1670810"></a>

## boost::interprocess::winapi::find_record_in_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 1719 · function

```
bool boost::interprocess::winapi::find_record_in_buffer(const void * pBuffer,unsigned long dwBytesRead,const CharT * provider_name,unsigned int id_to_find,interprocess_eventlogrecord * & pevent_log_record)
```

AST · строки 1719–1742

```
1722 Объявляет — const unsigned char * pRecord = static_cast<const unsigned char*>(pBuffer);
1723 Объявляет — const unsigned char * pEndOfRecords = pRecord + dwBytesRead;
1725 Цикл с условием — while (pRecord < pEndOfRecords)
1726   Объявляет — interprocess_eventlogrecord *pTypedRecord = (interprocess_eventlogrecord*)(void*)pRecord;
1729   Если (0 == winapi_traits<CharT>::cmp(provider_name, (CharT*)(void*)(pRecord + sizeof(interprocess_eventlogrecord))))
1732     Если (id_to_find == (pTypedRecord->EventID & 0xFFFF))
1733       Записывает в pevent_log_record значение pTypedRecord
1734       Возвращает true
1738   Обновляет pRecord операцией += с pTypedRecord->Length
1740 Записывает в pevent_log_record значение 0
1741 Возвращает false
```

<a id="sym-1670811"></a>

## boost::interprocess::winapi::get_last_bootup_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 1747 · function

```
bool boost::interprocess::winapi::get_last_bootup_time(std::string & stamp)
```

AST · строки 1747–1810

```
1749 Объявляет — const char *source_name = "System";
1750 Объявляет — const char *provider_name = "EventLog";
1751 Объявляет — const unsigned short event_id = 6005u;
1753 Объявляет — unsigned long status = 0;
1754 Объявляет — unsigned long dwBytesToRead = 0;
1755 Объявляет — unsigned long dwBytesRead = 0;
1756 Объявляет — unsigned long dwMinimumBytesToRead = 0;
1759 Объявляет — void *hEventLog = OpenEventLogA(0, source_name);
1760 Если (hEventLog)
1761   Объявляет — eventlog_handle_closer hnd_closer(hEventLog);
1761   Операция — (void)hnd_closer
1767   Записывает в dwBytesToRead значение max_record_buffer_size
1768   Объявляет — c_heap_deleter heap_deleter(dwBytesToRead);
1773   Если (heap_deleter.get() != 0)
1774     Цикл с условием — while (0 == status)
1775       Если (!ReadEventLogA(hEventLog, eventlog_sequential_read | eventlog_backwards_read, 0, heap_deleter.get(), dwBytesToRead, &dwBytesRead, &dwMinimumBytesToRead))
1782         Записывает в status значение get_last_error()
1783         Если (error_insufficient_buffer == status)
1784           Записывает в status значение 0
1785           Записывает в dwBytesToRead значение dwMinimumBytesToRead
1786           Вызывает heap_deleter.realloc_mem(dwMinimumBytesToRead)
1787           Если (!heap_deleter.get())
1788             Возвращает false
1791         Иначе
1792           Возвращает false
1795       Иначе
1797         Объявляет — interprocess_eventlogrecord *pTypedRecord;
1799         Если (find_record_in_buffer(heap_deleter.get(), dwBytesRead, provider_name, event_id, pTypedRecord))
1800           Объявляет — char stamp_str[sizeof(unsigned long)*3+1];
1801           Вызывает std::sprintf(&stamp_str[0], "%u", ((unsigned int)pTypedRecord->TimeGenerated))
1802           Записывает в stamp значение stamp_str
1803           Выходит из ближайшего цикла или switch — break;
1809 Возвращает true
```

<a id="sym-1670812"></a>

## boost::interprocess::winapi::get_last_bootup_time

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/win32_api.hpp, строка 1813 · function

```
bool boost::interprocess::winapi::get_last_bootup_time(std::wstring & stamp)
```

AST · строки 1813–1876

```
1815 Объявляет — const wchar_t *source_name = L"System";
1816 Объявляет — const wchar_t *provider_name = L"EventLog";
1817 Объявляет — const unsigned short event_id = 6005u;
1819 Объявляет — unsigned long status = 0;
1820 Объявляет — unsigned long dwBytesToRead = 0;
1821 Объявляет — unsigned long dwBytesRead = 0;
1822 Объявляет — unsigned long dwMinimumBytesToRead = 0;
1825 Объявляет — void *hEventLog = OpenEventLogW(0, source_name);
1826 Если (hEventLog)
1827   Объявляет — eventlog_handle_closer hnd_closer(hEventLog);
1827   Операция — (void)hnd_closer
1833   Записывает в dwBytesToRead значение max_record_buffer_size
1834   Объявляет — c_heap_deleter heap_deleter(dwBytesToRead);
1839   Если (heap_deleter.get() != 0)
1840     Цикл с условием — while (0 == status)
1841       Если (!ReadEventLogW(hEventLog, eventlog_sequential_read | eventlog_backwards_read, 0, heap_deleter.get(), dwBytesToRead, &dwBytesRead, &dwMinimumBytesToRead))
1848         Записывает в status значение get_last_error()
1849         Если (error_insufficient_buffer == status)
1850           Записывает в status значение 0
1851           Записывает в dwBytesToRead значение dwMinimumBytesToRead
1852           Вызывает heap_deleter.realloc_mem(dwMinimumBytesToRead)
1853           Если (!heap_deleter.get())
1854             Возвращает false
1857         Иначе
1858           Возвращает false
1861       Иначе
1863         Объявляет — interprocess_eventlogrecord *pTypedRecord;
1865         Если (find_record_in_buffer(heap_deleter.get(), dwBytesRead, provider_name, event_id, pTypedRecord))
1866           Объявляет — wchar_t stamp_str[sizeof(unsigned long)*3+1];
1867           Вызывает std::swprintf(&stamp_str[0], L"%u", ((unsigned int)pTypedRecord->TimeGenerated))
1868           Записывает в stamp значение stamp_str
1869           Выходит из ближайшего цикла или switch — break;
1875 Возвращает true
```

<a id="sym-1670813"></a>

## boost::interprocess::ipcdetail::intermodule_singleton_helpers::windows_semaphore_based_map::windows_semaphore_based_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/windows_intermodule_singleton.hpp, строка 60 · function

```
boost::interprocess::ipcdetail::intermodule_singleton_helpers::windows_semaphore_based_map::windows_semaphore_based_map()
```

AST · строки 60–155

```
62 Объявляет — map_type *m = new map_type;
63 Объявляет — boost::uint32_t initial_count = 0;
64 Объявляет — boost::uint32_t max_count = 0;
75 Если (sizeof(void*) == sizeof(boost::uint32_t))
83   Объявляет — union caster_union { void *addr; boost::uint32_t addr_uint32; } caster;
88   Записывает в caster.addr значение m
90   Вызывает BOOST_ASSERT((caster.addr_uint32 & boost::uint32_t(3)) == 0)
91   Записывает в max_count значение caster.addr_uint32 >> 2
93 Иначе
93   Если (sizeof(void*) == sizeof(boost::uint64_t))
96     Объявляет — union caster_union { void *addr; boost::uint64_t addr_uint64; } caster;
101     Записывает в caster.addr значение m
115     Записывает в caster.addr значение m
116     Вызывает BOOST_ASSERT((caster.addr_uint64 & boost::uint64_t(3)) == 0)
117     Записывает в max_count значение boost::uint32_t(caster.addr_uint64 >> 32)
118     Записывает в initial_count значение boost::uint32_t(caster.addr_uint64 & boost::uint64_t(0x00000000FFFFFFFF))
119     Записывает в initial_count значение initial_count/4
121     Вызывает BOOST_ASSERT((max_count & boost::uint32_t(0xC0000000)) == 0)
123     Обновляет max_count операцией |= с boost::uint32_t(0x40000000)
125 Объявляет — bool created = false;
126 Объявляет — const permissions & perm = permissions();
127 Объявляет — std::string pid_creation_time, name;
128 Вызывает get_pid_creation_time_str(pid_creation_time)
129 Записывает в name значение "bipc_gmap_sem_lock_"
130 Обновляет name операцией += с pid_creation_time
131 Объявляет — bool success = m_mtx_lock.open_or_create(name.c_str(), perm);
132 Записывает в name значение "bipc_gmap_sem_count_"
133 Обновляет name операцией += с pid_creation_time
134 Объявляет — scoped_lock<winapi_mutex_wrapper> lck(m_mtx_lock);
136 Записывает в success значение success && m_sem_count.open_or_create ( name.c_str(), static_cast<long>(0), winapi_semaphore_wrapper::MaxCount, perm, created)
138 Записывает в name значение "bipc_gmap_sem_map_"
139 Обновляет name операцией += с pid_creation_time
140 Записывает в success значение success && m_sem_map.open_or_create (name.c_str(), (long)initial_count, (long)max_count, perm, created)
142 Если (!success)
143   Операция — delete m
145   Выбрасывает исключение — throw int(0);
147 Если (!created)
148   Операция — delete m
150 Иначе
151   Вызывает BOOST_ASSERT(&get_map_unlocked() == m)
153 Вызывает m_sem_count.post()
```

<a id="sym-1670814"></a>

## boost::interprocess::ipcdetail::intermodule_singleton_helpers::windows_semaphore_based_map::get_map_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/windows_intermodule_singleton.hpp, строка 157 · function

```
map_type & boost::interprocess::ipcdetail::intermodule_singleton_helpers::windows_semaphore_based_map::get_map_unlocked()
```

Границы Ctags · строки 157–185

```
159 Если (sizeof(void*) == sizeof(boost::uint32_t))
160   Объявляет — union caster_union { void *addr; boost::uint32_t addr_uint32; } caster;
165   Записывает в caster.addr значение 0
166   Записывает в caster.addr_uint32 значение boost::uint32_t(m_sem_map.limit())
167   Записывает в caster.addr_uint32 значение caster.addr_uint32 << 2u
168   Возвращает *static_cast<map_type*>(caster.addr)
170 Иначе
171   Объявляет — union caster_union { void *addr; boost::uint64_t addr_uint64; } caster;
176   Объявляет — boost::uint32_t max_count(boost::uint32_t(m_sem_map.limit())) , initial_count(boost::uint32_t(m_sem_map.value()));
179   Обновляет max_count операцией &= с boost::uint32_t(0xBFFFFFFF)
180   Записывает в caster.addr_uint64 значение max_count
181   Записывает в caster.addr_uint64 значение caster.addr_uint64 << 32u
182   Обновляет caster.addr_uint64 операцией |= с boost::uint64_t(initial_count) << 2
183   Возвращает *static_cast<map_type*>(caster.addr)
```

<a id="sym-1670815"></a>

## boost::interprocess::ipcdetail::intermodule_singleton_helpers::windows_semaphore_based_map::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/windows_intermodule_singleton.hpp, строка 187 · function

```
ref_count_ptr * boost::interprocess::ipcdetail::intermodule_singleton_helpers::windows_semaphore_based_map::find(const char * name)
```

AST · строки 187–198

```
189 Объявляет — scoped_lock<winapi_mutex_wrapper> lck(m_mtx_lock);
190 Объявляет — map_type &map = this->get_map_unlocked();
191 Объявляет — map_type::iterator it = map.find(boost::container::string(name));
192 Если (it != map.end())
193   Возвращает &it->second
195 Иначе
196   Возвращает 0
```

<a id="sym-1670816"></a>

## boost::interprocess::ipcdetail::intermodule_singleton_helpers::windows_semaphore_based_map::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/windows_intermodule_singleton.hpp, строка 200 · function

```
ref_count_ptr * boost::interprocess::ipcdetail::intermodule_singleton_helpers::windows_semaphore_based_map::insert(const char * name,const ref_count_ptr & ref)
```

AST · строки 200–206

```
202 Объявляет — scoped_lock<winapi_mutex_wrapper> lck(m_mtx_lock);
203 Объявляет — map_type &map = this->get_map_unlocked();
204 Объявляет — map_type::iterator it = map.insert(map_type::value_type(boost::container::string(name), ref)).first;
205 Возвращает &it->second
```

<a id="sym-1670817"></a>

## boost::interprocess::ipcdetail::intermodule_singleton_helpers::windows_semaphore_based_map::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/windows_intermodule_singleton.hpp, строка 208 · function

```
bool boost::interprocess::ipcdetail::intermodule_singleton_helpers::windows_semaphore_based_map::erase(const char * name)
```

AST · строки 208–213

```
210 Объявляет — scoped_lock<winapi_mutex_wrapper> lck(m_mtx_lock);
211 Объявляет — map_type &map = this->get_map_unlocked();
212 Возвращает map.erase(boost::container::string(name)) != 0
```

<a id="sym-1670818"></a>

## boost::interprocess::ipcdetail::intermodule_singleton_helpers::windows_semaphore_based_map::atomic_func

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/windows_intermodule_singleton.hpp, строка 216 · function

```
void boost::interprocess::ipcdetail::intermodule_singleton_helpers::windows_semaphore_based_map::atomic_func(F & f)
```

AST · строки 216–220

```
218 Объявляет — scoped_lock<winapi_mutex_wrapper> lck(m_mtx_lock);
219 Вызывает f()
```

<a id="sym-1670819"></a>

## boost::interprocess::ipcdetail::intermodule_singleton_helpers::windows_semaphore_based_map::~windows_semaphore_based_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/windows_intermodule_singleton.hpp, строка 222 · function

```
boost::interprocess::ipcdetail::intermodule_singleton_helpers::windows_semaphore_based_map::~windows_semaphore_based_map()
```

AST · строки 222–235

```
224 Объявляет — scoped_lock<winapi_mutex_wrapper> lck(m_mtx_lock);
225 Вызывает m_sem_count.wait()
226 Если (0 == m_sem_count.value())
227   Объявляет — map_type &map = this->get_map_unlocked();
228   Вызывает BOOST_ASSERT(map.empty())
229   Операция — delete &map
232 Вызывает m_sem_map.close()
233 Вызывает m_sem_count.close()
```

<a id="sym-1670820"></a>

## boost::interprocess::ipcdetail::intermodule_singleton_helpers::thread_safe_global_map_dependant::apply_gmem_erase_logic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/windows_intermodule_singleton.hpp, строка 246 · function

```
void boost::interprocess::ipcdetail::intermodule_singleton_helpers::thread_safe_global_map_dependant::apply_gmem_erase_logic(const char *,const char *)
```

AST · строки 246–246

```
246 Пустое тело функции.
```

<a id="sym-1670821"></a>

## boost::interprocess::ipcdetail::intermodule_singleton_helpers::thread_safe_global_map_dependant::remove_old_gmem

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/windows_intermodule_singleton.hpp, строка 248 · function

```
bool boost::interprocess::ipcdetail::intermodule_singleton_helpers::thread_safe_global_map_dependant::remove_old_gmem()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 248–249

```
249 Возвращает true
```

<a id="sym-1670822"></a>

## boost::interprocess::ipcdetail::intermodule_singleton_helpers::thread_safe_global_map_dependant::lock_file_logic::lock_file_logic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/windows_intermodule_singleton.hpp, строка 253 · function

```
boost::interprocess::ipcdetail::intermodule_singleton_helpers::thread_safe_global_map_dependant::lock_file_logic::lock_file_logic(windows_semaphore_based_map &)
```

AST · строки 253–255

```
254 Инициализирует — : retry_with_new_map(false)
255 Пустое тело функции.
```

<a id="sym-1670823"></a>

## boost::interprocess::ipcdetail::intermodule_singleton_helpers::thread_safe_global_map_dependant::lock_file_logic::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/windows_intermodule_singleton.hpp, строка 257 · function

```
void boost::interprocess::ipcdetail::intermodule_singleton_helpers::thread_safe_global_map_dependant::lock_file_logic::operator ()(void)
```

AST · строки 257–257

```
257 Пустое тело функции.
```

<a id="sym-1670824"></a>

## boost::interprocess::ipcdetail::intermodule_singleton_helpers::thread_safe_global_map_dependant::lock_file_logic::retry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/windows_intermodule_singleton.hpp, строка 258 · function

```
bool boost::interprocess::ipcdetail::intermodule_singleton_helpers::thread_safe_global_map_dependant::lock_file_logic::retry() const
```

AST · строки 258–258

```
258 Возвращает retry_with_new_map
```

<a id="sym-1670825"></a>

## boost::interprocess::ipcdetail::intermodule_singleton_helpers::thread_safe_global_map_dependant::construct_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/windows_intermodule_singleton.hpp, строка 263 · function

```
void boost::interprocess::ipcdetail::intermodule_singleton_helpers::thread_safe_global_map_dependant::construct_map(void * addr)
```

AST · строки 263–266

```
265 Операция — ::new (addr)windows_semaphore_based_map
```

<a id="sym-1670826"></a>

## boost::interprocess::ipcdetail::intermodule_singleton_helpers::thread_safe_global_map_dependant::unlink_map_logic::unlink_map_logic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/windows_intermodule_singleton.hpp, строка 270 · function

```
boost::interprocess::ipcdetail::intermodule_singleton_helpers::thread_safe_global_map_dependant::unlink_map_logic::unlink_map_logic(windows_semaphore_based_map &)
```

AST · строки 270–271

```
271 Пустое тело функции.
```

<a id="sym-1670827"></a>

## boost::interprocess::ipcdetail::intermodule_singleton_helpers::thread_safe_global_map_dependant::unlink_map_logic::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/windows_intermodule_singleton.hpp, строка 272 · function

```
void boost::interprocess::ipcdetail::intermodule_singleton_helpers::thread_safe_global_map_dependant::unlink_map_logic::operator ()()
```

AST · строки 272–272

```
272 Пустое тело функции.
```

<a id="sym-1670828"></a>

## boost::interprocess::ipcdetail::intermodule_singleton_helpers::thread_safe_global_map_dependant::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/windows_intermodule_singleton.hpp, строка 275 · function

```
ref_count_ptr * boost::interprocess::ipcdetail::intermodule_singleton_helpers::thread_safe_global_map_dependant::find(windows_semaphore_based_map & map,const char * name)
```

Возвращает результат map.find с аргументами name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 275–278

```
277 Возвращает map.find(name)
```

<a id="sym-1670829"></a>

## boost::interprocess::ipcdetail::intermodule_singleton_helpers::thread_safe_global_map_dependant::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/windows_intermodule_singleton.hpp, строка 280 · function

```
ref_count_ptr * boost::interprocess::ipcdetail::intermodule_singleton_helpers::thread_safe_global_map_dependant::insert(windows_semaphore_based_map & map,const char * name,const ref_count_ptr & ref)
```

Возвращает результат map.insert с аргументами name, ref. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 280–283

```
282 Возвращает map.insert(name, ref)
```

<a id="sym-1670830"></a>

## boost::interprocess::ipcdetail::intermodule_singleton_helpers::thread_safe_global_map_dependant::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/windows_intermodule_singleton.hpp, строка 285 · function

```
bool boost::interprocess::ipcdetail::intermodule_singleton_helpers::thread_safe_global_map_dependant::erase(windows_semaphore_based_map & map,const char * name)
```

Возвращает результат map.erase с аргументами name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 285–288

```
287 Возвращает map.erase(name)
```

<a id="sym-1670831"></a>

## boost::interprocess::ipcdetail::intermodule_singleton_helpers::thread_safe_global_map_dependant::atomic_func

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/windows_intermodule_singleton.hpp, строка 291 · function

```
void boost::interprocess::ipcdetail::intermodule_singleton_helpers::thread_safe_global_map_dependant::atomic_func(windows_semaphore_based_map & map,F & f)
```

Передаёт управление map.atomic_func с аргументами f. Сам вызов записан как отдельная инструкция.

AST · строки 291–294

```
293 Вызывает map.atomic_func(f)
```

<a id="sym-1670832"></a>

## boost::interprocess::ignore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/workaround.hpp, строка 271 · function

```
BOOST_FORCEINLINE BOOST_CXX14_CONSTEXPR void boost::interprocess::ignore(T1 const &)
```

AST · строки 271–272

```
272 Пустое тело функции.
```

<a id="sym-1670833"></a>

## boost::interprocess::xsi_shared_memory_file_wrapper::xsi_shared_memory_file_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/xsi_shared_memory_file_wrapper.hpp, строка 54 · function

```
boost::interprocess::xsi_shared_memory_file_wrapper::xsi_shared_memory_file_wrapper()
```

AST · строки 54–54

```
54 Инициализирует — : xsi_shared_memory()
54 Пустое тело функции.
```

<a id="sym-1670834"></a>

## boost::interprocess::xsi_shared_memory_file_wrapper::xsi_shared_memory_file_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/xsi_shared_memory_file_wrapper.hpp, строка 56 · function

```
boost::interprocess::xsi_shared_memory_file_wrapper::xsi_shared_memory_file_wrapper(create_only_t,const xsi_key & key,mode_t,std::size_t size,const permissions & perm=permissions ())
```

AST · строки 56–58

```
57 Инициализирует — : xsi_shared_memory(create_only_t(), key, size, perm.get_permissions())
58 Пустое тело функции.
```

<a id="sym-1670835"></a>

## boost::interprocess::xsi_shared_memory_file_wrapper::xsi_shared_memory_file_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/xsi_shared_memory_file_wrapper.hpp, строка 60 · function

```
boost::interprocess::xsi_shared_memory_file_wrapper::xsi_shared_memory_file_wrapper(open_or_create_t,const xsi_key & key,mode_t,std::size_t size,const permissions & perm=permissions ())
```

AST · строки 60–62

```
61 Инициализирует — : xsi_shared_memory(open_or_create_t(), key, size, perm.get_permissions())
62 Пустое тело функции.
```

<a id="sym-1670836"></a>

## boost::interprocess::xsi_shared_memory_file_wrapper::xsi_shared_memory_file_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/xsi_shared_memory_file_wrapper.hpp, строка 64 · function

```
boost::interprocess::xsi_shared_memory_file_wrapper::xsi_shared_memory_file_wrapper(open_only_t,const xsi_key & key,mode_t,const permissions &=permissions ())
```

AST · строки 64–66

```
65 Инициализирует — : xsi_shared_memory(open_only_t(), key)
66 Пустое тело функции.
```

<a id="sym-1670837"></a>

## boost::interprocess::xsi_shared_memory_file_wrapper::xsi_shared_memory_file_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/xsi_shared_memory_file_wrapper.hpp, строка 68 · function

```
boost::interprocess::xsi_shared_memory_file_wrapper::xsi_shared_memory_file_wrapper(BOOST_RV_REF (xsi_shared_memory_file_wrapper)moved)
```

Передаёт управление this->swap с аргументами moved. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 68–69

```
69 Вызывает this->swap(moved)
```

<a id="sym-1670838"></a>

## boost::interprocess::xsi_shared_memory_file_wrapper::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/xsi_shared_memory_file_wrapper.hpp, строка 71 · function

```
xsi_shared_memory_file_wrapper & boost::interprocess::xsi_shared_memory_file_wrapper::operator =(BOOST_RV_REF (xsi_shared_memory_file_wrapper)moved)
```

Границы Ctags · строки 71–76

```
73 Объявляет — xsi_shared_memory_file_wrapper tmp(boost::move(moved));
74 Вызывает this->swap(tmp)
75 Возвращает *this
```

<a id="sym-1670839"></a>

## boost::interprocess::xsi_shared_memory_file_wrapper::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/detail/xsi_shared_memory_file_wrapper.hpp, строка 79 · function

```
void boost::interprocess::xsi_shared_memory_file_wrapper::swap(xsi_shared_memory_file_wrapper & other)
```

Передаёт управление this->xsi_shared_memory::swap с аргументами other. Сам вызов записан как отдельная инструкция.

AST · строки 79–80

```
80 Вызывает this->xsi_shared_memory::swap(other)
```

<a id="sym-1670840"></a>

## boost::interprocess::system_error_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/errors.hpp, строка 56 · function

```
int boost::interprocess::system_error_code()
```

AST · строки 56–63

```
58 Ветка препроцессора — #if defined (BOOST_INTERPROCESS_WINDOWS)
59   Возвращает (int)winapi::get_last_error()
60   Ветка препроцессора — #else
61     Возвращает errno
```

<a id="sym-1670841"></a>

## boost::interprocess::fill_system_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/errors.hpp, строка 67 · function

```
void boost::interprocess::fill_system_message(int sys_err_code,std::string & str)
```

AST · строки 67–91

```
69 Объявляет — void *lpMsgBuf;
70 Объявляет — unsigned long ret = winapi::format_message( winapi::format_message_allocate_buffer | winapi::format_message_from_system | winapi::format_message_ignore_inserts, 0, (unsigned long)sys_err_code, winapi::make_lang_id(winapi::lang_neutral, winapi::sublang_default), // Default language reinterpret_cast<char *>(&lpMsgBuf), 0, 0 );
81 Если (ret != 0)
82   Обновляет str операцией += с static_cast<const char*>(lpMsgBuf)
83   Вызывает winapi::local_free( lpMsgBuf )
84   Цикл с условием — while ( str.size() && (str[str.size()-1] == '\n' || str[str.size()-1] == '\r') )
86     Вызывает str.erase( str.size()-1 )
88 Иначе
89   Обновляет str операцией += с "WinApi FormatMessage returned error"
```

<a id="sym-1670842"></a>

## boost::interprocess::fill_system_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/errors.hpp, строка 93 · function

```
void boost::interprocess::fill_system_message(int system_error,std::string & str)
```

AST · строки 93–94

```
94 Записывает в str значение std::strerror(system_error)
```

<a id="sym-1670843"></a>

## boost::interprocess::lookup_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/errors.hpp, строка 195 · function

```
error_code_t boost::interprocess::lookup_error(native_error_t err)
```

AST · строки 195–203

```
197 Объявляет — const ec_xlate *cur = &ec_table[0], *end = cur + sizeof(ec_table)/sizeof(ec_xlate);
199 Цикл — for (;cur != end; ++cur )
200   Если ( err == cur->sys_ec )
200     Возвращает cur->ec
202 Возвращает system_error
```

<a id="sym-1670844"></a>

## boost::interprocess::error_info::error_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/errors.hpp, строка 207 · function

```
boost::interprocess::error_info::error_info(error_code_t ec=other_error)
```

AST · строки 207–209

```
208 Инициализирует — : m_nat(0), m_ec(ec)
209 Пустое тело функции.
```

<a id="sym-1670845"></a>

## boost::interprocess::error_info::error_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/errors.hpp, строка 211 · function

```
boost::interprocess::error_info::error_info(native_error_t sys_err_code)
```

AST · строки 211–213

```
212 Инициализирует — : m_nat(sys_err_code), m_ec(lookup_error(sys_err_code))
213 Пустое тело функции.
```

<a id="sym-1670846"></a>

## boost::interprocess::error_info::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/errors.hpp, строка 215 · function

```
error_info & boost::interprocess::error_info::operator =(error_code_t ec)
```

Границы Ctags · строки 215–220

```
217 Записывает в m_nat значение 0
218 Записывает в m_ec значение ec
219 Возвращает *this
```

<a id="sym-1670847"></a>

## boost::interprocess::error_info::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/errors.hpp, строка 222 · function

```
error_info & boost::interprocess::error_info::operator =(native_error_t sys_err_code)
```

Границы Ctags · строки 222–227

```
224 Записывает в m_nat значение sys_err_code
225 Записывает в m_ec значение lookup_error(sys_err_code)
226 Возвращает *this
```

<a id="sym-1670848"></a>

## boost::interprocess::error_info::get_native_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/errors.hpp, строка 229 · function

```
native_error_t boost::interprocess::error_info::get_native_error() const
```

AST · строки 229–230

```
230 Возвращает m_nat
```

<a id="sym-1670849"></a>

## boost::interprocess::error_info::get_error_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/errors.hpp, строка 232 · function

```
error_code_t boost::interprocess::error_info::get_error_code() const
```

AST · строки 232–233

```
233 Возвращает m_ec
```

<a id="sym-1670850"></a>

## boost::interprocess::interprocess_exception::interprocess_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/exceptions.hpp, строка 39 · function

```
boost::interprocess::interprocess_exception::interprocess_exception(const char * err)
```

AST с фрагментами · строки 39–44

```
40 Инициализирует — : m_err(other_error)
42 Операция — BOOST_INTERPROCESS_TRY { m_str = err
```

<a id="sym-1670851"></a>

## boost::interprocess::interprocess_exception::interprocess_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/exceptions.hpp, строка 46 · function

```
boost::interprocess::interprocess_exception::interprocess_exception(const error_info & err_info,const char * str=0)
```

AST с фрагментами · строки 46–61

```
47 Инициализирует — : m_err(err_info)
49 Операция — BOOST_INTERPROCESS_TRY{ if(m_err.get_native_error() != 0){ fill_system_message(m_err.get_native_error(), m_str); } else if(str){ m_str = str; } else{ m_str = "boost::interprocess_exception::library_error"; } }
60 Вложенное определение — BOOST_INTERPROCESS_CATCH(...){}
60 Операция — BOOST_INTERPROCESS_CATCH_END
```

<a id="sym-1670852"></a>

## boost::interprocess::interprocess_exception::~interprocess_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/exceptions.hpp, строка 63 · function

```
boost::interprocess::interprocess_exception::~interprocess_exception()
```

Границы Ctags · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-1670853"></a>

## boost::interprocess::interprocess_exception::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/exceptions.hpp, строка 65 · function

```
const char * boost::interprocess::interprocess_exception::what() const
```

Возвращает результат m_str.c_str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 65–66

```
66 Возвращает m_str.c_str()
```

<a id="sym-1670854"></a>

## boost::interprocess::interprocess_exception::get_native_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/exceptions.hpp, строка 68 · function

```
native_error_t boost::interprocess::interprocess_exception::get_native_error() const
```

Возвращает результат m_err.get_native_error без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–68

```
68 Возвращает m_err.get_native_error()
```

<a id="sym-1670855"></a>

## boost::interprocess::interprocess_exception::get_error_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/exceptions.hpp, строка 71 · function

```
error_code_t boost::interprocess::interprocess_exception::get_error_code() const
```

Возвращает результат m_err.get_error_code без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает m_err.get_error_code()
```

<a id="sym-1670856"></a>

## boost::interprocess::lock_exception::lock_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/exceptions.hpp, строка 85 · function

```
boost::interprocess::lock_exception::lock_exception(error_code_t err=lock_error)
```

AST · строки 85–87

```
86 Инициализирует — : interprocess_exception(err)
87 Пустое тело функции.
```

<a id="sym-1670857"></a>

## boost::interprocess::lock_exception::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/exceptions.hpp, строка 89 · function

```
const char * boost::interprocess::lock_exception::what() const
```

Границы Ctags · строки 89–90

```
90 Возвращает "boost::interprocess::lock_exception"
```

<a id="sym-1670858"></a>

## boost::interprocess::bad_alloc::bad_alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/exceptions.hpp, строка 99 · function

```
boost::interprocess::bad_alloc::bad_alloc()
```

AST · строки 99–99

```
99 Инициализирует — : interprocess_exception("::boost::interprocess::bad_alloc")
99 Пустое тело функции.
```

<a id="sym-1670859"></a>

## boost::interprocess::bad_alloc::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/exceptions.hpp, строка 101 · function

```
const char * boost::interprocess::bad_alloc::what() const
```

Границы Ctags · строки 101–102

```
102 Возвращает "boost::interprocess::bad_alloc"
```

<a id="sym-1670860"></a>

## boost::interprocess::file_mapping::file_mapping

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/file_mapping.hpp, строка 61 · prototype

```
boost::interprocess::file_mapping::file_mapping(const char * filename,mode_t mode)
```

[Разбор связанной реализации](symbols-1671.md#sym-1670878)

Комментарий исходника

```
!Opens a file mapping of file "filename", starting in offset
!"file_offset", and the mapping's size will be "size". The mapping
!can be opened for read-only "read_only" or read-write "read_write"
!modes. Throws interprocess_exception on error.
```

<a id="sym-1670861"></a>

## boost::interprocess::file_mapping::file_mapping

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/file_mapping.hpp, строка 71 · prototype

```
boost::interprocess::file_mapping::file_mapping(const wchar_t * filename,mode_t mode)
```

[Разбор связанной реализации](symbols-1671.md#sym-1670880)

Комментарий исходника

```
!Opens a file mapping of file "filename", starting in offset
!"file_offset", and the mapping's size will be "size". The mapping
!can be opened for read-only "read_only" or read-write "read_write"
!modes. Throws interprocess_exception on error.
!
!Note: This function is only available on operating systems with
!      native wchar_t APIs (e.g. Windows).
```

<a id="sym-1670862"></a>

## boost::interprocess::file_mapping::file_mapping

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/file_mapping.hpp, строка 77 · function

```
boost::interprocess::file_mapping::file_mapping(BOOST_RV_REF (file_mapping)moved)
```

Передаёт управление this->swap с аргументами moved. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 77–80

```
80 Вызывает this->swap(moved)
```

<a id="sym-1670863"></a>

## boost::interprocess::file_mapping::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/file_mapping.hpp, строка 85 · function

```
file_mapping & boost::interprocess::file_mapping::operator =(BOOST_RV_REF (file_mapping)moved)
```

Границы Ctags · строки 85–90

```
87 Объявляет — file_mapping tmp(boost::move(moved));
88 Вызывает this->swap(tmp)
89 Возвращает *this
```

<a id="sym-1670864"></a>

## boost::interprocess::file_mapping::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/file_mapping.hpp, строка 94 · prototype

```
void boost::interprocess::file_mapping::swap(file_mapping & other)
```

[Разбор связанной реализации](symbols-1671.md#sym-1670875)

Комментарий исходника

```
!Swaps to file_mappings.
!Does not throw.
```

<a id="sym-1670865"></a>

## boost::interprocess::file_mapping::get_mode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/file_mapping.hpp, строка 98 · prototype

```
mode_t boost::interprocess::file_mapping::get_mode() const
```

[Разбор связанной реализации](symbols-1671.md#sym-1670877)

Комментарий исходника

```
!Returns access mode
!used in the constructor
```

<a id="sym-1670866"></a>

## boost::interprocess::file_mapping::get_mapping_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/file_mapping.hpp, строка 102 · prototype

```
mapping_handle_t boost::interprocess::file_mapping::get_mapping_handle() const
```

[Разбор связанной реализации](symbols-1671.md#sym-1670876)

Комментарий исходника

```
!Obtains the mapping handle
!to be used with mapped_region
```

<a id="sym-1670867"></a>

## boost::interprocess::file_mapping::~file_mapping

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/file_mapping.hpp, строка 106 · prototype

```
boost::interprocess::file_mapping::~file_mapping()
```

[Разбор связанной реализации](symbols-1671.md#sym-1670873)

Комментарий исходника

```
!Destroys the file mapping. All mapped regions created from this are still
!valid. Does not throw
```

<a id="sym-1670868"></a>

## boost::interprocess::file_mapping::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/file_mapping.hpp, строка 110 · prototype

```
const char * boost::interprocess::file_mapping::get_name() const
```

[Разбор связанной реализации](symbols-1671.md#sym-1670874)

Комментарий исходника

```
!Returns the name of the file
!used in the constructor.
```

<a id="sym-1670869"></a>

## boost::interprocess::file_mapping::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/file_mapping.hpp, строка 116 · prototype

```
bool boost::interprocess::file_mapping::remove(const char * filename)
```

[Разбор связанной реализации](symbols-1671.md#sym-1670879)

Комментарий исходника

```
!Removes the file named "filename" even if it's been memory mapped.
!Returns true on success.
!The function might fail in some operating systems if the file is
!being used other processes and no deletion permission was shared.
```

<a id="sym-1670870"></a>

## boost::interprocess::file_mapping::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/file_mapping.hpp, строка 126 · prototype

```
bool boost::interprocess::file_mapping::remove(const wchar_t * filename)
```

[Разбор связанной реализации](symbols-1671.md#sym-1670881)

Комментарий исходника

```
!Removes the file named "filename" even if it's been memory mapped.
!Returns true on success.
!The function might fail in some operating systems if the file is
!being used other processes and no deletion permission was shared.
!
!Note: This function is only available on operating systems with
!      native wchar_t APIs (e.g. Windows).
```

<a id="sym-1670871"></a>

## boost::interprocess::file_mapping::priv_close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/file_mapping.hpp, строка 132 · prototype

```
void boost::interprocess::file_mapping::priv_close()
```

[Разбор связанной реализации](symbols-1671.md#sym-1670882)

Комментарий исходника

```
!Closes a previously opened file mapping. Never throws.
```

<a id="sym-1670872"></a>

## boost::interprocess::file_mapping::file_mapping

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/file_mapping.hpp, строка 139 · function

```
boost::interprocess::file_mapping::file_mapping()
```

AST · строки 139–142

```
140 Инициализирует — : m_handle(file_handle_t(ipcdetail::invalid_file())) , m_mode(read_only)
142 Пустое тело функции.
```

<a id="sym-1670873"></a>

## boost::interprocess::file_mapping::~file_mapping

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/file_mapping.hpp, строка 144 · function

```
boost::interprocess::file_mapping::~file_mapping()
```

Передаёт управление this->priv_close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 144–145

```
145 Вызывает this->priv_close()
```

<a id="sym-1670874"></a>

## boost::interprocess::file_mapping::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/file_mapping.hpp, строка 147 · function

```
const char * boost::interprocess::file_mapping::get_name() const
```

Возвращает результат m_filename.getn без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–148

```
148 Возвращает m_filename.getn()
```

<a id="sym-1670875"></a>

## boost::interprocess::file_mapping::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/file_mapping.hpp, строка 150 · function

```
void boost::interprocess::file_mapping::swap(file_mapping & other)
```

AST · строки 150–155

```
152 Вызывает (simple_swap)(m_handle, other.m_handle)
153 Вызывает (simple_swap)(m_mode, other.m_mode)
154 Вызывает m_filename.swap(other.m_filename)
```

<a id="sym-1670876"></a>

## boost::interprocess::file_mapping::get_mapping_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/file_mapping.hpp, строка 157 · function

```
mapping_handle_t boost::interprocess::file_mapping::get_mapping_handle() const
```

Возвращает результат ipcdetail::mapping_handle_from_file_handle с аргументами m_handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–158

```
158 Возвращает ipcdetail::mapping_handle_from_file_handle(m_handle)
```

<a id="sym-1670877"></a>

## boost::interprocess::file_mapping::get_mode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/file_mapping.hpp, строка 160 · function

```
mode_t boost::interprocess::file_mapping::get_mode() const
```

AST · строки 160–161

```
161 Возвращает m_mode
```

<a id="sym-1670878"></a>

## boost::interprocess::file_mapping::file_mapping

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/file_mapping.hpp, строка 163 · function

```
boost::interprocess::file_mapping::file_mapping(const char * filename,mode_t mode)
```

AST · строки 163–183

```
165 Инициализирует — : m_filename(filename)
168 Если (mode != read_write && mode != read_only)
169   Объявляет — error_info err = other_error;
170   Выбрасывает исключение — throw interprocess_exception(err);
174 Записывает в m_handle значение ipcdetail::open_existing_file(filename, mode)
177 Если (m_handle == ipcdetail::invalid_file())
178   Объявляет — error_info err = system_error_code();
179   Вызывает this->priv_close()
180   Выбрасывает исключение — throw interprocess_exception(err);
182 Записывает в m_mode значение mode
```

<a id="sym-1670879"></a>

## boost::interprocess::file_mapping::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/file_mapping.hpp, строка 185 · function

```
bool boost::interprocess::file_mapping::remove(const char * filename)
```

Возвращает результат ipcdetail::delete_file с аргументами filename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–186

```
186 Возвращает ipcdetail::delete_file(filename)
```

<a id="sym-1670880"></a>

## boost::interprocess::file_mapping::file_mapping

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/file_mapping.hpp, строка 189 · function

```
boost::interprocess::file_mapping::file_mapping(const wchar_t * filename,mode_t mode)
```

AST · строки 189–209

```
191 Инициализирует — : m_filename(filename)
194 Если (mode != read_write && mode != read_only)
195   Объявляет — error_info err = other_error;
196   Выбрасывает исключение — throw interprocess_exception(err);
200 Записывает в m_handle значение ipcdetail::open_existing_file(filename, mode)
203 Если (m_handle == ipcdetail::invalid_file())
204   Объявляет — error_info err = system_error_code();
205   Вызывает this->priv_close()
206   Выбрасывает исключение — throw interprocess_exception(err);
208 Записывает в m_mode значение mode
```

<a id="sym-1670881"></a>

## boost::interprocess::file_mapping::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/file_mapping.hpp, строка 211 · function

```
bool boost::interprocess::file_mapping::remove(const wchar_t * filename)
```

Возвращает результат ipcdetail::delete_file с аргументами filename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–212

```
212 Возвращает ipcdetail::delete_file(filename)
```

<a id="sym-1670882"></a>

## boost::interprocess::file_mapping::priv_close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/file_mapping.hpp, строка 219 · function

```
void boost::interprocess::file_mapping::priv_close()
```

AST · строки 219–225

```
221 Если (m_handle != ipcdetail::invalid_file())
222   Вызывает ipcdetail::close_file(m_handle)
223   Записывает в m_handle значение ipcdetail::invalid_file()
```

<a id="sym-1670883"></a>

## boost::interprocess::remove_file_on_destroy::remove_file_on_destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/file_mapping.hpp, строка 235 · function

```
boost::interprocess::remove_file_on_destroy::remove_file_on_destroy(const char * name)
```

AST · строки 235–237

```
236 Инициализирует — : m_name(name)
237 Пустое тело функции.
```

<a id="sym-1670884"></a>

## boost::interprocess::remove_file_on_destroy::~remove_file_on_destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/file_mapping.hpp, строка 239 · function

```
boost::interprocess::remove_file_on_destroy::~remove_file_on_destroy()
```

Передаёт управление ipcdetail::delete_file с аргументами m_name. Сам вызов записан как отдельная инструкция.

AST · строки 239–240

```
240 Вызывает ipcdetail::delete_file(m_name)
```

<a id="sym-1670885"></a>

## boost::interprocess::flat_map_index::flat_map_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/indexes/flat_map_index.hpp, строка 90 · function

```
boost::interprocess::flat_map_index::flat_map_index(segment_manager_base * segment_mngr)
```

AST · строки 90–93

```
91 Инициализирует — : base_type(typename index_aux::key_less(), typename index_aux::allocator_type(segment_mngr))
93 Пустое тело функции.
```

<a id="sym-1670886"></a>

## boost::interprocess::flat_map_index::insert_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/indexes/flat_map_index.hpp, строка 95 · function

```
std::pair<iterator,bool> boost::interprocess::flat_map_index::insert_check(const compare_key_type & key,insert_commit_data &)
```

AST · строки 95–102

```
98 Объявляет — std::pair<iterator, bool> r;
99 Записывает в r.first значение this->base_type::find(key_type(key.str(), key.len()))
100 Записывает в r.second значение r.first == this->base_type::end()
101 Возвращает r
```

<a id="sym-1670887"></a>

## boost::interprocess::flat_map_index::insert_commit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/indexes/flat_map_index.hpp, строка 104 · function

```
iterator boost::interprocess::flat_map_index::insert_commit(const compare_key_type & k,void * context,index_data_t &,insert_commit_data &)
```

AST · строки 104–109

```
108 Возвращает this->base_type::insert(value_type(key_type(k.str(), k.len()), mapped_type(context))).first
```

<a id="sym-1670888"></a>

## boost::interprocess::flat_map_index::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/indexes/flat_map_index.hpp, строка 111 · function

```
iterator boost::interprocess::flat_map_index::find(const compare_key_type & k)
```

AST · строки 111–112

```
112 Возвращает this->base_type::find(key_type(k.str(), k.len()))
```

<a id="sym-1670889"></a>

## boost::interprocess::iset_index_aux::less_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/indexes/iset_index.hpp, строка 62 · function

```
bool boost::interprocess::iset_index_aux::less_function::operator ()(const compare_key_type & i,const value_type & b) const
```

AST · строки 62–69

```
64 Объявляет — std::size_t blen = b.name_length();
65 Возвращает (i.m_len < blen) || (i.m_len == blen && std::char_traits<char_type>::compare (i.mp_str, b.name(), i.m_len) < 0)
```

<a id="sym-1670890"></a>

## boost::interprocess::iset_index_aux::less_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/indexes/iset_index.hpp, строка 71 · function

```
bool boost::interprocess::iset_index_aux::less_function::operator ()(const value_type & b,const compare_key_type & i) const
```

AST · строки 71–78

```
73 Объявляет — std::size_t blen = b.name_length();
74 Возвращает (blen < i.m_len) || (blen == i.m_len && std::char_traits<char_type>::compare (b.name(), i.mp_str, i.m_len) < 0)
```

<a id="sym-1670891"></a>

## boost::interprocess::iset_index_aux::less_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/indexes/iset_index.hpp, строка 80 · function

```
bool boost::interprocess::iset_index_aux::less_function::operator ()(const value_type & a,const value_type & b) const
```

AST · строки 80–88

```
82 Объявляет — std::size_t alen = a.name_length();
83 Объявляет — std::size_t blen = b.name_length();
84 Возвращает (alen < blen) || (alen == blen && std::char_traits<char_type>::compare (a.name(), b.name(), alen) < 0)
```

<a id="sym-1670892"></a>

## boost::interprocess::iset_index::iset_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/indexes/iset_index.hpp, строка 132 · function

```
boost::interprocess::iset_index::iset_index(typename MapConfig::segment_manager_base *)
```

AST · строки 132–134

```
133 Инициализирует — : index_type(/*typename index_aux::value_compare()*/)
134 Пустое тело функции.
```

<a id="sym-1670893"></a>

## boost::interprocess::iset_index::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/indexes/iset_index.hpp, строка 138 · function

```
void boost::interprocess::iset_index::reserve(typename MapConfig::segment_manager_base::size_type)
```

AST · строки 138–139

```
139 Пустое тело функции.
```

<a id="sym-1670894"></a>

## boost::interprocess::iset_index::shrink_to_fit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/indexes/iset_index.hpp, строка 142 · function

```
void boost::interprocess::iset_index::shrink_to_fit()
```

AST · строки 142–143

```
143 Пустое тело функции.
```

<a id="sym-1670895"></a>

## boost::interprocess::iset_index::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/indexes/iset_index.hpp, строка 145 · function

```
iterator boost::interprocess::iset_index::find(const compare_key_type & key)
```

AST · строки 145–146

```
146 Возвращает index_type::find(key, less_function())
```

<a id="sym-1670896"></a>

## boost::interprocess::iset_index::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/indexes/iset_index.hpp, строка 148 · function

```
const_iterator boost::interprocess::iset_index::find(const compare_key_type & key) const
```

AST · строки 148–149

```
149 Возвращает index_type::find(key, less_function())
```

<a id="sym-1670897"></a>

## boost::interprocess::iset_index::insert_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/indexes/iset_index.hpp, строка 151 · function

```
std::pair<iterator,bool> boost::interprocess::iset_index::insert_check(const compare_key_type & key,insert_commit_data & commit_data)
```

AST · строки 151–153

```
153 Возвращает index_type::insert_check(key, less_function(), commit_data)
```

<a id="sym-1670898"></a>

## boost::interprocess::iset_index::insert_commit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/indexes/iset_index.hpp, строка 155 · function

```
iterator boost::interprocess::iset_index::insert_commit(const compare_key_type &,void *,index_data_t & v,insert_commit_data & commit_data)
```

Возвращает результат index_type::insert_commit с аргументами v, commit_data. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–157

```
157 Возвращает index_type::insert_commit(v, commit_data)
```

<a id="sym-1670899"></a>

## boost::interprocess::iunordered_set_index_aux::equal_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/indexes/iunordered_set_index.hpp, строка 69 · function

```
bool boost::interprocess::iunordered_set_index_aux::equal_function::operator ()(const compare_key_type & i,const value_type & b) const
```

AST · строки 69–74

```
71 Возвращает (i.m_len == b.name_length()) && (std::char_traits<char_type>::compare (i.mp_str, b.name(), i.m_len) == 0)
```

<a id="sym-1670900"></a>

## boost::interprocess::iunordered_set_index_aux::equal_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/indexes/iunordered_set_index.hpp, строка 76 · function

```
bool boost::interprocess::iunordered_set_index_aux::equal_function::operator ()(const value_type & b,const compare_key_type & i) const
```

AST · строки 76–81

```
78 Возвращает (i.m_len == b.name_length()) && (std::char_traits<char_type>::compare (i.mp_str, b.name(), i.m_len) == 0)
```

<a id="sym-1670901"></a>

## boost::interprocess::iunordered_set_index_aux::equal_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/indexes/iunordered_set_index.hpp, строка 83 · function

```
bool boost::interprocess::iunordered_set_index_aux::equal_function::operator ()(const value_type & b1,const value_type & b2) const
```

AST · строки 83–88

```
85 Возвращает (b1.name_length() == b2.name_length()) && (std::char_traits<char_type>::compare (b1.name(), b2.name(), b1.name_length()) == 0)
```

<a id="sym-1670902"></a>

## boost::interprocess::iunordered_set_index_aux::hash_function::hash_char_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/indexes/iunordered_set_index.hpp, строка 96 · function

```
std::size_t boost::interprocess::iunordered_set_index_aux::hash_function::hash_char_range(const char_type * beg,const char_type * end) const
```

AST · строки 96–104

```
98 Объявляет — std::size_t seed = 0;
99 Цикл с условием — while (beg != end)
100   Вызывает boost::intrusive::detail::hash_combine_size_t(seed, boost::intrusive::detail::internal_hash_functor<char_type>()(*beg))
101   Операция — ++beg
103 Возвращает seed
```

<a id="sym-1670903"></a>

## boost::interprocess::iunordered_set_index_aux::hash_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/indexes/iunordered_set_index.hpp, строка 106 · function

```
std::size_t boost::interprocess::iunordered_set_index_aux::hash_function::operator ()(const value_type & val) const
```

AST · строки 106–111

```
108 Объявляет — const char_type* beg = ipcdetail::to_raw_pointer(val.name()), * end = beg + val.name_length();
110 Возвращает hash_char_range(beg, end)
```

<a id="sym-1670904"></a>

## boost::interprocess::iunordered_set_index_aux::hash_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/indexes/iunordered_set_index.hpp, строка 113 · function

```
std::size_t boost::interprocess::iunordered_set_index_aux::hash_function::operator ()(const compare_key_type & i) const
```

AST · строки 113–118

```
115 Объявляет — const char_type *beg = i.mp_str, *end = beg + i.m_len;
117 Возвращает hash_char_range(beg, end)
```

<a id="sym-1670905"></a>

## boost::interprocess::iunordered_set_index_aux::allocator_holder::allocator_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/indexes/iunordered_set_index.hpp, строка 133 · function

```
boost::interprocess::iunordered_set_index_aux::allocator_holder::allocator_holder(segment_manager_base * mngr)
```

AST · строки 133–135

```
134 Инициализирует — : alloc(mngr)
135 Пустое тело функции.
```

<a id="sym-1670906"></a>

## boost::interprocess::iunordered_set_index::create_buckets

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/indexes/iunordered_set_index.hpp, строка 184 · function

```
bucket_ptr boost::interprocess::iunordered_set_index::create_buckets(allocator_type & alloc,size_type num)
```

AST · строки 184–193

```
186 Записывает в num значение index_type::suggested_upper_bucket_count(num)
187 Объявляет — bucket_ptr buckets = alloc.allocate(num);
188 Объявляет — bucket_ptr buckets_init = buckets;
189 Цикл — for(size_type i = 0; i < num; ++i)
190   Операция — ::new(to_raw_pointer(buckets_init++), boost_container_new_t())bucket_type()
192 Возвращает buckets
```

<a id="sym-1670907"></a>

## boost::interprocess::iunordered_set_index::shrink_buckets

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/indexes/iunordered_set_index.hpp, строка 195 · function

```
size_type boost::interprocess::iunordered_set_index::shrink_buckets(bucket_ptr buckets,size_type old_size,allocator_type & alloc,size_type new_size)
```

AST · строки 195–223

```
199 Если (old_size <= new_size )
200   Возвращает old_size
201 Объявляет — size_type received_size = new_size;
202 Если (!alloc.allocation_command (boost::interprocess::try_shrink_in_place | boost::interprocess::nothrow_allocation, old_size, received_size, buckets))
204   Возвращает old_size
207 Цикл — for( bucket_type *p = ipcdetail::to_raw_pointer(buckets) + received_size , *pend = ipcdetail::to_raw_pointer(buckets) + old_size ; p != pend ; ++p)
211   Вызывает p->~bucket_type()
214 Объявляет — bucket_ptr shunk_p = alloc.allocation_command (boost::interprocess::shrink_in_place | boost::interprocess::nothrow_allocation, received_size, received_size, buckets);
216 Вызывает BOOST_ASSERT(buckets == shunk_p)
216 Операция — (void)shunk_p
218 Объявляет — bucket_ptr buckets_init = buckets + difference_type(received_size);
219 Цикл — for(size_type i = 0; i < (old_size - received_size); ++i)
220   Вызывает to_raw_pointer(buckets_init++)->~bucket_type()
222 Возвращает received_size
```

<a id="sym-1670908"></a>

## boost::interprocess::iunordered_set_index::expand_or_create_buckets

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/indexes/iunordered_set_index.hpp, строка 225 · function

```
bucket_ptr boost::interprocess::iunordered_set_index::expand_or_create_buckets(bucket_ptr old_buckets,const size_type old_num,allocator_type & alloc,const size_type new_num)
```

AST · строки 225–246

```
229 Объявляет — size_type received_size = new_num;
230 Объявляет — bucket_ptr reuse(old_buckets);
231 Объявляет — bucket_ptr ret = alloc.allocation_command (boost::interprocess::expand_fwd | boost::interprocess::allocate_new, new_num, received_size, reuse);
233 Если (ret == old_buckets)
234   Объявляет — bucket_ptr buckets_init = old_buckets + difference_type(old_num);
235   Цикл — for(size_type i = 0; i < (new_num - old_num); ++i)
236     Операция — ::new(to_raw_pointer(buckets_init++), boost_container_new_t())bucket_type()
239 Иначе
240   Объявляет — bucket_ptr buckets_init = ret;
241   Цикл — for(size_type i = 0; i < new_num; ++i)
242     Операция — ::new(to_raw_pointer(buckets_init++), boost_container_new_t())bucket_type()
245 Возвращает ret
```

<a id="sym-1670909"></a>

## boost::interprocess::iunordered_set_index::destroy_buckets

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/indexes/iunordered_set_index.hpp, строка 248 · function

```
void boost::interprocess::iunordered_set_index::destroy_buckets(allocator_type & alloc,bucket_ptr buckets,size_type num)
```

AST · строки 248–256

```
251 Объявляет — bucket_ptr buckets_destroy = buckets;
252 Цикл — for(size_type i = 0; i < num; ++i)
253   Вызывает to_raw_pointer(buckets_destroy++)->~bucket_type()
255 Вызывает alloc.deallocate(buckets, num)
```

<a id="sym-1670910"></a>

## boost::interprocess::iunordered_set_index::get_this_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/indexes/iunordered_set_index.hpp, строка 258 · function

```
iunordered_set_index<MapConfig> * boost::interprocess::iunordered_set_index::get_this_pointer()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 258–259

```
259 Возвращает this
```

<a id="sym-1670911"></a>

## boost::interprocess::iunordered_set_index::iunordered_set_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/indexes/iunordered_set_index.hpp, строка 271 · function

```
boost::interprocess::iunordered_set_index::iunordered_set_index(segment_manager_base * mngr)
```

AST · строки 271–274

```
272 Инициализирует — : allocator_holder(mngr) , index_type(bucket_traits(&get_this_pointer()->init_bucket, 1))
274 Пустое тело функции.
```

<a id="sym-1670912"></a>

## boost::interprocess::iunordered_set_index::~iunordered_set_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/indexes/iunordered_set_index.hpp, строка 276 · function

```
boost::interprocess::iunordered_set_index::~iunordered_set_index()
```

AST · строки 276–282

```
278 Вызывает index_type::clear()
279 Если (index_type::bucket_pointer() != bucket_ptr(&this->init_bucket))
280   Вызывает destroy_buckets(this->alloc, index_type::bucket_pointer(), index_type::bucket_count())
```

<a id="sym-1670913"></a>

## boost::interprocess::iunordered_set_index::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/indexes/iunordered_set_index.hpp, строка 286 · function

```
void boost::interprocess::iunordered_set_index::reserve(size_type new_n)
```

AST с фрагментами · строки 286–311

```
289 Объявляет — size_type old_n = this->bucket_count();
290 Если (new_n <= old_n)
291   Завершает вызов без значения
292 Объявляет — bucket_ptr old_p = this->bucket_pointer();
293 Записывает в new_n значение index_type::suggested_upper_bucket_count(new_n)
294 Объявляет — bucket_ptr new_p;
296 Операция — BOOST_INTERPROCESS_TRY{ if(old_p != bucket_ptr(&this->init_bucket)) new_p = expand_or_create_buckets(old_p, old_n, this->alloc, new_n)
299 Объявляет — else new_p = create_buckets(this->alloc, new_n);
```

<a id="sym-1670914"></a>

## boost::interprocess::iunordered_set_index::shrink_to_fit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/indexes/iunordered_set_index.hpp, строка 315 · function

```
void boost::interprocess::iunordered_set_index::shrink_to_fit()
```

AST с фрагментами · строки 315–343

```
317 Объявляет — size_type cur_size = this->size();
318 Объявляет — size_type cur_count = this->bucket_count();
319 Объявляет — bucket_ptr old_p = this->bucket_pointer();
321 Если (!this->size() && old_p != bucket_ptr(&this->init_bucket))
322   Вызывает this->rehash(bucket_traits(bucket_ptr(&this->init_bucket), 1))
323   Вызывает destroy_buckets(this->alloc, old_p, cur_count)
325 Иначе
326   Объявляет — size_type sug_count = 0;
327   Записывает в sug_count значение index_type::suggested_upper_bucket_count(cur_size)
329   Если (sug_count >= cur_count)
330     Завершает вызов без значения
332   Операция — BOOST_INTERPROCESS_TRY{ shrink_buckets(old_p, cur_count, this->alloc, sug_count)
335 Вложенное определение — BOOST_INTERPROCESS_CATCH(...){
337 Объявляет — BOOST_INTERPROCESS_CATCH_END //Rehashing does not throw, since neither the hash nor the //comparison function can throw this->rehash(bucket_traits(old_p, sug_count));
```

<a id="sym-1670915"></a>

## boost::interprocess::iunordered_set_index::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/indexes/iunordered_set_index.hpp, строка 345 · function

```
iterator boost::interprocess::iunordered_set_index::find(const compare_key_type & key)
```

AST · строки 345–346

```
346 Возвращает index_type::find(key, hash_function(), equal_function())
```

<a id="sym-1670916"></a>

## boost::interprocess::iunordered_set_index::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/indexes/iunordered_set_index.hpp, строка 348 · function

```
const_iterator boost::interprocess::iunordered_set_index::find(const compare_key_type & key) const
```

AST · строки 348–349

```
349 Возвращает index_type::find(key, hash_function(), equal_function())
```

<a id="sym-1670917"></a>

## boost::interprocess::iunordered_set_index::insert_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/indexes/iunordered_set_index.hpp, строка 351 · function

```
std::pair<iterator,bool> boost::interprocess::iunordered_set_index::insert_check(const compare_key_type & key,insert_commit_data & commit_data)
```

AST · строки 351–353

```
353 Возвращает index_type::insert_check(key, hash_function(), equal_function(), commit_data)
```

<a id="sym-1670918"></a>

## boost::interprocess::iunordered_set_index::insert_commit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/indexes/iunordered_set_index.hpp, строка 355 · function

```
iterator boost::interprocess::iunordered_set_index::insert_commit(const compare_key_type &,void *,index_data_t & val,insert_commit_data & commit_data)
```

AST с фрагментами · строки 355–377

```
358 Объявляет — iterator it = index_type::insert_commit(val, commit_data);
359 Объявляет — size_type cur_size = this->size();
360 Если (cur_size > this->bucket_count())
361   Операция — BOOST_INTERPROCESS_TRY{ this->reserve(cur_size)
364 Вложенное определение — BOOST_INTERPROCESS_CATCH(...){
376 Возвращает it
```

<a id="sym-1670919"></a>

## boost::interprocess::map_index::map_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/indexes/map_index.hpp, строка 91 · function

```
boost::interprocess::map_index::map_index(segment_manager_base * segment_mngr)
```

AST · строки 91–93

```
92 Инициализирует — : base_type(typename index_aux::key_less(), segment_mngr)
93 Пустое тело функции.
```

<a id="sym-1670920"></a>

## boost::interprocess::map_index::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/indexes/map_index.hpp, строка 97 · function

```
void boost::interprocess::map_index::reserve(typename segment_manager_base::size_type)
```

AST · строки 97–98

```
98 Пустое тело функции.
```

<a id="sym-1670921"></a>

## boost::interprocess::map_index::shrink_to_fit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/indexes/map_index.hpp, строка 102 · function

```
void boost::interprocess::map_index::shrink_to_fit()
```

AST · строки 102–103

```
103 Вызывает base_type::get_stored_allocator().deallocate_free_blocks()
```

<a id="sym-1670922"></a>

## boost::interprocess::map_index::insert_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/indexes/map_index.hpp, строка 105 · function

```
std::pair<iterator,bool> boost::interprocess::map_index::insert_check(const compare_key_type & key,insert_commit_data &)
```

AST · строки 105–112

```
108 Объявляет — std::pair<iterator, bool> r;
109 Записывает в r.first значение this->base_type::find(key_type(key.str(), key.len()))
110 Записывает в r.second значение r.first == this->base_type::end()
111 Возвращает r
```

<a id="sym-1670923"></a>

## boost::interprocess::map_index::insert_commit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/indexes/map_index.hpp, строка 114 · function

```
iterator boost::interprocess::map_index::insert_commit(const compare_key_type & k,void * context,index_data_t & index_data,insert_commit_data &)
```

AST · строки 114–120

```
118 Объявляет — iterator it = this->base_type::insert(value_type(key_type(k.str(), k.len()), mapped_type(context))).first;
119 Возвращает (index_data = it)
```

<a id="sym-1670924"></a>

## boost::interprocess::map_index::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/indexes/map_index.hpp, строка 122 · function

```
iterator boost::interprocess::map_index::find(const compare_key_type & k)
```

AST · строки 122–123

```
123 Возвращает this->base_type::find(key_type(k.str(), k.len()))
```

<a id="sym-1670925"></a>

## boost::interprocess::null_index::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/indexes/null_index.hpp, строка 50 · function

```
const_iterator boost::interprocess::null_index::begin() const
```

Возвращает результат const_iterator с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–51

```
51 Возвращает const_iterator(0)
```

<a id="sym-1670926"></a>

## boost::interprocess::null_index::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/indexes/null_index.hpp, строка 55 · function

```
iterator boost::interprocess::null_index::begin()
```

Возвращает результат iterator с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–56

```
56 Возвращает iterator(0)
```

<a id="sym-1670927"></a>

## boost::interprocess::null_index::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/indexes/null_index.hpp, строка 60 · function

```
const_iterator boost::interprocess::null_index::end() const
```

Возвращает результат const_iterator с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–61

```
61 Возвращает const_iterator(0)
```

<a id="sym-1670928"></a>

## boost::interprocess::null_index::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/indexes/null_index.hpp, строка 65 · function

```
iterator boost::interprocess::null_index::end()
```

Возвращает результат iterator с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–66

```
66 Возвращает iterator(0)
```

<a id="sym-1670929"></a>

## boost::interprocess::null_index::null_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/indexes/null_index.hpp, строка 69 · function

```
boost::interprocess::null_index::null_index(segment_manager_base *)
```

AST · строки 69–69

```
69 Пустое тело функции.
```

<a id="sym-1670930"></a>

## boost::interprocess::message_queue_t::message_queue_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 71 · prototype

```
boost::interprocess::message_queue_t::message_queue_t()
```

Реализация для этой записи пока не установлена.

<a id="sym-1670931"></a>

## boost::interprocess::message_queue_t::message_queue_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 85 · prototype

```
boost::interprocess::message_queue_t::message_queue_t(create_only_t,const char * name,size_type max_num_msg,size_type max_msg_size,const permissions & perm=permissions ())
```

[Разбор связанной реализации](symbols-1671.md#sym-1670982)

Комментарий исходника

```
!Creates a process shared message queue with name "name". For this message queue,
!the maximum number of messages will be "max_num_msg" and the maximum message size
!will be "max_msg_size". Throws on error and if the queue was previously created.
```

<a id="sym-1670932"></a>

## boost::interprocess::message_queue_t::message_queue_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 96 · prototype

```
boost::interprocess::message_queue_t::message_queue_t(open_or_create_t,const char * name,size_type max_num_msg,size_type max_msg_size,const permissions & perm=permissions ())
```

[Разбор связанной реализации](symbols-1671.md#sym-1670983)

Комментарий исходника

```
!Opens or creates a process shared message queue with name "name".
!If the queue is created, the maximum number of messages will be "max_num_msg"
!and the maximum message size will be "max_msg_size". If queue was previously
!created the queue will be opened and "max_num_msg" and "max_msg_size" parameters
!are ignored. Throws on error.
```

<a id="sym-1670933"></a>

## boost::interprocess::message_queue_t::message_queue_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 105 · prototype

```
boost::interprocess::message_queue_t::message_queue_t(open_only_t,const char * name)
```

[Разбор связанной реализации](symbols-1671.md#sym-1670984)

Комментарий исходника

```
!Opens a previously created process shared message queue with name "name".
!If the queue was not previously created or there are no free resources,
!throws an error.
```

<a id="sym-1670934"></a>

## boost::interprocess::message_queue_t::message_queue_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 115 · prototype

```
boost::interprocess::message_queue_t::message_queue_t(create_only_t,const wchar_t * name,size_type max_num_msg,size_type max_msg_size,const permissions & perm=permissions ())
```

[Разбор связанной реализации](symbols-1671.md#sym-1670985)

Комментарий исходника

```
!Creates a process shared message queue with name "name". For this message queue,
!the maximum number of messages will be "max_num_msg" and the maximum message size
!will be "max_msg_size". Throws on error and if the queue was previously created.
!
!Note: This function is only available on operating systems with
!      native wchar_t APIs (e.g. Windows).
```

<a id="sym-1670935"></a>

## boost::interprocess::message_queue_t::message_queue_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 129 · prototype

```
boost::interprocess::message_queue_t::message_queue_t(open_or_create_t,const wchar_t * name,size_type max_num_msg,size_type max_msg_size,const permissions & perm=permissions ())
```

[Разбор связанной реализации](symbols-1671.md#sym-1670986)

Комментарий исходника

```
!Opens or creates a process shared message queue with name "name".
!If the queue is created, the maximum number of messages will be "max_num_msg"
!and the maximum message size will be "max_msg_size". If queue was previously
!created the queue will be opened and "max_num_msg" and "max_msg_size" parameters
!are ignored. Throws on error.
!
!Note: This function is only available on operating systems with
!      native wchar_t APIs (e.g. Windows).
```

<a id="sym-1670936"></a>

## boost::interprocess::message_queue_t::message_queue_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 141 · prototype

```
boost::interprocess::message_queue_t::message_queue_t(open_only_t,const wchar_t * name)
```

[Разбор связанной реализации](symbols-1671.md#sym-1670987)

Комментарий исходника

```
!Opens a previously created process shared message queue with name "name".
!If the queue was not previously created or there are no free resources,
!throws an error.
!
!Note: This function is only available on operating systems with
!      native wchar_t APIs (e.g. Windows).
```

<a id="sym-1670937"></a>

## boost::interprocess::message_queue_t::message_queue_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 148 · prototype

```
boost::interprocess::message_queue_t::message_queue_t(size_type max_num_msg,size_type max_msg_size)
```

[Разбор связанной реализации](symbols-1671.md#sym-1670988)

Комментарий исходника

```
!Creates a process shared message queue in anonymous memory. For this message queue,
!the maximum number of messages will be "max_num_msg" and the maximum message size
!will be "max_msg_size". Throws on error.
```

<a id="sym-1670938"></a>

## boost::interprocess::message_queue_t::~message_queue_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 158 · prototype

```
boost::interprocess::message_queue_t::~message_queue_t()
```

[Разбор связанной реализации](symbols-1671.md#sym-1670980)

Комментарий исходника

```
!Destroys *this and indicates that the calling process is finished using
!the resource. All opened message queues are still
!valid after destruction. The destructor function will deallocate
!any system resources allocated by the system for use by this process for
!this resource. The resource can still be opened again calling
!the open constructor overload. To erase the message queue from the system
!use remove().
```

<a id="sym-1670939"></a>

## boost::interprocess::message_queue_t::send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 163 · prototype

```
void boost::interprocess::message_queue_t::send(const void * buffer,size_type buffer_size,unsigned int priority)
```

[Разбор связанной реализации](symbols-1671.md#sym-1670989)

Комментарий исходника

```
!Sends a message stored in buffer "buffer" with size "buffer_size" in the
!message queue with priority "priority". If the message queue is full
!the sender is blocked. Throws interprocess_error on error.
```

<a id="sym-1670940"></a>

## boost::interprocess::message_queue_t::try_send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 170 · prototype

```
bool boost::interprocess::message_queue_t::try_send(const void * buffer,size_type buffer_size,unsigned int priority)
```

[Разбор связанной реализации](symbols-1671.md#sym-1670990)

Комментарий исходника

```
!Sends a message stored in buffer "buffer" with size "buffer_size" through the
!message queue with priority "priority". If the message queue is full
!the sender is not blocked and returns false, otherwise returns true.
!Throws interprocess_error on error.
```

<a id="sym-1670941"></a>

## boost::interprocess::message_queue_t::timed_send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 179 · prototype

```
bool boost::interprocess::message_queue_t::timed_send(const void * buffer,size_type buffer_size,unsigned int priority,const TimePoint & abs_time)
```

[Разбор связанной реализации](symbols-1671.md#sym-1670991)

Комментарий исходника

```
!Sends a message stored in buffer "buffer" with size "buffer_size" in the
!message queue with priority "priority". If the message queue is full
!the sender retries until time "abs_time" is reached. Returns true if
!the message has been successfully sent. Returns false if timeout is reached.
!Throws interprocess_error on error.
```

<a id="sym-1670942"></a>

## boost::interprocess::message_queue_t::receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 186 · prototype

```
void boost::interprocess::message_queue_t::receive(void * buffer,size_type buffer_size,size_type & recvd_size,unsigned int & priority)
```

[Разбор связанной реализации](symbols-1671.md#sym-1670993)

Комментарий исходника

```
!Receives a message from the message queue. The message is stored in buffer
!"buffer", which has size "buffer_size". The received message has size
!"recvd_size" and priority "priority". If the message queue is empty
!the receiver is blocked. Throws interprocess_error on error.
```

<a id="sym-1670943"></a>

## boost::interprocess::message_queue_t::try_receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 194 · prototype

```
bool boost::interprocess::message_queue_t::try_receive(void * buffer,size_type buffer_size,size_type & recvd_size,unsigned int & priority)
```

[Разбор связанной реализации](symbols-1671.md#sym-1670994)

Комментарий исходника

```
!Receives a message from the message queue. The message is stored in buffer
!"buffer", which has size "buffer_size". The received message has size
!"recvd_size" and priority "priority". If the message queue is empty
!the receiver is not blocked and returns false, otherwise returns true.
!Throws interprocess_error on error.
```

<a id="sym-1670944"></a>

## boost::interprocess::message_queue_t::timed_receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 204 · prototype

```
bool boost::interprocess::message_queue_t::timed_receive(void * buffer,size_type buffer_size,size_type & recvd_size,unsigned int & priority,const TimePoint & abs_time)
```

[Разбор связанной реализации](symbols-1671.md#sym-1670995)

Комментарий исходника

```
!Receives a message from the message queue. The message is stored in buffer
!"buffer", which has size "buffer_size". The received message has size
!"recvd_size" and priority "priority". If the message queue is empty
!the receiver retries until time "abs_time" is reached. Returns true if
!the message has been successfully sent. Returns false if timeout is reached.
!Throws interprocess_error on error.
```

<a id="sym-1670945"></a>

## boost::interprocess::message_queue_t::get_max_msg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 211 · prototype

```
size_type boost::interprocess::message_queue_t::get_max_msg() const
```

[Разбор связанной реализации](symbols-1671.md#sym-1670997)

Комментарий исходника

```
!Returns the maximum number of messages allowed by the queue. The message
!queue must be opened or created previously. Otherwise, returns 0.
!Never throws
```

<a id="sym-1670946"></a>

## boost::interprocess::message_queue_t::get_max_msg_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 216 · prototype

```
size_type boost::interprocess::message_queue_t::get_max_msg_size() const
```

[Разбор связанной реализации](symbols-1671.md#sym-1670998)

Комментарий исходника

```
!Returns the maximum size of message allowed by the queue. The message
!queue must be opened or created previously. Otherwise, returns 0.
!Never throws
```

<a id="sym-1670947"></a>

## boost::interprocess::message_queue_t::get_num_msg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 220 · prototype

```
size_type boost::interprocess::message_queue_t::get_num_msg() const
```

[Разбор связанной реализации](symbols-1671.md#sym-1670999)

Комментарий исходника

```
!Returns the number of messages currently stored.
!Never throws
```

<a id="sym-1670948"></a>

## boost::interprocess::message_queue_t::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 224 · prototype

```
bool boost::interprocess::message_queue_t::remove(const char * name)
```

[Разбор связанной реализации](symbols-1671.md#sym-1671000)

Комментарий исходника

```
!Removes the message queue from the system.
!Returns false on error. Never throws
```

<a id="sym-1670949"></a>

## boost::interprocess::message_queue_t::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 233 · prototype

```
bool boost::interprocess::message_queue_t::remove(const wchar_t * name)
```

[Разбор связанной реализации](symbols-1672.md#sym-1671001)

Комментарий исходника

```
!Removes the message queue from the system.
!Returns false on error. Never throws
!
!Note: This function is only available on operating systems with
!      native wchar_t APIs (e.g. Windows).
```

<a id="sym-1670950"></a>

## boost::interprocess::message_queue_t::do_receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 243 · prototype

```
bool boost::interprocess::message_queue_t::do_receive(void * buffer,size_type buffer_size,size_type & recvd_size,unsigned int & priority,const TimePoint & abs_time)
```

[Разбор связанной реализации](symbols-1671.md#sym-1670996)

<a id="sym-1670951"></a>

## boost::interprocess::message_queue_t::do_send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 248 · prototype

```
bool boost::interprocess::message_queue_t::do_send(const void * buffer,size_type buffer_size,unsigned int priority,const TimePoint & abs_time)
```

[Разбор связанной реализации](symbols-1671.md#sym-1670992)

<a id="sym-1670952"></a>

## boost::interprocess::message_queue_t::get_mem_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 253 · prototype

```
size_type boost::interprocess::message_queue_t::get_mem_size(size_type max_msg_size,size_type max_num_msg)
```

[Разбор связанной реализации](symbols-1671.md#sym-1670981)

Комментарий исходника

```
!Returns the needed memory size for the shared message queue.
!Never throws
```

<a id="sym-1670953"></a>

## boost::interprocess::message_queue_t::do_cond_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 258 · function

```
bool boost::interprocess::message_queue_t::do_cond_wait(ipcdetail::bool_<true>,interprocess_condition & cond,Lock & lock,const TimePoint & abs_time)
```

Возвращает результат cond.timed_wait с аргументами lock, abs_time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–259

```
259 Возвращает cond.timed_wait(lock, abs_time)
```

<a id="sym-1670954"></a>

## boost::interprocess::message_queue_t::do_cond_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 262 · function

```
bool boost::interprocess::message_queue_t::do_cond_wait(ipcdetail::bool_<false>,interprocess_condition & cond,Lock & lock,const TimePoint &)
```

AST · строки 262–263

```
263 Вызывает cond.wait(lock)
263 Возвращает true
```

<a id="sym-1670955"></a>

## boost::interprocess::ipcdetail::msg_hdr_t::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 287 · function

```
void * boost::interprocess::ipcdetail::msg_hdr_t::data()
```

AST · строки 287–287

```
287 Возвращает this+1
```

<a id="sym-1670956"></a>

## boost::interprocess::ipcdetail::priority_functor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 299 · function

```
bool boost::interprocess::ipcdetail::priority_functor::operator ()(const msg_hdr_ptr_t & msg1,const msg_hdr_ptr_t & msg2) const
```

Результат определяет оператор < для левого операнда msg1->priority и правого операнда msg2->priority.

AST · строки 299–301

```
301 Возвращает msg1->priority < msg2->priority
```

<a id="sym-1670957"></a>

## boost::interprocess::ipcdetail::mq_hdr_t::mq_hdr_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 378 · function

```
boost::interprocess::ipcdetail::mq_hdr_t::mq_hdr_t(size_type max_num_msg,size_type max_msg_size)
```

Передаёт управление this->initialize_memory без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 378–387

```
387 Вызывает this->initialize_memory()
```

<a id="sym-1670958"></a>

## boost::interprocess::ipcdetail::mq_hdr_t::is_full

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 390 · function

```
bool boost::interprocess::ipcdetail::mq_hdr_t::is_full() const
```

Результат определяет оператор == для левого операнда m_cur_num_msg и правого операнда m_max_num_msg.

AST · строки 390–391

```
391 Возвращает m_cur_num_msg == m_max_num_msg
```

<a id="sym-1670959"></a>

## boost::interprocess::ipcdetail::mq_hdr_t::is_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 394 · function

```
bool boost::interprocess::ipcdetail::mq_hdr_t::is_empty() const
```

Возвращает результат применения оператора ! к m_cur_num_msg.

AST · строки 394–395

```
395 Возвращает !m_cur_num_msg
```

<a id="sym-1670960"></a>

## boost::interprocess::ipcdetail::mq_hdr_t::free_top_msg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 398 · function

```
void boost::interprocess::ipcdetail::mq_hdr_t::free_top_msg()
```

AST · строки 398–399

```
399 Операция — --m_cur_num_msg
```

<a id="sym-1670961"></a>

## boost::interprocess::ipcdetail::mq_hdr_t::end_pos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 405 · function

```
size_type boost::interprocess::ipcdetail::mq_hdr_t::end_pos() const
```

AST · строки 405–410

```
407 Объявляет — const size_type space_until_bufend = m_max_num_msg - m_cur_first_msg;
408 Возвращает space_until_bufend > m_cur_num_msg ? m_cur_first_msg + m_cur_num_msg : m_cur_num_msg - space_until_bufend
```

<a id="sym-1670962"></a>

## boost::interprocess::ipcdetail::mq_hdr_t::top_msg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 413 · function

```
msg_header & boost::interprocess::ipcdetail::mq_hdr_t::top_msg()
```

Границы Ctags · строки 413–417

```
415 Объявляет — size_type pos = this->end_pos();
416 Возвращает *mp_index[difference_type(pos ? --pos : m_max_num_msg - 1)]
```

<a id="sym-1670963"></a>

## boost::interprocess::ipcdetail::mq_hdr_t::bottom_msg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 420 · function

```
msg_header & boost::interprocess::ipcdetail::mq_hdr_t::bottom_msg()
```

Границы Ctags · строки 420–421

```
421 Возвращает *mp_index[difference_type(m_cur_first_msg)]
```

<a id="sym-1670964"></a>

## boost::interprocess::ipcdetail::mq_hdr_t::inserted_ptr_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 423 · function

```
iterator boost::interprocess::ipcdetail::mq_hdr_t::inserted_ptr_begin() const
```

AST · строки 423–424

```
424 Возвращает &mp_index[difference_type(m_cur_first_msg)]
```

<a id="sym-1670965"></a>

## boost::interprocess::ipcdetail::mq_hdr_t::inserted_ptr_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 426 · function

```
iterator boost::interprocess::ipcdetail::mq_hdr_t::inserted_ptr_end() const
```

AST · строки 426–427

```
427 Возвращает &mp_index[difference_type(this->end_pos())]
```

<a id="sym-1670966"></a>

## boost::interprocess::ipcdetail::mq_hdr_t::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 429 · function

```
iterator boost::interprocess::ipcdetail::mq_hdr_t::lower_bound(const msg_hdr_ptr_t & value,priority_functor<VoidPointer> func)
```

AST · строки 429–450

```
431 Объявляет — iterator begin(this->inserted_ptr_begin()), end(this->inserted_ptr_end());
432 Если (end < begin)
433   Объявляет — iterator idx_end = &mp_index[difference_type(m_max_num_msg)];
434   Объявляет — iterator ret = std::lower_bound(begin, idx_end, value, func);
435   Если (idx_end == ret)
436     Объявляет — iterator idx_beg = &mp_index[0];
437     Записывает в ret значение std::lower_bound(idx_beg, end, value, func)
439     Вызывает BOOST_ASSERT(ret != end)
440     Вызывает BOOST_ASSERT(ret != begin)
441     Возвращает ret
443   Иначе
444     Возвращает ret
447 Иначе
448   Возвращает std::lower_bound(begin, end, value, func)
```

<a id="sym-1670967"></a>

## boost::interprocess::ipcdetail::mq_hdr_t::insert_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 452 · function

```
msg_header & boost::interprocess::ipcdetail::mq_hdr_t::insert_at(iterator where)
```

Границы Ctags · строки 452–530

```
454 Объявляет — iterator it_inserted_ptr_end = this->inserted_ptr_end();
455 Объявляет — iterator it_inserted_ptr_beg = this->inserted_ptr_begin();
456 Если (where == it_inserted_ptr_beg)
458   Записывает в m_cur_first_msg значение m_cur_first_msg ? m_cur_first_msg : m_max_num_msg
459   Операция — --m_cur_first_msg
460   Операция — ++m_cur_num_msg
461   Возвращает *mp_index[difference_type(m_cur_first_msg)]
463 Иначе
463   Если (where == it_inserted_ptr_end)
464     Операция — ++m_cur_num_msg
465     Возвращает **it_inserted_ptr_end
467   Иначе
468     Объявляет — size_type pos = size_type(where - &mp_index[0]);
469     Объявляет — size_type circ_pos = pos >= m_cur_first_msg ? pos - m_cur_first_msg : pos + (m_max_num_msg - m_cur_first_msg);
471     Если (circ_pos < m_cur_num_msg/2)
474       Если (!pos)
475         Записывает в pos значение m_max_num_msg
476         Записывает в where значение &mp_index[difference_type(m_max_num_msg-1u)]
478       Иначе
479         Операция — --where
481       Объявляет — const bool unique_segment = m_cur_first_msg && m_cur_first_msg <= pos;
482       Объявляет — const size_type first_segment_beg = unique_segment ? m_cur_first_msg : 1u;
483       Объявляет — const size_type first_segment_end = pos;
484       Объявляет — const size_type second_segment_beg = unique_segment || !m_cur_first_msg ? m_max_num_msg : m_cur_first_msg;
485       Объявляет — const size_type second_segment_end = m_max_num_msg;
486       Объявляет — const msg_hdr_ptr_t backup = *(&mp_index[0] + (unique_segment ? first_segment_beg : second_segment_beg) - 1);
489       Если (!unique_segment)
490         Вызывает std::copy( &mp_index[0] + second_segment_beg , &mp_index[0] + second_segment_end , &mp_index[0] + second_segment_beg - 1)
493         Записывает в mp_index[difference_type(m_max_num_msg-1u)] значение mp_index[0]
495       Вызывает std::copy( &mp_index[0] + first_segment_beg , &mp_index[0] + first_segment_end , &mp_index[0] + first_segment_beg - 1)
498       Записывает в *where значение backup
499       Записывает в m_cur_first_msg значение m_cur_first_msg ? m_cur_first_msg : m_max_num_msg
500       Операция — --m_cur_first_msg
501       Операция — ++m_cur_num_msg
502       Возвращает **where
504     Иначе
507       Объявляет — const size_type pos_end = this->end_pos();
508       Объявляет — const bool unique_segment = pos < pos_end;
509       Объявляет — const size_type first_segment_beg = pos;
510       Объявляет — const size_type first_segment_end = unique_segment ? pos_end : m_max_num_msg-1;
511       Объявляет — const size_type second_segment_beg = 0u;
512       Объявляет — const size_type second_segment_end = unique_segment ? 0u : pos_end;
513       Объявляет — const msg_hdr_ptr_t backup = *it_inserted_ptr_end;
516       Если (!unique_segment)
517         Вызывает std::copy_backward( &mp_index[0] + second_segment_beg , &mp_index[0] + second_segment_end , &mp_index[0] + second_segment_end + 1u)
520         Записывает в mp_index[0] значение mp_index[difference_type(m_max_num_msg-1u)]
522       Вызывает std::copy_backward( &mp_index[0] + first_segment_beg , &mp_index[0] + first_segment_end , &mp_index[0] + first_segment_end + 1u)
525       Записывает в *where значение backup
526       Операция — ++m_cur_num_msg
527       Возвращает **where
```

<a id="sym-1670968"></a>

## boost::interprocess::ipcdetail::mq_hdr_t::top_msg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 537 · function

```
msg_header & boost::interprocess::ipcdetail::mq_hdr_t::top_msg()
```

Границы Ctags · строки 537–538

```
538 Возвращает *mp_index[difference_type(m_cur_num_msg-1u)]
```

<a id="sym-1670969"></a>

## boost::interprocess::ipcdetail::mq_hdr_t::bottom_msg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 541 · function

```
msg_header & boost::interprocess::ipcdetail::mq_hdr_t::bottom_msg()
```

Границы Ctags · строки 541–542

```
542 Возвращает *mp_index[0]
```

<a id="sym-1670970"></a>

## boost::interprocess::ipcdetail::mq_hdr_t::inserted_ptr_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 544 · function

```
iterator boost::interprocess::ipcdetail::mq_hdr_t::inserted_ptr_begin() const
```

AST · строки 544–545

```
545 Возвращает &mp_index[0]
```

<a id="sym-1670971"></a>

## boost::interprocess::ipcdetail::mq_hdr_t::inserted_ptr_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 547 · function

```
iterator boost::interprocess::ipcdetail::mq_hdr_t::inserted_ptr_end() const
```

AST · строки 547–548

```
548 Возвращает &mp_index[difference_type(m_cur_num_msg)]
```

<a id="sym-1670972"></a>

## boost::interprocess::ipcdetail::mq_hdr_t::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 550 · function

```
iterator boost::interprocess::ipcdetail::mq_hdr_t::lower_bound(const msg_hdr_ptr_t & value,priority_functor<VoidPointer> func)
```

AST · строки 550–551

```
551 Возвращает std::lower_bound(this->inserted_ptr_begin(), this->inserted_ptr_end(), value, func)
```

<a id="sym-1670973"></a>

## boost::interprocess::ipcdetail::mq_hdr_t::insert_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 553 · function

```
msg_header & boost::interprocess::ipcdetail::mq_hdr_t::insert_at(iterator pos)
```

Границы Ctags · строки 553–560

```
555 Объявляет — const msg_hdr_ptr_t backup = *inserted_ptr_end();
556 Вызывает std::copy_backward(pos, inserted_ptr_end(), inserted_ptr_end()+1)
557 Записывает в *pos значение backup
558 Операция — ++m_cur_num_msg
559 Возвращает **pos
```

<a id="sym-1670974"></a>

## boost::interprocess::ipcdetail::mq_hdr_t::queue_free_msg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 565 · function

```
msg_header & boost::interprocess::ipcdetail::mq_hdr_t::queue_free_msg(unsigned int priority)
```

Границы Ctags · строки 565–590

```
568 Объявляет — iterator it (inserted_ptr_begin()), it_end(inserted_ptr_end());
570 Если (m_cur_num_msg && priority > this->bottom_msg().priority)
572   Если (priority > this->top_msg().priority)
573     Записывает в it значение it_end
575   Иначе
578     Объявляет — msg_header dummy_hdr;
579     Записывает в dummy_hdr.priority значение priority
582     Объявляет — msg_hdr_ptr_t dummy_ptr(&dummy_hdr);
585     Записывает в it значение this->lower_bound(dummy_ptr, static_cast<priority_functor<VoidPointer>&>(*this))
589 Возвращает this->insert_at(it)
```

<a id="sym-1670975"></a>

## boost::interprocess::ipcdetail::mq_hdr_t::get_mem_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 595 · function

```
size_type boost::interprocess::ipcdetail::mq_hdr_t::get_mem_size(size_type max_msg_size,size_type max_num_msg)
```

AST · строки 595–606

```
598 Объявляет — const size_type msg_hdr_align = ::boost::container::dtl::alignment_of<msg_header>::value, index_align = ::boost::container::dtl::alignment_of<msg_hdr_ptr_t>::value, r_hdr_size = ipcdetail::ct_rounded_size<sizeof(mq_hdr_t), index_align>::value, r_index_size = ipcdetail::get_rounded_size<size_type>(max_num_msg*sizeof(msg_hdr_ptr_t), msg_hdr_align), r_max_msg_size = ipcdetail::get_rounded_size<size_type>(max_msg_size, msg_hdr_align) + sizeof(msg_header);
604 Возвращает r_hdr_size + r_index_size + (max_num_msg*r_max_msg_size) + open_create_impl_t::ManagedOpenOrCreateUserOffset
```

<a id="sym-1670976"></a>

## boost::interprocess::ipcdetail::mq_hdr_t::initialize_memory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 610 · function

```
void boost::interprocess::ipcdetail::mq_hdr_t::initialize_memory()
```

AST · строки 610–636

```
612 Объявляет — const size_type msg_hdr_align = ::boost::container::dtl::alignment_of<msg_header>::value, index_align = ::boost::container::dtl::alignment_of<msg_hdr_ptr_t>::value, r_hdr_size = ipcdetail::ct_rounded_size<sizeof(mq_hdr_t), index_align>::value, r_index_size = ipcdetail::get_rounded_size<size_type>(m_max_num_msg*sizeof(msg_hdr_ptr_t), msg_hdr_align), r_max_msg_size = ipcdetail::get_rounded_size<size_type>(m_max_msg_size, msg_hdr_align) + sizeof(msg_header);
620 Объявляет — msg_hdr_ptr_t *index = move_detail::force_ptr<msg_hdr_ptr_t*> (reinterpret_cast<char*>(this)+r_hdr_size);
624 Объявляет — msg_header *msg_hdr = move_detail::force_ptr<msg_header*> (reinterpret_cast<char*>(this)+r_hdr_size+r_index_size);
628 Записывает в mp_index значение index
631 Цикл — for(size_type i = 0; i < m_max_num_msg; ++i)
632   Записывает в index[i] значение msg_hdr
633   Записывает в msg_hdr значение move_detail::force_ptr<msg_header*> (reinterpret_cast<char*>(msg_hdr)+r_max_msg_size)
```

<a id="sym-1670977"></a>

## boost::interprocess::ipcdetail::msg_queue_initialization_func_t::msg_queue_initialization_func_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 676 · function

```
boost::interprocess::ipcdetail::msg_queue_initialization_func_t::msg_queue_initialization_func_t(size_type maxmsg=0,size_type maxmsgsize=0)
```

AST · строки 676–678

```
678 Инициализирует — : m_maxmsg (maxmsg), m_maxmsgsize(maxmsgsize)
678 Пустое тело функции.
```

<a id="sym-1670978"></a>

## boost::interprocess::ipcdetail::msg_queue_initialization_func_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 680 · function

```
bool boost::interprocess::ipcdetail::msg_queue_initialization_func_t::operator ()(void * address,size_type,bool created)
```

AST с фрагментами · строки 680–695

```
682 Объявляет — char *mptr;
684 Если (created)
685   Записывает в mptr значение reinterpret_cast<char*>(address)
687   Операция — BOOST_INTERPROCESS_TRY{ new (mptr) mq_hdr_t<VoidPointer>(m_maxmsg, m_maxmsgsize)
690 Вложенное определение — BOOST_INTERPROCESS_CATCH(...){
692 Фрагмент с неоднозначным синтаксисом — BOOST_INTERPROCESS_CATCH_END }
694 Возвращает true
```

<a id="sym-1670979"></a>

## boost::interprocess::ipcdetail::msg_queue_initialization_func_t::get_min_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 697 · function

```
std::size_t boost::interprocess::ipcdetail::msg_queue_initialization_func_t::get_min_size() const
```

AST · строки 697–701

```
699 Возвращает mq_hdr_t<VoidPointer>::get_mem_size(m_maxmsgsize, m_maxmsg) - message_queue_t<VoidPointer>::open_create_impl_t::ManagedOpenOrCreateUserOffset
```

<a id="sym-1670980"></a>

## boost::interprocess::message_queue_t::~message_queue_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 710 · function

```
boost::interprocess::message_queue_t::~message_queue_t()
```

AST · строки 710–711

```
711 Пустое тело функции.
```

<a id="sym-1670981"></a>

## boost::interprocess::message_queue_t::get_mem_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 714 · function

```
message_queue_t<VoidPointer>::size_type boost::interprocess::message_queue_t::get_mem_size(size_type max_msg_size,size_type max_num_msg)
```

AST · строки 714–716

```
716 Возвращает ipcdetail::mq_hdr_t<VoidPointer>::get_mem_size(max_msg_size, max_num_msg)
```

<a id="sym-1670982"></a>

## boost::interprocess::message_queue_t::message_queue_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 719 · function

```
boost::interprocess::message_queue_t::message_queue_t(create_only_t,const char * name,size_type max_num_msg,size_type max_msg_size,const permissions & perm)
```

AST · строки 719–733

```
725 Инициализирует — : m_shmem(create_only, name, get_mem_size(max_msg_size, max_num_msg), read_write, static_cast<void*>(0), //Prepare initialization functor ipcdetail::msg_queue_initialization_func_t<VoidPointer> (max_num_msg, max_msg_size), perm)
733 Пустое тело функции.
```

<a id="sym-1670983"></a>

## boost::interprocess::message_queue_t::message_queue_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 736 · function

```
boost::interprocess::message_queue_t::message_queue_t(open_or_create_t,const char * name,size_type max_num_msg,size_type max_msg_size,const permissions & perm)
```

AST · строки 736–750

```
742 Инициализирует — : m_shmem(open_or_create, name, get_mem_size(max_msg_size, max_num_msg), read_write, static_cast<void*>(0), //Prepare initialization functor ipcdetail::msg_queue_initialization_func_t<VoidPointer> (max_num_msg, max_msg_size), perm)
750 Пустое тело функции.
```

<a id="sym-1670984"></a>

## boost::interprocess::message_queue_t::message_queue_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 753 · function

```
boost::interprocess::message_queue_t::message_queue_t(open_only_t,const char * name)
```

AST · строки 753–761

```
755 Инициализирует — : m_shmem(open_only, name, read_write, static_cast<void*>(0), //Prepare initialization functor ipcdetail::msg_queue_initialization_func_t<VoidPointer> ())
761 Пустое тело функции.
```

<a id="sym-1670985"></a>

## boost::interprocess::message_queue_t::message_queue_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 766 · function

```
boost::interprocess::message_queue_t::message_queue_t(create_only_t,const wchar_t * name,size_type max_num_msg,size_type max_msg_size,const permissions & perm)
```

AST · строки 766–780

```
772 Инициализирует — : m_shmem(create_only, name, get_mem_size(max_msg_size, max_num_msg), read_write, static_cast<void*>(0), //Prepare initialization functor ipcdetail::msg_queue_initialization_func_t<VoidPointer> (max_num_msg, max_msg_size), perm)
780 Пустое тело функции.
```

<a id="sym-1670986"></a>

## boost::interprocess::message_queue_t::message_queue_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 783 · function

```
boost::interprocess::message_queue_t::message_queue_t(open_or_create_t,const wchar_t * name,size_type max_num_msg,size_type max_msg_size,const permissions & perm)
```

AST · строки 783–797

```
789 Инициализирует — : m_shmem(open_or_create, name, get_mem_size(max_msg_size, max_num_msg), read_write, static_cast<void*>(0), //Prepare initialization functor ipcdetail::msg_queue_initialization_func_t<VoidPointer> (max_num_msg, max_msg_size), perm)
797 Пустое тело функции.
```

<a id="sym-1670987"></a>

## boost::interprocess::message_queue_t::message_queue_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 800 · function

```
boost::interprocess::message_queue_t::message_queue_t(open_only_t,const wchar_t * name)
```

AST · строки 800–808

```
802 Инициализирует — : m_shmem(open_only, name, read_write, static_cast<void*>(0), //Prepare initialization functor ipcdetail::msg_queue_initialization_func_t<VoidPointer> ())
808 Пустое тело функции.
```

<a id="sym-1670988"></a>

## boost::interprocess::message_queue_t::message_queue_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 813 · function

```
boost::interprocess::message_queue_t::message_queue_t(size_type max_num_msg,size_type max_msg_size)
```

AST · строки 813–819

```
815 Инициализирует — : m_shmem(get_mem_size(max_msg_size, max_num_msg), static_cast<void*>(0), //Prepare initialization functor ipcdetail::msg_queue_initialization_func_t<VoidPointer> (max_num_msg, max_msg_size))
819 Пустое тело функции.
```

<a id="sym-1670989"></a>

## boost::interprocess::message_queue_t::send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 822 · function

```
void boost::interprocess::message_queue_t::send(const void * buffer,size_type buffer_size,unsigned int priority)
```

AST · строки 822–824

```
824 Вызывает this->do_send<blocking>(buffer, buffer_size, priority, 0)
```

<a id="sym-1670990"></a>

## boost::interprocess::message_queue_t::try_send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 827 · function

```
bool boost::interprocess::message_queue_t::try_send(const void * buffer,size_type buffer_size,unsigned int priority)
```

AST · строки 827–829

```
829 Возвращает this->do_send<non_blocking>(buffer, buffer_size, priority, 0)
```

<a id="sym-1670991"></a>

## boost::interprocess::message_queue_t::timed_send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 833 · function

```
bool boost::interprocess::message_queue_t::timed_send(const void * buffer,size_type buffer_size,unsigned int priority,const TimePoint & abs_time)
```

AST · строки 833–842

```
837 Если (ipcdetail::is_pos_infinity(abs_time))
838   Вызывает this->send(buffer, buffer_size, priority)
839   Возвращает true
841 Возвращает this->do_send<timed>(buffer, buffer_size, priority, abs_time)
```

<a id="sym-1670992"></a>

## boost::interprocess::message_queue_t::do_send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 846 · function

```
bool boost::interprocess::message_queue_t::do_send(const void * buffer,size_type buffer_size,unsigned int priority,const TimePoint & abs_time)
```

AST с фрагментами · строки 846–943

```
850 Объявляет — ipcdetail::mq_hdr_t<VoidPointer> *p_hdr = static_cast<ipcdetail::mq_hdr_t<VoidPointer>*>(m_shmem.get_user_address());
852 Если (buffer_size > p_hdr->m_max_msg_size)
853   Выбрасывает исключение — throw interprocess_exception(size_error);
856 Ветка препроцессора — #if defined(BOOST_INTERPROCESS_MSG_QUEUE_CIRCULAR_INDEX)
857   Объявляет — bool notify_blocked_receivers = false;
860 Объявляет — scoped_lock<interprocess_mutex> lock(p_hdr->m_mutex);
864 Если (p_hdr->is_full())
865   Фрагмент с неоднозначным синтаксисом — BOOST_INTERPROCESS_TRY{
866   Ветка препроцессора — #ifdef BOOST_INTERPROCESS_MSG_QUEUE_CIRCULAR_INDEX
867     Операция — ++p_hdr->m_blocked_senders
869   Выбор ветви — switch(Block)
870     Ветка non_blocking
871     Ветка препроцессора — #ifdef BOOST_INTERPROCESS_MSG_QUEUE_CIRCULAR_INDEX
872       Операция — --p_hdr->m_blocked_senders
874     Возвращает false
875     Выходит из ближайшего цикла или switch — break;
877     Ветка blocking
878       Тело цикла — do
879         Операция — (void)do_cond_wait(ipcdetail::bool_<false>(), p_hdr->m_cond_send, lock, abs_time)
878       Условие продолжения — (p_hdr->is_full())
882       Выходит из ближайшего цикла или switch — break;
884     Ветка timed
885       Тело цикла — do
886         Если (!do_cond_wait(ipcdetail::bool_<Block == timed>(), p_hdr->m_cond_send, lock, abs_time))
887           Если (p_hdr->is_full())
888             Ветка препроцессора — #ifdef BOOST_INTERPROCESS_MSG_QUEUE_CIRCULAR_INDEX
889               Операция — --p_hdr->m_blocked_senders
891             Возвращает false
893           Выходит из ближайшего цикла или switch — break;
885       Условие продолжения — (p_hdr->is_full())
897       Выходит из ближайшего цикла или switch — break;
898     Ветка default
899       Выходит из ближайшего цикла или switch — break;
901   Ветка препроцессора — #ifdef BOOST_INTERPROCESS_MSG_QUEUE_CIRCULAR_INDEX
902     Операция — --p_hdr->m_blocked_senders
905 Вложенное определение — BOOST_INTERPROCESS_CATCH(...){
910 Операция — BOOST_INTERPROCESS_CATCH_END
913 Ветка препроцессора — #if defined(BOOST_INTERPROCESS_MSG_QUEUE_CIRCULAR_INDEX)
914   Записывает в notify_blocked_receivers значение 0 != p_hdr->m_blocked_receivers
917 Объявляет — ipcdetail::msg_hdr_t<VoidPointer> &free_msg_hdr = p_hdr->queue_free_msg(priority);
920 Вызывает BOOST_ASSERT(free_msg_hdr.priority == 0)
921 Вызывает BOOST_ASSERT(free_msg_hdr.len == 0)
924 Записывает в free_msg_hdr.priority значение priority
925 Записывает в free_msg_hdr.len значение buffer_size
928 Вызывает std::memcpy(free_msg_hdr.data(), buffer, buffer_size)
```

<a id="sym-1670993"></a>

## boost::interprocess::message_queue_t::receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 946 · function

```
void boost::interprocess::message_queue_t::receive(void * buffer,size_type buffer_size,size_type & recvd_size,unsigned int & priority)
```

AST · строки 946–948

```
948 Вызывает this->do_receive<blocking>(buffer, buffer_size, recvd_size, priority, 0)
```

<a id="sym-1670994"></a>

## boost::interprocess::message_queue_t::try_receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 952 · function

```
bool boost::interprocess::message_queue_t::try_receive(void * buffer,size_type buffer_size,size_type & recvd_size,unsigned int & priority)
```

AST · строки 952–954

```
954 Возвращает this->do_receive<non_blocking>(buffer, buffer_size, recvd_size, priority, 0)
```

<a id="sym-1670995"></a>

## boost::interprocess::message_queue_t::timed_receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 959 · function

```
bool boost::interprocess::message_queue_t::timed_receive(void * buffer,size_type buffer_size,size_type & recvd_size,unsigned int & priority,const TimePoint & abs_time)
```

AST · строки 959–968

```
963 Если (ipcdetail::is_pos_infinity(abs_time))
964   Вызывает this->receive(buffer, buffer_size, recvd_size, priority)
965   Возвращает true
967 Возвращает this->do_receive<timed>(buffer, buffer_size, recvd_size, priority, abs_time)
```

<a id="sym-1670996"></a>

## boost::interprocess::message_queue_t::do_receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 973 · function

```
bool boost::interprocess::message_queue_t::do_receive(void * buffer,size_type buffer_size,size_type & recvd_size,unsigned int & priority,const TimePoint & abs_time)
```

AST с фрагментами · строки 973–1077

```
978 Объявляет — ipcdetail::mq_hdr_t<VoidPointer> *p_hdr = static_cast<ipcdetail::mq_hdr_t<VoidPointer>*>(m_shmem.get_user_address());
980 Если (buffer_size < p_hdr->m_max_msg_size)
981   Выбрасывает исключение — throw interprocess_exception(size_error);
984 Ветка препроцессора — #if defined(BOOST_INTERPROCESS_MSG_QUEUE_CIRCULAR_INDEX)
985   Объявляет — bool notify_blocked_senders = false;
988 Объявляет — scoped_lock<interprocess_mutex> lock(p_hdr->m_mutex);
992 Если (p_hdr->is_empty())
993   Фрагмент с неоднозначным синтаксисом — BOOST_INTERPROCESS_TRY{
994   Ветка препроцессора — #if defined(BOOST_INTERPROCESS_MSG_QUEUE_CIRCULAR_INDEX)
995     Операция — ++p_hdr->m_blocked_receivers
997   Выбор ветви — switch(Block)
998     Ветка non_blocking
999     Ветка препроцессора — #if defined(BOOST_INTERPROCESS_MSG_QUEUE_CIRCULAR_INDEX)
1000       Операция — --p_hdr->m_blocked_receivers
1002     Возвращает false
1003     Выходит из ближайшего цикла или switch — break;
1005     Ветка blocking
1006       Тело цикла — do
1007         Операция — (void)do_cond_wait(ipcdetail::bool_<false>(), p_hdr->m_cond_recv, lock, abs_time)
1006       Условие продолжения — (p_hdr->is_empty())
1010       Выходит из ближайшего цикла или switch — break;
1012     Ветка timed
1013       Тело цикла — do
1014         Если (!do_cond_wait(ipcdetail::bool_<Block == timed>(), p_hdr->m_cond_recv, lock, abs_time))
1015           Если (p_hdr->is_empty())
1016             Ветка препроцессора — #if defined(BOOST_INTERPROCESS_MSG_QUEUE_CIRCULAR_INDEX)
1017               Операция — --p_hdr->m_blocked_receivers
1019             Возвращает false
1021           Выходит из ближайшего цикла или switch — break;
1013       Условие продолжения — (p_hdr->is_empty())
1025       Выходит из ближайшего цикла или switch — break;
1028     Ветка default
1029       Выходит из ближайшего цикла или switch — break;
1031   Ветка препроцессора — #if defined(BOOST_INTERPROCESS_MSG_QUEUE_CIRCULAR_INDEX)
1032     Операция — --p_hdr->m_blocked_receivers
1035 Вложенное определение — BOOST_INTERPROCESS_CATCH(...){
1040 Операция — BOOST_INTERPROCESS_CATCH_END
1043 Ветка препроцессора — #ifdef BOOST_INTERPROCESS_MSG_QUEUE_CIRCULAR_INDEX
1044   Записывает в notify_blocked_senders значение 0 != p_hdr->m_blocked_senders
1048 Объявляет — ipcdetail::msg_hdr_t<VoidPointer> &top_msg = p_hdr->top_msg();
1051 Записывает в recvd_size значение top_msg.len
1052 Записывает в priority значение top_msg.priority
1055 Записывает в top_msg.len значение 0
1056 Записывает в top_msg.priority значение 0
1059 Вызывает std::memcpy(buffer, top_msg.data(), recvd_size)
1062 Вызывает p_hdr->free_top_msg()
```

<a id="sym-1670997"></a>

## boost::interprocess::message_queue_t::get_max_msg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 1080 · function

```
message_queue_t<VoidPointer>::size_type boost::interprocess::message_queue_t::get_max_msg() const
```

AST · строки 1080–1083

```
1082 Объявляет — ipcdetail::mq_hdr_t<VoidPointer> *p_hdr = static_cast<ipcdetail::mq_hdr_t<VoidPointer>*>(m_shmem.get_user_address());
1083 Возвращает p_hdr ? p_hdr->m_max_num_msg : 0
```

<a id="sym-1670998"></a>

## boost::interprocess::message_queue_t::get_max_msg_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 1086 · function

```
message_queue_t<VoidPointer>::size_type boost::interprocess::message_queue_t::get_max_msg_size() const
```

AST · строки 1086–1090

```
1088 Объявляет — ipcdetail::mq_hdr_t<VoidPointer> *p_hdr = static_cast<ipcdetail::mq_hdr_t<VoidPointer>*>(m_shmem.get_user_address());
1089 Возвращает p_hdr ? p_hdr->m_max_msg_size : 0
```

<a id="sym-1670999"></a>

## boost::interprocess::message_queue_t::get_num_msg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 1093 · function

```
message_queue_t<VoidPointer>::size_type boost::interprocess::message_queue_t::get_num_msg() const
```

AST · строки 1093–1104

```
1095 Объявляет — ipcdetail::mq_hdr_t<VoidPointer> *p_hdr = static_cast<ipcdetail::mq_hdr_t<VoidPointer>*>(m_shmem.get_user_address());
1096 Если (p_hdr)
1098   Объявляет — scoped_lock<interprocess_mutex> lock(p_hdr->m_mutex);
1100   Возвращает p_hdr->m_cur_num_msg
1103 Возвращает 0
```

<a id="sym-1671000"></a>

## boost::interprocess::message_queue_t::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/ipc/message_queue.hpp, строка 1107 · function

```
bool boost::interprocess::message_queue_t::remove(const char * name)
```

Возвращает результат shared_memory_object::remove с аргументами name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1107–1108

```
1108 Возвращает shared_memory_object::remove(name)
```

